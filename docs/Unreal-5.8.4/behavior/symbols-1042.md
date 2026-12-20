# Записи 1041001–1042000

[По модулям](README.md) · [Предыдущий том](symbols-1041.md) · [Следующий том](symbols-1043.md)

<a id="sym-1041001"></a>

## HLODOutliner::SHLODOutliner::OnKeyDown

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 122 · prototype

```
FReply HLODOutliner::SHLODOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040889)

<a id="sym-1041002"></a>

## HLODOutliner::SHLODOutliner::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 123 · prototype

```
FReply HLODOutliner::SHLODOutliner::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040890)

<a id="sym-1041003"></a>

## HLODOutliner::SHLODOutliner::OnDragOver

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 124 · prototype

```
FReply HLODOutliner::SHLODOutliner::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040891)

<a id="sym-1041004"></a>

## HLODOutliner::SHLODOutliner::PostUndo

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 128 · prototype

```
void HLODOutliner::SHLODOutliner::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040892)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1041005"></a>

## HLODOutliner::SHLODOutliner::PostRedo

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 129 · function

```
void HLODOutliner::SHLODOutliner::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает PostUndo(bSuccess)
```

<a id="sym-1041006"></a>

## HLODOutliner::SHLODOutliner::GetForceBuildText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 133 · prototype

```
FText HLODOutliner::SHLODOutliner::GetForceBuildText() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040897)

Комментарий исходника

```
Button handlers
```

<a id="sym-1041007"></a>

## HLODOutliner::SHLODOutliner::GetForceBuildToolTip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 134 · prototype

```
FText HLODOutliner::SHLODOutliner::GetForceBuildToolTip() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040898)

<a id="sym-1041008"></a>

## HLODOutliner::SHLODOutliner::GetBuildText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 135 · prototype

```
FText HLODOutliner::SHLODOutliner::GetBuildText() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040896)

<a id="sym-1041009"></a>

## HLODOutliner::SHLODOutliner::HandleDeleteHLODs

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 136 · prototype

```
FReply HLODOutliner::SHLODOutliner::HandleDeleteHLODs()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040899)

<a id="sym-1041010"></a>

## HLODOutliner::SHLODOutliner::CanDeleteHLODs

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 137 · prototype

```
bool HLODOutliner::SHLODOutliner::CanDeleteHLODs() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040900)

<a id="sym-1041011"></a>

## HLODOutliner::SHLODOutliner::HandlePreviewHLODs

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 138 · prototype

```
FReply HLODOutliner::SHLODOutliner::HandlePreviewHLODs()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040901)

<a id="sym-1041012"></a>

## HLODOutliner::SHLODOutliner::RetrieveActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 139 · prototype

```
FReply HLODOutliner::SHLODOutliner::RetrieveActors()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040984)

<a id="sym-1041013"></a>

## HLODOutliner::SHLODOutliner::HandleBuildLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 140 · prototype

```
FReply HLODOutliner::SHLODOutliner::HandleBuildLODActors()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040902)

<a id="sym-1041014"></a>

## HLODOutliner::SHLODOutliner::CanBuildLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 141 · prototype

```
bool HLODOutliner::SHLODOutliner::CanBuildLODActors() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040904)

<a id="sym-1041015"></a>

## HLODOutliner::SHLODOutliner::GetBuildLODActorsTooltipText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 142 · prototype

```
FText HLODOutliner::SHLODOutliner::GetBuildLODActorsTooltipText() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040905)

<a id="sym-1041016"></a>

## HLODOutliner::SHLODOutliner::HandleForceBuildLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 143 · prototype

```
FReply HLODOutliner::SHLODOutliner::HandleForceBuildLODActors()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040906)

<a id="sym-1041017"></a>

## HLODOutliner::SHLODOutliner::HandleForceRefresh

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 144 · prototype

```
FReply HLODOutliner::SHLODOutliner::HandleForceRefresh()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040907)

<a id="sym-1041018"></a>

## HLODOutliner::SHLODOutliner::HandleSaveAll

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 145 · prototype

```
FReply HLODOutliner::SHLODOutliner::HandleSaveAll()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040908)

<a id="sym-1041019"></a>

## HLODOutliner::SHLODOutliner::GetGenerateClustersText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 146 · prototype

```
FText HLODOutliner::SHLODOutliner::GetGenerateClustersText() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040912)

<a id="sym-1041020"></a>

## HLODOutliner::SHLODOutliner::GetGenerateClustersTooltip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 147 · prototype

```
FText HLODOutliner::SHLODOutliner::GetGenerateClustersTooltip() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040913)

<a id="sym-1041021"></a>

## HLODOutliner::SHLODOutliner::GetRegenerateClustersText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 148 · prototype

```
FText HLODOutliner::SHLODOutliner::GetRegenerateClustersText() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040914)

<a id="sym-1041022"></a>

## HLODOutliner::SHLODOutliner::GetRegenerateClustersTooltip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 149 · prototype

```
FText HLODOutliner::SHLODOutliner::GetRegenerateClustersTooltip() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040915)

<a id="sym-1041023"></a>

## HLODOutliner::SHLODOutliner::RegisterDelegates

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 154 · prototype

```
void HLODOutliner::SHLODOutliner::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040918)

Комментарий исходника

```
Registers all the callback delegates required for keeping the treeview sync
```

<a id="sym-1041024"></a>

## HLODOutliner::SHLODOutliner::DeregisterDelegates

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 157 · prototype

```
void HLODOutliner::SHLODOutliner::DeregisterDelegates()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040919)

Комментарий исходника

```
De-registers all the callback delegates required for keeping the treeview sync
```

<a id="sym-1041025"></a>

## HLODOutliner::SHLODOutliner::MakeToolBar

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 160 · prototype

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::MakeToolBar()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040874)

Комментарий исходника

```
Builds the toolbar
```

<a id="sym-1041026"></a>

## HLODOutliner::SHLODOutliner::GenerateClustersFromUI

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 163 · prototype

```
FReply HLODOutliner::SHLODOutliner::GenerateClustersFromUI()
```

Комментарий исходника

```
Callbacks to make interaction from UI uniform vs. UI updates
```

<a id="sym-1041027"></a>

## HLODOutliner::SHLODOutliner::GenerateProxyMeshesFromUI

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 164 · prototype

```
FReply HLODOutliner::SHLODOutliner::GenerateProxyMeshesFromUI()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040910)

<a id="sym-1041028"></a>

## HLODOutliner::SHLODOutliner::BuildClustersAndMeshesFromUI

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 165 · prototype

```
FReply HLODOutliner::SHLODOutliner::BuildClustersAndMeshesFromUI()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040911)

<a id="sym-1041029"></a>

## HLODOutliner::SHLODOutliner::HasHLODActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 168 · prototype

```
bool HLODOutliner::SHLODOutliner::HasHLODActors() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040894)

Комментарий исходника

```
Helper function used to determine whether there are any LOD actors present
```

<a id="sym-1041030"></a>

## HLODOutliner::SHLODOutliner::ForceViewLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 172 · prototype

```
void HLODOutliner::SHLODOutliner::ForceViewLODActor()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040920)

Комментарий исходника

```
Forces viewing the mesh of a Cluster (LODActor)
```

<a id="sym-1041031"></a>

## HLODOutliner::SHLODOutliner::AreHLODsBuild

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 179 · prototype

```
bool HLODOutliner::SHLODOutliner::AreHLODsBuild() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040921)

Комментарий исходника

```
Returns whether or not all HLODs in the level are build

@return bool
```

<a id="sym-1041032"></a>

## HLODOutliner::SHLODOutliner::HandleForceLevelText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 186 · prototype

```
FText HLODOutliner::SHLODOutliner::HandleForceLevelText() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040922)

Комментарий исходника

```
Returns FText with information about current forced HLOD level "None", "1" etc.

@return FText
```

<a id="sym-1041033"></a>

## HLODOutliner::SHLODOutliner::GetForceLevelMenuContent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 189 · prototype

```
TSharedRef<SWidget> HLODOutliner::SHLODOutliner::GetForceLevelMenuContent() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040923)

Комментарий исходника

```
Build the forced level widget
```

<a id="sym-1041034"></a>

## HLODOutliner::SHLODOutliner::RestoreForcedLODLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 196 · prototype

```
void HLODOutliner::SHLODOutliner::RestoreForcedLODLevel(int32 LODLevel)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040927)

Комментарий исходника

```
Restores the forced viewing state for the given LOD levle

@param LODLevel - LOD level to force
```

<a id="sym-1041035"></a>

## HLODOutliner::SHLODOutliner::SetForcedLODLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 203 · prototype

```
void HLODOutliner::SHLODOutliner::SetForcedLODLevel(int32 LODLevel)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040928)

Комментарий исходника

```
Forces LODActors within the given LODLevel to show their meshes (other levels hide theirs)

@param LODLevel - LOD level to force
```

<a id="sym-1041036"></a>

## HLODOutliner::SHLODOutliner::ResetLODLevelForcing

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 206 · prototype

```
void HLODOutliner::SHLODOutliner::ResetLODLevelForcing()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040929)

Комментарий исходника

```
Resets the forced LOD level
```

<a id="sym-1041037"></a>

## HLODOutliner::SHLODOutliner::CreateHierarchicalVolumeForActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 209 · prototype

```
void HLODOutliner::SHLODOutliner::CreateHierarchicalVolumeForActor()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040930)

Комментарий исходника

```
Creates a Hierarchical LOD Volume for the given LODActorItem, volume bounds correspond to those of the LODActor's SubActors
```

<a id="sym-1041038"></a>

## HLODOutliner::SHLODOutliner::BuildLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 212 · prototype

```
void HLODOutliner::SHLODOutliner::BuildLODActor()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040931)

Комментарий исходника

```
Builds the HLOD mesh for the given ALODActor (cluster)
```

<a id="sym-1041039"></a>

## HLODOutliner::SHLODOutliner::RebuildLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 215 · prototype

```
void HLODOutliner::SHLODOutliner::RebuildLODActor()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040932)

Комментарий исходника

```
Rebuilds the HLOD mesh for the given ALODActor (cluster)
```

<a id="sym-1041040"></a>

## HLODOutliner::SHLODOutliner::SelectLODActor

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 218 · prototype

```
void HLODOutliner::SHLODOutliner::SelectLODActor()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040933)

Комментарий исходника

```
Select the LODActor in the Editor Viewport
```

<a id="sym-1041041"></a>

## HLODOutliner::SHLODOutliner::DeleteCluster

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 221 · prototype

```
void HLODOutliner::SHLODOutliner::DeleteCluster()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040934)

Комментарий исходника

```
Deletes a cluster (LODActor)
```

<a id="sym-1041042"></a>

## HLODOutliner::SHLODOutliner::SelectContainedActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 224 · prototype

```
void HLODOutliner::SHLODOutliner::SelectContainedActors()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040940)

Комментарий исходника

```
Selects the contained actors (SubActors) for a specific LODActor
```

<a id="sym-1041043"></a>

## HLODOutliner::SHLODOutliner::RemoveStaticMeshActorFromCluster

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 227 · prototype

```
void HLODOutliner::SHLODOutliner::RemoveStaticMeshActorFromCluster()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040936)

Комментарий исходника

```
Removes the given StaticMeshActor from its parent's (ALODActor) sub-actors array
```

<a id="sym-1041044"></a>

## HLODOutliner::SHLODOutliner::ExcludeFromClusterGeneration

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 230 · prototype

```
void HLODOutliner::SHLODOutliner::ExcludeFromClusterGeneration()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040937)

Комментарий исходника

```
Removes the given StaticMeshActor from its parent's (ALODActor) sub-actors array and excludes it from cluster generation
```

<a id="sym-1041045"></a>

## HLODOutliner::SHLODOutliner::RemoveLODActorFromCluster

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 233 · prototype

```
void HLODOutliner::SHLODOutliner::RemoveLODActorFromCluster()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040938)

Комментарий исходника

```
Removes the given LODActor from its parent's (ALODActor) sub-actors array
```

<a id="sym-1041046"></a>

## HLODOutliner::SHLODOutliner::CreateClusterFromActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 236 · prototype

```
void HLODOutliner::SHLODOutliner::CreateClusterFromActors(const TArray<AActor * > & Actors,uint32 LODLevelIndex)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040939)

Комментарий исходника

```
Creates a cluster from a set of actors for the given lod level index
```

<a id="sym-1041047"></a>

## HLODOutliner::SHLODOutliner::UpdateDrawDistancesForLODLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 243 · prototype

```
void HLODOutliner::SHLODOutliner::UpdateDrawDistancesForLODLevel(const uint32 LODLevelIndex)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040941)

Комментарий исходника

```
Updates the DrawDistance value for all the LODActors with the given LODLevelIndex

@param LODLevelIndex -
```

<a id="sym-1041048"></a>

## HLODOutliner::SHLODOutliner::RemoveLODLevelActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 250 · prototype

```
void HLODOutliner::SHLODOutliner::RemoveLODLevelActors(const int32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040942)

Комментарий исходника

```
Removes LODActors within the given HLODLevel

@param LODLevelIndex -
```

<a id="sym-1041049"></a>

## HLODOutliner::SHLODOutliner::GetSpitterWidgetIndex

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 253 · prototype

```
int32 HLODOutliner::SHLODOutliner::GetSpitterWidgetIndex() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040893)

Комментарий исходника

```
Handle splitting horizontally or vertically based on dimensions
```

<a id="sym-1041050"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerGenerateRow

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 264 · prototype

```
TSharedRef<ITableRow> HLODOutliner::SHLODOutliner::OnOutlinerGenerateRow(FTreeItemPtr InReflectorNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040943)

Комментарий исходника

```
Generates a Tree view row for the given Tree view Node

@param InReflectorNode - Node to generate a row for
@param OwnerTable - Owning table of the InReflectorNode
@return TSharedRef<ITableRow>
```

<a id="sym-1041051"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerGetChildren

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 272 · prototype

```
void HLODOutliner::SHLODOutliner::OnOutlinerGetChildren(FTreeItemPtr InParent,TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040944)

Комментарий исходника

```
Treeview callback for retrieving the children of a specific TreeItem

@param InParent - Parent item to return the children from
@param OutChildren - InOut array for the children
```

<a id="sym-1041052"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerSelectionChanged

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 280 · prototype

```
void HLODOutliner::SHLODOutliner::OnOutlinerSelectionChanged(FTreeItemPtr TreeItem,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040945)

Комментарий исходника

```
Handles the event fired when selection with the HLOD Tree view changes

@param TreeItem - Selected node(s)
@param SelectionInfo - Type of selection change
```

<a id="sym-1041053"></a>

## HLODOutliner::SHLODOutliner::OnOutlinerDoubleClick

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 287 · prototype

```
void HLODOutliner::SHLODOutliner::OnOutlinerDoubleClick(FTreeItemPtr TreeItem)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040947)

Комментарий исходника

```
Handles double click events from the HLOD Tree view

@param TreeItem - Node which was double-clicked
```

<a id="sym-1041054"></a>

## HLODOutliner::SHLODOutliner::OnOpenContextMenu

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 290 · prototype

```
TSharedPtr<SWidget> HLODOutliner::SHLODOutliner::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040948)

Комментарий исходника

```
Open a context menu for this scene outliner
```

<a id="sym-1041055"></a>

## HLODOutliner::SHLODOutliner::OnItemExpansionChanged

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 298 · prototype

```
void HLODOutliner::SHLODOutliner::OnItemExpansionChanged(FTreeItemPtr TreeItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040949)

Комментарий исходника

```
Handles item expansion events from the HLOD tree view

@param TreeItem - Item which expansion state was changed
@param bIsExpanded - New expansion state
```

<a id="sym-1041056"></a>

## HLODOutliner::SHLODOutliner::StartSelection

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 304 · prototype

```
void HLODOutliner::SHLODOutliner::StartSelection()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040950)

Комментарий исходника

```
Starts the Editor selection batch
```

<a id="sym-1041057"></a>

## HLODOutliner::SHLODOutliner::EmptySelection

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 307 · prototype

```
void HLODOutliner::SHLODOutliner::EmptySelection()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040951)

Комментарий исходника

```
Empties the current Editor selection
```

<a id="sym-1041058"></a>

## HLODOutliner::SHLODOutliner::DestroySelectionActors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 310 · prototype

```
void HLODOutliner::SHLODOutliner::DestroySelectionActors()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040952)

Комментарий исходника

```
Destroys the created selection actors
```

<a id="sym-1041059"></a>

## HLODOutliner::SHLODOutliner::SelectActorInViewport

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 318 · prototype

```
void HLODOutliner::SHLODOutliner::SelectActorInViewport(AActor * Actor,const uint32 SelectionDepth=0)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040953)

Комментарий исходника

```
Selects an Actor in the Editor viewport

@param Actor - AActor to select inside the viewport
@param SelectionDepth - (recursive)
```

<a id="sym-1041060"></a>

## HLODOutliner::SHLODOutliner::SelectLODActorAndContainedActorsInViewport

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 326 · prototype

```
void HLODOutliner::SHLODOutliner::SelectLODActorAndContainedActorsInViewport(ALODActor * LODActor,const uint32 SelectionDepth=0)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040954)

Комментарий исходника

```
Selects actors and sub-actors and the given LODActor

@param LODActor - Actor to select + subactors
@param SelectionDepth - (recursive)
```

<a id="sym-1041061"></a>

## HLODOutliner::SHLODOutliner::SelectContainedActorsInViewport

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 334 · prototype

```
void HLODOutliner::SHLODOutliner::SelectContainedActorsInViewport(ALODActor * LODActor,const uint32 SelectionDepth=0)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040955)

Комментарий исходника

```
Selects actors and sub-actors for the given LODActor

@param LODActor - Actor to select + subactors
@param SelectionDepth - (recursive)
```

<a id="sym-1041062"></a>

## HLODOutliner::SHLODOutliner::AddLODActorForBoundsDrawing

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 342 · prototype

```
void HLODOutliner::SHLODOutliner::AddLODActorForBoundsDrawing(AActor * Actor)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040956)

Комментарий исходника

```
Creates a ASelectionActor for the given actor, "procedurally" drawing its bounds

@param Actor - Actor to create the SelectionActor for
@return UDrawSphereComponent*
```

<a id="sym-1041063"></a>

## HLODOutliner::SHLODOutliner::EndSelection

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 345 · prototype

```
void HLODOutliner::SHLODOutliner::EndSelection(const bool bChange)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040957)

Комментарий исходника

```
Ends the Editor selection batch, bChange determines whether or not there was an actual change and call NoteSelectionChange
```

<a id="sym-1041064"></a>

## HLODOutliner::SHLODOutliner::OnLevelSelectionChanged

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 351 · prototype

```
void HLODOutliner::SHLODOutliner::OnLevelSelectionChanged(UObject * Obj)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040958)

Комментарий исходника

```
Called by USelection::SelectionChangedEvent delegate when the level's selection changes
```

<a id="sym-1041065"></a>

## HLODOutliner::SHLODOutliner::OnLevelAdded

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 354 · prototype

```
void HLODOutliner::SHLODOutliner::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040959)

Комментарий исходника

```
Called by the engine when a level is added to the world.
```

<a id="sym-1041066"></a>

## HLODOutliner::SHLODOutliner::OnLevelRemoved

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 357 · prototype

```
void HLODOutliner::SHLODOutliner::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040960)

Комментарий исходника

```
Called by the engine when a level is removed from the world.
```

<a id="sym-1041067"></a>

## HLODOutliner::SHLODOutliner::OnLevelActorsAdded

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 360 · prototype

```
void HLODOutliner::SHLODOutliner::OnLevelActorsAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040962)

Комментарий исходника

```
Called by the engine when an actor is added to the world.
```

<a id="sym-1041068"></a>

## HLODOutliner::SHLODOutliner::OnLevelActorsRemoved

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 363 · prototype

```
void HLODOutliner::SHLODOutliner::OnLevelActorsRemoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040963)

Комментарий исходника

```
Called by the engine when an actor is remove from the world.
```

<a id="sym-1041069"></a>

## HLODOutliner::SHLODOutliner::OnMapChange

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 366 · prototype

```
void HLODOutliner::SHLODOutliner::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040964)

Комментарий исходника

```
Called when the map has changed
```

<a id="sym-1041070"></a>

## HLODOutliner::SHLODOutliner::OnNewCurrentLevel

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 369 · prototype

```
void HLODOutliner::SHLODOutliner::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040965)

Комментарий исходника

```
Called when the current level has changed
```

<a id="sym-1041071"></a>

## HLODOutliner::SHLODOutliner::OnMapLoaded

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 372 · prototype

```
void HLODOutliner::SHLODOutliner::OnMapLoaded(const FString & Filename,bool bAsTemplate)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040966)

Комментарий исходника

```
Called when a new map is being loaded
```

<a id="sym-1041072"></a>

## HLODOutliner::SHLODOutliner::OnHLODActorMovedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 375 · prototype

```
void HLODOutliner::SHLODOutliner::OnHLODActorMovedEvent(const AActor * InActor,const AActor * ParentActor)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040967)

Комментарий исходника

```
Called when a HLODActor is moved between clusters
```

<a id="sym-1041073"></a>

## HLODOutliner::SHLODOutliner::OnActorMovedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 378 · prototype

```
void HLODOutliner::SHLODOutliner::OnActorMovedEvent(AActor * InActor)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040968)

Комментарий исходника

```
Called when an Actor is moved inside of the level
```

<a id="sym-1041074"></a>

## HLODOutliner::SHLODOutliner::OnHLODActorAddedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 381 · prototype

```
void HLODOutliner::SHLODOutliner::OnHLODActorAddedEvent(const AActor * InActor,const AActor * ParentActor)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040969)

Комментарий исходника

```
Called when and HLODActor is added to the level
```

<a id="sym-1041075"></a>

## HLODOutliner::SHLODOutliner::OnHLODTransitionScreenSizeChangedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 384 · prototype

```
void HLODOutliner::SHLODOutliner::OnHLODTransitionScreenSizeChangedEvent()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040970)

Комментарий исходника

```
Called when a DrawDistance value within WorldSettings changed
```

<a id="sym-1041076"></a>

## HLODOutliner::SHLODOutliner::OnHLODLevelsArrayChangedEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 387 · prototype

```
void HLODOutliner::SHLODOutliner::OnHLODLevelsArrayChangedEvent()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040971)

Комментарий исходника

```
Called when the HLOD Levels array within WorldSettings changed
```

<a id="sym-1041077"></a>

## HLODOutliner::SHLODOutliner::OnHLODActorRemovedFromClusterEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 390 · prototype

```
void HLODOutliner::SHLODOutliner::OnHLODActorRemovedFromClusterEvent(const AActor * InActor,const AActor * ParentActor)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040972)

Комментарий исходника

```
Called when an Actor is removed from a cluster
```

<a id="sym-1041078"></a>

## HLODOutliner::SHLODOutliner::OutlinerEnabled

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 395 · prototype

```
bool HLODOutliner::SHLODOutliner::OutlinerEnabled() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040985)

Комментарий исходника

```
Callback function used to check if Hierarchical LOD functionality is enabled in the current world settings
```

<a id="sym-1041079"></a>

## HLODOutliner::SHLODOutliner::OnBeginPieEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 398 · prototype

```
void HLODOutliner::SHLODOutliner::OnBeginPieEvent(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040916)

Комментарий исходника

```
Called when a PIE session is beginning
```

<a id="sym-1041080"></a>

## HLODOutliner::SHLODOutliner::OnEndPieEvent

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 401 · prototype

```
void HLODOutliner::SHLODOutliner::OnEndPieEvent(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040917)

Комментарий исходника

```
Called when a PIE session is ending
```

<a id="sym-1041081"></a>

## HLODOutliner::SHLODOutliner::FullRefresh

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 405 · prototype

```
void HLODOutliner::SHLODOutliner::FullRefresh()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040973)

Комментарий исходника

```
Tells the scene outliner that it should do a full refresh, which will clear the entire tree and rebuild it from scratch.
```

<a id="sym-1041082"></a>

## HLODOutliner::SHLODOutliner::UpdateCurrentWorldAndSettings

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 408 · prototype

```
const bool HLODOutliner::SHLODOutliner::UpdateCurrentWorldAndSettings()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040974)

Комментарий исходника

```
Retrieves and updates the current world and world settings pointers (returns whether or not a world was found)
```

<a id="sym-1041083"></a>

## HLODOutliner::SHLODOutliner::Populate

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 411 · prototype

```
void HLODOutliner::SHLODOutliner::Populate()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040975)

Комментарий исходника

```
Populates the HLODTreeRoot array and consequently the Treeview
```

<a id="sym-1041084"></a>

## HLODOutliner::SHLODOutliner::ResetCachedData

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 414 · prototype

```
void HLODOutliner::SHLODOutliner::ResetCachedData()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040977)

Комментарий исходника

```
Clears and resets all arrays and maps containing cached/temporary data
```

<a id="sym-1041085"></a>

## HLODOutliner::SHLODOutliner::GetParentsExpansionState

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 420 · prototype

```
TMap<FTreeItemID,bool> HLODOutliner::SHLODOutliner::GetParentsExpansionState() const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040978)

Комментарий исходника

```
Gets the current expansion state of parent items
```

<a id="sym-1041086"></a>

## HLODOutliner::SHLODOutliner::SetParentsExpansionState

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 423 · prototype

```
void HLODOutliner::SHLODOutliner::SetParentsExpansionState(const FParentsExpansionState & ExpansionStateInfo) const
```

[Разбор связанной реализации](symbols-1041.md#sym-1040979)

Комментарий исходника

```
Updates the expansion state of parent items after a repopulate, according to the previous state
```

<a id="sym-1041087"></a>

## HLODOutliner::SHLODOutliner::AddItemToTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 432 · prototype

```
const bool HLODOutliner::SHLODOutliner::AddItemToTree(FTreeItemPtr InItem,FTreeItemPtr InParentItem)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040980)

Комментарий исходника

```
Adds a new Treeview item

@param InItem - Item to add
@param InParentItem - Optional parent item to add it to
@return const bool
```

<a id="sym-1041088"></a>

## HLODOutliner::SHLODOutliner::MoveItemInTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 440 · prototype

```
void HLODOutliner::SHLODOutliner::MoveItemInTree(FTreeItemPtr InItem,FTreeItemPtr InParentItem)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040981)

Комментарий исходника

```
Moves a TreeView item around

@param InItem - Item to move
@param InParentItem - New parent for InItem to move to
```

<a id="sym-1041089"></a>

## HLODOutliner::SHLODOutliner::RemoveItemFromTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 447 · prototype

```
void HLODOutliner::SHLODOutliner::RemoveItemFromTree(FTreeItemPtr InItem)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040982)

Комментарий исходника

```
Removes a TreeView item

@param InItem - Item to remove
```

<a id="sym-1041090"></a>

## HLODOutliner::SHLODOutliner::SelectItemInTree

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 454 · prototype

```
void HLODOutliner::SHLODOutliner::SelectItemInTree(FTreeItemPtr InItem)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040983)

Комментарий исходника

```
Selects a Treeview item

@param InItem - Item to select
```

<a id="sym-1041091"></a>

## HLODOutliner::SHLODOutliner::UpdateNeedsBuildFlagTimer

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 457 · prototype

```
EActiveTimerReturnType HLODOutliner::SHLODOutliner::UpdateNeedsBuildFlagTimer(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1041.md#sym-1040895)

Комментарий исходника

```
Timer to update cached 'needs build' flag
```

<a id="sym-1041092"></a>

## HLODOutliner::SHLODOutliner::CloseOpenAssetEditors

Source/Editor/HierarchicalLODOutliner/Private/HLODOutliner.h, строка 460 · prototype

```
void HLODOutliner::SHLODOutliner::CloseOpenAssetEditors()
```

[Разбор связанной реализации](symbols-1041.md#sym-1040986)

Комментарий исходника

```
Closes asset editors showing HLOD data
```

<a id="sym-1041093"></a>

## HLODOutliner::FDragDropPayload::FDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.cpp, строка 26 · function

```
HLODOutliner::FDragDropPayload::FDragDropPayload()
```

Границы Ctags · строки 26–31

```
28 Записывает в LODActors значение TArray<TWeakObjectPtr<AActor>>()
29 Записывает в StaticMeshActors значение TArray<TWeakObjectPtr<AActor>>()
30 Записывает в bSceneOutliner значение false
```

<a id="sym-1041094"></a>

## HLODOutliner::FDragDropPayload::ParseDrag

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.cpp, строка 33 · function

```
EClusterGenerationError HLODOutliner::FDragDropPayload::ParseDrag(const FDragDropOperation & Operation)
```

Границы Ctags · строки 33–86

```
35 Объявляет — EClusterGenerationError ErrorValue = EClusterGenerationError::None;
37 Если (Operation.IsOfType<FHLODOutlinerDragDropOp>())
39   Записывает в bSceneOutliner значение false
41   Объявляет — const auto& OutlinerOp = static_cast<const FHLODOutlinerDragDropOp&>(Operation);
43   Если (OutlinerOp.StaticMeshActorOp.IsValid())
45     Записывает в StaticMeshActors значение OutlinerOp.StaticMeshActorOp->Actors
48   Если (OutlinerOp.LODActorOp.IsValid())
50     Записывает в LODActors значение OutlinerOp.LODActorOp->Actors
53   Обновляет ErrorValue операцией |= с EClusterGenerationError::ValidActor
55 Иначе
55   Если (Operation.IsOfType<FActorDragDropGraphEdOp>())
57     Записывает в bSceneOutliner значение true
59     Объявляет — int32 NumInvalidActors = 0;
60     Объявляет — const auto& ActorOp = static_cast<const FActorDragDropGraphEdOp&>(Operation);
61     Перебор — for (auto& ActorPtr : ActorOp.Actors)
63       Объявляет — AActor* Actor = ActorPtr.Get();
64       Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
65       Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
67       Объявляет — EClusterGenerationError ClusterGenerationResult = Utilities->ShouldGenerateCluster(Actor, INDEX_NONE);
68       Обновляет ErrorValue операцией |= с ClusterGenerationResult
69       Если ((ClusterGenerationResult & EClusterGenerationError::ValidActor) != EClusterGenerationError::None)
71         Если (!StaticMeshActors.IsSet())
73           Записывает в StaticMeshActors значение TArray<TWeakObjectPtr<AActor>>()
76         Вызывает StaticMeshActors->Add(Actor)
78       Иначе
80         Операция — ++NumInvalidActors
85 Возвращает ErrorValue
```

<a id="sym-1041095"></a>

## HLODOutliner::CreateDragDropOperation

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.cpp, строка 88 · function

```
TSharedPtr<FDragDropOperation> HLODOutliner::CreateDragDropOperation(const TArray<FTreeItemPtr> & InTreeItems)
```

AST · строки 88–104

```
90 Объявляет — FDragDropPayload DraggedObjects;
91 Перебор — for (const auto& Item : InTreeItems)
93   Вызывает Item->PopulateDragDropPayload(DraggedObjects)
96 Если (DraggedObjects.LODActors.IsSet() || DraggedObjects.StaticMeshActors.IsSet())
98   Объявляет — TSharedPtr<FHLODOutlinerDragDropOp> OutlinerOp = MakeShareable(new FHLODOutlinerDragDropOp(DraggedObjects));
99   Вызывает OutlinerOp->Construct()
100   Возвращает OutlinerOp
103 Возвращает nullptr
```

<a id="sym-1041096"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::FHLODOutlinerDragDropOp

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.cpp, строка 106 · function

```
HLODOutliner::FHLODOutlinerDragDropOp::FHLODOutlinerDragDropOp(const FDragDropPayload & DraggedObjects)
```

Границы Ctags · строки 106–121

```
110 Если (DraggedObjects.StaticMeshActors)
112   Записывает в StaticMeshActorOp значение MakeShareable(new FActorDragDropOp)
113   Вызывает StaticMeshActorOp->Init(DraggedObjects.StaticMeshActors.GetValue())
116 Если (DraggedObjects.LODActors)
118   Записывает в LODActorOp значение MakeShareable(new FActorDragDropOp)
119   Вызывает LODActorOp->Init(DraggedObjects.LODActors.GetValue())
```

<a id="sym-1041097"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultDecorator

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.cpp, строка 123 · function

```
TSharedPtr<SWidget> HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultDecorator() const
```

Границы Ctags · строки 123–175

```
125 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
127 Операция — VerticalBox->AddSlot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Visibility(this, &FHLODOutlinerDragDropOp::GetOverrideVisibility) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 3.0f, 0.0f) [ SNew(SImage) .Image(this, &FHLODOutlinerDragDropOp::GetOverrideIcon) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FHLODOutlinerDragDropOp::GetOverrideText) ] ] ]
154 Если (LODActorOp.IsValid())
156   Объявляет — auto Content = LODActorOp->GetDefaultDecorator();
157   Если (Content.IsValid())
159     Вызывает Content->SetVisibility(TAttribute<EVisibility>(this, &FHLODOutlinerDragDropOp::GetDefaultVisibility))
160     Операция — VerticalBox->AddSlot()[Content.ToSharedRef()]
164 Если (StaticMeshActorOp.IsValid())
166   Объявляет — auto Content = StaticMeshActorOp->GetDefaultDecorator();
167   Если (Content.IsValid())
169     Вызывает Content->SetVisibility(TAttribute<EVisibility>(this, &FHLODOutlinerDragDropOp::GetDefaultVisibility))
170     Операция — VerticalBox->AddSlot()[Content.ToSharedRef()]
174 Возвращает VerticalBox
```

<a id="sym-1041098"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideVisibility

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.cpp, строка 177 · function

```
EVisibility HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideVisibility() const
```

Границы Ctags · строки 177–180

```
179 Возвращает OverrideText.IsEmpty() && OverrideIcon == nullptr ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1041099"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultVisibility

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.cpp, строка 182 · function

```
EVisibility HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultVisibility() const
```

Границы Ctags · строки 182–185

```
184 Возвращает OverrideText.IsEmpty() && OverrideIcon == nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1041100"></a>

## HLODOutliner::FDragDropPayload::FDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 34 · prototype

```
HLODOutliner::FDragDropPayload::FDragDropPayload()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041093)

Комментарий исходника

```
Default constructor, resulting in unset contents
```

<a id="sym-1041101"></a>

## HLODOutliner::FDragDropPayload::FDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 38 · function

```
HLODOutliner::FDragDropPayload::FDragDropPayload(const TArray<TItem> & InDraggedItems)
```

AST · строки 38–44

```
40 Перебор — for (const auto& Item : InDraggedItems)
42   Вызывает Item->PopulateDragDropPayload(*this)
```

<a id="sym-1041102"></a>

## HLODOutliner::FDragDropPayload::ParseDrag

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 62 · prototype

```
EClusterGenerationError HLODOutliner::FDragDropPayload::ParseDrag(const FDragDropOperation & Operation)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041094)

Комментарий исходника

```
Parse a drag operation into our list of actors and folders
@return Error type None if the operation is viable for the HLOD outliner to process, Error type X otherwise
```

<a id="sym-1041103"></a>

## HLODOutliner::CreateDragDropOperation

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 66 · prototype

```
TSharedPtr<FDragDropOperation> HLODOutliner::CreateDragDropOperation(const TArray<FTreeItemPtr> & InTreeItems)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041095)

Комментарий исходника

```
Construct a new Drag and drop operation for a scene outliner
```

<a id="sym-1041104"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 81 · prototype

```
HLODOutliner::FHLODOutlinerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FHLODOutlinerDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1041105"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::FHLODOutlinerDragDropOp

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 83 · prototype

```
HLODOutliner::FHLODOutlinerDragDropOp::FHLODOutlinerDragDropOp(const FDragDropPayload & DraggedObjects)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041096)

<a id="sym-1041106"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::ResetTooltip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 91 · function

```
void HLODOutliner::FHLODOutlinerDragDropOp::ResetTooltip()
```

AST · строки 91–95

```
93 Записывает в OverrideText значение FText()
94 Записывает в OverrideIcon значение nullptr
```

<a id="sym-1041107"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::SetTooltip

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 97 · function

```
void HLODOutliner::FHLODOutlinerDragDropOp::SetTooltip(FText InOverrideText,const FSlateBrush * InOverrideIcon)
```

AST · строки 97–101

```
99 Записывает в OverrideText значение InOverrideText
100 Записывает в OverrideIcon значение InOverrideIcon
```

<a id="sym-1041108"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultDecorator

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 103 · prototype

```
TSharedPtr<SWidget> HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041097)

<a id="sym-1041109"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideVisibility

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 107 · prototype

```
EVisibility HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideVisibility() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041098)

<a id="sym-1041110"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultVisibility

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 108 · prototype

```
EVisibility HLODOutliner::FHLODOutlinerDragDropOp::GetDefaultVisibility() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041099)

<a id="sym-1041111"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideText

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 111 · function

```
FText HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideText() const
```

AST · строки 111–111

```
111 Возвращает OverrideText
```

<a id="sym-1041112"></a>

## HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideIcon

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 114 · function

```
const FSlateBrush * HLODOutliner::FHLODOutlinerDragDropOp::GetOverrideIcon() const
```

AST · строки 114–114

```
114 Возвращает OverrideIcon
```

<a id="sym-1041113"></a>

## HLODOutliner::FDragValidationInfo::FDragValidationInfo

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 129 · function

```
HLODOutliner::FDragValidationInfo::FDragValidationInfo(const EHierarchicalLODActionType InActionType,const FHLODOutlinerDragDropOp::ToolTipIconType InTooltipIconType,const FText InValidationText)
```

AST · строки 129–134

```
130 Инициализирует — : TooltipIconType(InTooltipIconType) , ValidationText(InValidationText) , ActionType(InActionType)
133 Пустое тело функции.
```

<a id="sym-1041114"></a>

## HLODOutliner::FDragValidationInfo::Invalid

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 137 · function

```
FDragValidationInfo HLODOutliner::FDragValidationInfo::Invalid()
```

AST · строки 137–140

```
139 Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, FText())
```

<a id="sym-1041115"></a>

## HLODOutliner::FDragValidationInfo::IsValid

Source/Editor/HierarchicalLODOutliner/Private/HLODOutlinerDragDrop.h, строка 143 · function

```
bool HLODOutliner::FDragValidationInfo::IsValid() const
```

AST · строки 143–153

```
145 Выбор ветви — switch (TooltipIconType)
147   Ветка FHLODOutlinerDragDropOp::ToolTip_Compatible
148   Ветка FHLODOutlinerDragDropOp::ToolTip_MultipleSelection_Compatible
149     Возвращает true
150   Ветка default
151     Возвращает false
```

<a id="sym-1041116"></a>

## HLODOutliner::UpdateOperationDecorator

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 40 · function

```
void HLODOutliner::UpdateOperationDecorator(const FDragDropEvent & Event,const FDragValidationInfo & ValidationInfo)
```

AST · строки 40–66

```
42 Объявляет — const FSlateBrush* Icon = ValidationInfo.IsValid() ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
44 Объявляет — FDragDropOperation* Operation = Event.GetOperation().Get();
45 Если (Operation)
47   Если (Operation->IsOfType<FHLODOutlinerDragDropOp>())
49     Объявляет — auto* OutlinerOp = static_cast<FHLODOutlinerDragDropOp*>(Operation);
50     Вызывает OutlinerOp->SetTooltip(ValidationInfo.ValidationText, Icon)
52   Иначе
52     Если (Operation->IsOfType<FActorDragDropGraphEdOp>())
54       Объявляет — auto* ActorOp = static_cast<FActorDragDropGraphEdOp*>(Operation);
56       Если (ValidationInfo.IsValid())
58         Вызывает ActorOp->SetToolTip(FActorDragDropGraphEdOp::ToolTip_CompatibleGeneric, ValidationInfo.ValidationText )
60       Иначе
62         Вызывает ActorOp->SetToolTip(FActorDragDropGraphEdOp::ToolTip_IncompatibleGeneric, ValidationInfo.ValidationText)
```

<a id="sym-1041117"></a>

## HLODOutliner::ResetOperationDecorator

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 68 · function

```
void HLODOutliner::ResetOperationDecorator(const FDragDropEvent & Event)
```

AST · строки 68–78

```
70 Объявляет — FDragDropOperation* Operation = Event.GetOperation().Get();
71 Если (Operation)
73   Если (Operation->IsOfType<FActorDragDropGraphEdOp>())
75     Вызывает static_cast<FActorDragDropGraphEdOp*>(Operation)->ResetToDefaultToolTip()
```

<a id="sym-1041118"></a>

## HLODOutliner::OnDragDetected

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 80 · function

```
FReply HLODOutliner::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<STableViewBase> Table)
```

AST · строки 80–95

```
82 Объявляет — auto TablePtr = Table.Pin();
83 Если (TablePtr.IsValid() && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
85   Объявляет — auto TreeView = (STreeView< FTreeItemPtr >*)TablePtr.Get();
87   Объявляет — auto Operation = HLODOutliner::CreateDragDropOperation(TreeView->GetSelectedItems());
88   Если (Operation.IsValid())
90     Возвращает FReply::Handled().BeginDragDrop(Operation.ToSharedRef())
94 Возвращает FReply::Unhandled()
```

<a id="sym-1041119"></a>

## HLODOutliner::HandleDrop

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 97 · function

```
FReply HLODOutliner::HandleDrop(TWeakPtr<STableViewBase> Widget,const FDragDropEvent & DragDropEvent,IDropTarget & DropTarget,FDragValidationInfo & ValidationInfo,SHLODWidgetItem * DroppedWidget,bool bApplyDrop)
```

AST · строки 97–186

```
99 Объявляет — FDragDropPayload DraggedObjects;
101 Объявляет — EClusterGenerationError ErrorValue = DraggedObjects.ParseDrag(*DragDropEvent.GetOperation());
103 Если (ErrorValue != EClusterGenerationError::ValidActor)
106   Объявляет — FString ErrorString("Selection contains:");
107   Если ((ErrorValue & EClusterGenerationError::AlreadyClustered) != EClusterGenerationError::None)
109     Обновляет ErrorString операцией += с LOCTEXT("ActorsAlreadyClustered", "\n- Already clustered Actor(s)").ToString()
112   Если ((ErrorValue & EClusterGenerationError::InvalidActor) != EClusterGenerationError::None)
114     Обновляет ErrorString операцией += с LOCTEXT("InvalidActorsSelected", "\n- Invalid Actor(s)").ToString()
117   Если ((ErrorValue & EClusterGenerationError::ActorHiddenInGame) != EClusterGenerationError::None)
119     Обновляет ErrorString операцией += с LOCTEXT("ActorsHiddenInGame", "\n- Actor(s) which are hidden In Game").ToString()
122   Если ((ErrorValue & EClusterGenerationError::ExcludedActor) != EClusterGenerationError::None)
124     Обновляет ErrorString операцией += с LOCTEXT("ActorsExcludedFromHLOD", "\n- Actor(s) which are set to be excluded from HLOD generation").ToString()
127   Если ((ErrorValue & EClusterGenerationError::LODActor) != EClusterGenerationError::None)
129     Обновляет ErrorString операцией += с LOCTEXT("LODActorsSelected", "\n- LOD Actor(s)").ToString()
132   Если ((ErrorValue & EClusterGenerationError::ActorTooSmall) != EClusterGenerationError::None)
134     Обновляет ErrorString операцией += с LOCTEXT("InvisibleBoundActors", "\n- Actor(s) with invisible Bounds").ToString()
137   Если ((ErrorValue & EClusterGenerationError::ComponentHiddenInGame) != EClusterGenerationError::None)
139     Обновляет ErrorString операцией += с LOCTEXT("ComponentsHiddenInGame", "\n- Actor(s) with Components set to be hidden In Game").ToString()
142   Если ((ErrorValue & EClusterGenerationError::MoveableComponent) != EClusterGenerationError::None)
144     Обновляет ErrorString операцией += с LOCTEXT("MoveableActors", "\n- Actor(s) with Moveable Components").ToString()
147   Если ((ErrorValue & EClusterGenerationError::ExcludedComponent) != EClusterGenerationError::None)
149     Обновляет ErrorString операцией += с LOCTEXT("ComponentsExcluded", "\n- Actor(s) with Components set to be excluded from HLOD generation").ToString()
152   Если ((ErrorValue & EClusterGenerationError::ValidActor) != EClusterGenerationError::None)
155     Записывает в ValidationInfo значение DropTarget.ValidateDrop(DraggedObjects)
156     Объявляет — FTextBuilder TextBuilder;
157     Вызывает TextBuilder.AppendLineFormat(FTextFormat::FromString("{0} - (Warning) {1}"), ValidationInfo.ValidationText, FText::FromString(ErrorString))
158     Записывает в ValidationInfo.ValidationText значение TextBuilder.ToText()
160   Иначе
163     Записывает в ValidationInfo значение FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, FText::FromString(TEXT("(Error) ") + ErrorString))
164     Возвращает FReply::Unhandled()
167 Иначе
169   Записывает в ValidationInfo значение DropTarget.ValidateDrop(DraggedObjects)
173 Если (!ValidationInfo.IsValid())
176   Возвращает FReply::Handled()
179 Если (bApplyDrop)
181   Записывает в DraggedObjects.OutlinerWorld значение DroppedWidget->GetWorld()
182   Вызывает DropTarget.OnDrop(DraggedObjects, ValidationInfo, Widget.Pin().ToSharedRef())
185 Возвращает FReply::Handled()
```

<a id="sym-1041120"></a>

## HLODOutliner::SHLODWidgetItem::Construct

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 189 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void HLODOutliner::SHLODWidgetItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 189–203

```
191 Записывает в this->TreeItem значение InArgs._TreeItemToVisualize.Get()
192 Записывает в this->Outliner значение InArgs._Outliner
193 Записывает в this->World значение InArgs._World
194 Вызывает check(TreeItem)
196 Записывает в WeakTableViewBase значение InOwner
198 Объявляет — auto Args = FSuperRowType::FArguments() .Padding(1.0f) .OnDragDetected_Static(HLODOutliner::OnDragDetected, TWeakPtr<STableViewBase>(InOwner));
202 Вызывает SMultiColumnTableRow< FTreeItemPtr >::Construct(Args, InOwner)
```

<a id="sym-1041121"></a>

## HLODOutliner::SHLODWidgetItem::GenerateWidgetForColumn

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 206 · function

```
TSharedRef<SWidget> HLODOutliner::SHLODWidgetItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 206–297

```
208 Объявляет — const float DefaultColumnHorizontalPadding = 24.0f;
209 Объявляет — const float LastColumnHorizontalPadding = 8.0f;
211 Если (ColumnName == TEXT("SceneActorName"))
213   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(20) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SHLODWidgetItem::GetItemDisplayString) .ColorAndOpacity(this, &SHLODWidgetItem::GetTint) ]
233 Иначе
233   Если (ColumnName == TEXT("RawTriangleCount") && TreeItem->GetTreeItemType() == ITreeItem::HierarchicalLODActor)
235     Объявляет — FLODActorItem* Item = static_cast<FLODActorItem*>(TreeItem);
237     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(DefaultColumnHorizontalPadding, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item, &FLODActorItem::GetRawNumTrianglesAsText) .ColorAndOpacity(this, &SHLODWidgetItem::GetTint) ]
248   Иначе
248     Если (ColumnName == TEXT("ReducedTriangleCount") && TreeItem->GetTreeItemType() == ITreeItem::HierarchicalLODActor)
250       Объявляет — FLODActorItem* Item = static_cast<FLODActorItem*>(TreeItem);
252       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(DefaultColumnHorizontalPadding, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item, &FLODActorItem::GetReducedNumTrianglesAsText) .ColorAndOpacity(this, &SHLODWidgetItem::GetTint) ]
263     Иначе
263       Если (ColumnName == TEXT("ReductionPercentage") && TreeItem->GetTreeItemType() == ITreeItem::HierarchicalLODActor)
265         Объявляет — FLODActorItem* Item = static_cast<FLODActorItem*>(TreeItem);
267         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(DefaultColumnHorizontalPadding, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item, &FLODActorItem::GetReductionPercentageAsText) .ColorAndOpacity(this, &SHLODWidgetItem::GetTint) ]
278       Иначе
278         Если (ColumnName == TEXT("Level") && TreeItem->GetTreeItemType() == ITreeItem::HierarchicalLODActor)
280           Объявляет — FLODActorItem* Item = static_cast<FLODActorItem*>(TreeItem);
282           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(LastColumnHorizontalPadding, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Item, &FLODActorItem::GetLevelAsText) .ColorAndOpacity(this, &SHLODWidgetItem::GetTint) ]
293         Иначе
295           Возвращает SNullWidget::NullWidget
```

<a id="sym-1041122"></a>

## HLODOutliner::SHLODWidgetItem::GetItemDisplayString

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 301 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText HLODOutliner::SHLODWidgetItem::GetItemDisplayString() const
```

AST · строки 301–304

```
303 Возвращает FText::FromString(TreeItem->GetDisplayString())
```

<a id="sym-1041123"></a>

## HLODOutliner::SHLODWidgetItem::GetTint

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 306 · function

```
FSlateColor HLODOutliner::SHLODWidgetItem::GetTint() const
```

Возвращает результат TreeItem->GetTint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает TreeItem->GetTint()
```

<a id="sym-1041124"></a>

## HLODOutliner::SHLODWidgetItem::OnDragEnter

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 311 · function

```
void HLODOutliner::SHLODWidgetItem::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

AST · строки 311–320

```
313 Если (TreeItem)
315   Объявляет — FDragValidationInfo ValidationInfo = FDragValidationInfo::Invalid();
317   Вызывает HLODOutliner::HandleDrop(WeakTableViewBase, DragDropEvent, *TreeItem, ValidationInfo, this, false)
318   Вызывает UpdateOperationDecorator(DragDropEvent, ValidationInfo)
```

<a id="sym-1041125"></a>

## HLODOutliner::SHLODWidgetItem::OnDragLeave

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 322 · function

```
void HLODOutliner::SHLODWidgetItem::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

Передаёт управление ResetOperationDecorator с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает ResetOperationDecorator(DragDropEvent)
```

<a id="sym-1041126"></a>

## HLODOutliner::SHLODWidgetItem::OnDragOver

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 327 · function

```
FReply HLODOutliner::SHLODWidgetItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает FReply::Handled()
```

<a id="sym-1041127"></a>

## HLODOutliner::SHLODWidgetItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.cpp, строка 332 · function

```
FReply HLODOutliner::SHLODWidgetItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 332–341

```
334 Если (TreeItem)
336   Объявляет — FDragValidationInfo ValidationInfo = FDragValidationInfo::Invalid();
337   Возвращает HLODOutliner::HandleDrop(WeakTableViewBase, DragDropEvent, *TreeItem, ValidationInfo, this, true)
340 Возвращает FReply::Unhandled()
```

<a id="sym-1041128"></a>

## HLODOutliner::SHLODWidgetItem::SLATE_BEGIN_ARGS

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 38 · function

```
HLODOutliner::SHLODWidgetItem::SLATE_BEGIN_ARGS(SHLODWidgetItem)
```

AST · строки 38–42

```
39 Инициализирует — : _TreeItemToVisualize(), _Outliner(), _World()
42 Пустое тело функции.
```

<a id="sym-1041129"></a>

## HLODOutliner::SHLODWidgetItem::Construct

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 55 · prototype

```
void HLODOutliner::SHLODWidgetItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner)
```

Комментарий исходника

```
Construct child widgets that comprise this widget.

@param InArgs Declaration from which to construct this widget.
```

<a id="sym-1041130"></a>

## HLODOutliner::SHLODWidgetItem::GenerateWidgetForColumn

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 59 · prototype

```
TSharedRef<SWidget> HLODOutliner::SHLODWidgetItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041121)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-1041131"></a>

## HLODOutliner::SHLODWidgetItem::GetWorld

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 62 · function

```
UWorld * HLODOutliner::SHLODWidgetItem::GetWorld() const
```

AST · строки 62–62

```
62 Возвращает World
```

<a id="sym-1041132"></a>

## HLODOutliner::SHLODWidgetItem::GetItemDisplayString

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 65 · prototype

```
FText HLODOutliner::SHLODWidgetItem::GetItemDisplayString() const
```

Комментарий исходника

```
Returns the display string of the node
```

<a id="sym-1041133"></a>

## HLODOutliner::SHLODWidgetItem::GetTint

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 68 · prototype

```
FSlateColor HLODOutliner::SHLODWidgetItem::GetTint() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041123)

Комментарий исходника

```
Returns the tint of the node
```

<a id="sym-1041134"></a>

## HLODOutliner::SHLODWidgetItem::OnDragEnter

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 71 · prototype

```
void HLODOutliner::SHLODWidgetItem::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041124)

Комментарий исходника

```
~ Begin STableRow Interface.
```

<a id="sym-1041135"></a>

## HLODOutliner::SHLODWidgetItem::OnDragLeave

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 72 · prototype

```
void HLODOutliner::SHLODWidgetItem::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041125)

<a id="sym-1041136"></a>

## HLODOutliner::SHLODWidgetItem::OnDragOver

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 73 · prototype

```
FReply HLODOutliner::SHLODWidgetItem::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041126)

<a id="sym-1041137"></a>

## HLODOutliner::SHLODWidgetItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/HLODTreeWidgetItem.h, строка 74 · prototype

```
FReply HLODOutliner::SHLODWidgetItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041127)

<a id="sym-1041138"></a>

## FHierarchicalLODOutlinerModule::StartupModule

Source/Editor/HierarchicalLODOutliner/Private/HierarchicalLODOutlinerModule.cpp, строка 25 · function

```
void FHierarchicalLODOutlinerModule::StartupModule()
```

AST · строки 25–29

```
27 Вызывает check(GUnrealEd)
28 Записывает в ArrayChangedDelegate значение GUnrealEd->OnHLODLevelsArrayChanged().AddRaw(this, &FHierarchicalLODOutlinerModule::OnHLODLevelsArrayChangedEvent)
```

<a id="sym-1041139"></a>

## FHierarchicalLODOutlinerModule::ShutdownModule

Source/Editor/HierarchicalLODOutliner/Private/HierarchicalLODOutlinerModule.cpp, строка 31 · function

```
void FHierarchicalLODOutlinerModule::ShutdownModule()
```

AST · строки 31–37

```
33 Если (GUnrealEd)
35   Вызывает GUnrealEd->OnHLODLevelsArrayChanged().Remove(ArrayChangedDelegate)
```

<a id="sym-1041140"></a>

## FHierarchicalLODOutlinerModule::OnHLODLevelsArrayChangedEvent

Source/Editor/HierarchicalLODOutliner/Private/HierarchicalLODOutlinerModule.cpp, строка 39 · function

```
void FHierarchicalLODOutlinerModule::OnHLODLevelsArrayChangedEvent()
```

AST · строки 39–88

```
41 Объявляет — UWorld* CurrentWorld = nullptr;
44 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
46   Если (Context.WorldType == EWorldType::PIE)
48     Записывает в CurrentWorld значение Context.World()
49     Выходит из ближайшего цикла или switch — break;
51   Иначе
51     Если (Context.WorldType == EWorldType::Editor)
53       Записывает в CurrentWorld значение Context.World()
57 Объявляет — AWorldSettings* WorldSettings = (CurrentWorld) ? CurrentWorld->GetWorldSettings() : nullptr;
59 Если (WorldSettings)
61   Объявляет — TArray<FHierarchicalSimplification>& HierarchicalLODSetup = WorldSettings->GetHierarchicalLODSetup();
62   Объявляет — int32 NumHLODLevels = WorldSettings->NumHLODLevels;
64   Если (HierarchicalLODSetup.Num() > 1 && HierarchicalLODSetup.Num() > NumHLODLevels)
67     Объявляет — FHierarchicalSimplification& NewLevelSetup = HierarchicalLODSetup.Last();
68     Объявляет — const FHierarchicalSimplification& OldLastLevelSetup = HierarchicalLODSetup[HierarchicalLODSetup.Num() - 2];
70     Записывает в NewLevelSetup.SimplificationMethod значение OldLastLevelSetup.SimplificationMethod
71     Записывает в NewLevelSetup.MergeSetting значение OldLastLevelSetup.MergeSetting
72     Записывает в NewLevelSetup.ProxySetting значение OldLastLevelSetup.ProxySetting
73     Записывает в NewLevelSetup.ApproximateSettings значение OldLastLevelSetup.ApproximateSettings
75     Записывает в NewLevelSetup.DesiredBoundRadius значение OldLastLevelSetup.DesiredBoundRadius * 2.5f
76     Записывает в NewLevelSetup.DesiredFillingPercentage значение FMath::Max(OldLastLevelSetup.DesiredFillingPercentage * 0.75f, 1.0f)
77     Записывает в NewLevelSetup.TransitionScreenSize значение OldLastLevelSetup.TransitionScreenSize * 0.75f
78     Записывает в NewLevelSetup.MinNumberOfActorsToBuild значение OldLastLevelSetup.MinNumberOfActorsToBuild
80   Иначе
80     Если (HierarchicalLODSetup.Num() < NumHLODLevels)
83       Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
84       Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
85       Вызывает Utilities->DeleteLODActorsInHLODLevel(CurrentWorld, NumHLODLevels - 1)
```

<a id="sym-1041141"></a>

## FHierarchicalLODOutlinerModule::CreateHLODOutlinerWidget

Source/Editor/HierarchicalLODOutliner/Private/HierarchicalLODOutlinerModule.cpp, строка 90 · function

```
TSharedRef<SWidget> FHierarchicalLODOutlinerModule::CreateHLODOutlinerWidget()
```

AST · строки 90–94

```
92 Вызывает SAssignNew(HLODWindow, HLODOutliner::SHLODOutliner)
93 Возвращает HLODWindow->AsShared()
```

<a id="sym-1041142"></a>

## IMPLEMENT_MODULE

Source/Editor/HierarchicalLODOutliner/Private/HierarchicalLODOutlinerModule.cpp, строка 96 · prototype

```
IMPLEMENT_MODULE(FHierarchicalLODOutlinerModule,HierarchicalLODOutliner)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1041143"></a>

## HLODOutliner::IDropTarget::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 20 · prototype

```
FDragValidationInfo HLODOutliner::IDropTarget::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1041144"></a>

## HLODOutliner::IDropTarget::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 23 · prototype

```
void HLODOutliner::IDropTarget::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1041145"></a>

## HLODOutliner::ITreeItem::ITreeItem

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 42 · function

```
HLODOutliner::ITreeItem::ITreeItem()
```

AST · строки 42–42

```
42 Инициализирует — : Parent(nullptr), Type(Invalid), bIsExpanded(false)
42 Пустое тело функции.
```

<a id="sym-1041146"></a>

## HLODOutliner::ITreeItem::~ITreeItem

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 43 · prototype

```
HLODOutliner::ITreeItem::~ITreeItem()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1041147"></a>

## HLODOutliner::ITreeItem::GetParent

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 56 · function

```
FTreeItemPtr HLODOutliner::ITreeItem::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает Parent.Pin()
```

<a id="sym-1041148"></a>

## HLODOutliner::ITreeItem::AddChild

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 62 · function

```
void HLODOutliner::ITreeItem::AddChild(FTreeItemRef Child)
```

AST · строки 62–66

```
64 Записывает в Child->Parent значение AsShared()
65 Вызывает Children.Add(MoveTemp(Child))
```

<a id="sym-1041149"></a>

## HLODOutliner::ITreeItem::RemoveChild

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 69 · function

```
void HLODOutliner::ITreeItem::RemoveChild(const FTreeItemRef & Child)
```

AST · строки 69–75

```
71 Если (Children.Remove(Child))
73   Записывает в Child->Parent значение nullptr
```

<a id="sym-1041150"></a>

## HLODOutliner::ITreeItem::GetTreeItemType

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 78 · function

```
const TreeItemType HLODOutliner::ITreeItem::GetTreeItemType()
```

AST · строки 78–81

```
80 Возвращает Type
```

<a id="sym-1041151"></a>

## HLODOutliner::ITreeItem::GetChildren

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 84 · function

```
const TArray<TWeakPtr<ITreeItem>> & HLODOutliner::ITreeItem::GetChildren() const
```

Границы Ctags · строки 84–87

```
86 Возвращает Children
```

<a id="sym-1041152"></a>

## HLODOutliner::ITreeItem::GetDisplayString

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 94 · prototype

```
FString HLODOutliner::ITreeItem::GetDisplayString() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1041153"></a>

## HLODOutliner::ITreeItem::CanInteract

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 97 · prototype

```
bool HLODOutliner::ITreeItem::CanInteract() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1041154"></a>

## HLODOutliner::ITreeItem::OnExpansionChanged

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 100 · function

```
void HLODOutliner::ITreeItem::OnExpansionChanged()
```

Границы Ctags · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1041155"></a>

## HLODOutliner::ITreeItem::GenerateContextMenu

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 103 · function

```
void HLODOutliner::ITreeItem::GenerateContextMenu(UToolMenu * Menu,SHLODOutliner & Outliner)
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1041156"></a>

## HLODOutliner::ITreeItem::PopulateDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 106 · prototype

```
void HLODOutliner::ITreeItem::PopulateDragDropPayload(FDragDropPayload & Payload) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1041157"></a>

## HLODOutliner::ITreeItem::GetID

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 109 · prototype

```
FTreeItemID HLODOutliner::ITreeItem::GetID()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1041158"></a>

## HLODOutliner::ITreeItem::GetTint

Source/Editor/HierarchicalLODOutliner/Private/ITreeItem.h, строка 112 · function

```
FSlateColor HLODOutliner::ITreeItem::GetTint() const
```

Возвращает результат FLinearColor с аргументами 1.0f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FLinearColor(1.0f, 1.0f, 1.0f)
```

<a id="sym-1041159"></a>

## HLODOutliner::FLODActorItem::FLODActorItem

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 32 · function

```
HLODOutliner::FLODActorItem::FLODActorItem(ALODActor * InLODActor)
```

Выполняет присваивание Type из ITreeItem::HierarchicalLODActor. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 32–37

```
36 Записывает в Type значение ITreeItem::HierarchicalLODActor
```

<a id="sym-1041160"></a>

## HLODOutliner::FLODActorItem::CanInteract

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 40 · function

```
bool HLODOutliner::FLODActorItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 40–43

```
42 Возвращает true
```

<a id="sym-1041161"></a>

## HLODOutliner::FLODActorItem::GenerateContextMenu

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 45 · function

```
void HLODOutliner::FLODActorItem::GenerateContextMenu(UToolMenu * Menu,SHLODOutliner & Outliner)
```

Границы Ctags · строки 45–78

```
47 Объявляет — auto SharedOutliner = StaticCastSharedRef<SHLODOutliner>(Outliner.AsShared());
49 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
50 Вызывает Section.AddMenuEntry("SelectLODActor", LOCTEXT("SelectLODActor", "Select LOD Actor"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::SelectLODActor)))
52 Вызывает Section.AddMenuEntry("SelectContainedActors", LOCTEXT("SelectContainedActors", "Select Contained Actors"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::SelectContainedActors)))
54 Если (!LODActor->IsBuilt())
56   Вызывает Section.AddMenuEntry("BuildLODActorMesh", LOCTEXT("BuildLODActorMesh", "Build Proxy Mesh"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::BuildLODActor)))
58 Иначе
60   Вызывает Section.AddMenuEntry("ForceView", LOCTEXT("ForceView", "ForceView"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::ForceViewLODActor)))
61   Вызывает Section.AddMenuEntry("RebuildLODActorMesh", LOCTEXT("RebuildLODActorMesh", "Rebuild Proxy Mesh"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::RebuildLODActor)))
64 Вызывает Section.AddMenuEntry("CreateHLODVolume", LOCTEXT("CreateHLODVolume", "Create Containing Hierarchical Volume"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::CreateHierarchicalVolumeForActor)))
66 Объявляет — AActor* Actor = LODActor.Get();
67 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
68 Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
69 Объявляет — ALODActor* ParentActor = Utilities->GetParentLODActor(Actor);
70 Если (ParentActor && Parent.Pin()->GetTreeItemType() == TreeItemType::HierarchicalLODActor)
72   Вызывает Section.AddMenuEntry("RemoveChildFromCluster", LOCTEXT("RemoveChildFromCluster", "Remove from cluster"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::RemoveLODActorFromCluster)))
74 Иначе
76   Вызывает Section.AddMenuEntry("DeleteCluster", LOCTEXT("DeleteCluster", "Delete Cluster"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::DeleteCluster)))
```

<a id="sym-1041162"></a>

## HLODOutliner::FLODActorItem::GetDisplayString

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 80 · function

```
FString HLODOutliner::FLODActorItem::GetDisplayString() const
```

Границы Ctags · строки 80–96

```
82 Если (ALODActor* ActorPtr = LODActor.Get())
84   Объявляет — FString DisplayName = ActorPtr->GetName() + (!ActorPtr->HasValidSubActors() ? FString(" (Not enough mesh components)") : ((!ActorPtr->IsBuilt()) ? FString(" (Not built)") : FString()));
87   Если (ActorPtr->bOverrideMaterialMergeSettings || ActorPtr->bOverrideScreenSize || ActorPtr->bOverrideTransitionScreenSize)
89     Обновляет DisplayName операцией += с " (Using Cluster-based settings)"
92   Возвращает DisplayName
95 Возвращает FString()
```

<a id="sym-1041163"></a>

## HLODOutliner::FLODActorItem::GetID

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 98 · function

```
HLODOutliner::FTreeItemID HLODOutliner::FLODActorItem::GetID()
```

Границы Ctags · строки 98–101

```
100 Возвращает ID
```

<a id="sym-1041164"></a>

## HLODOutliner::FLODActorItem::GetTint

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 103 · function

```
FSlateColor HLODOutliner::FLODActorItem::GetTint() const
```

Границы Ctags · строки 103–112

```
105 Объявляет — ALODActor* LODActorPtr = LODActor.Get();
106 Если (LODActorPtr)
108   Возвращает !LODActorPtr->IsBuilt() ? FSlateColor::UseSubduedForeground() : FLinearColor(1.0f, 1.0f, 1.0f)
111 Возвращает FLinearColor(1.0f, 1.0f, 1.0f)
```

<a id="sym-1041165"></a>

## HLODOutliner::FLODActorItem::GetRawNumTrianglesAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 114 · function

```
FText HLODOutliner::FLODActorItem::GetRawNumTrianglesAsText() const
```

Границы Ctags · строки 114–125

```
116 Если (LODActor.IsValid())
118   Объявляет — const uint32 SubActorsTriangleCount = LODActor->GetNumTrianglesInSubActors();
119   Возвращает FText::FromString(FString::FromInt(SubActorsTriangleCount))
121 Иначе
123   Возвращает FText::FromString(TEXT("Not available"))
```

<a id="sym-1041166"></a>

## HLODOutliner::FLODActorItem::GetReducedNumTrianglesAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 127 · function

```
FText HLODOutliner::FLODActorItem::GetReducedNumTrianglesAsText() const
```

Границы Ctags · строки 127–138

```
129 Если (LODActor.IsValid())
131   Объявляет — const uint32 MergedCount = LODActor->GetNumTrianglesInMergedMesh();
132   Возвращает FText::FromString(FString::FromInt(MergedCount))
134 Иначе
136   Возвращает FText::FromString(TEXT("Not available"))
```

<a id="sym-1041167"></a>

## HLODOutliner::FLODActorItem::GetReductionPercentageAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 140 · function

```
FText HLODOutliner::FLODActorItem::GetReductionPercentageAsText() const
```

Границы Ctags · строки 140–154

```
142 Если (LODActor.IsValid())
144   Объявляет — const uint32 SubActorCount = LODActor->GetNumTrianglesInSubActors();
145   Объявляет — const uint32 MergedCount = LODActor->GetNumTrianglesInMergedMesh();
146   Объявляет — const float PercentageOfOriginal = ((float)MergedCount / (float)SubActorCount) * 100.0f;
147   Возвращает FText::FromString("%" + ((SubActorCount != 0) ? FString::SanitizeFloat(PercentageOfOriginal) : TEXT("0")))
149 Иначе
151   Возвращает FText::FromString(TEXT("Not available"))
```

<a id="sym-1041168"></a>

## HLODOutliner::FLODActorItem::GetLevelAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 156 · function

```
FText HLODOutliner::FLODActorItem::GetLevelAsText() const
```

Границы Ctags · строки 156–166

```
158 Если (LODActor.IsValid())
160   Возвращает FText::FromString(LODActor->SubActors.Num() ? LODActor->SubActors[0]->GetLevel()->GetOuter()->GetName() : TEXT(""))
162 Иначе
164   Возвращает FText::FromString(TEXT("Not available"))
```

<a id="sym-1041169"></a>

## HLODOutliner::FLODActorItem::PopulateDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 168 · function

```
void HLODOutliner::FLODActorItem::PopulateDragDropPayload(FDragDropPayload & Payload) const
```

Границы Ctags · строки 168–179

```
170 Объявляет — ALODActor* ActorPtr = LODActor.Get();
171 Если (ActorPtr)
173   Если (!Payload.LODActors)
175     Записывает в Payload.LODActors значение TArray<TWeakObjectPtr<AActor>>()
177   Вызывает Payload.LODActors->Add(LODActor)
```

<a id="sym-1041170"></a>

## HLODOutliner::FLODActorItem::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 181 · function

```
HLODOutliner::FDragValidationInfo HLODOutliner::FLODActorItem::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

Границы Ctags · строки 181–193

```
183 Если (Parent.IsValid())
185   Если (Parent.Pin()->GetTreeItemType() == ITreeItem::HierarchicalLODActor)
187     Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("CannotAddToChildCluster", "Cannot Add to Child cluster"))
191 Объявляет — FLODActorDropTarget Target(LODActor.Get());
192 Возвращает Target.ValidateDrop(DraggedObjects)
```

<a id="sym-1041171"></a>

## HLODOutliner::FLODActorItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 195 · function

```
void HLODOutliner::FLODActorItem::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

Границы Ctags · строки 195–202

```
197 Объявляет — FLODActorDropTarget Target(LODActor.Get());
198 Вызывает Target.OnDrop(DraggedObjects, ValidationInfo, DroppedOnWidget)
201 Записывает в bIsExpanded значение true
```

<a id="sym-1041172"></a>

## HLODOutliner::FLODActorDropTarget::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 204 · function

```
HLODOutliner::FDragValidationInfo HLODOutliner::FLODActorDropTarget::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

Границы Ctags · строки 204–350

```
206 Если (DraggedObjects.StaticMeshActors.IsSet() && DraggedObjects.StaticMeshActors->Num() > 0)
208   Если (DraggedObjects.LODActors->Num() == 0)
210     Если (DraggedObjects.bSceneOutliner == false)
212       Объявляет — bool bContaining = false;
215       Цикл — for (int32 ActorIndex = 0; ActorIndex < DraggedObjects.StaticMeshActors->Num(); ++ActorIndex)
217         Если (LODActor->SubActors.Contains(DraggedObjects.StaticMeshActors.GetValue()[ActorIndex]))
219           Записывает в bContaining значение true
220           Выходит из ближайшего цикла или switch — break;
224       Если (!bContaining)
226         Если (DraggedObjects.StaticMeshActors->Num() > 1)
228           Возвращает FDragValidationInfo(EHierarchicalLODActionType::MoveActorToCluster, FHLODOutlinerDragDropOp::ToolTip_MultipleSelection_Compatible, LOCTEXT("MoveMultipleToCluster", "Move Actors to Cluster"))
230         Иначе
232           Возвращает FDragValidationInfo(EHierarchicalLODActionType::MoveActorToCluster, FHLODOutlinerDragDropOp::ToolTip_Compatible, LOCTEXT("MoveToCluster", "Move Actor to Cluster"))
235       Иначе
237         Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("AlreadyInCluster", "Cannot Add to Existing cluster"))
240     Иначе
242       Объявляет — TArray<AActor*> Actors;
243       Перебор — for (auto StaticMeshActor : DraggedObjects.StaticMeshActors.GetValue())
245         Вызывает Actors.Add(StaticMeshActor.Get())
248       Вызывает Actors.Add(LODActor.Get())
250       Объявляет — const bool MultipleActors = DraggedObjects.StaticMeshActors->Num() > 1;
251       Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
252       Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
253       Если (Utilities->AreActorsInSamePersistingLevel(Actors))
255         Возвращает FDragValidationInfo(EHierarchicalLODActionType::AddActorToCluster, MultipleActors ? FHLODOutlinerDragDropOp::ToolTip_MultipleSelection_Compatible : FHLODOutlinerDragDropOp::ToolTip_Compatible, MultipleActors ? LOCTEXT("AddMultipleToCluster", "Add Actors to Cluster") : LOCTEXT("AddToCluster", "Add Actor to Cluster"))
259       Иначе
261         Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, MultipleActors ? FHLODOutlinerDragDropOp::ToolTip_MultipleSelection_Incompatible : FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("NotInSameLODLevel", "Actors are not all in the same persisting level"))
268   Если (DraggedObjects.bSceneOutliner)
270     Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("AlreadyInHLOD", "Actor is already in one of the Hierarchical LOD clusters"))
273 Иначе
273   Если (DraggedObjects.LODActors.IsSet() && DraggedObjects.LODActors->Num() > 0)
276     Если (!DraggedObjects.bSceneOutliner)
278       Объявляет — bool bValidForMerge = true;
279       Объявляет — bool bValidForChilding = true;
280       Объявляет — int32 FirstLODLevel = -1;
281       Объявляет — UObject* LevelOuter = nullptr;
282       Объявляет — UObject* SubActorOuter = (LODActor->SubActors.Num()) ? LODActor->SubActors[0]->GetOuter() : nullptr;
284       Перебор — for (auto Actor : DraggedObjects.LODActors.GetValue())
286         Объявляет — ALODActor* InLODActor = Cast<ALODActor>(Actor.Get());
288         Если (InLODActor)
291           Если (InLODActor == LODActor.Get() || LODActor->SubActors.Contains(InLODActor))
293             Записывает в bValidForMerge значение false
294             Записывает в bValidForChilding значение false
295             Выходит из ближайшего цикла или switch — break;
299           Если (FirstLODLevel == -1)
301             Записывает в FirstLODLevel значение InLODActor->LODLevel
304           Если (InLODActor->LODLevel != LODActor->LODLevel)
306             Записывает в bValidForMerge значение false
308             Если (InLODActor->LODLevel != FirstLODLevel)
310               Записывает в bValidForChilding значение false
315           Если (LevelOuter == nullptr)
317             Записывает в LevelOuter значение InLODActor->GetOuter()
319           Иначе
319             Если (LevelOuter != InLODActor->GetOuter())
321               Записывает в bValidForMerge значение false
322               Записывает в bValidForChilding значение false
325           Если (InLODActor->SubActors.Num() && SubActorOuter != InLODActor->SubActors[0]->GetOuter())
327             Записывает в bValidForChilding значение false
328             Записывает в bValidForMerge значение false
334       Если (bValidForMerge)
336         Возвращает FDragValidationInfo(EHierarchicalLODActionType::MergeClusters, (DraggedObjects.LODActors->Num() == 1) ? FHLODOutlinerDragDropOp::ToolTip_Compatible : FHLODOutlinerDragDropOp::ToolTip_MultipleSelection_Compatible, LOCTEXT("MergeHLODClusters", "Merge Cluster(s)"))
338       Иначе
338         Если (bValidForChilding)
340           Возвращает FDragValidationInfo(EHierarchicalLODActionType::ChildCluster, (DraggedObjects.LODActors->Num() == 1) ? FHLODOutlinerDragDropOp::ToolTip_Compatible : FHLODOutlinerDragDropOp::ToolTip_MultipleSelection_Compatible, LOCTEXT("ChildHLODClusters", "Add Child Cluster(s)"))
342         Иначе
344           Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("InvalidOperation", "Invalid Operation"))
349 Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("NotImplemented", "Not implemented"))
```

<a id="sym-1041173"></a>

## HLODOutliner::FLODActorDropTarget::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.cpp, строка 352 · function

```
void HLODOutliner::FLODActorDropTarget::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

Границы Ctags · строки 352–389

```
354 Объявляет — AActor* DropActor = LODActor.Get();
355 Если (!DropActor)
357   Завершает вызов без значения
360 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
361 Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
363 Объявляет — auto& DraggedStaticMeshActors = DraggedObjects.StaticMeshActors.GetValue();
364 Объявляет — auto& DraggedLODActors = DraggedObjects.LODActors.GetValue();
365 Если (ValidationInfo.ActionType == EHierarchicalLODActionType::AddActorToCluster || ValidationInfo.ActionType == EHierarchicalLODActionType::MoveActorToCluster)
367   Цикл — for (int32 ActorIndex = 0; ActorIndex < DraggedStaticMeshActors.Num(); ++ActorIndex)
369     Объявляет — auto Actor = DraggedStaticMeshActors[ActorIndex];
370     Вызывает Utilities->AddActorToCluster(Actor.Get(), LODActor.Get())
373 Иначе
373   Если (ValidationInfo.ActionType == EHierarchicalLODActionType::MergeClusters)
375     Цикл — for (int32 ActorIndex = 0; ActorIndex < DraggedLODActors.Num(); ++ActorIndex)
377       Объявляет — ALODActor* InLODActor = Cast<ALODActor>(DraggedLODActors[ActorIndex].Get());
378       Вызывает Utilities->MergeClusters(LODActor.Get(), InLODActor)
381   Иначе
381     Если (ValidationInfo.ActionType == EHierarchicalLODActionType::ChildCluster)
383       Цикл — for (int32 ActorIndex = 0; ActorIndex < DraggedLODActors.Num(); ++ActorIndex)
385         Объявляет — auto Actor = DraggedLODActors[ActorIndex];
386         Вызывает Utilities->AddActorToCluster(Actor.Get(), LODActor.Get())
```

<a id="sym-1041174"></a>

## HLODOutliner::FLODActorDropTarget::FLODActorDropTarget

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 29 · function

```
HLODOutliner::FLODActorDropTarget::FLODActorDropTarget(ALODActor * InLODActor)
```

AST · строки 29–29

```
29 Инициализирует — : LODActor(InLODActor)
29 Пустое тело функции.
```

<a id="sym-1041175"></a>

## HLODOutliner::FLODActorDropTarget::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 33 · prototype

```
FDragValidationInfo HLODOutliner::FLODActorDropTarget::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041172)

Комментарий исходника

```
Called to test whether the specified payload can be dropped onto this tree item
```

<a id="sym-1041176"></a>

## HLODOutliner::FLODActorDropTarget::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 36 · prototype

```
void HLODOutliner::FLODActorDropTarget::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041173)

Комментарий исходника

```
Called to drop the specified objects on this item. Only called if ValidateDrop() allows.
```

<a id="sym-1041177"></a>

## HLODOutliner::FLODActorItem::FLODActorItem

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 44 · prototype

```
HLODOutliner::FLODActorItem::FLODActorItem(ALODActor * InLODActor)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041159)

<a id="sym-1041178"></a>

## HLODOutliner::FLODActorItem::CanInteract

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 47 · prototype

```
bool HLODOutliner::FLODActorItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041160)

Комментарий исходника

```
~ Begin ITreeItem Interface.
```

<a id="sym-1041179"></a>

## HLODOutliner::FLODActorItem::GenerateContextMenu

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 48 · prototype

```
void HLODOutliner::FLODActorItem::GenerateContextMenu(UToolMenu * Menu,SHLODOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041161)

<a id="sym-1041180"></a>

## HLODOutliner::FLODActorItem::GetDisplayString

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 49 · prototype

```
FString HLODOutliner::FLODActorItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041162)

<a id="sym-1041181"></a>

## HLODOutliner::FLODActorItem::GetTint

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 50 · prototype

```
FSlateColor HLODOutliner::FLODActorItem::GetTint() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041164)

<a id="sym-1041182"></a>

## HLODOutliner::FLODActorItem::GetID

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 51 · prototype

```
FTreeItemID HLODOutliner::FLODActorItem::GetID()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041163)

<a id="sym-1041183"></a>

## HLODOutliner::FLODActorItem::GetRawNumTrianglesAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 55 · prototype

```
FText HLODOutliner::FLODActorItem::GetRawNumTrianglesAsText() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041165)

Комментарий исходника

```
Returns the number of triangles for the represented LODActor in FText form
```

<a id="sym-1041184"></a>

## HLODOutliner::FLODActorItem::GetReducedNumTrianglesAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 58 · prototype

```
FText HLODOutliner::FLODActorItem::GetReducedNumTrianglesAsText() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041166)

Комментарий исходника

```
Returns the reduced number of triangles for the represented LODActor in FText form
```

<a id="sym-1041185"></a>

## HLODOutliner::FLODActorItem::GetReductionPercentageAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 61 · prototype

```
FText HLODOutliner::FLODActorItem::GetReductionPercentageAsText() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041167)

Комментарий исходника

```
Returns the reduction percentage for the represented LODActor in FText form
```

<a id="sym-1041186"></a>

## HLODOutliner::FLODActorItem::GetLevelAsText

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 64 · prototype

```
FText HLODOutliner::FLODActorItem::GetLevelAsText() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041168)

Комментарий исходника

```
Returns the level the meshes are in Ftext form
```

<a id="sym-1041187"></a>

## HLODOutliner::FLODActorItem::PopulateDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 69 · prototype

```
void HLODOutliner::FLODActorItem::PopulateDragDropPayload(FDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041169)

Комментарий исходника

```
Populate the specified drag/drop payload with any relevant information for this type
```

<a id="sym-1041188"></a>

## HLODOutliner::FLODActorItem::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 72 · prototype

```
FDragValidationInfo HLODOutliner::FLODActorItem::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041170)

Комментарий исходника

```
Called to test whether the specified payload can be dropped onto this tree item
```

<a id="sym-1041189"></a>

## HLODOutliner::FLODActorItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODActorItem.h, строка 75 · prototype

```
void HLODOutliner::FLODActorItem::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041171)

Комментарий исходника

```
Called to drop the specified objects on this item. Only called if ValidateDrop() allows.
```

<a id="sym-1041190"></a>

## HLODOutliner::FLODLevelItem::FLODLevelItem

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 35 · function

```
HLODOutliner::FLODLevelItem::FLODLevelItem(const uint32 InLODIndex)
```

Границы Ctags · строки 35–40

```
38 Записывает в Type значение ITreeItem::HierarchicalLODLevel
39 Вызывает ID.SetCachedHash(GetTypeHash(FString("LODLevel - ") + FString::FromInt(LODLevelIndex)))
```

<a id="sym-1041191"></a>

## HLODOutliner::FLODLevelItem::CanInteract

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 42 · function

```
bool HLODOutliner::FLODLevelItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 42–45

```
44 Возвращает true
```

<a id="sym-1041192"></a>

## HLODOutliner::FLODLevelItem::GenerateContextMenu

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 47 · function

```
void HLODOutliner::FLODLevelItem::GenerateContextMenu(UToolMenu * Menu,SHLODOutliner & Outliner)
```

Границы Ctags · строки 47–78

```
50 Объявляет — USelection* CurrentSelection = GEditor->GetSelectedActors();
51 Если (const int32 NumSelected = CurrentSelection->Num())
53   Объявляет — TArray<AActor*> ValidActorsToCluster;
54   Цикл — for (int32 SelectionIndex = 0; SelectionIndex < NumSelected; ++SelectionIndex)
56     Объявляет — AActor* Actor = Cast<AActor>(CurrentSelection->GetSelectedObject(SelectionIndex));
57     Если (Actor)
59       Если (Outliner.HierarchicalLODUtilities->ShouldGenerateCluster(Actor, LODLevelIndex) == EClusterGenerationError::ValidActor)
61         Вызывает ValidActorsToCluster.Add(Actor)
67   Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
68   Вызывает Section.AddMenuEntry("CreateClusterFromViewportSelection", LOCTEXT("CreateClusterFromViewportSelection", "Create Cluster from World Selection"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([&Outliner, ValidActorsToCluster, this]() { Outliner.CreateClusterFromActors(ValidActorsToCluster, LODLevelIndex); }), FCanExecuteAction::CreateLambda([ValidActorsToCluster]() -> bool { return (ValidActorsToCluster.Num() > 1); })))
```

<a id="sym-1041193"></a>

## HLODOutliner::FLODLevelItem::GenerateContextMenu::__anone70c701b0102

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 70 · function

```
HLODOutliner::FLODLevelItem::GenerateContextMenu::__anone70c701b0102()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [&Outliner, ValidActorsToCluster, this]
71 Вызывает Outliner.CreateClusterFromActors(ValidActorsToCluster, LODLevelIndex)
```

<a id="sym-1041194"></a>

## HLODOutliner::FLODLevelItem::GenerateContextMenu::__anone70c701b0202

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 74 · function

```
bool HLODOutliner::FLODLevelItem::GenerateContextMenu::__anone70c701b0202()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [ValidActorsToCluster]
75 Возвращает (ValidActorsToCluster.Num() > 1)
```

<a id="sym-1041195"></a>

## HLODOutliner::FLODLevelItem::GetDisplayString

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 80 · function

```
FString HLODOutliner::FLODLevelItem::GetDisplayString() const
```

Границы Ctags · строки 80–83

```
82 Возвращает FString("LODLevel - ") + FString::FromInt(LODLevelIndex)
```

<a id="sym-1041196"></a>

## HLODOutliner::FLODLevelItem::GetID

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 85 · function

```
HLODOutliner::FTreeItemID HLODOutliner::FLODLevelItem::GetID()
```

Границы Ctags · строки 85–88

```
87 Возвращает ID
```

<a id="sym-1041197"></a>

## HLODOutliner::FLODLevelItem::PopulateDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 90 · function

```
void HLODOutliner::FLODLevelItem::PopulateDragDropPayload(FDragDropPayload & Payload) const
```

Границы Ctags · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-1041198"></a>

## HLODOutliner::FLODLevelItem::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 95 · function

```
HLODOutliner::FDragValidationInfo HLODOutliner::FLODLevelItem::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

Границы Ctags · строки 95–99

```
97 Объявляет — FLODLevelDropTarget Target(LODLevelIndex);
98 Возвращает Target.ValidateDrop(DraggedObjects)
```

<a id="sym-1041199"></a>

## HLODOutliner::FLODLevelItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 101 · function

```
void HLODOutliner::FLODLevelItem::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

Границы Ctags · строки 101–108

```
103 Объявляет — FLODLevelDropTarget Target(LODLevelIndex);
104 Вызывает Target.OnDrop(DraggedObjects, ValidationInfo, DroppedOnWidget)
107 Записывает в bIsExpanded значение true
```

<a id="sym-1041200"></a>

## HLODOutliner::FLODLevelDropTarget::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 110 · function

```
HLODOutliner::FDragValidationInfo HLODOutliner::FLODLevelDropTarget::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

Границы Ctags · строки 110–182

```
112 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
113 Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
115 Если (DraggedObjects.StaticMeshActors.IsSet() && DraggedObjects.StaticMeshActors->Num() > 0)
117   Объявляет — const int32 NumStaticMeshActors = DraggedObjects.StaticMeshActors->Num();
119   Объявляет — ULevel* Level = nullptr;
121   Объявляет — TArray<AActor*> DraggedActors;
123   Перебор — for (auto Actor : DraggedObjects.StaticMeshActors.GetValue())
125     Вызывает DraggedActors.Add(Actor.Get())
128   Объявляет — bool bSameLevelInstance = Utilities->AreActorsInSamePersistingLevel(DraggedActors);
129   Объявляет — bool bAlreadyClustered = Utilities->AreActorsClustered(DraggedActors);
131   Если (!bSameLevelInstance)
133     Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("StaticMeshActorsNotInSameLevelAsset", "Static Mesh Actors not in the same level asset (streaming level)"))
136   Если (bAlreadyClustered && DraggedObjects.bSceneOutliner )
138     Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("AlreadyClusters", "One or more Static Mesh Actors is already in a cluster"))
141   Возвращает FDragValidationInfo(EHierarchicalLODActionType::CreateCluster, FHLODOutlinerDragDropOp::ToolTip_Compatible, LOCTEXT("CreateNewCluster", "Create new Cluster"))
143 Иначе
143   Если (DraggedObjects.LODActors.IsSet() && DraggedObjects.LODActors->Num() > 0)
145     Объявляет — const int32 NumLODActors = DraggedObjects.LODActors->Num();
147     Если (NumLODActors > 1)
150       Объявляет — auto LODActors = DraggedObjects.LODActors.GetValue();
151       Объявляет — TArray<ALODActor*> DraggedLODActors;
152       Объявляет — TArray<AActor*> DraggedActors;
153       Перебор — for (auto Actor : LODActors)
155         Вызывает DraggedLODActors.Add(Cast<ALODActor>(Actor.Get()))
156         Вызывает DraggedActors.Add(Actor.Get())
159       Объявляет — bool bSameLevelInstance = Utilities->AreActorsInSamePersistingLevel(DraggedActors);
160       Объявляет — bool bSameLODLevel = Utilities->AreClustersInSameHLODLevel(DraggedLODActors);
161       Объявляет — const uint32 LevelIndex = (DraggedLODActors.Num() > 0 ) ? DraggedLODActors[0]->LODLevel : 0;
162       Объявляет — bool bIsClustered = Utilities->AreActorsClustered(DraggedActors);
164       Если (!bSameLODLevel)
166         Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("NotInSameLODLevel", "LODActors are not all in the same HLOD level"))
169       Если (!bSameLevelInstance)
171         Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("LODActorsNotInSameLevelAsset", "LODActors not in the same level asset (streaming level)"))
174       Если (bSameLevelInstance && bSameLODLevel && LevelIndex < (int32)(LODLevelIndex + 1))
176         Возвращает FDragValidationInfo(EHierarchicalLODActionType::CreateCluster, FHLODOutlinerDragDropOp::ToolTip_MultipleSelection_Compatible, LOCTEXT("CreateNewCluster", "Create new Cluster"))
181 Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("NotImplemented", "Not implemented"))
```

<a id="sym-1041201"></a>

## HLODOutliner::FLODLevelDropTarget::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 184 · function

```
void HLODOutliner::FLODLevelDropTarget::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

Границы Ctags · строки 184–190

```
186 Если (ValidationInfo.ActionType == EHierarchicalLODActionType::CreateCluster)
188   Вызывает CreateNewCluster(DraggedObjects)
```

<a id="sym-1041202"></a>

## HLODOutliner::FLODLevelDropTarget::CreateNewCluster

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.cpp, строка 192 · function

```
void HLODOutliner::FLODLevelDropTarget::CreateNewCluster(FDragDropPayload & DraggedObjects)
```

Границы Ctags · строки 192–221

```
195 Объявляет — UWorld* OuterWorld = nullptr;
196 Если (DraggedObjects.StaticMeshActors.IsSet() && DraggedObjects.StaticMeshActors->Num() > 0)
198   Записывает в OuterWorld значение Cast<UWorld>(DraggedObjects.StaticMeshActors.GetValue()[0]->GetLevel()->GetOuter())
200 Иначе
200   Если (DraggedObjects.LODActors.IsSet() && DraggedObjects.LODActors->Num() > 0)
202     Записывает в OuterWorld значение Cast<UWorld>(DraggedObjects.LODActors.GetValue()[0]->GetLevel()->GetOuter())
206 Объявляет — TArray<AActor*> SubActors;
207 Перебор — for (TWeakObjectPtr<AActor> StaticMeshActor : DraggedObjects.StaticMeshActors.GetValue())
209   Вызывает SubActors.Add(StaticMeshActor.Get())
212 Перебор — for (TWeakObjectPtr<AActor> LODActor : DraggedObjects.LODActors.GetValue())
214   Вызывает SubActors.Add(LODActor.Get())
217 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
218 Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
220 Вызывает Utilities->CreateNewClusterFromActors(OuterWorld, DraggedObjects.OutlinerWorld->GetWorldSettings(), SubActors, LODLevelIndex)
```

<a id="sym-1041203"></a>

## HLODOutliner::FLODLevelDropTarget::FLODLevelDropTarget

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 25 · function

```
HLODOutliner::FLODLevelDropTarget::FLODLevelDropTarget(uint32 InLODIndex)
```

AST · строки 25–25

```
25 Инициализирует — : LODLevelIndex(InLODIndex)
25 Пустое тело функции.
```

<a id="sym-1041204"></a>

## HLODOutliner::FLODLevelDropTarget::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 30 · prototype

```
FDragValidationInfo HLODOutliner::FLODLevelDropTarget::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041200)

Комментарий исходника

```
Called to test whether the specified payload can be dropped onto this tree item
```

<a id="sym-1041205"></a>

## HLODOutliner::FLODLevelDropTarget::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 33 · prototype

```
void HLODOutliner::FLODLevelDropTarget::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041201)

Комментарий исходника

```
Called to drop the specified objects on this item. Only called if ValidateDrop() allows.
```

<a id="sym-1041206"></a>

## HLODOutliner::FLODLevelDropTarget::CreateNewCluster

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 36 · prototype

```
void HLODOutliner::FLODLevelDropTarget::CreateNewCluster(FDragDropPayload & DraggedObjects)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041202)

Комментарий исходника

```
Creating a new cluster (LODActor) with given objects/actors
```

<a id="sym-1041207"></a>

## HLODOutliner::FLODLevelItem::FLODLevelItem

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 41 · prototype

```
HLODOutliner::FLODLevelItem::FLODLevelItem(const uint32 InLODIndex)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041190)

<a id="sym-1041208"></a>

## HLODOutliner::FLODLevelItem::CanInteract

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 44 · prototype

```
bool HLODOutliner::FLODLevelItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041191)

Комментарий исходника

```
~ Begin ITreeItem Interface.
```

<a id="sym-1041209"></a>

## HLODOutliner::FLODLevelItem::GenerateContextMenu

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 45 · prototype

```
void HLODOutliner::FLODLevelItem::GenerateContextMenu(UToolMenu * Menu,SHLODOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041192)

<a id="sym-1041210"></a>

## HLODOutliner::FLODLevelItem::GetDisplayString

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 46 · prototype

```
FString HLODOutliner::FLODLevelItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041195)

<a id="sym-1041211"></a>

## HLODOutliner::FLODLevelItem::GetID

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 47 · prototype

```
FTreeItemID HLODOutliner::FLODLevelItem::GetID()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041196)

<a id="sym-1041212"></a>

## HLODOutliner::FLODLevelItem::PopulateDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 51 · prototype

```
void HLODOutliner::FLODLevelItem::PopulateDragDropPayload(FDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041197)

Комментарий исходника

```
Populate the specified drag/drop payload with any relevant information for this type
```

<a id="sym-1041213"></a>

## HLODOutliner::FLODLevelItem::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 54 · prototype

```
FDragValidationInfo HLODOutliner::FLODLevelItem::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041198)

Комментарий исходника

```
Called to test whether the specified payload can be dropped onto this tree item
```

<a id="sym-1041214"></a>

## HLODOutliner::FLODLevelItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/LODLevelItem.h, строка 57 · prototype

```
void HLODOutliner::FLODLevelItem::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041199)

Комментарий исходника

```
Called to drop the specified objects on this item. Only called if ValidateDrop() allows.
```

<a id="sym-1041215"></a>

## HLODOutliner::FStaticMeshActorItem::FStaticMeshActorItem

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 23 · function

```
HLODOutliner::FStaticMeshActorItem::FStaticMeshActorItem(AActor * InStaticMeshActor)
```

Выполняет присваивание Type из ITreeItem::StaticMeshActor. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 23–27

```
26 Записывает в Type значение ITreeItem::StaticMeshActor
```

<a id="sym-1041216"></a>

## HLODOutliner::FStaticMeshActorItem::CanInteract

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 29 · function

```
bool HLODOutliner::FStaticMeshActorItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 29–32

```
31 Возвращает true
```

<a id="sym-1041217"></a>

## HLODOutliner::FStaticMeshActorItem::GenerateContextMenu

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 34 · function

```
void HLODOutliner::FStaticMeshActorItem::GenerateContextMenu(UToolMenu * Menu,SHLODOutliner & Outliner)
```

Границы Ctags · строки 34–40

```
36 Объявляет — auto SharedOutliner = StaticCastSharedRef<SHLODOutliner>(Outliner.AsShared());
37 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
38 Вызывает Section.AddMenuEntry("RemoveSMActorFromCluster", LOCTEXT("RemoveSMActorFromCluster", "Remove From Cluster"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::RemoveStaticMeshActorFromCluster)))
39 Вызывает Section.AddMenuEntry("ExcludeSMActorFromGeneration", LOCTEXT("ExcludeSMActorFromGeneration", "Exclude From Cluster Generation"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(&Outliner, &SHLODOutliner::ExcludeFromClusterGeneration)))
```

<a id="sym-1041218"></a>

## HLODOutliner::FStaticMeshActorItem::GetDisplayString

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 42 · function

```
FString HLODOutliner::FStaticMeshActorItem::GetDisplayString() const
```

Границы Ctags · строки 42–52

```
44 Если (StaticMeshActor.IsValid())
46   Возвращает StaticMeshActor->GetActorNameOrLabel()
48 Иначе
50   Возвращает FString("")
```

<a id="sym-1041219"></a>

## HLODOutliner::FStaticMeshActorItem::GetID

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 54 · function

```
HLODOutliner::FTreeItemID HLODOutliner::FStaticMeshActorItem::GetID()
```

Границы Ctags · строки 54–57

```
56 Возвращает ID
```

<a id="sym-1041220"></a>

## HLODOutliner::FStaticMeshActorItem::PopulateDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 59 · function

```
void HLODOutliner::FStaticMeshActorItem::PopulateDragDropPayload(FDragDropPayload & Payload) const
```

Границы Ctags · строки 59–70

```
61 Объявляет — AActor* ActorPtr = StaticMeshActor.Get();
62 Если (ActorPtr)
64   Если (!Payload.StaticMeshActors)
66     Записывает в Payload.StaticMeshActors значение TArray<TWeakObjectPtr<AActor>>()
68   Вызывает Payload.StaticMeshActors->Add(StaticMeshActor)
```

<a id="sym-1041221"></a>

## HLODOutliner::FStaticMeshActorItem::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 72 · function

```
HLODOutliner::FDragValidationInfo HLODOutliner::FStaticMeshActorItem::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

Границы Ctags · строки 72–76

```
74 Объявляет — FStaticMeshActorDropTarget Target(StaticMeshActor.Get());
75 Возвращает Target.ValidateDrop(DraggedObjects)
```

<a id="sym-1041222"></a>

## HLODOutliner::FStaticMeshActorItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 78 · function

```
void HLODOutliner::FStaticMeshActorItem::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

Границы Ctags · строки 78–82

```
80 Объявляет — FStaticMeshActorDropTarget Target(StaticMeshActor.Get());
81 Вызывает Target.OnDrop(DraggedObjects, ValidationInfo, DroppedOnWidget)
```

<a id="sym-1041223"></a>

## HLODOutliner::FStaticMeshActorDropTarget::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 85 · function

```
HLODOutliner::FDragValidationInfo HLODOutliner::FStaticMeshActorDropTarget::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

Границы Ctags · строки 85–88

```
87 Возвращает FDragValidationInfo(EHierarchicalLODActionType::InvalidAction, FHLODOutlinerDragDropOp::ToolTip_Incompatible, LOCTEXT("NotImplemented", "Not implemented"))
```

<a id="sym-1041224"></a>

## HLODOutliner::FStaticMeshActorDropTarget::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.cpp, строка 90 · function

```
void HLODOutliner::FStaticMeshActorDropTarget::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

Границы Ctags · строки 90–93

```
91 Пустое тело функции.
```

<a id="sym-1041225"></a>

## HLODOutliner::FStaticMeshActorDropTarget::FStaticMeshActorDropTarget

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 27 · function

```
HLODOutliner::FStaticMeshActorDropTarget::FStaticMeshActorDropTarget(AActor * InActor)
```

AST · строки 27–27

```
27 Инициализирует — : Actor(InActor)
27 Пустое тело функции.
```

<a id="sym-1041226"></a>

## HLODOutliner::FStaticMeshActorDropTarget::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 30 · prototype

```
FDragValidationInfo HLODOutliner::FStaticMeshActorDropTarget::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041223)

Комментарий исходника

```
Called to test whether the specified payload can be dropped onto this tree item
```

<a id="sym-1041227"></a>

## HLODOutliner::FStaticMeshActorDropTarget::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 33 · prototype

```
void HLODOutliner::FStaticMeshActorDropTarget::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041224)

Комментарий исходника

```
Called to drop the specified objects on this item. Only called if ValidateDrop() allows.
```

<a id="sym-1041228"></a>

## HLODOutliner::FStaticMeshActorItem::FStaticMeshActorItem

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 43 · prototype

```
HLODOutliner::FStaticMeshActorItem::FStaticMeshActorItem(AActor * InStaticMeshActor)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041215)

<a id="sym-1041229"></a>

## HLODOutliner::FStaticMeshActorItem::CanInteract

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 46 · prototype

```
bool HLODOutliner::FStaticMeshActorItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041216)

Комментарий исходника

```
~ Begin ITreeItem Interface.
```

<a id="sym-1041230"></a>

## HLODOutliner::FStaticMeshActorItem::GenerateContextMenu

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 47 · prototype

```
void HLODOutliner::FStaticMeshActorItem::GenerateContextMenu(UToolMenu * Menu,SHLODOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041217)

<a id="sym-1041231"></a>

## HLODOutliner::FStaticMeshActorItem::GetDisplayString

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 48 · prototype

```
FString HLODOutliner::FStaticMeshActorItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041218)

<a id="sym-1041232"></a>

## HLODOutliner::FStaticMeshActorItem::GetID

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 49 · prototype

```
FTreeItemID HLODOutliner::FStaticMeshActorItem::GetID()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041219)

<a id="sym-1041233"></a>

## HLODOutliner::FStaticMeshActorItem::PopulateDragDropPayload

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 53 · prototype

```
void HLODOutliner::FStaticMeshActorItem::PopulateDragDropPayload(FDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041220)

Комментарий исходника

```
Populate the specified drag/drop payload with any relevant information for this type
```

<a id="sym-1041234"></a>

## HLODOutliner::FStaticMeshActorItem::ValidateDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 56 · prototype

```
FDragValidationInfo HLODOutliner::FStaticMeshActorItem::ValidateDrop(FDragDropPayload & DraggedObjects) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041221)

Комментарий исходника

```
Called to test whether the specified payload can be dropped onto this tree item
```

<a id="sym-1041235"></a>

## HLODOutliner::FStaticMeshActorItem::OnDrop

Source/Editor/HierarchicalLODOutliner/Private/StaticMeshActorItem.h, строка 59 · prototype

```
void HLODOutliner::FStaticMeshActorItem::OnDrop(FDragDropPayload & DraggedObjects,const FDragValidationInfo & ValidationInfo,TSharedRef<SWidget> DroppedOnWidget)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041222)

Комментарий исходника

```
Called to drop the specified objects on this item. Only called if ValidateDrop() allows.
```

<a id="sym-1041236"></a>

## HLODOutliner::FTreeItemID::FTreeItemID

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 12 · function

```
HLODOutliner::FTreeItemID::FTreeItemID()
```

AST · строки 12–12

```
12 Инициализирует — : CachedHash(0)
12 Пустое тело функции.
```

<a id="sym-1041237"></a>

## HLODOutliner::FTreeItemID::FTreeItemID

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 14 · function

```
HLODOutliner::FTreeItemID::FTreeItemID(const UObject * InObject)
```

AST · строки 14–18

```
16 Записывает в ObjectKey значение FObjectKey(InObject)
17 Записывает в CachedHash значение GetTypeHash(ObjectKey)
```

<a id="sym-1041238"></a>

## HLODOutliner::FTreeItemID::FTreeItemID

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 21 · function

```
HLODOutliner::FTreeItemID::FTreeItemID(const FTreeItemID & Other)
```

AST · строки 21–24

```
23 Записывает в *this значение Other
```

<a id="sym-1041239"></a>

## HLODOutliner::FTreeItemID::operator =

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 26 · function

```
FTreeItemID & HLODOutliner::FTreeItemID::operator =(const FTreeItemID & Other)
```

Границы Ctags · строки 26–31

```
28 Записывает в ObjectKey значение Other.ObjectKey
29 Записывает в CachedHash значение Other.CachedHash
30 Возвращает *this
```

<a id="sym-1041240"></a>

## HLODOutliner::FTreeItemID::FTreeItemID

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 34 · function

```
HLODOutliner::FTreeItemID::FTreeItemID(FTreeItemID && Other)
```

AST · строки 34–37

```
36 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1041241"></a>

## HLODOutliner::FTreeItemID::operator =

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 39 · function

```
FTreeItemID & HLODOutliner::FTreeItemID::operator =(FTreeItemID && Other)
```

Границы Ctags · строки 39–43

```
41 Вызывает Swap(*this, Other)
42 Возвращает *this
```

<a id="sym-1041242"></a>

## HLODOutliner::FTreeItemID::~FTreeItemID

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 45 · function

```
HLODOutliner::FTreeItemID::~FTreeItemID()
```

Выполняет присваивание CachedHash из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в CachedHash значение 0
```

<a id="sym-1041243"></a>

## HLODOutliner::operator ==

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 50 · function

```
bool HLODOutliner::operator ==(const FTreeItemID & One,const FTreeItemID & Other)
```

Результат определяет оператор == для левого операнда One.CachedHash и правого операнда Other.CachedHash.

AST · строки 50–53

```
52 Возвращает One.CachedHash == Other.CachedHash
```

<a id="sym-1041244"></a>

## HLODOutliner::operator !=

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 54 · function

```
bool HLODOutliner::operator !=(const FTreeItemID & One,const FTreeItemID & Other)
```

Результат определяет оператор != для левого операнда One.CachedHash и правого операнда Other.CachedHash.

AST · строки 54–57

```
56 Возвращает One.CachedHash != Other.CachedHash
```

<a id="sym-1041245"></a>

## HLODOutliner::GetTypeHash

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 59 · function

```
uint32 HLODOutliner::GetTypeHash(const FTreeItemID & ItemID)
```

AST · строки 59–62

```
61 Возвращает ItemID.CachedHash
```

<a id="sym-1041246"></a>

## HLODOutliner::FTreeItemID::SetCachedHash

Source/Editor/HierarchicalLODOutliner/Private/TreeItemID.h, строка 64 · function

```
void HLODOutliner::FTreeItemID::SetCachedHash(const uint32 InHash)
```

Выполняет присваивание CachedHash из InHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в CachedHash значение InHash
```

<a id="sym-1041247"></a>

## FHierarchicalLODOutlinerModule::StartupModule

Source/Editor/HierarchicalLODOutliner/Public/HierarchicalLODOutlinerModule.h, строка 22 · prototype

```
void FHierarchicalLODOutlinerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041138)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1041248"></a>

## FHierarchicalLODOutlinerModule::ShutdownModule

Source/Editor/HierarchicalLODOutliner/Public/HierarchicalLODOutlinerModule.h, строка 27 · prototype

```
void FHierarchicalLODOutlinerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041139)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1041249"></a>

## FHierarchicalLODOutlinerModule::OnHLODLevelsArrayChangedEvent

Source/Editor/HierarchicalLODOutliner/Public/HierarchicalLODOutlinerModule.h, строка 29 · prototype

```
void FHierarchicalLODOutlinerModule::OnHLODLevelsArrayChangedEvent()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041140)

<a id="sym-1041250"></a>

## FHierarchicalLODOutlinerModule::CreateHLODOutlinerWidget

Source/Editor/HierarchicalLODOutliner/Public/HierarchicalLODOutlinerModule.h, строка 32 · prototype

```
TSharedRef<SWidget> FHierarchicalLODOutlinerModule::CreateHLODOutlinerWidget()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041141)

Комментарий исходника

```
Creates the HLOD Outliner widget
```

<a id="sym-1041251"></a>

## UEditorKeyboardShortcutSettings::SupportsAutoRegistration

Source/Editor/InputBindingEditor/Private/EditorKeyboardShortcutSettings.h, строка 16 · function

```
bool UEditorKeyboardShortcutSettings::SupportsAutoRegistration() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-1041252"></a>

## FChordSort::FChordSort

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 79 · function

```
FChordSort::FChordSort(bool bInSortName,bool bInSortUp)
```

AST · строки 79–82

```
80 Инициализирует — : bSortName( bInSortName ) , bSortUp( bInSortUp )
82 Пустое тело функции.
```

<a id="sym-1041253"></a>

## FChordSort::operator ()

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 84 · function

```
bool FChordSort::operator ()(const TSharedPtr<FUICommandInfo> & A,const TSharedPtr<FUICommandInfo> & B) const
```

AST · строки 84–104

```
86 Если ( bSortName )
90   Объявляет — const int32 CompareResult = GetPrimaryTextForCommand(A).CompareTo(GetPrimaryTextForCommand(B));
91   Объявляет — bool bFinalResult = CompareResult < 0;
92   Если (CompareResult == 0)
94     Записывает в bFinalResult значение A->GetLabel().CompareTo(B->GetLabel()) < 0
96   Возвращает bSortUp ? !bFinalResult : bFinalResult
98 Иначе
101   Объявляет — bool bResult = A->GetInputText().CompareTo( B->GetInputText() ) < 0;
102   Возвращает bSortUp ? !bResult : bResult
```

<a id="sym-1041254"></a>

## FChordSort::GetPrimaryTextForCommand

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 108 · function

```
const FText & FChordSort::GetPrimaryTextForCommand(const TSharedPtr<FUICommandInfo> & Command) const
```

Границы Ctags · строки 108–119

```
110 Если (Command->GetBundle() != NAME_None)
112   Объявляет — TSharedPtr<FBindingContext> Context = FInputBindingManager::Get().GetContextByName(Command->GetBindingContext());
113   Возвращает Context->GetBundleLabel(Command->GetBundle())
115 Иначе
117   Возвращает Command->GetLabel()
```

<a id="sym-1041255"></a>

## FChordTreeItem::GetBindingContext

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 137 · function

```
TSharedPtr<FBindingContext> FChordTreeItem::GetBindingContext()
```

Возвращает результат BindingContext.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает BindingContext.Pin()
```

<a id="sym-1041256"></a>

## FChordTreeItem::IsContext

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 139 · function

```
bool FChordTreeItem::IsContext() const
```

Возвращает результат BindingContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает BindingContext.IsValid()
```

<a id="sym-1041257"></a>

## FChordTreeItem::IsCommand

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 140 · function

```
bool FChordTreeItem::IsCommand() const
```

Возвращает результат CommandInfo.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает CommandInfo.IsValid()
```

<a id="sym-1041258"></a>

## FEditorKeyboardShortcutSettings::FEditorKeyboardShortcutSettings

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 147 · function

```
FEditorKeyboardShortcutSettings::FEditorKeyboardShortcutSettings()
```

AST · строки 147–151

```
147 Инициализирует — : bUpdateRequested(false), DetailBuilder(nullptr)
150 Пустое тело функции.
```

<a id="sym-1041259"></a>

## FEditorKeyboardShortcutSettings::~FEditorKeyboardShortcutSettings

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 153 · function

```
FEditorKeyboardShortcutSettings::~FEditorKeyboardShortcutSettings()
```

AST · строки 153–157

```
155 Вызывает FBindingContext::CommandsChanged.RemoveAll(this)
156 Вызывает FInputBindingManager::Get().SaveInputBindings()
```

<a id="sym-1041260"></a>

## FEditorKeyboardShortcutSettings::MakeInstance

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 159 · function

```
TSharedRef<IDetailCustomization> FEditorKeyboardShortcutSettings::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FEditorKeyboardShortcutSettings . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает MakeShareable( new FEditorKeyboardShortcutSettings )
```

<a id="sym-1041261"></a>

## FEditorKeyboardShortcutSettings::CustomizeDetails

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 164 · function

```
void FEditorKeyboardShortcutSettings::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 164–172

```
166 Записывает в DetailBuilder значение &InDetailBuilder
168 Вызывает UpdateContextList()
169 Вызывает UpdateUI()
171 Вызывает FBindingContext::CommandsChanged.AddSP( SharedThis( this ), &FEditorKeyboardShortcutSettings::OnCommandsChanged )
```

<a id="sym-1041262"></a>

## FEditorKeyboardShortcutSettings::UpdateContextList

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 175 · function

```
void FEditorKeyboardShortcutSettings::UpdateContextList()
```

AST · строки 175–202

```
177 Объявляет — FInputBindingManager& InputBindingManager = FInputBindingManager::Get();
179 Объявляет — TArray< TSharedPtr<FBindingContext> > Contexts;
180 Вызывает InputBindingManager.GetKnownInputContexts( Contexts )
183 Вызывает Contexts.RemoveAll([&InputBindingManager](const TSharedPtr<FBindingContext>& Context) { return !InputBindingManager.CommandPassesFilter(FName(), Context->GetContextName()); })
188 Вызывает Contexts.Sort([](const TSharedPtr<FBindingContext>& A, const TSharedPtr<FBindingContext>& B) { return A->GetContextDesc().CompareTo(B->GetContextDesc()) < 0; })
194 Вызывает ContextList.Reset(Contexts.Num())
196 Перебор — for (const TSharedPtr<FBindingContext>& Context : Contexts)
198   Объявляет — TSharedRef<FChordTreeItem> TreeItem( new FChordTreeItem );
199   Записывает в TreeItem->BindingContext значение Context
200   Вызывает ContextList.Add( TreeItem )
```

<a id="sym-1041263"></a>

## FEditorKeyboardShortcutSettings::UpdateContextList::__anone196950f0102

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 184 · function

```
FEditorKeyboardShortcutSettings::UpdateContextList::__anone196950f0102(const TSharedPtr<FBindingContext>& Context)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [&InputBindingManager]
185 Возвращает !InputBindingManager.CommandPassesFilter(FName(), Context->GetContextName())
```

<a id="sym-1041264"></a>

## FEditorKeyboardShortcutSettings::UpdateContextList::__anone196950f0202

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 189 · function

```
FEditorKeyboardShortcutSettings::UpdateContextList::__anone196950f0202(const TSharedPtr<FBindingContext>& A, const TSharedPtr<FBindingContext>& B)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — []
190 Возвращает A->GetContextDesc().CompareTo(B->GetContextDesc()) < 0
```

<a id="sym-1041265"></a>

## FEditorKeyboardShortcutSettings::ForceRefreshDetails

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 204 · function

```
void FEditorKeyboardShortcutSettings::ForceRefreshDetails()
```

AST · строки 204–217

```
206 Записывает в bUpdateRequested значение false
207 Вызывает UpdateContextList()
209 Если (DetailBuilder)
211   Вызывает FBindingContext::CommandsChanged.RemoveAll(this)
213   Объявляет — IDetailLayoutBuilder* DetailBuilderPtr = DetailBuilder;
214   Записывает в DetailBuilder значение nullptr
215   Вызывает DetailBuilderPtr->ForceRefreshDetails()
```

<a id="sym-1041266"></a>

## FEditorKeyboardShortcutSettings::OnCommandsChanged

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 219 · function

```
void FEditorKeyboardShortcutSettings::OnCommandsChanged(const FBindingContext & ContextThatChanged)
```

AST · строки 219–226

```
221 Если (!bUpdateRequested)
223   Записывает в bUpdateRequested значение true
224   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &FEditorKeyboardShortcutSettings::ForceRefreshDetails))
```

<a id="sym-1041267"></a>

## FEditorKeyboardShortcutSettings::UpdateUI

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 228 · function

```
void FEditorKeyboardShortcutSettings::UpdateUI()
```

AST · строки 228–459

```
230 Объявляет — FInputBindingManager& InputBindingManager = FInputBindingManager::Get();
232 Объявляет — static const FText SearchKeyKeybindUnbound = LOCTEXT("SearchKeyKeybindUnbound", "Unbound");
233 Объявляет — static const FText SearchKeyKeybind = LOCTEXT("SearchKeyKeybind", "KeyBind:");
234 Объявляет — static const FText SearchKeyContext = LOCTEXT("SearchKeyContext", "Context:");
235 Объявляет — static const FTextFormat TokenCombineFormat = INVTEXT("{0} {1}");
236 Объявляет — static const FTextFormat TokenDelimiter = INVTEXT("\"{0}\"");
238 Объявляет — ISettingsEditorModule::FSearchTerm* KeybindSearchTerm = nullptr;
239 Объявляет — ISettingsEditorModule::FSearchTerm* ContextSearchTerm = nullptr;
240 Если (ISettingsEditorModule* SettingsEditorModule = FModuleManager::GetModulePtr<ISettingsEditorModule>(TEXT("SettingsEditor")))
242   Если (const TSharedPtr<IDetailsView> DetailsView = DetailBuilder->GetDetailsViewSharedPtr())
244     Объявляет — const FName SearchContext = DetailsView->GetIdentifier();
247     Объявляет — const bool bKeybindRegistered = SettingsEditorModule->RegisterSearchTerm(SearchContext, SearchKeyKeybind.ToString());
248     Объявляет — const bool bContextRegistered = SettingsEditorModule->RegisterSearchTerm(SearchContext, SearchKeyContext.ToString());
250     Если (bKeybindRegistered)
252       Записывает в KeybindSearchTerm значение SettingsEditorModule->FindSearchTerm(SearchContext, SearchKeyKeybind.ToString())
253       Записывает в KeybindSearchTerm->Label значение LOCTEXT("SearchKeyKeybindLabel", "Keybind")
254       Записывает в KeybindSearchTerm->Tooltip значение LOCTEXT("SearchKeyKeybindTooltip", "Filters by the pressed key combination")
255       Записывает в KeybindSearchTerm->IconStyleSetName значение FAppStyle::GetAppStyleSetName()
256       Записывает в KeybindSearchTerm->IconStyleName значение TEXT("GraphEditor.KeyEvent_16x")
259     Если (bContextRegistered)
261       Записывает в ContextSearchTerm значение SettingsEditorModule->FindSearchTerm(SearchContext, SearchKeyContext.ToString())
262       Записывает в ContextSearchTerm->Label значение LOCTEXT("SearchKeyContextLabel", "Context")
263       Записывает в ContextSearchTerm->Tooltip значение LOCTEXT("SearchKeyContextTooltip", "Filters by the command context")
265       Записывает в ContextSearchTerm->bShowFilter значение false
270 Перебор — for (TSharedPtr<FChordTreeItem>& TreeItem : ContextList)
272   Вызывает check(TreeItem->IsContext())
274   Объявляет — FName BindingContextName = TreeItem->GetBindingContext()->GetContextName();
275   Объявляет — const FText& BindingContextLabel = TreeItem->GetBindingContext()->GetContextDesc();
277   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder->EditCategory(BindingContextName, BindingContextLabel);
279   Объявляет — TArray<TSharedPtr<FUICommandInfo>> Commands;
280   Вызывает InputBindingManager.GetCommandInfosFromContext(BindingContextName, Commands)
283   Вызывает Commands.RemoveAll([&InputBindingManager](const TSharedPtr<FUICommandInfo>& CommandInfo) { return !InputBindingManager.CommandPassesFilter(CommandInfo->GetBindingContext(), CommandInfo->GetCommandName()); })
288   Вызывает Commands.Sort(FChordSort(true, false))
290   Если (KeybindSearchTerm)
293     Вызывает KeybindSearchTerm->Values.Reserve(KeybindSearchTerm->Values.Num() + (Commands.Num() * 2))
296   Объявляет — TMap<FName, IDetailGroup*> BundleMap;
297   Перебор — for(TSharedPtr<FUICommandInfo>& CommandInfo : Commands)
299     Объявляет — FDetailWidgetRow* Row = nullptr;
300     Объявляет — const FName BundleName = CommandInfo->GetBundle();
301     Если (!BundleName.IsNone())
303       Если (!BundleMap.Contains(BundleName))
306         Объявляет — const FText& BundleLabel = TreeItem->GetBindingContext()->GetBundleLabel(BundleName);
307         Объявляет — IDetailGroup* Group = BundleMap.Add(BundleName, &CategoryBuilder.AddGroup(BundleName, BundleLabel));
309         Операция — Group->HeaderRow().NameContent() .MaxDesiredWidth(0) .MinDesiredWidth(500) [ SNew(SBox) .Padding(FMargin(0.0f, 3.0f, 0.0f, 3.0f)) [ SNew(STextBlock) .Text(BundleLabel) ] ]
321       Записывает в Row значение &BundleMap[BundleName]->AddWidgetRow()
322       Вызывает Row->FilterString(CommandInfo->GetLabel())
324     Иначе
326       Записывает в Row значение &CategoryBuilder.AddCustomRow(CommandInfo->GetLabel())
331     Объявляет — const TSharedRef<const FInputChord> FirstInputChord = CommandInfo->GetActiveChord(EMultipleKeyBindingIndex::Primary);
332     Объявляет — const TSharedRef<const FInputChord> SecondInputChord = CommandInfo->GetActiveChord(EMultipleKeyBindingIndex::Secondary);
334     Объявляет — const bool bFirstChordValid = FirstInputChord->IsValidChord();
335     Объявляет — const bool bSecondChordValid = SecondInputChord->IsValidChord();
337     Объявляет — FText FirstKeyFilter, SecondKeyFilter;
338     Если (bFirstChordValid)
340       Записывает в FirstKeyFilter значение FText::FormatOrdered(TokenDelimiter, FirstInputChord->GetInputText())
343       Если (KeybindSearchTerm)
345         Вызывает KeybindSearchTerm->Values.Add(FirstInputChord->GetInputText().ToString())
349     Если (bSecondChordValid)
351       Записывает в SecondKeyFilter значение FText::FormatOrdered(TokenDelimiter, SecondInputChord->GetInputText())
354       Если (KeybindSearchTerm)
356         Вызывает KeybindSearchTerm->Values.Add(SecondInputChord->GetInputText().ToString())
360     Объявляет — FText FilterText = bFirstChordValid && bSecondChordValid ? FText::FormatOrdered(TokenCombineFormat, FirstKeyFilter, SecondKeyFilter) : (bFirstChordValid ? FirstKeyFilter : SecondKeyFilter);
365     Если (FilterText.IsEmpty())
367       Записывает в FilterText значение FText::FormatOrdered(TokenDelimiter, SearchKeyKeybindUnbound.ToLower())
370       Если (KeybindSearchTerm)
372         Вызывает KeybindSearchTerm->Values.Add(SearchKeyKeybindUnbound.ToString())
377     Если (!Row->FilterTextString.IsEmpty())
379       Записывает в FilterText значение FText::FormatOrdered(TokenCombineFormat, Row->FilterTextString, FilterText)
384     Объявляет — FText BindingContext = FText::FormatOrdered(TokenDelimiter, FText::FromName(BindingContextName));
387     Если (ContextSearchTerm)
389       Вызывает ContextSearchTerm->Values.Add(BindingContextName.ToString())
392     Записывает в FilterText значение FText::FormatOrdered(TokenCombineFormat, FilterText, BindingContext)
396     Записывает в FilterText значение FText::FormatOrdered(TokenCombineFormat, FilterText, SearchKeyKeybind.ToLower())
397     Записывает в FilterText значение FText::FormatOrdered(TokenCombineFormat, FilterText, SearchKeyContext.ToLower())
399     Вызывает Row->FilterString(FilterText)
402     Операция — Row->NameContent() .MaxDesiredWidth(0) .MinDesiredWidth(500) [ SNew(STextBlock) .Text(CommandInfo->GetLabel()) .ToolTipText_Lambda([CommandInfo]() -> FText { FText CommandInfoTooltip = CommandInfo->GetDescription(); if (InputBindingEditorModule::bShowBindingNames) { CommandInfoTooltip = FText::Format(LOCTEXT("CommandInfoDebugToolTip", "{0}\n\nBinding Context: {1}\nCommand Name: {2}"), CommandInfoTooltip, FText::FromName(CommandInfo->GetBindingContext()), FText::FromName(CommandInfo->GetCommandName())); } // Show default chords const FInputChord& DefaultChord1 = CommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Primary); const FInputChord& DefaultChord2 = CommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Secondary); CommandInfoTooltip = FText::Format( INVTEXT("{0}\n\nDefault Primary: \"{1}\"\nDefault Secondary: \"{2}\""), CommandInfoTooltip, DefaultChord1.GetInputText(), DefaultChord2.GetInputText() ); return CommandInfoTooltip; }) ]
431     Операция — Row->ValueContent() .MaxDesiredWidth(200) .MinDesiredWidth(200) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f, 9.0f, 0.0f) [ SNew(SChordEditBox, CommandInfo, EMultipleKeyBindingIndex::Primary) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SChordEditBox, CommandInfo, EMultipleKeyBindingIndex::Secondary) ] ]
451     Вызывает Row->OverrideResetToDefault( FResetToDefaultOverride::Create( TAttribute<bool>::CreateSP(this, &FEditorKeyboardShortcutSettings::IsCommandResetToDefaultVisible, CommandInfo), FSimpleDelegate::CreateSP(this, &FEditorKeyboardShortcutSettings::ResetToDefaultCommand, CommandInfo) ) )
```

<a id="sym-1041268"></a>

## FEditorKeyboardShortcutSettings::UpdateUI::__anone196950f0302

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 284 · function

```
FEditorKeyboardShortcutSettings::UpdateUI::__anone196950f0302(const TSharedPtr<FUICommandInfo>& CommandInfo)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&InputBindingManager]
285 Возвращает !InputBindingManager.CommandPassesFilter(CommandInfo->GetBindingContext(), CommandInfo->GetCommandName())
```

<a id="sym-1041269"></a>

## FEditorKeyboardShortcutSettings::UpdateUI::__anone196950f0402

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 409 · function

```
FText FEditorKeyboardShortcutSettings::UpdateUI::__anone196950f0402()
```

Лямбда AST · строки 409–428

```
408 Захват лямбды — [CommandInfo]
410 Объявляет — FText CommandInfoTooltip = CommandInfo->GetDescription();
412 Если (InputBindingEditorModule::bShowBindingNames)
414   Записывает в CommandInfoTooltip значение FText::Format(LOCTEXT("CommandInfoDebugToolTip", "{0}\n\nBinding Context: {1}\nCommand Name: {2}"), CommandInfoTooltip, FText::FromName(CommandInfo->GetBindingContext()), FText::FromName(CommandInfo->GetCommandName()))
418 Объявляет — const FInputChord& DefaultChord1 = CommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Primary);
419 Объявляет — const FInputChord& DefaultChord2 = CommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Secondary);
420 Записывает в CommandInfoTooltip значение FText::Format( INVTEXT("{0}\n\nDefault Primary: \"{1}\"\nDefault Secondary: \"{2}\""), CommandInfoTooltip, DefaultChord1.GetInputText(), DefaultChord2.GetInputText() )
427 Возвращает CommandInfoTooltip
```

<a id="sym-1041270"></a>

## FEditorKeyboardShortcutSettings::IsCommandResetToDefaultVisible

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 461 · function

```
bool FEditorKeyboardShortcutSettings::IsCommandResetToDefaultVisible(TSharedPtr<FUICommandInfo> InCommandInfo) const
```

AST · строки 461–483

```
463 Если (!InCommandInfo)
465   Возвращает false
468 Объявляет — const FInputChord& DefaultChord1 = InCommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Primary);
469 Объявляет — const TSharedRef<const FInputChord> ActiveChord1 = InCommandInfo->GetActiveChord(EMultipleKeyBindingIndex::Primary);
470 Если (ActiveChord1.Get() != DefaultChord1)
472   Возвращает true
475 Объявляет — const FInputChord& DefaultChord2 = InCommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Secondary);
476 Объявляет — const TSharedRef<const FInputChord> ActiveChord2 = InCommandInfo->GetActiveChord(EMultipleKeyBindingIndex::Secondary);
477 Если (ActiveChord2.Get() != DefaultChord2)
479   Возвращает true
482 Возвращает false
```

<a id="sym-1041271"></a>

## FEditorKeyboardShortcutSettings::ResetToDefaultCommand

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 485 · function

```
void FEditorKeyboardShortcutSettings::ResetToDefaultCommand(TSharedPtr<FUICommandInfo> InCommandInfo)
```

AST · строки 485–497

```
487 Если (!InCommandInfo)
489   Завершает вызов без значения
492 Объявляет — const FInputChord& DefaultChord1 = InCommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Primary);
493 Вызывает InCommandInfo->SetActiveChord(DefaultChord1, EMultipleKeyBindingIndex::Primary)
495 Объявляет — const FInputChord& DefaultChord2 = InCommandInfo->GetDefaultChord(EMultipleKeyBindingIndex::Secondary);
496 Вызывает InCommandInfo->SetActiveChord(DefaultChord2, EMultipleKeyBindingIndex::Secondary)
```

<a id="sym-1041272"></a>

## FInputBindingEditorModule::StartupModule

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 512 · function

```
void FInputBindingEditorModule::StartupModule()
```

AST · строки 512–547

```
514 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(InputBindingEditorModule::SettingsModuleName);
516 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(InputBindingEditorModule::PropertyEditorModuleName);
518 Записывает в EditorKeyboardShortcutSettingsName значение UEditorKeyboardShortcutSettings::StaticClass()->GetFName()
519 Вызывает PropertyEditor.RegisterCustomClassLayout(EditorKeyboardShortcutSettingsName, FOnGetDetailCustomizationInstance::CreateStatic(&FEditorKeyboardShortcutSettings::MakeInstance))
522 Объявляет — const FName ContainerName = "InputBinding";
523 Объявляет — const FName CategoryName = "Shortcuts";
524 Объявляет — const ISettingsSectionPtr InputBindingSettingsSection = SettingsModule.RegisterSettings( ContainerName, CategoryName, "InputBindings", LOCTEXT("InputBindingsSettingsName", "Keyboard Shortcuts"), LOCTEXT("InputBindingsSettingsDescription", "Configure keyboard shortcuts to quickly invoke operations."), GetMutableDefault<UEditorKeyboardShortcutSettings>() );
533 Если (const TSharedPtr<ISettingsContainer> EditorContainer = SettingsModule.GetContainer(ContainerName))
536   Вызывает EditorContainer->SetCategorySortPriority(CategoryName, -1)
537   Вызывает EditorContainer->DescribeCategory(CategoryName, LOCTEXT("EditorShortcutsCategoryName", "Shortcuts"), LOCTEXT("EditorShortcutsCategoryDescription", "Shortcuts settings for the editor"))
540 Если (InputBindingSettingsSection.IsValid())
542   Вызывает InputBindingSettingsSection->OnExport().BindRaw(this, &FInputBindingEditorModule::HandleInputBindingsExport)
543   Вызывает InputBindingSettingsSection->OnImport().BindRaw(this, &FInputBindingEditorModule::HandleInputBindingsImport)
544   Вызывает InputBindingSettingsSection->OnResetDefaults().BindRaw(this, &FInputBindingEditorModule::HandleInputBindingsResetToDefault)
545   Вызывает InputBindingSettingsSection->OnSave().BindRaw(this, &FInputBindingEditorModule::HandleInputBindingsSave)
```

<a id="sym-1041273"></a>

## FInputBindingEditorModule::ShutdownModule

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 549 · function

```
void FInputBindingEditorModule::ShutdownModule()
```

AST · строки 549–558

```
551 Если (FModuleManager::Get().IsModuleLoaded(InputBindingEditorModule::PropertyEditorModuleName))
553   Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::GetModuleChecked<FPropertyEditorModule>(InputBindingEditorModule::PropertyEditorModuleName);
555   Вызывает PropertyEditor.UnregisterCustomClassLayout(EditorKeyboardShortcutSettingsName)
```

<a id="sym-1041274"></a>

## FInputBindingEditorModule::ShowRestartWarning

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 562 · function

```
EAppReturnType::Type FInputBindingEditorModule::ShowRestartWarning(const FText & Title) const
```

AST · строки 562–565

```
564 Возвращает FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("ActionRestartMsg", "Imported settings won't be applied until the editor is restarted. Do you wish to restart now (you will be prompted to save any changes)?"), Title)
```

<a id="sym-1041275"></a>

## FInputBindingEditorModule::BackupFile

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 568 · function

```
bool FInputBindingEditorModule::BackupFile(const FString & SrcFilename,const FString & DstFilename)
```

AST · строки 568–600

```
570 Если (IFileManager::Get().Copy(*DstFilename, *SrcFilename) == COPY_OK)
572   Возвращает true
576 Объявляет — FMessageLog EditorErrors("EditorErrors");
577 Если (!FPaths::FileExists(SrcFilename))
579   Объявляет — FFormatNamedArguments Arguments;
580   Вызывает Arguments.Add(TEXT("FileName"), FText::FromString(SrcFilename))
581   Вызывает EditorErrors.Warning(FText::Format(LOCTEXT("UnsuccessfulBackup_NoExist_Notification", "Unsuccessful backup! {FileName} does not exist!"), Arguments))
583 Иначе
583   Если (IFileManager::Get().IsReadOnly(*DstFilename))
585     Объявляет — FFormatNamedArguments Arguments;
586     Вызывает Arguments.Add(TEXT("FileName"), FText::FromString(DstFilename))
587     Вызывает EditorErrors.Warning(FText::Format(LOCTEXT("UnsuccessfulBackup_ReadOnly_Notification", "Unsuccessful backup! {FileName} is read-only!"), Arguments))
589   Иначе
591     Объявляет — FFormatNamedArguments Arguments;
592     Вызывает Arguments.Add(TEXT("SourceFileName"), FText::FromString(SrcFilename))
593     Вызывает Arguments.Add(TEXT("BackupFileName"), FText::FromString(DstFilename))
595     Вызывает EditorErrors.Warning(FText::Format(LOCTEXT("UnsuccessfulBackup_Fallback_Notification", "Unsuccessful backup of {SourceFileName} to {BackupFileName}"), Arguments))
597 Вызывает EditorErrors.Notify(LOCTEXT("BackupUnsuccessful_Title", "Backup Unsuccessful!"))
599 Возвращает false
```

<a id="sym-1041276"></a>

## FInputBindingEditorModule::HandleInputBindingsExport

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 604 · function

```
bool FInputBindingEditorModule::HandleInputBindingsExport(const FString & Filename)
```

AST · строки 604–616

```
606 Вызывает FInputBindingManager::Get().SaveInputBindings()
607 Вызывает GConfig->Flush(false, GEditorKeyBindingsIni)
610 Если (!IFileManager::Get().FileExists(*GEditorKeyBindingsIni))
612   Возвращает false
615 Возвращает BackupFile(GEditorKeyBindingsIni, Filename)
```

<a id="sym-1041277"></a>

## FInputBindingEditorModule::HandleInputBindingsImport

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 619 · function

```
bool FInputBindingEditorModule::HandleInputBindingsImport(const FString & Filename)
```

AST · строки 619–644

```
621 Если (!IFileManager::Get().FileExists(*Filename))
623   Возвращает false
626 Объявляет — FConfigFile TempConfig;
627 Вызывает TempConfig.Read(Filename)
630 Если (!TempConfig.Contains(TEXT("UserDefinedChords")))
632   Возвращает false
635 Если (EAppReturnType::Ok == ShowRestartWarning(LOCTEXT("ImportKeyBindings_Title", "Import Key Bindings")))
637   Вызывает FUnrealEdMisc::Get().SetConfigRestoreFilename(Filename, GEditorKeyBindingsIni)
638   Вызывает FUnrealEdMisc::Get().RestartEditor(false)
640   Возвращает true
643 Возвращает false
```

<a id="sym-1041278"></a>

## FInputBindingEditorModule::HandleInputBindingsResetToDefault

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 647 · function

```
bool FInputBindingEditorModule::HandleInputBindingsResetToDefault()
```

AST · строки 647–659

```
649 Если (EAppReturnType::Ok == ShowRestartWarning(LOCTEXT("ResetKeyBindings_Title", "Reset Key Bindings")))
651   Вызывает FInputBindingManager::Get().RemoveUserDefinedChords()
652   Вызывает GConfig->Flush(false, GEditorKeyBindingsIni)
653   Вызывает FUnrealEdMisc::Get().RestartEditor(false)
655   Возвращает true
658 Возвращает false
```

<a id="sym-1041279"></a>

## FInputBindingEditorModule::HandleInputBindingsSave

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 662 · function

```
bool FInputBindingEditorModule::HandleInputBindingsSave()
```

AST · строки 662–667

```
664 Вызывает FInputBindingManager::Get().RemoveUserDefinedChords()
665 Вызывает GConfig->Flush(false, GEditorKeyBindingsIni)
666 Возвращает true
```

<a id="sym-1041280"></a>

## IMPLEMENT_MODULE

Source/Editor/InputBindingEditor/Private/InputBindingEditorModule.cpp, строка 679 · prototype

```
IMPLEMENT_MODULE(FInputBindingEditorModule,InputBindingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1041281"></a>

## SChordEditBox::Construct

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 39 · function

```
void SChordEditBox::Construct(const FArguments & InArgs,TSharedPtr<FUICommandInfo> InputCommand,EMultipleKeyBindingIndex InChordIndex)
```

AST · строки 39–102

```
42 Объявляет — const FEditableTextBoxStyle& EditableTextBoxStyle = FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
44 Записывает в BorderImageNormal значение &EditableTextBoxStyle.BackgroundImageNormal
45 Записывает в BorderImageHovered значение &EditableTextBoxStyle.BackgroundImageHovered
46 Записывает в BorderImageFocused значение &EditableTextBoxStyle.BackgroundImageFocused
48 Операция — ChildSlot [ SAssignNew(ConflictPopup, SMenuAnchor) .Placement(MenuPlacement_ComboBox) .OnGetMenuContent(this, &SChordEditBox::OnGetContentForConflictPopup) .OnMenuOpenChanged(this, &SChordEditBox::OnConflictPopupOpenChanged) [ SNew(SBorder) .VAlign(VAlign_Center) .Padding(0) .BorderImage(this, &SChordEditBox::GetBorderImage) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .FillWidth(1) [ SNew(SBox) .Padding(EditableTextBoxStyle.Padding) .VAlign(VAlign_Center) .WidthOverride(200.f) [ SAssignNew(ChordEditor, SChordEditor, InputCommand, InChordIndex) .OnEditBoxLostFocus(this, &SChordEditBox::OnChordEditorLostFocus) .OnChordChanged(this, &SChordEditBox::OnChordChanged) .OnEditingStarted(this, &SChordEditBox::OnChordEditingStarted) .OnEditingStopped(this, &SChordEditBox::OnChordEditingStopped) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f, 0.f) [ // Remove binding button SNew(SButton) .Visibility(this, &SChordEditBox::GetChordRemoveButtonVisibility) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(0.f) .OnClicked(this, &SChordEditBox::OnChordRemoveButtonClicked) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .ToolTipText(LOCTEXT("ChordEditButtonRemove_ToolTip", "Remove this binding")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.X")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ]
```

<a id="sym-1041282"></a>

## SChordEditBox::GetBorderImage

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 105 · function

```
const FSlateBrush * SChordEditBox::GetBorderImage() const
```

AST · строки 105–122

```
107 Если ( ChordEditor->HasKeyboardFocus() )
109   Возвращает BorderImageFocused
111 Иначе
113   Если ( ChordEditor->IsHovered() )
115     Возвращает BorderImageHovered
117   Иначе
119     Возвращает BorderImageNormal
```

<a id="sym-1041283"></a>

## SChordEditBox::GetNotificationMessage

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 125 · function

```
FText SChordEditBox::GetNotificationMessage() const
```

Возвращает результат ChordEditor->GetNotificationText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает ChordEditor->GetNotificationText()
```

<a id="sym-1041284"></a>

## SChordEditBox::OnChordEditorLostFocus

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 131 · function

```
void SChordEditBox::OnChordEditorLostFocus()
```

AST · строки 131–142

```
133 Если ( (!ChordAcceptButton.IsValid() || ChordAcceptButton->HasMouseCapture() == false) && !ChordEditor->IsTyping() && !ChordEditor->HasConflict() )
135   Если ( ChordEditor->IsEditing() && ChordEditor->IsEditedChordValid() )
137     Вызывает ChordEditor->CommitNewChord()
140   Вызывает ChordEditor->StopEditing()
```

<a id="sym-1041285"></a>

## SChordEditBox::OnChordEditingStarted

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 145 · function

```
void SChordEditBox::OnChordEditingStarted()
```

Передаёт управление ConflictPopup->SetIsOpen с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает ConflictPopup->SetIsOpen(false)
```

<a id="sym-1041286"></a>

## SChordEditBox::OnChordEditingStopped

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 151 · function

```
void SChordEditBox::OnChordEditingStopped()
```

AST · строки 151–157

```
153 Если ( ChordEditor->IsEditedChordValid() && !ChordEditor->HasConflict() )
155   Вызывает ChordEditor->CommitNewChord()
```

<a id="sym-1041287"></a>

## SChordEditBox::OnChordChanged

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 160 · function

```
void SChordEditBox::OnChordChanged()
```

AST · строки 160–177

```
162 Если ( ChordEditor->HasConflict() )
164   Вызывает ConflictPopup->SetIsOpen(true, true)
166 Иначе
168   Вызывает ConflictPopup->SetIsOpen(false)
170   Если (ChordEditor->IsEditedChordValid())
172     Вызывает ChordEditor->CommitNewChord()
173     Вызывает ChordEditor->StopEditing()
174     Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
```

<a id="sym-1041288"></a>

## SChordEditBox::GetChordRemoveButtonVisibility

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 179 · function

```
EVisibility SChordEditBox::GetChordRemoveButtonVisibility() const
```

AST · строки 179–191

```
181 Если ( !ChordEditor->IsEditing() && ChordEditor->IsActiveChordValid() )
184   Возвращает EVisibility::Visible
186 Иначе
189   Возвращает EVisibility::Hidden
```

<a id="sym-1041289"></a>

## SChordEditBox::OnChordRemoveButtonClicked

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 194 · function

```
FReply SChordEditBox::OnChordRemoveButtonClicked()
```

AST · строки 194–202

```
196 Если ( !ChordEditor->IsEditing() )
198   Вызывает ChordEditor->RemoveActiveChord()
201 Возвращает FReply::Handled()
```

<a id="sym-1041290"></a>

## SChordEditBox::OnAcceptNewChordButtonClicked

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 205 · function

```
FReply SChordEditBox::OnAcceptNewChordButtonClicked()
```

AST · строки 205–217

```
207 Если ( ChordEditor->IsEditing() )
209   Вызывает ChordEditor->CommitNewChord()
210   Вызывает ChordEditor->StopEditing()
214 Вызывает ConflictPopup->SetIsOpen(false)
216 Возвращает FReply::Handled()
```

<a id="sym-1041291"></a>

## SChordEditBox::OnGetContentForConflictPopup

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 220 · function

```
TSharedRef<SWidget> SChordEditBox::OnGetContentForConflictPopup()
```

AST · строки 220–270

```
222 Возвращает SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NotificationList.ItemBackground") ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding( 2.0f, 0.0f ) .AutoHeight() [ SNew( STextBlock ) .WrapTextAt(200.0f) .ColorAndOpacity( FStyleColors::Warning ) .Text( this, &SChordEditBox::GetNotificationMessage ) .Visibility( this, &SChordEditBox::GetNotificationVisibility ) ] + SVerticalBox::Slot() .Padding( 2.0f ) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoHeight() [ SAssignNew( ChordAcceptButton, SButton ) .ContentPadding(1) .ToolTipText( LOCTEXT("ChordAcceptButton_ToolTip", "Accept this new binding") ) .OnClicked( this, &SChordEditBox::OnAcceptNewChordButtonClicked ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SImage ) .Image( FAppStyle::GetBrush( "Symbols.Check" ) ) .ColorAndOpacity( FLinearColor(0,.7f,0,.75f) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f,0.0f) [ SNew( STextBlock ) .Text( LOCTEXT("ChordAcceptButtonText_Override", "Override") ) ] ] ] ]
```

<a id="sym-1041292"></a>

## SChordEditBox::OnConflictPopupOpenChanged

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 272 · function

```
void SChordEditBox::OnConflictPopupOpenChanged(bool bIsOpen)
```

AST · строки 272–278

```
274 Если (!bIsOpen)
276   Вызывает ChordEditor->StopEditing()
```

<a id="sym-1041293"></a>

## SChordEditBox::GetNotificationVisibility

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 280 · function

```
EVisibility SChordEditBox::GetNotificationVisibility() const
```

AST · строки 280–283

```
282 Возвращает !ChordEditor->GetNotificationText().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1041294"></a>

## SChordEditBox::OnMouseButtonDown

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.cpp, строка 286 · function

```
FReply SChordEditBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 286–300

```
290 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
292   Если ( !ChordEditor->IsEditing() )
294     Вызывает ChordEditor->StartEditing()
296   Возвращает FReply::Handled().SetUserFocus(ChordEditor.ToSharedRef(), EFocusCause::Mouse)
299 Возвращает FReply::Handled()
```

<a id="sym-1041295"></a>

## SChordEditBox::SLATE_BEGIN_ARGS

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 28 · function

```
SChordEditBox::SLATE_BEGIN_ARGS(SChordEditBox)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1041296"></a>

## SChordEditBox::Construct

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 37 · prototype

```
void SChordEditBox::Construct(const FArguments & InArgs,TSharedPtr<FUICommandInfo> InputCommand,EMultipleKeyBindingIndex ChordIndex)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041281)

Комментарий исходника

```
Constructs the widget.

@param InArgs The Slate argument list.
```

<a id="sym-1041297"></a>

## SChordEditBox::GetBorderImage

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 41 · prototype

```
const FSlateBrush * SChordEditBox::GetBorderImage() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041282)

Комментарий исходника

```
@return Border image for the text box based on the hovered and focused state
```

<a id="sym-1041298"></a>

## SChordEditBox::GetNotificationMessage

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 43 · prototype

```
FText SChordEditBox::GetNotificationMessage() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041283)

<a id="sym-1041299"></a>

## SChordEditBox::OnChordEditorLostFocus

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 46 · prototype

```
void SChordEditBox::OnChordEditorLostFocus()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041284)

Комментарий исходника

```
Called when the chord editor loses focus
```

<a id="sym-1041300"></a>

## SChordEditBox::OnChordEditingStarted

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 49 · prototype

```
void SChordEditBox::OnChordEditingStarted()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041285)

Комментарий исходника

```
Called when editing starts in the chord editor
```

<a id="sym-1041301"></a>

## SChordEditBox::OnChordEditingStopped

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 52 · prototype

```
void SChordEditBox::OnChordEditingStopped()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041286)

Комментарий исходника

```
Called when editing stops in the chord editor
```

<a id="sym-1041302"></a>

## SChordEditBox::OnChordChanged

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 55 · prototype

```
void SChordEditBox::OnChordChanged()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041287)

Комментарий исходника

```
Called when the edited chord changes
```

<a id="sym-1041303"></a>

## SChordEditBox::GetChordRemoveButtonVisibility

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 58 · prototype

```
EVisibility SChordEditBox::GetChordRemoveButtonVisibility() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041288)

Комментарий исходника

```
@return the visibility of the chord edit button
```

<a id="sym-1041304"></a>

## SChordEditBox::OnChordRemoveButtonClicked

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 61 · prototype

```
FReply SChordEditBox::OnChordRemoveButtonClicked()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041289)

Комментарий исходника

```
Called when the chord edit button is clicked
```

<a id="sym-1041305"></a>

## SChordEditBox::OnAcceptNewChordButtonClicked

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 64 · prototype

```
FReply SChordEditBox::OnAcceptNewChordButtonClicked()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041290)

Комментарий исходника

```
Called when the accept button is clicked.
```

<a id="sym-1041306"></a>

## SChordEditBox::OnGetContentForConflictPopup

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 67 · prototype

```
TSharedRef<SWidget> SChordEditBox::OnGetContentForConflictPopup()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041291)

Комментарий исходника

```
@return content to be shown in the key binding conflict pop-up
```

<a id="sym-1041307"></a>

## SChordEditBox::OnConflictPopupOpenChanged

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 70 · prototype

```
void SChordEditBox::OnConflictPopupOpenChanged(bool bIsOpen)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041292)

Комментарий исходника

```
Called when conflict popup opens or closes
```

<a id="sym-1041308"></a>

## SChordEditBox::GetNotificationVisibility

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 73 · prototype

```
EVisibility SChordEditBox::GetNotificationVisibility() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041293)

Комментарий исходника

```
@return The visibility of the duplicate binding notification area
```

<a id="sym-1041309"></a>

## SChordEditBox::OnMouseButtonDown

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditBox.h, строка 74 · prototype

```
FReply SChordEditBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041294)

<a id="sym-1041310"></a>

## SChordEditor::Construct

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 26 · function

```
void SChordEditor::Construct(const FArguments & InArgs,TSharedPtr<FUICommandInfo> InputCommand,EMultipleKeyBindingIndex InChordIndex)
```

AST · строки 26–46

```
28 Записывает в bIsEditing значение false
30 Записывает в CommandInfo значение InputCommand
31 Записывает в ChordIndex значение InChordIndex
32 Записывает в OnEditBoxLostFocus значение InArgs._OnEditBoxLostFocus
33 Записывает в OnChordChanged значение InArgs._OnChordChanged
34 Записывает в OnEditingStopped значение InArgs._OnEditingStopped
35 Записывает в OnEditingStarted значение InArgs._OnEditingStarted
37 Вызывает SEditableText::Construct( SEditableText::FArguments() .Text( this, &SChordEditor::OnGetChordInputText ) .HintText( this, &SChordEditor::OnGetChordInputHintText ) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 9) ) .HintTextOpacity(0.25f) )
45 Вызывает SlateEditableTextLayout.LoadText()
```

<a id="sym-1041311"></a>

## SChordEditor::OnKeyDown

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 52 · function

```
FReply SChordEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 52–84

```
54 Объявляет — const FKey Key = InKeyEvent.GetKey();
56 Если ( bIsEditing )
59   Объявляет — TGuardValue<bool> TypingGuard( bIsTyping, true );
61   Если ( !EKeys::IsModifierKey(Key) )
63     Записывает в EditingInputChord.Key значение Key
66   Вызывает SlateEditableTextLayout.BeginEditTransaction()
68   Записывает в EditingInputChord.bCtrl значение InKeyEvent.IsControlDown()
69   Записывает в EditingInputChord.bAlt значение InKeyEvent.IsAltDown()
70   Записывает в EditingInputChord.bShift значение InKeyEvent.IsShiftDown()
71   Записывает в EditingInputChord.bCmd значение InKeyEvent.IsCommandDown()
73   Вызывает SlateEditableTextLayout.LoadText()
74   Вызывает SlateEditableTextLayout.GoTo(ETextLocation::EndOfDocument)
76   Вызывает SlateEditableTextLayout.EndEditTransaction()
78   Вызывает OnChordTyped( EditingInputChord )
80   Возвращает FReply::Handled()
83 Возвращает FReply::Unhandled()
```

<a id="sym-1041312"></a>

## SChordEditor::OnKeyUp

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 87 · function

```
FReply SChordEditor::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FReply::Unhandled()
```

<a id="sym-1041313"></a>

## SChordEditor::OnKeyChar

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 93 · function

```
FReply SChordEditor::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FReply::Unhandled()
```

<a id="sym-1041314"></a>

## SChordEditor::OnMouseButtonDown

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 99 · function

```
FReply SChordEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 99–108

```
101 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && !bIsEditing )
103   Вызывает StartEditing()
104   Возвращает FReply::Handled().SetUserFocus(AsShared(), EFocusCause::Mouse)
107 Возвращает FReply::Unhandled()
```

<a id="sym-1041315"></a>

## SChordEditor::OnMouseButtonDoubleClick

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 111 · function

```
FReply SChordEditor::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает FReply::Handled()
```

<a id="sym-1041316"></a>

## SChordEditor::OnFocusLost

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 117 · function

```
void SChordEditor::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 117–122

```
119 Вызывает SEditableText::OnFocusLost(InFocusEvent)
121 Вызывает OnEditBoxLostFocus.ExecuteIfBound()
```

<a id="sym-1041317"></a>

## SChordEditor::OnGetChordInputText

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 125 · function

```
FText SChordEditor::OnGetChordInputText() const
```

AST · строки 125–139

```
127 Если ( bIsEditing )
129   Возвращает EditingInputChord.GetInputText()
131 Иначе
131   Если ( CommandInfo->GetActiveChord(ChordIndex)->IsValidChord() )
133     Возвращает CommandInfo->GetActiveChord(ChordIndex)->GetInputText()
135   Иначе
137     Возвращает FText::GetEmpty()
```

<a id="sym-1041318"></a>

## SChordEditor::OnGetChordInputHintText

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 142 · function

```
FText SChordEditor::OnGetChordInputHintText() const
```

AST · строки 142–159

```
144 Объявляет — const TSharedPtr<const FInputChord>& ActiveChord = CommandInfo->GetActiveChord(ChordIndex);
146 Если ( !bIsEditing || !CommandInfo->GetDefaultChord(ChordIndex).IsValidChord() )
148   Возвращает LOCTEXT("NewBindingHelpText_NoCurrentBinding", "Type a new binding")
151 Иначе
151   Если ( bIsEditing )
153     Объявляет — FFormatNamedArguments Args;
154     Вызывает Args.Add( TEXT("InputCommandBinding"), CommandInfo->GetDefaultChord(ChordIndex).GetInputText() )
155     Возвращает FText::Format( LOCTEXT("NewBindingHelpText_CurrentBinding", "Default: {InputCommandBinding}"), Args )
158 Возвращает FText::GetEmpty()
```

<a id="sym-1041319"></a>

## SChordEditor::CommitNewChord

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 162 · function

```
void SChordEditor::CommitNewChord()
```

AST · строки 162–168

```
164 Если ( EditingInputChord.IsValidChord() )
166   Вызывает OnChordCommitted( EditingInputChord)
```

<a id="sym-1041320"></a>

## SChordEditor::RemoveActiveChord

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 171 · function

```
void SChordEditor::RemoveActiveChord()
```

Передаёт управление CommandInfo->RemoveActiveChord с аргументами ChordIndex. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает CommandInfo->RemoveActiveChord(ChordIndex)
```

<a id="sym-1041321"></a>

## SChordEditor::StartEditing

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 177 · function

```
void SChordEditor::StartEditing()
```

AST · строки 177–191

```
179 Если ( ChordBeingEdited.IsValid() )
181   Вызывает ChordBeingEdited.Pin()->StopEditing()
184 Записывает в ChordBeingEdited значение SharedThis( this )
186 Записывает в NotificationMessage значение FText::GetEmpty()
187 Записывает в EditingInputChord значение FInputChord( EKeys::Invalid, EModifierKey::None )
188 Записывает в bIsEditing значение true
190 Вызывает OnEditingStarted.ExecuteIfBound()
```

<a id="sym-1041322"></a>

## SChordEditor::StopEditing

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 194 · function

```
void SChordEditor::StopEditing()
```

AST · строки 194–207

```
196 Если ( ChordBeingEdited.IsValid() && ChordBeingEdited.Pin().Get() == this )
198   Вызывает ChordBeingEdited.Reset()
201 Вызывает OnEditingStopped.ExecuteIfBound()
203 Записывает в bIsEditing значение false
205 Записывает в EditingInputChord значение FInputChord( EKeys::Invalid, EModifierKey::None )
206 Записывает в NotificationMessage значение FText::GetEmpty()
```

<a id="sym-1041323"></a>

## SChordEditor::OnChordTyped

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 210 · function

```
void SChordEditor::OnChordTyped(const FInputChord & NewChord)
```

AST · строки 210–234

```
213 Если ( NewChord.IsValidChord() )
216   Объявляет — FName ContextName = CommandInfo->GetBindingContext();
218   Объявляет — const bool bCheckDefaultChord = false;
219   Объявляет — const TSharedPtr<FUICommandInfo> FoundDesc = FInputBindingManager::Get().GetCommandInfoFromInputChord( ContextName, NewChord, bCheckDefaultChord );
221   Если ( FoundDesc.IsValid() && FoundDesc->GetCommandName() != CommandInfo->GetCommandName() )
224     Записывает в NotificationMessage значение FText::Format( LOCTEXT("KeyAlreadyBound", "{0} is already bound to {1}"), NewChord.GetInputText(), FoundDesc->GetLabel() )
226   Иначе
229     Записывает в NotificationMessage значение FText::GetEmpty()
233 Вызывает OnChordChanged.ExecuteIfBound()
```

<a id="sym-1041324"></a>

## SChordEditor::OnChordCommitted

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.cpp, строка 237 · function

```
void SChordEditor::OnChordCommitted(const FInputChord & NewChord)
```

AST · строки 237–264

```
240 Вызывает check( NewChord.IsValidChord() )
243 Объявляет — const FName ContextName = CommandInfo->GetBindingContext();
245 Объявляет — const bool bCheckDefaultChord = false;
246 Объявляет — const TSharedPtr<FUICommandInfo> FoundDesc = FInputBindingManager::Get().GetCommandInfoFromInputChord( ContextName, NewChord, bCheckDefaultChord );
248 Если ( FoundDesc.IsValid() && FoundDesc->GetCommandName() != CommandInfo->GetCommandName() )
251   Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
253     Объявляет — EMultipleKeyBindingIndex RemovableIndex = static_cast<EMultipleKeyBindingIndex> (i);
254     Если (*FoundDesc->GetActiveChord(RemovableIndex) == NewChord)
256       Вызывает FoundDesc->RemoveActiveChord(RemovableIndex)
262 Вызывает CommandInfo->SetActiveChord( NewChord, ChordIndex)
```

<a id="sym-1041325"></a>

## SChordEditor::SLATE_BEGIN_ARGS

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 28 · function

```
SChordEditor::SLATE_BEGIN_ARGS(SChordEditor)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1041326"></a>

## SChordEditor::SChordEditor

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 38 · function

```
SChordEditor::SChordEditor()
```

AST · строки 38–41

```
39 Инициализирует — : bIsEditing( false ) , bIsTyping( false )
41 Пустое тело функции.
```

<a id="sym-1041327"></a>

## SChordEditor::Construct

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 51 · prototype

```
void SChordEditor::Construct(const FArguments & InArgs,TSharedPtr<FUICommandInfo> InputCommand,EMultipleKeyBindingIndex ChordIndex)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041310)

Комментарий исходника

```
Constructs the widget.

@param InArgs The Slate argument list.
@param InputCommand
```

<a id="sym-1041328"></a>

## SChordEditor::SupportsKeyboardFocus

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 53 · function

```
bool SChordEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1041329"></a>

## SChordEditor::StartEditing

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 56 · prototype

```
void SChordEditor::StartEditing()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041321)

Комментарий исходника

```
Starts editing the chord.
```

<a id="sym-1041330"></a>

## SChordEditor::StopEditing

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 59 · prototype

```
void SChordEditor::StopEditing()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041322)

Комментарий исходника

```
Stops editing the chord.
```

<a id="sym-1041331"></a>

## SChordEditor::CommitNewChord

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 62 · prototype

```
void SChordEditor::CommitNewChord()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041319)

Комментарий исходника

```
Commits the new chord to the commands active chord.
```

<a id="sym-1041332"></a>

## SChordEditor::RemoveActiveChord

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 65 · prototype

```
void SChordEditor::RemoveActiveChord()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041320)

Комментарий исходника

```
Removes the active chord from the command.
```

<a id="sym-1041333"></a>

## SChordEditor::IsEditing

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 68 · function

```
bool SChordEditor::IsEditing() const
```

AST · строки 68–68

```
68 Возвращает bIsEditing
```

<a id="sym-1041334"></a>

## SChordEditor::IsTyping

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 71 · function

```
bool SChordEditor::IsTyping() const
```

AST · строки 71–71

```
71 Возвращает bIsTyping
```

<a id="sym-1041335"></a>

## SChordEditor::IsEditedChordValid

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 74 · function

```
bool SChordEditor::IsEditedChordValid() const
```

Возвращает результат EditingInputChord.IsValidChord без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает EditingInputChord.IsValidChord()
```

<a id="sym-1041336"></a>

## SChordEditor::IsActiveChordValid

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 77 · function

```
bool SChordEditor::IsActiveChordValid() const
```

AST · строки 77–77

```
77 Возвращает CommandInfo->GetActiveChord(ChordIndex)->IsValidChord()
```

<a id="sym-1041337"></a>

## SChordEditor::GetNotificationText

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 80 · function

```
const FText & SChordEditor::GetNotificationText() const
```

Границы Ctags · строки 80–80

```
80 Возвращает NotificationMessage
```

<a id="sym-1041338"></a>

## SChordEditor::HasConflict

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 83 · function

```
bool SChordEditor::HasConflict() const
```

AST · строки 83–83

```
83 Возвращает !NotificationMessage.IsEmpty()
```

<a id="sym-1041339"></a>

## SChordEditor::OnKeyDown

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 90 · prototype

```
FReply SChordEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041311)

<a id="sym-1041340"></a>

## SChordEditor::OnKeyUp

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 91 · prototype

```
FReply SChordEditor::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041312)

<a id="sym-1041341"></a>

## SChordEditor::OnMouseButtonDown

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 92 · prototype

```
FReply SChordEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041314)

<a id="sym-1041342"></a>

## SChordEditor::OnMouseButtonDoubleClick

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 93 · prototype

```
FReply SChordEditor::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041315)

<a id="sym-1041343"></a>

## SChordEditor::OnFocusLost

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 94 · prototype

```
void SChordEditor::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041316)

<a id="sym-1041344"></a>

## SChordEditor::OnKeyChar

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 95 · prototype

```
FReply SChordEditor::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041313)

<a id="sym-1041345"></a>

## SChordEditor::OnChordTyped

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 102 · prototype

```
void SChordEditor::OnChordTyped(const FInputChord & NewChord)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041323)

Комментарий исходника

```
Called when the chord changes.

@param NewChord The new chord.
```

<a id="sym-1041346"></a>

## SChordEditor::OnChordCommitted

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 109 · prototype

```
void SChordEditor::OnChordCommitted(const FInputChord & NewChord)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041324)

Комментарий исходника

```
Called when the chord changes.

@param NewChord The chord to commit.
```

<a id="sym-1041347"></a>

## SChordEditor::OnGetChordInputText

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 112 · prototype

```
FText SChordEditor::OnGetChordInputText() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041317)

Комментарий исходника

```
@return The chord input text (If editing, the edited chord, otherwise the active chord)
```

<a id="sym-1041348"></a>

## SChordEditor::OnGetChordInputHintText

Source/Editor/InputBindingEditor/Private/Widgets/SChordEditor.h, строка 115 · prototype

```
FText SChordEditor::OnGetChordInputHintText() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041318)

Комментарий исходника

```
@return The hint text to display in the text box if it is empty
```

<a id="sym-1041349"></a>

## IInputBindingEditorModule::~IInputBindingEditorModule

Source/Editor/InputBindingEditor/Public/Interfaces/IInputBindingEditorModule.h, строка 17 · prototype

```
IInputBindingEditorModule::~IInputBindingEditorModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1041350"></a>

## FInputBindingSettingsViewerModule::ShowSettings

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.cpp, строка 19 · function

```
void FInputBindingSettingsViewerModule::ShowSettings(const FName & InCategoryName,const FName & InSectionName)
```

AST · строки 19–29

```
21 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(SettingsTabName))
22 Если (const ISettingsEditorModelPtr SettingsEditorModel = SettingsEditorModelWeak.Pin())
24   Если (const ISettingsCategoryPtr Category = SettingsEditorModel->GetSettingsContainer()->GetCategory(InCategoryName))
26     Вызывает SettingsEditorModel->SelectSection(Category->GetSection(InSectionName))
```

<a id="sym-1041351"></a>

## FInputBindingSettingsViewerModule::StartupModule

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.cpp, строка 31 · function

```
void FInputBindingSettingsViewerModule::StartupModule()
```

AST · строки 31–42

```
33 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
35   Вызывает SettingsModule->RegisterViewer(ContainerName, *this)
38 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(SettingsTabName, FOnSpawnTab::CreateRaw(this, &FInputBindingSettingsViewerModule::HandleSpawnSettingsTab)) .SetDisplayName(LOCTEXT("InputBindingSettingsTabTitle", "Keyboard Shortcuts")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.OpenKeyboardShortcuts"))
```

<a id="sym-1041352"></a>

## FInputBindingSettingsViewerModule::ShutdownModule

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.cpp, строка 44 · function

```
void FInputBindingSettingsViewerModule::ShutdownModule()
```

AST · строки 44–51

```
46 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SettingsTabName)
47 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
49   Вызывает SettingsModule->UnregisterViewer(ContainerName)
```

<a id="sym-1041353"></a>

## FInputBindingSettingsViewerModule::SupportsDynamicReloading

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.cpp, строка 53 · function

```
bool FInputBindingSettingsViewerModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–56

```
55 Возвращает true
```

<a id="sym-1041354"></a>

## FInputBindingSettingsViewerModule::HandleSpawnSettingsTab

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.cpp, строка 58 · function

```
TSharedRef<SDockTab> FInputBindingSettingsViewerModule::HandleSpawnSettingsTab(const FSpawnTabArgs & InSpawnTabArgs)
```

AST · строки 58–77

```
60 Объявляет — TSharedRef<SWidget> SettingsEditor = SNullWidget::NullWidget;
61 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
63   Если (const ISettingsContainerPtr SettingsContainer = SettingsModule->GetContainer(ContainerName))
65     Объявляет — ISettingsEditorModule& SettingsEditorModule = FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor");
66     Объявляет — const ISettingsEditorModelRef SettingsEditorModel = SettingsEditorModule.CreateModel(SettingsContainer.ToSharedRef());
67     Записывает в SettingsEditor значение SettingsEditorModule.CreateEditor(SettingsEditorModel)
68     Записывает в SettingsEditorModelWeak значение SettingsEditorModel
72 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SettingsEditor ]
```

<a id="sym-1041355"></a>

## IMPLEMENT_MODULE

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.cpp, строка 79 · prototype

```
IMPLEMENT_MODULE(FInputBindingSettingsViewerModule,InputBindingSettingsViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1041356"></a>

## FInputBindingSettingsViewerModule::ShowSettings

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.h, строка 24 · prototype

```
void FInputBindingSettingsViewerModule::ShowSettings(const FName & InCategoryName,const FName & InSectionName)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041350)

Комментарий исходника

```
~ Begin ISettingsViewer
```

<a id="sym-1041357"></a>

## FInputBindingSettingsViewerModule::StartupModule

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.h, строка 28 · prototype

```
void FInputBindingSettingsViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041351)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-1041358"></a>

## FInputBindingSettingsViewerModule::ShutdownModule

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.h, строка 29 · prototype

```
void FInputBindingSettingsViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041352)

<a id="sym-1041359"></a>

## FInputBindingSettingsViewerModule::SupportsDynamicReloading

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.h, строка 30 · prototype

```
bool FInputBindingSettingsViewerModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041353)

<a id="sym-1041360"></a>

## FInputBindingSettingsViewerModule::HandleSpawnSettingsTab

Source/Editor/InputBindingSettingsViewer/Private/InputBindingSettingsViewerModule.h, строка 34 · prototype

```
TSharedRef<SDockTab> FInputBindingSettingsViewerModule::HandleSpawnSettingsTab(const FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041354)

<a id="sym-1041361"></a>

## UInternationalizationSettingsModel::ResetToDefault

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 131 · prototype

```
UE_API void UInternationalizationSettingsModel::ResetToDefault()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041376)

<a id="sym-1041362"></a>

## UInternationalizationSettingsModel::GetEditorLanguage

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 132 · prototype

```
UE_API bool UInternationalizationSettingsModel::GetEditorLanguage(FString & OutEditorLanguage) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041377)

<a id="sym-1041363"></a>

## UInternationalizationSettingsModel::SetEditorLanguage

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 133 · prototype

```
UE_API void UInternationalizationSettingsModel::SetEditorLanguage(const FString & InEditorLanguage)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041378)

<a id="sym-1041364"></a>

## UInternationalizationSettingsModel::GetEditorLocale

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 134 · prototype

```
UE_API bool UInternationalizationSettingsModel::GetEditorLocale(FString & OutEditorLocale) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041379)

<a id="sym-1041365"></a>

## UInternationalizationSettingsModel::SetEditorLocale

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 135 · prototype

```
UE_API void UInternationalizationSettingsModel::SetEditorLocale(const FString & InEditorLocale)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041380)

<a id="sym-1041366"></a>

## UInternationalizationSettingsModel::GetPreviewGameLanguage

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 136 · prototype

```
UE_API bool UInternationalizationSettingsModel::GetPreviewGameLanguage(FString & OutPreviewGameLanguage) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041381)

<a id="sym-1041367"></a>

## UInternationalizationSettingsModel::SetPreviewGameLanguage

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 137 · prototype

```
UE_API void UInternationalizationSettingsModel::SetPreviewGameLanguage(const FString & InPreviewGameLanguage)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041382)

<a id="sym-1041368"></a>

## UInternationalizationSettingsModel::ShouldUseLocalizedNumericInput

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 138 · prototype

```
UE_API bool UInternationalizationSettingsModel::ShouldUseLocalizedNumericInput() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041383)

<a id="sym-1041369"></a>

## UInternationalizationSettingsModel::SetShouldUseLocalizedNumericInput

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 139 · prototype

```
UE_API void UInternationalizationSettingsModel::SetShouldUseLocalizedNumericInput(const bool Value)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041384)

<a id="sym-1041370"></a>

## UInternationalizationSettingsModel::ShouldUseLocalizedPropertyNames

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 140 · prototype

```
UE_API bool UInternationalizationSettingsModel::ShouldUseLocalizedPropertyNames() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041385)

<a id="sym-1041371"></a>

## UInternationalizationSettingsModel::SetShouldUseLocalizedPropertyNames

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 141 · prototype

```
UE_API void UInternationalizationSettingsModel::SetShouldUseLocalizedPropertyNames(const bool Value)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041386)

<a id="sym-1041372"></a>

## UInternationalizationSettingsModel::ShouldUseLocalizedNodeAndPinNames

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 142 · prototype

```
UE_API bool UInternationalizationSettingsModel::ShouldUseLocalizedNodeAndPinNames() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041387)

<a id="sym-1041373"></a>

## UInternationalizationSettingsModel::SetShouldUseLocalizedNodeAndPinNames

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 143 · prototype

```
UE_API void UInternationalizationSettingsModel::SetShouldUseLocalizedNodeAndPinNames(const bool Value)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041388)

<a id="sym-1041374"></a>

## UInternationalizationSettingsModel::GetTimezoneValue

Source/Editor/InternationalizationSettings/Classes/InternationalizationSettingsModel.h, строка 145 · prototype

```
UE_API int32 UInternationalizationSettingsModel::GetTimezoneValue() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041389)

<a id="sym-1041375"></a>

## UInternationalizationSettingsModel::UInternationalizationSettingsModel

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 17 · function

```
UInternationalizationSettingsModel::UInternationalizationSettingsModel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в DisplayTimezone значение ETimezoneSetting::LocalTime
```

<a id="sym-1041376"></a>

## UInternationalizationSettingsModel::ResetToDefault

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 23 · function

```
void UInternationalizationSettingsModel::ResetToDefault()
```

AST · строки 23–45

```
26 Объявляет — FString SavedLanguageName;
27 Вызывает GConfig->GetString(TEXT("Internationalization"), TEXT("Language"), SavedLanguageName, GEngineIni)
28 Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("Language"), *SavedLanguageName, GEditorSettingsIni)
30 Объявляет — FString SavedLocaleName;
31 Вызывает GConfig->GetString(TEXT("Internationalization"), TEXT("Locale"), SavedLocaleName, GEngineIni)
32 Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("Locale"), *SavedLocaleName, GEditorSettingsIni)
34 Объявляет — FString SavedCultureName;
35 Вызывает GConfig->GetString(TEXT("Internationalization"), TEXT("Culture"), SavedCultureName, GEngineIni)
36 Вызывает GConfig->SetString( TEXT("Internationalization"), TEXT("Culture"), *SavedCultureName, GEditorSettingsIni )
38 Вызывает GConfig->SetBool( TEXT("Internationalization"), TEXT("ShouldUseLocalizedNumericInput"), true, GEditorSettingsIni )
39 Вызывает GConfig->SetBool( TEXT("Internationalization"), TEXT("ShouldUseLocalizedPropertyNames"), true, GEditorSettingsIni )
40 Вызывает GConfig->SetBool( TEXT("Internationalization"), TEXT("ShouldUseLocalizedNodeAndPinNames"), true, GEditorSettingsIni )
42 Вызывает GConfig->Flush(false, GEditorSettingsIni)
44 Вызывает FTextLocalizationManager::Get().ConfigureGameLocalizationPreviewLanguage(FString())
```

<a id="sym-1041377"></a>

## UInternationalizationSettingsModel::GetEditorLanguage

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 47 · function

```
bool UInternationalizationSettingsModel::GetEditorLanguage(FString & OutEditorLanguage) const
```

AST · строки 47–53

```
49 Возвращает GConfig->GetString(TEXT("Internationalization"), TEXT("Language"), OutEditorLanguage, GEditorSettingsIni) || GConfig->GetString(TEXT("Internationalization"), TEXT("Culture"), OutEditorLanguage, GEditorSettingsIni) || GConfig->GetString(TEXT("Internationalization"), TEXT("Language"), OutEditorLanguage, GEngineIni) || GConfig->GetString(TEXT("Internationalization"), TEXT("Culture"), OutEditorLanguage, GEngineIni)
```

<a id="sym-1041378"></a>

## UInternationalizationSettingsModel::SetEditorLanguage

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 55 · function

```
void UInternationalizationSettingsModel::SetEditorLanguage(const FString & InEditorLanguage)
```

AST · строки 55–60

```
57 Вызывает GConfig->SetString( TEXT("Internationalization"), TEXT("Language"), *InEditorLanguage, GEditorSettingsIni )
58 Вызывает GConfig->SetString( TEXT("Internationalization"), TEXT("Culture"), TEXT(""), GEditorSettingsIni )
59 Вызывает GConfig->Flush(false, GEditorSettingsIni)
```

<a id="sym-1041379"></a>

## UInternationalizationSettingsModel::GetEditorLocale

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 62 · function

```
bool UInternationalizationSettingsModel::GetEditorLocale(FString & OutEditorLocale) const
```

AST · строки 62–68

```
64 Возвращает GConfig->GetString(TEXT("Internationalization"), TEXT("Locale"), OutEditorLocale, GEditorSettingsIni) || GConfig->GetString(TEXT("Internationalization"), TEXT("Culture"), OutEditorLocale, GEditorSettingsIni) || GConfig->GetString(TEXT("Internationalization"), TEXT("Locale"), OutEditorLocale, GEngineIni) || GConfig->GetString(TEXT("Internationalization"), TEXT("Culture"), OutEditorLocale, GEngineIni)
```

<a id="sym-1041380"></a>

## UInternationalizationSettingsModel::SetEditorLocale

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 70 · function

```
void UInternationalizationSettingsModel::SetEditorLocale(const FString & InEditorLocale)
```

AST · строки 70–75

```
72 Вызывает GConfig->SetString( TEXT("Internationalization"), TEXT("Locale"), *InEditorLocale, GEditorSettingsIni )
73 Вызывает GConfig->SetString( TEXT("Internationalization"), TEXT("Culture"), TEXT(""), GEditorSettingsIni )
74 Вызывает GConfig->Flush(false, GEditorSettingsIni)
```

<a id="sym-1041381"></a>

## UInternationalizationSettingsModel::GetPreviewGameLanguage

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 77 · function

```
bool UInternationalizationSettingsModel::GetPreviewGameLanguage(FString & OutPreviewGameLanguage) const
```

AST · строки 77–81

```
79 Записывает в OutPreviewGameLanguage значение FTextLocalizationManager::Get().GetConfiguredGameLocalizationPreviewLanguage()
80 Возвращает true
```

<a id="sym-1041382"></a>

## UInternationalizationSettingsModel::SetPreviewGameLanguage

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 83 · function

```
void UInternationalizationSettingsModel::SetPreviewGameLanguage(const FString & InPreviewGameLanguage)
```

AST · строки 83–86

```
85 Вызывает FTextLocalizationManager::Get().ConfigureGameLocalizationPreviewLanguage(InPreviewGameLanguage)
```

<a id="sym-1041383"></a>

## UInternationalizationSettingsModel::ShouldUseLocalizedNumericInput

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 88 · function

```
bool UInternationalizationSettingsModel::ShouldUseLocalizedNumericInput() const
```

AST · строки 88–93

```
90 Объявляет — bool bShouldUseLocalizedNumericInput = false;
91 Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedNumericInput"), bShouldUseLocalizedNumericInput, GEditorSettingsIni)
92 Возвращает bShouldUseLocalizedNumericInput
```

<a id="sym-1041384"></a>

## UInternationalizationSettingsModel::SetShouldUseLocalizedNumericInput

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 95 · function

```
void UInternationalizationSettingsModel::SetShouldUseLocalizedNumericInput(const bool Value)
```

AST · строки 95–99

```
97 Вызывает GConfig->SetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedNumericInput"), Value, GEditorSettingsIni)
98 Вызывает GConfig->Flush(false, GEditorSettingsIni)
```

<a id="sym-1041385"></a>

## UInternationalizationSettingsModel::ShouldUseLocalizedPropertyNames

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 101 · function

```
bool UInternationalizationSettingsModel::ShouldUseLocalizedPropertyNames() const
```

AST · строки 101–106

```
103 Объявляет — bool bShouldUseLocalizedPropertyNames = false;
104 Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedPropertyNames"), bShouldUseLocalizedPropertyNames, GEditorSettingsIni)
105 Возвращает bShouldUseLocalizedPropertyNames
```

<a id="sym-1041386"></a>

## UInternationalizationSettingsModel::SetShouldUseLocalizedPropertyNames

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 108 · function

```
void UInternationalizationSettingsModel::SetShouldUseLocalizedPropertyNames(const bool Value)
```

AST · строки 108–112

```
110 Вызывает GConfig->SetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedPropertyNames"), Value, GEditorSettingsIni)
111 Вызывает GConfig->Flush(false, GEditorSettingsIni)
```

<a id="sym-1041387"></a>

## UInternationalizationSettingsModel::ShouldUseLocalizedNodeAndPinNames

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 114 · function

```
bool UInternationalizationSettingsModel::ShouldUseLocalizedNodeAndPinNames() const
```

AST · строки 114–119

```
116 Объявляет — bool bShouldUseLocalizedNodeAndPinNames = false;
117 Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedNodeAndPinNames"), bShouldUseLocalizedNodeAndPinNames, GEditorSettingsIni)
118 Возвращает bShouldUseLocalizedNodeAndPinNames
```

<a id="sym-1041388"></a>

## UInternationalizationSettingsModel::SetShouldUseLocalizedNodeAndPinNames

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 121 · function

```
void UInternationalizationSettingsModel::SetShouldUseLocalizedNodeAndPinNames(const bool Value)
```

AST · строки 121–125

```
123 Вызывает GConfig->SetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedNodeAndPinNames"), Value, GEditorSettingsIni)
124 Вызывает GConfig->Flush(false, GEditorSettingsIni)
```

<a id="sym-1041389"></a>

## UInternationalizationSettingsModel::GetTimezoneValue

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModel.cpp, строка 127 · function

```
int32 UInternationalizationSettingsModel::GetTimezoneValue() const
```

AST · строки 127–284

```
129 Выбор ветви — switch (DisplayTimezone)
131   Ветка ETimezoneSetting::InternationalDateLineWest
132     Возвращает -1200
133   Ветка ETimezoneSetting::CoordinatedUniversalTimeNeg11
134   Ветка ETimezoneSetting::Samoa
135     Возвращает -1100
136   Ветка ETimezoneSetting::Hawaii
137     Возвращает -1000
138   Ветка ETimezoneSetting::Alaska
139     Возвращает -900
140   Ветка ETimezoneSetting::PacificTime_USCAN
141   Ветка ETimezoneSetting::BajaCalifornia
142     Возвращает -800
143   Ветка ETimezoneSetting::MountainTime_USCAN
144   Ветка ETimezoneSetting::Chihuahua_LaPaz_Mazatlan
145   Ветка ETimezoneSetting::Arizona
146     Возвращает -700
147   Ветка ETimezoneSetting::Saskatchewan
148   Ветка ETimezoneSetting::CentralAmerica
149   Ветка ETimezoneSetting::CentralTime_USCAN
150   Ветка ETimezoneSetting::Guadalajara_MexicoCity_Monterrey
151     Возвращает -600
152   Ветка ETimezoneSetting::EasternTime_USCAN
153   Ветка ETimezoneSetting::Bogota_Lima_Quito
154   Ветка ETimezoneSetting::Indiana_US
155     Возвращает -500
156   Ветка ETimezoneSetting::Caracas
157     Возвращает -430
158   Ветка ETimezoneSetting::AtlanticTime_Canada
159   Ветка ETimezoneSetting::Cuiaba
160   Ветка ETimezoneSetting::Santiago
161   Ветка ETimezoneSetting::Georgetown_LaPaz_Manaus_SanJuan
162   Ветка ETimezoneSetting::Asuncion
163     Возвращает -400
164   Ветка ETimezoneSetting::Newfoundland
165     Возвращает -330
166   Ветка ETimezoneSetting::Brasilia
167   Ветка ETimezoneSetting::Greenland
168   Ветка ETimezoneSetting::Montevideo
169   Ветка ETimezoneSetting::Cayenne_Fortaleza
170   Ветка ETimezoneSetting::BuenosAires
171     Возвращает -300
172   Ветка ETimezoneSetting::MidAtlantic
173   Ветка ETimezoneSetting::CoordinatedUniversalTimeNeg02
174     Возвращает -200
175   Ветка ETimezoneSetting::Azores
176   Ветка ETimezoneSetting::CaboVerdeIs
177     Возвращает -100
178   Ветка ETimezoneSetting::Dublin_Edinburgh_Lisbon_London
179   Ветка ETimezoneSetting::Monrovia_Reykjavik
180   Ветка ETimezoneSetting::Casablanca
181   Ветка ETimezoneSetting::UTC
182     Возвращает 0
183   Ветка ETimezoneSetting::Belgrade_Bratislava_Budapest_Ljubljana_Prague
184   Ветка ETimezoneSetting::Sarajevo_Skopje_Warsaw_Zagreb
185   Ветка ETimezoneSetting::Brussels_Copenhagen_Madrid_Paris
186   Ветка ETimezoneSetting::WestCentralAfrica
187   Ветка ETimezoneSetting::Amsterdam_Berlin_Bern_Rome_Stockholm_Vienna
188   Ветка ETimezoneSetting::Windhoek
189     Возвращает 100
190   Ветка ETimezoneSetting::Minsk
191   Ветка ETimezoneSetting::Cairo
192   Ветка ETimezoneSetting::Helsinki_Kyiv_Riga_Sofia_Tallinn_Vilnius
193   Ветка ETimezoneSetting::Athens_Bucharest
194   Ветка ETimezoneSetting::Jerusalem
195   Ветка ETimezoneSetting::Amman
196   Ветка ETimezoneSetting::Beirut
197   Ветка ETimezoneSetting::Harare_Pretoria
198   Ветка ETimezoneSetting::Damascus
199   Ветка ETimezoneSetting::Istanbul
200   Ветка ETimezoneSetting::Kaliningrad
201     Возвращает 200
202   Ветка ETimezoneSetting::Moscow_StPetersburg_Volgograd
203   Ветка ETimezoneSetting::Kuwait_Riyadh
204   Ветка ETimezoneSetting::Baghdad
205   Ветка ETimezoneSetting::Nairobi
206     Возвращает 300
207   Ветка ETimezoneSetting::Tehran
208     Возвращает 330
209   Ветка ETimezoneSetting::AbuDhabi_Muscat
210   Ветка ETimezoneSetting::Baku
211   Ветка ETimezoneSetting::Yerevan
212   Ветка ETimezoneSetting::Tbilisi
213   Ветка ETimezoneSetting::PortLouis
214     Возвращает 400
215   Ветка ETimezoneSetting::Kabul
216     Возвращает 430
217   Ветка ETimezoneSetting::Ekaterinburg
218   Ветка ETimezoneSetting::Tashkent
219   Ветка ETimezoneSetting::Islamabad_Karachi
220     Возвращает 500
221   Ветка ETimezoneSetting::Chennai_Kolkata_Mumbai_NewDelhi
222   Ветка ETimezoneSetting::SriJayawardenepura
223     Возвращает 530
224   Ветка ETimezoneSetting::Kathmandu
225     Возвращает 545
226   Ветка ETimezoneSetting::Astana
227   Ветка ETimezoneSetting::Dhaka
228     Возвращает 600
229   Ветка ETimezoneSetting::Yangon_Rangoon
230     Возвращает 630
231   Ветка ETimezoneSetting::Krasnoyarsk
232   Ветка ETimezoneSetting::Novosibirsk
233   Ветка ETimezoneSetting::Bangkok_Hanoi_Jakarta
234     Возвращает 700
235   Ветка ETimezoneSetting::Irkutsk
236   Ветка ETimezoneSetting::Beijing_Chongqing_HongKong_Urumqi
237   Ветка ETimezoneSetting::KualaLumpur_Singapore
238   Ветка ETimezoneSetting::Taipei
239   Ветка ETimezoneSetting::Perth
240   Ветка ETimezoneSetting::Ulaanbaatar
241     Возвращает 800
242   Ветка ETimezoneSetting::Yakutsk
243   Ветка ETimezoneSetting::Seoul
244   Ветка ETimezoneSetting::Osaka_Sapporo_Tokyo
245     Возвращает 900
246   Ветка ETimezoneSetting::Darwin
247   Ветка ETimezoneSetting::Adelaide
248     Возвращает 930
249   Ветка ETimezoneSetting::Vladivostok
250   Ветка ETimezoneSetting::Canberra_Melbourne_Sydney
251   Ветка ETimezoneSetting::Brisbane
252   Ветка ETimezoneSetting::Hobart
253   Ветка ETimezoneSetting::Guam_PortMoresby
254     Возвращает 1000
255   Ветка ETimezoneSetting::Magadan
256   Ветка ETimezoneSetting::SolomonIs_NewCaledonia
257     Возвращает 1100
258   Ветка ETimezoneSetting::Fiji
259   Ветка ETimezoneSetting::Auckland_Wellington
260   Ветка ETimezoneSetting::CoordinatedUniversalTime12
261     Возвращает 1200
262   Ветка ETimezoneSetting::Nukualofa
263     Возвращает 1300
264   Ветка ETimezoneSetting::LocalTime
267     Объявляет — const FDateTime LocalNow = FDateTime::Now();
268     Объявляет — const FDateTime UTCNow = FDateTime::UtcNow();
270     Объявляет — const FTimespan Difference = LocalNow - UTCNow;
272     Объявляет — const int32 MinutesDifference = FMath::RoundToInt(Difference.GetTotalMinutes());
274     Объявляет — const int32 Hours = MinutesDifference / 60;
275     Объявляет — const int32 Minutes = MinutesDifference % 60;
277     Объявляет — const int32 Timezone = (Hours * 100) + Minutes;
278     Возвращает Timezone
281   Ветка default
282     Возвращает 0
```

<a id="sym-1041390"></a>

## FInternationalizationSettingsModelDetails::MakeInstance

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 47 · function

```
TSharedRef<IDetailCustomization> FInternationalizationSettingsModelDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FInternationalizationSettingsModelDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает MakeShareable(new FInternationalizationSettingsModelDetails)
```

<a id="sym-1041391"></a>

## __anonaadd1daa0111::FLocalizedCulturesFlyweight::FLocalizedCulturesFlyweight

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 59 · function

```
__anonaadd1daa0111::FLocalizedCulturesFlyweight::FLocalizedCulturesFlyweight()
```

AST · строки 59–71

```
61 Объявляет — constexpr bool bIncludeDerivedCultures = false;
64 Объявляет — const TArray<FString> LocalizedCultureNames = FTextLocalizationManager::Get().GetLocalizedCultureNames(ELocalizationLoadFlags::Editor);
65 Записывает в LocalizedCulturesForEditor значение FInternationalization::Get().GetAvailableCultures(LocalizedCultureNames, bIncludeDerivedCultures)
68 Объявляет — const TArray<FString> LocalizedCultureNames = FTextLocalizationManager::Get().GetLocalizedCultureNames(ELocalizationLoadFlags::Game);
69 Записывает в LocalizedCulturesForGame значение FInternationalization::Get().GetAvailableCultures(LocalizedCultureNames, bIncludeDerivedCultures)
```

<a id="sym-1041392"></a>

## __anonaadd1daa0111::SEditorLanguageComboButton::SLATE_BEGIN_ARGS

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 76 · function

```
__anonaadd1daa0111::SEditorLanguageComboButton::SLATE_BEGIN_ARGS(SEditorLanguageComboButton)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1041393"></a>

## __anonaadd1daa0111::SEditorLanguageComboButton::Construct

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 80 · function

```
void __anonaadd1daa0111::SEditorLanguageComboButton::Construct(const FArguments & InArgs,const TWeakObjectPtr<UInternationalizationSettingsModel> & InSettingsModel,const TSharedRef<FLocalizedCulturesFlyweight> & InLocalizedCulturesFlyweight)
```

AST · строки 80–95

```
82 Записывает в SettingsModel значение InSettingsModel
83 Записывает в LocalizedCulturesFlyweight значение InLocalizedCulturesFlyweight
85 Операция — ChildSlot [ SNew(SCulturePickerCombo) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .SelectedCulture(this, &SEditorLanguageComboButton::GetSelectedCulture) .OnSelectionChanged(this, &SEditorLanguageComboButton::OnSelectionChanged) .IsCulturePickable(this, &SEditorLanguageComboButton::IsCulturePickable) .DisplayNameFormat(SCulturePicker::ECultureDisplayFormat::ActiveAndNativeCultureDisplayName) .ViewMode(SCulturePicker::ECulturesViewMode::Flat) ]
```

<a id="sym-1041394"></a>

## __anonaadd1daa0111::SEditorLanguageComboButton::GetSelectedCulture

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 102 · function

```
FCulturePtr __anonaadd1daa0111::SEditorLanguageComboButton::GetSelectedCulture() const
```

AST · строки 102–105

```
104 Возвращает FInternationalization::Get().GetCurrentLanguage()
```

<a id="sym-1041395"></a>

## __anonaadd1daa0111::SEditorLanguageComboButton::OnSelectionChanged

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 107 · function

```
void __anonaadd1daa0111::SEditorLanguageComboButton::OnSelectionChanged(FCulturePtr SelectedCulture,ESelectInfo::Type SelectInfo)
```

AST · строки 107–129

```
109 Если (SettingsModel.IsValid())
111   Вызывает SettingsModel->SetEditorLanguage(SelectedCulture.IsValid() ? SelectedCulture->GetName() : TEXT(""))
112   Если (SelectedCulture.IsValid())
114     Объявляет — FInternationalization& I18N = FInternationalization::Get();
115     Вызывает I18N.SetCurrentLanguage(SelectedCulture->GetName())
118     Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
120       Объявляет — UClass* CurrentClass = *ClassIt;
122       Если (UEdGraphSchema* Schema = Cast<UEdGraphSchema>(CurrentClass->GetDefaultObject()))
124         Вызывает Schema->ForceVisualizationCacheClear()
```

<a id="sym-1041396"></a>

## __anonaadd1daa0111::SEditorLanguageComboButton::IsCulturePickable

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 131 · function

```
bool __anonaadd1daa0111::SEditorLanguageComboButton::IsCulturePickable(FCulturePtr Culture)
```

AST · строки 131–142

```
133 Объявляет — TArray<FString> CultureNames = Culture->GetPrioritizedParentCultureNames();
134 Перебор — for (const FString& CultureName : CultureNames)
136   Если (LocalizedCulturesFlyweight->LocalizedCulturesForEditor.Contains(Culture))
138     Возвращает true
141 Возвращает false
```

<a id="sym-1041397"></a>

## __anonaadd1daa0111::SEditorLocaleComboButton::SLATE_BEGIN_ARGS

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 147 · function

```
__anonaadd1daa0111::SEditorLocaleComboButton::SLATE_BEGIN_ARGS(SEditorLocaleComboButton)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1041398"></a>

## __anonaadd1daa0111::SEditorLocaleComboButton::Construct

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 151 · function

```
void __anonaadd1daa0111::SEditorLocaleComboButton::Construct(const FArguments & InArgs,const TWeakObjectPtr<UInternationalizationSettingsModel> & InSettingsModel,const TSharedRef<FLocalizedCulturesFlyweight> & InLocalizedCulturesFlyweight)
```

AST · строки 151–164

```
153 Записывает в SettingsModel значение InSettingsModel
154 Записывает в LocalizedCulturesFlyweight значение InLocalizedCulturesFlyweight
156 Операция — ChildSlot [ SNew(SCulturePickerCombo) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .SelectedCulture(this, &SEditorLocaleComboButton::GetSelectedCulture) .OnSelectionChanged(this, &SEditorLocaleComboButton::OnSelectionChanged) .DisplayNameFormat(SCulturePicker::ECultureDisplayFormat::ActiveAndNativeCultureDisplayName) ]
```

<a id="sym-1041399"></a>

## __anonaadd1daa0111::SEditorLocaleComboButton::GetSelectedCulture

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 171 · function

```
FCulturePtr __anonaadd1daa0111::SEditorLocaleComboButton::GetSelectedCulture() const
```

AST · строки 171–174

```
173 Возвращает FInternationalization::Get().GetCurrentLocale()
```

<a id="sym-1041400"></a>

## __anonaadd1daa0111::SEditorLocaleComboButton::OnSelectionChanged

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 176 · function

```
void __anonaadd1daa0111::SEditorLocaleComboButton::OnSelectionChanged(FCulturePtr SelectedCulture,ESelectInfo::Type SelectInfo)
```

AST · строки 176–198

```
178 Если (SettingsModel.IsValid())
180   Вызывает SettingsModel->SetEditorLocale(SelectedCulture.IsValid() ? SelectedCulture->GetName() : TEXT(""))
181   Если (SelectedCulture.IsValid())
183     Объявляет — FInternationalization& I18N = FInternationalization::Get();
184     Вызывает I18N.SetCurrentLocale(SelectedCulture->GetName())
187     Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
189       Объявляет — UClass* CurrentClass = *ClassIt;
191       Если (UEdGraphSchema* Schema = Cast<UEdGraphSchema>(CurrentClass->GetDefaultObject()))
193         Вызывает Schema->ForceVisualizationCacheClear()
```

<a id="sym-1041401"></a>

## __anonaadd1daa0111::SPreviewGameLanguageComboButton::SLATE_BEGIN_ARGS

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 203 · function

```
__anonaadd1daa0111::SPreviewGameLanguageComboButton::SLATE_BEGIN_ARGS(SPreviewGameLanguageComboButton)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1041402"></a>

## __anonaadd1daa0111::SPreviewGameLanguageComboButton::Construct

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 207 · function

```
void __anonaadd1daa0111::SPreviewGameLanguageComboButton::Construct(const FArguments & InArgs,const TWeakObjectPtr<UInternationalizationSettingsModel> & InSettingsModel,const TSharedRef<FLocalizedCulturesFlyweight> & InLocalizedCulturesFlyweight)
```

AST · строки 207–223

```
209 Записывает в SettingsModel значение InSettingsModel
210 Записывает в LocalizedCulturesFlyweight значение InLocalizedCulturesFlyweight
212 Операция — ChildSlot [ SNew(SCulturePickerCombo) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .SelectedCulture(this, &SPreviewGameLanguageComboButton::GetSelectedCulture) .OnSelectionChanged(this, &SPreviewGameLanguageComboButton::OnSelectionChanged) .IsCulturePickable(this, &SPreviewGameLanguageComboButton::IsCulturePickable) .DisplayNameFormat(SCulturePicker::ECultureDisplayFormat::ActiveAndNativeCultureDisplayName) .ViewMode(SCulturePicker::ECulturesViewMode::Flat) .CanSelectNone(true) ]
```

<a id="sym-1041403"></a>

## __anonaadd1daa0111::SPreviewGameLanguageComboButton::GetSelectedCulture

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 230 · function

```
FCulturePtr __anonaadd1daa0111::SPreviewGameLanguageComboButton::GetSelectedCulture() const
```

AST · строки 230–245

```
232 Объявляет — FString PreviewGameLanguage;
233 Если (SettingsModel.IsValid())
235   Вызывает SettingsModel->GetPreviewGameLanguage(PreviewGameLanguage)
238 Объявляет — FCulturePtr Culture;
239 Если (!PreviewGameLanguage.IsEmpty())
241   Записывает в Culture значение FInternationalization::Get().GetCulture(PreviewGameLanguage)
244 Возвращает Culture
```

<a id="sym-1041404"></a>

## __anonaadd1daa0111::SPreviewGameLanguageComboButton::OnSelectionChanged

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 247 · function

```
void __anonaadd1daa0111::SPreviewGameLanguageComboButton::OnSelectionChanged(FCulturePtr SelectedCulture,ESelectInfo::Type SelectInfo)
```

AST · строки 247–259

```
249 Если (SettingsModel.IsValid())
251   Вызывает SettingsModel->SetPreviewGameLanguage(SelectedCulture.IsValid() ? SelectedCulture->GetName() : TEXT(""))
253   Если (FTextLocalizationManager::Get().ShouldGameLocalizationPreviewAutoEnable() || FTextLocalizationManager::Get().IsGameLocalizationPreviewEnabled())
256     Вызывает FTextLocalizationManager::Get().EnableGameLocalizationPreview()
```

<a id="sym-1041405"></a>

## __anonaadd1daa0111::SPreviewGameLanguageComboButton::IsCulturePickable

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 261 · function

```
bool __anonaadd1daa0111::SPreviewGameLanguageComboButton::IsCulturePickable(FCulturePtr Culture)
```

AST · строки 261–272

```
263 Объявляет — TArray<FString> CultureNames = Culture->GetPrioritizedParentCultureNames();
264 Перебор — for (const FString& CultureName : CultureNames)
266   Если (LocalizedCulturesFlyweight->LocalizedCulturesForGame.Contains(Culture))
268     Возвращает true
271 Возвращает false
```

<a id="sym-1041406"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 276 · function

```
void FInternationalizationSettingsModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 276–436

```
278 Объявляет — const TWeakObjectPtr<UInternationalizationSettingsModel> SettingsModel = [&]() { TArray< TWeakObjectPtr<UObject> > ObjectsBeingCustomized; DetailLayout.GetObjectsBeingCustomized(ObjectsBeingCustomized); check(ObjectsBeingCustomized.Num() == 1); return Cast<UInternationalizationSettingsModel>(ObjectsBeingCustomized.Top().Get()); }();
286 Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailLayout.EditCategory("Internationalization", LOCTEXT("InternationalizationCategory", "Internationalization"));
288 Объявляет — const TSharedRef<FLocalizedCulturesFlyweight> LocalizedCulturesFlyweight = MakeShareable(new FLocalizedCulturesFlyweight());
291 Объявляет — const FText EditorLanguageSettingDisplayName = LOCTEXT("EditorLanguageSettingDisplayName", "Editor Language");
292 Объявляет — const FText EditorLanguageSettingToolTip = LOCTEXT("EditorLanguageSettingToolTip", "The language that the Editor should use for localization (the display language).");
293 Операция — DetailCategoryBuilder.AddCustomRow(EditorLanguageSettingDisplayName) .NameContent() [ SNew(STextBlock) .Text(EditorLanguageSettingDisplayName) .ToolTipText(EditorLanguageSettingToolTip) .Font(DetailLayout.GetDetailFont()) ] .ValueContent() [ SNew(SEditorLanguageComboButton, SettingsModel, LocalizedCulturesFlyweight) ]
307 Объявляет — const FText EditorLocaleSettingDisplayName = LOCTEXT("EditorLocaleSettingDisplayName", "Editor Locale");
308 Объявляет — const FText EditorLocaleSettingToolTip = LOCTEXT("EditorLocaleSettingToolTip", "The locale that the Editor should use for internationalization (numbers, dates, times, etc).");
309 Операция — DetailCategoryBuilder.AddCustomRow(EditorLocaleSettingDisplayName) .NameContent() [ SNew(STextBlock) .Text(EditorLocaleSettingDisplayName) .ToolTipText(EditorLocaleSettingToolTip) .Font(DetailLayout.GetDetailFont()) ] .ValueContent() [ SNew(SEditorLocaleComboButton, SettingsModel, LocalizedCulturesFlyweight) ]
323 Объявляет — const FText PreviewGameLanguageSettingDisplayName = LOCTEXT("PreviewGameLanguageSettingDisplayName", "Preview Game Language");
324 Объявляет — const FText PreviewGameLanguageSettingToolTip = LOCTEXT("PreviewGameLanguageSettingToolTip", "The language to preview game localization in");
325 Операция — DetailCategoryBuilder.AddCustomRow(PreviewGameLanguageSettingDisplayName) .NameContent() [ SNew(STextBlock) .Text(PreviewGameLanguageSettingDisplayName) .ToolTipText(PreviewGameLanguageSettingToolTip) .Font(DetailLayout.GetDetailFont()) ] .ValueContent() [ SNew(SPreviewGameLanguageComboButton, SettingsModel, LocalizedCulturesFlyweight) ]
339 Объявляет — const FText NumericInputSettingDisplayName = LOCTEXT("LocalizedNumericInputLabel", "Use Localized Numeric Input");
340 Объявляет — const FText NumericInputSettingToolTip = LOCTEXT("LocalizedNumericInputTooltip", "Allow numbers to be displayed and modified in the format for the current locale, rather than in the language agnostic format.");
341 Операция — DetailCategoryBuilder.AddCustomRow(NumericInputSettingDisplayName) .NameContent() [ SNew(STextBlock) .Text(NumericInputSettingDisplayName) .ToolTipText(NumericInputSettingToolTip) .Font(DetailLayout.GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(300.0f) [ SNew(SCheckBox) .IsChecked_Lambda([=]() { return SettingsModel.IsValid() && SettingsModel->ShouldUseLocalizedNumericInput() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .ToolTipText(NumericInputSettingToolTip) .OnCheckStateChanged_Lambda([=](ECheckBoxState State) { if (SettingsModel.IsValid()) { SettingsModel->SetShouldUseLocalizedNumericInput(State == ECheckBoxState::Checked); } }) ]
368 Объявляет — const FText PropertyNamesSettingDisplayName = LOCTEXT("LocalizedEditorPropertyNamesLabel", "Use Localized Property Names");
369 Объявляет — const FText PropertyNamesSettingToolTip = LOCTEXT("LocalizedEditorPropertyNamesTooltip", "Toggle showing localized property names.");
370 Операция — DetailCategoryBuilder.AddCustomRow(PropertyNamesSettingDisplayName) .NameContent() [ SNew(STextBlock) .Text(PropertyNamesSettingDisplayName) .ToolTipText(PropertyNamesSettingToolTip) .Font(DetailLayout.GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(300.0f) [ SNew(SCheckBox) .IsChecked_Lambda([=]() { return SettingsModel.IsValid() && SettingsModel->ShouldUseLocalizedPropertyNames() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .ToolTipText(PropertyNamesSettingToolTip) .OnCheckStateChanged_Lambda([=](ECheckBoxState State) { if (SettingsModel.IsValid()) { SettingsModel->SetShouldUseLocalizedPropertyNames(State == ECheckBoxState::Checked); FTextLocalizationManager::Get().RefreshResources(); } }) ]
398 Объявляет — const FText NodeAndPinNamesSettingDisplayName = LOCTEXT("LocalizedGraphEditorNodeAndPinNamesLabel", "Use Localized Graph Editor Node and Pin Names");
399 Объявляет — const FText NodeAndPinNamesSettingToolTip = LOCTEXT("LocalizedGraphEditorNodeAndPinNamesTooltip", "Toggle localized node and pin names in all graph editors.");
400 Операция — DetailCategoryBuilder.AddCustomRow(NodeAndPinNamesSettingDisplayName) .NameContent() [ SNew(STextBlock) .Text(NodeAndPinNamesSettingDisplayName) .ToolTipText(NodeAndPinNamesSettingToolTip) .Font(DetailLayout.GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(300.0f) [ SNew(SCheckBox) .IsChecked_Lambda([=]() { return SettingsModel.IsValid() && SettingsModel->ShouldUseLocalizedNodeAndPinNames() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .ToolTipText(NodeAndPinNamesSettingToolTip) .OnCheckStateChanged_Lambda([=](ECheckBoxState State) { if (SettingsModel.IsValid()) { SettingsModel->SetShouldUseLocalizedNodeAndPinNames(State == ECheckBoxState::Checked); // Find all Schemas and force a visualization cache clear for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt) { UClass* CurrentClass = *ClassIt; if (UEdGraphSchema* Schema = Cast<UEdGraphSchema>(CurrentClass->GetDefaultObject())) { Schema->ForceVisualizationCacheClear(); } } } }) ]
```

<a id="sym-1041407"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0202

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 279 · function

```
FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0202()
```

Лямбда AST · строки 279–284

```
278 Захват лямбды — [&]
280 Объявляет — TArray< TWeakObjectPtr<UObject> > ObjectsBeingCustomized;
281 Вызывает DetailLayout.GetObjectsBeingCustomized(ObjectsBeingCustomized)
282 Вызывает check(ObjectsBeingCustomized.Num() == 1)
283 Возвращает Cast<UInternationalizationSettingsModel>(ObjectsBeingCustomized.Top().Get())
```

<a id="sym-1041408"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0302

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 354 · function

```
FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0302()
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [=]
355 Возвращает SettingsModel.IsValid() && SettingsModel->ShouldUseLocalizedNumericInput() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1041409"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0402

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 359 · function

```
FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0402(ECheckBoxState State)
```

Лямбда AST · строки 359–364

```
358 Захват лямбды — [=]
360 Если (SettingsModel.IsValid())
362   Вызывает SettingsModel->SetShouldUseLocalizedNumericInput(State == ECheckBoxState::Checked)
```

<a id="sym-1041410"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0502

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 383 · function

```
FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0502()
```

Лямбда AST · строки 383–385

```
382 Захват лямбды — [=]
384 Возвращает SettingsModel.IsValid() && SettingsModel->ShouldUseLocalizedPropertyNames() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1041411"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0602

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 388 · function

```
FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0602(ECheckBoxState State)
```

Лямбда AST · строки 388–394

```
387 Захват лямбды — [=]
389 Если (SettingsModel.IsValid())
391   Вызывает SettingsModel->SetShouldUseLocalizedPropertyNames(State == ECheckBoxState::Checked)
392   Вызывает FTextLocalizationManager::Get().RefreshResources()
```

<a id="sym-1041412"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0702

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 413 · function

```
FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0702()
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [=]
414 Возвращает SettingsModel.IsValid() && SettingsModel->ShouldUseLocalizedNodeAndPinNames() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1041413"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0802

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModelDetails.cpp, строка 418 · function

```
FInternationalizationSettingsModelDetails::CustomizeDetails::__anonaadd1daa0802(ECheckBoxState State)
```

Лямбда AST · строки 418–434

```
417 Захват лямбды — [=]
419 Если (SettingsModel.IsValid())
421   Вызывает SettingsModel->SetShouldUseLocalizedNodeAndPinNames(State == ECheckBoxState::Checked)
424   Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
426     Объявляет — UClass* CurrentClass = *ClassIt;
428     Если (UEdGraphSchema* Schema = Cast<UEdGraphSchema>(CurrentClass->GetDefaultObject()))
430       Вызывает Schema->ForceVisualizationCacheClear()
```

<a id="sym-1041414"></a>

## FInternationalizationSettingsModule::StartupModule

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModule.cpp, строка 15 · prototype

```
void FInternationalizationSettingsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1041415"></a>

## FInternationalizationSettingsModule::ShutdownModule

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModule.cpp, строка 16 · prototype

```
void FInternationalizationSettingsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041417)

<a id="sym-1041416"></a>

## IMPLEMENT_MODULE

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModule.cpp, строка 19 · function

```
IMPLEMENT_MODULE(FInternationalizationSettingsModule,InternationalizationSettings)
```

Границы Ctags · строки 19–26

```
23 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
24 Вызывает PropertyModule.RegisterCustomClassLayout("InternationalizationSettingsModel", FOnGetDetailCustomizationInstance::CreateStatic(&FInternationalizationSettingsModelDetails::MakeInstance))
25 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("UserGeneratedContentLocalizationDescriptor", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FUserGeneratedContentLocalizationDescriptorDetails::MakeInstance))
```

<a id="sym-1041417"></a>

## FInternationalizationSettingsModule::ShutdownModule

Source/Editor/InternationalizationSettings/Private/InternationalizationSettingsModule.cpp, строка 28 · function

```
void FInternationalizationSettingsModule::ShutdownModule()
```

AST · строки 28–36

```
30 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
32   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
33   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("InternationalizationSettingsModel")
34   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("UserGeneratedContentLocalizationDescriptor")
```

<a id="sym-1041418"></a>

## UE::Internationalization::Private::GetCultureDisplayName

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 32 · function

```
FString UE::Internationalization::Private::GetCultureDisplayName(const FCultureRef & Culture,SCulturePicker::ECultureDisplayFormat DisplayNameFormat,const bool bIsRootItem)
```

AST · строки 32–63

```
34 Объявляет — const FString DisplayName = Culture->GetDisplayName();
35 Если (DisplayNameFormat == SCulturePicker::ECultureDisplayFormat::ActiveCultureDisplayName)
37   Возвращает DisplayName
40 Объявляет — const FString NativeName = Culture->GetNativeName();
41 Если (DisplayNameFormat == SCulturePicker::ECultureDisplayFormat::NativeCultureDisplayName)
43   Возвращает NativeName
46 Если (DisplayNameFormat == SCulturePicker::ECultureDisplayFormat::ActiveAndNativeCultureDisplayName)
49   Возвращает (bIsRootItem && !NativeName.Equals(DisplayName, ESearchCase::CaseSensitive)) ? FString::Printf(TEXT("%s [%s]"), *DisplayName, *NativeName) : DisplayName
54 Если (DisplayNameFormat == SCulturePicker::ECultureDisplayFormat::NativeAndActiveCultureDisplayName)
57   Возвращает (bIsRootItem && !NativeName.Equals(DisplayName, ESearchCase::CaseSensitive)) ? FString::Printf(TEXT("%s [%s]"), *NativeName, *DisplayName) : NativeName
62 Возвращает DisplayName
```

<a id="sym-1041419"></a>

## SCulturePicker::Construct

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 67 · function

```
void SCulturePicker::Construct(const FArguments & InArgs)
```

AST · строки 67–109

```
69 Записывает в OnCultureSelectionChanged значение InArgs._OnSelectionChanged
70 Записывает в IsCulturePickable значение InArgs._IsCulturePickable
71 Записывает в DisplayNameFormat значение InArgs._DisplayNameFormat
72 Записывает в ViewMode значение InArgs._ViewMode
73 Записывает в CanSelectNone значение InArgs._CanSelectNone
75 Вызывает BuildStockEntries()
76 Вызывает RebuildEntries()
78 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .HintText( LOCTEXT("SearchHintText", "Name/Abbreviation") ) .OnTextChanged(this, &SCulturePicker::OnFilterStringChanged) .DelayChangeNotificationsWhileTyping(true) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(TreeView, STreeView<TSharedPtr<FCultureEntry>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&RootEntries) .OnGenerateRow(this, &SCulturePicker::OnGenerateRow) .OnGetChildren(this, &SCulturePicker::OnGetChildren) .OnSelectionChanged(this, &SCulturePicker::OnSelectionChanged) ] ]
102 Если (TSharedPtr<FCultureEntry> InitialSelection = FindEntryForCulture(InArgs._InitialSelection))
104   Объявляет — TGuardValue<bool> SuppressSelectionGuard(SuppressSelectionCallback, true);
105   Вызывает TreeView->SetSelection(InitialSelection)
108 Вызывает AutoExpandEntries()
```

<a id="sym-1041420"></a>

## SCulturePicker::RequestTreeRefresh

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 111 · function

```
void SCulturePicker::RequestTreeRefresh()
```

AST · строки 111–119

```
113 Вызывает RebuildEntries()
114 Если (TreeView.IsValid())
116   Вызывает TreeView->RequestTreeRefresh()
118 Вызывает AutoExpandEntries()
```

<a id="sym-1041421"></a>

## SCulturePicker::FindEntryForCulture

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 121 · function

```
TSharedPtr<FCultureEntry> SCulturePicker::FindEntryForCulture(FCulturePtr Culture) const
```

Возвращает результат FindEntryForCultureImpl с аргументами Culture, RootEntries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FindEntryForCultureImpl(Culture, RootEntries)
```

<a id="sym-1041422"></a>

## SCulturePicker::FindEntryForCultureImpl

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 126 · function

```
TSharedPtr<FCultureEntry> SCulturePicker::FindEntryForCultureImpl(FCulturePtr Culture,const TArray<TSharedPtr<FCultureEntry>> & Entries) const
```

AST · строки 126–140

```
128 Перебор — for (const TSharedPtr<FCultureEntry>& Entry : Entries)
130   Если (Entry->Culture == Culture)
132     Возвращает Entry
134   Если (TSharedPtr<FCultureEntry> ChildEntry = FindEntryForCultureImpl(Culture, Entry->Children))
136     Возвращает ChildEntry
139 Возвращает nullptr
```

<a id="sym-1041423"></a>

## SCulturePicker::AutoExpandEntries

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 142 · function

```
void SCulturePicker::AutoExpandEntries()
```

Возвращает результат AutoExpandEntriesImpl с аргументами RootEntries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает AutoExpandEntriesImpl(RootEntries)
```

<a id="sym-1041424"></a>

## SCulturePicker::AutoExpandEntriesImpl

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 147 · function

```
void SCulturePicker::AutoExpandEntriesImpl(const TArray<TSharedPtr<FCultureEntry>> & Entries)
```

AST · строки 147–165

```
149 Если (ViewMode == ECulturesViewMode::Hierarchical && TreeView)
151   Перебор — for (const TSharedPtr<FCultureEntry>& Entry : Entries)
153     Если (Entry->AutoExpand)
155       Вызывает TreeView->SetItemExpansion(Entry, true)
158       Если (!FilterString.IsEmpty())
160         Вызывает AutoExpandEntriesImpl(Entry->Children)
```

<a id="sym-1041425"></a>

## SCulturePicker::BuildStockEntries

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 167 · function

```
void SCulturePicker::BuildStockEntries()
```

AST · строки 167–245

```
169 Вызывает StockEntries.Empty()
171 Объявляет — TArray<FString> StockCultureNames;
172 Вызывает FInternationalization::Get().GetCultureNames(StockCultureNames)
174 Объявляет — TMap<FString, TSharedPtr<FCultureEntry>> TopLevelStockCultureEntries;
175 Объявляет — TMap<FString, TSharedPtr<FCultureEntry>> AllStockCultureEntries;
176 Вызывает AllStockCultureEntries.Reserve(StockCultureNames.Num())
178 Перебор — for (const FString& CultureName : StockCultureNames)
180   Объявляет — const FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
181   Если (Culture.IsValid())
183     Объявляет — TArray<FString> HierarchicalCultureNames = Culture->GetPrioritizedParentCultureNames();
184     Если (HierarchicalCultureNames.Num() == 0 || HierarchicalCultureNames[0] != CultureName)
186       Вызывает HierarchicalCultureNames.Remove(CultureName)
187       Вызывает HierarchicalCultureNames.Insert(CultureName, 0)
191     Объявляет — TSharedPtr<FCultureEntry> ParentCultureEntry;
192     Объявляет — const int32 TopLevelCultureIndex = HierarchicalCultureNames.Num() - 1;
193     Цикл — for (int32 CultureIndex = TopLevelCultureIndex; CultureIndex >= 0; --CultureIndex)
196       Объявляет — const FString HierarchicalCultureName = HierarchicalCultureNames[CultureIndex];
197       Объявляет — const FCulturePtr HierarchicalCulture = FInternationalization::Get().GetCulture(HierarchicalCultureName);
198       Если (!HierarchicalCulture.IsValid())
200         Переходит к следующей итерации — continue;
204       Объявляет — TSharedPtr<FCultureEntry>& StockCultureEntryRef = AllStockCultureEntries.FindOrAdd(HierarchicalCultureName);
205       Если (!StockCultureEntryRef.IsValid())
207         Записывает в StockCultureEntryRef значение MakeShareable(new FCultureEntry(HierarchicalCulture))
210         Если (ParentCultureEntry.IsValid())
212           Вызывает ParentCultureEntry->Children.Add(StockCultureEntryRef)
217       Если (CultureIndex == TopLevelCultureIndex)
219         Объявляет — TSharedPtr<FCultureEntry>& TopLevelStockCultureEntryRef = TopLevelStockCultureEntries.FindOrAdd(HierarchicalCultureName);
220         Если (!TopLevelStockCultureEntryRef.IsValid())
222           Записывает в TopLevelStockCultureEntryRef значение StockCultureEntryRef
226       Записывает в ParentCultureEntry значение StockCultureEntryRef
232 Вызывает StockEntries.Reserve(TopLevelStockCultureEntries.Num())
233 Перебор — for (const auto& CultureNameDataPair : TopLevelStockCultureEntries)
235   Вызывает StockEntries.Add(CultureNameDataPair.Value)
239 Вызывает StockEntries.Sort([this](const TSharedPtr<FCultureEntry>& LHS, const TSharedPtr<FCultureEntry>& RHS) -> bool { const FString LHSDisplayName = GetCultureDisplayName(LHS->Culture.ToSharedRef(), false); const FString RHSDisplayName = GetCultureDisplayName(RHS->Culture.ToSharedRef(), false); return FTextComparison::CompareTo(LHSDisplayName, RHSDisplayName) < 0; })
```

<a id="sym-1041426"></a>

## SCulturePicker::BuildStockEntries::__anonfd3cf3210102

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 240 · function

```
bool SCulturePicker::BuildStockEntries::__anonfd3cf3210102(const TSharedPtr<FCultureEntry>& LHS, const TSharedPtr<FCultureEntry>& RHS)
```

Лямбда AST · строки 240–244

```
239 Захват лямбды — [this]
241 Объявляет — const FString LHSDisplayName = GetCultureDisplayName(LHS->Culture.ToSharedRef(), false);
242 Объявляет — const FString RHSDisplayName = GetCultureDisplayName(RHS->Culture.ToSharedRef(), false);
243 Возвращает FTextComparison::CompareTo(LHSDisplayName, RHSDisplayName) < 0
```

<a id="sym-1041427"></a>

## SCulturePicker::RebuildEntries

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 247 · function

```
void SCulturePicker::RebuildEntries()
```

AST · строки 247–310

```
249 Вызывает RootEntries.Reset()
251 Если (CanSelectNone)
253   Вызывает RootEntries.Add(MakeShareable(new FCultureEntry(nullptr, true)))
256 Объявляет — TFunction<void (const TArray< TSharedPtr<FCultureEntry> >&, TArray< TSharedPtr<FCultureEntry> >&)> DeepCopyAndFilter = [&](const TArray< TSharedPtr<FCultureEntry> >& InEntries, TArray< TSharedPtr<FCultureEntry> >& OutEntries) { for (const TSharedPtr<FCultureEntry>& InEntry : InEntries) { // Set pickable flag. bool IsPickable = true; if (IsCulturePickable.IsBound()) { IsPickable = IsCulturePickable.Execute(InEntry->Culture); } TSharedRef<FCultureEntry> OutEntry = MakeShareable(new FCultureEntry(InEntry->Culture, IsPickable)); // Recurse to children. DeepCopyAndFilter(InEntry->Children, OutEntry->Children); bool IsFilteredOut = false; if (!FilterString.IsEmpty()) { const FString Name = OutEntry->Culture->GetName(); const FString DisplayName = OutEntry->Culture->GetDisplayName(); const FString NativeName = OutEntry->Culture->GetNativeName(); IsFilteredOut = !Name.Contains(FilterString) && !DisplayName.Contains(FilterString) && !NativeName.Contains(FilterString); } switch (ViewMode) { case ECulturesViewMode::Hierarchical: // If has children, must be added. If it is not filtered and it is pickable, should be added. if (OutEntry->Children.Num() != 0 || (!IsFilteredOut && IsPickable)) { OutEntry->AutoExpand = (!IsPickable || IsFilteredOut) && OutEntry->Children.Num() > 0; OutEntries.Add(OutEntry); } break; case ECulturesViewMode::Flat: // Add this entry only if it's valid, but always append its children (as they have already been validated) if (IsPickable && !IsFilteredOut) { OutEntries.Add(OutEntry); } OutEntries.Append(OutEntry->Children); OutEntry->Children.Reset(); break; default: checkf(false, TEXT("Unknown ECulturesViewMode!")); break; } } };
309 Вызывает DeepCopyAndFilter(StockEntries, RootEntries)
```

<a id="sym-1041428"></a>

## SCulturePicker::RebuildEntries::__anonfd3cf3210202

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 258 · function

```
SCulturePicker::RebuildEntries::__anonfd3cf3210202(const TArray< TSharedPtr<FCultureEntry> >& InEntries, TArray< TSharedPtr<FCultureEntry> >& OutEntries)
```

Лямбда AST · строки 258–308

```
257 Захват лямбды — [&]
259 Перебор — for (const TSharedPtr<FCultureEntry>& InEntry : InEntries)
262   Объявляет — bool IsPickable = true;
263   Если (IsCulturePickable.IsBound())
265     Записывает в IsPickable значение IsCulturePickable.Execute(InEntry->Culture)
268   Объявляет — TSharedRef<FCultureEntry> OutEntry = MakeShareable(new FCultureEntry(InEntry->Culture, IsPickable));
271   Вызывает DeepCopyAndFilter(InEntry->Children, OutEntry->Children)
273   Объявляет — bool IsFilteredOut = false;
274   Если (!FilterString.IsEmpty())
276     Объявляет — const FString Name = OutEntry->Culture->GetName();
277     Объявляет — const FString DisplayName = OutEntry->Culture->GetDisplayName();
278     Объявляет — const FString NativeName = OutEntry->Culture->GetNativeName();
279     Записывает в IsFilteredOut значение !Name.Contains(FilterString) && !DisplayName.Contains(FilterString) && !NativeName.Contains(FilterString)
282   Выбор ветви — switch (ViewMode)
284     Ветка ECulturesViewMode::Hierarchical
286       Если (OutEntry->Children.Num() != 0 || (!IsFilteredOut && IsPickable))
288         Записывает в OutEntry->AutoExpand значение (!IsPickable || IsFilteredOut) && OutEntry->Children.Num() > 0
289         Вызывает OutEntries.Add(OutEntry)
291       Выходит из ближайшего цикла или switch — break;
293     Ветка ECulturesViewMode::Flat
295       Если (IsPickable && !IsFilteredOut)
297         Вызывает OutEntries.Add(OutEntry)
299       Вызывает OutEntries.Append(OutEntry->Children)
300       Вызывает OutEntry->Children.Reset()
301       Выходит из ближайшего цикла или switch — break;
303     Ветка default
304       Вызывает checkf(false, TEXT("Unknown ECulturesViewMode!"))
305       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1041429"></a>

## SCulturePicker::OnFilterStringChanged

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 312 · function

```
void SCulturePicker::OnFilterStringChanged(const FText & InFilterString)
```

AST · строки 312–316

```
314 Записывает в FilterString значение InFilterString.ToString()
315 Вызывает RequestTreeRefresh()
```

<a id="sym-1041430"></a>

## SCulturePicker::OnGenerateRow

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 318 · function

```
TSharedRef<ITableRow> SCulturePicker::OnGenerateRow(TSharedPtr<FCultureEntry> Entry,const TSharedRef<STableViewBase> & Table)
```

AST · строки 318–336

```
320 Возвращает SNew(STableRow< TSharedPtr<FCultureEntry> >, Table) [ SNew(STextBlock) .Text(Entry->Culture.IsValid() ? FText::FromString(GetCultureDisplayName(Entry->Culture.ToSharedRef(), RootEntries.Contains(Entry))) : LOCTEXT("None", "None")) .ToolTip( SNew(SToolTip) .Content() [ SNew(STextBlock) .Text(Entry->Culture.IsValid() ? FText::FromString(Entry->Culture->GetName()) : LOCTEXT("None", "None")) .HighlightText( FText::FromString(FilterString) ) ] ) .HighlightText( FText::FromString(FilterString) ) .ColorAndOpacity( Entry->IsSelectable ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground() ) ]
```

<a id="sym-1041431"></a>

## SCulturePicker::OnGetChildren

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 338 · function

```
void SCulturePicker::OnGetChildren(TSharedPtr<FCultureEntry> Entry,TArray<TSharedPtr<FCultureEntry>> & Children)
```

AST · строки 338–350

```
341 Вызывает Children.Append(Entry->Children)
344 Вызывает Children.Sort([this](const TSharedPtr<FCultureEntry>& LHS, const TSharedPtr<FCultureEntry>& RHS) -> bool { const FString LHSDisplayName = GetCultureDisplayName(LHS->Culture.ToSharedRef(), false); const FString RHSDisplayName = GetCultureDisplayName(RHS->Culture.ToSharedRef(), false); return FTextComparison::CompareTo(LHSDisplayName, RHSDisplayName) < 0; })
```

<a id="sym-1041432"></a>

## SCulturePicker::OnGetChildren::__anonfd3cf3210302

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 345 · function

```
bool SCulturePicker::OnGetChildren::__anonfd3cf3210302(const TSharedPtr<FCultureEntry>& LHS, const TSharedPtr<FCultureEntry>& RHS)
```

Лямбда AST · строки 345–349

```
344 Захват лямбды — [this]
346 Объявляет — const FString LHSDisplayName = GetCultureDisplayName(LHS->Culture.ToSharedRef(), false);
347 Объявляет — const FString RHSDisplayName = GetCultureDisplayName(RHS->Culture.ToSharedRef(), false);
348 Возвращает FTextComparison::CompareTo(LHSDisplayName, RHSDisplayName) < 0
```

<a id="sym-1041433"></a>

## SCulturePicker::OnSelectionChanged

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 352 · function

```
void SCulturePicker::OnSelectionChanged(TSharedPtr<FCultureEntry> Entry,ESelectInfo::Type SelectInfo)
```

AST · строки 352–364

```
354 Если (SuppressSelectionCallback)
356   Завершает вызов без значения
360 Если (Entry.IsValid() && Entry->IsSelectable)
362   Вызывает OnCultureSelectionChanged.ExecuteIfBound( Entry->Culture, SelectInfo )
```

<a id="sym-1041434"></a>

## SCulturePicker::GetCultureDisplayName

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 366 · function

```
FString SCulturePicker::GetCultureDisplayName(const FCultureRef & Culture,const bool bIsRootItem) const
```

Возвращает результат UE::Internationalization::Private::GetCultureDisplayName с аргументами Culture, DisplayNameFormat, bIsRootItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает UE::Internationalization::Private::GetCultureDisplayName(Culture, DisplayNameFormat, bIsRootItem)
```

<a id="sym-1041435"></a>

## SCulturePickerCombo::Construct

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 371 · function

```
void SCulturePickerCombo::Construct(const FArguments & InArgs)
```

AST · строки 371–402

```
373 Записывает в SelectedCulture значение InArgs._SelectedCulture
374 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
375 Записывает в DisplayNameFormat значение InArgs._DisplayNameFormat
377 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .ButtonContent() [ SNew(STextBlock) .Font(InArgs._Font) .Text(this, &SCulturePickerCombo::GetSelectedCultureDisplayName) ] .MenuContent() [ SNew(SBox) .MaxDesiredHeight(400.0f) .MaxDesiredWidth(300.0f) [ SNew(SCulturePicker) .InitialSelection(SelectedCulture.Get(nullptr)) .OnSelectionChanged(this, &SCulturePickerCombo::OnSelectedCultureChanged) .IsCulturePickable(InArgs._IsCulturePickable) .DisplayNameFormat(DisplayNameFormat) .ViewMode(InArgs._ViewMode) .CanSelectNone(InArgs._CanSelectNone) ] ] ]
```

<a id="sym-1041436"></a>

## SCulturePickerCombo::GetSelectedCultureDisplayName

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 404 · function

```
FText SCulturePickerCombo::GetSelectedCultureDisplayName() const
```

AST · строки 404–410

```
406 Объявляет — FCulturePtr SelectedCulturePtr = SelectedCulture.Get(nullptr);
407 Возвращает SelectedCulturePtr ? FText::AsCultureInvariant(UE::Internationalization::Private::GetCultureDisplayName(SelectedCulturePtr.ToSharedRef(), DisplayNameFormat, false)) : LOCTEXT("None", "None")
```

<a id="sym-1041437"></a>

## SCulturePickerCombo::OnSelectedCultureChanged

Source/Editor/InternationalizationSettings/Private/SCulturePicker.cpp, строка 412 · function

```
void SCulturePickerCombo::OnSelectedCultureChanged(FCulturePtr NewSelectedCulture,ESelectInfo::Type SelectInfo)
```

AST · строки 412–424

```
414 Если (!SelectedCulture.IsBound())
416   Записывает в SelectedCulture значение NewSelectedCulture
418 Вызывает OnSelectionChanged.ExecuteIfBound(NewSelectedCulture, SelectInfo)
420 Если (ComboButton)
422   Вызывает ComboButton->SetIsOpen(false)
```

<a id="sym-1041438"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeHeader

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 20 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–36

```
22 Если (StructPropertyHandle->HasMetaData("ShowOnlyInnerProperties"))
24   Завершает вызов без значения
27 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1041439"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 38 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–78

```
42 Объявляет — FUserGeneratedContentLocalizationDescriptor DefaultUGCLocDescriptor;
43 Вызывает DefaultUGCLocDescriptor.InitializeFromProject()
45 Объявляет — const TArray<FCultureRef> LocalizedCultureList = FInternationalization::Get().GetAvailableCultures(DefaultUGCLocDescriptor.CulturesToGenerate, false);
47 Вызывает AvailableCultures.Reset(LocalizedCultureList.Num())
48 Вызывает Algo::Transform(LocalizedCultureList, AvailableCultures, [](const FCultureRef Culture) -> FCulturePtr { return Culture; })
51 Вызывает AvailableCultures.StableSort([](FCulturePtr One, FCulturePtr Two) { return FTextComparison::CompareTo(One->GetDisplayName(), Two->GetDisplayName()) < 0; })
57 Объявляет — uint32 NumChildren = 0;
58 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
59 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
61   Если (TSharedPtr<IPropertyHandle> ChildPropertyHandle = StructPropertyHandle->GetChildHandle(ChildIndex))
63     Объявляет — const FName ChildPropertyName = ChildPropertyHandle->GetProperty()->GetFName();
64     Если (ChildPropertyName == GET_MEMBER_NAME_CHECKED(FUserGeneratedContentLocalizationDescriptor, NativeCulture))
66       Вызывает CustomizeNativeCulture(ChildPropertyHandle.ToSharedRef(), StructBuilder, StructCustomizationUtils)
68     Иначе
68       Если (ChildPropertyName == GET_MEMBER_NAME_CHECKED(FUserGeneratedContentLocalizationDescriptor, CulturesToGenerate))
70         Вызывает CustomizeCulturesToGenerate(ChildPropertyHandle.ToSharedRef(), StructBuilder, StructCustomizationUtils)
72       Иначе
74         Вызывает StructBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
```

<a id="sym-1041440"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren::__anon5ffc56230102

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 48 · function

```
FCulturePtr FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren::__anon5ffc56230102(const FCultureRef Culture)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает Culture
```

<a id="sym-1041441"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren::__anon5ffc56230202

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 52 · function

```
FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren::__anon5ffc56230202(FCulturePtr One, FCulturePtr Two)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает FTextComparison::CompareTo(One->GetDisplayName(), Two->GetDisplayName()) < 0
```

<a id="sym-1041442"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeNativeCulture

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 80 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeNativeCulture(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 80–101

```
82 Записывает в NativeCultureHandle значение PropertyHandle
84 Операция — StructBuilder.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .RowTag(PropertyHandle->GetProperty()->GetFName()) .PropertyHandleList({ PropertyHandle }) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SCulturePickerCombo) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .SelectedCulture(this, &FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_GetCulture) .OnSelectionChanged(this, &FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_OnSelectionChanged) .IsCulturePickable(this, &FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_IsCulturePickable) .DisplayNameFormat(SCulturePicker::ECultureDisplayFormat::ActiveCultureDisplayName) .ViewMode(SCulturePicker::ECulturesViewMode::Flat) ]
```

<a id="sym-1041443"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_GetCulture

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 103 · function

```
FCulturePtr FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_GetCulture() const
```

AST · строки 103–111

```
105 Объявляет — FString NativeCultureName;
106 Вызывает NativeCultureHandle->GetValue(NativeCultureName)
108 Возвращает NativeCultureName.IsEmpty() ? nullptr : FInternationalization::Get().GetCulture(NativeCultureName)
```

<a id="sym-1041444"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_IsCulturePickable

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 113 · function

```
bool FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_IsCulturePickable(FCulturePtr Culture) const
```

Возвращает результат AvailableCultures.Contains с аргументами Culture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает AvailableCultures.Contains(Culture)
```

<a id="sym-1041445"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_OnSelectionChanged

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 118 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_OnSelectionChanged(FCulturePtr SelectedCulture,ESelectInfo::Type SelectInfo)
```

AST · строки 118–121

```
120 Вызывает NativeCultureHandle->SetValue(SelectedCulture->GetName())
```

<a id="sym-1041446"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeCulturesToGenerate

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 123 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeCulturesToGenerate(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 123–152

```
125 Записывает в CulturesToGenerateHandle значение PropertyHandle
127 Операция — StructBuilder.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .RowTag(PropertyHandle->GetProperty()->GetFName()) .PropertyHandleList({ PropertyHandle }) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SMultipleOptionTable<FCulturePtr>, &AvailableCultures) .ListHeight(100.0f) .OnGenerateOptionWidget_Lambda([](FCulturePtr Culture) -> TSharedRef<SWidget> { return SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text(FText::AsCultureInvariant(Culture->GetDisplayName())) .ToolTipText(FText::AsCultureInvariant(Culture->GetName())); }) .OnPreBatchSelect(this, &FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPreBatchSelect) .OnPostBatchSelect(this, &FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPostBatchSelect) .OnOptionSelectionChanged(this, &FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnCultureSelectionChanged) .IsOptionSelected(this, &FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_IsCultureSelected) ]
```

<a id="sym-1041447"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeCulturesToGenerate::__anon5ffc56230302

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 141 · function

```
TSharedRef<SWidget> FUserGeneratedContentLocalizationDescriptorDetails::CustomizeCulturesToGenerate::__anon5ffc56230302(FCulturePtr Culture)
```

Лямбда AST · строки 141–146

```
140 Захват лямбды — []
142 Возвращает SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text(FText::AsCultureInvariant(Culture->GetDisplayName())) .ToolTipText(FText::AsCultureInvariant(Culture->GetName()))
```

<a id="sym-1041448"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPreBatchSelect

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 154 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPreBatchSelect()
```

AST · строки 154–158

```
156 Записывает в CulturesToGenerate_IsInBatchSelectOperation значение true
157 Вызывает CulturesToGenerateHandle->NotifyPreChange()
```

<a id="sym-1041449"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPostBatchSelect

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 160 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPostBatchSelect()
```

AST · строки 160–165

```
162 Вызывает CulturesToGenerateHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
163 Вызывает CulturesToGenerateHandle->NotifyFinishedChangingProperties()
164 Записывает в CulturesToGenerate_IsInBatchSelectOperation значение false
```

<a id="sym-1041450"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnCultureSelectionChanged

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 167 · function

```
void FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnCultureSelectionChanged(bool IsSelected,FCulturePtr Culture)
```

AST · строки 167–193

```
169 Если (!CulturesToGenerate_IsInBatchSelectOperation)
171   Вызывает CulturesToGenerateHandle->NotifyPreChange()
174 Вызывает CulturesToGenerateHandle->EnumerateRawData([IsSelected, &Culture](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { TArray<FString>* RawCulturesToGenerateArray = reinterpret_cast<TArray<FString>*>(RawData); if (IsSelected) { RawCulturesToGenerateArray->AddUnique(Culture->GetName()); } else { RawCulturesToGenerateArray->Remove(Culture->GetName()); } return true; })
188 Если (!CulturesToGenerate_IsInBatchSelectOperation)
190   Вызывает CulturesToGenerateHandle->NotifyPostChange(IsSelected ? EPropertyChangeType::ArrayAdd : EPropertyChangeType::ArrayRemove)
191   Вызывает CulturesToGenerateHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1041451"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnCultureSelectionChanged::__anon5ffc56230402

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 175 · function

```
FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnCultureSelectionChanged::__anon5ffc56230402(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 175–186

```
174 Захват лямбды — [IsSelected, &Culture]
176 Объявляет — TArray<FString>* RawCulturesToGenerateArray = reinterpret_cast<TArray<FString>*>(RawData);
177 Если (IsSelected)
179   Вызывает RawCulturesToGenerateArray->AddUnique(Culture->GetName())
181 Иначе
183   Вызывает RawCulturesToGenerateArray->Remove(Culture->GetName())
185 Возвращает true
```

<a id="sym-1041452"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_IsCultureSelected

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.cpp, строка 195 · function

```
bool FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_IsCultureSelected(FCulturePtr Culture) const
```

AST · строки 195–217

```
197 Объявляет — FString CultureName = Culture->GetName();
198 Объявляет — TSharedPtr<IPropertyHandleArray> CulturesToGenerateArray = CulturesToGenerateHandle->AsArray();
199 Вызывает checkf(CulturesToGenerateArray, TEXT("CulturesToGenerate was not an array!"))
201 Объявляет — uint32 ElementCount = 0;
202 Вызывает CulturesToGenerateArray->GetNumElements(ElementCount)
203 Цикл — for (uint32 Index = 0; Index < ElementCount; ++Index)
205   Объявляет — const TSharedRef<IPropertyHandle> ElementPropertyHandle = CulturesToGenerateArray->GetElement(Index);
207   Объявляет — FString CultureNameAtIndex;
208   Вызывает ElementPropertyHandle->GetValue(CultureNameAtIndex)
210   Если (CultureNameAtIndex == CultureName)
212     Возвращает true
216 Возвращает false
```

<a id="sym-1041453"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::MakeInstance

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FUserGeneratedContentLocalizationDescriptorDetails::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FUserGeneratedContentLocalizationDescriptorDetails>()
```

<a id="sym-1041454"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeHeader

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 20 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041438)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface
```

<a id="sym-1041455"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 21 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041439)

<a id="sym-1041456"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeNativeCulture

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 25 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeNativeCulture(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041442)

<a id="sym-1041457"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_GetCulture

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 26 · prototype

```
FCulturePtr FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_GetCulture() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041443)

<a id="sym-1041458"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_IsCulturePickable

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 27 · prototype

```
bool FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_IsCulturePickable(FCulturePtr Culture) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041444)

<a id="sym-1041459"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_OnSelectionChanged

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 28 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::NativeCulture_OnSelectionChanged(FCulturePtr SelectedCulture,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041445)

<a id="sym-1041460"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CustomizeCulturesToGenerate

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 30 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::CustomizeCulturesToGenerate(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041446)

<a id="sym-1041461"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPreBatchSelect

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 31 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPreBatchSelect()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041448)

<a id="sym-1041462"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPostBatchSelect

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 32 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnPostBatchSelect()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041449)

<a id="sym-1041463"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnCultureSelectionChanged

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 33 · prototype

```
void FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_OnCultureSelectionChanged(bool IsSelected,FCulturePtr Culture)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041450)

<a id="sym-1041464"></a>

## FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_IsCultureSelected

Source/Editor/InternationalizationSettings/Private/UserGeneratedContentLocalizationDescriptorDetails.h, строка 34 · prototype

```
bool FUserGeneratedContentLocalizationDescriptorDetails::CulturesToGenerate_IsCultureSelected(FCulturePtr Culture) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041452)

<a id="sym-1041465"></a>

## FInternationalizationSettingsModelDetails::MakeInstance

Source/Editor/InternationalizationSettings/Public/InternationalizationSettingsModelDetails.h, строка 17 · prototype

```
UE_API TSharedRef<IDetailCustomization> FInternationalizationSettingsModelDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041390)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1041466"></a>

## FInternationalizationSettingsModelDetails::CustomizeDetails

Source/Editor/InternationalizationSettings/Public/InternationalizationSettingsModelDetails.h, строка 20 · prototype

```
UE_API void FInternationalizationSettingsModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041406)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1041467"></a>

## IInternationalizationSettingsModule::Get

Source/Editor/InternationalizationSettings/Public/InternationalizationSettingsModule.h, строка 12 · function

```
IInternationalizationSettingsModule & IInternationalizationSettingsModule::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает FModuleManager::LoadModuleChecked< IInternationalizationSettingsModule >( "InternationalizationSettingsModule" )
```

<a id="sym-1041468"></a>

## IInternationalizationSettingsModule::IsAvailable

Source/Editor/InternationalizationSettings/Public/InternationalizationSettingsModule.h, строка 17 · function

```
bool IInternationalizationSettingsModule::IsAvailable()
```

AST · строки 17–20

```
19 Возвращает FModuleManager::Get().IsModuleLoaded( "InternationalizationSettingsModule" )
```

<a id="sym-1041469"></a>

## FCultureEntry::FCultureEntry

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 40 · function

```
FCultureEntry::FCultureEntry(const FCulturePtr & InCulture,const bool InIsSelectable=true)
```

AST · строки 40–43

```
41 Инициализирует — : Culture(InCulture) , IsSelectable(InIsSelectable)
43 Пустое тело функции.
```

<a id="sym-1041470"></a>

## FCultureEntry::FCultureEntry

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 45 · function

```
FCultureEntry::FCultureEntry(const FCultureEntry & Source)
```

AST · строки 45–54

```
46 Инициализирует — : Culture(Source.Culture) , IsSelectable(Source.IsSelectable)
49 Вызывает Children.Reserve(Source.Children.Num())
50 Перебор — for (const auto& Child : Source.Children)
52   Вызывает Children.Add( MakeShareable( new FCultureEntry(*Child) ) )
```

<a id="sym-1041471"></a>

## SCulturePicker::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 61 · prototype

```
SCulturePicker::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsCulturePickable,FCulturePtr)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsCulturePickable,FCulturePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1041472"></a>

## SCulturePicker::SLATE_BEGIN_ARGS

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 86 · function

```
SCulturePicker::SLATE_BEGIN_ARGS(SCulturePicker)
```

AST · строки 86–90

```
87 Инициализирует — : _DisplayNameFormat(ECultureDisplayFormat::ActiveCultureDisplayName) , _ViewMode(ECulturesViewMode::Hierarchical) , _CanSelectNone(false)
90 Пустое тело функции.
```

<a id="sym-1041473"></a>

## SCulturePicker::SLATE_EVENT

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 91 · function

```
SCulturePicker::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

Границы Ctags · строки 91–103

```
103 Пустое тело функции.
```

<a id="sym-1041474"></a>

## SCulturePicker::Construct

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 105 · prototype

```
UE_API void SCulturePicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041419)

<a id="sym-1041475"></a>

## SCulturePicker::RequestTreeRefresh

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 106 · prototype

```
UE_API void SCulturePicker::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041420)

<a id="sym-1041476"></a>

## SCulturePicker::FindEntryForCulture

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 109 · prototype

```
UE_API TSharedPtr<FCultureEntry> SCulturePicker::FindEntryForCulture(FCulturePtr Culture) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041421)

<a id="sym-1041477"></a>

## SCulturePicker::FindEntryForCultureImpl

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 110 · prototype

```
UE_API TSharedPtr<FCultureEntry> SCulturePicker::FindEntryForCultureImpl(FCulturePtr Culture,const TArray<TSharedPtr<FCultureEntry>> & Entries) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041422)

<a id="sym-1041478"></a>

## SCulturePicker::AutoExpandEntries

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 112 · prototype

```
UE_API void SCulturePicker::AutoExpandEntries()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041423)

<a id="sym-1041479"></a>

## SCulturePicker::AutoExpandEntriesImpl

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 113 · prototype

```
UE_API void SCulturePicker::AutoExpandEntriesImpl(const TArray<TSharedPtr<FCultureEntry>> & Entries)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041424)

<a id="sym-1041480"></a>

## SCulturePicker::BuildStockEntries

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 115 · prototype

```
UE_API void SCulturePicker::BuildStockEntries()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041425)

<a id="sym-1041481"></a>

## SCulturePicker::RebuildEntries

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 116 · prototype

```
UE_API void SCulturePicker::RebuildEntries()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041427)

<a id="sym-1041482"></a>

## SCulturePicker::OnFilterStringChanged

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 118 · prototype

```
UE_API void SCulturePicker::OnFilterStringChanged(const FText & InFilterString)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041429)

<a id="sym-1041483"></a>

## SCulturePicker::OnGenerateRow

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 119 · prototype

```
UE_API TSharedRef<ITableRow> SCulturePicker::OnGenerateRow(TSharedPtr<FCultureEntry> Entry,const TSharedRef<STableViewBase> & Table)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041430)

<a id="sym-1041484"></a>

## SCulturePicker::OnGetChildren

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 120 · prototype

```
UE_API void SCulturePicker::OnGetChildren(TSharedPtr<FCultureEntry> Entry,TArray<TSharedPtr<FCultureEntry>> & Children)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041431)

<a id="sym-1041485"></a>

## SCulturePicker::OnSelectionChanged

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 121 · prototype

```
UE_API void SCulturePicker::OnSelectionChanged(TSharedPtr<FCultureEntry> Entry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041433)

<a id="sym-1041486"></a>

## SCulturePicker::GetCultureDisplayName

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 124 · prototype

```
UE_API FString SCulturePicker::GetCultureDisplayName(const FCultureRef & Culture,const bool bIsRootItem) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041434)

<a id="sym-1041487"></a>

## SCulturePickerCombo::SLATE_BEGIN_ARGS

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 159 · function

```
SCulturePickerCombo::SLATE_BEGIN_ARGS(SCulturePickerCombo)
```

AST · строки 159–163

```
160 Инициализирует — : _DisplayNameFormat(SCulturePicker::ECultureDisplayFormat::ActiveCultureDisplayName) , _ViewMode(SCulturePicker::ECulturesViewMode::Hierarchical) , _CanSelectNone(false)
163 Пустое тело функции.
```

<a id="sym-1041488"></a>

## SCulturePickerCombo::SLATE_ATTRIBUTE

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 164 · prototype

```
SCulturePickerCombo::SLATE_ATTRIBUTE(FSlateFontInfo,Font)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1041489"></a>

## SCulturePickerCombo::GetSelectedCultureDisplayName

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 176 · prototype

```
UE_API FText SCulturePickerCombo::GetSelectedCultureDisplayName() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041436)

<a id="sym-1041490"></a>

## SCulturePickerCombo::OnSelectedCultureChanged

Source/Editor/InternationalizationSettings/Public/SCulturePicker.h, строка 177 · prototype

```
UE_API void SCulturePickerCombo::OnSelectedCultureChanged(FCulturePtr NewSelectedCulture,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041437)

<a id="sym-1041491"></a>

## FJsonSchemaMetadataPropertyDefaults::GetSoftPathStringsFromStructMemory

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 33 · function

```
void FJsonSchemaMetadataPropertyDefaults::GetSoftPathStringsFromStructMemory(const uint8 * const StructMemory,FString & AssetPathDebugString,FString & PackageNameString,FString & AssetNameString,FString & SubPathString,bool & bIsNullSoftPath)
```

AST · строки 33–49

```
40 Операция — static_assert(std::is_same_v<T, FSoftObjectPath> || std::is_same_v<T, FSoftClassPath>, "GetSoftPathStringsFromStructMemory() - T must be FSoftObjectPath or FSoftClassPath.");
43 Объявляет — const FSoftObjectPath* SoftObjectPath = reinterpret_cast<const T*>(StructMemory);
44 Записывает в AssetPathDebugString значение SoftObjectPath->GetAssetPathString()
45 Записывает в PackageNameString значение SoftObjectPath->GetLongPackageName()
46 Записывает в AssetNameString значение SoftObjectPath->GetAssetName()
47 Записывает в SubPathString значение SoftObjectPath->GetSubPathString()
48 Записывает в bIsNullSoftPath значение SoftObjectPath->IsNull()
```

<a id="sym-1041492"></a>

## FJsonSchemaMetadataPropertyDefaults::SetFunctionStructPropertyDefaultAsNamedNumbersInPropertyMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 51 · function

```
bool FJsonSchemaMetadataPropertyDefaults::SetFunctionStructPropertyDefaultAsNamedNumbersInPropertyMetadata(const FString & FunctionDebugName,const FString & FunctionParamPropertyDebugName,const FString & ParameterDefaultString,const TArray<FString> & NumberValueNames,const TSharedRef<FJsonObject> & OutPropertyMetadata)
```

AST · строки 51–102

```
57 Объявляет — static const FString Delimiter = TEXT(",");
58 Объявляет — static const FString DelimiterErrorPhraseTemplate = TEXT("(when delimited by \"") + Delimiter + TEXT("\")");
60 Объявляет — TArray<FString> Parts;
61 Вызывает ParameterDefaultString.ParseIntoArray(Parts, *Delimiter)
63 Если (Parts.Num() != NumberValueNames.Num())
65   Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Default string contains %d values, but %d values were expected.", *FunctionDebugName, *FunctionParamPropertyDebugName, *ParameterDefaultStringErrorPhraseString, Parts.Num(), NumberValueNames.Num())
72   Возвращает false
75 Объявляет — const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
76 Цикл — for (int32 I = 0; I < Parts.Num(); I++)
78   Объявляет — const FString NumericString = Parts[I].TrimStartAndEnd();
80   Если (double Value = 0.0; LexTryParseString(Value, *NumericString))
83     Вызывает JsonObject->SetNumberField(*NumberValueNames[I], Value)
85   Иначе
87     Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Parameter default string contains non-double numeric string \"%ls\".\n" "Default string: \"%ls\"", *FunctionDebugName, *FunctionParamPropertyDebugName, *ParameterDefaultStringErrorPhraseString, *NumericString, *ParameterDefaultString)
96     Возвращает false
99 Вызывает OutPropertyMetadata->SetObjectField(TEXT("default"), JsonObject)
101 Возвращает true
```

<a id="sym-1041493"></a>

## FJsonSchemaMetadataPropertyDefaults::SetFunctionStructPropertyDefaultInPropertyMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 104 · function

```
bool FJsonSchemaMetadataPropertyDefaults::SetFunctionStructPropertyDefaultInPropertyMetadata(const FString & FunctionDebugName,const FStructProperty * StructProperty,const FString & ParameterDefaultString,const TSharedRef<FJsonObject> & OutPropertyMetadata)
```

AST с фрагментами · строки 104–276

```
110 Если (const UScriptStruct* ScriptStruct = StructProperty->Struct)
112   Объявляет — const int32 StructMemorySize = ScriptStruct->GetStructureSize();
113   Объявляет — uint8* StructMemory = static_cast<uint8*>(FMemory_Alloca_Aligned(StructMemorySize, ScriptStruct->GetMinAlignment()));
115   Вызывает FMemory::Memzero(StructMemory, StructMemorySize)
117   Вызывает ScriptStruct->InitializeStruct(StructMemory)
119   Операция — ON_SCOPE_EXIT { ScriptStruct->DestroyStruct(StructMemory); }
124   Если (StructProperty->ImportText_Direct(*ParameterDefaultString, StructMemory, nullptr, PPF_None))
130     Если (ScriptStruct == TBaseStructure<FSoftObjectPath>::Get() || ScriptStruct == TBaseStructure<FSoftClassPath>::Get())
139       Объявляет — FString AssetPathDebugString, PackageNameString, AssetNameString, SubPathString;
140       Объявляет — bool bIsNullSoftPath = false;
141       Если (ScriptStruct == TBaseStructure<FSoftObjectPath>::Get())
143         Вызывает GetSoftPathStringsFromStructMemory<FSoftObjectPath>(StructMemory, AssetPathDebugString, PackageNameString, AssetNameString, SubPathString, bIsNullSoftPath)
147       Иначе
149         Вызывает GetSoftPathStringsFromStructMemory<FSoftClassPath>(StructMemory, AssetPathDebugString, PackageNameString, AssetNameString, SubPathString, bIsNullSoftPath)
154       Если (bIsNullSoftPath || (!PackageNameString.IsEmpty() && !AssetNameString.IsEmpty()))
156         Объявляет — const TSharedPtr<FJsonObject> PackageAssetJsonObject = MakeShared<FJsonObject>();
157         Вызывает PackageAssetJsonObject->SetStringField(TEXT("packageName"), PackageNameString)
158         Вызывает PackageAssetJsonObject->SetStringField(TEXT("assetName"), AssetNameString)
160         Объявляет — const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
161         Вызывает JsonObject->SetObjectField(TEXT("assetPath"), PackageAssetJsonObject)
162         Вызывает JsonObject->SetStringField(TEXT("subPathString"), SubPathString)
163         Вызывает OutPropertyMetadata->SetObjectField(TEXT("default"), JsonObject)
165         Возвращает true
167       Иначе
169         Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Property is non-empty soft object or class path struct property, " "but asset path \"%ls\" is missing package name \"%ls\" or asset name \"%ls\".\n", *FunctionDebugName, *StructProperty->GetName(), *ParameterDefaultStringErrorPhraseString, *AssetPathDebugString, *PackageNameString, *AssetNameString)
180         Возвращает false
183     Иначе
187       Если (const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); FJsonObjectConverter::UStructToJsonObject( ScriptStruct, StructMemory, JsonObject.ToSharedRef()))
191         Вызывает OutPropertyMetadata->SetObjectField(TEXT("default"), JsonObject)
193         Возвращает true
195       Иначе
197         Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Property is a struct property, " "but property's ScriptStruct type \"%ls\" could not be converted to a JSON object.\n", *FunctionDebugName, *StructProperty->GetName(), *ParameterDefaultStringErrorPhraseString, *ScriptStruct->GetPathName())
205         Возвращает false
209   Иначе
219     Объявляет — TArray<FString> NumberValueNames;
221     Если (ScriptStruct == TBaseStructure<FVector>::Get() || ScriptStruct == TBaseStructure<FIntVector>::Get())
224       Записывает в NumberValueNames значение {"x", "y", "z"}
226     Иначе
226       Если (ScriptStruct == TBaseStructure<FVector2D>::Get() || ScriptStruct == TBaseStructure<FIntPoint>::Get())
229         Записывает в NumberValueNames значение {"x", "y"}
231       Иначе
231         Если (ScriptStruct == TBaseStructure<FVector4>::Get() || ScriptStruct == TBaseStructure<FQuat>::Get())
234           Записывает в NumberValueNames значение {"x", "y", "z", "w"}
236         Иначе
236           Если (ScriptStruct == TBaseStructure<FRotator>::Get())
238             Записывает в NumberValueNames значение {"pitch", "yaw", "roll"}
240           Иначе
240             Если (ScriptStruct == TBaseStructure<FLinearColor>::Get() || ScriptStruct == TBaseStructure<FColor>::Get())
243               Записывает в NumberValueNames значение {"r", "g", "b", "a"}
245             Иначе
247               Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Property is a struct property, " "but property's ScriptStruct type \"%ls\" is currently unsupported.", *FunctionDebugName, *StructProperty->GetName(), *ParameterDefaultStringErrorPhraseString, *ScriptStruct->GetPathName())
256               Возвращает false
259     Возвращает SetFunctionStructPropertyDefaultAsNamedNumbersInPropertyMetadata( FunctionDebugName, StructProperty->GetName(), ParameterDefaultString, NumberValueNames, OutPropertyMetadata)
264 Иначе
266   Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Property is struct property, but has no underlying ScriptStruct. " "It may be part of an unloaded module, or reflection data may be incomplete.", *FunctionDebugName, *StructProperty->GetName(), *ParameterDefaultStringErrorPhraseString)
274   Возвращает false
```

<a id="sym-1041494"></a>

## FJsonSchemaMetadataPropertyDefaults::SetFunctionPropertyDefaultInPropertyMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 278 · function

```
void FJsonSchemaMetadataPropertyDefaults::SetFunctionPropertyDefaultInPropertyMetadata(const UFunction * PropertyOwnerFunction,const FProperty * Property,const FJsonSchemaPropertyFilter & PropertyFilter,const TSharedRef<FJsonObject> & OutPropertyMetadata)
```

AST · строки 278–418

```
282 Если (Property->HasAnyPropertyFlags(CPF_ReturnParm))
285   Завершает вызов без значения
288 Объявляет — const FString FunctionDebugName = PropertyOwnerFunction->GetName();
290 Объявляет — FString ParameterDefaultString;
291 Вызывает UEdGraphSchema_K2::FindFunctionParameterDefaultValue(PropertyOwnerFunction, Property, ParameterDefaultString)
292 Если (!ParameterDefaultString.IsEmpty())
294   Если (PropertyFilter.CustomCb && PropertyFilter.CustomCb->IsBound())
296     Если (PropertyFilter.CustomCb->Execute(Property, ParameterDefaultString, OutPropertyMetadata))
298       Завершает вызов без значения
302   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
304     Если (const UEnum* Enum = EnumProperty->GetEnum())
306       Если (int64 Value = 0; LexTryParseString(Value, *ParameterDefaultString))
309         Объявляет — const FString Name = Enum->GetNameStringByValue(Value);
310         Вызывает OutPropertyMetadata->SetStringField(TEXT("default"), (Name.IsEmpty() ? ParameterDefaultString : Name))
312       Иначе
314         Вызывает OutPropertyMetadata->SetStringField(TEXT("default"), ParameterDefaultString)
317     Иначе
319       Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Property is enum property, but has no underlying enum field. " "It may be part of an unloaded module, or reflection data may be incomplete.", *FunctionDebugName, *Property->GetName(), *ParameterDefaultStringErrorPhraseString)
328   Иначе
328     Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
330       Если (const UEnum* Enum = NumericProperty->GetIntPropertyEnum())
332         Если (int64 Value = 0; LexTryParseString(Value, *ParameterDefaultString))
335           Объявляет — const FString Name = Enum->GetNameStringByValue(Value);
336           Вызывает OutPropertyMetadata->SetStringField(TEXT("default"), (Name.IsEmpty() ? ParameterDefaultString : Name))
338         Иначе
340           Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Property is numeric enum property, " "but the default string for the Property is not integer type " "and cannot be resolved into an Enum entry.\n" "Default string: \"%ls\"", *FunctionDebugName, *Property->GetName(), *ParameterDefaultStringErrorPhraseString, *ParameterDefaultString)
352       Иначе
355         Вызывает OutPropertyMetadata->SetNumberField(TEXT("default"), FCString::Atod(*ParameterDefaultString))
358     Иначе
358       Если (Property->IsA<FBoolProperty>())
361         Вызывает OutPropertyMetadata->SetBoolField(TEXT("default"), (ParameterDefaultString.Compare(TEXT("true"), ESearchCase::IgnoreCase) == 0))
363       Иначе
363         Если (Property->IsA<FStrProperty>() || Property->IsA<FNameProperty>() || Property->IsA<FTextProperty>())
366           Вызывает OutPropertyMetadata->SetStringField(TEXT("default"), ParameterDefaultString)
368         Иначе
368           Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
372             Если (!SetFunctionStructPropertyDefaultInPropertyMetadata(FunctionDebugName, StructProperty, ParameterDefaultString, OutPropertyMetadata))
374               Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Default string: \"%ls\"", *FunctionDebugName, *Property->GetName(), *ParameterDefaultStringErrorPhraseString, *ParameterDefaultString)
383           Иначе
383             Если (Property->IsA<FObjectProperty>())
385               Если (ParameterDefaultString == "None")
387                 Вызывает OutPropertyMetadata->SetField(TEXT("default"), MakeShared<FJsonValueNull>())
389               Иначе
391                 Вызывает OutPropertyMetadata->SetStringField(TEXT("default"), ParameterDefaultString)
394             Иначе
394               Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
397                 Вызывает SetFunctionPropertyDefaultInPropertyMetadata( PropertyOwnerFunction, OptionalProperty->GetValueProperty(), PropertyFilter, OutPropertyMetadata)
400                 Если (!(OutPropertyMetadata->HasField(TEXT("default"))))
402                   Вызывает OutPropertyMetadata->SetField(TEXT("default"), MakeShared<FJsonValueNull>())
405               Иначе
407                 Вызывает UE_LOGF(LogJson, Error, "Function \"%ls\", param property \"%ls\". " "%ls.\n" "Reason: Property type \"%ls\" is not recognized.\n" "Default string: \"%ls\"", *FunctionDebugName, *Property->GetName(), *ParameterDefaultStringErrorPhraseString, *Property->GetClass()->GetName(), *ParameterDefaultString)
```

<a id="sym-1041495"></a>

## FJsonSchemaMetadataVisitor::FJsonSchemaMetadataVisitor

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 429 · function

```
FJsonSchemaMetadataVisitor::FJsonSchemaMetadataVisitor(FJsonSchemaEditorMetadata & InOutputEditorMetadata,const FJsonSchemaPropertyFilter & InPropertyFilter=FJsonSchemaPropertyFilter ())
```

AST · строки 429–433

```
430 Инициализирует — : OutputEditorMetadata(InOutputEditorMetadata)
432 Пустое тело функции.
```

<a id="sym-1041496"></a>

## FJsonSchemaMetadataVisitor::VisitRoot

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 435 · function

```
void FJsonSchemaMetadataVisitor::VisitRoot(const FVisitorTarget & VisitorTarget,const FJsonSchemaMemberPath & MemberPath,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory)
```

AST · строки 435–463

```
439 Объявляет — const EVisitorStackElementFlags Flags = (VisitorTarget.IsType<FValidConstUStruct>() ? EVisitorStackElementFlags::IsRootStruct : EVisitorStackElementFlags::None);
442 Вызывает VisitorStack.Empty()
444 Объявляет — const FVisitorStackElement RootStackElement(VisitorTarget, Flags, MemberPath, PropertyFilter, nullptr, InstanceMemory);
445 Вызывает VisitorStack.Add(RootStackElement)
447 Цикл с условием — while (!VisitorStack.IsEmpty())
449   Объявляет — const FVisitorStackElement StackElement = VisitorStack.Pop();
451   Если (StackElement.VisitorTarget.IsType<FValidConstUStruct>())
453     Вызывает VisitUStruct(StackElement.VisitorTarget.Get<FValidConstUStruct>(), StackElement.MemberPath, StackElement.PropertyFilter, StackElement.Flags, StackElement.InstanceMemory)
457   Иначе
457     Если (StackElement.VisitorTarget.IsType<FValidConstFProperty>())
459       Вызывает VisitFProperty(StackElement.VisitorTarget.Get<FValidConstFProperty>(), StackElement.MemberPath, StackElement.PropertyFilter, StackElement.Flags, StackElement.InstanceMemory)
```

<a id="sym-1041497"></a>

## FJsonSchemaMetadataVisitor::VisitFProperty

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 465 · function

```
void FJsonSchemaMetadataVisitor::VisitFProperty(const FValidConstFProperty Property,const FJsonSchemaMemberPath & MemberPath,const FJsonSchemaPropertyFilter & PropertyFilter,const EVisitorStackElementFlags Flags,const void * InstanceMemory)
```

AST · строки 465–575

```
469 Записывает в OutputEditorMetadata.CurrentPropertyMemberPath значение MemberPath
471 Объявляет — const UStruct* PropertyOwnerStruct = Property->GetOwnerStruct();
472 Объявляет — const UFunction* PropertyOwnerFunction = Cast<UFunction>(PropertyOwnerStruct);
475 Если (PropertyFilter.IsPropertyIgnored(Property))
477   Завершает вызов без значения
480 Объявляет — const TSharedRef<FJsonObject> PropertyMetadata = MakeShared<FJsonObject>();
482 Объявляет — const FString PropertyName = Property->GetAuthoredName();
484 Если (const FText PropertyToolTip = Property->GetToolTipText(); !PropertyToolTip.IsEmpty())
487   Вызывает PropertyMetadata->SetStringField(TEXT("description"), PropertyToolTip.ToString())
489 Иначе
489   Если (PropertyOwnerFunction)
491     Объявляет — const FString FunctionParamTooltip = (Property->HasAnyPropertyFlags(CPF_ReturnParm) ? ObjectTools::GetDefaultTooltipForFunctionReturn(PropertyOwnerFunction) : ObjectTools::GetDefaultTooltipForFunctionParam(PropertyOwnerFunction, PropertyName));
494     Если (!FunctionParamTooltip.IsEmpty())
496       Вызывает PropertyMetadata->SetStringField(TEXT("description"), FunctionParamTooltip)
501 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
503   Если (NumericProperty->HasMetaData("ClampMin"))
505     Вызывает PropertyMetadata->SetNumberField(TEXT("minimum"), NumericProperty->GetDoubleMetaData("ClampMin"))
507   Если (NumericProperty->HasMetaData("ClampMax"))
509     Вызывает PropertyMetadata->SetNumberField(TEXT("maximum"), NumericProperty->GetDoubleMetaData("ClampMax"))
514 Если (PropertyOwnerFunction)
516   Вызывает FJsonSchemaMetadataPropertyDefaults::SetFunctionPropertyDefaultInPropertyMetadata(PropertyOwnerFunction, Property, PropertyFilter, PropertyMetadata)
519 Если (PropertyMetadata->Values.Num())
521   Вызывает OutputEditorMetadata.SetPropertyMetadataForCurrentPropertyMemberPath(PropertyMetadata)
526 Объявляет — FJsonSchemaPropertyFilter NewPropertyFilter = PropertyFilter;
527 Обновляет NewPropertyFilter.CheckFlags операцией &= с ~CPF_ParmFlags
529 Если (const FStructProperty* StructProp = CastField<FStructProperty>(Property))
533   Объявляет — const UStruct* InnerStruct = nullptr;
534   Объявляет — const void* InnerInstanceMemory = nullptr;
535   Вызывает ResolveStructForRecursion(StructProp->Struct, InstanceMemory, InnerStruct, InnerInstanceMemory)
536   Если (InnerStruct)
538     Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), InnerStruct), EVisitorStackElementFlags::None, OutputEditorMetadata.CurrentPropertyMemberPath, NewPropertyFilter, nullptr, InnerInstanceMemory)
544 Иначе
544   Если (const FOptionalProperty* OptProp = CastField<FOptionalProperty>(Property))
547     Если (const FStructProperty* InnerStructProp = CastField<FStructProperty>(OptProp->GetValueProperty()))
551       Объявляет — const void* OptValueMemory = InstanceMemory ? OptProp->GetValuePointerForReadIfSet(InstanceMemory) : nullptr;
554       Объявляет — const UStruct* InnerStruct = nullptr;
555       Объявляет — const void* InnerInstanceMemory = nullptr;
556       Вызывает ResolveStructForRecursion(InnerStructProp->Struct, OptValueMemory, InnerStruct, InnerInstanceMemory)
557       Если (InnerStruct)
559         Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), InnerStruct), EVisitorStackElementFlags::None, OutputEditorMetadata.CurrentPropertyMemberPath, NewPropertyFilter, nullptr, InnerInstanceMemory)
566   Иначе
566     Если (const UStruct* CollectionInnerStruct = GetFPropertyInnerStruct(*Property))
570       Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), CollectionInnerStruct), EVisitorStackElementFlags::None, OutputEditorMetadata.CurrentPropertyMemberPath, NewPropertyFilter, nullptr, nullptr)
```

<a id="sym-1041498"></a>

## FJsonSchemaMetadataVisitor::VisitUStruct

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 577 · function

```
void FJsonSchemaMetadataVisitor::VisitUStruct(const FValidConstUStruct Struct,const FJsonSchemaMemberPath & MemberPath,const FJsonSchemaPropertyFilter & PropertyFilter,const EVisitorStackElementFlags Flags,const void * InstanceMemory)
```

AST · строки 577–614

```
581 Записывает в OutputEditorMetadata.CurrentPropertyMemberPath значение MemberPath
583 Объявляет — const UFunction* StructAsFunction = Cast<UFunction>(Struct);
585 Если (EnumHasAnyFlags(Flags, EVisitorStackElementFlags::IsRootStruct))
587   Записывает в OutputEditorMetadata.RootStructMetadata значение MakeShared<FJsonObject>()
589   Если (const FString Description = ( StructAsFunction ? ObjectTools::GetDefaultTooltipForFunction(StructAsFunction, false) : Struct->GetToolTipText().ToString()); !Description.IsEmpty())
595     Вызывает OutputEditorMetadata.RootStructMetadata->SetStringField(TEXT("description"), Description)
599 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(Struct))
601   Объявляет — const FString PropertyName = Property->GetAuthoredName();
603   Вызывает UE_JSON_SCHEMA_SCOPED_MEMBER_PATH_PUSH(OutputEditorMetadata.CurrentPropertyMemberPath, PropertyName, !EnumHasAnyFlags(Flags, EVisitorStackElementFlags::IsRootStruct))
606   Объявляет — const void* PropertyInstanceMemory = InstanceMemory ? static_cast<const uint8*>(InstanceMemory) + Property->GetOffset_ForInternal() : nullptr;
610   Вызывает VisitorStack.Emplace( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), Property), EVisitorStackElementFlags::None, OutputEditorMetadata.CurrentPropertyMemberPath, PropertyFilter, nullptr, PropertyInstanceMemory)
```

<a id="sym-1041499"></a>

## FJsonSchemaMetadataVisitor::ResolveStructForRecursion

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 622 · function

```
void FJsonSchemaMetadataVisitor::ResolveStructForRecursion(const UScriptStruct * StaticStruct,const void * InstanceMemory,const UStruct * & OutStruct,const void * & OutInstanceMemory)
```

AST · строки 622–661

```
625 Записывает в OutStruct значение nullptr
626 Записывает в OutInstanceMemory значение nullptr
628 Если (StaticStruct == FInstancedStruct::StaticStruct())
630   Если (InstanceMemory)
632     Объявляет — const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(InstanceMemory);
633     Если (InstancedStruct->IsValid())
635       Записывает в OutStruct значение InstancedStruct->GetScriptStruct()
636       Записывает в OutInstanceMemory значение InstancedStruct->GetMemory()
639   Завершает вызов без значения
642 Если (StaticStruct == FInstancedPropertyBag::StaticStruct())
644   Если (InstanceMemory)
646     Объявляет — const FInstancedPropertyBag* Bag = static_cast<const FInstancedPropertyBag*>(InstanceMemory);
647     Если (Bag->IsValid())
649       Если (const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct())
651         Записывает в OutStruct значение BagStruct
652         Записывает в OutInstanceMemory значение Bag->GetValue().GetMemory()
656   Завершает вызов без значения
659 Записывает в OutStruct значение StaticStruct
660 Записывает в OutInstanceMemory значение InstanceMemory
```

<a id="sym-1041500"></a>

## FJsonSchemaMetadataVisitor::GetFPropertyInnerStruct

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 666 · function

```
const UStruct * FJsonSchemaMetadataVisitor::GetFPropertyInnerStruct(const FProperty & Property) const
```

AST · строки 666–693

```
668 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(&Property))
670   Если (const FStructProperty* InnerStructProperty = CastField<FStructProperty>(ArrayProperty->Inner))
672     Возвращает InnerStructProperty->Struct
675 Иначе
675   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(&Property))
677     Если (const FStructProperty* ElementStructProperty = CastField<FStructProperty>(SetProperty->ElementProp))
679       Возвращает ElementStructProperty->Struct
682   Иначе
682     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(&Property))
684       Если (MapProperty->KeyProp->IsA<FStrProperty>())
686         Если (const FStructProperty* ValueStructProperty = CastField<FStructProperty>(MapProperty->ValueProp))
688           Возвращает ValueStructProperty->Struct
692 Возвращает nullptr
```

<a id="sym-1041501"></a>

## FJsonSchemaGeneratorEditor::FPropertyToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 703 · function

```
FJsonSchemaEditorMetadata FJsonSchemaGeneratorEditor::FPropertyToJsonSchemaMetadata(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory)
```

AST · строки 703–716

```
706 Объявляет — FJsonSchemaEditorMetadata EditorMetadata;
708 Объявляет — FJsonSchemaMetadataVisitor JsonSchemaMetadataVisitor(EditorMetadata, PropertyFilter);
709 Вызывает JsonSchemaMetadataVisitor.VisitRoot( FVisitorTarget(TInPlaceType<FValidConstFProperty>(), Property), FJsonSchemaMemberPath(*Property->GetAuthoredName()), PropertyFilter, InstanceMemory)
715 Возвращает EditorMetadata
```

<a id="sym-1041502"></a>

## FJsonSchemaGeneratorEditor::UStructToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonSchema/JsonSchemaGeneratorEditor.cpp, строка 718 · function

```
FJsonSchemaEditorMetadata FJsonSchemaGeneratorEditor::UStructToJsonSchemaMetadata(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory)
```

AST · строки 718–731

```
721 Объявляет — FJsonSchemaEditorMetadata EditorMetadata;
723 Объявляет — FJsonSchemaMetadataVisitor JsonSchemaMetadataVisitor(EditorMetadata, PropertyFilter);
724 Вызывает JsonSchemaMetadataVisitor.VisitRoot( FVisitorTarget(TInPlaceType<FValidConstUStruct>(), Struct), FJsonSchemaMemberPath(), PropertyFilter, InstanceMemory)
730 Возвращает EditorMetadata
```

<a id="sym-1041503"></a>

## FJsonUtilitiesEditorModularFeature::FPropertyToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonUtilitiesEditorModularFeature.cpp, строка 7 · function

```
FJsonSchemaEditorMetadata FJsonUtilitiesEditorModularFeature::FPropertyToJsonSchemaMetadata(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory) const
```

Возвращает результат FJsonSchemaGeneratorEditor::FPropertyToJsonSchemaMetadata с аргументами Property, PropertyFilter, InstanceMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–11

```
10 Возвращает FJsonSchemaGeneratorEditor::FPropertyToJsonSchemaMetadata(Property, PropertyFilter, InstanceMemory)
```

<a id="sym-1041504"></a>

## FJsonUtilitiesEditorModularFeature::UStructToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonUtilitiesEditorModularFeature.cpp, строка 13 · function

```
FJsonSchemaEditorMetadata FJsonUtilitiesEditorModularFeature::UStructToJsonSchemaMetadata(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory) const
```

Возвращает результат FJsonSchemaGeneratorEditor::UStructToJsonSchemaMetadata с аргументами Struct, PropertyFilter, InstanceMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–17

```
16 Возвращает FJsonSchemaGeneratorEditor::UStructToJsonSchemaMetadata(Struct, PropertyFilter, InstanceMemory)
```

<a id="sym-1041505"></a>

## FJsonUtilitiesEditorModularFeature::FPropertyToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonUtilitiesEditorModularFeature.h, строка 15 · prototype

```
FJsonSchemaEditorMetadata FJsonUtilitiesEditorModularFeature::FPropertyToJsonSchemaMetadata(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041503)

<a id="sym-1041506"></a>

## FJsonUtilitiesEditorModularFeature::UStructToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Private/JsonUtilitiesEditorModularFeature.h, строка 18 · prototype

```
FJsonSchemaEditorMetadata FJsonUtilitiesEditorModularFeature::UStructToJsonSchemaMetadata(TNotNull<const UStruct * >,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041504)

<a id="sym-1041507"></a>

## FJsonUtilitiesEditorModule::StartupModule

Source/Editor/JsonUtilitiesEditor/Private/JsonUtilitiesEditorModule.cpp, строка 14 · function

```
void FJsonUtilitiesEditorModule::StartupModule()
```

AST · строки 14–20

```
16 Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>(TEXT("JsonUtilities"))
18 Записывает в ModularFeature значение MakeUnique<FJsonUtilitiesEditorModularFeature>()
19 Вызывает IModularFeatures::Get().RegisterModularFeature(IJsonUtilitiesModularFeature::Name, ModularFeature.Get())
```

<a id="sym-1041508"></a>

## FJsonUtilitiesEditorModule::ShutdownModule

Source/Editor/JsonUtilitiesEditor/Private/JsonUtilitiesEditorModule.cpp, строка 22 · function

```
void FJsonUtilitiesEditorModule::ShutdownModule()
```

AST · строки 22–29

```
24 Если (ModularFeature.IsValid())
26   Вызывает IModularFeatures::Get().UnregisterModularFeature(IJsonUtilitiesModularFeature::Name, ModularFeature.Get())
27   Вызывает ModularFeature.Reset()
```

<a id="sym-1041509"></a>

## FJsonSchemaGeneratorEditor::FPropertyToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Public/JsonSchema/JsonSchemaGeneratorEditor.h, строка 24 · prototype

```
FJsonSchemaEditorMetadata FJsonSchemaGeneratorEditor::FPropertyToJsonSchemaMetadata(TNotNull<const FProperty * > Property,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041501)

Комментарий исходника

```
Usually not called by a developer directly. Used by the Runtime module via the Module Feature.

@param Property The property to collect metadata for.
@param PropertyFilter Determines how to filter collected struct and property data.
@param InstanceMemory When set allows specs to be generated from FInstancedStruct and FInstancedPropertyBag.
@return The collected property metadata.
```

<a id="sym-1041510"></a>

## FJsonSchemaGeneratorEditor::UStructToJsonSchemaMetadata

Source/Editor/JsonUtilitiesEditor/Public/JsonSchema/JsonSchemaGeneratorEditor.h, строка 82 · prototype

```
FJsonSchemaEditorMetadata FJsonSchemaGeneratorEditor::UStructToJsonSchemaMetadata(TNotNull<const UStruct * > Struct,const FJsonSchemaPropertyFilter & PropertyFilter,const void * InstanceMemory)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041502)

Комментарий исходника

```
Usually not called by a developer directly. Used by the Runtime module via the Module Feature.

Recursively walks Struct's property hierarchy, collecting editor-only meta-data like
tooltips and other Meta values, returning them in the cookable metadata.

e.g:

	// Details for a person
	USTRUCT()
	struct FPerson
	{
		GENERATED_BODY()

		// Full name
		UPROPERTY()
		FString Name;

		// How old they are
		UPROPERTY(meta = (ClampMin = "1"))
		int32 Age;
	}

	// A family of people
	USTRUCT()
	struct FFamily
	{
		// Members of this family
		UPROPERTY()
		TArray<FPerson> Members; 
	}

	-> metadata:
		description -> "A family of people"
		PropertyMetadata ->
			Members = "Members of this family"
			Members.Name = "Full name"
			Members.Age = "How old they are" (ClampMin = 1)

Note: When Struct is a UFunction, function parameter descriptions will be harvested from doxygen markup in the function comment e.g:

	// Returns the best friend of the given person
	// Person: The person to find the best friend of
		UFUNCTION()
		FPerson GetBestFriend(const FPerson& Person)

		-> metadata:
		description -> "Returns the best friend of the given person"
		PropertyMetadata -> Person -> "The person to find the best friend of"

@param Struct The type to collect property data for. Can be either UScriptStruct, UClass or UFunction.
@param PropertyFilter Determines how to filter collected struct and property data.
@param InstanceMemory When set allows specs to be generated from FInstancedStruct and FInstancedPropertyBag.
@return The collected property metadata.
```

<a id="sym-1041511"></a>

## FFavoritedBlueprintPaletteItem::GENERATED_USTRUCT_BODY

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 31 · prototype

```
FFavoritedBlueprintPaletteItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1041512"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 43 · prototype

```
UE_API FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(FString const & SerializedAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043624)

Комментарий исходника

```
Sometime favorites can be coming from user edited .ini files, so this 
converts that readable text into a favorite (since the strings are user 
generated, there could be some error, so sure to check its validity).

@param  SerializedAction		A string representing a serialized favorite.
```

<a id="sym-1041513"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 51 · prototype

```
UE_API FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(const FEdGraphSchemaAction & InPaletteAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043626)

Комментарий исходника

```
Constructs a favorite from the specified palette action (some palette actions
cannot be favorited, so make sure to check its validity).

@param  PaletteAction	The action you wish to favorite.
```

<a id="sym-1041514"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 54 · prototype

```
UE_API FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(TSharedPtr<FEdGraphSchemaAction> PaletteAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043625)

<a id="sym-1041515"></a>

## FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 62 · prototype

```
UE_API FFavoritedBlueprintPaletteItem::FFavoritedBlueprintPaletteItem(UBlueprintNodeSpawner const * BlueprintAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043627)

Комментарий исходника

```
@param  BlueprintAction	
@return
```

<a id="sym-1041516"></a>

## FFavoritedBlueprintPaletteItem::IsValid

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 70 · prototype

```
UE_API bool FFavoritedBlueprintPaletteItem::IsValid() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043628)

Комментарий исходника

```
Sometimes we're not able to construct favorites from specified actions, 
so this provides us a way to check this item's validity.

@return True if this favorite is valid (refers to a specific node), false if not.
```

<a id="sym-1041517"></a>

## FFavoritedBlueprintPaletteItem::operator ==

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 78 · prototype

```
UE_API bool FFavoritedBlueprintPaletteItem::operator ==(FFavoritedBlueprintPaletteItem const & Rhs) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043629)

Комментарий исходника

```
Checks to see if this favorite matches the specified one.

@param  Rhs	The other favorite you want to compare with.
@return True if this favorite matches the other one, false if not.
```

<a id="sym-1041518"></a>

## FFavoritedBlueprintPaletteItem::operator ==

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 87 · prototype

```
UE_API bool FFavoritedBlueprintPaletteItem::operator ==(TSharedPtr<FEdGraphSchemaAction> PaletteAction) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043630)

Комментарий исходника

```
Checks to see if this favorite represents the supplied ed-graph action 
(so we can match them together, and construct a favorites list).

@param  PaletteAction	The action you want to compare with.
@return True if this favorite represents the specified action, false if not.
```

<a id="sym-1041519"></a>

## FFavoritedBlueprintPaletteItem::ToString

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 95 · prototype

```
UE_API FString const & FFavoritedBlueprintPaletteItem::ToString() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043631)

Комментарий исходника

```
We want to be able to specify some of these in .ini files, so let we have
to have a readable string representation for them.

@return A string representation of this item.
```

<a id="sym-1041520"></a>

## UBlueprintPaletteFavorites::PostInitProperties

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 112 · prototype

```
UE_API void UBlueprintPaletteFavorites::PostInitProperties()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043633)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1041521"></a>

## UBlueprintPaletteFavorites::PostEditChangeProperty

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 113 · prototype

```
UE_API void UBlueprintPaletteFavorites::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043634)

<a id="sym-1041522"></a>

## UBlueprintPaletteFavorites::CanBeFavorited

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 123 · prototype

```
UE_API bool UBlueprintPaletteFavorites::CanBeFavorited(TSharedPtr<FEdGraphSchemaAction> PaletteAction) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043635)

Комментарий исходника

```
Not all palette actions can be turned into a favorite. This method is
meant to catch those cases.

@param  PaletteAction	The action you wish to check.
@return True if the action can be turned into a favorite, false if not.
```

<a id="sym-1041523"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 132 · prototype

```
UE_API bool UBlueprintPaletteFavorites::IsFavorited(TSharedPtr<FEdGraphSchemaAction> PaletteAction) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043636)

Комментарий исходника

```
This method can be used to see if a specified action is already favorited 
by the user.

@param  PaletteAction	The action you wish to check.
@return True if this action is already favorited, false if it not.
```

<a id="sym-1041524"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 133 · prototype

```
UE_API bool UBlueprintPaletteFavorites::IsFavorited(const FEdGraphSchemaAction & InCurrentAction) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043637)

<a id="sym-1041525"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 141 · prototype

```
UE_API bool UBlueprintPaletteFavorites::IsFavorited(FBlueprintActionInfo & BlueprintAction) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043638)

Комментарий исходника

```
@param  BlueprintAction	
@return
```

<a id="sym-1041526"></a>

## UBlueprintPaletteFavorites::IsFavorited

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 149 · prototype

```
UE_API bool UBlueprintPaletteFavorites::IsFavorited(UBlueprintNodeSpawner const * BlueprintAction) const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043639)

Комментарий исходника

```
@param  BlueprintAction	
@return
```

<a id="sym-1041527"></a>

## UBlueprintPaletteFavorites::AddFavorite

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 158 · prototype

```
UE_API void UBlueprintPaletteFavorites::AddFavorite(TSharedPtr<FEdGraphSchemaAction> PaletteAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043640)

Комментарий исходника

```
Adds the specified action to the current favorites list (fails if the action
action can't be favorited, or if the favorite already exists). Will also 
convert the user's profile to a custom one (if it isn't already).

@param  PaletteAction	The action you wish to add.
```

<a id="sym-1041528"></a>

## UBlueprintPaletteFavorites::AddFavorites

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 166 · prototype

```
UE_API void UBlueprintPaletteFavorites::AddFavorites(TArray<TSharedPtr<FEdGraphSchemaAction>> PaletteActions)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043641)

Комментарий исходника

```
Adds the specified actions to the current favorites list. Will also 
convert the user's profile to a custom one (if it isn't already).

@param  PaletteActions	An array of action you wish to add.
```

<a id="sym-1041529"></a>

## UBlueprintPaletteFavorites::RemoveFavorite

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 175 · prototype

```
UE_API void UBlueprintPaletteFavorites::RemoveFavorite(TSharedPtr<FEdGraphSchemaAction> PaletteAction)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043642)

Комментарий исходника

```
Removes the specified action to the current favorites list (if it's 
there). Will also convert the user's profile to a custom one (if it isn't 
already).

@param  PaletteAction	The action you wish to remove.
```

<a id="sym-1041530"></a>

## UBlueprintPaletteFavorites::RemoveFavorites

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 183 · prototype

```
UE_API void UBlueprintPaletteFavorites::RemoveFavorites(TArray<TSharedPtr<FEdGraphSchemaAction>> PaletteActions)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043643)

Комментарий исходника

```
Remove the specified actions from the current favorites list. Will also 
convert the user's profile to a custom one (if it isn't already).

@param  PaletteActions	An array of action you wish to remove.
```

<a id="sym-1041531"></a>

## UBlueprintPaletteFavorites::LoadProfile

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 191 · prototype

```
UE_API void UBlueprintPaletteFavorites::LoadProfile(FString const & ProfileName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043644)

Комментарий исходника

```
Throws out all current favorites and loads in ones for the specified 
profile (explicitly laid out in the editor .ini file).

@param  ProfileName	The name of the profile you wish to load.
```

<a id="sym-1041532"></a>

## UBlueprintPaletteFavorites::IsUsingCustomProfile

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 199 · prototype

```
UE_API bool UBlueprintPaletteFavorites::IsUsingCustomProfile() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043645)

Комментарий исходника

```
Provides any easy way to see if the user is currently using their own
manual profile (one they set up through the tool).

@return True if the user is using their own profile, false if it is a predefined one.
```

<a id="sym-1041533"></a>

## UBlueprintPaletteFavorites::GetCurrentProfile

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 207 · prototype

```
UE_API FString const & UBlueprintPaletteFavorites::GetCurrentProfile() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043646)

Комментарий исходника

```
Gets the user's currently set profile. If the user hasn't manually set 
one themselves, then it'll return the default profile identifier.

@return A string name, representing the currently set profile (defined in the editor .ini file)
```

<a id="sym-1041534"></a>

## UBlueprintPaletteFavorites::ClearAllFavorites

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 213 · prototype

```
UE_API void UBlueprintPaletteFavorites::ClearAllFavorites()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043647)

Комментарий исходника

```
Removes every single favorite and sets the user's profile to a custom one
(if it isn't already).
```

<a id="sym-1041535"></a>

## UBlueprintPaletteFavorites::DECLARE_EVENT

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 219 · prototype

```
UBlueprintPaletteFavorites::DECLARE_EVENT(UBlueprintPaletteFavorites,FBlueprintFavoritesUpdatedEvent)
```

Явное объявление · строки 219–219

```
Объявляет событие. Аргументы объявления — (UBlueprintPaletteFavorites,FBlueprintFavoritesUpdatedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1041536"></a>

## UBlueprintPaletteFavorites::GetDefaultProfileId

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 229 · prototype

```
UE_API FString const & UBlueprintPaletteFavorites::GetDefaultProfileId() const
```

[Разбор связанной реализации](symbols-1044.md#sym-1043648)

Комментарий исходника

```
Gets the default profile id specified by the user's .ini file (so we can 
easily change it without modifying code).

@return A string name, representing the default profile (defined in the editor .ini file)
```

<a id="sym-1041537"></a>

## UBlueprintPaletteFavorites::LoadSetProfile

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 235 · prototype

```
UE_API void UBlueprintPaletteFavorites::LoadSetProfile()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043649)

Комментарий исходника

```
Throws out all current favorites and loads in ones for specified by 
CurrentProfile.
```

<a id="sym-1041538"></a>

## UBlueprintPaletteFavorites::LoadCustomFavorites

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 241 · prototype

```
UE_API void UBlueprintPaletteFavorites::LoadCustomFavorites()
```

[Разбор связанной реализации](symbols-1044.md#sym-1043650)

Комментарий исходника

```
Fills the CurrentFavorites array with items that have been loaded into 
the CustomFavorites array.
```

<a id="sym-1041539"></a>

## UBlueprintPaletteFavorites::SetProfile

Source/Editor/Kismet/Classes/BlueprintPaletteFavorites.h, строка 249 · prototype

```
UE_API void UBlueprintPaletteFavorites::SetProfile(FString const & NewProfileName)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043651)

Комментарий исходника

```
Modifies the CurrentProfile member, but flags the property as edited so 
that it invokes a save of the config.

@param  NewProfileName	The new profile that you want favorites saved with.
```

<a id="sym-1041540"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Kismet/Internal/Blueprints/BlueprintDependencies.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCookBlueprint,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1041541"></a>

## UE::Private::BlueprintDependencies::RecordCookDependencies

Source/Editor/Kismet/Internal/Blueprints/BlueprintDependencies.h, строка 49 · prototype

```
UE::Cook::FCookDependency UE::Private::BlueprintDependencies::RecordCookDependencies(const UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1044.md#sym-1043716)

<a id="sym-1041542"></a>

## IDiffControl::~IDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 27 · prototype

```
IDiffControl::~IDiffControl()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1041543"></a>

## IDiffControl::Tick

Source/Editor/Kismet/Internal/DiffControl.h, строка 29 · function

```
void IDiffControl::Tick()
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1041544"></a>

## IDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 32 · prototype

```
void IDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1041545"></a>

## IDiffControl::GenerateSimpleDiffWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 35 · prototype

```
TSharedRef<SWidget> IDiffControl::GenerateSimpleDiffWidget(FText DiffText)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044109)

<a id="sym-1041546"></a>

## IDiffControl::GenerateObjectDiffWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 36 · prototype

```
TSharedRef<SWidget> IDiffControl::GenerateObjectDiffWidget(FSingleObjectDiffEntry DiffEntry,FText ObjectName)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044110)

<a id="sym-1041547"></a>

## IDiffControl::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 39 · prototype

```
void IDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const UObject * OldObject,const UObject * NewObject)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044111)

Комментарий исходника

```
to support comment posting, set this to the tree view that contains the comments.
```

<a id="sym-1041548"></a>

## IDiffControl::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 40 · prototype

```
void IDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<const UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044112)

<a id="sym-1041549"></a>

## IDiffControl::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 41 · function

```
void IDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1041550"></a>

## IDiffControl::GenerateCategoryCommentTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 45 · prototype

```
void IDiffControl::GenerateCategoryCommentTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> &,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences,FString CategoryKey)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044113)

Комментарий исходника

```
to be called at the end of GenerateTreeEntries if you want this diff control to support review comments
```

<a id="sym-1041551"></a>

## FMyBlueprintDiffControl::FMyBlueprintDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 54 · prototype

```
FMyBlueprintDiffControl::FMyBlueprintDiffControl(const UBlueprint * InOldBlueprint,const UBlueprint * InNewBlueprint,FOnDiffEntryFocused InSelectionCallback)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044114)

<a id="sym-1041552"></a>

## FMyBlueprintDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 56 · prototype

```
void FMyBlueprintDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044115)

<a id="sym-1041553"></a>

## FMyBlueprintDiffControl::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 59 · prototype

```
void FMyBlueprintDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044116)

Комментарий исходника

```
to support comment posting, set this to the tree view that contains the comments.
```

<a id="sym-1041554"></a>

## FSCSDiffControl::FSCSDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 74 · prototype

```
FSCSDiffControl::FSCSDiffControl(const UBlueprint * InOldBlueprint,const UBlueprint * InNewBlueprint,FOnDiffEntryFocused InSelectionCallback)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044117)

<a id="sym-1041555"></a>

## FSCSDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 76 · prototype

```
void FSCSDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044118)

<a id="sym-1041556"></a>

## FSCSDiffControl::OldTreeWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 78 · function

```
TSharedRef<SWidget> FSCSDiffControl::OldTreeWidget()
```

Возвращает результат OldSCS.TreeWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает OldSCS.TreeWidget()
```

<a id="sym-1041557"></a>

## FSCSDiffControl::NewTreeWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 79 · function

```
TSharedRef<SWidget> FSCSDiffControl::NewTreeWidget()
```

Возвращает результат NewSCS.TreeWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает NewSCS.TreeWidget()
```

<a id="sym-1041558"></a>

## FSCSDiffControl::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 82 · prototype

```
void FSCSDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044121)

Комментарий исходника

```
to support comment posting, set this to the tree view that contains the comments.
```

<a id="sym-1041559"></a>

## FDetailsDiffControl::FDetailsDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 96 · prototype

```
FDetailsDiffControl::FDetailsDiffControl(const UObject * InOldObject,const UObject * InNewObject,FOnDiffEntryFocused InSelectionCallback,bool bPopulateOutTreeEntries)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044122)

<a id="sym-1041560"></a>

## FDetailsDiffControl::~FDetailsDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 97 · prototype

```
FDetailsDiffControl::~FDetailsDiffControl()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044123)

<a id="sym-1041561"></a>

## FDetailsDiffControl::Tick

Source/Editor/Kismet/Internal/DiffControl.h, строка 99 · prototype

```
void FDetailsDiffControl::Tick()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044124)

<a id="sym-1041562"></a>

## FDetailsDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 101 · prototype

```
void FDetailsDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044125)

<a id="sym-1041563"></a>

## FDetailsDiffControl::GenerateTreeEntriesWithoutComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 102 · prototype

```
void FDetailsDiffControl::GenerateTreeEntriesWithoutComments(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044126)

<a id="sym-1041564"></a>

## FDetailsDiffControl::InsertObject

Source/Editor/Kismet/Internal/DiffControl.h, строка 104 · prototype

```
TSharedRef<IDetailsView> FDetailsDiffControl::InsertObject(const UObject * Object,bool bScrollbarOnLeft=false,int32 Index=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044131)

<a id="sym-1041565"></a>

## FDetailsDiffControl::GetDetailsWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 105 · prototype

```
TSharedRef<IDetailsView> FDetailsDiffControl::GetDetailsWidget(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044132)

<a id="sym-1041566"></a>

## FDetailsDiffControl::TryGetDetailsWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 106 · prototype

```
TSharedPtr<IDetailsView> FDetailsDiffControl::TryGetDetailsWidget(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044133)

<a id="sym-1041567"></a>

## FDetailsDiffControl::GetDifferencesWithLeft

Source/Editor/Kismet/Internal/DiffControl.h, строка 107 · prototype

```
TSharedPtr<FAsyncDetailViewDiff> FDetailsDiffControl::GetDifferencesWithLeft(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044134)

<a id="sym-1041568"></a>

## FDetailsDiffControl::GetDifferencesWithRight

Source/Editor/Kismet/Internal/DiffControl.h, строка 108 · prototype

```
TSharedPtr<FAsyncDetailViewDiff> FDetailsDiffControl::GetDifferencesWithRight(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044135)

<a id="sym-1041569"></a>

## FDetailsDiffControl::IndexOfObject

Source/Editor/Kismet/Internal/DiffControl.h, строка 109 · prototype

```
int32 FDetailsDiffControl::IndexOfObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044136)

<a id="sym-1041570"></a>

## FDetailsDiffControl::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 112 · prototype

```
void FDetailsDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044130)

Комментарий исходника

```
to support comment posting, set this to the tree view that contains the comments.
```

<a id="sym-1041571"></a>

## FDetailsDiffControl::OnSelectDiffEntry

Source/Editor/Kismet/Internal/DiffControl.h, строка 118 · prototype

```
void FDetailsDiffControl::OnSelectDiffEntry(FPropertySoftPath PropertyName)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044137)

<a id="sym-1041572"></a>

## FDetailsDiffControl::GetLinkedScrollRateAttribute

Source/Editor/Kismet/Internal/DiffControl.h, строка 119 · prototype

```
TAttribute<TArray<FVector2f>> FDetailsDiffControl::GetLinkedScrollRateAttribute(const TSharedRef<IDetailsView> & OldDetailsView,const TSharedRef<IDetailsView> & NewDetailsView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044138)

<a id="sym-1041573"></a>

## FDetailsDiffControl::GetLinkedScrollRate

Source/Editor/Kismet/Internal/DiffControl.h, строка 123 · prototype

```
TArray<FVector2f> FDetailsDiffControl::GetLinkedScrollRate(TSharedRef<IDetailsView> LeftDetailsView,TSharedRef<IDetailsView> RightDetailsView) const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044139)

Комментарий исходника

```
helper function that analyzes two details views and determines the rate they should scroll relative to one another to be in sync
```

<a id="sym-1041574"></a>

## FDetailsDiffControl::HandlePropertiesChanged

Source/Editor/Kismet/Internal/DiffControl.h, строка 125 · prototype

```
void FDetailsDiffControl::HandlePropertiesChanged()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044140)

<a id="sym-1041575"></a>

## FDetailsDiffControl::operator =

Source/Editor/Kismet/Internal/DiffControl.h, строка 127 · prototype

```
FDetailsDiffControl & FDetailsDiffControl::operator =(const FDetailsDiffControl &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1041576"></a>

## FDetailsDiffControl::FDetailsDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 128 · prototype

```
FDetailsDiffControl::FDetailsDiffControl(const FDetailsDiffControl &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1041577"></a>

## FDetailsDiffControl::operator =

Source/Editor/Kismet/Internal/DiffControl.h, строка 129 · prototype

```
FDetailsDiffControl & FDetailsDiffControl::operator =(FDetailsDiffControl &&)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1041578"></a>

## FDetailsDiffControl::FDetailsDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 130 · prototype

```
FDetailsDiffControl::FDetailsDiffControl(FDetailsDiffControl &&)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1041579"></a>

## FCDODiffControl::FCDODiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 154 · prototype

```
FCDODiffControl::FCDODiffControl(const UObject * InOldObject,const UObject * InNewObject,FOnDiffEntryFocused InSelectionCallback)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044141)

<a id="sym-1041580"></a>

## FCDODiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 156 · prototype

```
void FCDODiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044142)

<a id="sym-1041581"></a>

## FClassSettingsDiffControl::FClassSettingsDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 163 · prototype

```
FClassSettingsDiffControl::FClassSettingsDiffControl(const UObject * InOldObject,const UObject * InNewObject,FOnDiffEntryFocused InSelectionCallback)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044143)

<a id="sym-1041582"></a>

## FClassSettingsDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 165 · prototype

```
void FClassSettingsDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044144)

<a id="sym-1041583"></a>

## FBlueprintTypeDiffControl::FSubObjectDiff::FSubObjectDiff

Source/Editor/Kismet/Internal/DiffControl.h, строка 178 · function

```
FBlueprintTypeDiffControl::FSubObjectDiff::FSubObjectDiff(const FDiffSingleResult & InSourceResult,const UObject * OldObject,const UObject * NewObject)
```

AST · строки 178–182

```
179 Инициализирует — : SourceResult(InSourceResult) , OldDetails(OldObject) , NewDetails(NewObject)
182 Пустое тело функции.
```

<a id="sym-1041584"></a>

## FBlueprintTypeDiffControl::FDiffCustomObject::FDiffCustomObject

Source/Editor/Kismet/Internal/DiffControl.h, строка 190 · function

```
FBlueprintTypeDiffControl::FDiffCustomObject::FDiffCustomObject(const FDiffSingleResult & InSourceResult,TSharedPtr<IDiffCustomObject> DiffWidget)
```

AST · строки 190–193

```
191 Инициализирует — : SourceResult(InSourceResult) , DiffWidget(DiffWidget)
193 Пустое тело функции.
```

<a id="sym-1041585"></a>

## FBlueprintTypeDiffControl::FBlueprintTypeDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 196 · prototype

```
FBlueprintTypeDiffControl::FBlueprintTypeDiffControl(const UBlueprint * InBlueprintOld,const UBlueprint * InBlueprintNew,FOnDiffEntryFocused InSelectionCallback)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044145)

<a id="sym-1041586"></a>

## FBlueprintTypeDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 199 · prototype

```
void FBlueprintTypeDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044146)

Комментарий исходника

```
Generate difference tree widgets
```

<a id="sym-1041587"></a>

## FBlueprintTypeDiffControl::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 202 · prototype

```
void FBlueprintTypeDiffControl::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044147)

Комментарий исходника

```
to support comment posting, set this to the tree view that contains the comments.
```

<a id="sym-1041588"></a>

## FBlueprintTypeDiffControl::GenerateCategoryWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 216 · prototype

```
TSharedRef<SWidget> FBlueprintTypeDiffControl::GenerateCategoryWidget(bool bHasRealDiffs)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044148)

Комментарий исходника

```
Generate Widget for top category
```

<a id="sym-1041589"></a>

## FBlueprintTypeDiffControl::BuildDiffSourceArray

Source/Editor/Kismet/Internal/DiffControl.h, строка 219 · prototype

```
void FBlueprintTypeDiffControl::BuildDiffSourceArray()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044149)

Комментарий исходника

```
Build up the Diff Source Array
```

<a id="sym-1041590"></a>

## FBlueprintTypeDiffControl::OnSelectSubobjectDiff

Source/Editor/Kismet/Internal/DiffControl.h, строка 222 · prototype

```
void FBlueprintTypeDiffControl::OnSelectSubobjectDiff(FPropertySoftPath Identifier,TSharedPtr<FSubObjectDiff> SubObjectDiff)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044152)

Комментарий исходника

```
Handle selecting a diff
```

<a id="sym-1041591"></a>

## FBlueprintTypeDiffControl::OnSelectDiffCustomObject

Source/Editor/Kismet/Internal/DiffControl.h, строка 225 · prototype

```
void FBlueprintTypeDiffControl::OnSelectDiffCustomObject(TSharedPtr<IDiffCustomProperty> CustomProperty,TSharedPtr<FDiffCustomObject> DiffCustomObject)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044153)

Комментарий исходника

```
Handle selecting a custom object diff
```

<a id="sym-1041592"></a>

## FGraphToDiff::FGraphToDiff

Source/Editor/Kismet/Internal/DiffControl.h, строка 247 · prototype

```
FGraphToDiff::FGraphToDiff(SBlueprintDiff * DiffWidget,UEdGraph * GraphOld,UEdGraph * GraphNew,const FRevisionInfo & RevisionOld,const FRevisionInfo & RevisionNew)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044154)

<a id="sym-1041593"></a>

## FGraphToDiff::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 251 · prototype

```
void FGraphToDiff::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044156)

Комментарий исходника

```
Add widgets to the differences tree
```

<a id="sym-1041594"></a>

## FGraphToDiff::GetGraphOld

Source/Editor/Kismet/Internal/DiffControl.h, строка 254 · prototype

```
UEdGraph * FGraphToDiff::GetGraphOld() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044157)

Комментарий исходника

```
Get old(left) graph
```

<a id="sym-1041595"></a>

## FGraphToDiff::GetGraphNew

Source/Editor/Kismet/Internal/DiffControl.h, строка 257 · prototype

```
UEdGraph * FGraphToDiff::GetGraphNew() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044158)

Комментарий исходника

```
Get new(right) graph
```

<a id="sym-1041596"></a>

## FGraphToDiff::EnableComments

Source/Editor/Kismet/Internal/DiffControl.h, строка 260 · prototype

```
void FGraphToDiff::EnableComments(TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044159)

Комментарий исходника

```
to support comment posting, set this to the tree view that contains the comments.
```

<a id="sym-1041597"></a>

## FGraphToDiff::GetToolTip

Source/Editor/Kismet/Internal/DiffControl.h, строка 271 · prototype

```
FText FGraphToDiff::GetToolTip()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044160)

Комментарий исходника

```
Get tooltip for category
```

<a id="sym-1041598"></a>

## FGraphToDiff::GenerateCategoryWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 274 · prototype

```
TSharedRef<SWidget> FGraphToDiff::GenerateCategoryWidget()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044161)

Комментарий исходника

```
Generate Widget for category list
```

<a id="sym-1041599"></a>

## FGraphToDiff::OnGraphChanged

Source/Editor/Kismet/Internal/DiffControl.h, строка 277 · prototype

```
void FGraphToDiff::OnGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044163)

Комментарий исходника

```
Called when the Newer Graph is modified
```

<a id="sym-1041600"></a>

## FGraphToDiff::BuildDiffSourceArray

Source/Editor/Kismet/Internal/DiffControl.h, строка 280 · prototype

```
void FGraphToDiff::BuildDiffSourceArray()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044162)

Комментарий исходника

```
Build up the Diff Source Array
```

<a id="sym-1041601"></a>

## FCommentTreeEntry::FCommentTreeEntry

Source/Editor/Kismet/Internal/DiffControl.h, строка 301 · prototype

```
FCommentTreeEntry::FCommentTreeEntry(TWeakPtr<FReviewCommentsDiffControl> InCommentsControl,const FReviewComment & InComment,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & InChildren)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044165)

<a id="sym-1041602"></a>

## FCommentTreeEntry::Make

Source/Editor/Kismet/Internal/DiffControl.h, строка 303 · prototype

```
TSharedRef<FCommentTreeEntry> FCommentTreeEntry::Make(TWeakPtr<FReviewCommentsDiffControl> CommentsControl,const FReviewComment & Comment,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & Children={})
```

[Разбор связанной реализации](symbols-1045.md#sym-1044167)

<a id="sym-1041603"></a>

## FCommentTreeEntry::GetCommentIDChecked

Source/Editor/Kismet/Internal/DiffControl.h, строка 305 · prototype

```
int32 FCommentTreeEntry::GetCommentIDChecked() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044168)

<a id="sym-1041604"></a>

## FCommentTreeEntry::AwaitCommentPost

Source/Editor/Kismet/Internal/DiffControl.h, строка 306 · prototype

```
void FCommentTreeEntry::AwaitCommentPost()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044169)

<a id="sym-1041605"></a>

## FCommentTreeEntry::CreateWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 309 · prototype

```
TSharedRef<SWidget> FCommentTreeEntry::CreateWidget()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044170)

Комментарий исходника

```
FBlueprintDifferenceTreeEntry callbacks
```

<a id="sym-1041606"></a>

## FCommentTreeEntry::IsCommentTextBoxReadonly

Source/Editor/Kismet/Internal/DiffControl.h, строка 312 · prototype

```
bool FCommentTreeEntry::IsCommentTextBoxReadonly() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044174)

Комментарий исходника

```
slate callbacks
```

<a id="sym-1041607"></a>

## FCommentTreeEntry::OnClickReply

Source/Editor/Kismet/Internal/DiffControl.h, строка 313 · prototype

```
FReply FCommentTreeEntry::OnClickReply()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044175)

<a id="sym-1041608"></a>

## FCommentTreeEntry::OnClickEdit

Source/Editor/Kismet/Internal/DiffControl.h, строка 314 · prototype

```
FReply FCommentTreeEntry::OnClickEdit()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044176)

<a id="sym-1041609"></a>

## FCommentTreeEntry::OnLikeToggle

Source/Editor/Kismet/Internal/DiffControl.h, строка 315 · prototype

```
FReply FCommentTreeEntry::OnLikeToggle()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044177)

<a id="sym-1041610"></a>

## FCommentTreeEntry::GetLikeTooltip

Source/Editor/Kismet/Internal/DiffControl.h, строка 316 · prototype

```
FText FCommentTreeEntry::GetLikeTooltip() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044179)

<a id="sym-1041611"></a>

## FCommentTreeEntry::GetLikeIcon

Source/Editor/Kismet/Internal/DiffControl.h, строка 317 · prototype

```
const FSlateBrush * FCommentTreeEntry::GetLikeIcon() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044180)

<a id="sym-1041612"></a>

## FCommentTreeEntry::GetUsernameColor

Source/Editor/Kismet/Internal/DiffControl.h, строка 318 · prototype

```
FSlateColor FCommentTreeEntry::GetUsernameColor() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044181)

<a id="sym-1041613"></a>

## FCommentTreeEntry::GetLikeIconColor

Source/Editor/Kismet/Internal/DiffControl.h, строка 319 · prototype

```
FSlateColor FCommentTreeEntry::GetLikeIconColor() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044182)

<a id="sym-1041614"></a>

## FCommentTreeEntry::GetEditReplyButtonGroupVisibility

Source/Editor/Kismet/Internal/DiffControl.h, строка 320 · prototype

```
EVisibility FCommentTreeEntry::GetEditReplyButtonGroupVisibility() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044183)

<a id="sym-1041615"></a>

## FCommentTreeEntry::GetEditButtonVisibility

Source/Editor/Kismet/Internal/DiffControl.h, строка 321 · prototype

```
EVisibility FCommentTreeEntry::GetEditButtonVisibility() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044184)

<a id="sym-1041616"></a>

## FCommentTreeEntry::GetSubmitCancelButtonGroupVisibility

Source/Editor/Kismet/Internal/DiffControl.h, строка 322 · prototype

```
EVisibility FCommentTreeEntry::GetSubmitCancelButtonGroupVisibility() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044185)

<a id="sym-1041617"></a>

## FCommentTreeEntry::IsSubmitButtonEnabled

Source/Editor/Kismet/Internal/DiffControl.h, строка 323 · prototype

```
bool FCommentTreeEntry::IsSubmitButtonEnabled() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044186)

<a id="sym-1041618"></a>

## FCommentTreeEntry::OnEditSubmitClicked

Source/Editor/Kismet/Internal/DiffControl.h, строка 324 · prototype

```
FReply FCommentTreeEntry::OnEditSubmitClicked()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044187)

<a id="sym-1041619"></a>

## FCommentTreeEntry::OnEditCancelClicked

Source/Editor/Kismet/Internal/DiffControl.h, строка 325 · prototype

```
FReply FCommentTreeEntry::OnEditCancelClicked()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044188)

<a id="sym-1041620"></a>

## FCommentTreeEntry::OnCommentPosted

Source/Editor/Kismet/Internal/DiffControl.h, строка 328 · prototype

```
void FCommentTreeEntry::OnCommentPosted(const FReviewComment & Comment)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044189)

Комментарий исходника

```
comment api callbacks
```

<a id="sym-1041621"></a>

## FCommentTreeEntry::GetCommentString

Source/Editor/Kismet/Internal/DiffControl.h, строка 330 · prototype

```
FString FCommentTreeEntry::GetCommentString() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044190)

<a id="sym-1041622"></a>

## FCommentTreeEntry::SetCommentString

Source/Editor/Kismet/Internal/DiffControl.h, строка 331 · prototype

```
void FCommentTreeEntry::SetCommentString(const FString & NewComment)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044191)

<a id="sym-1041623"></a>

## FCommentTreeEntry::HasCommentStringChanged

Source/Editor/Kismet/Internal/DiffControl.h, строка 334 · prototype

```
bool FCommentTreeEntry::HasCommentStringChanged() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044192)

Комментарий исходника

```
during a pending edit, returns whether the comment is different from the saved version
```

<a id="sym-1041624"></a>

## FCommentTreeEntry::IsEditMode

Source/Editor/Kismet/Internal/DiffControl.h, строка 336 · prototype

```
bool FCommentTreeEntry::IsEditMode() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044193)

<a id="sym-1041625"></a>

## FCommentTreeEntry::SetEditMode

Source/Editor/Kismet/Internal/DiffControl.h, строка 337 · prototype

```
void FCommentTreeEntry::SetEditMode(bool bIsEditMode)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044194)

<a id="sym-1041626"></a>

## FCommentDraftTreeEntry::FCommentDraftTreeEntry

Source/Editor/Kismet/Internal/DiffControl.h, строка 356 · prototype

```
FCommentDraftTreeEntry::FCommentDraftTreeEntry(TWeakPtr<FReviewCommentsDiffControl> InCommentsControl,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * InSiblings,int32 InReplyID=-1)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044195)

<a id="sym-1041627"></a>

## FCommentDraftTreeEntry::MakeCommentDraft

Source/Editor/Kismet/Internal/DiffControl.h, строка 357 · prototype

```
TSharedRef<FCommentDraftTreeEntry> FCommentDraftTreeEntry::MakeCommentDraft(TWeakPtr<FReviewCommentsDiffControl> CommentsControl,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * Siblings)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044196)

<a id="sym-1041628"></a>

## FCommentDraftTreeEntry::MakeReplyDraft

Source/Editor/Kismet/Internal/DiffControl.h, строка 358 · prototype

```
TSharedRef<FCommentDraftTreeEntry> FCommentDraftTreeEntry::MakeReplyDraft(TWeakPtr<FReviewCommentsDiffControl> CommentsControl,TSharedPtr<FCommentTreeEntry> InParent)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044197)

<a id="sym-1041629"></a>

## FCommentDraftTreeEntry::ReassignReplyParent

Source/Editor/Kismet/Internal/DiffControl.h, строка 360 · prototype

```
void FCommentDraftTreeEntry::ReassignReplyParent(TSharedPtr<FCommentTreeEntry> InParent)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044199)

<a id="sym-1041630"></a>

## FCommentDraftTreeEntry::GetCommentTextBox

Source/Editor/Kismet/Internal/DiffControl.h, строка 362 · function

```
TSharedPtr<SMultiLineEditableTextBox> FCommentDraftTreeEntry::GetCommentTextBox() const
```

AST · строки 362–362

```
362 Возвращает CommentTextBox
```

<a id="sym-1041631"></a>

## FCommentDraftTreeEntry::IsReply

Source/Editor/Kismet/Internal/DiffControl.h, строка 364 · prototype

```
bool FCommentDraftTreeEntry::IsReply() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044200)

<a id="sym-1041632"></a>

## FCommentDraftTreeEntry::CreateWidget

Source/Editor/Kismet/Internal/DiffControl.h, строка 367 · prototype

```
TSharedRef<SWidget> FCommentDraftTreeEntry::CreateWidget()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044201)

Комментарий исходника

```
FBlueprintDifferenceTreeEntry callbacks
```

<a id="sym-1041633"></a>

## FCommentDraftTreeEntry::IsPostButtonEnabled

Source/Editor/Kismet/Internal/DiffControl.h, строка 370 · prototype

```
bool FCommentDraftTreeEntry::IsPostButtonEnabled() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044202)

Комментарий исходника

```
slate callbacks
```

<a id="sym-1041634"></a>

## FCommentDraftTreeEntry::OnCommentPostClicked

Source/Editor/Kismet/Internal/DiffControl.h, строка 371 · prototype

```
FReply FCommentDraftTreeEntry::OnCommentPostClicked()
```

[Разбор связанной реализации](symbols-1045.md#sym-1044203)

<a id="sym-1041635"></a>

## FCommentDraftTreeEntry::ReassignSiblings

Source/Editor/Kismet/Internal/DiffControl.h, строка 373 · prototype

```
void FCommentDraftTreeEntry::ReassignSiblings(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * InSiblings,int32 InReplyID)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044198)

<a id="sym-1041636"></a>

## FReviewCommentsDiffControl::FReviewCommentsDiffControl

Source/Editor/Kismet/Internal/DiffControl.h, строка 390 · prototype

```
FReviewCommentsDiffControl::FReviewCommentsDiffControl(const FString & InCommentFilePath,TWeakPtr<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044204)

<a id="sym-1041637"></a>

## FReviewCommentsDiffControl::GenerateTreeEntries

Source/Editor/Kismet/Internal/DiffControl.h, строка 392 · prototype

```
void FReviewCommentsDiffControl::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044206)

<a id="sym-1041638"></a>

## FReviewCommentsDiffControl::SetCategory

Source/Editor/Kismet/Internal/DiffControl.h, строка 394 · prototype

```
void FReviewCommentsDiffControl::SetCategory(const FString & CategoryKey)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044208)

<a id="sym-1041639"></a>

## FReviewCommentsDiffControl::PostComment

Source/Editor/Kismet/Internal/DiffControl.h, строка 396 · prototype

```
void FReviewCommentsDiffControl::PostComment(FReviewComment & Comment)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044209)

<a id="sym-1041640"></a>

## FReviewCommentsDiffControl::DraftReply

Source/Editor/Kismet/Internal/DiffControl.h, строка 397 · prototype

```
void FReviewCommentsDiffControl::DraftReply(TSharedPtr<FCommentTreeEntry> ParentComment)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044212)

<a id="sym-1041641"></a>

## FReviewCommentsDiffControl::RebuildListView

Source/Editor/Kismet/Internal/DiffControl.h, строка 398 · prototype

```
void FReviewCommentsDiffControl::RebuildListView() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044214)

<a id="sym-1041642"></a>

## FReviewCommentsDiffControl::GetCommentFilePath

Source/Editor/Kismet/Internal/DiffControl.h, строка 400 · function

```
const FString & FReviewCommentsDiffControl::GetCommentFilePath()
```

Границы Ctags · строки 400–400

```
400 Возвращает CommentFilePath
```

<a id="sym-1041643"></a>

## FReviewCommentsDiffControl::GetCommentCategory

Source/Editor/Kismet/Internal/DiffControl.h, строка 401 · function

```
const FString & FReviewCommentsDiffControl::GetCommentCategory()
```

Границы Ctags · строки 401–401

```
401 Возвращает CommentCategory
```

<a id="sym-1041644"></a>

## FReviewCommentsDiffControl::GenerateCommentThreadRecursive

Source/Editor/Kismet/Internal/DiffControl.h, строка 404 · prototype

```
void FReviewCommentsDiffControl::GenerateCommentThreadRecursive(const FReviewComment & Comment,const TMap<int32,TArray<const FReviewComment * >> & CommentReplyMap,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044205)

<a id="sym-1041645"></a>

## UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCallee

Source/Editor/Kismet/Internal/ProjectUtilities/BuildTargetSet.h, строка 31 · prototype

```
FBuildTargetSet UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCallee(const UClass * Caller,const UFunction * Callee)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044708)

Комментарий исходника

```
Returns a FBuildTargetSet representing the set of targets that the caller supports, that the callee does not.

@param Caller	A class that intends to call the Callee
@param Callee	The function being called
@return			FBuildTargetSet representing the unsupported targets that a caller supports that the 
				callee does not - useful for detecting a caller that may exist on some target (e.g. client) 
				using a function that will not exist on said target.
```

<a id="sym-1041646"></a>

## UE::ProjectUtilities::FBuildTargetSet::LexToString

Source/Editor/Kismet/Internal/ProjectUtilities/BuildTargetSet.h, строка 34 · prototype

```
FString UE::ProjectUtilities::FBuildTargetSet::LexToString() const
```

[Разбор связанной реализации](symbols-1045.md#sym-1044709)

Комментарий исходника

```
@return			A String representation of this, useful for messaging to a user
```

<a id="sym-1041647"></a>

## UE::ProjectUtilities::FBuildTargetSet::FRIEND_ENUM_CLASS_FLAGS

Source/Editor/Kismet/Internal/ProjectUtilities/BuildTargetSet.h, строка 49 · prototype

```
UE::ProjectUtilities::FBuildTargetSet::FRIEND_ENUM_CLASS_FLAGS(EBuildTargetFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1041648"></a>

## UE::ProjectUtilities::FBuildTargetSet::GetSupportedTargetsForNativeClass

Source/Editor/Kismet/Internal/ProjectUtilities/BuildTargetSet.h, строка 51 · prototype

```
EBuildTargetFlags UE::ProjectUtilities::FBuildTargetSet::GetSupportedTargetsForNativeClass(const UClass * NativeClass)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044711)

<a id="sym-1041649"></a>

## UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCalleeImpl

Source/Editor/Kismet/Internal/ProjectUtilities/BuildTargetSet.h, строка 52 · prototype

```
EBuildTargetFlags UE::ProjectUtilities::FBuildTargetSet::GetCallerTargetsUnsupportedByCalleeImpl(EBuildTargetFlags CallerTargets,EBuildTargetFlags CalleeTargets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1041650"></a>

## UE::ProjectUtilities::ENUM_CLASS_FLAGS

Source/Editor/Kismet/Internal/ProjectUtilities/BuildTargetSet.h, строка 56 · prototype

```
UE::ProjectUtilities::ENUM_CLASS_FLAGS(FBuildTargetSet::EBuildTargetFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1041651"></a>

## UE::ProjectUtilities::FindModuleDescriptorHostType

Source/Editor/Kismet/Internal/ProjectUtilities/BuildTargetSet.h, строка 62 · prototype

```
const EHostType::Type UE::ProjectUtilities::FindModuleDescriptorHostType(const UPackage * ForNativePackage)
```

[Разбор связанной реализации](symbols-1045.md#sym-1044705)

Комментарий исходника

```
Given a native UPackage attempts to find the module descriptor host type, returning EHostType::Max 
if it cannot be determined.
```

<a id="sym-1041652"></a>

## UE::Reflection::DoesStaticFunctionSignatureMatch

Source/Editor/Kismet/Internal/Reflection/FunctionUtils.h, строка 31 · function

```
bool UE::Reflection::DoesStaticFunctionSignatureMatch(const UFunction * TestFunction)
```

AST · строки 31–35

```
33 Объявляет — using namespace UE::Private;
34 Возвращает TDoesStaticFunctionSignatureMatchImpl<T>::DoesMatch(TestFunction)
```

<a id="sym-1041653"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 101 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * Property)
```

AST · строки 101–118

```
103 Операция — using PropertyType = typename TCPPTypeToPropertyType<T>::PropertyType;
104 Если (TIsUHTUStruct<T>::value)
106   Объявляет — const PropertyType* SP = CastField<PropertyType>(Property);
107   Возвращает SP && SP->Struct == T::StaticStruct()
109 Иначе
109   Если (TIsUHTUEnum<T>::value)
111     Объявляет — const PropertyType* EP = CastField<PropertyType>(Property);
112     Возвращает EP && EP->Enum == T::StaticEnum()
114   Иначе
116     Возвращает CastField<PropertyType>(Property) != nullptr
```

<a id="sym-1041654"></a>

## UE::Private::DoesReferencePropertyMatch

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 123 · function

```
bool UE::Private::DoesReferencePropertyMatch(const T * Property,UClass * Type)
```

AST · строки 123–127

```
125 Вызывает check(Type)
126 Возвращает Property && Type->IsChildOf(Property->PropertyClass)
```

<a id="sym-1041655"></a>

## UE::Private::DoesReferencePropertyMatch

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 129 · function

```
bool UE::Private::DoesReferencePropertyMatch(const FClassProperty * Property,UClass * Type)
```

AST · строки 129–133

```
131 Вызывает check(Type)
132 Возвращает Property && Type->IsChildOf(Property->MetaClass)
```

<a id="sym-1041656"></a>

## UE::Private::DoesReferencePropertyMatch

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 135 · function

```
bool UE::Private::DoesReferencePropertyMatch(const FSoftClassProperty * Property,UClass * Type)
```

AST · строки 135–139

```
137 Вызывает check(Type)
138 Возвращает Property && Type->IsChildOf(Property->MetaClass)
```

<a id="sym-1041657"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 144 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 144–147

```
146 Возвращает DoesReferencePropertyMatch(CastField<typename TCPPTypeToPropertyType<T<ReferenceType>>::PropertyType>(P), ReferenceType::StaticClass())
```

<a id="sym-1041658"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 153 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 153–158

```
155 Операция — using PropertyType = typename TCPPTypeToPropertyType<TSet<ContainedType>>::PropertyType;
156 Объявляет — const PropertyType* SetProperty = CastField<PropertyType>(P);
157 Возвращает SetProperty && TDoesParamMatchImpl<ContainedType>::DoesMatchProperty(SetProperty->ElementProp)
```

<a id="sym-1041659"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 163 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 163–168

```
165 Операция — using PropertyType = typename TCPPTypeToPropertyType<TArray<ContainedType>>::PropertyType;
166 Объявляет — const PropertyType* ArrayProperty = CastField<PropertyType>(P);
167 Возвращает ArrayProperty && TDoesParamMatchImpl<ContainedType>::DoesMatchProperty(ArrayProperty->Inner)
```

<a id="sym-1041660"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 173 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 173–178

```
175 Операция — using PropertyType = typename TCPPTypeToPropertyType<TOptional<ContainedType>>::PropertyType;
176 Объявляет — const PropertyType* OptionalProperty = CastField<PropertyType>(P);
177 Возвращает OptionalProperty && TDoesParamMatchImpl<ContainedType>::DoesMatchProperty(OptionalProperty->GetValueProperty())
```

<a id="sym-1041661"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 183 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 183–189

```
185 Операция — using PropertyType = typename TCPPTypeToPropertyType<TMap<KeyType, ValueType>>::PropertyType;
186 Объявляет — const PropertyType* MapProperty = CastField<PropertyType>(P);
187 Возвращает MapProperty && TDoesParamMatchImpl<KeyType>::DoesMatchProperty(MapProperty->KeyProp) && TDoesParamMatchImpl<ValueType>::DoesMatchProperty(MapProperty->ValueProp)
```

<a id="sym-1041662"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 195 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 195–200

```
197 Операция — using PropertyType = typename TCPPTypeToPropertyType<TMulticastDelegate<SignatureType>>::PropertyType;
198 Объявляет — const PropertyType* MulticastDelegateProperty = CastField<PropertyType>(P);
199 Возвращает MulticastDelegateProperty && TDoesStaticFunctionSignatureMatchImpl<SignatureType>::DoesMatch(MulticastDelegateProperty->SignatureFunction)
```

<a id="sym-1041663"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 205 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 205–210

```
207 Операция — using PropertyType = typename TCPPTypeToPropertyType<TSparseDynamicDelegate<SignatureType, OwningClass, InfoGetter>>::PropertyType;
208 Объявляет — const PropertyType* MulticastDelegateProperty = CastField<PropertyType>(P);
209 Возвращает MulticastDelegateProperty && TDoesStaticFunctionSignatureMatchImpl<SignatureType>::DoesMatch(MulticastDelegateProperty->SignatureFunction)
```

<a id="sym-1041664"></a>

## UE::Private::TDoesParamMatchImpl::DoesMatchProperty

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 215 · function

```
bool UE::Private::TDoesParamMatchImpl::DoesMatchProperty(const FProperty * P)
```

AST · строки 215–220

```
217 Операция — using PropertyType = typename TCPPTypeToPropertyType<TScriptDelegate<SignatureType>>::PropertyType;
218 Объявляет — const PropertyType* DelegateProperty = CastField<PropertyType>(P);
219 Возвращает DelegateProperty && TDoesStaticFunctionSignatureMatchImpl<SignatureType>::DoesMatch(DelegateProperty->SignatureFunction)
```

<a id="sym-1041665"></a>

## UE::Private::DoesParamMatch

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 224 · function

```
bool UE::Private::DoesParamMatch(const FProperty * Param)
```

AST · строки 224–258

```
226 Если (!Param || !Param->HasAnyPropertyFlags(CPF_Parm) || Param->HasAnyPropertyFlags(CPF_OutParm))
230   Возвращает false
233 Если (std::is_reference<Arg>::value)
235   Если (!Param->HasAnyPropertyFlags(CPF_ReferenceParm))
237     Возвращает false
240 Иначе
242   Если (Param->HasAnyPropertyFlags(CPF_ReferenceParm))
244     Возвращает false
248 Объявляет — const bool bMatches = TDoesParamMatchImpl<Arg>::DoesMatchProperty(Param);
249 Если (sizeof...(Args))
251   Возвращает bMatches && DoesParamMatch<Args...>(static_cast<const FProperty*>(Param->Next))
253 Иначе
256   Возвращает bMatches && (Param->Next == nullptr || !static_cast<const FProperty*>(Param->Next)->HasAnyPropertyFlags(CPF_Parm))
```

<a id="sym-1041666"></a>

## UE::Private::TDoesStaticFunctionSignatureMatchImpl::DoesMatch

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 264 · function

```
bool UE::Private::TDoesStaticFunctionSignatureMatchImpl::DoesMatch(const UFunction * Fn)
```

AST · строки 264–273

```
266 Если (Fn->ReturnValueOffset != MAX_uint16 || !Fn->HasAnyFunctionFlags(FUNC_Static))
269   Возвращает false
272 Возвращает DoesParamMatch<Args...>(Fn->PropertyLink)
```

<a id="sym-1041667"></a>

## UE::Private::TDoesStaticFunctionSignatureMatchImpl::DoesMatch

Source/Editor/Kismet/Internal/Reflection/FunctionUtilsPrivate.h, строка 279 · function

```
bool UE::Private::TDoesStaticFunctionSignatureMatchImpl::DoesMatch(const UFunction * Fn)
```

AST · строки 279–289

```
281 Если (Fn->ReturnValueOffset == MAX_uint16 || !Fn->HasAnyFunctionFlags(FUNC_Static))
284   Возвращает false
287 Возвращает DoesParamMatch<Args...>(Fn->PropertyLink) && DoesParamMatch<ReturnType>(Fn->GetReturnProperty())
```

<a id="sym-1041668"></a>

## FKismetDelegateDragDropAction::MakeEvent

Source/Editor/Kismet/Private/BPDelegateDragDropAction.cpp, строка 38 · function

```
void FKismetDelegateDragDropAction::MakeEvent(FNodeConstructionParams Params)
```

AST · строки 38–60

```
40 Вызывает check(Params.Graph && Params.Property)
41 Объявляет — const FMulticastDelegateProperty* MulticastDelegateProperty = CastField<const FMulticastDelegateProperty>(Params.Property);
42 Объявляет — const UFunction* SignatureFunction = MulticastDelegateProperty ? MulticastDelegateProperty->SignatureFunction.Get() : NULL;
43 Если (SignatureFunction)
45   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "K2_AddNode", "Add Node") );
46   Вызывает Params.Graph->Modify()
48   Объявляет — const FString FunctionName = FString::Printf(TEXT("%s_Event"), *Params.Property->GetName());
49   Объявляет — UK2Node_CustomEvent* NewNode = UK2Node_CustomEvent::CreateFromFunction(Params.GraphPosition, Params.Graph, FunctionName, SignatureFunction);
51   Если ( NewNode )
53     Вызывает FBlueprintEditorUtils::AnalyticsTrackNewNode( NewNode )
56   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(Params.Graph);
57   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
58   Вызывает Params.AnalyticCallback.ExecuteIfBound()
```

<a id="sym-1041669"></a>

## FKismetDelegateDragDropAction::AssignEvent

Source/Editor/Kismet/Private/BPDelegateDragDropAction.cpp, строка 62 · function

```
void FKismetDelegateDragDropAction::AssignEvent(FNodeConstructionParams Params)
```

AST · строки 62–74

```
64 Вызывает check(Params.Graph && Params.Property)
65 Объявляет — const FMulticastDelegateProperty* MulticastDelegateProperty = CastField<const FMulticastDelegateProperty>(Params.Property);
66 Объявляет — const UFunction* SignatureFunction = MulticastDelegateProperty ? MulticastDelegateProperty->SignatureFunction.Get() : NULL;
67 Если (SignatureFunction)
69   Объявляет — UK2Node_AddDelegate* TemplateNode = NewObject<UK2Node_AddDelegate>();
70   Вызывает TemplateNode->SetFromProperty(Params.Property, Params.bSelfContext, Params.Property->GetOwnerClass())
71   Вызывает FEdGraphSchemaAction_K2AssignDelegate::AssignDelegate(TemplateNode, Params.Graph, NULL, Params.GraphPosition, true)
72   Вызывает Params.AnalyticCallback.ExecuteIfBound()
```

<a id="sym-1041670"></a>

## FKismetDelegateDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPDelegateDragDropAction.cpp, строка 76 · function

```
FReply FKismetDelegateDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 76–162

```
78 Если (IsValid())
80   Объявляет — FNodeConstructionParams NewNodeParams;
81   Записывает в NewNodeParams.Property значение GetVariableProperty()
82   Объявляет — const UClass* VariableSourceClass = NewNodeParams.Property->GetOwnerChecked<UClass>();
83   Объявляет — const UBlueprint* DropOnBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(&Graph);
84   Записывает в NewNodeParams.Graph значение &Graph
85   Записывает в NewNodeParams.GraphPosition значение GraphPosition
86   Записывает в NewNodeParams.bSelfContext значение VariableSourceClass == NULL || (DropOnBlueprint->SkeletonGeneratedClass && DropOnBlueprint->SkeletonGeneratedClass->IsChildOf(VariableSourceClass))
88   Записывает в NewNodeParams.AnalyticCallback значение AnalyticCallback
90   Объявляет — FMenuBuilder MenuBuilder(true, NULL);
91   Объявляет — const FText VariableNameText = FText::FromName( VariableName );
92   Вызывает MenuBuilder.BeginSection("BPDelegateDroppedOn", VariableNameText )
95   Объявляет — const bool bBlueprintCallable = NewNodeParams.Property->HasAllPropertyFlags(CPF_BlueprintCallable);
96   Если (bBlueprintCallable)
98     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CallDelegate", "Call"), FText::Format( LOCTEXT("CallDelegateToolTip", "Call {0}"), VariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetDelegateDragDropAction::MakeMCDelegateNode<UK2Node_CallDelegate>,NewNodeParams) ))
107   Если (NewNodeParams.Property->HasAllPropertyFlags(CPF_BlueprintAssignable))
109     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddDelegate", "Bind"), FText::Format( LOCTEXT("AddDelegateToolTip", "Bind event to {0}"), VariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetDelegateDragDropAction::MakeMCDelegateNode<UK2Node_AddDelegate>,NewNodeParams) ))
117     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddRemove", "Unbind"), FText::Format( LOCTEXT("RemoveDelegateToolTip", "Unbind event from {0}"), VariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetDelegateDragDropAction::MakeMCDelegateNode<UK2Node_RemoveDelegate>, NewNodeParams) ))
125     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddClear", "Unbind all"), FText::Format( LOCTEXT("ClearDelegateToolTip", "Unbind all events from {0}"), VariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetDelegateDragDropAction::MakeMCDelegateNode<UK2Node_ClearDelegate>, NewNodeParams) ))
133     Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
134     Вызывает check(Schema)
135     Объявляет — const EGraphType GraphType = Schema->GetGraphType(&Graph);
136     Объявляет — const bool bSupportsEventGraphs = (DropOnBlueprint && FBlueprintEditorUtils::DoesSupportEventGraphs(DropOnBlueprint));
137     Объявляет — const bool bAllowEvents = ((GraphType == GT_Ubergraph) && bSupportsEventGraphs);
138     Если (bAllowEvents)
140       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddEvent", "Event"), FText::Format( LOCTEXT("EventDelegateToolTip", "Create event with the {0} signature"), VariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetDelegateDragDropAction::MakeEvent, NewNodeParams) ))
148       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AssignEvent", "Assign"), LOCTEXT("AssignDelegateToolTip", "Create and bind event"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetDelegateDragDropAction::AssignEvent, NewNodeParams) ))
158   Вызывает MenuBuilder.EndSection()
159   Вызывает FSlateApplication::Get().PushMenu(Panel, FWidgetPath(), MenuBuilder.MakeWidget(), ScreenPosition, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu))
161 Возвращает FReply::Handled()
```

<a id="sym-1041671"></a>

## FKismetDelegateDragDropAction::IsValid

Source/Editor/Kismet/Private/BPDelegateDragDropAction.cpp, строка 164 · function

```
bool FKismetDelegateDragDropAction::IsValid() const
```

AST · строки 164–169

```
166 Возвращает VariableSource.IsValid() && (VariableName != NAME_None) && (NULL != FindFProperty<FMulticastDelegateProperty>(VariableSource.Get(), VariableName))
```

<a id="sym-1041672"></a>

## FKismetDelegateDragDropAction::IsSupportedBySchema

Source/Editor/Kismet/Private/BPDelegateDragDropAction.cpp, строка 171 · function

```
bool FKismetDelegateDragDropAction::IsSupportedBySchema(const class UEdGraphSchema * Schema) const
```

AST · строки 171–175

```
173 Объявляет — auto SchemaK2 = Cast<UEdGraphSchema_K2>(Schema);
174 Возвращает SchemaK2 && SchemaK2->DoesSupportEventDispatcher()
```

<a id="sym-1041673"></a>

## FKismetDelegateDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 33 · function

```
FKismetDelegateDragDropAction::DRAG_DROP_OPERATOR_TYPE(FKismetDelegateDragDropAction,FKismetVariableDragDropAction)
```

Передаёт управление FMyBlueprintItemDragDropAction::HoverTargetChanged без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 33–36

```
36 Вызывает FMyBlueprintItemDragDropAction::HoverTargetChanged()
```

<a id="sym-1041674"></a>

## FKismetDelegateDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 38 · prototype

```
UE_API FReply FKismetDelegateDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041670)

<a id="sym-1041675"></a>

## FKismetDelegateDragDropAction::IsSupportedBySchema

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 40 · prototype

```
UE_API bool FKismetDelegateDragDropAction::IsSupportedBySchema(const class UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041672)

<a id="sym-1041676"></a>

## FKismetDelegateDragDropAction::IsValid

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 43 · prototype

```
UE_API bool FKismetDelegateDragDropAction::IsValid() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041671)

<a id="sym-1041677"></a>

## FKismetDelegateDragDropAction::New

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 45 · function

```
TSharedRef<FKismetDelegateDragDropAction> FKismetDelegateDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InSourceAction,FName InVariableName,UStruct * InSource,FNodeCreationAnalytic AnalyticCallback)
```

AST · строки 45–54

```
47 Объявляет — TSharedRef<FKismetDelegateDragDropAction> Operation = MakeShareable(new FKismetDelegateDragDropAction);
48 Записывает в Operation->SourceAction значение InSourceAction
49 Записывает в Operation->VariableName значение InVariableName
50 Записывает в Operation->VariableSource значение InSource
51 Записывает в Operation->AnalyticCallback значение AnalyticCallback
52 Вызывает Operation->Construct()
53 Возвращает Operation
```

<a id="sym-1041678"></a>

## FKismetDelegateDragDropAction::MakeMCDelegateNode

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 66 · function

```
void FKismetDelegateDragDropAction::MakeMCDelegateNode(FNodeConstructionParams Params)
```

AST · строки 66–80

```
68 Вызывает check(Params.Graph && Params.Property)
69 Объявляет — TNode* Node = NewObject<TNode>();
70 Вызывает FEdGraphSchemaAction_K2NewNode::SpawnNode<TNode>( Params.Graph, Params.GraphPosition, EK2NewNodeFlags::SelectNewNode, [&Params](TNode* NewInstance) { NewInstance->SetFromProperty(Params.Property, Params.bSelfContext, Params.Property->GetOwnerClass()); } )
79 Вызывает Params.AnalyticCallback.ExecuteIfBound()
```

<a id="sym-1041679"></a>

## FKismetDelegateDragDropAction::MakeMCDelegateNode::__anonce93f6b50102

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 75 · function

```
FKismetDelegateDragDropAction::MakeMCDelegateNode::__anonce93f6b50102(TNode* NewInstance)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&Params]
76 Вызывает NewInstance->SetFromProperty(Params.Property, Params.bSelfContext, Params.Property->GetOwnerClass())
```

<a id="sym-1041680"></a>

## FKismetDelegateDragDropAction::MakeEvent

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 83 · prototype

```
UE_API void FKismetDelegateDragDropAction::MakeEvent(FNodeConstructionParams Params)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041668)

Комментарий исходника

```
Create new custom event node from construction parameters
```

<a id="sym-1041681"></a>

## FKismetDelegateDragDropAction::AssignEvent

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 86 · prototype

```
UE_API void FKismetDelegateDragDropAction::AssignEvent(FNodeConstructionParams Params)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041669)

Комментарий исходника

```
Assign new delegate node from construction parameters
```

<a id="sym-1041682"></a>

## FKismetDelegateDragDropAction::FKismetDelegateDragDropAction

Source/Editor/Kismet/Private/BPDelegateDragDropAction.h, строка 89 · function

```
FKismetDelegateDragDropAction::FKismetDelegateDragDropAction()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1041683"></a>

## CanFunctionBeDropped

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 56 · function

```
bool CanFunctionBeDropped(TSharedPtr<FEdGraphSchemaAction>,UEdGraph * HoveredGraphIn,FText & ImpededReasonOut,UFunction const * FunctionIn)
```

AST · строки 56–81

```
58 Объявляет — bool bCanBePlaced = true;
59 Если (HoveredGraphIn == NULL)
61   Записывает в bCanBePlaced значение false
62   Записывает в ImpededReasonOut значение LOCTEXT("DropOnlyInGraph", "Nodes can only be placed inside the blueprint graph")
64 Иначе
64   Если (!HoveredGraphIn->GetSchema()->IsA(UEdGraphSchema_K2::StaticClass()))
66     Записывает в bCanBePlaced значение false
67     Записывает в ImpededReasonOut значение LOCTEXT("CannotCreateInThisSchema", "Cannot call functions in this type of graph")
69   Иначе
69     Если (FunctionIn == NULL)
71       Записывает в bCanBePlaced значение false
72       Записывает в ImpededReasonOut значение LOCTEXT("InvalidFuncAction", "Invalid function for placement")
74     Иначе
74       Если ((HoveredGraphIn->GetSchema()->GetGraphType(HoveredGraphIn) == EGraphType::GT_Function) && FunctionIn->HasMetaData(FBlueprintMetadata::MD_Latent))
76         Записывает в bCanBePlaced значение false
77         Записывает в ImpededReasonOut значение LOCTEXT("CannotCreateLatentInGraph", "Cannot call latent functions in function graphs")
80 Возвращает bCanBePlaced
```

<a id="sym-1041684"></a>

## CanMacroBeDropped

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 94 · function

```
bool CanMacroBeDropped(TSharedPtr<FEdGraphSchemaAction>,UEdGraph * HoveredGraphIn,FText & ImpededReasonOut,UEdGraph * MacroGraph,bool bIsLatentMacro)
```

AST · строки 94–119

```
96 Объявляет — bool bCanBePlaced = true;
97 Если (HoveredGraphIn == NULL)
99   Записывает в bCanBePlaced значение false
100   Записывает в ImpededReasonOut значение LOCTEXT("DropOnlyInGraph", "Nodes can only be placed inside the blueprint graph")
102 Иначе
102   Если (!HoveredGraphIn->GetSchema()->IsA(UEdGraphSchema_K2::StaticClass()))
104     Записывает в bCanBePlaced значение false
105     Записывает в ImpededReasonOut значение LOCTEXT("CannotCreateInThisSchema_Macro", "Cannot call macros in this type of graph")
107   Иначе
107     Если (MacroGraph == HoveredGraphIn)
109       Записывает в bCanBePlaced значение false
110       Записывает в ImpededReasonOut значение LOCTEXT("CannotRecurseMacro", "Cannot place a macro instance in its own graph")
112     Иначе
112       Если ( bIsLatentMacro && HoveredGraphIn->GetSchema()->GetGraphType(HoveredGraphIn) == GT_Function)
114         Записывает в bCanBePlaced значение false
115         Записывает в ImpededReasonOut значение LOCTEXT("CannotPlaceLatentMacros", "Cannot place a macro instance with latent functions in function graphs!")
118 Возвращает bCanBePlaced
```

<a id="sym-1041685"></a>

## FKismetDragDropAction::HoverTargetChanged

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 126 · function

```
void FKismetDragDropAction::HoverTargetChanged()
```

AST · строки 126–146

```
128 Объявляет — UEdGraph* TheHoveredGraph = GetHoveredGraph();
130 Объявляет — FText CannotDropReason = FText::GetEmpty();
131 Если (ActionWillShowExistingNode())
133   Объявляет — FSlateBrush const* ShowsExistingIcon = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.ShowNode"));
134   Объявляет — FText DragingText = FText::Format(LOCTEXT("ShowExistingNode", "Show '{0}'"), SourceAction->GetMenuDescription());
135   Вызывает SetSimpleFeedbackMessage(ShowsExistingIcon, FLinearColor::White, DragingText)
138 Иначе
138   Если ((TheHoveredGraph == nullptr) || !CanBeDroppedDelegate.IsBound() || CanBeDroppedDelegate.Execute(SourceAction, TheHoveredGraph, CannotDropReason))
140     Вызывает FMyBlueprintItemDragDropAction::HoverTargetChanged()
142   Иначе
144     Вызывает SetFeedbackMessageError(CannotDropReason)
```

<a id="sym-1041686"></a>

## FKismetDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 149 · function

```
FReply FKismetDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 149–165

```
151 Объявляет — FReply Reply = FReply::Unhandled();
153 Объявляет — FText CannotDropReason = FText::GetEmpty();
154 Если (!CanBeDroppedDelegate.IsBound() || CanBeDroppedDelegate.Execute(SourceAction, GetHoveredGraph(), CannotDropReason))
156   Записывает в Reply значение FMyBlueprintItemDragDropAction::DroppedOnPanel(Panel, ScreenPosition, GraphPosition, Graph)
159 Если (Reply.IsEventHandled())
161   Вызывает AnalyticCallback.ExecuteIfBound()
164 Возвращает Reply
```

<a id="sym-1041687"></a>

## FKismetDragDropAction::ActionWillShowExistingNode

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 168 · function

```
bool FKismetDragDropAction::ActionWillShowExistingNode() const
```

AST · строки 168–206

```
170 Объявляет — bool bWillFocusOnExistingNode = false;
172 Объявляет — UEdGraph* TheHoveredGraph = GetHoveredGraph();
173 Если (SourceAction.IsValid() && (TheHoveredGraph != nullptr))
175   Записывает в bWillFocusOnExistingNode значение (SourceAction->GetTypeId() == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId()) || (SourceAction->GetTypeId() == FEdGraphSchemaAction_K2InputAction::StaticGetTypeId())
178   Если (!bWillFocusOnExistingNode)
180     Если (SourceAction->GetTypeId() == FEdGraphSchemaAction_K2AddEvent::StaticGetTypeId())
182       Объявляет — FEdGraphSchemaAction_K2AddEvent* AddEventAction = (FEdGraphSchemaAction_K2AddEvent*)SourceAction.Get();
183       Записывает в bWillFocusOnExistingNode значение AddEventAction->EventHasAlreadyBeenPlaced(FBlueprintEditorUtils::FindBlueprintForGraph(TheHoveredGraph))
185     Иначе
185       Если (SourceAction->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
187         Объявляет — FEdGraphSchemaAction_K2Event* FuncAction = (FEdGraphSchemaAction_K2Event*)SourceAction.Get();
189         Если (UK2Node_Event* Event = CastChecked<UK2Node_Event>(FuncAction->NodeTemplate))
191           Объявляет — UFunction* Function = FFunctionFromNodeHelper::FunctionFromNode(Event);
192           Если (Function && (Function->FunctionFlags & (FUNC_BlueprintCallable | FUNC_BlueprintPure)))
194             Записывает в bWillFocusOnExistingNode значение false
196           Иначе
198             Записывает в bWillFocusOnExistingNode значение true
205 Возвращает bWillFocusOnExistingNode
```

<a id="sym-1041688"></a>

## FKismetFunctionDragDropAction::New

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 213 · function

```
TSharedRef<FKismetFunctionDragDropAction> FKismetFunctionDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InActionNode,FName InFunctionName,UClass * InOwningClass,FMemberReference const & InCallOnMember,FNodeCreationAnalytic AnalyticCallback,FCanBeDroppedDelegate CanBeDroppedDelegate)
```

AST · строки 213–236

```
221 Объявляет — TSharedRef<FKismetFunctionDragDropAction> Operation = MakeShareable(new FKismetFunctionDragDropAction);
222 Записывает в Operation->FunctionName значение InFunctionName
223 Записывает в Operation->OwningClass значение InOwningClass
224 Записывает в Operation->CallOnMember значение InCallOnMember
225 Записывает в Operation->AnalyticCallback значение AnalyticCallback
226 Записывает в Operation->CanBeDroppedDelegate значение CanBeDroppedDelegate
227 Записывает в Operation->SourceAction значение InActionNode
229 Если (!CanBeDroppedDelegate.IsBound())
231   Записывает в Operation->CanBeDroppedDelegate значение FCanBeDroppedDelegate::CreateStatic(&CanFunctionBeDropped, Operation->GetFunctionProperty())
234 Вызывает Operation->Construct()
235 Возвращает Operation
```

<a id="sym-1041689"></a>

## FKismetFunctionDragDropAction::FKismetFunctionDragDropAction

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 239 · function

```
FKismetFunctionDragDropAction::FKismetFunctionDragDropAction()
```

AST · строки 239–243

```
240 Инициализирует — : OwningClass(NULL)
241 Пустое тело функции.
```

<a id="sym-1041690"></a>

## FKismetFunctionDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 246 · function

```
FReply FKismetFunctionDragDropAction::DroppedOnPanel(TSharedRef<SWidget> const & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

Возвращает результат DroppedOnPin с аргументами ScreenPosition, GraphPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает DroppedOnPin(ScreenPosition, GraphPosition)
```

<a id="sym-1041691"></a>

## FKismetFunctionDragDropAction::DroppedOnPin

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 252 · function

```
FReply FKismetFunctionDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 252–303

```
254 Объявляет — FReply Reply = FReply::Unhandled();
256 Объявляет — UEdGraph* Graph = GetHoveredGraph();
260 Если (Graph != nullptr)
263   Объявляет — UBlueprintFunctionNodeSpawner* FunctionNodeSpawner = GetDropAction(*Graph);
265   Если (FunctionNodeSpawner)
267     Объявляет — FText CannotDropReason = FText::GetEmpty();
268     Если (!CanBeDroppedDelegate.IsBound() || CanBeDroppedDelegate.Execute(nullptr, Graph, CannotDropReason))
270       Объявляет — UFunction const* Function = GetFunctionProperty();
271       Если ((Function != nullptr) && UEdGraphSchema_K2::CanUserKismetCallFunction(Function))
273         Вызывает AnalyticCallback.ExecuteIfBound()
275         Объявляет — const FScopedTransaction Transaction(LOCTEXT("KismetFunction_DroppedOnPanel", "Function Dropped on Graph"));
277         Объявляет — IBlueprintNodeBinder::FBindingSet Bindings;
278         Объявляет — UEdGraphNode* ResultNode = FunctionNodeSpawner->Invoke(Graph, Bindings, FDeprecateSlateVector2D(GraphPosition));
281         Если (ResultNode != nullptr)
283           Если (UEdGraphPin* FromPin = GetHoveredPin())
285             Вызывает ResultNode->AutowireNewNode(FromPin)
289         Записывает в Reply значение FReply::Handled()
293   Иначе
293     Если (SourceAction->GetTypeId() == FEdGraphSchemaAction_K2Event::StaticGetTypeId())
295       Если (FEdGraphSchemaAction_K2Event* FuncAction = (FEdGraphSchemaAction_K2Event*)SourceAction.Get())
297         Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(FuncAction->NodeTemplate)
302 Возвращает Reply
```

<a id="sym-1041692"></a>

## FKismetFunctionDragDropAction::GetFunctionProperty

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 306 · function

```
UFunction const * FKismetFunctionDragDropAction::GetFunctionProperty() const
```

AST · строки 306–313

```
308 Вызывает check(OwningClass != nullptr)
309 Вызывает check(FunctionName != NAME_None)
311 Объявляет — UFunction* Function = FindUField<UFunction>(OwningClass, FunctionName);
312 Возвращает Function
```

<a id="sym-1041693"></a>

## FKismetFunctionDragDropAction::GetDropAction

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 316 · function

```
UBlueprintFunctionNodeSpawner * FKismetFunctionDragDropAction::GetDropAction(UEdGraph & Graph) const
```

AST · строки 316–340

```
318 Если (UEdGraph const* const TheHoveredGraph = &Graph)
320   Если (UBlueprint* DropOnBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TheHoveredGraph))
323     Объявляет — FGraphActionListBuilderBase TempListBuilder;
324     Записывает в TempListBuilder.OwnerOfTemporaries значение NewObject<UEdGraph>(DropOnBlueprint)
325     Вызывает TempListBuilder.OwnerOfTemporaries->SetFlags(RF_Transient)
327     Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
328     Вызывает check(K2Schema != nullptr)
330     Если (UFunction const* Function = GetFunctionProperty())
332       Если (Function->FunctionFlags & (FUNC_BlueprintCallable | FUNC_BlueprintPure))
334         Возвращает UBlueprintFunctionNodeSpawner::Create(Function)
339 Возвращает nullptr
```

<a id="sym-1041694"></a>

## FKismetMacroDragDropAction::New

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 347 · function

```
TSharedRef<FKismetMacroDragDropAction> FKismetMacroDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InActionNode,FName InMacroName,UBlueprint * InBlueprint,UEdGraph * InMacro,FNodeCreationAnalytic AnalyticCallback)
```

AST · строки 347–368

```
354 Объявляет — TSharedRef<FKismetMacroDragDropAction> Operation = MakeShareable(new FKismetMacroDragDropAction);
355 Записывает в Operation->SourceAction значение InActionNode
356 Записывает в Operation->MacroName значение InMacroName
357 Записывает в Operation->Macro значение InMacro
358 Записывает в Operation->Blueprint значение InBlueprint
359 Записывает в Operation->AnalyticCallback значение AnalyticCallback
362 Объявляет — bool bIsLatentMacro = FBlueprintEditorUtils::CheckIfGraphHasLatentFunctions(Operation->Macro);
364 Записывает в Operation->CanBeDroppedDelegate значение FCanBeDroppedDelegate::CreateStatic(&CanMacroBeDropped, InMacro, bIsLatentMacro)
366 Вызывает Operation->Construct()
367 Возвращает Operation
```

<a id="sym-1041695"></a>

## FKismetMacroDragDropAction::FKismetMacroDragDropAction

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 371 · function

```
FKismetMacroDragDropAction::FKismetMacroDragDropAction()
```

AST · строки 371–376

```
372 Инициализирует — : Macro(nullptr) , Blueprint(nullptr)
374 Пустое тело функции.
```

<a id="sym-1041696"></a>

## FKismetMacroDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 379 · function

```
FReply FKismetMacroDragDropAction::DroppedOnPanel(TSharedRef<SWidget> const & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 379–404

```
381 Вызывает check(Macro)
382 Вызывает check(CanBeDroppedDelegate.IsBound())
384 Объявляет — FReply Reply = FReply::Unhandled();
385 Объявляет — FText CannotDropReason = FText::GetEmpty();
386 Объявляет — UEdGraph* MacroForCapture = Macro;
387 Объявляет — FNodeCreationAnalytic& AnalyticCallbackForCapture = AnalyticCallback;
389 Если (CanBeDroppedDelegate.Execute(TSharedPtr<FEdGraphSchemaAction>(), &Graph, CannotDropReason))
391   Вызывает FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_MacroInstance>( &Graph, FDeprecateSlateVector2D(GraphPosition), EK2NewNodeFlags::SelectNewNode, [MacroForCapture, &AnalyticCallbackForCapture](UK2Node_MacroInstance* NewInstance) { NewInstance->SetMacroGraph(MacroForCapture); AnalyticCallbackForCapture.ExecuteIfBound(); } )
401   Записывает в Reply значение FReply::Handled()
403 Возвращает Reply
```

<a id="sym-1041697"></a>

## FKismetMacroDragDropAction::DroppedOnPanel::__anon86b006bb0102

Source/Editor/Kismet/Private/BPFunctionDragDropAction.cpp, строка 396 · function

```
FKismetMacroDragDropAction::DroppedOnPanel::__anon86b006bb0102(UK2Node_MacroInstance* NewInstance)
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — [MacroForCapture, &AnalyticCallbackForCapture]
397 Вызывает NewInstance->SetMacroGraph(MacroForCapture)
398 Вызывает AnalyticCallbackForCapture.ExecuteIfBound()
```

<a id="sym-1041698"></a>

## FKismetDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 32 · prototype

```
FKismetDragDropAction::DRAG_DROP_OPERATOR_TYPE(FKismetDragDropAction,FMyBlueprintItemDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1041699"></a>

## FKismetDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 36 · prototype

```
UE_API FReply FKismetDragDropAction::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041686)

<a id="sym-1041700"></a>

## FKismetDragDropAction::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 39 · prototype

```
FKismetDragDropAction::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FCanBeDroppedDelegate,TSharedPtr<FEdGraphSchemaAction>,UEdGraph *,FText &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanBeDroppedDelegate,TSharedPtr<FEdGraphSchemaAction>,UEdGraph *,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1041701"></a>

## FKismetDragDropAction::New

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 41 · function

```
TSharedRef<FKismetDragDropAction> FKismetDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InActionNode,FNodeCreationAnalytic AnalyticCallback,FCanBeDroppedDelegate CanBeDroppedDelegate)
```

AST · строки 41–49

```
43 Объявляет — TSharedRef<FKismetDragDropAction> Operation = MakeShareable(new FKismetDragDropAction);
44 Записывает в Operation->SourceAction значение InActionNode
45 Записывает в Operation->AnalyticCallback значение AnalyticCallback
46 Записывает в Operation->CanBeDroppedDelegate значение CanBeDroppedDelegate
47 Вызывает Operation->Construct()
48 Возвращает Operation
```

<a id="sym-1041702"></a>

## FKismetDragDropAction::ActionWillShowExistingNode

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 52 · prototype

```
UE_API bool FKismetDragDropAction::ActionWillShowExistingNode() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041687)

<a id="sym-1041703"></a>

## FKismetFunctionDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 65 · prototype

```
FKismetFunctionDragDropAction::DRAG_DROP_OPERATOR_TYPE(FKismetFunctionDragDropAction,FKismetDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1041704"></a>

## FKismetFunctionDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 70 · prototype

```
UE_API FReply FKismetFunctionDragDropAction::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

Комментарий исходника

```
FGraphEditorDragDropAction interface
```

<a id="sym-1041705"></a>

## FKismetFunctionDragDropAction::DroppedOnPin

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 71 · prototype

```
UE_API FReply FKismetFunctionDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041691)

<a id="sym-1041706"></a>

## FKismetFunctionDragDropAction::New

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 74 · prototype

```
UE_API TSharedRef<FKismetFunctionDragDropAction> FKismetFunctionDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InActionNode,FName InFunctionName,UClass * InOwningClass,const FMemberReference & InCallOnMember,FNodeCreationAnalytic AnalyticCallback,FCanBeDroppedDelegate CanBeDroppedDelegate=FCanBeDroppedDelegate ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1041707"></a>

## FKismetFunctionDragDropAction::GetFunctionProperty

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 85 · prototype

```
UE_API UFunction const * FKismetFunctionDragDropAction::GetFunctionProperty() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041692)

Комментарий исходника

```
Looks up the functions field on OwningClass using FunctionName
```

<a id="sym-1041708"></a>

## FKismetFunctionDragDropAction::GetDropAction

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 88 · prototype

```
UE_API class UBlueprintFunctionNodeSpawner * FKismetFunctionDragDropAction::GetDropAction(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041693)

Комментарий исходника

```
Constructs an action to execute, placing a function call node for the associated function
```

<a id="sym-1041709"></a>

## FKismetMacroDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 98 · prototype

```
FKismetMacroDragDropAction::DRAG_DROP_OPERATOR_TYPE(FKismetMacroDragDropAction,FKismetDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1041710"></a>

## FKismetMacroDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 103 · prototype

```
UE_API FReply FKismetMacroDragDropAction::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

Комментарий исходника

```
FGraphEditorDragDropAction interface
```

<a id="sym-1041711"></a>

## FKismetMacroDragDropAction::New

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 106 · prototype

```
UE_API TSharedRef<FKismetMacroDragDropAction> FKismetMacroDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InActionNode,FName InMacroName,UBlueprint * InBlueprint,UEdGraph * InMacro,FNodeCreationAnalytic AnalyticCallback)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041694)

<a id="sym-1041712"></a>

## FKismetMacroDragDropAction::GetSourceBlueprint

Source/Editor/Kismet/Private/BPFunctionDragDropAction.h, строка 110 · function

```
UBlueprint * FKismetMacroDragDropAction::GetSourceBlueprint() const
```

AST · строки 110–113

```
112 Возвращает Blueprint
```

<a id="sym-1041713"></a>

## FBPGraphClipboardData::FBPGraphClipboardData

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 32 · function

```
FBPGraphClipboardData::FBPGraphClipboardData()
```

AST · строки 32–36

```
33 Инициализирует — : GraphType(GT_MAX)
34 Пустое тело функции.
```

<a id="sym-1041714"></a>

## FBPGraphClipboardData::FBPGraphClipboardData

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 38 · function

```
FBPGraphClipboardData::FBPGraphClipboardData(const UEdGraph * InFuncGraph)
```

Передаёт управление SetFromGraph с аргументами InFuncGraph. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает SetFromGraph(InFuncGraph)
```

<a id="sym-1041715"></a>

## FBPGraphClipboardData::IsValid

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 43 · function

```
bool FBPGraphClipboardData::IsValid() const
```

AST · строки 43–47

```
46 Возвращает GraphName != NAME_None && !NodesString.IsEmpty() && GraphType != GT_MAX
```

<a id="sym-1041716"></a>

## FBPGraphClipboardData::IsFunction

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 49 · function

```
bool FBPGraphClipboardData::IsFunction() const
```

Результат определяет оператор == для левого операнда GraphType и правого операнда GT_Function.

AST · строки 49–52

```
51 Возвращает GraphType == GT_Function
```

<a id="sym-1041717"></a>

## FBPGraphClipboardData::IsMacro

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 54 · function

```
bool FBPGraphClipboardData::IsMacro() const
```

Результат определяет оператор == для левого операнда GraphType и правого операнда GT_Macro.

AST · строки 54–57

```
56 Возвращает GraphType == GT_Macro
```

<a id="sym-1041718"></a>

## FBPGraphClipboardData::SetFromGraph

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 59 · function

```
void FBPGraphClipboardData::SetFromGraph(const UEdGraph * InFuncGraph)
```

AST · строки 59–82

```
61 Если (InFuncGraph)
63   Записывает в OriginalBlueprint значение Cast<UBlueprint>(InFuncGraph->GetOuter())
65   Записывает в GraphName значение InFuncGraph->GetFName()
67   Если (const UEdGraphSchema* Schema = InFuncGraph->GetSchema())
69     Записывает в GraphType значение Schema->GetGraphType(InFuncGraph)
74   Объявляет — TSet<UObject*> Nodes;
75   Вызывает Nodes.Reserve(InFuncGraph->Nodes.Num())
76   Перебор — for (UEdGraphNode* Node : InFuncGraph->Nodes)
78     Вызывает Nodes.Add(Node)
80   Вызывает FEdGraphUtilities::ExportNodesToText(Nodes, NodesString)
```

<a id="sym-1041719"></a>

## FBPGraphClipboardData::CreateAndPopulateGraph

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 84 · function

```
UEdGraph * FBPGraphClipboardData::CreateAndPopulateGraph(UBlueprint * InBlueprint,UBlueprint * FromBP,FBlueprintEditor * InBlueprintEditor,const FText & InCategoryOverride)
```

AST · строки 84–156

```
86 Если (InBlueprint && IsValid())
88   Объявляет — FKismetNameValidator Validator(InBlueprint);
89   Если (Validator.IsValid(GraphName) != EValidatorResult::Ok)
91     Записывает в GraphName значение FBlueprintEditorUtils::FindUniqueKismetName(InBlueprint, GraphName.GetPlainNameString())
93   Объявляет — UEdGraph* Graph = FBlueprintEditorUtils::CreateNewGraph(InBlueprint, GraphName, UEdGraph::StaticClass(), InBlueprintEditor->GetDefaultSchema());
95   Если (Graph)
97     Если (!PopulateGraph(Graph, FromBP, InBlueprintEditor))
99       Вызывает FBlueprintEditorUtils::RemoveGraph(InBlueprint, Graph)
100       Возвращает nullptr
103     Если (GraphType == GT_Function)
105       Вызывает InBlueprint->FunctionGraphs.Add(Graph)
107       Объявляет — TArray<UK2Node_FunctionEntry*> Entry;
108       Вызывает Graph->GetNodesOfClass<UK2Node_FunctionEntry>(Entry)
109       Если (ensure(Entry.Num() == 1))
112         Записывает в Entry[0]->MetaData.Category значение InCategoryOverride.IsEmpty() ? UEdGraphSchema_K2::VR_DefaultCategory : InCategoryOverride
115         Объявляет — int32 AdditionalFunctionFlags = (FUNC_BlueprintEvent | FUNC_BlueprintCallable);
116         Если ((Entry[0]->GetExtraFlags() & FUNC_AccessSpecifiers) == FUNC_None)
118           Обновляет AdditionalFunctionFlags операцией |= с FUNC_Public
120         Вызывает Entry[0]->AddExtraFlags(AdditionalFunctionFlags)
122         Вызывает Entry[0]->FunctionReference.SetExternalMember(Graph->GetFName(), nullptr)
125     Иначе
125       Если (ensure(GraphType == GT_Macro))
127         Вызывает InBlueprint->MacroGraphs.Add(Graph)
129         Объявляет — TArray<UK2Node_Tunnel*> Tunnels;
130         Вызывает Graph->GetNodesOfClass<UK2Node_Tunnel>(Tunnels)
133         Перебор — for (UK2Node_Tunnel* Tunnel : Tunnels)
135           Если (Tunnel->DrawNodeAsEntry())
137             Записывает в Tunnel->MetaData.Category значение InCategoryOverride.IsEmpty() ? UEdGraphSchema_K2::VR_DefaultCategory : InCategoryOverride
138             Выходит из ближайшего цикла или switch — break;
143         Если (InBlueprint->BlueprintType == BPTYPE_MacroLibrary)
145           Вызывает Graph->SetFlags(RF_Public)
149     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(InBlueprint)
151     Возвращает Graph
155 Возвращает nullptr
```

<a id="sym-1041720"></a>

## FBPGraphClipboardData::PopulateGraph

Source/Editor/Kismet/Private/BPGraphClipboardData.cpp, строка 158 · function

```
bool FBPGraphClipboardData::PopulateGraph(UEdGraph * InFuncGraph,UBlueprint * FromBP,FBlueprintEditor * InBlueprintEditor)
```

AST · строки 158–196

```
160 Если (FEdGraphUtilities::CanImportNodesFromText(InFuncGraph, NodesString))
162   Объявляет — TSet<UEdGraphNode*> PastedNodes;
163   Вызывает FEdGraphUtilities::ImportNodesFromText(InFuncGraph, NodesString, PastedNodes)
166   Если (InBlueprintEditor->NewDocument_IsVisibleForType(FBlueprintEditor::CGT_NewFunctionGraph))
169     Объявляет — TArray<UK2Node_CallFunction*> FixupNodes;
170     Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
172       Если (UK2Node_CallFunction* Node = Cast<UK2Node_CallFunction>(PastedNode))
174         Если (Node->FunctionReference.IsSelfContext() && !Node->GetTargetFunction())
176           Вызывает FixupNodes.Add(Node)
180     Если (FixupNodes.Num() > 0)
182       Если (!SFixupSelfContextDialog::CreateModal(FixupNodes, FromBP, InBlueprintEditor, FixupNodes.Num() != PastedNodes.Num()))
184         Перебор — for (UEdGraphNode* Node : PastedNodes)
186           Вызывает InFuncGraph->RemoveNode(Node)
189         Возвращает false
195 Возвращает true
```

<a id="sym-1041721"></a>

## FBPGraphClipboardData::FBPGraphClipboardData

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 27 · prototype

```
FBPGraphClipboardData::FBPGraphClipboardData()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041713)

Комментарий исходника

```
Default constructor
```

<a id="sym-1041722"></a>

## FBPGraphClipboardData::FBPGraphClipboardData

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 30 · prototype

```
FBPGraphClipboardData::FBPGraphClipboardData(const UEdGraph * InFuncGraph)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041714)

Комментарий исходника

```
Constructs a FBPGraphClipboardData from a graph
```

<a id="sym-1041723"></a>

## FBPGraphClipboardData::IsValid

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 33 · prototype

```
bool FBPGraphClipboardData::IsValid() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041715)

Комментарий исходника

```
Checks if the data is valid for configuring a graph
```

<a id="sym-1041724"></a>

## FBPGraphClipboardData::IsFunction

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 36 · prototype

```
bool FBPGraphClipboardData::IsFunction() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041716)

Комментарий исходника

```
Returns whether the graph represents a function
```

<a id="sym-1041725"></a>

## FBPGraphClipboardData::IsMacro

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 39 · prototype

```
bool FBPGraphClipboardData::IsMacro() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041717)

Комментарий исходника

```
Returns whether the graph represents a macro
```

<a id="sym-1041726"></a>

## FBPGraphClipboardData::SetFromGraph

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 42 · prototype

```
void FBPGraphClipboardData::SetFromGraph(const UEdGraph * InFuncGraph)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041718)

Комментарий исходника

```
Populates the struct based on a graph
```

<a id="sym-1041727"></a>

## FBPGraphClipboardData::GetOriginalBlueprint

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 44 · function

```
UBlueprint * FBPGraphClipboardData::GetOriginalBlueprint() const
```

AST · строки 44–44

```
44 Возвращает OriginalBlueprint.IsValid() ? OriginalBlueprint.Get() : nullptr
```

<a id="sym-1041728"></a>

## FBPGraphClipboardData::CreateAndPopulateGraph

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 55 · prototype

```
UEdGraph * FBPGraphClipboardData::CreateAndPopulateGraph(UBlueprint * InBlueprint,UBlueprint * FromBP,FBlueprintEditor * InBlueprintEditor,const FText & InCategoryOverride=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1042.md#sym-1041719)

Комментарий исходника

```
Creates and configures a new graph with data from this struct

@param InBlueprint        The Blueprint to add the new graph to
@param FromBP		The blueprint that this function is originally from
@param InBlueprintEditor  Editor that is being pasted into
@param InCategoryOverride Category to place the new graph into
@return The new Graph, properly configured and populated if data is valid, or nullptr if data is invalid.
```

<a id="sym-1041729"></a>

## FBPGraphClipboardData::PopulateGraph

Source/Editor/Kismet/Private/BPGraphClipboardData.h, строка 59 · prototype

```
bool FBPGraphClipboardData::PopulateGraph(UEdGraph * InFuncGraph,UBlueprint * FromBP,FBlueprintEditor * InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041720)

Комментарий исходника

```
Configures a graph with the nodes and settings, returns false if operation was aborted
```

<a id="sym-1041730"></a>

## FKismetVariableDragDropAction::FKismetVariableDragDropAction

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 43 · function

```
FKismetVariableDragDropAction::FKismetVariableDragDropAction()
```

AST · строки 43–46

```
44 Инициализирует — : VariableName(NAME_None)
45 Пустое тело функции.
```

<a id="sym-1041731"></a>

## FKismetVariableDragDropAction::GetSourceBlueprint

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 48 · function

```
UBlueprint * FKismetVariableDragDropAction::GetSourceBlueprint() const
```

AST · строки 48–63

```
50 Вызывает check(VariableSource.IsValid())
52 Объявляет — UClass* VariableSourceClass = nullptr;
53 Если (VariableSource.Get()->IsA(UClass::StaticClass()))
55   Записывает в VariableSourceClass значение CastChecked<UClass>(VariableSource.Get())
57 Иначе
59   Вызывает check(VariableSource.Get()->GetOuter())
60   Записывает в VariableSourceClass значение CastChecked<UClass>(VariableSource.Get()->GetOuter())
62 Возвращает UBlueprint::GetBlueprintFromClass(VariableSourceClass)
```

<a id="sym-1041732"></a>

## FKismetVariableDragDropAction::GetLinksThatWillBreak

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 65 · function

```
void FKismetVariableDragDropAction::GetLinksThatWillBreak(UEdGraphNode * Node,FProperty * NewVariableProperty,TArray<class UEdGraphPin * > & OutBroken)
```

AST · строки 65–87

```
68 Если (UK2Node_Variable* VarNodeUnderCursor = Cast<UK2Node_Variable>(Node))
70   Если (const UEdGraphSchema_K2* Schema = Cast<const UEdGraphSchema_K2>(VarNodeUnderCursor->GetSchema()) )
72     Объявляет — FEdGraphPinType NewPinType;
73     Вызывает Schema->ConvertPropertyToPinType(NewVariableProperty,NewPinType)
74     Если (UEdGraphPin* Pin = VarNodeUnderCursor->FindPin(VarNodeUnderCursor->GetVarName()))
76       Цикл — for(TArray<class UEdGraphPin*>::TIterator i(Pin->LinkedTo);i;i++)
78         Объявляет — UEdGraphPin* Link = *i;
79         Если (false == Schema->ArePinTypesCompatible(NewPinType, Link->PinType))
81           Вызывает OutBroken.Add(Link)
```

<a id="sym-1041733"></a>

## __anon9d94c9db0111::NodeHasSplitPins

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 96 · function

```
bool __anon9d94c9db0111::NodeHasSplitPins(UEdGraphNode * InNode)
```

AST · строки 96–110

```
98 Если (InNode)
100   Перебор — for (UEdGraphPin* Pin : InNode->Pins)
103     Если (Pin && !Pin->ParentPin && Pin->SubPins.Num() > 0)
105       Возвращает true
109 Возвращает false
```

<a id="sym-1041734"></a>

## FKismetVariableDragDropAction::HoverTargetChanged

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 113 · function

```
void FKismetVariableDragDropAction::HoverTargetChanged()
```

AST · строки 113–281

```
115 Объявляет — FProperty* VariableProperty = GetVariableProperty();
116 Если (VariableProperty == nullptr)
118   Завершает вызов без значения
121 Объявляет — FString VariableString = VariableName.ToString();
124 Объявляет — FText Message = LOCTEXT("InvalidDropTarget", "Invalid drop target!");
126 Объявляет — UEdGraphPin* PinUnderCursor = GetHoveredPin();
128 Объявляет — bool bCanMakeSetter = true;
129 Объявляет — bool bBadSchema = false;
130 Объявляет — bool bBadGraph = false;
131 Объявляет — UEdGraph* TheHoveredGraph = GetHoveredGraph();
132 Если (TheHoveredGraph)
134   Если (!TheHoveredGraph->GetSchema()->CanVariableBeDropped(TheHoveredGraph, VariableProperty))
136     Записывает в bBadSchema значение true
138   Иначе
138     Если (!CanVariableBeDropped(VariableProperty, *TheHoveredGraph))
140       Записывает в bBadGraph значение true
143   Объявляет — UStruct* Outer = VariableProperty->GetOwnerChecked<UStruct>();
145   Объявляет — FNodeConstructionParams NewNodeParams;
146   Записывает в NewNodeParams.VariableName значение VariableName
147   Объявляет — const UBlueprint* DropOnBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TheHoveredGraph);
148   Записывает в NewNodeParams.Graph значение TheHoveredGraph
149   Записывает в NewNodeParams.VariableSource значение Outer
151   Записывает в bCanMakeSetter значение CanExecuteMakeSetter(NewNodeParams, VariableProperty)
154 Объявляет — UEdGraphNode* VarNodeUnderCursor = Cast<UK2Node_Variable>(GetHoveredNode());
156 Если (bBadSchema)
158   Вызывает SetFeedbackMessageError(LOCTEXT("CannotCreateInThisSchema", "Cannot access variables in this type of graph"))
160 Иначе
160   Если (bBadGraph)
162     Объявляет — FFormatNamedArguments Args;
163     Вызывает Args.Add(TEXT("VariableName"), FText::FromString(VariableString))
164     Вызывает Args.Add(TEXT("Scope"), FText::FromString(TheHoveredGraph->GetName()))
166     Если (IsFromBlueprint(FBlueprintEditorUtils::FindBlueprintForGraph(TheHoveredGraph)) && VariableProperty->GetOwner<UFunction>())
168       Вызывает SetFeedbackMessageError(FText::Format( LOCTEXT("IncorrectGraphForLocalVariable_Error", "Cannot place local variable '{VariableName}' in external scope '{Scope}'"), Args))
170     Иначе
172       Вызывает SetFeedbackMessageError(FText::Format( LOCTEXT("IncorrectGraphForVariable_Error", "Cannot place variable '{VariableName}' in external scope '{Scope}'"), Args))
175   Иначе
175     Если (PinUnderCursor)
177       Объявляет — FFormatNamedArguments Args;
178       Вызывает Args.Add(TEXT("PinUnderCursor"), FText::FromName(PinUnderCursor->PinName))
179       Вызывает Args.Add(TEXT("VariableName"), FText::FromString(VariableString))
181       Если (CanVariableBeDropped(VariableProperty, *PinUnderCursor->GetOwningNode()->GetGraph()))
183         Если (PinUnderCursor->bOrphanedPin)
185           Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("OrphanedPin_Error", "Cannot make connection to orphaned pin {PinUnderCursor}"), Args))
187         Иначе
187           Если (const UEdGraphSchema_K2* Schema = Cast<const UEdGraphSchema_K2>(PinUnderCursor->GetSchema()))
189             Объявляет — const bool bIsExecPin = Schema->IsExecPin(*PinUnderCursor);
191             Объявляет — const bool bIsRead = (PinUnderCursor->Direction == EGPD_Input) && !bIsExecPin;
192             Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(PinUnderCursor->GetOwningNode());
193             Объявляет — const bool bWritableProperty = (FBlueprintEditorUtils::IsPropertyWritableInBlueprint(Blueprint, VariableProperty) == FBlueprintEditorUtils::EPropertyWritableState::Writable);
194             Объявляет — const bool bCanWriteIfNeeded = bIsRead || bWritableProperty;
196             Объявляет — FEdGraphPinType VariablePinType;
197             Вызывает Schema->ConvertPropertyToPinType(VariableProperty, VariablePinType)
198             Объявляет — const bool bTypeMatch = Schema->ArePinTypesCompatible(VariablePinType, PinUnderCursor->PinType) || bIsExecPin;
199             Объявляет — const bool bCanAutoConvert = Schema->FindSpecializedConversionNode(VariablePinType, *PinUnderCursor, false).IsSet();
200             Объявляет — bool bCanAutocast = false;
201             Если (PinUnderCursor->Direction == EGPD_Output)
203               Записывает в bCanAutocast значение Schema->SearchForAutocastFunction(PinUnderCursor->PinType, VariablePinType).IsSet()
205             Иначе
207               Записывает в bCanAutocast значение Schema->SearchForAutocastFunction(VariablePinType, PinUnderCursor->PinType).IsSet()
210             Вызывает Args.Add(TEXT("PinUnderCursor"), FText::FromName(PinUnderCursor->PinName))
212             Если ((bTypeMatch || bCanAutocast || bCanAutoConvert) && bCanWriteIfNeeded)
214               Вызывает SetFeedbackMessageOK(bIsRead ? FText::Format(LOCTEXT("MakeThisEqualThat_PinEqualVariableName", "Make {PinUnderCursor} = {VariableName}"), Args) : FText::Format(LOCTEXT("MakeThisEqualThat_VariableNameEqualPin", "Make {VariableName} = {PinUnderCursor}"), Args))
218             Иначе
220               Вызывает SetFeedbackMessageError(bCanWriteIfNeeded ? FText::Format(LOCTEXT("NotCompatible_Error", "The type of '{VariableName}' is not compatible with {PinUnderCursor}"), Args) : FText::Format(LOCTEXT("ReadOnlyVar_Error", "Cannot write to read-only variable '{VariableName}'"), Args))
226       Иначе
228         Вызывает Args.Add(TEXT("Scope"), FText::FromString(PinUnderCursor->GetOwningNode()->GetGraph()->GetName()))
230         Вызывает SetFeedbackMessageError(FText::Format( LOCTEXT("IncorrectGraphForPin_Error", "Cannot place local variable '{VariableName}' in external scope '{Scope}'"), Args))
233     Иначе
233       Если (VarNodeUnderCursor)
235         Объявляет — FFormatNamedArguments Args;
236         Вызывает Args.Add(TEXT("VariableName"), FText::FromString(VariableString))
238         Если (CanVariableBeDropped(VariableProperty, *VarNodeUnderCursor->GetGraph()))
240           Объявляет — const bool bIsRead = VarNodeUnderCursor->IsA(UK2Node_VariableGet::StaticClass());
241           Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(VarNodeUnderCursor);
242           Объявляет — const bool bWritableProperty = (FBlueprintEditorUtils::IsPropertyWritableInBlueprint(Blueprint, VariableProperty) == FBlueprintEditorUtils::EPropertyWritableState::Writable);
243           Объявляет — const bool bCanWriteIfNeeded = bIsRead || bWritableProperty;
245           Объявляет — const bool bHasSplitPins = NodeHasSplitPins(VarNodeUnderCursor);
247           Если (bHasSplitPins)
249             Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("SplitPinVar_Error", "Cannot change '{VariableName}' because it has split pins"), Args))
251           Иначе
251             Если (bCanWriteIfNeeded)
253               Вызывает Args.Add(TEXT("ReadOrWrite"), bIsRead ? LOCTEXT("Read", "read") : LOCTEXT("Write", "write"))
254               Вызывает SetFeedbackMessageOK(WillBreakLinks(VarNodeUnderCursor, VariableProperty) ? FText::Format(LOCTEXT("ChangeNodeToWarnBreakLinks", "Change node to {ReadOrWrite} '{VariableName}', WARNING this will break links!"), Args) : FText::Format(LOCTEXT("ChangeNodeTo", "Change node to {ReadOrWrite} '{VariableName}'"), Args))
258             Иначе
260               Вызывает SetFeedbackMessageError(FText::Format( LOCTEXT("ReadOnlyVar_Error", "Cannot write to read-only variable '{VariableName}'"), Args))
263         Иначе
265           Вызывает Args.Add(TEXT("Scope"), FText::FromString(VarNodeUnderCursor->GetGraph()->GetName()))
267           Вызывает SetFeedbackMessageError(FText::Format( LOCTEXT("IncorrectGraphForNodeReplace_Error", "Cannot replace node with local variable '{VariableName}' in external scope '{Scope}'"), Args))
270       Иначе
270         Если (bAltDrag && !bCanMakeSetter)
272           Объявляет — FFormatNamedArguments Args;
273           Вызывает Args.Add(TEXT("VariableName"), FText::FromString(VariableString))
275           Вызывает SetFeedbackMessageError(FText::Format(LOCTEXT("CannotPlaceSetter", "Variable '{VariableName}' is readonly, you cannot set this variable."), Args))
277         Иначе
279           Вызывает FMyBlueprintItemDragDropAction::HoverTargetChanged()
```

<a id="sym-1041735"></a>

## FKismetVariableDragDropAction::GetDefaultStatusSymbol

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 283 · function

```
void FKismetVariableDragDropAction::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

AST · строки 283–286

```
285 Записывает в PrimaryBrushOut значение FBlueprintEditor::GetVarIconAndColor(VariableSource.Get(), VariableName, IconColorOut, SecondaryBrushOut, SecondaryColorOut)
```

<a id="sym-1041736"></a>

## FKismetVariableDragDropAction::DroppedOnPin

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 288 · function

```
FReply FKismetVariableDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 288–349

```
290 Если (UEdGraphPin* TargetPin = GetHoveredPin())
292   Если (!TargetPin->bOrphanedPin)
294     Объявляет — FProperty* VariableProperty = GetVariableProperty();
295     Если (!TargetPin->GetSchema()->CanVariableBeDropped(TargetPin->GetOwningNode()->GetGraph(), VariableProperty))
297       Возвращает FReply::Unhandled()
300     Объявляет — bool DropReply = ((UEdGraphSchema*)TargetPin->GetSchema())->RequestVariableDropOnPin(TargetPin->GetOwningNode()->GetGraph(), VariableProperty, TargetPin, FDeprecateSlateVector2D(GraphPosition), FDeprecateSlateVector2D(ScreenPosition));
301     Если (DropReply)
303       Возвращает FReply::Handled()
306     Если (const UEdGraphSchema_K2* Schema = Cast<const UEdGraphSchema_K2>(TargetPin->GetSchema()))
308       Объявляет — const bool bIsExecPin = Schema->IsExecPin(*TargetPin);
310       Если (CanVariableBeDropped(VariableProperty, *TargetPin->GetOwningNode()->GetGraph()))
312         Объявляет — const bool bIsRead = (TargetPin->Direction == EGPD_Input) && !bIsExecPin;
313         Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(TargetPin->GetOwningNode());
314         Объявляет — const bool bWritableProperty = (FBlueprintEditorUtils::IsPropertyWritableInBlueprint(Blueprint, VariableProperty) == FBlueprintEditorUtils::EPropertyWritableState::Writable);
315         Объявляет — const bool bCanWriteIfNeeded = bIsRead || bWritableProperty;
317         Объявляет — FEdGraphPinType VariablePinType;
318         Вызывает Schema->ConvertPropertyToPinType(VariableProperty, VariablePinType)
319         Объявляет — const bool bTypeMatch = Schema->ArePinTypesCompatible(VariablePinType, TargetPin->PinType) || bIsExecPin;
320         Объявляет — const bool bCanAutoConvert = Schema->FindSpecializedConversionNode(VariablePinType, *TargetPin, false).IsSet();
321         Объявляет — bool bCanAutocast = false;
322         Если (TargetPin->Direction == EGPD_Output)
324           Записывает в bCanAutocast значение Schema->SearchForAutocastFunction(TargetPin->PinType, VariablePinType).IsSet()
326         Иначе
328           Записывает в bCanAutocast значение Schema->SearchForAutocastFunction(VariablePinType, TargetPin->PinType).IsSet()
331         Если ((bTypeMatch || bCanAutocast || bCanAutoConvert) && bCanWriteIfNeeded)
333           Объявляет — FEdGraphSchemaAction_K2NewNode Action;
335           Объявляет — UK2Node_Variable* VarNode = bIsRead ? (UK2Node_Variable*)NewObject<UK2Node_VariableGet>() : (UK2Node_Variable*)NewObject<UK2Node_VariableSet>();
336           Записывает в Action.NodeTemplate значение VarNode
338           Объявляет — UBlueprint* DropOnBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetPin->GetOwningNode()->GetGraph());
339           Вызывает UEdGraphSchema_K2::ConfigureVarNode(VarNode, VariableName, VariableSource.Get(), DropOnBlueprint)
341           Вызывает Action.PerformAction(TargetPin->GetOwningNode()->GetGraph(), TargetPin, FDeprecateSlateVector2D(GraphPosition))
348 Возвращает FReply::Handled()
```

<a id="sym-1041737"></a>

## FKismetVariableDragDropAction::DroppedOnNode

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 351 · function

```
FReply FKismetVariableDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 351–422

```
353 Если (UEdGraphNode* TargetNode = GetHoveredNode())
355   Объявляет — FProperty* VariableProperty = GetVariableProperty();
356   Если (!TargetNode->GetSchema()->CanVariableBeDropped(TargetNode->GetGraph(), VariableProperty))
358     Возвращает FReply::Unhandled()
361   Объявляет — bool DropReply = ((UEdGraphSchema*)TargetNode->GetSchema())->RequestVariableDropOnNode(TargetNode->GetGraph(), VariableProperty, TargetNode, FDeprecateSlateVector2D(GraphPosition), FDeprecateSlateVector2D(ScreenPosition));
362   Если (DropReply)
364     Возвращает FReply::Handled()
368 Объявляет — UK2Node_Variable* TargetNode = Cast<UK2Node_Variable>(GetHoveredNode());
370 Если (TargetNode && (VariableName != TargetNode->GetVarName()))
372   Объявляет — FProperty* VariableProperty = GetVariableProperty();
374   Если (CanVariableBeDropped(VariableProperty, *TargetNode->GetGraph()) && !NodeHasSplitPins(TargetNode))
376     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReplacePinVariable", "Replace Pin Variable"));
378     Объявляет — const FName OldVarName = TargetNode->GetVarName();
379     Объявляет — const UEdGraphSchema_K2* Schema = Cast<const UEdGraphSchema_K2>(TargetNode->GetSchema());
381     Объявляет — TArray<class UEdGraphPin*> BadLinks;
382     Вызывает GetLinksThatWillBreak(TargetNode,VariableProperty,BadLinks)
385     Объявляет — UBlueprint* DropOnBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetNode->GetGraph());
386     Объявляет — UEdGraphPin* Pin = TargetNode->FindPin(OldVarName);
387     Вызывает DropOnBlueprint->Modify()
388     Вызывает TargetNode->Modify()
390     Если (Pin != nullptr)
392       Вызывает Pin->Modify()
395     Вызывает UEdGraphSchema_K2::ConfigureVarNode(TargetNode, VariableName, VariableSource.Get(), DropOnBlueprint)
397     Если ((Pin == nullptr) || (Pin->LinkedTo.Num() == BadLinks.Num()) || (Schema == nullptr))
399       Вызывает TargetNode->GetSchema()->ReconstructNode(*TargetNode)
401     Иначе
403       Объявляет — FEdGraphPinType NewPinType;
404       Вызывает Schema->ConvertPropertyToPinType(VariableProperty,NewPinType)
406       Записывает в Pin->PinName значение VariableName
407       Записывает в Pin->PinType значение NewPinType
410       Цикл — for (TArray<class UEdGraphPin*>::TIterator OtherPinIt(BadLinks);OtherPinIt;++OtherPinIt)
412         Вызывает Pin->BreakLinkTo(*OtherPinIt)
416     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(DropOnBlueprint)
418     Возвращает FReply::Handled()
421 Возвращает FReply::Unhandled()
```

<a id="sym-1041738"></a>

## FKismetVariableDragDropAction::MakeGetter

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 424 · function

```
void FKismetVariableDragDropAction::MakeGetter(FNodeConstructionParams InParams)
```

AST · строки 424–433

```
426 Вызывает check(InParams.Graph)
428 Объявляет — const UEdGraphSchema_K2* K2_Schema = Cast<const UEdGraphSchema_K2>(InParams.Graph->GetSchema());
429 Если (K2_Schema)
431   Вызывает K2_Schema->SpawnVariableGetNode(InParams.GraphPosition, InParams.Graph, InParams.VariableName, InParams.VariableSource.Get())
```

<a id="sym-1041739"></a>

## FKismetVariableDragDropAction::MakeSetter

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 435 · function

```
void FKismetVariableDragDropAction::MakeSetter(FNodeConstructionParams InParams)
```

AST · строки 435–444

```
437 Вызывает check(InParams.Graph)
439 Объявляет — const UEdGraphSchema_K2* K2_Schema = Cast<const UEdGraphSchema_K2>(InParams.Graph->GetSchema());
440 Если (K2_Schema)
442   Вызывает K2_Schema->SpawnVariableSetNode(InParams.GraphPosition, InParams.Graph, InParams.VariableName, InParams.VariableSource.Get())
```

<a id="sym-1041740"></a>

## FKismetVariableDragDropAction::CanExecuteMakeSetter

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 446 · function

```
bool FKismetVariableDragDropAction::CanExecuteMakeSetter(FNodeConstructionParams InParams,FProperty * InVariableProperty)
```

AST · строки 446–468

```
448 Вызывает check(InVariableProperty)
449 Вызывает check(InParams.VariableSource.Get())
450 Вызывает check(InParams.Graph)
452 Если (UClass* VariableSourceClass = Cast<UClass>(InParams.VariableSource.Get()))
454   Объявляет — const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(InParams.Graph);
455   Объявляет — const bool bWritableProperty = (FBlueprintEditorUtils::IsPropertyWritableInBlueprint(Blueprint, InVariableProperty) == FBlueprintEditorUtils::EPropertyWritableState::Writable);
457   Объявляет — bool bSupportsImpureNodes = false;
458   Объявляет — const UEdGraphSchema_K2* K2_Schema = Cast<const UEdGraphSchema_K2>(InParams.Graph->GetSchema());
459   Если (K2_Schema)
461     Записывает в bSupportsImpureNodes значение K2_Schema->DoesGraphSupportImpureFunctions(InParams.Graph)
464   Возвращает (bSupportsImpureNodes && bWritableProperty && !VariableSourceClass->HasAnyClassFlags(CLASS_Const))
467 Возвращает true
```

<a id="sym-1041741"></a>

## FKismetVariableDragDropAction::DroppedOnPanel

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 470 · function

```
FReply FKismetVariableDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 470–553

```
472 Объявляет — FProperty* VariableProperty = GetVariableProperty();
473 Объявляет — bool DropReply = ((UEdGraphSchema*)Graph.GetSchema())->RequestVariableDropOnPanel(GetHoveredGraph(), VariableProperty, FDeprecateSlateVector2D(GraphPosition), FDeprecateSlateVector2D(ScreenPosition));
474 Если (DropReply)
476   Возвращает FReply::Handled()
479 Если (Graph.GetSchema()->IsA<UEdGraphSchema_K2>())
481   Если (VariableProperty && CanVariableBeDropped(VariableProperty, Graph))
483     Объявляет — UStruct* Outer = VariableProperty->GetOwnerChecked<UStruct>();
485     Объявляет — FNodeConstructionParams NewNodeParams;
486     Записывает в NewNodeParams.VariableName значение VariableName
487     Записывает в NewNodeParams.Graph значение &Graph
488     Записывает в NewNodeParams.GraphPosition значение GraphPosition
489     Записывает в NewNodeParams.VariableSource значение Outer
492     Вызывает AnalyticCallback.ExecuteIfBound()
495     Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
496     Объявляет — const bool bModifiedKeysActive = ModifierKeys.IsControlDown() || ModifierKeys.IsAltDown();
497     Объявляет — const bool bAutoCreateGetter = bModifiedKeysActive ? ModifierKeys.IsControlDown() : bControlDrag;
498     Объявляет — const bool bAutoCreateSetter = bModifiedKeysActive ? ModifierKeys.IsAltDown() : bAltDrag;
500     Если (bAutoCreateGetter || bAutoCreateSetter)
502       Если (bAutoCreateGetter || !CanExecuteMakeSetter(NewNodeParams, VariableProperty))
504         Вызывает MakeGetter(NewNodeParams)
505         Обновляет NewNodeParams.GraphPosition.Y операцией += с 50.f
507       Если (bAutoCreateSetter && CanExecuteMakeSetter( NewNodeParams, VariableProperty))
509         Вызывает MakeSetter(NewNodeParams)
513     Иначе
515       Объявляет — FMenuBuilder MenuBuilder(true, NULL);
516       Объявляет — const FText VariableNameText = FText::FromName( VariableName );
518       Вызывает MenuBuilder.BeginSection("BPVariableDroppedOn", VariableNameText )
520       Вызывает MenuBuilder.AddMenuEntry( FText::Format( LOCTEXT("CreateGetVariable", "Get {0}"), VariableNameText ), FText::Format( LOCTEXT("CreateVariableGetterToolTip", "Create Getter for variable '{0}'\n(Ctrl-drag to automatically create a getter)"), VariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetVariableDragDropAction::MakeGetter, NewNodeParams), FCanExecuteAction()) )
528       Вызывает MenuBuilder.AddMenuEntry( FText::Format( LOCTEXT("CreateSetVariable", "Set {0}"), VariableNameText ), FText::Format( LOCTEXT("CreateVariableSetterToolTip", "Create Setter for variable '{0}'\n(Alt-drag to automatically create a setter)"), VariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FKismetVariableDragDropAction::MakeSetter, NewNodeParams), FCanExecuteAction::CreateStatic(&FKismetVariableDragDropAction::CanExecuteMakeSetter, NewNodeParams, VariableProperty )) )
537       Объявляет — TSharedRef< SWidget > PanelWidget = Panel;
539       Вызывает FSlateApplication::Get().PushMenu( PanelWidget, FWidgetPath(), MenuBuilder.MakeWidget(), ScreenPosition, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu) )
547       Вызывает MenuBuilder.EndSection()
552 Возвращает FReply::Handled()
```

<a id="sym-1041742"></a>

## FKismetVariableDragDropAction::CanVariableBeDropped

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 555 · function

```
bool FKismetVariableDragDropAction::CanVariableBeDropped(const FProperty * InVariableProperty,const UEdGraph & InGraph) const
```

AST · строки 555–574

```
557 Объявляет — bool bCanVariableBeDropped = false;
558 Если (InVariableProperty)
561   Записывает в bCanVariableBeDropped значение IsFromBlueprint(FBlueprintEditorUtils::FindBlueprintForGraph(&InGraph))
564   Если (bCanVariableBeDropped && InVariableProperty->GetOwner<UFunction>())
567     Если (FBlueprintEditorUtils::GetTopLevelGraph(&InGraph)->GetFName() != InVariableProperty->GetOwner<UFunction>()->GetFName())
569       Записывает в bCanVariableBeDropped значение false
573 Возвращает bCanVariableBeDropped
```

<a id="sym-1041743"></a>

## FKismetVariableDragDropAction::GetLocalVariableScope

Source/Editor/Kismet/Private/BPVariableDragDropAction.cpp, строка 576 · function

```
UStruct * FKismetVariableDragDropAction::GetLocalVariableScope() const
```

AST · строки 576–583

```
578 Если ( VariableSource->IsA(UFunction::StaticClass()) )
580   Возвращает VariableSource.Get()
582 Возвращает NULL
```

<a id="sym-1041744"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogBatchProcess)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1041745"></a>

## UE::Private::ReadStringFromFile

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 23 · prototype

```
FUtf8String UE::Private::ReadStringFromFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041746)

<a id="sym-1041746"></a>

## UE::Private::ReadStringFromFile

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 33 · function

```
FUtf8String UE::Private::ReadStringFromFile(const TCHAR * Filename)
```

Границы Ctags · строки 33–50

```
35 Объявляет — TUniquePtr<FArchive> Reader(IFileManager::Get().CreateFileReader(Filename));
36 Если (!Reader.IsValid())
38   Возвращает FUtf8String()
40 Объявляет — FUtf8String ResultString;
41 Объявляет — int64 TotalSize = Reader->TotalSize();
42 Если (TotalSize > 0 && TotalSize < TNumericLimits<int32>::Max())
44   Вызывает ResultString.GetCharArray().Reserve(TotalSize+1)
45   Вызывает ResultString.GetCharArray().SetNum(TotalSize)
46   Вызывает Reader->Serialize(ResultString.GetCharArray().GetData(), TotalSize)
47   Вызывает ResultString.GetCharArray().Add(UTF8CHAR('\0'))
49 Возвращает ResultString
```

<a id="sym-1041747"></a>

## FBatchProcessCoordinator::FBatchProcessCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 52 · function

```
FBatchProcessCoordinator::FBatchProcessCoordinator(const FString * ClientAddress,int32 InNumWorkers)
```

AST · строки 52–101

```
53 Инициализирует — : NumWorkers(InNumWorkers) , bIsCompleted(false) , bIsSealed(false)
58 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
59 Вызывает check(SocketSubsystem)
60 Записывает в ListenAddr значение SocketSubsystem->GetLocalBindAddr(*GLog)
61 Вызывает ListenAddr->SetIp(UE::Private::CoordinatorIP)
62 Вызывает ListenAddr->SetPort(UE::Private::BatchProcessSocketHelpers::DefaultPortNumber)
63 Записывает в CoordinatorSocket значение SocketSubsystem->CreateSocket(NAME_Stream, UE::Private::BatchCoordinatorName, ListenAddr->GetProtocolType())
64 Вызывает CoordinatorSocket->SetReuseAddr()
66 Объявляет — const bool bBindSuccessful = CoordinatorSocket->Bind(*ListenAddr);
67 Вызывает check(bBindSuccessful)
69 Объявляет — const bool bListenSuccessful = CoordinatorSocket->Listen(UE::Private::MaxConnections);
70 Вызывает check(bListenSuccessful)
74 Если (ClientAddress)
77   Объявляет — TSharedPtr<class FInternetAddr> ClientAddr = SocketSubsystem->GetLocalBindAddr(*GLog);
78   Объявляет — bool bIpValid = false;
79   Вызывает ClientAddr->SetIp(**ClientAddress, bIpValid)
80   Вызывает ClientAddr->SetPort(61580)
81   Вызывает check(bIpValid)
83   Объявляет — FSocket* ToClient = SocketSubsystem->CreateSocket(NAME_Stream, UE::Private::BatchCoordinatorName, ClientAddr->GetProtocolType());
84   Объявляет — bool bConnected = ToClient->Connect(*ClientAddr);
85   Вызывает check(bConnected)
86   Вызывает check(UE::Private::BatchProcessSocketHelpers::SendString(*ToClient, UE::Private::CoordinatorIPStr))
88   Вызывает ActiveWorkers.Add( { EWorkerState::Starting, FProcHandle(), FPlatformTime::Seconds(), TEXT("DummyWorker") } )
97   Вызывает SocketSubsystem->DestroySocket(ToClient)
99   Вызывает check(GetNumWorkers() == 1)
```

<a id="sym-1041748"></a>

## FBatchProcessCoordinator::~FBatchProcessCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 103 · function

```
FBatchProcessCoordinator::~FBatchProcessCoordinator()
```

Передаёт управление Abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает Abort()
```

<a id="sym-1041749"></a>

## FBatchProcessCoordinator::SubmitFile

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 108 · function

```
void FBatchProcessCoordinator::SubmitFile(const TCHAR * Filename)
```

AST · строки 108–117

```
110 Объявляет — FUtf8String Command = UE::Private::ReadStringFromFile(Filename);
111 Если (Command == FUtf8String())
113   Вызывает HandleError(FString::Printf(TEXT("Failed to read job file: %s"), Filename))
114   Завершает вызов без значения
116 Вызывает Submit(Command)
```

<a id="sym-1041750"></a>

## FBatchProcessCoordinator::Submit

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 119 · function

```
void FBatchProcessCoordinator::Submit(const FUtf8String & JsonCommand)
```

AST · строки 119–147

```
121 Объявляет — TSharedPtr<FJsonObject> JsonObject;
122 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> JsonReader = TJsonReaderFactory<UTF8CHAR>::Create(JsonCommand);
123 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid())
125   Вызывает HandleError(TEXT("Failed to parse job JSON"))
126   Завершает вызов без значения
129 Объявляет — const bool bFoundFunction = JsonObject->TryGetStringField(TEXT("Function"), FunctionAsString);
130 Если (!bFoundFunction)
132   Вызывает HandleError(TEXT("Job JSON missing required field: \"function\""))
133   Завершает вызов без значения
136 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArgumentsField;
137 Если (!JsonObject->TryGetArrayField(TEXT("Arguments"), ArgumentsField))
139   Вызывает HandleError(TEXT("Job JSON missing required field: \"arguments\""))
140   Завершает вызов без значения
143 Перебор — for (const TSharedPtr<FJsonValue>& Arg : *ArgumentsField)
145   Вызывает AppendJob(Arg)
```

<a id="sym-1041751"></a>

## FBatchProcessCoordinator::AppendJob

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 149 · function

```
void FBatchProcessCoordinator::AppendJob(TSharedPtr<FJsonValue> Argument)
```

AST · строки 149–165

```
151 Объявляет — FBatchJobResult& Result = JobResults.AddDefaulted_GetRef();
155 Объявляет — const TSharedPtr<FJsonObject>* ObjPtr = nullptr;
156 Если (Argument.IsValid() && Argument->TryGetObject(ObjPtr))
158   Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Result.ArgumentSummary);
160   Вызывает FJsonSerializer::Serialize((*ObjPtr).ToSharedRef(), Writer)
163 Вызывает JobArguments.Add(MoveTemp(Argument))
164 Вызывает JobRetryCount.Add(0)
```

<a id="sym-1041752"></a>

## FBatchProcessCoordinator::Seal

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 167 · function

```
void FBatchProcessCoordinator::Seal()
```

Выполняет присваивание bIsSealed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в bIsSealed значение true
```

<a id="sym-1041753"></a>

## FBatchProcessCoordinator::Abort

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 172 · function

```
void FBatchProcessCoordinator::Abort()
```

Передаёт управление HandleCleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает HandleCleanup()
```

<a id="sym-1041754"></a>

## FBatchProcessCoordinator::Tick

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 177 · function

```
bool FBatchProcessCoordinator::Tick()
```

AST · строки 177–186

```
179 Вызывает AcceptConnections()
180 Вызывает ReceiveHandshakes()
181 Вызывает LaunchNewWorkers()
182 Вызывает UpdateActiveWorkers()
183 Вызывает CheckCompletion()
185 Возвращает !bIsCompleted
```

<a id="sym-1041755"></a>

## FBatchProcessCoordinator::HasAnyErrors

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 188 · function

```
bool FBatchProcessCoordinator::HasAnyErrors() const
```

AST · строки 188–202

```
190 Если (!ErrorRecord.IsEmpty())
192   Возвращает true
194 Перебор — for(const FWorkerStateData& Worker : ActiveWorkers)
196   Если (IsErrorState(Worker.WorkerState))
198     Возвращает true
201 Возвращает false
```

<a id="sym-1041756"></a>

## FBatchProcessCoordinator::GetErrorString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 204 · function

```
FString FBatchProcessCoordinator::GetErrorString() const
```

AST · строки 204–207

```
206 Возвращает ErrorRecord
```

<a id="sym-1041757"></a>

## FBatchProcessCoordinator::GetNumJobs

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 209 · function

```
int32 FBatchProcessCoordinator::GetNumJobs() const
```

Возвращает результат JobResults.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает JobResults.Num()
```

<a id="sym-1041758"></a>

## FBatchProcessCoordinator::GetJobResult

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 214 · function

```
const FBatchJobResult & FBatchProcessCoordinator::GetJobResult(int32 Idx) const
```

Возвращает результат индексирования JobResults значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа JobResults.

Границы Ctags · строки 214–217

```
216 Возвращает JobResults[Idx]
```

<a id="sym-1041759"></a>

## FBatchProcessCoordinator::GetFunctionAsString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 219 · function

```
const FString & FBatchProcessCoordinator::GetFunctionAsString() const
```

Границы Ctags · строки 219–222

```
221 Возвращает FunctionAsString
```

<a id="sym-1041760"></a>

## FBatchProcessCoordinator::HandleCleanup

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 224 · function

```
void FBatchProcessCoordinator::HandleCleanup()
```

AST · строки 224–248

```
226 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
228 Если (CoordinatorSocket)
230   Вызывает SocketSubsystem->DestroySocket(CoordinatorSocket)
231   Записывает в CoordinatorSocket значение nullptr
234 Перебор — for (FSocket* Socket : PendingWorkerSockets)
236   Вызывает SocketSubsystem->DestroySocket(Socket)
238 Вызывает PendingWorkerSockets.Reset()
240 Перебор — for (FWorkerStateData& Worker : ActiveWorkers)
242   Если (Worker.Socket)
244     Вызывает SocketSubsystem->DestroySocket(Worker.Socket)
245     Записывает в Worker.Socket значение nullptr
```

<a id="sym-1041761"></a>

## FBatchProcessCoordinator::HandleError

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 250 · function

```
void FBatchProcessCoordinator::HandleError(const FString & Error)
```

AST · строки 250–257

```
252 Если (!ErrorRecord.IsEmpty())
254   Обновляет ErrorRecord операцией += с TEXT("\n")
256 Обновляет ErrorRecord операцией += с Error
```

<a id="sym-1041762"></a>

## FBatchProcessCoordinator::GetNumWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 259 · function

```
int32 FBatchProcessCoordinator::GetNumWorkers() const
```

AST · строки 259–262

```
261 Возвращает NumWorkers
```

<a id="sym-1041763"></a>

## FBatchProcessCoordinator::GetNumLaunchingWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 264 · function

```
int32 FBatchProcessCoordinator::GetNumLaunchingWorkers() const
```

AST · строки 264–275

```
266 Объявляет — int32 Count = 0;
267 Перебор — for (const FWorkerStateData& Worker : ActiveWorkers)
269   Если (Worker.WorkerState == EWorkerState::Starting)
271     Операция — ++Count
274 Возвращает Count
```

<a id="sym-1041764"></a>

## FBatchProcessCoordinator::GetNumActiveWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 277 · function

```
int32 FBatchProcessCoordinator::GetNumActiveWorkers() const
```

AST · строки 277–290

```
279 Объявляет — int32 Count = 0;
280 Перебор — for (const FWorkerStateData& Worker : ActiveWorkers)
282   Если (Worker.WorkerState == EWorkerState::Starting || Worker.WorkerState == EWorkerState::WaitingForWork || Worker.WorkerState == EWorkerState::Running)
286     Операция — ++Count
289 Возвращает Count
```

<a id="sym-1041765"></a>

## FBatchProcessCoordinator::RegisterPendingWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 292 · function

```
void FBatchProcessCoordinator::RegisterPendingWorker()
```

AST · строки 292–303

```
295 Вызывает ActiveWorkers.Add( { EWorkerState::Starting, FProcHandle(), FPlatformTime::Seconds(), TEXT("PrelaunchedWorker") } )
```

<a id="sym-1041766"></a>

## FBatchProcessCoordinator::AcceptConnections

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 305 · function

```
void FBatchProcessCoordinator::AcceptConnections()
```

AST · строки 305–320

```
307 Объявляет — bool bHasPendingConnection = false;
308 Если (!CoordinatorSocket->HasPendingConnection(bHasPendingConnection) || !bHasPendingConnection)
310   Завершает вызов без значения
313 Объявляет — FSocket* ClientSocket = CoordinatorSocket->Accept(UE::Private::BatchCoordinatorName);
314 Если (!ClientSocket)
316   Завершает вызов без значения
319 Вызывает PendingWorkerSockets.Add(ClientSocket)
```

<a id="sym-1041767"></a>

## FBatchProcessCoordinator::ReceiveHandshakes

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 322 · function

```
void FBatchProcessCoordinator::ReceiveHandshakes()
```

AST · строки 322–382

```
326 Цикл — for(int32 Idx = PendingWorkerSockets.Num() - 1; Idx >= 0; --Idx)
328   Объявляет — FSocket* Socket = PendingWorkerSockets[Idx];
330   Объявляет — uint32 PendingBytes = 0;
331   Если (!Socket->HasPendingData(PendingBytes))
336     Если (Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::Zero()))
338       Вызывает HandleError(TEXT("Pending worker closed connection before sending handshake"))
339       Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
340       Вызывает PendingWorkerSockets.RemoveAt(Idx)
342     Переходит к следующей итерации — continue;
344   Если (PendingBytes < sizeof(uint32))
346     Переходит к следующей итерации — continue;
349   Объявляет — uint32 WorkerId = 0;
350   Если (!UE::Private::BatchProcessSocketHelpers::RecvUint32(*Socket, WorkerId))
352     Вызывает HandleError(TEXT("Worker connected but failed to send handshake ID"))
353     Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
354     Вызывает PendingWorkerSockets.RemoveAt(Idx)
355     Переходит к следующей итерации — continue;
358   Если (!ActiveWorkers.IsValidIndex((int32)WorkerId))
360     Вызывает HandleError(FString::Printf(TEXT("Worker sent out-of-range ID %u (have %d slots)"), WorkerId, ActiveWorkers.Num()))
362     Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
363     Вызывает PendingWorkerSockets.RemoveAt(Idx)
364     Переходит к следующей итерации — continue;
367   Объявляет — FWorkerStateData& Worker = ActiveWorkers[WorkerId];
368   Если (Worker.Socket != nullptr)
370     Вызывает HandleError(FString::Printf(TEXT("Worker ID %u connected twice"), WorkerId))
371     Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
372     Вызывает PendingWorkerSockets.RemoveAt(Idx)
373     Переходит к следующей итерации — continue;
376   Записывает в Worker.Socket значение Socket
377   Объявляет — const double BootElapsed = FPlatformTime::Seconds() - Worker.LastStateChangeTime;
378   Вызывает UE_LOGF(LogBatchProcess, Display, "Worker %d ready  (boot: %.1fs)", WorkerId, BootElapsed)
379   Записывает в Worker.WorkerState значение EWorkerState::WaitingForWork
380   Вызывает PendingWorkerSockets.RemoveAt(Idx)
```

<a id="sym-1041768"></a>

## FBatchProcessCoordinator::LaunchNewWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 384 · function

```
void FBatchProcessCoordinator::LaunchNewWorkers()
```

AST · строки 384–446

```
386 Если (CompletionCounter == JobResults.Num())
388   Завершает вызов без значения
395 Объявляет — const int32 RemainingJobs = JobResults.Num() - CompletionCounter;
396 Если (RemainingJobs <= 0)
398   Завершает вызов без значения
400 Объявляет — int32 NumLiveWorkers = 0;
401 Перебор — for (const FWorkerStateData& W : ActiveWorkers)
403   Если (W.WorkerState == EWorkerState::Starting || W.WorkerState == EWorkerState::WaitingForWork || W.WorkerState == EWorkerState::Running)
407     Операция — ++NumLiveWorkers
410 Объявляет — const int32 NumToLaunch = FMath::Min(GetNumWorkers(), RemainingJobs) - NumLiveWorkers;
411 Если (NumToLaunch <= 0)
413   Завершает вызов без значения
416 Объявляет — const FString LaunchExecutableName = FPlatformProcess::ExecutablePath();
417 Объявляет — FString ProjectPath = FPaths::GetProjectFilePath();
419 Цикл — for(int32 I = 0; I < NumToLaunch; ++I)
423   Объявляет — const int32 NewWorkerIndex = ActiveWorkers.Num();
424   Объявляет — FString ScratchLaunchString = FString::Printf( TEXT("%s -run=BatchWorkerCommandlet %s:%d %d -coordinatorpid=%u -unattended -nopause -nosplash -NoExceptionHandler -nullrhi -nosound -notexturestreaming"), *ProjectPath, UE::Private::CoordinatorIPStr, UE::Private::BatchProcessSocketHelpers::DefaultPortNumber, NewWorkerIndex, FPlatformProcess::GetCurrentProcessId());
428   Вызывает ActiveWorkers.Add( { EWorkerState::Starting, FPlatformProcess::CreateProc( *LaunchExecutableName, *ScratchLaunchString, false, true, true, nullptr, 0, nullptr, nullptr), FPlatformTime::Seconds(), MoveTemp(ScratchLaunchString) } )
```

<a id="sym-1041769"></a>

## FBatchProcessCoordinator::UpdateActiveWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 448 · function

```
void FBatchProcessCoordinator::UpdateActiveWorkers()
```

AST · строки 448–454

```
450 Вызывает FindCrashedWorkers()
451 Вызывает FindStuckWorkers()
452 Вызывает ProcessResultsFromWorkers()
453 Вызывает GiveWorkToWorkers()
```

<a id="sym-1041770"></a>

## FBatchProcessCoordinator::CheckCompletion

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 456 · function

```
void FBatchProcessCoordinator::CheckCompletion()
```

AST · строки 456–507

```
459 Если (!bIsSealed)
461   Завершает вызов без значения
464 Если (CompletionCounter == JobResults.Num())
468   Перебор — for(FWorkerStateData& Worker : ActiveWorkers)
470     Если (Worker.Socket && (Worker.WorkerState == EWorkerState::Running || Worker.WorkerState == EWorkerState::WaitingForWork))
474       Вызывает Worker.Socket->Close()
475       Вызывает Worker.ChangeState(EWorkerState::ShuttingDown)
478   Записывает в bIsCompleted значение true
479   Завершает вызов без значения
482 Объявляет — const auto IsTerminalState = [](EWorkerState WorkerState) { return WorkerState == EWorkerState::FailedToStart || WorkerState == EWorkerState::FailedToShutdown || WorkerState == EWorkerState::ShuttingDown; };
489 Объявляет — bool bAllWorkersAreDone = true;
490 Перебор — for(FWorkerStateData& Worker : ActiveWorkers)
492   Если (!IsTerminalState(Worker.WorkerState))
494     Записывает в bAllWorkersAreDone значение false
498 Если (bAllWorkersAreDone && ActiveWorkers.Num() > 0)
500   Вызывает FailAllRemainingJobs()
501   Записывает в bIsCompleted значение true
503 Иначе
505   Вызывает check(!bIsCompleted)
```

<a id="sym-1041771"></a>

## FBatchProcessCoordinator::CheckCompletion::__anonbc48c0c70102

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 483 · function

```
FBatchProcessCoordinator::CheckCompletion::__anonbc48c0c70102(EWorkerState WorkerState)
```

Лямбда AST · строки 483–487

```
482 Захват лямбды — []
484 Возвращает WorkerState == EWorkerState::FailedToStart || WorkerState == EWorkerState::FailedToShutdown || WorkerState == EWorkerState::ShuttingDown
```

<a id="sym-1041772"></a>

## FBatchProcessCoordinator::FindCrashedWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 509 · function

```
void FBatchProcessCoordinator::FindCrashedWorkers()
```

AST · строки 509–554

```
511 Перебор — for(FWorkerStateData& Worker : ActiveWorkers)
513   Если ( FPlatformProcess::IsProcRunning(Worker.Handle) || !Worker.Handle.IsValid())
516     Переходит к следующей итерации — continue;
519   Если (Worker.WorkerState == EWorkerState::Starting)
521     Вызывает HandleError(TEXT("Batch worker failed to start"))
522     Вызывает Worker.ChangeState(EWorkerState::FailedToStart)
524   Иначе
526     Если (Worker.Socket)
528       Вызывает Worker.Socket->Close()
531     Вызывает HandleError(FString::Printf(TEXT("Worker crashed: %s"), *Worker.LaunchString))
534     Если (Worker.CurrentJobIndex >= 0)
536       Объявляет — const int32 JobIdx = Worker.CurrentJobIndex;
537       Записывает в Worker.CurrentJobIndex значение -1
538       Если (JobRetryCount[JobIdx]++ < UE::Private::MaxJobRetries)
540         Вызывает RetryQueue.Add(JobIdx)
542       Иначе
544         Записывает в JobResults[JobIdx].State значение EBatchJobState::Completed
545         Записывает в JobResults[JobIdx].bEncounteredError значение true
546         Записывает в JobResults[JobIdx].Output значение TEXT("Worker crashed repeatedly on this job")
547         Операция — ++CompletionCounter
551     Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
```

<a id="sym-1041773"></a>

## FBatchProcessCoordinator::FindStuckWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 556 · function

```
void FBatchProcessCoordinator::FindStuckWorkers()
```

AST · строки 556–601

```
558 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
559 Перебор — for(FWorkerStateData& Worker : ActiveWorkers)
561   Если (Worker.WorkerState == EWorkerState::ShuttingDown)
563     Если (Worker.LastStateChangeTime + UE::Private::TimeoutLengthSeconds < CurrentTime)
565       Вызывает HandleError(TEXT("Worker failed to shut down in time"))
566       Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
569   Иначе
569     Если (Worker.WorkerState == EWorkerState::Running && Worker.LastResultTime + UE::Private::JobStuckTimeoutSeconds < CurrentTime)
572       Вызывает HandleError(FString::Printf(TEXT("Worker silent for %.0fs, terminating: %s"), UE::Private::JobStuckTimeoutSeconds, *Worker.LaunchString))
576       Если (Worker.CurrentJobIndex >= 0)
578         Объявляет — const int32 JobIdx = Worker.CurrentJobIndex;
579         Записывает в Worker.CurrentJobIndex значение -1
580         Если (JobRetryCount[JobIdx]++ < UE::Private::MaxJobRetries)
582           Вызывает RetryQueue.Add(JobIdx)
584         Иначе
586           Записывает в JobResults[JobIdx].State значение EBatchJobState::Completed
587           Записывает в JobResults[JobIdx].bEncounteredError значение true
588           Записывает в JobResults[JobIdx].Output значение TEXT("Worker timed out repeatedly on this job")
589           Операция — ++CompletionCounter
593       Вызывает FPlatformProcess::TerminateProc(Worker.Handle, true)
594       Если (Worker.Socket)
596         Вызывает Worker.Socket->Close()
598       Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
```

<a id="sym-1041774"></a>

## FBatchProcessCoordinator::GiveWorkToWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 603 · function

```
void FBatchProcessCoordinator::GiveWorkToWorkers()
```

AST · строки 603–651

```
605 Перебор — for (FWorkerStateData& Worker : ActiveWorkers)
607   Если (Worker.WorkerState != EWorkerState::WaitingForWork)
609     Переходит к следующей итерации — continue;
614   Объявляет — int32 JobIdx = -1;
615   Если (RetryQueue.Num() > 0)
617     Записывает в JobIdx значение RetryQueue.Last()
618     Вызывает RetryQueue.RemoveAt(RetryQueue.Num() - 1, 1, EAllowShrinking::No)
620   Иначе
620     Если (NextJobToDispatch < JobArguments.Num())
622       Записывает в JobIdx значение NextJobToDispatch++
624     Иначе
626       Выходит из ближайшего цикла или switch — break;
630   Объявляет — TArray<TSharedPtr<FJsonValue>> Arguments;
631   Вызывает Arguments.Add(JobArguments[JobIdx])
633   Объявляет — TSharedRef<FJsonObject> Object = ::MakeShared<FJsonObject>();
634   Вызывает Object->SetArrayField(TEXT("Arguments"), Arguments)
635   Вызывает Object->SetStringField(TEXT("Function"), FunctionAsString)
636   Вызывает Object->SetNumberField(TEXT("StartIndex"), JobIdx)
638   Если (!UE::Private::BatchProcessSocketHelpers::SendJsonValue(*Worker.Socket, Object))
640     Вызывает HandleError(FString::Printf(TEXT("Failed to send work to worker: %s"), *Worker.LaunchString))
641     Вызывает RetryQueue.Add(JobIdx)
642     Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
643     Переходит к следующей итерации — continue;
646   Записывает в Worker.CurrentJobIndex значение JobIdx
647   Записывает в Worker.LastResultTime значение FPlatformTime::Seconds()
648   Вызывает Worker.ChangeState(EWorkerState::Running)
649   Записывает в JobResults[JobIdx].State значение EBatchJobState::InProgress
```

<a id="sym-1041775"></a>

## FBatchProcessCoordinator::ProcessResultsFromWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 653 · function

```
void FBatchProcessCoordinator::ProcessResultsFromWorkers()
```

AST · строки 653–796

```
660 Перебор — for (FWorkerStateData& Worker : ActiveWorkers)
662   Если (Worker.WorkerState != EWorkerState::Running)
664     Переходит к следующей итерации — continue;
667   Объявляет — uint32 Available = 0;
668   Цикл с условием — while (Worker.Socket->HasPendingData(Available) && Available > 0)
670     Объявляет — const int32 Offset = Worker.RecvBuffer.AddUninitialized((int32)Available);
671     Объявляет — int32 BytesRead = 0;
672     Если (!Worker.Socket->Recv(Worker.RecvBuffer.GetData() + Offset, (int32)Available, BytesRead) || BytesRead == 0)
675       Вызывает Worker.RecvBuffer.SetNum(Offset, EAllowShrinking::No)
676       Вызывает HandleError(FString::Printf(TEXT("Lost connection to worker mid-batch: %s"), *Worker.LaunchString))
677       Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
678       Выходит из ближайшего цикла или switch — break;
680     Вызывает Worker.RecvBuffer.SetNum(Offset + BytesRead, EAllowShrinking::No)
688 Перебор — for (FWorkerStateData& Worker : ActiveWorkers)
690   Если (Worker.WorkerState != EWorkerState::Running)
692     Переходит к следующей итерации — continue;
695   Цикл с условием — while (true)
697     Объявляет — const int32 Remaining = Worker.RecvBuffer.Num() - Worker.RecvBufferReadOffset;
700     Если (Remaining < (int32)sizeof(uint32))
702       Выходит из ближайшего цикла или switch — break;
705     Объявляет — const uint8* const Buf = Worker.RecvBuffer.GetData() + Worker.RecvBufferReadOffset;
706     Объявляет — const uint32 MsgLen = (uint32(Buf[0]) << 24) | (uint32(Buf[1]) << 16) | (uint32(Buf[2]) << 8) | uint32(Buf[3]);
712     Если (MsgLen > (uint32)(TNumericLimits<int32>::Max() - (int32)sizeof(uint32)))
714       Вызывает HandleError(TEXT("Worker sent oversized message length (corrupt header)"))
715       Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
716       Выходит из ближайшего цикла или switch — break;
720     Если (Remaining < (int32)sizeof(uint32) + (int32)MsgLen)
722       Выходит из ближайшего цикла или switch — break;
726     Объявляет — const TStringView<char> JsonStr{ reinterpret_cast<const char*>(Buf + sizeof(uint32)), (int32)MsgLen };
730     Объявляет — TSharedRef<TJsonStringViewReader<char>> Reader = TJsonStringViewReader<char>::Create(JsonStr);
732     Объявляет — TSharedPtr<FJsonValue> Result;
733     Если (!FJsonSerializer::Deserialize(*Reader, Result))
735       Вызывает HandleError(TEXT("Worker sent malformed result JSON"))
736       Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
737       Выходит из ближайшего цикла или switch — break;
741     Обновляет Worker.RecvBufferReadOffset операцией += с (int32)(sizeof(uint32) + MsgLen)
743     Объявляет — const TSharedPtr<FJsonObject>* JsonObjectPtr;
744     Если (!Result || !Result->TryGetObject(JsonObjectPtr))
746       Вызывает HandleError(TEXT("Worker sent malformed result JSON"))
747       Вызывает Worker.ChangeState(EWorkerState::FailedToShutdown)
748       Выходит из ближайшего цикла или switch — break;
750     Объявляет — const FJsonObject& JsonObject = *(JsonObjectPtr->Get());
752     Объявляет — bool bShutdown = false;
753     Вызывает JsonObject.TryGetBoolField(TEXT("Shutdown"), bShutdown)
754     Если (bShutdown)
756       Вызывает Worker.ChangeState(EWorkerState::ShuttingDown)
757       Выходит из ближайшего цикла или switch — break;
761     Объявляет — double JobIndex = 0.0;
762     Вызывает JsonObject.TryGetNumberField(TEXT("JobIndex"), JobIndex)
763     Объявляет — FBatchJobResult& JobResult = JobResults[(int32)JobIndex];
764     Записывает в JobResult.State значение EBatchJobState::Completed
765     Вызывает JsonObject.TryGetStringField(TEXT("Output"), JobResult.Output)
766     Объявляет — bool bError = false;
767     Вызывает JsonObject.TryGetBoolField(TEXT("Error"), bError)
768     Записывает в JobResult.bEncounteredError значение bError
770     Записывает в Worker.CurrentJobIndex значение -1
771     Записывает в Worker.LastResultTime значение FPlatformTime::Seconds()
772     Операция — ++CompletionCounter
776     Вызывает Worker.ChangeState(EWorkerState::WaitingForWork)
782   Если (Worker.RecvBufferReadOffset > 0)
784     Объявляет — const int32 Unprocessed = Worker.RecvBuffer.Num() - Worker.RecvBufferReadOffset;
785     Если (Unprocessed > 0)
787       Вызывает FMemory::Memmove( Worker.RecvBuffer.GetData(), Worker.RecvBuffer.GetData() + Worker.RecvBufferReadOffset, Unprocessed)
792     Вызывает Worker.RecvBuffer.SetNum(Unprocessed, EAllowShrinking::No)
793     Записывает в Worker.RecvBufferReadOffset значение 0
```

<a id="sym-1041776"></a>

## FBatchProcessCoordinator::FailAllRemainingJobs

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 798 · function

```
void FBatchProcessCoordinator::FailAllRemainingJobs()
```

AST · строки 798–821

```
800 Объявляет — auto Fail = [&](int32 JobIdx) { if (JobResults[JobIdx].State != EBatchJobState::Completed) { JobResults[JobIdx].State = EBatchJobState::Completed; JobResults[JobIdx].bEncounteredError = true; JobResults[JobIdx].Output = TEXT("All workers failed before this job could run"); ++CompletionCounter; } };
811 Перебор — for (int32 Idx : RetryQueue)
813   Вызывает Fail(Idx)
815 Вызывает RetryQueue.Reset()
817 Цикл — for (int32 Idx = NextJobToDispatch; Idx < JobResults.Num(); ++Idx)
819   Вызывает Fail(Idx)
```

<a id="sym-1041777"></a>

## FBatchProcessCoordinator::FailAllRemainingJobs::__anonbc48c0c70202

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 801 · function

```
FBatchProcessCoordinator::FailAllRemainingJobs::__anonbc48c0c70202(int32 JobIdx)
```

Лямбда AST · строки 801–809

```
800 Захват лямбды — [&]
802 Если (JobResults[JobIdx].State != EBatchJobState::Completed)
804   Записывает в JobResults[JobIdx].State значение EBatchJobState::Completed
805   Записывает в JobResults[JobIdx].bEncounteredError значение true
806   Записывает в JobResults[JobIdx].Output значение TEXT("All workers failed before this job could run")
807   Операция — ++CompletionCounter
```

<a id="sym-1041778"></a>

## FBatchProcessCoordinator::Recv

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 823 · function

```
bool FBatchProcessCoordinator::Recv(FSocket * FromSocket,TArray<uint8> & Bytes)
```

AST · строки 823–840

```
825 Объявляет — uint32 BufferSize = 0;
826 Если (FromSocket->HasPendingData(BufferSize))
828   Вызывает Bytes.SetNumUninitialized(BufferSize)
830   Объявляет — int32 BytesRead = 0;
831   Если (!FromSocket->Recv(Bytes.GetData(), Bytes.Num(), BytesRead))
833     Вызывает HandleError(FString(TEXT("Batch worker read failed: ") + GetSocketReadableErrorCode()))
834     Возвращает false
836   Возвращает true
839 Возвращает false
```

<a id="sym-1041779"></a>

## FBatchProcessCoordinator::GetSocketReadableErrorCode

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 842 · function

```
FString FBatchProcessCoordinator::GetSocketReadableErrorCode()
```

AST · строки 842–847

```
844 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
845 Объявляет — const ESocketErrors LastError = SocketSubsystem->GetLastErrorCode();
846 Возвращает FString::Printf(TEXT("%s (%d)"), SocketSubsystem->GetSocketError(LastError), static_cast<int32>(LastError))
```

<a id="sym-1041780"></a>

## FBatchProcessCoordinator::IsErrorState

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 849 · function

```
bool FBatchProcessCoordinator::IsErrorState(EWorkerState WorkerState)
```

AST · строки 849–853

```
851 Возвращает WorkerState == EWorkerState::FailedToStart || WorkerState == EWorkerState::FailedToShutdown
```

<a id="sym-1041781"></a>

## FBatchProcessCoordinator::FWorkerStateData::ChangeState

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.cpp, строка 855 · function

```
void FBatchProcessCoordinator::FWorkerStateData::ChangeState(EWorkerState NewState)
```

Границы Ctags · строки 855–859

```
857 Записывает в WorkerState значение NewState
858 Записывает в LastStateChangeTime значение FPlatformTime::Seconds()
```

<a id="sym-1041782"></a>

## FBatchProcessCoordinator::FBatchProcessCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 30 · prototype

```
FBatchProcessCoordinator::FBatchProcessCoordinator(const FString * ClientAddress,int32 InNumWorkers=1)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041747)

<a id="sym-1041783"></a>

## FBatchProcessCoordinator::~FBatchProcessCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 31 · prototype

```
FBatchProcessCoordinator::~FBatchProcessCoordinator()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041748)

<a id="sym-1041784"></a>

## FBatchProcessCoordinator::SubmitFile

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 38 · prototype

```
void FBatchProcessCoordinator::SubmitFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041749)

Комментарий исходника

```
Parse a job description from a file or JSON string.
The JSON must contain a "function" (UFunction path) and "arguments" (array of arg objects).
Call Seal() once no more jobs will be added.
```

<a id="sym-1041785"></a>

## FBatchProcessCoordinator::Submit

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 39 · prototype

```
void FBatchProcessCoordinator::Submit(const FUtf8String & JsonCommand)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041750)

<a id="sym-1041786"></a>

## FBatchProcessCoordinator::AppendJob

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 45 · prototype

```
void FBatchProcessCoordinator::AppendJob(TSharedPtr<FJsonValue> Argument)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041751)

Комментарий исходника

```
Append a single argument object to the pending job queue.
May be called at any point before Seal(), including while Tick() is running.
```

<a id="sym-1041787"></a>

## FBatchProcessCoordinator::Seal

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 51 · prototype

```
void FBatchProcessCoordinator::Seal()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041752)

Комментарий исходника

```
Signal that no more jobs will be appended.
The coordinator will complete once all queued jobs finish.
```

<a id="sym-1041788"></a>

## FBatchProcessCoordinator::Abort

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 54 · prototype

```
void FBatchProcessCoordinator::Abort()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041753)

Комментарий исходника

```
Cancel all in-flight work and shut down workers.
```

<a id="sym-1041789"></a>

## FBatchProcessCoordinator::RegisterPendingWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 61 · prototype

```
void FBatchProcessCoordinator::RegisterPendingWorker()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041765)

Комментарий исходника

```
Registers a pre-existing worker slot without launching a process.
The slot accepts an incoming connection via the normal handshake.
Useful for in-process testing and the "dummy coordinator" debug mode.
```

<a id="sym-1041790"></a>

## FBatchProcessCoordinator::Tick

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 64 · prototype

```
bool FBatchProcessCoordinator::Tick()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041754)

Комментарий исходника

```
@return true if still in progress, false when complete
```

<a id="sym-1041791"></a>

## FBatchProcessCoordinator::HasAnyErrors

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 66 · prototype

```
bool FBatchProcessCoordinator::HasAnyErrors() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041755)

<a id="sym-1041792"></a>

## FBatchProcessCoordinator::GetErrorString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 67 · prototype

```
FString FBatchProcessCoordinator::GetErrorString() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041756)

<a id="sym-1041793"></a>

## FBatchProcessCoordinator::GetNumJobs

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 68 · prototype

```
int32 FBatchProcessCoordinator::GetNumJobs() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041757)

<a id="sym-1041794"></a>

## FBatchProcessCoordinator::GetNumWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 69 · prototype

```
int32 FBatchProcessCoordinator::GetNumWorkers() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041762)

<a id="sym-1041795"></a>

## FBatchProcessCoordinator::GetNumLaunchingWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 70 · prototype

```
int32 FBatchProcessCoordinator::GetNumLaunchingWorkers() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041763)

<a id="sym-1041796"></a>

## FBatchProcessCoordinator::GetNumActiveWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 72 · prototype

```
int32 FBatchProcessCoordinator::GetNumActiveWorkers() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041764)

Комментарий исходника

```
Returns the number of workers that are Starting, WaitingForWork, or Running.
```

<a id="sym-1041797"></a>

## FBatchProcessCoordinator::GetJobResult

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 73 · prototype

```
const FBatchJobResult & FBatchProcessCoordinator::GetJobResult(int32 Idx) const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041758)

<a id="sym-1041798"></a>

## FBatchProcessCoordinator::GetFunctionAsString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 74 · prototype

```
const FString & FBatchProcessCoordinator::GetFunctionAsString() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041759)

<a id="sym-1041799"></a>

## FBatchProcessCoordinator::HandleCleanup

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 77 · prototype

```
void FBatchProcessCoordinator::HandleCleanup()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041760)

<a id="sym-1041800"></a>

## FBatchProcessCoordinator::HandleError

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 78 · prototype

```
void FBatchProcessCoordinator::HandleError(const FString & Error)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041761)

<a id="sym-1041801"></a>

## FBatchProcessCoordinator::AcceptConnections

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 79 · prototype

```
void FBatchProcessCoordinator::AcceptConnections()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041766)

<a id="sym-1041802"></a>

## FBatchProcessCoordinator::ReceiveHandshakes

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 80 · prototype

```
void FBatchProcessCoordinator::ReceiveHandshakes()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041767)

<a id="sym-1041803"></a>

## FBatchProcessCoordinator::LaunchNewWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 81 · prototype

```
void FBatchProcessCoordinator::LaunchNewWorkers()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041768)

<a id="sym-1041804"></a>

## FBatchProcessCoordinator::UpdateActiveWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 82 · prototype

```
void FBatchProcessCoordinator::UpdateActiveWorkers()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041769)

<a id="sym-1041805"></a>

## FBatchProcessCoordinator::CheckCompletion

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 83 · prototype

```
void FBatchProcessCoordinator::CheckCompletion()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041770)

<a id="sym-1041806"></a>

## FBatchProcessCoordinator::FindCrashedWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 85 · prototype

```
void FBatchProcessCoordinator::FindCrashedWorkers()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041772)

<a id="sym-1041807"></a>

## FBatchProcessCoordinator::FindStuckWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 86 · prototype

```
void FBatchProcessCoordinator::FindStuckWorkers()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041773)

<a id="sym-1041808"></a>

## FBatchProcessCoordinator::GiveWorkToWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 87 · prototype

```
void FBatchProcessCoordinator::GiveWorkToWorkers()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041774)

<a id="sym-1041809"></a>

## FBatchProcessCoordinator::ProcessResultsFromWorkers

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 88 · prototype

```
void FBatchProcessCoordinator::ProcessResultsFromWorkers()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041775)

<a id="sym-1041810"></a>

## FBatchProcessCoordinator::FailAllRemainingJobs

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 89 · prototype

```
void FBatchProcessCoordinator::FailAllRemainingJobs()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041776)

<a id="sym-1041811"></a>

## FBatchProcessCoordinator::Recv

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 91 · prototype

```
bool FBatchProcessCoordinator::Recv(FSocket * FromSocket,TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041778)

<a id="sym-1041812"></a>

## FBatchProcessCoordinator::GetSocketReadableErrorCode

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 92 · prototype

```
FString FBatchProcessCoordinator::GetSocketReadableErrorCode()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041779)

<a id="sym-1041813"></a>

## FBatchProcessCoordinator::FBatchProcessCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 94 · prototype

```
FBatchProcessCoordinator::FBatchProcessCoordinator(const FBatchProcessCoordinator &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1041814"></a>

## FBatchProcessCoordinator::operator =

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 95 · prototype

```
FBatchProcessCoordinator & FBatchProcessCoordinator::operator =(const FBatchProcessCoordinator &)
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1041815"></a>

## FBatchProcessCoordinator::FBatchProcessCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 96 · prototype

```
FBatchProcessCoordinator::FBatchProcessCoordinator(FBatchProcessCoordinator &&)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1041816"></a>

## FBatchProcessCoordinator::operator =

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 97 · prototype

```
FBatchProcessCoordinator & FBatchProcessCoordinator::operator =(FBatchProcessCoordinator &&)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1041817"></a>

## FBatchProcessCoordinator::IsErrorState

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 112 · prototype

```
bool FBatchProcessCoordinator::IsErrorState(EWorkerState WorkerState)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041780)

<a id="sym-1041818"></a>

## FBatchProcessCoordinator::FWorkerStateData::ChangeState

Source/Editor/Kismet/Private/BatchProcess/BatchProcessCoordinator.h, строка 136 · prototype

```
void FBatchProcessCoordinator::FWorkerStateData::ChangeState(EWorkerState NewState)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041781)

<a id="sym-1041819"></a>

## UBatchProcessLibrary::RunBatch

Source/Editor/Kismet/Private/BatchProcess/BatchProcessLibrary.cpp, строка 9 · function

```
FString UBatchProcessLibrary::RunBatch(const FString & JobJson,int32 NumWorkers)
```

AST · строки 9–35

```
11 Объявляет — UE::Private::FBatchRunOptions Options;
12 Записывает в Options.NumWorkers значение NumWorkers
14 Объявляет — const UE::Private::FBatchRunResult RunResult = UE::Private::RunBatchFromJson(JobJson, Options);
17 Объявляет — FString Out;
18 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Out);
21 Вызывает Writer->WriteArrayStart()
22 Цикл — for (int32 Idx = 0; Idx < RunResult.Jobs.Num(); ++Idx)
24   Объявляет — const FBatchJobResult& Job = RunResult.Jobs[Idx];
25   Вызывает Writer->WriteObjectStart()
26   Вызывает Writer->WriteValue(TEXT("Passed"), !Job.bEncounteredError)
27   Вызывает Writer->WriteValue(TEXT("Output"), Job.Output)
28   Вызывает Writer->WriteValue(TEXT("ArgumentSummary"), Job.ArgumentSummary)
29   Вызывает Writer->WriteObjectEnd()
31 Вызывает Writer->WriteArrayEnd()
32 Вызывает Writer->Close()
34 Возвращает Out
```

<a id="sym-1041820"></a>

## UBatchProcessLibrary::RunBatch

Source/Editor/Kismet/Private/BatchProcess/BatchProcessLibrary.h, строка 108 · prototype

```
FString UBatchProcessLibrary::RunBatch(const FString & JobJson,int32 NumWorkers=0)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041819)

Комментарий исходника

```
Run a batch of jobs across multiple worker processes and return structured results.

@param JobJson    Full job description as a JSON string:
                  {"Function": "<UFunction path>", "Arguments": [{...}, ...]}
@param NumWorkers Number of worker processes to spawn.
                  Pass 0 (default) to auto-select based on core count.
@return           JSON array string — one object per job, in submission order:
                  [{"Passed": bool, "Output": "...", "ArgumentSummary": "..."}, ...]
```

<a id="sym-1041821"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Kismet/Private/BatchProcess/BatchProcessLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBatchProcess,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1041822"></a>

## UE::Private::AcquireConsoleHandle

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 36 · function

```
HANDLE UE::Private::AcquireConsoleHandle()
```

AST · строки 36–59

```
38 Объявляет — HANDLE hOut = ::GetStdHandle(STD_OUTPUT_HANDLE);
39 Объявляет — DWORD Mode = 0;
40 Если (hOut != INVALID_HANDLE_VALUE && hOut != nullptr && ::GetConsoleMode(hOut, &Mode))
42   Вызывает ::SetConsoleMode(hOut, Mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING)
43   Возвращает hOut
46 Записывает в hOut значение ::CreateFileW(L"CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, nullptr, OPEN_EXISTING, 0, nullptr)
49 Если (hOut == INVALID_HANDLE_VALUE)
49   Возвращает INVALID_HANDLE_VALUE
51 Если (::GetConsoleMode(hOut, &Mode))
53   Вызывает ::SetConsoleMode(hOut, Mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING)
54   Возвращает hOut
57 Вызывает ::CloseHandle(hOut)
58 Возвращает INVALID_HANDLE_VALUE
```

<a id="sym-1041823"></a>

## UE::Private::GetConsoleHandle

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 61 · function

```
HANDLE UE::Private::GetConsoleHandle()
```

AST · строки 61–65

```
63 Объявляет — static HANDLE hConsole = AcquireConsoleHandle();
64 Возвращает hConsole
```

<a id="sym-1041824"></a>

## UE::Private::IsInteractiveTerminal

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 69 · function

```
bool UE::Private::IsInteractiveTerminal()
```

AST · строки 69–79

```
71 Объявляет — static int8 CachedResult = -1;
72 Если (CachedResult >= 0)
72   Возвращает CachedResult != 0
73 Ветка препроцессора — #if PLATFORM_WINDOWS
74   Записывает в CachedResult значение (GetConsoleHandle() != INVALID_HANDLE_VALUE) ? 1 : 0
75   Ветка препроцессора — #else
76     Записывает в CachedResult значение (isatty(STDOUT_FILENO) != 0) ? 1 : 0
78 Возвращает CachedResult != 0
```

<a id="sym-1041825"></a>

## UE::Private::WriteToTerminal

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 86 · function

```
void UE::Private::WriteToTerminal(const TCHAR * Text)
```

AST · строки 86–100

```
88 Ветка препроцессора — #if PLATFORM_WINDOWS
89   Объявляет — HANDLE hConsole = GetConsoleHandle();
90   Если (hConsole != INVALID_HANDLE_VALUE)
92     Объявляет — DWORD Written = 0;
93     Вызывает ::WriteConsoleW(hConsole, Text, (DWORD)FCString::Strlen(Text), &Written, nullptr)
94     Завершает вызов без значения
97 Объявляет — FTCHARToUTF8 Utf8(Text);
98 Вызывает fwrite(Utf8.Get(), 1, Utf8.Length(), stdout)
99 Вызывает fflush(stdout)
```

<a id="sym-1041826"></a>

## UE::Private::PrintProgress

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 102 · function

```
void UE::Private::PrintProgress(const FBatchProcessCoordinator & Coordinator,float JobsPerSec)
```

AST · строки 102–146

```
104 Объявляет — const int32 Total = Coordinator.GetNumJobs();
105 Если (Total == 0)
105   Завершает вызов без значения
107 Объявляет — int32 Completed = 0;
108 Объявляет — int32 Failed = 0;
109 Цикл — for (int32 Idx = 0; Idx < Total; ++Idx)
111   Объявляет — const FBatchJobResult& Result = Coordinator.GetJobResult(Idx);
112   Если (Result.State == EBatchJobState::Completed)
114     Операция — ++Completed
115     Если (Result.bEncounteredError)
115       Операция — ++Failed
118 Объявляет — const int32 Succeeded = Completed - Failed;
119 Объявляет — const int32 Pct = (Completed * 100) / Total;
120 Объявляет — const int32 ActiveWorkers = Coordinator.GetNumActiveWorkers();
121 Объявляет — const int32 MaxWorkers = Coordinator.GetNumWorkers();
123 Объявляет — constexpr int32 BarWidth = 30;
124 Объявляет — const int32 Filled = (Completed * BarWidth) / Total;
125 Объявляет — FString Bar;
126 Вызывает Bar.Reserve(BarWidth)
127 Цикл — for (int32 i = 0; i < Filled; ++i)
127   Обновляет Bar операцией += с TEXT('#')
128 Цикл — for (int32 i = Filled; i < BarWidth; ++i)
128   Обновляет Bar операцией += с TEXT(' ')
130 Если (IsInteractiveTerminal())
138   Вызывает WriteToTerminal(*FString::Printf( TEXT("\r[%s] %4d/%-4d  %3d%%  |  ok: %d  fail: %d  w:%d/%d  %.1f/s\033[K\r"), *Bar, Completed, Total, Pct, Succeeded, Failed, ActiveWorkers, MaxWorkers, JobsPerSec))
141   Завершает вызов без значения
143 Вызывает UE_LOGF(LogBatchProcess, Display, "[%ls] %4d/%-4d  %3d%%  |  ok: %d  fail: %d  w:%d/%d  %.1f/s", *Bar, Completed, Total, Pct, Succeeded, Failed, ActiveWorkers, MaxWorkers, JobsPerSec)
```

<a id="sym-1041827"></a>

## UE::Private::RunBatchFromJson

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 148 · function

```
FBatchRunResult UE::Private::RunBatchFromJson(const FString & JobJson,const FBatchRunOptions & Options)
```

AST · строки 148–290

```
150 Объявляет — const int32 ResolvedWorkers = Options.NumWorkers > 0 ? Options.NumWorkers : FMath::Max(1, FPlatformMisc::NumberOfCores() / 4);
154 Объявляет — const FString ProjectName = FPaths::GetBaseFilename(FPaths::GetProjectFilePath());
155 Объявляет — const FString ExecutableName = FPaths::GetCleanFilename(FPlatformProcess::ExecutablePath());
158 Объявляет — const FString TempDir = FPaths::ProjectSavedDir() / TEXT("BatchProcess");
159 Объявляет — const FString TempFile = TempDir / TEXT("last_run.json");
160 Вызывает IFileManager::Get().MakeDirectory(*TempDir, /*Tree=*/true)
161 Вызывает FFileHelper::SaveStringToFile(JobJson, *TempFile)
163 Вызывает UE_LOGF(LogBatchProcess, Display, "%ls %ls -run=BatchProcessCommandlet \"%ls\" -NumWorkers=%d", *ExecutableName, *ProjectName, *TempFile, ResolvedWorkers)
168 Объявляет — const double SetupStart = FPlatformTime::Seconds();
169 Объявляет — FBatchProcessCoordinator Coordinator(Options.ClientAddress, ResolvedWorkers);
170 Вызывает Coordinator.Submit(FUtf8String(TCHAR_TO_UTF8(*JobJson)))
171 Вызывает Coordinator.Seal()
172 Объявляет — const double SetupElapsed = FPlatformTime::Seconds() - SetupStart;
174 Объявляет — const int32 NumJobs = Coordinator.GetNumJobs();
176 Вызывает UE_LOGF(LogBatchProcess, Display, "Starting %d job(s) across %d worker(s)  (setup: %.2fs)", NumJobs, Coordinator.GetNumWorkers(), SetupElapsed)
180 Объявляет — const double RunStart = FPlatformTime::Seconds();
183 Объявляет — const FString EscapedFunctionPath = Coordinator.GetFunctionAsString() .Replace(TEXT("\\"), TEXT("\\\\")) .Replace(TEXT("\""), TEXT("\\\""));
188 Объявляет — TArray<bool> bReported;
189 Вызывает bReported.Init(false, NumJobs)
190 Объявляет — int32 FailsPrinted = 0;
191 Объявляет — int32 TotalFailed = 0;
194 Объявляет — auto ReportNewFailures = [&]() { for (int32 Idx = 0; Idx < NumJobs; ++Idx) { if (bReported[Idx]) { continue; } const FBatchJobResult& Job = Coordinator.GetJobResult(Idx); if (Job.State != EBatchJobState::Completed) { continue; } bReported[Idx] = true; if (!Job.bEncounteredError) { continue; } ++TotalFailed; if (FailsPrinted < 10) { // Only print the first line of output — the full capture is in the // results file. Dumping the entire multi-line string via a single // UE_LOG causes embedded newlines to leave the cursor mid-line. const FString FirstOutputLine = [&]() -> FString { if (Job.Output.IsEmpty()) { return FString::Printf(TEXT("(no output) arg: %s"), *Job.ArgumentSummary); } const int32 NL = Job.Output.Find(TEXT("\n")); return NL != INDEX_NONE ? Job.Output.Left(NL) : Job.Output; }(); UE_LOGF(LogBatchProcess, Error, "[FAIL job %4d]  %ls", Idx, *FirstOutputLine); const FString CommandJson = FString::Printf( TEXT("{\"Function\":\"%s\",\"Arguments\":[%s]}"), *EscapedFunctionPath, *Job.ArgumentSummary); const FString EscapedCommandJson = CommandJson.Replace(TEXT("\""), TEXT("\\\"")); UE_LOGF(LogBatchProcess, Display, "Repro command:  %ls %ls -run=BatchWorkerCommandlet -singlecommand=%ls", *ExecutableName, *ProjectName, *EscapedCommandJson); ++FailsPrinted; } } };
233 Объявляет — double LastProgressTime = RunStart;
234 Объявляет — int32 LastCompletedForRate = 0;
235 Цикл с условием — while (Coordinator.Tick())
237   Вызывает FPlatformProcess::Sleep(0.016f)
238   Объявляет — const double Now = FPlatformTime::Seconds();
239   Если (Now - LastProgressTime >= 0.5)
242     Объявляет — int32 CurrentCompleted = 0;
243     Цикл — for (int32 Idx = 0; Idx < NumJobs; ++Idx)
245       Если (Coordinator.GetJobResult(Idx).State == EBatchJobState::Completed)
247         Операция — ++CurrentCompleted
250     Объявляет — const double Elapsed = Now - LastProgressTime;
251     Объявляет — const float JobsPerSec = (float)((CurrentCompleted - LastCompletedForRate) / Elapsed);
253     Записывает в LastCompletedForRate значение CurrentCompleted
254     Записывает в LastProgressTime значение Now
256     Вызывает ReportNewFailures()
257     Вызывает PrintProgress(Coordinator, JobsPerSec)
262 Вызывает ReportNewFailures()
263 Если (IsInteractiveTerminal())
263   Вызывает WriteToTerminal(TEXT("\n"))
265 Если (TotalFailed > 10)
267   Вызывает UE_LOGF(LogBatchProcess, Display, "  ... and %d more failures", TotalFailed - 10)
270 Объявляет — const double TotalElapsed = FPlatformTime::Seconds() - RunStart;
271 Объявляет — const double JobsPerSec = TotalElapsed > 0.0 ? NumJobs / TotalElapsed : 0.0;
272 Вызывает UE_LOGF(LogBatchProcess, Display, "Completed %d job(s) in %.1fs  (%.1f jobs/sec across %d worker(s))", NumJobs, TotalElapsed, JobsPerSec, Coordinator.GetNumWorkers())
277 Объявляет — FBatchRunResult Result;
278 Записывает в Result.FunctionPath значение Coordinator.GetFunctionAsString()
279 Записывает в Result.TempFilePath значение TempFile
280 Записывает в Result.bHasCoordinatorErrors значение Coordinator.HasAnyErrors()
281 Записывает в Result.CoordinatorErrorString значение Coordinator.GetErrorString()
283 Вызывает Result.Jobs.Reserve(NumJobs)
284 Цикл — for (int32 Idx = 0; Idx < NumJobs; ++Idx)
286   Вызывает Result.Jobs.Add(Coordinator.GetJobResult(Idx))
289 Возвращает Result
```

<a id="sym-1041828"></a>

## UE::Private::RunBatchFromJson::__anon123b7f5d0102

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 195 · function

```
UE::Private::RunBatchFromJson::__anon123b7f5d0102()
```

Лямбда AST · строки 195–231

```
194 Захват лямбды — [&]
196 Цикл — for (int32 Idx = 0; Idx < NumJobs; ++Idx)
198   Если (bReported[Idx])
198     Переходит к следующей итерации — continue;
199   Объявляет — const FBatchJobResult& Job = Coordinator.GetJobResult(Idx);
200   Если (Job.State != EBatchJobState::Completed)
200     Переходит к следующей итерации — continue;
201   Записывает в bReported[Idx] значение true
202   Если (!Job.bEncounteredError)
202     Переходит к следующей итерации — continue;
203   Операция — ++TotalFailed
205   Если (FailsPrinted < 10)
210     Объявляет — const FString FirstOutputLine = [&]() -> FString { if (Job.Output.IsEmpty()) { return FString::Printf(TEXT("(no output) arg: %s"), *Job.ArgumentSummary); } const int32 NL = Job.Output.Find(TEXT("\n")); return NL != INDEX_NONE ? Job.Output.Left(NL) : Job.Output; }();
219     Вызывает UE_LOGF(LogBatchProcess, Error, "[FAIL job %4d]  %ls", Idx, *FirstOutputLine)
221     Объявляет — const FString CommandJson = FString::Printf( TEXT("{\"Function\":\"%s\",\"Arguments\":[%s]}"), *EscapedFunctionPath, *Job.ArgumentSummary);
224     Объявляет — const FString EscapedCommandJson = CommandJson.Replace(TEXT("\""), TEXT("\\\""));
225     Вызывает UE_LOGF(LogBatchProcess, Display, "Repro command:  %ls %ls -run=BatchWorkerCommandlet -singlecommand=%ls", *ExecutableName, *ProjectName, *EscapedCommandJson)
228     Операция — ++FailsPrinted
```

<a id="sym-1041829"></a>

## UE::Private::RunBatchFromJson::__anon123b7f5d0102::__anon123b7f5d0202

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.cpp, строка 211 · function

```
FString UE::Private::RunBatchFromJson::__anon123b7f5d0102::__anon123b7f5d0202()
```

Лямбда AST · строки 211–218

```
210 Захват лямбды — [&]
212 Если (Job.Output.IsEmpty())
214   Возвращает FString::Printf(TEXT("(no output) arg: %s"), *Job.ArgumentSummary)
216 Объявляет — const int32 NL = Job.Output.Find(TEXT("\n"));
217 Возвращает NL != INDEX_NONE ? Job.Output.Left(NL) : Job.Output
```

<a id="sym-1041830"></a>

## UE::Private::RunBatchFromJson

Source/Editor/Kismet/Private/BatchProcess/BatchProcessRunner.h, строка 42 · prototype

```
FBatchRunResult UE::Private::RunBatchFromJson(const FString & JobJson,const FBatchRunOptions & Options=FBatchRunOptions ())
```

[Разбор связанной реализации](symbols-1042.md#sym-1041827)

Комментарий исходника

```
Core batch execution helper shared by BatchProcessCommandlet and BatchProcessLibrary.

Given a raw JSON job description string this function:
  1. Persists the JSON to Saved/BatchProcess/last_run.json and prints a rerun command.
  2. Spins up an FBatchProcessCoordinator, submits all jobs, and runs the tick loop.
  3. Displays a live progress bar in interactive consoles.
  4. Prints the first 10 failures as errors, each with a -singlecommand reproduce line.
  5. Returns all results for the caller to handle (results file, exit code, JSON, etc.).
```

<a id="sym-1041831"></a>

## UE::Private::BatchProcessSocketHelpers::SendUint32

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.cpp, строка 10 · function

```
bool UE::Private::BatchProcessSocketHelpers::SendUint32(FSocket & Socket,uint32 Arg)
```

Границы Ctags · строки 10–31

```
12 Объявляет — uint8 Data[sizeof(uint32)];
13 Записывает в Data[0] значение Arg >> 24
14 Записывает в Data[1] значение Arg >> 16
15 Записывает в Data[2] значение Arg >> 8
16 Записывает в Data[3] значение Arg >> 0
17 Цикл — for (int32 Sent = 0; Sent != sizeof(uint32);)
19   Объявляет — int32 BytesSent;
20   Если (!Socket.Send(Data + Sent, sizeof(uint32) - Sent, BytesSent))
22     Возвращает false
24   Если (BytesSent == 0)
26     Возвращает false
28   Обновляет Sent операцией += с BytesSent
30 Возвращает true
```

<a id="sym-1041832"></a>

## UE::Private::BatchProcessSocketHelpers::RecvUint32

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.cpp, строка 33 · function

```
bool UE::Private::BatchProcessSocketHelpers::RecvUint32(FSocket & Socket,uint32 & Arg)
```

Границы Ctags · строки 33–56

```
35 Объявляет — uint8 Data[sizeof(uint32)];
36 Цикл — for (int32 Read = 0; Read != sizeof(uint32);)
38   Объявляет — int32 BytesRead;
39   Если (!Socket.Recv(Data + Read, sizeof(uint32) - Read, BytesRead))
41     Возвращает false
43   Если (BytesRead == 0)
45     Возвращает false
47   Обновляет Read операцией += с BytesRead
49 Объявляет — uint32 Result = 0;
50 Обновляет Result операцией |= с (uint32)Data[0] << 24
51 Обновляет Result операцией |= с (uint32)Data[1] << 16
52 Обновляет Result операцией |= с (uint32)Data[2] << 8
53 Обновляет Result операцией |= с (uint32)Data[3] << 0
54 Записывает в Arg значение Result
55 Возвращает true
```

<a id="sym-1041833"></a>

## UE::Private::BatchProcessSocketHelpers::RecvCharArray

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.cpp, строка 58 · function

```
bool UE::Private::BatchProcessSocketHelpers::RecvCharArray(FSocket & Socket,uint32 Num,TUniquePtr<char[]> & OutCharArray)
```

Границы Ctags · строки 58–75

```
60 Записывает в OutCharArray значение ::MakeUnique<char[]>(Num)
61 Цикл — for (uint32 Read = 0; Read != Num;)
63   Объявляет — int32 BytesRead;
64   Если (!Socket.Recv(reinterpret_cast<uint8*>(OutCharArray.Get()) + Read, static_cast<int32>(Num - Read), BytesRead))
66     Возвращает false
68   Если (BytesRead == 0)
70     Возвращает false
72   Обновляет Read операцией += с BytesRead
74 Возвращает true
```

<a id="sym-1041834"></a>

## UE::Private::BatchProcessSocketHelpers::RecvString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.cpp, строка 77 · function

```
bool UE::Private::BatchProcessSocketHelpers::RecvString(FSocket & Socket,FString & OutString)
```

Границы Ctags · строки 77–95

```
79 Объявляет — uint32 Num = 0;
80 Если (!RecvUint32(Socket, Num))
82   Возвращает false
84 Если (Num > (uint32)(TNumericLimits<int32>::Max()))
86   Возвращает false
88 Объявляет — TUniquePtr<char[]> CharArray;
89 Если (!RecvCharArray(Socket, Num, CharArray))
91   Возвращает false
93 Записывает в OutString значение FString(FUtf8StringView(CharArray.Get(), (int32)Num))
94 Возвращает true
```

<a id="sym-1041835"></a>

## UE::Private::BatchProcessSocketHelpers::SendJsonValue

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.cpp, строка 97 · function

```
bool UE::Private::BatchProcessSocketHelpers::SendJsonValue(FSocket & Socket,const TSharedRef<FJsonObject> & Object)
```

Границы Ctags · строки 97–110

```
99 Объявляет — FString String;
100 Объявляет — auto Writer = TJsonWriterFactory<>::Create(&String);
101 Если (!FJsonSerializer::Serialize(Object, Writer))
103   Возвращает false
105 Если (!SendString(Socket, String))
107   Возвращает false
109 Возвращает true
```

<a id="sym-1041836"></a>

## UE::Private::BatchProcessSocketHelpers::RecvJsonValue

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.cpp, строка 112 · function

```
bool UE::Private::BatchProcessSocketHelpers::RecvJsonValue(FSocket & Socket,TSharedPtr<FJsonValue> & Value)
```

Границы Ctags · строки 112–135

```
114 Объявляет — uint32 Num = 0;
115 Если (!RecvUint32(Socket, Num))
117   Возвращает false
119 Если (Num > (uint32)(TNumericLimits<int32>::Max()))
121   Возвращает false
123 Объявляет — TUniquePtr<char[]> Array;
124 Если (!RecvCharArray(Socket, Num, Array))
126   Возвращает false
128 Объявляет — TStringView<char> StringView{Array.Get(), (int32)Num};
129 Объявляет — TSharedRef<TJsonStringViewReader<char>> Reader = TJsonStringViewReader<char>::Create(StringView);
130 Если (!FJsonSerializer::Deserialize(*Reader, Value))
132   Возвращает false
134 Возвращает true
```

<a id="sym-1041837"></a>

## UE::Private::BatchProcessSocketHelpers::SendString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.cpp, строка 137 · function

```
bool UE::Private::BatchProcessSocketHelpers::SendString(FSocket & Socket,const FString & String)
```

Границы Ctags · строки 137–159

```
139 Объявляет — auto Utf8String = ::StringCast<UTF8CHAR>(*String);
140 Объявляет — int32 Len = FCStringUtf8::Strlen(Utf8String.Get());
141 Если (!SendUint32(Socket, static_cast<uint32>(Len)))
143   Возвращает false
145 Цикл — for (int32 Sent = 0; Sent != Len;)
147   Объявляет — int32 BytesSent;
148   Если (!Socket.Send(reinterpret_cast<const uint8*>(Utf8String.Get()) + Sent, Len - Sent, BytesSent))
150     Возвращает false
152   Если (BytesSent == 0)
154     Возвращает false
156   Обновляет Sent операцией += с BytesSent
158 Возвращает true
```

<a id="sym-1041838"></a>

## UE::Private::BatchProcessSocketHelpers::SendUint32

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.h, строка 16 · prototype

```
bool UE::Private::BatchProcessSocketHelpers::SendUint32(FSocket & Socket,uint32 Arg)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041831)

<a id="sym-1041839"></a>

## UE::Private::BatchProcessSocketHelpers::RecvUint32

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.h, строка 17 · prototype

```
bool UE::Private::BatchProcessSocketHelpers::RecvUint32(FSocket & Socket,uint32 & Num)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041832)

<a id="sym-1041840"></a>

## UE::Private::BatchProcessSocketHelpers::RecvCharArray

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.h, строка 18 · prototype

```
bool UE::Private::BatchProcessSocketHelpers::RecvCharArray(FSocket & Socket,uint32 Num,TUniquePtr<char[]> & OutCharArray)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041833)

<a id="sym-1041841"></a>

## UE::Private::BatchProcessSocketHelpers::RecvString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.h, строка 19 · prototype

```
bool UE::Private::BatchProcessSocketHelpers::RecvString(FSocket & Socket,FString & OutString)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041834)

<a id="sym-1041842"></a>

## UE::Private::BatchProcessSocketHelpers::SendJsonValue

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.h, строка 20 · prototype

```
bool UE::Private::BatchProcessSocketHelpers::SendJsonValue(FSocket & Socket,const TSharedRef<FJsonObject> & Object)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041835)

<a id="sym-1041843"></a>

## UE::Private::BatchProcessSocketHelpers::RecvJsonValue

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.h, строка 21 · prototype

```
bool UE::Private::BatchProcessSocketHelpers::RecvJsonValue(FSocket & Socket,TSharedPtr<FJsonValue> & Value)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041836)

<a id="sym-1041844"></a>

## UE::Private::BatchProcessSocketHelpers::SendString

Source/Editor/Kismet/Private/BatchProcess/BatchProcessSocketHelpers.h, строка 22 · prototype

```
bool UE::Private::BatchProcessSocketHelpers::SendString(FSocket & Socket,const FString & String)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041837)

<a id="sym-1041845"></a>

## FJobOutputCapture::Serialize

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 27 · function

```
void FJobOutputCapture::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 27–38

```
29 Если (Verbosity <= ELogVerbosity::Error)
31   Записывает в bHasError значение true
33 Если (!Buffer.IsEmpty())
35   Обновляет Buffer операцией += с TEXT('\n')
37 Обновляет Buffer операцией += с FString::Printf(TEXT("[%s] %s"), *Category.ToString(), V)
```

<a id="sym-1041846"></a>

## FJobOutputCapture::CanBeUsedOnAnyThread

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 39 · function

```
bool FJobOutputCapture::CanBeUsedOnAnyThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1041847"></a>

## FBatchProcessWorker::FBatchProcessWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 53 · function

```
FBatchProcessWorker::FBatchProcessWorker()
```

AST · строки 53–56

```
54 Инициализирует — : ClientState(EClientState::Starting)
55 Пустое тело функции.
```

<a id="sym-1041848"></a>

## FBatchProcessWorker::~FBatchProcessWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 58 · function

```
FBatchProcessWorker::~FBatchProcessWorker()
```

Передаёт управление HandleCleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает HandleCleanup()
```

<a id="sym-1041849"></a>

## FBatchProcessWorker::LaunchLocalCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 63 · function

```
bool FBatchProcessWorker::LaunchLocalCoordinator(const FString & Command,FString & OutCoordinatorAddr,const FString & ExtraArgs)
```

AST · строки 63–136

```
65 Объявляет — FString ProjPath = FPaths::GetProjectFilePath();
67 Объявляет — const FString LaunchExecutableName = FPlatformProcess::ExecutablePath();
68 Объявляет — const FString Params = FString::Printf(TEXT("\"%s\" -run=BatchProcessCommandlet \"%s\" -launchforclient=%s %s"), *ProjPath, *Command, UE::Private::DebugClientAddress, *ExtraArgs);
70 Записывает в LocalCoordinator значение FPlatformProcess::CreateProc( *LaunchExecutableName, *Params, false, true, true, nullptr, 0, nullptr, nullptr)
83 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
84 Вызывает check(SocketSubsystem)
85 Объявляет — TSharedPtr<FInternetAddr> ListenAddr = SocketSubsystem->GetLocalBindAddr(*GLog);
86 Вызывает ListenAddr->SetIp(UE::Private::DebugClientIP)
87 Вызывает ListenAddr->SetPort(UE::Private::DebugClientPort)
88 Объявляет — FSocket* LocalCoordinatorSocket = SocketSubsystem->CreateSocket(NAME_Stream, UE::Private::BatchWorkerName, ListenAddr->GetProtocolType());
89 Вызывает LocalCoordinatorSocket->SetReuseAddr()
91 Объявляет — const bool bBindSuccessful = LocalCoordinatorSocket->Bind(*ListenAddr);
92 Если (!bBindSuccessful)
94   Вызывает UE_LOGF(LogBatchProcess, Error, "Failed to bind debug coordinator listener")
95   Возвращает false
98 Объявляет — const bool bListenSuccessful = LocalCoordinatorSocket->Listen(UE::Private::MaxDebugConnections);
99 Если (!bListenSuccessful)
101   Вызывает UE_LOGF(LogBatchProcess, Error, "Failed to listen for debug coordinator")
102   Возвращает false
106 Объявляет — const float Timeout = 180.f;
107 Объявляет — const double StartTime = FPlatformTime::Seconds();
108 Цикл с условием — while(true)
110   Если ((StartTime + Timeout) < FPlatformTime::Seconds())
112     Вызывает UE_LOGF(LogBatchProcess, Error, "Timed out waiting for debug coordinator to start")
113     Возвращает false
115   Иначе
115     Если (!FPlatformProcess::IsProcRunning(LocalCoordinator))
117       Вызывает UE_LOGF(LogBatchProcess, Error, "Debug coordinator exited unexpectedly")
118       Возвращает false
121   Объявляет — bool bHasPendingConnection = false;
122   Если (LocalCoordinatorSocket->HasPendingConnection(bHasPendingConnection) && bHasPendingConnection)
124     Объявляет — FSocket* DummyCoordinatorClientSocket = LocalCoordinatorSocket->Accept(UE::Private::BatchWorkerName);
125     Вызывает check(DummyCoordinatorClientSocket)
126     Вызывает check(UE::Private::BatchProcessSocketHelpers::RecvString(*DummyCoordinatorClientSocket, OutCoordinatorAddr))
127     Вызывает SocketSubsystem->DestroySocket(DummyCoordinatorClientSocket)
128     Вызывает SocketSubsystem->DestroySocket(LocalCoordinatorSocket)
129     Выходит из ближайшего цикла или switch — break;
132   Вызывает FPlatformProcess::Sleep(1.f/60.f)
135 Возвращает true
```

<a id="sym-1041850"></a>

## FBatchProcessWorker::PerformWork

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 138 · function

```
bool FBatchProcessWorker::PerformWork(const FString & CoordinatorAddrStr,int32 WorkerId,uint32 CoordinatorPid)
```

AST · строки 138–308

```
140 Если (!Connect(CoordinatorAddrStr, WorkerId))
142   Записывает в ClientState значение EClientState::Error
143   Возвращает false
147 Цикл с условием — while(true)
149   Объявляет — TSharedPtr<FJsonValue> Value;
150   Если (!UE::Private::BatchProcessSocketHelpers::RecvJsonValue(*ClientSocket, Value))
155     Объявляет — const bool bSuccess = (ClientState == EClientState::Idle);
156     Вызывает HandleCleanup()
157     Записывает в ClientState значение bSuccess ? EClientState::ShuttingDown : EClientState::Error
158     Возвращает bSuccess
161   Если (!Value)
163     Вызывает HandleCleanup()
164     Записывает в ClientState значение EClientState::Error
165     Возвращает false
168   Объявляет — const TSharedPtr<FJsonObject>* JsonObjectPtr;
169   Если (!Value->TryGetObject(JsonObjectPtr))
171     Вызывает HandleCleanup()
172     Вызывает checkf(false, TEXT("Failed to find work object"))
173     Записывает в ClientState значение EClientState::Error
174     Возвращает false
177   Объявляет — const FJsonObject& JsonObject = *(JsonObjectPtr->Get());
179   Объявляет — bool bShutdown = false;
180   Если (JsonObject.TryGetBoolField(TEXT("Shutdown"), bShutdown))
182     Записывает в ClientState значение EClientState::ShuttingDown
183     Выходит из ближайшего цикла или switch — break;
186   Объявляет — FString FunctionAsString;
187   Если (!JsonObject.TryGetStringField(TEXT("Function"), FunctionAsString))
189     Вызывает HandleCleanup()
190     Вызывает checkf(false, TEXT("Failed to find function in work packet"))
191     Записывает в ClientState значение EClientState::Error
192     Возвращает false
194   Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArgumentsField;
195   Если (!JsonObject.TryGetArrayField(TEXT("Arguments"), ArgumentsField))
197     Вызывает HandleCleanup()
198     Вызывает checkf(false, TEXT("Failed to find arguments in work packet"))
199     Записывает в ClientState значение EClientState::Error
200     Возвращает false
203   Объявляет — TSoftObjectPtr<UFunction> FunctionSoftObjectPtr{FSoftObjectPath{FunctionAsString}};
204   Объявляет — const UFunction* ResolvedFunction = FunctionSoftObjectPtr.LoadSynchronous();
205   Если (!ResolvedFunction)
207     Вызывает HandleCleanup()
208     Вызывает checkf(false, TEXT("Failed to resolve function: %s"), *FunctionAsString)
209     Записывает в ClientState значение EClientState::Error
210     Возвращает false
215   Объявляет — double StartIndex = 0.0;
216   Вызывает JsonObject.TryGetNumberField(TEXT("StartIndex"), StartIndex)
218   Записывает в ClientState значение EClientState::Working
219   Объявляет — UObject* Obj = ResolvedFunction->GetClass()->GetDefaultObject();
221   Цикл — for(int32 Idx = 0; Idx < ArgumentsField->Num(); ++Idx)
223     Объявляет — const TSharedPtr<FJsonValue>& Argument = (*ArgumentsField)[Idx];
224     Объявляет — FStructOnScope Arg(ResolvedFunction);
226     Объявляет — FText FailReason;
227     Объявляет — const bool bResult = FJsonObjectConverter::JsonObjectToUStruct(Argument->AsObject().ToSharedRef(), ResolvedFunction, Arg.GetStructMemory(), 0, 0, false, &FailReason);
233     Если (!bResult)
235       Вызывает HandleCleanup()
236       Вызывает checkf(false, TEXT("Failed to parse job argument: %s"), *FailReason.ToString())
237       Записывает в ClientState значение EClientState::Error
238       Возвращает false
243     Объявляет — FJobOutputCapture Capture;
244     Вызывает GLog->AddOutputDevice(&Capture)
245     Вызывает Obj->ProcessEvent(const_cast<UFunction*>(ResolvedFunction), Arg.GetStructMemory())
249     Вызывает GLog->FlushThreadedLogs()
250     Вызывает GLog->RemoveOutputDevice(&Capture)
253     Объявляет — TSharedRef<FJsonObject> RootObject = ::MakeShared<FJsonObject>();
254     Вызывает RootObject->SetNumberField(TEXT("JobIndex"), (double)((int32)StartIndex + Idx))
255     Вызывает RootObject->SetStringField(TEXT("Output"), Capture.Buffer)
256     Вызывает RootObject->SetBoolField( TEXT("Error"), Capture.bHasError)
257     Если (!UE::Private::BatchProcessSocketHelpers::SendJsonValue(*ClientSocket, RootObject))
259       Вызывает HandleCleanup()
260       Записывает в ClientState значение EClientState::Error
261       Возвращает false
268     Если (CoordinatorPid != 0 && !FPlatformProcess::IsApplicationRunning(CoordinatorPid))
270       Вызывает UE_LOGF(LogBatchProcess, Warning, "Coordinator process has exited; shutting down")
271       Вызывает HandleCleanup()
272       Записывает в ClientState значение EClientState::Error
273       Возвращает false
279   Записывает в ClientState значение EClientState::Idle
285   Объявляет — static uint64 MemAtLastGC = 0;
286   Объявляет — constexpr uint64 GCThresholdBytes = 6ull * 1024 * 1024 * 1024;
287   Объявляет — const uint64 CurrentMem = FPlatformMemory::GetStats().UsedPhysical;
288   Если (MemAtLastGC == 0)
288     Записывает в MemAtLastGC значение CurrentMem
289   Если (CurrentMem > MemAtLastGC + GCThresholdBytes)
291     Вызывает CollectGarbage(RF_NoFlags)
292     Записывает в MemAtLastGC значение FPlatformMemory::GetStats().UsedPhysical
297 Объявляет — TSharedRef<FJsonObject> RootObject = ::MakeShared<FJsonObject>();
298 Вызывает RootObject->SetBoolField(TEXT("Shutdown"), true)
299 Если (!UE::Private::BatchProcessSocketHelpers::SendJsonValue(*ClientSocket, RootObject))
301   Вызывает UE_LOGF(LogBatchProcess, Warning, "Failed to send shutdown message to coordinator")
304 Вызывает ClientSocket->Close()
305 Вызывает ISocketSubsystem::Get()->DestroySocket(ClientSocket)
306 Записывает в ClientSocket значение nullptr
307 Возвращает true
```

<a id="sym-1041851"></a>

## FBatchProcessWorker::RunSingleCommand

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 310 · function

```
bool FBatchProcessWorker::RunSingleCommand(const FString & JobJson)
```

AST · строки 310–376

```
312 Объявляет — TSharedPtr<FJsonValue> Value;
313 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JobJson);
314 Если (!FJsonSerializer::Deserialize(Reader, Value) || !Value.IsValid())
316   Вызывает UE_LOGF(LogBatchProcess, Error, "--singlecommand: failed to parse JSON")
317   Возвращает false
320 Объявляет — const TSharedPtr<FJsonObject>* RootObjPtr;
321 Если (!Value->TryGetObject(RootObjPtr))
323   Вызывает UE_LOGF(LogBatchProcess, Error, "--singlecommand: JSON root must be an object")
324   Возвращает false
326 Объявляет — const FJsonObject& RootObj = **RootObjPtr;
328 Объявляет — FString FunctionPath;
329 Если (!RootObj.TryGetStringField(TEXT("Function"), FunctionPath))
331   Вызывает UE_LOGF(LogBatchProcess, Error, "--singlecommand: missing 'function' field")
332   Возвращает false
335 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArgumentsArray;
336 Если (!RootObj.TryGetArrayField(TEXT("Arguments"), ArgumentsArray) || ArgumentsArray->IsEmpty())
338   Вызывает UE_LOGF(LogBatchProcess, Error, "--singlecommand: missing or empty 'arguments' array")
339   Возвращает false
342 Объявляет — TSoftObjectPtr<UFunction> FunctionSoftPtr{FSoftObjectPath{FunctionPath}};
343 Объявляет — const UFunction* ResolvedFunction = FunctionSoftPtr.LoadSynchronous();
344 Если (!ResolvedFunction)
346   Вызывает UE_LOGF(LogBatchProcess, Error, "--singlecommand: failed to resolve function: %ls", *FunctionPath)
347   Возвращает false
350 Объявляет — UObject* CDO = ResolvedFunction->GetClass()->GetDefaultObject();
354 Объявляет — FJobOutputCapture Capture;
355 Вызывает GLog->AddOutputDevice(&Capture)
356 Перебор — for (const TSharedPtr<FJsonValue>& Argument : *ArgumentsArray)
358   Объявляет — FStructOnScope ArgScope(ResolvedFunction);
359   Объявляет — FText FailReason;
360   Если (!FJsonObjectConverter::JsonObjectToUStruct( Argument->AsObject().ToSharedRef(), ResolvedFunction, ArgScope.GetStructMemory(), 0, 0, false, &FailReason))
365     Вызывает GLog->FlushThreadedLogs()
366     Вызывает GLog->RemoveOutputDevice(&Capture)
367     Вызывает UE_LOGF(LogBatchProcess, Error, "--singlecommand: failed to parse argument: %ls", *FailReason.ToString())
368     Возвращает false
370   Вызывает CDO->ProcessEvent(const_cast<UFunction*>(ResolvedFunction), ArgScope.GetStructMemory())
372 Вызывает GLog->FlushThreadedLogs()
373 Вызывает GLog->RemoveOutputDevice(&Capture)
375 Возвращает !Capture.bHasError
```

<a id="sym-1041852"></a>

## FBatchProcessWorker::HandleCleanup

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 378 · function

```
void FBatchProcessWorker::HandleCleanup()
```

AST · строки 378–393

```
380 Если (ClientSocket)
382   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
383   Вызывает check(SocketSubsystem)
384   Вызывает SocketSubsystem->DestroySocket(ClientSocket)
385   Записывает в ClientSocket значение nullptr
388 Если (LocalCoordinator.IsValid())
390   Вызывает FPlatformProcess::TerminateProc(LocalCoordinator)
391   Записывает в LocalCoordinator значение FProcHandle()
```

<a id="sym-1041853"></a>

## FBatchProcessWorker::Connect

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.cpp, строка 395 · function

```
bool FBatchProcessWorker::Connect(const FString & CoordinatorAddrStr,int32 WorkerId)
```

AST · строки 395–434

```
397 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
398 Если (!SocketSubsystem)
400   Вызывает UE_LOGF(LogBatchProcess, Error, "No socket subsystem available")
401   Возвращает false
404 Объявляет — TSharedPtr<class FInternetAddr> CoordinatorAddr = SocketSubsystem->GetLocalBindAddr(*GLog);
405 Объявляет — bool bIpValid = false;
408 Вызывает CoordinatorAddr->SetIp(*CoordinatorAddrStr, bIpValid)
409 Вызывает CoordinatorAddr->SetPort(UE::Private::BatchProcessSocketHelpers::DefaultPortNumber)
410 Если (!bIpValid)
412   Вызывает UE_LOGF(LogBatchProcess, Error, "Invalid coordinator IP: %ls", *CoordinatorAddrStr)
413   Возвращает false
416 Записывает в ClientSocket значение SocketSubsystem->CreateSocket(NAME_Stream, UE::Private::BatchWorkerName, CoordinatorAddr->GetProtocolType())
417 Если (!ClientSocket->Connect(*CoordinatorAddr))
419   Вызывает UE_LOGF(LogBatchProcess, Error, "Failed to connect to coordinator at %ls", *CoordinatorAddrStr)
420   Вызывает SocketSubsystem->DestroySocket(ClientSocket)
421   Записывает в ClientSocket значение nullptr
422   Возвращает false
425 Если (!UE::Private::BatchProcessSocketHelpers::SendUint32(*ClientSocket, WorkerId))
427   Вызывает UE_LOGF(LogBatchProcess, Error, "Failed to send handshake ID to coordinator")
428   Вызывает SocketSubsystem->DestroySocket(ClientSocket)
429   Записывает в ClientSocket значение nullptr
430   Возвращает false
433 Возвращает true
```

<a id="sym-1041854"></a>

## FBatchProcessWorker::FBatchProcessWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 13 · prototype

```
FBatchProcessWorker::FBatchProcessWorker()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041847)

<a id="sym-1041855"></a>

## FBatchProcessWorker::~FBatchProcessWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 14 · prototype

```
FBatchProcessWorker::~FBatchProcessWorker()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041848)

<a id="sym-1041856"></a>

## FBatchProcessWorker::LaunchLocalCoordinator

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 16 · prototype

```
bool FBatchProcessWorker::LaunchLocalCoordinator(const FString & Command,FString & OutCoordinatorAddr,const FString & ExtraArgs=FString ())
```

[Разбор связанной реализации](symbols-1042.md#sym-1041849)

<a id="sym-1041857"></a>

## FBatchProcessWorker::PerformWork

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 17 · prototype

```
bool FBatchProcessWorker::PerformWork(const FString & CoordinatorAddrStr,int32 WorkerId,uint32 CoordinatorPid=0)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041850)

<a id="sym-1041858"></a>

## FBatchProcessWorker::GetLocalCoordinatorHandle

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 19 · function

```
FProcHandle FBatchProcessWorker::GetLocalCoordinatorHandle() const
```

AST · строки 19–19

```
19 Возвращает LocalCoordinator
```

<a id="sym-1041859"></a>

## FBatchProcessWorker::RunSingleCommand

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 26 · prototype

```
bool FBatchProcessWorker::RunSingleCommand(const FString & JobJson)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041851)

Комментарий исходника

```
Run a single job inline without connecting to a coordinator.
JobJson must have the form: {"function":"<path>","arguments":[{...}]}
Output flows to the normal log; returns false if any error was logged.
```

<a id="sym-1041860"></a>

## FBatchProcessWorker::HandleCleanup

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 29 · prototype

```
void FBatchProcessWorker::HandleCleanup()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041852)

<a id="sym-1041861"></a>

## FBatchProcessWorker::Connect

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 30 · prototype

```
bool FBatchProcessWorker::Connect(const FString & CoordinatorAddrStr,int32 WorkerId)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041853)

<a id="sym-1041862"></a>

## FBatchProcessWorker::FBatchProcessWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 32 · prototype

```
FBatchProcessWorker::FBatchProcessWorker(const FBatchProcessWorker &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1041863"></a>

## FBatchProcessWorker::FBatchProcessWorker

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 33 · prototype

```
FBatchProcessWorker::FBatchProcessWorker(FBatchProcessWorker &&)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1041864"></a>

## FBatchProcessWorker::operator =

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 34 · prototype

```
FBatchProcessWorker & FBatchProcessWorker::operator =(const FBatchProcessWorker &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1041865"></a>

## FBatchProcessWorker::operator =

Source/Editor/Kismet/Private/BatchProcess/BatchProcessWorker.h, строка 35 · prototype

```
FBatchProcessWorker & FBatchProcessWorker::operator =(FBatchProcessWorker &&)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1041866"></a>

## FBitmaskLiteralDetails::CustomizeDetails

Source/Editor/Kismet/Private/BitmaskLiteralDetails.cpp, строка 32 · function

```
void FBitmaskLiteralDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 32–72

```
34 Объявляет — const TArray<TWeakObjectPtr<UObject>>& Objects = DetailLayout.GetSelectedObjects();
35 Вызывает check(Objects.Num() > 0)
37 Если (Objects.Num() == 1)
39   Записывает в TargetNode значение CastChecked<UK2Node_BitmaskLiteral>(Objects[0].Get())
41   Вызывает BitmaskEnumTypeMap.Empty()
42   Вызывает BitmaskEnumTypeNames.Empty()
43   Вызывает BitmaskEnumTypeNames.Add(MakeShareable(new FString(LOCTEXT("BitmaskEnumTypeName_None", "None").ToString())))
44   Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
46     Объявляет — UEnum* CurrentEnum = *EnumIt;
47     Если (UEdGraphSchema_K2::IsAllowableBlueprintVariableType(CurrentEnum) && CurrentEnum->HasMetaData(TEXT("Bitflags")))
49       Вызывает BitmaskEnumTypeMap.Add(CurrentEnum->GetFName(), CurrentEnum)
50       Вызывает BitmaskEnumTypeNames.Add(MakeShareable(new FString(CurrentEnum->GetName())))
54   Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory("Options", LOCTEXT("OptionsCategory", "Bitmask Options"));
56   Операция — Category.AddCustomRow(LOCTEXT("BitmaskEnumLabel", "Bitmask Enum")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("BitmaskEnumLabel", "Bitmask Enum")) .ToolTipText(LOCTEXT("BitmaskEnumTooltip", "Choose an optional enumeration type for the flags. Note that changing this will also reset the input pin's default value.")) ] .ValueContent() [ SNew(STextComboBox) .OptionsSource(&BitmaskEnumTypeNames) .InitiallySelectedItem(GetBitmaskEnumTypeName()) .OnSelectionChanged(this, &FBitmaskLiteralDetails::OnBitmaskEnumTypeChanged) ]
```

<a id="sym-1041867"></a>

## FBitmaskLiteralDetails::GetBitmaskEnumTypeName

Source/Editor/Kismet/Private/BitmaskLiteralDetails.cpp, строка 74 · function

```
TSharedPtr<FString> FBitmaskLiteralDetails::GetBitmaskEnumTypeName() const
```

AST · строки 74–92

```
76 Вызывает check(BitmaskEnumTypeNames.Num() > 0)
77 Объявляет — TSharedPtr<FString> Result = BitmaskEnumTypeNames[0];
79 Если (TargetNode->BitflagsEnum)
81   Цикл — for (int32 i = 1; i < BitmaskEnumTypeNames.Num(); ++i)
83     Если (TargetNode->BitflagsEnum->GetName() == *BitmaskEnumTypeNames[i])
85       Записывает в Result значение BitmaskEnumTypeNames[i]
86       Выходит из ближайшего цикла или switch — break;
91 Возвращает Result
```

<a id="sym-1041868"></a>

## FBitmaskLiteralDetails::OnBitmaskEnumTypeChanged

Source/Editor/Kismet/Private/BitmaskLiteralDetails.cpp, строка 94 · function

```
void FBitmaskLiteralDetails::OnBitmaskEnumTypeChanged(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 94–115

```
96 Если (ItemSelected == BitmaskEnumTypeNames[0])
98   Записывает в TargetNode->BitflagsEnum значение nullptr
100 Иначе
100   Если (ItemSelected.IsValid())
102     Записывает в TargetNode->BitflagsEnum значение BitmaskEnumTypeMap[FName(**ItemSelected)]
105 Вызывает TargetNode->ReconstructNode()
108 Если (UEdGraphPin* InputPin = TargetNode->FindPin(TargetNode->GetBitmaskInputPinName()))
110   Если (const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(InputPin->GetSchema()))
112     Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(InputPin)
```

<a id="sym-1041869"></a>

## FBitmaskLiteralDetails::MakeInstance

Source/Editor/Kismet/Private/BitmaskLiteralDetails.h, строка 23 · function

```
TSharedRef<class IDetailCustomization> FBitmaskLiteralDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FBitmaskLiteralDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeShareable(new FBitmaskLiteralDetails)
```

<a id="sym-1041870"></a>

## FBitmaskLiteralDetails::FBitmaskLiteralDetails

Source/Editor/Kismet/Private/BitmaskLiteralDetails.h, строка 28 · function

```
FBitmaskLiteralDetails::FBitmaskLiteralDetails()
```

AST · строки 28–31

```
29 Инициализирует — : TargetNode(NULL)
30 Пустое тело функции.
```

<a id="sym-1041871"></a>

## FBitmaskLiteralDetails::CustomizeDetails

Source/Editor/Kismet/Private/BitmaskLiteralDetails.h, строка 34 · prototype

```
void FBitmaskLiteralDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041866)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1041872"></a>

## FBitmaskLiteralDetails::GetBitmaskEnumTypeName

Source/Editor/Kismet/Private/BitmaskLiteralDetails.h, строка 37 · prototype

```
TSharedPtr<FString> FBitmaskLiteralDetails::GetBitmaskEnumTypeName() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041867)

<a id="sym-1041873"></a>

## FBitmaskLiteralDetails::OnBitmaskEnumTypeChanged

Source/Editor/Kismet/Private/BitmaskLiteralDetails.h, строка 38 · prototype

```
void FBitmaskLiteralDetails::OnBitmaskEnumTypeChanged(TSharedPtr<FString> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041868)

<a id="sym-1041874"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintActionMenuItemFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1041875"></a>

## FBlueprintActionMenuItemFactory::FBlueprintActionMenuItemFactory

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 40 · prototype

```
FBlueprintActionMenuItemFactory::FBlueprintActionMenuItemFactory(FBlueprintActionContext const & Context)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041882)

Комментарий исходника

```
Menu item factory constructor. Sets up the blueprint context, which
is utilized when configuring blueprint menu items' names/tooltips/etc.

@param  Context	The blueprint context for the menu being built.
```

<a id="sym-1041876"></a>

## FBlueprintActionMenuItemFactory::MakeActionMenuItem

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 56 · prototype

```
TSharedPtr<FBlueprintActionMenuItem> FBlueprintActionMenuItemFactory::MakeActionMenuItem(FBlueprintActionInfo const & ActionInfo)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041883)

Комментарий исходника

```
Spawns a new FBlueprintActionMenuItem with the node-spawner. Constructs
the menu item's category, name, tooltip, etc.

@param  Action			The node-spawner that the new menu item should wrap.
@return A newly allocated FBlueprintActionMenuItem (which wraps the supplied action).
```

<a id="sym-1041877"></a>

## FBlueprintActionMenuItemFactory::MakeDragDropMenuItem

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 65 · prototype

```
TSharedPtr<FBlueprintDragDropMenuItem> FBlueprintActionMenuItemFactory::MakeDragDropMenuItem(UBlueprintNodeSpawner const * SampleAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041884)

Комментарий исходника

```
Spawns a new FBlueprintDragDropMenuItem with the node-spawner. Constructs
the menu item's category, name, tooltip, etc.

@param  SampleAction	One of the (possibly) many node-spawners that this menu item is set to represent.
@return A newly allocated FBlueprintActionMenuItem (which wraps the supplied action).
```

<a id="sym-1041878"></a>

## FBlueprintActionMenuItemFactory::MakeBoundMenuItem

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 73 · prototype

```
TSharedPtr<FBlueprintActionMenuItem> FBlueprintActionMenuItemFactory::MakeBoundMenuItem(FBlueprintActionInfo const & ActionInfo)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041885)

Комментарий исходника

```
@param  BoundAction	
@return
```

<a id="sym-1041879"></a>

## FBlueprintActionMenuItemFactory::GetTargetBlueprint

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 82 · prototype

```
UBlueprint * FBlueprintActionMenuItemFactory::GetTargetBlueprint() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041886)

Комментарий исходника

```
Utility getter function that retrieves the blueprint context for the menu
items being made.

@return The first blueprint out of the cached FBlueprintActionContext.
```

<a id="sym-1041880"></a>

## FBlueprintActionMenuItemFactory::GetTargetGraph

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 87 · prototype

```
UEdGraph * FBlueprintActionMenuItemFactory::GetTargetGraph() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041887)

Комментарий исходника

```
@return
```

<a id="sym-1041881"></a>

## FBlueprintActionMenuItemFactory::GetActionUiSignature

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 93 · prototype

```
FBlueprintActionUiSpec FBlueprintActionMenuItemFactory::GetActionUiSignature(FBlueprintActionInfo const & ActionInfo)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041888)

Комментарий исходника

```
@param  ActionInfo
@return
```

<a id="sym-1041882"></a>

## FBlueprintActionMenuItemFactory::FBlueprintActionMenuItemFactory

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 97 · function

```
FBlueprintActionMenuItemFactory::FBlueprintActionMenuItemFactory(FBlueprintActionContext const & ContextIn)
```

AST · строки 97–102

```
98 Инициализирует — : RootCategory(FText::GetEmpty()) , MenuGrouping(0) , Context(ContextIn)
101 Пустое тело функции.
```

<a id="sym-1041883"></a>

## FBlueprintActionMenuItemFactory::MakeActionMenuItem

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 104 · function

```
TSharedPtr<FBlueprintActionMenuItem> FBlueprintActionMenuItemFactory::MakeActionMenuItem(FBlueprintActionInfo const & ActionInfo)
```

AST · строки 104–114

```
106 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionMenuItemFactory::MakeActionMenuItem)
108 Объявляет — FBlueprintActionUiSpec UiSignature = GetActionUiSignature(ActionInfo);
110 Объявляет — UBlueprintNodeSpawner const* Action = ActionInfo.NodeSpawner;
111 Объявляет — FBlueprintActionMenuItem* NewMenuItem = new FBlueprintActionMenuItem(Action, UiSignature, IBlueprintNodeBinder::FBindingSet(), FText::FromString(RootCategory.ToString() + TEXT('|') + UiSignature.Category.ToString()), MenuGrouping);
113 Возвращает MakeShareable(NewMenuItem)
```

<a id="sym-1041884"></a>

## FBlueprintActionMenuItemFactory::MakeDragDropMenuItem

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 116 · function

```
TSharedPtr<FBlueprintDragDropMenuItem> FBlueprintActionMenuItemFactory::MakeDragDropMenuItem(UBlueprintNodeSpawner const * SampleAction)
```

AST · строки 116–181

```
119 Объявляет — FProperty const* SampleProperty = nullptr;
120 Если (UBlueprintDelegateNodeSpawner const* DelegateSpawner = Cast<UBlueprintDelegateNodeSpawner const>(SampleAction))
122   Записывает в SampleProperty значение DelegateSpawner->GetDelegateProperty()
124 Иначе
124   Если (UBlueprintVariableNodeSpawner const* VariableSpawner = Cast<UBlueprintVariableNodeSpawner const>(SampleAction))
126     Записывает в SampleProperty значение VariableSpawner->GetVarProperty()
129 Объявляет — FText MenuDescription;
130 Объявляет — FText TooltipDescription;
131 Объявляет — FText Category;
132 Если (SampleProperty != nullptr)
134   Объявляет — bool const bShowFriendlyNames = GetDefault<UEditorStyleSettings>()->bShowFriendlyNames;
135   Записывает в MenuDescription значение bShowFriendlyNames ? FText::FromString(UEditorEngine::GetFriendlyName(SampleProperty)) : FText::FromName(SampleProperty->GetFName())
137   Записывает в TooltipDescription значение SampleProperty->GetToolTipText()
138   Записывает в Category значение FObjectEditorUtils::GetCategoryText(SampleProperty)
140   Объявляет — bool const bIsDelegateProperty = SampleProperty->IsA<FMulticastDelegateProperty>();
141   Если (bIsDelegateProperty && Category.IsEmpty())
143     Записывает в Category значение FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Delegates)
145   Иначе
145     Если (!bIsDelegateProperty)
147       Вызывает check(Context.Blueprints.Num() > 0)
148       Объявляет — UBlueprint const* Blueprint = Context.Blueprints[0];
149       Объявляет — UClass const* BlueprintClass = (Blueprint->SkeletonGeneratedClass != nullptr) ? Blueprint->SkeletonGeneratedClass : Blueprint->ParentClass;
151       Объявляет — UClass const* PropertyClass = SampleProperty->GetOwnerClass();
152       Вызывает checkSlow(PropertyClass != nullptr)
153       Объявляет — bool const bIsMemberProperty = BlueprintClass && BlueprintClass->IsChildOf(PropertyClass);
155       Объявляет — FText TextCategory;
156       Если (Category.IsEmpty())
158         Записывает в TextCategory значение FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Variables)
160       Иначе
160         Если (bIsMemberProperty)
162           Записывает в TextCategory значение FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Variables, Category)
165       Если (!bIsMemberProperty)
167         Записывает в TextCategory значение FText::Format(LOCTEXT("NonMemberVarCategory", "Class|{0}|{1}"), PropertyClass->GetDisplayNameText(), TextCategory)
169       Записывает в Category значение TextCategory
172 Иначе
174   Вызывает UE_LOGF(LogBlueprintActionMenuItemFactory, Warning, "Unhandled (or invalid) spawner: '%ls'", *SampleAction->GetName())
177 Записывает в Category значение FText::FromString(RootCategory.ToString() + TEXT('|') + Category.ToString())
179 Объявляет — FBlueprintDragDropMenuItem* NewMenuItem = new FBlueprintDragDropMenuItem(Context, SampleAction, MenuGrouping, Category, MenuDescription, TooltipDescription);
180 Возвращает MakeShareable(NewMenuItem)
```

<a id="sym-1041885"></a>

## FBlueprintActionMenuItemFactory::MakeBoundMenuItem

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 183 · function

```
TSharedPtr<FBlueprintActionMenuItem> FBlueprintActionMenuItemFactory::MakeBoundMenuItem(FBlueprintActionInfo const & ActionInfo)
```

AST · строки 183–191

```
185 Объявляет — FBlueprintActionUiSpec UiSignature = GetActionUiSignature(ActionInfo);
187 Объявляет — UBlueprintNodeSpawner const* Action = ActionInfo.NodeSpawner;
188 Объявляет — FBlueprintActionMenuItem* NewMenuItem = new FBlueprintActionMenuItem(Action, UiSignature, ActionInfo.GetBindings(), FText::FromString(RootCategory.ToString() + TEXT('|') + UiSignature.Category.ToString()), MenuGrouping);
190 Возвращает MakeShareable(NewMenuItem)
```

<a id="sym-1041886"></a>

## FBlueprintActionMenuItemFactory::GetTargetBlueprint

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 193 · function

```
UBlueprint * FBlueprintActionMenuItemFactory::GetTargetBlueprint() const
```

AST · строки 193–201

```
195 Объявляет — UBlueprint* TargetBlueprint = nullptr;
196 Если (Context.Blueprints.Num() > 0)
198   Записывает в TargetBlueprint значение Context.Blueprints[0]
200 Возвращает TargetBlueprint
```

<a id="sym-1041887"></a>

## FBlueprintActionMenuItemFactory::GetTargetGraph

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 203 · function

```
UEdGraph * FBlueprintActionMenuItemFactory::GetTargetGraph() const
```

AST · строки 203–225

```
205 Объявляет — UEdGraph* TargetGraph = nullptr;
206 Если (Context.Graphs.Num() > 0)
208   Записывает в TargetGraph значение Context.Graphs[0]
210 Иначе
212   Объявляет — UBlueprint* Blueprint = GetTargetBlueprint();
213   Вызывает check(Blueprint != nullptr)
215   Если (Blueprint->UbergraphPages.Num() > 0)
217     Записывает в TargetGraph значение Blueprint->UbergraphPages[0]
219   Иначе
219     Если (Context.EditorPtr.IsValid())
221       Записывает в TargetGraph значение Context.EditorPtr.Pin()->GetFocusedGraph()
224 Возвращает TargetGraph
```

<a id="sym-1041888"></a>

## FBlueprintActionMenuItemFactory::GetActionUiSignature

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 227 · function

```
FBlueprintActionUiSpec FBlueprintActionMenuItemFactory::GetActionUiSignature(FBlueprintActionInfo const & ActionInfo)
```

AST · строки 227–237

```
229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionMenuItemFactory::GetActionUiSignature)
231 Объявляет — UBlueprintNodeSpawner const* Action = ActionInfo.NodeSpawner;
233 Объявляет — UEdGraph* TargetGraph = GetTargetGraph();
234 Вызывает Action->PrimeDefaultUiSpec(TargetGraph)
236 Возвращает Action->GetUiSpec(Context, ActionInfo.GetBindings())
```

<a id="sym-1041889"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 250 · prototype

```
FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition(FBlueprintActionFilter const & SectionFilter,uint32 const Flags)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041903)

<a id="sym-1041890"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 258 · prototype

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading(FText const & RootCategory)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041904)

Комментарий исходника

```
Sets the root category for menu items in this section.
```

<a id="sym-1041891"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 260 · prototype

```
FText const & FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041905)

Комментарий исходника

```
Gets the root category for menu items in this section.
```

<a id="sym-1041892"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionSortOrder

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 263 · prototype

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionSortOrder(int32 const MenuGrouping)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041906)

Комментарий исходника

```
Sets the grouping for menu items belonging to this section.
```

<a id="sym-1041893"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionSortOrder

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 265 · prototype

```
int32 FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionSortOrder() const
```

[Разбор связанной реализации](symbols-1042.md#sym-1041907)

Комментарий исходника

```
Gets the grouping for menu items belonging to this section.
```

<a id="sym-1041894"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 275 · prototype

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems(FBlueprintActionInfo & DatabaseAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041909)

Комментарий исходника

```
Filters the supplied action and if it passes, spawns a new 
FBlueprintActionMenuItem for the specified menu (does not add the 
item to the menu-builder itself).

@param  DatabaseAction	The node-spawner that the new menu item should wrap.
@return An empty TSharedPtr if the action was filtered out, otherwise a newly allocated FBlueprintActionMenuItem.
```

<a id="sym-1041895"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::AddBoundMenuItems

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 284 · prototype

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::AddBoundMenuItems(FBlueprintActionInfo & DatabaseAction,TArray<FFieldVariant> const & Bindings,TArray<TSharedPtr<FEdGraphSchemaAction>> & MenuItemsOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041908)

Комментарий исходника

```
@param  DatabaseAction	
@param  Bindings	
@return
```

<a id="sym-1041896"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::Empty

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 290 · prototype

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::Empty()
```

[Разбор связанной реализации](symbols-1042.md#sym-1041910)

Комментарий исходника

```
Clears out any consolidated properties that this may have been 
tracking (so we can start a new and spawn new consolidated menu items).
```

<a id="sym-1041897"></a>

## FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::Reset

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 303 · function

```
void FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::Reset(int32 NewSize)
```

AST · строки 303–307

```
305 Записывает в NextIndex значение 0
306 Вызывает PendingActionList.Reset(NewSize)
```

<a id="sym-1041898"></a>

## FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::AddPendingAction

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 310 · function

```
void FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::AddPendingAction(FBlueprintActionInfo && Action)
```

AST · строки 310–313

```
312 Вызывает PendingActionList.Add(Forward<FBlueprintActionInfo>(Action))
```

<a id="sym-1041899"></a>

## FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetNextAction

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 316 · function

```
FBlueprintActionInfo * FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetNextAction()
```

AST · строки 316–319

```
318 Возвращает PendingActionList.IsValidIndex(NextIndex) ? &PendingActionList[NextIndex++] : nullptr
```

<a id="sym-1041900"></a>

## FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetAllocatedSize

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 322 · function

```
SIZE_T FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetAllocatedSize() const
```

Возвращает результат PendingActionList.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает PendingActionList.GetAllocatedSize()
```

<a id="sym-1041901"></a>

## FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumPendingActions

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 328 · function

```
int32 FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumPendingActions() const
```

AST · строки 328–331

```
330 Возвращает PendingActionList.IsValidIndex(NextIndex) ? PendingActionList.Num() - NextIndex : 0
```

<a id="sym-1041902"></a>

## FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumTotalAddedActions

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 334 · function

```
int32 FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumTotalAddedActions() const
```

Возвращает результат PendingActionList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает PendingActionList.Num()
```

<a id="sym-1041903"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 357 · function

```
FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition(FBlueprintActionFilter const & SectionFilterIn,uint32 const FlagsIn)
```

Границы Ctags · строки 357–362

```
361 Пустое тело функции.
```

<a id="sym-1041904"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 364 · function

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading(FText const & RootCategory)
```

Выполняет присваивание ItemFactory.RootCategory из RootCategory. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 364–367

```
366 Записывает в ItemFactory.RootCategory значение RootCategory
```

<a id="sym-1041905"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 369 · function

```
FText const & FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading() const
```

Границы Ctags · строки 369–372

```
371 Возвращает ItemFactory.RootCategory
```

<a id="sym-1041906"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionSortOrder

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 374 · function

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionSortOrder(int32 const MenuGrouping)
```

Выполняет присваивание ItemFactory.MenuGrouping из MenuGrouping. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 374–377

```
376 Записывает в ItemFactory.MenuGrouping значение MenuGrouping
```

<a id="sym-1041907"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionSortOrder

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 379 · function

```
int32 FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionSortOrder() const
```

Границы Ctags · строки 379–382

```
381 Возвращает ItemFactory.MenuGrouping
```

<a id="sym-1041908"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::AddBoundMenuItems

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 384 · function

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::AddBoundMenuItems(FBlueprintActionInfo & DatabaseActionInfo,TArray<FFieldVariant> const & PerspectiveBindings,TArray<TSharedPtr<FEdGraphSchemaAction>> & MenuItemsOut)
```

Границы Ctags · строки 384–446

```
386 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMenuSectionDefinition::AddBoundMenuItems)
388 Объявляет — UBlueprintNodeSpawner const* DatabaseAction = DatabaseActionInfo.NodeSpawner;
390 Объявляет — TSharedPtr<FBlueprintActionMenuItem> LastMadeMenuItem;
391 Объявляет — bool const bConsolidate = (Flags & FBlueprintActionMenuBuilder::ConsolidateBoundActions) != 0;
393 Объявляет — IBlueprintNodeBinder::FBindingSet CompatibleBindings;
397 Цикл — for (auto BindingIt = PerspectiveBindings.CreateConstIterator(); BindingIt;)
399   Объявляет — const FFieldVariant& BindingObj = *BindingIt;
400   Операция — ++BindingIt
401   Объявляет — bool const bIsLastBinding = !BindingIt;
404   Если (DatabaseAction->IsBindingCompatible(BindingObj))
407     Вызывает CompatibleBindings.Add(BindingObj)
412   Если ((CompatibleBindings.Num() > 0) && (!DatabaseAction->CanBindMultipleObjects() || bIsLastBinding || !bConsolidate))
416     Объявляет — FBlueprintActionInfo BoundActionInfo(DatabaseActionInfo, CompatibleBindings);
423     Объявляет — bool const bPassedFilter = !Filter.IsFiltered(BoundActionInfo);
424     Если (bPassedFilter)
426       Если (!bConsolidate || !LastMadeMenuItem.IsValid())
428         Записывает в LastMadeMenuItem значение ItemFactory.MakeBoundMenuItem(BoundActionInfo)
429         Вызывает MenuItemsOut.Add(LastMadeMenuItem)
431         Если (Flags & FBlueprintActionMenuBuilder::FlattenCategoryHierarcy)
433           Вызывает LastMadeMenuItem->CosmeticUpdateCategory( ItemFactory.RootCategory )
436       Иначе
440         Вызывает LastMadeMenuItem->AppendBindings(Filter.Context, CompatibleBindings)
443     Вызывает CompatibleBindings.Empty()
```

<a id="sym-1041909"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 448 · function

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems(FBlueprintActionInfo & DatabaseAction)
```

Границы Ctags · строки 448–507

```
450 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMenuSectionDefinition::MakeMenuItems)
452 Объявляет — TSharedPtr<FEdGraphSchemaAction> UnBoundMenuEntry;
453 Объявляет — bool bPassedFilter = !Filter.IsFiltered(DatabaseAction);
458 Если (bPassedFilter && (Flags & FBlueprintActionMenuBuilder::ConsolidatePropertyActions))
460   Объявляет — FProperty const* ActionProperty = nullptr;
461   Если (UBlueprintVariableNodeSpawner const* VariableSpawner = Cast<UBlueprintVariableNodeSpawner>(DatabaseAction.NodeSpawner))
463     Записывает в ActionProperty значение VariableSpawner->GetVarProperty()
464     Записывает в bPassedFilter значение (ActionProperty != nullptr)
466   Иначе
466     Если (UBlueprintDelegateNodeSpawner const* DelegateSpawner = Cast<UBlueprintDelegateNodeSpawner>(DatabaseAction.NodeSpawner))
468       Записывает в ActionProperty значение DelegateSpawner->GetDelegateProperty()
469       Записывает в bPassedFilter значение (ActionProperty != nullptr)
472   Если (ActionProperty != nullptr)
474     Если (TSharedPtr<FBlueprintDragDropMenuItem>* ConsolidatedMenuItem = ConsolidatedProperties.Find(ActionProperty))
476       Вызывает (*ConsolidatedMenuItem)->AppendAction(DatabaseAction.NodeSpawner)
479       Записывает в bPassedFilter значение false
481     Иначе
483       Объявляет — TSharedPtr<FBlueprintDragDropMenuItem> NewMenuItem = ItemFactory.MakeDragDropMenuItem(DatabaseAction.NodeSpawner);
484       Вызывает ConsolidatedProperties.Add(ActionProperty, NewMenuItem)
485       Записывает в UnBoundMenuEntry значение NewMenuItem
490 Если (!UnBoundMenuEntry.IsValid() && bPassedFilter)
492   Записывает в UnBoundMenuEntry значение ItemFactory.MakeActionMenuItem(DatabaseAction)
493   Если (Flags & FBlueprintActionMenuBuilder::FlattenCategoryHierarcy)
495     Вызывает UnBoundMenuEntry->CosmeticUpdateCategory( ItemFactory.RootCategory )
499 Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > MenuItems;
500 Если (UnBoundMenuEntry.IsValid())
502   Вызывает MenuItems.Add(UnBoundMenuEntry)
504 Вызывает AddBoundMenuItems(DatabaseAction, Filter.Context.SelectedObjects, MenuItems)
506 Возвращает MenuItems
```

<a id="sym-1041910"></a>

## FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::Empty

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 509 · function

```
void FBlueprintActionMenuBuilderImpl::FMenuSectionDefinition::Empty()
```

Передаёт управление ConsolidatedProperties.Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 509–512

```
511 Вызывает ConsolidatedProperties.Empty()
```

<a id="sym-1041911"></a>

## FBlueprintActionMenuBuilder::FBlueprintActionMenuBuilder

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 518 · function

```
FBlueprintActionMenuBuilder::FBlueprintActionMenuBuilder(EConfigFlags ConfigFlags)
```

AST · строки 518–522

```
520 Записывает в bUsePendingActionList значение !!(ConfigFlags & EConfigFlags::UseTimeSlicing)
521 Записывает в MenuItemListAddHelper значение MakeShared<FBlueprintActionMenuBuilderImpl::FMenuItemListAddHelper>()
```

<a id="sym-1041912"></a>

## FBlueprintActionMenuBuilder::Empty

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 524 · function

```
void FBlueprintActionMenuBuilder::Empty()
```

AST · строки 524–528

```
526 Вызывает FGraphActionListBuilderBase::Empty()
527 Вызывает MenuSections.Empty()
```

<a id="sym-1041913"></a>

## FBlueprintActionMenuBuilder::AddMenuSection

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 530 · function

```
void FBlueprintActionMenuBuilder::AddMenuSection(FBlueprintActionFilter const & Filter,FText const & Heading,int32 MenuOrder,uint32 const Flags)
```

AST · строки 530–539

```
532 Объявляет — using namespace FBlueprintActionMenuBuilderImpl;
534 Объявляет — TSharedRef<FMenuSectionDefinition> SectionDescRef = MakeShareable(new FMenuSectionDefinition(Filter, Flags));
535 Вызывает SectionDescRef->SetSectionHeading(Heading)
536 Вызывает SectionDescRef->SetSectionSortOrder(MenuOrder)
538 Вызывает MenuSections.Add(SectionDescRef)
```

<a id="sym-1041914"></a>

## FBlueprintActionMenuBuilder::RebuildActionList

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 541 · function

```
void FBlueprintActionMenuBuilder::RebuildActionList()
```

AST · строки 541–633

```
543 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionMenuBuilder::RebuildActionList)
545 Объявляет — using namespace FBlueprintActionMenuBuilderImpl;
547 Вызывает FGraphActionListBuilderBase::Empty()
548 Перебор — for (TSharedRef<FMenuSectionDefinition> MenuSection : MenuSections)
552   Вызывает MenuSection->Empty()
555 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
556 Объявляет — FBlueprintActionDatabase::FActionRegistry const& ActionRegistry = ActionDatabase.GetAllActions();
558 Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
559   Объявляет — int32 TotalActionCount = 0;
562 Если (bUsePendingActionList)
564   Вызывает MenuItemListAddHelper->Reset(ActionRegistry.Num())
567 Цикл — for (auto Iterator(ActionRegistry.CreateConstIterator()); Iterator; ++Iterator)
569   Объявляет — const FObjectKey& ObjKey = Iterator->Key;
570   Объявляет — const FBlueprintActionDatabase::FActionList& ActionList = Iterator->Value;
572   Если (UObject* ActionObject = ObjKey.ResolveObjectPtr())
574     Перебор — for (UBlueprintNodeSpawner const* NodeSpawner : ActionList)
576       Объявляет — FBlueprintActionInfo BlueprintAction(ActionObject, NodeSpawner);
578       Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
579         Операция — ++TotalActionCount
582       Если (bUsePendingActionList)
584         Вызывает MenuItemListAddHelper->AddPendingAction(MoveTemp(BlueprintAction))
586       Иначе
588         Вызывает MakeMenuItems(BlueprintAction)
592   Иначе
595     Вызывает ActionDatabase.DeferredRemoveEntry(ObjKey)
599 Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
600   Если (FBlueprintActionFilter::IsFilterTestStatsLoggingEnabled())
602     Вызывает UE_LOGF(LogBlueprintActionMenuItemFactory, Log, "=== UNFILTERED ACTIONS: %d", TotalActionCount)
603     Если (MenuItemListAddHelper->GetNumPendingActions() > 0)
605       Вызывает UE_LOGF(LogBlueprintActionMenuItemFactory, Log, "==  PENDING ACTION LIST MEMSIZE: %0.02f MB", MenuItemListAddHelper->GetAllocatedSize() / 1024.0f / 1024.0f)
609     Цикл — for (int32 SectionIdx = 0; SectionIdx < MenuSections.Num(); ++SectionIdx)
611       Объявляет — const TSharedRef<FMenuSectionDefinition>& MenuSection = MenuSections[SectionIdx];
612       Объявляет — FString DisplayName = FString::Printf(TEXT("MenuSection[%d:%d]"), SectionIdx, MenuSection->GetSectionSortOrder());
613       Объявляет — const FText& SectionHeading = MenuSection->GetSectionHeading();
614       Если (!SectionHeading.IsEmptyOrWhitespace())
616         Вызывает DisplayName.Appendf(TEXT(" (%s)"), *SectionHeading.ToString())
619       Вызывает UE_LOGF(LogBlueprintActionMenuItemFactory, Log, "=== FILTER TEST PROFILE: %ls ===", *DisplayName)
621       Перебор — for (const FString& ProfileEntry : MenuSection->Filter.GetFilterTestProfile())
623         Вызывает UE_LOGF(LogBlueprintActionMenuItemFactory, Log, "%ls", *ProfileEntry)
629 Если (MenuItemListAddHelper->GetNumPendingActions() == 0)
631   Вызывает BuildCompleted()
```

<a id="sym-1041915"></a>

## FBlueprintActionMenuBuilder::MakeMenuItems

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 635 · function

```
void FBlueprintActionMenuBuilder::MakeMenuItems(FBlueprintActionInfo & InAction)
```

AST · строки 635–646

```
637 Объявляет — using namespace FBlueprintActionMenuBuilderImpl;
639 Перебор — for (TSharedRef<FMenuSectionDefinition> const& MenuSection : MenuSections)
641   Перебор — for (TSharedPtr<FEdGraphSchemaAction> MenuEntry : MenuSection->MakeMenuItems(InAction))
643     Вызывает AddAction(MenuEntry)
```

<a id="sym-1041916"></a>

## FBlueprintActionMenuBuilder::GetNumPendingActions

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 648 · function

```
int32 FBlueprintActionMenuBuilder::GetNumPendingActions() const
```

Возвращает результат MenuItemListAddHelper->GetNumPendingActions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает MenuItemListAddHelper->GetNumPendingActions()
```

<a id="sym-1041917"></a>

## FBlueprintActionMenuBuilder::GetPendingActionsProgress

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 653 · function

```
float FBlueprintActionMenuBuilder::GetPendingActionsProgress() const
```

AST · строки 653–660

```
655 Объявляет — const float NumPendingActions = static_cast<float>(MenuItemListAddHelper->GetNumPendingActions());
656 Объявляет — const float NumTotalAddedActions = static_cast<float>(MenuItemListAddHelper->GetNumTotalAddedActions());
658 Вызывает check(NumTotalAddedActions > 0.0f)
659 Возвращает 1.0f - (NumPendingActions / NumTotalAddedActions)
```

<a id="sym-1041918"></a>

## FBlueprintActionMenuBuilder::ProcessPendingActions

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 662 · function

```
bool FBlueprintActionMenuBuilder::ProcessPendingActions()
```

AST · строки 662–695

```
664 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionMenuBuilder::ProcessPendingActions)
666 Объявляет — using namespace FBlueprintActionMenuBuilderImpl;
668 Объявляет — bool bProcessedActions = false;
669 Объявляет — const double StartTime = FPlatformTime::Seconds();
670 Объявляет — const float MaxTimeThresholdSeconds = GetDefault<UBlueprintEditorSettings>()->ContextMenuTimeSlicingThresholdMs / 1000.0f;
672 Объявляет — FBlueprintActionInfo* CurrentAction = MenuItemListAddHelper->GetNextAction();
673 Цикл с условием — while (CurrentAction)
675   Записывает в bProcessedActions значение true
677   Вызывает MakeMenuItems(*CurrentAction)
679   Если ((FPlatformTime::Seconds() - StartTime) < MaxTimeThresholdSeconds)
681     Записывает в CurrentAction значение MenuItemListAddHelper->GetNextAction()
683   Иначе
685     Выходит из ближайшего цикла или switch — break;
689 Если (bProcessedActions && !CurrentAction)
691   Вызывает BuildCompleted()
694 Возвращает bProcessedActions
```

<a id="sym-1041919"></a>

## FBlueprintActionMenuBuilder::BuildCompleted

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 697 · function

```
void FBlueprintActionMenuBuilder::BuildCompleted()
```

AST · строки 697–741

```
699 Ветка препроцессора — #if ENABLE_BLUEPRINT_ACTION_FILTER_PROFILING
700   Объявляет — using namespace FBlueprintActionMenuBuilderImpl;
702   Если (CVarBPEnableActionMenuDumpToFile.GetValueOnGameThread())
704     Объявляет — FString DumpFilePath = FPaths::ProfilingDir() / TEXT("ActionMenu") / FString::Printf(TEXT("MenuDump_%s.txt"), *FDateTime::Now().ToString());
705     Объявляет — FOutputDeviceFile DumpFile(*DumpFilePath, true);
707     Вызывает DumpFile.SetSuppressEventTag(true)
709     Вызывает UE_LOGF(LogBlueprintActionMenuItemFactory, Log, "Dumping menu builder action list to \"%ls\"...", *DumpFilePath)
711     Объявляет — const int32 NumActions = GetNumActions();
713     Объявляет — TArray<FString> Actions;
714     Объявляет — TStringBuilder<512> CurrentLine;
715     Цикл — for (int32 I = 0; I < NumActions; ++I)
717       Объявляет — const TSharedPtr<FEdGraphSchemaAction>& Action = GetSchemaAction(I);
719       Записывает в CurrentLine значение TEXT("")
720       Перебор — for (const FString& Category : Action->GetCategoryChain())
722         Вызывает CurrentLine.Append(FString::Printf(TEXT("%s|"), *Category))
724       Вызывает CurrentLine.Append(Action->GetMenuDescription().ToString())
725       Вызывает Actions.Emplace(CurrentLine)
727     Вызывает Actions.Sort( [](const FString& A, const FString& B) { return FTextComparison::CompareTo(A, B) < 0; } )
733     Перебор — for( const FString& Line : Actions )
735       Вызывает DumpFile.Log(Line)
738     Вызывает CVarBPEnableActionMenuDumpToFile.AsVariable()->Set(false)
```

<a id="sym-1041920"></a>

## FBlueprintActionMenuBuilder::BuildCompleted::__anonb10230410102

Source/Editor/Kismet/Private/BlueprintActionMenuBuilder.cpp, строка 729 · function

```
FBlueprintActionMenuBuilder::BuildCompleted::__anonb10230410102(const FString& A, const FString& B)
```

Лямбда AST · строки 729–731

```
728 Захват лямбды — []
730 Возвращает FTextComparison::CompareTo(A, B) < 0
```

<a id="sym-1041921"></a>

## FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 49 · prototype

```
void FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode(UEdGraphNode * SpawnedNode)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041925)

Комментарий исходника

```
Utility function for marking blueprints dirty and recompiling them after 
a node has been added.

@param  SpawnedNode	The node that was just added to the blueprint.
```

<a id="sym-1041922"></a>

## FBlueprintMenuActionItemImpl::InvokeAction

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 60 · prototype

```
UEdGraphNode * FBlueprintMenuActionItemImpl::InvokeAction(const UBlueprintNodeSpawner * Action,UEdGraph * ParentGraph,const FVector2f & Location,IBlueprintNodeBinder::FBindingSet const & Bindings,bool & bOutNewNode)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041926)

Комментарий исходника

```
@param  Action			The action you wish to invoke.
@param  ParentGraph		The graph you want the action to spawn a node into.
@param  Location			The position in the graph that you want the node spawned.
@param  Bindings			Any bindings you want applied after the node has been spawned.
@return The spawned node (could be an existing one if the event was already placed).
```

<a id="sym-1041923"></a>

## FBlueprintMenuActionItemImpl::IsNodeLinked

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 69 · prototype

```
bool FBlueprintMenuActionItemImpl::IsNodeLinked(UEdGraphPin * LeadingPin,UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041927)

Комментарий исходника

```
@param  LeadingPin    
@param  Node    
@return
```

<a id="sym-1041924"></a>

## FBlueprintMenuActionItemImpl::AutowireSpawnedNodes

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 79 · prototype

```
UEdGraphNode * FBlueprintMenuActionItemImpl::AutowireSpawnedNodes(UEdGraphPin * FromPin,const TArray<UEdGraphNode * > & GraphNodes,TArray<UEdGraphNode * > & NewNodes)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041928)

Комментарий исходника

```
@param  ParentGraph    
@param  FromPin    
@param  SpawnedNodesBeginIndex    
@return
```

<a id="sym-1041925"></a>

## FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 83 · function

```
void FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode(UEdGraphNode * SpawnedNode)
```

AST · строки 83–108

```
85 Объявляет — UEdGraph const* const NodeGraph = SpawnedNode->GetGraph();
86 Вызывает check(NodeGraph != nullptr)
88 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(NodeGraph);
89 Вызывает check(Blueprint != nullptr)
91 Если (SpawnedNode->GetSchema()->MarkBlueprintDirtyFromNewNode(Blueprint, SpawnedNode))
93   Завершает вызов без значения
96 Объявляет — UK2Node* K2Node = Cast<UK2Node>(SpawnedNode);
100 Если ((K2Node == nullptr) || K2Node->NodeCausesStructuralBlueprintChange())
102   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
104 Иначе
106   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1041926"></a>

## FBlueprintMenuActionItemImpl::InvokeAction

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 111 · function

```
UEdGraphNode * FBlueprintMenuActionItemImpl::InvokeAction(const UBlueprintNodeSpawner * Action,UEdGraph * ParentGraph,const FVector2f & Location,IBlueprintNodeBinder::FBindingSet const & Bindings,bool & bOutNewNode)
```

AST · строки 111–135

```
113 Объявляет — int32 const PreSpawnNodeCount = ParentGraph->Nodes.Num();
115 Объявляет — UEdGraphNode* SpawnedNode = Action->Invoke(ParentGraph, Bindings, FDeprecateSlateVector2D(Location));
118 Объявляет — const bool bNewNode = PreSpawnNodeCount < ParentGraph->Nodes.Num();
119 Записывает в bOutNewNode значение bNewNode
120 Если (bNewNode)
122   Вызывает check(SpawnedNode != nullptr)
123   Вызывает SpawnedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
125   Вызывает FBlueprintEditorUtils::AnalyticsTrackNewNode(SpawnedNode)
129 Иначе
129   Если (SpawnedNode != nullptr)
131     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(SpawnedNode)
134 Возвращает SpawnedNode
```

<a id="sym-1041927"></a>

## FBlueprintMenuActionItemImpl::IsNodeLinked

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 138 · function

```
bool FBlueprintMenuActionItemImpl::IsNodeLinked(UEdGraphPin * LeadingPin,UEdGraphNode & Node)
```

AST · строки 138–164

```
140 Объявляет — const EEdGraphPinDirection PinDirection = LeadingPin->Direction;
142 Перебор — for (UEdGraphPin* Link : LeadingPin->LinkedTo)
144   Объявляет — UEdGraphNode* LinkNode = Link->GetOwningNode();
145   Если (LinkNode == &Node)
147     Возвращает true
150   Перебор — for (UEdGraphPin* NodePin : LinkNode->Pins)
152     Если (NodePin->Direction != PinDirection)
154       Переходит к следующей итерации — continue;
157     Если (IsNodeLinked(NodePin, Node))
159       Возвращает true
163 Возвращает false
```

<a id="sym-1041928"></a>

## FBlueprintMenuActionItemImpl::AutowireSpawnedNodes

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 167 · function

```
UEdGraphNode * FBlueprintMenuActionItemImpl::AutowireSpawnedNodes(UEdGraphPin * FromPin,const TArray<UEdGraphNode * > & GraphNodes,TArray<UEdGraphNode * > & OrderedNewNodes)
```

AST · строки 167–212

```
169 Объявляет — const EEdGraphPinDirection PinDirection = FromPin->Direction;
171 Вызывает OrderedNewNodes.Sort([PinDirection](UEdGraphNode& Lhs, UEdGraphNode& Rhs)->bool { for (UEdGraphPin* NodePin : Rhs.Pins) { if (NodePin->Direction != PinDirection) { continue; } if (IsNodeLinked(NodePin, Lhs)) { return false; } } return true; })
189 Объявляет — int32 const PreAutowireConnectionCount = FromPin->LinkedTo.Num();
191 Объявляет — UEdGraphPin* OldPinLink = nullptr;
192 Если (PreAutowireConnectionCount > 0)
194   Записывает в OldPinLink значение FromPin->LinkedTo[0]
197 Перебор — for (UEdGraphNode* NewNode : OrderedNewNodes)
199   Вызывает NewNode->AutowireNewNode(FromPin)
201   Объявляет — int32 const NewConnectionCount = FromPin->LinkedTo.Num();
202   Если (NewConnectionCount == 0)
204     Переходит к следующей итерации — continue;
206   Иначе
206     Если ((NewConnectionCount != PreAutowireConnectionCount) || (FromPin->LinkedTo[0] != OldPinLink))
208       Возвращает NewNode
211 Возвращает nullptr
```

<a id="sym-1041929"></a>

## FBlueprintMenuActionItemImpl::AutowireSpawnedNodes::__anon5cd41b690102

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 172 · function

```
bool FBlueprintMenuActionItemImpl::AutowireSpawnedNodes::__anon5cd41b690102(UEdGraphNode& Lhs, UEdGraphNode& Rhs)
```

Лямбда AST · строки 172–186

```
171 Захват лямбды — [PinDirection]
173 Перебор — for (UEdGraphPin* NodePin : Rhs.Pins)
175   Если (NodePin->Direction != PinDirection)
177     Переходит к следующей итерации — continue;
180   Если (IsNodeLinked(NodePin, Lhs))
182     Возвращает false
185 Возвращает true
```

<a id="sym-1041930"></a>

## FBlueprintActionMenuItem::FBlueprintActionMenuItem

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 219 · function

```
FBlueprintActionMenuItem::FBlueprintActionMenuItem(UBlueprintNodeSpawner const * NodeSpawner,FBlueprintActionUiSpec const & UiSpec,IBlueprintNodeBinder::FBindingSet const & InBindings,FText InNodeCategory,int32 InGrouping)
```

AST · строки 219–234

```
220 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), UiSpec.MenuName, UiSpec.Tooltip, InGrouping, UiSpec.Keywords) , Action(NodeSpawner) , IconTint(UiSpec.IconTint) , IconBrush(UiSpec.Icon.GetOptionalIcon()) , Bindings(InBindings)
226 Вызывает check(Action != nullptr)
228 Записывает в DocExcerptRef.DocLink значение UiSpec.DocLink
229 Записывает в DocExcerptRef.DocExcerptName значение UiSpec.DocExcerptTag
233 Вызывает DocExcerptRef.DocLink.TrimStartInline()
```

<a id="sym-1041931"></a>

## FBlueprintActionMenuItem::PerformAction

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 237 · function

```
UEdGraphNode * FBlueprintActionMenuItem::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 237–321

```
239 Объявляет — using namespace FBlueprintMenuActionItemImpl;
240 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNodeTransaction", "Add Node"));
242 Объявляет — FVector2f ModifiedLocation = Location;
243 Если (FromPin != nullptr)
247   Если (FromPin->Direction == EGPD_Input)
249     Объявляет — UEdGraphNode* FromNode = FromPin->GetOwningNode();
250     Вызывает check(FromNode != nullptr)
251     Объявляет — const float FromNodeX = FromNode->NodePosX;
253     Объявляет — static const float MinNodeDistance = 60.0f;
254     Если (MinNodeDistance > FMath::Abs(FromNodeX - Location.X))
256       Записывает в ModifiedLocation.X значение FromNodeX - MinNodeDistance
261   Вызывает FromPin->Modify()
264 Объявляет — TSet<const UEdGraphNode*> NodesToFocus;
265 Объявляет — const int32 PreSpawnNodeCount = ParentGraph->Nodes.Num();
267 Объявляет — UEdGraphNode* LastSpawnedNode = nullptr;
268 Объявляет — auto BoundObjIt = Bindings.CreateConstIterator();
269 Тело цикла — do
271   Объявляет — IBlueprintNodeBinder::FBindingSet BindingsSubset;
272   Цикл — for (; BoundObjIt && (Action->CanBindMultipleObjects() || (BindingsSubset.Num() == 0)); ++BoundObjIt)
274     Если (BoundObjIt->IsValid())
276       Вызывает BindingsSubset.Add(*BoundObjIt)
280   Объявляет — const TSet<UEdGraphNode*> OldNodes(ParentGraph->Nodes);
282   Объявляет — bool bNewNode = false;
283   Записывает в LastSpawnedNode значение InvokeAction(Action, ParentGraph, ModifiedLocation, BindingsSubset, /*out*/ bNewNode)
285   Объявляет — TArray<UEdGraphNode*> NewNodes = TSet<UEdGraphNode*>(ParentGraph->Nodes).Difference(OldNodes).Array();
288   Вызывает NodesToFocus.Add(LastSpawnedNode)
292   Если (FromPin != nullptr)
296     Вызывает FBlueprintMenuActionItemImpl::AutowireSpawnedNodes(FromPin, ParentGraph->Nodes, NewNodes)
299   Если (bNewNode)
301     Вызывает DirtyBlueprintFromNewNode(LastSpawnedNode)
305   Обновляет ModifiedLocation.Y операцией += с UEdGraphSchema_K2::EstimateNodeHeight(LastSpawnedNode)
269 Условие продолжения — (BoundObjIt)
309 Если (bSelectNewNode)
311   Объявляет — const int32 PostSpawnCount = ParentGraph->Nodes.Num();
312   Цикл — for (int32 NodeIndex = PreSpawnNodeCount; NodeIndex < PostSpawnCount; ++NodeIndex)
314     Вызывает NodesToFocus.Add(ParentGraph->Nodes[NodeIndex])
316   Вызывает ParentGraph->SelectNodeSet(NodesToFocus, /*bFromUI =*/true)
320 Возвращает LastSpawnedNode
```

<a id="sym-1041932"></a>

## FBlueprintActionMenuItem::PerformAction

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 324 · function

```
UEdGraphNode * FBlueprintActionMenuItem::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 324–340

```
326 Объявляет — UEdGraphPin* FromPin = nullptr;
327 Если (FromPins.Num() > 0)
329   Записывает в FromPin значение FromPins[0]
332 Объявляет — UEdGraphNode* SpawnedNode = PerformAction(ParentGraph, FromPin, Location, bSelectNewNode);
334 Цикл — for (int32 PinIndex = 1; PinIndex < FromPins.Num(); ++PinIndex)
336   Вызывает SpawnedNode->AutowireNewNode(FromPins[PinIndex])
339 Возвращает SpawnedNode
```

<a id="sym-1041933"></a>

## FBlueprintActionMenuItem::AddReferencedObjects

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 343 · function

```
void FBlueprintActionMenuItem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 343–350

```
345 Вызывает FEdGraphSchemaAction::AddReferencedObjects(Collector)
349 Вызывает Collector.AddReferencedObject(Action)
```

<a id="sym-1041934"></a>

## FBlueprintActionMenuItem::AppendBindings

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 353 · function

```
void FBlueprintActionMenuItem::AppendBindings(const FBlueprintActionContext & Context,IBlueprintNodeBinder::FBindingSet const & BindingSet)
```

AST · строки 353–374

```
355 Вызывает Bindings.Append(BindingSet)
357 Объявляет — FBlueprintActionUiSpec UiSpec = Action->GetUiSpec(Context, Bindings);
364 Вызывает UpdateSearchData(UiSpec.MenuName, UiSpec.Tooltip, FText(), UiSpec.Keywords)
366 Записывает в IconBrush значение UiSpec.Icon.GetOptionalIcon()
367 Записывает в IconTint значение UiSpec.IconTint
368 Записывает в DocExcerptRef.DocLink значение UiSpec.DocLink
369 Записывает в DocExcerptRef.DocExcerptName значение UiSpec.DocExcerptTag
373 Вызывает DocExcerptRef.DocLink.TrimStartInline()
```

<a id="sym-1041935"></a>

## FBlueprintActionMenuItem::GetMenuIcon

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 377 · function

```
FSlateBrush const * FBlueprintActionMenuItem::GetMenuIcon(FSlateColor & ColorOut)
```

AST · строки 377–381

```
379 Записывает в ColorOut значение IconTint
380 Возвращает IconBrush
```

<a id="sym-1041936"></a>

## FBlueprintActionMenuItem::GetDocumentationExcerpt

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 384 · function

```
const FBlueprintActionMenuItem::FDocExcerptRef & FBlueprintActionMenuItem::GetDocumentationExcerpt() const
```

Границы Ctags · строки 384–387

```
386 Возвращает DocExcerptRef
```

<a id="sym-1041937"></a>

## FBlueprintActionMenuItem::FDocExcerptRef::IsValid

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 390 · function

```
bool FBlueprintActionMenuItem::FDocExcerptRef::IsValid() const
```

Границы Ctags · строки 390–399

```
392 Если (DocLink.IsEmpty())
394   Возвращает false
397 Объявляет — TSharedRef<IDocumentationPage> DocumentationPage = IDocumentation::Get()->GetPage(DocLink, /*Config =*/nullptr);
398 Возвращает DocumentationPage->HasExcerpt(DocExcerptName)
```

<a id="sym-1041938"></a>

## FBlueprintActionMenuItem::GetRawAction

Source/Editor/Kismet/Private/BlueprintActionMenuItem.cpp, строка 402 · function

```
UBlueprintNodeSpawner const * FBlueprintActionMenuItem::GetRawAction() const
```

AST · строки 402–405

```
404 Возвращает Action
```

<a id="sym-1041939"></a>

## BlueprintActionMenuUtilsImpl::IsUnBoundSpawner

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 89 · prototype

```
bool BlueprintActionMenuUtilsImpl::IsUnBoundSpawner(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041950)

Комментарий исходника

```
Additional filter rejection test, for menu sections that only contain 
bound actions. Rejects any action that is not bound.

@param  Filter			The filter querying this rejection test.
@param  BlueprintAction	The action to test.
@return True if the spawner is unbound (and should be rejected), otherwise false.
```

<a id="sym-1041940"></a>

## BlueprintActionMenuUtilsImpl::IsNonFavoritedAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 99 · prototype

```
bool BlueprintActionMenuUtilsImpl::IsNonFavoritedAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041951)

Комментарий исходника

```
Filter rejection test, for favorite menus. Rejects any actions that are 
not favorited by the user.

@param  Filter			The filter querying this rejection test.
@param  BlueprintAction	The action to test.
@return True if the spawner is not favorited (and should be rejected), otherwise false.
```

<a id="sym-1041941"></a>

## BlueprintActionMenuUtilsImpl::IsPureNonConstAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 108 · prototype

```
bool BlueprintActionMenuUtilsImpl::IsPureNonConstAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041952)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1041942"></a>

## BlueprintActionMenuUtilsImpl::IsUnexposedMemberAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 117 · prototype

```
bool BlueprintActionMenuUtilsImpl::IsUnexposedMemberAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041953)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1041943"></a>

## BlueprintActionMenuUtilsImpl::IsUnexposedNonComponentAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 126 · prototype

```
bool BlueprintActionMenuUtilsImpl::IsUnexposedNonComponentAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041954)

Комментарий исходника

```
@param  Filter	
@param  BlueprintAction	
@return
```

<a id="sym-1041944"></a>

## BlueprintActionMenuUtilsImpl::FindCommonBaseClass

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 134 · prototype

```
UClass * BlueprintActionMenuUtilsImpl::FindCommonBaseClass(TArray<UObject * > const & ObjectSet)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041955)

Комментарий исходника

```
Utility function to find a common base class from a set of given classes.

@param  ObjectSet	The set of objects that you want a single base class for.
@return A common base class for all the specified classes (falls back to UObject's class).
```

<a id="sym-1041945"></a>

## BlueprintActionMenuUtilsImpl::GetPinClassType

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 142 · prototype

```
UClass * BlueprintActionMenuUtilsImpl::GetPinClassType(UEdGraphPin const * Pin)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041956)

Комментарий исходника

```
@param  Pin	
@return
```

<a id="sym-1041946"></a>

## BlueprintActionMenuUtilsImpl::MakeCallOnMemberFilter

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 151 · prototype

```
FBlueprintActionFilter BlueprintActionMenuUtilsImpl::MakeCallOnMemberFilter(FBlueprintActionFilter const & MainMenuFilter,uint32 ContextTargetMask)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041957)

Комментарий исходника

```
@param  MainMenuFilter    
@param  ContextTargetMask    
@return
```

<a id="sym-1041947"></a>

## BlueprintActionMenuUtilsImpl::AddComponentSections

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 160 · prototype

```
void BlueprintActionMenuUtilsImpl::AddComponentSections(FBlueprintActionFilter const & ComponentsFilter,FBlueprintActionMenuBuilder & MenuOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041958)

Комментарий исходника

```
@param  ComponentsFilter	
@param  MenuOut	
@return
```

<a id="sym-1041948"></a>

## BlueprintActionMenuUtilsImpl::AddLevelActorSections

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 169 · prototype

```
void BlueprintActionMenuUtilsImpl::AddLevelActorSections(FBlueprintActionFilter const & LevelActorsFilter,FBlueprintActionMenuBuilder & MenuOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041959)

Комментарий исходника

```
@param  LevelActorsFilter	
@param  MenuOut	
@return
```

<a id="sym-1041949"></a>

## BlueprintActionMenuUtilsImpl::AddFavoritesSection

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 171 · prototype

```
void BlueprintActionMenuUtilsImpl::AddFavoritesSection(FBlueprintActionFilter const & MainMenuFilter,FBlueprintActionMenuBuilder & MenuOut)
```

[Разбор связанной реализации](symbols-1042.md#sym-1041961)

<a id="sym-1041950"></a>

## BlueprintActionMenuUtilsImpl::IsUnBoundSpawner

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 175 · function

```
bool BlueprintActionMenuUtilsImpl::IsUnBoundSpawner(FBlueprintActionFilter const &,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 175–178

```
177 Возвращает (BlueprintAction.GetBindings().Num() <= 0)
```

<a id="sym-1041951"></a>

## BlueprintActionMenuUtilsImpl::IsNonFavoritedAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 181 · function

```
bool BlueprintActionMenuUtilsImpl::IsNonFavoritedAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 181–189

```
183 Объявляет — const UEditorPerProjectUserSettings* EditorPerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
185 Объявляет — UBlueprintPaletteFavorites const* BlueprintFavorites = EditorPerProjectUserSettings->BlueprintFavorites;
186 Вызывает checkSlow(BlueprintFavorites != nullptr)
188 Возвращает !BlueprintFavorites->IsFavorited(BlueprintAction)
```

<a id="sym-1041952"></a>

## BlueprintActionMenuUtilsImpl::IsPureNonConstAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 192 · function

```
bool BlueprintActionMenuUtilsImpl::IsPureNonConstAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 192–203

```
194 Объявляет — bool bIsFilteredOut = false;
196 Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
198   Объявляет — bool const bIsImperative = !Function->HasAnyFunctionFlags(FUNC_BlueprintPure);
199   Объявляет — bool const bIsConstFunc = Function->HasAnyFunctionFlags(FUNC_Const);
200   Записывает в bIsFilteredOut значение !bIsImperative && !bIsConstFunc
202 Возвращает bIsFilteredOut
```

<a id="sym-1041953"></a>

## BlueprintActionMenuUtilsImpl::IsUnexposedMemberAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 206 · function

```
bool BlueprintActionMenuUtilsImpl::IsUnexposedMemberAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 206–233

```
208 Объявляет — bool bIsFilteredOut = false;
210 Если (UFunction const* Function = BlueprintAction.GetAssociatedFunction())
212   Объявляет — TArray<FString> AllExposedCategories;
213   Перебор — for (FBindingObject Binding : BlueprintAction.GetBindings())
215     Если (FProperty* Property = Binding.Get<FProperty>())
217       Объявляет — const FString& ExposedCategoryMetadata = Property->GetMetaData(FBlueprintMetadata::MD_ExposeFunctionCategories);
218       Если (ExposedCategoryMetadata.IsEmpty())
220         Переходит к следующей итерации — continue;
223       Объявляет — TArray<FString> PropertyExposedCategories;
224       Вызывает ExposedCategoryMetadata.ParseIntoArray(PropertyExposedCategories, TEXT(","), true)
225       Вызывает AllExposedCategories.Append(PropertyExposedCategories)
229   Объявляет — const FString& FunctionCategory = Function->GetMetaData(FBlueprintMetadata::MD_FunctionCategory);
230   Записывает в bIsFilteredOut значение !AllExposedCategories.Contains(FunctionCategory)
232 Возвращает bIsFilteredOut
```

<a id="sym-1041954"></a>

## BlueprintActionMenuUtilsImpl::IsUnexposedNonComponentAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 236 · function

```
bool BlueprintActionMenuUtilsImpl::IsUnexposedNonComponentAction(FBlueprintActionFilter const & Filter,FBlueprintActionInfo & BlueprintAction)
```

AST · строки 236–258

```
238 Объявляет — bool bIsFilteredOut = false;
240 Перебор — for (FBindingObject Binding : BlueprintAction.GetBindings())
242   Если (FObjectProperty* ObjectProperty = Binding.Get<FObjectProperty>())
244     Объявляет — bool const bIsComponent = ObjectProperty->PropertyClass->IsChildOf<UActorComponent>();
246     Если (bIsComponent)
248       Переходит к следующей итерации — continue;
253   Записывает в bIsFilteredOut значение IsUnexposedMemberAction(Filter, BlueprintAction)
254   Выходит из ближайшего цикла или switch — break;
257 Возвращает bIsFilteredOut
```

<a id="sym-1041955"></a>

## BlueprintActionMenuUtilsImpl::FindCommonBaseClass

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 261 · function

```
UClass * BlueprintActionMenuUtilsImpl::FindCommonBaseClass(TArray<UObject * > const & ObjectSet)
```

AST · строки 261–277

```
263 Объявляет — UClass* CommonClass = UObject::StaticClass();
264 Если (ObjectSet.Num() > 0)
266   Записывает в CommonClass значение ObjectSet[0]->GetClass()
267   Перебор — for (UObject const* Object : ObjectSet)
269     Объявляет — UClass* Class = Object->GetClass();
270     Цикл с условием — while (!Class->IsChildOf(CommonClass))
272       Записывает в CommonClass значение CommonClass->GetSuperClass()
276 Возвращает CommonClass
```

<a id="sym-1041956"></a>

## BlueprintActionMenuUtilsImpl::GetPinClassType

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 280 · function

```
UClass * BlueprintActionMenuUtilsImpl::GetPinClassType(UEdGraphPin const * Pin)
```

AST · строки 280–311

```
282 Объявляет — UClass* PinObjClass = nullptr;
284 Объявляет — FEdGraphPinType const& PinType = Pin->PinType;
285 Если ((PinType.PinCategory == UEdGraphSchema_K2::PC_Object) || (PinType.PinCategory == UEdGraphSchema_K2::PC_Interface))
288   Объявляет — bool const bIsSelfPin = !PinType.PinSubCategoryObject.IsValid();
289   Если (bIsSelfPin)
291     Записывает в PinObjClass значение CastChecked<UK2Node>(Pin->GetOwningNode())->GetBlueprint()->SkeletonGeneratedClass
293   Иначе
295     Записывает в PinObjClass значение Cast<UClass>(PinType.PinSubCategoryObject.Get())
299 Если (PinObjClass != nullptr)
301   Если (UBlueprint* ClassBlueprint = Cast<UBlueprint>(PinObjClass->ClassGeneratedBy))
303     Если (ClassBlueprint->SkeletonGeneratedClass != nullptr)
305       Записывает в PinObjClass значение ClassBlueprint->SkeletonGeneratedClass
310 Возвращает PinObjClass
```

<a id="sym-1041957"></a>

## BlueprintActionMenuUtilsImpl::MakeCallOnMemberFilter

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 314 · function

```
FBlueprintActionFilter BlueprintActionMenuUtilsImpl::MakeCallOnMemberFilter(FBlueprintActionFilter const & MainMenuFilter,uint32 ContextTargetMask)
```

AST · строки 314–369

```
316 Объявляет — FBlueprintActionFilter CallOnMemberFilter;
317 Записывает в CallOnMemberFilter.Context значение MainMenuFilter.Context
318 Вызывает CallOnMemberFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
319 Вызывает CallOnMemberFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsUnBoundSpawner))
321 Объявляет — const UBlueprintEditorSettings* BlueprintSettings = GetDefault<UBlueprintEditorSettings>();
325 Если (BlueprintSettings->bExposeAllMemberComponentFunctions)
327   Вызывает CallOnMemberFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsUnexposedNonComponentAction))
329 Иначе
331   Вызывает CallOnMemberFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsUnexposedMemberAction))
334 Объявляет — bool bForceAddComponents = ((ContextTargetMask & EContextTargetFlags::TARGET_SubComponents) != 0);
336 Объявляет — auto TargetClasses = MainMenuFilter.TargetClasses;
337 Если (bForceAddComponents && (TargetClasses.Num() == 0))
339   Перебор — for (UBlueprint const* TargetBlueprint : MainMenuFilter.Context.Blueprints)
341     Объявляет — UClass* BpClass = TargetBlueprint->SkeletonGeneratedClass;
342     Если (BpClass != nullptr)
344       Вызывает FBlueprintActionFilter::AddUnique(TargetClasses, BpClass)
349 Перебор — for ( const auto& ClassData : TargetClasses)
351   Объявляет — UClass const* TargetClass = ClassData.TargetClass;
352   Цикл — for (TFieldIterator<FObjectProperty> PropertyIt(TargetClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
354     Объявляет — FObjectProperty* ObjectProperty = *PropertyIt;
355     Если (!ObjectProperty->HasAnyPropertyFlags(CPF_BlueprintVisible))
357       Переходит к следующей итерации — continue;
360     Если ( ObjectProperty->HasMetaData(FBlueprintMetadata::MD_ExposeFunctionCategories) || (bForceAddComponents && FBlueprintEditorUtils::IsSCSComponentProperty(ObjectProperty)) )
363       Вызывает CallOnMemberFilter.Context.SelectedObjects.Add(ObjectProperty)
368 Возвращает CallOnMemberFilter
```

<a id="sym-1041958"></a>

## BlueprintActionMenuUtilsImpl::AddComponentSections

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 372 · function

```
void BlueprintActionMenuUtilsImpl::AddComponentSections(FBlueprintActionFilter const & ComponentsFilter,FBlueprintActionMenuBuilder & MenuOut)
```

AST · строки 372–391

```
374 Объявляет — FText EventSectionHeading = LOCTEXT("ComponentsEventCategory", "Add Event for Selected Components");
375 Объявляет — FText FuncSectionHeading = LOCTEXT("ComponentsFuncCategory", "Call Function on Selected Components");
377 Если (ComponentsFilter.Context.SelectedObjects.Num() == 1)
379   Объявляет — FText const ComponentName = FText::FromName(ComponentsFilter.Context.SelectedObjects.Last().GetFName());
380   Записывает в FuncSectionHeading значение FText::Format(LOCTEXT("SingleComponentFuncCategory", "Call Function on {0}"), ComponentName)
381   Записывает в EventSectionHeading значение FText::Format(LOCTEXT("SingleComponentEventCategory", "Add Event for {0}"), ComponentName)
384 Объявляет — FBlueprintActionFilter ComponentFunctionsFilter = ComponentsFilter;
385 Вызывает ComponentFunctionsFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
386 Вызывает MenuOut.AddMenuSection(ComponentFunctionsFilter, FuncSectionHeading, ComponentsSectionGroup, FBlueprintActionMenuBuilder::ConsolidateBoundActions)
388 Объявляет — FBlueprintActionFilter ComponentEventsFilter = ComponentsFilter;
389 Вызывает ComponentEventsFilter.PermittedNodeTypes.Add(UK2Node_ComponentBoundEvent::StaticClass())
390 Вызывает MenuOut.AddMenuSection(ComponentEventsFilter, EventSectionHeading, ComponentsSectionGroup, FBlueprintActionMenuBuilder::ConsolidateBoundActions)
```

<a id="sym-1041959"></a>

## BlueprintActionMenuUtilsImpl::AddLevelActorSections

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 394 · function

```
void BlueprintActionMenuUtilsImpl::AddLevelActorSections(FBlueprintActionFilter const & LevelActorsFilter,FBlueprintActionMenuBuilder & MenuOut)
```

AST · строки 394–431

```
396 Объявляет — FText EventSectionHeading = LOCTEXT("ActorsEventCategory", "Add Event for Selected Actors");
397 Объявляет — FText FuncSectionHeading = LOCTEXT("ActorsFuncCategory", "Call Function on Selected Actors");
399 Если (LevelActorsFilter.Context.SelectedObjects.Num() == 1)
401   Объявляет — auto GetDisplayNameText = [](const FFieldVariant& Element) -> const FText { // If we have an actor, then use it's name if (const AActor* const Actor = Element.Get<AActor>()) { return FText::FromString(Actor->GetActorLabel()); } // otherwise, fall back to just using its FName return FText::FromName(Element.GetFName()); };
413   Объявляет — FText const ActorName = GetDisplayNameText(LevelActorsFilter.Context.SelectedObjects.Last());
415   Записывает в FuncSectionHeading значение FText::Format(LOCTEXT("SingleActorFuncCategory", "Call Function on {0}"), ActorName)
416   Записывает в EventSectionHeading значение FText::Format(LOCTEXT("SingleActorEventCategory", "Add Event for {0}"), ActorName)
419 Объявляет — FBlueprintActionFilter ActorFunctionsFilter = LevelActorsFilter;
420 Вызывает ActorFunctionsFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
421 Вызывает MenuOut.AddMenuSection(ActorFunctionsFilter, FuncSectionHeading, LevelActorSectionGroup, FBlueprintActionMenuBuilder::ConsolidateBoundActions)
423 Объявляет — FBlueprintActionFilter ActorEventsFilter = LevelActorsFilter;
424 Вызывает ActorEventsFilter.PermittedNodeTypes.Add(UK2Node_ActorBoundEvent::StaticClass())
425 Вызывает MenuOut.AddMenuSection(ActorEventsFilter, EventSectionHeading, LevelActorSectionGroup, FBlueprintActionMenuBuilder::ConsolidateBoundActions)
427 Объявляет — FBlueprintActionFilter ActorReferencesFilter = LevelActorsFilter;
428 Вызывает ActorReferencesFilter.RejectedNodeTypes.Append(ActorFunctionsFilter.PermittedNodeTypes)
429 Вызывает ActorReferencesFilter.RejectedNodeTypes.Append(ActorEventsFilter.PermittedNodeTypes)
430 Вызывает MenuOut.AddMenuSection(ActorReferencesFilter, FText::GetEmpty(), LevelActorSectionGroup, FBlueprintActionMenuBuilder::ConsolidateBoundActions)
```

<a id="sym-1041960"></a>

## BlueprintActionMenuUtilsImpl::AddLevelActorSections::__anona383f2cb0102

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 402 · function

```
const FText BlueprintActionMenuUtilsImpl::AddLevelActorSections::__anona383f2cb0102(const FFieldVariant& Element)
```

Лямбда AST · строки 402–411

```
401 Захват лямбды — []
404 Если (const AActor* const Actor = Element.Get<AActor>())
406   Возвращает FText::FromString(Actor->GetActorLabel())
410 Возвращает FText::FromName(Element.GetFName())
```

<a id="sym-1041961"></a>

## BlueprintActionMenuUtilsImpl::AddFavoritesSection

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 434 · function

```
void BlueprintActionMenuUtilsImpl::AddFavoritesSection(FBlueprintActionFilter const & MainMenuFilter,FBlueprintActionMenuBuilder & MenuOut)
```

AST · строки 434–454

```
436 Объявляет — const UBlueprintEditorSettings* BlueprintSettings = GetDefault<UBlueprintEditorSettings>();
437 Если (BlueprintSettings->bShowContextualFavorites)
439   Объявляет — FBlueprintActionFilter FavoritesFilter = MainMenuFilter;
441   Вызывает FavoritesFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsNonFavoritedAction))
443   Объявляет — uint32 SectionFlags = 0x00;
444   Объявляет — FText SectionHeading = LOCTEXT("ContextMenuFavoritesTitle", "Favorites");
446   Если (BlueprintSettings->bFlattenFavoritesMenus)
448     Обновляет SectionFlags операцией |= с FBlueprintActionMenuBuilder::FlattenCategoryHierarcy
449     Записывает в SectionHeading значение FText::GetEmpty()
452   Вызывает MenuOut.AddMenuSection(FavoritesFilter, SectionHeading, FavoritesSectionGroup, SectionFlags)
```

<a id="sym-1041962"></a>

## FBlueprintActionMenuUtils::MakePaletteMenu

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 461 · function

```
void FBlueprintActionMenuUtils::MakePaletteMenu(FBlueprintActionContext const & Context,UClass * FilterClass,FBlueprintActionMenuBuilder & MenuOut)
```

AST · строки 461–490

```
463 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionMenuUtils::MakePaletteMenu)
465 Вызывает MenuOut.Empty()
467 Объявляет — FBlueprintActionFilter::EFlags FilterFlags = FBlueprintActionFilter::BPFILTER_NoFlags;
468 Если (FilterClass != nullptr)
471   Обновляет FilterFlags операцией |= с FBlueprintActionFilter::BPFILTER_RejectGlobalFields
474 Объявляет — FBlueprintActionFilter MenuFilter(FilterFlags);
475 Записывает в MenuFilter.Context значение Context
480 Вызывает MenuFilter.RejectedNodeTypes.Add(UK2Node_VariableGet::StaticClass())
481 Вызывает MenuFilter.RejectedNodeTypes.Add(UK2Node_VariableSet::StaticClass())
483 Если (FilterClass != nullptr)
485   Вызывает FBlueprintActionFilter::Add(MenuFilter.TargetClasses, FilterClass)
488 Вызывает MenuOut.AddMenuSection(MenuFilter, LOCTEXT("PaletteRoot", "Library"), /*MenuOrder =*/0, FBlueprintActionMenuBuilder::ConsolidatePropertyActions)
489 Вызывает MenuOut.RebuildActionList()
```

<a id="sym-1041963"></a>

## FBlueprintActionMenuUtils::MakeContextMenu

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 493 · function

```
void FBlueprintActionMenuUtils::MakeContextMenu(FBlueprintActionContext const & Context,bool bIsContextSensitive,uint32 ClassTargetMask,FBlueprintActionMenuBuilder & MenuOut)
```

AST · строки 493–787

```
495 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionMenuUtils::MakeContextMenu)
497 Объявляет — using namespace BlueprintActionMenuUtilsImpl;
503 Объявляет — FBlueprintActionFilter::EFlags FilterFlags = FBlueprintActionFilter::BPFILTER_NoFlags;
504 Если ( bIsContextSensitive && ((ClassTargetMask & EContextTargetFlags::TARGET_BlueprintLibraries) == 0) )
506   Обновляет FilterFlags операцией |= с FBlueprintActionFilter::BPFILTER_RejectGlobalFields
509 Если ( bIsContextSensitive && ((ClassTargetMask & EContextTargetFlags::TARGET_NonImportedTypes) == 0) )
511   Обновляет FilterFlags операцией |= с FBlueprintActionFilter::BPFILTER_RejectNonImportedFields
514 Если (bIsContextSensitive)
516   Обновляет FilterFlags операцией |= с FBlueprintActionFilter::BPFILTER_RejectIncompatibleThreadSafety
519 Объявляет — FBlueprintActionFilter MainMenuFilter(FilterFlags);
520 Записывает в MainMenuFilter.Context значение Context
521 Вызывает MainMenuFilter.Context.SelectedObjects.Empty()
523 Объявляет — FBlueprintActionFilter ComponentsFilter;
524 Записывает в ComponentsFilter.Context значение Context
526 Вызывает ComponentsFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsUnBoundSpawner))
531 Вызывает ComponentsFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsPureNonConstAction))
534 Объявляет — FBlueprintActionFilter LevelActorsFilter;
535 Записывает в LevelActorsFilter.Context значение Context
537 Вызывает LevelActorsFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsUnBoundSpawner))
540 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
541 Перебор — for (UBlueprint* Blueprint : Context.Blueprints)
543   Вызывает AssetReferenceFilterContext.AddReferencingAsset(FAssetData(Blueprint))
546 Записывает в MainMenuFilter.AssetReferenceFilter значение GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
548 Объявляет — const UBlueprintEditorSettings* BlueprintSettings = GetDefault<UBlueprintEditorSettings>();
549 Объявляет — bool bCanOperateOnLevelActors = bIsContextSensitive && (Context.Pins.Num() == 0);
550 Объявляет — bool bCanHaveActorComponents = bIsContextSensitive;
553 Перебор — for (UBlueprint* Blueprint : Context.Blueprints)
555   Объявляет — UClass* BlueprintClass = Blueprint->SkeletonGeneratedClass;
556   Если (BlueprintClass != nullptr)
558     Обновляет bCanOperateOnLevelActors операцией &= с BlueprintClass->IsChildOf<ALevelScriptActor>()
559     Если (bIsContextSensitive && (ClassTargetMask & EContextTargetFlags::TARGET_Blueprint))
561       Вызывает FBlueprintActionFilter::AddUnique(MainMenuFilter.TargetClasses, BlueprintClass)
564   Обновляет bCanHaveActorComponents операцией &= с FBlueprintEditorUtils::DoesSupportComponents(Blueprint)
567 Объявляет — UEdGraphSchema_K2 const* K2Schema = GetDefault<UEdGraphSchema_K2>();
570 Перебор — for (FFieldVariant Selection : Context.SelectedObjects)
572   Если (FObjectProperty* ObjProperty = CastField<FObjectProperty>(Selection.ToField()))
574     Вызывает LevelActorsFilter.Context.SelectedObjects.Remove(Selection)
576   Иначе
576     Если (AActor* LevelActor = Cast<AActor>(Selection.ToUObject()))
578       Вызывает ComponentsFilter.Context.SelectedObjects.Remove(Selection)
579       Если (!bCanOperateOnLevelActors || (!LevelActor->NeedsLoadForClient() && !LevelActor->NeedsLoadForServer()))
582         Вызывает LevelActorsFilter.Context.SelectedObjects.Remove(Selection)
584       Иначе
587         Перебор — for (UBlueprint* Blueprint : Context.Blueprints)
589           Если (!K2Schema->IsActorValidForLevelScriptRefs(LevelActor, Blueprint))
591             Вызывает LevelActorsFilter.Context.SelectedObjects.Remove(Selection)
592             Выходит из ближайшего цикла или switch — break;
597     Иначе
599       Вызывает ComponentsFilter.Context.SelectedObjects.Remove(Selection)
600       Вызывает LevelActorsFilter.Context.SelectedObjects.Remove(Selection)
606 Цикл — for (FSelectionIterator LvlActorIt(*GEditor->GetSelectedActors()); LvlActorIt; ++LvlActorIt)
608   Объявляет — AActor* LevelActor = Cast<AActor>(*LvlActorIt);
610   Если (bCanOperateOnLevelActors && (LevelActor->NeedsLoadForClient() || LevelActor->NeedsLoadForServer()))
612     Объявляет — bool bAddActor = true;
614     Перебор — for (UBlueprint* Blueprint : Context.Blueprints)
616       Если (!K2Schema->IsActorValidForLevelScriptRefs(LevelActor, Blueprint))
618         Записывает в bAddActor значение false
619         Выходит из ближайшего цикла или switch — break;
622     Если (bAddActor)
624       Вызывает LevelActorsFilter.Context.SelectedObjects.AddUnique(LevelActor)
629 Если (bCanHaveActorComponents)
632   Перебор — for (UEdGraph* Graph : Context.Graphs)
634     Обновляет bCanHaveActorComponents операцией &= с !K2Schema->IsStaticFunctionGraph(Graph)
638 Если (bIsContextSensitive)
642   Перебор — for (UEdGraphPin* ContextPin : Context.Pins)
644     Если (UClass* PinObjClass = GetPinClassType(ContextPin))
646       Если (ClassTargetMask & EContextTargetFlags::TARGET_PinObject)
648         Вызывает FBlueprintActionFilter::AddUnique(MainMenuFilter.TargetClasses, PinObjClass)
652     Объявляет — UEdGraphNode* OwningNode = ContextPin->GetOwningNodeUnchecked();
653     Если ((OwningNode != nullptr) && (ClassTargetMask & EContextTargetFlags::TARGET_NodeTarget))
656       Если (UEdGraphPin* TargetPin = K2Schema->FindSelfPin(*OwningNode, EGPD_Input))
658         Если (UClass* TargetClass = GetPinClassType(TargetPin))
660           Вызывает FBlueprintActionFilter::AddUnique(MainMenuFilter.TargetClasses, TargetClass)
665     Если ((ClassTargetMask & EContextTargetFlags::TARGET_SiblingPinObjects) == 0)
667       Переходит к следующей итерации — continue;
670     Перебор — for (UEdGraphPin* NodePin : ContextPin->GetOwningNode()->Pins)
672       Если ((NodePin->Direction == EGPD_Output))
674         Если (UClass* PinClass = GetPinClassType(NodePin))
676           Вызывает FBlueprintActionFilter::AddUnique(MainMenuFilter.TargetClasses, PinClass)
684 Объявляет — FBlueprintActionFilter CallOnMemberFilter = MakeCallOnMemberFilter(MainMenuFilter, ClassTargetMask);
686 Объявляет — FBlueprintActionFilter AddComponentFilter;
687 Записывает в AddComponentFilter.Context значение MainMenuFilter.Context
688 Вызывает AddComponentFilter.PermittedNodeTypes.Add(UK2Node_AddComponent::StaticClass())
689 Вызывает AddComponentFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(IsUnBoundSpawner))
691 Если (BlueprintSettings->bIncludeActionsForSelectedAssetsInContextMenu)
693   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
694   Объявляет — TArray<FAssetData> SelectedAssets;
695   Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
697   Если (SelectedAssets.Num() <= 1 || !BlueprintSettings->bLimitAssetActionBindingToSingleSelectionOnly)
699     Перебор — for (FAssetData& Asset : SelectedAssets)
701       Объявляет — UClass* AssetClass = Asset.GetClass();
704       Если ((AssetClass == nullptr) || (FComponentAssetBrokerage::GetPrimaryComponentForAsset(AssetClass) == nullptr))
706         Переходит к следующей итерации — continue;
710       Если (Asset.IsAssetLoaded() || BlueprintSettings->bLoadSelectedAssetsForContextMenuActionBinding)
712         Объявляет — UObject* AssetObj = Asset.GetAsset();
713         Вызывает AddComponentFilter.Context.SelectedObjects.Add(AssetObj)
723 Вызывает MenuOut.Empty()
725 Если (!bIsContextSensitive)
727   Вызывает MainMenuFilter.Context.Pins.Empty()
731 Вызывает MenuOut.AddMenuSection(MainMenuFilter, FText::GetEmpty(), MainMenuSectionGroup)
733 Объявляет — bool const bAddComponentsSection = bIsContextSensitive && bCanHaveActorComponents && (ComponentsFilter.Context.SelectedObjects.Num() > 0);
736 Если (bAddComponentsSection)
738   Вызывает AddComponentSections(ComponentsFilter, MenuOut)
741 Объявляет — bool const bAddLevelActorsSection = bIsContextSensitive && bCanOperateOnLevelActors && (LevelActorsFilter.Context.SelectedObjects.Num() > 0);
743 Если (bAddLevelActorsSection)
745   Вызывает AddLevelActorSections(LevelActorsFilter, MenuOut)
748 Если (bIsContextSensitive)
750   Вызывает AddFavoritesSection(MainMenuFilter, MenuOut)
751   Вызывает MenuOut.AddMenuSection(CallOnMemberFilter, FText::GetEmpty(), MainMenuSectionGroup)
752   Вызывает MenuOut.AddMenuSection(AddComponentFilter, FText::GetEmpty(), BoundAddComponentGroup)
759 Вызывает MenuOut.RebuildActionList()
761 Перебор — for (UEdGraph const* Graph : Context.Graphs)
763   Если (FKismetEditorUtilities::CanPasteNodes(Graph))
766     Объявляет — TSharedPtr<FEdGraphSchemaAction> PasteHereAction(new FEdGraphSchemaAction_K2PasteHere(FText::GetEmpty(), LOCTEXT("PasteHereMenuName", "Paste here"), FText::GetEmpty(), MainMenuSectionGroup));
767     Вызывает MenuOut.AddAction(PasteHereAction)
768     Выходит из ближайшего цикла или switch — break;
772 Если (bIsContextSensitive && bCanHaveActorComponents && !bAddComponentsSection)
774   Объявляет — FText SelectComponentMsg = LOCTEXT("SelectComponentForEvents", "Select a Component to see available Events & Functions");
775   Объявляет — FText SelectComponentToolTip = LOCTEXT("SelectComponentForEventsTooltip", "Select a Component in the MyBlueprint tab to see available Events and Functions in this menu.");
776   Объявляет — TSharedPtr<FEdGraphSchemaAction> MsgAction = TSharedPtr<FEdGraphSchemaAction>(new FEdGraphSchemaAction_Dummy(FText::GetEmpty(), SelectComponentMsg, SelectComponentToolTip, ComponentsSectionGroup));
777   Вызывает MenuOut.AddAction(MsgAction)
780 Если (bIsContextSensitive && bCanOperateOnLevelActors && !bAddLevelActorsSection)
782   Объявляет — FText SelectActorsMsg = LOCTEXT("SelectActorForEvents", "Select Actor(s) to see available Events & Functions");
783   Объявляет — FText SelectActorsToolTip = LOCTEXT("SelectActorForEventsTooltip", "Select Actor(s) in the level to see available Events and Functions in this menu.");
784   Объявляет — TSharedPtr<FEdGraphSchemaAction> MsgAction = TSharedPtr<FEdGraphSchemaAction>(new FEdGraphSchemaAction_Dummy(FText::GetEmpty(), SelectActorsMsg, SelectActorsToolTip, LevelActorSectionGroup));
785   Вызывает MenuOut.AddAction(MsgAction)
```

<a id="sym-1041964"></a>

## FBlueprintActionMenuUtils::MakeFavoritesMenu

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 790 · function

```
void FBlueprintActionMenuUtils::MakeFavoritesMenu(FBlueprintActionContext const & Context,FBlueprintActionMenuBuilder & MenuOut)
```

AST · строки 790–809

```
792 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlueprintActionMenuUtils::MakeFavoritesMenu)
794 Вызывает MenuOut.Empty()
796 Объявляет — FBlueprintActionFilter MenuFilter;
797 Записывает в MenuFilter.Context значение Context
798 Вызывает MenuFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(BlueprintActionMenuUtilsImpl::IsNonFavoritedAction))
800 Объявляет — uint32 SectionFlags = 0x00;
801 Объявляет — const UBlueprintEditorSettings* BlueprintSettings = GetDefault<UBlueprintEditorSettings>();
802 Если (BlueprintSettings->bFlattenFavoritesMenus)
804   Записывает в SectionFlags значение FBlueprintActionMenuBuilder::FlattenCategoryHierarcy
807 Вызывает MenuOut.AddMenuSection(MenuFilter, FText::GetEmpty(), BlueprintActionMenuUtilsImpl::MainMenuSectionGroup, SectionFlags)
808 Вызывает MenuOut.RebuildActionList()
```

<a id="sym-1041965"></a>

## FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 812 · function

```
const UK2Node * FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(const TSharedPtr<FEdGraphSchemaAction> & PaletteAction)
```

AST · строки 812–820

```
814 Если (PaletteAction.IsValid())
816   Возвращает ExtractNodeTemplateFromAction(*PaletteAction)
819 Возвращает nullptr
```

<a id="sym-1041966"></a>

## FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction

Source/Editor/Kismet/Private/BlueprintActionMenuUtils.cpp, строка 822 · function

```
const UK2Node * FBlueprintActionMenuUtils::ExtractNodeTemplateFromAction(const FEdGraphSchemaAction & PaletteAction)
```

AST · строки 822–857

```
824 Объявляет — UK2Node const* TemplateNode = nullptr;
825 Объявляет — FName const ActionId = PaletteAction.GetTypeId();
826 Если (ActionId == FBlueprintActionMenuItem::StaticGetTypeId())
828   Объявляет — const FBlueprintActionMenuItem& NewNodeActionMenuItem = (const FBlueprintActionMenuItem&)PaletteAction;
829   Записывает в TemplateNode значение Cast<UK2Node>(NewNodeActionMenuItem.GetRawAction()->GetTemplateNode())
831 Иначе
831   Если (ActionId == FBlueprintDragDropMenuItem::StaticGetTypeId())
837   Иначе
837     Если (ActionId == FEdGraphSchemaAction_K2NewNode::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2AssignDelegate::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2AddComponent::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2AddCustomEvent::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2AddCallOnActor::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2TargetNode::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2Event::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2AddEvent::StaticGetTypeId() || ActionId == FEdGraphSchemaAction_K2InputAction::StaticGetTypeId())
847       Объявляет — const FEdGraphSchemaAction_K2NewNode& NewNodeAction = (const FEdGraphSchemaAction_K2NewNode&)PaletteAction;
848       Записывает в TemplateNode значение NewNodeAction.NodeTemplate
850     Иначе
850       Если (ActionId == FEdGraphSchemaAction_K2ViewNode::StaticGetTypeId())
852         Объявляет — const FEdGraphSchemaAction_K2ViewNode& FocusNodeAction = (const FEdGraphSchemaAction_K2ViewNode&)PaletteAction;
853         Записывает в TemplateNode значение FocusNodeAction.NodePtr
856 Возвращает TemplateNode
```

<a id="sym-1041967"></a>

## FLevelBlueprintAssetHandler::RetrieveBlueprint

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 21 · function

```
UBlueprint * FLevelBlueprintAssetHandler::RetrieveBlueprint(UObject * InObject) const
```

AST · строки 21–27

```
23 Объявляет — UWorld* World = CastChecked<UWorld>(InObject);
25 Объявляет — const bool bDontCreate = true;
26 Возвращает World->PersistentLevel ? World->PersistentLevel->GetLevelScriptBlueprint(bDontCreate) : nullptr
```

<a id="sym-1041968"></a>

## FLevelBlueprintAssetHandler::AssetContainsBlueprint

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 29 · function

```
bool FLevelBlueprintAssetHandler::AssetContainsBlueprint(const FAssetData & InAssetData) const
```

AST · строки 29–33

```
32 Возвращает InAssetData.TagsAndValues.Contains(FBlueprintTags::FindInBlueprintsData) || InAssetData.TagsAndValues.Contains(FBlueprintTags::UnversionedFindInBlueprintsData)
```

<a id="sym-1041969"></a>

## FBlueprintAssetTypeHandler::RetrieveBlueprint

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 39 · function

```
UBlueprint * FBlueprintAssetTypeHandler::RetrieveBlueprint(UObject * InObject) const
```

AST · строки 39–43

```
42 Возвращает CastChecked<UBlueprint>(InObject)
```

<a id="sym-1041970"></a>

## FBlueprintAssetTypeHandler::AssetContainsBlueprint

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 45 · function

```
bool FBlueprintAssetTypeHandler::AssetContainsBlueprint(const FAssetData & InAssetData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1041971"></a>

## FBlueprintAssetHandler::FBlueprintAssetHandler

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 51 · function

```
FBlueprintAssetHandler::FBlueprintAssetHandler()
```

AST · строки 51–56

```
54 Вызывает RegisterHandler<FLevelBlueprintAssetHandler>(UWorld::StaticClass()->GetClassPathName())
55 Вызывает RegisterHandler<FBlueprintAssetTypeHandler>(UBlueprint::StaticClass()->GetClassPathName())
```

<a id="sym-1041972"></a>

## FBlueprintAssetHandler::Get

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 58 · function

```
FBlueprintAssetHandler & FBlueprintAssetHandler::Get()
```

Границы Ctags · строки 58–62

```
60 Объявляет — static FBlueprintAssetHandler Singleton;
61 Возвращает Singleton
```

<a id="sym-1041973"></a>

## FBlueprintAssetHandler::RegisterHandler

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 64 · function

```
void FBlueprintAssetHandler::RegisterHandler(FTopLevelAssetPath EligibleClass,TUniquePtr<IBlueprintAssetHandler> && InHandler)
```

AST · строки 64–68

```
66 Вызывает ClassNames.Add(EligibleClass)
67 Вызывает Handlers.Add(MoveTemp(InHandler))
```

<a id="sym-1041974"></a>

## FBlueprintAssetHandler::FindHandler

Source/Editor/Kismet/Private/BlueprintAssetHandler.cpp, строка 70 · function

```
const IBlueprintAssetHandler * FBlueprintAssetHandler::FindHandler(const UClass * InClass) const
```

AST · строки 70–85

```
72 Объявляет — UClass* StopAtClass = UObject::StaticClass();
73 Цикл с условием — while (InClass && InClass != StopAtClass)
75   Объявляет — int32 Index = ClassNames.IndexOfByKey(InClass->GetClassPathName());
76   Если (Index != INDEX_NONE)
78     Возвращает Handlers[Index].Get()
81   Записывает в InClass значение InClass->GetSuperClass()
84 Возвращает nullptr
```

<a id="sym-1041975"></a>

## FBlueprintCompilationManagerImpl::FBlueprintCompilationManagerImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 174 · prototype

```
FBlueprintCompilationManagerImpl::FBlueprintCompilationManagerImpl()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042011)

<a id="sym-1041976"></a>

## FBlueprintCompilationManagerImpl::~FBlueprintCompilationManagerImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 175 · prototype

```
FBlueprintCompilationManagerImpl::~FBlueprintCompilationManagerImpl()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042012)

<a id="sym-1041977"></a>

## FBlueprintCompilationManagerImpl::AddReferencedObjects

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 178 · prototype

```
void FBlueprintCompilationManagerImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042013)

Комментарий исходника

```
FGCObject:
```

<a id="sym-1041978"></a>

## FBlueprintCompilationManagerImpl::GetReferencerName

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 179 · prototype

```
FString FBlueprintCompilationManagerImpl::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042014)

<a id="sym-1041979"></a>

## FBlueprintCompilationManagerImpl::RegisterCompilerExtension

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 181 · prototype

```
void FBlueprintCompilationManagerImpl::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,UBlueprintCompilerExtension * Extension)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042015)

<a id="sym-1041980"></a>

## FBlueprintCompilationManagerImpl::QueueForCompilation

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 183 · prototype

```
void FBlueprintCompilationManagerImpl::QueueForCompilation(const FBPCompileRequest & CompileJob)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042016)

<a id="sym-1041981"></a>

## FBlueprintCompilationManagerImpl::CompileSynchronouslyImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 184 · prototype

```
void FBlueprintCompilationManagerImpl::CompileSynchronouslyImpl(const FBPCompileRequest & Request)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042017)

<a id="sym-1041982"></a>

## FBlueprintCompilationManagerImpl::FlushCompilationQueueImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 185 · prototype

```
void FBlueprintCompilationManagerImpl::FlushCompilationQueueImpl(bool bSuppressBroadcastCompiled,TArray<UBlueprint * > * BlueprintsCompiled,TArray<UBlueprint * > * BlueprintsCompiledOrSkeletonCompiled,FUObjectSerializeContext * InLoadContext,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-1043.md#sym-1042017)

<a id="sym-1041983"></a>

## FBlueprintCompilationManagerImpl::FixupDelegateProperties

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 186 · prototype

```
void FBlueprintCompilationManagerImpl::FixupDelegateProperties(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042054)

<a id="sym-1041984"></a>

## FBlueprintCompilationManagerImpl::ProcessExtensions

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 187 · prototype

```
void FBlueprintCompilationManagerImpl::ProcessExtensions(const TArray<FCompilerData> & InCurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042056)

<a id="sym-1041985"></a>

## FBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 188 · prototype

```
void FBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl(bool bFindAndReplaceCDOReferences=false,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates=nullptr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042057)

<a id="sym-1041986"></a>

## FBlueprintCompilationManagerImpl::HasBlueprintsToCompile

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 189 · prototype

```
bool FBlueprintCompilationManagerImpl::HasBlueprintsToCompile() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042058)

<a id="sym-1041987"></a>

## FBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 190 · prototype

```
bool FBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady() const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042059)

<a id="sym-1041988"></a>

## FBlueprintCompilationManagerImpl::GetDefaultValue

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 191 · prototype

```
void FBlueprintCompilationManagerImpl::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString) const
```

[Разбор связанной реализации](symbols-1043.md#sym-1042060)

<a id="sym-1041989"></a>

## FBlueprintCompilationManagerImpl::VerifyNoQueuedRequests

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 192 · prototype

```
void FBlueprintCompilationManagerImpl::VerifyNoQueuedRequests(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042061)

<a id="sym-1041990"></a>

## FBlueprintCompilationManagerImpl::SaveConstructionHashes

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 193 · prototype

```
void FBlueprintCompilationManagerImpl::SaveConstructionHashes(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042062)

<a id="sym-1041991"></a>

## FBlueprintCompilationManagerImpl::EnsureArchetypesArePostLoaded

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 194 · prototype

```
void FBlueprintCompilationManagerImpl::EnsureArchetypesArePostLoaded()
```

[Разбор связанной реализации](symbols-1043.md#sym-1042063)

<a id="sym-1041992"></a>

## FBlueprintCompilationManagerImpl::DiscardFunctionEntryCaches

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 195 · prototype

```
void FBlueprintCompilationManagerImpl::DiscardFunctionEntryCaches(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042064)

<a id="sym-1041993"></a>

## FBlueprintCompilationManagerImpl::GatherArchetypesRequiringPostload

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 197 · prototype

```
void FBlueprintCompilationManagerImpl::GatherArchetypesRequiringPostload(TConstArrayView<FBPCompileRequest> FromRequests,TArray<UObject * > & OutArchetypesRequiringPostload)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042065)

<a id="sym-1041994"></a>

## FBlueprintCompilationManagerImpl::ReparentHierarchies

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 198 · prototype

```
void FBlueprintCompilationManagerImpl::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass,EReparentClassOptions Options)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042067)

<a id="sym-1041995"></a>

## FBlueprintCompilationManagerImpl::BuildDSOMap

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 199 · prototype

```
void FBlueprintCompilationManagerImpl::BuildDSOMap(UObject * OldObject,UObject * NewObject,const TMap<UClass *,UClass * > & InOldToNewClassMap,TMap<UObject *,UObject * > & OutOldToNewDSO)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042069)

<a id="sym-1041996"></a>

## FBlueprintCompilationManagerImpl::ReinstanceBatch

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 200 · prototype

```
void FBlueprintCompilationManagerImpl::ReinstanceBatch(TArray<FReinstancingJob> & Reinstancers,TMap<UClass *,UClass * > & InOutOldToNewClassMap,FUObjectSerializeContext * InLoadContext,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates=nullptr)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042071)

<a id="sym-1041997"></a>

## FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 201 · prototype

```
UClass * FBlueprintCompilationManagerImpl::FastGenerateSkeletonClass(UBlueprint * BP,FKismetCompilerContext & CompilerContext,bool bIsSkeletonOnly,TArray<FSkeletonFixupData> & OutSkeletonFixupData)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042083)

<a id="sym-1041998"></a>

## FBlueprintCompilationManagerImpl::IsQueuedForCompilation

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 202 · prototype

```
bool FBlueprintCompilationManagerImpl::IsQueuedForCompilation(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042088)

<a id="sym-1041999"></a>

## FBlueprintCompilationManagerImpl::ConformToParentAndInterfaces

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 203 · prototype

```
void FBlueprintCompilationManagerImpl::ConformToParentAndInterfaces(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042089)

<a id="sym-1042000"></a>

## FBlueprintCompilationManagerImpl::RelinkSkeleton

Source/Editor/Kismet/Private/BlueprintCompilationManager.cpp, строка 204 · prototype

```
void FBlueprintCompilationManagerImpl::RelinkSkeleton(UClass * SkeletonToRelink)
```

[Разбор связанной реализации](symbols-1043.md#sym-1042090)

