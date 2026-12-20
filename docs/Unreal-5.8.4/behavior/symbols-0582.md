# Записи 581001–582000

[По модулям](README.md) · [Предыдущий том](symbols-0581.md) · [Следующий том](symbols-0583.md)

<a id="sym-581001"></a>

## UPCGGraph::UseActorComponentlessGeneration

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 550 · prototype

```
bool UPCGGraph::UseActorComponentlessGeneration() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570901)

Комментарий исходника

```
Allows executing runtime PCG graphs without partition actors and local PCG components.
```

<a id="sym-581002"></a>

## UPCGGraph::GetEditorGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 553 · function

```
UPCGEditorGraph * UPCGGraph::GetEditorGraph() const
```

AST · строки 553–553

```
553 Возвращает PCGEditorGraph
```

<a id="sym-581003"></a>

## UPCGGraph::ShouldDisplayDebuggingProperties

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 556 · function

```
bool UPCGGraph::ShouldDisplayDebuggingProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 556–556

```
556 Возвращает true
```

<a id="sym-581004"></a>

## UPCGGraph::DisableNotificationsForEditor

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 558 · prototype

```
UE_API void UPCGGraph::DisableNotificationsForEditor()
```

[Разбор связанной реализации](symbols-0571.md#sym-570902)

<a id="sym-581005"></a>

## UPCGGraph::EnableNotificationsForEditor

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 559 · prototype

```
UE_API void UPCGGraph::EnableNotificationsForEditor()
```

[Разбор связанной реализации](symbols-0571.md#sym-570903)

<a id="sym-581006"></a>

## UPCGGraph::ToggleUserPausedNotificationsForEditor

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 560 · prototype

```
UE_API void UPCGGraph::ToggleUserPausedNotificationsForEditor()
```

[Разбор связанной реализации](symbols-0571.md#sym-570904)

<a id="sym-581007"></a>

## UPCGGraph::NotificationsForEditorArePausedByUser

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 561 · function

```
bool UPCGGraph::NotificationsForEditorArePausedByUser() const
```

AST · строки 561–561

```
561 Возвращает bUserPausedNotificationsInGraphEditor
```

<a id="sym-581008"></a>

## UPCGGraph::ForceNotificationForEditor

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 564 · prototype

```
UE_API void UPCGGraph::ForceNotificationForEditor(EPCGChangeType ChangeType=EPCGChangeType::Structural)
```

[Разбор связанной реализации](symbols-0571.md#sym-570891)

<a id="sym-581009"></a>

## UPCGGraph::PreNodeUndo

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 566 · prototype

```
UE_API void UPCGGraph::PreNodeUndo(UPCGNode * InPCGNode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570892)

<a id="sym-581010"></a>

## UPCGGraph::PostNodeUndo

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 567 · prototype

```
UE_API void UPCGGraph::PostNodeUndo(UPCGNode * InPCGNode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570893)

<a id="sym-581011"></a>

## UPCGGraph::GetExtraEditorNodes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 569 · function

```
const TArray<TObjectPtr<UObject>> & UPCGGraph::GetExtraEditorNodes() const
```

Границы Ctags · строки 569–569

```
569 Возвращает ExtraEditorNodes
```

<a id="sym-581012"></a>

## UPCGGraph::SetExtraEditorNodes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 570 · prototype

```
UE_API void UPCGGraph::SetExtraEditorNodes(const TArray<TObjectPtr<const UObject>> & InNodes)
```

[Разбор связанной реализации](symbols-0571.md#sym-570905)

<a id="sym-581013"></a>

## UPCGGraph::GetCommentNodes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 572 · function

```
const TArray<FPCGGraphCommentNodeData> & UPCGGraph::GetCommentNodes() const
```

Границы Ctags · строки 572–572

```
572 Возвращает CommentNodes
```

<a id="sym-581014"></a>

## UPCGGraph::SetCommentNodes

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 573 · function

```
void UPCGGraph::SetCommentNodes(TArray<FPCGGraphCommentNodeData> InNodes)
```

AST · строки 573–573

```
573 Записывает в CommentNodes значение std::move(InNodes)
```

<a id="sym-581015"></a>

## UPCGGraph::RemoveCommentNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 574 · prototype

```
UE_API void UPCGGraph::RemoveCommentNode(const FGuid & InNodeGUID)
```

[Разбор связанной реализации](symbols-0571.md#sym-570906)

<a id="sym-581016"></a>

## UPCGGraph::RemoveExtraEditorNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 576 · prototype

```
UE_API void UPCGGraph::RemoveExtraEditorNode(const UObject * InNode)
```

[Разбор связанной реализации](symbols-0571.md#sym-570908)

<a id="sym-581017"></a>

## UPCGGraph::IsInspecting

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 578 · function

```
bool UPCGGraph::IsInspecting() const
```

AST · строки 578–578

```
578 Возвращает bIsInspecting
```

<a id="sym-581018"></a>

## UPCGGraph::EnableInspection

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 579 · prototype

```
UE_API void UPCGGraph::EnableInspection(const FPCGStack & InInspectedStack)
```

[Разбор связанной реализации](symbols-0571.md#sym-570909)

<a id="sym-581019"></a>

## UPCGGraph::DisableInspection

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 580 · prototype

```
UE_API void UPCGGraph::DisableInspection()
```

[Разбор связанной реализации](symbols-0571.md#sym-570910)

<a id="sym-581020"></a>

## UPCGGraph::DebugFlagAppliesToIndividualComponents

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 581 · function

```
bool UPCGGraph::DebugFlagAppliesToIndividualComponents() const
```

AST · строки 581–581

```
581 Возвращает bDebugFlagAppliesToIndividualComponents
```

<a id="sym-581021"></a>

## UPCGGraph::IsSameInspectedStack

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 582 · prototype

```
UE_API bool UPCGGraph::IsSameInspectedStack(const FPCGStack & InOtherStack) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570912)

<a id="sym-581022"></a>

## UPCGGraph::GetInspectedStack

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 585 · prototype

```
UE_API FPCGStack UPCGGraph::GetInspectedStack() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570911)

<a id="sym-581023"></a>

## UPCGGraph::PrimeGraphCompilationCache

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 588 · prototype

```
UE_API bool UPCGGraph::PrimeGraphCompilationCache()
```

[Разбор связанной реализации](symbols-0571.md#sym-570913)

Комментарий исходника

```
Instruct the graph compiler to cache the relevant permutations of this graph.
```

<a id="sym-581024"></a>

## UPCGGraph::Recompile

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 591 · prototype

```
UE_API bool UPCGGraph::Recompile()
```

[Разбор связанной реализации](symbols-0571.md#sym-570914)

Комментарий исходника

```
Trigger a recompilation of the relevant permutations of this graph and check for change in the compiled tasks.
```

<a id="sym-581025"></a>

## UPCGGraph::OnPCGQualityLevelChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 593 · prototype

```
UE_API void UPCGGraph::OnPCGQualityLevelChanged()
```

[Разбор связанной реализации](symbols-0571.md#sym-570915)

<a id="sym-581026"></a>

## UPCGGraph::SanitizeNodeTitle

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 596 · function

```
bool UPCGGraph::SanitizeNodeTitle(FName & InOutTitle,const UPCGNode * InNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 596–596

```
596 Возвращает false
```

<a id="sym-581027"></a>

## UPCGGraph::GetChangeTrackingIgnoredClasses

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 598 · prototype

```
UE_API const TArray<TSubclassOf<UObject>> & UPCGGraph::GetChangeTrackingIgnoredClasses() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570916)

<a id="sym-581028"></a>

## UPCGGraph::GetTrackedSelectionKeysToSettings

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 602 · prototype

```
UE_API FPCGSelectionKeyToSettingsMap UPCGGraph::GetTrackedSelectionKeysToSettings() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570917)

<a id="sym-581029"></a>

## UPCGGraph::GetTrackedSelectionKeysToSettings

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 603 · prototype

```
UE_API void UPCGGraph::GetTrackedSelectionKeysToSettings(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570918)

<a id="sym-581030"></a>

## UPCGGraph::UpdateTrackedSelectionKeys

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 604 · prototype

```
UE_API bool UPCGGraph::UpdateTrackedSelectionKeys(FPCGSelectionKeyToSettingsMap & InExistingKeys,FPCGSelectionKeyToSettingsMap & InOutUpdatedKeys,TArray<FPCGSelectionKey> * OptionalChangedKeys) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570919)

<a id="sym-581031"></a>

## UPCGGraph::GetTrackedActorKeysToSettings

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 607 · function

```
FPCGSelectionKeyToSettingsMap UPCGGraph::GetTrackedActorKeysToSettings() const
```

Возвращает результат GetTrackedSelectionKeysToSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–607

```
607 Возвращает GetTrackedSelectionKeysToSettings()
```

<a id="sym-581032"></a>

## UPCGGraph::GetTrackedActorKeysToSettings

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 610 · function

```
void UPCGGraph::GetTrackedActorKeysToSettings(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

Передаёт управление GetTrackedSelectionKeysToSettings с аргументами OutKeysToSettings, OutVisitedGraphs. Сам вызов записан как отдельная инструкция.

AST · строки 610–610

```
610 Вызывает GetTrackedSelectionKeysToSettings(OutKeysToSettings, OutVisitedGraphs)
```

<a id="sym-581033"></a>

## UPCGGraph::GetNodeGenerationGridSize

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 614 · prototype

```
UE_API uint32 UPCGGraph::GetNodeGenerationGridSize(const UPCGNode * InNode,uint32 InDefaultGridSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570938)

Комментарий исходника

```
Size of grid on which this node should be executed. Nodes execute at the minimum of all input grid sizes.
```

<a id="sym-581034"></a>

## UPCGGraph::GetCookedCompilationData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 616 · function

```
TObjectPtr<UPCGGraphCompilationData> UPCGGraph::GetCookedCompilationData()
```

AST · строки 616–616

```
616 Возвращает CookedCompilationData
```

<a id="sym-581035"></a>

## UPCGGraph::GetCookedCompilationData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 617 · function

```
const TObjectPtr<UPCGGraphCompilationData> UPCGGraph::GetCookedCompilationData() const
```

AST · строки 617–617

```
617 Возвращает CookedCompilationData
```

<a id="sym-581036"></a>

## UPCGGraph::AnyPlatformShouldCook

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 620 · prototype

```
bool UPCGGraph::AnyPlatformShouldCook() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570939)

Комментарий исходника

```
Returns true if ShouldCook is enabled for the default or any per-platform override. When false, the graph is effectively editor-only and will be excluded from all cooked builds.
```

<a id="sym-581037"></a>

## UPCGGraph::ShouldCookForPlatform

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 623 · prototype

```
UE_API bool UPCGGraph::ShouldCookForPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570838)

Комментарий исходника

```
Per-target cook decision for this graph. Embedded subgraphs inherit from their parent.
```

<a id="sym-581038"></a>

## UPCGGraph::CanToggleStandaloneGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 628 · function

```
bool UPCGGraph::CanToggleStandaloneGraph() const
```

AST · строки 628–628

```
628 Возвращает !IsEmbeddedSubgraph()
```

<a id="sym-581039"></a>

## UPCGGraph::SupportHierarchicalGeneration

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 631 · function

```
bool UPCGGraph::SupportHierarchicalGeneration() const
```

AST · строки 631–631

```
631 Возвращает !IsStandaloneGraph()
```

<a id="sym-581040"></a>

## UPCGGraph::CanEditHierarchicalGeneration

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 634 · function

```
bool UPCGGraph::CanEditHierarchicalGeneration() const
```

AST · строки 634–634

```
634 Возвращает SupportHierarchicalGeneration() && !IsEmbeddedSubgraph()
```

<a id="sym-581041"></a>

## UPCGGraph::ShowGraphCustomization

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 637 · function

```
bool UPCGGraph::ShowGraphCustomization() const
```

AST · строки 637–637

```
637 Возвращает !IsEmbeddedSubgraph()
```

<a id="sym-581042"></a>

## UPCGGraph::ShowToolData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 640 · function

```
bool UPCGGraph::ShowToolData() const
```

AST · строки 640–640

```
640 Возвращает !IsEmbeddedSubgraph()
```

<a id="sym-581043"></a>

## UPCGGraph::IsTemplatePropertyEnabled

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 642 · function

```
bool UPCGGraph::IsTemplatePropertyEnabled() const
```

Возвращает результат IsAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–642

```
642 Возвращает IsAsset()
```

<a id="sym-581044"></a>

## UPCGGraph::SetHiddenFlagInputNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 645 · prototype

```
void UPCGGraph::SetHiddenFlagInputNode(bool bHidden)
```

[Разбор связанной реализации](symbols-0571.md#sym-570944)

Комментарий исходника

```
Mark the input node hidden/not hidden.
```

<a id="sym-581045"></a>

## UPCGGraph::SetHiddenFlagOutputNode

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 648 · prototype

```
void UPCGGraph::SetHiddenFlagOutputNode(bool bHidden)
```

[Разбор связанной реализации](symbols-0571.md#sym-570945)

Комментарий исходника

```
Mark the output node hidden/not hidden.
```

<a id="sym-581046"></a>

## UPCGGraph::OnNodeAdded

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 652 · prototype

```
UE_API void UPCGGraph::OnNodeAdded(UPCGNode * InNode,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570866)

Комментарий исходника

```
Internal function to react to add/remove nodes. bNotify can be set to false to not notify the world.
```

<a id="sym-581047"></a>

## UPCGGraph::OnNodesAdded

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 653 · prototype

```
UE_API void UPCGGraph::OnNodesAdded(TArrayView<UPCGNode * > InNodes,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570867)

<a id="sym-581048"></a>

## UPCGGraph::OnNodeRemoved

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 654 · prototype

```
UE_API void UPCGGraph::OnNodeRemoved(UPCGNode * InNode,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570868)

<a id="sym-581049"></a>

## UPCGGraph::OnNodesRemoved

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 655 · prototype

```
UE_API void UPCGGraph::OnNodesRemoved(TArrayView<UPCGNode * > InNodes,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0571.md#sym-570869)

<a id="sym-581050"></a>

## UPCGGraph::RemoveNodes_Internal

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 657 · prototype

```
UE_API void UPCGGraph::RemoveNodes_Internal(TArrayView<UPCGNode * > InNodes)
```

[Разбор связанной реализации](symbols-0571.md#sym-570883)

<a id="sym-581051"></a>

## UPCGGraph::AddNodes_Internal

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 658 · prototype

```
UE_API void UPCGGraph::AddNodes_Internal(TArrayView<UPCGNode * > InNodes)
```

[Разбор связанной реализации](symbols-0571.md#sym-570880)

<a id="sym-581052"></a>

## UPCGGraph::IsEditorOnly_Internal

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 660 · prototype

```
UE_API bool UPCGGraph::IsEditorOnly_Internal() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570836)

<a id="sym-581053"></a>

## UPCGGraph::ForEachNodeRecursively_Internal

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 662 · prototype

```
UE_API bool UPCGGraph::ForEachNodeRecursively_Internal(TFunctionRef<bool (UPCGNode *)> Action,TSet<const UPCGGraph * > & VisitedGraphs) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570887)

<a id="sym-581054"></a>

## UPCGGraph::CacheGridSizesInternalNoLock

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 664 · prototype

```
void UPCGGraph::CacheGridSizesInternalNoLock() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570895)

<a id="sym-581055"></a>

## UPCGGraph::CalculateNodeGridSizeRecursive_Unsafe

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 667 · prototype

```
UE_API uint32 UPCGGraph::CalculateNodeGridSizeRecursive_Unsafe(const UPCGNode * InNode,uint32 InDefaultGridSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570940)

Комментарий исходника

```
Calculates node grid size. Not thread safe, must be called within write lock.
```

<a id="sym-581056"></a>

## UPCGGraph::CalculateNodeGridSizesRecursiveNoLock

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 670 · prototype

```
UE_API PCGHiGenGrid::FSizeArray UPCGGraph::CalculateNodeGridSizesRecursiveNoLock(const UPCGNode * InNode,uint32 InDefaultGridSize) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570941)

Комментарий исходника

```
Calculates all parent grid sizes that a given node depends on. Not thread safe, must be called within write lock.
```

<a id="sym-581057"></a>

## UPCGGraph::OnUserParameterHierarchyModified

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 697 · prototype

```
UE_API void UPCGGraph::OnUserParameterHierarchyModified()
```

[Разбор связанной реализации](symbols-0571.md#sym-570924)

<a id="sym-581058"></a>

## UPCGGraph::UserParametersIsPinTypeAccepted

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 709 · prototype

```
UE_API bool UPCGGraph::UserParametersIsPinTypeAccepted(FEdGraphPinType InPinType,bool bIsChild)
```

[Разбор связанной реализации](symbols-0571.md#sym-570934)

<a id="sym-581059"></a>

## UPCGGraph::UserParametersCanRemoveProperty

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 712 · prototype

```
UE_API bool UPCGGraph::UserParametersCanRemoveProperty(FGuid InPropertyID,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570933)

<a id="sym-581060"></a>

## UPCGGraph::GetMutableUserParametersStruct

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 715 · prototype

```
UE_API FInstancedPropertyBag * UPCGGraph::GetMutableUserParametersStruct()
```

[Разбор связанной реализации](symbols-0571.md#sym-570937)

<a id="sym-581061"></a>

## UPCGGraph::BuildCachedPins

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 789 · prototype

```
FPCGAssetCachedPins UPCGGraph::BuildCachedPins() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570848)

Комментарий исходника

```
Builds and returns list of pins as visible for graph creation purposes.
```

<a id="sym-581062"></a>

## UPCGGraph::GetUserParametersStruct

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 793 · function

```
const FInstancedPropertyBag * UPCGGraph::GetUserParametersStruct() const
```

Применяет унарный оператор & к UserParameters и возвращает результат.

AST · строки 793–793

```
793 Возвращает &UserParameters
```

<a id="sym-581063"></a>

## UPCGGraph::AddUserParameters

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 799 · prototype

```
UE_API EPropertyBagAlterationResult UPCGGraph::AddUserParameters(const TArray<FPropertyBagPropertyDesc> & InDescs,const UPCGGraph * InOptionalOriginalGraph=nullptr)
```

[Разбор связанной реализации](symbols-0571.md#sym-570943)

Комментарий исходника

```
Add new user parameters using an array of descriptors. Can also provide an original graph to copy the values.
Original Graph needs to have the properties.
Be careful if there is any overlap between existing parameters, that also exists in the original graph, they will be overridden by the original.
Best used on a brand new PCG Graph.
```

<a id="sym-581064"></a>

## UPCGGraph::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 822 · prototype

```
UE_API void UPCGGraph::OnGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570935)

<a id="sym-581065"></a>

## UPCGGraph::UpdateUserParametersStruct

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 825 · prototype

```
UE_API void UPCGGraph::UpdateUserParametersStruct(TFunctionRef<void (FInstancedPropertyBag &)> Callback)
```

[Разбор связанной реализации](symbols-0571.md#sym-570936)

Комментарий исходника

```
Will call the callback function with a mutable property bag and will trigger the updates when it's done.
```

<a id="sym-581066"></a>

## UPCGGraph::NotifyGraphStructureChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 836 · prototype

```
UE_API void UPCGGraph::NotifyGraphStructureChanged(EPCGChangeType ChangeType,bool bForce=false)
```

[Разбор связанной реализации](symbols-0571.md#sym-570920)

Комментарий исходника

```
Sends a change notification. Demotes change if the compiled tasks are not significantly changed.
```

<a id="sym-581067"></a>

## UPCGGraph::NotifyGraphChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 838 · prototype

```
UE_API void UPCGGraph::NotifyGraphChanged(EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570921)

<a id="sym-581068"></a>

## UPCGGraph::OnNodeChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 840 · prototype

```
UE_API void UPCGGraph::OnNodeChanged(UPCGNode * InNode,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570923)

<a id="sym-581069"></a>

## UPCGGraph::NotifyGraphParametersChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 842 · prototype

```
UE_API void UPCGGraph::NotifyGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570922)

<a id="sym-581070"></a>

## UPCGGraph::FixInvalidEdges

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 845 · prototype

```
UE_API void UPCGGraph::FixInvalidEdges()
```

[Разбор связанной реализации](symbols-0571.md#sym-570930)

Комментарий исходника

```
Remove invalid edges and edges to nodes that are not present in the node array.
```

<a id="sym-581071"></a>

## UPCGGraph::GetGridGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 863 · function

```
double UPCGGraph::GetGridGenerationRadiusFromGrid(EPCGHiGenGrid Grid) const
```

AST · строки 863–863

```
863 Возвращает GetGridGenerationRadiusFromGrid(PCGHiGenGrid::GridToGridSize(Grid))
```

<a id="sym-581072"></a>

## UPCGGraph::GetGridCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 865 · function

```
double UPCGGraph::GetGridCleanupRadiusFromGrid(EPCGHiGenGrid Grid) const
```

AST · строки 865–865

```
865 Возвращает GetGridCleanupRadiusFromGrid(PCGHiGenGrid::GridToGridSize(Grid))
```

<a id="sym-581073"></a>

## UPCGGraph::GetGridExponential

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 867 · function

```
uint32 UPCGGraph::GetGridExponential() const
```

AST · строки 867–867

```
867 Возвращает FMath::RoundToInt(FMath::Log2(FMath::Max(HiGenGridSizeMultiplier, UE_KINDA_SMALL_NUMBER)))
```

<a id="sym-581074"></a>

## UPCGGraphInstance::GetGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 884 · function

```
UPCGGraph * UPCGGraphInstance::GetGraph()
```

AST · строки 884–884

```
884 Возвращает Graph ? Graph->GetGraph() : nullptr
```

<a id="sym-581075"></a>

## UPCGGraphInstance::GetGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 885 · function

```
const UPCGGraph * UPCGGraphInstance::GetGraph() const
```

AST · строки 885–885

```
885 Возвращает Graph ? Graph->GetGraph() : nullptr
```

<a id="sym-581076"></a>

## UPCGGraphInstance::PostLoad

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 889 · prototype

```
UE_API void UPCGGraphInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0571.md#sym-570946)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581077"></a>

## UPCGGraphInstance::PostDuplicate

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 890 · prototype

```
UE_API void UPCGGraphInstance::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0571.md#sym-570949)

<a id="sym-581078"></a>

## UPCGGraphInstance::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 891 · prototype

```
UE_API void UPCGGraphInstance::PostEditImport()
```

[Разбор связанной реализации](symbols-0571.md#sym-570950)

<a id="sym-581079"></a>

## UPCGGraphInstance::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 892 · prototype

```
UE_API void UPCGGraphInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0571.md#sym-570948)

<a id="sym-581080"></a>

## UPCGGraphInstance::IsEditorOnly

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 893 · function

```
bool UPCGGraphInstance::IsEditorOnly() const
```

AST · строки 893–893

```
893 Возвращает GetGraph() && GetGraph()->IsEditorOnly()
```

<a id="sym-581081"></a>

## UPCGGraphInstance::NeedsLoadForTargetPlatform

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 894 · prototype

```
UE_API bool UPCGGraphInstance::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570947)

<a id="sym-581082"></a>

## UPCGGraphInstance::PreEditChange

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 897 · prototype

```
UE_API void UPCGGraphInstance::PreEditChange(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0571.md#sym-570951)

<a id="sym-581083"></a>

## UPCGGraphInstance::PostEditChangeChainProperty

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 898 · prototype

```
UE_API void UPCGGraphInstance::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0571.md#sym-570952)

<a id="sym-581084"></a>

## UPCGGraphInstance::CanEditChange

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 899 · prototype

```
UE_API bool UPCGGraphInstance::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570956)

<a id="sym-581085"></a>

## UPCGGraphInstance::PreEditUndo

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 900 · prototype

```
UE_API void UPCGGraphInstance::PreEditUndo()
```

[Разбор связанной реализации](symbols-0571.md#sym-570953)

<a id="sym-581086"></a>

## UPCGGraphInstance::PostEditUndo

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 901 · prototype

```
UE_API void UPCGGraphInstance::PostEditUndo()
```

[Разбор связанной реализации](symbols-0571.md#sym-570954)

<a id="sym-581087"></a>

## UPCGGraphInstance::SetupCallbacks

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 904 · prototype

```
UE_API void UPCGGraphInstance::SetupCallbacks()
```

[Разбор связанной реализации](symbols-0571.md#sym-570959)

<a id="sym-581088"></a>

## UPCGGraphInstance::TeardownCallbacks

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 905 · prototype

```
UE_API void UPCGGraphInstance::TeardownCallbacks()
```

[Разбор связанной реализации](symbols-0571.md#sym-570957)

<a id="sym-581089"></a>

## UPCGGraphInstance::GetGraphToolData

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 907 · prototype

```
UE_API TOptional<FPCGGraphToolData> UPCGGraphInstance::GetGraphToolData() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570958)

<a id="sym-581090"></a>

## UPCGGraphInstance::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 910 · prototype

```
UE_API void UPCGGraphInstance::OnGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570967)

<a id="sym-581091"></a>

## UPCGGraphInstance::OnGraphChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 914 · prototype

```
UE_API void UPCGGraphInstance::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0571.md#sym-570955)

<a id="sym-581092"></a>

## UPCGGraphInstance::NotifyGraphParametersChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 915 · prototype

```
UE_API void UPCGGraphInstance::NotifyGraphParametersChanged(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570962)

<a id="sym-581093"></a>

## UPCGGraphInstance::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 917 · prototype

```
UE_API void UPCGGraphInstance::OnGraphParametersChanged(UPCGGraphInterface * InGraph,EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

[Разбор связанной реализации](symbols-0571.md#sym-570966)

<a id="sym-581094"></a>

## UPCGGraphInstance::RefreshParameters

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 918 · prototype

```
UE_API void UPCGGraphInstance::RefreshParameters(EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName=NAME_None)
```

[Разбор связанной реализации](symbols-0571.md#sym-570969)

<a id="sym-581095"></a>

## UPCGGraphInstance::GetMutableUserParametersStruct

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 919 · prototype

```
UE_API FInstancedPropertyBag * UPCGGraphInstance::GetMutableUserParametersStruct()
```

[Разбор связанной реализации](symbols-0571.md#sym-570968)

<a id="sym-581096"></a>

## UPCGGraphInstance::CreateInstance

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 922 · prototype

```
UE_API TObjectPtr<UPCGGraphInterface> UPCGGraphInstance::CreateInstance(UObject * InOwner,UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0571.md#sym-570961)

<a id="sym-581097"></a>

## UPCGGraphInstance::SetGraph

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 924 · prototype

```
UE_API void UPCGGraphInstance::SetGraph(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0571.md#sym-570960)

<a id="sym-581098"></a>

## UPCGGraphInstance::CopyParameterOverrides

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 925 · prototype

```
UE_API void UPCGGraphInstance::CopyParameterOverrides(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0571.md#sym-570971)

<a id="sym-581099"></a>

## UPCGGraphInstance::UpdatePropertyOverride

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 926 · prototype

```
UE_API void UPCGGraphInstance::UpdatePropertyOverride(const FProperty * InProperty,bool bMarkAsOverridden)
```

[Разбор связанной реализации](symbols-0571.md#sym-570970)

<a id="sym-581100"></a>

## UPCGGraphInstance::ResetPropertyToDefault

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 927 · prototype

```
UE_API void UPCGGraphInstance::ResetPropertyToDefault(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0571.md#sym-570972)

<a id="sym-581101"></a>

## UPCGGraphInstance::IsPropertyOverridden

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 928 · function

```
bool UPCGGraphInstance::IsPropertyOverridden(const FProperty * InProperty) const
```

Возвращает результат ParametersOverrides.IsPropertyOverridden с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–928

```
928 Возвращает ParametersOverrides.IsPropertyOverridden(InProperty)
```

<a id="sym-581102"></a>

## UPCGGraphInstance::IsPropertyOverriddenAndNotDefault

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 929 · prototype

```
UE_API bool UPCGGraphInstance::IsPropertyOverriddenAndNotDefault(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570973)

<a id="sym-581103"></a>

## UPCGGraphInstance::ExportOverriddenPropertyIdsChangeForEditor

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 936 · prototype

```
UE_API FString UPCGGraphInstance::ExportOverriddenPropertyIdsChangeForEditor(const FProperty * InProperty,bool bMarkAsOverridden,bool & bIsDifferent) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570975)

Комментарий исходника

```
For properties to be propagated correctly, changes need to happen with ImportText.
This function will make a copy of the currently overridden property ids, add/remove the InProperty (depending on bMarkAsOverridden)
and return the ExportText of the set of overridden property ids, for it to be re-imported by the Editor to effectively make the change.
```

<a id="sym-581104"></a>

## UPCGGraphInstance::GetDefaultPropertyValueForEditor

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 942 · prototype

```
UE_API FString UPCGGraphInstance::GetDefaultPropertyValueForEditor(const FProperty * InProperty,bool & bIsDifferent) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570974)

Комментарий исходника

```
Same thing for the default value reset, for properties to be propagated correctly, changes need to happen with ImportText.
This function will return the default value as string, to be re-imported with ImportText. bHasChanged will be set to true if
the value for this instance is different than the value from the parent.
```

<a id="sym-581105"></a>

## UPCGGraphInstance::ShowToolDataOverrides

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 945 · function

```
bool UPCGGraphInstance::ShowToolDataOverrides() const
```

Возвращает результат IsAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 945–945

```
945 Возвращает IsAsset()
```

<a id="sym-581106"></a>

## UPCGGraphInstance::GetUserParameterHierarchyRoot

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 947 · prototype

```
UE_API UObject * UPCGGraphInstance::GetUserParameterHierarchyRoot() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570965)

<a id="sym-581107"></a>

## UPCGGraphInstance::ShouldShowGraphProperty

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 950 · function

```
bool UPCGGraphInstance::ShouldShowGraphProperty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 950–950

```
950 Возвращает true
```

<a id="sym-581108"></a>

## UPCGGraphInstance::CanSaveAsAsset

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 951 · function

```
bool UPCGGraphInstance::CanSaveAsAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 951–951

```
951 Возвращает true
```

<a id="sym-581109"></a>

## UPCGGraphInstance::GraphAssetFilter

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 956 · prototype

```
UE_API bool UPCGGraphInstance::GraphAssetFilter(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570986)

Комментарий исходника

```
Because subgraph nodes hold graph instances, delegation of the selection can't be done elsewhere, so this function gets called when the dialog is opened and will forward to the graph customization if filtering is applied.
```

<a id="sym-581110"></a>

## UPCGGraphInstance::GetUserParametersStruct

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 964 · function

```
const FInstancedPropertyBag * UPCGGraphInstance::GetUserParametersStruct() const
```

Применяет унарный оператор & к ParametersOverrides.Parameters и возвращает результат.

AST · строки 964–964

```
964 Возвращает &ParametersOverrides.Parameters
```

<a id="sym-581111"></a>

## UPCGGraphInstance::IsGraphParameterOverridden

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 965 · prototype

```
UE_API bool UPCGGraphInstance::IsGraphParameterOverridden(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570976)

<a id="sym-581112"></a>

## UPCGGraphInstance::CanGraphInterfaceBeSet

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 972 · prototype

```
UE_API bool UPCGGraphInstance::CanGraphInterfaceBeSet(const UPCGGraphInterface * GraphInterface) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570977)

Комментарий исходника

```
When setting a graph instance as a base to another graph instance, we need to make sure we don't find this graph in the graph hierarchy.
Otherwise it would cause infinite recursion (like A is an instance of B and B is an instance of A).
This function will go up the graph hierarchy and returning false if `this` is ever encountered.
```

<a id="sym-581113"></a>

## UPCGGraphInstance::GetTitleOverride

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 975 · prototype

```
UE_API TOptional<FText> UPCGGraphInstance::GetTitleOverride() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570963)

<a id="sym-581114"></a>

## UPCGGraphInstance::GetColorOverride

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 976 · prototype

```
UE_API TOptional<FLinearColor> UPCGGraphInstance::GetColorOverride() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570964)

<a id="sym-581115"></a>

## UPCGGraph::AddNodeOfType

Plugins/PCG/Source/PCG/Public/PCGGraph.h, строка 1006 · function

```
UPCGNode * UPCGGraph::AddNodeOfType(T * & DefaultNodeSettings)
```

AST · строки 1006–1012

```
1008 Объявляет — UPCGSettings* TempSettings = DefaultNodeSettings;
1009 Объявляет — UPCGNode* Node = AddNodeOfType(T::StaticClass(), TempSettings);
1010 Записывает в DefaultNodeSettings значение Cast<T>(TempSettings)
1011 Возвращает Node
```

<a id="sym-581116"></a>

## FPCGInspectionData::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 24 · prototype

```
void FPCGInspectionData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0571.md#sym-570987)

Комментарий исходника

```
~ GCObject Interface
```

<a id="sym-581117"></a>

## FPCGInspectionData::GetReferencerName

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 25 · prototype

```
FString FPCGInspectionData::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570988)

<a id="sym-581118"></a>

## FPCGGraphExecutionInspection::FNodeExecutedNotificationData::FNodeExecutedNotificationData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 40 · function

```
FPCGGraphExecutionInspection::FNodeExecutedNotificationData::FNodeExecutedNotificationData(const FPCGStack & InStack,const PCGUtils::FCallTime & InTimer)
```

AST · строки 40–40

```
40 Инициализирует — : Stack(InStack), Timer(InTimer)
40 Пустое тело функции.
```

<a id="sym-581119"></a>

## FPCGGraphExecutionInspection::GetTypeHash

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 42 · function

```
uint32 FPCGGraphExecutionInspection::GetTypeHash(const FNodeExecutedNotificationData & NotifData)
```

Возвращает результат GetTypeHash с аргументами NotifData.Stack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает GetTypeHash(NotifData.Stack)
```

<a id="sym-581120"></a>

## FPCGGraphExecutionInspection::FNodeExecutedNotificationData::operator ==

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 43 · function

```
bool FPCGGraphExecutionInspection::FNodeExecutedNotificationData::operator ==(const FNodeExecutedNotificationData & OtherNotifData) const
```

Результат определяет оператор == для левого операнда Stack и правого операнда OtherNotifData.Stack.

AST · строки 43–43

```
43 Возвращает Stack == OtherNotifData.Stack
```

<a id="sym-581121"></a>

## FPCGGraphExecutionInspection::NotifyNodeExecuted

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 50 · prototype

```
void FPCGGraphExecutionInspection::NotifyNodeExecuted(const UPCGNode * InNode,const FPCGStack * InStack,const PCGUtils::FCallTime * InTimer,bool bNodeUsedCache)
```

[Разбор связанной реализации](symbols-0571.md#sym-570992)

Комментарий исходника

```
Called at execution time each time a node has been executed.
```

<a id="sym-581122"></a>

## FPCGGraphExecutionInspection::GetExecutedNodeStacks

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 53 · prototype

```
TMap<TObjectKey<const UPCGNode>,TSet<FNodeExecutedNotificationData>> FPCGGraphExecutionInspection::GetExecutedNodeStacks() const
```

Комментарий исходника

```
Returns all executed node stacks. Note that this is a heavy operation.
```

<a id="sym-581123"></a>

## FPCGGraphExecutionInspection::GetExecutedNodeStacks

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 56 · prototype

```
TSet<FNodeExecutedNotificationData> FPCGGraphExecutionInspection::GetExecutedNodeStacks(const UPCGNode * InNode) const
```

Комментарий исходника

```
Returns all executed node stacks associated to the given node.
```

<a id="sym-581124"></a>

## FPCGGraphExecutionInspection::ForEachExecutedNodeStack

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 59 · prototype

```
void FPCGGraphExecutionInspection::ForEachExecutedNodeStack(TFunctionRef<bool (const UPCGNode *,const TSet<FNodeExecutedNotificationData> &)> Callback) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570995)

Комментарий исходника

```
Iterates executed node stacks.  Callback returns false to stop iteration.
```

<a id="sym-581125"></a>

## FPCGGraphExecutionInspection::ForEachExecutedNodeStack

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 62 · prototype

```
void FPCGGraphExecutionInspection::ForEachExecutedNodeStack(const UPCGNode * InNode,TFunctionRef<void (const TSet<FNodeExecutedNotificationData> &)> Callback) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570996)

Комментарий исходника

```
Iterates executed node stacks set for a specific node.
```

<a id="sym-581126"></a>

## FPCGGraphExecutionInspection::GetExecutedStacksGeneration

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 65 · prototype

```
uint64 FPCGGraphExecutionInspection::GetExecutedStacksGeneration() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570997)

Комментарий исходника

```
Monotonic counter bumped whenever the execution stacks map mutates.
```

<a id="sym-581127"></a>

## FPCGGraphExecutionInspection::ClearExecutedNodeData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 68 · prototype

```
void FPCGGraphExecutionInspection::ClearExecutedNodeData()
```

[Разбор связанной реализации](symbols-0571.md#sym-570998)

Комментарий исходника

```
Clears per-node execution data. Called by the profiling log after reading in non-editor builds.
```

<a id="sym-581128"></a>

## FPCGGraphExecutionInspection::StoreInspectionData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 70 · prototype

```
void FPCGGraphExecutionInspection::StoreInspectionData(const FPCGStack * InStack,const UPCGNode * InNode,const PCGUtils::FCallTime * InTimer,const FPCGDataCollection & InInputData,const FPCGDataCollection & InOutputData,bool bUsedCache)
```

[Разбор связанной реализации](symbols-0572.md#sym-571002)

<a id="sym-581129"></a>

## FPCGGraphExecutionInspection::IsInspecting

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 73 · prototype

```
bool FPCGGraphExecutionInspection::IsInspecting() const
```

[Разбор связанной реализации](symbols-0571.md#sym-570989)

<a id="sym-581130"></a>

## FPCGGraphExecutionInspection::EnableInspection

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 74 · prototype

```
void FPCGGraphExecutionInspection::EnableInspection()
```

[Разбор связанной реализации](symbols-0571.md#sym-570990)

<a id="sym-581131"></a>

## FPCGGraphExecutionInspection::DisableInspection

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 75 · prototype

```
void FPCGGraphExecutionInspection::DisableInspection()
```

[Разбор связанной реализации](symbols-0571.md#sym-570991)

<a id="sym-581132"></a>

## FPCGGraphExecutionInspection::InspectData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 78 · prototype

```
bool FPCGGraphExecutionInspection::InspectData(const FPCGStack & InStack,TFunctionRef<void (const FPCGDataCollection &)> InspectFunc) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571005)

Комментарий исходника

```
Data is only valid inside the function call. If you want the data to outlive the call, use GetInspectionDataPtr instead.
```

<a id="sym-581133"></a>

## FPCGGraphExecutionInspection::GetInspectionDataPtr

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 81 · prototype

```
TSharedPtr<FPCGInspectionData> FPCGGraphExecutionInspection::GetInspectionDataPtr(const FPCGStack & InStack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571006)

Комментарий исходника

```
If found, the inspection data is returned as a garbage collection visible object (FGCObject). Prefer using InspectData if you can manage UObject references yourself.
```

<a id="sym-581134"></a>

## FPCGGraphExecutionInspection::ClearInspectionData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 83 · prototype

```
void FPCGGraphExecutionInspection::ClearInspectionData(bool bClearPerNodeExecutionData=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571007)

<a id="sym-581135"></a>

## FPCGGraphExecutionInspection::WasNodeExecuted

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 86 · prototype

```
bool FPCGGraphExecutionInspection::WasNodeExecuted(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571001)

Комментарий исходника

```
Whether a task for the given node and stack was executed during the last execution.
```

<a id="sym-581136"></a>

## FPCGGraphExecutionInspection::GetNodeInactivePinMask

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 89 · prototype

```
uint64 FPCGGraphExecutionInspection::GetNodeInactivePinMask(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0571.md#sym-570999)

Комментарий исходника

```
Retrieve the inactive pin bitmask for the given node and stack in the last execution.
```

<a id="sym-581137"></a>

## FPCGGraphExecutionInspection::NotifyNodeDynamicInactivePins

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 92 · prototype

```
void FPCGGraphExecutionInspection::NotifyNodeDynamicInactivePins(const UPCGNode * InNode,const FPCGStack * InStack,uint64 InactivePinBitmask) const
```

[Разбор связанной реализации](symbols-0571.md#sym-571000)

Комментарий исходника

```
Whether the given node was culled by a dynamic branch in the given stack.
```

<a id="sym-581138"></a>

## FPCGGraphExecutionInspection::HasNodeProducedData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 95 · prototype

```
bool FPCGGraphExecutionInspection::HasNodeProducedData(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571008)

Комментарий исходника

```
Did the given node produce one or more data items in the given stack during the last execution.
```

<a id="sym-581139"></a>

## FPCGGraphExecutionInspection::NotifyGPUToCPUReadback

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 97 · prototype

```
void FPCGGraphExecutionInspection::NotifyGPUToCPUReadback(const UPCGNode * InNode,const FPCGStack * InStack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571009)

<a id="sym-581140"></a>

## FPCGGraphExecutionInspection::NotifyCPUToGPUUpload

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 98 · prototype

```
void FPCGGraphExecutionInspection::NotifyCPUToGPUUpload(const UPCGNode * InNode,const FPCGStack * InStack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571010)

<a id="sym-581141"></a>

## FPCGGraphExecutionInspection::DidNodeTriggerGPUToCPUReadback

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 100 · prototype

```
bool FPCGGraphExecutionInspection::DidNodeTriggerGPUToCPUReadback(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571011)

<a id="sym-581142"></a>

## FPCGGraphExecutionInspection::DidNodeTriggerCPUToGPUUpload

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 101 · prototype

```
bool FPCGGraphExecutionInspection::DidNodeTriggerCPUToGPUUpload(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571012)

<a id="sym-581143"></a>

## FPCGGraphExecutionInspection::NotifyDataOverridesApplied

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 104 · prototype

```
void FPCGGraphExecutionInspection::NotifyDataOverridesApplied(const UPCGNode * InNode,const FPCGStack * InStack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571013)

Комментарий исходника

```
Called at execution time when data overrides have been applied to a node's data.
```

<a id="sym-581144"></a>

## FPCGGraphExecutionInspection::NodeAppliedDataOverrides

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 107 · prototype

```
bool FPCGGraphExecutionInspection::NodeAppliedDataOverrides(const UPCGNode * InNode,const FPCGStack & Stack) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571014)

Комментарий исходника

```
Returns true if the given node had data overrides applied during the last execution.
```

<a id="sym-581145"></a>

## FPCGGraphExecutionInspection::NotifyDeltasResolved

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 110 · prototype

```
void FPCGGraphExecutionInspection::NotifyDeltasResolved(const FPCGSourceDataStorageKey & InStorageKey,TArray<FPCGDeltaKey> && InResolvedDeltas) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571015)

Комментарий исходника

```
Replaces the set of resolved deltas by storage key.
```

<a id="sym-581146"></a>

## FPCGGraphExecutionInspection::IsDeltaResolved

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 113 · prototype

```
bool FPCGGraphExecutionInspection::IsDeltaResolved(const FPCGSourceDataStorageKey & InStorageKey,const FPCGDeltaKey & InDeltaKey) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571016)

Комментарий исходника

```
Returns true if the given delta resolved during the last execution.
```

<a id="sym-581147"></a>

## FPCGGraphExecutionInspection::AddReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 115 · prototype

```
void FPCGGraphExecutionInspection::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571017)

<a id="sym-581148"></a>

## FPCGGraphExecutionInspection::GetInspectionData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionInspection.h, строка 118 · function

```
const FPCGDataCollection * FPCGGraphExecutionInspection::GetInspectionData(const FPCGStack & InStack) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–118

```
118 Возвращает nullptr
```

<a id="sym-581149"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 7 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPCGGraphExecutionSourcesChanged)
```

Явное объявление · строки 7–7

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGGraphExecutionSourcesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-581150"></a>

## IPCGGraphExecutionSourceProvider::~IPCGGraphExecutionSourceProvider

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 31 · prototype

```
IPCGGraphExecutionSourceProvider::~IPCGGraphExecutionSourceProvider()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-581151"></a>

## IPCGGraphExecutionSourceProvider::GatherExecutionSources

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 33 · prototype

```
TArray<FPCGGraphExecutionSourceDescriptor> IPCGGraphExecutionSourceProvider::GatherExecutionSources() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581152"></a>

## IPCGGraphExecutionSourceProvider::BroadcastExecutionSourcesChanged

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 35 · prototype

```
void IPCGGraphExecutionSourceProvider::BroadcastExecutionSourcesChanged()
```

[Разбор связанной реализации](symbols-0572.md#sym-571018)

<a id="sym-581153"></a>

## FPCGGraphExecutionRegistry::GatherExecutionSources

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 48 · prototype

```
TArray<FPCGGraphExecutionSourceDescriptor> FPCGGraphExecutionRegistry::GatherExecutionSources() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571019)

<a id="sym-581154"></a>

## FPCGGraphExecutionRegistry::Shutdown

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 49 · prototype

```
void FPCGGraphExecutionRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0572.md#sym-571020)

<a id="sym-581155"></a>

## FPCGGraphExecutionRegistry::RegisterExecutionSourceProvider

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 51 · prototype

```
FPCGGraphExecutionSourceProviderHandle FPCGGraphExecutionRegistry::RegisterExecutionSourceProvider(TSharedRef<IPCGGraphExecutionSourceProvider> Provider)
```

[Разбор связанной реализации](symbols-0572.md#sym-571021)

<a id="sym-581156"></a>

## FPCGGraphExecutionRegistry::UnregisterExecutionSourceProvider

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 52 · prototype

```
void FPCGGraphExecutionRegistry::UnregisterExecutionSourceProvider(FPCGGraphExecutionSourceProviderHandle Handle)
```

[Разбор связанной реализации](symbols-0572.md#sym-571022)

<a id="sym-581157"></a>

## FPCGGraphExecutionRegistry::OnGraphExecutionSourcesChanged

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 54 · function

```
FPCGGraphExecutionSourcesChanged & FPCGGraphExecutionRegistry::OnGraphExecutionSourcesChanged()
```

Границы Ctags · строки 54–54

```
54 Возвращает GraphExecutionSourcesChanged
```

<a id="sym-581158"></a>

## FPCGGraphExecutionRegistry::BroadcastGraphExecutionSourcesChanged

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionRegistry.h, строка 56 · function

```
void FPCGGraphExecutionRegistry::BroadcastGraphExecutionSourcesChanged()
```

Передаёт управление GraphExecutionSourcesChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает GraphExecutionSourcesChanged.Broadcast()
```

<a id="sym-581159"></a>

## IPCGGraphExecutionState::~IPCGGraphExecutionState

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 69 · prototype

```
IPCGGraphExecutionState::~IPCGGraphExecutionState()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-581160"></a>

## IPCGGraphExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 72 · prototype

```
UPCGData * IPCGGraphExecutionState::GetSelfData() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581161"></a>

## IPCGGraphExecutionState::GetSeed

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 75 · prototype

```
int32 IPCGGraphExecutionState::GetSeed() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581162"></a>

## IPCGGraphExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 78 · prototype

```
FString IPCGGraphExecutionState::GetDebugName() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581163"></a>

## IPCGGraphExecutionState::GetWorld

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 81 · prototype

```
UWorld * IPCGGraphExecutionState::GetWorld() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581164"></a>

## IPCGGraphExecutionState::GetTarget

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 84 · function

```
UObject * IPCGGraphExecutionState::GetTarget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–84

```
84 Возвращает nullptr
```

<a id="sym-581165"></a>

## IPCGGraphExecutionState::GetTypedTarget

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 87 · function

```
TargetType * IPCGGraphExecutionState::GetTypedTarget() const
```

AST · строки 87–90

```
89 Возвращает Cast<TargetType>(GetTarget())
```

<a id="sym-581166"></a>

## IPCGGraphExecutionState::IsActive

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 93 · function

```
bool IPCGGraphExecutionState::IsActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-581167"></a>

## IPCGGraphExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 96 · prototype

```
bool IPCGGraphExecutionState::HasAuthority() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581168"></a>

## IPCGGraphExecutionState::GetTransform

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 99 · prototype

```
FTransform IPCGGraphExecutionState::GetTransform() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581169"></a>

## IPCGGraphExecutionState::GetOriginalTransform

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 102 · function

```
FTransform IPCGGraphExecutionState::GetOriginalTransform() const
```

Возвращает результат GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает GetTransform()
```

<a id="sym-581170"></a>

## IPCGGraphExecutionState::GetBounds

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 105 · prototype

```
FBox IPCGGraphExecutionState::GetBounds() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581171"></a>

## IPCGGraphExecutionState::GetOriginalBounds

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 108 · function

```
FBox IPCGGraphExecutionState::GetOriginalBounds() const
```

Возвращает результат GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает GetBounds()
```

<a id="sym-581172"></a>

## IPCGGraphExecutionState::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 111 · function

```
FBox IPCGGraphExecutionState::GetLocalSpaceBounds() const
```

AST · строки 111–111

```
111 Возвращает GetBounds().InverseTransformBy(GetTransform())
```

<a id="sym-581173"></a>

## IPCGGraphExecutionState::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 114 · function

```
FBox IPCGGraphExecutionState::GetOriginalLocalSpaceBounds() const
```

Возвращает результат GetLocalSpaceBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает GetLocalSpaceBounds()
```

<a id="sym-581174"></a>

## IPCGGraphExecutionState::GetTotalBounds

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 117 · function

```
FBox IPCGGraphExecutionState::GetTotalBounds() const
```

Возвращает результат GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает GetBounds()
```

<a id="sym-581175"></a>

## IPCGGraphExecutionState::GetGraph

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 120 · prototype

```
UPCGGraph * IPCGGraphExecutionState::GetGraph() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581176"></a>

## IPCGGraphExecutionState::GetGraphInstance

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 123 · prototype

```
UPCGGraphInstance * IPCGGraphExecutionState::GetGraphInstance() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581177"></a>

## IPCGGraphExecutionState::Cancel

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 126 · prototype

```
void IPCGGraphExecutionState::Cancel()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581178"></a>

## IPCGGraphExecutionState::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 129 · prototype

```
void IPCGGraphExecutionState::OnGraphExecutionAborted(bool bQuiet=false,bool bCleanupUnusedResources=true)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581179"></a>

## IPCGGraphExecutionState::IsGenerating

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 132 · prototype

```
bool IPCGGraphExecutionState::IsGenerating() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581180"></a>

## IPCGGraphExecutionState::IsGenerated

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 135 · function

```
bool IPCGGraphExecutionState::IsGenerated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-581181"></a>

## IPCGGraphExecutionState::GetGeneratedBounds

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 138 · function

```
FBox IPCGGraphExecutionState::GetGeneratedBounds() const
```

Возвращает результат FBox с аргументами EForceInit::ForceInit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-581182"></a>

## IPCGGraphExecutionState::GetGenerationTaskId

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 141 · function

```
FPCGTaskId IPCGGraphExecutionState::GetGenerationTaskId() const
```

AST · строки 141–141

```
141 Возвращает InvalidPCGTaskId
```

<a id="sym-581183"></a>

## IPCGGraphExecutionState::Generate

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 144 · function

```
FPCGTaskId IPCGGraphExecutionState::Generate(const FGenerateParams & InGenerateParams)
```

AST · строки 144–144

```
144 Возвращает InvalidPCGTaskId
```

<a id="sym-581184"></a>

## IPCGGraphExecutionState::Generate

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 145 · function

```
FPCGTaskId IPCGGraphExecutionState::Generate()
```

AST · строки 145–145

```
145 Возвращает Generate(FGenerateParams())
```

<a id="sym-581185"></a>

## IPCGGraphExecutionState::GenerateLocalGetTaskId

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 148 · function

```
FPCGTaskId IPCGGraphExecutionState::GenerateLocalGetTaskId(EPCGHiGenGrid Grid=EPCGHiGenGrid::Uninitialized)
```

AST · строки 148–148

```
148 Возвращает InvalidPCGTaskId
```

<a id="sym-581186"></a>

## IPCGGraphExecutionState::Cleanup

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 151 · function

```
FPCGTaskId IPCGGraphExecutionState::Cleanup(const FCleanupParams & InCleanupParams)
```

AST · строки 151–151

```
151 Возвращает InvalidPCGTaskId
```

<a id="sym-581187"></a>

## IPCGGraphExecutionState::Cleanup

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 152 · function

```
FPCGTaskId IPCGGraphExecutionState::Cleanup()
```

AST · строки 152–152

```
152 Возвращает Cleanup(FCleanupParams())
```

<a id="sym-581188"></a>

## IPCGGraphExecutionState::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 155 · function

```
void IPCGGraphExecutionState::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData) const
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-581189"></a>

## IPCGGraphExecutionState::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 158 · function

```
const FPCGDataCollection * IPCGGraphExecutionState::RetrieveOutputDataForPin(const FString & InResourceKey) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 158–158

```
158 Возвращает nullptr
```

<a id="sym-581190"></a>

## IPCGGraphExecutionState::AddToManagedResources

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 161 · prototype

```
void IPCGGraphExecutionState::AddToManagedResources(UPCGManagedResource * InResource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571024)

<a id="sym-581191"></a>

## IPCGGraphExecutionState::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 163 · function

```
FPCGManagedResourceContainer * IPCGGraphExecutionState::GetManagedResourceContainer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 163–163

```
163 Возвращает nullptr
```

<a id="sym-581192"></a>

## IPCGGraphExecutionState::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 164 · function

```
FTransactionallySafeCriticalSection * IPCGGraphExecutionState::GetManagedResourceContainerLock()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 164–164

```
164 Возвращает nullptr
```

<a id="sym-581193"></a>

## IPCGGraphExecutionState::OnManagedResourceAdded

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 166 · function

```
void IPCGGraphExecutionState::OnManagedResourceAdded(UPCGManagedResource * InResource)
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-581194"></a>

## IPCGGraphExecutionState::GetSubsystem

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 169 · prototype

```
IPCGBaseSubsystem * IPCGGraphExecutionState::GetSubsystem() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571025)

Комментарий исходника

```
Returns the subsystem associated with this source. By default, it will return the UPCGSubsystem if the source has a world, otherwise, the EditorSubsystem (in editor only, obviously).
```

<a id="sym-581195"></a>

## IPCGGraphExecutionState::ExecutePreGraph

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 172 · function

```
void IPCGGraphExecutionState::ExecutePreGraph(FPCGContext * InContext)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-581196"></a>

## IPCGGraphExecutionState::GetSourceDataContainer

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 175 · function

```
FPCGSourceDataContainer * IPCGGraphExecutionState::GetSourceDataContainer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 175–175

```
175 Возвращает nullptr
```

<a id="sym-581197"></a>

## IPCGGraphExecutionState::GetSourceDataContainer

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 178 · function

```
const FPCGSourceDataContainer * IPCGGraphExecutionState::GetSourceDataContainer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 178–178

```
178 Возвращает nullptr
```

<a id="sym-581198"></a>

## IPCGGraphExecutionState::IsCacheEnabled

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 181 · function

```
bool IPCGGraphExecutionState::IsCacheEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–181

```
181 Возвращает true
```

<a id="sym-581199"></a>

## IPCGGraphExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 185 · prototype

```
const PCGUtils::FExtraCapture & IPCGGraphExecutionState::GetExtraCapture() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571029)

Комментарий исходника

```
Returns the FExtraCapture object for this ExecutionState
```

<a id="sym-581200"></a>

## IPCGGraphExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 186 · prototype

```
PCGUtils::FExtraCapture & IPCGGraphExecutionState::GetExtraCapture()
```

[Разбор связанной реализации](symbols-0572.md#sym-571030)

<a id="sym-581201"></a>

## IPCGGraphExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 189 · prototype

```
const FPCGGraphExecutionInspection & IPCGGraphExecutionState::GetInspection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571031)

Комментарий исходника

```
Returns the FPCGGraphExecutionInspection object for this ExecutionState
```

<a id="sym-581202"></a>

## IPCGGraphExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 190 · prototype

```
FPCGGraphExecutionInspection & IPCGGraphExecutionState::GetInspection()
```

[Разбор связанной реализации](symbols-0572.md#sym-571032)

<a id="sym-581203"></a>

## IPCGGraphExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 193 · prototype

```
const PCGUtils::FExtraCapture & IPCGGraphExecutionState::GetExtraCapture() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571029)

<a id="sym-581204"></a>

## IPCGGraphExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 194 · prototype

```
PCGUtils::FExtraCapture & IPCGGraphExecutionState::GetExtraCapture()
```

[Разбор связанной реализации](symbols-0572.md#sym-571030)

<a id="sym-581205"></a>

## IPCGGraphExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 196 · prototype

```
const FPCGGraphExecutionInspection & IPCGGraphExecutionState::GetInspection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571031)

<a id="sym-581206"></a>

## IPCGGraphExecutionState::GetInspection

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 197 · prototype

```
FPCGGraphExecutionInspection & IPCGGraphExecutionState::GetInspection()
```

[Разбор связанной реализации](symbols-0572.md#sym-571032)

<a id="sym-581207"></a>

## IPCGGraphExecutionState::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 203 · prototype

```
FPCGDynamicTrackingPriority IPCGGraphExecutionState::GetDynamicTrackingPriority() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571028)

Комментарий исходника

```
Get an execution priority
```

<a id="sym-581208"></a>

## IPCGGraphExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 206 · prototype

```
void IPCGGraphExecutionState::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581209"></a>

## IPCGGraphExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 209 · prototype

```
void IPCGGraphExecutionState::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581210"></a>

## IPCGGraphExecutionState::GatherTrackingKeys

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 212 · function

```
TArray<FPCGSelectionKey> IPCGGraphExecutionState::GatherTrackingKeys() const
```

AST · строки 212–212

```
212 Возвращает {}
```

<a id="sym-581211"></a>

## IPCGGraphExecutionState::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 215 · function

```
bool IPCGGraphExecutionState::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–215

```
215 Возвращает false
```

<a id="sym-581212"></a>

## IPCGGraphExecutionState::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 218 · function

```
void IPCGGraphExecutionState::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-581213"></a>

## IPCGGraphExecutionState::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 221 · function

```
void IPCGGraphExecutionState::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceDynamicTrackingKeys)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-581214"></a>

## IPCGGraphExecutionState::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 224 · function

```
void IPCGGraphExecutionState::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & LocalSourceCurrentExecutionTrackingSettings)
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-581215"></a>

## IPCGGraphExecutionState::IsRefreshInProgress

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 227 · prototype

```
bool IPCGGraphExecutionState::IsRefreshInProgress() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581216"></a>

## IPCGGraphExecutionState::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 230 · function

```
bool IPCGGraphExecutionState::WasGeneratedThisSession() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-581217"></a>

## IPCGGraphExecutionState::UseTransactions

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 233 · function

```
bool IPCGGraphExecutionState::UseTransactions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-581218"></a>

## IPCGGraphExecutionState::GetOriginalSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 237 · prototype

```
IPCGGraphExecutionSource * IPCGGraphExecutionState::GetOriginalSource() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581219"></a>

## IPCGGraphExecutionState::GetLocalSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 240 · function

```
IPCGGraphExecutionSource * IPCGGraphExecutionState::GetLocalSource(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 240–240

```
240 Возвращает nullptr
```

<a id="sym-581220"></a>

## IPCGGraphExecutionState::IsPartitioned

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 243 · function

```
bool IPCGGraphExecutionState::IsPartitioned() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 243–243

```
243 Возвращает false
```

<a id="sym-581221"></a>

## IPCGGraphExecutionState::IsLocalSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 246 · function

```
bool IPCGGraphExecutionState::IsLocalSource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–246

```
246 Возвращает false
```

<a id="sym-581222"></a>

## IPCGGraphExecutionState::Use2DGrid

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 249 · function

```
bool IPCGGraphExecutionState::Use2DGrid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–249

```
249 Возвращает false
```

<a id="sym-581223"></a>

## IPCGGraphExecutionState::GetGridDescriptor

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 252 · prototype

```
FPCGGridDescriptor IPCGGraphExecutionState::GetGridDescriptor(uint32 InGridSize) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571026)

Комментарий исходника

```
Returns a GridDescriptor based on this execution source for the specified grid size.
```

<a id="sym-581224"></a>

## IPCGGraphExecutionState::GetGenerationGridSize

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 255 · function

```
uint32 IPCGGraphExecutionState::GetGenerationGridSize() const
```

Возвращает результат PCGHiGenGrid::UninitializedGridSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает PCGHiGenGrid::UninitializedGridSize()
```

<a id="sym-581225"></a>

## IPCGGraphExecutionState::GetGenerationGridCoords

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 258 · function

```
FIntVector IPCGGraphExecutionState::GetGenerationGridCoords() const
```

AST · строки 258–258

```
258 Возвращает FIntVector::ZeroValue
```

<a id="sym-581226"></a>

## IPCGGraphExecutionState::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 262 · function

```
bool IPCGGraphExecutionState::IsManagedByRuntimeGenSystem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–262

```
262 Возвращает false
```

<a id="sym-581227"></a>

## IPCGGraphExecutionState::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 265 · function

```
const UPCGSchedulingPolicyBase * IPCGGraphExecutionState::GetRuntimeGenSchedulingPolicy() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 265–265

```
265 Возвращает nullptr
```

<a id="sym-581228"></a>

## IPCGGraphExecutionState::GetGenerationRadii

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 268 · prototype

```
const FPCGRuntimeGenerationRadii & IPCGGraphExecutionState::GetGenerationRadii() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571027)

Комментарий исходника

```
Gets the radii inside of which this execution source will be generated when using runtime generation.
```

<a id="sym-581229"></a>

## IPCGGraphExecutionState::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 271 · function

```
double IPCGGraphExecutionState::GetGenerationRadiusFromGrid(uint32 InGrid) const
```

AST · строки 271–271

```
271 Возвращает 0.0f
```

<a id="sym-581230"></a>

## IPCGGraphExecutionState::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 274 · function

```
double IPCGGraphExecutionState::GetCleanupRadiusFromGrid(uint32 InGrid) const
```

AST · строки 274–274

```
274 Возвращает 0.0f
```

<a id="sym-581231"></a>

## IPCGGraphExecutionState::IsInPreviewMode

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 277 · function

```
bool IPCGGraphExecutionState::IsInPreviewMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 277–277

```
277 Возвращает false
```

<a id="sym-581232"></a>

## IPCGGraphExecutionSource::GetExecutionState

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 298 · prototype

```
IPCGGraphExecutionState & IPCGGraphExecutionSource::GetExecutionState()
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581233"></a>

## IPCGGraphExecutionSource::GetExecutionState

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 299 · prototype

```
const IPCGGraphExecutionState & IPCGGraphExecutionSource::GetExecutionState() const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-581234"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 307 · prototype

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource()
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-581235"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 308 · prototype

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(const TSoftObjectPtr<UObject> & InSoftObjectPtr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571034)

<a id="sym-581236"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 309 · prototype

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(IPCGGraphExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571035)

<a id="sym-581237"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 310 · prototype

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(const IPCGGraphExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571036)

<a id="sym-581238"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 313 · prototype

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(const FPCGSoftGraphExecutionSource & Other)
```

[Разбор связанной реализации](symbols-0572.md#sym-571037)

Комментарий исходника

```
Need the copy/move constructor/assignment because of the lock.
```

<a id="sym-581239"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 314 · prototype

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(FPCGSoftGraphExecutionSource && Other)
```

[Разбор связанной реализации](symbols-0572.md#sym-571038)

<a id="sym-581240"></a>

## FPCGSoftGraphExecutionSource::operator =

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 315 · prototype

```
FPCGSoftGraphExecutionSource & FPCGSoftGraphExecutionSource::operator =(const FPCGSoftGraphExecutionSource & Other)
```

[Разбор связанной реализации](symbols-0572.md#sym-571039)

<a id="sym-581241"></a>

## FPCGSoftGraphExecutionSource::operator =

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 316 · prototype

```
FPCGSoftGraphExecutionSource & FPCGSoftGraphExecutionSource::operator =(FPCGSoftGraphExecutionSource && Other)
```

[Разбор связанной реализации](symbols-0572.md#sym-571040)

<a id="sym-581242"></a>

## FPCGSoftGraphExecutionSource::operator =

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 319 · prototype

```
FPCGSoftGraphExecutionSource & FPCGSoftGraphExecutionSource::operator =(const IPCGGraphExecutionSource * InSource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571041)

Комментарий исходника

```
Can assign an execution source. Will reset the cached weak pointer.
```

<a id="sym-581243"></a>

## FPCGSoftGraphExecutionSource::Get

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 322 · prototype

```
IPCGGraphExecutionSource * FPCGSoftGraphExecutionSource::Get() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571042)

Комментарий исходника

```
De-reference the weak pointer if it is valid, otherwise will resolve the soft pointer and update the cached weak. Threadsafe.
```

<a id="sym-581244"></a>

## FPCGSoftGraphExecutionSource::GetObject

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 325 · prototype

```
UObject * FPCGSoftGraphExecutionSource::GetObject() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571043)

Комментарий исходника

```
Resolve the soft pointer as a UObject.
```

<a id="sym-581245"></a>

## FPCGSoftGraphExecutionSource::Reset

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 328 · prototype

```
void FPCGSoftGraphExecutionSource::Reset()
```

[Разбор связанной реализации](symbols-0572.md#sym-571044)

Комментарий исходника

```
Reset the soft pointer to null and invalidate the cached weak.
```

<a id="sym-581246"></a>

## FPCGSoftGraphExecutionSource::IsValid

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 330 · function

```
bool FPCGSoftGraphExecutionSource::IsValid() const
```

AST · строки 330–330

```
330 Возвращает Get() != nullptr
```

<a id="sym-581247"></a>

## FPCGSoftGraphExecutionSource::operator ->

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 332 · function

```
IPCGGraphExecutionSource * FPCGSoftGraphExecutionSource::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает Get()
```

<a id="sym-581248"></a>

## FPCGSoftGraphExecutionSource::operator ==

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 334 · prototype

```
bool FPCGSoftGraphExecutionSource::operator ==(const FPCGSoftGraphExecutionSource & Other) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571045)

<a id="sym-581249"></a>

## PCG::Transaction::CreateAnnotation

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 351 · prototype

```
TSharedPtr<ITransactionObjectAnnotation> PCG::Transaction::CreateAnnotation()
```

[Разбор связанной реализации](symbols-0572.md#sym-571052)

Комментарий исходника

```
Populated by Serialize on undo.
```

<a id="sym-581250"></a>

## PCG::Transaction::CreateAnnotation

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 354 · prototype

```
TSharedPtr<ITransactionObjectAnnotation> PCG::Transaction::CreateAnnotation(const IPCGGraphExecutionSource & Source)
```

[Разбор связанной реализации](symbols-0572.md#sym-571053)

Комментарий исходника

```
Snapshots for transactional undo/redo. Returns nullptr if Source has no container.
```

<a id="sym-581251"></a>

## PCG::Transaction::RestoreFromAnnotation

Plugins/PCG/Source/PCG/Public/PCGGraphExecutionStateInterface.h, строка 357 · prototype

```
void PCG::Transaction::RestoreFromAnnotation(IPCGGraphExecutionSource & Source,const TSharedPtr<ITransactionObjectAnnotation> & Annotation)
```

[Разбор связанной реализации](symbols-0572.md#sym-571054)

Комментарий исходника

```
Restores Annotation's snapshot directly into the Source's container.  No-op if either is missing.
```

<a id="sym-581252"></a>

## FPCGInputOutputElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 22 · prototype

```
bool FPCGInputOutputElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571058)

<a id="sym-581253"></a>

## FPCGInputOutputElement::IsCacheable

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 23 · function

```
bool FPCGInputOutputElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-581254"></a>

## FPCGInputOutputElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 24 · prototype

```
bool FPCGInputOutputElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571059)

<a id="sym-581255"></a>

## FPCGInputOutputElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 25 · function

```
bool FPCGInputOutputElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-581256"></a>

## UPCGGraphInputOutputSettings::PostLoad

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 39 · prototype

```
void UPCGGraphInputOutputSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571060)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581257"></a>

## UPCGGraphInputOutputSettings::DefaultInputPinProperties

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 43 · prototype

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::DefaultInputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571067)

Комментарий исходника

```
~Begin UPCGSettings interface
```

<a id="sym-581258"></a>

## UPCGGraphInputOutputSettings::DefaultOutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 44 · prototype

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::DefaultOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571068)

<a id="sym-581259"></a>

## UPCGGraphInputOutputSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 47 · function

```
FName UPCGGraphInputOutputSettings::GetDefaultNodeName() const
```

AST · строки 47–47

```
47 Возвращает bIsInput ? FName(TEXT("InputNode")) : FName(TEXT("OutputNode"))
```

<a id="sym-581260"></a>

## UPCGGraphInputOutputSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 48 · function

```
FText UPCGGraphInputOutputSettings::GetDefaultNodeTitle() const
```

AST · строки 48–48

```
48 Возвращает bIsInput ? NSLOCTEXT("PCGGraphInputOutputSettings", "InputNodeTitle", "Input Node") : NSLOCTEXT("PCGGraphInputOutputSettings", "OutputNodeTitle", "Output Node")
```

<a id="sym-581261"></a>

## UPCGGraphInputOutputSettings::GetType

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 49 · function

```
EPCGSettingsType UPCGGraphInputOutputSettings::GetType() const
```

AST · строки 49–49

```
49 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-581262"></a>

## UPCGGraphInputOutputSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 50 · prototype

```
void UPCGGraphInputOutputSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0572.md#sym-571063)

<a id="sym-581263"></a>

## UPCGGraphInputOutputSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 51 · function

```
bool UPCGGraphInputOutputSettings::CanUserEditTitle() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-581264"></a>

## UPCGGraphInputOutputSettings::CreateElement

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 55 · function

```
FPCGElementPtr UPCGGraphInputOutputSettings::CreateElement() const
```

AST · строки 55–55

```
55 Возвращает MakeShared<FPCGInputOutputElement>()
```

<a id="sym-581265"></a>

## UPCGGraphInputOutputSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 56 · prototype

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571072)

<a id="sym-581266"></a>

## UPCGGraphInputOutputSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 57 · prototype

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571073)

<a id="sym-581267"></a>

## UPCGGraphInputOutputSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 58 · function

```
bool UPCGGraphInputOutputSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-581268"></a>

## UPCGGraphInputOutputSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 61 · prototype

```
void UPCGGraphInputOutputSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571070)

<a id="sym-581269"></a>

## UPCGGraphInputOutputSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 62 · prototype

```
EPCGChangeType UPCGGraphInputOutputSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571071)

<a id="sym-581270"></a>

## UPCGGraphInputOutputSettings::IsInput

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 70 · function

```
bool UPCGGraphInputOutputSettings::IsInput() const
```

AST · строки 70–70

```
70 Возвращает bIsInput
```

<a id="sym-581271"></a>

## UPCGGraphInputOutputSettings::SetInput

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 71 · prototype

```
void UPCGGraphInputOutputSettings::SetInput(bool bInIsInput)
```

[Разбор связанной реализации](symbols-0572.md#sym-571061)

<a id="sym-581272"></a>

## UPCGGraphInputOutputSettings::AddPin

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 76 · prototype

```
const FPCGPinProperties & UPCGGraphInputOutputSettings::AddPin(const FPCGPinProperties & NewCustomPinProperties)
```

[Разбор связанной реализации](symbols-0572.md#sym-571069)

Комментарий исходника

```
Add a new custom pin
Note that you should use the return value of this function, since it can be different from
the one passed as argument. It will change if its label collides with existing pins.
```

<a id="sym-581273"></a>

## UPCGGraphInputOutputSettings::SupportsComposition

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 80 · function

```
bool UPCGGraphInputOutputSettings::SupportsComposition()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-581274"></a>

## UPCGGraphInputOutputSettings::DefaultPinProperties

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 84 · prototype

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::DefaultPinProperties(bool bInvisiblePin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571065)

<a id="sym-581275"></a>

## UPCGGraphInputOutputSettings::FixPinProperties

Plugins/PCG/Source/PCG/Public/PCGInputOutputSettings.h, строка 85 · prototype

```
void UPCGGraphInputOutputSettings::FixPinProperties()
```

[Разбор связанной реализации](symbols-0572.md#sym-571074)

<a id="sym-581276"></a>

## FPCGMoveResourceParams::GetTemplateClass

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 48 · function

```
TSubclassOf<ObjectType> FPCGMoveResourceParams::GetTemplateClass() const
```

AST · строки 48–58

```
50 Если (TemplateTargetClass && TemplateTargetClass->IsChildOf(ObjectType::StaticClass()))
52   Возвращает TSubclassOf<ObjectType>(TemplateTargetClass)
54 Иначе
56   Возвращает nullptr
```

<a id="sym-581277"></a>

## FPCGMoveResourceParams::GetTarget

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 61 · function

```
ObjectType * FPCGMoveResourceParams::GetTarget() const
```

AST · строки 61–64

```
63 Возвращает Cast<ObjectType>(Target)
```

<a id="sym-581278"></a>

## FPCGMoveResourceParams::GetExpectedPreviousOwner

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 67 · function

```
const ObjectType * FPCGMoveResourceParams::GetExpectedPreviousOwner() const
```

AST · строки 67–70

```
69 Возвращает Cast<ObjectType>(ExpectedPreviousOwner)
```

<a id="sym-581279"></a>

## FPCGMoveResourceParams::Accepts

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 72 · prototype

```
bool FPCGMoveResourceParams::Accepts(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571075)

<a id="sym-581280"></a>

## FPCGMoveResourceParams::Accepts

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 73 · prototype

```
bool FPCGMoveResourceParams::Accepts(const FPCGTaggedData & InData) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571078)

<a id="sym-581281"></a>

## UPCGManagedResource::PostApplyToComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 89 · prototype

```
UE_API void UPCGManagedResource::PostApplyToComponent()
```

[Разбор связанной реализации](symbols-0572.md#sym-571080)

Комментарий исходника

```
Called when after a PCG component is applied to (such as after a RerunConstructionScript)
```

<a id="sym-581282"></a>

## UPCGManagedResource::Release

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 92 · prototype

```
UE_API bool UPCGManagedResource::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571081)

Комментарий исходника

```
Releases/Mark Unused the resource depending on the bHardRelease flag. Returns true if resource can be removed from the PCG component
```

<a id="sym-581283"></a>

## UPCGManagedResource::ReleaseIfUnused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 94 · prototype

```
UE_API bool UPCGManagedResource::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571082)

Комментарий исходника

```
Releases resource if empty or unused. Returns true if the resource can be removed from the PCG component
```

<a id="sym-581284"></a>

## UPCGManagedResource::CanBeUsed

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 97 · prototype

```
UE_API bool UPCGManagedResource::CanBeUsed() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571083)

Комментарий исходника

```
Returns whether a resource can be used - generally true except for resources marked as transient (from loading)
```

<a id="sym-581285"></a>

## UPCGManagedResource::ReleaseOnTeardown

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 100 · function

```
bool UPCGManagedResource::ReleaseOnTeardown() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-581286"></a>

## UPCGManagedResource::MarkAsUsed

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 103 · prototype

```
UE_API void UPCGManagedResource::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0572.md#sym-571084)

Комментарий исходника

```
Marks the resources as being kept and changed through generation
```

<a id="sym-581287"></a>

## UPCGManagedResource::MarkAsReused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 105 · function

```
void UPCGManagedResource::MarkAsReused()
```

Выполняет присваивание bIsMarkedUnused из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в bIsMarkedUnused значение false
```

<a id="sym-581288"></a>

## UPCGManagedResource::IsMarkedUnused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 106 · function

```
bool UPCGManagedResource::IsMarkedUnused() const
```

AST · строки 106–106

```
106 Возвращает bIsMarkedUnused
```

<a id="sym-581289"></a>

## UPCGManagedResource::MoveResource

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 109 · prototype

```
UE_API bool UPCGManagedResource::MoveResource(const FPCGMoveResourceParams & Params)
```

[Разбор связанной реализации](symbols-0572.md#sym-571088)

Комментарий исходника

```
Moves a part or the full resource contents to another target as dictated by the params. Returns true if it has succeeded.
```

<a id="sym-581290"></a>

## UPCGManagedResource::DebugForcePurgeAllResourcesOnGenerate

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 111 · prototype

```
UE_API bool UPCGManagedResource::DebugForcePurgeAllResourcesOnGenerate()
```

[Разбор связанной реализации](symbols-0572.md#sym-571085)

<a id="sym-581291"></a>

## UPCGManagedResource::GetCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 113 · function

```
const FPCGCrc & UPCGManagedResource::GetCrc() const
```

Границы Ctags · строки 113–113

```
113 Возвращает Crc
```

<a id="sym-581292"></a>

## UPCGManagedResource::SetCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 114 · function

```
void UPCGManagedResource::SetCrc(const FPCGCrc & InCrc)
```

Выполняет присваивание Crc из InCrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в Crc значение InCrc
```

<a id="sym-581293"></a>

## UPCGManagedResource::IsManaging

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 117 · function

```
bool UPCGManagedResource::IsManaging(const UObject * InObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-581294"></a>

## UPCGManagedResource::ChangeTransientState

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 120 · prototype

```
UE_API void UPCGManagedResource::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

[Разбор связанной реализации](symbols-0572.md#sym-571086)

<a id="sym-581295"></a>

## UPCGManagedResource::MarkTransientOnLoad

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 121 · function

```
void UPCGManagedResource::MarkTransientOnLoad()
```

Выполняет присваивание bMarkedTransientOnLoad из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в bMarkedTransientOnLoad значение true
```

<a id="sym-581296"></a>

## UPCGManagedResource::IsMarkedTransientOnLoad

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 123 · function

```
bool UPCGManagedResource::IsMarkedTransientOnLoad() const
```

AST · строки 123–123

```
123 Возвращает bMarkedTransientOnLoad
```

<a id="sym-581297"></a>

## UPCGManagedResource::IsPreview

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 125 · function

```
bool UPCGManagedResource::IsPreview() const
```

AST · строки 125–125

```
125 Возвращает bIsPreview
```

<a id="sym-581298"></a>

## UPCGManagedResource::SetIsPreview

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 126 · function

```
void UPCGManagedResource::SetIsPreview(bool bInIsPreview)
```

Выполняет присваивание bIsPreview из bInIsPreview. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в bIsPreview значение bInIsPreview
```

<a id="sym-581299"></a>

## UPCGManagedResource::MoveResourceToNewActor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 152 · function

```
bool UPCGManagedResource::MoveResourceToNewActor(AActor * NewActor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-581300"></a>

## UPCGManagedResource::MoveResourceToNewActor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 155 · prototype

```
UE_API bool UPCGManagedResource::MoveResourceToNewActor(AActor * NewActor,const AActor * ExpectedPreviousOwner)
```

[Разбор связанной реализации](symbols-0572.md#sym-571087)

<a id="sym-581301"></a>

## FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 160 · prototype

```
FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope()
```

[Разбор связанной реализации](symbols-0572.md#sym-571089)

<a id="sym-581302"></a>

## FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 161 · prototype

```
FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope(bool bInShouldLoadActors)
```

[Разбор связанной реализации](symbols-0572.md#sym-571090)

<a id="sym-581303"></a>

## FPCGManagedActorLoadingScope::~FPCGManagedActorLoadingScope

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 162 · prototype

```
FPCGManagedActorLoadingScope::~FPCGManagedActorLoadingScope()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-581304"></a>

## FPCGManagedActorLoadingScope::AddResources

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 164 · prototype

```
void FPCGManagedActorLoadingScope::AddResources(IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & InManagedResources)
```

[Разбор связанной реализации](symbols-0572.md#sym-571091)

<a id="sym-581305"></a>

## UPCGManagedActors::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 179 · prototype

```
UE_API void UPCGManagedActors::PostEditImport()
```

[Разбор связанной реализации](symbols-0572.md#sym-571092)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581306"></a>

## UPCGManagedActors::PostLoad

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 180 · prototype

```
UE_API void UPCGManagedActors::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571093)

<a id="sym-581307"></a>

## UPCGManagedActors::Release

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 184 · prototype

```
UE_API bool UPCGManagedActors::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571094)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-581308"></a>

## UPCGManagedActors::ReleaseIfUnused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 185 · prototype

```
UE_API bool UPCGManagedActors::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571095)

<a id="sym-581309"></a>

## UPCGManagedActors::MoveResource

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 186 · prototype

```
UE_API bool UPCGManagedActors::MoveResource(const FPCGMoveResourceParams & Params)
```

[Разбор связанной реализации](symbols-0572.md#sym-571097)

<a id="sym-581310"></a>

## UPCGManagedActors::MarkAsUsed

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 187 · prototype

```
UE_API void UPCGManagedActors::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0572.md#sym-571098)

<a id="sym-581311"></a>

## UPCGManagedActors::MarkAsReused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 188 · prototype

```
UE_API void UPCGManagedActors::MarkAsReused()
```

[Разбор связанной реализации](symbols-0572.md#sym-571099)

<a id="sym-581312"></a>

## UPCGManagedActors::IsManaging

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 190 · prototype

```
UE_API bool UPCGManagedActors::IsManaging(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571100)

<a id="sym-581313"></a>

## UPCGManagedActors::ChangeTransientState

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 193 · prototype

```
UE_API void UPCGManagedActors::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

[Разбор связанной реализации](symbols-0572.md#sym-571102)

<a id="sym-581314"></a>

## UPCGManagedActors::MoveResourceToNewActor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 197 · prototype

```
UE_API bool UPCGManagedActors::MoveResourceToNewActor(AActor * NewActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571096)

<a id="sym-581315"></a>

## UPCGManagedActors::GetConstGeneratedActors

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 200 · function

```
const TArray<TSoftObjectPtr<AActor>> & UPCGManagedActors::GetConstGeneratedActors() const
```

Границы Ctags · строки 200–200

```
200 Возвращает GeneratedActorsArray
```

<a id="sym-581316"></a>

## UPCGManagedActors::GetMutableGeneratedActors

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 201 · function

```
TArray<TSoftObjectPtr<AActor>> & UPCGManagedActors::GetMutableGeneratedActors()
```

Границы Ctags · строки 201–201

```
201 Возвращает GeneratedActorsArray
```

<a id="sym-581317"></a>

## UPCGManagedComponentBase::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 227 · prototype

```
UE_API void UPCGManagedComponentBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0572.md#sym-571104)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581318"></a>

## UPCGManagedComponentBase::MarkAsUsed

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 231 · prototype

```
UE_API void UPCGManagedComponentBase::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0572.md#sym-571122)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-581319"></a>

## UPCGManagedComponentBase::MarkAsReused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 232 · prototype

```
UE_API void UPCGManagedComponentBase::MarkAsReused()
```

[Разбор связанной реализации](symbols-0572.md#sym-571123)

<a id="sym-581320"></a>

## UPCGManagedComponentBase::MoveResource

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 233 · prototype

```
UE_API bool UPCGManagedComponentBase::MoveResource(const FPCGMoveResourceParams & Params)
```

[Разбор связанной реализации](symbols-0572.md#sym-571119)

<a id="sym-581321"></a>

## UPCGManagedComponentBase::IsManaging

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 234 · prototype

```
UE_API bool UPCGManagedComponentBase::IsManaging(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571120)

<a id="sym-581322"></a>

## UPCGManagedComponentBase::ChangeTransientState

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 237 · prototype

```
UE_API void UPCGManagedComponentBase::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

[Разбор связанной реализации](symbols-0572.md#sym-571128)

<a id="sym-581323"></a>

## UPCGManagedComponentBase::MoveResourceToNewActor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 241 · prototype

```
UE_API bool UPCGManagedComponentBase::MoveResourceToNewActor(AActor * NewActor,const AActor * ExpectedPreviousOwner)
```

[Разбор связанной реализации](symbols-0572.md#sym-571118)

<a id="sym-581324"></a>

## UPCGManagedComponentBase::HideComponents

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 247 · prototype

```
UE_API void UPCGManagedComponentBase::HideComponents()
```

[Разбор связанной реализации](symbols-0572.md#sym-571105)

Комментарий исходника

```
Hides the content of the component in a transient way (such as unregistering)
```

<a id="sym-581325"></a>

## UPCGManagedComponentBase::HideComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 248 · prototype

```
UE_API void UPCGManagedComponentBase::HideComponent(int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571106)

<a id="sym-581326"></a>

## UPCGManagedComponentBase::HideComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 249 · function

```
void UPCGManagedComponentBase::HideComponent()
```

Границы Ctags · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-581327"></a>

## UPCGManagedComponentBase::ForgetComponents

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 252 · prototype

```
UE_API void UPCGManagedComponentBase::ForgetComponents()
```

[Разбор связанной реализации](symbols-0572.md#sym-571109)

<a id="sym-581328"></a>

## UPCGManagedComponentBase::ForgetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 253 · prototype

```
UE_API void UPCGManagedComponentBase::ForgetComponent(int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571110)

<a id="sym-581329"></a>

## UPCGManagedComponentBase::ForgetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 254 · function

```
void UPCGManagedComponentBase::ForgetComponent()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-581330"></a>

## UPCGManagedComponentBase::ResetComponents

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 256 · prototype

```
UE_API void UPCGManagedComponentBase::ResetComponents()
```

[Разбор связанной реализации](symbols-0572.md#sym-571112)

<a id="sym-581331"></a>

## UPCGManagedComponentBase::ResetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 257 · prototype

```
UE_API void UPCGManagedComponentBase::ResetComponent(int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571113)

<a id="sym-581332"></a>

## UPCGManagedComponentBase::ResetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 258 · function

```
void UPCGManagedComponentBase::ResetComponent()
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 258–258

```
258 Вызывает check(0)
```

<a id="sym-581333"></a>

## UPCGManagedComponentBase::SupportsComponentReset

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 259 · function

```
bool UPCGManagedComponentBase::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 259–259

```
259 Возвращает false
```

<a id="sym-581334"></a>

## UPCGManagedComponentBase::GetComponentsArray

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 262 · prototype

```
TArrayView<TSoftObjectPtr<UActorComponent>> UPCGManagedComponentBase::GetComponentsArray()
```

Явное объявление · строки 262–262

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581335"></a>

## UPCGManagedComponentBase::GetComponentsCount

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 263 · prototype

```
int32 UPCGManagedComponentBase::GetComponentsCount() const
```

Явное объявление · строки 263–263

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581336"></a>

## UPCGManagedComponentBase::SetupGeneratedComponentFromBP

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 264 · prototype

```
UE_API void UPCGManagedComponentBase::SetupGeneratedComponentFromBP(TSoftObjectPtr<UActorComponent> InGeneratedComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571124)

<a id="sym-581337"></a>

## UPCGManagedComponent::Release

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 276 · prototype

```
UE_API bool UPCGManagedComponent::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571114)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-581338"></a>

## UPCGManagedComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 277 · prototype

```
UE_API bool UPCGManagedComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571116)

<a id="sym-581339"></a>

## UPCGManagedComponent::HideComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 283 · prototype

```
UE_API void UPCGManagedComponent::HideComponent()
```

[Разбор связанной реализации](symbols-0572.md#sym-571107)

Комментарий исходника

```
Hides the content of the component in a transient way (such as unregistering)
```

<a id="sym-581340"></a>

## UPCGManagedComponent::ForgetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 286 · function

```
void UPCGManagedComponent::ForgetComponent()
```

Передаёт управление GeneratedComponent.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–286

```
286 Вызывает GeneratedComponent.Reset()
```

<a id="sym-581341"></a>

## UPCGManagedComponent::GetComponentsArray

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 289 · function

```
TArrayView<TSoftObjectPtr<UActorComponent>> UPCGManagedComponent::GetComponentsArray()
```

AST · строки 289–289

```
289 Возвращает TArrayView<TSoftObjectPtr<UActorComponent>>(&GeneratedComponent, 1)
```

<a id="sym-581342"></a>

## UPCGManagedComponent::GetComponentsCount

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 290 · function

```
int32 UPCGManagedComponent::GetComponentsCount() const
```

AST · строки 290–290

```
290 Возвращает 1
```

<a id="sym-581343"></a>

## UPCGManagedComponent::SetGeneratedComponentFromBP

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 300 · prototype

```
UE_API void UPCGManagedComponent::SetGeneratedComponentFromBP(TSoftObjectPtr<UActorComponent> InGeneratedComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571125)

Комментарий исходника

```
When creating components from BP they will be tagged automatically as created from construction script, which makes them transient and isn't compatible with the PCG workflow.
```

<a id="sym-581344"></a>

## UPCGManagedComponentList::Release

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 312 · prototype

```
UE_API bool UPCGManagedComponentList::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571115)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-581345"></a>

## UPCGManagedComponentList::ReleaseIfUnused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 313 · prototype

```
UE_API bool UPCGManagedComponentList::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571117)

<a id="sym-581346"></a>

## UPCGManagedComponentList::HideComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 319 · prototype

```
UE_API void UPCGManagedComponentList::HideComponent(int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571108)

Комментарий исходника

```
Hides the content of the component in a transient way (such as unregistering)
```

<a id="sym-581347"></a>

## UPCGManagedComponentList::ForgetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 322 · prototype

```
UE_API void UPCGManagedComponentList::ForgetComponent(int32 ComponentIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571111)

<a id="sym-581348"></a>

## UPCGManagedComponentList::GetComponentsArray

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 325 · function

```
TArrayView<TSoftObjectPtr<UActorComponent>> UPCGManagedComponentList::GetComponentsArray()
```

AST · строки 325–325

```
325 Возвращает GeneratedComponents
```

<a id="sym-581349"></a>

## UPCGManagedComponentList::GetComponentsCount

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 326 · function

```
int32 UPCGManagedComponentList::GetComponentsCount() const
```

Возвращает результат GeneratedComponents.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает GeneratedComponents.Num()
```

<a id="sym-581350"></a>

## UPCGManagedComponentList::SetGeneratedComponentsFromBP

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 336 · prototype

```
UE_API void UPCGManagedComponentList::SetGeneratedComponentsFromBP(const TArray<TSoftObjectPtr<UActorComponent>> & InGeneratedComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571126)

Комментарий исходника

```
When creating components from BP they will be tagged automatically as created from construction script, which makes them transient and isn't compatible with the PCG workflow.
```

<a id="sym-581351"></a>

## UPCGManagedComponentDefaultList::AddGeneratedComponentsFromBP

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 347 · prototype

```
void UPCGManagedComponentDefaultList::AddGeneratedComponentsFromBP(const TArray<TSoftObjectPtr<UActorComponent>> & InGeneratedComponents)
```

[Разбор связанной реализации](symbols-0572.md#sym-571127)

<a id="sym-581352"></a>

## UPCGManagedISMComponent::PostLoad

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 357 · prototype

```
UE_API void UPCGManagedISMComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571130)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581353"></a>

## UPCGManagedISMComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 361 · prototype

```
UE_API bool UPCGManagedISMComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571132)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-581354"></a>

## UPCGManagedISMComponent::ResetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 365 · prototype

```
UE_API void UPCGManagedISMComponent::ResetComponent()
```

[Разбор связанной реализации](symbols-0572.md#sym-571133)

Комментарий исходника

```
~Begin UPCGManagedComponents interface
```

<a id="sym-581355"></a>

## UPCGManagedISMComponent::SupportsComponentReset

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 366 · function

```
bool UPCGManagedISMComponent::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 366–366

```
366 Возвращает true
```

<a id="sym-581356"></a>

## UPCGManagedISMComponent::MarkAsUsed

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 367 · prototype

```
UE_API void UPCGManagedISMComponent::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0572.md#sym-571134)

<a id="sym-581357"></a>

## UPCGManagedISMComponent::MarkAsReused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 368 · prototype

```
UE_API void UPCGManagedISMComponent::MarkAsReused()
```

[Разбор связанной реализации](symbols-0572.md#sym-571135)

<a id="sym-581358"></a>

## UPCGManagedISMComponent::GetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 371 · prototype

```
UE_API UInstancedStaticMeshComponent * UPCGManagedISMComponent::GetComponent() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571137)

<a id="sym-581359"></a>

## UPCGManagedISMComponent::SetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 372 · prototype

```
UE_API void UPCGManagedISMComponent::SetComponent(UInstancedStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571138)

<a id="sym-581360"></a>

## UPCGManagedISMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 374 · prototype

```
UE_API void UPCGManagedISMComponent::SetDescriptor(const FISMComponentDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571131)

<a id="sym-581361"></a>

## UPCGManagedISMComponent::GetDescriptor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 375 · function

```
const FISMComponentDescriptor & UPCGManagedISMComponent::GetDescriptor() const
```

Границы Ctags · строки 375–375

```
375 Возвращает Descriptor
```

<a id="sym-581362"></a>

## UPCGManagedISMComponent::SetRootLocation

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 377 · prototype

```
UE_API void UPCGManagedISMComponent::SetRootLocation(const FVector & InRootLocation)
```

[Разбор связанной реализации](symbols-0572.md#sym-571136)

<a id="sym-581363"></a>

## UPCGManagedISMComponent::GetSettingsCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 379 · function

```
FPCGCrc UPCGManagedISMComponent::GetSettingsCrc() const
```

AST · строки 379–379

```
379 Возвращает SettingsCrc
```

<a id="sym-581364"></a>

## UPCGManagedISMComponent::SetSettingsCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 380 · function

```
void UPCGManagedISMComponent::SetSettingsCrc(const FPCGCrc & InSettingsCrc)
```

Выполняет присваивание SettingsCrc из InSettingsCrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–380

```
380 Записывает в SettingsCrc значение InSettingsCrc
```

<a id="sym-581365"></a>

## UPCGManagedISMComponent::GetDataCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 382 · function

```
FPCGCrc UPCGManagedISMComponent::GetDataCrc() const
```

AST · строки 382–382

```
382 Возвращает DataCrc
```

<a id="sym-581366"></a>

## UPCGManagedISMComponent::SetDataCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 383 · function

```
void UPCGManagedISMComponent::SetDataCrc(const FPCGCrc & InDataCrc)
```

Выполняет присваивание DataCrc из InDataCrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 383–383

```
383 Записывает в DataCrc значение InDataCrc
```

<a id="sym-581367"></a>

## UPCGManagedISMComponent::SetCrcReuseCount

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 385 · function

```
void UPCGManagedISMComponent::SetCrcReuseCount(int32 InCount)
```

Выполняет присваивание CrcReuseCount из InCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 385–385

```
385 Записывает в CrcReuseCount значение InCount
```

<a id="sym-581368"></a>

## UPCGManagedISMComponent::GetCrcReuseCount

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 386 · function

```
int32 UPCGManagedISMComponent::GetCrcReuseCount() const
```

AST · строки 386–386

```
386 Возвращает CrcReuseCount
```

<a id="sym-581369"></a>

## UPCGManagedISMComponent::SetDataCrcReuseCount

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 388 · function

```
UE_API void UPCGManagedISMComponent::SetDataCrcReuseCount(int32 InCount)
```

Выполняет присваивание DataCrcReuseCount из InCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–388

```
388 Записывает в DataCrcReuseCount значение InCount
```

<a id="sym-581370"></a>

## UPCGManagedISMComponent::GetDataCrcReuseCount

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 389 · function

```
UE_API int32 UPCGManagedISMComponent::GetDataCrcReuseCount() const
```

AST · строки 389–389

```
389 Возвращает DataCrcReuseCount
```

<a id="sym-581371"></a>

## UPCGManagedISMComponent::GetSettingsUID

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 392 · function

```
uint64 UPCGManagedISMComponent::GetSettingsUID() const
```

AST · строки 392–392

```
392 Возвращает -1
```

<a id="sym-581372"></a>

## UPCGManagedISMComponent::SetSettingsUID

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 395 · function

```
void UPCGManagedISMComponent::SetSettingsUID(uint64 InSettingsUID)
```

AST · строки 395–395

```
395 Пустое тело функции.
```

<a id="sym-581373"></a>

## UPCGManagedISKMComponent::PostLoad

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 430 · prototype

```
UE_API void UPCGManagedISKMComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571139)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581374"></a>

## UPCGManagedISKMComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 434 · prototype

```
UE_API bool UPCGManagedISKMComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0572.md#sym-571141)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-581375"></a>

## UPCGManagedISKMComponent::ResetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 438 · prototype

```
UE_API void UPCGManagedISKMComponent::ResetComponent()
```

[Разбор связанной реализации](symbols-0572.md#sym-571142)

Комментарий исходника

```
~Begin UPCGManagedComponents interface
```

<a id="sym-581376"></a>

## UPCGManagedISKMComponent::SupportsComponentReset

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 439 · function

```
bool UPCGManagedISKMComponent::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 439–439

```
439 Возвращает true
```

<a id="sym-581377"></a>

## UPCGManagedISKMComponent::MarkAsUsed

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 440 · prototype

```
UE_API void UPCGManagedISKMComponent::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0572.md#sym-571143)

<a id="sym-581378"></a>

## UPCGManagedISKMComponent::MarkAsReused

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 441 · prototype

```
UE_API void UPCGManagedISKMComponent::MarkAsReused()
```

[Разбор связанной реализации](symbols-0572.md#sym-571144)

<a id="sym-581379"></a>

## UPCGManagedISKMComponent::GetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 444 · prototype

```
UE_API UInstancedSkinnedMeshComponent * UPCGManagedISKMComponent::GetComponent() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571146)

<a id="sym-581380"></a>

## UPCGManagedISKMComponent::SetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 445 · prototype

```
UE_API void UPCGManagedISKMComponent::SetComponent(UInstancedSkinnedMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571147)

<a id="sym-581381"></a>

## UPCGManagedISKMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 447 · prototype

```
UE_API void UPCGManagedISKMComponent::SetDescriptor(const FSkinnedMeshComponentDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571140)

<a id="sym-581382"></a>

## UPCGManagedISKMComponent::GetDescriptor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 448 · function

```
const FSkinnedMeshComponentDescriptor & UPCGManagedISKMComponent::GetDescriptor() const
```

Границы Ctags · строки 448–448

```
448 Возвращает Descriptor
```

<a id="sym-581383"></a>

## UPCGManagedISKMComponent::SetRootLocation

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 450 · prototype

```
UE_API void UPCGManagedISKMComponent::SetRootLocation(const FVector & InRootLocation)
```

[Разбор связанной реализации](symbols-0572.md#sym-571145)

<a id="sym-581384"></a>

## UPCGManagedISKMComponent::GetSettingsCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 452 · function

```
FPCGCrc UPCGManagedISKMComponent::GetSettingsCrc() const
```

AST · строки 452–452

```
452 Возвращает SettingsCrc
```

<a id="sym-581385"></a>

## UPCGManagedISKMComponent::SetSettingsCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 453 · function

```
void UPCGManagedISKMComponent::SetSettingsCrc(const FPCGCrc & InSettingsCrc)
```

Выполняет присваивание SettingsCrc из InSettingsCrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 453–453

```
453 Записывает в SettingsCrc значение InSettingsCrc
```

<a id="sym-581386"></a>

## UPCGManagedSplineMeshComponent::PostLoad

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 479 · prototype

```
UE_API void UPCGManagedSplineMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571148)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581387"></a>

## UPCGManagedSplineMeshComponent::ForgetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 483 · prototype

```
UE_API void UPCGManagedSplineMeshComponent::ForgetComponent()
```

[Разбор связанной реализации](symbols-0572.md#sym-571149)

Комментарий исходника

```
~Begin UPCGManagedComponents interface
```

<a id="sym-581388"></a>

## UPCGManagedSplineMeshComponent::ResetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 484 · function

```
void UPCGManagedSplineMeshComponent::ResetComponent()
```

AST · строки 484–484

```
484 Пустое тело функции.
```

<a id="sym-581389"></a>

## UPCGManagedSplineMeshComponent::SupportsComponentReset

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 485 · function

```
bool UPCGManagedSplineMeshComponent::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 485–485

```
485 Возвращает true
```

<a id="sym-581390"></a>

## UPCGManagedSplineMeshComponent::GetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 488 · prototype

```
UE_API USplineMeshComponent * UPCGManagedSplineMeshComponent::GetComponent() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571150)

<a id="sym-581391"></a>

## UPCGManagedSplineMeshComponent::SetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 489 · prototype

```
UE_API void UPCGManagedSplineMeshComponent::SetComponent(USplineMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571151)

<a id="sym-581392"></a>

## UPCGManagedSplineMeshComponent::SetDescriptor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 491 · function

```
void UPCGManagedSplineMeshComponent::SetDescriptor(const FSplineMeshComponentDescriptor & InDescriptor)
```

Выполняет присваивание Descriptor из InDescriptor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–491

```
491 Записывает в Descriptor значение InDescriptor
```

<a id="sym-581393"></a>

## UPCGManagedSplineMeshComponent::GetDescriptor

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 492 · function

```
const FSplineMeshComponentDescriptor & UPCGManagedSplineMeshComponent::GetDescriptor() const
```

Границы Ctags · строки 492–492

```
492 Возвращает Descriptor
```

<a id="sym-581394"></a>

## UPCGManagedSplineMeshComponent::SetSplineMeshParams

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 494 · function

```
void UPCGManagedSplineMeshComponent::SetSplineMeshParams(const FPCGSplineMeshParams & InSplineMeshParams)
```

Выполняет присваивание SplineMeshParams из InSplineMeshParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 494–494

```
494 Записывает в SplineMeshParams значение InSplineMeshParams
```

<a id="sym-581395"></a>

## UPCGManagedSplineMeshComponent::GetSplineMeshParams

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 495 · function

```
const FPCGSplineMeshParams & UPCGManagedSplineMeshComponent::GetSplineMeshParams() const
```

Границы Ctags · строки 495–495

```
495 Возвращает SplineMeshParams
```

<a id="sym-581396"></a>

## UPCGManagedSplineMeshComponent::GetSettingsCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 497 · function

```
FPCGCrc UPCGManagedSplineMeshComponent::GetSettingsCrc() const
```

AST · строки 497–497

```
497 Возвращает SettingsCrc
```

<a id="sym-581397"></a>

## UPCGManagedSplineMeshComponent::SetSettingsCrc

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 498 · function

```
void UPCGManagedSplineMeshComponent::SetSettingsCrc(const FPCGCrc & InSettingsCrc)
```

Выполняет присваивание SettingsCrc из InSettingsCrc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–498

```
498 Записывает в SettingsCrc значение InSettingsCrc
```

<a id="sym-581398"></a>

## UPCGManagedSplineMeshComponent::GetSettingsUID

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 501 · function

```
uint64 UPCGManagedSplineMeshComponent::GetSettingsUID() const
```

AST · строки 501–501

```
501 Возвращает -1
```

<a id="sym-581399"></a>

## UPCGManagedSplineMeshComponent::SetSettingsUID

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 504 · function

```
void UPCGManagedSplineMeshComponent::SetSettingsUID(uint64 InSettingsUID)
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-581400"></a>

## UPCGManagedSplineMeshComponent::CacheAndGetComponent

Plugins/PCG/Source/PCG/Public/PCGManagedResource.h, строка 517 · prototype

```
USplineMeshComponent * UPCGManagedSplineMeshComponent::CacheAndGetComponent() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571152)

<a id="sym-581401"></a>

## FPCGManagedResourceConstContainerHelper::FPCGManagedResourceConstContainerHelper

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 42 · prototype

```
FPCGManagedResourceConstContainerHelper::FPCGManagedResourceConstContainerHelper()
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-581402"></a>

## FPCGManagedResourceConstContainerHelper::FPCGManagedResourceConstContainerHelper

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 45 · function

```
FPCGManagedResourceConstContainerHelper::FPCGManagedResourceConstContainerHelper(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 45–49

```
46 Инициализирует — : Owner(const_cast<IPCGGraphExecutionSource*>(InExecutionSource))
48 Записывает в Container значение Owner ? Owner->GetExecutionState().GetManagedResourceContainer() : nullptr
```

<a id="sym-581403"></a>

## FPCGManagedResourceConstContainerHelper::IsValid

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 51 · function

```
bool FPCGManagedResourceConstContainerHelper::IsValid() const
```

AST · строки 51–51

```
51 Возвращает Owner != nullptr && Container != nullptr
```

<a id="sym-581404"></a>

## FPCGManagedResourceConstContainerHelper::AreResourcesAccessible

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 52 · function

```
bool FPCGManagedResourceConstContainerHelper::AreResourcesAccessible() const
```

AST · строки 52–52

```
52 Возвращает IsValid() && !Container->bAreResourcesInaccessible
```

<a id="sym-581405"></a>

## FPCGManagedResourceConstContainerHelper::IsEmpty

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 53 · function

```
bool FPCGManagedResourceConstContainerHelper::IsEmpty() const
```

AST · строки 53–53

```
53 Возвращает !Container || Container->GeneratedResources.IsEmpty()
```

<a id="sym-581406"></a>

## FPCGManagedResourceConstContainerHelper::GetManagedResourcesCopy

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 55 · prototype

```
TArray<TObjectPtr<UPCGManagedResource>> FPCGManagedResourceConstContainerHelper::GetManagedResourcesCopy() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571160)

<a id="sym-581407"></a>

## FPCGManagedResourceConstContainerHelper::GetConstManagedResourcesNoLock

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 57 · function

```
const TArray<TObjectPtr<UPCGManagedResource>> & FPCGManagedResourceConstContainerHelper::GetConstManagedResourcesNoLock() const
```

Границы Ctags · строки 57–57

```
57 Вызывает check(IsValid())
57 Возвращает Container->GeneratedResources
```

<a id="sym-581408"></a>

## FPCGManagedResourceConstContainerHelper::ForEachConstManagedResource

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 59 · prototype

```
void FPCGManagedResourceConstContainerHelper::ForEachConstManagedResource(TFunctionRef<void (const UPCGManagedResource *)> InFunction) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571164)

<a id="sym-581409"></a>

## FPCGManagedResourceConstContainerHelper::IsAnyObjectManagedByResource

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 60 · prototype

```
bool FPCGManagedResourceConstContainerHelper::IsAnyObjectManagedByResource(const TArrayView<const UObject * > InObjects) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571165)

<a id="sym-581410"></a>

## FPCGManagedResourceConstContainerHelper::GetConstLoadedPreviewResourcesNoLock

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 63 · function

```
const TArray<TObjectPtr<UPCGManagedResource>> & FPCGManagedResourceConstContainerHelper::GetConstLoadedPreviewResourcesNoLock() const
```

Границы Ctags · строки 63–63

```
63 Вызывает check(IsValid())
63 Возвращает Container->LoadedPreviewResources
```

<a id="sym-581411"></a>

## FPCGManagedResourceContainerHelper::FPCGManagedResourceContainerHelper

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 73 · function

```
FPCGManagedResourceContainerHelper::FPCGManagedResourceContainerHelper(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 73–76

```
74 Инициализирует — : FPCGManagedResourceConstContainerHelper(InExecutionSource)
75 Пустое тело функции.
```

<a id="sym-581412"></a>

## FPCGManagedResourceContainerHelper::ForgetAll

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 78 · prototype

```
void FPCGManagedResourceContainerHelper::ForgetAll()
```

[Разбор связанной реализации](symbols-0572.md#sym-571153)

<a id="sym-581413"></a>

## FPCGManagedResourceContainerHelper::AddManagedResource

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 80 · prototype

```
void FPCGManagedResourceContainerHelper::AddManagedResource(UPCGManagedResource * InManagedResource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571154)

<a id="sym-581414"></a>

## FPCGManagedResourceContainerHelper::CleanupUnusedManagedResources

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 81 · prototype

```
void FPCGManagedResourceContainerHelper::CleanupUnusedManagedResources()
```

[Разбор связанной реализации](symbols-0572.md#sym-571161)

<a id="sym-581415"></a>

## FPCGManagedResourceContainerHelper::SetManagedResources

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 82 · prototype

```
void FPCGManagedResourceContainerHelper::SetManagedResources(TArray<TObjectPtr<UPCGManagedResource>> InManagedResources)
```

[Разбор связанной реализации](symbols-0572.md#sym-571159)

<a id="sym-581416"></a>

## FPCGManagedResourceContainerHelper::ForEachManagedResource

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 84 · prototype

```
void FPCGManagedResourceContainerHelper::ForEachManagedResource(TFunctionRef<void (UPCGManagedResource *)> InFunction)
```

[Разбор связанной реализации](symbols-0572.md#sym-571163)

<a id="sym-581417"></a>

## FPCGManagedResourceContainerHelper::EndPlay

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 85 · prototype

```
void FPCGManagedResourceContainerHelper::EndPlay()
```

[Разбор связанной реализации](symbols-0572.md#sym-571172)

<a id="sym-581418"></a>

## FPCGManagedResourceContainerHelper::FCleanupTask::Abort

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 94 · prototype

```
void FPCGManagedResourceContainerHelper::FCleanupTask::Abort()
```

[Разбор связанной реализации](symbols-0572.md#sym-571174)

<a id="sym-581419"></a>

## FPCGManagedResourceContainerHelper::FCleanupTask::Execute

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 95 · prototype

```
bool FPCGManagedResourceContainerHelper::FCleanupTask::Execute(bool bReleaseManagedResources)
```

[Разбор связанной реализации](symbols-0572.md#sym-571175)

<a id="sym-581420"></a>

## FPCGManagedResourceContainerHelper::CreateCleanupTask

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 98 · prototype

```
TSharedPtr<FCleanupTask> FPCGManagedResourceContainerHelper::CreateCleanupTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-581421"></a>

## FPCGManagedResourceContainerHelper::Cleanup

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 99 · prototype

```
void FPCGManagedResourceContainerHelper::Cleanup(bool bReleaseManagedResources)
```

[Разбор связанной реализации](symbols-0572.md#sym-571162)

<a id="sym-581422"></a>

## FPCGManagedResourceContainerHelper::SetLoadedPreviewResourcesNoLock

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 102 · function

```
void FPCGManagedResourceContainerHelper::SetLoadedPreviewResourcesNoLock(TArray<TObjectPtr<UPCGManagedResource>> InManagedResources)
```

AST · строки 102–102

```
102 Вызывает check(IsValid())
102 Записывает в Container->LoadedPreviewResources значение MoveTemp(InManagedResources)
```

<a id="sym-581423"></a>

## FPCGManagedResourceContainerHelper::MarkResourcesAsTransientOnLoad

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 104 · prototype

```
void FPCGManagedResourceContainerHelper::MarkResourcesAsTransientOnLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571167)

<a id="sym-581424"></a>

## FPCGManagedResourceContainerHelper::ChangeTransientState

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 105 · prototype

```
bool FPCGManagedResourceContainerHelper::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

[Разбор связанной реализации](symbols-0572.md#sym-571168)

<a id="sym-581425"></a>

## FPCGManagedResourceContainerHelper::DeletePreviewResources

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 106 · prototype

```
bool FPCGManagedResourceContainerHelper::DeletePreviewResources()
```

[Разбор связанной реализации](symbols-0572.md#sym-571169)

<a id="sym-581426"></a>

## FPCGManagedResourceContainerHelper::BeginPreviewSave

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 108 · prototype

```
void FPCGManagedResourceContainerHelper::BeginPreviewSave(TArray<TObjectPtr<UPCGManagedResource>> & OutGeneratedCopy)
```

[Разбор связанной реализации](symbols-0572.md#sym-571170)

<a id="sym-581427"></a>

## FPCGManagedResourceContainerHelper::EndPreviewSave

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 109 · prototype

```
void FPCGManagedResourceContainerHelper::EndPreviewSave(const TArray<TObjectPtr<UPCGManagedResource>> & InGeneratedCopy)
```

[Разбор связанной реализации](symbols-0572.md#sym-571171)

<a id="sym-581428"></a>

## FPCGManagedResourceContainerHelper::AddManagedResourceNoLock

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 115 · prototype

```
void FPCGManagedResourceContainerHelper::AddManagedResourceNoLock(UPCGManagedResource * InManagedResource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571155)

<a id="sym-581429"></a>

## FPCGManagedResourceContainerHelper::RemoveManagedResourceNoLock

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 116 · prototype

```
void FPCGManagedResourceContainerHelper::RemoveManagedResourceNoLock(UPCGManagedResource * InManagedResource)
```

[Разбор связанной реализации](symbols-0572.md#sym-571158)

<a id="sym-581430"></a>

## FPCGManagedResourceContainerHelper::RemoveManagedResourceAtNoLock

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 117 · prototype

```
void FPCGManagedResourceContainerHelper::RemoveManagedResourceAtNoLock(int32 ResourceIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571157)

<a id="sym-581431"></a>

## FPCGManagedResourceContainerHelper::AddManagedResourceInternal

Plugins/PCG/Source/PCG/Public/PCGManagedResourceContainer.h, строка 119 · prototype

```
void FPCGManagedResourceContainerHelper::AddManagedResourceInternal(UPCGManagedResource * InManagedResource,FTransactionallySafeCriticalSection * InLock)
```

[Разбор связанной реализации](symbols-0572.md#sym-571156)

<a id="sym-581432"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCG,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logs
```

<a id="sym-581433"></a>

## LLM_DECLARE_TAG

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 34 · prototype

```
LLM_DECLARE_TAG(PCG)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-581434"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 37 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPCGGraphChangedDelegate,UPCGGraph *,EPCGChangeType)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FPCGGraphChangedDelegate,UPCGGraph *,EPCGChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-581435"></a>

## FPCGModule::StartupModule

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 43 · prototype

```
void FPCGModule::StartupModule()
```

[Разбор связанной реализации](symbols-0572.md#sym-571188)

Комментарий исходника

```
~ IModuleInterface implementation
```

<a id="sym-581436"></a>

## FPCGModule::ShutdownModule

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 44 · prototype

```
void FPCGModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0572.md#sym-571189)

<a id="sym-581437"></a>

## FPCGModule::SupportsDynamicReloading

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 45 · function

```
bool FPCGModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-581438"></a>

## FPCGModule::PreExit

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 48 · prototype

```
void FPCGModule::PreExit()
```

[Разбор связанной реализации](symbols-0572.md#sym-571190)

<a id="sym-581439"></a>

## FPCGModule::OnPostInitEngine

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 49 · prototype

```
void FPCGModule::OnPostInitEngine()
```

[Разбор связанной реализации](symbols-0572.md#sym-571191)

<a id="sym-581440"></a>

## FPCGModule::SetCPUOnlyExecution

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 52 · prototype

```
void FPCGModule::SetCPUOnlyExecution(bool bEnabled)
```

[Разбор связанной реализации](symbols-0572.md#sym-571198)

<a id="sym-581441"></a>

## FPCGModule::IsCPUOnlyExecution

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 53 · prototype

```
bool FPCGModule::IsCPUOnlyExecution()
```

[Разбор связанной реализации](symbols-0572.md#sym-571199)

<a id="sym-581442"></a>

## FPCGModule::SetEditorOnlyGeneration

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 55 · prototype

```
void FPCGModule::SetEditorOnlyGeneration(bool bEnabled)
```

[Разбор связанной реализации](symbols-0572.md#sym-571200)

<a id="sym-581443"></a>

## FPCGModule::IsEditorOnlyGeneration

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 56 · prototype

```
bool FPCGModule::IsEditorOnlyGeneration()
```

[Разбор связанной реализации](symbols-0572.md#sym-571201)

<a id="sym-581444"></a>

## FPCGModule::GetPCGModuleChecked

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 59 · prototype

```
FPCGModule & FPCGModule::GetPCGModuleChecked()
```

[Разбор связанной реализации](symbols-0572.md#sym-571183)

<a id="sym-581445"></a>

## FPCGModule::GetPCGModule

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 60 · prototype

```
FPCGModule * FPCGModule::GetPCGModule()
```

[Разбор связанной реализации](symbols-0572.md#sym-571184)

<a id="sym-581446"></a>

## FPCGModule::ConstGetDataFunctionRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 61 · function

```
const FPCGGetDataFunctionRegistry & FPCGModule::ConstGetDataFunctionRegistry()
```

Границы Ctags · строки 61–61

```
61 Возвращает GetPCGModuleChecked().GetDataFunctionRegistry
```

<a id="sym-581447"></a>

## FPCGModule::MutableGetDataFunctionRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 62 · function

```
FPCGGetDataFunctionRegistry & FPCGModule::MutableGetDataFunctionRegistry()
```

Границы Ctags · строки 62–62

```
62 Возвращает GetPCGModuleChecked().GetDataFunctionRegistry
```

<a id="sym-581448"></a>

## FPCGModule::GetConstDataTypeRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 64 · prototype

```
const FPCGDataTypeRegistry & FPCGModule::GetConstDataTypeRegistry()
```

[Разбор связанной реализации](symbols-0572.md#sym-571185)

<a id="sym-581449"></a>

## FPCGModule::GetMutableDataTypeRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 65 · prototype

```
FPCGDataTypeRegistry & FPCGModule::GetMutableDataTypeRegistry()
```

[Разбор связанной реализации](symbols-0572.md#sym-571186)

<a id="sym-581450"></a>

## FPCGModule::GetConstAttributeAccessorFactory

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 67 · function

```
const FPCGAttributeAccessorFactory & FPCGModule::GetConstAttributeAccessorFactory()
```

Границы Ctags · строки 67–67

```
67 Возвращает GetPCGModuleChecked().AttributeAccessorFactory
```

<a id="sym-581451"></a>

## FPCGModule::GetMutableAttributeAccessorFactory

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 68 · function

```
FPCGAttributeAccessorFactory & FPCGModule::GetMutableAttributeAccessorFactory()
```

Границы Ctags · строки 68–68

```
68 Возвращает GetPCGModuleChecked().AttributeAccessorFactory
```

<a id="sym-581452"></a>

## FPCGModule::GetConstGraphExecutionRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 70 · function

```
const FPCGGraphExecutionRegistry & FPCGModule::GetConstGraphExecutionRegistry()
```

Границы Ctags · строки 70–70

```
70 Возвращает GetPCGModuleChecked().GraphExecutionRegistry
```

<a id="sym-581453"></a>

## FPCGModule::GetGraphExecutionRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 71 · function

```
FPCGGraphExecutionRegistry & FPCGModule::GetGraphExecutionRegistry()
```

Границы Ctags · строки 71–71

```
71 Возвращает GetPCGModuleChecked().GraphExecutionRegistry
```

<a id="sym-581454"></a>

## FPCGModule::GetConstPCGDataViewRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 73 · function

```
const FPCGDataViewRegistry & FPCGModule::GetConstPCGDataViewRegistry()
```

Границы Ctags · строки 73–73

```
73 Возвращает GetPCGModuleChecked().DataViewRegistry
```

<a id="sym-581455"></a>

## FPCGModule::GetMutablePCGDataViewRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 74 · function

```
FPCGDataViewRegistry & FPCGModule::GetMutablePCGDataViewRegistry()
```

Границы Ctags · строки 74–74

```
74 Возвращает GetPCGModuleChecked().DataViewRegistry
```

<a id="sym-581456"></a>

## FPCGModule::GetConstChangeTrackingRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 76 · function

```
const FPCGChangeTrackingRegistry & FPCGModule::GetConstChangeTrackingRegistry()
```

Границы Ctags · строки 76–76

```
76 Возвращает GetPCGModuleChecked().ChangeTrackingRegistry
```

<a id="sym-581457"></a>

## FPCGModule::GetMutableChangeTrackingRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 77 · function

```
FPCGChangeTrackingRegistry & FPCGModule::GetMutableChangeTrackingRegistry()
```

Границы Ctags · строки 77–77

```
77 Возвращает GetPCGModuleChecked().ChangeTrackingRegistry
```

<a id="sym-581458"></a>

## FPCGModule::GetConstPhysicsRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 79 · function

```
const FPCGPhysicsRegistry & FPCGModule::GetConstPhysicsRegistry()
```

Границы Ctags · строки 79–79

```
79 Возвращает GetPCGModuleChecked().PhysicsRegistry
```

<a id="sym-581459"></a>

## FPCGModule::GetMutablePhysicsRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 80 · function

```
FPCGPhysicsRegistry & FPCGModule::GetMutablePhysicsRegistry()
```

Границы Ctags · строки 80–80

```
80 Возвращает GetPCGModuleChecked().PhysicsRegistry
```

<a id="sym-581460"></a>

## FPCGModule::GetConstObjectHashFactory

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 83 · function

```
const FPCGObjectHashFactory & FPCGModule::GetConstObjectHashFactory()
```

Границы Ctags · строки 83–83

```
83 Возвращает GetPCGModuleChecked().ObjectHashFactory
```

<a id="sym-581461"></a>

## FPCGModule::GetMutableObjectHashFactory

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 84 · function

```
FPCGObjectHashFactory & FPCGModule::GetMutableObjectHashFactory()
```

Границы Ctags · строки 84–84

```
84 Возвращает GetPCGModuleChecked().ObjectHashFactory
```

<a id="sym-581462"></a>

## FPCGModule::IsPCGModuleLoaded

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 87 · prototype

```
bool FPCGModule::IsPCGModuleLoaded()
```

[Разбор связанной реализации](symbols-0572.md#sym-571187)

<a id="sym-581463"></a>

## FPCGModule::ExecuteNextTick

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 89 · prototype

```
void FPCGModule::ExecuteNextTick(TFunction<void ()> TickFunction)
```

[Разбор связанной реализации](symbols-0572.md#sym-571192)

<a id="sym-581464"></a>

## FPCGModule::OnGraphChanged

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 92 · function

```
FPCGGraphChangedDelegate & FPCGModule::OnGraphChanged()
```

Границы Ctags · строки 92–92

```
92 Возвращает OnGraphChangedDelegate
```

<a id="sym-581465"></a>

## FPCGModule::Tick

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 96 · prototype

```
bool FPCGModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0572.md#sym-571193)

<a id="sym-581466"></a>

## FPCGModule::LoadAdditionalKernelSources

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 100 · prototype

```
void FPCGModule::LoadAdditionalKernelSources()
```

[Разбор связанной реализации](symbols-0572.md#sym-571194)

Комментарий исходника

```
Load additional source assets used by all kernels in the PCG plugin, so that they are ready to be consumed during compilation.
```

<a id="sym-581467"></a>

## FPCGModule::RegisterNativeElementDeterminismTests

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 122 · prototype

```
void FPCGModule::RegisterNativeElementDeterminismTests()
```

[Разбор связанной реализации](symbols-0572.md#sym-571196)

<a id="sym-581468"></a>

## FPCGModule::DeregisterNativeElementDeterminismTests

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 123 · prototype

```
void FPCGModule::DeregisterNativeElementDeterminismTests()
```

[Разбор связанной реализации](symbols-0572.md#sym-571197)

<a id="sym-581469"></a>

## FPCGModule::GetConstPCGDataVisualizationRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 126 · function

```
const FPCGDataVisualizationRegistry & FPCGModule::GetConstPCGDataVisualizationRegistry()
```

Границы Ctags · строки 126–126

```
126 Возвращает GetPCGModuleChecked().PCGDataVisualizationRegistry
```

<a id="sym-581470"></a>

## FPCGModule::GetMutablePCGDataVisualizationRegistry

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 127 · function

```
FPCGDataVisualizationRegistry & FPCGModule::GetMutablePCGDataVisualizationRegistry()
```

Границы Ctags · строки 127–127

```
127 Возвращает GetPCGModuleChecked().PCGDataVisualizationRegistry
```

<a id="sym-581471"></a>

## FPCGModule::NotifyGraphChanged

Plugins/PCG/Source/PCG/Public/PCGModule.h, строка 133 · function

```
void FPCGModule::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

Передаёт управление OnGraphChangedDelegate.Broadcast с аргументами InGraph, ChangeType. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает OnGraphChangedDelegate.Broadcast(InGraph, ChangeType)
```

<a id="sym-581472"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPCGNodeChanged,UPCGNode *,EPCGChangeType)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGNodeChanged,UPCGNode *,EPCGChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-581473"></a>

## UPCGNode::UPCGNode

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 35 · prototype

```
UE_API UPCGNode::UPCGNode(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0572.md#sym-571205)

<a id="sym-581474"></a>

## UPCGNode::PostLoad

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 38 · prototype

```
UE_API void UPCGNode::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571206)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581475"></a>

## UPCGNode::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 39 · prototype

```
UE_API void UPCGNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0572.md#sym-571215)

<a id="sym-581476"></a>

## UPCGNode::PreEditUndo

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 42 · prototype

```
UE_API void UPCGNode::PreEditUndo()
```

[Разбор связанной реализации](symbols-0572.md#sym-571213)

<a id="sym-581477"></a>

## UPCGNode::PostEditUndo

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 43 · prototype

```
UE_API void UPCGNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-0572.md#sym-571214)

<a id="sym-581478"></a>

## UPCGNode::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 47 · prototype

```
UE_API void UPCGNode::ApplyDeprecationBeforeUpdatePins()
```

[Разбор связанной реализации](symbols-0572.md#sym-571207)

Комментарий исходника

```
UpdatePins will kick off invalid edges, so this is useful for making pin changes graceful.
```

<a id="sym-581479"></a>

## UPCGNode::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 50 · prototype

```
UE_API void UPCGNode::ApplyDeprecation()
```

[Разбор связанной реализации](symbols-0572.md#sym-571210)

Комментарий исходника

```
Used to be able to force deprecation when things need to be deprecated at the graph level.
```

<a id="sym-581480"></a>

## UPCGNode::ApplyStructuralDeprecation

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 53 · prototype

```
UE_API void UPCGNode::ApplyStructuralDeprecation()
```

[Разбор связанной реализации](symbols-0572.md#sym-571211)

Комментарий исходника

```
If a node does require structural changes, this will apply them
```

<a id="sym-581481"></a>

## UPCGNode::RebuildAfterPaste

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 55 · prototype

```
UE_API void UPCGNode::RebuildAfterPaste()
```

[Разбор связанной реализации](symbols-0572.md#sym-571212)

<a id="sym-581482"></a>

## UPCGNode::GetGraph

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 60 · prototype

```
UE_API UPCGGraph * UPCGNode::GetGraph() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571216)

Комментарий исходника

```
Returns the owning graph
```

<a id="sym-581483"></a>

## UPCGNode::AddEdgeTo

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 64 · prototype

```
UE_API UPCGNode * UPCGNode::AddEdgeTo(FName FromPinLabel,UPCGNode * To,FName ToPinLabel)
```

[Разбор связанной реализации](symbols-0572.md#sym-571217)

Комментарий исходника

```
Adds an edge in the owning graph to the given "To" node.
```

<a id="sym-581484"></a>

## UPCGNode::RemoveEdgeTo

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 68 · prototype

```
UE_API bool UPCGNode::RemoveEdgeTo(FName FromPinLable,UPCGNode * To,FName ToPinLabel)
```

[Разбор связанной реализации](symbols-0572.md#sym-571218)

Комментарий исходника

```
Removes an edge originating from this node
```

<a id="sym-581485"></a>

## UPCGNode::GetNodeTitle

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 71 · prototype

```
UE_API FText UPCGNode::GetNodeTitle(EPCGNodeTitleType TitleType) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571219)

Комментарий исходника

```
Get title for node of specified type.
```

<a id="sym-581486"></a>

## UPCGNode::HasAuthoredTitle

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 74 · function

```
bool UPCGNode::HasAuthoredTitle() const
```

Результат определяет оператор != для левого операнда NodeTitle и правого операнда NAME_None.

AST · строки 74–74

```
74 Возвращает NodeTitle != NAME_None
```

<a id="sym-581487"></a>

## UPCGNode::GetDefaultTitle

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 77 · prototype

```
UE_API FText UPCGNode::GetDefaultTitle() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571222)

Комментарий исходника

```
Title to use if no title is authored.
```

<a id="sym-581488"></a>

## UPCGNode::GetAuthoredTitleLine

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 80 · prototype

```
UE_API FText UPCGNode::GetAuthoredTitleLine() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571223)

Комментарий исходника

```
Authored part of node title (like "Create Constant 1").
```

<a id="sym-581489"></a>

## UPCGNode::GetAuthoredTitleName

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 83 · function

```
FName UPCGNode::GetAuthoredTitleName() const
```

AST · строки 83–83

```
83 Возвращает NodeTitle
```

<a id="sym-581490"></a>

## UPCGNode::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 86 · prototype

```
UE_API bool UPCGNode::HasFlippedTitleLines() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571224)

Комментарий исходника

```
Whether to flip the order of the title lines - display generated title first and authored second.
```

<a id="sym-581491"></a>

## UPCGNode::GetGeneratedTitleLine

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 89 · prototype

```
UE_API FText UPCGNode::GetGeneratedTitleLine() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571225)

Комментарий исходника

```
Generated part of node title, not user editable (like "MyValue = 5.0").
```

<a id="sym-581492"></a>

## UPCGNode::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 93 · prototype

```
UE_API FText UPCGNode::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571226)

Комментарий исходника

```
Tooltip that describes node functionality and other information.
```

<a id="sym-581493"></a>

## UPCGNode::SetNodeTitle

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 96 · prototype

```
UE_API bool UPCGNode::SetNodeTitle(FName NewTitle,bool bApplySanitization=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571227)

Комментарий исходника

```
Set the node title. Can be sanitized by the graph/settings if asked. Returns true if the title changed.
```

<a id="sym-581494"></a>

## UPCGNode::InputPinProperties

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 100 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGNode::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571229)

Комментарий исходника

```
Returns all the input pin properties
```

<a id="sym-581495"></a>

## UPCGNode::OutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 103 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGNode::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571231)

Комментарий исходника

```
Returns all the output pin properties
```

<a id="sym-581496"></a>

## UPCGNode::IsInputPinConnected

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 106 · prototype

```
UE_API bool UPCGNode::IsInputPinConnected(const FName & Label) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571237)

Комментарий исходника

```
Returns true if the input pin is connected
```

<a id="sym-581497"></a>

## UPCGNode::IsOutputPinConnected

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 109 · prototype

```
UE_API bool UPCGNode::IsOutputPinConnected(const FName & Label) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571238)

Комментарий исходника

```
Returns true if the output pin is connected
```

<a id="sym-581498"></a>

## UPCGNode::IsInstance

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 112 · prototype

```
UE_API bool UPCGNode::IsInstance() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571228)

Комментарий исходника

```
Returns true if the node has an instance of the settings (e.g. does not own the settings)
```

<a id="sym-581499"></a>

## UPCGNode::GetSettingsInterface

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 115 · function

```
UPCGSettingsInterface * UPCGNode::GetSettingsInterface() const
```

Возвращает результат SettingsInterface.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает SettingsInterface.Get()
```

<a id="sym-581500"></a>

## UPCGNode::SetSettingsInterface

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 118 · prototype

```
UE_API void UPCGNode::SetSettingsInterface(UPCGSettingsInterface * InSettingsInterface,bool bUpdatePins=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571251)

Комментарий исходника

```
Changes the default settings in the node
```

<a id="sym-581501"></a>

## UPCGNode::GetSettings

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 122 · prototype

```
UE_API UPCGSettings * UPCGNode::GetSettings() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571252)

Комментарий исходника

```
Returns the settings this node holds (either directly or through an instance)
```

<a id="sym-581502"></a>

## UPCGNode::UpdateAfterSettingsChangeDuringCreation

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 125 · prototype

```
UE_API void UPCGNode::UpdateAfterSettingsChangeDuringCreation()
```

[Разбор связанной реализации](symbols-0572.md#sym-571256)

Комментарий исходника

```
Triggers some uppdates after creating a new node and changing its settings
```

<a id="sym-581503"></a>

## UPCGNode::GetInputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 127 · prototype

```
UE_API UPCGPin * UPCGNode::GetInputPin(const FName & Label)
```

[Разбор связанной реализации](symbols-0572.md#sym-571233)

<a id="sym-581504"></a>

## UPCGNode::GetInputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 128 · prototype

```
UE_API const UPCGPin * UPCGNode::GetInputPin(const FName & Label) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571234)

<a id="sym-581505"></a>

## UPCGNode::GetOutputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 129 · prototype

```
UE_API UPCGPin * UPCGNode::GetOutputPin(const FName & Label)
```

[Разбор связанной реализации](symbols-0572.md#sym-571235)

<a id="sym-581506"></a>

## UPCGNode::GetOutputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 130 · prototype

```
UE_API const UPCGPin * UPCGNode::GetOutputPin(const FName & Label) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571236)

<a id="sym-581507"></a>

## UPCGNode::HasInboundEdges

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 131 · prototype

```
UE_API bool UPCGNode::HasInboundEdges() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571241)

<a id="sym-581508"></a>

## UPCGNode::GetInboundEdgesNum

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 132 · prototype

```
UE_API int32 UPCGNode::GetInboundEdgesNum() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571242)

<a id="sym-581509"></a>

## UPCGNode::RenameInputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 135 · prototype

```
UE_API void UPCGNode::RenameInputPin(const FName & InOldLabel,const FName & InNewLabel,bool bInBroadcastUpdate=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571239)

Комментарий исходника

```
Allow to change the name of a pin, to keep edges connected. You need to make sure that the underlying settings are also updated, otherwise, it will be overwritten next time the settings are updated
```

<a id="sym-581510"></a>

## UPCGNode::RenameOutputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 136 · prototype

```
UE_API void UPCGNode::RenameOutputPin(const FName & InOldLabel,const FName & InNewLabel,bool bInBroadcastUpdate=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571240)

<a id="sym-581511"></a>

## UPCGNode::GetPassThroughInputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 139 · prototype

```
UE_API const UPCGPin * UPCGNode::GetPassThroughInputPin() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571243)

Комментарий исходника

```
Pin from which data is passed through when this node is disabled.
```

<a id="sym-581512"></a>

## UPCGNode::GetPassThroughOutputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 142 · prototype

```
UE_API const UPCGPin * UPCGNode::GetPassThroughOutputPin() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571245)

Комментарий исходника

```
Pin to which data is passed through when this node is disabled.
```

<a id="sym-581513"></a>

## UPCGNode::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 145 · prototype

```
UE_API bool UPCGNode::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571246)

Комментарий исходника

```
A node will be executed (not culled) if at least one required-pin is connected to at least one active upstream pin.
```

<a id="sym-581514"></a>

## UPCGNode::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 148 · prototype

```
UE_API bool UPCGNode::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571247)

Комментарий исходника

```
True if the pin is being used by the node. UI will gray out unused pins.
```

<a id="sym-581515"></a>

## UPCGNode::IsEdgeUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 151 · prototype

```
UE_API bool UPCGNode::IsEdgeUsedByNodeExecution(const UPCGEdge * InEdge) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571248)

Комментарий исходника

```
True if the edge is being used by the node. UI will gray out unused pins.
```

<a id="sym-581516"></a>

## UPCGNode::GetFirstConnectedInputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 154 · prototype

```
UE_API const UPCGPin * UPCGNode::GetFirstConnectedInputPin() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571249)

Комментарий исходника

```
Returns the first connected input pin on the node.
```

<a id="sym-581517"></a>

## UPCGNode::GetFirstConnectedOutputPin

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 157 · prototype

```
UE_API const UPCGPin * UPCGNode::GetFirstConnectedOutputPin() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571250)

Комментарий исходника

```
Returns the first connected output pin on the node.
```

<a id="sym-581518"></a>

## UPCGNode::GetInputPins

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 159 · function

```
const TArray<TObjectPtr<UPCGPin>> & UPCGNode::GetInputPins() const
```

Границы Ctags · строки 159–159

```
159 Возвращает InputPins
```

<a id="sym-581519"></a>

## UPCGNode::GetOutputPins

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 160 · function

```
const TArray<TObjectPtr<UPCGPin>> & UPCGNode::GetOutputPins() const
```

Границы Ctags · строки 160–160

```
160 Возвращает OutputPins
```

<a id="sym-581520"></a>

## UPCGNode::PropagateDynamicPinTypes

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 163 · prototype

```
UE_API EPCGChangeType UPCGNode::PropagateDynamicPinTypes(TSet<UPCGNode * > & TouchedNodes,const UPCGNode * FromNode=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571268)

Комментарий исходника

```
Recursively follow downstream edges and call UpdatePins on each node that has dynamic pins.
```

<a id="sym-581521"></a>

## UPCGNode::TransferEditorProperties

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 167 · prototype

```
UE_API void UPCGNode::TransferEditorProperties(UPCGNode * OtherNode) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571255)

Комментарий исходника

```
Transfer all editor only properties to the other node
```

<a id="sym-581522"></a>

## UPCGNode::GetNodePosition

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 172 · prototype

```
UE_API void UPCGNode::GetNodePosition(int32 & OutPositionX,int32 & OutPositionY) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571269)

<a id="sym-581523"></a>

## UPCGNode::SetNodePosition

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 175 · prototype

```
UE_API void UPCGNode::SetNodePosition(int32 InPositionX,int32 InPositionY)
```

[Разбор связанной реализации](symbols-0572.md#sym-571270)

<a id="sym-581524"></a>

## UPCGNode::IsHidden

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 219 · function

```
bool UPCGNode::IsHidden() const
```

AST · строки 219–219

```
219 Возвращает bHidden
```

<a id="sym-581525"></a>

## UPCGNode::UpdatePins

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 224 · prototype

```
UE_API EPCGChangeType UPCGNode::UpdatePins(bool bQuiet=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571257)

Комментарий исходника

```
Updates pins based on node settings. Attempts to migrate pins via matching. Broadcasts node change events for affected nodes. Can provide warning messages when something destructive happens.
```

<a id="sym-581526"></a>

## UPCGNode::UpdatePins

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 226 · prototype

```
UE_API EPCGChangeType UPCGNode::UpdatePins(TFunctionRef<UPCGPin * (UPCGNode *)> PinAllocator,bool bQuiet=true)
```

[Разбор связанной реализации](symbols-0572.md#sym-571261)

Комментарий исходника

```
Updates pins based on node settings PinAllocator creates new pin objects. Attempts to migrate pins via matching. Broadcasts node change events for affected nodes. Can provide warning messages when something destructive happens.
```

<a id="sym-581527"></a>

## UPCGNode::CreateDefaultPins

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 234 · prototype

```
UE_API void UPCGNode::CreateDefaultPins(TFunctionRef<UPCGPin * (UPCGNode *)> PinAllocator)
```

[Разбор связанной реализации](symbols-0572.md#sym-571259)

Комментарий исходника

```
When we create a new graph, we initialize the input/output nodes as default, with default pins.
Those default pins are not serialized, therefore if we change the default pins, combined with the use
of recycling objects in Unreal, can lead to pins that are garbage or even worse: valid pins but not the right
one, potentially making the edges connecting wrong pins together!
That is why we have a specific function to create default pins, and we have to make sure that those
default pins are always created the same way.
```

<a id="sym-581528"></a>

## UPCGNode::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 237 · prototype

```
UE_API void UPCGNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571253)

<a id="sym-581529"></a>

## UPCGNode::OnSettingsChanged

Plugins/PCG/Source/PCG/Public/PCGNode.h, строка 238 · prototype

```
UE_API void UPCGNode::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0572.md#sym-571254)

<a id="sym-581530"></a>

## FPCGDataTypeInfoParam::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 22 · prototype

```
FPCGDataTypeInfoParam::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Param)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-581531"></a>

## FPCGDataTypeInfoParam::SupportsConversionTo

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 25 · prototype

```
bool FPCGDataTypeInfoParam::SupportsConversionTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings,FText * OptionalOutCompatibilityMessage) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571272)

<a id="sym-581532"></a>

## FPCGDataTypeInfoParam::GetSubtypeTooltip

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 28 · prototype

```
TOptional<FText> FPCGDataTypeInfoParam::GetSubtypeTooltip(const FPCGDataTypeIdentifier & ThisType) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571273)

<a id="sym-581533"></a>

## FPCGDataTypeInfoParam::HasValidSubtype

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 31 · prototype

```
bool FPCGDataTypeInfoParam::HasValidSubtype(const FPCGDataTypeIdentifier & Id)
```

[Разбор связанной реализации](symbols-0572.md#sym-571274)

<a id="sym-581534"></a>

## UPCGParamData::UPCGParamData

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 43 · prototype

```
UE_API UPCGParamData::UPCGParamData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0572.md#sym-571275)

<a id="sym-581535"></a>

## UPCGParamData::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 46 · prototype

```
UPCGParamData::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoParam)
```

[Одноимённые определения макроса](macros.md#macro-1632)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-581536"></a>

## UPCGParamData::HasCachedLastSelector

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 49 · prototype

```
UE_API bool UPCGParamData::HasCachedLastSelector() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571283)

<a id="sym-581537"></a>

## UPCGParamData::GetCachedLastSelector

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 50 · prototype

```
UE_API FPCGAttributePropertyInputSelector UPCGParamData::GetCachedLastSelector() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571284)

<a id="sym-581538"></a>

## UPCGParamData::SetLastSelector

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 51 · prototype

```
UE_API void UPCGParamData::SetLastSelector(const FPCGAttributePropertySelector & InSelector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571285)

<a id="sym-581539"></a>

## UPCGParamData::DuplicateData

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 53 · prototype

```
UE_API UPCGParamData * UPCGParamData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata=true) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571286)

<a id="sym-581540"></a>

## UPCGParamData::GetDefaultMetadataDomainID

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 55 · function

```
FPCGMetadataDomainID UPCGParamData::GetDefaultMetadataDomainID() const
```

AST · строки 55–55

```
55 Возвращает PCGMetadataDomainID::Elements
```

<a id="sym-581541"></a>

## UPCGParamData::GetAllSupportedMetadataDomainIDs

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 56 · function

```
TArray<FPCGMetadataDomainID> UPCGParamData::GetAllSupportedMetadataDomainIDs() const
```

AST · строки 56–56

```
56 Возвращает {PCGMetadataDomainID::Data, PCGMetadataDomainID::Elements}
```

<a id="sym-581542"></a>

## UPCGParamData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 57 · prototype

```
UE_API bool UPCGParamData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571289)

<a id="sym-581543"></a>

## UPCGParamData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 58 · prototype

```
UE_API FPCGMetadataDomainID UPCGParamData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571287)

<a id="sym-581544"></a>

## UPCGParamData::MetadataDomainSupportsParenting

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 59 · prototype

```
UE_API bool UPCGParamData::MetadataDomainSupportsParenting(const FPCGMetadataDomainID & InDomainID) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571288)

<a id="sym-581545"></a>

## UPCGParamData::FindMetadataKey

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 64 · prototype

```
UE_API int64 UPCGParamData::FindMetadataKey(const FName & InName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571277)

Комментарий исходника

```
Returns the entry for the given name
```

<a id="sym-581546"></a>

## UPCGParamData::FindOrAddMetadataKey

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 68 · prototype

```
UE_API int64 UPCGParamData::FindOrAddMetadataKey(const FName & InName)
```

[Разбор связанной реализации](symbols-0572.md#sym-571278)

Комментарий исходника

```
Creates an entry for the given name, if not already added
```

<a id="sym-581547"></a>

## UPCGParamData::K2_FilterParamsByName

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 72 · prototype

```
UE_API UPCGParamData * UPCGParamData::K2_FilterParamsByName(const FName & InName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571279)

Комментарий исходника

```
Creates a new params that keeps only a given key/name
```

<a id="sym-581548"></a>

## UPCGParamData::FilterParamsByName

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 75 · function

```
UPCGParamData * UPCGParamData::FilterParamsByName(const FName & InName) const
```

Возвращает результат FilterParamsByName с аргументами nullptr, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает FilterParamsByName(nullptr, InName)
```

<a id="sym-581549"></a>

## UPCGParamData::FilterParamsByName

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 77 · prototype

```
UE_API UPCGParamData * UPCGParamData::FilterParamsByName(FPCGContext * Context,const FName & InName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571280)

<a id="sym-581550"></a>

## UPCGParamData::K2_FilterParamsByKey

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 80 · prototype

```
UE_API UPCGParamData * UPCGParamData::K2_FilterParamsByKey(int64 InKey) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571281)

<a id="sym-581551"></a>

## UPCGParamData::FilterParamsByKey

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 83 · function

```
UPCGParamData * UPCGParamData::FilterParamsByKey(int64 InKey) const
```

Возвращает результат FilterParamsByKey с аргументами nullptr, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает FilterParamsByKey(nullptr, InKey)
```

<a id="sym-581552"></a>

## UPCGParamData::FilterParamsByKey

Plugins/PCG/Source/PCG/Public/PCGParamData.h, строка 85 · prototype

```
UE_API UPCGParamData * UPCGParamData::FilterParamsByKey(FPCGContext * Context,int64 InKey) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571282)

<a id="sym-581553"></a>

## FPCGPinProperties::FPCGPinProperties

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 56 · prototype

```
FPCGPinProperties::FPCGPinProperties()
```

[Разбор связанной реализации](symbols-0572.md#sym-571292)

<a id="sym-581554"></a>

## FPCGPinProperties::FPCGPinProperties

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 58 · prototype

```
UE_API FPCGPinProperties::FPCGPinProperties(const FName & InLabel,FPCGDataTypeIdentifier InAllowedTypes=FPCGDataTypeIdentifier{EPCGDataType::Any},bool bInAllowMultipleConnections=true,bool bAllowMultipleData=true,const FText & InTooltip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0572.md#sym-571293)

<a id="sym-581555"></a>

## FPCGPinProperties::operator ==

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 65 · prototype

```
UE_API bool FPCGPinProperties::operator ==(const FPCGPinProperties & Other) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571295)

<a id="sym-581556"></a>

## FPCGPinProperties::AllowsMultipleConnections

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 92 · function

```
bool FPCGPinProperties::AllowsMultipleConnections() const
```

AST · строки 92–92

```
92 Возвращает bAllowMultipleData && bAllowMultipleConnections
```

<a id="sym-581557"></a>

## FPCGPinProperties::SetAllowMultipleConnections

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 95 · prototype

```
UE_API void FPCGPinProperties::SetAllowMultipleConnections(bool bInAllowMultipleConnectons)
```

[Разбор связанной реализации](symbols-0572.md#sym-571294)

Комментарий исходника

```
Allowing multiple connections will automatically enable multi data.
```

<a id="sym-581558"></a>

## FPCGPinProperties::IsAdvancedPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 97 · function

```
bool FPCGPinProperties::IsAdvancedPin() const
```

AST · строки 97–97

```
97 Возвращает PinStatus == EPCGPinStatus::Advanced || PinStatus == EPCGPinStatus::OverrideOrUserParam
```

<a id="sym-581559"></a>

## FPCGPinProperties::SetAdvancedPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 98 · function

```
void FPCGPinProperties::SetAdvancedPin()
```

Выполняет присваивание PinStatus из EPCGPinStatus::Advanced. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в PinStatus значение EPCGPinStatus::Advanced
```

<a id="sym-581560"></a>

## FPCGPinProperties::IsOverrideOrUserParamPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 100 · function

```
bool FPCGPinProperties::IsOverrideOrUserParamPin() const
```

Результат определяет оператор == для левого операнда PinStatus и правого операнда EPCGPinStatus::OverrideOrUserParam.

AST · строки 100–100

```
100 Возвращает PinStatus == EPCGPinStatus::OverrideOrUserParam
```

<a id="sym-581561"></a>

## FPCGPinProperties::SetOverrideOrUserParamPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 101 · function

```
void FPCGPinProperties::SetOverrideOrUserParamPin()
```

Выполняет присваивание PinStatus из EPCGPinStatus::OverrideOrUserParam. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в PinStatus значение EPCGPinStatus::OverrideOrUserParam
```

<a id="sym-581562"></a>

## FPCGPinProperties::IsRequiredPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 103 · function

```
bool FPCGPinProperties::IsRequiredPin() const
```

Результат определяет оператор == для левого операнда PinStatus и правого операнда EPCGPinStatus::Required.

AST · строки 103–103

```
103 Возвращает PinStatus == EPCGPinStatus::Required
```

<a id="sym-581563"></a>

## FPCGPinProperties::SetRequiredPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 104 · function

```
void FPCGPinProperties::SetRequiredPin()
```

Выполняет присваивание PinStatus из EPCGPinStatus::Required. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в PinStatus значение EPCGPinStatus::Required
```

<a id="sym-581564"></a>

## FPCGPinProperties::IsNormalPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 106 · function

```
bool FPCGPinProperties::IsNormalPin() const
```

Результат определяет оператор == для левого операнда PinStatus и правого операнда EPCGPinStatus::Normal.

AST · строки 106–106

```
106 Возвращает PinStatus == EPCGPinStatus::Normal
```

<a id="sym-581565"></a>

## FPCGPinProperties::SetNormalPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 107 · function

```
void FPCGPinProperties::SetNormalPin()
```

Выполняет присваивание PinStatus из EPCGPinStatus::Normal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в PinStatus значение EPCGPinStatus::Normal
```

<a id="sym-581566"></a>

## FPCGPinProperties::IsDatalessPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 109 · function

```
bool FPCGPinProperties::IsDatalessPin() const
```

Результат определяет оператор == для левого операнда Usage и правого операнда EPCGPinUsage::DependencyOnly.

AST · строки 109–109

```
109 Возвращает Usage == EPCGPinUsage::DependencyOnly
```

<a id="sym-581567"></a>

## FPCGPinProperties::PostSerialize

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 112 · prototype

```
UE_API void FPCGPinProperties::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0572.md#sym-571297)

Комментарий исходника

```
Convert the bIsAdvanced boolean to PinStatus for deprecation purposes.
```

<a id="sym-581568"></a>

## FPCGPinProperties::CanEditChange

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 117 · prototype

```
UE_API bool FPCGPinProperties::CanEditChange(const FEditPropertyChain & PropertyChain) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571298)

<a id="sym-581569"></a>

## UPCGBlueprintPinHelpers::GetCorrespondingDataType

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 167 · function

```
int32 UPCGBlueprintPinHelpers::GetCorrespondingDataType(EPCGExclusiveDataType InExclusiveDataType)
```

AST · строки 167–170

```
169 Возвращает static_cast<int32>(GetCorrespondingDataType_Internal(InExclusiveDataType))
```

<a id="sym-581570"></a>

## UPCGBlueprintPinHelpers::BreakPinProperty

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 173 · function

```
void UPCGBlueprintPinHelpers::BreakPinProperty(const FPCGPinProperties & PinProperty,FName & Label,bool & bAllowMultipleData,bool & bAllowMultipleConnections,bool & bIsAdvancedPin,EPCGExclusiveDataType & AllowedType)
```

AST с фрагментами · строки 173–201

```
175 Записывает в Label значение PinProperty.Label
177 Объявляет — const UEnum* DataTypeEnum = StaticEnum<EPCGDataType>();
178 Объявляет — const UEnum* ExclusiveDataTypeEnum = StaticEnum<EPCGExclusiveDataType>();
180 Записывает в AllowedType значение EPCGExclusiveDataType::Other
182 Если (DataTypeEnum && ExclusiveDataTypeEnum)
184   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FName DataTypeName = DataTypeEnum->GetNameByValue(static_cast<__underlying_type(EPCGDataType)>(PinProperty.AllowedTypes));
186   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (DataTypeName != NAME_None)
189   Объявляет — const int64 MatchingType = ExclusiveDataTypeEnum->GetValueByName(DataTypeName);
191   Если (MatchingType != INDEX_NONE)
193     Записывает в AllowedType значение static_cast<EPCGExclusiveDataType>(MatchingType)
198 Записывает в bAllowMultipleData значение PinProperty.bAllowMultipleData
199 Записывает в bAllowMultipleConnections значение PinProperty.AllowsMultipleConnections()
200 Записывает в bIsAdvancedPin значение PinProperty.IsAdvancedPin()
```

<a id="sym-581571"></a>

## UPCGBlueprintPinHelpers::MakePinProperty

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 204 · function

```
FPCGPinProperties UPCGBlueprintPinHelpers::MakePinProperty(FName Label,bool bAllowMultipleData,bool bAllowMultipleConnections,bool bIsAdvancedPin,EPCGExclusiveDataType AllowedType=EPCGExclusiveDataType::Any)
```

AST · строки 204–215

```
206 Объявляет — EPCGDataType DataType = GetCorrespondingDataType_Internal(AllowedType);
208 Объявляет — FPCGPinProperties PinProperties = FPCGPinProperties(Label, FPCGDataTypeIdentifier{DataType}, bAllowMultipleConnections, bAllowMultipleData);
209 Если (bIsAdvancedPin)
211   Вызывает PinProperties.SetAdvancedPin()
214 Возвращает PinProperties
```

<a id="sym-581572"></a>

## UPCGBlueprintPinHelpers::IsOfType

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 218 · function

```
bool UPCGBlueprintPinHelpers::IsOfType(int32 AllowedTypes,EPCGExclusiveDataType TypeToCheck)
```

AST · строки 218–222

```
220 Объявляет — int32 DataType = GetCorrespondingDataType(TypeToCheck);
221 Возвращает !!(AllowedTypes & DataType)
```

<a id="sym-581573"></a>

## UPCGBlueprintPinHelpers::IsExactlySameType

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 225 · function

```
bool UPCGBlueprintPinHelpers::IsExactlySameType(int32 AllowedTypes,EPCGExclusiveDataType TypeToCheck)
```

AST · строки 225–229

```
227 Объявляет — int32 DataType = GetCorrespondingDataType(TypeToCheck);
228 Возвращает AllowedTypes == DataType
```

<a id="sym-581574"></a>

## UPCGBlueprintPinHelpers::GetCorrespondingDataType_Internal

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 232 · function

```
EPCGDataType UPCGBlueprintPinHelpers::GetCorrespondingDataType_Internal(EPCGExclusiveDataType InExclusiveDataType)
```

AST · строки 232–253

```
234 Объявляет — const UEnum* DataTypeEnum = StaticEnum<EPCGDataType>();
235 Объявляет — const UEnum* ExclusiveDataTypeEnum = StaticEnum<EPCGExclusiveDataType>();
237 Объявляет — EPCGDataType DataType = EPCGDataType::Other;
239 Если (DataTypeEnum && ExclusiveDataTypeEnum)
241   Объявляет — FName ExclusiveDataTypeName = ExclusiveDataTypeEnum->GetNameByValue(static_cast<__underlying_type(EPCGExclusiveDataType)>(InExclusiveDataType));
242   Если (ensure(ExclusiveDataTypeName != NAME_None))
244     Объявляет — const int64 MatchingType = DataTypeEnum->GetValueByName(ExclusiveDataTypeName);
245     Если (ensure(MatchingType != INDEX_NONE))
247       Записывает в DataType значение static_cast<EPCGDataType>(MatchingType)
252 Возвращает DataType
```

<a id="sym-581575"></a>

## UPCGPin::UPCGPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 262 · prototype

```
UE_API UPCGPin::UPCGPin(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0572.md#sym-571299)

<a id="sym-581576"></a>

## UPCGPin::PostLoad

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 265 · prototype

```
UE_API void UPCGPin::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571300)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581577"></a>

## UPCGPin::GetTooltip

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 281 · prototype

```
UE_API FText UPCGPin::GetTooltip() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571301)

<a id="sym-581578"></a>

## UPCGPin::SetTooltip

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 284 · prototype

```
UE_API void UPCGPin::SetTooltip(const FText & InTooltip)
```

[Разбор связанной реализации](symbols-0572.md#sym-571302)

<a id="sym-581579"></a>

## UPCGPin::AllowsMultipleConnections

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 286 · prototype

```
UE_API bool UPCGPin::AllowsMultipleConnections() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571316)

<a id="sym-581580"></a>

## UPCGPin::AllowsMultipleData

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 287 · prototype

```
UE_API bool UPCGPin::AllowsMultipleData() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571317)

<a id="sym-581581"></a>

## UPCGPin::IsCompatible

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 288 · prototype

```
UE_API bool UPCGPin::IsCompatible(const UPCGPin * OtherPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571313)

<a id="sym-581582"></a>

## UPCGPin::GetCompatibilityWithOtherPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 291 · prototype

```
UE_API EPCGDataTypeCompatibilityResult UPCGPin::GetCompatibilityWithOtherPin(const UPCGPin * OtherPin,FText * OptionalOutCompatibilityMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571314)

Комментарий исходника

```
Query the data type registry to check if this pin is compatible with the other pin. Can also provide an optional text to have custom compatibility messages.
```

<a id="sym-581583"></a>

## UPCGPin::IsDownstreamPinTypeCompatible

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 294 · prototype

```
UE_API bool UPCGPin::IsDownstreamPinTypeCompatible(EPCGDataType UpstreamTypes) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571315)

Комментарий исходника

```
For checking when the new node doesn't exist yet.
```

<a id="sym-581584"></a>

## UPCGPin::CanConnect

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 295 · prototype

```
UE_API bool UPCGPin::CanConnect(const UPCGPin * OtherPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571318)

<a id="sym-581585"></a>

## UPCGPin::AddEdgeTo

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 298 · prototype

```
UE_API bool UPCGPin::AddEdgeTo(UPCGPin * OtherPin,TSet<UPCGNode * > * InTouchedNodes=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571303)

Комментарий исходника

```
Adds edge to pin if edge does not exist. Optionally returns list of affected nodes (including the pin owner).
```

<a id="sym-581586"></a>

## UPCGPin::BreakEdgeTo

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 301 · prototype

```
UE_API bool UPCGPin::BreakEdgeTo(UPCGPin * OtherPin,TSet<UPCGNode * > * InTouchedNodes=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571304)

Комментарий исходника

```
Breaks edge to pin if edge exists. Optionally returns list of affected nodes (including the pin owner).
```

<a id="sym-581587"></a>

## UPCGPin::BreakAllEdges

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 304 · prototype

```
UE_API bool UPCGPin::BreakAllEdges(TSet<UPCGNode * > * InTouchedNodes=nullptr,TSet<UPCGPin * > * OptionalOtherPinsTouched=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571305)

Комментарий исходника

```
Breaks all connected edges. Optionally returns list of affected nodes (including the pin owner).
```

<a id="sym-581588"></a>

## UPCGPin::BreakAllIncompatibleEdges

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 307 · prototype

```
UE_API bool UPCGPin::BreakAllIncompatibleEdges(TSet<UPCGNode * > * InTouchedNodes=nullptr,FString * OptionalReason=nullptr)
```

[Разбор связанной реализации](symbols-0572.md#sym-571306)

Комментарий исходника

```
Break all edges the connect pins of invalid type. Optionally returns list of affected nodes (including the pin owner).
```

<a id="sym-581589"></a>

## UPCGPin::IsConnected

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 310 · prototype

```
UE_API bool UPCGPin::IsConnected() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571308)

<a id="sym-581590"></a>

## UPCGPin::IsOutputPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 313 · prototype

```
UE_API bool UPCGPin::IsOutputPin() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571309)

<a id="sym-581591"></a>

## UPCGPin::EdgeCount

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 315 · prototype

```
UE_API int32 UPCGPin::EdgeCount() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571310)

<a id="sym-581592"></a>

## UPCGPin::GetCurrentTypes

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 318 · prototype

```
UE_API EPCGDataType UPCGPin::GetCurrentTypes() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571311)

<a id="sym-581593"></a>

## UPCGPin::GetCurrentTypesID

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 321 · prototype

```
UE_API FPCGDataTypeIdentifier UPCGPin::GetCurrentTypesID() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571312)

Комментарий исходника

```
Returns the current pin types, which can either be the static types from the pin properties, or a dynamic type based on connected edges.
```

<a id="sym-581594"></a>

## UPCGPin::GetRequiredTypeConversion

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 325 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPCGTypeConversion UPCGPin::GetRequiredTypeConversion(const UPCGPin * InOtherPin) const
```

AST · строки 325–325

```
325 Возвращает EPCGTypeConversion::Failed
```

<a id="sym-581595"></a>

## PCGPinPropertiesHelpers::GetDefaultPinExtraIcon

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 338 · prototype

```
bool PCGPinPropertiesHelpers::GetDefaultPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip)
```

[Разбор связанной реализации](symbols-0572.md#sym-571290)

<a id="sym-581596"></a>

## PCGPinPropertiesHelpers::GetDefaultPinExtraIcon

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 339 · prototype

```
bool PCGPinPropertiesHelpers::GetDefaultPinExtraIcon(const FPCGPinProperties & InPinProperties,FName & OutExtraIcon,FText & OutTooltip)
```

[Разбор связанной реализации](symbols-0572.md#sym-571291)

<a id="sym-581597"></a>

## UPCGPinPropertiesBlueprintHelpers::AllowsMultipleConnections

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 353 · function

```
bool UPCGPinPropertiesBlueprintHelpers::AllowsMultipleConnections(const FPCGPinProperties & PinProperties)
```

Возвращает результат PinProperties.AllowsMultipleConnections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает PinProperties.AllowsMultipleConnections()
```

<a id="sym-581598"></a>

## UPCGPinPropertiesBlueprintHelpers::SetAllowMultipleConnections

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 356 · function

```
void UPCGPinPropertiesBlueprintHelpers::SetAllowMultipleConnections(FPCGPinProperties & PinProperties,bool bAllowMultipleConnections)
```

Передаёт управление PinProperties.SetAllowMultipleConnections с аргументами bAllowMultipleConnections. Сам вызов записан как отдельная инструкция.

AST · строки 356–356

```
356 Вызывает PinProperties.SetAllowMultipleConnections(bAllowMultipleConnections)
```

<a id="sym-581599"></a>

## UPCGPinPropertiesBlueprintHelpers::IsAdvancedPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 359 · function

```
bool UPCGPinPropertiesBlueprintHelpers::IsAdvancedPin(const FPCGPinProperties & PinProperties)
```

Возвращает результат PinProperties.IsAdvancedPin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает PinProperties.IsAdvancedPin()
```

<a id="sym-581600"></a>

## UPCGPinPropertiesBlueprintHelpers::SetAdvancedPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 362 · function

```
void UPCGPinPropertiesBlueprintHelpers::SetAdvancedPin(FPCGPinProperties & PinProperties)
```

Передаёт управление PinProperties.SetAdvancedPin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–362

```
362 Вызывает PinProperties.SetAdvancedPin()
```

<a id="sym-581601"></a>

## UPCGPinPropertiesBlueprintHelpers::IsRequiredPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 365 · function

```
bool UPCGPinPropertiesBlueprintHelpers::IsRequiredPin(const FPCGPinProperties & PinProperties)
```

Возвращает результат PinProperties.IsRequiredPin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает PinProperties.IsRequiredPin()
```

<a id="sym-581602"></a>

## UPCGPinPropertiesBlueprintHelpers::SetRequiredPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 368 · function

```
void UPCGPinPropertiesBlueprintHelpers::SetRequiredPin(FPCGPinProperties & PinProperties)
```

Передаёт управление PinProperties.SetRequiredPin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–368

```
368 Вызывает PinProperties.SetRequiredPin()
```

<a id="sym-581603"></a>

## UPCGPinPropertiesBlueprintHelpers::IsNormalPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 371 · function

```
bool UPCGPinPropertiesBlueprintHelpers::IsNormalPin(const FPCGPinProperties & PinProperties)
```

Возвращает результат PinProperties.IsNormalPin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает PinProperties.IsNormalPin()
```

<a id="sym-581604"></a>

## UPCGPinPropertiesBlueprintHelpers::SetNormalPin

Plugins/PCG/Source/PCG/Public/PCGPin.h, строка 374 · function

```
void UPCGPinPropertiesBlueprintHelpers::SetNormalPin(FPCGPinProperties & PinProperties)
```

Передаёт управление PinProperties.SetNormalPin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 374–374

```
374 Вызывает PinProperties.SetNormalPin()
```

<a id="sym-581605"></a>

## FPCGPoint::FPCGPoint

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 40 · prototype

```
FPCGPoint::FPCGPoint()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-581606"></a>

## FPCGPoint::FPCGPoint

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 41 · prototype

```
UE_API FPCGPoint::FPCGPoint(const FTransform & InTransform,float InDensity,int32 InSeed)
```

[Разбор связанной реализации](symbols-0572.md#sym-571320)

<a id="sym-581607"></a>

## FPCGPoint::GetLocalBounds

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 67 · function

```
FBox FPCGPoint::GetLocalBounds() const
```

Возвращает результат PCGPointHelpers::GetLocalBounds с аргументами BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает PCGPointHelpers::GetLocalBounds(BoundsMin, BoundsMax)
```

<a id="sym-581608"></a>

## FPCGPoint::GetLocalDensityBounds

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 72 · function

```
FBox FPCGPoint::GetLocalDensityBounds() const
```

Возвращает результат PCGPointHelpers::GetLocalDensityBounds с аргументами Steepness, BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает PCGPointHelpers::GetLocalDensityBounds(Steepness, BoundsMin, BoundsMax)
```

<a id="sym-581609"></a>

## FPCGPoint::SetLocalBounds

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 77 · function

```
void FPCGPoint::SetLocalBounds(const FBox & InBounds)
```

Передаёт управление PCGPointHelpers::SetLocalBounds с аргументами InBounds, BoundsMin, BoundsMax. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает PCGPointHelpers::SetLocalBounds(InBounds, BoundsMin, BoundsMax)
```

<a id="sym-581610"></a>

## FPCGPoint::GetDensityBounds

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 82 · function

```
FBoxSphereBounds FPCGPoint::GetDensityBounds() const
```

Возвращает результат PCGPointHelpers::GetDensityBounds с аргументами Transform, Steepness, BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает PCGPointHelpers::GetDensityBounds(Transform, Steepness, BoundsMin, BoundsMax)
```

<a id="sym-581611"></a>

## FPCGPoint::GetExtents

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 87 · function

```
FVector FPCGPoint::GetExtents() const
```

Возвращает результат PCGPointHelpers::GetExtents с аргументами BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает PCGPointHelpers::GetExtents(BoundsMin, BoundsMax)
```

<a id="sym-581612"></a>

## FPCGPoint::SetExtents

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 92 · function

```
void FPCGPoint::SetExtents(const FVector & InExtents)
```

Передаёт управление PCGPointHelpers::SetExtents с аргументами InExtents, BoundsMin, BoundsMax. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает PCGPointHelpers::SetExtents(InExtents, BoundsMin, BoundsMax)
```

<a id="sym-581613"></a>

## FPCGPoint::GetScaledExtents

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 97 · function

```
FVector FPCGPoint::GetScaledExtents() const
```

Возвращает результат PCGPointHelpers::GetScaledExtents с аргументами Transform, BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает PCGPointHelpers::GetScaledExtents(Transform, BoundsMin, BoundsMax)
```

<a id="sym-581614"></a>

## FPCGPoint::GetLocalCenter

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 102 · function

```
FVector FPCGPoint::GetLocalCenter() const
```

Возвращает результат PCGPointHelpers::GetLocalCenter с аргументами BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает PCGPointHelpers::GetLocalCenter(BoundsMin, BoundsMax)
```

<a id="sym-581615"></a>

## FPCGPoint::SetLocalCenter

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 107 · function

```
void FPCGPoint::SetLocalCenter(const FVector & InCenter)
```

Передаёт управление PCGPointHelpers::SetLocalCenter с аргументами InCenter, BoundsMin, BoundsMax. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает PCGPointHelpers::SetLocalCenter(InCenter, BoundsMin, BoundsMax)
```

<a id="sym-581616"></a>

## FPCGPoint::GetLocalSize

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 112 · function

```
FVector FPCGPoint::GetLocalSize() const
```

Возвращает результат PCGPointHelpers::GetLocalSize с аргументами BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает PCGPointHelpers::GetLocalSize(BoundsMin, BoundsMax)
```

<a id="sym-581617"></a>

## FPCGPoint::GetScaledLocalSize

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 117 · function

```
FVector FPCGPoint::GetScaledLocalSize() const
```

Возвращает результат PCGPointHelpers::GetScaledLocalSize с аргументами Transform, BoundsMin, BoundsMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает PCGPointHelpers::GetScaledLocalSize(Transform, BoundsMin, BoundsMax)
```

<a id="sym-581618"></a>

## FPCGPoint::ApplyScaleToBounds

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 122 · function

```
void FPCGPoint::ApplyScaleToBounds()
```

Передаёт управление PCGPointHelpers::ApplyScaleToBounds с аргументами Transform, BoundsMin, BoundsMax. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает PCGPointHelpers::ApplyScaleToBounds(Transform, BoundsMin, BoundsMax)
```

<a id="sym-581619"></a>

## FPCGPoint::ResetPointCenter

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 127 · function

```
void FPCGPoint::ResetPointCenter(const FVector & BoundsRatio)
```

Передаёт управление PCGPointHelpers::ResetPointCenter с аргументами BoundsRatio, Transform, BoundsMin, BoundsMax. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает PCGPointHelpers::ResetPointCenter(BoundsRatio, Transform, BoundsMin, BoundsMax)
```

<a id="sym-581620"></a>

## FPCGPoint::HasCustomPropertyGetterSetter

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 135 · prototype

```
UE_API bool FPCGPoint::HasCustomPropertyGetterSetter(FName Name)
```

[Разбор связанной реализации](symbols-0572.md#sym-571322)

<a id="sym-581621"></a>

## FPCGPoint::CreateCustomPropertyAccessor

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 136 · prototype

```
UE_API TUniquePtr<IPCGAttributeAccessor> FPCGPoint::CreateCustomPropertyAccessor(FName Name)
```

[Разбор связанной реализации](symbols-0572.md#sym-571323)

<a id="sym-581622"></a>

## FPCGPoint::Serialize

Plugins/PCG/Source/PCG/Public/PCGPoint.h, строка 138 · prototype

```
UE_API bool FPCGPoint::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0572.md#sym-571321)

<a id="sym-581623"></a>

## FPCGPointArrayProperty::FPCGPointArrayProperty

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 31 · function

```
FPCGPointArrayProperty::FPCGPointArrayProperty()
```

AST · строки 31–34

```
33 Операция — static_assert(std::is_trivially_copyable_v<T>, "FPCGPointArrayProperty type must be trivially copyable");
```

<a id="sym-581624"></a>

## FPCGPointArrayProperty::operator ==

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 37 · function

```
bool FPCGPointArrayProperty::operator ==(const FPCGPointArrayProperty<T> & Other) const
```

AST · строки 37–70

```
39 Если (NumValues != Other.NumValues || Values.Num() != Other.Values.Num())
41   Возвращает false
44 Объявляет — auto Equals = [](const T& ValueA, const T& ValueB) { if constexpr (std::is_same_v<FVector,T> || std::is_same_v<FTransform,T> || std::is_same_v<FVector4,T>) { return ValueA.Equals(ValueB); } else { return ValueA == ValueB; } };
56 Если (!Equals(Value, Other.Value))
58   Возвращает false
61 Цикл — for (int32 Index = 0; Index < Values.Num(); ++Index)
63   Если (!Equals(Values[Index], Other.Values[Index]))
65     Возвращает false
69 Возвращает true
```

<a id="sym-581625"></a>

## FPCGPointArrayProperty::operator ==::__anon92dc426f0102

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 45 · function

```
FPCGPointArrayProperty::operator ==::__anon92dc426f0102(const T& ValueA, const T& ValueB)
```

Лямбда AST · строки 45–54

```
44 Захват лямбды — []
46 Если (std::is_same_v<FVector,T> || std::is_same_v<FTransform,T> || std::is_same_v<FVector4,T>)
48   Возвращает ValueA.Equals(ValueB)
50 Иначе
52   Возвращает ValueA == ValueB
```

<a id="sym-581626"></a>

## FPCGPointArrayProperty::Allocate

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 73 · function

```
void FPCGPointArrayProperty::Allocate(bool bInitializeValues)
```

Передаёт управление SetNum с аргументами NumValues, /*bAllocate=*/true, bInitializeValues. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает SetNum(NumValues, /*bAllocate=*/true, bInitializeValues)
```

<a id="sym-581627"></a>

## FPCGPointArrayProperty::SetNum

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 79 · function

```
void FPCGPointArrayProperty::SetNum(int32 NewNum,bool bAllocate,bool bInitializeValues)
```

AST · строки 79–100

```
81 Записывает в NumValues значение NewNum
83 Объявляет — const int32 OldNum = Values.Num();
84 Если (OldNum == NewNum)
86   Завершает вызов без значения
89 Если (OldNum > 0 || bAllocate)
91   Вызывает Values.SetNumUninitialized(NewNum)
92   Если (bInitializeValues)
94     Цикл — for (int32 i = OldNum; i < NewNum; ++i)
96       Записывает в Values[i] значение Value
```

<a id="sym-581628"></a>

## FPCGPointArrayProperty::Num

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 102 · function

```
int32 FPCGPointArrayProperty::Num() const
```

AST · строки 102–105

```
104 Возвращает NumValues
```

<a id="sym-581629"></a>

## FPCGPointArrayProperty::Free

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 108 · function

```
void FPCGPointArrayProperty::Free()
```

Передаёт управление Values.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Values.Reset()
```

<a id="sym-581630"></a>

## FPCGPointArrayProperty::SetValue

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 114 · function

```
void FPCGPointArrayProperty::SetValue(const T & InValue)
```

AST · строки 114–121

```
116 Цикл — for (int32 i = 0; i < Values.Num(); ++i)
118   Записывает в Values[i] значение InValue
120 Записывает в Value значение InValue
```

<a id="sym-581631"></a>

## FPCGPointArrayProperty::GetValue

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 124 · function

```
const T & FPCGPointArrayProperty::GetValue(int32 Index) const
```

Границы Ctags · строки 124–133

```
126 Вызывает ensure(Index >= 0 && Index < NumValues)
127 Если (Values.Num() == 0)
129   Возвращает Value
132 Возвращает Values[Index]
```

<a id="sym-581632"></a>

## FPCGPointArrayProperty::RemoveAt

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 135 · function

```
void FPCGPointArrayProperty::RemoveAt(int32 Index)
```

AST · строки 135–145

```
137 Вызывает ensure(Index >= 0 && Index < NumValues)
139 Если (IsAllocated())
141   Вызывает Values.RemoveAt(Index)
144 Обновляет NumValues операцией -= с 1
```

<a id="sym-581633"></a>

## FPCGPointArrayProperty::MoveRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 148 · function

```
void FPCGPointArrayProperty::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

AST · строки 148–155

```
150 Если (IsAllocated())
152   Вызывает check(Values.IsValidIndex(MoveToIndex) && Values.IsValidIndex(MoveToIndex + NumElements - 1) && Values.IsValidIndex(RangeStartIndex) && Values.IsValidIndex(RangeStartIndex + NumElements - 1))
153   Вызывает std::memmove(&Values[MoveToIndex], &Values[RangeStartIndex], sizeof(T) * NumElements)
```

<a id="sym-581634"></a>

## FPCGPointArrayProperty::IsAllocated

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 158 · function

```
bool FPCGPointArrayProperty::IsAllocated() const
```

AST · строки 158–162

```
160 Вызывает ensure(Values.Num() == 0 || Values.Num() == NumValues)
161 Возвращает Values.Num() != 0
```

<a id="sym-581635"></a>

## FPCGPointArrayProperty::GetCopy

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 165 · function

```
TArray<T> FPCGPointArrayProperty::GetCopy() const
```

AST · строки 165–180

```
167 Если (IsAllocated())
169   Возвращает Values
172 Объявляет — TArray<T> Copy;
173 Вызывает Copy.SetNumUninitialized(NumValues)
174 Цикл — for (int32 i = 0; i < NumValues; ++i)
176   Записывает в Copy[i] значение Value
179 Возвращает Copy
```

<a id="sym-581636"></a>

## FPCGPointArrayProperty::GetValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 183 · function

```
TPCGValueRange<T> FPCGPointArrayProperty::GetValueRange(bool bAllocate,bool bInitializeValues)
```

AST · строки 183–192

```
185 Если (bAllocate)
188   Вызывает SetNum(NumValues, /*bForce=*/true, bInitializeValues)
191 Возвращает TPCGValueRange<T>(IsAllocated() ? MakeStridedView(Values) : MakeStridedView(sizeof(Value), &Value, 1), NumValues)
```

<a id="sym-581637"></a>

## FPCGPointArrayProperty::GetConstValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 195 · function

```
TConstPCGValueRange<T> FPCGPointArrayProperty::GetConstValueRange() const
```

AST · строки 195–198

```
197 Возвращает TConstPCGValueRange<T>(IsAllocated() ? MakeConstStridedView(Values) : MakeConstStridedView(sizeof(Value), &Value, 1), NumValues)
```

<a id="sym-581638"></a>

## FPCGPointArrayProperty::GetSizeBytes

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 200 · function

```
SIZE_T FPCGPointArrayProperty::GetSizeBytes() const
```

AST · строки 200–203

```
202 Возвращает Values.GetAllocatedSize() + sizeof(Value) + sizeof(NumValues) + sizeof(Values)
```

<a id="sym-581639"></a>

## FPCGPointArrayProperty::Serialize

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 205 · function

```
void FPCGPointArrayProperty::Serialize(FArchive & Ar)
```

AST · строки 205–210

```
207 Операция — Ar << NumValues
208 Операция — Ar << Value
209 Операция — Ar << Values
```

<a id="sym-581640"></a>

## FPCGPointArrayProperty::CopyTo

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 212 · function

```
void FPCGPointArrayProperty::CopyTo(FPCGPointArrayProperty<T> & OutProperty,int32 StartReadIndex,int32 StartWriteIndex,int32 Count) const
```

AST · строки 212–234

```
214 Вызывает check(StartReadIndex + Count <= NumValues && StartWriteIndex + Count <= OutProperty.NumValues)
215 Если (!IsAllocated())
217   Если (!OutProperty.IsAllocated())
219     Записывает в OutProperty.Value значение Value
221   Иначе
223     Цикл — for (int32 Index = StartWriteIndex; Index < StartWriteIndex + Count; ++Index)
225       Записывает в OutProperty.Values[Index] значение Value
229 Иначе
231   Вызывает check(OutProperty.IsAllocated())
232   Вызывает std::memcpy(&OutProperty.Values[StartWriteIndex], &Values[StartReadIndex], sizeof(T) * Count)
```

<a id="sym-581641"></a>

## FPCGPointArrayProperty::CopyUnallocatedProperty

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 236 · function

```
void FPCGPointArrayProperty::CopyUnallocatedProperty(FPCGPointArrayProperty<T> & OutProperty) const
```

AST · строки 236–242

```
238 Если (!IsAllocated() && !OutProperty.IsAllocated())
240   Записывает в OutProperty.Value значение Value
```

<a id="sym-581642"></a>

## FPCGPointArray::FPCGPointArray

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 258 · prototype

```
UE_API FPCGPointArray::FPCGPointArray()
```

[Разбор связанной реализации](symbols-0572.md#sym-571336)

<a id="sym-581643"></a>

## FPCGPointArray::SetNumPoints

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 262 · prototype

```
UE_API void FPCGPointArray::SetNumPoints(int32 InNumPoints,bool bInitializeValues)
```

[Разбор связанной реализации](symbols-0572.md#sym-571337)

<a id="sym-581644"></a>

## FPCGPointArray::GetNumPoints

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 263 · function

```
int32 FPCGPointArray::GetNumPoints() const
```

AST · строки 263–263

```
263 Возвращает NumPoints
```

<a id="sym-581645"></a>

## FPCGPointArray::RemoveAt

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 264 · prototype

```
UE_API void FPCGPointArray::RemoveAt(int32 Index)
```

[Разбор связанной реализации](symbols-0572.md#sym-571338)

<a id="sym-581646"></a>

## FPCGPointArray::GetAllocatedProperties

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 266 · prototype

```
UE_API EPCGPointNativeProperties FPCGPointArray::GetAllocatedProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571345)

<a id="sym-581647"></a>

## FPCGPointArray::Allocate

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 267 · prototype

```
UE_API void FPCGPointArray::Allocate(EPCGPointNativeProperties InProperties)
```

[Разбор связанной реализации](symbols-0572.md#sym-571339)

<a id="sym-581648"></a>

## FPCGPointArray::Free

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 268 · prototype

```
UE_API void FPCGPointArray::Free(EPCGPointNativeProperties InProperties)
```

[Разбор связанной реализации](symbols-0572.md#sym-571340)

<a id="sym-581649"></a>

## FPCGPointArray::MoveRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 269 · prototype

```
UE_API void FPCGPointArray::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

[Разбор связанной реализации](symbols-0572.md#sym-571341)

<a id="sym-581650"></a>

## FPCGPointArray::GetSizeBytes

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 271 · function

```
SIZE_T FPCGPointArray::GetSizeBytes() const
```

AST · строки 271–281

```
273 Возвращает Transform.GetSizeBytes() + Density.GetSizeBytes() + BoundsMin.GetSizeBytes() + BoundsMax.GetSizeBytes() + Color.GetSizeBytes() + Steepness.GetSizeBytes() + Seed.GetSizeBytes() + MetadataEntry.GetSizeBytes()
```

<a id="sym-581651"></a>

## FPCGPointArray::GetTransformCopy

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 283 · prototype

```
UE_API TArray<FTransform> FPCGPointArray::GetTransformCopy() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571342)

<a id="sym-581652"></a>

## FPCGPointArray::GetTransformValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 285 · function

```
TPCGValueRange<FTransform> FPCGPointArray::GetTransformValueRange(bool bAllocate)
```

Возвращает результат Transform.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает Transform.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581653"></a>

## FPCGPointArray::GetDensityValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 286 · function

```
TPCGValueRange<float> FPCGPointArray::GetDensityValueRange(bool bAllocate)
```

Возвращает результат Density.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает Density.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581654"></a>

## FPCGPointArray::GetBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 287 · function

```
TPCGValueRange<FVector> FPCGPointArray::GetBoundsMinValueRange(bool bAllocate)
```

Возвращает результат BoundsMin.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает BoundsMin.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581655"></a>

## FPCGPointArray::GetBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 288 · function

```
TPCGValueRange<FVector> FPCGPointArray::GetBoundsMaxValueRange(bool bAllocate)
```

Возвращает результат BoundsMax.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает BoundsMax.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581656"></a>

## FPCGPointArray::GetColorValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 289 · function

```
TPCGValueRange<FVector4> FPCGPointArray::GetColorValueRange(bool bAllocate)
```

Возвращает результат Color.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает Color.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581657"></a>

## FPCGPointArray::GetSteepnessValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 290 · function

```
TPCGValueRange<float> FPCGPointArray::GetSteepnessValueRange(bool bAllocate)
```

Возвращает результат Steepness.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает Steepness.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581658"></a>

## FPCGPointArray::GetSeedValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 291 · function

```
TPCGValueRange<int32> FPCGPointArray::GetSeedValueRange(bool bAllocate)
```

Возвращает результат Seed.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает Seed.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581659"></a>

## FPCGPointArray::GetMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 292 · function

```
TPCGValueRange<int64> FPCGPointArray::GetMetadataEntryValueRange(bool bAllocate)
```

Возвращает результат MetadataEntry.GetValueRange с аргументами bAllocate, bInitializedValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает MetadataEntry.GetValueRange(bAllocate, bInitializedValues)
```

<a id="sym-581660"></a>

## FPCGPointArray::GetConstTransformValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 294 · function

```
TConstPCGValueRange<FTransform> FPCGPointArray::GetConstTransformValueRange() const
```

Возвращает результат Transform.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает Transform.GetConstValueRange()
```

<a id="sym-581661"></a>

## FPCGPointArray::GetConstDensityValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 295 · function

```
TConstPCGValueRange<float> FPCGPointArray::GetConstDensityValueRange() const
```

Возвращает результат Density.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает Density.GetConstValueRange()
```

<a id="sym-581662"></a>

## FPCGPointArray::GetConstBoundsMinValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 296 · function

```
TConstPCGValueRange<FVector> FPCGPointArray::GetConstBoundsMinValueRange() const
```

Возвращает результат BoundsMin.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает BoundsMin.GetConstValueRange()
```

<a id="sym-581663"></a>

## FPCGPointArray::GetConstBoundsMaxValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 297 · function

```
TConstPCGValueRange<FVector> FPCGPointArray::GetConstBoundsMaxValueRange() const
```

Возвращает результат BoundsMax.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает BoundsMax.GetConstValueRange()
```

<a id="sym-581664"></a>

## FPCGPointArray::GetConstColorValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 298 · function

```
TConstPCGValueRange<FVector4> FPCGPointArray::GetConstColorValueRange() const
```

Возвращает результат Color.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает Color.GetConstValueRange()
```

<a id="sym-581665"></a>

## FPCGPointArray::GetConstSteepnessValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 299 · function

```
TConstPCGValueRange<float> FPCGPointArray::GetConstSteepnessValueRange() const
```

Возвращает результат Steepness.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает Steepness.GetConstValueRange()
```

<a id="sym-581666"></a>

## FPCGPointArray::GetConstSeedValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 300 · function

```
TConstPCGValueRange<int32> FPCGPointArray::GetConstSeedValueRange() const
```

Возвращает результат Seed.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает Seed.GetConstValueRange()
```

<a id="sym-581667"></a>

## FPCGPointArray::GetConstMetadataEntryValueRange

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 301 · function

```
TConstPCGValueRange<int64> FPCGPointArray::GetConstMetadataEntryValueRange() const
```

Возвращает результат MetadataEntry.GetConstValueRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает MetadataEntry.GetConstValueRange()
```

<a id="sym-581668"></a>

## FPCGPointArray::SetTransform

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 303 · function

```
void FPCGPointArray::SetTransform(const FTransform & InTransform)
```

Передаёт управление Transform.SetValue с аргументами InTransform. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает Transform.SetValue(InTransform)
```

<a id="sym-581669"></a>

## FPCGPointArray::SetDensity

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 304 · function

```
void FPCGPointArray::SetDensity(float InDensity)
```

Передаёт управление Density.SetValue с аргументами InDensity. Сам вызов записан как отдельная инструкция.

AST · строки 304–304

```
304 Вызывает Density.SetValue(InDensity)
```

<a id="sym-581670"></a>

## FPCGPointArray::SetBoundsMin

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 305 · function

```
void FPCGPointArray::SetBoundsMin(const FVector & InBoundsMin)
```

Передаёт управление BoundsMin.SetValue с аргументами InBoundsMin. Сам вызов записан как отдельная инструкция.

AST · строки 305–305

```
305 Вызывает BoundsMin.SetValue(InBoundsMin)
```

<a id="sym-581671"></a>

## FPCGPointArray::SetBoundsMax

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 306 · function

```
void FPCGPointArray::SetBoundsMax(const FVector & InBoundsMax)
```

Передаёт управление BoundsMax.SetValue с аргументами InBoundsMax. Сам вызов записан как отдельная инструкция.

AST · строки 306–306

```
306 Вызывает BoundsMax.SetValue(InBoundsMax)
```

<a id="sym-581672"></a>

## FPCGPointArray::SetColor

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 307 · function

```
void FPCGPointArray::SetColor(const FVector4 & InColor)
```

Передаёт управление Color.SetValue с аргументами InColor. Сам вызов записан как отдельная инструкция.

AST · строки 307–307

```
307 Вызывает Color.SetValue(InColor)
```

<a id="sym-581673"></a>

## FPCGPointArray::SetSteepness

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 308 · function

```
void FPCGPointArray::SetSteepness(float InSteepness)
```

Передаёт управление Steepness.SetValue с аргументами InSteepness. Сам вызов записан как отдельная инструкция.

AST · строки 308–308

```
308 Вызывает Steepness.SetValue(InSteepness)
```

<a id="sym-581674"></a>

## FPCGPointArray::SetSeed

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 309 · function

```
void FPCGPointArray::SetSeed(int32 InSeed)
```

Передаёт управление Seed.SetValue с аргументами InSeed. Сам вызов записан как отдельная инструкция.

AST · строки 309–309

```
309 Вызывает Seed.SetValue(InSeed)
```

<a id="sym-581675"></a>

## FPCGPointArray::SetMetadataEntry

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 310 · function

```
void FPCGPointArray::SetMetadataEntry(int64 InMetadataEntry)
```

Передаёт управление MetadataEntry.SetValue с аргументами InMetadataEntry. Сам вызов записан как отдельная инструкция.

AST · строки 310–310

```
310 Вызывает MetadataEntry.SetValue(InMetadataEntry)
```

<a id="sym-581676"></a>

## FPCGPointArray::GetTransform

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 312 · function

```
const FTransform & FPCGPointArray::GetTransform(int32 InPointIndex) const
```

Возвращает результат Transform.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 312–312

```
312 Возвращает Transform.GetValue(InPointIndex)
```

<a id="sym-581677"></a>

## FPCGPointArray::GetDensity

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 313 · function

```
float FPCGPointArray::GetDensity(int32 InPointIndex) const
```

Возвращает результат Density.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает Density.GetValue(InPointIndex)
```

<a id="sym-581678"></a>

## FPCGPointArray::GetBoundsMin

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 314 · function

```
const FVector & FPCGPointArray::GetBoundsMin(int32 InPointIndex) const
```

Возвращает результат BoundsMin.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–314

```
314 Возвращает BoundsMin.GetValue(InPointIndex)
```

<a id="sym-581679"></a>

## FPCGPointArray::GetBoundsMax

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 315 · function

```
const FVector & FPCGPointArray::GetBoundsMax(int32 InPointIndex) const
```

Возвращает результат BoundsMax.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 315–315

```
315 Возвращает BoundsMax.GetValue(InPointIndex)
```

<a id="sym-581680"></a>

## FPCGPointArray::GetColor

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 316 · function

```
const FVector4 & FPCGPointArray::GetColor(int32 InPointIndex) const
```

Возвращает результат Color.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–316

```
316 Возвращает Color.GetValue(InPointIndex)
```

<a id="sym-581681"></a>

## FPCGPointArray::GetSteepness

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 317 · function

```
float FPCGPointArray::GetSteepness(int32 InPointIndex) const
```

Возвращает результат Steepness.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает Steepness.GetValue(InPointIndex)
```

<a id="sym-581682"></a>

## FPCGPointArray::GetSeed

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 318 · function

```
int32 FPCGPointArray::GetSeed(int32 InPointIndex) const
```

Возвращает результат Seed.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает Seed.GetValue(InPointIndex)
```

<a id="sym-581683"></a>

## FPCGPointArray::GetMetadataEntry

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 319 · function

```
int64 FPCGPointArray::GetMetadataEntry(int32 InPointIndex) const
```

Возвращает результат MetadataEntry.GetValue с аргументами InPointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает MetadataEntry.GetValue(InPointIndex)
```

<a id="sym-581684"></a>

## FPCGPointArray::GetDensityBounds

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 321 · function

```
FBoxSphereBounds FPCGPointArray::GetDensityBounds(int32 InPointIndex) const
```

AST · строки 321–324

```
323 Возвращает PCGPointHelpers::GetDensityBounds(GetTransform(InPointIndex), GetSteepness(InPointIndex), GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581685"></a>

## FPCGPointArray::GetLocalDensityBounds

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 326 · function

```
FBox FPCGPointArray::GetLocalDensityBounds(int32 InPointIndex) const
```

AST · строки 326–329

```
328 Возвращает PCGPointHelpers::GetLocalDensityBounds(GetSteepness(InPointIndex), GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581686"></a>

## FPCGPointArray::GetLocalBounds

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 331 · function

```
FBox FPCGPointArray::GetLocalBounds(int32 InPointIndex) const
```

AST · строки 331–334

```
333 Возвращает PCGPointHelpers::GetLocalBounds(GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581687"></a>

## FPCGPointArray::GetLocalCenter

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 336 · function

```
FVector FPCGPointArray::GetLocalCenter(int32 InPointIndex) const
```

AST · строки 336–339

```
338 Возвращает PCGPointHelpers::GetLocalCenter(GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581688"></a>

## FPCGPointArray::GetExtents

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 341 · function

```
FVector FPCGPointArray::GetExtents(int32 InPointIndex) const
```

AST · строки 341–344

```
343 Возвращает PCGPointHelpers::GetExtents(GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581689"></a>

## FPCGPointArray::GetScaledExtents

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 346 · function

```
FVector FPCGPointArray::GetScaledExtents(int32 InPointIndex) const
```

AST · строки 346–349

```
348 Возвращает PCGPointHelpers::GetScaledExtents(GetTransform(InPointIndex), GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581690"></a>

## FPCGPointArray::GetLocalSize

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 351 · function

```
FVector FPCGPointArray::GetLocalSize(int32 InPointIndex) const
```

AST · строки 351–354

```
353 Возвращает PCGPointHelpers::GetLocalSize(GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581691"></a>

## FPCGPointArray::GetScaledLocalSize

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 356 · function

```
FVector FPCGPointArray::GetScaledLocalSize(int32 InPointIndex) const
```

AST · строки 356–359

```
358 Возвращает PCGPointHelpers::GetScaledLocalSize(GetTransform(InPointIndex), GetBoundsMin(InPointIndex), GetBoundsMax(InPointIndex))
```

<a id="sym-581692"></a>

## FPCGPointArray::Serialize

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 362 · prototype

```
UE_API bool FPCGPointArray::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0572.md#sym-571343)

Комментарий исходника

```
WithSerializer & WithIdenticalViaEquality needed for this struct to properly serialize
```

<a id="sym-581693"></a>

## FPCGPointArray::CopyPropertiesTo

Plugins/PCG/Source/PCG/Public/PCGPointArray.h, строка 364 · prototype

```
UE_API void FPCGPointArray::CopyPropertiesTo(FPCGPointArray & OutPointArray,int32 InStartReadIndex,int32 InStartWriteIndex,int32 Count,EPCGPointNativeProperties Properties) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571344)

<a id="sym-581694"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Public/PCGPointPropertiesTraits.h, строка 25 · prototype

```
ENUM_CLASS_FLAGS(EPCGPointNativeProperties)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-581695"></a>

## PCGSettings::IsKeyCulled

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 42 · function

```
bool PCGSettings::IsKeyCulled(const TArray<FPCGSettingsAndCulling> & SettingsAndCulling)
```

AST · строки 42–45

```
44 Возвращает Algo::AllOf(SettingsAndCulling, [](const FPCGSettingsAndCulling& SettingsAndCullingPair) { return SettingsAndCullingPair.Value; })
```

<a id="sym-581696"></a>

## PCGSettings::IsKeyCulled::__anon6fb0c2970102

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 44 · function

```
PCGSettings::IsKeyCulled::__anon6fb0c2970102(const FPCGSettingsAndCulling& SettingsAndCullingPair)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает SettingsAndCullingPair.Value
```

<a id="sym-581697"></a>

## FPCGNodeThumbnailProxy::FromAssetPath

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 88 · prototype

```
FPCGNodeThumbnailProxy FPCGNodeThumbnailProxy::FromAssetPath(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0572.md#sym-571359)

<a id="sym-581698"></a>

## FPCGNodeThumbnailProxy::FromTexture

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 89 · prototype

```
FPCGNodeThumbnailProxy FPCGNodeThumbnailProxy::FromTexture(const UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0572.md#sym-571360)

<a id="sym-581699"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 94 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPCGSettingsChanged,UPCGSettings *,EPCGChangeType)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCGSettingsChanged,UPCGSettings *,EPCGChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-581700"></a>

## FPCGSettingsOverridableParam::HasAliases

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 148 · function

```
bool FPCGSettingsOverridableParam::HasAliases() const
```

AST · строки 148–148

```
148 Возвращает !MapOfAliases.IsEmpty()
```

<a id="sym-581701"></a>

## FPCGSettingsOverridableParam::GetPropertyPath

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 153 · prototype

```
FString FPCGSettingsOverridableParam::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571361)

<a id="sym-581702"></a>

## FPCGSettingsOverridableParam::GenerateAllPossibleAliases

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 155 · prototype

```
TArray<FName> FPCGSettingsOverridableParam::GenerateAllPossibleAliases() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571364)

<a id="sym-581703"></a>

## FPCGSettingsOverridableParam::IsHardReferenceOverride

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 158 · prototype

```
bool FPCGSettingsOverridableParam::IsHardReferenceOverride() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571363)

Комментарий исходника

```
Returns true if the last property is an ObjectProperty.
```

<a id="sym-581704"></a>

## FPCGSettingsOverridableParam::GetDisplayPropertyPath

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 161 · prototype

```
FString FPCGSettingsOverridableParam::GetDisplayPropertyPath() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571366)

<a id="sym-581705"></a>

## FPCGSettingsOverridableParam::GetDisplayPropertyPathText

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 162 · prototype

```
FText FPCGSettingsOverridableParam::GetDisplayPropertyPathText() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571367)

<a id="sym-581706"></a>

## FPCGDataTypeInfoSettings::PCG_DECLARE_LEGACY_TYPE_INFO

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 171 · prototype

```
FPCGDataTypeInfoSettings::PCG_DECLARE_LEGACY_TYPE_INFO(EPCGDataType::Settings)
```

[Одноимённые определения макроса](macros.md#macro-1634)

<a id="sym-581707"></a>

## FPCGDataTypeInfoSettings::Hidden

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 174 · function

```
bool FPCGDataTypeInfoSettings::Hidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-581708"></a>

## UPCGSettingsInterface::PCG_ASSIGN_DEFAULT_TYPE_INFO

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 185 · prototype

```
UPCGSettingsInterface::PCG_ASSIGN_DEFAULT_TYPE_INFO(FPCGDataTypeInfoSettings)
```

Явное объявление · строки 185–185

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581709"></a>

## UPCGSettingsInterface::GetSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 189 · prototype

```
const UPCGSettings * UPCGSettingsInterface::GetSettings() const
```

Явное объявление · строки 189–189

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581710"></a>

## UPCGSettingsInterface::IsInstance

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 191 · prototype

```
UE_API bool UPCGSettingsInterface::IsInstance() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571369)

<a id="sym-581711"></a>

## UPCGSettingsInterface::SetEnabled

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 193 · prototype

```
UE_API void UPCGSettingsInterface::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0572.md#sym-571370)

Комментарий исходника

```
Dedicated method to change enable state because some nodes have more complex behavior on enable/disable (such as subgraphs)
```

<a id="sym-581712"></a>

## UPCGSettingsInterface::SetDebugged

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 199 · prototype

```
UE_API bool UPCGSettingsInterface::SetDebugged(bool bInDebugged)
```

[Разбор связанной реализации](symbols-0572.md#sym-571371)

Комментарий исходника

```
Dedicated method to change debug state because some nodes have more complex behavior on enable/disable (such as reroutes).
Returns true if the flag actually changed.
```

<a id="sym-581713"></a>

## UPCGSettingsInterface::IsTemporaryManualEditingEnabled

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 203 · function

```
bool UPCGSettingsInterface::IsTemporaryManualEditingEnabled() const
```

AST · строки 203–203

```
203 Возвращает bTemporaryManualEditingEnabled
```

<a id="sym-581714"></a>

## UPCGSettingsInterface::IsMarkedForManualEditing

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 206 · function

```
bool UPCGSettingsInterface::IsMarkedForManualEditing() const
```

AST · строки 206–206

```
206 Возвращает bMarkedForManualEditing
```

<a id="sym-581715"></a>

## UPCGSettingsInterface::SetTemporaryManualEditingEnabled

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 209 · prototype

```
UE_API void UPCGSettingsInterface::SetTemporaryManualEditingEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0572.md#sym-571372)

Комментарий исходника

```
Marks the node for a one-shot pass of manual edit in the viewport.
```

<a id="sym-581716"></a>

## UPCGSettingsInterface::SetMarkedForManualEditing

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 212 · prototype

```
UE_API void UPCGSettingsInterface::SetMarkedForManualEditing(bool bInMarked)
```

[Разбор связанной реализации](symbols-0572.md#sym-571373)

Комментарий исходника

```
Marks the node for permanent access to manual edit in the viewport.
```

<a id="sym-581717"></a>

## UPCGSettingsInterface::CanBeDisabled

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 217 · function

```
bool UPCGSettingsInterface::CanBeDisabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–217

```
217 Возвращает true
```

<a id="sym-581718"></a>

## UPCGSettingsInterface::CanBeDebugged

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 220 · function

```
bool UPCGSettingsInterface::CanBeDebugged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 220–220

```
220 Возвращает true
```

<a id="sym-581719"></a>

## UPCGSettings::AddToCrc

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 281 · prototype

```
UE_API void UPCGSettings::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571383)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-581720"></a>

## UPCGSettings::GetSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 285 · function

```
UPCGSettings * UPCGSettings::GetSettings()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 285–285

```
285 Возвращает this
```

<a id="sym-581721"></a>

## UPCGSettings::GetSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 286 · function

```
const UPCGSettings * UPCGSettings::GetSettings() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 286–286

```
286 Возвращает this
```

<a id="sym-581722"></a>

## UPCGSettings::PostLoad

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 290 · prototype

```
UE_API void UPCGSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571384)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581723"></a>

## UPCGSettings::Serialize

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 291 · prototype

```
UE_API void UPCGSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0572.md#sym-571386)

<a id="sym-581724"></a>

## UPCGSettings::PostSaveRoot

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 292 · prototype

```
UE_API void UPCGSettings::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571387)

<a id="sym-581725"></a>

## UPCGSettings::PostInitProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 293 · prototype

```
UE_API void UPCGSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0572.md#sym-571385)

<a id="sym-581726"></a>

## UPCGSettings::PostEditUndo

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 295 · prototype

```
UE_API void UPCGSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0572.md#sym-571380)

<a id="sym-581727"></a>

## UPCGSettings::PreSave

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 296 · prototype

```
UE_API void UPCGSettings::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571382)

<a id="sym-581728"></a>

## UPCGSettings::OnOverrideSettingsDuplicated

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 300 · prototype

```
UE_API void UPCGSettings::OnOverrideSettingsDuplicated(bool bSkippedPostLoad)
```

[Разбор связанной реализации](symbols-0572.md#sym-571403)

<a id="sym-581729"></a>

## UPCGSettings::GetElement

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 303 · prototype

```
UE_API FPCGElementPtr UPCGSettings::GetElement() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571404)

Комментарий исходника

```
TODO: check if we need this to be virtual, we don't really need if we're always caching
```

<a id="sym-581730"></a>

## UPCGSettings::CreateNode

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 304 · prototype

```
UE_API UPCGNode * UPCGSettings::CreateNode() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571405)

<a id="sym-581731"></a>

## UPCGSettings::IsNodeToolActive

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 307 · function

```
bool UPCGSettings::IsNodeToolActive() const
```

AST · строки 307–307

```
307 Возвращает bNodeToolActive
```

<a id="sym-581732"></a>

## UPCGSettings::SetNodeToolActive

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 308 · function

```
void UPCGSettings::SetNodeToolActive(bool InActive)
```

Выполняет присваивание bNodeToolActive из InActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–308

```
308 Записывает в bNodeToolActive значение InActive
```

<a id="sym-581733"></a>

## UPCGSettings::GetNodeToolStartBehaviour

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 310 · function

```
EPCGNodeToolStartBehavior UPCGSettings::GetNodeToolStartBehaviour() const
```

AST · строки 310–310

```
310 Возвращает EPCGNodeToolStartBehavior::OnToolStartButton
```

<a id="sym-581734"></a>

## UPCGSettings::AllInputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 314 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::AllInputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571396)

Комментарий исходника

```
Return the concatenation of InputPinProperties, ExecutionDependencyPin, and FillOverridableParamsPins
```

<a id="sym-581735"></a>

## UPCGSettings::AllOutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 317 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::AllOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571400)

Комментарий исходника

```
For symmetry reason, do the same with output pins. For now forward just the call to OutputPinProperties
```

<a id="sym-581736"></a>

## UPCGSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 321 · function

```
bool UPCGSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 321–321

```
321 Возвращает false
```

<a id="sym-581737"></a>

## UPCGSettings::OutputPinsCanBeDeactivated

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 324 · function

```
bool UPCGSettings::OutputPinsCanBeDeactivated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 324–324

```
324 Возвращает false
```

<a id="sym-581738"></a>

## UPCGSettings::GetTypeUnionOfIncidentEdges

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 327 · prototype

```
UE_API EPCGDataType UPCGSettings::GetTypeUnionOfIncidentEdges(const FName & PinLabel) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571397)

<a id="sym-581739"></a>

## UPCGSettings::GetTypeUnionIDOfIncidentEdges

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 331 · prototype

```
UE_API FPCGDataTypeIdentifier UPCGSettings::GetTypeUnionIDOfIncidentEdges(const FName & PinLabel) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571398)

Комментарий исходника

```
Bitwise union of the allowed types of each incident edge on pin. Returns None if no common bits, or no edges.
```

<a id="sym-581740"></a>

## UPCGSettings::GetTypeUnionIDOfAllIncidentEdges

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 334 · prototype

```
UE_API FPCGDataTypeIdentifier UPCGSettings::GetTypeUnionIDOfAllIncidentEdges(TConstArrayView<FName> PinLabels) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571399)

Комментарий исходника

```
Bitwise union of the allowed types of each incident edge on pin. Returns None if no common bits, or no edges.
```

<a id="sym-581741"></a>

## UPCGSettings::DefaultInputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 338 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::DefaultInputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571401)

Комментарий исходника

```
Internal functions, should not be used by any user.
Return a different subset for input/output pin properties, in case of a default object.
```

<a id="sym-581742"></a>

## UPCGSettings::DefaultOutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 339 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::DefaultOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571402)

<a id="sym-581743"></a>

## UPCGSettings::operator ==

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 341 · prototype

```
UE_API bool UPCGSettings::operator ==(const UPCGSettings & Other) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571375)

<a id="sym-581744"></a>

## UPCGSettings::UseSeed

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 346 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UPCGSettings::UseSeed() const
```

AST · строки 346–346

```
346 Возвращает bUseSeed
```

<a id="sym-581745"></a>

## UPCGSettings::GetSeed

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 350 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS int UPCGSettings::GetSeed(const IPCGGraphExecutionSource * InExecutionSource=nullptr) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571406)

Комментарий исходника

```
Get the seed, combined with optional ExecutionSource seed
```

<a id="sym-581746"></a>

## UPCGSettings::GetCachedCrc

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 353 · prototype

```
UE_API const FPCGCrc & UPCGSettings::GetCachedCrc() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571437)

<a id="sym-581747"></a>

## UPCGSettings::GetSettingsCrc

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 355 · prototype

```
UE_API FPCGCrc UPCGSettings::GetSettingsCrc() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571438)

<a id="sym-581748"></a>

## UPCGSettings::ShouldDrawNodeCompact

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 359 · function

```
bool UPCGSettings::ShouldDrawNodeCompact() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 359–359

```
359 Возвращает false
```

<a id="sym-581749"></a>

## UPCGSettings::ShouldShowCompactNodeTitle

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 361 · function

```
bool UPCGSettings::ShouldShowCompactNodeTitle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 361–361

```
361 Возвращает true
```

<a id="sym-581750"></a>

## UPCGSettings::GetCompactNodeIcon

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 363 · function

```
bool UPCGSettings::GetCompactNodeIcon(FName & OutCompactNodeIcon) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 363–363

```
363 Возвращает false
```

<a id="sym-581751"></a>

## UPCGSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 365 · prototype

```
UE_API bool UPCGSettings::CanUserEditTitle() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571415)

Комментарий исходника

```
Returns whether the user can directly interact with the node name
```

<a id="sym-581752"></a>

## UPCGSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 368 · prototype

```
UE_API void UPCGSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0572.md#sym-571416)

Комментарий исходника

```
UpdatePins will kick off invalid edges, so this is useful for moving edges around in case of pin changes.
```

<a id="sym-581753"></a>

## UPCGSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 370 · prototype

```
UE_API void UPCGSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0572.md#sym-571376)

Комментарий исходника

```
Any final migration/recovery that can be done after pins are finalized. This function should also set DataVersion to LatestVersion.
```

<a id="sym-581754"></a>

## UPCGSettings::ApplyStructuralDeprecation

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 373 · prototype

```
UE_API void UPCGSettings::ApplyStructuralDeprecation(UPCGNode * InOutNode)
```

[Разбор связанной реализации](symbols-0572.md#sym-571417)

Комментарий исходника

```
If settings require structural changes, this will apply them
```

<a id="sym-581755"></a>

## UPCGSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 375 · function

```
FName UPCGSettings::GetDefaultNodeName() const
```

AST · строки 375–375

```
375 Возвращает NAME_None
```

<a id="sym-581756"></a>

## UPCGSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 376 · function

```
FText UPCGSettings::GetDefaultNodeTitle() const
```

AST · строки 376–376

```
376 Возвращает FText::FromName(GetDefaultNodeName())
```

<a id="sym-581757"></a>

## UPCGSettings::GetNodeTitleAliases

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 379 · function

```
TArray<FText> UPCGSettings::GetNodeTitleAliases() const
```

AST · строки 379–379

```
379 Возвращает {}
```

<a id="sym-581758"></a>

## UPCGSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 381 · function

```
FText UPCGSettings::GetNodeTooltipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает FText::GetEmpty()
```

<a id="sym-581759"></a>

## UPCGSettings::GetNodeTitleColor

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 382 · function

```
FLinearColor UPCGSettings::GetNodeTitleColor() const
```

AST · строки 382–382

```
382 Возвращает FLinearColor::White
```

<a id="sym-581760"></a>

## UPCGSettings::GetNodeThumbnail

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 383 · function

```
TOptional<FPCGNodeThumbnailProxy> UPCGSettings::GetNodeThumbnail() const
```

AST · строки 383–383

```
383 Возвращает {}
```

<a id="sym-581761"></a>

## UPCGSettings::GetType

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 384 · function

```
EPCGSettingsType UPCGSettings::GetType() const
```

AST · строки 384–384

```
384 Возвращает EPCGSettingsType::Generic
```

<a id="sym-581762"></a>

## UPCGSettings::GetPinLabelStyle

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 387 · function

```
bool UPCGSettings::GetPinLabelStyle(const UPCGPin * InPin,FName & OutLabelStyle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 387–387

```
387 Возвращает false
```

<a id="sym-581763"></a>

## UPCGSettings::GetPinExtraIcon

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 390 · prototype

```
UE_API bool UPCGSettings::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571379)

Комментарий исходника

```
Can override to add a custom icon next to the pin label (and an optional tooltip). Return false if no override is available.
```

<a id="sym-581764"></a>

## UPCGSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 393 · function

```
void UPCGSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 393–393

```
393 Пустое тело функции.
```

<a id="sym-581765"></a>

## UPCGSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 396 · function

```
bool UPCGSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 396–396

```
396 Возвращает false
```

<a id="sym-581766"></a>

## UPCGSettings::GetJumpTargetForDoubleClick

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 402 · prototype

```
UE_API UObject * UPCGSettings::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571388)

Комментарий исходника

```
Override this class to provide an UObject to jump to in case of double click on node
 ie. returning a blueprint instance will open the given blueprint in its editor.
 By default, it will return the underlying class, to try to jump to its header in code
```

<a id="sym-581767"></a>

## UPCGSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 405 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGSettings::GetPreconfiguredInfo() const
```

AST · строки 405–405

```
405 Возвращает {}
```

<a id="sym-581768"></a>

## UPCGSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 408 · function

```
bool UPCGSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 408–408

```
408 Возвращает false
```

<a id="sym-581769"></a>

## UPCGSettings::GroupPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 411 · function

```
bool UPCGSettings::GroupPreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 411–411

```
411 Возвращает true
```

<a id="sym-581770"></a>

## UPCGSettings::GetConversionInfo

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 414 · function

```
TArray<FPCGPreconfiguredInfo> UPCGSettings::GetConversionInfo() const
```

AST · строки 414–414

```
414 Возвращает {}
```

<a id="sym-581771"></a>

## UPCGSettings::PostPaste

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 417 · prototype

```
UE_API void UPCGSettings::PostPaste()
```

[Разбор связанной реализации](symbols-0572.md#sym-571413)

Комментарий исходника

```
Perform post-operations when an editor node is copied
```

<a id="sym-581772"></a>

## UPCGSettings::CanUseExecutionDependencyPinForCulling

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 421 · prototype

```
bool UPCGSettings::CanUseExecutionDependencyPinForCulling() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571414)

Комментарий исходника

```
Returns whether the execution dependency pin can be configured to be used for culling.
```

<a id="sym-581773"></a>

## UPCGSettings::SanitizeNodeTitle

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 424 · function

```
bool UPCGSettings::SanitizeNodeTitle(FName & InOutName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 424–424

```
424 Возвращает false
```

<a id="sym-581774"></a>

## UPCGSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 428 · function

```
FString UPCGSettings::GetAdditionalTitleInformation() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает FString()
```

<a id="sym-581775"></a>

## UPCGSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 431 · function

```
bool UPCGSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 431–431

```
431 Возвращает false
```

<a id="sym-581776"></a>

## UPCGSettings::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 434 · prototype

```
UE_API bool UPCGSettings::IsPropertyOverriddenByPin(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571418)

Комментарий исходника

```
Returns true if the given property is overridden by graph parameters
```

<a id="sym-581777"></a>

## UPCGSettings::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 437 · prototype

```
UE_API bool UPCGSettings::IsPropertyOverriddenByPin(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571420)

Комментарий исходника

```
Returns true if the base property, given by name, is overridden by graph parameters
```

<a id="sym-581778"></a>

## UPCGSettings::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 440 · prototype

```
UE_API bool UPCGSettings::IsPropertyOverriddenByPin(const TArrayView<const FName> & PropertyNameChain) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571421)

Комментарий исходника

```
Returns true if the property, given by chain of property names, is overridden by graph parameters
```

<a id="sym-581779"></a>

## UPCGSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 442 · function

```
void UPCGSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-581780"></a>

## UPCGSettings::AdditionalTaskName

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 445 · function

```
FName UPCGSettings::AdditionalTaskName() const
```

AST · строки 445–445

```
445 Возвращает FName(GetAdditionalTitleInformation())
```

<a id="sym-581781"></a>

## UPCGSettings::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 450 · function

```
bool UPCGSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

AST · строки 450–450

```
450 Возвращает InPin && InPin->Properties.IsRequiredPin()
```

<a id="sym-581782"></a>

## UPCGSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 453 · prototype

```
UE_API bool UPCGSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571423)

Комментарий исходника

```
Returns true if InPin is in use by node (assuming node enabled). Can be used to communicate when a pin is not in use to user.
```

<a id="sym-581783"></a>

## UPCGSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 456 · function

```
bool UPCGSettings::IsPinStaticallyActive(const FName & OutputPinLabel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 456–456

```
456 Возвращает true
```

<a id="sym-581784"></a>

## UPCGSettings::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 461 · function

```
bool UPCGSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 461–461

```
461 Возвращает true
```

<a id="sym-581785"></a>

## UPCGSettings::OnlyPassThroughOneEdgeWhenDisabled

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 464 · function

```
bool UPCGSettings::OnlyPassThroughOneEdgeWhenDisabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 464–464

```
464 Возвращает false
```

<a id="sym-581786"></a>

## UPCGSettings::DoesPinSupportPassThrough

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 467 · prototype

```
UE_API bool UPCGSettings::DoesPinSupportPassThrough(UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571425)

Комментарий исходника

```
By default, the first non-Advanced pin that supports pass-through will be selected.
```

<a id="sym-581787"></a>

## UPCGSettings::GetCurrentPinTypes

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 470 · prototype

```
UE_API EPCGDataType UPCGSettings::GetCurrentPinTypes(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571426)

<a id="sym-581788"></a>

## UPCGSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 475 · prototype

```
UE_API FPCGDataTypeIdentifier UPCGSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571427)

Комментарий исходника

```
Returns the current pin types, which can either be the static types from the pin properties, or a dynamic type based on connected edges.
By default we set output pin types to the union of the default input pin incident edge types, if it is dynamic and the default input exists.
```

<a id="sym-581789"></a>

## UPCGSettings::ConvertNode

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 478 · function

```
bool UPCGSettings::ConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 478–478

```
478 Возвращает false
```

<a id="sym-581790"></a>

## UPCGSettings::GetStableUID

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 508 · function

```
uint64 UPCGSettings::GetStableUID() const
```

Выбирает возвращаемое выражение по условию OriginalSettings. При истинном условии вычисляется OriginalSettings->UID, при ложном — UID.

AST · строки 508–508

```
508 Возвращает OriginalSettings ? OriginalSettings->UID : UID
```

<a id="sym-581791"></a>

## UPCGSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 514 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571389)

Комментарий исходника

```
Returns an array of all the input pin properties. You should not add manually a "params" pin, it is handled automatically by FillOverridableParamsPins
```

<a id="sym-581792"></a>

## UPCGSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 515 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571390)

<a id="sym-581793"></a>

## UPCGSettings::BP_GetTypeUnionOfIncidentEdges

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 522 · function

```
int32 UPCGSettings::BP_GetTypeUnionOfIncidentEdges(const FName & PinLabel) const
```

AST с фрагментами · строки 522–527

```
524 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return static_cast<int32>(GetTypeUnionOfIncidentEdges(PinLabel));
526 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-581794"></a>

## UPCGSettings::CreateElement

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 529 · prototype

```
FPCGElementPtr UPCGSettings::CreateElement() const
```

Явное объявление · строки 529–529

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581795"></a>

## UPCGSettings::GetUserCustomVersionGuid

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 532 · function

```
FGuid UPCGSettings::GetUserCustomVersionGuid()
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает FGuid()
```

<a id="sym-581796"></a>

## UPCGSettings::GetTypeNameHash

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 535 · prototype

```
UE_API uint32 UPCGSettings::GetTypeNameHash() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571374)

Комментарий исходника

```
Can be overriden by child class if they ever got renamed to avoid changing the default seed for this one. Otherwise default is hash of the class name.
```

<a id="sym-581797"></a>

## UPCGSettings::OnOverrideSettingsDuplicatedInternal

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 538 · function

```
void UPCGSettings::OnOverrideSettingsDuplicatedInternal(bool bSkippedPostLoad)
```

Границы Ctags · строки 538–538

```
538 Пустое тело функции.
```

<a id="sym-581798"></a>

## UPCGSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 541 · prototype

```
UE_API void UPCGSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571407)

<a id="sym-581799"></a>

## UPCGSettings::IsStructuralProperty

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 544 · function

```
bool UPCGSettings::IsStructuralProperty(const FName & InPropertyName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 544–544

```
544 Возвращает false
```

<a id="sym-581800"></a>

## UPCGSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 547 · prototype

```
UE_API EPCGChangeType UPCGSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571408)

Комментарий исходника

```
Gets the change impact for a given property. Can be used to signal structural or cosmetic node changes for example - calls the named version by default.
```

<a id="sym-581801"></a>

## UPCGSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 550 · prototype

```
UE_API EPCGChangeType UPCGSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571409)

Комментарий исходника

```
Gets the change impact for a given property. Can be used to signal structural or cosmetic node changes for example.
```

<a id="sym-581802"></a>

## UPCGSettings::DirtyCache

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 553 · prototype

```
UE_API void UPCGSettings::DirtyCache()
```

[Разбор связанной реализации](symbols-0572.md#sym-571410)

Комментарий исходника

```
Method that can be called to dirty the cache data from this settings objects if the operator== does not allow to detect changes
```

<a id="sym-581803"></a>

## UPCGSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 556 · prototype

```
UE_API bool UPCGSettings::CanEditChange(const FEditPropertyChain & InPropertyChain) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571411)

Комментарий исходника

```
We need the more complex function (with PropertyChain) to detect child properties in structs, if they are overridable
```

<a id="sym-581804"></a>

## UPCGSettings::CanEditChange

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 559 · prototype

```
UE_API bool UPCGSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571412)

Комментарий исходника

```
Passthrough for the simpler method, to avoid modifying the child settings already overriding this method.
```

<a id="sym-581805"></a>

## UPCGSettings::DefaultPointInputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 567 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::DefaultPointInputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571441)

Комментарий исходника

```
Methods to remove boilerplate code across settings
```

<a id="sym-581806"></a>

## UPCGSettings::DefaultPointOutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 568 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettings::DefaultPointOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571442)

<a id="sym-581807"></a>

## UPCGSettings::OverridableParams

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 586 · function

```
const TArray<FPCGSettingsOverridableParam> & UPCGSettings::OverridableParams() const
```

Границы Ctags · строки 586–586

```
586 Возвращает CachedOverridableParams
```

<a id="sym-581808"></a>

## UPCGSettings::HasOverridableParams

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 589 · function

```
bool UPCGSettings::HasOverridableParams() const
```

AST · строки 589–589

```
589 Возвращает !CachedOverridableParams.IsEmpty()
```

<a id="sym-581809"></a>

## UPCGSettings::HasOverridableParam

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 592 · prototype

```
UE_API bool UPCGSettings::HasOverridableParam(FName InParamName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571391)

Комментарий исходника

```
Checks if a label matches an overridable param
```

<a id="sym-581810"></a>

## UPCGSettings::RequiresDataFromPreTask

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 595 · function

```
bool UPCGSettings::RequiresDataFromPreTask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 595–595

```
595 Возвращает false
```

<a id="sym-581811"></a>

## UPCGSettings::CreateEmptyPropertyBagInstance

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 598 · prototype

```
FInstancedPropertyBag UPCGSettings::CreateEmptyPropertyBagInstance() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571393)

Комментарий исходника

```
Creates an empty property bag instance from this settings. Values will be default initialized, not set from the settings instance.
```

<a id="sym-581812"></a>

## UPCGSettings::FillOverridableParamsPins

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 602 · prototype

```
UE_API void UPCGSettings::FillOverridableParamsPins(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571395)

Комментарий исходника

```
Iterate over OverridableParams to automatically add param pins to the list.
```

<a id="sym-581813"></a>

## UPCGSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 606 · prototype

```
UE_API TArray<FPCGSettingsOverridableParam> UPCGSettings::GatherOverridableParams() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571428)

Комментарий исходника

```
Can be overridden to add more custom params (like in BP).
```

<a id="sym-581814"></a>

## UPCGSettings::InitializeCachedOverridableParams

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 614 · prototype

```
UE_API void UPCGSettings::InitializeCachedOverridableParams(bool bReset=false)
```

[Разбор связанной реализации](symbols-0572.md#sym-571434)

Комментарий исходника

```
Called after intialization to construct the list of all overridable params. 
In Editor, it will first gather all the overridable properties names and labels, based on their metadata.
Can request a "reset" if something changed in the settings.
And then, in Editor and Runtime, will gather the FProperty*.
```

<a id="sym-581815"></a>

## UPCGSettings::InitializeOverriddenSettingsPropertyBag

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 618 · prototype

```
void UPCGSettings::InitializeOverriddenSettingsPropertyBag()
```

[Разбор связанной реализации](symbols-0572.md#sym-571435)

Комментарий исходника

```
Builds and caches the overridden settings property bag.
```

<a id="sym-581816"></a>

## UPCGSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 624 · prototype

```
UE_API void UPCGSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571436)

Комментарий исходника

```
There is a weird issue where the BP class is not set correctly in some Server cases.
We can try to recover if the PropertyClass is null.
```

<a id="sym-581817"></a>

## UPCGSettings::HasAnyOverridableHardReferences

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 642 · function

```
bool UPCGSettings::HasAnyOverridableHardReferences() const
```

AST · строки 642–642

```
642 Возвращает bHasAnyOverridableHardReferences
```

<a id="sym-581818"></a>

## UPCGSettings::ShouldExecuteOnGPU

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 648 · prototype

```
UE_API bool UPCGSettings::ShouldExecuteOnGPU() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571433)

Комментарий исходника

```
Whether this node should be executed on the GPU.
```

<a id="sym-581819"></a>

## UPCGSettings::SetExecuteOnGPU

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 652 · function

```
void UPCGSettings::SetExecuteOnGPU(bool bValue)
```

Выполняет присваивание bExecuteOnGPU из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 652–652

```
652 Записывает в bExecuteOnGPU значение bValue
```

<a id="sym-581820"></a>

## UPCGSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 656 · prototype

```
UE_API void UPCGSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571430)

Комментарий исходника

```
Create the GPU kernels and kernel edges that should execute for this node.
```

<a id="sym-581821"></a>

## UPCGSettings::CreateKernels

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 659 · function

```
void UPCGSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

AST · строки 659–659

```
659 Пустое тело функции.
```

<a id="sym-581822"></a>

## UPCGSettings::DisplayExecuteOnGPUSetting

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 662 · function

```
bool UPCGSettings::DisplayExecuteOnGPUSetting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 662–662

```
662 Возвращает false
```

<a id="sym-581823"></a>

## UPCGSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 665 · prototype

```
UE_API bool UPCGSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo=nullptr) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571432)

Комментарий исходника

```
Whether this node is GPU-friendly: either it has a GPU execution backend, or it runs on CPU but does not force GPU data readbacks or uploads.
```

<a id="sym-581824"></a>

## UPCGSettings::HasExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 671 · function

```
bool UPCGSettings::HasExecutionDependencyPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 671–671

```
671 Возвращает true
```

<a id="sym-581825"></a>

## UPCGSettings::DisplayExecuteOnGPUSettingCondition

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 676 · prototype

```
UE_API bool UPCGSettings::DisplayExecuteOnGPUSettingCondition() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571431)

<a id="sym-581826"></a>

## UPCGSettings::AddExecutionDependencyPin

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 680 · prototype

```
UE_API void UPCGSettings::AddExecutionDependencyPin(TArray<FPCGPinProperties> & OutPins) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571394)

Комментарий исходника

```
Adds the universal Execution Dependency pin to the node's pin properties.
```

<a id="sym-581827"></a>

## UPCGSettings::CacheCrc

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 716 · prototype

```
UE_API void UPCGSettings::CacheCrc()
```

[Разбор связанной реализации](symbols-0572.md#sym-571439)

Комментарий исходника

```
Calculate Crc for these settings and save it.
```

<a id="sym-581828"></a>

## UPCGSettings::OnSettingsChanged

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 720 · prototype

```
void UPCGSettings::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0572.md#sym-571440)

Комментарий исходника

```
Self-subscribing handler that invalidates CachedCrc whenever OnSettingsChangedDelegate fires.
```

<a id="sym-581829"></a>

## UPCGSettings::BuildCachedPins

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 732 · prototype

```
FPCGAssetCachedPins UPCGSettings::BuildCachedPins() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571381)

Комментарий исходника

```
Builds and returns list of pins as visible for graph creation purposes.
```

<a id="sym-581830"></a>

## UPCGSettings::IsKernelValid

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 737 · function

```
bool UPCGSettings::IsKernelValid(FPCGContext * InContext=nullptr,bool bQuiet=true) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 737–737

```
737 Возвращает false
```

<a id="sym-581831"></a>

## UPCGSettings::GetCookedKernelSource

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 739 · function

```
FString UPCGSettings::GetCookedKernelSource(const class UPCGComputeGraph * InComputeGraph) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–739

```
739 Возвращает FString()
```

<a id="sym-581832"></a>

## UPCGSettings::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 741 · function

```
void UPCGSettings::GetKernelAttributeKeys(TArray<struct FPCGKernelAttributeKey> & OutKeys) const
```

AST · строки 741–741

```
741 Пустое тело функции.
```

<a id="sym-581833"></a>

## UPCGSettings::AddStaticCreatedStrings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 743 · function

```
void UPCGSettings::AddStaticCreatedStrings(TArray<FString> & InOutStringTable) const
```

Границы Ctags · строки 743–743

```
743 Пустое тело функции.
```

<a id="sym-581834"></a>

## UPCGSettings::ComputeKernelThreadCount

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 745 · function

```
int UPCGSettings::ComputeKernelThreadCount(const class UPCGDataBinding * Binding) const
```

AST · строки 745–745

```
745 Возвращает 0
```

<a id="sym-581835"></a>

## UPCGSettings::ComputeOutputPinDataDesc

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 747 · function

```
bool UPCGSettings::ComputeOutputPinDataDesc(const FName & OutputPinLabel,const class UPCGDataBinding * InBinding,struct FPCGDataCollectionDesc & OutDesc) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 747–747

```
747 Возвращает false
```

<a id="sym-581836"></a>

## UPCGSettings::ComputeOutputPinDataDesc

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 749 · function

```
bool UPCGSettings::ComputeOutputPinDataDesc(const UPCGPin * OutputPin,const class UPCGDataBinding * InBinding,struct FPCGDataCollectionDesc & OutDesc) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 749–749

```
749 Возвращает false
```

<a id="sym-581837"></a>

## UPCGSettings::DoesOutputPinRequireElementCounters

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 751 · function

```
bool UPCGSettings::DoesOutputPinRequireElementCounters(const UPCGPin * OutputPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 751–751

```
751 Возвращает false
```

<a id="sym-581838"></a>

## UPCGSettings::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 754 · function

```
void UPCGSettings::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<class UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 754–754

```
754 Пустое тело функции.
```

<a id="sym-581839"></a>

## UPCGSettings::CreateAdditionalOutputDataInterfaces

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 756 · function

```
void UPCGSettings::CreateAdditionalOutputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<class UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 756–756

```
756 Пустое тело функции.
```

<a id="sym-581840"></a>

## UPCGSettings::CreateAdditionalOutputDataInterfaces

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 758 · function

```
void UPCGSettings::CreateAdditionalOutputDataInterfaces(TArray<TObjectPtr<class UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 758–758

```
758 Пустое тело функции.
```

<a id="sym-581841"></a>

## UPCGSettings::GetDataLabels

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 760 · function

```
void UPCGSettings::GetDataLabels(FName InPinLabel,TArray<FString> & OutDataLabels) const
```

AST · строки 760–760

```
760 Пустое тело функции.
```

<a id="sym-581842"></a>

## UPCGSettingsInstance::GetSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 771 · function

```
UPCGSettings * UPCGSettingsInstance::GetSettings()
```

Возвращает результат Settings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–771

```
771 Возвращает Settings.Get()
```

<a id="sym-581843"></a>

## UPCGSettingsInstance::GetSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 772 · function

```
const UPCGSettings * UPCGSettingsInstance::GetSettings() const
```

Возвращает результат Settings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–772

```
772 Возвращает Settings.Get()
```

<a id="sym-581844"></a>

## UPCGSettingsInstance::PostLoad

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 776 · prototype

```
UE_API void UPCGSettingsInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571443)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-581845"></a>

## UPCGSettingsInstance::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 777 · prototype

```
UE_API void UPCGSettingsInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0572.md#sym-571444)

<a id="sym-581846"></a>

## UPCGSettingsInstance::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 778 · prototype

```
UE_API void UPCGSettingsInstance::PostEditImport()
```

[Разбор связанной реализации](symbols-0572.md#sym-571445)

<a id="sym-581847"></a>

## UPCGSettingsInstance::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 781 · prototype

```
UE_API void UPCGSettingsInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571447)

<a id="sym-581848"></a>

## UPCGSettingsInstance::SetSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 785 · prototype

```
UE_API void UPCGSettingsInstance::SetSettings(UPCGSettings * InSettings)
```

[Разбор связанной реализации](symbols-0572.md#sym-571446)

<a id="sym-581849"></a>

## UPCGSettingsInstance::OnSettingsChanged

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 789 · prototype

```
UE_API void UPCGSettingsInstance::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0572.md#sym-571448)

<a id="sym-581850"></a>

## UPCGSettingsInstance::PostSettingsChanged

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 791 · prototype

```
UE_API void UPCGSettingsInstance::PostSettingsChanged()
```

[Разбор связанной реализации](symbols-0572.md#sym-571449)

<a id="sym-581851"></a>

## UPCGTrivialSettings::UPCGTrivialSettings

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 811 · prototype

```
UPCGTrivialSettings::UPCGTrivialSettings()
```

[Разбор связанной реализации](symbols-0572.md#sym-571450)

<a id="sym-581852"></a>

## UPCGTrivialSettings::CreateElement

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 815 · prototype

```
FPCGElementPtr UPCGTrivialSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571451)

Комментарий исходника

```
~UPCGSettings implementation
```

<a id="sym-581853"></a>

## FPCGTrivialElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 821 · prototype

```
bool FPCGTrivialElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571452)

<a id="sym-581854"></a>

## FPCGTrivialElement::IsPassthrough

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 822 · function

```
bool FPCGTrivialElement::IsPassthrough(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 822–822

```
822 Возвращает true
```

<a id="sym-581855"></a>

## FPCGTrivialElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 823 · function

```
bool FPCGTrivialElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 823–823

```
823 Возвращает true
```

<a id="sym-581856"></a>

## FPCGTrivialElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/PCGSettings.h, строка 824 · function

```
bool FPCGTrivialElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 824–824

```
824 Возвращает true
```

<a id="sym-581857"></a>

## UPCGSettingsWithDynamicInputs::GetDynamicInputPinsBaseLabel

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 20 · function

```
FName UPCGSettingsWithDynamicInputs::GetDynamicInputPinsBaseLabel() const
```

AST · строки 20–20

```
20 Возвращает NAME_None
```

<a id="sym-581858"></a>

## UPCGSettingsWithDynamicInputs::CustomPropertiesAreValid

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 24 · function

```
bool UPCGSettingsWithDynamicInputs::CustomPropertiesAreValid(const FPCGPinProperties & CustomProperties)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-581859"></a>

## UPCGSettingsWithDynamicInputs::OnUserAddDynamicInputPin

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 27 · prototype

```
UE_API void UPCGSettingsWithDynamicInputs::OnUserAddDynamicInputPin()
```

[Разбор связанной реализации](symbols-0572.md#sym-571454)

Комментарий исходника

```
User driven event to add a dynamic source pin
```

<a id="sym-581860"></a>

## UPCGSettingsWithDynamicInputs::AddDefaultDynamicInputPin

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 29 · prototype

```
void UPCGSettingsWithDynamicInputs::AddDefaultDynamicInputPin()
```

Явное объявление · строки 29–29

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581861"></a>

## UPCGSettingsWithDynamicInputs::CanUserRemoveDynamicInputPin

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 31 · prototype

```
UE_API bool UPCGSettingsWithDynamicInputs::CanUserRemoveDynamicInputPin(int32 PinIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571455)

Комментарий исходника

```
Check if the pin to remove is dynamic
```

<a id="sym-581862"></a>

## UPCGSettingsWithDynamicInputs::OnUserRemoveDynamicInputPin

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 33 · prototype

```
UE_API void UPCGSettingsWithDynamicInputs::OnUserRemoveDynamicInputPin(UPCGNode * InOutNode,int32 PinIndex)
```

[Разбор связанной реализации](symbols-0572.md#sym-571456)

Комментарий исходника

```
User driven event to remove a dynamic source pin
```

<a id="sym-581863"></a>

## UPCGSettingsWithDynamicInputs::GetStaticInputPinNum

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 36 · prototype

```
UE_API int32 UPCGSettingsWithDynamicInputs::GetStaticInputPinNum() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571457)

Комментарий исходника

```
Get the number of static input pins.
```

<a id="sym-581864"></a>

## UPCGSettingsWithDynamicInputs::GetDynamicInputPinNum

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 38 · function

```
int32 UPCGSettingsWithDynamicInputs::GetDynamicInputPinNum() const
```

Возвращает результат DynamicInputPinProperties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает DynamicInputPinProperties.Num()
```

<a id="sym-581865"></a>

## UPCGSettingsWithDynamicInputs::GetNodeDefinedPinLabels

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 42 · prototype

```
UE_API TArray<FName> UPCGSettingsWithDynamicInputs::GetNodeDefinedPinLabels() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571459)

Комментарий исходника

```
Get an array of pin labels to the pins defined by the settings. I.e. Not overrides, advanced pins, etc.
```

<a id="sym-581866"></a>

## UPCGSettingsWithDynamicInputs::AddDynamicInputPin

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 47 · prototype

```
UE_API void UPCGSettingsWithDynamicInputs::AddDynamicInputPin(FPCGPinProperties && CustomProperties)
```

[Разбор связанной реализации](symbols-0572.md#sym-571458)

Комментарий исходника

```
Add a new dynamic source pin with the specified properties
```

<a id="sym-581867"></a>

## UPCGSettingsWithDynamicInputs::StaticInputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 51 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettingsWithDynamicInputs::StaticInputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571461)

Комментарий исходника

```
The input pin properties that are statically defined by the client class
```

<a id="sym-581868"></a>

## UPCGSettingsWithDynamicInputs::InputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSettingsWithDynamicInputs.h, строка 59 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGSettingsWithDynamicInputs::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571453)

Комментарий исходника

```
A concatenation of the static and dynamic input pin properties
```

<a id="sym-581869"></a>

## UPCGBaseSubgraphSettings::GetSubgraph

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 27 · prototype

```
UE_API UPCGGraph * UPCGBaseSubgraphSettings::GetSubgraph() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571465)

<a id="sym-581870"></a>

## UPCGBaseSubgraphSettings::GetSubgraphInterface

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 28 · function

```
UPCGGraphInterface * UPCGBaseSubgraphSettings::GetSubgraphInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-581871"></a>

## UPCGBaseSubgraphSettings::GetOriginalSubgraphInterface

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 32 · function

```
UPCGGraphInterface * UPCGBaseSubgraphSettings::GetOriginalSubgraphInterface() const
```

Возвращает результат GetSubgraphInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GetSubgraphInterface()
```

<a id="sym-581872"></a>

## UPCGBaseSubgraphSettings::IsDynamicGraph

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 35 · function

```
bool UPCGBaseSubgraphSettings::IsDynamicGraph() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-581873"></a>

## UPCGBaseSubgraphSettings::SetSubgraph

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 39 · prototype

```
UE_API void UPCGBaseSubgraphSettings::SetSubgraph(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0572.md#sym-571470)

Комментарий исходника

```
Use this method from the outside to set the subgraph, as it will connect editor callbacks
```

<a id="sym-581874"></a>

## UPCGBaseSubgraphSettings::GetSubgraphOverride

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 41 · function

```
UPCGGraphInterface * UPCGBaseSubgraphSettings::GetSubgraphOverride() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-581875"></a>

## UPCGBaseSubgraphSettings::PostLoad

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 45 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571467)

Комментарий исходника

```
~Begin UObject interface implementation
```

<a id="sym-581876"></a>

## UPCGBaseSubgraphSettings::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 46 · prototype

```
UE_API void UPCGBaseSubgraphSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-0572.md#sym-571471)

<a id="sym-581877"></a>

## UPCGBaseSubgraphSettings::PostDuplicate

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 47 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0572.md#sym-571468)

<a id="sym-581878"></a>

## UPCGBaseSubgraphSettings::PostEditImport

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 48 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PostEditImport()
```

[Разбор связанной реализации](symbols-0572.md#sym-571469)

<a id="sym-581879"></a>

## UPCGBaseSubgraphSettings::PostInitProperties

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 49 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0572.md#sym-571466)

<a id="sym-581880"></a>

## UPCGBaseSubgraphSettings::PreEditUndo

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 52 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PreEditUndo()
```

[Разбор связанной реализации](symbols-0572.md#sym-571472)

<a id="sym-581881"></a>

## UPCGBaseSubgraphSettings::PostEditUndo

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 53 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0572.md#sym-571473)

<a id="sym-581882"></a>

## UPCGBaseSubgraphSettings::PreEditChange

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 54 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0572.md#sym-571474)

<a id="sym-581883"></a>

## UPCGBaseSubgraphSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 55 · prototype

```
UE_API void UPCGBaseSubgraphSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571475)

<a id="sym-581884"></a>

## UPCGBaseSubgraphSettings::RequiresDataFromPreTask

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 61 · function

```
bool UPCGBaseSubgraphSettings::RequiresDataFromPreTask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-581885"></a>

## UPCGBaseSubgraphSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 62 · function

```
bool UPCGBaseSubgraphSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-581886"></a>

## UPCGBaseSubgraphSettings::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 65 · function

```
bool UPCGBaseSubgraphSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-581887"></a>

## UPCGBaseSubgraphSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 69 · prototype

```
UE_API void UPCGBaseSubgraphSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571476)

<a id="sym-581888"></a>

## UPCGBaseSubgraphSettings::CanDynamicallyTrackKeys

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 70 · function

```
bool UPCGBaseSubgraphSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-581889"></a>

## UPCGBaseSubgraphSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 71 · prototype

```
UE_API EPCGChangeType UPCGBaseSubgraphSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571477)

<a id="sym-581890"></a>

## UPCGBaseSubgraphSettings::InputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 74 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGBaseSubgraphSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571479)

<a id="sym-581891"></a>

## UPCGBaseSubgraphSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 75 · prototype

```
UE_API TArray<FPCGPinProperties> UPCGBaseSubgraphSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571480)

<a id="sym-581892"></a>

## UPCGBaseSubgraphSettings::SetSubgraphInternal

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 78 · function

```
void UPCGBaseSubgraphSettings::SetSubgraphInternal(UPCGGraphInterface * InGraph)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-581893"></a>

## UPCGBaseSubgraphSettings::SetupCallbacks

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 81 · prototype

```
UE_API void UPCGBaseSubgraphSettings::SetupCallbacks()
```

[Разбор связанной реализации](symbols-0572.md#sym-571463)

<a id="sym-581894"></a>

## UPCGBaseSubgraphSettings::TeardownCallbacks

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 82 · prototype

```
UE_API void UPCGBaseSubgraphSettings::TeardownCallbacks()
```

[Разбор связанной реализации](symbols-0572.md#sym-571464)

<a id="sym-581895"></a>

## UPCGBaseSubgraphSettings::OnSubgraphChanged

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 84 · prototype

```
UE_API void UPCGBaseSubgraphSettings::OnSubgraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0572.md#sym-571478)

<a id="sym-581896"></a>

## UPCGBaseSubgraphSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 89 · prototype

```
UE_API void UPCGBaseSubgraphSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571481)

Комментарий исходника

```
Overrides
```

<a id="sym-581897"></a>

## UPCGBaseSubgraphSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 91 · prototype

```
UE_API TArray<FPCGSettingsOverridableParam> UPCGBaseSubgraphSettings::GatherOverridableParams() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571482)

<a id="sym-581898"></a>

## UPCGSubgraphSettings::UPCGSubgraphSettings

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 101 · prototype

```
UE_API UPCGSubgraphSettings::UPCGSubgraphSettings(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0572.md#sym-571484)

<a id="sym-581899"></a>

## UPCGSubgraphSettings::PostLoad

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 105 · prototype

```
UE_API void UPCGSubgraphSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571490)

Комментарий исходника

```
~Begin UObject interface implementation
```

<a id="sym-581900"></a>

## UPCGSubgraphSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 107 · prototype

```
UE_API void UPCGSubgraphSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571491)

<a id="sym-581901"></a>

## UPCGSubgraphSettings::CreateNode

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 113 · prototype

```
UE_API UPCGNode * UPCGSubgraphSettings::CreateNode() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571485)

Комментарий исходника

```
~UPCGSettings interface implementation
```

<a id="sym-581902"></a>

## UPCGSubgraphSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 116 · function

```
FName UPCGSubgraphSettings::GetDefaultNodeName() const
```

AST · строки 116–116

```
116 Возвращает FName(TEXT("Subgraph"))
```

<a id="sym-581903"></a>

## UPCGSubgraphSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 117 · function

```
FText UPCGSubgraphSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGSubgraphSettings", "NodeTitle", "Subgraph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает NSLOCTEXT("PCGSubgraphSettings", "NodeTitle", "Subgraph")
```

<a id="sym-581904"></a>

## UPCGSubgraphSettings::GetNodeTitleColor

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 118 · prototype

```
UE_API FLinearColor UPCGSubgraphSettings::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571492)

<a id="sym-581905"></a>

## UPCGSubgraphSettings::GetType

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 119 · function

```
EPCGSettingsType UPCGSubgraphSettings::GetType() const
```

AST · строки 119–119

```
119 Возвращает EPCGSettingsType::Subgraph
```

<a id="sym-581906"></a>

## UPCGSubgraphSettings::GetJumpTargetForDoubleClick

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 120 · prototype

```
UE_API UObject * UPCGSubgraphSettings::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571493)

<a id="sym-581907"></a>

## UPCGSubgraphSettings::GetPinExtraIcon

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 121 · function

```
bool UPCGSubgraphSettings::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-581908"></a>

## UPCGSubgraphSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 124 · prototype

```
UE_API FString UPCGSubgraphSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571486)

<a id="sym-581909"></a>

## UPCGSubgraphSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 128 · prototype

```
UE_API EPCGChangeType UPCGSubgraphSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571494)

<a id="sym-581910"></a>

## UPCGSubgraphSettings::CreateElement

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 130 · prototype

```
UE_API FPCGElementPtr UPCGSubgraphSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571495)

<a id="sym-581911"></a>

## UPCGSubgraphSettings::GetSubgraphInterface

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 135 · prototype

```
UE_API UPCGGraphInterface * UPCGSubgraphSettings::GetSubgraphInterface() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571496)

<a id="sym-581912"></a>

## UPCGSubgraphSettings::IsDynamicGraph

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 136 · prototype

```
UE_API bool UPCGSubgraphSettings::IsDynamicGraph() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571497)

<a id="sym-581913"></a>

## UPCGSubgraphSettings::GetOriginalSubgraphInterface

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 137 · function

```
UPCGGraphInterface * UPCGSubgraphSettings::GetOriginalSubgraphInterface() const
```

AST · строки 137–137

```
137 Возвращает SubgraphInstance
```

<a id="sym-581914"></a>

## UPCGSubgraphSettings::GetSubgraphOverride

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 138 · function

```
UPCGGraphInterface * UPCGSubgraphSettings::GetSubgraphOverride() const
```

AST · строки 138–138

```
138 Возвращает SubgraphOverride
```

<a id="sym-581915"></a>

## UPCGSubgraphSettings::SubgraphAssetFilter

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 142 · prototype

```
UE_API bool UPCGSubgraphSettings::SubgraphAssetFilter(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571488)

Комментарий исходника

```
Used to filter the subgraph list based on the graph configuration.
```

<a id="sym-581916"></a>

## UPCGSubgraphSettings::SetSubgraphInternal

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 145 · prototype

```
UE_API void UPCGSubgraphSettings::SetSubgraphInternal(UPCGGraphInterface * InGraph)
```

[Разбор связанной реализации](symbols-0572.md#sym-571487)

<a id="sym-581917"></a>

## UPCGSubgraphSettings::IsSubgraphOverridden

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 148 · prototype

```
bool UPCGSubgraphSettings::IsSubgraphOverridden() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571498)

<a id="sym-581918"></a>

## UPCGBaseSubgraphNode::GetSubgraph

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 169 · prototype

```
UE_API TObjectPtr<UPCGGraph> UPCGBaseSubgraphNode::GetSubgraph() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571500)

<a id="sym-581919"></a>

## UPCGBaseSubgraphNode::GetSubgraphInterface

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 170 · function

```
TObjectPtr<UPCGGraphInterface> UPCGBaseSubgraphNode::GetSubgraphInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 170–170

```
170 Возвращает nullptr
```

<a id="sym-581920"></a>

## UPCGSubgraphNode::GetSubgraphInterface

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 180 · prototype

```
TObjectPtr<UPCGGraphInterface> UPCGSubgraphNode::GetSubgraphInterface() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571501)

Комментарий исходника

```
~Begin UPCGBaseSubgraphNode interface
```

<a id="sym-581921"></a>

## FPCGSubgraphContext::InitializeUserParametersStruct

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 192 · prototype

```
void FPCGSubgraphContext::InitializeUserParametersStruct()
```

[Разбор связанной реализации](symbols-0572.md#sym-571503)

Комментарий исходника

```
Analyze input data to detect if there is any override for the user parameters. If so will duplicate it to gather overrides.
```

<a id="sym-581922"></a>

## FPCGSubgraphContext::UpdateOverridesWithOverriddenGraph

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 195 · prototype

```
void FPCGSubgraphContext::UpdateOverridesWithOverriddenGraph()
```

[Разбор связанной реализации](symbols-0572.md#sym-571505)

Комментарий исходника

```
If we have a subgraph override, update the underlying duplicated parameters with the overrides from the subgraph.
```

<a id="sym-581923"></a>

## FPCGSubgraphContext::AddToReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 197 · prototype

```
void FPCGSubgraphContext::AddToReferencedObjects(const FPCGDataCollection & InDataCollection)
```

[Разбор связанной реализации](symbols-0572.md#sym-571506)

<a id="sym-581924"></a>

## FPCGSubgraphContext::GetExternalStructContainerForOverridableParam

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 200 · prototype

```
FStructView FPCGSubgraphContext::GetExternalStructContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

[Разбор связанной реализации](symbols-0572.md#sym-571502)

<a id="sym-581925"></a>

## FPCGSubgraphContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 201 · prototype

```
void FPCGSubgraphContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0572.md#sym-571507)

<a id="sym-581926"></a>

## FPCGSubgraphElement::Initialize

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 207 · prototype

```
UE_API FPCGContext * FPCGSubgraphElement::Initialize(const FPCGInitializeElementParams & InParams)
```

[Разбор связанной реализации](symbols-0572.md#sym-571508)

<a id="sym-581927"></a>

## FPCGSubgraphElement::IsCacheable

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 208 · function

```
bool FPCGSubgraphElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-581928"></a>

## FPCGSubgraphElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 211 · prototype

```
UE_API bool FPCGSubgraphElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571514)

<a id="sym-581929"></a>

## FPCGSubgraphElement::IsPassthrough

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 212 · prototype

```
UE_API bool FPCGSubgraphElement::IsPassthrough(const UPCGSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571513)

<a id="sym-581930"></a>

## FPCGSubgraphElement::PrepareSubgraphData

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 213 · prototype

```
void FPCGSubgraphElement::PrepareSubgraphData(const UPCGBaseSubgraphSettings * Settings,FPCGSubgraphContext * Context,const FPCGDataCollection & InputData,FPCGDataCollection & OutputData) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571509)

<a id="sym-581931"></a>

## FPCGSubgraphElement::PrepareSubgraphUserParameters

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 214 · prototype

```
void FPCGSubgraphElement::PrepareSubgraphUserParameters(const UPCGBaseSubgraphSettings * Settings,FPCGSubgraphContext * Context,FPCGDataCollection & OutputData) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571512)

<a id="sym-581932"></a>

## FPCGSubgraphElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 215 · function

```
bool FPCGSubgraphElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 215–215

```
215 Возвращает true
```

<a id="sym-581933"></a>

## FPCGSubgraphElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 216 · function

```
bool FPCGSubgraphElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 216–216

```
216 Возвращает true
```

<a id="sym-581934"></a>

## FPCGInputForwardingElement::FPCGInputForwardingElement

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 223 · prototype

```
FPCGInputForwardingElement::FPCGInputForwardingElement(const FPCGDataCollection & InputToForward)
```

[Разбор связанной реализации](symbols-0572.md#sym-571515)

<a id="sym-581935"></a>

## FPCGInputForwardingElement::IsCacheable

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 227 · function

```
bool FPCGInputForwardingElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–227

```
227 Возвращает false
```

<a id="sym-581936"></a>

## FPCGInputForwardingElement::ShouldVerifyIfOutputsAreUsedMultipleTimes

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 230 · function

```
bool FPCGInputForwardingElement::ShouldVerifyIfOutputsAreUsedMultipleTimes(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-581937"></a>

## FPCGInputForwardingElement::ExecuteInternal

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 232 · prototype

```
bool FPCGInputForwardingElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571516)

<a id="sym-581938"></a>

## FPCGInputForwardingElement::IsPassthrough

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 233 · function

```
bool FPCGInputForwardingElement::IsPassthrough(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–233

```
233 Возвращает true
```

<a id="sym-581939"></a>

## FPCGInputForwardingElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 234 · function

```
bool FPCGInputForwardingElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–234

```
234 Возвращает true
```

<a id="sym-581940"></a>

## FPCGInputForwardingElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Public/PCGSubgraph.h, строка 235 · function

```
bool FPCGInputForwardingElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 235–235

```
235 Возвращает true
```

<a id="sym-581941"></a>

## APCGVolume::APCGVolume

Plugins/PCG/Source/PCG/Public/PCGVolume.h, строка 19 · prototype

```
UE_API APCGVolume::APCGVolume(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0572.md#sym-571606)

<a id="sym-581942"></a>

## APCGVolume::GetReferencedContentObjects

Plugins/PCG/Source/PCG/Public/PCGVolume.h, строка 23 · prototype

```
UE_API bool APCGVolume::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571607)

<a id="sym-581943"></a>

## APCGVolume::GetCustomIconName

Plugins/PCG/Source/PCG/Public/PCGVolume.h, строка 24 · function

```
FName APCGVolume::GetCustomIconName() const
```

AST · строки 24–24

```
24 Возвращает NAME_None
```

<a id="sym-581944"></a>

## APCGWorldActor::APCGWorldActor

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 22 · prototype

```
APCGWorldActor::APCGWorldActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0572.md#sym-571610)

<a id="sym-581945"></a>

## APCGWorldActor::PostInitProperties

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 25 · prototype

```
void APCGWorldActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-0572.md#sym-571618)

Комментарий исходника

```
~Begin AActor Interface
```

<a id="sym-581946"></a>

## APCGWorldActor::BeginPlay

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 26 · prototype

```
void APCGWorldActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0572.md#sym-571619)

<a id="sym-581947"></a>

## APCGWorldActor::EndPlay

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 27 · prototype

```
void APCGWorldActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0572.md#sym-571620)

<a id="sym-581948"></a>

## APCGWorldActor::ActorTypeSupportsDataLayer

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 29 · function

```
bool APCGWorldActor::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-581949"></a>

## APCGWorldActor::ActorTypeSupportsExternalDataLayer

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 30 · function

```
bool APCGWorldActor::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-581950"></a>

## APCGWorldActor::CanChangeIsSpatiallyLoadedFlag

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 31 · function

```
bool APCGWorldActor::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-581951"></a>

## APCGWorldActor::IsUserManaged

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 32 · function

```
bool APCGWorldActor::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-581952"></a>

## APCGWorldActor::ShouldExport

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 33 · function

```
bool APCGWorldActor::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-581953"></a>

## APCGWorldActor::ShouldImport

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 34 · function

```
bool APCGWorldActor::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-581954"></a>

## APCGWorldActor::BeginCacheForCookedPlatformData

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 35 · prototype

```
void APCGWorldActor::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0572.md#sym-571614)

<a id="sym-581955"></a>

## APCGWorldActor::IsEditorOnly

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 36 · prototype

```
bool APCGWorldActor::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571611)

<a id="sym-581956"></a>

## APCGWorldActor::CanEditChange

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 37 · prototype

```
bool APCGWorldActor::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571613)

<a id="sym-581957"></a>

## APCGWorldActor::PostLoad

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 38 · prototype

```
void APCGWorldActor::PostLoad()
```

[Разбор связанной реализации](symbols-0572.md#sym-571612)

<a id="sym-581958"></a>

## APCGWorldActor::BP_GetPCGGridSize

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 43 · function

```
int64 APCGWorldActor::BP_GetPCGGridSize() const
```

AST · строки 43–43

```
43 Возвращает (int64)PartitionGridSize
```

<a id="sym-581959"></a>

## APCGWorldActor::PostEditChangeProperty

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 47 · prototype

```
void APCGWorldActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0572.md#sym-571627)

<a id="sym-581960"></a>

## APCGWorldActor::BeginDestroy

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 49 · prototype

```
void APCGWorldActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0572.md#sym-571628)

<a id="sym-581961"></a>

## APCGWorldActor::Serialize

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 50 · prototype

```
void APCGWorldActor::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0572.md#sym-571629)

<a id="sym-581962"></a>

## APCGWorldActor::MergeFrom

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 53 · prototype

```
void APCGWorldActor::MergeFrom(APCGWorldActor * OtherWorldActor)
```

[Разбор связанной реализации](symbols-0572.md#sym-571621)

<a id="sym-581963"></a>

## APCGWorldActor::CreatePCGWorldActor

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 56 · prototype

```
APCGWorldActor * APCGWorldActor::CreatePCGWorldActor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0572.md#sym-571622)

<a id="sym-581964"></a>

## APCGWorldActor::RegisterToSubsystem

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 92 · prototype

```
void APCGWorldActor::RegisterToSubsystem()
```

[Разбор связанной реализации](symbols-0572.md#sym-571623)

<a id="sym-581965"></a>

## APCGWorldActor::UnregisterFromSubsystem

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 93 · prototype

```
void APCGWorldActor::UnregisterFromSubsystem()
```

[Разбор связанной реализации](symbols-0572.md#sym-571624)

<a id="sym-581966"></a>

## APCGWorldActor::OnPartitionGridSizeChanged

Plugins/PCG/Source/PCG/Public/PCGWorldActor.h, строка 96 · prototype

```
void APCGWorldActor::OnPartitionGridSizeChanged()
```

[Разбор связанной реализации](symbols-0572.md#sym-571625)

<a id="sym-581967"></a>

## FPCGFilterHitResultParams::FPCGFilterHitResultParams

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 24 · function

```
FPCGFilterHitResultParams::FPCGFilterHitResultParams(const FHitResult & InHitResult,const FPCGWorldRaycastQueryParams & InQueryParams,const TWeakInterfacePtr<IPCGGraphExecutionSource> InOriginatingSource,const TSet<FObjectKey> & InFilteredObjectReferences)
```

AST · строки 24–27

```
25 Инициализирует — : HitResult(InHitResult), QueryParams(InQueryParams), OriginatingSource(InOriginatingSource), FilteredObjectReferences(InFilteredObjectReferences)
26 Пустое тело функции.
```

<a id="sym-581968"></a>

## FPCGFilterOverlapResultParams::FPCGFilterOverlapResultParams

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 40 · function

```
FPCGFilterOverlapResultParams::FPCGFilterOverlapResultParams(const FOverlapResult & InOverlapResult,const FPCGWorldVolumetricQueryParams & InQueryParams,const TWeakInterfacePtr<IPCGGraphExecutionSource> InOriginatingSource,const TSet<FObjectKey> & InFilteredObjectReferences)
```

AST · строки 40–43

```
41 Инициализирует — : OverlapResult(InOverlapResult), QueryParams(InQueryParams), OriginatingSource(InOriginatingSource), FilteredObjectReferences(InFilteredObjectReferences)
42 Пустое тело функции.
```

<a id="sym-581969"></a>

## FPCGApplyHitResultAttributesParams::FPCGApplyHitResultAttributesParams

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 56 · function

```
FPCGApplyHitResultAttributesParams::FPCGApplyHitResultAttributesParams(const FHitResult & InHitResult,const FPCGWorldRaycastQueryParams & InQueryParams,const FVector & InRayDirection,const FTransform & InTransform,const UWorld * InWorld,int64 & InOutMetaDataEntry,UPCGMetadata & InOutMetadata)
```

AST · строки 56–60

```
57 Инициализирует — : HitResult(InHitResult), QueryParams(InQueryParams), RayDirection(InRayDirection), Transform(InTransform), World(InWorld), MetadataEntry(InOutMetaDataEntry), Metadata(InOutMetadata)
58 Пустое тело функции.
```

<a id="sym-581970"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 79 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FPCGFilterHitResult,const FPCGFilterHitResultParams &,bool &)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPCGFilterHitResult,const FPCGFilterHitResultParams &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-581971"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 82 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FPCGFilterOverlapResult,const FPCGFilterOverlapResultParams &,bool &)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPCGFilterOverlapResult,const FPCGFilterOverlapResultParams &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-581972"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 85 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FPCGApplyHitResultAttributes,const FPCGApplyHitResultAttributesParams &,bool &)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPCGApplyHitResultAttributes,const FPCGApplyHitResultAttributesParams &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-581973"></a>

## FPCGPhysicsRegistry::RegisterHitResultFilter

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 90 · prototype

```
void FPCGPhysicsRegistry::RegisterHitResultFilter(const FGuid & InID,FPCGFilterHitResult InFilter)
```

[Разбор связанной реализации](symbols-0572.md#sym-571631)

<a id="sym-581974"></a>

## FPCGPhysicsRegistry::UnregisterHitResultFilter

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 91 · prototype

```
void FPCGPhysicsRegistry::UnregisterHitResultFilter(const FGuid & InID)
```

[Разбор связанной реализации](symbols-0572.md#sym-571632)

<a id="sym-581975"></a>

## FPCGPhysicsRegistry::RegisterOverlapResultFilter

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 93 · prototype

```
void FPCGPhysicsRegistry::RegisterOverlapResultFilter(const FGuid & InID,FPCGFilterOverlapResult InFilter)
```

[Разбор связанной реализации](symbols-0572.md#sym-571633)

<a id="sym-581976"></a>

## FPCGPhysicsRegistry::UnregisterOverlapResultFilter

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 94 · prototype

```
void FPCGPhysicsRegistry::UnregisterOverlapResultFilter(const FGuid & InID)
```

[Разбор связанной реализации](symbols-0572.md#sym-571634)

<a id="sym-581977"></a>

## FPCGPhysicsRegistry::RegisterApplyHitResultAttributes

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 96 · prototype

```
void FPCGPhysicsRegistry::RegisterApplyHitResultAttributes(const FGuid & InID,FPCGApplyHitResultAttributes InApplyHitResultAttributes)
```

[Разбор связанной реализации](symbols-0572.md#sym-571635)

<a id="sym-581978"></a>

## FPCGPhysicsRegistry::UnregisterApplyHitResultAttributes

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 97 · prototype

```
void FPCGPhysicsRegistry::UnregisterApplyHitResultAttributes(const FGuid & InID)
```

[Разбор связанной реализации](symbols-0572.md#sym-571636)

<a id="sym-581979"></a>

## FPCGPhysicsRegistry::FilterOverlapResult

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 99 · prototype

```
bool FPCGPhysicsRegistry::FilterOverlapResult(const FPCGFilterOverlapResultParams & InParams) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571637)

<a id="sym-581980"></a>

## FPCGPhysicsRegistry::FilterHitResult

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 100 · prototype

```
bool FPCGPhysicsRegistry::FilterHitResult(const FPCGFilterHitResultParams & InParams) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571638)

<a id="sym-581981"></a>

## FPCGPhysicsRegistry::ApplyHitResultAttributes

Plugins/PCG/Source/PCG/Public/Physics/PCGPhysicsRegistry.h, строка 101 · prototype

```
bool FPCGPhysicsRegistry::ApplyHitResultAttributes(const FPCGApplyHitResultAttributesParams & InParams) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571639)

<a id="sym-581982"></a>

## IPCGGenSourceBase::Tick

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 28 · prototype

```
void IPCGGenSourceBase::Tick(const FPCGRuntimeGenContext & InContext)
```

[Разбор связанной реализации](symbols-0572.md#sym-571642)

Комментарий исходника

```
Update the generation source so that it can cache data that is queried often (e.g. view frustum). Should be called every tick on any active generation sources.
```

<a id="sym-581983"></a>

## IPCGGenSourceBase::GetPosition

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 31 · prototype

```
TOptional<FVector> IPCGGenSourceBase::GetPosition() const
```

Явное объявление · строки 31–31

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581984"></a>

## IPCGGenSourceBase::GetDirection

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 34 · prototype

```
TOptional<FVector> IPCGGenSourceBase::GetDirection() const
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-581985"></a>

## IPCGGenSourceBase::GetViewFrustum

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 37 · function

```
TOptional<FConvexVolume> IPCGGenSourceBase::GetViewFrustum(bool bIs2DGrid) const
```

AST · строки 37–37

```
37 Возвращает TOptional<FConvexVolume>()
```

<a id="sym-581986"></a>

## IPCGGenSourceBase::IsLocal

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 40 · function

```
bool IPCGGenSourceBase::IsLocal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-581987"></a>

## IPCGGenSourceBase::IsEquivalent

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 43 · prototype

```
bool IPCGGenSourceBase::IsEquivalent(IPCGGenSourceBase * InOther,const FPCGRuntimeGenContext & InContext) const
```

[Разбор связанной реализации](symbols-0572.md#sym-571643)

Комментарий исходника

```
Whether a single runtime gen grid scan can be performed for both sources.
```

<a id="sym-581988"></a>

## IPCGGenSourceBase::GetDebugName

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 45 · function

```
FString IPCGGenSourceBase::GetDebugName() const
```

Возвращает результат TEXT с аргументами "AnonymousGenSource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает TEXT("AnonymousGenSource")
```

<a id="sym-581989"></a>

## IPCGGenSourceBase::Tick

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceBase.h, строка 50 · function

```
void IPCGGenSourceBase::Tick()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-581990"></a>

## UPCGGenSourceComponent::UPCGGenSourceComponent

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 23 · function

```
UPCGGenSourceComponent::UPCGGenSourceComponent(const FObjectInitializer & InObjectInitializer)
```

AST · строки 23–23

```
23 Инициализирует — : Super(InObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-581991"></a>

## UPCGGenSourceComponent::~UPCGGenSourceComponent

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 24 · prototype

```
UPCGGenSourceComponent::~UPCGGenSourceComponent()
```

[Разбор связанной реализации](symbols-0572.md#sym-571644)

<a id="sym-581992"></a>

## UPCGGenSourceComponent::BeginPlay

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 28 · prototype

```
void UPCGGenSourceComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0572.md#sym-571645)

Комментарий исходника

```
~Begin UActorComponent Interface
```

<a id="sym-581993"></a>

## UPCGGenSourceComponent::EndPlay

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 29 · prototype

```
void UPCGGenSourceComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0572.md#sym-571646)

<a id="sym-581994"></a>

## UPCGGenSourceComponent::OnRegister

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 30 · prototype

```
void UPCGGenSourceComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0572.md#sym-571647)

<a id="sym-581995"></a>

## UPCGGenSourceComponent::OnUnregister

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 31 · prototype

```
void UPCGGenSourceComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0572.md#sym-571648)

<a id="sym-581996"></a>

## UPCGGenSourceComponent::OnComponentCreated

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 32 · prototype

```
void UPCGGenSourceComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0572.md#sym-571649)

<a id="sym-581997"></a>

## UPCGGenSourceComponent::OnComponentDestroyed

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 33 · prototype

```
void UPCGGenSourceComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0572.md#sym-571650)

<a id="sym-581998"></a>

## UPCGGenSourceComponent::GetPosition

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 37 · prototype

```
TOptional<FVector> UPCGGenSourceComponent::GetPosition() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571651)

Комментарий исходника

```
~Begin IPCGGenSourceInterface
```

<a id="sym-581999"></a>

## UPCGGenSourceComponent::GetDirection

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 38 · prototype

```
TOptional<FVector> UPCGGenSourceComponent::GetDirection() const
```

[Разбор связанной реализации](symbols-0572.md#sym-571652)

<a id="sym-582000"></a>

## UPCGGenSourceComponent::GetDebugName

Plugins/PCG/Source/PCG/Public/RuntimeGen/GenSources/PCGGenSourceComponent.h, строка 39 · function

```
FString UPCGGenSourceComponent::GetDebugName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает GetName()
```

