# Записи 671001–672000

[По модулям](README.md) · [Предыдущий том](symbols-0671.md) · [Следующий том](symbols-0673.md)

<a id="sym-671001"></a>

## USkinWeightsPaintTool::RegisterActions

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 993 · prototype

```
UE_API void USkinWeightsPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0671.md#sym-670313)

Комментарий исходника

```
UInteractiveTool overrides
```

<a id="sym-671002"></a>

## USkinWeightsPaintTool::ApplyStamp

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 995 · prototype

```
UE_API void USkinWeightsPaintTool::ApplyStamp(const FBrushStampData & Stamp)
```

[Разбор связанной реализации](symbols-0671.md#sym-670317)

<a id="sym-671003"></a>

## USkinWeightsPaintTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 996 · prototype

```
UE_API void USkinWeightsPaintTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0671.md#sym-670330)

<a id="sym-671004"></a>

## USkinWeightsPaintTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 997 · prototype

```
UE_API void USkinWeightsPaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0671.md#sym-670276)

<a id="sym-671005"></a>

## USkinWeightsPaintTool::OnLinearColorRampChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1000 · prototype

```
void USkinWeightsPaintTool::OnLinearColorRampChanged(TArray<FRichCurve * > ChangedCurves)
```

[Разбор связанной реализации](symbols-0671.md#sym-670277)

Комментарий исходника

```
Called when linear color ramp curves changed
```

<a id="sym-671006"></a>

## USkinWeightsPaintTool::CalculateBrushFalloff

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1003 · prototype

```
UE_API float USkinWeightsPaintTool::CalculateBrushFalloff(float Distance) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670309)

Комментарий исходника

```
stamp
```

<a id="sym-671007"></a>

## USkinWeightsPaintTool::CalculateVertexROI

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1004 · prototype

```
UE_API void USkinWeightsPaintTool::CalculateVertexROI(const FBrushStampData & InStamp,TArray<VertexIndex> & OutVertexIDs,TArray<float> & OutVertexFalloffs)
```

[Разбор связанной реализации](symbols-0671.md#sym-670301)

<a id="sym-671008"></a>

## USkinWeightsPaintTool::CalculateBrushStrengthToUse

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1008 · prototype

```
UE_API float USkinWeightsPaintTool::CalculateBrushStrengthToUse(EWeightEditOperation EditMode) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670318)

<a id="sym-671009"></a>

## USkinWeightsPaintTool::CreateWeightEditsForVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1023 · prototype

```
UE_API void USkinWeightsPaintTool::CreateWeightEditsForVertices(EWeightEditOperation EditOperation,const BoneIndex Bone,const TArray<int32> & VerticesToEdit,const TArray<float> & VertexFalloffs,const float InValue,SkinPaintTool::FMultiBoneWeightEdits & InOutWeightEdits)
```

Комментарий исходника

```
generating bone weight edits to be stored in a transaction
does not actually change the weight buffers
```

<a id="sym-671010"></a>

## USkinWeightsPaintTool::CreateWeightEditsToRelaxVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1033 · prototype

```
UE_API void USkinWeightsPaintTool::CreateWeightEditsToRelaxVertices(TArray<int32> VerticesToEdit,TArray<float> VertexFalloffs,const float Strength,const bool bUsePreChangeWeight,SkinPaintTool::FMultiBoneWeightEdits & InOutWeightEdits)
```

Комментарий исходника

```
Single smoothing pass. To iterate, pair each call with ApplyWeightEditsWithoutTransaction
so CurrentWeights advances before the next call. bUsePreChangeWeight=false reads
CurrentWeights for cross-call compounding; true reads the at-stroke-start snapshot.
```

<a id="sym-671011"></a>

## USkinWeightsPaintTool::InitializeOctrees

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1047 · prototype

```
UE_API void USkinWeightsPaintTool::InitializeOctrees()
```

[Разбор связанной реализации](symbols-0671.md#sym-670321)

<a id="sym-671012"></a>

## USkinWeightsPaintTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1052 · prototype

```
UE_API void USkinWeightsPaintTool::OnPropertyModified(UObject * ModifiedObject,FProperty * ModifiedProperty)
```

[Разбор связанной реализации](symbols-0671.md#sym-670409)

<a id="sym-671013"></a>

## USkinWeightsPaintTool::InitializeSmoothWeightsOperator

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1071 · prototype

```
UE_API void USkinWeightsPaintTool::InitializeSmoothWeightsOperator(const FDynamicMesh3 & RestPoseMesh)
```

[Разбор связанной реализации](symbols-0671.md#sym-670323)

<a id="sym-671014"></a>

## USkinWeightsPaintTool::UpdateVertexColorForAllVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1074 · prototype

```
UE_API void USkinWeightsPaintTool::UpdateVertexColorForAllVertices()
```

[Разбор связанной реализации](symbols-0671.md#sym-670305)

Комментарий исходника

```
vertex colors updated when switching current bone or initializing whole mesh
```

<a id="sym-671015"></a>

## USkinWeightsPaintTool::UpdateVertexColorForSubsetOfVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1077 · prototype

```
UE_API void USkinWeightsPaintTool::UpdateVertexColorForSubsetOfVertices()
```

[Разбор связанной реализации](symbols-0671.md#sym-670307)

Комментарий исходника

```
Per-tick gate for vertex-color refresh. OnTick consumes and Clear()s.
```

<a id="sym-671016"></a>

## USkinWeightsPaintTool::GetColorOfVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1079 · prototype

```
UE_API FVector4f USkinWeightsPaintTool::GetColorOfVertex(VertexIndex InVertexIndex,BoneIndex InBoneIndex) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670304)

<a id="sym-671017"></a>

## USkinWeightsPaintTool::UpdateCurrentBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1082 · prototype

```
UE_API void USkinWeightsPaintTool::UpdateCurrentBone(const FName & BoneName)
```

[Разбор связанной реализации](symbols-0671.md#sym-670326)

Комментарий исходника

```
which bone are we currently painting?
```

<a id="sym-671018"></a>

## USkinWeightsPaintTool::GetBoneIndexFromName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1083 · prototype

```
UE_API BoneIndex USkinWeightsPaintTool::GetBoneIndexFromName(const FName BoneName) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670327)

<a id="sym-671019"></a>

## USkinWeightsPaintTool::HasSelectedBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1084 · prototype

```
UE_API bool USkinWeightsPaintTool::HasSelectedBone() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670328)

<a id="sym-671020"></a>

## USkinWeightsPaintTool::HandleSkeletalMeshModified

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1091 · prototype

```
UE_API void USkinWeightsPaintTool::HandleSkeletalMeshModified(const TArray<FName> & InBoneNames,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0671.md#sym-670359)

Комментарий исходника

```
ISkeletalMeshEditingInterface
```

<a id="sym-671021"></a>

## USkinWeightsPaintTool::GetCustomSkeletonTreeWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1092 · prototype

```
UE_API TSharedPtr<SWidget> USkinWeightsPaintTool::GetCustomSkeletonTreeWidget(TSharedPtr<ISkeletalMeshEditorBinding> EditorBinding)
```

[Разбор связанной реализации](symbols-0671.md#sym-670360)

<a id="sym-671022"></a>

## USkinWeightsPaintTool::OnGetLockWidget

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1099 · prototype

```
UE_API TSharedRef<SWidget> USkinWeightsPaintTool::OnGetLockWidget(FName BoneName)
```

[Разбор связанной реализации](symbols-0671.md#sym-670363)

Комментарий исходника

```
skin weight locking
```

<a id="sym-671023"></a>

## USkinWeightsPaintTool::SetLockAllBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1100 · prototype

```
UE_API void USkinWeightsPaintTool::SetLockAllBones(bool bLock)
```

[Разбор связанной реализации](symbols-0671.md#sym-670367)

<a id="sym-671024"></a>

## USkinWeightsPaintTool::SetLockSelectedBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1101 · prototype

```
UE_API void USkinWeightsPaintTool::SetLockSelectedBones(bool bLock)
```

[Разбор связанной реализации](symbols-0671.md#sym-670368)

<a id="sym-671025"></a>

## USkinWeightsPaintTool::IsolateSelectedBones

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1102 · prototype

```
UE_API void USkinWeightsPaintTool::IsolateSelectedBones()
```

[Разбор связанной реализации](symbols-0671.md#sym-670369)

<a id="sym-671026"></a>

## USkinWeightsPaintTool::ToggleSelectedBonesLockState

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1103 · prototype

```
UE_API void USkinWeightsPaintTool::ToggleSelectedBonesLockState()
```

[Разбор связанной реализации](symbols-0671.md#sym-670370)

<a id="sym-671027"></a>

## USkinWeightsPaintTool::ToggleBypassLocks

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1104 · prototype

```
UE_API void USkinWeightsPaintTool::ToggleBypassLocks()
```

[Разбор связанной реализации](symbols-0671.md#sym-670371)

<a id="sym-671028"></a>

## USkinWeightsPaintTool::SetLockBone

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1105 · prototype

```
UE_API void USkinWeightsPaintTool::SetLockBone(BoneIndex InBoneIndex,bool bLock)
```

[Разбор связанной реализации](symbols-0671.md#sym-670372)

<a id="sym-671029"></a>

## USkinWeightsPaintTool::OnActiveSkinWeightProfileChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1118 · prototype

```
UE_API void USkinWeightsPaintTool::OnActiveSkinWeightProfileChanged()
```

[Разбор связанной реализации](symbols-0671.md#sym-670374)

Комментарий исходника

```
skin weight layer
```

<a id="sym-671030"></a>

## USkinWeightsPaintTool::OnNewSkinWeightProfileChanged

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1119 · prototype

```
UE_API void USkinWeightsPaintTool::OnNewSkinWeightProfileChanged()
```

[Разбор связанной реализации](symbols-0671.md#sym-670375)

<a id="sym-671031"></a>

## USkinWeightsPaintTool::IsProfileValid

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1120 · prototype

```
UE_API bool USkinWeightsPaintTool::IsProfileValid(const FName InProfileName)
```

[Разбор связанной реализации](symbols-0671.md#sym-670376)

<a id="sym-671032"></a>

## USkinWeightsPaintTool::FScopedSuspendIsolation::FScopedSuspendIsolation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1161 · prototype

```
USkinWeightsPaintTool::FScopedSuspendIsolation::FScopedSuspendIsolation(USkinWeightsPaintTool * InTool)
```

[Разбор связанной реализации](symbols-0671.md#sym-670377)

<a id="sym-671033"></a>

## USkinWeightsPaintTool::FScopedSuspendIsolation::~FScopedSuspendIsolation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1162 · prototype

```
USkinWeightsPaintTool::FScopedSuspendIsolation::~FScopedSuspendIsolation()
```

[Разбор связанной реализации](symbols-0671.md#sym-670378)

<a id="sym-671034"></a>

## USkinWeightsPaintTool::GetValidNewProfileName

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/SkeletalMesh/SkinWeightsPaintTool.h, строка 1168 · prototype

```
FName USkinWeightsPaintTool::GetValidNewProfileName(const FName & InProposedName) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670379)

<a id="sym-671035"></a>

## UToolMeshSelector::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 62 · prototype

```
UE_API void UToolMeshSelector::InitialSetup(UWorld * InWorld,UInteractiveTool * InParentTool,FEditorViewportClient * InViewportClient,TFunction<void ()> OnSelectionChangedFunc)
```

[Разбор связанной реализации](symbols-0671.md#sym-670410)

Комментарий исходника

```
must be called during the Setup of the parent tool
```

<a id="sym-671036"></a>

## UToolMeshSelector::InitialSetup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 63 · prototype

```
UE_API void UToolMeshSelector::InitialSetup(UWorld * InWorld,UInteractiveTool * InParentTool,TFunction<void ()> OnSelectionChangedFunc)
```

[Разбор связанной реализации](symbols-0671.md#sym-670411)

<a id="sym-671037"></a>

## UToolMeshSelector::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 67 · prototype

```
UE_API void UToolMeshSelector::SetMesh(UPreviewMesh * InMesh,const FTransform3d & InMeshTransform)
```

[Разбор связанной реализации](symbols-0671.md#sym-670412)

Комментарий исходника

```
must be called AFTER InitialSetup, and any time the mesh is changed
passing in a null preview mesh will disable the selector
```

<a id="sym-671038"></a>

## UToolMeshSelector::UpdateAfterMeshDeformation

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 71 · prototype

```
UE_API void UToolMeshSelector::UpdateAfterMeshDeformation()
```

[Разбор связанной реализации](symbols-0671.md#sym-670423)

<a id="sym-671039"></a>

## UToolMeshSelector::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 73 · prototype

```
UE_API void UToolMeshSelector::Shutdown()
```

[Разбор связанной реализации](symbols-0671.md#sym-670417)

<a id="sym-671040"></a>

## UToolMeshSelector::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 75 · prototype

```
UE_API void UToolMeshSelector::SetIsEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0671.md#sym-670418)

<a id="sym-671041"></a>

## UToolMeshSelector::SetComponentSelectionMode

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 76 · prototype

```
UE_API void UToolMeshSelector::SetComponentSelectionMode(EComponentSelectionMode InMode)
```

[Разбор связанной реализации](symbols-0671.md#sym-670421)

<a id="sym-671042"></a>

## UToolMeshSelector::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 77 · prototype

```
UE_API void UToolMeshSelector::SetTransform(const FTransform3d & InTargetTransform)
```

[Разбор связанной реализации](symbols-0671.md#sym-670422)

<a id="sym-671043"></a>

## UToolMeshSelector::SetSelectionTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 79 · prototype

```
UE_API void UToolMeshSelector::SetSelectionTool(EMeshSelectorTool InTool)
```

[Разбор связанной реализации](symbols-0671.md#sym-670419)

<a id="sym-671044"></a>

## UToolMeshSelector::GetSelectionTool

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 80 · prototype

```
UE_API EMeshSelectorTool UToolMeshSelector::GetSelectionTool() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670420)

<a id="sym-671045"></a>

## UToolMeshSelector::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 83 · prototype

```
UE_API void UToolMeshSelector::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670425)

Комментарий исходника

```
viewport
```

<a id="sym-671046"></a>

## UToolMeshSelector::Render

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 84 · prototype

```
UE_API void UToolMeshSelector::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0671.md#sym-670426)

<a id="sym-671047"></a>

## UToolMeshSelector::GetSelectedVertices

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 87 · prototype

```
UE_API const TArray<int32> & UToolMeshSelector::GetSelectedVertices()
```

[Разбор связанной реализации](symbols-0671.md#sym-670427)

Комментарий исходника

```
get a list of currently selected vertices (converting edges and faces to vertices)
```

<a id="sym-671048"></a>

## UToolMeshSelector::IsAnyComponentSelected

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 88 · prototype

```
UE_API bool UToolMeshSelector::IsAnyComponentSelected() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670429)

<a id="sym-671049"></a>

## UToolMeshSelector::GetSelectedTriangles

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 89 · prototype

```
UE_API void UToolMeshSelector::GetSelectedTriangles(TArray<int32> & OutTriangleIndices) const
```

[Разбор связанной реализации](symbols-0671.md#sym-670430)

<a id="sym-671050"></a>

## UToolMeshSelector::GrowSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 92 · prototype

```
UE_API void UToolMeshSelector::GrowSelection() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670433)

Комментарий исходника

```
edit selection
```

<a id="sym-671051"></a>

## UToolMeshSelector::ShrinkSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 93 · prototype

```
UE_API void UToolMeshSelector::ShrinkSelection() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670434)

<a id="sym-671052"></a>

## UToolMeshSelector::InvertSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 94 · prototype

```
UE_API void UToolMeshSelector::InvertSelection() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670435)

<a id="sym-671053"></a>

## UToolMeshSelector::FloodSelection

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 95 · prototype

```
UE_API void UToolMeshSelector::FloodSelection() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670436)

<a id="sym-671054"></a>

## UToolMeshSelector::SelectBorder

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 96 · prototype

```
UE_API void UToolMeshSelector::SelectBorder() const
```

[Разбор связанной реализации](symbols-0671.md#sym-670437)

<a id="sym-671055"></a>

## UToolMeshSelector::Tick

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 98 · prototype

```
UE_API void UToolMeshSelector::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0671.md#sym-670424)

<a id="sym-671056"></a>

## UToolMeshSelector::GetSelectionMechanic

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 101 · function

```
UPolygonSelectionMechanic * UToolMeshSelector::GetSelectionMechanic()
```

AST · строки 101–101

```
101 Возвращает PolygonSelectionMechanic
```

<a id="sym-671057"></a>

## UToolMeshSelectorSelectionMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 129 · prototype

```
UE_API void UToolMeshSelectorSelectionMechanic::Setup(UInteractiveTool * ParentToolIn)
```

[Разбор связанной реализации](symbols-0671.md#sym-670438)

<a id="sym-671058"></a>

## UToolMeshSelectorSelectionMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 130 · prototype

```
UE_API void UToolMeshSelectorSelectionMechanic::Shutdown()
```

[Разбор связанной реализации](symbols-0671.md#sym-670442)

<a id="sym-671059"></a>

## UToolMeshSelectorSelectionMechanic::SetPolygroupTopology

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 134 · prototype

```
UE_API void UToolMeshSelectorSelectionMechanic::SetPolygroupTopology(const UE::Geometry::FGroupTopology * InPolygroupTopology)
```

[Разбор связанной реализации](symbols-0671.md#sym-670446)

Комментарий исходника

```
Provide a polygroup topology for the shift+double-click edge-loop gesture. Pointer
is borrowed; the caller (UToolMeshSelector) owns the lifetime. Pass nullptr to disable.
```

<a id="sym-671060"></a>

## UToolMeshSelectorSelectionMechanic::ClearLastSingleClickedVertex

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 138 · prototype

```
UE_API void UToolMeshSelectorSelectionMechanic::ClearLastSingleClickedVertex()
```

[Разбор связанной реализации](symbols-0671.md#sym-670447)

Комментарий исходника

```
Drop the tracked seed used by the shift+double-click edge-loop gesture. Must be called
when the underlying mesh/topology changes so a stale vertex ID cannot be used as a seed.
```

<a id="sym-671061"></a>

## UToolMeshSelectorSelectionMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 142 · prototype

```
UE_API void UToolMeshSelectorSelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670445)

Комментарий исходника

```
Overridden to track recently single-click-selected corners, which seed the
shift+double-click edge-loop gesture deterministically.
```

<a id="sym-671062"></a>

## UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClickHit

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 145 · prototype

```
FInputRayHit UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClickHit(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670443)

<a id="sym-671063"></a>

## UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClicked

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/Public/ToolMeshSelector.h, строка 146 · prototype

```
void UToolMeshSelectorSelectionMechanic::OnEdgeLoopDoubleClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0671.md#sym-670444)

<a id="sym-671064"></a>

## UE::MeshDescription::InitializeAutoGeneratedAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/MeshDescriptionUtil.cpp, строка 13 · function

```
void UE::MeshDescription::InitializeAutoGeneratedAttributes(FMeshDescription & Mesh,const FMeshBuildSettings * BuildSettings)
```

Границы Ctags · строки 13–53

```
15 Вызывает check(BuildSettings)
17 Объявляет — bool bHasValidNormals = false;
18 Объявляет — bool bHasValidTangents = false;
19 Объявляет — FStaticMeshConstAttributes Attributes(Mesh);
20 Объявляет — TArrayView<const FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals().GetRawArray();
21 Объявляет — TArrayView<const FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents().GetRawArray();
22 Перебор — for (const FVertexInstanceID VertexInstanceID : Mesh.VertexInstances().GetElementIDs())
24   Обновляет bHasValidNormals операцией |= с (!VertexInstanceNormals[VertexInstanceID].IsNearlyZero() && !VertexInstanceNormals[VertexInstanceID].ContainsNaN())
25   Обновляет bHasValidTangents операцией |= с (!VertexInstanceTangents[VertexInstanceID].IsNearlyZero() && !VertexInstanceTangents[VertexInstanceID].ContainsNaN())
26   Если (bHasValidNormals && bHasValidTangents)
28     Выходит из ближайшего цикла или switch — break;
33 Если (!bHasValidNormals || !bHasValidTangents || BuildSettings->bRecomputeNormals || BuildSettings->bRecomputeTangents)
35   Объявляет — bool bRecomputeNormals = !bHasValidNormals || BuildSettings->bRecomputeNormals;
36   Объявляет — bool bRecomputeTangents = !bHasValidTangents || BuildSettings->bRecomputeTangents;
38   Если (!Attributes.GetTriangleNormals().IsValid() || !Attributes.GetTriangleTangents().IsValid())
41     Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(Mesh)
44   Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::BlendOverlappingNormals;
45   Обновляет ComputeNTBsOptions операцией |= с bRecomputeNormals ? EComputeNTBsFlags::Normals : EComputeNTBsFlags::None
46   Обновляет ComputeNTBsOptions операцией |= с bRecomputeTangents ? EComputeNTBsFlags::Tangents : EComputeNTBsFlags::None
47   Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bUseMikkTSpace ? EComputeNTBsFlags::UseMikkTSpace : EComputeNTBsFlags::None
48   Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bComputeWeightedNormals ? EComputeNTBsFlags::WeightedNTBs : EComputeNTBsFlags::None
49   Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bRemoveDegenerates ? EComputeNTBsFlags::IgnoreDegenerateTriangles : EComputeNTBsFlags::None
51   Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(Mesh, ComputeNTBsOptions)
```

<a id="sym-671065"></a>

## UE::MeshDescription::InitializeAutoGeneratedAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/MeshDescriptionUtil.cpp, строка 59 · function

```
void UE::MeshDescription::InitializeAutoGeneratedAttributes(FMeshDescription & Mesh,UStaticMesh * StaticMesh,int32 SourceLOD)
```

Границы Ctags · строки 59–70

```
61 Ветка препроцессора — #if WITH_EDITOR
62   Если (ensureMsgf(SourceLOD < StaticMesh->GetNumSourceModels(), TEXT("InitializeMeshDescription requested LOD index greater than num available in UStaticMesh")))
64     Объявляет — const FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(SourceLOD);
65     Вызывает InitializeAutoGeneratedAttributes(Mesh, &SourceModel.BuildSettings)
67   Ветка препроцессора — #else
68     Вызывает ensureMsgf(false, TEXT("InitializeMeshDescription requires Editor-only SourceModel field of UStaticMesh"))
```

<a id="sym-671066"></a>

## UE::MeshDescription::InitializeAutoGeneratedAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/MeshDescriptionUtil.cpp, строка 74 · function

```
void UE::MeshDescription::InitializeAutoGeneratedAttributes(FMeshDescription & Mesh,UActorComponent * StaticMeshComponent,int32 SourceLOD)
```

Границы Ctags · строки 74–88

```
76 Ветка препроцессора — #if WITH_EDITOR
77   Если (Cast<UStaticMeshComponent>(StaticMeshComponent) != nullptr)
79     Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMeshComponent>(StaticMeshComponent)->GetStaticMesh();
80     Если (ensure(StaticMesh != nullptr))
82       Вызывает InitializeAutoGeneratedAttributes(Mesh, StaticMesh, SourceLOD)
85   Ветка препроцессора — #else
```

<a id="sym-671067"></a>

## UE::MeshDescription::ConfigureBuildSettings

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/MeshDescriptionUtil.cpp, строка 92 · function

```
void UE::MeshDescription::ConfigureBuildSettings(UStaticMesh * StaticMesh,int32 SourceLOD,FStaticMeshBuildSettingChange NewSettings)
```

Границы Ctags · строки 92–118

```
94 Ветка препроцессора — #if WITH_EDITOR
95   Если (ensureMsgf(SourceLOD < StaticMesh->GetNumSourceModels(), TEXT("ConfigureBuildSettings requested LOD index greater than num available in UStaticMesh")))
97     Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(SourceLOD);
99     Если (NewSettings.AutoGeneratedNormals != EBuildSettingBoolChange::NoChange)
101       Записывает в SourceModel.BuildSettings.bRecomputeNormals значение (NewSettings.AutoGeneratedNormals == EBuildSettingBoolChange::Disable) ? false : true
104     Если (NewSettings.AutoGeneratedTangents != EBuildSettingBoolChange::NoChange)
106       Записывает в SourceModel.BuildSettings.bRecomputeTangents значение (NewSettings.AutoGeneratedTangents == EBuildSettingBoolChange::Disable) ? false : true
109     Если (NewSettings.UseMikkTSpaceTangents != EBuildSettingBoolChange::NoChange)
111       Записывает в SourceModel.BuildSettings.bUseMikkTSpace значение (NewSettings.UseMikkTSpaceTangents == EBuildSettingBoolChange::Disable) ? false : true
115   Ветка препроцессора — #else
```

<a id="sym-671068"></a>

## UE::AssetUtils::GetStaticMeshLODAssetMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/StaticMeshMaterialUtil.cpp, строка 13 · function

```
bool UE::AssetUtils::GetStaticMeshLODAssetMaterials(UStaticMesh * StaticMeshAsset,int32 LODIndex,FStaticMeshLODMaterialSetInfo & MaterialInfoOut)
```

Границы Ctags · строки 13–95

```
18 Если (!StaticMeshAsset)
20   Возвращает false
23 Ветка препроцессора — #if WITH_EDITOR
25   Если (StaticMeshAsset->IsSourceModelValid(LODIndex) == false)
27     Возвращает false
32   Объявляет — const FMeshDescription* SourceMesh = StaticMeshAsset->GetMeshDescription(LODIndex);
33   Объявляет — int32 NumSections = SourceMesh->PolygonGroups().Num();
36   Объявляет — TArray<FStaticMaterial> StaticMaterials = StaticMeshAsset->GetStaticMaterials();
37   Вызывает MaterialInfoOut.MaterialSlots.Reset()
38   Перебор — for (FStaticMaterial Mat : StaticMaterials)
40     Вызывает MaterialInfoOut.MaterialSlots.Add( FStaticMeshMaterialSlot{ Mat.MaterialInterface, Mat.MaterialSlotName } )
49   Объявляет — const FMeshSectionInfoMap& SectionInfoMap = StaticMeshAsset->GetSectionInfoMap();
50   Записывает в MaterialInfoOut.LODIndex значение LODIndex
51   Записывает в MaterialInfoOut.NumSections значение NumSections
53   Вызывает MaterialInfoOut.SectionSlotIndexes.SetNum(MaterialInfoOut.NumSections)
54   Вызывает MaterialInfoOut.SectionMaterials.SetNum(MaterialInfoOut.NumSections)
55   Цикл — for (int32 SectionIndex = 0; SectionIndex < MaterialInfoOut.NumSections; ++SectionIndex)
57     Записывает в MaterialInfoOut.SectionSlotIndexes[SectionIndex] значение -1
58     Записывает в MaterialInfoOut.SectionMaterials[SectionIndex] значение nullptr
60     Если (SectionInfoMap.IsValidSection(LODIndex, SectionIndex) == false)
63       Если ( StaticMaterials.IsValidIndex(SectionIndex) )
65         Записывает в MaterialInfoOut.SectionSlotIndexes[SectionIndex] значение SectionIndex
66         Записывает в MaterialInfoOut.SectionMaterials[SectionIndex] значение MaterialInfoOut.MaterialSlots[SectionIndex].Material
68       Иначе
70         Вызывает ensure(false)
73     Иначе
75       Объявляет — FMeshSectionInfo SectionInfo = SectionInfoMap.Get(LODIndex, SectionIndex);
76       Если ( StaticMaterials.IsValidIndex(SectionInfo.MaterialIndex) )
78         Записывает в MaterialInfoOut.SectionSlotIndexes[SectionIndex] значение SectionInfo.MaterialIndex
79         Записывает в MaterialInfoOut.SectionMaterials[SectionIndex] значение MaterialInfoOut.MaterialSlots[SectionInfo.MaterialIndex].Material
81       Иначе
83         Вызывает ensure(false)
88   Возвращает true
90   Ветка препроцессора — #else
92     Возвращает false
```

<a id="sym-671069"></a>

## UE::AssetUtils::GetStaticMeshLODMaterialListBySection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/StaticMeshMaterialUtil.cpp, строка 99 · function

```
bool UE::AssetUtils::GetStaticMeshLODMaterialListBySection(UStaticMesh * StaticMeshAsset,int32 LODIndex,TArray<UMaterialInterface * > & MaterialListOut,TArray<int32> & MaterialIndexOut,TArray<FName> & MaterialSlotNameOut)
```

Границы Ctags · строки 99–163

```
106 Ветка препроцессора — #if WITH_EDITOR
108   Если (StaticMeshAsset->IsMeshDescriptionValid(LODIndex) == false)
110     Возвращает false
114 Объявляет — FStaticMeshLODMaterialSetInfo MaterialSetInfo;
115 Если (GetStaticMeshLODAssetMaterials(StaticMeshAsset, LODIndex, MaterialSetInfo) == false)
117   Возвращает false
120 Ветка препроцессора — #if WITH_EDITOR
122   Объявляет — const FMeshDescription* SourceMesh = StaticMeshAsset->GetMeshDescription(LODIndex);
125   Объявляет — int32 NumPolygonGroups = SourceMesh->PolygonGroups().Num();
127   Вызывает MaterialListOut.Reset()
128   Вызывает MaterialIndexOut.Reset()
129   Цикл — for (int32 k = 0; k < NumPolygonGroups; ++k)
131     Объявляет — int32 UseSlotIndex = -1;
132     Если (k < MaterialSetInfo.SectionSlotIndexes.Num())
134       Записывает в UseSlotIndex значение MaterialSetInfo.SectionSlotIndexes[k]
136     Иначе
136       Если (MaterialSetInfo.SectionSlotIndexes.Num() > 0)
138         Записывает в UseSlotIndex значение 0
141     Если (UseSlotIndex >= 0)
143       Вызывает MaterialIndexOut.Add(UseSlotIndex)
144       Вызывает MaterialListOut.Add(MaterialSetInfo.MaterialSlots[UseSlotIndex].Material)
145       Вызывает MaterialSlotNameOut.Add(MaterialSetInfo.MaterialSlots[UseSlotIndex].SlotName)
147     Иначе
149       Вызывает MaterialIndexOut.Add(-1)
150       Вызывает MaterialListOut.Add(nullptr)
151       Вызывает MaterialSlotNameOut.Add(NAME_None)
155   Возвращает true
157   Ветка препроцессора — #else
159     Возвращает false
```

<a id="sym-671070"></a>

## UE::AssetUtils::GenerateNewMaterialSlotName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/StaticMeshMaterialUtil.cpp, строка 167 · function

```
FName UE::AssetUtils::GenerateNewMaterialSlotName(const TArray<FStaticMaterial> & ExistingMaterials,UMaterialInterface * SlotMaterial,int32 NewSlotIndex)
```

Границы Ctags · строки 167–206

```
172 Объявляет — FString MaterialName = (SlotMaterial) ? SlotMaterial->GetName() : TEXT("Material");
173 Объявляет — FName BaseName(MaterialName);
175 Объявляет — bool bFound = false;
176 Перебор — for (const FStaticMaterial& Mat : ExistingMaterials)
178   Если (Mat.MaterialSlotName == BaseName || Mat.ImportedMaterialSlotName == BaseName)
180     Записывает в bFound значение true
181     Выходит из ближайшего цикла или switch — break;
184 Если (bFound == false && SlotMaterial != nullptr)
186   Возвращает BaseName
189 Записывает в bFound значение true
190 Цикл с условием — while (bFound)
192   Записывает в bFound значение false
194   Записывает в BaseName значение FName(FString::Printf(TEXT("%s_%d"), *MaterialName, NewSlotIndex++))
195   Перебор — for (const FStaticMaterial& Mat : ExistingMaterials)
197     Если (Mat.MaterialSlotName == BaseName || Mat.ImportedMaterialSlotName == BaseName)
199       Записывает в bFound значение true
200       Выходит из ближайшего цикла или switch — break;
205 Возвращает BaseName
```

<a id="sym-671071"></a>

## FTexture2DBuilder::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 10 · function

```
bool FTexture2DBuilder::Initialize(ETextureType BuildTypeIn,FImageDimensions DimensionsIn)
```

AST · строки 10–16

```
13 Объявляет — EPixelFormat UsePixelFormat = (BuildTypeIn == ETextureType::EmissiveHDR) ? PF_FloatRGBA : PF_B8G8R8A8;
14 Объявляет — UTexture2D* TransientTexture = UTexture2D::CreateTransient((int32)DimensionsIn.GetWidth(), (int32)DimensionsIn.GetHeight(), UsePixelFormat);
15 Возвращает InitializeInternal(BuildTypeIn, DimensionsIn, TransientTexture)
```

<a id="sym-671072"></a>

## FTexture2DBuilder::InitializeAndReplaceExistingTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 19 · function

```
bool FTexture2DBuilder::InitializeAndReplaceExistingTexture(UTexture2D * ExistingTexture,ETextureType BuildTypeIn,FImageDimensions DimensionsIn)
```

AST · строки 19–56

```
24 Объявляет — EPixelFormat InFormat = (BuildTypeIn == ETextureType::EmissiveHDR) ? PF_FloatRGBA : PF_B8G8R8A8;
26 Объявляет — int32 InSizeX = (int32)DimensionsIn.GetWidth(), InSizeY = (int32)DimensionsIn.GetHeight();
28 Если (ensureMsgf(InSizeX > 0 && InSizeY > 0 && (InSizeX % GPixelFormats[InFormat].BlockSizeX) == 0 && (InSizeY % GPixelFormats[InFormat].BlockSizeY) == 0, TEXT("Invalid size and/or pixel format for new texture")))
32   Объявляет — UTexture2D* NewTexture = NewObject<UTexture2D>( ExistingTexture->GetOuter(), ExistingTexture->GetFName(), ExistingTexture->GetFlags() );
38   Вызывает NewTexture->SetPlatformData(new FTexturePlatformData())
39   Записывает в NewTexture->GetPlatformData()->SizeX значение InSizeX
40   Записывает в NewTexture->GetPlatformData()->SizeY значение InSizeY
41   Записывает в NewTexture->GetPlatformData()->PixelFormat значение InFormat
44   Объявляет — int32 NumBlocksX = InSizeX / GPixelFormats[InFormat].BlockSizeX;
45   Объявляет — int32 NumBlocksY = InSizeY / GPixelFormats[InFormat].BlockSizeY;
46   Объявляет — FTexture2DMipMap* Mip = new FTexture2DMipMap(InSizeX, InSizeY);
47   Вызывает NewTexture->GetPlatformData()->Mips.Add(Mip)
48   Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
49   Вызывает Mip->BulkData.Realloc(NumBlocksX * NumBlocksY * GPixelFormats[InFormat].BlockBytes)
50   Вызывает Mip->BulkData.Unlock()
52   Возвращает InitializeInternal(BuildTypeIn, DimensionsIn, NewTexture)
55 Возвращает false
```

<a id="sym-671073"></a>

## FTexture2DBuilder::InitializeAndReplaceExistingTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 59 · function

```
bool FTexture2DBuilder::InitializeAndReplaceExistingTexture(UTexture2D * ExistingTexture,UTexture2D * SourceTexture)
```

AST · строки 59–124

```
61 Если (!ExistingTexture || !SourceTexture)
63   Возвращает false
67 Объявляет — const EPixelFormat InFormat = SourceTexture->GetPixelFormat();
69 Объявляет — int32 InSizeX = SourceTexture->GetSizeX();
70 Объявляет — int32 InSizeY = SourceTexture->GetSizeY();
72 Если (ensureMsgf(InSizeX > 0 && InSizeY > 0 && (InSizeX % GPixelFormats[InFormat].BlockSizeX) == 0 && (InSizeY % GPixelFormats[InFormat].BlockSizeY) == 0, TEXT("Invalid size and/or pixel format for new texture")))
76   Объявляет — UTexture2D* NewTexture = NewObject<UTexture2D>( ExistingTexture->GetOuter(), ExistingTexture->GetFName(), ExistingTexture->GetFlags() );
82   Вызывает NewTexture->SetPlatformData(new FTexturePlatformData())
83   Записывает в NewTexture->GetPlatformData()->SizeX значение InSizeX
84   Записывает в NewTexture->GetPlatformData()->SizeY значение InSizeY
85   Записывает в NewTexture->GetPlatformData()->PixelFormat значение InFormat
88   Объявляет — const int32 NumBlocksX = InSizeX / GPixelFormats[InFormat].BlockSizeX;
89   Объявляет — const int32 NumBlocksY = InSizeY / GPixelFormats[InFormat].BlockSizeY;
90   Объявляет — FTexture2DMipMap* Mip = new FTexture2DMipMap(InSizeX, InSizeY);
91   Вызывает NewTexture->GetPlatformData()->Mips.Add(Mip)
92   Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
93   Вызывает Mip->BulkData.Realloc(NumBlocksX * NumBlocksY * GPixelFormats[InFormat].BlockBytes)
94   Вызывает Mip->BulkData.Unlock()
97   Записывает в NewTexture->SRGB значение SourceTexture->SRGB
98   Записывает в NewTexture->CompressionSettings значение SourceTexture->CompressionSettings
99   Записывает в NewTexture->LODGroup значение SourceTexture->LODGroup
100   Ветка препроцессора — #if WITH_EDITOR
101     Записывает в NewTexture->MipGenSettings значение SourceTexture->MipGenSettings
103   Вызывает NewTexture->UpdateResource()
105   Записывает в BuildType значение ETextureType::Color
106   Записывает в Dimensions значение FImageDimensions(InSizeX, InSizeY)
107   Записывает в RawTexture2D значение NewTexture
108   Записывает в CurrentPixelFormat значение InFormat
111   Если (LockForEditing() == false)
113     Возвращает false
116   Если (IsEditable())
118     Вызывает Clear()
120   Возвращает true
123 Возвращает false
```

<a id="sym-671074"></a>

## FTexture2DBuilder::InitializeInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 127 · function

```
bool FTexture2DBuilder::InitializeInternal(ETextureType BuildTypeIn,FImageDimensions DimensionsIn,UTexture2D * CreatedTextureIn)
```

AST · строки 127–176

```
129 Вызывает check(DimensionsIn.IsSquare())
130 Записывает в BuildType значение BuildTypeIn
131 Записывает в Dimensions значение DimensionsIn
133 Записывает в RawTexture2D значение CreatedTextureIn
134 Если (RawTexture2D == nullptr)
136   Возвращает false
138 Записывает в CurrentPixelFormat значение CreatedTextureIn->GetPixelFormat()
140 Если (BuildType == ETextureType::ColorLinear || BuildType == ETextureType::Roughness || BuildType == ETextureType::Metallic || BuildType == ETextureType::Specular || BuildType == ETextureType::AmbientOcclusion)
146   Записывает в RawTexture2D->SRGB значение false
147   Вызывает RawTexture2D->UpdateResource()
149 Иначе
149   Если (BuildType == ETextureType::EmissiveHDR)
151     Записывает в RawTexture2D->SRGB значение false
152     Записывает в RawTexture2D->CompressionSettings значение TC_HDR
153     Вызывает RawTexture2D->UpdateResource()
155   Иначе
155     Если (BuildType == ETextureType::NormalMap)
157       Записывает в RawTexture2D->CompressionSettings значение TC_Normalmap
158       Записывает в RawTexture2D->SRGB значение false
159       Записывает в RawTexture2D->LODGroup значение TEXTUREGROUP_WorldNormalMap
161       Вызывает RawTexture2D->UpdateResource()
165 Если (LockForEditing() == false)
167   Возвращает false
170 Если (IsEditable())
172   Вызывает Clear()
175 Возвращает true
```

<a id="sym-671075"></a>

## FTexture2DBuilder::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 179 · function

```
bool FTexture2DBuilder::Initialize(UTexture2D * ExistingTexture,ETextureType BuildTypeIn,bool bLockForEditing)
```

AST · строки 179–206

```
181 Если (!ensure(ExistingTexture != nullptr))
181   Возвращает false
182 Объявляет — const FTexturePlatformData* TexPlatformData = ExistingTexture->GetPlatformData();
183 Если (!ensure(TexPlatformData != nullptr))
183   Возвращает false
184 Если (!ensure(TexPlatformData->Mips.Num() > 0))
184   Возвращает false
186 Объявляет — EPixelFormat UsePixelFormat = (BuildTypeIn == ETextureType::EmissiveHDR) ? PF_FloatRGBA : PF_B8G8R8A8;
187 Если (!ensure(TexPlatformData->PixelFormat == UsePixelFormat))
189   Возвращает false
191 Записывает в CurrentPixelFormat значение UsePixelFormat
193 Объявляет — int32 Width = TexPlatformData->Mips[0].SizeX;
194 Объявляет — int32 Height = TexPlatformData->Mips[0].SizeY;
195 Записывает в Dimensions значение FImageDimensions(Width, Height)
196 Записывает в BuildType значение BuildTypeIn
197 Записывает в RawTexture2D значение ExistingTexture
200 Если (bLockForEditing && LockForEditing() == false)
202   Возвращает false
205 Возвращает true
```

<a id="sym-671076"></a>

## FTexture2DBuilder::LockForEditing

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 210 · function

```
bool FTexture2DBuilder::LockForEditing()
```

AST · строки 210–235

```
212 Если (!ensure(RawTexture2D != nullptr && CurrentMipData == nullptr && CurrentMipDataFloat16 == nullptr))
214   Возвращает false
217 Если (IsByteTexture())
219   Если (RawTexture2D && CurrentMipData == nullptr)
221     Записывает в CurrentMipData значение reinterpret_cast<FColor*>(RawTexture2D->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE))
222     Вызывает ensure(CurrentMipData)
225 Иначе
227   Если (RawTexture2D && CurrentMipDataFloat16 == nullptr)
229     Записывает в CurrentMipDataFloat16 значение reinterpret_cast<FFloat16Color*>(RawTexture2D->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE))
230     Вызывает ensure(CurrentMipDataFloat16)
234 Возвращает IsEditable()
```

<a id="sym-671077"></a>

## FTexture2DBuilder::Commit

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 238 · function

```
void FTexture2DBuilder::Commit(bool bUpdateSourceData)
```

AST · строки 238–253

```
240 Если (ensure(RawTexture2D != nullptr && IsEditable()))
242   Если (bUpdateSourceData)
244     Вызывает UpdateSourceData()
247   Вызывает RawTexture2D->GetPlatformData()->Mips[0].BulkData.Unlock()
248   Вызывает RawTexture2D->UpdateResource()
250   Записывает в CurrentMipData значение nullptr
251   Записывает в CurrentMipDataFloat16 значение nullptr
```

<a id="sym-671078"></a>

## FTexture2DBuilder::UpdateSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 255 · function

```
void FTexture2DBuilder::UpdateSourceData()
```

AST · строки 255–286

```
258 Ветка препроцессора — #if WITH_EDITOR
259   Вызывает check(RawTexture2D)
261   Объявляет — bool bIsEditable = IsEditable();
263   Если (IsByteTexture())
265     Объявляет — const FColor* SourceMipData = (bIsEditable) ? CurrentMipData : reinterpret_cast<const FColor*>(RawTexture2D->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_ONLY));
267     Вызывает RawTexture2D->Source.Init2DWithMipChain(Dimensions.GetWidth(), Dimensions.GetHeight(), TSF_BGRA8)
268     Объявляет — uint8* DestData = RawTexture2D->Source.LockMip(0);
269     Вызывает FMemory::Memcpy(DestData, SourceMipData, Dimensions.GetWidth() * Dimensions.GetHeight() * 4 * sizeof(uint8))
271   Иначе
273     Объявляет — const FFloat16Color* SourceMipData = (bIsEditable) ? CurrentMipDataFloat16 : reinterpret_cast<const FFloat16Color*>(RawTexture2D->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_ONLY));
275     Вызывает RawTexture2D->Source.Init2DWithMipChain(Dimensions.GetWidth(), Dimensions.GetHeight(), TSF_RGBA16F)
276     Объявляет — uint8* DestData = RawTexture2D->Source.LockMip(0);
277     Вызывает FMemory::Memcpy((void*)DestData, (void*)SourceMipData, Dimensions.GetWidth() * Dimensions.GetHeight() * sizeof(FFloat16Color))
280   Вызывает RawTexture2D->Source.UnlockMip(0)
281   Если (bIsEditable == false)
283     Вызывает RawTexture2D->GetPlatformData()->Mips[0].BulkData.Unlock()
```

<a id="sym-671079"></a>

## FTexture2DBuilder::Cancel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 288 · function

```
void FTexture2DBuilder::Cancel()
```

AST · строки 288–297

```
290 Объявляет — bool bIsEditable = IsEditable();
291 Если (bIsEditable)
293   Вызывает RawTexture2D->GetPlatformData()->Mips[0].BulkData.Unlock()
294   Записывает в CurrentMipData значение nullptr
295   Записывает в CurrentMipDataFloat16 значение nullptr
```

<a id="sym-671080"></a>

## FTexture2DBuilder::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 300 · function

```
void FTexture2DBuilder::Clear()
```

AST · строки 300–310

```
302 Если (IsByteTexture())
304   Вызывает Clear(GetClearColor())
306 Иначе
308   Вызывает Clear(GetClearColorFloat16())
```

<a id="sym-671081"></a>

## FTexture2DBuilder::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 313 · function

```
void FTexture2DBuilder::Clear(const FColor & ClearColor)
```

AST · строки 313–323

```
315 Если (ensure(IsEditable() && IsByteTexture()))
317   Объявляет — int64 Num = Dimensions.Num();
318   Цикл — for (int64 k = 0; k < Num; ++k)
320     Записывает в CurrentMipData[k] значение ClearColor
```

<a id="sym-671082"></a>

## FTexture2DBuilder::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 328 · function

```
void FTexture2DBuilder::Clear(const FFloat16Color & ClearColor)
```

AST · строки 328–338

```
330 Если (ensure(IsEditable() && IsFloat16Texture()))
332   Объявляет — int64 Num = Dimensions.Num();
333   Цикл — for (int64 k = 0; k < Num; ++k)
335     Записывает в CurrentMipDataFloat16[k] значение ClearColor
```

<a id="sym-671083"></a>

## FTexture2DBuilder::Copy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 341 · function

```
bool FTexture2DBuilder::Copy(const TImageBuilder<FVector3f> & SourceImage,const bool bConvertToSRGB)
```

AST · строки 341–368

```
343 Если (ensure(SourceImage.GetDimensions() == Dimensions) == false)
345   Возвращает false
347 Если (IsFloat16Texture() && bConvertToSRGB)
349   Вызывает ensure(false)
352 Объявляет — int64 Num = Dimensions.Num();
353 Цикл — for (int64 i = 0; i < Num; ++i)
355   Объявляет — FVector3f Pixel = SourceImage.GetPixel(i);
356   Если (IsByteTexture())
358     Объявляет — FColor Texel = ToLinearColor(Pixel).ToFColor(bConvertToSRGB);
359     Вызывает SetTexel(i, Texel)
361   Иначе
363     Объявляет — FFloat16Color Texel(ToLinearColor(Pixel));
364     Вызывает SetTexel(i, Texel)
367 Возвращает true
```

<a id="sym-671084"></a>

## FTexture2DBuilder::Copy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 371 · function

```
bool FTexture2DBuilder::Copy(const TImageBuilder<FVector4f> & SourceImage,const bool bConvertToSRGB)
```

AST · строки 371–398

```
373 Если (ensure(SourceImage.GetDimensions() == Dimensions) == false)
375   Возвращает false
377 Если (IsFloat16Texture() && bConvertToSRGB)
379   Вызывает ensure(false)
382 Объявляет — int64 Num = Dimensions.Num();
383 Цикл — for (int64 i = 0; i < Num; ++i)
385   Объявляет — FVector4f Pixel = SourceImage.GetPixel(i);
386   Если (IsByteTexture())
388     Объявляет — FColor Texel = ToLinearColor(Pixel).ToFColor(bConvertToSRGB);
389     Вызывает SetTexel(i, Texel)
391   Иначе
393     Объявляет — FFloat16Color Texel(ToLinearColor(Pixel));
394     Вызывает SetTexel(i, Texel)
397 Возвращает true
```

<a id="sym-671085"></a>

## FTexture2DBuilder::CopyImageToSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 401 · function

```
bool FTexture2DBuilder::CopyImageToSourceData(const TImageBuilder<FVector4f> & SourceImage,const ETextureSourceFormat SourceDataFormat,const bool bConvertToSRGB)
```

AST · строки 401–453

```
404 Ветка препроцессора — #if WITH_EDITOR
405   Если (!ensure(RawTexture2D))
407     Возвращает false
410   Если (ensure(SourceImage.GetDimensions() == Dimensions) == false)
412     Возвращает false
416   Если (!ensure(SourceDataFormat == TSF_BGRA8 || SourceDataFormat == TSF_RGBA16F))
418     Возвращает false
421   Если (SourceDataFormat == TSF_RGBA16F && bConvertToSRGB)
423     Вызывает ensure(false)
426   Вызывает RawTexture2D->Source.Init2DWithMipChain(Dimensions.GetWidth(), Dimensions.GetHeight(), SourceDataFormat)
428   Объявляет — const int64 Num = Dimensions.Num();
429   Если (SourceDataFormat == TSF_BGRA8)
431     Объявляет — FColor* DestData = reinterpret_cast<FColor*>(RawTexture2D->Source.LockMip(0));
432     Цикл — for (int64 i = 0; i < Num; ++i)
434       Объявляет — FVector4f Pixel = SourceImage.GetPixel(i);
435       Объявляет — const FColor Texel = ToLinearColor(Pixel).ToFColor(bConvertToSRGB);
436       Записывает в DestData[i] значение Texel
439   Иначе
439     Если (SourceDataFormat == TSF_RGBA16F)
441       Объявляет — FFloat16Color* DestData = reinterpret_cast<FFloat16Color*>(RawTexture2D->Source.LockMip(0));
442       Цикл — for (int64 i = 0; i < Num; ++i)
444         Объявляет — FVector4f Pixel = SourceImage.GetPixel(i);
445         Объявляет — const FFloat16Color Texel(ToLinearColor(Pixel));
446         Записывает в DestData[i] значение Texel
450   Вызывает RawTexture2D->Source.UnlockMip(0)
452 Возвращает false
```

<a id="sym-671086"></a>

## FTexture2DBuilder::CopyTo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 457 · function

```
bool FTexture2DBuilder::CopyTo(TImageBuilder<FVector4f> & DestImage) const
```

AST · строки 457–480

```
459 Если (ensure(DestImage.GetDimensions() == Dimensions) == false)
461   Возвращает false
463 Объявляет — int64 Num = Dimensions.Num();
464 Цикл — for (int64 i = 0; i < Num; ++i)
466   Если (IsByteTexture())
468     Объявляет — FColor ByteColor = GetTexel(i);
469     Объявляет — FLinearColor FloatColor(ByteColor);
470     Вызывает DestImage.SetPixel(i, ToVector4<float>(FloatColor))
472   Иначе
474     Объявляет — FFloat16Color Float16Color = GetTexelFloat16(i);
475     Объявляет — FLinearColor FloatColor = Float16Color.GetFloats();
476     Вызывает DestImage.SetPixel(i, ToVector4<float>(FloatColor))
479 Возвращает true
```

<a id="sym-671087"></a>

## FTexture2DBuilder::CopyPlatformDataToSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 483 · function

```
bool FTexture2DBuilder::CopyPlatformDataToSourceData(UTexture2D * Texture,ETextureType TextureType)
```

AST · строки 483–492

```
485 Объявляет — FTexture2DBuilder Builder;
486 Объявляет — bool bOK = Builder.Initialize(Texture, TextureType, false);
487 Если (bOK)
489   Вызывает Builder.UpdateSourceData()
491 Возвращает bOK
```

<a id="sym-671088"></a>

## FTexture2DBuilder::GetClearColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 496 · function

```
const FColor & FTexture2DBuilder::GetClearColor() const
```

Границы Ctags · строки 496–523

```
498 Объявляет — static const FColor DefaultColor = FColor::Black;
499 Объявляет — static const FColor DefaultRoughness(128, 128, 128);
500 Объявляет — static const FColor DefaultSpecular(100, 100, 100);
501 Объявляет — static const FColor DefaultMetallic(16, 16, 16);
502 Объявляет — static const FColor DefaultNormalColor(128, 128, 255);
503 Объявляет — static const FColor DefaultAOColor = FColor::White;
505 Выбор ветви — switch (BuildType)
507   Ветка default
508   Ветка ETextureType::Color
509   Ветка ETextureType::ColorLinear
510   Ветка ETextureType::EmissiveHDR
511     Возвращает DefaultColor
512   Ветка ETextureType::Roughness
513     Возвращает DefaultRoughness
514   Ветка ETextureType::Metallic
515     Возвращает DefaultMetallic
516   Ветка ETextureType::Specular
517     Возвращает DefaultSpecular
518   Ветка ETextureType::NormalMap
519     Возвращает DefaultNormalColor
520   Ветка ETextureType::AmbientOcclusion
521     Возвращает DefaultAOColor
```

<a id="sym-671089"></a>

## FTexture2DBuilder::GetClearColorFloat16

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DBuilder.cpp, строка 529 · function

```
FFloat16Color FTexture2DBuilder::GetClearColorFloat16() const
```

AST · строки 529–555

```
531 Объявляет — static const FLinearColor DefaultColor(0.0f, 0.0f, 0.0f);
532 Объявляет — static const FLinearColor DefaultRoughness(0.5f, 0.5f, 0.5f);
533 Объявляет — static const FLinearColor DefaultSpecular(0.4f, 0.4f, 0.4f);
534 Объявляет — static const FLinearColor DefaultMetallic(0.05f, 0.05f, 0.05f);
535 Объявляет — static const FLinearColor DefaultNormalColor(0.5f, 0.5f, 0.5f);
536 Объявляет — static const FLinearColor DefaultAOColor(1.0f, 1.0f, 1.0f);
537 Выбор ветви — switch (BuildType)
539   Ветка default
540   Ветка ETextureType::Color
541   Ветка ETextureType::ColorLinear
542   Ветка ETextureType::EmissiveHDR
543     Возвращает FFloat16Color(DefaultColor)
544   Ветка ETextureType::Roughness
545     Возвращает FFloat16Color(DefaultRoughness)
546   Ветка ETextureType::Metallic
547     Возвращает FFloat16Color(DefaultMetallic)
548   Ветка ETextureType::Specular
549     Возвращает FFloat16Color(DefaultSpecular)
550   Ветка ETextureType::NormalMap
551     Возвращает FFloat16Color(DefaultNormalColor)
552   Ветка ETextureType::AmbientOcclusion
553     Возвращает FFloat16Color(DefaultAOColor)
```

<a id="sym-671090"></a>

## ReadTexture_PlatformData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 16 · function

```
bool ReadTexture_PlatformData(UTexture2D * TextureMap,TImageBuilder<FVector4f> & DestImage)
```

AST · строки 16–94

```
28 Если (TextureMap->GetPlatformData() == nullptr)
30   Возвращает false
33 Объявляет — const int32 Width = TextureMap->GetPlatformData()->Mips[0].SizeX;
34 Объявляет — const int32 Height = TextureMap->GetPlatformData()->Mips[0].SizeY;
35 Объявляет — const FImageDimensions Dimensions = FImageDimensions(Width, Height);
36 Вызывает DestImage.SetDimensions(Dimensions)
37 Объявляет — const int64 Num = Dimensions.Num();
40 Объявляет — const TextureCompressionSettings InitialCompressionSettings = TextureMap->CompressionSettings;
46 Ветка препроцессора — #if WITH_EDITOR
47   Объявляет — const TextureMipGenSettings InitialMipGenSettings = TextureMap->MipGenSettings;
48   Объявляет — bool bNeedToRevertTextureChanges = false;
49   Если (InitialMipGenSettings != TextureMipGenSettings::TMGS_NoMipmaps || InitialCompressionSettings != TextureCompressionSettings::TC_VectorDisplacementmap)
51     Если (!TextureMap->Source.IsValid())
53       Возвращает false
56     Записывает в TextureMap->CompressionSettings значение TextureCompressionSettings::TC_VectorDisplacementmap
57     Записывает в TextureMap->MipGenSettings значение TextureMipGenSettings::TMGS_NoMipmaps
58     Вызывает TextureMap->UpdateResource()
59     Записывает в bNeedToRevertTextureChanges значение true
61   Ветка препроцессора — #else
62     Если (InitialCompressionSettings != TC_VectorDisplacementmap)
64       Возвращает false
69 Объявляет — const FColor* FormattedImageData = reinterpret_cast<const FColor*>(TextureMap->GetPlatformData()->Mips[0].BulkData.LockReadOnly());
72 Цикл — for (int64 i = 0; i < Num; ++i)
74   Объявляет — FColor ByteColor = FormattedImageData[i];
75   Объявляет — FLinearColor FloatColor = (TextureMap->SRGB) ? FLinearColor::FromSRGBColor(ByteColor) : ByteColor.ReinterpretAsLinear();
78   Вызывает DestImage.SetPixel(i, ToVector4<float>(FloatColor))
81 Вызывает TextureMap->GetPlatformData()->Mips[0].BulkData.Unlock()
83 Ветка препроцессора — #if WITH_EDITOR
85   Если (bNeedToRevertTextureChanges)
87     Записывает в TextureMap->CompressionSettings значение InitialCompressionSettings
88     Записывает в TextureMap->MipGenSettings значение InitialMipGenSettings
89     Вызывает TextureMap->UpdateResource()
93 Возвращает true
```

<a id="sym-671091"></a>

## ReadTexture_SourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 98 · function

```
bool ReadTexture_SourceData(UTexture2D * TextureMap,TImageBuilder<FVector4f> & DestImage)
```

AST · строки 98–274

```
102 Если ( ! TextureMap->Source.IsValid() )
104   Возвращает false
109 Если (false)
111   Объявляет — const FTextureSource& TextureSource = TextureMap->Source;
112   Объявляет — const int32 Width = TextureSource.GetSizeX();
113   Объявляет — const int32 Height = TextureSource.GetSizeY();
115   Объявляет — FImage Image;
116   Вызывает verify( FImageUtils::GetTexture2DSourceImage(TextureMap, Image) )
118   Объявляет — FImage LinearImage;
119   Вызывает Image.Linearize(LinearImage)
121   Если (ensure(Width == LinearImage.SizeX) && ensure(Height == LinearImage.SizeY))
123     Объявляет — const FImageDimensions Dimensions = FImageDimensions(Width, Height);
124     Вызывает DestImage.SetDimensions(Dimensions)
126     Объявляет — TArrayView64<FLinearColor> ImageData = Image.AsRGBA32F();
127     Цикл — for (int64 LinearIndex = 0; LinearIndex < Dimensions.Num(); ++LinearIndex)
129       Вызывает DestImage.SetPixel(Dimensions.GetCoords(LinearIndex), ToVector4<float>(ImageData[LinearIndex]))
132     Возвращает true
135   Возвращает false
138 Объявляет — FTextureSource& TextureSource = TextureMap->Source;
140 Объявляет — const int32 Width = TextureSource.GetSizeX();
141 Объявляет — const int32 Height = TextureSource.GetSizeY();
142 Объявляет — const FImageDimensions Dimensions = FImageDimensions(Width, Height);
143 Вызывает DestImage.SetDimensions(Dimensions)
144 Объявляет — const int64 Num = Dimensions.Num();
146 Объявляет — TArray64<uint8> SourceData;
147 Вызывает verify( TextureMap->Source.GetMipData(SourceData, 0, 0, 0) )
148 Объявляет — const ETextureSourceFormat SourceFormat = TextureSource.GetFormat();
149 Объявляет — const int32 BytesPerPixel = TextureSource.GetBytesPerPixel();
150 Объявляет — const uint8* SourceDataPtr = SourceData.GetData();
153 Если (SourceFormat == TSF_BGRA8)
155   Вызывает check(BytesPerPixel == sizeof(FColor))
156   Цикл — for (int64 i = 0; i < Num; ++i)
158     Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
159     Объявляет — FColor PixelColor = *((FColor*)PixelPtr);
161     Объявляет — FLinearColor FloatColor = (TextureMap->SRGB) ? FLinearColor::FromSRGBColor(PixelColor) : PixelColor.ReinterpretAsLinear();
165     Вызывает DestImage.SetPixel(i, ToVector4<float>(FloatColor))
167   Возвращает true
169 Иначе
169   Если (SourceFormat == TSF_BGRE8)
171     Вызывает check(BytesPerPixel == sizeof(FColor))
172     Цикл — for (int64 i = 0; i < Num; ++i)
174       Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
175       Объявляет — FColor PixelColor = *((FColor*)PixelPtr);
177       Объявляет — FLinearColor FloatColor = PixelColor.FromRGBE();
179       Вызывает DestImage.SetPixel(i, ToVector4<float>(FloatColor))
181     Возвращает true
184   Иначе
184     Если (SourceFormat == TSF_RGBA16)
186       Вызывает check(BytesPerPixel == sizeof(uint16) * 4)
187       Цикл — for (int64 i = 0; i < Num; ++i)
189         Объявляет — const uint8* SourcePtr = SourceDataPtr + (i * BytesPerPixel);
190         Объявляет — const uint16* PixelPtr = (const uint16*)SourcePtr;
191         Вызывает DestImage.SetPixel(i, FVector4f( PixelPtr[0] / 65535.0f, PixelPtr[1] / 65535.0f, PixelPtr[2] / 65535.0f, PixelPtr[3] / 65535.0f ))
198       Возвращает true
200     Иначе
200       Если (SourceFormat == TSF_RGBA16F)
202         Вызывает check(BytesPerPixel == sizeof(FFloat16Color))
203         Цикл — for (int64 i = 0; i < Num; ++i)
205           Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
206           Объявляет — FLinearColor LinearColor = ((const FFloat16Color*)PixelPtr)->GetFloats();
207           Вызывает DestImage.SetPixel(i, ToVector4<float>(LinearColor) )
209         Возвращает true
211       Иначе
211         Если (SourceFormat == TSF_RGBA32F)
213           Вызывает check(BytesPerPixel == sizeof(FVector4f))
214           Цикл — for (int64 i = 0; i < Num; ++i)
216             Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
217             Вызывает DestImage.SetPixel(i, *reinterpret_cast<const FVector4f*>(PixelPtr))
219           Возвращает true
221         Иначе
221           Если (SourceFormat == TSF_R16F)
223             Вызывает check(BytesPerPixel == sizeof(FFloat16))
224             Цикл — for (int64 i = 0; i < Num; ++i)
226               Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
227               Объявляет — const float Value = reinterpret_cast<const FFloat16*>(PixelPtr)->GetFloat();
228               Вызывает DestImage.SetPixel(i, FVector4f(Value, 0.0f, 0.0f, 1.f))
230             Возвращает true
232           Иначе
232             Если (SourceFormat == TSF_R32F)
234               Вызывает check(BytesPerPixel == sizeof(float))
235               Цикл — for (int64 i = 0; i < Num; ++i)
237                 Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
238                 Объявляет — const float Value = *reinterpret_cast<const float*>(PixelPtr);
239                 Вызывает DestImage.SetPixel(i, FVector4f(Value, 0.0f, 0.0f, 1.f))
241               Возвращает true
243             Иначе
243               Если (SourceFormat == TSF_G16)
245                 Вызывает check(BytesPerPixel == 2)
246                 Цикл — for (int64 i = 0; i < Num; ++i)
248                   Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
249                   Объявляет — const uint16 ByteColor = *((const uint16*)PixelPtr);
250                   Объявляет — const float FloatColor = float(ByteColor) / 65535.0f;
251                   Вызывает DestImage.SetPixel(i, FVector4f(FloatColor, FloatColor, FloatColor, 1.0))
253                 Возвращает true
255               Иначе
255                 Если (SourceFormat == TSF_G8)
257                   Вызывает check(BytesPerPixel == 1)
258                   Цикл — for (int64 i = 0; i < Num; ++i)
260                     Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
261                     Объявляет — const uint8 PixelColor = *PixelPtr;
262                     Объявляет — const float PixelColorf = float(PixelColor) / 255.0f;
263                     Объявляет — FLinearColor FloatColor = (TextureMap->SRGB) ? FLinearColor::FromSRGBColor(FColor(PixelColor, PixelColor, PixelColor, 255)) : FLinearColor(PixelColorf, PixelColorf, PixelColorf, 1.0);
266                     Вызывает DestImage.SetPixel(i, ToVector4<float>(FloatColor))
268                   Возвращает true
271 Вызывает ensureAlwaysMsgf(false, TEXT("Texture source format not handled."))
273 Возвращает false
```

<a id="sym-671092"></a>

## UE::AssetUtils::ReadTexture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 278 · function

```
bool UE::AssetUtils::ReadTexture(UTexture2D * TextureMap,TImageBuilder<FVector4f> & DestImageOut,const bool bPreferPlatformData)
```

Границы Ctags · строки 278–297

```
283 Если (ensure(TextureMap) == false)
283   Возвращает false
285 Ветка препроцессора — #if WITH_EDITOR
286   Вызывает FTextureCompilingManager::Get().FinishCompilation({ TextureMap })
288   Объявляет — const bool bPlatformDataHasMips = TextureMap->GetPlatformData()->Mips.Num() != 0;
290   Если (TextureMap->Source.IsValid() && (bPreferPlatformData == false || bPlatformDataHasMips == false))
292     Возвращает ReadTexture_SourceData(TextureMap, DestImageOut)
296 Возвращает ReadTexture_PlatformData(TextureMap, DestImageOut)
```

<a id="sym-671093"></a>

## UE::AssetUtils::ConvertToSingleChannel

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 301 · function

```
bool UE::AssetUtils::ConvertToSingleChannel(UTexture2D * TextureMap)
```

Границы Ctags · строки 301–355

```
303 Если (ensure(TextureMap) == false)
303   Возвращает false
305 Ветка препроцессора — #if WITH_EDITOR
306   Объявляет — bool bHasVTData = TextureMap->GetPlatformData()->VTData != nullptr;
307   Объявляет — bool bHasMips = TextureMap->GetPlatformData()->Mips.Num() != 0;
308   Вызывает ensure(bHasVTData != bHasMips)
310   Если (ensure(TextureMap->Source.IsValid()) && bHasVTData == false)
312     Объявляет — FTextureSource& TextureSource = TextureMap->Source;
313     Объявляет — int32 Width = TextureSource.GetSizeX();
314     Объявляет — int32 Height = TextureSource.GetSizeY();
315     Объявляет — int64 Num = Width * Height;
316     Объявляет — ETextureSourceFormat SourceFormat = TextureSource.GetFormat();
317     Если (SourceFormat == TSF_G8)
319       Возвращает true
321     Если (SourceFormat != TSF_BGRA8 && SourceFormat != TSF_BGRE8)
323       Вызывает ensureMsgf(false, TEXT("ConvertToSingleChannel currently only supports RGBA8 textures"))
324       Возвращает false
327     Объявляет — TArray64<uint8> NewSourceData;
328     Вызывает NewSourceData.SetNum(Width * Height)
330     Объявляет — TArray64<uint8> SourceData;
331     Вызывает verify( TextureMap->Source.GetMipData(SourceData, 0, 0, 0) )
332     Объявляет — int32 BytesPerPixel = TextureSource.GetBytesPerPixel();
333     Вызывает check(BytesPerPixel == sizeof(FColor))
334     Объявляет — const uint8* SourceDataPtr = SourceData.GetData();
335     Цикл — for (int32 i = 0; i < Num; ++i)
337       Объявляет — const uint8* PixelPtr = SourceDataPtr + (i * BytesPerPixel);
338       Объявляет — FColor PixelColor = *((FColor*)PixelPtr);
339       Записывает в NewSourceData[i] значение PixelColor.R
342     Вызывает TextureSource.Init(Width, Height, 1, 1, TSF_G8, &NewSourceData[0])
344     Вызывает TextureMap->UpdateResource()
346     Возвращает true
348   Возвращает false
349   Ветка препроцессора — #else
351     Вызывает ensureMsgf(false, TEXT("ConvertToSingleChannel currently requires editor-only SourceData"))
352     Возвращает false
```

<a id="sym-671094"></a>

## UE::AssetUtils::ForceVirtualTexturePrefetch

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 358 · function

```
bool UE::AssetUtils::ForceVirtualTexturePrefetch(FImageDimensions ScreenSpaceDimensions,bool bWaitForPrefetchToComplete)
```

Границы Ctags · строки 358–383

```
361 Если (UseVirtualTexturing(GMaxRHIShaderPlatform))
363   Объявляет — const FVector2D ScreenSpaceSize(ScreenSpaceDimensions.GetWidth(), ScreenSpaceDimensions.GetHeight());
365   Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
367   Вызывает ENQUEUE_RENDER_COMMAND(AssetUtils_ForceVirtualTexturePrefetch)( [ScreenSpaceSize](FRHICommandListImmediate& RHICmdList) { GetRendererModule().RequestVirtualTextureTiles(ScreenSpaceSize, -1); GetRendererModule().LoadPendingVirtualTextureTiles(RHICmdList, GMaxRHIFeatureLevel); })
374   Если (bWaitForPrefetchToComplete)
376     Вызывает FlushRenderingCommands()
379   Возвращает true
382 Возвращает false
```

<a id="sym-671095"></a>

## UE::AssetUtils::ForceVirtualTexturePrefetch::__anon84a8e5420102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 369 · function

```
UE::AssetUtils::ForceVirtualTexturePrefetch::__anon84a8e5420102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 369–372

```
368 Захват лямбды — [ScreenSpaceSize]
370 Вызывает GetRendererModule().RequestVirtualTextureTiles(ScreenSpaceSize, -1)
371 Вызывает GetRendererModule().LoadPendingVirtualTextureTiles(RHICmdList, GMaxRHIFeatureLevel)
```

<a id="sym-671096"></a>

## UE::AssetUtils::SaveDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 387 · function

```
bool UE::AssetUtils::SaveDebugImage(const TArray<FColor> & Pixels,FImageDimensions Dimensions,FString DebugSubfolder,FString FilenameBase,int32 UseFileCounter)
```

Границы Ctags · строки 387–412

```
394 Объявляет — static int32 CaptureIndex = 0;
395 Ветка препроцессора — #if WITH_EDITOR
397   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetUtils_SaveDebugImage)
399   Объявляет — FString DirectoryPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir());
400   Если (DebugSubfolder.Len() > 0)
402     Записывает в DirectoryPath значение FPaths::Combine(DirectoryPath, DebugSubfolder)
404   Объявляет — int32 FileCounter = (UseFileCounter > 0) ? UseFileCounter : CaptureIndex++;
405   Объявляет — FString Filename = FString::Printf(TEXT("%s-%04d.bmp"), *FilenameBase, FileCounter);
406   Объявляет — FString FilePath = FPaths::Combine(DirectoryPath, Filename);
408   Возвращает FFileHelper::CreateBitmap(*FilePath, Dimensions.GetWidth(), Dimensions.GetHeight(), Pixels.GetData())
409   Ветка препроцессора — #else
410     Возвращает false
```

<a id="sym-671097"></a>

## UE::AssetUtils::SaveDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 416 · function

```
bool UE::AssetUtils::SaveDebugImage(const TArray<FLinearColor> & Pixels,FImageDimensions Dimensions,bool bConvertToSRGB,FString DebugSubfolder,FString FilenameBase,int32 UseFileCounter)
```

Границы Ctags · строки 416–450

```
424 Объявляет — static int32 CaptureIndex = 0;
425 Ветка препроцессора — #if WITH_EDITOR
427   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetUtils_SaveDebugImage)
429   Объявляет — FString DirectoryPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir());
430   Если (DebugSubfolder.Len() > 0)
432     Записывает в DirectoryPath значение FPaths::Combine(DirectoryPath, DebugSubfolder)
434   Объявляет — int32 FileCounter = (UseFileCounter > 0) ? UseFileCounter : CaptureIndex++;
435   Объявляет — FString Filename = FString::Printf(TEXT("%s-%04d.bmp"), *FilenameBase, FileCounter);
436   Объявляет — FString FilePath = FPaths::Combine(DirectoryPath, Filename);
438   Объявляет — TArray<FColor> ConvertedColor;
439   Вызывает ConvertedColor.Reserve(Pixels.Num())
440   Перебор — for (const FLinearColor& LinearColor : Pixels)
442     Вызывает ConvertedColor.Add(LinearColor.ToFColor(bConvertToSRGB))
445   Возвращает FFileHelper::CreateBitmap(*FilePath, Dimensions.GetWidth(), Dimensions.GetHeight(), ConvertedColor.GetData())
447   Ветка препроцессора — #else
448     Возвращает false
```

<a id="sym-671098"></a>

## UE::AssetUtils::SaveDebugImage

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/AssetUtils/Texture2DUtil.cpp, строка 454 · function

```
bool UE::AssetUtils::SaveDebugImage(const FImageAdapter & Image,bool bConvertToSRGB,FString DebugSubfolder,FString FilenameBase,int32 UseFileCounter)
```

Границы Ctags · строки 454–489

```
461 Объявляет — static int32 CaptureIndex = 0;
462 Ветка препроцессора — #if WITH_EDITOR
464   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetUtils_SaveDebugImage)
466   Объявляет — FString DirectoryPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir());
467   Если (DebugSubfolder.Len() > 0)
469     Записывает в DirectoryPath значение FPaths::Combine(DirectoryPath, DebugSubfolder)
471   Объявляет — int32 FileCounter = (UseFileCounter > 0) ? UseFileCounter : CaptureIndex++;
472   Объявляет — FString Filename = FString::Printf(TEXT("%s-%04d.bmp"), *FilenameBase, FileCounter);
473   Объявляет — FString FilePath = FPaths::Combine(DirectoryPath, Filename);
475   Объявляет — FImageDimensions Dimensions = Image.GetDimensions();
476   Объявляет — int64 N = Dimensions.Num();
477   Объявляет — TArray<FColor> ConvertedColor;
478   Вызывает ConvertedColor.Reserve(N)
479   Цикл — for ( int64 i = 0; i < N; ++i )
481     Объявляет — FLinearColor LinearColor = ToLinearColor(Image.GetPixel(i));
482     Вызывает ConvertedColor.Add(LinearColor.ToFColor(bConvertToSRGB))
485   Возвращает FFileHelper::CreateBitmap(*FilePath, Dimensions.GetWidth(), Dimensions.GetHeight(), ConvertedColor.GetData())
486   Ветка препроцессора — #else
487     Возвращает false
```

<a id="sym-671099"></a>

## FRenderCaptureOcclusionHandler::FRenderCaptureOcclusionHandler

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 22 · function

```
FRenderCaptureOcclusionHandler::FRenderCaptureOcclusionHandler(FImageDimensions Dimensions)
```

AST · строки 22–26

```
24 Вызывает SampleStats.SetDimensions(Dimensions)
25 Вызывает SampleStats.Clear({})
```

<a id="sym-671100"></a>

## FRenderCaptureOcclusionHandler::RegisterSample

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 28 · function

```
void FRenderCaptureOcclusionHandler::RegisterSample(const FVector2i & ImageCoords,bool bSampleValid)
```

AST · строки 28–39

```
30 Вызывает checkSlow(SampleStats.GetDimensions().IsValidCoords(ImageCoords))
31 Если (bSampleValid)
33   Обновляет SampleStats.GetPixel(ImageCoords).NumValid операцией += с 1
35 Иначе
37   Обновляет SampleStats.GetPixel(ImageCoords).NumInvalid операцией += с 1
```

<a id="sym-671101"></a>

## FRenderCaptureOcclusionHandler::PushInfillRequired

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 41 · function

```
void FRenderCaptureOcclusionHandler::PushInfillRequired(bool bInfillRequired)
```

Передаёт управление InfillRequired.Add с аргументами bInfillRequired. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает InfillRequired.Add(bInfillRequired)
```

<a id="sym-671102"></a>

## FRenderCaptureOcclusionHandler::ComputeAndApplyInfill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 46 · function

```
void FRenderCaptureOcclusionHandler::ComputeAndApplyInfill(TArray<TUniquePtr<TImageBuilder<FVector4f>>> & Images)
```

AST · строки 46–64

```
48 Вызывает check(Images.Num() == InfillRequired.Num())
50 Если (Images.IsEmpty() || Algo::NoneOf(InfillRequired))
52   Завершает вызов без значения
55 Вызывает ComputeInfill()
57 Цикл — for (int ImageIndex = 0; ImageIndex < Images.Num(); ImageIndex++)
59   Если (InfillRequired[ImageIndex])
61     Вызывает ApplyInfill(*Images[ImageIndex])
```

<a id="sym-671103"></a>

## FRenderCaptureOcclusionHandler::ComputeInfill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 66 · function

```
void FRenderCaptureOcclusionHandler::ComputeInfill()
```

AST · строки 66–95

```
69 Объявляет — TArray<FVector2i> MissingPixels;
70 Объявляет — FCriticalSection MissingPixelsLock;
71 Вызывает ParallelFor(SampleStats.GetDimensions().GetHeight(), [this, &MissingPixels, &MissingPixelsLock](int32 Y) { for (int32 X = 0; X < SampleStats.GetDimensions().GetWidth(); X++) { const FSampleStats& Stats = SampleStats.GetPixel(X, Y); // TODO experiment with other classifications if (Stats.NumInvalid > 0 && Stats.NumValid == 0) { MissingPixelsLock.Lock(); MissingPixels.Add(FVector2i(X, Y)); MissingPixelsLock.Unlock(); } } })
86 Объявляет — auto DummyNormalizeStatsFunc = [](FSampleStats SumValue, int32 Count) { // The return value must be different from MissingValue below so that ComputeInfill works correctly return FSampleStats{TNumericLimits<uint16>::Max(), TNumericLimits<uint16>::Max()}; };
93 Объявляет — FSampleStats MissingValue{0, 0};
94 Вызывает Infill.ComputeInfill(SampleStats, MissingPixels, MissingValue, DummyNormalizeStatsFunc)
```

<a id="sym-671104"></a>

## FRenderCaptureOcclusionHandler::ComputeInfill::__anonf1add4a50102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 72 · function

```
FRenderCaptureOcclusionHandler::ComputeInfill::__anonf1add4a50102(int32 Y)
```

Лямбда AST · строки 72–84

```
71 Захват лямбды — [this, &MissingPixels, &MissingPixelsLock]
73 Цикл — for (int32 X = 0; X < SampleStats.GetDimensions().GetWidth(); X++)
75   Объявляет — const FSampleStats& Stats = SampleStats.GetPixel(X, Y);
77   Если (Stats.NumInvalid > 0 && Stats.NumValid == 0)
79     Вызывает MissingPixelsLock.Lock()
80     Вызывает MissingPixels.Add(FVector2i(X, Y))
81     Вызывает MissingPixelsLock.Unlock()
```

<a id="sym-671105"></a>

## FRenderCaptureOcclusionHandler::ComputeInfill::__anonf1add4a50202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 87 · function

```
FRenderCaptureOcclusionHandler::ComputeInfill::__anonf1add4a50202(FSampleStats SumValue, int32 Count)
```

Лямбда AST · строки 87–90

```
86 Захват лямбды — []
89 Возвращает FSampleStats{TNumericLimits<uint16>::Max(), TNumericLimits<uint16>::Max()}
```

<a id="sym-671106"></a>

## FRenderCaptureOcclusionHandler::ApplyInfill

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 97 · function

```
void FRenderCaptureOcclusionHandler::ApplyInfill(TImageBuilder<FVector4f> & Image) const
```

AST · строки 97–106

```
99 Объявляет — auto NormalizeFunc = [](FVector4f SumValue, int32 Count) { float InvSum = (Count == 0) ? 1.0f : (1.0f / Count); return FVector4f(SumValue.X * InvSum, SumValue.Y * InvSum, SumValue.Z * InvSum, 1.0f); };
105 Вызывает Infill.ApplyInfill<FVector4f>(Image, NormalizeFunc)
```

<a id="sym-671107"></a>

## FRenderCaptureOcclusionHandler::ApplyInfill::__anonf1add4a50302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 100 · function

```
FRenderCaptureOcclusionHandler::ApplyInfill::__anonf1add4a50302(FVector4f SumValue, int32 Count)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — []
101 Объявляет — float InvSum = (Count == 0) ? 1.0f : (1.0f / Count);
102 Возвращает FVector4f(SumValue.X * InvSum, SumValue.Y * InvSum, SumValue.Z * InvSum, 1.0f)
```

<a id="sym-671108"></a>

## FRenderCaptureOcclusionHandler::FSampleStats::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 108 · function

```
bool FRenderCaptureOcclusionHandler::FSampleStats::operator ==(const FSampleStats & Other) const
```

Границы Ctags · строки 108–111

```
110 Возвращает (NumValid == Other.NumValid) && (NumInvalid == Other.NumInvalid)
```

<a id="sym-671109"></a>

## FRenderCaptureOcclusionHandler::FSampleStats::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 113 · function

```
bool FRenderCaptureOcclusionHandler::FSampleStats::operator !=(const FSampleStats & Other) const
```

Границы Ctags · строки 113–116

```
115 Возвращает !(*this == Other)
```

<a id="sym-671110"></a>

## FRenderCaptureOcclusionHandler::FSampleStats::operator +=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 118 · function

```
FRenderCaptureOcclusionHandler::FSampleStats & FRenderCaptureOcclusionHandler::FSampleStats::operator +=(const FSampleStats & Other)
```

Границы Ctags · строки 118–123

```
120 Обновляет NumValid операцией += с Other.NumValid
121 Обновляет NumInvalid операцией += с Other.NumInvalid
122 Возвращает *this
```

<a id="sym-671111"></a>

## FRenderCaptureOcclusionHandler::FSampleStats::Zero

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 125 · function

```
FRenderCaptureOcclusionHandler::FSampleStats FRenderCaptureOcclusionHandler::FSampleStats::Zero()
```

Границы Ctags · строки 125–128

```
127 Возвращает FSampleStats{0, 0}
```

<a id="sym-671112"></a>

## FSceneCapturePhotoSetSampler::FSceneCapturePhotoSetSampler

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 137 · function

```
FSceneCapturePhotoSetSampler::FSceneCapturePhotoSetSampler(FSceneCapturePhotoSet * SceneCapture,float ValidSampleDepthThreshold,const FDynamicMesh3 * Mesh,const FDynamicMeshAABBTree3 * Spatial,const FMeshTangentsd * Tangents)
```

AST · строки 137–170

```
142 Инициализирует — : FMeshBakerDynamicMeshSampler(Mesh, Spatial, Tangents), SceneCapture(SceneCapture), ValidSampleDepthThreshold(ValidSampleDepthThreshold)
147 Вызывает check(SceneCapture != nullptr)
148 Вызывает check(Mesh != nullptr)
149 Вызывает check(Spatial != nullptr)
150 Вызывает check(Tangents != nullptr)
152 Объявляет — bool bHasDepth = SceneCapture->GetCaptureTypeStatus(ERenderCaptureType::DeviceDepth) == FSceneCapturePhotoSet::ECaptureTypeStatus::Computed;
153 Если (bHasDepth)
155   Вызывает ensure(ValidSampleDepthThreshold > 0)
160 Объявляет — const double RayOffsetHackDist((double)(100.0 * FMathf::ZeroTolerance * FMath::Max(Mesh->GetBounds().MinDim(), 0.01)));
162 Записывает в VisibilityFunction значение [this, RayOffsetHackDist](const FVector3d& SurfPos, const FVector3d& ViewPos) { FVector3d RayDir = ViewPos - SurfPos; double Dist = Normalize(RayDir); FVector3d RayOrigin = SurfPos + RayOffsetHackDist * RayDir; int32 HitTID = DetailSpatial->FindNearestHitTriangle(FRay3d(RayOrigin, RayDir), IMeshSpatial::FQueryOptions(Dist)); return (HitTID == IndexConstants::InvalidID); }
```

<a id="sym-671113"></a>

## FSceneCapturePhotoSetSampler::FSceneCapturePhotoSetSampler::__anonf1add4a50402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 163 · function

```
FSceneCapturePhotoSetSampler::FSceneCapturePhotoSetSampler::__anonf1add4a50402(const FVector3d& SurfPos, const FVector3d& ViewPos)
```

Лямбда AST · строки 163–169

```
162 Захват лямбды — [this, RayOffsetHackDist]
164 Объявляет — FVector3d RayDir = ViewPos - SurfPos;
165 Объявляет — double Dist = Normalize(RayDir);
166 Объявляет — FVector3d RayOrigin = SurfPos + RayOffsetHackDist * RayDir;
167 Объявляет — int32 HitTID = DetailSpatial->FindNearestHitTriangle(FRay3d(RayOrigin, RayDir), IMeshSpatial::FQueryOptions(Dist));
168 Возвращает (HitTID == IndexConstants::InvalidID)
```

<a id="sym-671114"></a>

## FSceneCapturePhotoSetSampler::SupportsCustomCorrespondence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 172 · function

```
bool FSceneCapturePhotoSetSampler::SupportsCustomCorrespondence() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–175

```
174 Возвращает true
```

<a id="sym-671115"></a>

## FSceneCapturePhotoSetSampler::ComputeCustomCorrespondence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 177 · function

```
void * FSceneCapturePhotoSetSampler::ComputeCustomCorrespondence(const FMeshUVSampleInfo & SampleInfo,FMeshMapEvaluator::FCorrespondenceSample & Sample) const
```

AST · строки 177–199

```
181 Объявляет — int PhotoIndex;
182 Объявляет — FVector2d PhotoCoords;
183 Вызывает SceneCapture->ComputeSampleLocation( Sample.BaseSample.SurfacePoint, Sample.BaseNormal, ValidSampleDepthThreshold, VisibilityFunction, PhotoIndex, PhotoCoords)
192 Записывает в Sample.DetailMesh значение SceneCapture
193 Записывает в Sample.DetailTriID значение PhotoIndex
194 Записывает в Sample.DetailBaryCoords.X значение PhotoCoords.X
195 Записывает в Sample.DetailBaryCoords.Y значение PhotoCoords.Y
198 Возвращает SceneCapture
```

<a id="sym-671116"></a>

## FSceneCapturePhotoSetSampler::IsValidCorrespondence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 201 · function

```
bool FSceneCapturePhotoSetSampler::IsValidCorrespondence(const FMeshMapEvaluator::FCorrespondenceSample & Sample) const
```

Результат определяет оператор != для левого операнда Sample.DetailTriID и правого операнда IndexConstants::InvalidID.

AST · строки 201–204

```
203 Возвращает Sample.DetailTriID != IndexConstants::InvalidID
```

<a id="sym-671117"></a>

## FSceneCaptureConfig::operator ==

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 208 · function

```
bool FSceneCaptureConfig::operator ==(const FSceneCaptureConfig & Other) const
```

AST · строки 208–215

```
210 Возвращает Flags == Other.Flags && RenderCaptureImageSize == Other.RenderCaptureImageSize && bAntiAliasing == Other.bAntiAliasing && FieldOfViewDegrees == Other.FieldOfViewDegrees && NearPlaneDist == Other.NearPlaneDist
```

<a id="sym-671118"></a>

## FSceneCaptureConfig::operator !=

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 217 · function

```
bool FSceneCaptureConfig::operator !=(const FSceneCaptureConfig & Other) const
```

AST с фрагментами · строки 217–220

```
219 Возвращает !this->operator==(Other)
```

<a id="sym-671119"></a>

## UE::Geometry::ConfigureSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 227 · function

```
void UE::Geometry::ConfigureSceneCapture(FSceneCapturePhotoSet & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & Options,bool bAllowCancel)
```

Границы Ctags · строки 227–259

```
233 Вызывает ForEachCaptureType([&SceneCapture, &Options](ERenderCaptureType CaptureType) { const bool bCaptureTypeEnabled = Options.Flags[CaptureType]; SceneCapture.SetCaptureTypeEnabled(CaptureType, bCaptureTypeEnabled); FRenderCaptureConfig Config; Config.bAntiAliasing = (CaptureType == ERenderCaptureType::DeviceDepth ? false : Options.bAntiAliasing); SceneCapture.SetCaptureConfig(CaptureType, Config); })
243 Объявляет — UWorld* World = Actors.IsEmpty() ? nullptr : Actors[0]->GetWorld();
245 Вызывает SceneCapture.SetCaptureSceneActors(World, Actors)
247 Объявляет — const TArray<FSpatialPhotoParams> SpatialParams = ComputeStandardExteriorSpatialPhotoParameters( World, Actors, TArray<UActorComponent*>(), FImageDimensions(Options.RenderCaptureImageSize, Options.RenderCaptureImageSize), Options.FieldOfViewDegrees, Options.NearPlaneDist, true, true, true, true, true);
256 Вызывает SceneCapture.SetSpatialPhotoParams(SpatialParams)
258 Вызывает SceneCapture.SetAllowCancel(bAllowCancel)
```

<a id="sym-671120"></a>

## UE::Geometry::ConfigureSceneCapture::__anonf1add4a50502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 234 · function

```
UE::Geometry::ConfigureSceneCapture::__anonf1add4a50502(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 234–241

```
233 Захват лямбды — [&SceneCapture, &Options]
235 Объявляет — const bool bCaptureTypeEnabled = Options.Flags[CaptureType];
236 Вызывает SceneCapture.SetCaptureTypeEnabled(CaptureType, bCaptureTypeEnabled)
238 Объявляет — FRenderCaptureConfig Config;
239 Записывает в Config.bAntiAliasing значение (CaptureType == ERenderCaptureType::DeviceDepth ? false : Options.bAntiAliasing)
240 Вызывает SceneCapture.SetCaptureConfig(CaptureType, Config)
```

<a id="sym-671121"></a>

## UE::Geometry::UpdateSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 263 · function

```
UE::Geometry::FRenderCaptureTypeFlags UE::Geometry::UpdateSceneCapture(FSceneCapturePhotoSet & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & DesiredConfig,bool bAllowCancel)
```

Границы Ctags · строки 263–304

```
269 Объявляет — const FSceneCapturePhotoSet::FStatus PreConfigStatus = SceneCapture.GetSceneCaptureStatus();
270 Вызывает ConfigureSceneCapture(SceneCapture, Actors, DesiredConfig, true)
271 Объявляет — const FSceneCapturePhotoSet::FStatus PreComputeStatus = SceneCapture.GetSceneCaptureStatus();
272 Вызывает SceneCapture.Compute()
273 Объявляет — const FSceneCapturePhotoSet::FStatus PostComputeStatus = SceneCapture.GetSceneCaptureStatus();
275 Объявляет — const FSceneCaptureConfig AchievedConfig = GetSceneCaptureConfig(SceneCapture);
278 Вызывает ensure(SceneCapture.Cancelled() == (AchievedConfig != DesiredConfig))
279 Вызывает ensure(AchievedConfig.RenderCaptureImageSize == DesiredConfig.RenderCaptureImageSize)
280 Вызывает ensure(AchievedConfig.FieldOfViewDegrees == DesiredConfig.FieldOfViewDegrees)
281 Вызывает ensure(AchievedConfig.bAntiAliasing == DesiredConfig.bAntiAliasing)
282 Вызывает ensure(AchievedConfig.NearPlaneDist == DesiredConfig.NearPlaneDist)
285 Объявляет — FRenderCaptureTypeFlags UpdatedCaptures;
286 Вызывает ForEachCaptureType([&UpdatedCaptures, &PreConfigStatus, &PreComputeStatus, &PostComputeStatus] (ERenderCaptureType CaptureType) { using EStatus = FSceneCapturePhotoSet::ECaptureTypeStatus; // This boolean is true in two scenarios: // 1. Computed -> Disabled occurs when the CaptureType was disabled by the DesiredConfig // 2. Computed -> Pending occurs when the SceneCapture was cancelled while/before the CaptureType was computed bool bCleared = PreConfigStatus[CaptureType] == EStatus::Computed && PostComputeStatus[CaptureType] != EStatus::Computed; // This boolean is true in two scenarios, in both cases the PreComputeStatus of the given CaptureType is Pending // 1. DesiredConfig enabled a new CaptureType // 2. DesiredConfig requires an already computed CaptureType to be recomputed bool bComputed = PreComputeStatus[CaptureType] == EStatus::Pending && PostComputeStatus[CaptureType] == EStatus::Computed; UpdatedCaptures[CaptureType] = bCleared || bComputed; })
303 Возвращает UpdatedCaptures
```

<a id="sym-671122"></a>

## UE::Geometry::UpdateSceneCapture::__anonf1add4a50602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 287 · function

```
UE::Geometry::UpdateSceneCapture::__anonf1add4a50602(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 287–301

```
286 Захват лямбды — [&UpdatedCaptures, &PreConfigStatus, &PreComputeStatus, &PostComputeStatus]
288 Операция — using EStatus = FSceneCapturePhotoSet::ECaptureTypeStatus;
293 Объявляет — bool bCleared = PreConfigStatus[CaptureType] == EStatus::Computed && PostComputeStatus[CaptureType] != EStatus::Computed;
298 Объявляет — bool bComputed = PreComputeStatus[CaptureType] == EStatus::Pending && PostComputeStatus[CaptureType] == EStatus::Computed;
300 Записывает в UpdatedCaptures[CaptureType] значение bCleared || bComputed
```

<a id="sym-671123"></a>

## UE::Geometry::CapturePhotoSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 310 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FSceneCapturePhotoSet> UE::Geometry::CapturePhotoSet(const TArray<TObjectPtr<AActor>> & Actors,const FRenderCaptureOptions & Options,FRenderCaptureUpdate & Update,bool bAllowCancel)
```

Границы Ctags · строки 310–323

```
316 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CapturePhotoSet)
318 Объявляет — TUniquePtr<FSceneCapturePhotoSet> SceneCapture = MakeUnique<FSceneCapturePhotoSet>();
320 Записывает в Update значение UpdatePhotoSets(SceneCapture, Actors, Options, bAllowCancel)
322 Возвращает SceneCapture
```

<a id="sym-671124"></a>

## UE::Geometry::UpdatePhotoSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 327 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FRenderCaptureUpdate UE::Geometry::UpdatePhotoSets(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FRenderCaptureOptions & Options,bool bAllowCancel)
```

Границы Ctags · строки 327–364

```
333 Объявляет — FSceneCaptureConfig Config;
334 Записывает в Config.RenderCaptureImageSize значение Options.RenderCaptureImageSize
335 Записывает в Config.bAntiAliasing значение Options.bAntiAliasing
336 Записывает в Config.FieldOfViewDegrees значение Options.FieldOfViewDegrees
337 Записывает в Config.NearPlaneDist значение Options.NearPlaneDist
338 Записывает в Config.Flags.bBaseColor значение Options.bBakeBaseColor
339 Записывает в Config.Flags.bRoughness значение Options.bBakeRoughness
340 Записывает в Config.Flags.bMetallic значение Options.bBakeMetallic
341 Записывает в Config.Flags.bSpecular значение Options.bBakeSpecular
342 Записывает в Config.Flags.bEmissive значение Options.bBakeEmissive
343 Записывает в Config.Flags.bWorldNormal значение Options.bBakeNormalMap
344 Записывает в Config.Flags.bOpacity значение Options.bBakeOpacity
345 Записывает в Config.Flags.bSubsurfaceColor значение Options.bBakeSubsurfaceColor
346 Записывает в Config.Flags.bDeviceDepth значение Options.bBakeDeviceDepth
347 Записывает в Config.Flags.bCombinedMRS значение Options.bUsePackedMRS
349 Объявляет — FRenderCaptureTypeFlags UpdatedCaptures = UpdateSceneCapture(SceneCapture, Actors, Config, bAllowCancel);
351 Объявляет — FRenderCaptureUpdate Updated;
352 Записывает в Updated.bUpdatedBaseColor значение UpdatedCaptures.bBaseColor
353 Записывает в Updated.bUpdatedRoughness значение UpdatedCaptures.bRoughness
354 Записывает в Updated.bUpdatedSpecular значение UpdatedCaptures.bSpecular
355 Записывает в Updated.bUpdatedMetallic значение UpdatedCaptures.bMetallic
356 Записывает в Updated.bUpdatedPackedMRS значение UpdatedCaptures.bCombinedMRS
357 Записывает в Updated.bUpdatedNormalMap значение UpdatedCaptures.bWorldNormal
358 Записывает в Updated.bUpdatedEmissive значение UpdatedCaptures.bEmissive
359 Записывает в Updated.bUpdatedOpacity значение UpdatedCaptures.bOpacity
360 Записывает в Updated.bUpdatedDeviceDepth значение UpdatedCaptures.bDeviceDepth
361 Записывает в Updated.bUpdatedSubsurfaceColor значение UpdatedCaptures.bSubsurfaceColor
363 Возвращает Updated
```

<a id="sym-671125"></a>

## UE::Geometry::GetSceneCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 368 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FSceneCaptureConfig UE::Geometry::GetSceneCaptureConfig(const FSceneCapturePhotoSet & SceneCapture,const FSceneCapturePhotoSet::ECaptureTypeStatus QueryStatus)
```

Границы Ctags · строки 368–404

```
372 Объявляет — FSceneCaptureConfig Result;
374 Вызывает ForEachCaptureType([&SceneCapture, &QueryStatus, &Result](ERenderCaptureType CaptureType) { Result.Flags[CaptureType] = (SceneCapture.GetCaptureTypeStatus(CaptureType) == QueryStatus); })
379 Объявляет — const TArray<FSpatialPhotoParams> SpatialParams = SceneCapture.GetSpatialPhotoParams();
381 Если (!SpatialParams.IsEmpty())
383   Вызывает ensure(SpatialParams[0].Dimensions.IsSquare())
384   Записывает в Result.RenderCaptureImageSize значение SpatialParams[0].Dimensions.GetWidth()
385   Записывает в Result.FieldOfViewDegrees значение SpatialParams[0].HorzFOVDegrees
386   Записывает в Result.NearPlaneDist значение SpatialParams[0].NearPlaneDist
388   Объявляет — const bool Values[] = { SceneCapture.GetCaptureConfig(ERenderCaptureType::BaseColor).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::WorldNormal).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::Metallic).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::Roughness).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::Specular).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::CombinedMRS).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::Emissive).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::Opacity).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::SubsurfaceColor).bAntiAliasing, SceneCapture.GetCaptureConfig(ERenderCaptureType::DeviceDepth).bAntiAliasing, };
400   Записывает в Result.bAntiAliasing значение Algo::AnyOf(Values)
403 Возвращает Result
```

<a id="sym-671126"></a>

## UE::Geometry::GetSceneCaptureConfig::__anonf1add4a50702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 375 · function

```
UE::Geometry::GetSceneCaptureConfig::__anonf1add4a50702(ERenderCaptureType CaptureType)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [&SceneCapture, &QueryStatus, &Result]
376 Записывает в Result.Flags[CaptureType] значение (SceneCapture.GetCaptureTypeStatus(CaptureType) == QueryStatus)
```

<a id="sym-671127"></a>

## UE::Geometry::GetComputedPhotoSetOptions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 407 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRenderCaptureOptions UE::Geometry::GetComputedPhotoSetOptions(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture)
```

Границы Ctags · строки 407–429

```
409 Объявляет — FSceneCaptureConfig Config = GetSceneCaptureConfig(SceneCapture);
411 Объявляет — FRenderCaptureOptions Options;
413 Записывает в Options.RenderCaptureImageSize значение Config.RenderCaptureImageSize
414 Записывает в Options.bAntiAliasing значение Config.bAntiAliasing
415 Записывает в Options.FieldOfViewDegrees значение Config.FieldOfViewDegrees
416 Записывает в Options.NearPlaneDist значение Config.NearPlaneDist
417 Записывает в Options.bBakeBaseColor значение Config.Flags.bBaseColor
418 Записывает в Options.bBakeRoughness значение Config.Flags.bRoughness
419 Записывает в Options.bBakeMetallic значение Config.Flags.bMetallic
420 Записывает в Options.bBakeSpecular значение Config.Flags.bSpecular
421 Записывает в Options.bBakeEmissive значение Config.Flags.bEmissive
422 Записывает в Options.bBakeNormalMap значение Config.Flags.bWorldNormal
423 Записывает в Options.bBakeOpacity значение Config.Flags.bOpacity
424 Записывает в Options.bBakeSubsurfaceColor значение Config.Flags.bSubsurfaceColor
425 Записывает в Options.bBakeDeviceDepth значение Config.Flags.bDeviceDepth
426 Записывает в Options.bUsePackedMRS значение Config.Flags.bCombinedMRS
428 Возвращает Options
```

<a id="sym-671128"></a>

## MakeColorEvaluator

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 436 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<FRenderCaptureMapEvaluator<FVector4f>> MakeColorEvaluator(const FSceneCapturePhotoSet::FSceneSample & DefaultSample,const FSceneCapturePhotoSet * SceneCapture)
```

AST · строки 436–496

```
441 Вызывает check(SceneCapture->GetCaptureTypeStatus(CaptureType) == FSceneCapturePhotoSet::ECaptureTypeStatus::Computed)
443 Объявляет — TSharedPtr<FRenderCaptureMapEvaluator<FVector4f>> Evaluator = MakeShared<FRenderCaptureMapEvaluator<FVector4f>>();
445 Выбор ветви — switch (CaptureType)
446   Ветка ERenderCaptureType::BaseColor
447     Записывает в Evaluator->Channel значение ERenderCaptureChannel::BaseColor
448     Выходит из ближайшего цикла или switch — break;
449   Ветка ERenderCaptureType::Roughness
450     Записывает в Evaluator->Channel значение ERenderCaptureChannel::Roughness
451     Выходит из ближайшего цикла или switch — break;
452   Ветка ERenderCaptureType::Metallic
453     Записывает в Evaluator->Channel значение ERenderCaptureChannel::Metallic
454     Выходит из ближайшего цикла или switch — break;
455   Ветка ERenderCaptureType::Specular
456     Записывает в Evaluator->Channel значение ERenderCaptureChannel::Specular
457     Выходит из ближайшего цикла или switch — break;
458   Ветка ERenderCaptureType::Emissive
459     Записывает в Evaluator->Channel значение ERenderCaptureChannel::Emissive
460     Выходит из ближайшего цикла или switch — break;
461   Ветка ERenderCaptureType::WorldNormal
462     Записывает в Evaluator->Channel значение ERenderCaptureChannel::WorldNormal
463     Выходит из ближайшего цикла или switch — break;
464   Ветка ERenderCaptureType::CombinedMRS
465     Записывает в Evaluator->Channel значение ERenderCaptureChannel::CombinedMRS
466     Выходит из ближайшего цикла или switch — break;
467   Ветка ERenderCaptureType::Opacity
468     Записывает в Evaluator->Channel значение ERenderCaptureChannel::Opacity
469     Выходит из ближайшего цикла или switch — break;
470   Ветка ERenderCaptureType::SubsurfaceColor
471     Записывает в Evaluator->Channel значение ERenderCaptureChannel::SubsurfaceColor
472     Выходит из ближайшего цикла или switch — break;
473   Ветка ERenderCaptureType::DeviceDepth
474     Записывает в Evaluator->Channel значение ERenderCaptureChannel::DeviceDepth
475     Выходит из ближайшего цикла или switch — break;
478 Записывает в Evaluator->DefaultResult значение DefaultSample.GetValue4f(CaptureType)
480 Записывает в Evaluator->EvaluateSampleCallback значение [DefaultSample, SceneCapture](const FMeshMapEvaluator::FCorrespondenceSample& Sample) { const int PhotoIndex = Sample.DetailTriID; const FVector2d PhotoCoords(Sample.DetailBaryCoords.X, Sample.DetailBaryCoords.Y); const FVector4f SampleColor = SceneCapture->ComputeSampleNearest<CaptureType>(PhotoIndex, PhotoCoords, DefaultSample); return SampleColor; }
488 Записывает в Evaluator->EvaluateColorCallback значение [](const int DataIdx, float*& In) { const FVector4f Out(In[0], In[1], In[2], In[3]); In += 4; return Out; }
495 Возвращает Evaluator
```

<a id="sym-671129"></a>

## MakeColorEvaluator::__anonf1add4a50802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 481 · function

```
MakeColorEvaluator::__anonf1add4a50802(const FMeshMapEvaluator::FCorrespondenceSample& Sample)
```

Лямбда AST · строки 481–486

```
480 Захват лямбды — [DefaultSample, SceneCapture]
482 Объявляет — const int PhotoIndex = Sample.DetailTriID;
483 Объявляет — const FVector2d PhotoCoords(Sample.DetailBaryCoords.X, Sample.DetailBaryCoords.Y);
484 Объявляет — const FVector4f SampleColor = SceneCapture->ComputeSampleNearest<CaptureType>(PhotoIndex, PhotoCoords, DefaultSample);
485 Возвращает SampleColor
```

<a id="sym-671130"></a>

## MakeColorEvaluator::__anonf1add4a50902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 489 · function

```
MakeColorEvaluator::__anonf1add4a50902(const int DataIdx, float*& In)
```

Лямбда AST · строки 489–493

```
488 Захват лямбды — []
490 Объявляет — const FVector4f Out(In[0], In[1], In[2], In[3]);
491 Обновляет In операцией += с 4
492 Возвращает Out
```

<a id="sym-671131"></a>

## UE::Geometry::MakeRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 499 · function

```
TUniquePtr<FMeshMapBaker> UE::Geometry::MakeRenderCaptureBaker(FDynamicMesh3 * BaseMesh,TSharedPtr<UE::Geometry::FMeshTangentsd,ESPMode::ThreadSafe> BaseMeshTangents,TSharedPtr<TArray<int32>,ESPMode::ThreadSafe> BaseMeshUVCharts,FSceneCapturePhotoSet * SceneCapture,FSceneCapturePhotoSetSampler * Sampler,FRenderCaptureTypeFlags PendingBake,int32 TargetUVLayer,EBakeTextureResolution TextureImageSize,EBakeTextureSamplesPerPixel SamplesPerPixel,FRenderCaptureOcclusionHandler * OcclusionHandler)
```

Границы Ctags · строки 499–658

```
511 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MakeRenderCaptureBaker)
513 Вызывает check(BaseMesh != nullptr)
514 Вызывает check(BaseMeshTangents.IsValid())
515 Вызывает check(BaseMeshUVCharts.IsValid())
516 Вызывает check(SceneCapture != nullptr)
517 Вызывает check(Sampler != nullptr)
518 Вызывает check(OcclusionHandler != nullptr)
520 Объявляет — auto RegisterSampleStats = [OcclusionHandler](bool bSampleValid, const FMeshMapEvaluator::FCorrespondenceSample& Sample, const FVector2d& UVPosition, const FVector2i& ImageCoords) { OcclusionHandler->RegisterSample(ImageCoords, bSampleValid); };
525 Объявляет — auto ComputeAndApplyInfill = [OcclusionHandler](TArray<TUniquePtr<TImageBuilder<FVector4f>>>& BakeResults) { OcclusionHandler->ComputeAndApplyInfill(BakeResults); };
530 Объявляет — TUniquePtr<FMeshMapBaker> Result = MakeUnique<FMeshMapBaker>();
531 Вызывает Result->SetTargetMesh(BaseMesh)
532 Вызывает Result->SetTargetMeshTangents(BaseMeshTangents)
533 Вызывает Result->SetTargetMeshUVCharts(BaseMeshUVCharts.Get())
534 Вызывает Result->SetDimensions(FImageDimensions(static_cast<int32>(TextureImageSize), static_cast<int32>(TextureImageSize)))
535 Вызывает Result->SetSamplesPerPixel(static_cast<int32>(SamplesPerPixel))
536 Вызывает Result->SetFilter(FMeshMapBaker::EBakeFilterType::BSpline)
537 Вызывает Result->SetTargetMeshUVLayer(TargetUVLayer)
538 Записывает в Result->InteriorSampleCallback значение RegisterSampleStats
539 Записывает в Result->PostWriteToImageCallback значение ComputeAndApplyInfill
540 Вызывает Result->SetDetailSampler(Sampler)
541 Вызывает Result->SetCorrespondenceStrategy(FMeshMapBaker::ECorrespondenceStrategy::Custom)
545 Объявляет — const FVector4f InvalidColor(.42f, .42f, .42f, 1);
546 Объявляет — const FVector3f DefaultNormal = FVector3f::UnitZ();
548 Объявляет — FSceneCapturePhotoSet::FSceneSample DefaultColorSample;
549 Записывает в DefaultColorSample.BaseColor значение FVector3f(InvalidColor.X, InvalidColor.Y, InvalidColor.Z)
550 Записывает в DefaultColorSample.Roughness значение InvalidColor.X
551 Записывает в DefaultColorSample.Specular значение InvalidColor.X
552 Записывает в DefaultColorSample.Metallic значение InvalidColor.X
553 Записывает в DefaultColorSample.Emissive значение FVector3f(InvalidColor.X, InvalidColor.Y, InvalidColor.Z)
554 Записывает в DefaultColorSample.Opacity значение InvalidColor.X
555 Записывает в DefaultColorSample.SubsurfaceColor значение FVector3f(InvalidColor.X, InvalidColor.Y, InvalidColor.Z)
556 Записывает в DefaultColorSample.WorldNormal значение FVector4f((DefaultNormal + FVector3f::One()) * .5f, InvalidColor.W)
557 Записывает в DefaultColorSample.DeviceDepth значение 0
559 Объявляет — auto AddColorEvaluator = [&Result, OcclusionHandler] (const TSharedPtr<FRenderCaptureMapEvaluator<FVector4f>>& Evaluator) { Result->AddEvaluator(Evaluator); OcclusionHandler->PushInfillRequired(true); };
565 Если (PendingBake.bDeviceDepth)
567   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::DeviceDepth>(DefaultColorSample, SceneCapture))
569 Если (PendingBake.bBaseColor)
571   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::BaseColor>(DefaultColorSample, SceneCapture))
573 Если (PendingBake.bCombinedMRS)
575   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::CombinedMRS>(DefaultColorSample, SceneCapture))
577 Если (PendingBake.bRoughness)
579   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::Roughness>(DefaultColorSample, SceneCapture))
581 Если (PendingBake.bMetallic)
583   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::Metallic>(DefaultColorSample, SceneCapture))
585 Если (PendingBake.bSpecular)
587   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::Specular>(DefaultColorSample, SceneCapture))
589 Если (PendingBake.bEmissive)
591   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::Emissive>(DefaultColorSample, SceneCapture))
593 Если (PendingBake.bOpacity)
595   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::Opacity>(DefaultColorSample, SceneCapture))
597 Если (PendingBake.bSubsurfaceColor)
599   Вызывает AddColorEvaluator(MakeColorEvaluator<ERenderCaptureType::SubsurfaceColor>(DefaultColorSample, SceneCapture))
601 Если (PendingBake.bWorldNormal)
604   Вызывает check(SceneCapture->GetCaptureTypeStatus(ERenderCaptureType::WorldNormal) == FSceneCapturePhotoSet::ECaptureTypeStatus::Computed)
606   Объявляет — TSharedPtr<FRenderCaptureMapEvaluator<FVector3f>> Evaluator = MakeShared<FRenderCaptureMapEvaluator<FVector3f>>();
608   Записывает в Evaluator->Channel значение ERenderCaptureChannel::WorldNormal
610   Записывает в Evaluator->DefaultResult значение DefaultNormal
612   Записывает в Evaluator->EvaluateSampleCallback значение [SceneCapture, BaseMeshTangents, DefaultColorSample](const FMeshMapEvaluator::FCorrespondenceSample& Sample) { const int32 TriangleID = Sample.BaseSample.TriangleIndex; const FVector3d BaryCoords = Sample.BaseSample.BaryCoords; const int PhotoIndex = Sample.DetailTriID; const FVector2d PhotoCoords(Sample.DetailBaryCoords.X, Sample.DetailBaryCoords.Y); const FVector4f NormalColor = SceneCapture->ComputeSampleNearest<ERenderCaptureType::WorldNormal>(PhotoIndex, PhotoCoords, DefaultColorSample); // Map from color components [0,1] to normal components [-1,1] const FVector3f WorldSpaceNormal( (NormalColor.X - 0.5f) * 2.0f, (NormalColor.Y - 0.5f) * 2.0f, (NormalColor.Z - 0.5f) * 2.0f); // Get tangents on base mesh FVector3d BaseTangentX, BaseTangentY; BaseMeshTangents->GetInterpolatedTriangleTangent(TriangleID, BaryCoords, BaseTangentX, BaseTangentY); // Compute normal in tangent space const FVector3f TangentSpaceNormal( (float)WorldSpaceNormal.Dot(FVector3f(BaseTangentX)), (float)WorldSpaceNormal.Dot(FVector3f(BaseTangentY)), (float)WorldSpaceNormal.Dot(FVector3f(Sample.BaseNormal))); return TangentSpaceNormal; }
640   Записывает в Evaluator->EvaluateColorCallback значение [](const int DataIdx, float*& In) { // Map normal space [-1,1] to color space [0,1] const FVector3f Normal(In[0], In[1], In[2]); const FVector3f Color = (Normal + FVector3f::One()) * 0.5f; const FVector4f Out(Color.X, Color.Y, Color.Z, 1.0f); In += 3; return Out; }
650   Вызывает Result->AddEvaluator(Evaluator)
654   Вызывает OcclusionHandler->PushInfillRequired(false)
657 Возвращает Result
```

<a id="sym-671132"></a>

## UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 521 · function

```
UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50a02(bool bSampleValid, const FMeshMapEvaluator::FCorrespondenceSample& Sample, const FVector2d& UVPosition, const FVector2i& ImageCoords)
```

Лямбда AST · строки 521–523

```
520 Захват лямбды — [OcclusionHandler]
522 Вызывает OcclusionHandler->RegisterSample(ImageCoords, bSampleValid)
```

<a id="sym-671133"></a>

## UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 526 · function

```
UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50b02(TArray<TUniquePtr<TImageBuilder<FVector4f>>>& BakeResults)
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [OcclusionHandler]
527 Вызывает OcclusionHandler->ComputeAndApplyInfill(BakeResults)
```

<a id="sym-671134"></a>

## UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 560 · function

```
UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50c02(const TSharedPtr<FRenderCaptureMapEvaluator<FVector4f>>& Evaluator)
```

Лямбда AST · строки 560–563

```
559 Захват лямбды — [&Result, OcclusionHandler]
561 Вызывает Result->AddEvaluator(Evaluator)
562 Вызывает OcclusionHandler->PushInfillRequired(true)
```

<a id="sym-671135"></a>

## UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 613 · function

```
UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50d02(const FMeshMapEvaluator::FCorrespondenceSample& Sample)
```

Лямбда AST · строки 613–638

```
612 Захват лямбды — [SceneCapture, BaseMeshTangents, DefaultColorSample]
614 Объявляет — const int32 TriangleID = Sample.BaseSample.TriangleIndex;
615 Объявляет — const FVector3d BaryCoords = Sample.BaseSample.BaryCoords;
616 Объявляет — const int PhotoIndex = Sample.DetailTriID;
617 Объявляет — const FVector2d PhotoCoords(Sample.DetailBaryCoords.X, Sample.DetailBaryCoords.Y);
619 Объявляет — const FVector4f NormalColor = SceneCapture->ComputeSampleNearest<ERenderCaptureType::WorldNormal>(PhotoIndex, PhotoCoords, DefaultColorSample);
622 Объявляет — const FVector3f WorldSpaceNormal( (NormalColor.X - 0.5f) * 2.0f, (NormalColor.Y - 0.5f) * 2.0f, (NormalColor.Z - 0.5f) * 2.0f);
628 Объявляет — FVector3d BaseTangentX, BaseTangentY;
629 Вызывает BaseMeshTangents->GetInterpolatedTriangleTangent(TriangleID, BaryCoords, BaseTangentX, BaseTangentY)
632 Объявляет — const FVector3f TangentSpaceNormal( (float)WorldSpaceNormal.Dot(FVector3f(BaseTangentX)), (float)WorldSpaceNormal.Dot(FVector3f(BaseTangentY)), (float)WorldSpaceNormal.Dot(FVector3f(Sample.BaseNormal)));
637 Возвращает TangentSpaceNormal
```

<a id="sym-671136"></a>

## UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 641 · function

```
UE::Geometry::MakeRenderCaptureBaker::__anonf1add4a50e02(const int DataIdx, float*& In)
```

Лямбда AST · строки 641–648

```
640 Захват лямбды — []
643 Объявляет — const FVector3f Normal(In[0], In[1], In[2]);
644 Объявляет — const FVector3f Color = (Normal + FVector3f::One()) * 0.5f;
645 Объявляет — const FVector4f Out(Color.X, Color.Y, Color.Z, 1.0f);
646 Обновляет In операцией += с 3
647 Возвращает Out
```

<a id="sym-671137"></a>

## UE::Geometry::MakeRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 661 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FMeshMapBaker> UE::Geometry::MakeRenderCaptureBaker(FDynamicMesh3 * BaseMesh,TSharedPtr<UE::Geometry::FMeshTangentsd,ESPMode::ThreadSafe> BaseMeshTangents,TSharedPtr<TArray<int32>,ESPMode::ThreadSafe> BaseMeshUVCharts,FSceneCapturePhotoSet * SceneCapture,FSceneCapturePhotoSetSampler * Sampler,FRenderCaptureOptions Options,int32 TargetUVLayer,EBakeTextureResolution TextureImageSize,EBakeTextureSamplesPerPixel SamplesPerPixel,FRenderCaptureOcclusionHandler * OcclusionHandler)
```

Границы Ctags · строки 661–697

```
673 Объявляет — FRenderCaptureTypeFlags Flags;
675 Записывает в Flags.bBaseColor значение Options.bBakeBaseColor
676 Записывает в Flags.bRoughness значение Options.bBakeRoughness
677 Записывает в Flags.bMetallic значение Options.bBakeMetallic
678 Записывает в Flags.bSpecular значение Options.bBakeSpecular
679 Записывает в Flags.bEmissive значение Options.bBakeEmissive
680 Записывает в Flags.bWorldNormal значение Options.bBakeNormalMap
681 Записывает в Flags.bOpacity значение Options.bBakeOpacity
682 Записывает в Flags.bSubsurfaceColor значение Options.bBakeSubsurfaceColor
683 Записывает в Flags.bDeviceDepth значение Options.bBakeDeviceDepth
684 Записывает в Flags.bCombinedMRS значение Options.bUsePackedMRS
686 Возвращает MakeRenderCaptureBaker( BaseMesh, BaseMeshTangents, BaseMeshUVCharts, SceneCapture, Sampler, Flags, TargetUVLayer, TextureImageSize, SamplesPerPixel, OcclusionHandler)
```

<a id="sym-671138"></a>

## UE::Geometry::GetTexturesFromRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 701 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Geometry::GetTexturesFromRenderCaptureBaker(FMeshMapBaker & Baker,FRenderCaptureTextures & TexturesOut)
```

Границы Ctags · строки 701–840

```
704 Объявляет — constexpr bool bPopulateSourceData = false;
706 Объявляет — const int32 NumEval = Baker.NumEvaluators();
707 Цикл — for (int32 EvalIdx = 0; EvalIdx < NumEval; ++EvalIdx)
709   Объявляет — FMeshMapEvaluator* BaseEval = Baker.GetEvaluator(EvalIdx);
710   Вызывает check(BaseEval->DataLayout().Num() == 1)
711   Выбор ветви — switch (BaseEval->DataLayout()[0])
713     Ветка FMeshMapEvaluator::EComponents::Float4
716       Объявляет — FRenderCaptureMapEvaluator<FVector4f>* Eval = static_cast<FRenderCaptureMapEvaluator<FVector4f>*>(BaseEval);
717       Объявляет — TUniquePtr<TImageBuilder<FVector4f>> ImageBuilder = MoveTemp(Baker.GetBakeResults(EvalIdx)[0]);
719       Если (ensure(ImageBuilder.IsValid()) == false)
719         Завершает вызов без значения
721       Выбор ветви — switch (Eval->Channel)
723         Ветка ERenderCaptureChannel::BaseColor
725           Записывает в TexturesOut.BaseColorMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::Color, true, bPopulateSourceData)
730           Выходит из ближайшего цикла или switch — break;
732         Ветка ERenderCaptureChannel::SubsurfaceColor
737           Записывает в TexturesOut.SubsurfaceColorMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::Color, false, bPopulateSourceData)
742           Выходит из ближайшего цикла или switch — break;
744         Ветка ERenderCaptureChannel::Opacity
746           Записывает в TexturesOut.OpacityMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::ColorLinear, false, bPopulateSourceData)
751           Выходит из ближайшего цикла или switch — break;
753         Ветка ERenderCaptureChannel::Roughness
755           Записывает в TexturesOut.RoughnessMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::Roughness, false, bPopulateSourceData)
760           Выходит из ближайшего цикла или switch — break;
762         Ветка ERenderCaptureChannel::Metallic
764           Записывает в TexturesOut.MetallicMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::Metallic, false, bPopulateSourceData)
769           Выходит из ближайшего цикла или switch — break;
771         Ветка ERenderCaptureChannel::Specular
773           Записывает в TexturesOut.SpecularMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::Specular, false, bPopulateSourceData)
778           Выходит из ближайшего цикла или switch — break;
780         Ветка ERenderCaptureChannel::Emissive
782           Записывает в TexturesOut.EmissiveMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::EmissiveHDR, false, bPopulateSourceData)
787           Записывает в TexturesOut.EmissiveMap->CompressionSettings значение TC_HDR_Compressed
788           Выходит из ближайшего цикла или switch — break;
790         Ветка ERenderCaptureChannel::CombinedMRS
792           Записывает в TexturesOut.PackedMRSMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::ColorLinear, false, bPopulateSourceData)
797           Выходит из ближайшего цикла или switch — break;
799         Ветка ERenderCaptureChannel::DeviceDepth
803           Выходит из ближайшего цикла или switch — break;
805         Ветка ERenderCaptureChannel::WorldNormal
808           Вызывает ensure(false)
809           Завершает вызов без значения
811         Ветка default
812           Вызывает ensure(false)
813           Завершает вызов без значения
816       Выходит из ближайшего цикла или switch — break;
818     Ветка FMeshMapEvaluator::EComponents::Float3
821       Объявляет — FRenderCaptureMapEvaluator<FVector3f>* Eval = static_cast<FRenderCaptureMapEvaluator<FVector3f>*>(BaseEval);
822       Объявляет — TUniquePtr<TImageBuilder<FVector4f>> ImageBuilder = MoveTemp(Baker.GetBakeResults(EvalIdx)[0]);
824       Если (ensure(ImageBuilder.IsValid()) == false)
824         Завершает вызов без значения
825       Если (ensure(Eval->Channel == ERenderCaptureChannel::WorldNormal) == false)
825         Завершает вызов без значения
827       Записывает в TexturesOut.NormalMap значение FTexture2DBuilder::BuildTextureFromImage( *ImageBuilder, FTexture2DBuilder::ETextureType::NormalMap, false, bPopulateSourceData)
833       Выходит из ближайшего цикла или switch — break;
835     Ветка default
836       Вызывает ensure(false)
837       Завершает вызов без значения
```

<a id="sym-671139"></a>

## UE::Geometry::ConfigureSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 848 · function

```
void UE::Geometry::ConfigureSceneCapture(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & Options,bool bAllowCancel)
```

Возвращает результат ConfigureSceneCapture с аргументами *SceneCapture, Actors, Options, bAllowCancel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 848–855

```
854 Возвращает ConfigureSceneCapture(*SceneCapture, Actors, Options, bAllowCancel)
```

<a id="sym-671140"></a>

## UE::Geometry::UpdateSceneCapture

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 857 · function

```
UE::Geometry::FRenderCaptureTypeFlags UE::Geometry::UpdateSceneCapture(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const TArray<TObjectPtr<AActor>> & Actors,const FSceneCaptureConfig & DesiredConfig,bool bAllowCancel)
```

Возвращает результат UpdateSceneCapture с аргументами *SceneCapture, Actors, DesiredConfig, bAllowCancel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 857–864

```
863 Возвращает UpdateSceneCapture(*SceneCapture, Actors, DesiredConfig, bAllowCancel)
```

<a id="sym-671141"></a>

## UE::Geometry::GetSceneCaptureConfig

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 866 · function

```
FSceneCaptureConfig UE::Geometry::GetSceneCaptureConfig(const TUniquePtr<FSceneCapturePhotoSet> & SceneCapture,const FSceneCapturePhotoSet::ECaptureTypeStatus QueryStatus)
```

Возвращает результат GetSceneCaptureConfig с аргументами *SceneCapture, QueryStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 866–871

```
870 Возвращает GetSceneCaptureConfig(*SceneCapture, QueryStatus)
```

<a id="sym-671142"></a>

## UE::Geometry::GetTexturesFromRenderCaptureBaker

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Baking/RenderCaptureFunctions.cpp, строка 873 · function

```
void UE::Geometry::GetTexturesFromRenderCaptureBaker(const TUniquePtr<FMeshMapBaker> & Baker,FRenderCaptureTextures & TexturesOut)
```

Передаёт управление GetTexturesFromRenderCaptureBaker с аргументами *Baker, TexturesOut. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 873–876

```
875 Вызывает GetTexturesFromRenderCaptureBaker(*Baker, TexturesOut)
```

<a id="sym-671143"></a>

## UVolumetricBrushStampIndicatorBuilder::BuildGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseGizmos/VolumetricBrushStampIndicator.cpp, строка 15 · function

```
UInteractiveGizmo * UVolumetricBrushStampIndicatorBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 15–19

```
17 Объявляет — UVolumetricBrushStampIndicator* NewGizmo = NewObject<UVolumetricBrushStampIndicator>(SceneState.GizmoManager);
18 Возвращает NewGizmo
```

<a id="sym-671144"></a>

## UVolumetricBrushStampIndicator::MakeBrushIndicatorMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseGizmos/VolumetricBrushStampIndicator.cpp, строка 21 · function

```
void UVolumetricBrushStampIndicator::MakeBrushIndicatorMesh(UInteractiveTool * ParentTool,UWorld * World)
```

AST · строки 21–52

```
23 Если (ensure(ParentTool))
25   Записывает в SphereMesh значение NewObject<UPreviewMesh>(ParentTool)
26   Если (SphereMesh)
28     Вызывает SphereMesh->CreateInWorld(World, FTransform::Identity)
29     Объявляет — UE::Geometry::FSphereGenerator SphereGen;
30     Записывает в SphereGen.NumPhi значение SphereGen.NumTheta = 32
31     Вызывает SphereGen.Generate()
32     Объявляет — FDynamicMesh3 Mesh(&SphereGen);
33     Вызывает SphereMesh->UpdatePreview(&Mesh)
35     Объявляет — UMaterialInstanceDynamic* BrushIndicatorMaterial = ToolSetupUtil::GetDefaultBrushVolumeMaterial(ParentTool->GetToolManager());
36     Если (BrushIndicatorMaterial)
38       Вызывает SphereMesh->SetMaterial(BrushIndicatorMaterial)
42     Если (UDynamicMeshComponent* DynamicComponent = Cast<UDynamicMeshComponent>(SphereMesh->GetRootComponent()))
44       Вызывает DynamicComponent->SetEnableRaytracing(false)
45       Вызывает SphereMesh->SetShadowsEnabled(false)
47     Записывает в AttachedComponent значение SphereMesh->GetRootComponent()
```

<a id="sym-671145"></a>

## UVolumetricBrushStampIndicator::GetPreviewMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseGizmos/VolumetricBrushStampIndicator.cpp, строка 54 · function

```
UPreviewMesh * UVolumetricBrushStampIndicator::GetPreviewMesh() const
```

AST · строки 54–62

```
56 Если (SphereMesh)
58   Возвращает SphereMesh
61 Возвращает nullptr
```

<a id="sym-671146"></a>

## UVolumetricBrushStampIndicator::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseGizmos/VolumetricBrushStampIndicator.cpp, строка 64 · function

```
void UVolumetricBrushStampIndicator::Shutdown()
```

AST · строки 64–71

```
66 Если (SphereMesh)
68   Вызывает SphereMesh->Disconnect()
70 Записывает в SphereMesh значение nullptr
```

<a id="sym-671147"></a>

## UVolumetricBrushStampIndicator::SetVolumetricBrushVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseGizmos/VolumetricBrushStampIndicator.cpp, строка 74 · function

```
void UVolumetricBrushStampIndicator::SetVolumetricBrushVisible(bool bInVisible)
```

AST · строки 74–80

```
76 Если (SphereMesh)
78   Вызывает SphereMesh->SetVisible(bInVisible)
```

<a id="sym-671148"></a>

## UVolumetricBrushStampIndicator::IsVolumetricBrushVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseGizmos/VolumetricBrushStampIndicator.cpp, строка 82 · function

```
bool UVolumetricBrushStampIndicator::IsVolumetricBrushVisible()
```

AST · строки 82–89

```
84 Если (SphereMesh)
86   Возвращает SphereMesh->IsVisible()
87 Операция — ;
88 Возвращает false
```

<a id="sym-671149"></a>

## UBaseCreateFromSelectedToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 35 · function

```
bool UBaseCreateFromSelectedToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 35–39

```
37 Объявляет — int32 ComponentCount = SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements());
38 Возвращает ComponentCount >= MinComponentsSupported() && (!MaxComponentsSupported().IsSet() || ComponentCount <= MaxComponentsSupported().GetValue())
```

<a id="sym-671150"></a>

## UBaseCreateFromSelectedToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 41 · function

```
UMultiSelectionMeshEditingTool * UBaseCreateFromSelectedToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 41–46

```
44 Вызывает check(false)
45 Возвращает nullptr
```

<a id="sym-671151"></a>

## UBaseCreateFromSelectedTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 53 · function

```
void UBaseCreateFromSelectedTool::Setup()
```

AST · строки 53–134

```
55 Вызывает UInteractiveTool::Setup()
58 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
60   Вызывает UE::ToolTarget::HideSourceObject(Targets[ComponentIdx])
65 Вызывает SetupProperties()
66 Записывает в TransformProperties значение NewObject<UTransformInputsToolProperties>(this)
67 Вызывает TransformProperties->RestoreProperties(this)
68 Вызывает AddToolPropertySource(TransformProperties)
70 Записывает в OutputTypeProperties значение NewObject<UCreateMeshObjectTypeProperties>(this)
71 Вызывает OutputTypeProperties->InitializeDefaultWithAuto()
72 Записывает в OutputTypeProperties->OutputType значение UCreateMeshObjectTypeProperties::AutoIdentifier
73 Вызывает OutputTypeProperties->RestoreProperties(this, TEXT("OutputTypeFromInputTool"))
74 Вызывает OutputTypeProperties->WatchProperty(OutputTypeProperties->OutputType, [this](FString) { OutputTypeProperties->UpdatePropertyVisibility(); })
75 Вызывает AddToolPropertySource(OutputTypeProperties)
77 Записывает в HandleSourcesProperties значение NewObject<UBaseCreateFromSelectedHandleSourceProperties>(this)
78 Вызывает HandleSourcesProperties->RestoreProperties(this)
79 Вызывает AddToolPropertySource(HandleSourcesProperties)
81 Если (SupportsCollisionTransfer())
83   Записывает в CollisionProperties значение NewObject<UBaseCreateFromSelectedCollisionProperties>(this)
84   Вызывает CollisionProperties->RestoreProperties(this)
85   Вызывает AddToolPropertySource(CollisionProperties)
88 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
89 Вызывает Preview->Setup(GetTargetWorld(), this)
90 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, nullptr)
92 Объявляет — int32 SourcesTriCount = 0;
93 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
95   Обновляет SourcesTriCount операцией += с UE::ToolTarget::GetTriangleCount(Targets[ComponentIdx])
97 Вызывает Preview->SetMaxActiveBackgroundTasksFromMeshSizeHeuristic(SourcesTriCount)
99 Вызывает SetPreviewCallbacks()
100 Вызывает Preview->OnMeshUpdated.AddLambda( [this](const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview) { UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning); } )
107 Вызывает SetTransformGizmos()
109 Вызывает ConvertInputsAndSetPreviewMaterials(true)
112 Записывает в HandleSourcesProperties->OutputNewName значение PrefixWithSourceNameIfSingleSelection(GetCreatedAssetName())
113 Вызывает HandleSourcesProperties->WatchProperty(HandleSourcesProperties->OutputWriteTo, [&](EBaseCreateFromSelectedTargetType NewType) { SetToolPropertySourceEnabled(OutputTypeProperties, (NewType == EBaseCreateFromSelectedTargetType::NewObject)); if (NewType == EBaseCreateFromSelectedTargetType::NewObject) { HandleSourcesProperties->OutputExistingName = TEXT(""); UpdateGizmoVisibility(); } else { int32 Index = (HandleSourcesProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : Targets.Num() - 1; HandleSourcesProperties->OutputExistingName = UE::Modeling::GetComponentAssetBaseName(UE::ToolTarget::GetTargetComponent(Targets[Index]), false); // Reset the hidden gizmo to its initial position const FTransform ComponentTransform = (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[Index]); TransformGizmos[Index]->SetNewGizmoTransform(ComponentTransform, true); UpdateGizmoVisibility(); } })
133 Вызывает Preview->InvalidateResult()
```

<a id="sym-671152"></a>

## UBaseCreateFromSelectedTool::Setup::__anonf39516c20102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 74 · function

```
UBaseCreateFromSelectedTool::Setup::__anonf39516c20102(FString)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Вызывает OutputTypeProperties->UpdatePropertyVisibility()
```

<a id="sym-671153"></a>

## UBaseCreateFromSelectedTool::Setup::__anonf39516c20202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 102 · function

```
UBaseCreateFromSelectedTool::Setup::__anonf39516c20202(const UMeshOpPreviewWithBackgroundCompute* UpdatedPreview)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Вызывает UpdateAcceptWarnings(UpdatedPreview->HaveEmptyResult() ? EAcceptWarning::EmptyForbidden : EAcceptWarning::NoWarning)
```

<a id="sym-671154"></a>

## UBaseCreateFromSelectedTool::Setup::__anonf39516c20302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 114 · function

```
UBaseCreateFromSelectedTool::Setup::__anonf39516c20302(EBaseCreateFromSelectedTargetType NewType)
```

Лямбда AST · строки 114–131

```
113 Захват лямбды — [&]
115 Вызывает SetToolPropertySourceEnabled(OutputTypeProperties, (NewType == EBaseCreateFromSelectedTargetType::NewObject))
116 Если (NewType == EBaseCreateFromSelectedTargetType::NewObject)
118   Записывает в HandleSourcesProperties->OutputExistingName значение TEXT("")
119   Вызывает UpdateGizmoVisibility()
121 Иначе
123   Объявляет — int32 Index = (HandleSourcesProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : Targets.Num() - 1;
124   Записывает в HandleSourcesProperties->OutputExistingName значение UE::Modeling::GetComponentAssetBaseName(UE::ToolTarget::GetTargetComponent(Targets[Index]), false)
127   Объявляет — const FTransform ComponentTransform = (FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[Index]);
128   Вызывает TransformGizmos[Index]->SetNewGizmoTransform(ComponentTransform, true)
129   Вызывает UpdateGizmoVisibility()
```

<a id="sym-671155"></a>

## UBaseCreateFromSelectedTool::GetHiddenGizmoIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 137 · function

```
int32 UBaseCreateFromSelectedTool::GetHiddenGizmoIndex() const
```

AST · строки 137–147

```
139 Если (HandleSourcesProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::NewObject)
141   Возвращает -1
143 Иначе
145   Возвращает (HandleSourcesProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : Targets.Num() - 1
```

<a id="sym-671156"></a>

## UBaseCreateFromSelectedTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 150 · function

```
void UBaseCreateFromSelectedTool::OnTick(float DeltaTime)
```

Передаёт управление Preview->Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-671157"></a>

## UBaseCreateFromSelectedTool::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 157 · function

```
void UBaseCreateFromSelectedTool::UpdateGizmoVisibility()
```

AST · строки 157–164

```
159 Цикл — for (int32 GizmoIndex = 0; GizmoIndex < TransformGizmos.Num(); GizmoIndex++)
161   Объявляет — UCombinedTransformGizmo* Gizmo = TransformGizmos[GizmoIndex];
162   Вызывает Gizmo->SetVisibility(TransformProperties->bShowTransformGizmo && GizmoIndex != GetHiddenGizmoIndex())
```

<a id="sym-671158"></a>

## UBaseCreateFromSelectedTool::SetTransformGizmos

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 168 · function

```
void UBaseCreateFromSelectedTool::SetTransformGizmos()
```

AST · строки 168–181

```
170 Объявляет — UInteractiveGizmoManager* GizmoManager = GetToolManager()->GetPairedGizmoManager();
172 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
174   Объявляет — UTransformProxy* Proxy = TransformProxies.Add_GetRef(NewObject<UTransformProxy>(this));
175   Объявляет — UCombinedTransformGizmo* Gizmo = TransformGizmos.Add_GetRef(UE::TransformGizmoUtil::Create3AxisTransformGizmo(GizmoManager, this));
176   Вызывает Proxy->SetTransform((FTransform) UE::ToolTarget::GetLocalToWorldTransform(Targets[ComponentIdx]))
177   Вызывает Gizmo->SetActiveTarget(Proxy, GetToolManager())
178   Вызывает Proxy->OnTransformChanged.AddUObject(this, &UBaseCreateFromSelectedTool::TransformChanged)
180 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671159"></a>

## UBaseCreateFromSelectedTool::TransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 184 · function

```
void UBaseCreateFromSelectedTool::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

Передаёт управление Preview->InvalidateResult без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает Preview->InvalidateResult()
```

<a id="sym-671160"></a>

## UBaseCreateFromSelectedTool::GetActionName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 190 · function

```
FText UBaseCreateFromSelectedTool::GetActionName() const
```

Возвращает результат LOCTEXT с аргументами "BaseCreateFromSelectedTool", "Generated Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает LOCTEXT("BaseCreateFromSelectedTool", "Generated Mesh")
```

<a id="sym-671161"></a>

## UBaseCreateFromSelectedTool::GetOutputMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 196 · function

```
TArray<UMaterialInterface * > UBaseCreateFromSelectedTool::GetOutputMaterials() const
```

AST · строки 196–199

```
198 Возвращает Preview->StandardMaterials
```

<a id="sym-671162"></a>

## UBaseCreateFromSelectedTool::GenerateAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 202 · function

```
void UBaseCreateFromSelectedTool::GenerateAsset(const FDynamicMeshOpResult & OpResult)
```

AST · строки 202–289

```
204 Если (OpResult.Mesh.Get() == nullptr)
204   Завершает вызов без значения
206 Объявляет — FTransform3d NewTransform;
207 Если (Targets.Num() == 1)
209   Объявляет — FTransform3d FromSourceComponentSpace = UE::ToolTarget::GetLocalToWorldTransform(Targets[0]);
210   Вызывает MeshTransforms::ApplyTransform(*OpResult.Mesh, OpResult.Transform, true)
211   Вызывает MeshTransforms::ApplyTransformInverse(*OpResult.Mesh, FromSourceComponentSpace, true)
212   Записывает в NewTransform значение UE::ToolTarget::GetLocalToWorldTransform(Targets[0])
214 Иначе
216   Объявляет — FVector3d Center = OpResult.Mesh->GetBounds().Center();
217   Объявляет — double Rescale = OpResult.Transform.GetScale().X;
218   Объявляет — FTransform3d LocalTransform(-Center * Rescale);
219   Вызывает LocalTransform.SetScale3D(FVector3d(Rescale, Rescale, Rescale))
220   Вызывает MeshTransforms::ApplyTransform(*OpResult.Mesh, LocalTransform, true)
221   Записывает в NewTransform значение OpResult.Transform
222   Вызывает NewTransform.SetScale3D(FVector3d::One())
223   Вызывает NewTransform.SetTranslation(NewTransform.GetTranslation() + NewTransform.TransformVector(Center * Rescale))
227 Объявляет — FString UseBaseName = HandleSourcesProperties->OutputNewName.Left(250);
228 Если (UseBaseName.IsEmpty())
230   Записывает в UseBaseName значение PrefixWithSourceNameIfSingleSelection(GetCreatedAssetName())
233 Объявляет — FCreateMeshObjectParams NewMeshObjectParams;
234 Записывает в NewMeshObjectParams.TargetWorld значение GetTargetWorld()
235 Записывает в NewMeshObjectParams.Transform значение (FTransform)NewTransform
236 Записывает в NewMeshObjectParams.BaseName значение UseBaseName
237 Записывает в NewMeshObjectParams.Materials значение GetOutputMaterials()
238 Вызывает NewMeshObjectParams.SetMesh(OpResult.Mesh.Get())
239 Если (OutputTypeProperties->OutputType == UCreateMeshObjectTypeProperties::AutoIdentifier)
241   Вызывает UE::ToolTarget::ConfigureCreateMeshObjectParams(Targets[0], NewMeshObjectParams)
243 Иначе
245   Вызывает OutputTypeProperties->ConfigureCreateMeshObjectParams(NewMeshObjectParams)
248 Объявляет — bool bOutputSupportsCustomCollision = NewMeshObjectParams.TypeHint != ECreateObjectTypeHint::Volume;
249 Если (SupportsCollisionTransfer() && CollisionProperties->bTransferCollision && bOutputSupportsCustomCollision)
251   Цикл — for (int32 TargetIdx = 0; TargetIdx < Targets.Num(); ++TargetIdx)
253     Если (!KeepCollisionFrom(TargetIdx))
255       Переходит к следующей итерации — continue;
257     Объявляет — UPrimitiveComponent* SourceComponent = UE::ToolTarget::GetTargetComponent(Targets[TargetIdx]);
258     Если (UE::Geometry::ComponentTypeSupportsCollision(SourceComponent, UE::Geometry::EComponentCollisionSupportLevel::ReadOnly))
260       Записывает в NewMeshObjectParams.bEnableCollision значение true
261       Объявляет — FComponentCollisionSettings CollisionSettings = UE::Geometry::GetCollisionSettings(SourceComponent);
263       Записывает в NewMeshObjectParams.CollisionMode значение (ECollisionTraceFlag)CollisionSettings.CollisionTypeFlag
265       Объявляет — FSimpleShapeSet3d ShapeSet;
266       Объявляет — FTransform Transform = FTransform::Identity;
267       Если (Targets.Num() > 1)
270         Записывает в Transform значение TransformProxies[TargetIdx]->GetTransform() * NewTransform.Inverse()
272       Если (UE::Geometry::GetCollisionShapes(SourceComponent, ShapeSet))
274         Если (!NewMeshObjectParams.CollisionShapeSet.IsSet())
276           Вызывает NewMeshObjectParams.CollisionShapeSet.Emplace()
278         Вызывает NewMeshObjectParams.CollisionShapeSet->Append(ShapeSet, Transform)
284 Объявляет — FCreateMeshObjectResult Result = UE::Modeling::CreateMeshObject(GetToolManager(), MoveTemp(NewMeshObjectParams));
285 Если (Result.IsOK() && Result.NewActor != nullptr)
287   Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), Result.NewActor)
```

<a id="sym-671163"></a>

## UBaseCreateFromSelectedTool::UpdateAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 293 · function

```
void UBaseCreateFromSelectedTool::UpdateAsset(const FDynamicMeshOpResult & Result,UToolTarget * UpdateTarget)
```

AST · строки 293–311

```
295 Вызывает check(Result.Mesh.Get() != nullptr)
297 Объявляет — FTransform3d TargetToWorld = UE::ToolTarget::GetLocalToWorldTransform(UpdateTarget);
299 Объявляет — FTransform3d ResultTransform = Result.Transform;
300 Вызывает MeshTransforms::ApplyTransform(*Result.Mesh, ResultTransform, true)
301 Вызывает MeshTransforms::ApplyTransformInverse(*Result.Mesh, TargetToWorld, true)
303 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(UpdateTarget, *Result.Mesh, true)
305 Объявляет — FComponentMaterialSet MaterialSet;
306 Записывает в MaterialSet.Materials значение GetOutputMaterials()
309 Вызывает Cast<IMaterialProvider>(UpdateTarget)->CommitMaterialSetUpdate(MaterialSet, true)
310 Вызывает Cast<IMaterialProvider>(UpdateTarget)->CommitMaterialSetUpdate(MaterialSet, false)
```

<a id="sym-671164"></a>

## UBaseCreateFromSelectedTool::PrefixWithSourceNameIfSingleSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 314 · function

```
FString UBaseCreateFromSelectedTool::PrefixWithSourceNameIfSingleSelection(const FString & AssetName) const
```

AST · строки 314–325

```
316 Если (Targets.Num() == 1)
318   Объявляет — FString CurName = UE::Modeling::GetComponentAssetBaseName(UE::ToolTarget::GetTargetComponent(Targets[0]));
319   Возвращает FString::Printf(TEXT("%s_%s"), *CurName, *AssetName)
321 Иначе
323   Возвращает AssetName
```

<a id="sym-671165"></a>

## UBaseCreateFromSelectedTool::OnPropertyModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 328 · function

```
void UBaseCreateFromSelectedTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 328–344

```
330 Если (Property && (Property->GetFName() == GET_MEMBER_NAME_CHECKED(UTransformInputsToolProperties, bShowTransformGizmo)))
332   Вызывает UpdateGizmoVisibility()
334 Иначе
334   Если (Property && ( PropertySet == HandleSourcesProperties ))
340   Иначе
342     Вызывает Preview->InvalidateResult()
```

<a id="sym-671166"></a>

## UBaseCreateFromSelectedTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 347 · function

```
void UBaseCreateFromSelectedTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 347–465

```
349 Вызывает SaveProperties()
350 Вызывает HandleSourcesProperties->SaveProperties(this)
351 Если (SupportsCollisionTransfer())
353   Вызывает CollisionProperties->SaveProperties(this)
355 Вызывает OutputTypeProperties->SaveProperties(this, TEXT("OutputTypeFromInputTool"))
356 Вызывает TransformProperties->SaveProperties(this)
358 Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
360 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
362   Вызывает UE::ToolTarget::ShowSourceObject(Targets[ComponentIdx])
365 Если (ShutdownType == EToolShutdownType::Accept)
371   Объявляет — constexpr bool bWorkaroundForCrashIfConvexAndMeshModifiedInSameTransaction = false;
372   Объявляет — bool bAlreadyOpenedMainTransaction = false;
373   Если (SupportsCollisionTransfer() && HandleSourcesProperties->OutputWriteTo != EBaseCreateFromSelectedTargetType::NewObject && Targets.Num() > 1)
375     Объявляет — int32 KeepTargetIndex = (HandleSourcesProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : (Targets.Num() - 1);
376     Объявляет — UPrimitiveComponent* TargetComponent = UE::ToolTarget::GetTargetComponent(Targets[KeepTargetIndex]);
378     Если (CollisionProperties->bTransferCollision && UE::Geometry::ComponentTypeSupportsCollision(TargetComponent, UE::Geometry::EComponentCollisionSupportLevel::ReadWrite))
380       Объявляет — bool bHasAddedShapes = false;
381       Объявляет — FSimpleShapeSet3d AccumulateShapes;
382       Вызывает UE::Geometry::GetCollisionShapes(TargetComponent, AccumulateShapes)
384       Объявляет — FTransform3d TargetToWorld = UE::ToolTarget::GetLocalToWorldTransform(Targets[KeepTargetIndex]);
385       Объявляет — FTransformSequence3d InvKeepTargetTransform;
386       Вызывает InvKeepTargetTransform.AppendInverse(TargetToWorld)
388       Цикл — for (int32 TargetIdx = 0; TargetIdx < Targets.Num(); ++TargetIdx)
390         Если (TargetIdx == KeepTargetIndex || !KeepCollisionFrom(TargetIdx))
392           Переходит к следующей итерации — continue;
394         Объявляет — UPrimitiveComponent* SourceComponent = UE::ToolTarget::GetTargetComponent(Targets[TargetIdx]);
395         Объявляет — FSimpleShapeSet3d ShapeSet;
396         Если (UE::Geometry::ComponentTypeSupportsCollision(SourceComponent, UE::Geometry::EComponentCollisionSupportLevel::ReadOnly) && UE::Geometry::GetCollisionShapes(SourceComponent, ShapeSet))
399           Записывает в bHasAddedShapes значение true
402           Объявляет — FTransformSequence3d TransformSeq;
403           Вызывает TransformSeq.Append(TransformProxies[TargetIdx]->GetTransform())
404           Вызывает TransformSeq.Append(InvKeepTargetTransform)
405           Вызывает AccumulateShapes.Append(ShapeSet, TransformSeq)
409       Если (bHasAddedShapes)
411         Объявляет — bool bWorkaroundNotNeeded = !bWorkaroundForCrashIfConvexAndMeshModifiedInSameTransaction | !Cast<UStaticMeshComponent>(TargetComponent);
412         Если (bWorkaroundNotNeeded)
416           Записывает в bAlreadyOpenedMainTransaction значение true
417           Вызывает GetToolManager()->BeginUndoTransaction(GetActionName())
419         Вызывает GetToolManager()->BeginUndoTransaction(FText::Format(LOCTEXT("SplitTransactionCollisionUpdatePart", "Update Collision ({0})"), GetActionName()))
420         Вызывает TargetComponent->Modify()
421         Объявляет — FComponentCollisionSettings Settings = GetCollisionSettings(TargetComponent);
422         Вызывает UE::Geometry::SetSimpleCollision(TargetComponent, &AccumulateShapes, Settings)
423         Вызывает GetToolManager()->EndUndoTransaction()
427   Если (!bAlreadyOpenedMainTransaction)
429     Вызывает GetToolManager()->BeginUndoTransaction(GetActionName())
433   Объявляет — AActor* KeepActor = nullptr;
434   Если (HandleSourcesProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::NewObject)
436     Вызывает GenerateAsset(Result)
438   Иначе
440     Объявляет — int32 TargetIndex = (HandleSourcesProperties->OutputWriteTo == EBaseCreateFromSelectedTargetType::FirstInputObject) ? 0 : (Targets.Num() - 1);
441     Записывает в KeepActor значение UE::ToolTarget::GetTargetActor(Targets[TargetIndex])
443     Вызывает UpdateAsset(Result, Targets[TargetIndex])
446   Объявляет — TArray<AActor*> Actors;
447   Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
449     Объявляет — AActor* Actor = UE::ToolTarget::GetTargetActor(Targets[ComponentIdx]);
450     Вызывает Actors.Add(Actor)
452   Вызывает HandleSourcesProperties->ApplyMethod(Actors, GetToolManager(), KeepActor)
454   Если (KeepActor != nullptr)
457     Вызывает ToolSelectionUtil::SetNewActorSelection(GetToolManager(), KeepActor)
460   Вызывает GetToolManager()->EndUndoTransaction()
463 Объявляет — UInteractiveGizmoManager* GizmoManager = GetToolManager()->GetPairedGizmoManager();
464 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
```

<a id="sym-671167"></a>

## UBaseCreateFromSelectedTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseCreateFromSelectedTool.cpp, строка 468 · function

```
bool UBaseCreateFromSelectedTool::CanAccept() const
```

AST · строки 468–471

```
470 Возвращает Super::CanAccept() && Preview->HaveValidNonEmptyResult()
```

<a id="sym-671168"></a>

## UBaseMeshProcessingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 35 · function

```
const FToolTargetTypeRequirements & UBaseMeshProcessingToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 35–44

```
37 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
43 Возвращает TypeRequirements
```

<a id="sym-671169"></a>

## UBaseMeshProcessingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 46 · function

```
bool UBaseMeshProcessingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 46–49

```
48 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-671170"></a>

## UBaseMeshProcessingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 51 · function

```
USingleTargetWithSelectionTool * UBaseMeshProcessingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST с фрагментами · строки 51–56

```
53 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MakeNewToolInstance(SceneState.ToolManager);
55 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-671171"></a>

## UBaseMeshProcessingTool::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 65 · function

```
void UBaseMeshProcessingTool::Setup()
```

AST · строки 65–165

```
67 Вызывает UInteractiveTool::Setup()
70 Объявляет — IPrimitiveComponentBackedTarget* TargetComponent = Cast<IPrimitiveComponentBackedTarget>(Target);
71 Вызывает TargetComponent->SetOwnerVisibility(false)
74 Вызывает ToolPropertyObjects.Add(this)
77 Записывает в InitialMesh значение UE::ToolTarget::GetDynamicMeshCopy(Target)
79 Если (RequiresScaleNormalization())
82   Объявляет — FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(InitialMesh);
83   Объявляет — double UnitScalingMeasure = FMathd::Max(0.01, FMathd::Sqrt(VolArea.Y / 6.0));
86   Объявляет — FAxisAlignedBox3d Bounds = InitialMesh.GetBounds();
87   Записывает в SrcTranslate значение Bounds.Center()
88   Вызывает MeshTransforms::Translate(InitialMesh, -SrcTranslate)
89   Записывает в SrcScale значение UnitScalingMeasure
90   Вызывает MeshTransforms::Scale(InitialMesh, (1.0 / SrcScale) * FVector3d::One(), FVector3d::Zero())
93   Записывает в OverrideTransform значение TargetComponent->GetWorldTransform()
94   Объявляет — FVector TranslateDelta = OverrideTransform.TransformVector((FVector)SrcTranslate);
95   Объявляет — FVector CurScale = OverrideTransform.GetScale3D();
96   Вызывает OverrideTransform.AddToTranslation(TranslateDelta)
97   Обновляет CurScale.X операцией *= с (float)SrcScale
98   Обновляет CurScale.Y операцией *= с (float)SrcScale
99   Обновляет CurScale.Z операцией *= с (float)SrcScale
100   Вызывает OverrideTransform.SetScale3D(CurScale)
102   Записывает в bIsScaleNormalizationApplied значение true
104 Иначе
106   Записывает в SrcTranslate значение FVector3d::Zero()
107   Записывает в SrcScale значение 1.0
108   Записывает в OverrideTransform значение TargetComponent->GetWorldTransform()
109   Записывает в bIsScaleNormalizationApplied значение false
113 Объявляет — TArray<TFuture<void>> PendingComputes;
116 Если (RequiresInitialVtxNormals())
118   Объявляет — TFuture<void> NormalsCompute = Async(EAsyncExecution::ThreadPool, [&]() { InitialVtxNormals = MakeShared<FMeshNormals>(&InitialMesh); InitialVtxNormals->ComputeVertexNormals(); });
122   Вызывает PendingComputes.Add(MoveTemp(NormalsCompute))
126 Если (RequiresInitialBoundaryLoops())
128   Объявляет — TFuture<void> LoopsCompute = Async(EAsyncExecution::ThreadPool, [&]() { InitialBoundaryLoops = MakeShared<FMeshBoundaryLoops>(&InitialMesh); });
131   Вызывает PendingComputes.Add(MoveTemp(LoopsCompute))
135 Записывает в Preview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this, "Preview")
136 Вызывает Preview->Setup(GetTargetWorld(), this)
137 Вызывает Preview->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
138 Вызывает Preview->SetMaxActiveBackgroundTasksFromMeshSizeHeuristic(InitialMesh.TriangleCount())
139 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Preview->PreviewMesh, Target)
141 Объявляет — FComponentMaterialSet MaterialSet;
142 Вызывает Cast<IMaterialProvider>(Target)->GetMaterialSet(MaterialSet)
143 Вызывает Preview->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
146 Вызывает Preview->SetWorkingMaterialDelay(0.75)
147 Вызывает Preview->PreviewMesh->SetTransform(OverrideTransform)
148 Вызывает Preview->PreviewMesh->UpdatePreview(&InitialMesh)
151 Вызывает Preview->SetVisibility(true)
153 Вызывает InitializeProperties()
154 Вызывает UpdateOptionalPropertyVisibility()
156 Перебор — for (TFuture<void>& Future : PendingComputes)
158   Вызывает Future.Wait()
162 Вызывает InvalidateResult()
164 Вызывает GetToolManager()->DisplayMessage( GetToolMessageString(), EToolMessageLevel::UserNotification)
```

<a id="sym-671172"></a>

## UBaseMeshProcessingTool::Setup::__anoncb0c25fb0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 118 · function

```
UBaseMeshProcessingTool::Setup::__anoncb0c25fb0102()
```

Лямбда AST · строки 118–121

```
118 Захват лямбды — [&]
119 Записывает в InitialVtxNormals значение MakeShared<FMeshNormals>(&InitialMesh)
120 Вызывает InitialVtxNormals->ComputeVertexNormals()
```

<a id="sym-671173"></a>

## UBaseMeshProcessingTool::Setup::__anoncb0c25fb0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 128 · function

```
UBaseMeshProcessingTool::Setup::__anoncb0c25fb0202()
```

Лямбда AST · строки 128–130

```
128 Захват лямбды — [&]
129 Записывает в InitialBoundaryLoops значение MakeShared<FMeshBoundaryLoops>(&InitialMesh)
```

<a id="sym-671174"></a>

## UBaseMeshProcessingTool::GetToolMessageString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 169 · function

```
FText UBaseMeshProcessingTool::GetToolMessageString() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает FText::GetEmpty()
```

<a id="sym-671175"></a>

## UBaseMeshProcessingTool::GetAcceptTransactionName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 174 · function

```
FText UBaseMeshProcessingTool::GetAcceptTransactionName() const
```

Возвращает результат LOCTEXT с аргументами "BaseMeshProcessingToolTransactionName", "Update Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает LOCTEXT("BaseMeshProcessingToolTransactionName", "Update Mesh")
```

<a id="sym-671176"></a>

## UBaseMeshProcessingTool::SavePropertySets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 181 · function

```
void UBaseMeshProcessingTool::SavePropertySets()
```

AST · строки 181–196

```
183 Перебор — for (FOptionalPropertySet& PropStruct : OptionalProperties)
185   Если (PropStruct.PropertySet.IsValid())
187     Вызывает PropStruct.PropertySet->SaveProperties(this)
191 Если (WeightMapPropertySet.IsValid())
193   Вызывает WeightMapPropertySet->SaveProperties(this)
```

<a id="sym-671177"></a>

## UBaseMeshProcessingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 200 · function

```
void UBaseMeshProcessingTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 200–239

```
202 Если (ShutdownType == EToolShutdownType::Accept && AreAllTargetsValid() == false)
204   Вызывает UE_LOGF(LogTemp, Error, "Tool Target has become Invalid (possibly it has been Force Deleted). Aborting Tool.")
205   Записывает в ShutdownType значение EToolShutdownType::Cancel
208 Вызывает OnShutdown(ShutdownType)
210 Вызывает SavePropertySets()
213 Вызывает Cast<IPrimitiveComponentBackedTarget>(Target)->SetOwnerVisibility(true)
215 Если (Preview != nullptr)
217   Объявляет — FDynamicMeshOpResult Result = Preview->Shutdown();
219   Если (ShutdownType == EToolShutdownType::Accept)
221     Вызывает GetToolManager()->BeginUndoTransaction(GetAcceptTransactionName())
223     Объявляет — FDynamicMesh3* DynamicMeshResult = Result.Mesh.Get();
224     Вызывает check(DynamicMeshResult != nullptr)
227     Если (bIsScaleNormalizationApplied)
229       Вызывает MeshTransforms::Scale(*DynamicMeshResult, FVector3d(SrcScale, SrcScale, SrcScale), FVector3d::Zero())
230       Вызывает MeshTransforms::Translate(*DynamicMeshResult, SrcTranslate)
233     Объявляет — bool bTopologyChanged = HasMeshTopologyChanged();
234     Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, *DynamicMeshResult, bTopologyChanged)
236     Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-671178"></a>

## UBaseMeshProcessingTool::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 241 · function

```
void UBaseMeshProcessingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление UpdateResult без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает UpdateResult()
```

<a id="sym-671179"></a>

## UBaseMeshProcessingTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 246 · function

```
void UBaseMeshProcessingTool::OnTick(float DeltaTime)
```

Передаёт управление Preview->Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает Preview->Tick(DeltaTime)
```

<a id="sym-671180"></a>

## UBaseMeshProcessingTool::InvalidateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 251 · function

```
void UBaseMeshProcessingTool::InvalidateResult()
```

AST · строки 251–255

```
253 Вызывает Preview->InvalidateResult()
254 Записывает в bResultValid значение false
```

<a id="sym-671181"></a>

## UBaseMeshProcessingTool::UpdateResult

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 257 · function

```
void UBaseMeshProcessingTool::UpdateResult()
```

AST · строки 257–265

```
259 Если (bResultValid)
261   Завершает вызов без значения
264 Записывает в bResultValid значение Preview->HaveValidResult()
```

<a id="sym-671182"></a>

## UBaseMeshProcessingTool::HasAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 267 · function

```
bool UBaseMeshProcessingTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–270

```
269 Возвращает true
```

<a id="sym-671183"></a>

## UBaseMeshProcessingTool::CanAccept

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 272 · function

```
bool UBaseMeshProcessingTool::CanAccept() const
```

AST · строки 272–275

```
274 Возвращает Super::CanAccept() && bResultValid && Preview->HaveValidNonEmptyResult()
```

<a id="sym-671184"></a>

## UBaseMeshProcessingTool::AddOptionalPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 280 · function

```
void UBaseMeshProcessingTool::AddOptionalPropertySet(UInteractiveToolPropertySet * PropSet,TUniqueFunction<bool ()> VisibilityFunc,TUniqueFunction<void ()> OnModifiedFunc,bool bChangeInvalidatesResult)
```

AST · строки 280–299

```
286 Вызывает AddToolPropertySource(PropSet)
287 Вызывает PropSet->RestoreProperties(this)
288 Вызывает SetToolPropertySourceEnabled(PropSet, false)
290 Объявляет — FOptionalPropertySet PropSetStruct;
291 Записывает в PropSetStruct.PropertySet значение PropSet
292 Записывает в PropSetStruct.IsVisible значение MoveTemp(VisibilityFunc)
293 Записывает в PropSetStruct.OnModifiedFunc значение MoveTemp(OnModifiedFunc)
294 Записывает в PropSetStruct.bInvalidateOnModify значение bChangeInvalidatesResult
295 Объявляет — int32 Index = OptionalProperties.Num();
296 Вызывает OptionalProperties.Add(MoveTemp(PropSetStruct))
298 Вызывает PropSet->GetOnModified().AddLambda([Index, this](UObject*, FProperty*) { OnOptionalPropSetModified(Index); } )
```

<a id="sym-671185"></a>

## UBaseMeshProcessingTool::AddOptionalPropertySet::__anoncb0c25fb0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 298 · function

```
UBaseMeshProcessingTool::AddOptionalPropertySet::__anoncb0c25fb0302(UObject*, FProperty*)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — [Index, this]
298 Вызывает OnOptionalPropSetModified(Index)
```

<a id="sym-671186"></a>

## UBaseMeshProcessingTool::OnOptionalPropSetModified

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 302 · function

```
void UBaseMeshProcessingTool::OnOptionalPropSetModified(int32 Index)
```

AST · строки 302–310

```
304 Объявляет — const FOptionalPropertySet& PropSetStruct = OptionalProperties[Index];
305 Вызывает PropSetStruct.OnModifiedFunc()
306 Если (PropSetStruct.bInvalidateOnModify)
308   Вызывает InvalidateResult()
```

<a id="sym-671187"></a>

## UBaseMeshProcessingTool::UpdateOptionalPropertyVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 313 · function

```
void UBaseMeshProcessingTool::UpdateOptionalPropertyVisibility()
```

AST · строки 313–330

```
315 Перебор — for (FOptionalPropertySet& PropStruct : OptionalProperties)
317   Если (PropStruct.PropertySet.IsValid())
319     Объявляет — bool bVisible = PropStruct.IsVisible();
320     Вызывает SetToolPropertySourceEnabled(PropStruct.PropertySet.Get(), bVisible)
324 Если (WeightMapPropertySet.IsValid())
326   Объявляет — bool bVisible = WeightMapPropertySetVisibleFunc();
327   Вызывает SetToolPropertySourceEnabled(WeightMapPropertySet.Get(), bVisible)
```

<a id="sym-671188"></a>

## UBaseMeshProcessingTool::GetInitialVtxNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 335 · function

```
TSharedPtr<FMeshNormals> & UBaseMeshProcessingTool::GetInitialVtxNormals()
```

Границы Ctags · строки 335–339

```
337 Вызывает checkf(InitialVtxNormals.IsValid(), TEXT("Initial Vertex Normals have not been computed - must return true from RequiresInitialVtxNormals()") )
338 Возвращает InitialVtxNormals
```

<a id="sym-671189"></a>

## UBaseMeshProcessingTool::GetInitialBoundaryLoops

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 341 · function

```
TSharedPtr<FMeshBoundaryLoops> & UBaseMeshProcessingTool::GetInitialBoundaryLoops()
```

Границы Ctags · строки 341–345

```
343 Вызывает checkf(InitialBoundaryLoops.IsValid(), TEXT("Initial Boundary Loops have not been computed - must return true from RequiresInitialBoundaryLoops()"))
344 Возвращает InitialBoundaryLoops
```

<a id="sym-671190"></a>

## UBaseMeshProcessingTool::SetupWeightMapPropertySet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 349 · function

```
void UBaseMeshProcessingTool::SetupWeightMapPropertySet(UWeightMapSetProperties * Properties)
```

AST · строки 349–364

```
351 Вызывает AddToolPropertySource(Properties)
352 Вызывает Properties->RestoreProperties(this)
353 Записывает в WeightMapPropertySet значение Properties
356 Вызывает Properties->InitializeFromMesh(UE::ToolTarget::GetMeshDescription(Target))
358 Вызывает Properties->WatchProperty(Properties->WeightMap, [&](FName) { OnSelectedWeightMapChanged(true); })
360 Вызывает Properties->WatchProperty(Properties->bInvertWeightMap, [&](bool) { OnSelectedWeightMapChanged(true); })
363 Вызывает OnSelectedWeightMapChanged(false)
```

<a id="sym-671191"></a>

## UBaseMeshProcessingTool::SetupWeightMapPropertySet::__anoncb0c25fb0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 359 · function

```
UBaseMeshProcessingTool::SetupWeightMapPropertySet::__anoncb0c25fb0402(FName)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [&]
359 Вызывает OnSelectedWeightMapChanged(true)
```

<a id="sym-671192"></a>

## UBaseMeshProcessingTool::SetupWeightMapPropertySet::__anoncb0c25fb0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 361 · function

```
UBaseMeshProcessingTool::SetupWeightMapPropertySet::__anoncb0c25fb0502(bool)
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [&]
361 Вызывает OnSelectedWeightMapChanged(true)
```

<a id="sym-671193"></a>

## UBaseMeshProcessingTool::OnSelectedWeightMapChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 367 · function

```
void UBaseMeshProcessingTool::OnSelectedWeightMapChanged(bool bInvalidate)
```

AST · строки 367–391

```
369 Объявляет — TSharedPtr<FIndexedWeightMap1f> NewWeightMap = MakeShared<FIndexedWeightMap1f>();
372 Объявляет — bool bFound = UE::WeightMaps::GetVertexWeightMap(UE::ToolTarget::GetMeshDescription(Target), WeightMapPropertySet->WeightMap, *NewWeightMap, 1.0f);
373 Если (bFound && WeightMapPropertySet->bInvertWeightMap)
375   Вызывает NewWeightMap->InvertWeightMap()
380 Если (!bFound)
382   Вызывает WeightMapPropertySet->SetSelectedFromWeightMapIndex(-1)
385 Записывает в ActiveWeightMap значение NewWeightMap
387 Если (bInvalidate)
389   Вызывает InvalidateResult()
```

<a id="sym-671194"></a>

## UBaseMeshProcessingTool::HasActiveWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 394 · function

```
bool UBaseMeshProcessingTool::HasActiveWeightMap() const
```

AST · строки 394–397

```
396 Возвращает WeightMapPropertySet.IsValid() && WeightMapPropertySet->HasSelectedWeightMap()
```

<a id="sym-671195"></a>

## UBaseMeshProcessingTool::GetActiveWeightMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseMeshProcessingTool.cpp, строка 399 · function

```
TSharedPtr<FIndexedWeightMap1f> & UBaseMeshProcessingTool::GetActiveWeightMap()
```

Границы Ctags · строки 399–403

```
401 Вызывает checkf(ActiveWeightMap.IsValid(), TEXT("Weight Map has not been initialized - must call SetupWeightMapPropertySet() in property set"))
402 Возвращает ActiveWeightMap
```

<a id="sym-671196"></a>

## UBaseVoxelTool::SetupProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseVoxelTool.cpp, строка 23 · function

```
void UBaseVoxelTool::SetupProperties()
```

AST · строки 23–29

```
25 Вызывает Super::SetupProperties()
26 Записывает в VoxProperties значение NewObject<UVoxelProperties>(this)
27 Вызывает VoxProperties->RestoreProperties(this)
28 Вызывает AddToolPropertySource(VoxProperties)
```

<a id="sym-671197"></a>

## UBaseVoxelTool::SaveProperties

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseVoxelTool.cpp, строка 32 · function

```
void UBaseVoxelTool::SaveProperties()
```

AST · строки 32–36

```
34 Вызывает Super::SaveProperties()
35 Вызывает VoxProperties->SaveProperties(this)
```

<a id="sym-671198"></a>

## UBaseVoxelTool::HasOpenBoundariesInMeshInputs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseVoxelTool.cpp, строка 38 · function

```
bool UBaseVoxelTool::HasOpenBoundariesInMeshInputs()
```

AST · строки 38–48

```
40 Цикл — for (int32 Idx = 0; Idx < OriginalDynamicMeshes.Num(); ++Idx)
42   Если (!OriginalDynamicMeshes[Idx]->IsClosed() && OriginalDynamicMeshes[Idx]->TriangleCount() > 0)
44     Возвращает true
47 Возвращает false
```

<a id="sym-671199"></a>

## UBaseVoxelTool::GetOutputMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseVoxelTool.cpp, строка 51 · function

```
TArray<UMaterialInterface * > UBaseVoxelTool::GetOutputMaterials() const
```

AST · строки 51–56

```
53 Объявляет — TArray<UMaterialInterface*> Materials;
54 Вызывает Materials.Add(LoadObject<UMaterial>(nullptr, TEXT("MATERIAL")))
55 Возвращает Materials
```

<a id="sym-671200"></a>

## UBaseVoxelTool::ConvertInputsAndSetPreviewMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/BaseVoxelTool.cpp, строка 59 · function

```
void UBaseVoxelTool::ConvertInputsAndSetPreviewMaterials(bool bSetPreviewMesh)
```

AST · строки 59–78

```
61 Вызывает OriginalDynamicMeshes.SetNum(Targets.Num())
63 Цикл — for (int ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
65   Записывает в OriginalDynamicMeshes[ComponentIdx] значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>()
66   Записывает в *OriginalDynamicMeshes[ComponentIdx] значение UE::ToolTarget::GetDynamicMeshCopy(Targets[ComponentIdx])
74 Вызывает Preview->ConfigureMaterials( ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager()), ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
```

<a id="sym-671201"></a>

## UMeshSurfacePointMeshEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MeshSurfacePointMeshEditingTool.cpp, строка 20 · function

```
const FToolTargetTypeRequirements & UMeshSurfacePointMeshEditingToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 20–29

```
22 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
28 Возвращает TypeRequirements
```

<a id="sym-671202"></a>

## UMeshSurfacePointMeshEditingToolBuilder::CreateNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MeshSurfacePointMeshEditingTool.cpp, строка 31 · function

```
UMeshSurfacePointTool * UMeshSurfacePointMeshEditingToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–34

```
33 Возвращает NewObject<UMeshSurfacePointTool>(SceneState.ToolManager)
```

<a id="sym-671203"></a>

## UMultiSelectionMeshEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 19 · function

```
const FToolTargetTypeRequirements & UMultiSelectionMeshEditingToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 19–28

```
21 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
27 Возвращает TypeRequirements
```

<a id="sym-671204"></a>

## UMultiSelectionMeshEditingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 30 · function

```
bool UMultiSelectionMeshEditingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 30–33

```
32 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) > 0
```

<a id="sym-671205"></a>

## UMultiSelectionMeshEditingToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 35 · function

```
UInteractiveTool * UMultiSelectionMeshEditingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 35–40

```
37 Объявляет — UMultiSelectionMeshEditingTool* NewTool = CreateNewTool(SceneState);
38 Вызывает InitializeNewTool(NewTool, SceneState)
39 Возвращает NewTool
```

<a id="sym-671206"></a>

## UMultiSelectionMeshEditingToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 42 · function

```
void UMultiSelectionMeshEditingToolBuilder::InitializeNewTool(UMultiSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 42–47

```
44 Объявляет — const TArray<TObjectPtr<UToolTarget>> Targets = SceneState.TargetManager->BuildAllSelectedTargetable(SceneState, GetTargetRequirements());
45 Вызывает NewTool->SetTargets(Targets)
46 Вызывает NewTool->SetWorld(SceneState.World)
```

<a id="sym-671207"></a>

## UMultiSelectionMeshEditingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 54 · function

```
void UMultiSelectionMeshEditingTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 54–58

```
56 Вызывает OnShutdown(ShutdownType)
57 Записывает в TargetWorld значение nullptr
```

<a id="sym-671208"></a>

## UMultiSelectionMeshEditingTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 60 · function

```
void UMultiSelectionMeshEditingTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-671209"></a>

## UMultiSelectionMeshEditingTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 65 · function

```
void UMultiSelectionMeshEditingTool::SetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в TargetWorld значение World
```

<a id="sym-671210"></a>

## UMultiSelectionMeshEditingTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 70 · function

```
UWorld * UMultiSelectionMeshEditingTool::GetTargetWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TargetWorld.Get()
```

<a id="sym-671211"></a>

## UMultiSelectionMeshEditingTool::GetMapToSharedSourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiSelectionMeshEditingTool.cpp, строка 76 · function

```
bool UMultiSelectionMeshEditingTool::GetMapToSharedSourceData(TArray<int32> & MapToFirstOccurrences)
```

AST · строки 76–109

```
78 Объявляет — bool bSharesSources = false;
79 Вызывает MapToFirstOccurrences.SetNumUninitialized(Targets.Num())
80 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
82   Записывает в MapToFirstOccurrences[ComponentIdx] значение -1
84 Цикл — for (int32 ComponentIdx = 0; ComponentIdx < Targets.Num(); ComponentIdx++)
86   Если (MapToFirstOccurrences[ComponentIdx] >= 0)
88     Переходит к следующей итерации — continue;
91   Записывает в MapToFirstOccurrences[ComponentIdx] значение ComponentIdx
93   Объявляет — IAssetBackedTarget* Target = Cast<IAssetBackedTarget>(Targets[ComponentIdx]);
94   Если (!Target)
96     Переходит к следующей итерации — continue;
98   Цикл — for (int32 VsIdx = ComponentIdx + 1; VsIdx < Targets.Num(); VsIdx++)
100     Объявляет — IAssetBackedTarget* OtherTarget = Cast<IAssetBackedTarget>(Targets[VsIdx]);
101     Если (OtherTarget && OtherTarget->GetSourceData() == Target->GetSourceData())
103       Записывает в bSharesSources значение true
104       Записывает в MapToFirstOccurrences[VsIdx] значение ComponentIdx
108 Возвращает bSharesSources
```

<a id="sym-671212"></a>

## UMultiTargetWithSelectionToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 27 · function

```
const FToolTargetTypeRequirements & UMultiTargetWithSelectionToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 27–36

```
29 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UMeshDescriptionCommitter::StaticClass(), UMeshDescriptionProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
35 Возвращает TypeRequirements
```

<a id="sym-671213"></a>

## UMultiTargetWithSelectionToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 38 · function

```
bool UMultiTargetWithSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 38–46

```
40 Если (RequiresInputSelection() && UE::Geometry::HaveAvailableGeometrySelection(SceneState) == false )
42   Возвращает false
45 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) > 0
```

<a id="sym-671214"></a>

## UMultiTargetWithSelectionToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 48 · function

```
UInteractiveTool * UMultiTargetWithSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 48–53

```
50 Объявляет — UMultiTargetWithSelectionTool* NewTool = CreateNewTool(SceneState);
51 Вызывает InitializeNewTool(NewTool, SceneState)
52 Возвращает NewTool
```

<a id="sym-671215"></a>

## UMultiTargetWithSelectionToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 55 · function

```
void UMultiTargetWithSelectionToolBuilder::InitializeNewTool(UMultiTargetWithSelectionTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 55–77

```
58 Объявляет — const TArray<TObjectPtr<UToolTarget>> Targets = SceneState.TargetManager->BuildAllSelectedTargetable(SceneState, GetTargetRequirements());
59 Объявляет — const int NumTargets = Targets.Num();
61 Вызывает NewTool->InitializeGeometrySelectionArrays(NumTargets)
62 Вызывает NewTool->SetTargets(Targets)
63 Вызывает NewTool->SetTargetWorld(SceneState.World)
65 Объявляет — TArray<UE::Geometry::FGeometrySelection> Selections;
66 Вызывает Selections.SetNum(NumTargets)
67 Цикл — for (int TargetIndex = 0; TargetIndex < NumTargets; TargetIndex++)
69   Объявляет — bool bHaveSelection = UE::Geometry::GetCurrentGeometrySelectionForTarget(SceneState, Targets[TargetIndex], Selections[TargetIndex]);
71   Если (bHaveSelection)
73     Вызывает NewTool->SetGeometrySelection(MoveTemp(Selections[TargetIndex]), TargetIndex)
```

<a id="sym-671216"></a>

## UMultiTargetWithSelectionTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 79 · function

```
void UMultiTargetWithSelectionTool::OnTick(float DeltaTime)
```

AST · строки 79–87

```
81 Вызывает Super::OnTick(DeltaTime)
83 Если (GeometrySelectionViz)
85   Вызывает UE::Geometry::UpdateGeometrySelectionVisualization(GeometrySelectionViz, GeometrySelectionVizProperties)
```

<a id="sym-671217"></a>

## UMultiTargetWithSelectionTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 90 · function

```
void UMultiTargetWithSelectionTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 90–96

```
92 Вызывает OnShutdown(ShutdownType)
93 Записывает в TargetWorld значение nullptr
95 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-671218"></a>

## UMultiTargetWithSelectionTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 98 · function

```
void UMultiTargetWithSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 98–109

```
100 Если (GeometrySelectionViz)
102   Вызывает GeometrySelectionViz->Disconnect()
105 Если (GeometrySelectionVizProperties)
107   Вызывает GeometrySelectionVizProperties->SaveProperties(this)
```

<a id="sym-671219"></a>

## UMultiTargetWithSelectionTool::SetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 111 · function

```
void UMultiTargetWithSelectionTool::SetTargetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в TargetWorld значение World
```

<a id="sym-671220"></a>

## UMultiTargetWithSelectionTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 116 · function

```
UWorld * UMultiTargetWithSelectionTool::GetTargetWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает TargetWorld.Get()
```

<a id="sym-671221"></a>

## UMultiTargetWithSelectionTool::InitializeGeometrySelectionArrays

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 121 · function

```
void UMultiTargetWithSelectionTool::InitializeGeometrySelectionArrays(const int NumTargets)
```

AST · строки 121–129

```
123 Вызывает GeometrySelectionArray.SetNum(NumTargets)
124 Вызывает GeometrySelectionBoolArray.SetNum(NumTargets)
125 Цикл — for (int BoolArrIndex = 0; BoolArrIndex < NumTargets; BoolArrIndex++)
127   Записывает в GeometrySelectionBoolArray[BoolArrIndex] значение false
```

<a id="sym-671222"></a>

## UMultiTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 133 · function

```
void UMultiTargetWithSelectionTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn,const int TargetIndex)
```

AST · строки 133–137

```
135 Записывает в GeometrySelectionArray[TargetIndex] значение SelectionIn
136 Записывает в GeometrySelectionBoolArray[TargetIndex] значение true
```

<a id="sym-671223"></a>

## UMultiTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 139 · function

```
void UMultiTargetWithSelectionTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn,const int TargetIndex)
```

AST · строки 139–143

```
141 Записывает в GeometrySelectionArray[TargetIndex] значение MoveTemp(SelectionIn)
142 Записывает в GeometrySelectionBoolArray[TargetIndex] значение true
```

<a id="sym-671224"></a>

## UMultiTargetWithSelectionTool::HasGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 145 · function

```
bool UMultiTargetWithSelectionTool::HasGeometrySelection(const int TargetIndex) const
```

Возвращает результат индексирования GeometrySelectionBoolArray значением TargetIndex. Проверка допустимости индекса внутри оператора [] зависит от типа GeometrySelectionBoolArray.

AST · строки 145–148

```
147 Возвращает GeometrySelectionBoolArray[TargetIndex]
```

<a id="sym-671225"></a>

## UMultiTargetWithSelectionTool::GetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 150 · function

```
const UE::Geometry::FGeometrySelection & UMultiTargetWithSelectionTool::GetGeometrySelection(const int TargetIndex) const
```

Возвращает результат индексирования GeometrySelectionArray значением TargetIndex. Проверка допустимости индекса внутри оператора [] зависит от типа GeometrySelectionArray.

Границы Ctags · строки 150–153

```
152 Возвращает GeometrySelectionArray[TargetIndex]
```

<a id="sym-671226"></a>

## UMultiTargetWithSelectionTool::HasAnyGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/MultiTargetWithSelectionTool.cpp, строка 155 · function

```
bool UMultiTargetWithSelectionTool::HasAnyGeometrySelection() const
```

AST · строки 155–163

```
157 Объявляет — bool bHasGeometrySelectedAcrossAllTargets = false;
158 Перебор — for (const bool bGeoSelectedPerTarget : GeometrySelectionBoolArray)
160   Записывает в bHasGeometrySelectedAcrossAllTargets значение bHasGeometrySelectedAcrossAllTargets || bGeoSelectedPerTarget
162 Возвращает bHasGeometrySelectedAcrossAllTargets
```

<a id="sym-671227"></a>

## USingleSelectionMeshEditingToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 19 · function

```
const FToolTargetTypeRequirements & USingleSelectionMeshEditingToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 19–28

```
21 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
27 Возвращает TypeRequirements
```

<a id="sym-671228"></a>

## USingleSelectionMeshEditingToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 30 · function

```
bool USingleSelectionMeshEditingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 30–33

```
32 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-671229"></a>

## USingleSelectionMeshEditingToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 35 · function

```
UInteractiveTool * USingleSelectionMeshEditingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 35–40

```
37 Объявляет — USingleSelectionMeshEditingTool* NewTool = CreateNewTool(SceneState);
38 Вызывает InitializeNewTool(NewTool, SceneState)
39 Возвращает NewTool
```

<a id="sym-671230"></a>

## USingleSelectionMeshEditingToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 42 · function

```
void USingleSelectionMeshEditingToolBuilder::InitializeNewTool(USingleSelectionMeshEditingTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 42–48

```
44 Объявляет — UToolTarget* Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
45 Вызывает check(Target)
46 Вызывает NewTool->SetTarget(Target)
47 Вызывает NewTool->SetWorld(SceneState.World)
```

<a id="sym-671231"></a>

## USingleSelectionMeshEditingTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 51 · function

```
void USingleSelectionMeshEditingTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 51–55

```
53 Вызывает OnShutdown(ShutdownType)
54 Записывает в TargetWorld значение nullptr
```

<a id="sym-671232"></a>

## USingleSelectionMeshEditingTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 57 · function

```
void USingleSelectionMeshEditingTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-671233"></a>

## USingleSelectionMeshEditingTool::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 62 · function

```
void USingleSelectionMeshEditingTool::SetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в TargetWorld значение World
```

<a id="sym-671234"></a>

## USingleSelectionMeshEditingTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleSelectionMeshEditingTool.cpp, строка 67 · function

```
UWorld * USingleSelectionMeshEditingTool::GetTargetWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TargetWorld.Get()
```

<a id="sym-671235"></a>

## USingleTargetWithSelectionToolBuilder::GetTargetRequirements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 27 · function

```
const FToolTargetTypeRequirements & USingleTargetWithSelectionToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 27–36

```
29 Объявляет — static FToolTargetTypeRequirements TypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass(), UPrimitiveComponentBackedTarget::StaticClass() });
35 Возвращает TypeRequirements
```

<a id="sym-671236"></a>

## USingleTargetWithSelectionToolBuilder::CanBuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 38 · function

```
bool USingleTargetWithSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 38–46

```
40 Если (RequiresInputSelection() && UE::Geometry::HaveAvailableGeometrySelection(SceneState) == false )
42   Возвращает false
45 Возвращает SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1
```

<a id="sym-671237"></a>

## USingleTargetWithSelectionToolBuilder::BuildTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 48 · function

```
UInteractiveTool * USingleTargetWithSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 48–53

```
50 Объявляет — USingleTargetWithSelectionTool* NewTool = CreateNewTool(SceneState);
51 Вызывает InitializeNewTool(NewTool, SceneState)
52 Возвращает NewTool
```

<a id="sym-671238"></a>

## USingleTargetWithSelectionToolBuilder::InitializeNewTool

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 55 · function

```
void USingleTargetWithSelectionToolBuilder::InitializeNewTool(USingleTargetWithSelectionTool * NewTool,const FToolBuilderState & SceneState) const
```

AST · строки 55–69

```
57 Объявляет — UToolTarget* Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
58 Вызывает check(Target)
59 Вызывает NewTool->SetTarget(Target)
60 Вызывает NewTool->SetTargetWorld(SceneState.World)
62 Объявляет — UE::Geometry::FGeometrySelection Selection;
63 Объявляет — bool bHaveSelection = UE::Geometry::GetCurrentGeometrySelectionForTarget(SceneState, Target, Selection);
64 Если (bHaveSelection)
66   Вызывает NewTool->SetGeometrySelection(MoveTemp(Selection))
```

<a id="sym-671239"></a>

## USingleTargetWithSelectionTool::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 71 · function

```
void USingleTargetWithSelectionTool::OnTick(float DeltaTime)
```

AST · строки 71–79

```
73 Вызывает Super::OnTick(DeltaTime)
75 Если (GeometrySelectionViz)
77   Вызывает UE::Geometry::UpdateGeometrySelectionVisualization(GeometrySelectionViz, GeometrySelectionVizProperties)
```

<a id="sym-671240"></a>

## USingleTargetWithSelectionTool::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 82 · function

```
void USingleTargetWithSelectionTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 82–88

```
84 Вызывает OnShutdown(ShutdownType)
85 Записывает в TargetWorld значение nullptr
87 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-671241"></a>

## USingleTargetWithSelectionTool::OnShutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 90 · function

```
void USingleTargetWithSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 90–101

```
92 Если (GeometrySelectionViz)
94   Вызывает GeometrySelectionViz->Disconnect()
97 Если (GeometrySelectionVizProperties)
99   Вызывает GeometrySelectionVizProperties->SaveProperties(this)
```

<a id="sym-671242"></a>

## USingleTargetWithSelectionTool::SetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 103 · function

```
void USingleTargetWithSelectionTool::SetTargetWorld(UWorld * World)
```

Выполняет присваивание TargetWorld из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в TargetWorld значение World
```

<a id="sym-671243"></a>

## USingleTargetWithSelectionTool::GetTargetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 108 · function

```
UWorld * USingleTargetWithSelectionTool::GetTargetWorld()
```

Возвращает результат TargetWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает TargetWorld.Get()
```

<a id="sym-671244"></a>

## USingleTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 114 · function

```
void USingleTargetWithSelectionTool::SetGeometrySelection(const UE::Geometry::FGeometrySelection & SelectionIn)
```

AST · строки 114–118

```
116 Записывает в GeometrySelection значение SelectionIn
117 Записывает в bGeometrySelectionInitialized значение true
```

<a id="sym-671245"></a>

## USingleTargetWithSelectionTool::SetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 120 · function

```
void USingleTargetWithSelectionTool::SetGeometrySelection(UE::Geometry::FGeometrySelection && SelectionIn)
```

AST · строки 120–124

```
122 Записывает в GeometrySelection значение MoveTemp(SelectionIn)
123 Записывает в bGeometrySelectionInitialized значение true
```

<a id="sym-671246"></a>

## USingleTargetWithSelectionTool::HasGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 126 · function

```
bool USingleTargetWithSelectionTool::HasGeometrySelection() const
```

AST · строки 126–129

```
128 Возвращает bGeometrySelectionInitialized
```

<a id="sym-671247"></a>

## USingleTargetWithSelectionTool::GetGeometrySelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/BaseTools/SingleTargetWithSelectionTool.cpp, строка 131 · function

```
const UE::Geometry::FGeometrySelection & USingleTargetWithSelectionTool::GetGeometrySelection() const
```

Границы Ctags · строки 131–134

```
133 Возвращает GeometrySelection
```

<a id="sym-671248"></a>

## UDynamicMeshReplacementChangeTarget::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/DynamicMeshChangeTarget.cpp, строка 10 · function

```
void UDynamicMeshReplacementChangeTarget::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

AST · строки 10–14

```
12 Записывает в Mesh значение Change->GetMesh(bRevert)
13 Вызывает OnMeshChanged.Broadcast()
```

<a id="sym-671249"></a>

## UDynamicMeshReplacementChangeTarget::ReplaceMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/DynamicMeshChangeTarget.cpp, строка 16 · function

```
TUniquePtr<FMeshReplacementChange> UDynamicMeshReplacementChangeTarget::ReplaceMesh(const TSharedPtr<const FDynamicMesh3,ESPMode::ThreadSafe> & UpdateMesh)
```

AST · строки 16–21

```
18 Объявляет — TUniquePtr<FMeshReplacementChange> Change = MakeUnique<FMeshReplacementChange>(Mesh, UpdateMesh);
19 Записывает в Mesh значение UpdateMesh
20 Возвращает Change
```

<a id="sym-671250"></a>

## FDynamicMeshGroupEdit::ApplyToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 9 · function

```
void FDynamicMeshGroupEdit::ApplyToMesh(FDynamicMesh3 * Mesh,bool bRevert)
```

AST · строки 9–45

```
11 Объявляет — int32 NumTris = Triangles.Num();
12 Если (GroupLayerIndex < 0)
14   Если (ensure(Mesh->HasTriangleGroups()) == false)
14     Завершает вызов без значения
16   Цикл — for (int32 k = 0; k < NumTris; ++k)
18     Объявляет — int32 tid = Triangles[k];
19     Если (Mesh->IsTriangle(tid))
21       Объявляет — int32 SetGroup = (bRevert) ? OldGroups[k] : NewGroups[k];
22       Вызывает Mesh->SetTriangleGroup(tid, SetGroup)
26 Иначе
28   Если ( ensure(Mesh->HasAttributes()) == false || ensure(GroupLayerIndex <= Mesh->Attributes()->NumPolygroupLayers()) == false )
29     Завершает вызов без значения
31   Объявляет — FDynamicMeshPolygroupAttribute* PolygroupLayer = Mesh->Attributes()->GetPolygroupLayer(GroupLayerIndex);
32   Если (ensure(PolygroupLayer))
34     Цикл — for (int32 k = 0; k < NumTris; ++k)
36       Объявляет — int32 tid = Triangles[k];
37       Если (Mesh->IsTriangle(tid))
39         Объявляет — int32 SetGroup = (bRevert) ? OldGroups[k] : NewGroups[k];
40         Вызывает PolygroupLayer->SetValue(tid, SetGroup)
```

<a id="sym-671251"></a>

## FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 50 · function

```
FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder(FDynamicMesh3 * Mesh)
```

AST · строки 50–54

```
52 Записывает в PolygroupSet значение MakePimpl<UE::Geometry::FPolygroupSet>(Mesh)
53 Записывает в Edit значение MakeUnique<FDynamicMeshGroupEdit>()
```

<a id="sym-671252"></a>

## FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 56 · function

```
FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder(FDynamicMesh3 * Mesh,int32 GroupLayer)
```

AST · строки 56–65

```
58 Записывает в PolygroupSet значение MakePimpl<UE::Geometry::FPolygroupSet>(Mesh, GroupLayer)
60 Записывает в Edit значение MakeUnique<FDynamicMeshGroupEdit>()
61 Если (ensure(PolygroupSet->GetPolygroupIndex() != -1))
63   Записывает в Edit->GroupLayerIndex значение PolygroupSet->GetPolygroupIndex()
```

<a id="sym-671253"></a>

## FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 67 · function

```
FDynamicMeshGroupEditBuilder::FDynamicMeshGroupEditBuilder(UE::Geometry::FPolygroupSet * PolygroupSetIn)
```

AST · строки 67–76

```
69 Записывает в PolygroupSet значение MakePimpl<UE::Geometry::FPolygroupSet>(*PolygroupSetIn)
71 Записывает в Edit значение MakeUnique<FDynamicMeshGroupEdit>()
72 Если (PolygroupSet->GetPolygroupIndex() != -1)
74   Записывает в Edit->GroupLayerIndex значение PolygroupSet->GetPolygroupIndex()
```

<a id="sym-671254"></a>

## FDynamicMeshGroupEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 80 · function

```
void FDynamicMeshGroupEditBuilder::SaveTriangle(int32 TriangleID)
```

AST · строки 80–96

```
82 Объявляет — int32 NewGroupID = PolygroupSet->GetGroup(TriangleID);
83 Объявляет — const int32* NewIndex = SavedIndexMap.Find(TriangleID);
84 Если (NewIndex == nullptr)
86   Объявляет — int32 Index = Edit->Triangles.Num();
87   Вызывает SavedIndexMap.Add(TriangleID, Index)
88   Вызывает Edit->Triangles.Add(TriangleID)
89   Вызывает Edit->OldGroups.Add(NewGroupID)
90   Вызывает Edit->NewGroups.Add(NewGroupID)
92 Иначе
94   Записывает в Edit->NewGroups[*NewIndex] значение PolygroupSet->GetGroup(TriangleID)
```

<a id="sym-671255"></a>

## FDynamicMeshGroupEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 99 · function

```
void FDynamicMeshGroupEditBuilder::SaveTriangle(int32 TriangleID,int32 OldGroup,int32 NewGroup)
```

AST · строки 99–114

```
101 Объявляет — const int32* NewIndex = SavedIndexMap.Find(TriangleID);
102 Если (NewIndex == nullptr)
104   Объявляет — int32 Index = Edit->Triangles.Num();
105   Вызывает SavedIndexMap.Add(TriangleID, Index)
106   Вызывает Edit->Triangles.Add(TriangleID)
107   Вызывает Edit->OldGroups.Add(OldGroup)
108   Вызывает Edit->NewGroups.Add(NewGroup)
110 Иначе
112   Записывает в Edit->NewGroups[*NewIndex] значение NewGroup
```

<a id="sym-671256"></a>

## FMeshPolygroupChange::FMeshPolygroupChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 118 · function

```
FMeshPolygroupChange::FMeshPolygroupChange(TUniquePtr<FDynamicMeshGroupEdit> && GroupEditIn)
```

AST · строки 118–121

```
120 Записывает в GroupEdit значение MoveTemp(GroupEditIn)
```

<a id="sym-671257"></a>

## FMeshPolygroupChange::ApplyChangeToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshPolygroupChange.cpp, строка 123 · function

```
void FMeshPolygroupChange::ApplyChangeToMesh(FDynamicMesh3 * Mesh,bool bRevert) const
```

Передаёт управление GroupEdit->ApplyToMesh с аргументами Mesh, bRevert. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает GroupEdit->ApplyToMesh(Mesh, bRevert)
```

<a id="sym-671258"></a>

## FMeshSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshSelectionChange.cpp, строка 6 · function

```
void FMeshSelectionChange::Apply(UObject * Object)
```

AST · строки 6–18

```
8 Объявляет — UMeshSelectionSet* Selection = CastChecked<UMeshSelectionSet>(Object);
10 Если (bAdded)
12   Вызывает Selection->AddIndices(ElementType, Indices)
14 Иначе
16   Вызывает Selection->RemoveIndices(ElementType, Indices)
```

<a id="sym-671259"></a>

## FMeshSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshSelectionChange.cpp, строка 20 · function

```
void FMeshSelectionChange::Revert(UObject * Object)
```

AST · строки 20–32

```
22 Объявляет — UMeshSelectionSet* Selection = CastChecked<UMeshSelectionSet>(Object);
24 Если (bAdded)
26   Вызывает Selection->RemoveIndices(ElementType, Indices)
28 Иначе
30   Вызывает Selection->AddIndices(ElementType, Indices)
```

<a id="sym-671260"></a>

## FMeshSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshSelectionChange.cpp, строка 35 · function

```
FString FMeshSelectionChange::ToString() const
```

AST · строки 35–38

```
37 Возвращает FString(TEXT("Mesh Selection Change"))
```

<a id="sym-671261"></a>

## FMeshSelectionChangeBuilder::FMeshSelectionChangeBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshSelectionChange.cpp, строка 43 · function

```
FMeshSelectionChangeBuilder::FMeshSelectionChangeBuilder(EMeshSelectionElementType ElementType,bool bAdding)
```

AST · строки 43–48

```
45 Записывает в Change значение MakeUnique<FMeshSelectionChange>()
46 Записывает в Change->ElementType значение ElementType
47 Записывает в Change->bAdded значение bAdding
```

<a id="sym-671262"></a>

## FMeshSelectionChangeBuilder::Add

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshSelectionChange.cpp, строка 50 · function

```
void FMeshSelectionChangeBuilder::Add(int32 ElementID)
```

Передаёт управление Change->Indices.Add с аргументами ElementID. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Change->Indices.Add(ElementID)
```

<a id="sym-671263"></a>

## FMeshSelectionChangeBuilder::Add

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshSelectionChange.cpp, строка 57 · function

```
void FMeshSelectionChangeBuilder::Add(const TArray<int32> & Elements)
```

Передаёт управление Change->Indices.Append с аргументами Elements. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Change->Indices.Append(Elements)
```

<a id="sym-671264"></a>

## FMeshSelectionChangeBuilder::Add

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshSelectionChange.cpp, строка 62 · function

```
void FMeshSelectionChangeBuilder::Add(const TSet<int32> & Elements)
```

AST · строки 62–68

```
64 Перебор — for (int32 Index : Elements)
66   Вызывает Change->Indices.Add(Index)
```

<a id="sym-671265"></a>

## FDynamicMeshTriangleLabelEdit::ApplyToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshTriangleLabelChange.cpp, строка 8 · function

```
void FDynamicMeshTriangleLabelEdit::ApplyToMesh(FDynamicMesh3 * Mesh,bool bRevert)
```

AST · строки 8–35

```
10 Если (!ensure(Mesh && LayerName != NAME_None))
12   Завершает вызов без значения
15 Объявляет — FDynamicMeshAttributeSet* Attributes = Mesh->Attributes();
16 Если (!ensure(Attributes))
18   Завершает вызов без значения
21 Объявляет — FDynamicMeshTriangleLabelAttribute* LabelAttribute = Attributes->FindTriangleLabelAttribute(LayerName);
22 Если (ensure(LabelAttribute))
24   Объявляет — const int32 NumTris = Triangles.Num();
25   Цикл — for (int32 k = 0; k < NumTris; ++k)
27     Объявляет — const int32 tid = Triangles[k];
28     Если (Mesh->IsTriangle(tid) && IsTriangleIndexValid(k, bRevert))
30       Объявляет — const FName Label = (bRevert) ? OldLabels[k] : NewLabels[k];
31       Вызывает LabelAttribute->SetValue(tid, Label)
```

<a id="sym-671266"></a>

## FDynamicMeshTriangleLabelEdit::IsTriangleIndexValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshTriangleLabelChange.cpp, строка 37 · function

```
bool FDynamicMeshTriangleLabelEdit::IsTriangleIndexValid(const int32 TriangleIndex,const bool bRevert) const
```

AST · строки 37–40

```
39 Возвращает bRevert ? OldLabels.IsValidIndex(TriangleIndex) : NewLabels.IsValidIndex(TriangleIndex)
```

<a id="sym-671267"></a>

## FDynamicMeshTriangleLabelEditBuilder::FDynamicMeshTriangleLabelEditBuilder

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshTriangleLabelChange.cpp, строка 42 · function

```
FDynamicMeshTriangleLabelEditBuilder::FDynamicMeshTriangleLabelEditBuilder(FTriangleLabelAdapter * InAdapter)
```

AST · строки 42–47

```
43 Инициализирует — : Adapter(MakePimpl<FTriangleLabelAdapter>(*InAdapter)) , Edit(MakeUnique<FDynamicMeshTriangleLabelEdit>())
46 Записывает в Edit->LayerName значение InAdapter->GetLayerName()
```

<a id="sym-671268"></a>

## FDynamicMeshTriangleLabelEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshTriangleLabelChange.cpp, строка 49 · function

```
void FDynamicMeshTriangleLabelEditBuilder::SaveTriangle(int32 TriangleID)
```

AST · строки 49–66

```
51 Объявляет — FName NewGroupLabel = Adapter->GetValue(TriangleID);
53 Объявляет — const int32* NewIndex = SavedIndexMap.Find(TriangleID);
54 Если (NewIndex == nullptr)
56   Объявляет — int32 Index = Edit->Triangles.Num();
57   Вызывает SavedIndexMap.Add(TriangleID, Index)
58   Вызывает Edit->Triangles.Add(TriangleID)
59   Вызывает Edit->OldLabels.Add(NewGroupLabel)
60   Вызывает Edit->NewLabels.Add(NewGroupLabel)
62 Иначе
64   Записывает в Edit->NewLabels[*NewIndex] значение NewGroupLabel
```

<a id="sym-671269"></a>

## FDynamicMeshTriangleLabelEditBuilder::SaveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshTriangleLabelChange.cpp, строка 69 · function

```
void FDynamicMeshTriangleLabelEditBuilder::SaveTriangle(int32 TriangleID,FName OldLabel,FName NewLabel)
```

AST · строки 69–84

```
71 Объявляет — const int32* NewIndex = SavedIndexMap.Find(TriangleID);
72 Если (NewIndex == nullptr)
74   Объявляет — int32 Index = Edit->Triangles.Num();
75   Вызывает SavedIndexMap.Add(TriangleID, Index)
76   Вызывает Edit->Triangles.Add(TriangleID)
77   Вызывает Edit->OldLabels.Add(OldLabel)
78   Вызывает Edit->NewLabels.Add(NewLabel)
80 Иначе
82   Записывает в Edit->NewLabels[*NewIndex] значение NewLabel
```

<a id="sym-671270"></a>

## FMeshTriangleLabelChange::FMeshTriangleLabelChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshTriangleLabelChange.cpp, строка 86 · function

```
FMeshTriangleLabelChange::FMeshTriangleLabelChange(TUniquePtr<FDynamicMeshTriangleLabelEdit> && LabelEditIn)
```

AST · строки 86–88

```
87 Инициализирует — : LabelEdit(MoveTemp(LabelEditIn))
88 Пустое тело функции.
```

<a id="sym-671271"></a>

## FMeshTriangleLabelChange::ApplyChangeToMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Changes/MeshTriangleLabelChange.cpp, строка 90 · function

```
void FMeshTriangleLabelChange::ApplyChangeToMesh(FDynamicMesh3 * Mesh,bool bRevert) const
```

Передаёт управление LabelEdit->ApplyToMesh с аргументами Mesh, bRevert. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает LabelEdit->ApplyToMesh(Mesh, bRevert)
```

<a id="sym-671272"></a>

## UOctreeDynamicMeshComponent::UOctreeDynamicMeshComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 39 · function

```
UOctreeDynamicMeshComponent::UOctreeDynamicMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–54

```
40 Инициализирует — : Super(ObjectInitializer)
42 Записывает в PrimaryComponentTick.bCanEverTick значение false
44 Вызывает SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
46 Записывает в MeshObject значение CreateDefaultSubobject<UDynamicMesh>(TEXT("DynamicMesh"))
47 Записывает в MeshObjectChangedHandle значение MeshObject->OnMeshChanged().AddUObject(this, &UOctreeDynamicMeshComponent::OnMeshObjectChanged)
48 Записывает в PreMeshChangeHandle значение MeshObject->OnPreMeshChanged().AddUObject(this, &UOctreeDynamicMeshComponent::OnPreMeshObjectChanged)
51 Записывает в Octree значение MakeUnique<FDynamicMeshOctree3>()
52 Вызывает Octree->Initialize(GetMesh())
53 Записывает в OctreeCut значение MakeUnique<FDynamicMeshOctree3::FTreeCutSet>()
```

<a id="sym-671273"></a>

## UOctreeDynamicMeshComponent::SetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 58 · function

```
void UOctreeDynamicMeshComponent::SetMesh(UE::Geometry::FDynamicMesh3 && MoveMesh)
```

AST · строки 58–76

```
60 Вызывает MeshObject->SetMesh(MoveTemp(MoveMesh))
62 Объявляет — FAxisAlignedBox3d MeshBounds = GetMesh()->GetBounds(true);
63 Записывает в Octree значение MakeUnique<FDynamicMeshOctree3>()
64 Записывает в Octree->RootDimension значение MeshBounds.MaxDim() * 0.25
66 Вызывает Octree->Initialize(GetMesh())
68 Объявляет — FDynamicMeshOctree3::FStatistics Stats;
69 Вызывает Octree->ComputeStatistics(Stats)
72 Записывает в OctreeCut значение MakeUnique<FDynamicMeshOctree3::FTreeCutSet>()
73 Вызывает CutCellSetMap.Reset()
75 Вызывает NotifyMeshUpdated()
```

<a id="sym-671274"></a>

## UOctreeDynamicMeshComponent::ApplyTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 80 · function

```
void UOctreeDynamicMeshComponent::ApplyTransform(const FTransform3d & Transform,bool bInvert)
```

AST · строки 80–108

```
82 Если (bInvert)
84   Вызывает MeshTransforms::ApplyTransformInverse(*GetMesh(), Transform, true)
86 Иначе
88   Вызывает MeshTransforms::ApplyTransform(*GetMesh(), Transform, true)
91 Если (GetCurrentSceneProxy() != nullptr)
93   Записывает в Octree->ModifiedBounds значение FAxisAlignedBox3d( -TNumericLimits<float>::Max() * FVector3d::One(), TNumericLimits<float>::Max() * FVector3d::One())
96   Вызывает NotifyMeshUpdated()
98 Иначе
100   Объявляет — FAxisAlignedBox3d MeshBounds = GetMesh()->GetBounds(true);
101   Записывает в Octree значение MakeUnique<FDynamicMeshOctree3>()
102   Записывает в Octree->RootDimension значение MeshBounds.MaxDim() * 0.25
103   Вызывает Octree->Initialize(GetMesh())
104   Записывает в OctreeCut значение MakeUnique<FDynamicMeshOctree3::FTreeCutSet>()
105   Вызывает CutCellSetMap.Reset()
```

<a id="sym-671275"></a>

## UOctreeDynamicMeshComponent::NotifyMeshUpdated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 112 · function

```
void UOctreeDynamicMeshComponent::NotifyMeshUpdated()
```

AST · строки 112–201

```
114 Если (GetCurrentSceneProxy() != nullptr)
116   Объявляет — FAxisAlignedBox3d DirtyBox = Octree->ModifiedBounds;
117   Вызывает Octree->ResetModifiedBounds()
120   Объявляет — int TotalTriangleCount = 0;
121   Объявляет — int SpillTriangleCount = 0;
122   Объявляет — TArray<int32> SetsToUpdate;
125   Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateExisting)
126   Объявляет — FCriticalSection SetsLock;
127   Объявляет — int NumCutCells = CutCellSetMap.Num();
128   Вызывает ParallelFor(NumCutCells, [&](int i) { const FCutCellIndexSet& CutCellSet = CutCellSetMap[i]; if (Octree->TestCellIntersection(CutCellSet.CellRef, DirtyBox) == false) { return; } TArray<int32>& TriangleSet = TriangleDecomposition.GetIndexSetArray(CutCellSet.DecompSetID); TriangleSet.Reset(); Octree->CollectTriangles(CutCellSet.CellRef, [&TriangleSet](int TriangleID) { TriangleSet.Add(TriangleID); }); SetsLock.Lock(); TotalTriangleCount += TriangleSet.Num(); SetsToUpdate.Add(CutCellSet.DecompSetID); SetsLock.Unlock(); }, false)
151   Объявляет — TArray<FDynamicMeshOctree3::FCellReference> NewCutCells;
153   Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateCutSet)
154   Вызывает Octree->UpdateLevelCutSet(*OctreeCut, NewCutCells)
159   Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_CreateNew)
160   Перебор — for (const FDynamicMeshOctree3::FCellReference& CellRef : NewCutCells)
163     Объявляет — int32 IndexSetID = TriangleDecomposition.CreateNewIndexSet();
164     Объявляет — TArray<int32>& TriangleSet = TriangleDecomposition.GetIndexSetArray(IndexSetID);
165     Вызывает Octree->CollectTriangles(CellRef, [&TriangleSet](int TriangleID) { TriangleSet.Add(TriangleID); })
168     Обновляет TotalTriangleCount операцией += с TriangleSet.Num()
169     Объявляет — FCutCellIndexSet SetMapEntry = { CellRef, IndexSetID };
170     Вызывает CutCellSetMap.Add(SetMapEntry)
171     Вызывает SetsToUpdate.Add(IndexSetID)
177   Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateSpill)
178   Объявляет — TArray<int32>& SpillTriangleSet = TriangleDecomposition.GetIndexSetArray(SpillDecompSetID);
179   Вызывает SpillTriangleSet.Reset()
180   Вызывает Octree->CollectRootTriangles(*OctreeCut, [&SpillTriangleSet](int TriangleID) { SpillTriangleSet.Add(TriangleID); })
184   Вызывает Octree->CollectSpillTriangles( [&SpillTriangleSet](int TriangleID) { SpillTriangleSet.Add(TriangleID); })
188   Обновляет TotalTriangleCount операцией += с SpillTriangleSet.Num()
189   Обновляет SpillTriangleCount операцией += с SpillTriangleSet.Num()
190   Вызывает SetsToUpdate.Add(SpillDecompSetID)
196   Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateFromDecomp)
197   Вызывает GetCurrentSceneProxy()->UpdateFromDecomposition(TriangleDecomposition, SetsToUpdate)
```

<a id="sym-671276"></a>

## UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 129 · function

```
UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790102(int i)
```

Лямбда AST · строки 129–147

```
128 Захват лямбды — [&]
130 Объявляет — const FCutCellIndexSet& CutCellSet = CutCellSetMap[i];
132 Если (Octree->TestCellIntersection(CutCellSet.CellRef, DirtyBox) == false)
134   Завершает вызов без значения
137 Объявляет — TArray<int32>& TriangleSet = TriangleDecomposition.GetIndexSetArray(CutCellSet.DecompSetID);
138 Вызывает TriangleSet.Reset()
139 Вызывает Octree->CollectTriangles(CutCellSet.CellRef, [&TriangleSet](int TriangleID) { TriangleSet.Add(TriangleID); })
143 Вызывает SetsLock.Lock()
144 Обновляет TotalTriangleCount операцией += с TriangleSet.Num()
145 Вызывает SetsToUpdate.Add(CutCellSet.DecompSetID)
146 Вызывает SetsLock.Unlock()
```

<a id="sym-671277"></a>

## UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790102::__anon09db0c790202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 139 · function

```
UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790102::__anon09db0c790202(int TriangleID)
```

Лямбда AST · строки 139–141

```
139 Захват лямбды — [&TriangleSet]
140 Вызывает TriangleSet.Add(TriangleID)
```

<a id="sym-671278"></a>

## UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 165 · function

```
UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790302(int TriangleID)
```

Лямбда AST · строки 165–167

```
165 Захват лямбды — [&TriangleSet]
166 Вызывает TriangleSet.Add(TriangleID)
```

<a id="sym-671279"></a>

## UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 181 · function

```
UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790402(int TriangleID)
```

Лямбда AST · строки 181–183

```
181 Захват лямбды — [&SpillTriangleSet]
182 Вызывает SpillTriangleSet.Add(TriangleID)
```

<a id="sym-671280"></a>

## UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 185 · function

```
UOctreeDynamicMeshComponent::NotifyMeshUpdated::__anon09db0c790502(int TriangleID)
```

Лямбда AST · строки 185–187

```
185 Захват лямбды — [&SpillTriangleSet]
186 Вызывает SpillTriangleSet.Add(TriangleID)
```

<a id="sym-671281"></a>

## InitializeOctreeCutSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 206 · function

```
void InitializeOctreeCutSet(const FDynamicMesh3 & Mesh,const FDynamicMeshOctree3 & Octree,TUniquePtr<FDynamicMeshOctree3::FTreeCutSet> & CutSet)
```

AST · строки 206–226

```
208 Объявляет — int TriangleCount = Mesh.TriangleCount();
209 Если (TriangleCount < 50000)
211   Записывает в *CutSet значение Octree.BuildLevelCutSet(1)
212   Завершает вызов без значения
215 Объявляет — FDynamicMeshOctree3::FStatistics Stats;
216 Вызывает Octree.ComputeStatistics(Stats)
217 Объявляет — int MaxLevel = Stats.Levels;
219 Объявляет — int CutLevel = 0;
220 Цикл с условием — while ( CutLevel < MaxLevel-1 && Stats.LevelBoxCounts[CutLevel] < 200 && Stats.LevelBoxCounts[CutLevel+1] < 300)
222   Операция — CutLevel++
224 Записывает в *CutSet значение Octree.BuildLevelCutSet(CutLevel)
```

<a id="sym-671282"></a>

## UOctreeDynamicMeshComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 231 · function

```
FPrimitiveSceneProxy * UOctreeDynamicMeshComponent::CreateSceneProxy()
```

AST · строки 231–282

```
233 Вызывает check(GetCurrentSceneProxy() == nullptr)
235 Объявляет — FOctreeDynamicMeshSceneProxy* NewProxy = nullptr;
236 Если (GetMesh()->TriangleCount() > 0)
238   Записывает в NewProxy значение new FOctreeDynamicMeshSceneProxy(this)
240   Если (TriangleColorFunc != nullptr)
242     Записывает в NewProxy->MeshRenderBufferSetConverter.bUsePerTriangleColor значение true
243     Записывает в NewProxy->MeshRenderBufferSetConverter.PerTriangleColorFunc значение [this](const FDynamicMesh3* MeshIn, int TriangleID) { return GetTriangleColor(TriangleID); }
246   Записывает в OctreeCut значение MakeUnique<FDynamicMeshOctree3::FTreeCutSet>()
247   Вызывает CutCellSetMap.Reset()
248   Вызывает InitializeOctreeCutSet(*GetMesh(), *Octree, OctreeCut)
250   Записывает в TriangleDecomposition значение FArrayIndexSetsDecomposition()
252   Записывает в SpillDecompSetID значение TriangleDecomposition.CreateNewIndexSet()
254   Перебор — for (auto CellRef : OctreeCut->CutCells)
256     Объявляет — int32 IndexSetID = TriangleDecomposition.CreateNewIndexSet();
257     Объявляет — TArray<int32>& TriangleSet = TriangleDecomposition.GetIndexSetArray(IndexSetID);
258     Вызывает Octree->CollectTriangles(CellRef, [&TriangleSet](int TriangleID) { TriangleSet.Add(TriangleID); })
262     Объявляет — FCutCellIndexSet SetMapEntry = { CellRef, IndexSetID };
263     Вызывает CutCellSetMap.Add(SetMapEntry)
268   Объявляет — TArray<int32>& SpillTriangleSet = TriangleDecomposition.GetIndexSetArray(SpillDecompSetID);
269   Вызывает Octree->CollectRootTriangles(*OctreeCut, [&SpillTriangleSet](int TriangleID) { SpillTriangleSet.Add(TriangleID); })
273   Вызывает Octree->CollectSpillTriangles( [&SpillTriangleSet](int TriangleID) { SpillTriangleSet.Add(TriangleID); })
279   Вызывает NewProxy->InitializeFromDecomposition(TriangleDecomposition)
281 Возвращает NewProxy
```

<a id="sym-671283"></a>

## UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 243 · function

```
UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790602(const FDynamicMesh3* MeshIn, int TriangleID)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает GetTriangleColor(TriangleID)
```

<a id="sym-671284"></a>

## UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 258 · function

```
UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790702(int TriangleID)
```

Лямбда AST · строки 258–260

```
258 Захват лямбды — [&TriangleSet]
259 Вызывает TriangleSet.Add(TriangleID)
```

<a id="sym-671285"></a>

## UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 270 · function

```
UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790802(int TriangleID)
```

Лямбда AST · строки 270–272

```
270 Захват лямбды — [&SpillTriangleSet]
271 Вызывает SpillTriangleSet.Add(TriangleID)
```

<a id="sym-671286"></a>

## UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 274 · function

```
UOctreeDynamicMeshComponent::CreateSceneProxy::__anon09db0c790902(int TriangleID)
```

Лямбда AST · строки 274–276

```
274 Захват лямбды — [&SpillTriangleSet]
275 Вызывает SpillTriangleSet.Add(TriangleID)
```

<a id="sym-671287"></a>

## UOctreeDynamicMeshComponent::NotifyMaterialSetUpdated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 286 · function

```
void UOctreeDynamicMeshComponent::NotifyMaterialSetUpdated()
```

AST · строки 286–292

```
288 Если (GetCurrentSceneProxy() != nullptr)
290   Вызывает GetCurrentSceneProxy()->UpdatedReferencedMaterials()
```

<a id="sym-671288"></a>

## UOctreeDynamicMeshComponent::GetTriangleColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 297 · function

```
FColor UOctreeDynamicMeshComponent::GetTriangleColor(int TriangleID)
```

AST · строки 297–305

```
299 Если (TriangleColorFunc != nullptr)
301   Возвращает TriangleColorFunc(GetMesh(), TriangleID)
304 Возвращает (TriangleID % 2 == 0) ? FColor::Red : FColor::White
```

<a id="sym-671289"></a>

## UOctreeDynamicMeshComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 309 · function

```
FBoxSphereBounds UOctreeDynamicMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 309–318

```
312 Объявляет — FBox BoundingBox(ForceInit);
313 Перебор — for ( FVector3d Vertex : GetMesh()->VerticesItr() )
315   Обновляет BoundingBox операцией += с LocalToWorld.TransformPosition((FVector)Vertex)
317 Возвращает FBoxSphereBounds(BoundingBox)
```

<a id="sym-671290"></a>

## UOctreeDynamicMeshComponent::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 322 · function

```
void UOctreeDynamicMeshComponent::ApplyChange(const FMeshVertexChange * Change,bool bRevert)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 322–378

```
326 Вызывает check(false)
```

<a id="sym-671291"></a>

## UOctreeDynamicMeshComponent::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 383 · function

```
void UOctreeDynamicMeshComponent::ApplyChange(const FMeshChange * Change,bool bRevert)
```

AST · строки 383–390

```
385 Вызывает MeshObject->ApplyChange(Change, bRevert)
389 Вызывает OnMeshChanged.Broadcast()
```

<a id="sym-671292"></a>

## UOctreeDynamicMeshComponent::ApplyChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 393 · function

```
void UOctreeDynamicMeshComponent::ApplyChange(const FMeshReplacementChange * Change,bool bRevert)
```

AST · строки 393–408

```
396 Вызывает MeshObject->ApplyChange(Change, bRevert)
398 Записывает в Octree значение MakeUnique<FDynamicMeshOctree3>()
399 Вызывает Octree->Initialize(GetMesh())
401 Записывает в OctreeCut значение MakeUnique<FDynamicMeshOctree3::FTreeCutSet>()
402 Вызывает CutCellSetMap.Reset()
405 Вызывает MarkRenderStateDirty()
407 Вызывает OnMeshChanged.Broadcast()
```

<a id="sym-671293"></a>

## UOctreeDynamicMeshComponent::OnPreMeshObjectChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 411 · function

```
void UOctreeDynamicMeshComponent::OnPreMeshObjectChanged(UDynamicMesh * ChangedMeshObject,FDynamicMeshChangeInfo ChangeInfo)
```

AST · строки 411–423

```
413 Объявляет — TArray<int> RemoveTriangles;
414 Если (ChangeInfo.Type == EDynamicMeshChangeType::MeshChange && ensure(ChangeInfo.MeshChange != nullptr))
416   Вызывает ChangeInfo.MeshChange->DynamicMeshChange->GetSavedTriangleList(RemoveTriangles, !ChangeInfo.bIsRevertChange)
418 Если (RemoveTriangles.Num() > 0)
420   Вызывает Octree->ResetModifiedBounds()
421   Вызывает Octree->RemoveTriangles(RemoveTriangles)
```

<a id="sym-671294"></a>

## UOctreeDynamicMeshComponent::OnMeshObjectChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 426 · function

```
void UOctreeDynamicMeshComponent::OnMeshObjectChanged(UDynamicMesh * ChangedMeshObject,FDynamicMeshChangeInfo ChangeInfo)
```

AST · строки 426–437

```
428 Если (ChangeInfo.Type == EDynamicMeshChangeType::MeshChange && ensure(ChangeInfo.MeshChange != nullptr))
430   Объявляет — TArray<int> AddTriangles;
431   Вызывает ChangeInfo.MeshChange->DynamicMeshChange->GetSavedTriangleList(AddTriangles, ChangeInfo.bIsRevertChange)
432   Вызывает Octree->InsertTriangles(AddTriangles)
435 Вызывает NotifyMeshUpdated()
436 Вызывает OnMeshChanged.Broadcast()
```

<a id="sym-671295"></a>

## UOctreeDynamicMeshComponent::SetDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshComponent.cpp, строка 440 · function

```
void UOctreeDynamicMeshComponent::SetDynamicMesh(UDynamicMesh * NewMesh)
```

AST · строки 440–464

```
442 Если (ensure(NewMesh) == false)
444   Завершает вызов без значения
447 Если (ensure(MeshObject))
449   Вызывает MeshObject->OnMeshChanged().Remove(MeshObjectChangedHandle)
450   Вызывает MeshObject->OnPreMeshChanged().Remove(PreMeshChangeHandle)
453 Записывает в MeshObject значение NewMesh
454 Записывает в MeshObjectChangedHandle значение MeshObject->OnMeshChanged().AddUObject(this, &UOctreeDynamicMeshComponent::OnMeshObjectChanged)
455 Записывает в PreMeshChangeHandle значение MeshObject->OnPreMeshChanged().AddUObject(this, &UOctreeDynamicMeshComponent::OnPreMeshObjectChanged)
457 Записывает в Octree значение MakeUnique<FDynamicMeshOctree3>()
458 Вызывает Octree->Initialize(GetMesh())
459 Записывает в OctreeCut значение MakeUnique<FDynamicMeshOctree3::FTreeCutSet>()
460 Вызывает CutCellSetMap.Reset()
462 Вызывает NotifyMeshUpdated()
463 Вызывает OnMeshChanged.Broadcast()
```

<a id="sym-671296"></a>

## FOctreeDynamicMeshSceneProxy::FOctreeDynamicMeshSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 46 · function

```
FOctreeDynamicMeshSceneProxy::FOctreeDynamicMeshSceneProxy(UOctreeDynamicMeshComponent * Component)
```

AST · строки 46–55

```
47 Инициализирует — : FBaseDynamicMeshSceneProxy(Component) , MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform()))
52 Вызывает check(IsInGameThread())
54 Записывает в ParentComponent значение Component
```

<a id="sym-671297"></a>

## FOctreeDynamicMeshSceneProxy::GetActiveRenderBufferSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 59 · function

```
void FOctreeDynamicMeshSceneProxy::GetActiveRenderBufferSets(TArray<FMeshRenderBufferSet * > & Buffers) const
```

AST · строки 59–65

```
61 Перебор — for (auto MapPair : RenderBufferSets)
63   Вызывает Buffers.Add(MapPair.Value)
```

<a id="sym-671298"></a>

## FOctreeDynamicMeshSceneProxy::MakeTangentsFunc

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 69 · function

```
TUniqueFunction<void (int,int,int,const FVector3f &,FVector3f &,FVector3f &)> FOctreeDynamicMeshSceneProxy::MakeTangentsFunc()
```

AST · строки 69–75

```
71 Возвращает [](int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY) -> void { UE::Geometry::VectorUtil::MakePerpVectors(Normal, TangentX, TangentY); }
```

<a id="sym-671299"></a>

## FOctreeDynamicMeshSceneProxy::MakeTangentsFunc::__anon47483ddb0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 72 · function

```
void FOctreeDynamicMeshSceneProxy::MakeTangentsFunc::__anon47483ddb0102(int VertexID, int TriangleID, int TriVtxIdx, const FVector3f& Normal, FVector3f& TangentX, FVector3f& TangentY)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Вызывает UE::Geometry::VectorUtil::MakePerpVectors(Normal, TangentX, TangentY)
```

<a id="sym-671300"></a>

## FOctreeDynamicMeshSceneProxy::InitializeSingleBuffer

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 79 · function

```
void FOctreeDynamicMeshSceneProxy::InitializeSingleBuffer()
```

AST · строки 79–112

```
81 Вызывает check(RenderBufferSets.Num() == 0)
83 Объявляет — FDynamicMesh3* Mesh = ParentComponent->GetMesh();
85 Объявляет — FMeshRenderBufferSet* RenderBuffers = AllocateNewRenderBufferSet();
86 Записывает в RenderBuffers->Material значение GetMaterial(0)
89 Объявляет — FDynamicMeshUVOverlay* UVOverlay = nullptr;
90 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
91 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = nullptr;
92 Если (Mesh->HasAttributes())
94   Записывает в UVOverlay значение Mesh->Attributes()->PrimaryUV()
95   Записывает в NormalOverlay значение Mesh->Attributes()->PrimaryNormals()
96   Записывает в ColorOverlay значение Mesh->Attributes()->PrimaryColors()
99 Объявляет — const bool bTrackTriangles = false;
100 Объявляет — const bool bParallel = true;
101 Вызывает InitializeBuffersFromOverlays(RenderBuffers, Mesh, Mesh->TriangleCount(), Mesh->TriangleIndicesItr(), UVOverlay, NormalOverlay, ColorOverlay, MakeTangentsFunc(), bTrackTriangles, bParallel)
106 Вызывает ENQUEUE_RENDER_COMMAND(FOctreeDynamicMeshSceneProxyInitializeSingle)( [this, RenderBuffers](FRHICommandListImmediate& RHICmdList) { RenderBuffers->Upload(); RenderBufferSets.Add(0, RenderBuffers); })
```

<a id="sym-671301"></a>

## FOctreeDynamicMeshSceneProxy::InitializeSingleBuffer::__anon47483ddb0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 108 · function

```
FOctreeDynamicMeshSceneProxy::InitializeSingleBuffer::__anon47483ddb0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [this, RenderBuffers]
109 Вызывает RenderBuffers->Upload()
110 Вызывает RenderBufferSets.Add(0, RenderBuffers)
```

<a id="sym-671302"></a>

## FOctreeDynamicMeshSceneProxy::InitializeFromDecomposition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 116 · function

```
void FOctreeDynamicMeshSceneProxy::InitializeFromDecomposition(const UE::Geometry::FArrayIndexSetsDecomposition & Decomposition)
```

AST · строки 116–157

```
118 Вызывает check(RenderBufferSets.Num() == 0)
120 Объявляет — FDynamicMesh3* Mesh = ParentComponent->GetMesh();
123 Объявляет — FDynamicMeshUVOverlay* UVOverlay = nullptr;
124 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
125 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = nullptr;
126 Если (Mesh->HasAttributes())
128   Записывает в UVOverlay значение Mesh->Attributes()->PrimaryUV()
129   Записывает в NormalOverlay значение Mesh->Attributes()->PrimaryNormals()
130   Записывает в ColorOverlay значение Mesh->Attributes()->PrimaryColors()
132 Объявляет — auto TangentsFunc = MakeTangentsFunc();
134 Объявляет — const TArray<int32>& SetIDs = Decomposition.GetIndexSetIDs();
135 Перебор — for (int32 SetID : SetIDs)
137   Объявляет — const TArray<int32>& Tris = Decomposition.GetIndexSetArray(SetID);
139   Объявляет — FMeshRenderBufferSet* RenderBuffers = AllocateNewRenderBufferSet();
140   Записывает в RenderBuffers->Material значение GetMaterial(0)
142   Объявляет — const bool bTrackTriangles = false;
143   Объявляет — const bool bParallel = true;
145   Вызывает InitializeBuffersFromOverlays(RenderBuffers, Mesh, Tris.Num(), Tris, UVOverlay, NormalOverlay, ColorOverlay, TangentsFunc, bTrackTriangles, bParallel)
150   Вызывает ENQUEUE_RENDER_COMMAND(FOctreeDynamicMeshSceneProxyInitializeFromDecomposition)( [this, SetID, RenderBuffers](FRHICommandListImmediate& RHICmdList) { RenderBuffers->Upload(); RenderBufferSets.Add(SetID, RenderBuffers); })
```

<a id="sym-671303"></a>

## FOctreeDynamicMeshSceneProxy::InitializeFromDecomposition::__anon47483ddb0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 152 · function

```
FOctreeDynamicMeshSceneProxy::InitializeFromDecomposition::__anon47483ddb0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [this, SetID, RenderBuffers]
153 Вызывает RenderBuffers->Upload()
154 Вызывает RenderBufferSets.Add(SetID, RenderBuffers)
```

<a id="sym-671304"></a>

## FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 161 · function

```
void FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition(const UE::Geometry::FArrayIndexSetsDecomposition & Decomposition,const TArray<int32> & SetsToUpdate)
```

AST · строки 161–226

```
167 Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateFromDecomp)
170 Вызывает ENQUEUE_RENDER_COMMAND(FOctreeDynamicMeshSceneProxyUpdatePreClean)( [this, SetsToUpdate](FRHICommandListImmediate& RHICmdList) { SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateDecompDestroy); for (int32 SetID : SetsToUpdate) { if (RenderBufferSets.Contains(SetID)) { FMeshRenderBufferSet* BufferSet = RenderBufferSets.FindAndRemoveChecked(SetID); ReleaseRenderBufferSet(BufferSet); } } })
184 Объявляет — FDynamicMesh3* Mesh = ParentComponent->GetMesh();
187 Объявляет — FDynamicMeshUVOverlay* UVOverlay = nullptr;
188 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = nullptr;
189 Объявляет — FDynamicMeshColorOverlay* ColorOverlay = nullptr;
190 Если (Mesh->HasAttributes())
192   Записывает в UVOverlay значение Mesh->Attributes()->PrimaryUV()
193   Записывает в NormalOverlay значение Mesh->Attributes()->PrimaryNormals()
194   Записывает в ColorOverlay значение Mesh->Attributes()->PrimaryColors()
196 Объявляет — auto TangentsFunc = MakeTangentsFunc();
199 Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateDecompCreate)
200 Объявляет — int NumSets = SetsToUpdate.Num();
201 Вызывает ParallelFor(NumSets, [&](int k) { int32 SetID = SetsToUpdate[k]; const TArray<int32>& Tris = Decomposition.GetIndexSetArray(SetID); FMeshRenderBufferSet* RenderBuffers = AllocateNewRenderBufferSet(); RenderBuffers->Material = GetMaterial(0); InitializeBuffersFromOverlays(RenderBuffers, Mesh, Tris.Num(), Tris, UVOverlay, NormalOverlay, ColorOverlay, TangentsFunc); ENQUEUE_RENDER_COMMAND(FOctreeDynamicMeshSceneProxyUpdateAddOne)( [this, SetID, RenderBuffers](FRHICommandListImmediate& RHICmdList) { SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_BufferUpload); RenderBuffers->Upload(); RenderBufferSets.Add(SetID, RenderBuffers); }); }, false)
```

<a id="sym-671305"></a>

## FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition::__anon47483ddb0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 172 · function

```
FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition::__anon47483ddb0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 172–182

```
171 Захват лямбды — [this, SetsToUpdate]
173 Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_UpdateDecompDestroy)
174 Перебор — for (int32 SetID : SetsToUpdate)
176   Если (RenderBufferSets.Contains(SetID))
178     Объявляет — FMeshRenderBufferSet* BufferSet = RenderBufferSets.FindAndRemoveChecked(SetID);
179     Вызывает ReleaseRenderBufferSet(BufferSet)
```

<a id="sym-671306"></a>

## FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition::__anon47483ddb0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 202 · function

```
FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition::__anon47483ddb0502(int k)
```

Лямбда AST · строки 202–220

```
201 Захват лямбды — [&]
203 Объявляет — int32 SetID = SetsToUpdate[k];
204 Объявляет — const TArray<int32>& Tris = Decomposition.GetIndexSetArray(SetID);
206 Объявляет — FMeshRenderBufferSet* RenderBuffers = AllocateNewRenderBufferSet();
207 Записывает в RenderBuffers->Material значение GetMaterial(0)
209 Вызывает InitializeBuffersFromOverlays(RenderBuffers, Mesh, Tris.Num(), Tris, UVOverlay, NormalOverlay, ColorOverlay, TangentsFunc)
213 Вызывает ENQUEUE_RENDER_COMMAND(FOctreeDynamicMeshSceneProxyUpdateAddOne)( [this, SetID, RenderBuffers](FRHICommandListImmediate& RHICmdList) { SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_BufferUpload); RenderBuffers->Upload(); RenderBufferSets.Add(SetID, RenderBuffers); })
```

<a id="sym-671307"></a>

## FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition::__anon47483ddb0502::__anon47483ddb0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 215 · function

```
FOctreeDynamicMeshSceneProxy::UpdateFromDecomposition::__anon47483ddb0502::__anon47483ddb0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 215–219

```
214 Захват лямбды — [this, SetID, RenderBuffers]
216 Вызывает SCOPE_CYCLE_COUNTER(STAT_SculptToolOctree_BufferUpload)
217 Вызывает RenderBuffers->Upload()
218 Вызывает RenderBufferSets.Add(SetID, RenderBuffers)
```

<a id="sym-671308"></a>

## FOctreeDynamicMeshSceneProxy::GetViewRelevance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 235 · function

```
FPrimitiveViewRelevance FOctreeDynamicMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 235–250

```
237 Объявляет — FPrimitiveViewRelevance Result;
239 Записывает в Result.bDrawRelevance значение IsShown(View)
240 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
241 Записывает в Result.bDynamicRelevance значение true
242 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
243 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
244 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
245 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
246 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
247 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
249 Возвращает Result
```

<a id="sym-671309"></a>

## FOctreeDynamicMeshSceneProxy::UpdatedReferencedMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 252 · function

```
void FOctreeDynamicMeshSceneProxy::UpdatedReferencedMaterials()
```

AST · строки 252–258

```
254 Вызывает FBaseDynamicMeshSceneProxy::UpdatedReferencedMaterials()
257 Записывает в MaterialRelevance значение ParentComponent->GetMaterialRelevance(GetScene().GetShaderPlatform())
```

<a id="sym-671310"></a>

## FOctreeDynamicMeshSceneProxy::GetLightRelevance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 260 · function

```
void FOctreeDynamicMeshSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

Передаёт управление FPrimitiveSceneProxy::GetLightRelevance с аргументами LightSceneProxy, bDynamic, bRelevant, bLightMapped, bShadowMapped. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает FPrimitiveSceneProxy::GetLightRelevance(LightSceneProxy, bDynamic, bRelevant, bLightMapped, bShadowMapped)
```

<a id="sym-671311"></a>

## FOctreeDynamicMeshSceneProxy::CanBeOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 266 · function

```
bool FOctreeDynamicMeshSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 266–269

```
268 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-671312"></a>

## FOctreeDynamicMeshSceneProxy::GetMemoryFootprint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 271 · function

```
uint32 FOctreeDynamicMeshSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 271–271

```
271 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-671313"></a>

## FOctreeDynamicMeshSceneProxy::GetAllocatedSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 273 · function

```
uint32 FOctreeDynamicMeshSceneProxy::GetAllocatedSize(void) const
```

AST · строки 273–273

```
273 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-671314"></a>

## FOctreeDynamicMeshSceneProxy::GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Components/OctreeDynamicMeshSceneProxy.h, строка 277 · function

```
SIZE_T FOctreeDynamicMeshSceneProxy::GetTypeHash() const
```

AST · строки 277–281

```
279 Объявляет — static size_t UniquePointer;
280 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-671315"></a>

## UE::Geometry::GetDynamicMeshViaMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/DynamicMeshViaMeshDescriptionUtil.cpp, строка 11 · function

```
FDynamicMesh3 UE::Geometry::GetDynamicMeshViaMeshDescription(IMeshDescriptionProvider & MeshDescriptionProvider,bool bRequestTangents)
```

Границы Ctags · строки 11–17

```
14 Объявляет — FGetMeshParameters GetMeshParams;
15 Записывает в GetMeshParams.bWantMeshTangents значение bRequestTangents
16 Возвращает GetDynamicMeshViaMeshDescription(MeshDescriptionProvider, GetMeshParams)
```

<a id="sym-671316"></a>

## UE::Geometry::GetDynamicMeshViaMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/DynamicMeshViaMeshDescriptionUtil.cpp, строка 19 · function

```
FDynamicMesh3 UE::Geometry::GetDynamicMeshViaMeshDescription(IMeshDescriptionProvider & MeshDescriptionProvider,const FGetMeshParameters & InGetMeshParams)
```

Границы Ctags · строки 19–38

```
23 Объявляет — FDynamicMesh3 DynamicMesh;
24 Объявляет — FMeshDescriptionToDynamicMesh Converter;
25 Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение true
26 Записывает в Converter.bUseCompactedPolygonGroupIDValues значение true
27 Вызывает Converter.SetPolygonGroupToMaterialIndexMap(MeshDescriptionProvider.GetPolygonGroupToMaterialIndexMap())
28 Если (InGetMeshParams.bWantMeshTangents)
30   Объявляет — FMeshDescription MeshDescriptionCopy = MeshDescriptionProvider.GetMeshDescriptionCopy(InGetMeshParams);
31   Вызывает Converter.Convert(&MeshDescriptionCopy, DynamicMesh, InGetMeshParams.bWantMeshTangents)
33 Иначе
35   Вызывает Converter.Convert(MeshDescriptionProvider.GetMeshDescription(InGetMeshParams), DynamicMesh)
37 Возвращает DynamicMesh
```

<a id="sym-671317"></a>

## UE::Geometry::CommitDynamicMeshViaMeshDescription

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/DynamicMeshViaMeshDescriptionUtil.cpp, строка 40 · function

```
void UE::Geometry::CommitDynamicMeshViaMeshDescription(FMeshDescription && CurrentMeshDescription,IMeshDescriptionCommitter & MeshDescriptionCommitter,const FDynamicMesh3 & Mesh,const IDynamicMeshCommitter::FDynamicMeshCommitInfo & CommitInfo)
```

Границы Ctags · строки 40–67

```
45 Объявляет — FConversionToMeshDescriptionOptions ConversionOptions;
46 Записывает в ConversionOptions.bSetPolyGroups значение CommitInfo.bPolygroupsChanged
47 Записывает в ConversionOptions.bUpdatePositions значение CommitInfo.bPositionsChanged
48 Записывает в ConversionOptions.bUpdateNormals значение CommitInfo.bNormalsChanged
49 Записывает в ConversionOptions.bUpdateTangents значение CommitInfo.bTangentsChanged
50 Записывает в ConversionOptions.bUpdateUVs значение CommitInfo.bUVsChanged
51 Записывает в ConversionOptions.bUpdateVtxColors значение CommitInfo.bVertexColorsChanged
52 Записывает в ConversionOptions.bTransformVtxColorsSRGBToLinear значение CommitInfo.bTransformVertexColorsSRGBToLinear
54 Объявляет — FDynamicMeshToMeshDescription Converter(ConversionOptions);
55 Вызывает Converter.SetMaterialIDMapFromInverseMap(MeshDescriptionCommitter.GetPolygonGroupToMaterialIndexMap())
56 Если (!CommitInfo.bTopologyChanged)
58   Вызывает Converter.UpdateUsingConversionOptions(&Mesh, CurrentMeshDescription)
60 Иначе
63   Вызывает Converter.Convert(&Mesh, CurrentMeshDescription)
66 Вызывает MeshDescriptionCommitter.CommitMeshDescription(MoveTemp(CurrentMeshDescription))
```

<a id="sym-671318"></a>

## UE::Conversion::Private::InterpolateArrayHelperCustomFn

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 21 · function

```
void UE::Conversion::Private::InterpolateArrayHelperCustomFn(int32 Start,TArrayView<T> UpdateSource,TConstArrayView<T> Toward,CustomInterpF InterpF)
```

AST · строки 21–27

```
23 Цикл — for (int32 Idx = 0; Idx < Toward.Num(); ++Idx)
25   Вызывает InterpF(UpdateSource[Start + Idx], Toward[Idx])
```

<a id="sym-671319"></a>

## UE::Conversion::Private::InterpolateArrayHelper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 30 · function

```
void UE::Conversion::Private::InterpolateArrayHelper(int32 Start,TArrayView<T> UpdateSource,TConstArrayView<T> Toward,float SourceWt,float TowardWt)
```

AST · строки 30–36

```
32 Цикл — for (int32 Idx = 0; Idx < Toward.Num(); ++Idx)
34   Записывает в UpdateSource[Start + Idx] значение UpdateSource[Start + Idx] * SourceWt + Toward[Idx] * TowardWt
```

<a id="sym-671320"></a>

## UE::Conversion::Private::ToLinearVec4

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 38 · function

```
FVector4f UE::Conversion::Private::ToLinearVec4(const FColor & Color)
```

AST · строки 38–42

```
40 Объявляет — FLinearColor Linear = Color.ReinterpretAsLinear();
41 Возвращает FVector4f(Linear.R, Linear.G, Linear.B, Linear.A)
```

<a id="sym-671321"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::FGeometryCacheMeshBufferWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 72 · function

```
UE::Conversion::FGeometryCacheMeshBufferWrapper::FGeometryCacheMeshBufferWrapper(TConstArrayView<FGeometryCacheMeshData> MeshDataTracks)
```

AST · строки 72–173

```
74 Объявляет — int32 NumV = 0, NumT = 0;
75 Объявляет — bool bHasUVs = false;
76 Объявляет — bool bHasColors = false;
77 Объявляет — bool bHasNormals = false;
78 Объявляет — bool bHasTangents = false;
79 Перебор — for (const FGeometryCacheMeshData& Track : MeshDataTracks)
81   Обновляет NumT операцией += с Track.Indices.Num() / 3
82   Обновляет NumV операцией += с Track.Positions.Num()
84   Записывает в bHasUVs значение bHasUVs || Track.VertexInfo.bHasUV0
85   Записывает в bHasColors значение bHasColors || Track.VertexInfo.bHasColor0
86   Записывает в bHasNormals значение bHasNormals || Track.VertexInfo.bHasTangentZ
87   Записывает в bHasTangents значение bHasTangents || Track.VertexInfo.bHasTangentX
89 Вызывает Positions.SetNumZeroed(NumV)
90 Если (bHasNormals)
92   Вызывает Normals.Init(FPackedNormal(FVector3f::ZAxisVector), NumV)
94 Если (bHasTangents)
96   Вызывает Tangents.Init(FPackedNormal(FVector3f::XAxisVector), NumV)
98 Если (bHasColors)
100   Вызывает Colors.Init(FColor::White, NumV)
102 Если (bHasUVs)
104   Вызывает UVs.SetNumZeroed(NumV)
107 Вызывает VertIDs.Reserve(NumV)
108 Вызывает Triangles.Reserve(NumT)
109 Вызывает TriIDs.Reserve(NumT)
110 Вызывает MaterialIndices.SetNumZeroed(NumT)
111 Вызывает TriSourceIndices.SetNumZeroed(NumT)
113 Цикл — for (int32 TrackIdx = 0, BaseV = 0, BaseT = 0; TrackIdx < MeshDataTracks.Num(); TrackIdx++)
115   Объявляет — const FGeometryCacheMeshData& Track = MeshDataTracks[TrackIdx];
118   Цикл — for (int32 TrackVertIdx = 0; TrackVertIdx < Track.Positions.Num(); ++TrackVertIdx)
120     Вызывает VertIDs.Add(BaseV + TrackVertIdx)
121     Записывает в Positions[BaseV + TrackVertIdx] значение Track.Positions[TrackVertIdx]
123   Если (Track.VertexInfo.bHasUV0)
125     Цикл — for (int32 TrackVertIdx = 0; TrackVertIdx < Track.TextureCoordinates.Num(); ++TrackVertIdx)
127       Записывает в UVs[BaseV + TrackVertIdx] значение Track.TextureCoordinates[TrackVertIdx]
130   Если (Track.VertexInfo.bHasColor0)
132     Цикл — for (int32 TrackVertIdx = 0; TrackVertIdx < Track.Colors.Num(); ++TrackVertIdx)
134       Записывает в Colors[BaseV + TrackVertIdx] значение Track.Colors[TrackVertIdx]
137   Если (Track.VertexInfo.bHasTangentZ)
139     Цикл — for (int32 TrackVertIdx = 0; TrackVertIdx < Track.TangentsZ.Num(); ++TrackVertIdx)
141       Записывает в Normals[BaseV + TrackVertIdx] значение Track.TangentsZ[TrackVertIdx]
144   Если (Track.VertexInfo.bHasTangentX)
146     Цикл — for (int32 TrackVertIdx = 0; TrackVertIdx < Track.TangentsX.Num(); ++TrackVertIdx)
148       Записывает в Tangents[BaseV + TrackVertIdx] значение Track.TangentsX[TrackVertIdx]
153   Объявляет — const int32 TrackNumT = Track.Indices.Num() / 3;
154   Цикл — for (int32 TrackTriWedgeIdx = 0; TrackTriWedgeIdx + 2 < Track.Indices.Num(); TrackTriWedgeIdx += 3)
156     Вызывает TriIDs.Add((int32)Triangles.Emplace((int32)Track.Indices[TrackTriWedgeIdx], (int32)Track.Indices[TrackTriWedgeIdx + 1], (int32)Track.Indices[TrackTriWedgeIdx + 2]))
158   Цикл — for (int32 TriIdx = BaseT, TriEndIdx = BaseT + TrackNumT; TriIdx < TriEndIdx; ++TriIdx)
160     Записывает в TriSourceIndices[TriIdx] значение TrackIdx
162   Перебор — for (const FGeometryCacheMeshBatchInfo& BatchInfo : Track.BatchesInfo)
164     Цикл — for (int32 TrackTriIdx = BatchInfo.StartIndex, EndIdx = BatchInfo.StartIndex + BatchInfo.NumTriangles; TrackTriIdx < EndIdx; ++TrackTriIdx)
166       Записывает в MaterialIndices[BaseT + TrackTriIdx] значение BatchInfo.MaterialIndex
170   Обновляет BaseT операцией += с TrackNumT
171   Обновляет BaseV операцией += с Track.Positions.Num()
```

<a id="sym-671322"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::NumTris

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 175 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::NumTris() const
```

Возвращает результат TriIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает TriIDs.Num()
```

<a id="sym-671323"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::NumVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 179 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::NumVerts() const
```

Возвращает результат VertIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает VertIDs.Num()
```

<a id="sym-671324"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::NumUVLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 184 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::NumUVLayers() const
```

AST · строки 184–187

```
186 Возвращает UVs.IsEmpty() ? 0 : 1
```

<a id="sym-671325"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 189 · function

```
const TArray<VertIDType> & UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertIDs() const
```

Границы Ctags · строки 189–192

```
191 Возвращает VertIDs
```

<a id="sym-671326"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 194 · function

```
FVector3d UE::Conversion::FGeometryCacheMeshBufferWrapper::GetPosition(VertIDType VtxID) const
```

AST · строки 194–197

```
196 Возвращает static_cast<FVector3d>(Positions[VtxID])
```

<a id="sym-671327"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTriIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 199 · function

```
const TArray<TriIDType> & UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTriIDs() const
```

Границы Ctags · строки 199–202

```
201 Возвращает TriIDs
```

<a id="sym-671328"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 204 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTri(TriIDType TriID,VertIDType & VID0,VertIDType & VID1,VertIDType & VID2) const
```

AST · строки 204–213

```
206 Объявляет — UE::Geometry::FIndex3i Tri = Triangles[(int32)TriID];
208 Записывает в VID0 значение Tri.A
209 Записывает в VID1 значение Tri.B
210 Записывает в VID2 значение Tri.C
212 Возвращает true
```

<a id="sym-671329"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetMaterialIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 215 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::GetMaterialIndex(TriIDType TriID) const
```

Возвращает результат индексирования MaterialIndices значением TriID. Проверка допустимости индекса внутри оператора [] зависит от типа MaterialIndices.

AST · строки 215–218

```
217 Возвращает MaterialIndices[TriID]
```

<a id="sym-671330"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTrackIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 220 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTrackIndex(TriIDType TriID) const
```

Возвращает результат индексирования TriSourceIndices значением TriID. Проверка допустимости индекса внутри оператора [] зависит от типа TriSourceIndices.

AST · строки 220–223

```
222 Возвращает TriSourceIndices[TriID]
```

<a id="sym-671331"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::HasNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 225 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::HasNormals() const
```

AST · строки 225–225

```
225 Возвращает !Normals.IsEmpty()
```

<a id="sym-671332"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::HasTangents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 226 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::HasTangents() const
```

AST · строки 226–226

```
226 Возвращает !Tangents.IsEmpty()
```

<a id="sym-671333"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::HasBiTangents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 227 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::HasBiTangents() const
```

AST · строки 227–227

```
227 Возвращает HasNormals() && HasTangents()
```

<a id="sym-671334"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::HasColors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 228 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::HasColors() const
```

AST · строки 228–228

```
228 Возвращает !Colors.IsEmpty()
```

<a id="sym-671335"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 230 · function

```
FVector2f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexUV(int32 VID) const
```

Возвращает результат индексирования UVs значением VID. Проверка допустимости индекса внутри оператора [] зависит от типа UVs.

AST · строки 230–233

```
232 Возвращает UVs[VID]
```

<a id="sym-671336"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 234 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexNormal(int32 VID) const
```

AST · строки 234–237

```
236 Возвращает Normals[VID].ToFVector3f()
```

<a id="sym-671337"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 238 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexTangent(int32 VID) const
```

AST · строки 238–241

```
240 Возвращает Tangents[VID].ToFVector3f()
```

<a id="sym-671338"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexBiTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 242 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexBiTangent(int32 VID) const
```

AST · строки 242–249

```
244 Объявляет — const FVector3f TangentX = Tangents[VID].ToFVector3f();
245 Объявляет — const FVector4f Normal = Normals[VID].ToFVector4f();
246 Объявляет — const float OrientationSign = Normal.W;
247 Объявляет — const FVector3f TangentY = (static_cast<FVector3f>(Normal).Cross(TangentX)).GetSafeNormal() * OrientationSign;
248 Возвращает TangentY
```

<a id="sym-671339"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 250 · function

```
FVector4f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexColor(int32 VID) const
```

Возвращает результат Private::ToLinearVec4 с аргументами Colors[VID]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает Private::ToLinearVec4(Colors[VID])
```

<a id="sym-671340"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 259 · function

```
void UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeIDs(const TriIDType & TriID,WedgeIDType & WID0,WedgeIDType & WID1,WedgeIDType & WID2) const
```

Передаёт управление GetTri с аргументами TriID, WID0, WID1, WID2. Сам вызов записан как отдельная инструкция.

AST · строки 259–259

```
259 Вызывает GetTri(TriID, WID0, WID1, WID2)
```

<a id="sym-671341"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 260 · function

```
FVector2f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeUV(int32 UVLayerIndex,WedgeIDType WID) const
```

Возвращает результат GetVertexUV с аргументами WID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает GetVertexUV(WID)
```

<a id="sym-671342"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 261 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeNormal(WedgeIDType WID) const
```

Возвращает результат GetVertexNormal с аргументами WID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает GetVertexNormal(WID)
```

<a id="sym-671343"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 262 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeTangent(WedgeIDType WID) const
```

Возвращает результат GetVertexTangent с аргументами WID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает GetVertexTangent(WID)
```

<a id="sym-671344"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeBiTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 263 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeBiTangent(WedgeIDType WID) const
```

Возвращает результат GetVertexBiTangent с аргументами WID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает GetVertexBiTangent(WID)
```

<a id="sym-671345"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 264 · function

```
FVector4f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWedgeColor(WedgeIDType WID) const
```

Возвращает результат GetVertexColor с аргументами WID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает GetVertexColor(WID)
```

<a id="sym-671346"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::NumSkinWeightAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 270 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::NumSkinWeightAttributes() const
```

AST · строки 270–270

```
270 Возвращает 0
```

<a id="sym-671347"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexSkinWeight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 271 · function

```
UE::AnimationCore::FBoneWeights UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexSkinWeight(int32 SkinWeightAttributeIndex,VertIDType VertexID) const
```

AST · строки 271–271

```
271 Вызывает checkNoEntry()
271 Возвращает UE::AnimationCore::FBoneWeights()
```

<a id="sym-671348"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetSkinWeightAttributeName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 272 · function

```
FName UE::Conversion::FGeometryCacheMeshBufferWrapper::GetSkinWeightAttributeName(int32 SkinWeightAttributeIndex) const
```

AST · строки 272–272

```
272 Вызывает checkNoEntry()
272 Возвращает FName()
```

<a id="sym-671349"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNumBones

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 273 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNumBones() const
```

AST · строки 273–273

```
273 Возвращает 0
```

<a id="sym-671350"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBoneName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 274 · function

```
FName UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBoneName(int32 BoneIdx) const
```

AST · строки 274–274

```
274 Вызывает checkNoEntry()
274 Возвращает FName()
```

<a id="sym-671351"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBoneParentIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 275 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBoneParentIndex(int32 BoneIdx) const
```

AST · строки 275–275

```
275 Вызывает checkNoEntry()
275 Возвращает INDEX_NONE
```

<a id="sym-671352"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBonePose

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 276 · function

```
FTransform UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBonePose(int32 BoneIdx) const
```

AST · строки 276–276

```
276 Вызывает checkNoEntry()
276 Возвращает FTransform::Identity
```

<a id="sym-671353"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBoneColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 277 · function

```
FVector4f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBoneColor(int32 BoneIdx) const
```

AST · строки 277–277

```
277 Вызывает checkNoEntry()
277 Возвращает FVector4f::One()
```

<a id="sym-671354"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetUVIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 283 · function

```
const TArray<int32> & UE::Conversion::FGeometryCacheMeshBufferWrapper::GetUVIDs(int32 LayerID) const
```

Границы Ctags · строки 283–283

```
283 Возвращает NumUVLayers() > 0 ? VertIDs : EmptyArray
```

<a id="sym-671355"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 284 · function

```
FVector2f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetUV(int32 LayerID,UVIDType UVID) const
```

Возвращает результат GetVertexUV с аргументами UVID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает GetVertexUV(UVID)
```

<a id="sym-671356"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetUVTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 285 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::GetUVTri(int32 LayerID,const TriIDType & TID,UVIDType & ID0,UVIDType & ID1,UVIDType & ID2) const
```

AST · строки 285–285

```
285 Вызывает GetTri(TID, ID0, ID1, ID2)
285 Возвращает true
```

<a id="sym-671357"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNormalIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 287 · function

```
const TArray<int32> & UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNormalIDs() const
```

Границы Ctags · строки 287–287

```
287 Возвращает HasNormals() ? VertIDs : EmptyArray
```

<a id="sym-671358"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 288 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNormal(NormalIDType ID) const
```

Возвращает результат GetVertexNormal с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает GetVertexNormal(ID)
```

<a id="sym-671359"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNormalTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 289 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::GetNormalTri(const TriIDType & TID,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 289–289

```
289 Вызывает GetTri(TID, ID0, ID1, ID2)
289 Возвращает true
```

<a id="sym-671360"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTangentIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 291 · function

```
const TArray<int32> & UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTangentIDs() const
```

Границы Ctags · строки 291–291

```
291 Возвращает HasTangents() ? VertIDs : EmptyArray
```

<a id="sym-671361"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 292 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTangent(NormalIDType ID) const
```

Возвращает результат GetVertexTangent с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает GetVertexTangent(ID)
```

<a id="sym-671362"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTangentTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 293 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::GetTangentTri(const TriIDType & TID,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 293–293

```
293 Вызывает GetTri(TID, ID0, ID1, ID2)
293 Возвращает true
```

<a id="sym-671363"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBiTangentIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 295 · function

```
const TArray<int32> & UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBiTangentIDs() const
```

Границы Ctags · строки 295–295

```
295 Возвращает HasBiTangents() ? VertIDs : EmptyArray
```

<a id="sym-671364"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBiTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 296 · function

```
FVector3f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBiTangent(NormalIDType ID) const
```

Возвращает результат GetVertexBiTangent с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает GetVertexBiTangent(ID)
```

<a id="sym-671365"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBiTangentTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 297 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::GetBiTangentTri(const TriIDType & TID,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 297–297

```
297 Вызывает GetTri(TID, ID0, ID1, ID2)
297 Возвращает true
```

<a id="sym-671366"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetColorIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 299 · function

```
const TArray<int32> & UE::Conversion::FGeometryCacheMeshBufferWrapper::GetColorIDs() const
```

Границы Ctags · строки 299–299

```
299 Возвращает HasColors() ? VertIDs : EmptyArray
```

<a id="sym-671367"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 300 · function

```
FVector4f UE::Conversion::FGeometryCacheMeshBufferWrapper::GetColor(ColorIDType ID) const
```

Возвращает результат GetVertexColor с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает GetVertexColor(ID)
```

<a id="sym-671368"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetColorTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 301 · function

```
bool UE::Conversion::FGeometryCacheMeshBufferWrapper::GetColorTri(const TriIDType & TID,ColorIDType & ID0,ColorIDType & ID1,ColorIDType & ID2) const
```

AST · строки 301–301

```
301 Вызывает GetTri(TID, ID0, ID1, ID2)
301 Возвращает true
```

<a id="sym-671369"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::NumWeightMapLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 305 · function

```
int32 UE::Conversion::FGeometryCacheMeshBufferWrapper::NumWeightMapLayers() const
```

AST · строки 305–305

```
305 Возвращает 0
```

<a id="sym-671370"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexWeight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 306 · function

```
float UE::Conversion::FGeometryCacheMeshBufferWrapper::GetVertexWeight(int32 WeightMapIndex,int32 SrcVertID) const
```

AST · строки 306–306

```
306 Возвращает 0
```

<a id="sym-671371"></a>

## UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWeightMapName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 307 · function

```
FName UE::Conversion::FGeometryCacheMeshBufferWrapper::GetWeightMapName(int32 WeightMapIndex) const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает FName()
```

<a id="sym-671372"></a>

## UE::Conversion::GeometryCacheToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 313 · function

```
bool UE::Conversion::GeometryCacheToDynamicMesh(const UGeometryCache & GeometryCache,Geometry::FDynamicMesh3 & MeshOut,const FGeometryCacheToDynamicMeshOptions & Options)
```

AST · строки 313–453

```
315 Объявляет — static const IConsoleVariable* InterpFramesCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("GeometryCache.InterpolateFrames"));
316 Объявляет — bool bInterpolateFrames = InterpFramesCVar ? InterpFramesCVar->GetBool() : true;
317 Объявляет — bool bUseInterpolate = bInterpolateFrames && Options.bAllowInterpolation;
319 Вызывает MeshOut.Clear()
321 Объявляет — TArray<FGeometryCacheMeshData> MeshData;
322 Объявляет — TArray<int32> SourceTrackIdx;
324 Операция — struct FFrameInfo { int32 FrameIndex = INDEX_NONE, NextFrameIndex = INDEX_NONE; float InterpFactor = 0; }
329 Объявляет — TArray<FFrameInfo> FrameInfos;
331 Объявляет — float UseTime = Options.Time;
333 Если (Options.bLooping)
335   Записывает в UseTime значение GeometyCacheHelpers::WrapAnimationTime(UseTime, GeometryCache.CalculateDuration())
338 Объявляет — bool bAnyNonZeroInterp = false;
340 Цикл — for (int32 TrackIdx = 0; TrackIdx < GeometryCache.Tracks.Num(); TrackIdx++)
342   Объявляет — FGeometryCacheMeshData TrackMeshData;
343   Объявляет — UGeometryCacheTrack* Track = GeometryCache.Tracks[TrackIdx];
344   Объявляет — FFrameInfo FrameInfo;
346   Если (bUseInterpolate)
349     Если (UGeometryCacheTrackStreamable* StreamableTrack = Cast<UGeometryCacheTrackStreamable>(Track))
351       Вызывает StreamableTrack->FindSampleIndexesFromTime(UseTime, Options.bLooping, Options.bReversed, FrameInfo.FrameIndex, FrameInfo.NextFrameIndex, FrameInfo.InterpFactor)
354   Если (FrameInfo.FrameIndex != INDEX_NONE ? Track->GetMeshDataAtSampleIndex(FrameInfo.FrameIndex, TrackMeshData) : Track->GetMeshDataAtTime(UseTime, TrackMeshData))
356     Если (FrameInfo.InterpFactor != 0)
358       Записывает в bAnyNonZeroInterp значение true
360     Вызывает MeshData.Add(MoveTemp(TrackMeshData))
361     Вызывает SourceTrackIdx.Add(TrackIdx)
362     Вызывает FrameInfos.Add(FrameInfo)
367 Объявляет — FGeometryCacheMeshBufferWrapper Wrapper(MeshData);
370 Если (bAnyNonZeroInterp)
372   Цикл — for (int32 SourceIdx = 0, BaseV = 0; SourceIdx < SourceTrackIdx.Num(); BaseV += MeshData[SourceIdx++].Positions.Num())
374     Объявляет — int32 TrackIdx = SourceTrackIdx[SourceIdx];
375     Объявляет — FFrameInfo FrameInfo = FrameInfos[SourceIdx];
378     Если (FrameInfo.InterpFactor == 0)
380       Переходит к следующей итерации — continue;
383     Объявляет — float CurWt = 1.f - FrameInfo.InterpFactor;
385     Объявляет — bool bTopoCompat = false;
386     Объявляет — UGeometryCacheTrack* Track = GeometryCache.Tracks[TrackIdx];
388     Объявляет — FGeometryCacheMeshData NextData;
389     Если (!Track->GetMeshDataAtSampleIndex(FrameInfo.NextFrameIndex, NextData))
391       Переходит к следующей итерации — continue;
397     Если (NextData.Positions.Num() != MeshData[SourceIdx].Positions.Num())
399       Переходит к следующей итерации — continue;
402     Вызывает Private::InterpolateArrayHelper<FVector3f>(BaseV, Wrapper.Positions, NextData.Positions, CurWt, FrameInfo.InterpFactor)
403     Если (NextData.VertexInfo.bHasUV0)
405       Вызывает Private::InterpolateArrayHelper<FVector2f>(BaseV, Wrapper.UVs, NextData.TextureCoordinates, CurWt, FrameInfo.InterpFactor)
409     Объявляет — const VectorRegister4Float WeightA = VectorSetFloat1(CurWt);
410     Объявляет — const VectorRegister4Float WeightB = VectorSetFloat1(FrameInfo.InterpFactor);
411     Объявляет — const VectorRegister4Float Half = VectorSetFloat1(0.5f);
412     Объявляет — const uint32 SignMask = 0x80808080u;
413     Объявляет — auto InterpTangentFn = [WeightA, WeightB, Half, SignMask](FPackedNormal& A, const FPackedNormal& B) -> void { uint32 TangentXA = A.Vector.Packed ^ SignMask; uint32 TangentXB = B.Vector.Packed ^ SignMask; VectorRegister4Float InterpolatedTangentX = VectorMultiplyAdd(VectorLoadByte4(&TangentXA), WeightA, VectorMultiplyAdd(VectorLoadByte4(&TangentXB), WeightB, Half)); // +0.5f so truncation becomes round to nearest. uint32 PackedInterpolatedTangentX; VectorStoreByte4(InterpolatedTangentX, &PackedInterpolatedTangentX); A.Vector.Packed = PackedInterpolatedTangentX ^ SignMask; // Convert back to signed };
424     Если (NextData.VertexInfo.bHasTangentX)
426       Вызывает Private::InterpolateArrayHelperCustomFn<FPackedNormal>(BaseV, Wrapper.Tangents, NextData.TangentsX, InterpTangentFn)
428     Если (NextData.VertexInfo.bHasTangentZ)
430       Вызывает Private::InterpolateArrayHelperCustomFn<FPackedNormal>(BaseV, Wrapper.Normals, NextData.TangentsZ, InterpTangentFn)
433     Объявляет — auto InterpColorFn = [WeightA, WeightB, Half](FColor& A, const FColor& B) -> void { VectorRegister4Float InterpolatedColor = VectorMultiplyAdd(VectorLoadByte4(&A), WeightA, VectorMultiplyAdd(VectorLoadByte4(&B), WeightB, Half)); // +0.5f so truncation becomes round to nearest. VectorStoreByte4(InterpolatedColor, &A); };
439     Если (NextData.VertexInfo.bHasColor0)
441       Вызывает Private::InterpolateArrayHelperCustomFn<FColor>(BaseV, Wrapper.Colors, NextData.Colors, InterpColorFn)
447 Объявляет — auto TriToGroupID = [&Wrapper](const int32& SrcTriID)->int32 { return Wrapper.GetTrackIndex(SrcTriID) + 1; };
448 Объявляет — auto TriToMaterialID = [&Wrapper](const int32& SrcTriID)->int32 { return Wrapper.GetMaterialIndex(SrcTriID); };
449 Объявляет — UE::Geometry::TToDynamicMesh<FGeometryCacheMeshBufferWrapper> Converter;
450 Вызывает Converter.Convert(MeshOut, Wrapper, TriToGroupID, TriToMaterialID, Options.bWantTangents)
452 Возвращает true
```

<a id="sym-671373"></a>

## UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 414 · function

```
void UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80102(FPackedNormal& A, const FPackedNormal& B)
```

Лямбда AST · строки 414–422

```
413 Захват лямбды — [WeightA, WeightB, Half, SignMask]
415 Объявляет — uint32 TangentXA = A.Vector.Packed ^ SignMask;
416 Объявляет — uint32 TangentXB = B.Vector.Packed ^ SignMask;
417 Объявляет — VectorRegister4Float InterpolatedTangentX = VectorMultiplyAdd(VectorLoadByte4(&TangentXA), WeightA, VectorMultiplyAdd(VectorLoadByte4(&TangentXB), WeightB, Half));
419 Объявляет — uint32 PackedInterpolatedTangentX;
420 Вызывает VectorStoreByte4(InterpolatedTangentX, &PackedInterpolatedTangentX)
421 Записывает в A.Vector.Packed значение PackedInterpolatedTangentX ^ SignMask
```

<a id="sym-671374"></a>

## UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 434 · function

```
void UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80202(FColor& A, const FColor& B)
```

Лямбда AST · строки 434–438

```
433 Захват лямбды — [WeightA, WeightB, Half]
435 Объявляет — VectorRegister4Float InterpolatedColor = VectorMultiplyAdd(VectorLoadByte4(&A), WeightA, VectorMultiplyAdd(VectorLoadByte4(&B), WeightB, Half));
437 Вызывает VectorStoreByte4(InterpolatedColor, &A)
```

<a id="sym-671375"></a>

## UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 447 · function

```
int32 UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80302(const int32& SrcTriID)
```

Лямбда AST · строки 447–447

```
447 Захват лямбды — [&Wrapper]
447 Возвращает Wrapper.GetTrackIndex(SrcTriID) + 1
```

<a id="sym-671376"></a>

## UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/GeometryCacheToDynamicMesh.cpp, строка 448 · function

```
int32 UE::Conversion::GeometryCacheToDynamicMesh::__anon75c67cf80402(const int32& SrcTriID)
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [&Wrapper]
448 Возвращает Wrapper.GetMaterialIndex(SrcTriID)
```

<a id="sym-671377"></a>

## UE::Conversion::CanConvertSceneComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 47 · function

```
bool UE::Conversion::CanConvertSceneComponentToDynamicMesh(USceneComponent * Component)
```

AST · строки 47–93

```
49 Если (!Component)
51   Возвращает false
53 Иначе
53   Если (const USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(Component))
55     Ветка препроцессора — #if WITH_EDITOR
56       Объявляет — const USkinnedAsset* SkinnedAsset = (!SkinnedMeshComponent->IsUnreachable() && SkinnedMeshComponent->IsValidLowLevel()) ? SkinnedMeshComponent->GetSkinnedAsset() : nullptr;
57       Возвращает SkinnedAsset && !SkinnedAsset->GetOutermost()->bIsCookedForEditor
58       Ветка препроцессора — #else
59         Возвращает true
62   Иначе
62     Если (Cast<USplineMeshComponent>(Component))
64       Возвращает true
66     Иначе
66       Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
68         Ветка препроцессора — #if WITH_EDITOR
69           Объявляет — const UStaticMesh* StaticMesh = (!StaticMeshComponent->IsUnreachable() && StaticMeshComponent->IsValidLowLevel()) ? StaticMeshComponent->GetStaticMesh().Get() : nullptr;
70           Возвращает StaticMesh && !StaticMesh->GetOutermost()->bIsCookedForEditor
71           Ветка препроцессора — #else
72             Возвращает true
75       Иначе
75         Если (Cast<UDynamicMeshComponent>(Component))
77           Возвращает true
79         Иначе
79           Если (Cast<UBrushComponent>(Component))
81             Возвращает true
83           Иначе
83             Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(Component))
85               Ветка препроцессора — #if WITH_EDITOR
86                 Объявляет — const UGeometryCollection* GeometryCollectionAsset = (!GeometryCollectionComponent->IsUnreachable() && GeometryCollectionComponent->IsValidLowLevel()) ? GeometryCollectionComponent->GetRestCollection() : nullptr;
87                 Возвращает GeometryCollectionAsset && !GeometryCollectionAsset->GetOutermost()->bIsCookedForEditor
88                 Ветка препроцессора — #else
89                   Возвращает true
92 Возвращает false
```

<a id="sym-671378"></a>

## UE::Conversion::Private::ConversionHelper::MapSectionToMaterialID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 104 · function

```
TArray<int32> UE::Conversion::Private::ConversionHelper::MapSectionToMaterialID(const UStaticMesh * Mesh,int32 SourceLOD,bool bHighResLOD)
```

AST · строки 104–169

```
106 Ветка препроцессора — #if WITH_EDITOR
107   Вызывает check(Mesh)
108   Объявляет — TMap<int32, int32> SectionToMaterial;
109   Объявляет — const int32 NumMaterials = Mesh->GetStaticMaterials().Num();
110   Объявляет — int32 NumSectionIndex = 0;
111   Если (bHighResLOD)
115     Объявляет — const FMeshDescription* MeshDescription = Mesh->GetHiResMeshDescription();
116     Если (!MeshDescription)
119       Возвращает TArray<int32>()
121     Объявляет — const FStaticMeshConstAttributes MeshDescriptionAttributes(*MeshDescription);
122     Объявляет — TPolygonGroupAttributesConstRef<FName> MaterialSlotNames = MeshDescriptionAttributes.GetPolygonGroupMaterialSlotNames();
123     Объявляет — int32 SectionIndex = 0;
124     Перебор — for (FPolygonGroupID PolygonGroupID : MeshDescription->PolygonGroups().GetElementIDs())
126       Объявляет — int32 MaterialIndex = PolygonGroupID >= 0 && PolygonGroupID < MaterialSlotNames.GetNumElements() ? Mesh->GetStaticMaterials().IndexOfByPredicate( [&MaterialSlotName = MaterialSlotNames[PolygonGroupID]](const FStaticMaterial& StaticMaterial) { return StaticMaterial.MaterialSlotName == MaterialSlotName; } ) : INDEX_NONE;
129       Если (MaterialIndex != INDEX_NONE)
131         Вызывает SectionToMaterial.Add(SectionIndex, MaterialIndex)
133       Операция — ++SectionIndex
135     Записывает в NumSectionIndex значение SectionIndex
137   Иначе
139     Объявляет — int32 UseLOD = SourceLOD;
140     Объявляет — const FMeshSectionInfoMap& SectionMap = Mesh->GetSectionInfoMap();
141     Объявляет — int32 LODSectionNum = SectionMap.GetSectionNumber(UseLOD);
142     Объявляет — TArray<int32> Result;
143     Цикл — for (int32 SectionIndex = 0; SectionIndex < LODSectionNum; ++SectionIndex)
145       Если (SectionMap.IsValidSection(UseLOD, SectionIndex))
147         Объявляет — int32 MaterialIndex = SectionMap.Get(UseLOD, SectionIndex).MaterialIndex;
148         Вызывает SectionToMaterial.Add(SectionIndex, MaterialIndex)
151     Записывает в NumSectionIndex значение LODSectionNum
154   Объявляет — TArray<int32> Result;
155   Вызывает Result.SetNumUninitialized(NumSectionIndex)
157   Цикл — for (int32 Idx = 0; Idx < Result.Num(); ++Idx)
159     Записывает в Result[Idx] значение Idx
161   Перебор — for (TPair<int32, int32> SectionMaterial : SectionToMaterial)
163     Записывает в Result[SectionMaterial.Key] значение FMath::Clamp(SectionMaterial.Value, 0, NumMaterials - 1)
165   Возвращает Result
166   Ветка препроцессора — #else
167     Возвращает TArray<int32>()
```

<a id="sym-671379"></a>

## UE::Conversion::Private::ConversionHelper::MapSectionToMaterialID::__anon822b3cd90102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 127 · function

```
UE::Conversion::Private::ConversionHelper::MapSectionToMaterialID::__anon822b3cd90102(const FStaticMaterial& StaticMaterial)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [&MaterialSlotName = MaterialSlotNames[PolygonGroupID]]
127 Возвращает StaticMaterial.MaterialSlotName == MaterialSlotName
```

<a id="sym-671380"></a>

## UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh_SourceData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 171 · function

```
bool UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh_SourceData(UStaticMesh * FromStaticMeshAsset,FStaticMeshConversionOptions AssetOptions,EMeshLODType LODType,int32 LODIndex,FDynamicMesh3 & OutMesh,FText & OutErrorMessage)
```

AST · строки 171–291

```
180 Объявляет — using namespace ::UE::Geometry;
182 Объявляет — bool bSuccess = false;
183 Вызывает OutMesh.Clear()
185 Если (!FromStaticMeshAsset)
187   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMeshSource_NullMesh", "Static Mesh is null")
188   Возвращает false
191 Если (LODType != EMeshLODType::MaxAvailable && LODType != EMeshLODType::SourceModel && LODType != EMeshLODType::HiResSourceModel)
193   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMesh_LODNotAvailable", "Requested LOD Type is not available")
194   Возвращает false
197 Ветка препроцессора — #if WITH_EDITOR
198   Если (LODType == EMeshLODType::HiResSourceModel && FromStaticMeshAsset->IsHiResMeshDescriptionValid() == false)
200     Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMesh_HiResLODNotAvailable", "HiResSourceModel LOD Type is not available")
201     Возвращает false
204   Объявляет — const FMeshDescription* SourceMesh = nullptr;
205   Объявляет — const FMeshBuildSettings* BuildSettings = nullptr;
207   Объявляет — TArray<int32> PolygonGroupToMaterialMap = GetPolygonGroupToMaterialIndexMap(FromStaticMeshAsset, LODType, LODIndex);
209   Если ((LODType == EMeshLODType::HiResSourceModel) || (LODType == EMeshLODType::MaxAvailable && FromStaticMeshAsset->IsHiResMeshDescriptionValid()))
212     Записывает в SourceMesh значение FromStaticMeshAsset->GetHiResMeshDescription()
213     Объявляет — const FStaticMeshSourceModel& SourceModel = FromStaticMeshAsset->GetHiResSourceModel();
214     Записывает в BuildSettings значение &SourceModel.BuildSettings
216   Иначе
218     Объявляет — int32 UseLODIndex = FMath::Clamp(LODIndex, 0, FromStaticMeshAsset->GetNumSourceModels() - 1);
219     Записывает в SourceMesh значение FromStaticMeshAsset->GetMeshDescription(UseLODIndex)
220     Объявляет — const FStaticMeshSourceModel& SourceModel = FromStaticMeshAsset->GetSourceModel(UseLODIndex);
221     Записывает в BuildSettings значение &SourceModel.BuildSettings
224   Если (SourceMesh == nullptr)
226     Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMesh_SourceLODIsNull", "Requested SourceModel LOD is null, only RenderData Mesh is available")
227     Возвращает false
230   Объявляет — bool bHasDirtyBuildSettings = BuildSettings->bRecomputeNormals || (BuildSettings->bRecomputeTangents && AssetOptions.bRequestTangents);
232   Объявляет — bool bNeedsBuildScale = AssetOptions.bUseBuildScale && BuildSettings && !BuildSettings->BuildScale3D.Equals(FVector::OneVector);
233   Объявляет — bool bNeedsOtherBuildSettings = AssetOptions.bApplyBuildSettings && bHasDirtyBuildSettings;
235   Объявляет — FMeshDescription LocalSourceMeshCopy;
236   Если (bNeedsBuildScale || bNeedsOtherBuildSettings)
238     Записывает в LocalSourceMeshCopy значение *SourceMesh
240     Объявляет — FStaticMeshAttributes Attributes(LocalSourceMeshCopy);
242     Если (bNeedsBuildScale)
244       Объявляет — FTransform BuildScaleTransform = FTransform::Identity;
245       Вызывает BuildScaleTransform.SetScale3D(BuildSettings->BuildScale3D)
246       Вызывает FStaticMeshOperations::ApplyTransform(LocalSourceMeshCopy, BuildScaleTransform, true /*use correct normal transforms*/)
249     Если (bNeedsOtherBuildSettings)
251       Если (!Attributes.GetTriangleNormals().IsValid() || !Attributes.GetTriangleTangents().IsValid())
254         Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(LocalSourceMeshCopy)
257       Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::BlendOverlappingNormals;
258       Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bRecomputeNormals ? EComputeNTBsFlags::Normals : EComputeNTBsFlags::None
259       Если (AssetOptions.bRequestTangents)
261         Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bRecomputeTangents ? EComputeNTBsFlags::Tangents : EComputeNTBsFlags::None
262         Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bUseMikkTSpace ? EComputeNTBsFlags::UseMikkTSpace : EComputeNTBsFlags::None
264       Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bComputeWeightedNormals ? EComputeNTBsFlags::WeightedNTBs : EComputeNTBsFlags::None
265       Если (AssetOptions.bIgnoreRemoveDegenerates == false)
267         Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bRemoveDegenerates ? EComputeNTBsFlags::IgnoreDegenerateTriangles : EComputeNTBsFlags::None
270       Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(LocalSourceMeshCopy, ComputeNTBsOptions)
273     Записывает в SourceMesh значение &LocalSourceMeshCopy
276   Объявляет — FMeshDescriptionToDynamicMesh Converter;
277   Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение AssetOptions.bIncludeNonManifoldSrcInfo
278   Записывает в Converter.bUseCompactedPolygonGroupIDValues значение true
279   Если (!AssetOptions.bUseSectionMaterialIndices)
281     Вызывает Converter.SetPolygonGroupToMaterialIndexMap(PolygonGroupToMaterialMap)
283   Вызывает Converter.Convert(SourceMesh, OutMesh, AssetOptions.bRequestTangents)
285   Записывает в bSuccess значение true
286   Ветка препроцессора — #else
287     Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromAsset_EditorOnly", "Source Models are not available at Runtime")
290 Возвращает bSuccess
```

<a id="sym-671381"></a>

## UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh_RenderData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 295 · function

```
bool UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh_RenderData(UStaticMesh * FromStaticMeshAsset,UStaticMeshComponent * StaticMeshComponent,FStaticMeshConversionOptions AssetOptions,EMeshLODType LODType,int32 LODIndex,bool bRequestInstanceVertexColors,FDynamicMesh3 & OutMesh,FText & OutErrorMessage)
```

AST с фрагментами · строки 295–376

```
306 Объявляет — using namespace ::UE::Geometry;
308 Вызывает OutMesh.Clear()
310 Если (LODType != EMeshLODType::MaxAvailable && LODType != EMeshLODType::RenderData)
312   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMeshRender_LODNotAvailable", "Requested LOD Type is not available")
313   Возвращает false
316 Ветка препроцессора — #if !WITH_EDITOR
317   Если (FromStaticMeshAsset->bAllowCPUAccess == false)
319     Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMesh_CPUAccess", "StaticMesh bAllowCPUAccess must be set to true to read mesh data at Runtime")
320     Возвращает false
324 Объявляет — int32 UseLODIndex = FMath::Clamp(LODIndex, 0, FromStaticMeshAsset->GetNumLODs() - 1);
326 Объявляет — const FStaticMeshLODResources* LODResources = nullptr;
327 Если (FStaticMeshRenderData* RenderData = FromStaticMeshAsset->GetRenderData())
329   Записывает в LODResources значение &RenderData->LODResources[UseLODIndex]
331 Если (LODResources == nullptr)
333   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMesh_NoLODResources", "LOD Data is not available")
334   Возвращает false
337 Объявляет — FStaticMeshLODResourcesToDynamicMesh::ConversionOptions ConvertOptions;
338 Ветка препроцессора — #if WITH_EDITOR
339   Объявляет — const bool bIsSourceModelValid = FromStaticMeshAsset->IsSourceModelValid(UseLODIndex);
340   Если (AssetOptions.bUseBuildScale && bIsSourceModelValid)
343     Объявляет — const FMeshBuildSettings& LODBuildSettings = FromStaticMeshAsset->GetSourceModel(UseLODIndex).BuildSettings;
344     Записывает в ConvertOptions.BuildScale значение (FVector3d)LODBuildSettings.BuildScale3D
347   Иначе
347     Если (!AssetOptions.bUseBuildScale && !bIsSourceModelValid)
349       Если (!AssetOptions.bUseBuildScale)
349         Операция — 
352 Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMesh_BuildScaleAlreadyBaked", "Requested mesh without BuildScale, but BuildScale is already baked into the RenderData.")
353 Возвращает false
356 Объявляет — FStaticMeshLODResourcesToDynamicMesh Converter;
357 Если (bRequestInstanceVertexColors && StaticMeshComponent && StaticMeshComponent->LODData.IsValidIndex(UseLODIndex))
359   Объявляет — FStaticMeshComponentLODInfo* InstanceMeshLODInfo = &StaticMeshComponent->LODData[UseLODIndex];
360   Объявляет — const bool bValidInstanceData = InstanceMeshLODInfo && InstanceMeshLODInfo->OverrideVertexColors && InstanceMeshLODInfo->OverrideVertexColors->GetAllowCPUAccess() && InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() == LODResources->GetNumVertices();
364   Вызывает Converter.Convert(LODResources, ConvertOptions, OutMesh, bValidInstanceData, [InstanceMeshLODInfo](int32 LODVID) { return InstanceMeshLODInfo->OverrideVertexColors->VertexColor(LODVID); })
370 Иначе
372   Вызывает Converter.Convert(LODResources, ConvertOptions, OutMesh)
375 Возвращает true
```

<a id="sym-671382"></a>

## UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh_RenderData::__anon822b3cd90202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 366 · function

```
UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh_RenderData::__anon822b3cd90202(int32 LODVID)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [InstanceMeshLODInfo]
367 Возвращает InstanceMeshLODInfo->OverrideVertexColors->VertexColor(LODVID)
```

<a id="sym-671383"></a>

## UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 378 · function

```
bool UE::Conversion::Private::ConversionHelper::CopyMeshFromStaticMesh(UStaticMesh * FromStaticMeshAsset,UStaticMeshComponent * StaticMeshComponent,FStaticMeshConversionOptions AssetOptions,EMeshLODType LODType,int32 LODIndex,bool bUseClosestLOD,bool bRequestInstanceVertexColors,FDynamicMesh3 & OutMesh,FText & OutErrorMessage)
```

AST · строки 378–438

```
390 Если (!FromStaticMeshAsset)
392   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromStaticMeshRender_NullMesh", "Static Mesh is null")
393   Возвращает false
396 Если (bUseClosestLOD)
399   Если (LODType == EMeshLODType::MaxAvailable || LODType == EMeshLODType::HiResSourceModel)
401     Записывает в LODIndex значение 0
403   Ветка препроцессора — #if WITH_EDITOR
404     Если (LODType == EMeshLODType::MaxAvailable)
406       Записывает в LODType значение EMeshLODType::HiResSourceModel
408     Если (LODType == EMeshLODType::HiResSourceModel && !FromStaticMeshAsset->IsHiResMeshDescriptionValid())
410       Записывает в LODType значение EMeshLODType::SourceModel
412     Если (LODType == EMeshLODType::SourceModel)
414       Записывает в LODIndex значение FMath::Clamp(LODIndex, 0, FromStaticMeshAsset->GetNumSourceModels() - 1)
415       Если (!FromStaticMeshAsset->GetSourceModel(LODIndex).IsSourceModelInitialized())
417         Записывает в LODType значение EMeshLODType::RenderData
420     Если (LODType == EMeshLODType::RenderData)
422       Записывает в LODIndex значение FMath::Clamp(LODIndex, 0, FromStaticMeshAsset->GetNumLODs() - 1)
424     Ветка препроцессора — #else
425       Записывает в LODType значение EMeshLODType::RenderData
426       Записывает в LODIndex значение FMath::Clamp(LODIndex, 0, FromStaticMeshAsset->GetNumLODs() - 1)
430 Если (LODType == EMeshLODType::RenderData)
432   Возвращает CopyMeshFromStaticMesh_RenderData(FromStaticMeshAsset, StaticMeshComponent, AssetOptions, LODType, LODIndex, bRequestInstanceVertexColors, OutMesh, OutErrorMessage)
434 Иначе
436   Возвращает CopyMeshFromStaticMesh_SourceData(FromStaticMeshAsset, AssetOptions, LODType, LODIndex, OutMesh, OutErrorMessage)
```

<a id="sym-671384"></a>

## UE::Conversion::Private::ConversionHelper::CopyMeshFromSkinnedAsset

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 441 · function

```
bool UE::Conversion::Private::ConversionHelper::CopyMeshFromSkinnedAsset(USkinnedAsset * FromSkinnedAsset,USkinnedMeshComponent * SkinnedMeshComponent,EMeshLODType LODType,int32 LODIndex,bool bUseClosestLOD,bool bWantTangents,FDynamicMesh3 & OutMesh,FText & OutErrorMessage)
```

AST · строки 441–548

```
452 Если (!FromSkinnedAsset)
454   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromSkinnedAsset_NullMesh", "Skinned mesh is null")
455   Возвращает false
458 Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(FromSkinnedAsset);
461 Если (!SkeletalMesh)
463   Записывает в LODType значение EMeshLODType::RenderData
466 Если (bUseClosestLOD)
469   Если (LODType == EMeshLODType::MaxAvailable || LODType == EMeshLODType::HiResSourceModel)
471     Записывает в LODIndex значение 0
473   Ветка препроцессора — #if WITH_EDITOR
474     Если (LODType == EMeshLODType::MaxAvailable || LODType == EMeshLODType::HiResSourceModel)
476       Записывает в LODType значение EMeshLODType::SourceModel
478     Если (LODType == EMeshLODType::SourceModel)
480       Записывает в LODIndex значение FMath::Clamp(LODIndex, 0, SkeletalMesh->GetNumSourceModels() - 1)
481       Если (!SkeletalMesh->GetSourceModel(LODIndex).HasMeshDescription())
483         Записывает в LODType значение EMeshLODType::RenderData
486     Если (LODType == EMeshLODType::RenderData)
488       Записывает в LODIndex значение FMath::Clamp(LODIndex, 0, FromSkinnedAsset->GetLODNum() - 1)
490     Ветка препроцессора — #else
491       Записывает в LODType значение EMeshLODType::RenderData
492       Записывает в LODIndex значение FMath::Clamp(LODIndex, 0, FromSkinnedAsset->GetLODNum() - 1)
496 Если (LODType == EMeshLODType::RenderData)
498   Возвращает SkinnedMeshComponentToDynamicMesh(*SkinnedMeshComponent, OutMesh, LODIndex, bWantTangents)
500 Иначе
502   Ветка препроцессора — #if WITH_EDITOR
503     Объявляет — const FMeshDescription* SourceMesh = nullptr;
506     Если (SkeletalMesh->HasMeshDescription(LODIndex))
508       Записывает в SourceMesh значение SkeletalMesh->GetMeshDescription(LODIndex)
510     Если (SourceMesh == nullptr)
512       Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromSkinnedAsset_LODNotAvailable", "Requested LOD source mesh is not available")
513       Возвращает false
516     Объявляет — TMap<FName, float> MorphTargetWeights;
518     Перебор — for (const TPair<const UMorphTarget*, int32>& MorphTarget: SkinnedMeshComponent->ActiveMorphTargets)
520       Объявляет — const FName MorphName = MorphTarget.Key->GetFName();
521       Объявляет — const float MorphWeight = SkinnedMeshComponent->MorphTargetWeights[MorphTarget.Value];
523       Вызывает MorphTargetWeights.Add(MorphName, MorphWeight)
526     Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = SkinnedMeshComponent->GetComponentSpaceTransforms();
527     Объявляет — FMeshDescription DeformedMesh;
528     Если (!FSkeletalMeshOperations::GetPosedMesh(*SourceMesh, DeformedMesh, ComponentSpaceTransforms, NAME_None, MorphTargetWeights))
530       Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromSkinnedAsset_CannotPose", "Unable to pose the source mesh")
531       Возвращает false
534     Объявляет — FDynamicMesh3 NewMesh;
535     Объявляет — FMeshDescriptionToDynamicMesh Converter;
538     Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение true
540     Вызывает Converter.Convert(&DeformedMesh, OutMesh, bWantTangents)
542     Возвращает true
543     Ветка препроцессора — #else
544       Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromSkinnedAsset_EditorOnly", "Source Models are not available at Runtime")
545       Возвращает false
```

<a id="sym-671385"></a>

## UE::Conversion::GetPolygonGroupToMaterialIndexMap

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 552 · function

```
TArray<int32> UE::Conversion::GetPolygonGroupToMaterialIndexMap(const UStaticMesh * StaticMesh,EMeshLODType LODType,int32 LODIndex)
```

AST · строки 552–570

```
554 Ветка препроцессора — #if WITH_EDITOR
555   Если (LODType == EMeshLODType::RenderData)
558     Возвращает TArray<int32>()
561   Если (LODType == EMeshLODType::MaxAvailable)
563     Записывает в LODType значение StaticMesh->IsHiResMeshDescriptionValid() ? EMeshLODType::HiResSourceModel : EMeshLODType::SourceModel
564     Записывает в LODIndex значение 0
566   Возвращает Private::ConversionHelper::MapSectionToMaterialID(StaticMesh, LODIndex, LODType == EMeshLODType::HiResSourceModel)
567   Ветка препроцессора — #else
568     Возвращает TArray<int32>()
```

<a id="sym-671386"></a>

## UE::Conversion::StaticMeshToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 572 · function

```
bool UE::Conversion::StaticMeshToDynamicMesh(UStaticMesh * InMesh,Geometry::FDynamicMesh3 & OutMesh,FText & OutErrorMessage,const FStaticMeshConversionOptions & ConversionOptions,EMeshLODType LODType,int32 LODIndex,bool bUseClosestLOD)
```

AST · строки 572–579

```
575 Объявляет — constexpr UStaticMeshComponent* StaticMeshComponent = nullptr;
576 Объявляет — constexpr bool bRequestInstanceVertexColors = false;
577 Возвращает Private::ConversionHelper::CopyMeshFromStaticMesh( InMesh, StaticMeshComponent, ConversionOptions, LODType, LODIndex, bUseClosestLOD, bRequestInstanceVertexColors, OutMesh, OutErrorMessage)
```

<a id="sym-671387"></a>

## UE::Conversion::SceneComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 581 · function

```
bool UE::Conversion::SceneComponentToDynamicMesh(USceneComponent * Component,const FToMeshOptions & Options,bool bTransformToWorld,Geometry::FDynamicMesh3 & OutMesh,FTransform & OutLocalToWorld,FText & OutErrorMessage,TArray<UMaterialInterface * > * OutComponentMaterials,TArray<UMaterialInterface * > * OutAssetMaterials)
```

AST · строки 581–859

```
585 Объявляет — using namespace ::UE::Geometry;
587 Объявляет — bool bSuccess = false;
588 Вызывает OutMesh.Clear()
590 Если (!Component)
592   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_NullComponent", "Scene Component is null")
593   Возвращает false
595 Записывает в OutLocalToWorld значение Component->GetComponentTransform()
597 Объявляет — auto GetPrimitiveComponentMaterials = [](UPrimitiveComponent* PrimComp, TArray<UMaterialInterface*>& Materials) { int32 NumMaterials = PrimComp->GetNumMaterials(); Materials.SetNum(NumMaterials); for (int32 k = 0; k < NumMaterials; ++k) { Materials[k] = PrimComp->GetMaterial(k); } };
609 Если (OutComponentMaterials)
611   Вызывает OutComponentMaterials->Empty()
612   Если (UPrimitiveComponent* PrimComp = Cast<UPrimitiveComponent>(Component))
614     Вызывает GetPrimitiveComponentMaterials(PrimComp, *OutComponentMaterials)
619 Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(Component))
621   Объявляет — const int32 NumLODs = SkinnedMeshComponent->GetNumLODs();
622   Объявляет — int32 RequestedLOD = Options.LODType == EMeshLODType::MaxAvailable ? 0 : Options.LODIndex;
623   Если (Options.bUseClosestLOD)
625     Записывает в RequestedLOD значение FMath::Clamp(RequestedLOD, 0, NumLODs - 1)
627   Если (RequestedLOD < 0 || RequestedLOD > NumLODs - 1)
629     Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_MissingSkinnedMeshComponentLOD", "SkinnedMeshComponent requested LOD does not exist")
631   Иначе
633     Если (USkinnedAsset* SkinnedAsset = SkinnedMeshComponent->GetSkinnedAsset())
635       Записывает в bSuccess значение Private::ConversionHelper::CopyMeshFromSkinnedAsset(SkinnedAsset, SkinnedMeshComponent, Options.LODType, Options.LODIndex, Options.bUseClosestLOD, Options.bWantTangents, OutMesh, OutErrorMessage)
636       Если (bSuccess)
638         Вызывает OutMesh.DiscardTriangleGroups()
640         Если (OutAssetMaterials)
642           Объявляет — const TArray<FSkeletalMaterial>& Materials = SkinnedAsset->GetMaterials();
643           Вызывает OutAssetMaterials->SetNum(Materials.Num())
644           Цикл — for (int32 k = 0; k < Materials.Num(); ++k)
646             Записывает в (*OutAssetMaterials)[k] значение Materials[k].MaterialInterface
651     Иначе
653       Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_MissingSkinnedAsset", "SkinnedMeshComponent has a null SkinnedAsset")
657 Иначе
657   Если (USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(Component))
659     Объявляет — UStaticMesh* StaticMesh = SplineMeshComponent->GetStaticMesh();
660     Если (StaticMesh)
662       Объявляет — FStaticMeshConversionOptions AssetOptions;
663       Записывает в AssetOptions.bApplyBuildSettings значение (Options.bWantNormals || Options.bWantTangents)
664       Записывает в AssetOptions.bRequestTangents значение Options.bWantTangents
665       Записывает в bSuccess значение Private::ConversionHelper::CopyMeshFromStaticMesh( StaticMesh, SplineMeshComponent, AssetOptions, Options.LODType, Options.LODIndex, Options.bUseClosestLOD, Options.bWantInstanceColors, OutMesh, OutErrorMessage)
669       Если (bSuccess)
671         Объявляет — const bool bUpdateTangentSpace = Options.bWantTangents;
672         Вызывает SplineDeformDynamicMesh(*SplineMeshComponent, OutMesh, bUpdateTangentSpace)
674         Если (OutAssetMaterials)
676           Объявляет — int32 NumMaterials = StaticMesh->GetStaticMaterials().Num();
677           Вызывает OutAssetMaterials->SetNum(NumMaterials)
678           Цикл — for (int32 k = 0; k < NumMaterials; ++k)
680             Записывает в (*OutAssetMaterials)[k] значение StaticMesh->GetMaterial(k)
685     Иначе
687       Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromSplineMeshComponent_MissingStaticMesh", "SplineMeshComponent has a null StaticMesh")
690   Иначе
690     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
692       Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
693       Если (StaticMesh)
695         Объявляет — FStaticMeshConversionOptions AssetOptions;
696         Записывает в AssetOptions.bApplyBuildSettings значение (Options.bWantNormals || Options.bWantTangents)
697         Записывает в AssetOptions.bRequestTangents значение Options.bWantTangents
698         Объявляет — bool bRequestInstanceVertexColors = Options.bWantInstanceColors;
699         Записывает в bSuccess значение Private::ConversionHelper::CopyMeshFromStaticMesh( StaticMesh, StaticMeshComponent, AssetOptions, Options.LODType, Options.LODIndex, Options.bUseClosestLOD, bRequestInstanceVertexColors, OutMesh, OutErrorMessage)
703         Если (UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent))
705           Объявляет — FDynamicMesh3 InstancedMesh = MoveTemp(OutMesh);
706           Вызывает OutMesh.Clear()
708           Объявляет — FDynamicMesh3 AccumMesh;
709           Вызывает AccumMesh.EnableMatchingAttributes(InstancedMesh)
710           Объявляет — FDynamicMeshEditor Editor(&AccumMesh);
711           Объявляет — FMeshIndexMappings Mappings;
713           Объявляет — int32 NumInstances = ISMComponent->GetInstanceCount();
714           Цикл — for (int32 InstanceIdx = 0; InstanceIdx < NumInstances; ++InstanceIdx)
716             Если (ISMComponent->IsValidInstance(InstanceIdx))
718               Объявляет — FTransform InstanceTransform;
719               Вызывает ISMComponent->GetInstanceTransform(InstanceIdx, InstanceTransform, /*bWorldSpace=*/false)
720               Объявляет — FTransformSRT3d XForm(InstanceTransform);
722               Вызывает Mappings.Reset()
723               Вызывает Editor.AppendMesh(&InstancedMesh, Mappings, [&](int, const FVector3d& Position) { return XForm.TransformPosition(Position); }, [&](int, const FVector3d& Normal) { return XForm.TransformNormal(Normal); })
729           Записывает в OutMesh значение MoveTemp(AccumMesh)
732         Если (OutAssetMaterials)
734           Объявляет — int32 NumMaterials = StaticMesh->GetStaticMaterials().Num();
735           Вызывает OutAssetMaterials->SetNum(NumMaterials)
736           Цикл — for (int32 k = 0; k < NumMaterials; ++k)
738             Записывает в (*OutAssetMaterials)[k] значение StaticMesh->GetMaterial(k)
742       Иначе
744         Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_MissingStaticMesh", "StaticMeshComponent has a null StaticMesh")
747     Иначе
747       Если (UDynamicMeshComponent* DynamicMeshComponent = Cast<UDynamicMeshComponent>(Component))
749         Объявляет — UDynamicMesh* CopyDynamicMesh = DynamicMeshComponent->GetDynamicMesh();
750         Если (CopyDynamicMesh)
752           Вызывает CopyDynamicMesh->ProcessMesh([&](const FDynamicMesh3& Mesh) { OutMesh = Mesh; })
756           Записывает в bSuccess значение true
758         Иначе
760           Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_MissingDynamicMesh", "DynamicMeshComponent has a null DynamicMesh")
763       Иначе
763         Если (UBrushComponent* BrushComponent = Cast<UBrushComponent>(Component))
765           Объявляет — FVolumeToMeshOptions VolOptions;
766           Записывает в VolOptions.bMergeVertices значение true
767           Записывает в VolOptions.bAutoRepairMesh значение true
768           Записывает в VolOptions.bOptimizeMesh значение true
769           Записывает в VolOptions.bSetGroups значение true
771           Вызывает OutMesh.EnableTriangleGroups()
772           Вызывает BrushComponentToDynamicMesh(BrushComponent, OutMesh, VolOptions)
775           Вызывает OutMesh.EnableAttributes()
776           Если (Options.bWantNormals)
778             Объявляет — FDynamicMeshNormalOverlay* Normals = OutMesh.Attributes()->PrimaryNormals();
779             Вызывает FMeshNormals::InitializeOverlayTopologyFromFaceGroups(&OutMesh, Normals)
780             Вызывает FMeshNormals::QuickRecomputeOverlayNormals(OutMesh)
783           Если (OutMesh.TriangleCount() > 0)
785             Записывает в bSuccess значение true
787           Иначе
789             Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_InvalidBrushConversion", "BrushComponent conversion produced 0 triangles")
792         Иначе
792           Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(Component))
794             Если (const UGeometryCollection* RestCollection = GeometryCollectionComponent->GetRestCollection())
796               Если (const FGeometryCollection* Collection = RestCollection->GetGeometryCollection().Get())
798                 Объявляет — FTransform UnusedTransform;
799                 Объявляет — const TArray<FTransform3f>& DynamicTransforms = GeometryCollectionComponent->GetComponentSpaceTransforms3f();
800                 Если (!DynamicTransforms.IsEmpty())
802                   Вызывает ConvertGeometryCollectionToDynamicMesh(OutMesh, UnusedTransform, false, *Collection, true, DynamicTransforms, false, Collection->TransformIndex.GetConstArray())
804                 Иначе
806                   Вызывает ConvertGeometryCollectionToDynamicMesh(OutMesh, UnusedTransform, false, *Collection, true, TArrayView<const FTransform3f>(Collection->Transform.GetConstArray()), true, Collection->TransformIndex.GetConstArray())
808                 Записывает в bSuccess значение true
810                 Если (OutAssetMaterials)
813                   Записывает в *OutAssetMaterials значение RestCollection->Materials
816               Иначе
818                 Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_MissingCollectionData", "GeometryCollectionComponent has null Geometry Collection data")
821             Иначе
823               Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_MissingRestCollection", "GeometryCollectionComponent has null Rest Collection object")
826           Иначе
826             Если (UGeometryCacheComponent* GeometryCacheComponent = Cast<UGeometryCacheComponent>(Component))
828               Если (UGeometryCache* GeometryCache = GeometryCacheComponent->GetGeometryCache())
830                 Объявляет — UE::Conversion::FGeometryCacheToDynamicMeshOptions GeometryCacheOptions;
831                 Записывает в GeometryCacheOptions.Time значение GeometryCacheComponent->GetAnimationTime()
832                 Записывает в GeometryCacheOptions.bLooping значение GeometryCacheComponent->IsLooping()
833                 Записывает в GeometryCacheOptions.bReversed значение GeometryCacheComponent->IsPlayingReversed()
834                 Записывает в GeometryCacheOptions.bAllowInterpolation значение true
835                 Записывает в GeometryCacheOptions.bWantTangents значение Options.bWantTangents
836                 Записывает в bSuccess значение UE::Conversion::GeometryCacheToDynamicMesh(*GeometryCache, OutMesh, GeometryCacheOptions)
837                 Если (!bSuccess)
839                   Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_GeometryCacheComponentFailed", "Conversion from Geometry Cache to Dynamic Mesh failed")
842               Иначе
844                 Записывает в OutErrorMessage значение LOCTEXT("CopyMeshFromComponent_MissingGeometryCache", "GeometryCacheComponent has null Geometry Cache object")
847             Иначе
849               Записывает в OutErrorMessage значение FText::FormatOrdered(LOCTEXT("CopyMeshFromComponent_UnsupportedComponentType", "Scene Component \"{0}\" has unsupported type"), FText::FromName(Component->GetFName()))
853 Если (bSuccess && bTransformToWorld)
855   Вызывает MeshTransforms::ApplyTransform(OutMesh, (FTransformSRT3d)OutLocalToWorld, true)
858 Возвращает bSuccess
```

<a id="sym-671388"></a>

## UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 598 · function

```
UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90302(UPrimitiveComponent* PrimComp, TArray<UMaterialInterface*>& Materials)
```

Лямбда AST · строки 598–605

```
597 Захват лямбды — []
599 Объявляет — int32 NumMaterials = PrimComp->GetNumMaterials();
600 Вызывает Materials.SetNum(NumMaterials)
601 Цикл — for (int32 k = 0; k < NumMaterials; ++k)
603   Записывает в Materials[k] значение PrimComp->GetMaterial(k)
```

<a id="sym-671389"></a>

## UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 724 · function

```
UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90402(int, const FVector3d& Position)
```

Лямбда AST · строки 724–724

```
724 Захват лямбды — [&]
724 Возвращает XForm.TransformPosition(Position)
```

<a id="sym-671390"></a>

## UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 725 · function

```
UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90502(int, const FVector3d& Normal)
```

Лямбда AST · строки 725–725

```
725 Захват лямбды — [&]
725 Возвращает XForm.TransformNormal(Normal)
```

<a id="sym-671391"></a>

## UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SceneComponentToDynamicMesh.cpp, строка 753 · function

```
UE::Conversion::SceneComponentToDynamicMesh::__anon822b3cd90602(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 753–755

```
752 Захват лямбды — [&]
754 Записывает в OutMesh значение Mesh
```

<a id="sym-671392"></a>

## UE::Conversion::FSkinnedComponentWrapper::FSkinnedComponentWrapper

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 38 · function

```
UE::Conversion::FSkinnedComponentWrapper::FSkinnedComponentWrapper(USkinnedMeshComponent & SkinnedMeshComponent,int32 RequestedLOD,bool UseDisabledSections,bool bWantTangents)
```

AST · строки 38–182

```
39 Инициализирует — : Component(&SkinnedMeshComponent) , LOD(RequestedLOD) , bUseDisabledSections(UseDisabledSections) , bHasTangents(bWantTangents) , Asset(SkinnedMeshComponent.GetSkinnedAsset()) , SkeletalMeshRenderData(SkinnedMeshComponent.MeshObject->GetSkeletalMeshRenderData())
46 Объявляет — const int32 MinLODIndex = SkinnedMeshComponent.ComputeMinLOD();
47 Объявляет — const int32 MaxLODIndex = SkinnedMeshComponent.GetNumLODs() - 1;
48 Записывает в LOD значение FMath::Clamp<int32>(RequestedLOD, MinLODIndex, MaxLODIndex)
49 Если (LOD != RequestedLOD)
51   Вызывает UE_LOGF(LogGeometry, Warning, "Requesting LOD %d within [%d, %d], clamping to %d", RequestedLOD, MinLODIndex, MaxLODIndex, LOD)
54 Записывает в SrcLODInfo значение Asset->GetLODInfo(LOD)
55 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData.LODRenderData[LOD];
56 Записывает в IndexBuffer значение LODData.MultiSizeIndexContainer.GetIndexBuffer()
59 Вызывает Component->GetCPUSkinnedVertices(SkinnedVertices, LOD)
61 Объявляет — const int32 NumSections = LODData.RenderSections.Num();
63 Объявляет — auto SkipSection = [&](const FSkelMeshRenderSection& SkelMeshSection) { return ( !bUseDisabledSections && !SkinnedMeshComponent.IsMaterialSectionShown(SkelMeshSection.MaterialIndex, LOD)); };
69 Объявляет — int32 NumTris = 0;
70 Объявляет — int32 NumVerts = 0;
73 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
75   Объявляет — const FSkelMeshRenderSection& SkelMeshSection = LODData.RenderSections[SectionIndex];
77   Если (SkipSection(SkelMeshSection))
79     Переходит к следующей итерации — continue;
81   Обновляет NumTris операцией += с SkelMeshSection.NumTriangles
82   Обновляет NumVerts операцией += с SkelMeshSection.NumVertices
87 Объявляет — bool bLogMeshInfoDueToErrors = false;
89 Вызывает VertIDs.Reserve(NumVerts)
90 Перебор — for (const FSkelMeshRenderSection& Section : LODData.RenderSections)
92   Если (SkipSection(Section))
94     Переходит к следующей итерации — continue;
97   Объявляет — const int32 BaseVertexIndex = static_cast<int32>( Section.BaseVertexIndex);
98   Объявляет — const int32 NumSectionVtx = static_cast<int32>( Section.NumVertices );
99   Цикл — for (int32 VtxIndex = BaseVertexIndex; VtxIndex < NumSectionVtx + BaseVertexIndex; ++VtxIndex)
101     Если (ensure(VtxIndex < SkinnedVertices.Num()))
103       Вызывает VertIDs.Add(VtxIndex)
105     Иначе
107       Записывает в bLogMeshInfoDueToErrors значение true
112 Если (bLogMeshInfoDueToErrors)
114   Вызывает UE_LOGF(LogGeometry, Display, "LOD vertex mismatch with [%ls -> %ls]", *SkinnedMeshComponent.GetPathName(), *SkinnedMeshComponent.GetSkinnedAsset()->GetPathName())
115   Вызывает UE_LOGF(LogGeometry, Display, " - Total Vertex Count: %d", SkinnedVertices.Num())
116   Вызывает UE_LOGF(LogGeometry, Display, " - Render Data Vertex Count: %d", LODData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
117   Вызывает UE_LOGF(LogGeometry, Display, " - Total Index/Triangle Count: %d / %d ", IndexBuffer->Num(), IndexBuffer->Num() / 3)
119   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODData.RenderSections.Num(); SectionIndex++)
121     Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionIndex];
122     Вызывает UE_LOGF(LogGeometry, Display, " - Section[%d]: Skip? %ls", SectionIndex, SkipSection(Section) ? TEXT("Yes") : TEXT("No"))
123     Вызывает UE_LOGF(LogGeometry, Display, " - - Vertex Base: %d - Vertex Count: %d", Section.BaseVertexIndex, Section.NumVertices)
124     Вызывает UE_LOGF(LogGeometry, Display, " - - Index Base: %d - Triangle Base: %d - Triangle Count: %d", Section.BaseIndex, Section.BaseIndex / 3, Section.NumTriangles)
130 Объявляет — const FSkinWeightVertexBuffer* SkinWeightBuffer = Component->GetSkinWeightBuffer(LOD);
131 Объявляет — const bool bSkinWeightsValid = SkinWeightBuffer && SkinWeightBuffer->GetDataVertexBuffer() && SkinWeightBuffer->GetDataVertexBuffer()->IsInitialized() && SkinWeightBuffer->GetDataVertexBuffer()->GetNumVertices() > 0;
133 Если (bSkinWeightsValid)
135   Вызывает SkinWeights.Reserve(NumVerts)
136   Перебор — for (const FSkelMeshRenderSection& Section : LODData.RenderSections)
138     Если (SkipSection(Section))
140       Переходит к следующей итерации — continue;
143     Объявляет — const int32 BaseVertexIndex = static_cast<int32>(Section.BaseVertexIndex);
144     Объявляет — const int32 NumSectionVtx = static_cast<int32>(Section.NumVertices);
145     Цикл — for (int32 VtxIndex = BaseVertexIndex; VtxIndex < NumSectionVtx + BaseVertexIndex; ++VtxIndex)
147       Объявляет — FSkinWeightInfo SrcWeights = SkinWeightBuffer->GetVertexSkinWeights(VtxIndex);
149       Цикл — for (int32 Idx = 0; Idx < MAX_TOTAL_INFLUENCES; ++Idx)
151         Объявляет — const int32 SectionBoneIdx = static_cast<int32>(SrcWeights.InfluenceBones[Idx]);
152         Если (ensure(SectionBoneIdx < Section.BoneMap.Num()))
154           Записывает в SrcWeights.InfluenceBones[Idx] значение Section.BoneMap[SectionBoneIdx]
157       Вызывает SkinWeights.Add(SrcWeights)
163 Вызывает TriIDs.Reserve(NumTris)
164 Вызывает TriIDtoSectionID.Init(-1, NumTris)
165 Цикл — for (int32 s = 0; s < NumSections; ++s)
167   Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[s];
168   Если (SkipSection(Section))
170     Переходит к следующей итерации — continue;
172   Объявляет — const int32 BaseIndex = Section.BaseIndex;
173   Объявляет — const int32 BaseTriIdx = BaseIndex / 3;
174   Объявляет — const int32 NumSectionTris = static_cast<int32>(Section.NumTriangles);
175   Цикл — for (int32 j = BaseTriIdx; j < BaseTriIdx + NumSectionTris; ++j)
177     Вызывает TriIDs.Add(j)
178     Записывает в TriIDtoSectionID[j] значение s
```

<a id="sym-671393"></a>

## UE::Conversion::FSkinnedComponentWrapper::FSkinnedComponentWrapper::__anon21eb7c510102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 64 · function

```
UE::Conversion::FSkinnedComponentWrapper::FSkinnedComponentWrapper::__anon21eb7c510102(const FSkelMeshRenderSection& SkelMeshSection)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&]
65 Возвращает ( !bUseDisabledSections && !SkinnedMeshComponent.IsMaterialSectionShown(SkelMeshSection.MaterialIndex, LOD))
```

<a id="sym-671394"></a>

## UE::Conversion::FSkinnedComponentWrapper::NumTris

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 184 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::NumTris() const
```

Возвращает результат TriIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает TriIDs.Num()
```

<a id="sym-671395"></a>

## UE::Conversion::FSkinnedComponentWrapper::NumVerts

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 188 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::NumVerts() const
```

Возвращает результат VertIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает VertIDs.Num()
```

<a id="sym-671396"></a>

## UE::Conversion::FSkinnedComponentWrapper::NumUVLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 193 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::NumUVLayers() const
```

AST · строки 193–197

```
195 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData.LODRenderData[LOD];
196 Возвращает static_cast<int32>( LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() )
```

<a id="sym-671397"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetVertIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 200 · function

```
const TArray<VertIDType> & UE::Conversion::FSkinnedComponentWrapper::GetVertIDs() const
```

Границы Ctags · строки 200–203

```
202 Возвращает VertIDs
```

<a id="sym-671398"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 205 · function

```
FVector3d UE::Conversion::FSkinnedComponentWrapper::GetPosition(VertIDType VtxID) const
```

AST · строки 205–208

```
207 Возвращает static_cast<FVector3d>(SkinnedVertices[VtxID].Position)
```

<a id="sym-671399"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetTriIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 211 · function

```
const TArray<TriIDType> & UE::Conversion::FSkinnedComponentWrapper::GetTriIDs() const
```

Границы Ctags · строки 211–214

```
213 Возвращает TriIDs
```

<a id="sym-671400"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 216 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::GetTri(TriIDType TriID,VertIDType & VID0,VertIDType & VID1,VertIDType & VID2) const
```

AST · строки 216–230

```
218 Объявляет — int32 Offset = TriID * 3;
221 Объявляет — const FRawStaticIndexBuffer16or32Interface& Indices = *IndexBuffer;
222 Объявляет — auto GetVID = [&Indices](int32 i){ return static_cast<VertIDType>(Indices.Get(i));};
224 Записывает в VID0 значение GetVID( Offset )
225 Записывает в VID1 значение GetVID( Offset + 1)
226 Записывает в VID2 значение GetVID( Offset + 2)
229 Возвращает true
```

<a id="sym-671401"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetTri::__anon21eb7c510202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 222 · function

```
UE::Conversion::FSkinnedComponentWrapper::GetTri::__anon21eb7c510202(int32 i)
```

Лямбда AST · строки 222–222

```
222 Захват лямбды — [&Indices]
222 Возвращает static_cast<VertIDType>(Indices.Get(i))
```

<a id="sym-671402"></a>

## UE::Conversion::FSkinnedComponentWrapper::HasNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 233 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::HasNormals() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–233

```
233 Возвращает true
```

<a id="sym-671403"></a>

## UE::Conversion::FSkinnedComponentWrapper::HasTangents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 234 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::HasTangents() const
```

AST · строки 234–234

```
234 Возвращает bHasTangents
```

<a id="sym-671404"></a>

## UE::Conversion::FSkinnedComponentWrapper::HasBiTangents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 235 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::HasBiTangents() const
```

AST · строки 235–235

```
235 Возвращает bHasTangents
```

<a id="sym-671405"></a>

## UE::Conversion::FSkinnedComponentWrapper::HasColors

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 237 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::HasColors() const
```

AST · строки 237–241

```
239 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData.LODRenderData[LOD];
240 Возвращает (LODData.StaticVertexBuffers.ColorVertexBuffer.IsInitialized() && LODData.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
```

<a id="sym-671406"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWedgeIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 244 · function

```
void UE::Conversion::FSkinnedComponentWrapper::GetWedgeIDs(const TriIDType & TriID,WedgeIDType & WID0,WedgeIDType & WID1,WedgeIDType & WID2) const
```

AST · строки 244–250

```
246 Объявляет — int32 Offset = 3 * TriID;
247 Записывает в WID0 значение Offset
248 Записывает в WID1 значение Offset + 1
249 Записывает в WID2 значение Offset + 2
```

<a id="sym-671407"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWedgeUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 252 · function

```
FVector2f UE::Conversion::FSkinnedComponentWrapper::GetWedgeUV(int32 UVLayerIndex,WedgeIDType WID) const
```

AST · строки 252–256

```
254 Объявляет — const FFinalSkinVertex& SkinnedVertex = GetWedgeVertexInstance(WID);
255 Возвращает static_cast<FVector2f>( SkinnedVertex.TextureCoordinates[UVLayerIndex] )
```

<a id="sym-671408"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWedgeNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 258 · function

```
FVector3f UE::Conversion::FSkinnedComponentWrapper::GetWedgeNormal(WedgeIDType WID) const
```

AST · строки 258–262

```
260 Объявляет — const FFinalSkinVertex& SkinnedVertex = GetWedgeVertexInstance(WID);
261 Возвращает SkinnedVertex.TangentZ.ToFVector3f()
```

<a id="sym-671409"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWedgeTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 264 · function

```
FVector3f UE::Conversion::FSkinnedComponentWrapper::GetWedgeTangent(WedgeIDType WID) const
```

AST · строки 264–268

```
266 Объявляет — const FFinalSkinVertex& SkinnedVertex = GetWedgeVertexInstance(WID);
267 Возвращает SkinnedVertex.TangentX.ToFVector3f()
```

<a id="sym-671410"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWedgeBiTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 270 · function

```
FVector3f UE::Conversion::FSkinnedComponentWrapper::GetWedgeBiTangent(WedgeIDType WID) const
```

AST · строки 270–278

```
272 Объявляет — const FFinalSkinVertex& SkinnedVertex = GetWedgeVertexInstance(WID);
273 Объявляет — const FVector3f TangentX = SkinnedVertex.TangentX.ToFVector3f();
274 Объявляет — const FVector3f TangentZ = SkinnedVertex.TangentZ.ToFVector3f();
275 Объявляет — const float OrientationSign = SkinnedVertex.TangentZ.ToFVector4f().W;
276 Объявляет — const FVector3f TangentY = (TangentZ.Cross(TangentX)).GetSafeNormal() * OrientationSign;
277 Возвращает TangentY
```

<a id="sym-671411"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWedgeColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 280 · function

```
FVector4f UE::Conversion::FSkinnedComponentWrapper::GetWedgeColor(WedgeIDType WID) const
```

AST · строки 280–291

```
282 Объявляет — FLinearColor LinearColor = FLinearColor::White;
283 Если (HasColors())
285   Объявляет — const int32 VID = GetVertID(WID);
286   Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData.LODRenderData[LOD];
287   Объявляет — const FColor& Color = LODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VID);
288   Записывает в LinearColor значение Color.ReinterpretAsLinear()
290 Возвращает FVector4f(LinearColor.R, LinearColor.G, LinearColor.B, LinearColor.A)
```

<a id="sym-671412"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetMaterialIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 294 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::GetMaterialIndex(TriIDType TriID) const
```

AST · строки 294–310

```
296 Объявляет — int32 SectionID = TriIDtoSectionID[TriID];
297 Вызывает check(SectionID > -1)
299 Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData.LODRenderData[LOD];
300 Объявляет — const FSkelMeshRenderSection& Section = LODData.RenderSections[SectionID];
302 Объявляет — int32 MaterialIndex = Section.MaterialIndex;
304 Если (SrcLODInfo->LODMaterialMap.IsValidIndex(SectionID) && SrcLODInfo->LODMaterialMap[SectionID] != INDEX_NONE)
306   Записывает в MaterialIndex значение FMath::Clamp<int32>(SrcLODInfo->LODMaterialMap[SectionID], 0, Asset->GetMaterials().Num() - 1)
309 Возвращает MaterialIndex
```

<a id="sym-671413"></a>

## UE::Conversion::FSkinnedComponentWrapper::NumSkinWeightAttributes

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 312 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::NumSkinWeightAttributes() const
```

AST · строки 312–317

```
314 Объявляет — const bool bSkinWeightsValid = SkinWeights.Num() == SkinnedVertices.Num();
316 Возвращает static_cast<int32>(bSkinWeightsValid)
```

<a id="sym-671414"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetVertexSkinWeight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 319 · function

```
UE::AnimationCore::FBoneWeights UE::Conversion::FSkinnedComponentWrapper::GetVertexSkinWeight(int32 SkinWeightAttributeIndex,VertIDType VertexID) const
```

AST · строки 319–329

```
321 Вызывает checkfSlow(SkinWeightAttributeIndex == 0, TEXT("USkinnedMeshComponent can have at most one skin weight attribute"))
322 Вызывает checkfSlow(VertexID < SkinWeights.Num() && VertexID >= 0, TEXT("Invalid vertex id"))
324 Объявляет — const FSkinWeightInfo& WeightInfo = SkinWeights[VertexID];
326 Объявляет — const UE::AnimationCore::FBoneWeights Weights = UE::AnimationCore::FBoneWeights::Create(WeightInfo.InfluenceBones, WeightInfo.InfluenceWeights);
328 Возвращает Weights
```

<a id="sym-671415"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetSkinWeightAttributeName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 331 · function

```
FName UE::Conversion::FSkinnedComponentWrapper::GetSkinWeightAttributeName(int32 SkinWeightAttributeIndex) const
```

AST · строки 331–336

```
333 Вызывает checkfSlow(SkinWeightAttributeIndex == 0, TEXT("USkinnedMeshComponent can have at most one skin weight attribute"))
335 Возвращает FSkeletalMeshAttributes::DefaultSkinWeightProfileName
```

<a id="sym-671416"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetNumBones

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 339 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::GetNumBones() const
```

AST · строки 339–342

```
341 Возвращает Asset->GetRefSkeleton().GetRawBoneNum()
```

<a id="sym-671417"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetBoneName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 344 · function

```
FName UE::Conversion::FSkinnedComponentWrapper::GetBoneName(int32 BoneIdx) const
```

AST · строки 344–352

```
346 Если (ensure(BoneIdx >= 0 && BoneIdx < GetNumBones()))
348   Возвращает Asset->GetRefSkeleton().GetRawRefBoneInfo()[BoneIdx].Name
351 Возвращает NAME_None
```

<a id="sym-671418"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetBoneParentIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 354 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::GetBoneParentIndex(int32 BoneIdx) const
```

AST · строки 354–362

```
356 Если (ensure(BoneIdx >= 0 && BoneIdx < GetNumBones()))
358   Возвращает Asset->GetRefSkeleton().GetRawRefBoneInfo()[BoneIdx].ParentIndex
361 Возвращает INDEX_NONE
```

<a id="sym-671419"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetBonePose

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 364 · function

```
FTransform UE::Conversion::FSkinnedComponentWrapper::GetBonePose(int32 BoneIdx) const
```

AST · строки 364–372

```
366 Если (ensure(BoneIdx >= 0 && BoneIdx < GetNumBones()))
368   Возвращает Asset->GetRefSkeleton().GetRawRefBonePose()[BoneIdx]
371 Возвращает FTransform::Identity
```

<a id="sym-671420"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetBoneColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 374 · function

```
FVector4f UE::Conversion::FSkinnedComponentWrapper::GetBoneColor(int32 BoneIdx) const
```

Возвращает результат FVector4f::One без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает FVector4f::One()
```

<a id="sym-671421"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetUVIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 380 · function

```
const TArray<int32> & UE::Conversion::FSkinnedComponentWrapper::GetUVIDs(int32 LayerID) const
```

Границы Ctags · строки 380–380

```
380 Возвращает EmptyArray
```

<a id="sym-671422"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetUV

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 381 · function

```
FVector2f UE::Conversion::FSkinnedComponentWrapper::GetUV(int32 LayerID,UVIDType UVID) const
```

AST · строки 381–381

```
381 Вызывает check(0)
381 Возвращает FVector2f()
```

<a id="sym-671423"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetUVTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 382 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::GetUVTri(int32 LayerID,const TriIDType &,UVIDType & ID0,UVIDType & ID1,UVIDType & ID2) const
```

AST · строки 382–382

```
382 Записывает в ID0 значение ID1 = ID2 = UVIDType(-1)
382 Возвращает false
```

<a id="sym-671424"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetNormalIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 384 · function

```
const TArray<int32> & UE::Conversion::FSkinnedComponentWrapper::GetNormalIDs() const
```

Границы Ctags · строки 384–384

```
384 Возвращает EmptyArray
```

<a id="sym-671425"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetNormal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 385 · function

```
FVector3f UE::Conversion::FSkinnedComponentWrapper::GetNormal(NormalIDType ID) const
```

AST · строки 385–385

```
385 Вызывает check(0)
385 Возвращает FVector3f()
```

<a id="sym-671426"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetNormalTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 386 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::GetNormalTri(const TriIDType &,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 386–386

```
386 Записывает в ID0 значение ID1 = ID2 = NormalIDType(-1)
386 Возвращает false
```

<a id="sym-671427"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetTangentIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 388 · function

```
const TArray<int32> & UE::Conversion::FSkinnedComponentWrapper::GetTangentIDs() const
```

Границы Ctags · строки 388–388

```
388 Возвращает EmptyArray
```

<a id="sym-671428"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 389 · function

```
FVector3f UE::Conversion::FSkinnedComponentWrapper::GetTangent(NormalIDType ID) const
```

AST · строки 389–389

```
389 Вызывает check(0)
389 Возвращает FVector3f()
```

<a id="sym-671429"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetTangentTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 390 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::GetTangentTri(const TriIDType &,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 390–390

```
390 Записывает в ID0 значение ID1 = ID2 = NormalIDType(-1)
390 Возвращает false
```

<a id="sym-671430"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetBiTangentIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 393 · function

```
const TArray<int32> & UE::Conversion::FSkinnedComponentWrapper::GetBiTangentIDs() const
```

Границы Ctags · строки 393–393

```
393 Возвращает EmptyArray
```

<a id="sym-671431"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetBiTangent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 394 · function

```
FVector3f UE::Conversion::FSkinnedComponentWrapper::GetBiTangent(NormalIDType ID) const
```

AST · строки 394–394

```
394 Вызывает check(0)
394 Возвращает FVector3f()
```

<a id="sym-671432"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetBiTangentTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 395 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::GetBiTangentTri(const TriIDType &,NormalIDType & ID0,NormalIDType & ID1,NormalIDType & ID2) const
```

AST · строки 395–395

```
395 Записывает в ID0 значение ID1 = ID2 = NormalIDType(-1)
395 Возвращает false
```

<a id="sym-671433"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetColorIDs

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 397 · function

```
const TArray<int32> & UE::Conversion::FSkinnedComponentWrapper::GetColorIDs() const
```

Границы Ctags · строки 397–397

```
397 Возвращает EmptyArray
```

<a id="sym-671434"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 398 · function

```
FVector4f UE::Conversion::FSkinnedComponentWrapper::GetColor(ColorIDType ID) const
```

AST · строки 398–398

```
398 Вызывает check(0)
398 Возвращает FVector4f()
```

<a id="sym-671435"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetColorTri

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 399 · function

```
bool UE::Conversion::FSkinnedComponentWrapper::GetColorTri(const TriIDType &,ColorIDType & ID0,ColorIDType & ID1,ColorIDType & ID2) const
```

AST · строки 399–399

```
399 Записывает в ID0 значение ID1 = ID2 = ColorIDType(-1)
399 Возвращает false
```

<a id="sym-671436"></a>

## UE::Conversion::FSkinnedComponentWrapper::NumWeightMapLayers

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 401 · function

```
int32 UE::Conversion::FSkinnedComponentWrapper::NumWeightMapLayers() const
```

AST · строки 401–401

```
401 Возвращает 0
```

<a id="sym-671437"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetVertexWeight

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 402 · function

```
float UE::Conversion::FSkinnedComponentWrapper::GetVertexWeight(int32 WeightMapIndex,int32 SrcVertID) const
```

AST · строки 402–402

```
402 Возвращает 0
```

<a id="sym-671438"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWeightMapName

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 403 · function

```
FName UE::Conversion::FSkinnedComponentWrapper::GetWeightMapName(int32 WeightMapIndex) const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает FName()
```

<a id="sym-671439"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetWedgeVertexInstance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 409 · function

```
const FFinalSkinVertex & UE::Conversion::FSkinnedComponentWrapper::GetWedgeVertexInstance(WedgeIDType WID) const
```

Границы Ctags · строки 409–413

```
411 Объявляет — int32 VertID = GetVertID(WID);
412 Возвращает SkinnedVertices[VertID]
```

<a id="sym-671440"></a>

## UE::Conversion::FSkinnedComponentWrapper::GetVertID

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 416 · function

```
const VertIDType UE::Conversion::FSkinnedComponentWrapper::GetVertID(int32 WedgeID) const
```

AST · строки 416–420

```
418 Объявляет — const FRawStaticIndexBuffer16or32Interface& Indices = *IndexBuffer;
419 Возвращает static_cast<VertIDType>(Indices.Get(WedgeID))
```

<a id="sym-671441"></a>

## UE::Conversion::SkinnedMeshComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 449 · function

```
bool UE::Conversion::SkinnedMeshComponentToDynamicMesh(USkinnedMeshComponent & SkinnedMeshComponent,Geometry::FDynamicMesh3 & MeshOut,int32 RequestedLOD,bool bWantTangents)
```

AST · строки 449–487

```
452 Вызывает MeshOut.Clear()
454 Объявляет — const int32 NumLODs = SkinnedMeshComponent.GetNumLODs();
455 Объявляет — const bool bIsValidSkinnedMeshComponent = SkinnedMeshComponent.MeshObject && SkinnedMeshComponent.IsVisible();
457 Если (!bIsValidSkinnedMeshComponent)
459   Возвращает false
462 Если (RequestedLOD < 0 || RequestedLOD > NumLODs - 1)
464   Возвращает false
467 Если (!SkinnedMeshComponent.GetSkinnedAsset())
469   Возвращает false
473 Объявляет — constexpr bool bUseDisabledSections = false;
474 Объявляет — FSkinnedComponentWrapper SkinnedComponentWrapper(SkinnedMeshComponent, RequestedLOD, bUseDisabledSections, bWantTangents);
478 Объявляет — constexpr bool bCopyTangents = true;
479 Объявляет — auto TriToGroupID = [&SkinnedComponentWrapper](const int32& SrcTriID)->int32 { return (SkinnedComponentWrapper.GetMaterialIndex(SrcTriID) + 1); };
480 Объявляет — auto TriToMaterialID = [&SkinnedComponentWrapper](const int32& SrcTriID)->int32 { return SkinnedComponentWrapper.GetMaterialIndex(SrcTriID); };
481 Объявляет — UE::Geometry::TToDynamicMesh<FSkinnedComponentWrapper> SkinnedComponentConverter;
483 Вызывает SkinnedComponentConverter.Convert(MeshOut, SkinnedComponentWrapper, TriToGroupID, TriToMaterialID, bCopyTangents)
486 Возвращает true
```

<a id="sym-671442"></a>

## UE::Conversion::SkinnedMeshComponentToDynamicMesh::__anon21eb7c510302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 479 · function

```
int32 UE::Conversion::SkinnedMeshComponentToDynamicMesh::__anon21eb7c510302(const int32& SrcTriID)
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — [&SkinnedComponentWrapper]
479 Возвращает (SkinnedComponentWrapper.GetMaterialIndex(SrcTriID) + 1)
```

<a id="sym-671443"></a>

## UE::Conversion::SkinnedMeshComponentToDynamicMesh::__anon21eb7c510402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SkinnedMeshToDynamicMesh.cpp, строка 480 · function

```
int32 UE::Conversion::SkinnedMeshComponentToDynamicMesh::__anon21eb7c510402(const int32& SrcTriID)
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — [&SkinnedComponentWrapper]
480 Возвращает SkinnedComponentWrapper.GetMaterialIndex(SrcTriID)
```

<a id="sym-671444"></a>

## UE::Geometry::SplineDeformDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 16 · function

```
void UE::Geometry::SplineDeformDynamicMesh(USplineMeshComponent & SplineMeshComponent,FDynamicMesh3 & Mesh,bool bUpdateTangentSpace)
```

AST · строки 16–118

```
20 Объявляет — const ESplineMeshAxis::Type ForwardAxis = SplineMeshComponent.ForwardAxis;
21 Объявляет — const FVector Mask = SplineMeshComponent.GetAxisMask(ForwardAxis);
22 Объявляет — const int32 ForwardComponent = [&] { switch (SplineMeshComponent.ForwardAxis) { case ESplineMeshAxis::X: return 0; case ESplineMeshAxis::Y: return 1; case ESplineMeshAxis::Z: return 2; default: check(0); return -1; }}();
31 Объявляет — auto SliceTransform = [&SplineMeshComponent, ForwardComponent](const FVector& Position)-> FTransform { const float ForwardDistance = static_cast<float>(Position[ForwardComponent]); return SplineMeshComponent.CalcSliceTransform(ForwardDistance); };
37 Объявляет — auto TransformPosition = [&SliceTransform, Mask](const FVector& Position)->FVector3d { const FVector MaskedVert = Position * Mask; FVector3d OutPos = SliceTransform(Position).TransformPosition(MaskedVert); return OutPos; };
48 Если (bUpdateTangentSpace)
51   Если (FDynamicMeshAttributeSet* Attributes = Mesh.Attributes())
53     Объявляет — auto TransformVectorOverlay = [&SliceTransform, &Mesh](auto* Overlay) { const int32 NumElements = Overlay->MaxElementID(); ParallelFor(NumElements, [&](int32 elid) { if (Overlay->IsElement(elid)) { // transform at position where this element lives const FTransform Xform = [&] { const int32 vid = Overlay->GetParentVertex(elid); const FVector3d Pos = Mesh.GetVertex(vid); return SliceTransform(Pos); } (); const FVector3f Vector3f = Overlay->GetElement(elid); const FVector3d TransformedVector3d = Xform.GetRotation() * static_cast<FVector3d>(Vector3f); const FVector3f TransformedVector3f = static_cast<FVector3f>(TransformedVector3d); Overlay->SetElement(elid, TransformedVector3f); } }); };
75     Если (FDynamicMeshNormalOverlay* TangentOverlay = Attributes->PrimaryTangents())
77       Вызывает TransformVectorOverlay(TangentOverlay)
80     Если (FDynamicMeshNormalOverlay* BiTangentOverlay = Attributes->PrimaryBiTangents())
82       Вызывает TransformVectorOverlay(BiTangentOverlay)
85     Если (FDynamicMeshNormalOverlay* NormalOverlay = Attributes->PrimaryNormals())
87       Вызывает TransformVectorOverlay(NormalOverlay)
90   Иначе
90     Если (Mesh.HasVertexNormals())
92       Объявляет — const int32 NumVIDs = Mesh.MaxVertexID();
93       Вызывает ParallelFor(NumVIDs, [&](int32 vid) { if (Mesh.IsVertex(vid)) { const FTransform Xform = [&] { const FVector3d Pos = Mesh.GetVertex(vid); return SliceTransform(Pos); } (); const FVector3f VertexNormal3f = Mesh.GetVertexNormal(vid); const FVector3f TransformedVertexNormal3f = static_cast<FVector3f>(Xform.GetRotation() * static_cast<FVector3d>(VertexNormal3f)); Mesh.SetVertexNormal(vid, TransformedVertexNormal3f); } })
108 Объявляет — const int32 NumVertices = Mesh.MaxVertexID();
109 Вызывает ParallelFor(NumVertices, [&](int32 vid) { if (Mesh.IsVertex(vid)) { FVector3d Position = Mesh.GetVertex(vid); Position = TransformPosition(Position); Mesh.SetVertex(vid, Position); } })
```

<a id="sym-671445"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 22 · function

```
UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00102
```

Лямбда AST · строки 22–28

```
22 Захват лямбды — [&]
22 Выбор ветви — switch (SplineMeshComponent.ForwardAxis)
24   Ветка ESplineMeshAxis::X
24     Возвращает 0
25   Ветка ESplineMeshAxis::Y
25     Возвращает 1
26   Ветка ESplineMeshAxis::Z
26     Возвращает 2
27   Ветка default
27     Вызывает check(0)
27     Возвращает -1
```

<a id="sym-671446"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 32 · function

```
FTransform UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00202(const FVector& Position)
```

Лямбда AST · строки 32–35

```
31 Захват лямбды — [&SplineMeshComponent, ForwardComponent]
33 Объявляет — const float ForwardDistance = static_cast<float>(Position[ForwardComponent]);
34 Возвращает SplineMeshComponent.CalcSliceTransform(ForwardDistance)
```

<a id="sym-671447"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 38 · function

```
FVector3d UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00302(const FVector& Position)
```

Лямбда AST · строки 38–42

```
37 Захват лямбды — [&SliceTransform, Mask]
39 Объявляет — const FVector MaskedVert = Position * Mask;
40 Объявляет — FVector3d OutPos = SliceTransform(Position).TransformPosition(MaskedVert);
41 Возвращает OutPos
```

<a id="sym-671448"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 54 · function

```
UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00402(auto* Overlay)
```

Лямбда AST · строки 54–72

```
53 Захват лямбды — [&SliceTransform, &Mesh]
55 Объявляет — const int32 NumElements = Overlay->MaxElementID();
56 Вызывает ParallelFor(NumElements, [&](int32 elid) { if (Overlay->IsElement(elid)) { // transform at position where this element lives const FTransform Xform = [&] { const int32 vid = Overlay->GetParentVertex(elid); const FVector3d Pos = Mesh.GetVertex(vid); return SliceTransform(Pos); } (); const FVector3f Vector3f = Overlay->GetElement(elid); const FVector3d TransformedVector3d = Xform.GetRotation() * static_cast<FVector3d>(Vector3f); const FVector3f TransformedVector3f = static_cast<FVector3f>(TransformedVector3d); Overlay->SetElement(elid, TransformedVector3f); } })
```

<a id="sym-671449"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00402::__anonba70b5b00502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 57 · function

```
UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00402::__anonba70b5b00502(int32 elid)
```

Лямбда AST · строки 57–71

```
56 Захват лямбды — [&]
58 Если (Overlay->IsElement(elid))
61   Объявляет — const FTransform Xform = [&] { const int32 vid = Overlay->GetParentVertex(elid); const FVector3d Pos = Mesh.GetVertex(vid); return SliceTransform(Pos); } ();
65   Объявляет — const FVector3f Vector3f = Overlay->GetElement(elid);
66   Объявляет — const FVector3d TransformedVector3d = Xform.GetRotation() * static_cast<FVector3d>(Vector3f);
67   Объявляет — const FVector3f TransformedVector3f = static_cast<FVector3f>(TransformedVector3d);
69   Вызывает Overlay->SetElement(elid, TransformedVector3f)
```

<a id="sym-671450"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00402::__anonba70b5b00502::__anonba70b5b00602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 61 · function

```
UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00402::__anonba70b5b00502::__anonba70b5b00602
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — [&]
61 Объявляет — const int32 vid = Overlay->GetParentVertex(elid);
62 Объявляет — const FVector3d Pos = Mesh.GetVertex(vid);
63 Возвращает SliceTransform(Pos)
```

<a id="sym-671451"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 94 · function

```
UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00702(int32 vid)
```

Лямбда AST · строки 94–103

```
93 Захват лямбды — [&]
95 Если (Mesh.IsVertex(vid))
97   Объявляет — const FTransform Xform = [&] { const FVector3d Pos = Mesh.GetVertex(vid); return SliceTransform(Pos); } ();
99   Объявляет — const FVector3f VertexNormal3f = Mesh.GetVertexNormal(vid);
100   Объявляет — const FVector3f TransformedVertexNormal3f = static_cast<FVector3f>(Xform.GetRotation() * static_cast<FVector3d>(VertexNormal3f));
101   Вызывает Mesh.SetVertexNormal(vid, TransformedVertexNormal3f)
```

<a id="sym-671452"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00702::__anonba70b5b00802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 97 · function

```
UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00702::__anonba70b5b00802
```

Лямбда AST · строки 97–98

```
97 Захват лямбды — [&]
97 Объявляет — const FVector3d Pos = Mesh.GetVertex(vid);
98 Возвращает SliceTransform(Pos)
```

<a id="sym-671453"></a>

## UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/SplineComponentDeformDynamicMesh.cpp, строка 110 · function

```
UE::Geometry::SplineDeformDynamicMesh::__anonba70b5b00902(int32 vid)
```

Лямбда AST · строки 110–117

```
109 Захват лямбды — [&]
111 Если (Mesh.IsVertex(vid))
113   Объявляет — FVector3d Position = Mesh.GetVertex(vid);
114   Записывает в Position значение TransformPosition(Position)
115   Вызывает Mesh.SetVertex(vid, Position)
```

<a id="sym-671454"></a>

## VolumeToDynamicMeshLocals::TriangulatePolygon

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/VolumeToDynamicMesh.cpp, строка 30 · function

```
TArray<FIndex3i> VolumeToDynamicMeshLocals::TriangulatePolygon(const FPolygon2d & ToTriangulate)
```

AST · строки 30–46

```
34 Объявляет — TConstrainedDelaunay2<double> DelaunayTriangulation;
35 Записывает в DelaunayTriangulation.FillRule значение TConstrainedDelaunay2<double>::EFillRule::Positive
36 Вызывает DelaunayTriangulation.Add(ToTriangulate)
37 Если (DelaunayTriangulation.Triangulate() && DelaunayTriangulation.Triangles.Num() > 0)
39   Возвращает DelaunayTriangulation.Triangles
43 Объявляет — TArray<FIndex3i> TrianglesOut;
44 Вызывает PolygonTriangulation::TriangulateSimplePolygon(ToTriangulate.GetVertices(), TrianglesOut)
45 Возвращает TrianglesOut
```

<a id="sym-671455"></a>

## UE::Conversion::VolumeToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/VolumeToDynamicMesh.cpp, строка 52 · function

```
void UE::Conversion::VolumeToDynamicMesh(AVolume * Volume,FDynamicMesh3 & Mesh,const FVolumeToMeshOptions & Options)
```

AST · строки 52–68

```
55 Объявляет — UModel* Model = Volume->Brush;
56 Если (Model == nullptr)
58   Завершает вызов без значения
61 Вызывает BrushToDynamicMesh(*Model, Mesh, Options)
63 Если (Options.bInWorldSpace)
65   Объявляет — FTransform3d XForm(Volume->GetTransform());
66   Вызывает MeshTransforms::ApplyTransform(Mesh, XForm, true)
```

<a id="sym-671456"></a>

## UE::Conversion::BrushComponentToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/VolumeToDynamicMesh.cpp, строка 71 · function

```
void UE::Conversion::BrushComponentToDynamicMesh(UBrushComponent * Component,UE::Geometry::FDynamicMesh3 & Mesh,const FVolumeToMeshOptions & Options)
```

AST · строки 71–86

```
73 Объявляет — UModel* Model = Component->Brush;
74 Если (Model == nullptr)
76   Завершает вызов без значения
79 Вызывает BrushToDynamicMesh(*Model, Mesh, Options)
81 Если (Options.bInWorldSpace)
83   Объявляет — FTransform3d XForm(Component->GetComponentTransform());
84   Вызывает MeshTransforms::ApplyTransform(Mesh, XForm, true)
```

<a id="sym-671457"></a>

## UE::Conversion::BrushToDynamicMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/ConversionUtils/VolumeToDynamicMesh.cpp, строка 90 · function

```
void UE::Conversion::BrushToDynamicMesh(UModel & BrushModel,UE::Geometry::FDynamicMesh3 & Mesh,const FVolumeToMeshOptions & Options)
```

AST · строки 90–235

```
92 Объявляет — using namespace VolumeToDynamicMeshLocals;
94 Вызывает Mesh.Clear()
97 Если (Options.bSetGroups || Options.bGenerateNormals)
99   Вызывает Mesh.EnableTriangleGroups()
102 Ветка препроцессора — #if WITH_EDITOR
110   Объявляет — const TArray<FPoly>& Polygons = BrushModel.Polys->Element;
111   Перебор — for (FPoly Poly : Polygons)
113     Объявляет — int32 NumVerts = Poly.Vertices.Num();
114     Если (NumVerts < 3)
116       Переходит к следующей итерации — continue;
119     Объявляет — FVector3d Normal = (FVector3d)Poly.Normal;
120     Объявляет — FFrame3d Plane((FVector3d)Poly.Base, Normal);
122     Объявляет — TArray<int32> Vids;
123     Объявляет — FPolygon2d ToTriangulate;
125     Вызывает Vids.SetNum(NumVerts)
126     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
128       Объявляет — FVector3d Point = (FVector3d)Poly.Vertices[VertexIndex];
129       Записывает в Vids[VertexIndex] значение Mesh.AppendVertex(Point)
130       Вызывает ToTriangulate.AppendVertex(Plane.ToPlaneUV(Point, 2))
137     Объявляет — TArray<FIndex3i> PolyTriangles = TriangulatePolygon(ToTriangulate);
139     Объявляет — int32 GroupID = FDynamicMesh3::InvalidID;
140     Если (Options.bSetGroups)
142       Записывает в GroupID значение Mesh.AllocateTriangleGroup()
145     Перебор — for (FIndex3i Tri : PolyTriangles)
147       Вызывает Mesh.AppendTriangle(Vids[Tri.A], Vids[Tri.B], Vids[Tri.C], GroupID)
151   Ветка препроцессора — #else
154     Перебор — for (const FBspNode& Node : BrushModel.Nodes)
156       Объявляет — FVector3d Normal = (FVector3d)Node.Plane;
157       Объявляет — FFrame3d Plane(Node.Plane.W * Normal, Normal);
159       Объявляет — int32 NumVerts = (Node.NodeFlags & PF_TwoSided) ? Node.NumVertices / 2 : Node.NumVertices;
160       Если (NumVerts > 0)
162         Объявляет — TArray<int32> Vids;
163         Объявляет — FPolygon2d ToTriangulate;
164         Вызывает Vids.SetNum(NumVerts)
165         Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVerts; ++VertexIndex)
167           Объявляет — const FVert& Vert = BrushModel.Verts[Node.iVertPool + VertexIndex];
168           Объявляет — FVector3d Point = (FVector3d)BrushModel.Points[Vert.pVertex];
169           Записывает в Vids[VertexIndex] значение Mesh.AppendVertex(Point)
170           Вызывает ToTriangulate.AppendVertex(Plane.ToPlaneUV(Point, 2))
177         Объявляет — TArray<FIndex3i> PolyTriangles = TriangulatePolygon(ToTriangulate);
179         Объявляет — int32 GroupID = FDynamicMesh3::InvalidID;
180         Если (Options.bSetGroups)
182           Записывает в GroupID значение Mesh.AllocateTriangleGroup()
185         Перебор — for (FIndex3i Tri : PolyTriangles)
187           Вызывает Mesh.AppendTriangle(Vids[Tri.A], Vids[Tri.B], Vids[Tri.C], GroupID)
193 Если (Options.bMergeVertices)
196   Объявляет — double MinLen, MaxLen, AvgLen;
197   Вызывает TMeshQueries<FDynamicMesh3>::EdgeLengthStats(Mesh, MinLen, MaxLen, AvgLen)
198   Объявляет — FMergeCoincidentMeshEdges Merge(&Mesh);
199   Записывает в Merge.MergeVertexTolerance значение FMathd::Max(Merge.MergeVertexTolerance, MinLen * 0.1)
200   Вызывает Merge.Apply()
204   Если (Mesh.IsClosed() == false && Options.bAutoRepairMesh)
206     Объявляет — FMeshBoundaryLoops BoundaryLoops(&Mesh, true);
207     Перебор — for (FEdgeLoop& Loop : BoundaryLoops.Loops)
209       Объявляет — FMinimalHoleFiller Filler(&Mesh, Loop);
210       Вызывает Filler.Fill()
216   Если (Options.bOptimizeMesh)
218     Вызывает FPlanarFlipsOptimization(&Mesh, 5).Apply()
221   Вызывает Mesh.CompactInPlace()
224 Если (Options.bGenerateNormals)
226   Вызывает Mesh.EnableAttributes()
227   Объявляет — FDynamicMeshNormalOverlay* Normals = Mesh.Attributes()->PrimaryNormals();
228   Вызывает FMeshNormals::InitializeOverlayTopologyFromFaceGroups(&Mesh, Normals)
229   Вызывает FMeshNormals::QuickRecomputeOverlayNormals(Mesh)
230   Если (!Options.bSetGroups)
232     Вызывает Mesh.DiscardTriangleGroups()
```

<a id="sym-671458"></a>

## FLineMeshBatchData::FLineMeshBatchData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 21 · function

```
FLineMeshBatchData::FLineMeshBatchData()
```

AST · строки 21–23

```
22 Инициализирует — : MaterialProxy(nullptr)
23 Пустое тело функции.
```

<a id="sym-671459"></a>

## FLineSetSceneProxy::FLineSetSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 37 · function

```
FLineSetSceneProxy::FLineSetSceneProxy(ULineSetComponent * Component)
```

AST · строки 37–134

```
38 Инициализирует — : FPrimitiveSceneProxy(Component), MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())), VertexFactory(GetScene().GetFeatureLevel(), "FPointSetSceneProxy")
42 Объявляет — const int32 NumLineVertices = Component->Lines.Num() * 4;
43 Объявляет — const int32 NumLineIndices = Component->Lines.Num() * 6;
44 Объявляет — const int32 NumTextureCoordinates = 1;
46 Вызывает VertexBuffers.PositionVertexBuffer.Init(NumLineVertices)
47 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(NumLineVertices, NumTextureCoordinates)
48 Вызывает VertexBuffers.ColorVertexBuffer.Init(NumLineVertices)
49 Вызывает IndexBuffer.Indices.SetNumUninitialized(NumLineIndices)
51 Объявляет — int32 VertexBufferIndex = 0;
52 Объявляет — int32 IndexBufferIndex = 0;
57 Если (Component->Lines.Num() > 0)
59   Вызывает MeshBatchDatas.Emplace()
60   Объявляет — FLineMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
61   Записывает в MeshBatchData.MinVertexIndex значение VertexBufferIndex
62   Записывает в MeshBatchData.MaxVertexIndex значение VertexBufferIndex + NumLineVertices - 1
63   Записывает в MeshBatchData.StartIndex значение IndexBufferIndex
64   Записывает в MeshBatchData.NumPrimitives значение Component->Lines.Num() * 2
65   Если (Component->GetMaterial(0) != nullptr)
67     Записывает в MeshBatchData.MaterialProxy значение Component->GetMaterial(0)->GetRenderProxy()
69   Иначе
71     Записывает в MeshBatchData.MaterialProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
74   Перебор — for (const FRenderableLine& OverlayLine : Component->Lines)
76     Объявляет — const FVector LineDirection = (OverlayLine.End - OverlayLine.Start).GetSafeNormal();
77     Объявляет — const FVector2f UV(OverlayLine.Thickness, OverlayLine.DepthBias);
79     Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) значение (FVector3f)OverlayLine.Start
80     Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) значение (FVector3f)OverlayLine.End
81     Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) значение (FVector3f)OverlayLine.End
82     Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 3) значение (FVector3f)OverlayLine.Start
86     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)-LineDirection)
87     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)-LineDirection)
88     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)LineDirection)
89     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)LineDirection)
91     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, UV)
92     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, UV)
93     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, UV)
94     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 3, 0, UV)
99     Объявляет — FColor color = FLinearColor::FromSRGBColor(OverlayLine.Color).ToFColor(false);
100     Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) значение color
101     Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) значение color
102     Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) значение color
103     Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 3) значение color
105     Записывает в IndexBuffer.Indices[IndexBufferIndex + 0] значение VertexBufferIndex + 0
106     Записывает в IndexBuffer.Indices[IndexBufferIndex + 1] значение VertexBufferIndex + 1
107     Записывает в IndexBuffer.Indices[IndexBufferIndex + 2] значение VertexBufferIndex + 2
108     Записывает в IndexBuffer.Indices[IndexBufferIndex + 3] значение VertexBufferIndex + 2
109     Записывает в IndexBuffer.Indices[IndexBufferIndex + 4] значение VertexBufferIndex + 3
110     Записывает в IndexBuffer.Indices[IndexBufferIndex + 5] значение VertexBufferIndex + 0
112     Обновляет VertexBufferIndex операцией += с 4
113     Обновляет IndexBufferIndex операцией += с 6
117 Вызывает ENQUEUE_RENDER_COMMAND(LineSetVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data); VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-671460"></a>

## FLineSetSceneProxy::FLineSetSceneProxy::__anon6b3053bf0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 119 · function

```
FLineSetSceneProxy::FLineSetSceneProxy::__anon6b3053bf0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 119–133

```
118 Захват лямбды — [this]
120 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
121 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
122 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
124 Объявляет — FLocalVertexFactory::FDataType Data;
125 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
126 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
127 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
128 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
129 Вызывает VertexFactory.SetData(RHICmdList, Data)
131 Вызывает VertexFactory.InitResource(RHICmdList)
132 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-671461"></a>

## FLineSetSceneProxy::~FLineSetSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 136 · function

```
FLineSetSceneProxy::~FLineSetSceneProxy()
```

AST · строки 136–143

```
138 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
139 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
140 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
141 Вызывает IndexBuffer.ReleaseResource()
142 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-671462"></a>

## FLineSetSceneProxy::GetDynamicMeshElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 145 · function

```
void FLineSetSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 145–179

```
148 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
150 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
152   Если (VisibilityMap & (1 << ViewIndex))
154     Перебор — for (const FLineMeshBatchData& MeshBatchData : MeshBatchDatas)
156       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
157       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
158       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
159       Записывает в Mesh.bWireframe значение false
160       Записывает в Mesh.VertexFactory значение &VertexFactory
161       Записывает в Mesh.MaterialRenderProxy значение MeshBatchData.MaterialProxy
163       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
164       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), false, false, AlwaysHasVelocity())
165       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
167       Записывает в BatchElement.FirstIndex значение MeshBatchData.StartIndex
168       Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumPrimitives
169       Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
170       Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
171       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
172       Записывает в Mesh.Type значение PT_TriangleList
173       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
174       Записывает в Mesh.bCanApplyViewModeOverrides значение false
175       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-671463"></a>

## FLineSetSceneProxy::GetViewRelevance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 181 · function

```
FPrimitiveViewRelevance FLineSetSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 181–194

```
183 Объявляет — FPrimitiveViewRelevance Result;
184 Записывает в Result.bDrawRelevance значение IsShown(View)
185 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
186 Записывает в Result.bDynamicRelevance значение true
187 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
188 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
189 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
190 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
191 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
192 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
193 Возвращает Result
```

<a id="sym-671464"></a>

## FLineSetSceneProxy::CanBeOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 196 · function

```
bool FLineSetSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 196–199

```
198 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-671465"></a>

## FLineSetSceneProxy::GetMemoryFootprint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 201 · function

```
uint32 FLineSetSceneProxy::GetMemoryFootprint() const
```

AST · строки 201–201

```
201 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-671466"></a>

## FLineSetSceneProxy::GetAllocatedSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 203 · function

```
uint32 FLineSetSceneProxy::GetAllocatedSize() const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-671467"></a>

## FLineSetSceneProxy::GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 205 · function

```
SIZE_T FLineSetSceneProxy::GetTypeHash() const
```

AST · строки 205–209

```
207 Объявляет — static SIZE_T UniquePointer;
208 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-671468"></a>

## ULineSetComponent::ULineSetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 220 · function

```
ULineSetComponent::ULineSetComponent()
```

AST · строки 220–228

```
222 Записывает в CastShadow значение false
223 Записывает в bSelectable значение false
224 Записывает в PrimaryComponentTick.bCanEverTick значение false
225 Записывает в bBoundsDirty значение true
227 Вызывает UPrimitiveComponent::SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-671469"></a>

## ULineSetComponent::SetLineMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 230 · function

```
void ULineSetComponent::SetLineMaterial(UMaterialInterface * InLineMaterial)
```

AST · строки 230–234

```
232 Записывает в LineMaterial значение InLineMaterial
233 Вызывает SetMaterial(0, InLineMaterial)
```

<a id="sym-671470"></a>

## ULineSetComponent::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 236 · function

```
void ULineSetComponent::Clear()
```

AST · строки 236–241

```
238 Вызывает Lines.Reset()
239 Вызывает MarkRenderStateDirty()
240 Записывает в bBoundsDirty значение true
```

<a id="sym-671471"></a>

## ULineSetComponent::ReserveLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 243 · function

```
void ULineSetComponent::ReserveLines(const int32 MaxID)
```

Передаёт управление Lines.Reserve с аргументами MaxID. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Lines.Reserve(MaxID)
```

<a id="sym-671472"></a>

## ULineSetComponent::AddLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 248 · function

```
int32 ULineSetComponent::AddLine(const FRenderableLine & OverlayLine)
```

AST · строки 248–252

```
250 Вызывает MarkRenderStateDirty()
251 Возвращает AddLineInternal(OverlayLine)
```

<a id="sym-671473"></a>

## ULineSetComponent::AddLineInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 254 · function

```
int32 ULineSetComponent::AddLineInternal(const FRenderableLine & Line)
```

AST · строки 254–259

```
256 Объявляет — const int32 ID(Lines.Add(Line));
257 Записывает в bBoundsDirty значение true
258 Возвращает ID
```

<a id="sym-671474"></a>

## ULineSetComponent::AddLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 261 · function

```
int32 ULineSetComponent::AddLines(const TArray<FVector> & InStart,const TArray<FVector> & InEnd,const FColor & InColor,const float InThickness,const float InDepthBias)
```

AST · строки 261–275

```
263 Если (InStart.Num() != InEnd.Num())
265   Вызывает FFrame::KismetExecutionMessage(TEXT("InStart and InEnd arrays are not the same size."), ELogVerbosity::Error)
266   Возвращает 0
269 Объявляет — const int NumLines = InStart.Num();
270 Цикл — for (int Index = 0; Index < NumLines; ++Index)
272   Вызывает AddLine(InStart[Index], InEnd[Index], InColor, InThickness, InDepthBias)
274 Возвращает NumLines
```

<a id="sym-671475"></a>

## ULineSetComponent::AddLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 277 · function

```
int32 ULineSetComponent::AddLines(const TArray<FRenderableLine> & InLines)
```

AST · строки 277–289

```
279 Объявляет — const int NumLines = InLines.Num();
281 Вызывает MarkRenderStateDirty()
283 Цикл — for (int32 Idx = 0; Idx < InLines.Num(); ++Idx)
285   Вызывает AddLine(InLines[Idx])
288 Возвращает NumLines
```

<a id="sym-671476"></a>

## ULineSetComponent::InsertLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 291 · function

```
void ULineSetComponent::InsertLine(const int32 ID,const FRenderableLine & OverlayLine)
```

AST · строки 291–296

```
293 Вызывает Lines.Insert(ID, OverlayLine)
294 Вызывает MarkRenderStateDirty()
295 Записывает в bBoundsDirty значение true
```

<a id="sym-671477"></a>

## ULineSetComponent::SetLineStart

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 298 · function

```
void ULineSetComponent::SetLineStart(const int32 ID,const FVector & NewPostion)
```

AST · строки 298–304

```
300 Объявляет — FRenderableLine& OverlayLine = Lines[ID];
301 Записывает в OverlayLine.Start значение NewPostion
302 Вызывает MarkRenderStateDirty()
303 Записывает в bBoundsDirty значение true
```

<a id="sym-671478"></a>

## ULineSetComponent::SetLineEnd

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 306 · function

```
void ULineSetComponent::SetLineEnd(const int32 ID,const FVector & NewPostion)
```

AST · строки 306–312

```
308 Объявляет — FRenderableLine& OverlayLine = Lines[ID];
309 Записывает в OverlayLine.End значение NewPostion
310 Вызывает MarkRenderStateDirty()
311 Записывает в bBoundsDirty значение true
```

<a id="sym-671479"></a>

## ULineSetComponent::SetLineColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 314 · function

```
void ULineSetComponent::SetLineColor(const int32 ID,const FColor & NewColor)
```

AST · строки 314–319

```
316 Объявляет — FRenderableLine& OverlayLine = Lines[ID];
317 Записывает в OverlayLine.Color значение NewColor
318 Вызывает MarkRenderStateDirty()
```

<a id="sym-671480"></a>

## ULineSetComponent::SetLineThickness

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 321 · function

```
void ULineSetComponent::SetLineThickness(const int32 ID,const float NewThickness)
```

AST · строки 321–326

```
323 Объявляет — FRenderableLine& OverlayLine = Lines[ID];
324 Записывает в OverlayLine.Thickness значение NewThickness
325 Вызывает MarkRenderStateDirty()
```

<a id="sym-671481"></a>

## ULineSetComponent::SetAllLinesThickness

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 328 · function

```
void ULineSetComponent::SetAllLinesThickness(const float NewThickness)
```

AST · строки 328–335

```
330 Перебор — for (FRenderableLine& Line : Lines)
332   Записывает в Line.Thickness значение NewThickness
334 Вызывает MarkRenderStateDirty()
```

<a id="sym-671482"></a>

## ULineSetComponent::SetAllLinesDepthBias

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 337 · function

```
void ULineSetComponent::SetAllLinesDepthBias(const float NewDepthBias)
```

AST · строки 337–344

```
339 Перебор — for (FRenderableLine& Line : Lines)
341   Записывает в Line.DepthBias значение NewDepthBias
343 Вызывает MarkRenderStateDirty()
```

<a id="sym-671483"></a>

## ULineSetComponent::SetAllLinesLength

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 346 · function

```
void ULineSetComponent::SetAllLinesLength(const float NewLength,bool bUpdateBounds)
```

AST · строки 346–361

```
348 Объявляет — float UseSign = (NewLength < 0) ? -1.0f : 1.0f;
349 Объявляет — float UseLength = UseSign * FMath::Max(FMath::Abs(NewLength), 0.001f);
350 Перебор — for (FRenderableLine& Line : Lines)
352   Объявляет — FVector Direction = Line.End - Line.Start;
353   Если (Direction.SizeSquared() > 0)
355     Вызывает Direction.Normalize()
356     Записывает в Line.End значение Line.Start + UseLength * Direction
359 Вызывает MarkRenderStateDirty()
360 Записывает в bBoundsDirty значение bUpdateBounds
```

<a id="sym-671484"></a>

## ULineSetComponent::SetAllLinesColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 364 · function

```
void ULineSetComponent::SetAllLinesColor(const FColor & NewColor)
```

AST · строки 364–371

```
366 Перебор — for (FRenderableLine& Line : Lines)
368   Записывает в Line.Color значение NewColor
370 Вызывает MarkRenderStateDirty()
```

<a id="sym-671485"></a>

## ULineSetComponent::RemoveLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 375 · function

```
void ULineSetComponent::RemoveLine(const int32 ID)
```

AST · строки 375–380

```
377 Вызывает Lines.RemoveAt(ID)
378 Вызывает MarkRenderStateDirty()
379 Записывает в bBoundsDirty значение true
```

<a id="sym-671486"></a>

## ULineSetComponent::IsLineValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 382 · function

```
bool ULineSetComponent::IsLineValid(const int32 ID) const
```

Возвращает результат Lines.IsValidIndex с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Lines.IsValidIndex(ID)
```

<a id="sym-671487"></a>

## ULineSetComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 387 · function

```
FPrimitiveSceneProxy * ULineSetComponent::CreateSceneProxy()
```

AST · строки 387–394

```
389 Если (Lines.Num() > 0)
391   Возвращает new FLineSetSceneProxy(this)
393 Возвращает nullptr
```

<a id="sym-671488"></a>

## ULineSetComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 396 · function

```
int32 ULineSetComponent::GetNumMaterials() const
```

AST · строки 396–399

```
398 Возвращает 1
```

<a id="sym-671489"></a>

## ULineSetComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 401 · function

```
FBoxSphereBounds ULineSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 401–415

```
403 Если (bBoundsDirty)
405   Объявляет — FBox Box(ForceInit);
406   Перебор — for (const FRenderableLine& Line : Lines)
408     Обновляет Box операцией += с Line.Start
409     Обновляет Box операцией += с Line.End
411   Записывает в Bounds значение FBoxSphereBounds(Box)
412   Записывает в bBoundsDirty значение false
414 Возвращает Bounds.TransformBy(LocalToWorld)
```

<a id="sym-671490"></a>

## ULineSetComponent::AddLines

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/LineSetComponent.cpp, строка 419 · function

```
void ULineSetComponent::AddLines(int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableLine> & LinesOut)> LineGenFunc,int32 LinesPerIndexHint,bool bDeferRenderStateDirty)
```

AST · строки 419–446

```
425 Объявляет — TArray<FRenderableLine> TempLines;
426 Если (LinesPerIndexHint > 0)
428   Вызывает ReserveLines(Lines.Num() + NumIndices*LinesPerIndexHint)
429   Вызывает TempLines.Reserve(LinesPerIndexHint)
432 Цикл — for (int32 k = 0; k < NumIndices; ++k)
434   Вызывает TempLines.Reset()
435   Вызывает LineGenFunc(k, TempLines)
436   Перебор — for (const FRenderableLine& Line : TempLines)
438     Вызывает AddLineInternal(Line)
442 Если (!bDeferRenderStateDirty)
444   Вызывает MarkRenderStateDirty()
```

<a id="sym-671491"></a>

## MeshDebugDraw::DrawNormals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshDebugDrawing.cpp, строка 14 · function

```
void MeshDebugDraw::DrawNormals(const FDynamicMeshNormalOverlay * Overlay,float Length,FColor Color,float Thickness,bool bScreenSpace,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

AST · строки 14–30

```
19 Объявляет — const FDynamicMesh3* Mesh = Overlay->GetParentMesh();
20 Перебор — for (int ElementID : Overlay->ElementIndicesItr())
22   Объявляет — FVector3f Normal = Overlay->GetElement(ElementID);
23   Объявляет — int ParentVID = Overlay->GetParentVertex(ElementID);
24   Объявляет — FVector3d ParentPos = Mesh->GetVertex(ParentVID);
26   Объявляет — FVector A = (FVector)ParentPos, B = (FVector)(ParentPos + (double)Length * (FVector3d)Normal);
27   Вызывает PDI->DrawLine(Transform.TransformPosition(A), Transform.TransformPosition(B), Color, 0, Thickness, 0, bScreenSpace)
```

<a id="sym-671492"></a>

## MeshDebugDraw::DrawVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshDebugDrawing.cpp, строка 36 · function

```
void MeshDebugDraw::DrawVertices(const FDynamicMesh3 * Mesh,const TArray<int> & Indices,float PointSize,FColor Color,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

AST · строки 36–46

```
41 Перебор — for (int VertID : Indices)
43   Объявляет — FVector3d Pos = Mesh->GetVertex(VertID);
44   Вызывает PDI->DrawPoint(Transform.TransformPosition((FVector)Pos), Color, PointSize, SDPG_World)
```

<a id="sym-671493"></a>

## MeshDebugDraw::DrawVertices

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshDebugDrawing.cpp, строка 48 · function

```
void MeshDebugDraw::DrawVertices(const FDynamicMesh3 * Mesh,const TSet<int> & Indices,float PointSize,FColor Color,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

AST · строки 48–58

```
53 Перебор — for (int VertID : Indices)
55   Объявляет — FVector3d Pos = Mesh->GetVertex(VertID);
56   Вызывает PDI->DrawPoint(Transform.TransformPosition((FVector)Pos), Color, PointSize, SDPG_World)
```

<a id="sym-671494"></a>

## MeshDebugDraw::DrawTriCentroids

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshDebugDrawing.cpp, строка 62 · function

```
void MeshDebugDraw::DrawTriCentroids(const FDynamicMesh3 * Mesh,const TArray<int> & Indices,float PointSize,FColor Color,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

AST · строки 62–72

```
67 Перебор — for (int TriID : Indices)
69   Объявляет — FVector3d Pos = Mesh->GetTriCentroid(TriID);
70   Вызывает PDI->DrawPoint(Transform.TransformPosition((FVector)Pos), Color, PointSize, SDPG_World)
```

<a id="sym-671495"></a>

## MeshDebugDraw::DrawSimpleGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshDebugDrawing.cpp, строка 76 · function

```
void MeshDebugDraw::DrawSimpleGrid(const FFrame3d & LocalFrame,int GridLines,double GridLineSpacing,float LineWidth,FColor Color,bool bDepthTested,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

AST · строки 76–112

```
81 Объявляет — ESceneDepthPriorityGroup DepthPriority = (bDepthTested) ? SDPG_World : SDPG_Foreground;
83 Объявляет — FFrame3d WorldFrame = LocalFrame;
84 Вызывает WorldFrame.Transform(Transform)
86 Объявляет — double Width = (double)(GridLines-1) * GridLineSpacing;
87 Объявляет — double Extent = Width * 0.5;
89 Объявляет — FVector3d Origin = WorldFrame.Origin;
90 Объявляет — FVector3d X = WorldFrame.X();
91 Объявляет — FVector3d Y = WorldFrame.Y();
92 Объявляет — FVector3d A, B;
94 Объявляет — int LineSteps = GridLines / 2;
95 Цикл — for (int i = 0; i < LineSteps; i++)
97   Объявляет — double dx = (double)i * GridLineSpacing;
98   Записывает в A значение Origin - Extent * Y - dx * X
99   Записывает в B значение Origin + Extent * Y - dx * X
100   Вызывает PDI->DrawLine((FVector)A, (FVector)B, Color, DepthPriority, LineWidth, 0, true)
101   Записывает в A значение Origin - Extent * Y + dx * X
102   Записывает в B значение Origin + Extent * Y + dx * X
103   Вызывает PDI->DrawLine((FVector)A, (FVector)B, Color, DepthPriority, LineWidth, 0, true)
105   Записывает в A значение Origin - Extent * X - dx * Y
106   Записывает в B значение Origin + Extent * X - dx * Y
107   Вызывает PDI->DrawLine((FVector)A, (FVector)B, Color, DepthPriority, LineWidth, 0, true)
108   Записывает в A значение Origin - Extent * X + dx * Y
109   Записывает в B значение Origin + Extent * X + dx * Y
110   Вызывает PDI->DrawLine((FVector)A, (FVector)B, Color, DepthPriority, LineWidth, 0, true)
```

<a id="sym-671496"></a>

## MeshDebugDraw::DrawSimpleFixedScreenAreaGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshDebugDrawing.cpp, строка 115 · function

```
void MeshDebugDraw::DrawSimpleFixedScreenAreaGrid(const FViewCameraState & CameraState,const FFrame3d & LocalFrame,int32 NumGridLines,double VisualAngleSpan,float LineWidth,FColor Color,bool bDepthTested,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

AST · строки 115–125

```
121 Объявляет — FVector WorldOrigin = Transform.TransformPosition((FVector)LocalFrame.Origin);
122 Объявляет — double GridWidth = ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, (FVector3d)WorldOrigin, VisualAngleSpan);
123 Объявляет — double GridLineSpacing = GridWidth / (float)NumGridLines;
124 Вызывает DrawSimpleGrid(LocalFrame, NumGridLines, GridLineSpacing, LineWidth, Color, bDepthTested, PDI, Transform)
```

<a id="sym-671497"></a>

## MeshDebugDraw::DrawHierarchicalGrid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshDebugDrawing.cpp, строка 128 · function

```
void MeshDebugDraw::DrawHierarchicalGrid(double BaseScale,double GridZoomFactor,int32 MaxLevelDensity,const FVector & WorldMaxBounds,const FVector & WorldMinBounds,int32 Levels,int32 Subdivisions,TArray<FColor> & Colors,const FFrame3d & LocalFrame,float LineWidth,bool bDepthTested,FPrimitiveDrawInterface * PDI,const FTransform & Transform)
```

AST · строки 128–186

```
140 Объявляет — double LogZoom = FMath::LogX(Subdivisions, GridZoomFactor );
141 Объявляет — double LogZoomDirection = FMath::Sign(LogZoom);
142 Записывает в LogZoom значение FMath::Abs(LogZoom)
143 Записывает в LogZoom значение FMathf::Floor(LogZoom)
144 Записывает в LogZoom значение LogZoomDirection * LogZoom
147 Объявляет — TArray<double> GridScales;
148 Вызывает GridScales.SetNum(Levels)
149 Цикл — for (int32 Level = 0; Level < Levels; ++Level)
151   Записывает в GridScales[Level] значение BaseScale * FMathd::Pow(Subdivisions, LogZoom - Level)
152   Вызывает ensure(!FMath::IsNearlyZero(GridScales[Level]))
156 Объявляет — FVector3d GridOrigin( FMath::GridSnap(LocalFrame.Origin.X, GridScales[0]), FMath::GridSnap(LocalFrame.Origin.Y, GridScales[0]), LocalFrame.Origin.Z);
160 Объявляет — UE::Geometry::FFrame3d GridFrame(GridOrigin, LocalFrame.Rotation);
163 Цикл — for (int32 Level = 0; Level < Levels; ++Level)
166   Объявляет — float AdjustedLineWidth = LineWidth * FMathf::Pow(2, -Level);
169   Объявляет — int32 GridLines = FMathd::Ceil(FMathd::Max(((WorldMaxBounds.X - WorldMinBounds.X + GridScales[0]*2) / GridScales[Level]), ((WorldMaxBounds.Y - WorldMinBounds.Y + GridScales[0]*2) / GridScales[Level])));
173   Если (GridLines > MaxLevelDensity)
175     Выходит из ближайшего цикла или switch — break;
179   Объявляет — FColor GridColor = Colors.Num() - 1 > Level ? Colors[Level] : Colors.Last();
182   Вызывает MeshDebugDraw::DrawSimpleGrid(GridFrame, GridLines, GridScales[Level], AdjustedLineWidth, GridColor, bDepthTested, PDI, Transform)
```

<a id="sym-671498"></a>

## FTemporaryDynamicMeshWireframeSource::FTemporaryDynamicMeshWireframeSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 22 · function

```
FTemporaryDynamicMeshWireframeSource::FTemporaryDynamicMeshWireframeSource(const FDynamicMesh3 & MeshIn)
```

AST · строки 22–22

```
22 Инициализирует — : Mesh(MeshIn)
22 Пустое тело функции.
```

<a id="sym-671499"></a>

## FTemporaryDynamicMeshWireframeSource::IsValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 24 · function

```
bool FTemporaryDynamicMeshWireframeSource::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-671500"></a>

## FTemporaryDynamicMeshWireframeSource::GetBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 26 · function

```
FBoxSphereBounds FTemporaryDynamicMeshWireframeSource::GetBounds() const
```

AST · строки 26–38

```
28 Объявляет — FAxisAlignedBox3d Bounds = Mesh.GetBounds();
30 Если (Bounds.IsEmpty())
32   Возвращает FBoxSphereBounds(EForceInit::ForceInit)
34 Иначе
36   Возвращает FBoxSphereBounds((FBox)Bounds)
```

<a id="sym-671501"></a>

## FTemporaryDynamicMeshWireframeSource::GetVertex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 40 · function

```
FVector FTemporaryDynamicMeshWireframeSource::GetVertex(int32 Index) const
```

AST · строки 40–43

```
42 Возвращает (FVector)Mesh.GetVertex(Index)
```

<a id="sym-671502"></a>

## FTemporaryDynamicMeshWireframeSource::GetEdgeCount

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 45 · function

```
int32 FTemporaryDynamicMeshWireframeSource::GetEdgeCount() const
```

Возвращает результат Mesh.EdgeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Mesh.EdgeCount()
```

<a id="sym-671503"></a>

## FTemporaryDynamicMeshWireframeSource::GetMaxEdgeIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 50 · function

```
int32 FTemporaryDynamicMeshWireframeSource::GetMaxEdgeIndex() const
```

Возвращает результат Mesh.MaxEdgeID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Mesh.MaxEdgeID()
```

<a id="sym-671504"></a>

## FTemporaryDynamicMeshWireframeSource::IsEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 55 · function

```
bool FTemporaryDynamicMeshWireframeSource::IsEdge(int32 Index) const
```

Возвращает результат Mesh.IsEdge с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Mesh.IsEdge(Index)
```

<a id="sym-671505"></a>

## FTemporaryDynamicMeshWireframeSource::GetEdge

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 60 · function

```
void FTemporaryDynamicMeshWireframeSource::GetEdge(int32 EdgeIndex,int32 & VertIndexAOut,int32 & VertIndexBOut,EMeshEdgeType & TypeOut) const
```

AST · строки 60–98

```
62 Объявляет — FIndex2i EdgeV = Mesh.GetEdgeV(EdgeIndex);
63 Записывает в VertIndexAOut значение EdgeV.A
64 Записывает в VertIndexBOut значение EdgeV.B
65 Объявляет — int32 EdgeType = (int32)EMeshEdgeType::Regular;
66 Если (Mesh.IsBoundaryEdge(EdgeIndex))
68   Обновляет EdgeType операцией |= с (int32)EMeshEdgeType::MeshBoundary
70 Если (Mesh.HasTriangleGroups() && Mesh.IsGroupBoundaryEdge(EdgeIndex))
72   Обновляет EdgeType операцией |= с (int32)EMeshEdgeType::GroupBoundary
74 Если (Mesh.HasAttributes())
76   Объявляет — bool bIsUVSeam = false, bIsNormalSeam = false, bIsColorSeam = false, bIsTangentSeam = false;
77   Если (Mesh.Attributes()->IsSeamEdge(EdgeIndex, bIsUVSeam, bIsNormalSeam, bIsColorSeam, bIsTangentSeam))
79     Если (bIsUVSeam)
81       Обновляет EdgeType операцией |= с (int32)EMeshEdgeType::UVSeam
83     Если (bIsNormalSeam)
85       Обновляет EdgeType операцией |= с (int32)EMeshEdgeType::NormalSeam
87     Если (bIsTangentSeam)
89       Обновляет EdgeType операцией |= с (int32)EMeshEdgeType::TangentSeam
91     Если (bIsColorSeam)
93       Обновляет EdgeType операцией |= с (int32)EMeshEdgeType::ColorSeam
97 Записывает в TypeOut значение (EMeshEdgeType)EdgeType
```

<a id="sym-671506"></a>

## FDynamicMeshWireframeSourceProvider::FDynamicMeshWireframeSourceProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 107 · function

```
FDynamicMeshWireframeSourceProvider::FDynamicMeshWireframeSourceProvider(TUniqueFunction<void (UMeshElementsVisualizer::ProcessDynamicMeshFunc)> && MeshAccessFuncIn)
```

AST · строки 107–110

```
109 Записывает в MeshAccessFunction значение MoveTemp(MeshAccessFuncIn)
```

<a id="sym-671507"></a>

## FDynamicMeshWireframeSourceProvider::AccessMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 112 · function

```
void FDynamicMeshWireframeSourceProvider::AccessMesh(TFunctionRef<void (const IMeshWireframeSource &)> ProcessingFunc)
```

AST · строки 112–119

```
114 Вызывает MeshAccessFunction([&](const FDynamicMesh3& ReadMesh) { FTemporaryDynamicMeshWireframeSource WireSource(ReadMesh); ProcessingFunc(WireSource); })
```

<a id="sym-671508"></a>

## FDynamicMeshWireframeSourceProvider::AccessMesh::__anon14b9c1300102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 115 · function

```
FDynamicMeshWireframeSourceProvider::AccessMesh::__anon14b9c1300102(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [&]
116 Объявляет — FTemporaryDynamicMeshWireframeSource WireSource(ReadMesh);
117 Вызывает ProcessingFunc(WireSource)
```

<a id="sym-671509"></a>

## UMeshElementsVisualizer::OnCreated

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 125 · function

```
void UMeshElementsVisualizer::OnCreated()
```

AST · строки 125–154

```
127 Записывает в Settings значение NewObject<UMeshElementsVisualizerProperties>(this)
128 Вызывает Settings->WatchProperty(Settings->bVisible, [this](bool) { bSettingsModified = true; })
129 Вызывает Settings->WatchProperty(Settings->bShowWireframe, [this](bool) { bSettingsModified = true; })
130 Вызывает Settings->WatchProperty(Settings->bShowBorders, [this](bool) { bSettingsModified = true; })
131 Вызывает Settings->WatchProperty(Settings->bShowUVSeams, [this](bool) { bSettingsModified = true; })
132 Вызывает Settings->WatchProperty(Settings->bShowNormalSeams, [this](bool) { bSettingsModified = true; })
133 Вызывает Settings->WatchProperty(Settings->bShowTangentSeams, [this](bool) { bSettingsModified = true; })
134 Вызывает Settings->WatchProperty(Settings->bShowColorSeams, [this](bool){ bSettingsModified = true; })
135 Вызывает Settings->WatchProperty(Settings->bShowGroupBoundaries, [this](bool){ bSettingsModified = true; })
136 Вызывает Settings->WatchProperty(Settings->ThicknessScale, [this](float) { bSettingsModified = true; })
137 Вызывает Settings->WatchProperty(Settings->DepthBias, [this](float) { bSettingsModified = true; })
138 Вызывает Settings->WatchProperty(Settings->bAdjustDepthBiasUsingMeshSize, [this](bool) { UpdateLineDepthBiasScale(); // A little expensive, so only want to do this when necessary. bSettingsModified = true; })
141 Вызывает Settings->WatchProperty(Settings->WireframeColor, [this](FColor) { bSettingsModified = true; })
142 Вызывает Settings->WatchProperty(Settings->BoundaryEdgeColor, [this](FColor) { bSettingsModified = true; })
143 Вызывает Settings->WatchProperty(Settings->UVSeamColor, [this](FColor) { bSettingsModified = true; })
144 Вызывает Settings->WatchProperty(Settings->NormalSeamColor, [this](FColor) { bSettingsModified = true; })
145 Вызывает Settings->WatchProperty(Settings->TangentSeamColor, [this](FColor) { bSettingsModified = true; })
146 Вызывает Settings->WatchProperty(Settings->ColorSeamColor, [this](FColor) { bSettingsModified = true; })
147 Вызывает Settings->WatchProperty(Settings->GroupBoundaryColor, [this](FColor) { bSettingsModified = true; })
148 Записывает в bSettingsModified значение false
150 Записывает в WireframeComponent значение NewObject<UMeshWireframeComponent>(GetActor())
151 Вызывает WireframeComponent->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(nullptr))
152 Вызывает WireframeComponent->SetupAttachment(GetActor()->GetRootComponent())
153 Вызывает WireframeComponent->RegisterComponent()
```

<a id="sym-671510"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 128 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300202(bool)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [this]
128 Записывает в bSettingsModified значение true
```

<a id="sym-671511"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 129 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300302(bool)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [this]
129 Записывает в bSettingsModified значение true
```

<a id="sym-671512"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 130 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300402(bool)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [this]
130 Записывает в bSettingsModified значение true
```

<a id="sym-671513"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 131 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300502(bool)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Записывает в bSettingsModified значение true
```

<a id="sym-671514"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 132 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300602(bool)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [this]
132 Записывает в bSettingsModified значение true
```

<a id="sym-671515"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 133 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300702(bool)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Записывает в bSettingsModified значение true
```

<a id="sym-671516"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 134 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300802(bool)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Записывает в bSettingsModified значение true
```

<a id="sym-671517"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 135 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300902(bool)
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Записывает в bSettingsModified значение true
```

<a id="sym-671518"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 136 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300a02(float)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Записывает в bSettingsModified значение true
```

<a id="sym-671519"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 137 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300b02(float)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [this]
137 Записывает в bSettingsModified значение true
```

<a id="sym-671520"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 138 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300c02(bool)
```

Лямбда AST · строки 138–140

```
138 Захват лямбды — [this]
139 Вызывает UpdateLineDepthBiasScale()
140 Записывает в bSettingsModified значение true
```

<a id="sym-671521"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 141 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300d02(FColor)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [this]
141 Записывает в bSettingsModified значение true
```

<a id="sym-671522"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 142 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300e02(FColor)
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Записывает в bSettingsModified значение true
```

<a id="sym-671523"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1300f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 143 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1300f02(FColor)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this]
143 Записывает в bSettingsModified значение true
```

<a id="sym-671524"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1301002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 144 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1301002(FColor)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [this]
144 Записывает в bSettingsModified значение true
```

<a id="sym-671525"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1301102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 145 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1301102(FColor)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [this]
145 Записывает в bSettingsModified значение true
```

<a id="sym-671526"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1301202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 146 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1301202(FColor)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [this]
146 Записывает в bSettingsModified значение true
```

<a id="sym-671527"></a>

## UMeshElementsVisualizer::OnCreated::__anon14b9c1301302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 147 · function

```
UMeshElementsVisualizer::OnCreated::__anon14b9c1301302(FColor)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [this]
147 Записывает в bSettingsModified значение true
```

<a id="sym-671528"></a>

## UMeshElementsVisualizer::SetMeshAccessFunction

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 157 · function

```
void UMeshElementsVisualizer::SetMeshAccessFunction(TUniqueFunction<void (ProcessDynamicMeshFunc)> && MeshAccessFunctionIn)
```

AST · строки 157–164

```
159 Записывает в WireframeSourceProvider значение MakeShared<FDynamicMeshWireframeSourceProvider>(MoveTemp(MeshAccessFunctionIn))
161 Вызывает UpdateLineDepthBiasScale()
163 Вызывает WireframeComponent->SetWireframeSourceProvider(WireframeSourceProvider)
```

<a id="sym-671529"></a>

## UMeshElementsVisualizer::UpdateLineDepthBiasScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 166 · function

```
void UMeshElementsVisualizer::UpdateLineDepthBiasScale()
```

AST · строки 166–180

```
168 Если (Settings->bAdjustDepthBiasUsingMeshSize && WireframeSourceProvider)
170   Вызывает WireframeSourceProvider->AccessMesh( [this](const IMeshWireframeSource& WireframeSource) { // Scale is 0.01 of diameter of bounding sphere (diagonal of box) WireframeComponent->LineDepthBiasSizeScale = WireframeSource.GetBounds().SphereRadius * 2 * 0.01; })
176 Иначе
178   Записывает в WireframeComponent->LineDepthBiasSizeScale значение 1
```

<a id="sym-671530"></a>

## UMeshElementsVisualizer::UpdateLineDepthBiasScale::__anon14b9c1301402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 171 · function

```
UMeshElementsVisualizer::UpdateLineDepthBiasScale::__anon14b9c1301402(const IMeshWireframeSource& WireframeSource)
```

Лямбда AST · строки 171–174

```
171 Захват лямбды — [this]
173 Записывает в WireframeComponent->LineDepthBiasSizeScale значение WireframeSource.GetBounds().SphereRadius * 2 * 0.01
```

<a id="sym-671531"></a>

## UMeshElementsVisualizer::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 183 · function

```
void UMeshElementsVisualizer::OnTick(float DeltaTime)
```

AST · строки 183–190

```
185 Если (bSettingsModified)
187   Вызывает UpdateVisibility()
188   Записывает в bSettingsModified значение false
```

<a id="sym-671532"></a>

## UMeshElementsVisualizer::UpdateVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 193 · function

```
void UMeshElementsVisualizer::UpdateVisibility()
```

AST · строки 193–223

```
195 Если (Settings->bVisible == false)
197   Вызывает WireframeComponent->SetVisibility(false)
198   Завершает вызов без значения
201 Вызывает WireframeComponent->SetVisibility(true)
203 Записывает в WireframeComponent->LineDepthBias значение Settings->DepthBias
204 Записывает в WireframeComponent->ThicknessScale значение Settings->ThicknessScale
206 Записывает в WireframeComponent->bEnableWireframe значение Settings->bShowWireframe
207 Записывает в WireframeComponent->bEnableBoundaryEdges значение Settings->bShowBorders
208 Записывает в WireframeComponent->bEnableUVSeams значение Settings->bShowUVSeams
209 Записывает в WireframeComponent->bEnableNormalSeams значение Settings->bShowNormalSeams
210 Записывает в WireframeComponent->bEnableTangentSeams значение Settings->bShowTangentSeams
211 Записывает в WireframeComponent->bEnableColorSeams значение Settings->bShowColorSeams
212 Записывает в WireframeComponent->bEnableGroupBoundaries значение Settings->bShowGroupBoundaries
214 Записывает в WireframeComponent->WireframeColor значение Settings->WireframeColor
215 Записывает в WireframeComponent->BoundaryEdgeColor значение Settings->BoundaryEdgeColor
216 Записывает в WireframeComponent->UVSeamColor значение Settings->UVSeamColor
217 Записывает в WireframeComponent->NormalSeamColor значение Settings->NormalSeamColor
218 Записывает в WireframeComponent->TangentSeamColor значение Settings->TangentSeamColor
219 Записывает в WireframeComponent->ColorSeamColor значение Settings->ColorSeamColor
220 Записывает в WireframeComponent->GroupBoundaryColor значение Settings->GroupBoundaryColor
222 Вызывает WireframeComponent->UpdateWireframe()
```

<a id="sym-671533"></a>

## UMeshElementsVisualizer::NotifyMeshChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 226 · function

```
void UMeshElementsVisualizer::NotifyMeshChanged()
```

Передаёт управление WireframeComponent->UpdateWireframe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает WireframeComponent->UpdateWireframe()
```

<a id="sym-671534"></a>

## UMeshElementsVisualizerProperties::ShowAllElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshElementsVisualizer.cpp, строка 231 · function

```
void UMeshElementsVisualizerProperties::ShowAllElements(bool bShow)
```

AST · строки 231–240

```
233 Записывает в bShowWireframe значение bShow
234 Записывает в bShowBorders значение bShow
235 Записывает в bShowUVSeams значение bShow
236 Записывает в bShowNormalSeams значение bShow
237 Записывает в bShowTangentSeams значение bShow
238 Записывает в bShowColorSeams значение bShow
239 Записывает в bShowGroupBoundaries значение bShow
```

<a id="sym-671535"></a>

## FWireframeLinesMeshBatchData::FWireframeLinesMeshBatchData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 25 · function

```
FWireframeLinesMeshBatchData::FWireframeLinesMeshBatchData()
```

AST · строки 25–27

```
26 Инициализирует — : MaterialProxy(nullptr)
27 Пустое тело функции.
```

<a id="sym-671536"></a>

## FMeshWireframeSceneProxy::FMeshWireframeSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 45 · function

```
FMeshWireframeSceneProxy::FMeshWireframeSceneProxy(UMeshWireframeComponent * Component,const IMeshWireframeSource * WireSource)
```

AST · строки 45–269

```
46 Инициализирует — : FPrimitiveSceneProxy(Component), MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())), VertexFactory(GetScene().GetFeatureLevel(), "FPointSetSceneProxy")
50 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshWireframeSceneProxy)
52 Если (!ensure(WireSource && WireSource->IsValid()))
52   Завершает вызов без значения
54 Если (WireSource->GetEdgeCount() <= 0)
54   Завершает вызов без значения
57 Объявляет — const bool bEnableWireframe = Component->bEnableWireframe;
58 Объявляет — const bool bEnableBoundaryEdges = Component->bEnableBoundaryEdges;
59 Объявляет — const bool bEnableUVSeams = Component->bEnableUVSeams;
60 Объявляет — const bool bEnableNormalSeams = Component->bEnableNormalSeams;
61 Объявляет — const bool bEnableTangentSeams = Component->bEnableTangentSeams;
62 Объявляет — const bool bEnableColorSeams = Component->bEnableColorSeams;
63 Объявляет — const bool bEnableGroupBoundaries = Component->bEnableGroupBoundaries;
66 Объявляет — const int32 NumSourceEdges = WireSource->GetMaxEdgeIndex();
67 Объявляет — constexpr int32 BatchSize = 16384;
68 Объявляет — const int32 NumBatches = FMath::DivideAndRoundUp<int32>(NumSourceEdges, BatchSize);
70 Операция — struct EdgeBatch { int32 Offset; TArray<UE::Geometry::FIndex3i> Edges; }
76 Объявляет — TArray<EdgeBatch> VisibleEdgeBatches;
77 Вызывает VisibleEdgeBatches.SetNum(NumBatches)
80 Объявляет — int32 NumVisibleEdges = 0;
81 Вызывает ParallelFor(NumBatches, [&](int32 BatchIndex) { TArray<UE::Geometry::FIndex3i>& VisibleEdgeBatch = VisibleEdgeBatches[BatchIndex].Edges; const int32 CurrentBatchSize = (BatchIndex < NumBatches - 1) || (NumSourceEdges % BatchSize == 0) ? BatchSize : NumSourceEdges % BatchSize; VisibleEdgeBatch.Reserve(CurrentBatchSize); for (int32 EdgeIndex = BatchIndex * BatchSize, BatchEnd = BatchIndex * BatchSize + CurrentBatchSize; EdgeIndex < BatchEnd; ++EdgeIndex) { if (WireSource->IsEdge(EdgeIndex) == false) continue; int32 VertIndexA, VertIndexB; IMeshWireframeSource::EMeshEdgeType EdgeType; WireSource->GetEdge(EdgeIndex, VertIndexA, VertIndexB, EdgeType); if (bEnableWireframe || (bEnableBoundaryEdges && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::MeshBoundary )) != 0) || (bEnableGroupBoundaries && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::GroupBoundary)) != 0) || (bEnableUVSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::UVSeam )) != 0) || (bEnableNormalSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::NormalSeam )) != 0) || (bEnableTangentSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::TangentSeam )) != 0) || (bEnableColorSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::ColorSeam )) != 0)) { VisibleEdgeBatch.Add(UE::Geometry::FIndex3i(VertIndexA, VertIndexB, static_cast<int>(EdgeType))); } } })
108 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
110   Записывает в VisibleEdgeBatches[BatchIndex].Offset значение NumVisibleEdges
111   Обновляет NumVisibleEdges операцией += с VisibleEdgeBatches[BatchIndex].Edges.Num()
114 Если (NumVisibleEdges == 0)
116   Завершает вызов без значения
119 Объявляет — const int32 NumLineVertices = NumVisibleEdges * 4;
120 Объявляет — const int32 NumLineIndices = NumVisibleEdges * 6;
121 Объявляет — constexpr int32 NumTextureCoordinates = 1;
123 Вызывает VertexBuffers.PositionVertexBuffer.Init(NumLineVertices)
124 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(NumLineVertices, NumTextureCoordinates)
125 Вызывает VertexBuffers.ColorVertexBuffer.Init(NumLineVertices)
126 Вызывает IndexBuffer.Indices.SetNumUninitialized(NumLineIndices)
128 Вызывает MeshBatchDatas.Emplace()
129 Объявляет — FWireframeLinesMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
130 Записывает в MeshBatchData.MinVertexIndex значение 0
131 Записывает в MeshBatchData.MaxVertexIndex значение 0 + NumLineVertices - 1
132 Записывает в MeshBatchData.StartIndex значение 0
133 Записывает в MeshBatchData.NumPrimitives значение NumVisibleEdges * 2
134 Если (Component->GetMaterial(0) != nullptr)
136   Записывает в MeshBatchData.MaterialProxy значение Component->GetMaterial(0)->GetRenderProxy()
138 Иначе
140   Записывает в MeshBatchData.MaterialProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
143 Объявляет — const FColor RegularEdgeColor = FLinearColor::FromSRGBColor(Component->WireframeColor).ToFColor(false);
144 Объявляет — const float RegularEdgeThickness = Component->ThicknessScale * Component->WireframeThickness;
145 Объявляет — const FColor BoundaryEdgeColor = FLinearColor::FromSRGBColor(Component->BoundaryEdgeColor).ToFColor(false);
146 Объявляет — const float BoundaryEdgeThickness = Component->ThicknessScale * Component->BoundaryEdgeThickness;
147 Объявляет — const FColor UVSeamColor = FLinearColor::FromSRGBColor(Component->UVSeamColor).ToFColor(false);
148 Объявляет — const float UVSeamThickness = Component->ThicknessScale * Component->UVSeamThickness;
149 Объявляет — const FColor NormalSeamColor = FLinearColor::FromSRGBColor(Component->NormalSeamColor).ToFColor(false);
150 Объявляет — const float NormalSeamThickness = Component->ThicknessScale * Component->NormalSeamThickness;
151 Объявляет — const FColor TangentSeamColor = FLinearColor::FromSRGBColor(Component->TangentSeamColor).ToFColor(false);
152 Объявляет — const float TangentSeamThickness = Component->ThicknessScale * Component->TangentSeamThickness;
153 Объявляет — const FColor ColorSeamColor = FLinearColor::FromSRGBColor(Component->ColorSeamColor).ToFColor(false);
154 Объявляет — const float ColorSeamThickness = Component->ThicknessScale * Component->ColorSeamThickness;
155 Объявляет — const FColor GroupBoundaryColor = FLinearColor::FromSRGBColor(Component->GroupBoundaryColor).ToFColor(false);
156 Объявляет — const float GroupBoundaryThickness = Component->ThicknessScale * Component->GroupBoundaryThickness;
158 Объявляет — const float LineDepthBias = Component->LineDepthBias * Component->LineDepthBiasSizeScale;
163 Вызывает ParallelFor(NumBatches, [&](int32 BatchIndex) { const int32 Offset = VisibleEdgeBatches[BatchIndex].Offset; const TArray<UE::Geometry::FIndex3i>& VisibleEdgeBatch = VisibleEdgeBatches[BatchIndex].Edges; for (int32 VisibleEdgeIndex = 0, Num = VisibleEdgeBatch.Num(); VisibleEdgeIndex < Num; ++VisibleEdgeIndex) { const int32 VertexBufferIndex = (Offset + VisibleEdgeIndex) * 4; const int32 IndexBufferIndex = (Offset + VisibleEdgeIndex) * 6; const UE::Geometry::FIndex3i EdgeInfo = VisibleEdgeBatch[VisibleEdgeIndex]; IMeshWireframeSource::EMeshEdgeType EdgeType = static_cast<IMeshWireframeSource::EMeshEdgeType>(EdgeInfo.C); float UseThickness = RegularEdgeThickness; FColor UseColor = RegularEdgeColor; if (EdgeType != IMeshWireframeSource::EMeshEdgeType::Regular) { const bool bIsBoundaryEdge = ((static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::MeshBoundary)) != 0); if (bEnableBoundaryEdges && bIsBoundaryEdge) { UseThickness = BoundaryEdgeThickness; UseColor = BoundaryEdgeColor; } else if (bEnableGroupBoundaries && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::GroupBoundary)) != 0) { UseThickness = GroupBoundaryThickness; UseColor = GroupBoundaryColor; } else if (bEnableUVSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::UVSeam)) != 0) { UseThickness = (bIsBoundaryEdge) ? BoundaryEdgeThickness : UVSeamThickness; UseColor = UVSeamColor; } else if (bEnableNormalSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::NormalSeam)) != 0) { UseThickness = (bIsBoundaryEdge) ? BoundaryEdgeThickness : NormalSeamThickness; UseColor = NormalSeamColor; } else if (bEnableTangentSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::TangentSeam)) != 0) { UseThickness = (bIsBoundaryEdge) ? BoundaryEdgeThickness : TangentSeamThickness; UseColor = TangentSeamColor; } else if (bEnableColorSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::ColorSeam)) != 0) { UseThickness = (bIsBoundaryEdge) ? BoundaryEdgeThickness : ColorSeamThickness; UseColor = ColorSeamColor; } } const FVector A = WireSource->GetVertex(EdgeInfo.A); const FVector B = WireSource->GetVertex(EdgeInfo.B); const FVector LineDirection = (B - A).GetSafeNormal(); const FVector2f UV(UseThickness, LineDepthBias); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) = static_cast<FVector3f>(A); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) = static_cast<FVector3f>(B); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) = static_cast<FVector3f>(B); VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 3) = static_cast<FVector3f>(A); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection)); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection)); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection)); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection)); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, UV); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, UV); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, UV); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 3, 0, UV); // The color stored in the vertices actually gets interpreted as a linear color by the material, // whereas it is more convenient for the user of the MeshWireframe to specify colors as sRGB. So we actually // have to convert it back to linear. The ToFColor(false) call just scales back into 0-255 space. VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) = UseColor; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) = UseColor; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) = UseColor; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 3) = UseColor; IndexBuffer.Indices[IndexBufferIndex + 0] = VertexBufferIndex + 0; IndexBuffer.Indices[IndexBufferIndex + 1] = VertexBufferIndex + 1; IndexBuffer.Indices[IndexBufferIndex + 2] = VertexBufferIndex + 2; IndexBuffer.Indices[IndexBufferIndex + 3] = VertexBufferIndex + 2; IndexBuffer.Indices[IndexBufferIndex + 4] = VertexBufferIndex + 3; IndexBuffer.Indices[IndexBufferIndex + 5] = VertexBufferIndex + 0; } })
252 Вызывает ENQUEUE_RENDER_COMMAND(MeshWireframeVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data); VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-671537"></a>

## FMeshWireframeSceneProxy::FMeshWireframeSceneProxy::__anon44a6f8ba0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 82 · function

```
FMeshWireframeSceneProxy::FMeshWireframeSceneProxy::__anon44a6f8ba0102(int32 BatchIndex)
```

Лямбда AST · строки 82–106

```
81 Захват лямбды — [&]
83 Объявляет — TArray<UE::Geometry::FIndex3i>& VisibleEdgeBatch = VisibleEdgeBatches[BatchIndex].Edges;
84 Объявляет — const int32 CurrentBatchSize = (BatchIndex < NumBatches - 1) || (NumSourceEdges % BatchSize == 0) ? BatchSize : NumSourceEdges % BatchSize;
85 Вызывает VisibleEdgeBatch.Reserve(CurrentBatchSize)
87 Цикл — for (int32 EdgeIndex = BatchIndex * BatchSize, BatchEnd = BatchIndex * BatchSize + CurrentBatchSize; EdgeIndex < BatchEnd; ++EdgeIndex)
89   Если (WireSource->IsEdge(EdgeIndex) == false)
89     Переходит к следующей итерации — continue;
91   Объявляет — int32 VertIndexA, VertIndexB;
92   Объявляет — IMeshWireframeSource::EMeshEdgeType EdgeType;
93   Вызывает WireSource->GetEdge(EdgeIndex, VertIndexA, VertIndexB, EdgeType)
95   Если (bEnableWireframe || (bEnableBoundaryEdges && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::MeshBoundary )) != 0) || (bEnableGroupBoundaries && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::GroupBoundary)) != 0) || (bEnableUVSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::UVSeam )) != 0) || (bEnableNormalSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::NormalSeam )) != 0) || (bEnableTangentSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::TangentSeam )) != 0) || (bEnableColorSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::ColorSeam )) != 0))
103     Вызывает VisibleEdgeBatch.Add(UE::Geometry::FIndex3i(VertIndexA, VertIndexB, static_cast<int>(EdgeType)))
```

<a id="sym-671538"></a>

## FMeshWireframeSceneProxy::FMeshWireframeSceneProxy::__anon44a6f8ba0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 164 · function

```
FMeshWireframeSceneProxy::FMeshWireframeSceneProxy::__anon44a6f8ba0202(int32 BatchIndex)
```

Лямбда AST · строки 164–250

```
163 Захват лямбды — [&]
165 Объявляет — const int32 Offset = VisibleEdgeBatches[BatchIndex].Offset;
166 Объявляет — const TArray<UE::Geometry::FIndex3i>& VisibleEdgeBatch = VisibleEdgeBatches[BatchIndex].Edges;
168 Цикл — for (int32 VisibleEdgeIndex = 0, Num = VisibleEdgeBatch.Num(); VisibleEdgeIndex < Num; ++VisibleEdgeIndex)
170   Объявляет — const int32 VertexBufferIndex = (Offset + VisibleEdgeIndex) * 4;
171   Объявляет — const int32 IndexBufferIndex = (Offset + VisibleEdgeIndex) * 6;
173   Объявляет — const UE::Geometry::FIndex3i EdgeInfo = VisibleEdgeBatch[VisibleEdgeIndex];
174   Объявляет — IMeshWireframeSource::EMeshEdgeType EdgeType = static_cast<IMeshWireframeSource::EMeshEdgeType>(EdgeInfo.C);
176   Объявляет — float UseThickness = RegularEdgeThickness;
177   Объявляет — FColor UseColor = RegularEdgeColor;
179   Если (EdgeType != IMeshWireframeSource::EMeshEdgeType::Regular)
181     Объявляет — const bool bIsBoundaryEdge = ((static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::MeshBoundary)) != 0);
183     Если (bEnableBoundaryEdges && bIsBoundaryEdge)
185       Записывает в UseThickness значение BoundaryEdgeThickness
186       Записывает в UseColor значение BoundaryEdgeColor
188     Иначе
188       Если (bEnableGroupBoundaries && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::GroupBoundary)) != 0)
190         Записывает в UseThickness значение GroupBoundaryThickness
191         Записывает в UseColor значение GroupBoundaryColor
193       Иначе
193         Если (bEnableUVSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::UVSeam)) != 0)
195           Записывает в UseThickness значение (bIsBoundaryEdge) ? BoundaryEdgeThickness : UVSeamThickness
196           Записывает в UseColor значение UVSeamColor
198         Иначе
198           Если (bEnableNormalSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::NormalSeam)) != 0)
200             Записывает в UseThickness значение (bIsBoundaryEdge) ? BoundaryEdgeThickness : NormalSeamThickness
201             Записывает в UseColor значение NormalSeamColor
203           Иначе
203             Если (bEnableTangentSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::TangentSeam)) != 0)
205               Записывает в UseThickness значение (bIsBoundaryEdge) ? BoundaryEdgeThickness : TangentSeamThickness
206               Записывает в UseColor значение TangentSeamColor
208             Иначе
208               Если (bEnableColorSeams && (static_cast<int>(EdgeType) & static_cast<int>(IMeshWireframeSource::EMeshEdgeType::ColorSeam)) != 0)
210                 Записывает в UseThickness значение (bIsBoundaryEdge) ? BoundaryEdgeThickness : ColorSeamThickness
211                 Записывает в UseColor значение ColorSeamColor
215   Объявляет — const FVector A = WireSource->GetVertex(EdgeInfo.A);
216   Объявляет — const FVector B = WireSource->GetVertex(EdgeInfo.B);
217   Объявляет — const FVector LineDirection = (B - A).GetSafeNormal();
218   Объявляет — const FVector2f UV(UseThickness, LineDepthBias);
220   Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) значение static_cast<FVector3f>(A)
221   Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) значение static_cast<FVector3f>(B)
222   Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) значение static_cast<FVector3f>(B)
223   Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 3) значение static_cast<FVector3f>(A)
225   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection))
226   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(-LineDirection))
227   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection))
228   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 3, FVector3f::ZeroVector, FVector3f::ZeroVector, static_cast<FVector3f>(LineDirection))
230   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, UV)
231   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, UV)
232   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, UV)
233   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 3, 0, UV)
238   Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) значение UseColor
239   Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) значение UseColor
240   Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) значение UseColor
241   Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 3) значение UseColor
243   Записывает в IndexBuffer.Indices[IndexBufferIndex + 0] значение VertexBufferIndex + 0
244   Записывает в IndexBuffer.Indices[IndexBufferIndex + 1] значение VertexBufferIndex + 1
245   Записывает в IndexBuffer.Indices[IndexBufferIndex + 2] значение VertexBufferIndex + 2
246   Записывает в IndexBuffer.Indices[IndexBufferIndex + 3] значение VertexBufferIndex + 2
247   Записывает в IndexBuffer.Indices[IndexBufferIndex + 4] значение VertexBufferIndex + 3
248   Записывает в IndexBuffer.Indices[IndexBufferIndex + 5] значение VertexBufferIndex + 0
```

<a id="sym-671539"></a>

## FMeshWireframeSceneProxy::FMeshWireframeSceneProxy::__anon44a6f8ba0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 254 · function

```
FMeshWireframeSceneProxy::FMeshWireframeSceneProxy::__anon44a6f8ba0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 254–268

```
253 Захват лямбды — [this]
255 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
256 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
257 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
259 Объявляет — FLocalVertexFactory::FDataType Data;
260 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
261 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
262 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
263 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
264 Вызывает VertexFactory.SetData(RHICmdList, Data)
266 Вызывает VertexFactory.InitResource(RHICmdList)
267 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-671540"></a>

## FMeshWireframeSceneProxy::~FMeshWireframeSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 271 · function

```
FMeshWireframeSceneProxy::~FMeshWireframeSceneProxy()
```

AST · строки 271–278

```
273 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
274 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
275 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
276 Вызывает IndexBuffer.ReleaseResource()
277 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-671541"></a>

## FMeshWireframeSceneProxy::GetDynamicMeshElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 280 · function

```
void FMeshWireframeSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 280–314

```
283 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
285 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
287   Если (VisibilityMap & (1 << ViewIndex))
289     Перебор — for (const FWireframeLinesMeshBatchData& MeshBatchData : MeshBatchDatas)
291       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
292       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
293       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
294       Записывает в Mesh.bWireframe значение false
295       Записывает в Mesh.VertexFactory значение &VertexFactory
296       Записывает в Mesh.MaterialRenderProxy значение MeshBatchData.MaterialProxy
298       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
299       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), false, false, AlwaysHasVelocity())
300       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
302       Записывает в BatchElement.FirstIndex значение MeshBatchData.StartIndex
303       Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumPrimitives
304       Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
305       Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
306       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
307       Записывает в Mesh.Type значение PT_TriangleList
308       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
309       Записывает в Mesh.bCanApplyViewModeOverrides значение false
310       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-671542"></a>

## FMeshWireframeSceneProxy::GetViewRelevance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 316 · function

```
FPrimitiveViewRelevance FMeshWireframeSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 316–329

```
318 Объявляет — FPrimitiveViewRelevance Result;
319 Записывает в Result.bDrawRelevance значение IsShown(View)
320 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
321 Записывает в Result.bDynamicRelevance значение true
322 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
323 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
324 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
325 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
326 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
327 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
328 Возвращает Result
```

<a id="sym-671543"></a>

## FMeshWireframeSceneProxy::CanBeOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 331 · function

```
bool FMeshWireframeSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 331–334

```
333 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-671544"></a>

## FMeshWireframeSceneProxy::GetMemoryFootprint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 336 · function

```
uint32 FMeshWireframeSceneProxy::GetMemoryFootprint() const
```

AST · строки 336–336

```
336 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-671545"></a>

## FMeshWireframeSceneProxy::GetAllocatedSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 338 · function

```
uint32 FMeshWireframeSceneProxy::GetAllocatedSize() const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–338

```
338 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-671546"></a>

## FMeshWireframeSceneProxy::GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 340 · function

```
SIZE_T FMeshWireframeSceneProxy::GetTypeHash() const
```

AST · строки 340–344

```
342 Объявляет — static SIZE_T UniquePointer;
343 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-671547"></a>

## UMeshWireframeComponent::UMeshWireframeComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 355 · function

```
UMeshWireframeComponent::UMeshWireframeComponent()
```

AST · строки 355–362

```
357 Записывает в CastShadow значение false
358 Записывает в bSelectable значение false
359 Записывает в PrimaryComponentTick.bCanEverTick значение false
361 Вызывает UPrimitiveComponent::SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-671548"></a>

## UMeshWireframeComponent::SetWireframeSourceProvider

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 364 · function

```
void UMeshWireframeComponent::SetWireframeSourceProvider(TSharedPtr<IMeshWireframeSourceProvider> Provider)
```

AST · строки 364–368

```
366 Записывает в SourceProvider значение Provider
367 Вызывает UpdateWireframe()
```

<a id="sym-671549"></a>

## UMeshWireframeComponent::UpdateWireframe

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 370 · function

```
void UMeshWireframeComponent::UpdateWireframe()
```

AST · строки 370–380

```
372 Если (SourceProvider)
374   Вызывает SourceProvider->AccessMesh([&](const IMeshWireframeSource& Source) { this->LocalBounds = Source.GetBounds(); })
379 Вызывает MarkRenderStateDirty()
```

<a id="sym-671550"></a>

## UMeshWireframeComponent::UpdateWireframe::__anon44a6f8ba0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 375 · function

```
UMeshWireframeComponent::UpdateWireframe::__anon44a6f8ba0402(const IMeshWireframeSource& Source)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [&]
376 Записывает в this->LocalBounds значение Source.GetBounds()
```

<a id="sym-671551"></a>

## UMeshWireframeComponent::SetLineMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 382 · function

```
void UMeshWireframeComponent::SetLineMaterial(UMaterialInterface * InLineMaterial)
```

AST · строки 382–386

```
384 Записывает в LineMaterial значение InLineMaterial
385 Вызывает SetMaterial(0, InLineMaterial)
```

<a id="sym-671552"></a>

## UMeshWireframeComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 390 · function

```
FPrimitiveSceneProxy * UMeshWireframeComponent::CreateSceneProxy()
```

AST · строки 390–402

```
392 Если (SourceProvider)
394   Объявляет — FMeshWireframeSceneProxy* NewProxy = nullptr;
395   Вызывает SourceProvider->AccessMesh([this, &NewProxy](const IMeshWireframeSource& Source) { NewProxy = new FMeshWireframeSceneProxy(this, &Source); })
399   Возвращает NewProxy
401 Возвращает nullptr
```

<a id="sym-671553"></a>

## UMeshWireframeComponent::CreateSceneProxy::__anon44a6f8ba0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 396 · function

```
UMeshWireframeComponent::CreateSceneProxy::__anon44a6f8ba0502(const IMeshWireframeSource& Source)
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this, &NewProxy]
397 Записывает в NewProxy значение new FMeshWireframeSceneProxy(this, &Source)
```

<a id="sym-671554"></a>

## UMeshWireframeComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 404 · function

```
int32 UMeshWireframeComponent::GetNumMaterials() const
```

AST · строки 404–407

```
406 Возвращает 1
```

<a id="sym-671555"></a>

## UMeshWireframeComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/MeshWireframeComponent.cpp, строка 409 · function

```
FBoxSphereBounds UMeshWireframeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

Возвращает результат LocalBounds.TransformBy с аргументами LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает LocalBounds.TransformBy(LocalToWorld)
```

<a id="sym-671556"></a>

## FPointSetMeshBatchData::FPointSetMeshBatchData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 26 · function

```
FPointSetMeshBatchData::FPointSetMeshBatchData()
```

AST · строки 26–28

```
27 Инициализирует — : MaterialProxy(nullptr)
28 Пустое тело функции.
```

<a id="sym-671557"></a>

## FPointSetSceneProxy::FPointSetSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 45 · function

```
FPointSetSceneProxy::FPointSetSceneProxy(UPointSetComponent * Component)
```

AST · строки 45–149

```
46 Инициализирует — : FPrimitiveSceneProxy(Component), MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())), VertexFactory(GetScene().GetFeatureLevel(), "FPointSetSceneProxy")
50 Объявляет — const int32 NumPointVertices = Component->Points.Num() * 4;
51 Объявляет — const int32 NumPointIndices = Component->Points.Num() * 6;
52 Объявляет — const int32 TotalNumVertices = NumPointVertices;
53 Объявляет — const int32 TotalNumIndices = NumPointIndices;
54 Объявляет — const int32 NumTextureCoordinates = 1;
56 Вызывает VertexBuffers.PositionVertexBuffer.Init(TotalNumVertices)
57 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(TotalNumVertices, NumTextureCoordinates)
58 Вызывает VertexBuffers.ColorVertexBuffer.Init(TotalNumVertices)
59 Вызывает IndexBuffer.Indices.SetNumUninitialized(TotalNumIndices)
61 Объявляет — int32 VertexBufferIndex = 0;
62 Объявляет — int32 IndexBufferIndex = 0;
68 Если (Component->Points.Num() > 0)
70   Вызывает MeshBatchDatas.Emplace()
71   Объявляет — FPointSetMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
72   Записывает в MeshBatchData.MinVertexIndex значение VertexBufferIndex
73   Записывает в MeshBatchData.MaxVertexIndex значение VertexBufferIndex + NumPointVertices - 1
74   Записывает в MeshBatchData.StartIndex значение IndexBufferIndex
75   Записывает в MeshBatchData.NumPrimitives значение Component->Points.Num() * 2
76   Если (Component->GetMaterial(0) != nullptr)
78     Записывает в MeshBatchData.MaterialProxy значение Component->GetMaterial(0)->GetRenderProxy()
80   Иначе
82     Записывает в MeshBatchData.MaterialProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
85   Объявляет — const FVector TangentVectors[4] = { FVector(1.0f, -1.0f, 0.0f), FVector(1.0f, 1.0f, 0.0f), FVector(-1.0f, 1.0f, 0.0f), FVector(-1.0f, -1.0f, 0.0f) };
94   Объявляет — TArray<const FRenderablePoint*> LinearPoints;
95   Вызывает LinearPoints.Reserve(Component->Points.Num())
96   Перебор — for (FRenderablePoint& Point : Component->Points)
98     Вызывает LinearPoints.Add(&Point)
102   Объявляет — int NumLinearPoints = LinearPoints.Num();
103   Вызывает ParallelFor(NumLinearPoints, [&](int32 i) { const FRenderablePoint& Point = *LinearPoints[i]; int UseVertexBufferIndex = 4 * i; int UseIndexBufferIndex = 6 * i; // The color stored in the vertices actually gets interpreted as a linear color by the material, // whereas it is more convenient for the user of the LineSet to specify colors as sRGB. So we actually // have to convert it back to linear. The ToFColor(false) call just scales back into 0-255 space. FColor color = FLinearColor::FromSRGBColor(Point.Color).ToFColor(false); const FVector2f UV(Point.Size, Point.DepthBias); for (int j = 0; j < 4; ++j) { VertexBuffers.PositionVertexBuffer.VertexPosition(UseVertexBufferIndex + j) = (FVector3f)Point.Position; VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(UseVertexBufferIndex + j, 0, UV); VertexBuffers.ColorVertexBuffer.VertexColor(UseVertexBufferIndex + j) = color; VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(UseVertexBufferIndex + j, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)TangentVectors[j]); } IndexBuffer.Indices[UseIndexBufferIndex + 0] = UseVertexBufferIndex + 0; IndexBuffer.Indices[UseIndexBufferIndex + 1] = UseVertexBufferIndex + 1; IndexBuffer.Indices[UseIndexBufferIndex + 2] = UseVertexBufferIndex + 2; IndexBuffer.Indices[UseIndexBufferIndex + 3] = UseVertexBufferIndex + 2; IndexBuffer.Indices[UseIndexBufferIndex + 4] = UseVertexBufferIndex + 3; IndexBuffer.Indices[UseIndexBufferIndex + 5] = UseVertexBufferIndex + 0; })
132 Вызывает ENQUEUE_RENDER_COMMAND(OverlayVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data); VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-671558"></a>

## FPointSetSceneProxy::FPointSetSceneProxy::__anond7aede410102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 104 · function

```
FPointSetSceneProxy::FPointSetSceneProxy::__anond7aede410102(int32 i)
```

Лямбда AST · строки 104–129

```
103 Захват лямбды — [&]
105 Объявляет — const FRenderablePoint& Point = *LinearPoints[i];
106 Объявляет — int UseVertexBufferIndex = 4 * i;
107 Объявляет — int UseIndexBufferIndex = 6 * i;
112 Объявляет — FColor color = FLinearColor::FromSRGBColor(Point.Color).ToFColor(false);
114 Объявляет — const FVector2f UV(Point.Size, Point.DepthBias);
115 Цикл — for (int j = 0; j < 4; ++j)
117   Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(UseVertexBufferIndex + j) значение (FVector3f)Point.Position
118   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(UseVertexBufferIndex + j, 0, UV)
119   Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(UseVertexBufferIndex + j) значение color
120   Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(UseVertexBufferIndex + j, FVector3f::ZeroVector, FVector3f::ZeroVector, (FVector3f)TangentVectors[j])
123 Записывает в IndexBuffer.Indices[UseIndexBufferIndex + 0] значение UseVertexBufferIndex + 0
124 Записывает в IndexBuffer.Indices[UseIndexBufferIndex + 1] значение UseVertexBufferIndex + 1
125 Записывает в IndexBuffer.Indices[UseIndexBufferIndex + 2] значение UseVertexBufferIndex + 2
126 Записывает в IndexBuffer.Indices[UseIndexBufferIndex + 3] значение UseVertexBufferIndex + 2
127 Записывает в IndexBuffer.Indices[UseIndexBufferIndex + 4] значение UseVertexBufferIndex + 3
128 Записывает в IndexBuffer.Indices[UseIndexBufferIndex + 5] значение UseVertexBufferIndex + 0
```

<a id="sym-671559"></a>

## FPointSetSceneProxy::FPointSetSceneProxy::__anond7aede410202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 134 · function

```
FPointSetSceneProxy::FPointSetSceneProxy::__anond7aede410202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 134–148

```
133 Захват лямбды — [this]
135 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
136 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
137 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
139 Объявляет — FLocalVertexFactory::FDataType Data;
140 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
141 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
142 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
143 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
144 Вызывает VertexFactory.SetData(RHICmdList, Data)
146 Вызывает VertexFactory.InitResource(RHICmdList)
147 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-671560"></a>

## FPointSetSceneProxy::~FPointSetSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 151 · function

```
FPointSetSceneProxy::~FPointSetSceneProxy()
```

AST · строки 151–158

```
153 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
154 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
155 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
156 Вызывает IndexBuffer.ReleaseResource()
157 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-671561"></a>

## FPointSetSceneProxy::GetDynamicMeshElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 160 · function

```
void FPointSetSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 160–193

```
162 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
164 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
166   Если (VisibilityMap & (1 << ViewIndex))
168     Перебор — for (const FPointSetMeshBatchData& MeshBatchData : MeshBatchDatas)
170       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
171       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
172       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
173       Записывает в Mesh.bWireframe значение false
174       Записывает в Mesh.VertexFactory значение &VertexFactory
175       Записывает в Mesh.MaterialRenderProxy значение MeshBatchData.MaterialProxy
177       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
178       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
179       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
181       Записывает в BatchElement.FirstIndex значение MeshBatchData.StartIndex
182       Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumPrimitives
183       Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
184       Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
185       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
186       Записывает в Mesh.Type значение PT_TriangleList
187       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
188       Записывает в Mesh.bCanApplyViewModeOverrides значение false
189       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-671562"></a>

## FPointSetSceneProxy::GetViewRelevance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 195 · function

```
FPrimitiveViewRelevance FPointSetSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 195–208

```
197 Объявляет — FPrimitiveViewRelevance Result;
198 Записывает в Result.bDrawRelevance значение IsShown(View)
199 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
200 Записывает в Result.bDynamicRelevance значение true
201 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
202 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
203 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
204 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
205 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
206 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
207 Возвращает Result
```

<a id="sym-671563"></a>

## FPointSetSceneProxy::CanBeOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 210 · function

```
bool FPointSetSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 210–213

```
212 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-671564"></a>

## FPointSetSceneProxy::GetMemoryFootprint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 215 · function

```
uint32 FPointSetSceneProxy::GetMemoryFootprint() const
```

AST · строки 215–215

```
215 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-671565"></a>

## FPointSetSceneProxy::GetAllocatedSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 217 · function

```
uint32 FPointSetSceneProxy::GetAllocatedSize() const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-671566"></a>

## FPointSetSceneProxy::GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 219 · function

```
SIZE_T FPointSetSceneProxy::GetTypeHash() const
```

AST · строки 219–223

```
221 Объявляет — static SIZE_T UniquePointer;
222 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-671567"></a>

## UPointSetComponent::UPointSetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 237 · function

```
UPointSetComponent::UPointSetComponent()
```

AST · строки 237–245

```
239 Записывает в CastShadow значение false
240 Записывает в bSelectable значение false
241 Записывает в PrimaryComponentTick.bCanEverTick значение false
242 Записывает в bBoundsDirty значение true
244 Вызывает UPrimitiveComponent::SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-671568"></a>

## UPointSetComponent::SetPointMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 247 · function

```
void UPointSetComponent::SetPointMaterial(UMaterialInterface * InPointMaterial)
```

AST · строки 247–251

```
249 Записывает в PointMaterial значение InPointMaterial
250 Вызывает UMeshComponent::SetMaterial(0, InPointMaterial)
```

<a id="sym-671569"></a>

## UPointSetComponent::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 254 · function

```
void UPointSetComponent::Clear()
```

AST · строки 254–259

```
256 Вызывает Points.Reset()
257 Вызывает MarkRenderStateDirty()
258 Записывает в bBoundsDirty значение true
```

<a id="sym-671570"></a>

## UPointSetComponent::ReservePoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 262 · function

```
void UPointSetComponent::ReservePoints(const int32 MaxID)
```

Передаёт управление Points.Reserve с аргументами MaxID. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает Points.Reserve(MaxID)
```

<a id="sym-671571"></a>

## UPointSetComponent::AddPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 269 · function

```
int32 UPointSetComponent::AddPoint(const FRenderablePoint & OverlayPoint)
```

AST · строки 269–273

```
271 Вызывает MarkRenderStateDirty()
272 Возвращает AddPointInternal(OverlayPoint)
```

<a id="sym-671572"></a>

## UPointSetComponent::AddPointInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 275 · function

```
int32 UPointSetComponent::AddPointInternal(const FRenderablePoint & Point)
```

AST · строки 275–280

```
277 Объявляет — const int32 ID(Points.Add(Point));
278 Записывает в bBoundsDirty значение true
279 Возвращает ID
```

<a id="sym-671573"></a>

## UPointSetComponent::AddPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 282 · function

```
int32 UPointSetComponent::AddPoints(const TArray<FVector> & Positions,const FColor & InColor,const float InSize,const float InDepthBias)
```

AST · строки 282–301

```
289 Объявляет — const int NumPoints = Positions.Num();
290 Если (NumPoints == 0)
292   Возвращает 0
294 Вызывает MarkRenderStateDirty()
295 Записывает в bBoundsDirty значение true
296 Перебор — for (FVector P : Positions)
298   Вызывает Points.Add(FRenderablePoint(P, InColor, InSize, InDepthBias))
300 Возвращает NumPoints
```

<a id="sym-671574"></a>

## UPointSetComponent::AddPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 303 · function

```
int32 UPointSetComponent::AddPoints(const TArray<FRenderablePoint> & InPoints)
```

AST · строки 303–320

```
305 Объявляет — const int NumPoints = InPoints.Num();
306 Если (NumPoints == 0)
308   Возвращает 0
311 Вызывает MarkRenderStateDirty()
312 Записывает в bBoundsDirty значение true
314 Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
316   Вызывает Points.Add(InPoints[Idx])
319 Возвращает NumPoints
```

<a id="sym-671575"></a>

## UPointSetComponent::InsertPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 322 · function

```
void UPointSetComponent::InsertPoint(const int32 ID,const FRenderablePoint & OverlayPoint)
```

AST · строки 322–327

```
324 Вызывает Points.Insert(ID, OverlayPoint)
325 Вызывает MarkRenderStateDirty()
326 Записывает в bBoundsDirty значение true
```

<a id="sym-671576"></a>

## UPointSetComponent::GetPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 330 · function

```
const FRenderablePoint & UPointSetComponent::GetPoint(const int32 ID)
```

Возвращает результат индексирования Points значением ID. Проверка допустимости индекса внутри оператора [] зависит от типа Points.

Границы Ctags · строки 330–333

```
332 Возвращает Points[ID]
```

<a id="sym-671577"></a>

## UPointSetComponent::SetPointColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 336 · function

```
void UPointSetComponent::SetPointColor(const int32 ID,const FColor & NewColor)
```

AST · строки 336–341

```
338 Объявляет — FRenderablePoint& OverlayPoint = Points[ID];
339 Записывает в OverlayPoint.Color значение NewColor
340 Вызывает MarkRenderStateDirty()
```

<a id="sym-671578"></a>

## UPointSetComponent::SetPointSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 344 · function

```
void UPointSetComponent::SetPointSize(const int32 ID,const float NewSize)
```

AST · строки 344–349

```
346 Объявляет — FRenderablePoint& OverlayPoint = Points[ID];
347 Записывает в OverlayPoint.Size значение NewSize
348 Вызывает MarkRenderStateDirty()
```

<a id="sym-671579"></a>

## UPointSetComponent::SetPointPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 352 · function

```
void UPointSetComponent::SetPointPosition(const int32 ID,const FVector & NewPosition)
```

AST · строки 352–358

```
354 Объявляет — FRenderablePoint& OverlayPoint = Points[ID];
355 Записывает в OverlayPoint.Position значение NewPosition
356 Вызывает MarkRenderStateDirty()
357 Записывает в bBoundsDirty значение true
```

<a id="sym-671580"></a>

## UPointSetComponent::SetAllPointsColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 360 · function

```
void UPointSetComponent::SetAllPointsColor(const FColor & NewColor)
```

AST · строки 360–367

```
362 Перебор — for (FRenderablePoint& Point : Points)
364   Записывает в Point.Color значение NewColor
366 Вызывает MarkRenderStateDirty()
```

<a id="sym-671581"></a>

## UPointSetComponent::SetAllPointsSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 369 · function

```
void UPointSetComponent::SetAllPointsSize(float NewSize)
```

AST · строки 369–376

```
371 Перебор — for (FRenderablePoint& Point : Points)
373   Записывает в Point.Size значение NewSize
375 Вызывает MarkRenderStateDirty()
```

<a id="sym-671582"></a>

## UPointSetComponent::SetAllPointsDepthBias

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 378 · function

```
void UPointSetComponent::SetAllPointsDepthBias(float NewDepthBias)
```

AST · строки 378–385

```
380 Перебор — for (FRenderablePoint& Point : Points)
382   Записывает в Point.DepthBias значение NewDepthBias
384 Вызывает MarkRenderStateDirty()
```

<a id="sym-671583"></a>

## UPointSetComponent::RemovePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 388 · function

```
void UPointSetComponent::RemovePoint(const int32 ID)
```

AST · строки 388–393

```
390 Вызывает Points.RemoveAt(ID)
391 Вызывает MarkRenderStateDirty()
392 Записывает в bBoundsDirty значение true
```

<a id="sym-671584"></a>

## UPointSetComponent::IsPointValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 396 · function

```
bool UPointSetComponent::IsPointValid(const int32 ID) const
```

Возвращает результат Points.IsValidIndex с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает Points.IsValidIndex(ID)
```

<a id="sym-671585"></a>

## UPointSetComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 402 · function

```
FPrimitiveSceneProxy * UPointSetComponent::CreateSceneProxy()
```

AST · строки 402–410

```
404 Если (Points.Num() > 0)
406   Возвращает new FPointSetSceneProxy(this)
409 Возвращает nullptr
```

<a id="sym-671586"></a>

## UPointSetComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 413 · function

```
int32 UPointSetComponent::GetNumMaterials() const
```

AST · строки 413–416

```
415 Возвращает 1
```

<a id="sym-671587"></a>

## UPointSetComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 419 · function

```
FBoxSphereBounds UPointSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 419–447

```
421 Если (bBoundsDirty)
423   Объявляет — FBox Box(ForceInit);
424   Перебор — for (const FRenderablePoint& Point : Points)
426     Обновляет Box операцией += с Point.Position
428   Записывает в Bounds значение FBoxSphereBounds(Box)
429   Записывает в bBoundsDirty значение false
431 Объявляет — FBoxSphereBounds TransformBounds = Bounds.TransformBy(LocalToWorld);
441 Если (Points.Num() > 0)
443   Записывает в TransformBounds значение TransformBounds.ExpandBy(Points[0].Size)
446 Возвращает TransformBounds
```

<a id="sym-671588"></a>

## UPointSetComponent::AddPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PointSetComponent.cpp, строка 450 · function

```
void UPointSetComponent::AddPoints(int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderablePoint> & PointsOut)> PointGenFunc,int32 PointsPerIndexHint,bool bDeferRenderStateDirty)
```

AST · строки 450–477

```
456 Объявляет — TArray<FRenderablePoint> TempPoints;
457 Если (PointsPerIndexHint > 0)
459   Вызывает ReservePoints(Points.Num() + NumIndices*PointsPerIndexHint)
460   Вызывает TempPoints.Reserve(PointsPerIndexHint)
463 Цикл — for (int32 k = 0; k < NumIndices; ++k)
465   Вызывает TempPoints.Reset()
466   Вызывает PointGenFunc(k, TempPoints)
467   Перебор — for (const FRenderablePoint& Point : TempPoints)
469     Вызывает AddPointInternal(Point)
473 Если (!bDeferRenderStateDirty)
475   Вызывает MarkRenderStateDirty()
```

<a id="sym-671589"></a>

## UPolyEditPreviewMesh::InitializeExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 16 · function

```
void UPolyEditPreviewMesh::InitializeExtrudeType(const FDynamicMesh3 * SourceMesh,const TArray<int32> & Triangles,const FVector3d & TransformedOffsetDirection,const FTransform3d * MeshTransformIn,bool bDeleteExtrudeBaseFaces)
```

AST · строки 16–89

```
23 Записывает в ActiveSubmesh значение MakeUnique<FDynamicSubmesh3>(SourceMesh, Triangles, (int32)(EMeshComponents::FaceGroups) | (int32)(EMeshComponents::VertexNormals), true)
24 Объявляет — FDynamicMesh3& EditPatch = ActiveSubmesh->GetSubmesh();
26 Вызывает check(EditPatch.IsCompact())
29 Записывает в bHaveMeshTransform значение (MeshTransformIn != nullptr)
30 Если (bHaveMeshTransform)
32   Записывает в MeshTransform значение *MeshTransformIn
33   Вызывает MeshTransforms::ApplyTransform(EditPatch, MeshTransform, true)
38 Записывает в InitialEditPatch значение EditPatch
41 Вызывает InitialTriNormals.SetNum(InitialEditPatch.MaxTriangleID())
42 Цикл — for ( int32 tid = 0; tid < InitialEditPatch.MaxTriangleID(); ++tid)
44   Записывает в InitialTriNormals[tid] значение InitialEditPatch.GetTriNormal(tid)
48 Объявляет — FExtrudeMesh Extruder(&EditPatch);
49 Записывает в Extruder.DefaultExtrudeDistance значение 0.01
50 Вызывает Extruder.Apply()
53 Вызывает ExtrudeToInitialVerts.Reset()
54 Вызывает EditVertices.Reset()
55 Объявляет — FMeshVertexSelection Vertices(&EditPatch);
56 Перебор — for (const FExtrudeMesh::FExtrusionInfo& Extrusion : Extruder.Extrusions)
58   Вызывает Vertices.SelectTriangleVertices(Extrusion.OffsetTriangles)
60   Перебор — for (TPair<int32, int32> pair : Extrusion.InitialToOffsetMapV)
62     Вызывает ExtrudeToInitialVerts.Add(pair.Value, pair.Key)
65 Записывает в EditVertices значение Vertices.AsArray()
68 Вызывает InitialPositions.Reset()
69 Вызывает InitialNormals.Reset()
70 Перебор — for (int32 vid : EditVertices)
72   Вызывает InitialPositions.Add(EditPatch.GetVertex(vid))
73   Вызывает InitialNormals.Add((FVector3d)EditPatch.GetVertexNormal(vid))
76 Если (bDeleteExtrudeBaseFaces)
78   Объявляет — FDynamicMeshEditor Editor(&EditPatch);
79   Перебор — for (const FExtrudeMesh::FExtrusionInfo& Extrusion : Extruder.Extrusions)
81     Вызывает Editor.RemoveTriangles(Extrusion.InitialTriangles, false)
85 Записывает в InputDirection значение TransformedOffsetDirection
88 Вызывает UpdatePreview(&EditPatch)
```

<a id="sym-671590"></a>

## UPolyEditPreviewMesh::InitializeExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 91 · function

```
void UPolyEditPreviewMesh::InitializeExtrudeType(FDynamicMesh3 && BaseMesh,const FVector3d & TransformedOffsetDirection,const FTransform3d * MeshTransformIn,bool bDeleteExtrudeBaseFaces)
```

AST · строки 91–156

```
96 Записывает в InitialEditPatch значение MoveTemp(BaseMesh)
99 Записывает в bHaveMeshTransform значение (MeshTransformIn != nullptr)
100 Если (bHaveMeshTransform)
102   Записывает в MeshTransform значение *MeshTransformIn
103   Вызывает MeshTransforms::ApplyTransform(InitialEditPatch, MeshTransform, true)
107 Вызывает InitialTriNormals.SetNum(InitialEditPatch.MaxTriangleID())
108 Перебор — for ( int32 tid : InitialEditPatch.TriangleIndicesItr() )
110   Записывает в InitialTriNormals[tid] значение InitialEditPatch.GetTriNormal(tid)
114 Объявляет — FDynamicMesh3 EditPatch(InitialEditPatch);
115 Объявляет — FExtrudeMesh Extruder(&EditPatch);
116 Записывает в Extruder.DefaultExtrudeDistance значение 0.01
117 Вызывает Extruder.Apply()
120 Вызывает ExtrudeToInitialVerts.Reset()
121 Вызывает EditVertices.Reset()
122 Объявляет — FMeshVertexSelection Vertices(&EditPatch);
123 Перебор — for (const FExtrudeMesh::FExtrusionInfo& Extrusion : Extruder.Extrusions)
125   Вызывает Vertices.SelectTriangleVertices(Extrusion.OffsetTriangles)
127   Перебор — for (TPair<int32,int32> pair : Extrusion.InitialToOffsetMapV)
129     Вызывает ExtrudeToInitialVerts.Add(pair.Value, pair.Key)
132 Записывает в EditVertices значение Vertices.AsArray()
135 Вызывает InitialPositions.Reset()
136 Вызывает InitialNormals.Reset()
137 Перебор — for (int32 vid : EditVertices)
139   Вызывает InitialPositions.Add(EditPatch.GetVertex(vid))
140   Вызывает InitialNormals.Add((FVector3d)EditPatch.GetVertexNormal(vid))
143 Если (bDeleteExtrudeBaseFaces)
145   Объявляет — FDynamicMeshEditor Editor(&EditPatch);
146   Перебор — for (const FExtrudeMesh::FExtrusionInfo& Extrusion : Extruder.Extrusions)
148     Вызывает Editor.RemoveTriangles(Extrusion.InitialTriangles, false)
152 Записывает в InputDirection значение TransformedOffsetDirection
155 Вызывает UpdatePreview(&EditPatch)
```

<a id="sym-671591"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 161 · function

```
void UPolyEditPreviewMesh::UpdateExtrudeType(double NewOffset,bool bUseNormalDirection)
```

AST · строки 161–174

```
163 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { int32 NumVertices = EditVertices.Num(); for (int32 k = 0; k < NumVertices; ++k) { int vid = EditVertices[k]; FVector3d InitialPos = InitialPositions[k]; FVector3d NewPos = InitialPos + NewOffset * (bUseNormalDirection ? InitialNormals[k] : InputDirection); Mesh.SetVertex(vid, NewPos); } })
```

<a id="sym-671592"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType::__anon17d236f10102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 164 · function

```
UPolyEditPreviewMesh::UpdateExtrudeType::__anon17d236f10102(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 164–173

```
163 Захват лямбды — [&]
165 Объявляет — int32 NumVertices = EditVertices.Num();
166 Цикл — for (int32 k = 0; k < NumVertices; ++k)
168   Объявляет — int vid = EditVertices[k];
169   Объявляет — FVector3d InitialPos = InitialPositions[k];
170   Объявляет — FVector3d NewPos = InitialPos + NewOffset * (bUseNormalDirection ? InitialNormals[k] : InputDirection);
171   Вызывает Mesh.SetVertex(vid, NewPos)
```

<a id="sym-671593"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 178 · function

```
void UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg(double NewOffset)
```

AST · строки 178–204

```
180 Вызывает EditMesh([&](FDynamicMesh3& Mesh) { int32 NumVertices = EditVertices.Num(); TArray<FVector3d> NewPositions; NewPositions.SetNum(NumVertices); for (int32 k = 0; k < NumVertices; ++k) { int vid = EditVertices[k]; FVector3d InitialPos = InitialPositions[k]; FVector3d AccumV = FVector3d::Zero(); int32 Count = 0; int32 InitialVID = ExtrudeToInitialVerts[vid]; InitialEditPatch.EnumerateVertexTriangles(InitialVID, [&](int32 InitialTID) { AccumV += (InitialPos + NewOffset * InitialTriNormals[InitialTID]); Count++; }); NewPositions[k] = (Count == 0) ? InitialPos : (AccumV / (double)Count); } for (int32 k = 0; k < NumVertices; ++k) { Mesh.SetVertex(EditVertices[k], NewPositions[k]); } })
```

<a id="sym-671594"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg::__anon17d236f10202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 181 · function

```
UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg::__anon17d236f10202(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 181–203

```
180 Захват лямбды — [&]
182 Объявляет — int32 NumVertices = EditVertices.Num();
183 Объявляет — TArray<FVector3d> NewPositions;
184 Вызывает NewPositions.SetNum(NumVertices)
185 Цикл — for (int32 k = 0; k < NumVertices; ++k)
187   Объявляет — int vid = EditVertices[k];
188   Объявляет — FVector3d InitialPos = InitialPositions[k];
189   Объявляет — FVector3d AccumV = FVector3d::Zero();
190   Объявляет — int32 Count = 0;
191   Объявляет — int32 InitialVID = ExtrudeToInitialVerts[vid];
192   Вызывает InitialEditPatch.EnumerateVertexTriangles(InitialVID, [&](int32 InitialTID) { AccumV += (InitialPos + NewOffset * InitialTriNormals[InitialTID]); Count++; })
197   Записывает в NewPositions[k] значение (Count == 0) ? InitialPos : (AccumV / (double)Count)
199 Цикл — for (int32 k = 0; k < NumVertices; ++k)
201   Вызывает Mesh.SetVertex(EditVertices[k], NewPositions[k])
```

<a id="sym-671595"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg::__anon17d236f10202::__anon17d236f10302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 193 · function

```
UPolyEditPreviewMesh::UpdateExtrudeType_FaceNormalAvg::__anon17d236f10202::__anon17d236f10302(int32 InitialTID)
```

Лямбда AST · строки 193–196

```
192 Захват лямбды — [&]
194 Обновляет AccumV операцией += с (InitialPos + NewOffset * InitialTriNormals[InitialTID])
195 Операция — Count++
```

<a id="sym-671596"></a>

## UPolyEditPreviewMesh::UpdateExtrudeType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 208 · function

```
void UPolyEditPreviewMesh::UpdateExtrudeType(TFunctionRef<void (FDynamicMesh3 &)> UpdateMeshFunc,bool bFullRecalculate)
```

AST · строки 208–220

```
210 Если (bFullRecalculate)
212   Объявляет — FDynamicMesh3 TempMesh(InitialEditPatch);
213   Вызывает UpdateMeshFunc(TempMesh)
214   Вызывает ReplaceMesh(MoveTemp(TempMesh))
216 Иначе
218   Вызывает EditMesh(UpdateMeshFunc)
```

<a id="sym-671597"></a>

## UPolyEditPreviewMesh::MakeExtrudeTypeHitTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 223 · function

```
void UPolyEditPreviewMesh::MakeExtrudeTypeHitTargetMesh(FDynamicMesh3 & TargetMesh,bool bUseNormalDirection)
```

AST · строки 223–237

```
225 Объявляет — FVector3d ExtrudeDirection = InputDirection;
226 Объявляет — double Length = 99999.0;
228 Записывает в TargetMesh значение InitialEditPatch
229 Вызывает MeshTransforms::Translate(TargetMesh, -Length * ExtrudeDirection)
231 Объявляет — FExtrudeMesh Extruder(&TargetMesh);
232 Записывает в Extruder.ExtrudedPositionFunc значение [&](const FVector3d& Position, const FVector3f& Normal, int VertexID) { return Position + 2.0 * Length * (bUseNormalDirection ? (FVector3d)Normal : ExtrudeDirection); }
236 Вызывает Extruder.Apply()
```

<a id="sym-671598"></a>

## UPolyEditPreviewMesh::MakeExtrudeTypeHitTargetMesh::__anon17d236f10402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 233 · function

```
UPolyEditPreviewMesh::MakeExtrudeTypeHitTargetMesh::__anon17d236f10402(const FVector3d& Position, const FVector3f& Normal, int VertexID)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [&]
234 Возвращает Position + 2.0 * Length * (bUseNormalDirection ? (FVector3d)Normal : ExtrudeDirection)
```

<a id="sym-671599"></a>

## UPolyEditPreviewMesh::InitializeInsetType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 241 · function

```
void UPolyEditPreviewMesh::InitializeInsetType(const FDynamicMesh3 * SourceMesh,const TArray<int32> & Triangles,const FTransform3d * MeshTransformIn)
```

AST · строки 241–263

```
245 Записывает в ActiveSubmesh значение MakeUnique<FDynamicSubmesh3>(SourceMesh, Triangles, (int32)EMeshComponents::FaceGroups, true)
246 Объявляет — FDynamicMesh3& EditPatch = ActiveSubmesh->GetSubmesh();
248 Вызывает check(EditPatch.IsCompact())
251 Записывает в bHaveMeshTransform значение (MeshTransformIn != nullptr)
252 Если (bHaveMeshTransform)
254   Записывает в MeshTransform значение *MeshTransformIn
255   Вызывает MeshTransforms::ApplyTransform(EditPatch, MeshTransform, true)
259 Записывает в InitialEditPatch значение EditPatch
262 Вызывает UpdatePreview(&EditPatch)
```

<a id="sym-671600"></a>

## UPolyEditPreviewMesh::UpdateInsetType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 266 · function

```
void UPolyEditPreviewMesh::UpdateInsetType(double NewOffset,bool bReproject,double Softness,double AreaScaleT,bool bBoundaryOnly)
```

AST · строки 266–284

```
268 Объявляет — FDynamicMesh3 EditPatch(InitialEditPatch);
269 Объявляет — FInsetMeshRegion Inset(&EditPatch);
270 Перебор — for (int32 tid : EditPatch.TriangleIndicesItr())
272   Вызывает Inset.Triangles.Add(tid)
274 Записывает в Inset.InsetDistance значение NewOffset
275 Записывает в Inset.bReproject значение bReproject
276 Записывает в Inset.Softness значение Softness
277 Записывает в Inset.AreaCorrection значение AreaScaleT
278 Записывает в Inset.bSolveRegionInteriors значение !bBoundaryOnly
279 Вызывает Inset.Apply()
281 Вызывает FMeshNormals::QuickRecomputeOverlayNormals(EditPatch)
283 Вызывает UpdatePreview(&EditPatch)
```

<a id="sym-671601"></a>

## UPolyEditPreviewMesh::MakeInsetTypeTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 287 · function

```
void UPolyEditPreviewMesh::MakeInsetTypeTargetMesh(FDynamicMesh3 & TargetMesh)
```

AST · строки 287–291

```
289 Записывает в TargetMesh значение InitialEditPatch
290 Вызывает MeshTransforms::ApplyTransform(TargetMesh, GetTransform())
```

<a id="sym-671602"></a>

## UPolyEditPreviewMesh::InitializeStaticType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 297 · function

```
void UPolyEditPreviewMesh::InitializeStaticType(const FDynamicMesh3 * SourceMesh,const TArray<int32> & Triangles,const FTransform3d * MeshTransformIn)
```

AST · строки 297–319

```
301 Записывает в ActiveSubmesh значение MakeUnique<FDynamicSubmesh3>(SourceMesh, Triangles, (int32)EMeshComponents::FaceGroups, true)
302 Объявляет — FDynamicMesh3& EditPatch = ActiveSubmesh->GetSubmesh();
304 Вызывает check(EditPatch.IsCompact())
307 Записывает в bHaveMeshTransform значение (MeshTransformIn != nullptr)
308 Если (bHaveMeshTransform)
310   Записывает в MeshTransform значение *MeshTransformIn
311   Вызывает MeshTransforms::ApplyTransform(EditPatch, MeshTransform, true)
315 Записывает в InitialEditPatch значение EditPatch
318 Вызывает UpdatePreview(&EditPatch)
```

<a id="sym-671603"></a>

## UPolyEditPreviewMesh::UpdateStaticType

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 322 · function

```
void UPolyEditPreviewMesh::UpdateStaticType(TFunctionRef<void (FDynamicMesh3 &)> UpdateMeshFunc,bool bFullRecalculate)
```

AST · строки 322–334

```
324 Если (bFullRecalculate)
326   Объявляет — FDynamicMesh3 TempMesh(InitialEditPatch);
327   Вызывает UpdateMeshFunc(TempMesh)
328   Вызывает ReplaceMesh(MoveTemp(TempMesh))
330 Иначе
332   Вызывает EditMesh(UpdateMeshFunc)
```

<a id="sym-671604"></a>

## UPolyEditPreviewMesh::MakeStaticTypeTargetMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PolyEditPreviewMesh.cpp, строка 336 · function

```
void UPolyEditPreviewMesh::MakeStaticTypeTargetMesh(FDynamicMesh3 & TargetMesh)
```

Выполняет присваивание TargetMesh из InitialEditPatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в TargetMesh значение InitialEditPatch
```

<a id="sym-671605"></a>

## UPreviewGeometry::~UPreviewGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 15 · function

```
UPreviewGeometry::~UPreviewGeometry()
```

AST · строки 15–18

```
17 Вызывает ensureMsgf(ParentActor == nullptr, TEXT("You must explicitly Disconnect() UPreviewGeometry before it is GCd"))
```

<a id="sym-671606"></a>

## UPreviewGeometry::CreateInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 20 · function

```
void UPreviewGeometry::CreateInWorld(UWorld * World,const FTransform & WithTransform)
```

AST · строки 20–36

```
22 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
23 Объявляет — FActorSpawnParameters SpawnInfo;
24 Записывает в ParentActor значение World->SpawnActor<APreviewGeometryActor>(FVector::ZeroVector, Rotation, SpawnInfo)
27 Объявляет — USphereComponent* SphereComponent = NewObject<USphereComponent>(ParentActor);
28 Вызывает ParentActor->SetRootComponent(SphereComponent)
29 Вызывает SphereComponent->InitSphereRadius(1.0f)
30 Вызывает SphereComponent->SetVisibility(false)
31 Вызывает SphereComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
33 Вызывает ParentActor->SetActorTransform(WithTransform)
35 Вызывает OnCreated()
```

<a id="sym-671607"></a>

## UPreviewGeometry::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 39 · function

```
void UPreviewGeometry::Disconnect()
```

AST · строки 39–48

```
41 Вызывает OnDisconnected()
43 Если (ParentActor != nullptr)
45   Вызывает ParentActor->Destroy()
46   Записывает в ParentActor значение nullptr
```

<a id="sym-671608"></a>

## UPreviewGeometry::GetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 52 · function

```
FTransform UPreviewGeometry::GetTransform() const
```

AST · строки 52–59

```
54 Если (ParentActor != nullptr)
56   Возвращает ParentActor->GetTransform()
58 Возвращает FTransform()
```

<a id="sym-671609"></a>

## UPreviewGeometry::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 61 · function

```
void UPreviewGeometry::SetTransform(const FTransform & UseTransform)
```

AST · строки 61–67

```
63 Если (ParentActor != nullptr)
65   Вызывает ParentActor->SetActorTransform(UseTransform)
```

<a id="sym-671610"></a>

## UPreviewGeometry::SetAllVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 70 · function

```
void UPreviewGeometry::SetAllVisible(bool bVisible)
```

AST · строки 70–93

```
72 Перебор — for (TPair<FString, TObjectPtr<UTriangleSetComponent>> Entry : TriangleSets)
74   Если (Entry.Value)
76     Вызывает Entry.Value->SetVisibility(bVisible)
79 Перебор — for (TPair<FString, TObjectPtr<ULineSetComponent>> Entry : LineSets)
81   Если (Entry.Value)
83     Вызывает Entry.Value->SetVisibility(bVisible)
86 Перебор — for (TPair<FString, TObjectPtr<UPointSetComponent>> Entry : PointSets)
88   Если (Entry.Value)
90     Вызывает Entry.Value->SetVisibility(bVisible)
```

<a id="sym-671611"></a>

## UPreviewGeometry::AddTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 96 · function

```
UTriangleSetComponent * UPreviewGeometry::AddTriangleSet(const FString & SetIdentifier)
```

AST · строки 96–115

```
98 Если (!ParentActor)
100   Возвращает nullptr
103 Если (TriangleSets.Contains(SetIdentifier))
105   Вызывает check(false)
106   Возвращает nullptr
109 Объявляет — UTriangleSetComponent* TriangleSet = NewObject<UTriangleSetComponent>(ParentActor);
110 Вызывает TriangleSet->SetupAttachment(ParentActor->GetRootComponent())
111 Вызывает TriangleSet->RegisterComponent()
113 Вызывает TriangleSets.Add(SetIdentifier, TriangleSet)
114 Возвращает TriangleSet
```

<a id="sym-671612"></a>

## UPreviewGeometry::FindTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 118 · function

```
UTriangleSetComponent * UPreviewGeometry::FindTriangleSet(const FString & TriangleSetIdentifier)
```

AST · строки 118–126

```
120 Объявляет — TObjectPtr<UTriangleSetComponent>* Found = TriangleSets.Find(TriangleSetIdentifier);
121 Если (Found != nullptr)
123   Возвращает *Found
125 Возвращает nullptr
```

<a id="sym-671613"></a>

## UPreviewGeometry::CreateOrUpdateTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 130 · function

```
UTriangleSetComponent * UPreviewGeometry::CreateOrUpdateTriangleSet(const FString & TriangleSetIdentifier,int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableTriangle> & TrianglesOut)> TriangleGenFunc,int32 TrianglesPerIndexHint)
```

AST · строки 130–148

```
134 Объявляет — UTriangleSetComponent* TriangleSet = FindTriangleSet(TriangleSetIdentifier);
135 Если (TriangleSet == nullptr)
137   Записывает в TriangleSet значение AddTriangleSet(TriangleSetIdentifier)
138   Если (TriangleSet == nullptr)
140     Вызывает check(false)
141     Возвращает nullptr
145 Вызывает TriangleSet->Clear()
146 Вызывает TriangleSet->AddTriangles(NumIndices, TriangleGenFunc, TrianglesPerIndexHint)
147 Возвращает TriangleSet
```

<a id="sym-671614"></a>

## UPreviewGeometry::AddLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 151 · function

```
ULineSetComponent * UPreviewGeometry::AddLineSet(const FString & SetIdentifier)
```

AST · строки 151–177

```
153 Если (!ParentActor)
155   Возвращает nullptr
158 Если (LineSets.Contains(SetIdentifier))
160   Вызывает check(false)
161   Возвращает nullptr
164 Объявляет — ULineSetComponent* LineSet = NewObject<ULineSetComponent>(ParentActor);
165 Вызывает LineSet->SetupAttachment(ParentActor->GetRootComponent())
167 Объявляет — UMaterialInterface* LineMaterial = ToolSetupUtil::GetDefaultLineComponentMaterial(nullptr);
168 Если (LineMaterial != nullptr)
170   Вызывает LineSet->SetLineMaterial(LineMaterial)
173 Вызывает LineSet->RegisterComponent()
175 Вызывает LineSets.Add(SetIdentifier, LineSet)
176 Возвращает LineSet
```

<a id="sym-671615"></a>

## UPreviewGeometry::FindLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 180 · function

```
ULineSetComponent * UPreviewGeometry::FindLineSet(const FString & LineSetIdentifier)
```

AST · строки 180–188

```
182 Объявляет — TObjectPtr<ULineSetComponent>* Found = LineSets.Find(LineSetIdentifier);
183 Если (Found != nullptr)
185   Возвращает *Found
187 Возвращает nullptr
```

<a id="sym-671616"></a>

## UPreviewGeometry::RemoveLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 190 · function

```
bool UPreviewGeometry::RemoveLineSet(const FString & LineSetIdentifier,bool bDestroy)
```

AST · строки 190–206

```
192 Объявляет — TObjectPtr<ULineSetComponent>* Found = LineSets.Find(LineSetIdentifier);
193 Если (Found != nullptr)
195   Объявляет — ULineSetComponent* LineSet = *Found;
196   Вызывает LineSets.Remove(LineSetIdentifier)
197   Если (bDestroy && LineSet)
199     Вызывает LineSet->UnregisterComponent()
200     Вызывает LineSet->DestroyComponent()
201     Записывает в LineSet значение nullptr
203   Возвращает true
205 Возвращает false
```

<a id="sym-671617"></a>

## UPreviewGeometry::RemoveAllLineSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 210 · function

```
void UPreviewGeometry::RemoveAllLineSets(bool bDestroy)
```

AST · строки 210–224

```
212 Если (bDestroy)
214   Перебор — for (TPair<FString, TObjectPtr<ULineSetComponent>> Entry : LineSets)
216     Если (Entry.Value)
218       Вызывает Entry.Value->UnregisterComponent()
219       Вызывает Entry.Value->DestroyComponent()
223 Вызывает LineSets.Reset()
```

<a id="sym-671618"></a>

## UPreviewGeometry::RemoveTriangleSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 227 · function

```
bool UPreviewGeometry::RemoveTriangleSet(const FString & TriangleSetIdentifier,bool bDestroy)
```

AST · строки 227–244

```
229 Объявляет — TObjectPtr<UTriangleSetComponent>* Found = TriangleSets.Find(TriangleSetIdentifier);
230 Если (Found != nullptr)
232   Объявляет — UTriangleSetComponent* TriangleSet = *Found;
234   Вызывает TriangleSets.Remove(TriangleSetIdentifier)
235   Если (bDestroy && TriangleSet)
237     Вызывает TriangleSet->UnregisterComponent()
238     Вызывает TriangleSet->DestroyComponent()
239     Записывает в TriangleSet значение nullptr
241   Возвращает true
243 Возвращает false
```

<a id="sym-671619"></a>

## UPreviewGeometry::RemoveAllTriangleSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 248 · function

```
void UPreviewGeometry::RemoveAllTriangleSets(bool bDestroy)
```

AST · строки 248–262

```
250 Если (bDestroy)
252   Перебор — for (TPair<FString, TObjectPtr<UTriangleSetComponent>> Entry : TriangleSets)
254     Если (Entry.Value)
256       Вызывает Entry.Value->UnregisterComponent()
257       Вызывает Entry.Value->DestroyComponent()
261 Вызывает TriangleSets.Reset()
```

<a id="sym-671620"></a>

## UPreviewGeometry::SetLineSetVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 266 · function

```
bool UPreviewGeometry::SetLineSetVisibility(const FString & LineSetIdentifier,bool bVisible)
```

AST · строки 266–275

```
268 Объявляет — TObjectPtr<ULineSetComponent>* Found = LineSets.Find(LineSetIdentifier);
269 Если (Found != nullptr)
271   Вызывает (*Found)->SetVisibility(bVisible)
272   Возвращает true
274 Возвращает false
```

<a id="sym-671621"></a>

## UPreviewGeometry::SetLineSetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 278 · function

```
bool UPreviewGeometry::SetLineSetMaterial(const FString & LineSetIdentifier,UMaterialInterface * NewMaterial)
```

AST · строки 278–287

```
280 Объявляет — TObjectPtr<ULineSetComponent>* Found = LineSets.Find(LineSetIdentifier);
281 Если (Found != nullptr)
283   Вызывает (*Found)->SetLineMaterial(NewMaterial)
284   Возвращает true
286 Возвращает false
```

<a id="sym-671622"></a>

## UPreviewGeometry::SetAllLineSetsMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 290 · function

```
void UPreviewGeometry::SetAllLineSetsMaterial(UMaterialInterface * Material)
```

AST · строки 290–299

```
292 Перебор — for (TPair<FString, TObjectPtr<ULineSetComponent>> Entry : LineSets)
294   Если (Entry.Value)
296     Вызывает Entry.Value->SetLineMaterial(Material)
```

<a id="sym-671623"></a>

## UPreviewGeometry::CreateOrUpdateLineSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 303 · function

```
ULineSetComponent * UPreviewGeometry::CreateOrUpdateLineSet(const FString & LineSetIdentifier,int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableLine> & LinesOut)> LineGenFunc,int32 LinesPerIndexHint)
```

AST · строки 303–321

```
307 Объявляет — ULineSetComponent* LineSet = FindLineSet(LineSetIdentifier);
308 Если (LineSet == nullptr)
310   Записывает в LineSet значение AddLineSet(LineSetIdentifier)
311   Если (LineSet == nullptr)
313     Вызывает check(false)
314     Возвращает nullptr
318 Вызывает LineSet->Clear()
319 Вызывает LineSet->AddLines(NumIndices, LineGenFunc, LinesPerIndexHint)
320 Возвращает LineSet
```

<a id="sym-671624"></a>

## UPreviewGeometry::AddPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 324 · function

```
UPointSetComponent * UPreviewGeometry::AddPointSet(const FString & SetIdentifier)
```

AST · строки 324–350

```
326 Если (!ParentActor)
328   Возвращает nullptr
331 Если (PointSets.Contains(SetIdentifier))
333   Вызывает check(false)
334   Возвращает nullptr
337 Объявляет — UPointSetComponent* PointSet = NewObject<UPointSetComponent>(ParentActor);
338 Вызывает PointSet->SetupAttachment(ParentActor->GetRootComponent())
340 Объявляет — UMaterialInterface* PointMaterial = ToolSetupUtil::GetDefaultPointComponentMaterial(nullptr);
341 Если (PointMaterial != nullptr)
343   Вызывает PointSet->SetPointMaterial(PointMaterial)
346 Вызывает PointSet->RegisterComponent()
348 Вызывает PointSets.Add(SetIdentifier, PointSet)
349 Возвращает PointSet
```

<a id="sym-671625"></a>

## UPreviewGeometry::FindPointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 352 · function

```
UPointSetComponent * UPreviewGeometry::FindPointSet(const FString & PointSetIdentifier)
```

AST · строки 352–360

```
354 Объявляет — TObjectPtr<UPointSetComponent>* Found = PointSets.Find(PointSetIdentifier);
355 Если (Found != nullptr)
357   Возвращает *Found
359 Возвращает nullptr
```

<a id="sym-671626"></a>

## UPreviewGeometry::CreateOrUpdatePointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 362 · function

```
void UPreviewGeometry::CreateOrUpdatePointSet(const FString & PointSetIdentifier,int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderablePoint> & PointsOut)> PointGenFunc,int32 PointsPerIndexHint)
```

AST · строки 362–379

```
366 Объявляет — UPointSetComponent* PointSet = FindPointSet(PointSetIdentifier);
367 Если (PointSet == nullptr)
369   Записывает в PointSet значение AddPointSet(PointSetIdentifier)
370   Если (PointSet == nullptr)
372     Вызывает check(false)
373     Завершает вызов без значения
377 Вызывает PointSet->Clear()
378 Вызывает PointSet->AddPoints(NumIndices, PointGenFunc, PointsPerIndexHint)
```

<a id="sym-671627"></a>

## UPreviewGeometry::RemovePointSet

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 381 · function

```
bool UPreviewGeometry::RemovePointSet(const FString & PointSetIdentifier,bool bDestroy)
```

AST · строки 381–397

```
383 Объявляет — TObjectPtr<UPointSetComponent>* Found = PointSets.Find(PointSetIdentifier);
384 Если (Found != nullptr)
386   Объявляет — UPointSetComponent* PointSet = *Found;
387   Вызывает PointSets.Remove(PointSetIdentifier)
388   Если (bDestroy && PointSet)
390     Вызывает PointSet->UnregisterComponent()
391     Вызывает PointSet->DestroyComponent()
392     Записывает в PointSet значение nullptr
394   Возвращает true
396 Возвращает false
```

<a id="sym-671628"></a>

## UPreviewGeometry::RemoveAllPointSets

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 399 · function

```
void UPreviewGeometry::RemoveAllPointSets(bool bDestroy)
```

AST · строки 399–413

```
401 Если (bDestroy)
403   Перебор — for (TPair<FString, TObjectPtr<UPointSetComponent>> Entry : PointSets)
405     Если (Entry.Value)
407       Вызывает Entry.Value->UnregisterComponent()
408       Вызывает Entry.Value->DestroyComponent()
412 Вызывает PointSets.Reset()
```

<a id="sym-671629"></a>

## UPreviewGeometry::SetPointSetVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 415 · function

```
bool UPreviewGeometry::SetPointSetVisibility(const FString & PointSetIdentifier,bool bVisible)
```

AST · строки 415–424

```
417 Объявляет — TObjectPtr<UPointSetComponent>* Found = PointSets.Find(PointSetIdentifier);
418 Если (Found != nullptr)
420   Вызывает (*Found)->SetVisibility(bVisible)
421   Возвращает true
423 Возвращает false
```

<a id="sym-671630"></a>

## UPreviewGeometry::SetPointSetMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 426 · function

```
bool UPreviewGeometry::SetPointSetMaterial(const FString & PointSetIdentifier,UMaterialInterface * NewMaterial)
```

AST · строки 426–435

```
428 Объявляет — TObjectPtr<UPointSetComponent>* Found = PointSets.Find(PointSetIdentifier);
429 Если (Found != nullptr)
431   Вызывает (*Found)->SetPointMaterial(NewMaterial)
432   Возвращает true
434 Возвращает false
```

<a id="sym-671631"></a>

## UPreviewGeometry::SetAllPointSetsMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/PreviewGeometryActor.cpp, строка 437 · function

```
void UPreviewGeometry::SetAllPointSetsMaterial(UMaterialInterface * Material)
```

AST · строки 437–446

```
439 Перебор — for (TPair<FString, TObjectPtr<UPointSetComponent>> Entry : PointSets)
441   Если (Entry.Value)
443     Вызывает Entry.Value->SetPointMaterial(Material)
```

<a id="sym-671632"></a>

## FTriangleSetMeshBatchData::FTriangleSetMeshBatchData

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 20 · function

```
FTriangleSetMeshBatchData::FTriangleSetMeshBatchData()
```

AST · строки 20–22

```
21 Инициализирует — : MaterialProxy(nullptr)
22 Пустое тело функции.
```

<a id="sym-671633"></a>

## FTriangleSetSceneProxy::FTriangleSetSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 36 · function

```
FTriangleSetSceneProxy::FTriangleSetSceneProxy(UTriangleSetComponent * Component)
```

AST · строки 36–118

```
37 Инициализирует — : FPrimitiveSceneProxy(Component), MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())), VertexFactory(GetScene().GetFeatureLevel(), "FTriangleSetSceneProxy")
41 Объявляет — const int32 NumTriangleVertices = Algo::Accumulate(Component->TrianglesByMaterial, 0, [](int32 Acc, const TSparseArray<FRenderableTriangle>& Tris) { return Acc + Tris.Num() * 3; });
42 Объявляет — const int32 NumTriangleIndices = NumTriangleVertices;
44 Объявляет — const int32 NumTextureCoordinates = 1;
46 Вызывает VertexBuffers.PositionVertexBuffer.Init(NumTriangleVertices)
47 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(NumTriangleVertices, NumTextureCoordinates)
48 Вызывает VertexBuffers.ColorVertexBuffer.Init(NumTriangleVertices)
49 Вызывает IndexBuffer.Indices.SetNumUninitialized(NumTriangleIndices)
51 Объявляет — int32 VertexBufferIndex = 0;
52 Объявляет — int32 IndexBufferIndex = 0;
55 Перебор — for (TPair<UMaterialInterface*, int32> MaterialAndMaterialIndex : Component->MaterialToIndex)
57   Объявляет — UMaterialInterface* Material = MaterialAndMaterialIndex.Get<0>();
58   Если (Material == nullptr)
60     Переходит к следующей итерации — continue;
63   Объявляет — const int32 MaterialIndex = MaterialAndMaterialIndex.Get<1>();
64   Объявляет — const TSparseArray<FRenderableTriangle>& MaterialTriangles = Component->TrianglesByMaterial[MaterialIndex];
66   Вызывает MeshBatchDatas.Emplace()
67   Объявляет — FTriangleSetMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
68   Записывает в MeshBatchData.MinVertexIndex значение VertexBufferIndex
69   Записывает в MeshBatchData.MaxVertexIndex значение VertexBufferIndex + MaterialTriangles.Num() * 3 - 1
70   Записывает в MeshBatchData.StartIndex значение IndexBufferIndex
71   Записывает в MeshBatchData.NumPrimitives значение MaterialTriangles.Num()
72   Записывает в MeshBatchData.MaterialProxy значение Material->GetRenderProxy()
74   Перебор — for (const FRenderableTriangle& Triangle : MaterialTriangles)
76     Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) значение (FVector3f)Triangle.Vertex0.Position
77     Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) значение (FVector3f)Triangle.Vertex1.Position
78     Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) значение (FVector3f)Triangle.Vertex2.Position
80     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f(1, 0, 0), FVector3f(0, 1, 0), (FVector3f)Triangle.Vertex0.Normal)
81     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f(1, 0, 0), FVector3f(0, 1, 0), (FVector3f)Triangle.Vertex1.Normal)
82     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f(1, 0, 0), FVector3f(0, 1, 0), (FVector3f)Triangle.Vertex2.Normal)
84     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, FVector2f(Triangle.Vertex0.UV))
85     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, FVector2f(Triangle.Vertex1.UV))
86     Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, FVector2f(Triangle.Vertex2.UV))
88     Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) значение Triangle.Vertex0.Color
89     Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) значение Triangle.Vertex1.Color
90     Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) значение Triangle.Vertex2.Color
92     Записывает в IndexBuffer.Indices[IndexBufferIndex + 0] значение VertexBufferIndex + 0
93     Записывает в IndexBuffer.Indices[IndexBufferIndex + 1] значение VertexBufferIndex + 1
94     Записывает в IndexBuffer.Indices[IndexBufferIndex + 2] значение VertexBufferIndex + 2
96     Обновляет VertexBufferIndex операцией += с 3
97     Обновляет IndexBufferIndex операцией += с 3
101 Вызывает ENQUEUE_RENDER_COMMAND(LineSetVertexBuffersInit)( [this](FRHICommandListImmediate& RHICmdList) { VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList); VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList); VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList); FLocalVertexFactory::FDataType Data; VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data); VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data); VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data); VertexFactory.SetData(RHICmdList, Data); VertexFactory.InitResource(RHICmdList); IndexBuffer.InitResource(RHICmdList); })
```

<a id="sym-671634"></a>

## FTriangleSetSceneProxy::FTriangleSetSceneProxy::__anon0497020d0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 41 · function

```
FTriangleSetSceneProxy::FTriangleSetSceneProxy::__anon0497020d0102(int32 Acc, const TSparseArray<FRenderableTriangle>& Tris)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает Acc + Tris.Num() * 3
```

<a id="sym-671635"></a>

## FTriangleSetSceneProxy::FTriangleSetSceneProxy::__anon0497020d0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 103 · function

```
FTriangleSetSceneProxy::FTriangleSetSceneProxy::__anon0497020d0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 103–117

```
102 Захват лямбды — [this]
104 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
105 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
106 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
108 Объявляет — FLocalVertexFactory::FDataType Data;
109 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
110 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
111 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
112 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
113 Вызывает VertexFactory.SetData(RHICmdList, Data)
115 Вызывает VertexFactory.InitResource(RHICmdList)
116 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-671636"></a>

## FTriangleSetSceneProxy::~FTriangleSetSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 120 · function

```
FTriangleSetSceneProxy::~FTriangleSetSceneProxy()
```

AST · строки 120–127

```
122 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
123 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
124 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
125 Вызывает IndexBuffer.ReleaseResource()
126 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-671637"></a>

## FTriangleSetSceneProxy::GetDynamicMeshElements

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 129 · function

```
void FTriangleSetSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 129–163

```
132 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
134 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
136   Если (VisibilityMap & (1 << ViewIndex))
138     Перебор — for (const FTriangleSetMeshBatchData& MeshBatchData : MeshBatchDatas)
140       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
141       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
142       Записывает в BatchElement.IndexBuffer значение &IndexBuffer
143       Записывает в Mesh.bWireframe значение false
144       Записывает в Mesh.VertexFactory значение &VertexFactory
145       Записывает в Mesh.MaterialRenderProxy значение MeshBatchData.MaterialProxy
147       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
148       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
149       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
151       Записывает в BatchElement.FirstIndex значение MeshBatchData.StartIndex
152       Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumPrimitives
153       Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
154       Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
155       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
156       Записывает в Mesh.Type значение PT_TriangleList
157       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
158       Записывает в Mesh.bCanApplyViewModeOverrides значение false
159       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-671638"></a>

## FTriangleSetSceneProxy::GetViewRelevance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 165 · function

```
FPrimitiveViewRelevance FTriangleSetSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 165–178

```
167 Объявляет — FPrimitiveViewRelevance Result;
168 Записывает в Result.bDrawRelevance значение IsShown(View)
169 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
170 Записывает в Result.bDynamicRelevance значение true
171 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
172 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
173 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
174 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
175 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
176 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
177 Возвращает Result
```

<a id="sym-671639"></a>

## FTriangleSetSceneProxy::CanBeOccluded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 180 · function

```
bool FTriangleSetSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 180–183

```
182 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-671640"></a>

## FTriangleSetSceneProxy::GetMemoryFootprint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 185 · function

```
uint32 FTriangleSetSceneProxy::GetMemoryFootprint() const
```

AST · строки 185–185

```
185 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-671641"></a>

## FTriangleSetSceneProxy::GetAllocatedSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 187 · function

```
uint32 FTriangleSetSceneProxy::GetAllocatedSize() const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-671642"></a>

## FTriangleSetSceneProxy::GetTypeHash

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 189 · function

```
SIZE_T FTriangleSetSceneProxy::GetTypeHash() const
```

AST · строки 189–193

```
191 Объявляет — static SIZE_T UniquePointer;
192 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-671643"></a>

## UTriangleSetComponent::UTriangleSetComponent

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 204 · function

```
UTriangleSetComponent::UTriangleSetComponent()
```

AST · строки 204–212

```
206 Записывает в CastShadow значение false
207 Записывает в bSelectable значение false
208 Записывает в PrimaryComponentTick.bCanEverTick значение false
209 Записывает в bBoundsDirty значение true
211 Вызывает UPrimitiveComponent::SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-671644"></a>

## UTriangleSetComponent::FindOrAddMaterialIndex

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 214 · function

```
int32 UTriangleSetComponent::FindOrAddMaterialIndex(UMaterialInterface * Material)
```

AST · строки 214–226

```
216 Объявляет — const int32* MaterialIndexPtr = MaterialToIndex.Find(Material);
217 Если (MaterialIndexPtr == nullptr)
219   Объявляет — const int32 MaterialIndex = TrianglesByMaterial.Add(TSparseArray<FRenderableTriangle>());
220   Вызывает MaterialToIndex.Add(Material, MaterialIndex)
221   Вызывает SetMaterial(MaterialIndex, Material)
222   Возвращает MaterialIndex
225 Возвращает *MaterialIndexPtr
```

<a id="sym-671645"></a>

## UTriangleSetComponent::Clear

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 228 · function

```
void UTriangleSetComponent::Clear()
```

AST · строки 228–239

```
230 Вызывает Triangles.Reset()
231 Цикл — for (int32 Index = 0; Index < TrianglesByMaterial.Num(); Index++)
233   Вызывает SetMaterial(Index, nullptr)
235 Вызывает TrianglesByMaterial.Reset()
236 Вызывает MaterialToIndex.Reset()
237 Вызывает MarkRenderStateDirty()
238 Записывает в bBoundsDirty значение true
```

<a id="sym-671646"></a>

## UTriangleSetComponent::ReserveTriangles

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 241 · function

```
void UTriangleSetComponent::ReserveTriangles(const int32 MaxID)
```

Передаёт управление Triangles.Reserve с аргументами MaxID. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает Triangles.Reserve(MaxID)
```

<a id="sym-671647"></a>

## UTriangleSetComponent::AddTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 246 · function

```
int32 UTriangleSetComponent::AddTriangle(const FRenderableTriangle & OverlayTriangle)
```

AST · строки 246–250

```
248 Вызывает MarkRenderStateDirty()
249 Возвращает AddTriangleInternal(OverlayTriangle)
```

<a id="sym-671648"></a>

## UTriangleSetComponent::AddTriangleInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 252 · function

```
int32 UTriangleSetComponent::AddTriangleInternal(const FRenderableTriangle & Triangle)
```

AST · строки 252–260

```
254 Объявляет — const int32 MaterialIndex = FindOrAddMaterialIndex(Triangle.Material);
255 Объявляет — const int32 IndexByMaterial = TrianglesByMaterial[MaterialIndex].Add(Triangle);
256 Объявляет — const int32 ID = Triangles.Add(MakeTuple(MaterialIndex, IndexByMaterial));
257 Вызывает MarkRenderStateDirty()
258 Записывает в bBoundsDirty значение true
259 Возвращает ID
```

<a id="sym-671649"></a>

## UTriangleSetComponent::AddTriangles

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 262 · function

```
void UTriangleSetComponent::AddTriangles(int32 NumIndices,TFunctionRef<void (int32 Index,TArray<FRenderableTriangle> & TrianglesOut)> TriangleGenFunc,int32 TrianglesPerIndexHint,bool bDeferRenderStateDirty)
```

AST · строки 262–289

```
268 Объявляет — TArray<FRenderableTriangle> Temp;
269 Если (TrianglesPerIndexHint > 0)
271   Вызывает ReserveTriangles(Triangles.Num() + NumIndices*TrianglesPerIndexHint)
272   Вызывает Temp.Reserve(TrianglesPerIndexHint)
275 Цикл — for (int32 k = 0; k < NumIndices; ++k)
277   Вызывает Temp.Reset()
278   Вызывает TriangleGenFunc(k, Temp)
279   Перебор — for (const FRenderableTriangle& Triangle : Temp)
281     Вызывает AddTriangleInternal(Triangle)
285 Если (!bDeferRenderStateDirty)
287   Вызывает MarkRenderStateDirty()
```

<a id="sym-671650"></a>

## UTriangleSetComponent::InsertTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 291 · function

```
void UTriangleSetComponent::InsertTriangle(const int32 ID,const FRenderableTriangle & OverlayTriangle)
```

AST · строки 291–298

```
293 Объявляет — const int32 MaterialIndex = FindOrAddMaterialIndex(OverlayTriangle.Material);
294 Объявляет — const int32 IndexByMaterial = TrianglesByMaterial[MaterialIndex].Add(OverlayTriangle);
295 Вызывает Triangles.Insert(ID, MakeTuple(MaterialIndex, IndexByMaterial))
296 Вызывает MarkRenderStateDirty()
297 Записывает в bBoundsDirty значение true
```

<a id="sym-671651"></a>

## UTriangleSetComponent::RemoveTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 300 · function

```
void UTriangleSetComponent::RemoveTriangle(const int32 ID)
```

AST · строки 300–333

```
302 Объявляет — const TTuple<int32, int32> MaterialAndTriangleIndex = Triangles[ID];
303 Объявляет — const int32 MaterialIndex = MaterialAndTriangleIndex.Get<0>();
304 Объявляет — const int32 IndexByMaterial = MaterialAndTriangleIndex.Get<1>();
305 Объявляет — TSparseArray<FRenderableTriangle>& Container = TrianglesByMaterial[MaterialIndex];
306 Вызывает Container.RemoveAt(IndexByMaterial)
307 Если (Container.Num() == 0)
309   Вызывает TrianglesByMaterial.RemoveAt(MaterialIndex)
313   Объявляет — UMaterialInterface* MaterialToRemove = nullptr;
314   Перебор — for (TPair<UMaterialInterface*, int32> MaterialAndMaterialIndex : MaterialToIndex)
316     Если (MaterialAndMaterialIndex.Get<1>() == MaterialIndex)
318       Записывает в MaterialToRemove значение MaterialAndMaterialIndex.Get<0>()
319       Выходит из ближайшего цикла или switch — break;
322   Если (ensure(MaterialToRemove))
324     Объявляет — int32 NumRemoved = MaterialToIndex.Remove(MaterialToRemove);
325     Вызывает ensure(NumRemoved == 1)
328   Вызывает SetMaterial(MaterialIndex, nullptr)
330 Вызывает Triangles.RemoveAt(ID)
331 Вызывает MarkRenderStateDirty()
332 Записывает в bBoundsDirty значение true
```

<a id="sym-671652"></a>

## UTriangleSetComponent::AddTriangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 337 · function

```
int32 UTriangleSetComponent::AddTriangle(const FVector & A,const FVector & B,const FVector & C,const FVector & Normal,const FColor & Color,UMaterialInterface * Material)
```

AST · строки 337–347

```
339 Объявляет — FRenderableTriangle NewTriangle;
340 Записывает в NewTriangle.Material значение Material
342 Записывает в NewTriangle.Vertex0 значение { A, FVector2D(0,0), Normal, Color }
343 Записывает в NewTriangle.Vertex1 значение { B, FVector2D(1,0), Normal, Color }
344 Записывает в NewTriangle.Vertex2 значение { C, FVector2D(1,1), Normal, Color }
346 Возвращает AddTriangle(NewTriangle)
```

<a id="sym-671653"></a>

## UTriangleSetComponent::AddQuad

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 349 · function

```
UE::Geometry::FIndex2i UTriangleSetComponent::AddQuad(const FVector & A,const FVector & B,const FVector & C,const FVector & D,const FVector & Normal,const FColor & Color,UMaterialInterface * Material)
```

AST · строки 349–365

```
351 Объявляет — FRenderableTriangle NewTriangle0;
352 Записывает в NewTriangle0.Material значение Material
354 Записывает в NewTriangle0.Vertex0 значение { A, FVector2D(0,0), Normal, Color }
355 Записывает в NewTriangle0.Vertex1 значение { B, FVector2D(1,0), Normal, Color }
356 Записывает в NewTriangle0.Vertex2 значение { C, FVector2D(1,1), Normal, Color }
358 Объявляет — FRenderableTriangle NewTriangle1 = NewTriangle0;
359 Записывает в NewTriangle1.Vertex1 значение NewTriangle1.Vertex2
360 Записывает в NewTriangle1.Vertex2 значение { D, FVector2D(0,1), Normal, Color }
362 Объявляет — int32 Index0 = AddTriangle(NewTriangle0);
363 Объявляет — int32 Index1 = AddTriangle(NewTriangle1);
364 Возвращает UE::Geometry::FIndex2i(Index0, Index1)
```

<a id="sym-671654"></a>

## UTriangleSetComponent::IsTriangleValid

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 368 · function

```
bool UTriangleSetComponent::IsTriangleValid(const int32 ID) const
```

Возвращает результат Triangles.IsValidIndex с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает Triangles.IsValidIndex(ID)
```

<a id="sym-671655"></a>

## UTriangleSetComponent::SetAllTrianglesColor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 373 · function

```
void UTriangleSetComponent::SetAllTrianglesColor(const FColor & NewColor)
```

AST · строки 373–384

```
375 Перебор — for (TSparseArray<FRenderableTriangle>& TriangleArray : TrianglesByMaterial)
377   Перебор — for (FRenderableTriangle& Triangle : TriangleArray)
379     Записывает в Triangle.Vertex0.Color значение NewColor
380     Записывает в Triangle.Vertex1.Color значение NewColor
381     Записывает в Triangle.Vertex2.Color значение NewColor
```

<a id="sym-671656"></a>

## UTriangleSetComponent::SetAllTrianglesMaterial

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 386 · function

```
void UTriangleSetComponent::SetAllTrianglesMaterial(UMaterialInterface * Material)
```

AST · строки 386–407

```
388 Объявляет — int32 MaterialIndex = FindOrAddMaterialIndex(Material);
389 Цикл — for (TSparseArray<TTuple<int32, int32>>::TIterator It = Triangles.CreateIterator(); It; ++It)
391   Объявляет — const int32 OldMaterialIndex = It->Get<0>();
392   Если (OldMaterialIndex != MaterialIndex)
394     Объявляет — const int32 OldIndexByMaterial = It->Get<1>();
396     Объявляет — FRenderableTriangle Triangle = TrianglesByMaterial[OldMaterialIndex][OldIndexByMaterial];
397     Записывает в Triangle.Material значение Material
399     Объявляет — int32 TrianglesIndex = It.GetIndex();
400     Вызывает RemoveTriangle(TrianglesIndex)
401     Вызывает InsertTriangle(TrianglesIndex, Triangle)
406 Вызывает MarkRenderStateDirty()
```

<a id="sym-671657"></a>

## UTriangleSetComponent::CreateSceneProxy

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 409 · function

```
FPrimitiveSceneProxy * UTriangleSetComponent::CreateSceneProxy()
```

AST · строки 409–416

```
411 Если (Triangles.Num() > 0)
413   Возвращает new FTriangleSetSceneProxy(this)
415 Возвращает nullptr
```

<a id="sym-671658"></a>

## UTriangleSetComponent::GetNumMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 418 · function

```
int32 UTriangleSetComponent::GetNumMaterials() const
```

Возвращает результат TrianglesByMaterial.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает TrianglesByMaterial.GetMaxIndex()
```

<a id="sym-671659"></a>

## UTriangleSetComponent::CalcBounds

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/TriangleSetComponent.cpp, строка 423 · function

```
FBoxSphereBounds UTriangleSetComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 423–444

```
425 Если (bBoundsDirty)
427   Объявляет — FBox Box(ForceInit);
429   Перебор — for (const TSparseArray<FRenderableTriangle>& TriangleArray : TrianglesByMaterial)
431     Перебор — for (const FRenderableTriangle& Triangle : TriangleArray)
433       Обновляет Box операцией += с Triangle.Vertex0.Position
434       Обновляет Box операцией += с Triangle.Vertex1.Position
435       Обновляет Box операцией += с Triangle.Vertex2.Position
439   Записывает в Bounds значение FBoxSphereBounds(Box)
440   Записывает в bBoundsDirty значение false
443 Возвращает Bounds.TransformBy(LocalToWorld)
```

<a id="sym-671660"></a>

## UUVLayoutPreview::~UUVLayoutPreview

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 12 · function

```
UUVLayoutPreview::~UUVLayoutPreview()
```

AST · строки 12–15

```
14 Вызывает checkf(PreviewMesh == nullptr, TEXT("You must explicitly Disconnect() UVLayoutPreview before it is GCd"))
```

<a id="sym-671661"></a>

## UUVLayoutPreview::CreateInWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 19 · function

```
void UUVLayoutPreview::CreateInWorld(UWorld * World)
```

AST · строки 19–57

```
21 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
22 Вызывает PreviewMesh->CreateInWorld(World, FTransform::Identity)
23 Вызывает PreviewMesh->SetShadowsEnabled(false)
25 Записывает в MeshElementsVisualizer значение NewObject<UMeshElementsVisualizer>(this)
26 Вызывает MeshElementsVisualizer->CreateInWorld(World, FTransform::Identity)
27 Вызывает MeshElementsVisualizer->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { PreviewMesh->ProcessMesh(ProcessFunc); })
31 Записывает в TriangleComponent значение NewObject<UTriangleSetComponent>(PreviewMesh->GetActor())
32 Вызывает TriangleComponent->SetupAttachment(PreviewMesh->GetRootComponent())
33 Вызывает TriangleComponent->RegisterComponent()
35 Записывает в Settings значение NewObject<UUVLayoutPreviewProperties>(this)
36 Вызывает Settings->WatchProperty(Settings->bEnabled, [this](bool) { bSettingsModified = true; })
37 Вызывает Settings->WatchProperty(Settings->bShowWireframe, [this](bool) { bSettingsModified = true; })
39 Записывает в bSettingsModified значение true
41 Записывает в MeshElementsVisualizer->Settings->bVisible значение Settings->bEnabled
42 Записывает в MeshElementsVisualizer->Settings->bShowWireframe значение Settings->bShowWireframe
43 Записывает в MeshElementsVisualizer->Settings->bShowBorders значение Settings->bShowWireframe
44 Записывает в MeshElementsVisualizer->Settings->bShowUVSeams значение false
45 Записывает в MeshElementsVisualizer->Settings->bShowNormalSeams значение false
46 Записывает в MeshElementsVisualizer->Settings->bShowColorSeams значение false
47 Записывает в MeshElementsVisualizer->Settings->ThicknessScale значение 0.5
48 Записывает в MeshElementsVisualizer->Settings->DepthBias значение 0.5
49 Записывает в MeshElementsVisualizer->Settings->bAdjustDepthBiasUsingMeshSize значение false
50 Вызывает MeshElementsVisualizer->Settings->CheckAndUpdateWatched()
52 Записывает в BackingRectangleMaterial значение ToolSetupUtil::GetSelectionMaterial(FLinearColor::White, nullptr)
53 Если (BackingRectangleMaterial == nullptr)
55   Записывает в BackingRectangleMaterial значение ToolSetupUtil::GetDefaultMaterial()
```

<a id="sym-671662"></a>

## UUVLayoutPreview::CreateInWorld::__anoneb1994e30102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 27 · function

```
UUVLayoutPreview::CreateInWorld::__anoneb1994e30102(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 27–29

```
27 Захват лямбды — [this]
28 Вызывает PreviewMesh->ProcessMesh(ProcessFunc)
```

<a id="sym-671663"></a>

## UUVLayoutPreview::CreateInWorld::__anoneb1994e30202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 36 · function

```
UUVLayoutPreview::CreateInWorld::__anoneb1994e30202(bool)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [this]
36 Записывает в bSettingsModified значение true
```

<a id="sym-671664"></a>

## UUVLayoutPreview::CreateInWorld::__anoneb1994e30302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 37 · function

```
UUVLayoutPreview::CreateInWorld::__anoneb1994e30302(bool)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Записывает в bSettingsModified значение true
```

<a id="sym-671665"></a>

## UUVLayoutPreview::Disconnect

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 60 · function

```
void UUVLayoutPreview::Disconnect()
```

AST · строки 60–67

```
62 Вызывает PreviewMesh->Disconnect()
63 Записывает в PreviewMesh значение nullptr
65 Вызывает MeshElementsVisualizer->Disconnect()
66 Записывает в MeshElementsVisualizer значение nullptr
```

<a id="sym-671666"></a>

## UUVLayoutPreview::SetSourceMaterials

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 70 · function

```
void UUVLayoutPreview::SetSourceMaterials(const FComponentMaterialSet & MaterialSet)
```

AST · строки 70–75

```
72 Записывает в SourceMaterials значение MaterialSet
74 Вызывает PreviewMesh->SetMaterials(SourceMaterials.Materials)
```

<a id="sym-671667"></a>

## UUVLayoutPreview::SetSourceWorldPosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 78 · function

```
void UUVLayoutPreview::SetSourceWorldPosition(FTransform WorldTransform,FBox WorldBounds)
```

AST · строки 78–83

```
80 Записывает в SourceObjectWorldBounds значение FAxisAlignedBox3d(WorldBounds)
82 Записывает в SourceObjectFrame значение FFrame3d(WorldTransform)
```

<a id="sym-671668"></a>

## UUVLayoutPreview::SetCurrentCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 86 · function

```
void UUVLayoutPreview::SetCurrentCameraState(const FViewCameraState & CameraStateIn)
```

Выполняет присваивание CameraState из CameraStateIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в CameraState значение CameraStateIn
```

<a id="sym-671669"></a>

## UUVLayoutPreview::SetTransform

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 92 · function

```
void UUVLayoutPreview::SetTransform(const FTransform & UseTransform)
```

AST · строки 92–96

```
94 Вызывает PreviewMesh->SetTransform(UseTransform)
95 Вызывает MeshElementsVisualizer->SetTransform(UseTransform)
```

<a id="sym-671670"></a>

## UUVLayoutPreview::SetVisible

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 99 · function

```
void UUVLayoutPreview::SetVisible(bool bVisible)
```

AST · строки 99–103

```
101 Вызывает PreviewMesh->SetVisible(bVisible)
102 Записывает в MeshElementsVisualizer->Settings->bVisible значение bVisible
```

<a id="sym-671671"></a>

## UUVLayoutPreview::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 106 · function

```
void UUVLayoutPreview::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 106–128

```
108 Вызывает SetCurrentCameraState(RenderAPI->GetCameraState())
110 Вызывает RecalculatePosition()
112 Если (Settings->bEnabled)
114   Объявляет — float ScaleFactor = GetCurrentScale();
115   Объявляет — FVector Origin = (FVector)CurrentWorldFrame.Origin;
116   Объявляет — FVector DX = ScaleFactor * (FVector)CurrentWorldFrame.X();
117   Объявляет — FVector DY = ScaleFactor * (FVector)CurrentWorldFrame.Y();
119   Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine( Origin, Origin+DX, FLinearColor::Black, SDPG_Foreground, 0.5f, 0.0f, true)
121   Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine( Origin+DX, Origin+DX+DY, FLinearColor::Black, SDPG_Foreground, 0.5f, 0.0f, true)
123   Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine( Origin+DX+DY, Origin+DY, FLinearColor::Black, SDPG_Foreground, 0.5f, 0.0f, true)
125   Вызывает RenderAPI->GetPrimitiveDrawInterface()->DrawLine( Origin+DY, Origin, FLinearColor::Black, SDPG_Foreground, 0.5f, 0.0f, true)
```

<a id="sym-671672"></a>

## UUVLayoutPreview::OnTick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 132 · function

```
void UUVLayoutPreview::OnTick(float DeltaTime)
```

AST · строки 132–146

```
134 Если (bSettingsModified)
136   Вызывает SetVisible(Settings->bEnabled)
138   Записывает в MeshElementsVisualizer->Settings->bShowWireframe значение Settings->bShowWireframe
139   Записывает в MeshElementsVisualizer->Settings->bShowBorders значение Settings->bShowWireframe
140   Вызывает MeshElementsVisualizer->Settings->CheckAndUpdateWatched()
142   Записывает в bSettingsModified значение false
145 Вызывает MeshElementsVisualizer->OnTick(DeltaTime)
```

<a id="sym-671673"></a>

## UUVLayoutPreview::GetCurrentScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 149 · function

```
float UUVLayoutPreview::GetCurrentScale()
```

AST · строки 149–152

```
151 Возвращает Settings->Scale * SourceObjectWorldBounds.Height()
```

<a id="sym-671674"></a>

## UUVLayoutPreview::UpdateUVMesh

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 155 · function

```
void UUVLayoutPreview::UpdateUVMesh(const FDynamicMesh3 * SourceMesh,int32 SourceUVLayer)
```

AST · строки 155–223

```
157 Объявляет — FDynamicMesh3 UVMesh;
158 Вызывает UVMesh.EnableAttributes()
159 Объявляет — FDynamicMeshUVOverlay* NewUVOverlay = UVMesh.Attributes()->GetUVLayer(0);
160 Объявляет — FDynamicMeshNormalOverlay* NewNormalOverlay = UVMesh.Attributes()->PrimaryNormals();
162 Объявляет — FAxisAlignedBox2f Bounds = FAxisAlignedBox2f(FVector2f::Zero(), FVector2f::One());
163 Если (SourceMesh && SourceMesh->Attributes())
165   Если (const FDynamicMeshUVOverlay* UVOverlay = SourceMesh->Attributes()->GetUVLayer(SourceUVLayer))
167     Перебор — for (int32 tid : SourceMesh->TriangleIndicesItr())
169       Если (UVOverlay->IsSetTriangle(tid))
171         Объявляет — FIndex3i UVTri = UVOverlay->GetTriangle(tid);
173         Объявляет — FVector2f UVs[3];
174         Цикл — for (int32 j = 0; j < 3; ++j)
176           Записывает в UVs[j] значение UVOverlay->GetElement(UVTri[j])
177           Вызывает Bounds.Contain(UVs[j])
180         Объявляет — FIndex3i NewTri, NewUVTri, NewNormalTri;
181         Цикл — for (int32 j = 0; j < 3; ++j)
183           Записывает в NewUVTri[j] значение NewUVOverlay->AppendElement(UVs[j])
184           Записывает в NewTri[j] значение UVMesh.AppendVertex(FVector3d(UVs[j].X, UVs[j].Y, 0))
185           Записывает в NewNormalTri[j] значение NewNormalOverlay->AppendElement( FVector3f::UnitZ() )
188         Объявляет — FVector2f EdgeUV1 = UVs[1] - UVs[0];
189         Объявляет — FVector2f EdgeUV2 = UVs[2] - UVs[0];
190         Объявляет — float SignedUVArea = 0.5f * (EdgeUV1.X * EdgeUV2.Y - EdgeUV1.Y * EdgeUV2.X);
192         Если (SignedUVArea > 0)
194           Вызывает Swap(NewTri.A, NewTri.B)
195           Вызывает Swap(NewUVTri.A, NewUVTri.B)
199         Объявляет — int32 NewTriID = UVMesh.AppendTriangle(NewTri);
200         Вызывает NewUVOverlay->SetTriangle(NewTriID, NewUVTri)
201         Вызывает NewNormalOverlay->SetTriangle(NewTriID, NewNormalTri)
207 Вызывает Bounds.Expand(0.01f)
209 Объявляет — float BackZ = -0.01f;
210 Вызывает TriangleComponent->Clear()
211 Если (bShowBackingRectangle)
213   Вызывает TriangleComponent->AddQuad( FVector(Bounds.Min.X, Bounds.Min.Y, BackZ), FVector(Bounds.Min.X, Bounds.Max.Y, BackZ), FVector(Bounds.Max.X, Bounds.Max.Y, BackZ), FVector(Bounds.Max.X, Bounds.Min.Y, BackZ), FVector(0, 0, -1), FColor::White, BackingRectangleMaterial)
221 Вызывает PreviewMesh->UpdatePreview(MoveTemp(UVMesh))
222 Вызывает MeshElementsVisualizer->NotifyMeshChanged()
```

<a id="sym-671675"></a>

## UUVLayoutPreview::RecalculatePosition

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Drawing/UVLayoutPreview.cpp, строка 228 · function

```
void UUVLayoutPreview::RecalculatePosition()
```

AST · строки 228–258

```
230 Объявляет — FFrame3d ObjFrame;
231 Вызывает ObjFrame.AlignAxis(2, -(FVector3d)CameraState.Forward())
232 Вызывает ObjFrame.ConstrainedAlignAxis(0, (FVector3d)CameraState.Right(), ObjFrame.Z())
233 Записывает в ObjFrame.Origin значение SourceObjectWorldBounds.Center()
235 Объявляет — FAxisAlignedBox2d ProjectedBounds = FAxisAlignedBox2d::Empty();
236 Цикл — for (int32 k = 0; k < 8; ++k)
238   Вызывает ProjectedBounds.Contain(ObjFrame.ToPlaneUV(SourceObjectWorldBounds.GetCorner(k)))
241 Объявляет — double UseScale = GetCurrentScale();
243 Объявляет — double ShiftRight = Settings->Offset.X * (ProjectedBounds.Max.X + (ProjectedBounds.Width() * 0.1));
244 Если (Settings->Side == EUVLayoutPreviewSide::Left)
246   Записывает в ShiftRight значение ProjectedBounds.Min.X - Settings->Offset.X * (UseScale + (ProjectedBounds.Width() * 0.1))
249 Объявляет — double ShiftUp = Settings->Offset.Y * UseScale;
250 Обновляет ObjFrame.Origin операцией += с ShiftRight * ObjFrame.X() - ShiftUp * ObjFrame.Y()
252 Записывает в CurrentWorldFrame значение ObjFrame
254 Объявляет — FTransformSRT3d Transform(ObjFrame.Rotation, ObjFrame.Origin);
255 Вызывает Transform.SetScale(UseScale * FVector3d::One())
257 Вызывает SetTransform((FTransform)Transform)
```

<a id="sym-671676"></a>

## UCollectSurfacePathMechanic::UCollectSurfacePathMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 15 · function

```
UCollectSurfacePathMechanic::UCollectSurfacePathMechanic()
```

AST · строки 15–27

```
17 Записывает в SpatialSnapPointsFunc значение [this](FVector3d A, FVector3d B) { return DistanceSquared(A, B) < (ConstantSnapDistance * ConstantSnapDistance); }
19 Записывает в PathColor значение LinearColors::DarkOrange3f()
20 Записывает в PreviewColor значение LinearColors::Green3f()
21 Записывает в PathCompleteColor значение LinearColors::Yellow3f()
23 Записывает в PathDrawer.LineColor значение PathColor
24 Записывает в PathDrawer.LineThickness значение 4.0f
25 Записывает в PathDrawer.PointSize значение 8.0f
26 Записывает в PathDrawer.bDepthTested значение false
```

<a id="sym-671677"></a>

## UCollectSurfacePathMechanic::UCollectSurfacePathMechanic::__anoncf723bcb0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 17 · function

```
UCollectSurfacePathMechanic::UCollectSurfacePathMechanic::__anoncf723bcb0102(FVector3d A, FVector3d B)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — [this]
17 Возвращает DistanceSquared(A, B) < (ConstantSnapDistance * ConstantSnapDistance)
```

<a id="sym-671678"></a>

## UCollectSurfacePathMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 30 · function

```
void UCollectSurfacePathMechanic::Setup(UInteractiveTool * ParentToolIn)
```

Передаёт управление UInteractionMechanic::Setup с аргументами ParentToolIn. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает UInteractionMechanic::Setup(ParentToolIn)
```

<a id="sym-671679"></a>

## UCollectSurfacePathMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 35 · function

```
void UCollectSurfacePathMechanic::Shutdown()
```

Передаёт управление UInteractionMechanic::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–40

```
37 Вызывает UInteractionMechanic::Shutdown()
```

<a id="sym-671680"></a>

## UCollectSurfacePathMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 42 · function

```
void UCollectSurfacePathMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 42–80

```
44 Если (bDrawPath == true)
46   Вызывает PathDrawer.BeginFrame(RenderAPI)
48   Если (HitPath.Num() > 0)
50     Объявляет — const FLinearColor& DrawPathColor = (bCurrentPreviewWillComplete || bGeometricCloseOccurred) ? PathCompleteColor : PathColor;
51     Объявляет — int32 NumPoints = HitPath.Num() - 1;
52     Цикл — for (int32 k = 0; k < NumPoints; ++k)
54       Вызывает PathDrawer.DrawLine(HitPath[k].Origin, HitPath[k + 1].Origin, DrawPathColor)
57     Если (!bGeometricCloseOccurred)
59       Если (bPreviewPathPointValid)
62         Объявляет — const FLinearColor& DrawPreviewColor = (bCurrentPreviewWillComplete || bGeometricCloseOccurred) ? PathCompleteColor : PreviewColor;
63         Вызывает PathDrawer.DrawLine(HitPath[NumPoints].Origin, PreviewPathPoint.Origin, DrawPreviewColor)
66     Иначе
66       Если (LoopWasClosed())
69         Вызывает PathDrawer.DrawLine(HitPath[0].Origin, HitPath[HitPath.Num() - 1].Origin, DrawPathColor)
73   Если (!bGeometricCloseOccurred && bPreviewPathPointValid)
75     Вызывает PathDrawer.DrawPoint(PreviewPathPoint.Origin, PreviewColor, PathDrawer.PointSize, PathDrawer.bDepthTested)
78   Вызывает PathDrawer.EndFrame()
```

<a id="sym-671681"></a>

## UCollectSurfacePathMechanic::InitializeMeshSurface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 83 · function

```
void UCollectSurfacePathMechanic::InitializeMeshSurface(FDynamicMesh3 && TargetSurfaceMesh)
```

AST · строки 83–87

```
85 Записывает в TargetSurface значение MoveTemp(TargetSurfaceMesh)
86 Вызывает TargetSurfaceAABB.SetMesh(&TargetSurface)
```

<a id="sym-671682"></a>

## UCollectSurfacePathMechanic::InitializePlaneSurface

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 89 · function

```
void UCollectSurfacePathMechanic::InitializePlaneSurface(const FFrame3d & TargetPlaneIn)
```

AST · строки 89–93

```
91 Записывает в TargetPlane значение TargetPlaneIn
92 Записывает в bHaveTargetPlane значение true
```

<a id="sym-671683"></a>

## UCollectSurfacePathMechanic::SetFixedNumPointsMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 96 · function

```
void UCollectSurfacePathMechanic::SetFixedNumPointsMode(int32 NumPoints)
```

AST · строки 96–101

```
98 Вызывает check(NumPoints > 0 && NumPoints < 100)
99 Записывает в DoneMode значение ECollectSurfacePathDoneMode::FixedNumPoints
100 Записывает в FixedPointTargetCount значение NumPoints
```

<a id="sym-671684"></a>

## UCollectSurfacePathMechanic::SetCloseWithLambdaMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 103 · function

```
void UCollectSurfacePathMechanic::SetCloseWithLambdaMode()
```

AST · строки 103–107

```
105 Вызывает check(IsDoneFunc)
106 Записывает в DoneMode значение ECollectSurfacePathDoneMode::ExternalLambda
```

<a id="sym-671685"></a>

## UCollectSurfacePathMechanic::SetDrawClosedLoopMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 109 · function

```
void UCollectSurfacePathMechanic::SetDrawClosedLoopMode()
```

Выполняет присваивание DoneMode из ECollectSurfacePathDoneMode::SnapCloseLoop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в DoneMode значение ECollectSurfacePathDoneMode::SnapCloseLoop
```

<a id="sym-671686"></a>

## UCollectSurfacePathMechanic::SetDoubleClickOrCloseLoopMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 114 · function

```
void UCollectSurfacePathMechanic::SetDoubleClickOrCloseLoopMode()
```

Выполняет присваивание DoneMode из ECollectSurfacePathDoneMode::SnapDoubleClickOrCloseLoop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в DoneMode значение ECollectSurfacePathDoneMode::SnapDoubleClickOrCloseLoop
```

<a id="sym-671687"></a>

## UCollectSurfacePathMechanic::IsHitByRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 120 · function

```
bool UCollectSurfacePathMechanic::IsHitByRay(const FRay3d & Ray,FFrame3d & HitPoint)
```

Возвращает результат RayToPathPoint с аргументами Ray, HitPoint, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает RayToPathPoint(Ray, HitPoint, false)
```

<a id="sym-671688"></a>

## UCollectSurfacePathMechanic::UpdatePreviewPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 126 · function

```
bool UCollectSurfacePathMechanic::UpdatePreviewPoint(const FRay3d & Ray)
```

AST · строки 126–140

```
128 Объявляет — FFrame3d PreviewPoint;
129 Записывает в bPreviewPathPointValid значение RayToPathPoint(Ray, PreviewPoint, true)
130 Если (!bPreviewPathPointValid)
132   Возвращает false
135 Записывает в PreviewPathPoint значение PreviewPoint
137 Записывает в bCurrentPreviewWillComplete значение CheckGeometricClosure(PreviewPathPoint)
139 Возвращает true
```

<a id="sym-671689"></a>

## UCollectSurfacePathMechanic::TryAddPointFromRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 143 · function

```
bool UCollectSurfacePathMechanic::TryAddPointFromRay(const FRay3d & Ray)
```

AST · строки 143–162

```
145 Объявляет — FFrame3d NewPoint;
146 Если (RayToPathPoint(Ray, NewPoint, true) == false)
148   Возвращает false
151 Если (CheckGeometricClosure(NewPoint, &bLoopWasClosed))
153   Записывает в bGeometricCloseOccurred значение true
155 Иначе
157   Вызывает HitPath.Add(NewPoint)
160 Записывает в bCurrentPreviewWillComplete значение false
161 Возвращает true
```

<a id="sym-671690"></a>

## UCollectSurfacePathMechanic::PopLastPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 165 · function

```
bool UCollectSurfacePathMechanic::PopLastPoint()
```

AST · строки 165–180

```
167 Если (bGeometricCloseOccurred)
170   Записывает в bGeometricCloseOccurred значение false
171   Записывает в bLoopWasClosed значение false
172   Возвращает true
174 Иначе
174   Если (HitPath.Num() > 0)
176     Вызывает HitPath.RemoveAt(HitPath.Num() - 1)
177     Возвращает true
179 Возвращает false
```

<a id="sym-671691"></a>

## UCollectSurfacePathMechanic::RayToPathPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 183 · function

```
bool UCollectSurfacePathMechanic::RayToPathPoint(const FRay3d & Ray,FFrame3d & PointOut,bool bEnableSnapping)
```

AST · строки 183–262

```
185 Объявляет — bool bHaveHit = false;
186 Объявляет — FFrame3d NearestHitFrame;
187 Объявляет — double NearestHitDistSqr = TNumericLimits<double>::Max();
189 Если (TargetSurface.TriangleCount() > 0)
191   Объявляет — int32 HitTri = TargetSurfaceAABB.FindNearestHitTriangle(Ray);
192   Если (HitTri != FDynamicMesh3::InvalidID)
194     Объявляет — FIntrRay3Triangle3d Hit = TMeshQueries<FDynamicMesh3>::RayTriangleIntersection(TargetSurface, HitTri, Ray);
195     Записывает в NearestHitFrame значение TargetSurface.GetTriFrame(HitTri)
196     Записывает в NearestHitFrame.Origin значение Hit.Triangle.BarycentricPoint(Hit.TriangleBaryCoords)
197     Записывает в NearestHitDistSqr значение Ray.GetParameter(NearestHitFrame.Origin)
198     Записывает в bHaveHit значение true
202 Если (bHaveTargetPlane)
204   Объявляет — FFrame3d PlaneHit(TargetPlane);
205   Если (TargetPlane.RayPlaneIntersection(Ray.Origin, Ray.Direction, 2, PlaneHit.Origin))
207     Объявляет — double HitDistSqr = Ray.GetParameter(PlaneHit.Origin);
208     Если (HitDistSqr < NearestHitDistSqr)
210       Записывает в NearestHitFrame значение PlaneHit
211       Записывает в bHaveHit значение true
216 Если (bHaveHit == false)
218   Возвращает false
221 Записывает в PointOut значение NearestHitFrame
224 Объявляет — bool bHaveSnapped = false;
225 Объявляет — bool bWouldCloseLoop = false;
226 Если (CheckGeometricClosure(PointOut, &bWouldCloseLoop))
228   Записывает в bHaveSnapped значение true
229   Записывает в PointOut значение bWouldCloseLoop ? HitPath[0] : HitPath.Last()
233 Если (bEnableSnapping && bHaveSnapped == false)
235   Если (bSnapToTargetMeshVertices && TargetSurface.TriangleCount() > 0)
237     Объявляет — double NearDistSqr;
238     Объявляет — int32 NearestVID = TargetSurfaceAABB.FindNearestVertex(PointOut.Origin, NearDistSqr);
239     Если (NearestVID != FDynamicMesh3::InvalidID)
241       Объявляет — FVector3d NearestVertexPos = TargetSurface.GetVertex(NearestVID);
242       Если (SpatialSnapPointsFunc(PointOut.Origin, NearestVertexPos))
244         Записывает в PointOut.Origin значение NearestVertexPos
245         Вызывает PointOut.AlignAxis(2, FMeshNormals::ComputeVertexNormal(TargetSurface, NearestVID))
250   Если (bSnapToWorldGrid && ParentTool.IsValid())
252     Объявляет — FVector3d WorldGridSnapPos;
253     Если (ToolSceneQueriesUtil::FindWorldGridSnapPoint(ParentTool.Get(), PointOut.Origin, WorldGridSnapPos))
255       Записывает в PointOut.Origin значение WorldGridSnapPos
261 Возвращает true
```

<a id="sym-671692"></a>

## UCollectSurfacePathMechanic::IsDone

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 265 · function

```
bool UCollectSurfacePathMechanic::IsDone() const
```

AST · строки 265–281

```
267 Если (DoneMode == ECollectSurfacePathDoneMode::FixedNumPoints)
269   Возвращает HitPath.Num() >= FixedPointTargetCount
271 Иначе
271   Если (DoneMode == ECollectSurfacePathDoneMode::ExternalLambda)
273     Возвращает IsDoneFunc()
275   Иначе
275     Если (DoneMode == ECollectSurfacePathDoneMode::SnapCloseLoop || DoneMode == ECollectSurfacePathDoneMode::SnapDoubleClick || DoneMode == ECollectSurfacePathDoneMode::SnapDoubleClickOrCloseLoop)
277       Возвращает bGeometricCloseOccurred
279 Вызывает ensure(false)
280 Возвращает false
```

<a id="sym-671693"></a>

## UCollectSurfacePathMechanic::CheckGeometricClosure

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollectSurfacePathMechanic.cpp, строка 284 · function

```
bool UCollectSurfacePathMechanic::CheckGeometricClosure(const FFrame3d & Point,bool * bLoopWasClosedOut)
```

AST · строки 284–327

```
286 Если (bLoopWasClosedOut != nullptr)
289   Записывает в *bLoopWasClosedOut значение false
292 Если (HitPath.Num() == 0)
294   Возвращает false
297 Если (DoneMode == ECollectSurfacePathDoneMode::SnapCloseLoop || DoneMode == ECollectSurfacePathDoneMode::SnapDoubleClickOrCloseLoop)
299   Если (HitPath.Num() > 2)
302     Объявляет — const FFrame3d& FirstPoint = HitPath[0];
303     Если (SpatialSnapPointsFunc(Point.Origin, FirstPoint.Origin))
305       Если (bLoopWasClosedOut != nullptr)
307         Записывает в *bLoopWasClosedOut значение true
309       Возвращает true
314 Если (DoneMode == ECollectSurfacePathDoneMode::SnapDoubleClick || DoneMode == ECollectSurfacePathDoneMode::SnapDoubleClickOrCloseLoop)
316   Если (HitPath.Num() > 1)
318     Объявляет — const FFrame3d& LastPoint = HitPath[HitPath.Num() - 1];
319     Если (SpatialSnapPointsFunc(Point.Origin, LastPoint.Origin))
321       Возвращает true
326 Возвращает false
```

<a id="sym-671694"></a>

## CollisionPrimitivesMechanicLocals::Toggle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 31 · function

```
void CollisionPrimitivesMechanicLocals::Toggle(TSet<int> & Selection,const TSet<int> & NewSelection)
```

AST · строки 31–40

```
33 Перебор — for (const int& NewElement : NewSelection)
35   Если (Selection.Remove(NewElement) == 0)
37     Вызывает Selection.Add(NewElement)
```

<a id="sym-671695"></a>

## CollisionPrimitivesMechanicLocals::IsEqual

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 43 · function

```
bool CollisionPrimitivesMechanicLocals::IsEqual(const TSet<int32> & A,const TSet<int32> & B)
```

AST · строки 43–52

```
45 Если (A.Num() != B.Num())
47   Возвращает false
51 Возвращает A.Includes(B)
```

<a id="sym-671696"></a>

## UCollisionPrimitivesMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 56 · function

```
void UCollisionPrimitivesMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 56–185

```
58 Вызывает UInteractionMechanic::Setup(ParentToolIn)
60 Записывает в MarqueeMechanic значение NewObject<URectangleMarqueeMechanic>(this)
61 Записывает в MarqueeMechanic->bUseExternalClickDragBehavior значение true
62 Вызывает MarqueeMechanic->Setup(ParentToolIn)
63 Вызывает MarqueeMechanic->OnDragRectangleStarted.AddUObject(this, &UCollisionPrimitivesMechanic::OnDragRectangleStarted)
64 Вызывает MarqueeMechanic->OnDragRectangleChanged.AddUObject(this, &UCollisionPrimitivesMechanic::OnDragRectangleChanged)
65 Вызывает MarqueeMechanic->OnDragRectangleFinished.AddUObject(this, &UCollisionPrimitivesMechanic::OnDragRectangleFinished)
67 Объявляет — USingleClickOrDragInputBehavior* ClickOrDragBehavior = NewObject<USingleClickOrDragInputBehavior>();
68 Вызывает ClickOrDragBehavior->Initialize(this, MarqueeMechanic)
69 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
70 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
71 Вызывает ParentTool->AddInputBehavior(ClickOrDragBehavior)
73 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
74 Вызывает HoverBehavior->Initialize(this)
75 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
77 Записывает в NormalSegmentColor значение FColor::Red
78 Записывает в HoverColor значение FColor::Green
79 Записывает в SelectedColor значение FColor::Yellow
80 Записывает в SegmentsThickness значение 1.0f
82 Объявляет — float UseSegmentRadius = 5.0f;
83 Записывает в GeometrySetToleranceTest значение [UseSegmentRadius](const FVector3d& A, const FVector3d& B) { return UE::Geometry::DistanceSquared(A, B) < UseSegmentRadius * UseSegmentRadius; }
85 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
86 Записывает в TranslateTransformProxy значение NewObject<UTransformProxy>(this)
87 Записывает в SphereTransformProxy значение NewObject<UTransformProxy>(this)
88 Записывает в BoxTransformProxy значение NewObject<UTransformProxy>(this)
89 Записывает в CapsuleTransformProxy значение NewObject<UTransformProxy>(this)
90 Записывает в FullTransformProxy значение NewObject<UTransformProxy>(this)
93 Записывает в TranslateTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes, this)
96 Записывает в SphereTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes | ETransformGizmoSubElements::ScaleUniform, this)
99 Записывает в BoxTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes | ETransformGizmoSubElements::RotateAllAxes, this)
103 Записывает в BoxXIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
104 Записывает в BoxYIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
105 Записывает в BoxZIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
107 Записывает в CapsuleRadiusIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
108 Записывает в CapsuleLengthIntervalSource значение NewObject< UGizmoLocalFloatParameterSource >(this)
111 Вызывает GizmoManager->RegisterGizmoType(UIntervalGizmo::GizmoName, NewObject<UIntervalGizmoBuilder>())
112 Записывает в BoxIntervalGizmo значение GizmoManager->CreateGizmo<UIntervalGizmo>(UIntervalGizmo::GizmoName, TEXT("BoxSizeInterval"), this)
114 Объявляет — UIntervalGizmo::FParameterSources BoxIntervalSources;
115 Записывает в BoxIntervalSources.RightInterval значение BoxXIntervalSource
116 Записывает в BoxIntervalSources.ForwardInterval значение BoxYIntervalSource
117 Записывает в BoxIntervalSources.UpInterval значение BoxZIntervalSource
118 Вызывает BoxIntervalGizmo->SetActiveTarget(BoxTransformProxy, BoxIntervalSources)
120 Записывает в CapsuleTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes | ETransformGizmoSubElements::RotateAllAxes, this)
123 Записывает в CapsuleIntervalGizmo значение GizmoManager->CreateGizmo<UIntervalGizmo>(UIntervalGizmo::GizmoName, TEXT("CapsuleSizeInterval"), this)
124 Объявляет — UIntervalGizmo::FParameterSources CapsuleIntervalSources;
125 Записывает в CapsuleIntervalSources.RightInterval значение CapsuleRadiusIntervalSource
126 Записывает в CapsuleIntervalSources.UpInterval значение CapsuleLengthIntervalSource
127 Вызывает CapsuleIntervalGizmo->SetActiveTarget(CapsuleTransformProxy, CapsuleIntervalSources)
129 Записывает в FullTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::FullTranslateRotateScale, this)
132 Объявляет — const bool bShouldUseContextCoordinateSystem = true;
134 Вызывает TranslateTransformProxy->OnTransformChanged.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformChanged)
135 Вызывает TranslateTransformProxy->OnBeginTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformStarted)
136 Вызывает TranslateTransformProxy->OnEndTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformEnded)
138 Вызывает TranslateTransformGizmo->SetActiveTarget(TranslateTransformProxy)
139 Вызывает TranslateTransformGizmo->SetVisibility(false)
140 Записывает в TranslateTransformGizmo->bUseContextCoordinateSystem значение bShouldUseContextCoordinateSystem
141 Записывает в TranslateTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
143 Вызывает SphereTransformProxy->OnTransformChanged.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformChanged)
144 Вызывает SphereTransformProxy->OnBeginTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformStarted)
145 Вызывает SphereTransformProxy->OnEndTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformEnded)
147 Вызывает SphereTransformGizmo->SetActiveTarget(SphereTransformProxy)
148 Вызывает SphereTransformGizmo->SetVisibility(false)
149 Записывает в SphereTransformGizmo->bUseContextCoordinateSystem значение bShouldUseContextCoordinateSystem
150 Записывает в SphereTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
152 Вызывает BoxTransformProxy->OnTransformChanged.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformChanged)
153 Вызывает BoxTransformProxy->OnBeginTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformStarted)
154 Вызывает BoxTransformProxy->OnEndTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformEnded)
155 Вызывает BoxIntervalGizmo->OnIntervalChanged.AddUObject(this, &UCollisionPrimitivesMechanic::IntervalGizmoValueChanged)
157 Вызывает BoxTransformGizmo->SetActiveTarget(BoxTransformProxy)
158 Вызывает BoxTransformGizmo->SetVisibility(false)
159 Записывает в BoxTransformGizmo->bUseContextCoordinateSystem значение bShouldUseContextCoordinateSystem
160 Записывает в BoxTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
161 Вызывает BoxIntervalGizmo->SetVisibility(false)
163 Вызывает CapsuleTransformProxy->OnTransformChanged.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformChanged)
164 Вызывает CapsuleTransformProxy->OnBeginTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformStarted)
165 Вызывает CapsuleTransformProxy->OnEndTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformEnded)
166 Вызывает CapsuleIntervalGizmo->OnIntervalChanged.AddUObject(this, &UCollisionPrimitivesMechanic::IntervalGizmoValueChanged)
168 Вызывает CapsuleTransformGizmo->SetActiveTarget(CapsuleTransformProxy)
169 Вызывает CapsuleTransformGizmo->SetVisibility(false)
170 Записывает в CapsuleTransformGizmo->bUseContextCoordinateSystem значение bShouldUseContextCoordinateSystem
171 Записывает в CapsuleTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
172 Вызывает CapsuleIntervalGizmo->SetVisibility(false)
174 Вызывает FullTransformProxy->OnTransformChanged.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformChanged)
175 Вызывает FullTransformProxy->OnBeginTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformStarted)
176 Вызывает FullTransformProxy->OnEndTransformEdit.AddUObject(this, &UCollisionPrimitivesMechanic::GizmoTransformEnded)
178 Вызывает FullTransformGizmo->SetActiveTarget(FullTransformProxy)
179 Вызывает FullTransformGizmo->SetVisibility(false)
180 Записывает в FullTransformGizmo->bUseContextCoordinateSystem значение bShouldUseContextCoordinateSystem
181 Записывает в FullTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
184 Записывает в CurrentActiveProxy значение TranslateTransformProxy
```

<a id="sym-671697"></a>

## UCollisionPrimitivesMechanic::Setup::__anondc20c4e70102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 83 · function

```
UCollisionPrimitivesMechanic::Setup::__anondc20c4e70102(const FVector3d& A, const FVector3d& B)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [UseSegmentRadius]
83 Возвращает UE::Geometry::DistanceSquared(A, B) < UseSegmentRadius * UseSegmentRadius
```

<a id="sym-671698"></a>

## UCollisionPrimitivesMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 187 · function

```
void UCollisionPrimitivesMechanic::Initialize(TSharedPtr<FPhysicsDataCollection> InPhysicsData,const UE::Geometry::FAxisAlignedBox3d & MeshBoundsIn,const FTransform3d & InLocalToWorldTransform)
```

AST · строки 187–198

```
191 Записывает в LocalToWorldTransform значение InLocalToWorldTransform
192 Записывает в PhysicsData значение InPhysicsData
193 Записывает в MeshBounds значение MeshBoundsIn
194 Вызывает SelectedPrimitiveIDs.Empty()
195 Вызывает UpdateGizmoLocation()
196 Вызывает RebuildDrawables()
197 Операция — ++CurrentChangeStamp
```

<a id="sym-671699"></a>

## UCollisionPrimitivesMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 200 · function

```
void UCollisionPrimitivesMechanic::SetWorld(UWorld * World)
```

AST · строки 200–218

```
203 Если (PreviewGeometry)
205   Вызывает PreviewGeometry->Disconnect()
206   Записывает в PreviewGeometry значение nullptr
210 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
211 Объявляет — FActorSpawnParameters SpawnInfo;
212 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
213 Вызывает PreviewGeometry->CreateInWorld(World, FTransform())
215 Записывает в DrawnPrimitiveEdges значение PreviewGeometry->AddLineSet("CollisionPrimitives")
216 Вызывает DrawnPrimitiveEdges->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), false))
```

<a id="sym-671700"></a>

## UCollisionPrimitivesMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 220 · function

```
void UCollisionPrimitivesMechanic::Shutdown()
```

AST · строки 220–234

```
222 Вызывает LongTransactions.CloseAll(GetParentTool()->GetToolManager())
224 Если (PreviewGeometry)
226   Вызывает PreviewGeometry->Disconnect()
227   Записывает в PreviewGeometry значение nullptr
231 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
232 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
233 Вызывает GizmoManager->DeregisterGizmoType(UIntervalGizmo::GizmoName)
```

<a id="sym-671701"></a>

## UCollisionPrimitivesMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 237 · function

```
void UCollisionPrimitivesMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 237–243

```
240 Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CachedCameraState)
242 Вызывает MarqueeMechanic->Render(RenderAPI)
```

<a id="sym-671702"></a>

## UCollisionPrimitivesMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 245 · function

```
void UCollisionPrimitivesMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление MarqueeMechanic->DrawHUD с аргументами Canvas, RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает MarqueeMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-671703"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 250 · function

```
void UCollisionPrimitivesMechanic::RebuildDrawables(bool bRegenerateCurveLists)
```

AST · строки 250–553

```
254 Объявляет — int32 CircleSteps = FMath::Max(24, 24);
256 Операция — typedef TFunction<void(FPrimitiveRenderData& RenderData, TArray<FRenderableLine>& LinesOut, int32 PrimIndex, int32 CurveIndex, const FTransform& Transform, const FVector& A, const FVector& B, const FColor& Color)> WriteCurveFunc;
257 Объявляет — WriteCurveFunc StoreCurve;
258 Если (bRegenerateCurveLists)
260   Вызывает GeometrySet.Reset()
261   Вызывает DrawnPrimitiveEdges->Clear()
262   Вызывает PrimitiveRenderData.Empty()
263   Вызывает PrimitiveToCurveLookup.Empty()
264   Вызывает CurveToPrimitiveLookup.Empty()
265   Записывает в StoreCurve значение [this](FPrimitiveRenderData& RenderData, TArray<FRenderableLine>& LinesOut, int32 PrimIndex, int32 CurveIndex, const FTransform& Transform, const FVector& A, const FVector& B, const FColor& Color) -> void { FVector A_World, B_World; A_World = Transform.TransformPosition(A); B_World = Transform.TransformPosition(B); LinesOut.Add(FRenderableLine(A_World, B_World, Color, SegmentsThickness, DepthBias)); GeometrySet.AddCurve(CurveIndex, UE::Geometry::FPolyline3d(A_World, B_World)); PrimitiveToCurveLookup.FindOrAdd(PrimIndex).Add(CurveIndex); CurveToPrimitiveLookup.FindOrAdd(CurveIndex) = PrimIndex; }
277 Иначе
279   Записывает в StoreCurve значение [this](FPrimitiveRenderData& RenderData, TArray<FRenderableLine>& LinesOut, int32 PrimIndex, int32 CurveIndex, const FTransform& Transform, const FVector& A, const FVector& B, const FColor& Color) -> void { FVector A_World, B_World; A_World = Transform.TransformPosition(A); B_World = Transform.TransformPosition(B); DrawnPrimitiveEdges->SetLineStart(CurveIndex, A_World); DrawnPrimitiveEdges->SetLineEnd(CurveIndex, B_World); GeometrySet.UpdateCurve(CurveIndex, UE::Geometry::FPolyline3d(A_World, B_World)); ensure(PrimitiveToCurveLookup[PrimIndex].Contains(CurveIndex)); ensure(CurveToPrimitiveLookup[CurveIndex] == PrimIndex); }
295 Объявляет — const FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
296 Объявляет — int32 PrimIndex = 0;
297 Объявляет — int32 GobalCurveIndex = 0;
299 Цикл — for (int32 Index = 0; Index < AggGeom.SphereElems.Num(); Index++)
301   Объявляет — FPrimitiveRenderData RenderData;
302   Записывает в RenderData.PrimIndex значение PrimIndex
303   Записывает в RenderData.LineIndexStart значение GobalCurveIndex
304   Объявляет — FColor Color = SelectedPrimitiveIDs.Contains(PrimIndex) ? SelectedColor : NormalSegmentColor;
305   Записывает в RenderData.RenderColor значение Color
306   Записывает в RenderData.ShapeType значение EAggCollisionShape::Sphere
308   Объявляет — int32 CurveIndex = 0;
309   Вызывает DrawnPrimitiveEdges->AddLines(1, [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index](int32 UnusedIndex, TArray<FRenderableLine>& LinesOut) { const FKSphereElem& Sphere = AggGeom.SphereElems[Index]; FTransform ElemTransform = Sphere.GetTransform(); ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D); if (bRegenerateCurveLists) { RenderData.Transform = ElemTransform; } float Radius = PhysicsData->ExternalScale3D.GetAbsMin() * Sphere.Radius; UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, FVector3f::Zero(), FVector3f::UnitX(), FVector3f::UnitY(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, FVector3f::Zero(), FVector3f::UnitX(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, FVector3f::Zero(), FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); })
332   Записывает в RenderData.LineIndexEnd значение GobalCurveIndex
333   Если (bRegenerateCurveLists)
335     Вызывает PrimitiveRenderData.Add(RenderData)
337   Операция — PrimIndex++
342 Цикл — for (int32 Index = 0; Index < AggGeom.BoxElems.Num(); Index++)
344   Объявляет — FPrimitiveRenderData RenderData;
345   Записывает в RenderData.PrimIndex значение PrimIndex
346   Записывает в RenderData.LineIndexStart значение GobalCurveIndex
347   Объявляет — FColor Color = SelectedPrimitiveIDs.Contains(PrimIndex) ? SelectedColor : NormalSegmentColor;
348   Записывает в RenderData.RenderColor значение Color
349   Записывает в RenderData.ShapeType значение EAggCollisionShape::Box
351   Объявляет — int32 CurveIndex = 0;
352   Вызывает DrawnPrimitiveEdges->AddLines(1, [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index](int32 UnusedIndex, TArray<FRenderableLine>& LinesOut) { const FKBoxElem& Box = AggGeom.BoxElems[Index]; FTransform ElemTransform = Box.GetTransform(); ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D); if (bRegenerateCurveLists) { RenderData.Transform = ElemTransform; } FVector3f HalfDimensions( PhysicsData->ExternalScale3D.X * Box.X * 0.5f, PhysicsData->ExternalScale3D.Y * Box.Y * 0.5f, PhysicsData->ExternalScale3D.Z * Box.Z * 0.5f); UE::Geometry::GenerateBoxSegments<float>(HalfDimensions, FVector3f::Zero(), FVector3f::UnitX(), FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); })
370   Записывает в RenderData.LineIndexEnd значение GobalCurveIndex
371   Если (bRegenerateCurveLists)
373     Вызывает PrimitiveRenderData.Add(RenderData)
375   Операция — PrimIndex++
380 Цикл — for (int32 Index = 0; Index < AggGeom.SphylElems.Num(); Index++)
382   Объявляет — FPrimitiveRenderData RenderData;
383   Записывает в RenderData.PrimIndex значение PrimIndex
384   Записывает в RenderData.LineIndexStart значение GobalCurveIndex
385   Объявляет — FColor Color = SelectedPrimitiveIDs.Contains(PrimIndex) ? SelectedColor : NormalSegmentColor;
386   Записывает в RenderData.RenderColor значение Color
387   Записывает в RenderData.ShapeType значение EAggCollisionShape::Sphyl
389   Объявляет — int32 CurveIndex = 0;
390   Вызывает DrawnPrimitiveEdges->AddLines(1, [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index](int32 UnusedIndex, TArray<FRenderableLine>& LinesOut) { const FKSphylElem& Capsule = AggGeom.SphylElems[Index]; FTransform ElemTransform = Capsule.GetTransform(); ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D); if (bRegenerateCurveLists) { RenderData.Transform = ElemTransform; } const float HalfLength = Capsule.GetScaledCylinderLength(PhysicsData->ExternalScale3D) * .5f; const float Radius = Capsule.GetScaledRadius(PhysicsData->ExternalScale3D); FVector3f Top(0, 0, HalfLength), Bottom(0, 0, -HalfLength); // top and bottom circles UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, Top, FVector3f::UnitX(), FVector3f::UnitY(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, Bottom, FVector3f::UnitX(), FVector3f::UnitY(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); // top dome UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, PI, Top, FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, PI, Top, FVector3f::UnitX(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); // bottom dome UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, -PI, Bottom, FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, -PI, Bottom, FVector3f::UnitX(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); // connecting lines for (int k = 0; k < 2; ++k) { FVector A, B; FVector DX = (k < 1) ? FVector(-Radius, 0, 0) : FVector(Radius, 0, 0); A = (FVector)Top + DX; B = (FVector)Bottom + DX; StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); FVector DY = (k < 1) ? FVector(0, -Radius, 0) : FVector(0, Radius, 0); A = (FVector)Top + DY; B = (FVector)Bottom + DY; StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); } })
448   Записывает в RenderData.LineIndexEnd значение GobalCurveIndex
449   Если (bRegenerateCurveLists)
451     Вызывает PrimitiveRenderData.Add(RenderData)
453   Операция — PrimIndex++
457 Цикл — for (int32 Index = 0; Index < AggGeom.ConvexElems.Num(); Index++)
459   Объявляет — FPrimitiveRenderData RenderData;
460   Записывает в RenderData.PrimIndex значение PrimIndex
461   Записывает в RenderData.LineIndexStart значение GobalCurveIndex
462   Объявляет — FColor Color = SelectedPrimitiveIDs.Contains(PrimIndex) ? SelectedColor : NormalSegmentColor;
463   Записывает в RenderData.RenderColor значение Color
464   Записывает в RenderData.ShapeType значение EAggCollisionShape::Convex
466   Объявляет — int32 CurveIndex = 0;
467   Вызывает DrawnPrimitiveEdges->AddLines(1, [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index](int32 UnusedIndex, TArray<FRenderableLine>& LinesOut) { const FKConvexElem& Convex = AggGeom.ConvexElems[Index]; FTransform ElemTransform = Convex.GetTransform(); ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D); ElemTransform.MultiplyScale3D(PhysicsData->ExternalScale3D); if (bRegenerateCurveLists) { RenderData.Transform = ElemTransform; } int32 NumTriangles = Convex.IndexData.Num() / 3; for (int32 k = 0; k < NumTriangles; ++k) { FVector A = Convex.VertexData[Convex.IndexData[3 * k]]; FVector B = Convex.VertexData[Convex.IndexData[3 * k + 1]]; FVector C = Convex.VertexData[Convex.IndexData[3 * k + 2]]; StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)B, (FVector)C, Color); StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)C, (FVector)A, Color); } })
487   Записывает в RenderData.LineIndexEnd значение GobalCurveIndex
488   Если (bRegenerateCurveLists)
490     Вызывает PrimitiveRenderData.Add(RenderData)
492   Операция — PrimIndex++
496 Цикл — for (int32 Index = 0; Index < AggGeom.LevelSetElems.Num(); Index++)
498   Объявляет — FPrimitiveRenderData RenderData;
499   Записывает в RenderData.PrimIndex значение PrimIndex
500   Записывает в RenderData.LineIndexStart значение GobalCurveIndex
501   Объявляет — FColor Color = SelectedPrimitiveIDs.Contains(PrimIndex) ? SelectedColor : NormalSegmentColor;
502   Записывает в RenderData.RenderColor значение Color
503   Записывает в RenderData.ShapeType значение EAggCollisionShape::LevelSet
505   Объявляет — int32 CurveIndex = 0;
506   Вызывает DrawnPrimitiveEdges->AddLines(1, [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index](int32 UnusedIndex, TArray<FRenderableLine>& LinesOut) { const FKLevelSetElem& LevelSet = AggGeom.LevelSetElems[Index]; FTransform ElemTransform = LevelSet.GetTransform(); ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D); ElemTransform.MultiplyScale3D(PhysicsData->ExternalScale3D); if (bRegenerateCurveLists) { RenderData.Transform = ElemTransform; } auto GenerateBoxSegmentsFromFBox = [&](const FBox& Box) { const FVector3d Center = Box.GetCenter(); const FVector3d HalfDimensions = 0.5 * (Box.Max - Box.Min); UE::Geometry::GenerateBoxSegments<double>(HalfDimensions, Center, FVector3d::UnitX(), FVector3d::UnitY(), FVector3d::UnitZ(), UE::Geometry::FTransformSRT3d(), [&](const FVector3d& A, const FVector3d& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); }; const FBox TotalGridBox = LevelSet.UntransformedAABB(); GenerateBoxSegmentsFromFBox(TotalGridBox); TArray<FBox> CellBoxes; const double Threshold = UE_KINDA_SMALL_NUMBER; // allow slightly greater than zero for visualization purposes LevelSet.GetInteriorGridCells(CellBoxes, Threshold); for (const FBox& CellBox : CellBoxes) { GenerateBoxSegmentsFromFBox(CellBox); } })
541   Записывает в RenderData.LineIndexEnd значение GobalCurveIndex
542   Если (bRegenerateCurveLists)
544     Вызывает PrimitiveRenderData.Add(RenderData)
546   Операция — PrimIndex++
551 Вызывает ensure(AggGeom.TaperedCapsuleElems.Num() == 0)
```

<a id="sym-671704"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 266 · function

```
void UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70202(FPrimitiveRenderData& RenderData, TArray<FRenderableLine>& LinesOut, int32 PrimIndex, int32 CurveIndex, const FTransform& Transform, const FVector& A, const FVector& B, const FColor& Color)
```

Лямбда AST · строки 266–275

```
265 Захват лямбды — [this]
267 Объявляет — FVector A_World, B_World;
268 Записывает в A_World значение Transform.TransformPosition(A)
269 Записывает в B_World значение Transform.TransformPosition(B)
270 Вызывает LinesOut.Add(FRenderableLine(A_World, B_World, Color, SegmentsThickness, DepthBias))
271 Вызывает GeometrySet.AddCurve(CurveIndex, UE::Geometry::FPolyline3d(A_World, B_World))
273 Вызывает PrimitiveToCurveLookup.FindOrAdd(PrimIndex).Add(CurveIndex)
274 Записывает в CurveToPrimitiveLookup.FindOrAdd(CurveIndex) значение PrimIndex
```

<a id="sym-671705"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 280 · function

```
void UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70302(FPrimitiveRenderData& RenderData, TArray<FRenderableLine>& LinesOut, int32 PrimIndex, int32 CurveIndex, const FTransform& Transform, const FVector& A, const FVector& B, const FColor& Color)
```

Лямбда AST · строки 280–291

```
279 Захват лямбды — [this]
281 Объявляет — FVector A_World, B_World;
282 Записывает в A_World значение Transform.TransformPosition(A)
283 Записывает в B_World значение Transform.TransformPosition(B)
285 Вызывает DrawnPrimitiveEdges->SetLineStart(CurveIndex, A_World)
286 Вызывает DrawnPrimitiveEdges->SetLineEnd(CurveIndex, B_World)
287 Вызывает GeometrySet.UpdateCurve(CurveIndex, UE::Geometry::FPolyline3d(A_World, B_World))
289 Вызывает ensure(PrimitiveToCurveLookup[PrimIndex].Contains(CurveIndex))
290 Вызывает ensure(CurveToPrimitiveLookup[CurveIndex] == PrimIndex)
```

<a id="sym-671706"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 310 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402(int32 UnusedIndex, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 310–331

```
309 Захват лямбды — [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index]
311 Объявляет — const FKSphereElem& Sphere = AggGeom.SphereElems[Index];
312 Объявляет — FTransform ElemTransform = Sphere.GetTransform();
313 Вызывает ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D)
314 Если (bRegenerateCurveLists)
316   Записывает в RenderData.Transform значение ElemTransform
318 Объявляет — float Radius = PhysicsData->ExternalScale3D.GetAbsMin() * Sphere.Radius;
319 Вызывает UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, FVector3f::Zero(), FVector3f::UnitX(), FVector3f::UnitY(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
323 Вызывает UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, FVector3f::Zero(), FVector3f::UnitX(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
327 Вызывает UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, FVector3f::Zero(), FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
```

<a id="sym-671707"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402::__anondc20c4e70502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 320 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402::__anondc20c4e70502(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 320–322

```
320 Захват лямбды — [&]
321 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671708"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402::__anondc20c4e70602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 324 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402::__anondc20c4e70602(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 324–326

```
324 Захват лямбды — [&]
325 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671709"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402::__anondc20c4e70702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 328 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70402::__anondc20c4e70702(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 328–330

```
328 Захват лямбды — [&]
329 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform * LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671710"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 353 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70802(int32 UnusedIndex, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 353–369

```
352 Захват лямбды — [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index]
354 Объявляет — const FKBoxElem& Box = AggGeom.BoxElems[Index];
355 Объявляет — FTransform ElemTransform = Box.GetTransform();
356 Вызывает ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D)
357 Если (bRegenerateCurveLists)
359   Записывает в RenderData.Transform значение ElemTransform
361 Объявляет — FVector3f HalfDimensions( PhysicsData->ExternalScale3D.X * Box.X * 0.5f, PhysicsData->ExternalScale3D.Y * Box.Y * 0.5f, PhysicsData->ExternalScale3D.Z * Box.Z * 0.5f);
365 Вызывает UE::Geometry::GenerateBoxSegments<float>(HalfDimensions, FVector3f::Zero(), FVector3f::UnitX(), FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
```

<a id="sym-671711"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70802::__anondc20c4e70902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 366 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70802::__anondc20c4e70902(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 366–368

```
366 Захват лямбды — [&]
367 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671712"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 391 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02(int32 UnusedIndex, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 391–447

```
390 Захват лямбды — [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index]
392 Объявляет — const FKSphylElem& Capsule = AggGeom.SphylElems[Index];
393 Объявляет — FTransform ElemTransform = Capsule.GetTransform();
394 Вызывает ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D)
395 Если (bRegenerateCurveLists)
397   Записывает в RenderData.Transform значение ElemTransform
398 Объявляет — const float HalfLength = Capsule.GetScaledCylinderLength(PhysicsData->ExternalScale3D) * .5f;
399 Объявляет — const float Radius = Capsule.GetScaledRadius(PhysicsData->ExternalScale3D);
400 Объявляет — FVector3f Top(0, 0, HalfLength), Bottom(0, 0, -HalfLength);
403 Вызывает UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, Top, FVector3f::UnitX(), FVector3f::UnitY(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
407 Вызывает UE::Geometry::GenerateCircleSegments<float>(CircleSteps, Radius, Bottom, FVector3f::UnitX(), FVector3f::UnitY(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
413 Вызывает UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, PI, Top, FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
417 Вызывает UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, PI, Top, FVector3f::UnitX(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
423 Вызывает UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, -PI, Bottom, FVector3f::UnitY(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
427 Вызывает UE::Geometry::GenerateArcSegments<float>(CircleSteps, Radius, 0.0, -PI, Bottom, FVector3f::UnitX(), FVector3f::UnitZ(), UE::Geometry::FTransformSRT3f(), [&](const FVector3f& A, const FVector3f& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
433 Цикл — for (int k = 0; k < 2; ++k)
435   Объявляет — FVector A, B;
437   Объявляет — FVector DX = (k < 1) ? FVector(-Radius, 0, 0) : FVector(Radius, 0, 0);
438   Записывает в A значение (FVector)Top + DX
439   Записывает в B значение (FVector)Bottom + DX
440   Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
442   Объявляет — FVector DY = (k < 1) ? FVector(0, -Radius, 0) : FVector(0, Radius, 0);
443   Записывает в A значение (FVector)Top + DY
444   Записывает в B значение (FVector)Bottom + DY
445   Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671713"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 404 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70b02(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 404–406

```
404 Захват лямбды — [&]
405 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671714"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 408 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70c02(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 408–410

```
408 Захват лямбды — [&]
409 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671715"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 414 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70d02(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 414–416

```
414 Захват лямбды — [&]
415 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671716"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 418 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70e02(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 418–420

```
418 Захват лямбды — [&]
419 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671717"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 424 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e70f02(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 424–426

```
424 Захват лямбды — [&]
425 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671718"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e71002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 428 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e70a02::__anondc20c4e71002(const FVector3f& A, const FVector3f& B)
```

Лямбда AST · строки 428–430

```
428 Захват лямбды — [&]
429 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671719"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 468 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71102(int32 UnusedIndex, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 468–486

```
467 Захват лямбды — [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index]
469 Объявляет — const FKConvexElem& Convex = AggGeom.ConvexElems[Index];
470 Объявляет — FTransform ElemTransform = Convex.GetTransform();
471 Вызывает ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D)
472 Вызывает ElemTransform.MultiplyScale3D(PhysicsData->ExternalScale3D)
473 Если (bRegenerateCurveLists)
475   Записывает в RenderData.Transform значение ElemTransform
476 Объявляет — int32 NumTriangles = Convex.IndexData.Num() / 3;
477 Цикл — for (int32 k = 0; k < NumTriangles; ++k)
479   Объявляет — FVector A = Convex.VertexData[Convex.IndexData[3 * k]];
480   Объявляет — FVector B = Convex.VertexData[Convex.IndexData[3 * k + 1]];
481   Объявляет — FVector C = Convex.VertexData[Convex.IndexData[3 * k + 2]];
482   Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
483   Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)B, (FVector)C, Color)
484   Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)C, (FVector)A, Color)
```

<a id="sym-671720"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 507 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71202(int32 UnusedIndex, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 507–540

```
506 Захват лямбды — [this, bRegenerateCurveLists, &StoreCurve, &RenderData, &AggGeom, &Color, CircleSteps, PrimIndex, &GobalCurveIndex, Index]
508 Объявляет — const FKLevelSetElem& LevelSet = AggGeom.LevelSetElems[Index];
510 Объявляет — FTransform ElemTransform = LevelSet.GetTransform();
511 Вызывает ElemTransform.ScaleTranslation(PhysicsData->ExternalScale3D)
512 Вызывает ElemTransform.MultiplyScale3D(PhysicsData->ExternalScale3D)
513 Если (bRegenerateCurveLists)
515   Записывает в RenderData.Transform значение ElemTransform
517 Объявляет — auto GenerateBoxSegmentsFromFBox = [&](const FBox& Box) { const FVector3d Center = Box.GetCenter(); const FVector3d HalfDimensions = 0.5 * (Box.Max - Box.Min); UE::Geometry::GenerateBoxSegments<double>(HalfDimensions, Center, FVector3d::UnitX(), FVector3d::UnitY(), FVector3d::UnitZ(), UE::Geometry::FTransformSRT3d(), [&](const FVector3d& A, const FVector3d& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); }); };
528 Объявляет — const FBox TotalGridBox = LevelSet.UntransformedAABB();
529 Вызывает GenerateBoxSegmentsFromFBox(TotalGridBox)
531 Объявляет — TArray<FBox> CellBoxes;
532 Объявляет — const double Threshold = UE_KINDA_SMALL_NUMBER;
533 Вызывает LevelSet.GetInteriorGridCells(CellBoxes, Threshold)
535 Перебор — for (const FBox& CellBox : CellBoxes)
537   Вызывает GenerateBoxSegmentsFromFBox(CellBox)
```

<a id="sym-671721"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71202::__anondc20c4e71302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 518 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71202::__anondc20c4e71302(const FBox& Box)
```

Лямбда AST · строки 518–526

```
517 Захват лямбды — [&]
519 Объявляет — const FVector3d Center = Box.GetCenter();
520 Объявляет — const FVector3d HalfDimensions = 0.5 * (Box.Max - Box.Min);
522 Вызывает UE::Geometry::GenerateBoxSegments<double>(HalfDimensions, Center, FVector3d::UnitX(), FVector3d::UnitY(), FVector3d::UnitZ(), UE::Geometry::FTransformSRT3d(), [&](const FVector3d& A, const FVector3d& B) { StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color); })
```

<a id="sym-671722"></a>

## UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71202::__anondc20c4e71302::__anondc20c4e71402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 523 · function

```
UCollisionPrimitivesMechanic::RebuildDrawables::__anondc20c4e71202::__anondc20c4e71302::__anondc20c4e71402(const FVector3d& A, const FVector3d& B)
```

Лямбда AST · строки 523–525

```
523 Захват лямбды — [&]
524 Вызывает StoreCurve(RenderData, LinesOut, PrimIndex, GobalCurveIndex++, ElemTransform* LocalToWorldTransform, (FVector)A, (FVector)B, Color)
```

<a id="sym-671723"></a>

## UCollisionPrimitivesMechanic::UpdateDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 556 · function

```
void UCollisionPrimitivesMechanic::UpdateDrawables()
```

AST · строки 556–570

```
558 Вызывает UpdateGizmoLocation()
559 Вызывает UpdateGizmoVisibility()
561 Цикл — for (int32 PrimIndex = 0; PrimIndex < PrimitiveRenderData.Num(); ++PrimIndex)
563   Записывает в PrimitiveRenderData[PrimIndex].RenderColor значение SelectedPrimitiveIDs.Contains(PrimIndex) ? SelectedColor : NormalSegmentColor
565   Перебор — for (int32 CurveId : PrimitiveToCurveLookup[PrimIndex])
567     Вызывает DrawnPrimitiveEdges->SetLineColor(CurveId, PrimitiveRenderData[PrimIndex].RenderColor)
```

<a id="sym-671724"></a>

## UCollisionPrimitivesMechanic::IntervalGizmoValueChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 573 · function

```
void UCollisionPrimitivesMechanic::IntervalGizmoValueChanged(UIntervalGizmo * IntervalGizmo,const FVector & Direction,float Value)
```

AST · строки 573–609

```
575 Если (SelectedPrimitiveIDs.Num() == 0 || !bGizmoBeingDragged)
577   Завершает вызов без значения
580 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
582 Перебор — for (int32 PrimitiveID : SelectedPrimitiveIDs)
584   Объявляет — FKShapeElem* Prim = AggGeom.GetElement(PrimitiveID);
586   Выбор ветви — switch (Prim->GetShapeType())
588     Ветка EAggCollisionShape::Sphere
589       Выходит из ближайшего цикла или switch — break;
590     Ветка EAggCollisionShape::Box
591       Вызывает SetBoxShapeFromIntervals(StaticCast<FKBoxElem*>(Prim))
592       Выходит из ближайшего цикла или switch — break;
593     Ветка EAggCollisionShape::Sphyl
594       Вызывает SetCapsuleShapeFromIntervals(StaticCast<FKSphylElem*>(Prim))
595       Выходит из ближайшего цикла или switch — break;
596     Ветка EAggCollisionShape::Convex
597       Выходит из ближайшего цикла или switch — break;
598     Ветка EAggCollisionShape::LevelSet
599       Выходит из ближайшего цикла или switch — break;
600     Ветка default
601       Вызывает ensure(false)
603   Операция — ;
606 Вызывает RebuildDrawables(false)
608 Вызывает OnCollisionGeometryChanged.Broadcast()
```

<a id="sym-671725"></a>

## UCollisionPrimitivesMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 612 · function

```
void UCollisionPrimitivesMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

AST · строки 612–622

```
614 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(CollisionPrimitivesMechanicLocals::CollisionPrimitiveMovementTransactionText)
615 Записывает в PrimitivePreTransform значение MakeShared<FKAggregateGeom>(PhysicsData->AggGeom)
617 Записывает в GizmoStartPosition значение Proxy->GetTransform().GetTranslation()
618 Записывает в GizmoStartRotation значение Proxy->GetTransform().GetRotation()
619 Записывает в GizmoStartScale значение Proxy->GetTransform().GetScale3D()
621 Записывает в bGizmoBeingDragged значение true
```

<a id="sym-671726"></a>

## UCollisionPrimitivesMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 624 · function

```
void UCollisionPrimitivesMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 624–704

```
626 Если (SelectedPrimitiveIDs.Num() == 0 || !bGizmoBeingDragged)
628   Завершает вызов без значения
631 Если (Proxy->bSetPivotMode)
633   Завершает вызов без значения
636 Объявляет — FTransform LocalTransform = Transform * LocalToWorldTransform.Inverse();
639 Объявляет — UE::Geometry::FQuaterniond DeltaRotation = (UE::Geometry::FQuaterniond) ( LocalToWorldTransform.InverseTransformRotation( Transform.GetRotation() ) * LocalToWorldTransform.InverseTransformRotation( GizmoStartRotation) .Inverse() );
640 Объявляет — FVector DeltaScale = Transform.GetScale3D() / GizmoStartScale;
642 Объявляет — UE::Geometry::FTransformSRT3d DeltaTransform;
643 Вызывает DeltaTransform.SetScale((FVector3d)DeltaScale)
644 Вызывает DeltaTransform.SetRotation((UE::Geometry::FQuaterniond)DeltaRotation)
645 Вызывает DeltaTransform.SetTranslation( (FVector3d)LocalToWorldTransform.InverseTransformPosition(Transform.GetLocation()) - (FVector3d)LocalToWorldTransform.InverseTransformPosition(GizmoStartPosition))
647 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
648 Объявляет — FKAggregateGeom& PreTransformAggGeom = *PrimitivePreTransform;
650 Перебор — for (int32 PrimitiveID : SelectedPrimitiveIDs)
652   Объявляет — FKShapeElem* Prim = AggGeom.GetElement(PrimitiveID);
653   Объявляет — FKShapeElem* PreTransformPrim = PreTransformAggGeom.GetElement(PrimitiveID);
655   Объявляет — FTransform& ElemTM = PrimitiveRenderData[PrimitiveID].Transform;
657   Выбор ветви — switch (Prim->GetShapeType())
659     Ветка EAggCollisionShape::Sphere
660       Записывает в ElemTM значение StaticCast<FKSphereElem*>(PreTransformPrim)->GetTransform()
661       Вызывает ElemTM.Accumulate(DeltaTransform, ScalarRegister(1.0))
662       Вызывает ElemTM.NormalizeRotation()
663       Записывает в StaticCast<FKSphereElem*>(Prim)->Radius значение StaticCast<FKSphereElem*>(PreTransformPrim)->Radius * ElemTM.GetScale3D().GetAbsMax()
664       Вызывает ElemTM.SetScale3D(FVector::One())
665       Вызывает StaticCast<FKSphereElem*>(Prim)->SetTransform(ElemTM)
666       Выходит из ближайшего цикла или switch — break;
667     Ветка EAggCollisionShape::Box
668       Записывает в ElemTM значение StaticCast<FKBoxElem*>(PreTransformPrim)->GetTransform()
669       Вызывает ElemTM.Accumulate(DeltaTransform, ScalarRegister(1.0))
670       Вызывает ElemTM.NormalizeRotation()
671       Вызывает SetBoxShapeFromIntervals(StaticCast<FKBoxElem*>(Prim))
672       Вызывает ElemTM.SetScale3D(FVector::One())
673       Вызывает StaticCast<FKBoxElem*>(Prim)->SetTransform(ElemTM)
674       Выходит из ближайшего цикла или switch — break;
675     Ветка EAggCollisionShape::Sphyl
676       Записывает в ElemTM значение StaticCast<FKSphylElem*>(PreTransformPrim)->GetTransform()
677       Вызывает ElemTM.Accumulate(DeltaTransform, ScalarRegister(1.0))
678       Вызывает ElemTM.NormalizeRotation()
679       Вызывает SetCapsuleShapeFromIntervals(StaticCast<FKSphylElem*>(Prim))
680       Вызывает ElemTM.SetScale3D(FVector::One())
681       Вызывает StaticCast<FKSphylElem*>(Prim)->SetTransform(ElemTM)
682       Выходит из ближайшего цикла или switch — break;
683     Ветка EAggCollisionShape::Convex
684       Записывает в ElemTM значение StaticCast<FKConvexElem*>(PreTransformPrim)->GetTransform()
685       Вызывает ElemTM.Accumulate(DeltaTransform, ScalarRegister(1.0))
686       Вызывает ElemTM.NormalizeRotation()
687       Вызывает StaticCast<FKConvexElem*>(Prim)->SetTransform(ElemTM)
688       Выходит из ближайшего цикла или switch — break;
689     Ветка EAggCollisionShape::LevelSet
690       Записывает в ElemTM значение StaticCast<FKLevelSetElem*>(PreTransformPrim)->GetTransform()
691       Вызывает ElemTM.Accumulate(DeltaTransform, ScalarRegister(1.0))
692       Вызывает ElemTM.NormalizeRotation()
693       Вызывает StaticCast<FKLevelSetElem*>(Prim)->SetTransform(ElemTM)
694       Выходит из ближайшего цикла или switch — break;
695     Ветка default
696       Вызывает ensure(false)
698   Операция — ;
701 Вызывает RebuildDrawables(false)
703 Вызывает OnCollisionGeometryChanged.Broadcast()
```

<a id="sym-671727"></a>

## UCollisionPrimitivesMechanic::SetBoxShapeFromIntervals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 706 · function

```
void UCollisionPrimitivesMechanic::SetBoxShapeFromIntervals(FKBoxElem * BoxElem) const
```

AST · строки 706–712

```
708 Объявляет — FVector ExternalScale = GetSafeAbsScale(LocalToWorldTransform.GetScale3D());
709 Записывает в BoxElem->X значение FMath::Abs(BoxXIntervalSource->GetParameter() * 2 / ExternalScale.X)
710 Записывает в BoxElem->Y значение FMath::Abs(BoxYIntervalSource->GetParameter() * 2 / ExternalScale.Y)
711 Записывает в BoxElem->Z значение FMath::Abs(BoxZIntervalSource->GetParameter() * 2 / ExternalScale.Z)
```

<a id="sym-671728"></a>

## UCollisionPrimitivesMechanic::SetCapsuleShapeFromIntervals

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 714 · function

```
void UCollisionPrimitivesMechanic::SetCapsuleShapeFromIntervals(FKSphylElem * CapsuleElem) const
```

AST · строки 714–719

```
716 Объявляет — FVector ExternalScale = GetSafeAbsScale(LocalToWorldTransform.GetScale3D());
717 Записывает в CapsuleElem->Radius значение FMath::Abs(CapsuleRadiusIntervalSource->GetParameter() / FMath::Max(ExternalScale.X, ExternalScale.Y))
718 Записывает в CapsuleElem->Length значение FMath::Abs(CapsuleLengthIntervalSource->GetParameter() * 2 / ExternalScale.Z)
```

<a id="sym-671729"></a>

## UCollisionPrimitivesMechanic::GetSafeAbsScale

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 721 · function

```
FVector3d UCollisionPrimitivesMechanic::GetSafeAbsScale(FVector3d Scale3D) const
```

AST · строки 721–727

```
723 Записывает в Scale3D.X значение FMath::Max(FMathd::ZeroTolerance, FMath::Abs(Scale3D.X))
724 Записывает в Scale3D.Y значение FMath::Max(FMathd::ZeroTolerance, FMath::Abs(Scale3D.Y))
725 Записывает в Scale3D.Z значение FMath::Max(FMathd::ZeroTolerance, FMath::Abs(Scale3D.Z))
726 Возвращает Scale3D
```

<a id="sym-671730"></a>

## UCollisionPrimitivesMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 729 · function

```
void UCollisionPrimitivesMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

AST · строки 729–782

```
731 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
732 Перебор — for (int32 PrimitiveID : SelectedPrimitiveIDs)
734   Объявляет — FKShapeElem* Prim = AggGeom.GetElement(PrimitiveID);
735   Объявляет — FTransform& ElemTM = PrimitiveRenderData[PrimitiveID].Transform;
736   Выбор ветви — switch (Prim->GetShapeType())
738     Ветка EAggCollisionShape::Sphere
739       Вызывает StaticCast<FKSphereElem*>(Prim)->SetTransform(ElemTM)
740       Обновляет StaticCast<FKSphereElem*>(Prim)->Radius операцией *= с ElemTM.GetScale3D().GetAbsMax()
741       Выходит из ближайшего цикла или switch — break;
742     Ветка EAggCollisionShape::Box
743       Вызывает StaticCast<FKBoxElem*>(Prim)->SetTransform(ElemTM)
744       Вызывает SetBoxShapeFromIntervals(StaticCast<FKBoxElem*>(Prim))
745       Выходит из ближайшего цикла или switch — break;
746     Ветка EAggCollisionShape::Sphyl
747       Вызывает StaticCast<FKSphylElem*>(Prim)->SetTransform(ElemTM)
748       Вызывает SetCapsuleShapeFromIntervals(StaticCast<FKSphylElem*>(Prim))
749       Выходит из ближайшего цикла или switch — break;
750     Ветка EAggCollisionShape::Convex
751       Вызывает StaticCast<FKConvexElem*>(Prim)->SetTransform(ElemTM)
752       Выходит из ближайшего цикла или switch — break;
753     Ветка EAggCollisionShape::LevelSet
754       Вызывает StaticCast<FKLevelSetElem*>(Prim)->SetTransform(ElemTM)
755       Выходит из ближайшего цикла или switch — break;
756     Ветка default
757       Вызывает ensure(false)
759   Операция — ;
762 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicGeometryChange>( PrimitivePreTransform, MakeShared<FKAggregateGeom>(PhysicsData->AggGeom), CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveMovementTransactionText)
768 Вызывает OnCollisionGeometryChanged.Broadcast()
774 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
776 Вызывает RebuildDrawables(true)
780 Вызывает PrimitivePreTransform.Reset()
781 Записывает в bGizmoBeingDragged значение false
```

<a id="sym-671731"></a>

## UCollisionPrimitivesMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 784 · function

```
bool UCollisionPrimitivesMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

AST · строки 784–795

```
786 Объявляет — FGeometrySet3::FNearest Nearest;
789 Если (GeometrySet.FindNearestCurveToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
791   Записывает в ResultOut значение FInputRayHit(Nearest.RayParam)
792   Возвращает true
794 Возвращает false
```

<a id="sym-671732"></a>

## UCollisionPrimitivesMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 797 · function

```
FInputRayHit UCollisionPrimitivesMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 797–807

```
799 Объявляет — FInputRayHit Result;
800 Если (HitTest(ClickPos, Result))
802   Возвращает Result
806 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-671733"></a>

## UCollisionPrimitivesMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 809 · function

```
void UCollisionPrimitivesMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 809–861

```
811 Объявляет — using namespace CollisionPrimitivesMechanicLocals;
813 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(CollisionPrimitiveSelectionTransactionText)
815 Объявляет — const TSet<int32> PreClickSelection = SelectedPrimitiveIDs;
817 Объявляет — FGeometrySet3::FNearest Nearest;
818 Если (GeometrySet.FindNearestCurveToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
820   Если (ShouldAddToSelectionFunc())
822     Если (ShouldRemoveFromSelectionFunc())
824       Вызывает Toggle(SelectedPrimitiveIDs, TSet<int>{CurveToPrimitiveLookup[Nearest.ID]})
826     Иначе
828       Вызывает SelectedPrimitiveIDs.Add(CurveToPrimitiveLookup[Nearest.ID])
831   Иначе
831     Если (ShouldRemoveFromSelectionFunc())
833       Вызывает SelectedPrimitiveIDs.Remove(CurveToPrimitiveLookup[Nearest.ID])
835     Иначе
838       Записывает в SelectedPrimitiveIDs значение TSet<int>{ CurveToPrimitiveLookup[Nearest.ID] }
841 Иначе
843   Вызывает SelectedPrimitiveIDs.Empty()
846 Вызывает UpdateDrawables()
848 Если (!IsEqual(PreClickSelection, SelectedPrimitiveIDs))
850   Вызывает checkSlow(CurrentActiveProxy)
851   Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
852   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreClickSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitiveDeselectionTransactionText)
854   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitiveSelectionTransactionText)
856   Вызывает UpdateGizmoLocation()
857   Вызывает OnSelectionChanged.Broadcast()
860 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-671734"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 863 · function

```
void UCollisionPrimitivesMechanic::UpdateGizmoLocation()
```

AST · строки 863–938

```
865 Если (!TranslateTransformGizmo || !SphereTransformGizmo || !BoxTransformGizmo || !CapsuleTransformGizmo || !FullTransformGizmo)
867   Завершает вызов без значения
870 Объявляет — FVector3d NewGizmoLocation(0, 0, 0);
872 Объявляет — auto ForAllGizmos = [this](TFunction<void(UCombinedTransformGizmo& Gizmo)> GizmoFunc) { GizmoFunc(*TranslateTransformGizmo); GizmoFunc(*SphereTransformGizmo); GizmoFunc(*BoxTransformGizmo); GizmoFunc(*CapsuleTransformGizmo); GizmoFunc(*FullTransformGizmo); };
881 Если (SelectedPrimitiveIDs.Num() == 0)
883   Вызывает ForAllGizmos([](UCombinedTransformGizmo& Gizmo) { Gizmo.ReinitializeGizmoTransform(FTransform()); })
888 Иначе
890   Перебор — for (int32 PrimitiveID : SelectedPrimitiveIDs)
892     Обновляет NewGizmoLocation операцией += с PrimitiveRenderData[PrimitiveID].Transform.GetLocation()
894   Обновляет NewGizmoLocation операцией /= с (double)SelectedPrimitiveIDs.Num()
897 Объявляет — FQuat GizmoRotation = LocalToWorldTransform.GetRotation();
900 Если (SelectedPrimitiveIDs.Num() == 1)
902   Объявляет — const int32 SelectedPrimitiveID = *SelectedPrimitiveIDs.CreateConstIterator();
903   Записывает в GizmoRotation значение (PrimitiveRenderData[SelectedPrimitiveID].Transform * LocalToWorldTransform).GetRotation()
905   Объявляет — FKShapeElem* Shape = PhysicsData->AggGeom.GetElement(SelectedPrimitiveID);
906   Если (Shape->GetShapeType() == EAggCollisionShape::Box)
908     Объявляет — FKBoxElem* BoxElem = StaticCast<FKBoxElem*>(Shape);
909     Объявляет — FVector ExternalScale = GetSafeAbsScale(LocalToWorldTransform.GetScale3D());
910     Вызывает BoxXIntervalSource->SetParameter(BoxElem->X * .5 * ExternalScale.X)
911     Вызывает BoxYIntervalSource->SetParameter(BoxElem->Y * .5 * ExternalScale.Y)
912     Вызывает BoxZIntervalSource->SetParameter(BoxElem->Z * .5 * ExternalScale.Z)
914   Если (Shape->GetShapeType() == EAggCollisionShape::Sphyl)
916     Объявляет — FKSphylElem* CapsuleElem = StaticCast<FKSphylElem*>(Shape);
917     Объявляет — FVector ExternalScaleAbs = GetSafeAbsScale(LocalToWorldTransform.GetScale3D());
918     Объявляет — const float RadiusScale = FMath::Max(ExternalScaleAbs.X, ExternalScaleAbs.Y);
919     Вызывает CapsuleRadiusIntervalSource->SetParameter(CapsuleElem->Radius * RadiusScale)
920     Вызывает CapsuleLengthIntervalSource->SetParameter(CapsuleElem->Length * .5 * ExternalScaleAbs.Z)
924 Вызывает UpdateGizmoVisibility()
926 Объявляет — FTransform NewTransform(GizmoRotation, LocalToWorldTransform.TransformPosition((FVector)NewGizmoLocation));
927 Вызывает ForAllGizmos([&NewTransform](UCombinedTransformGizmo& Gizmo) { Gizmo.ReinitializeGizmoTransform(NewTransform); })
933 Вызывает ForAllGizmos([](UCombinedTransformGizmo& Gizmo) { FVector GizmoScale{ 1.0, 1.0, 1.0 }; Gizmo.SetNewChildScale(GizmoScale); })
```

<a id="sym-671735"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 873 · function

```
UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71502(TFunction<void(UCombinedTransformGizmo& Gizmo)> GizmoFunc)
```

Лямбда AST · строки 873–879

```
872 Захват лямбды — [this]
874 Вызывает GizmoFunc(*TranslateTransformGizmo)
875 Вызывает GizmoFunc(*SphereTransformGizmo)
876 Вызывает GizmoFunc(*BoxTransformGizmo)
877 Вызывает GizmoFunc(*CapsuleTransformGizmo)
878 Вызывает GizmoFunc(*FullTransformGizmo)
```

<a id="sym-671736"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 884 · function

```
UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71602(UCombinedTransformGizmo& Gizmo)
```

Лямбда AST · строки 884–886

```
883 Захват лямбды — []
885 Вызывает Gizmo.ReinitializeGizmoTransform(FTransform())
```

<a id="sym-671737"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 928 · function

```
UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71702(UCombinedTransformGizmo& Gizmo)
```

Лямбда AST · строки 928–930

```
927 Захват лямбды — [&NewTransform]
929 Вызывает Gizmo.ReinitializeGizmoTransform(NewTransform)
```

<a id="sym-671738"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 934 · function

```
UCollisionPrimitivesMechanic::UpdateGizmoLocation::__anondc20c4e71802(UCombinedTransformGizmo& Gizmo)
```

Лямбда AST · строки 934–937

```
933 Захват лямбды — []
935 Объявляет — FVector GizmoScale{ 1.0, 1.0, 1.0 };
936 Вызывает Gizmo.SetNewChildScale(GizmoScale)
```

<a id="sym-671739"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 941 · function

```
void UCollisionPrimitivesMechanic::UpdateGizmoVisibility()
```

AST · строки 941–1004

```
943 Если (!TranslateTransformGizmo || !SphereTransformGizmo || !BoxTransformGizmo || !CapsuleTransformGizmo || !FullTransformGizmo)
945   Завершает вызов без значения
948 Объявляет — auto ForAllGizmos = [this](TFunction<void(UCombinedTransformGizmo& Gizmo)> GizmoFunc) { GizmoFunc(*TranslateTransformGizmo); GizmoFunc(*SphereTransformGizmo); GizmoFunc(*BoxTransformGizmo); GizmoFunc(*CapsuleTransformGizmo); GizmoFunc(*FullTransformGizmo); };
956 Вызывает ForAllGizmos([](UCombinedTransformGizmo& Gizmo) { Gizmo.SetVisibility(false); })
961 Вызывает BoxIntervalGizmo->SetVisibility(false)
962 Вызывает CapsuleIntervalGizmo->SetVisibility(false)
963 Записывает в CurrentActiveProxy значение TranslateTransformProxy
965 Если (!(bIsDraggingRectangle || SelectedPrimitiveIDs.IsEmpty() || (ShouldHideGizmo.IsBound() && ShouldHideGizmo.Execute())))
968   Если (SelectedPrimitiveIDs.Num() == 1)
970     Объявляет — const int32 PrimitiveID = *SelectedPrimitiveIDs.CreateConstIterator();
971     Выбор ветви — switch (PrimitiveRenderData[PrimitiveID].ShapeType)
973       Ветка EAggCollisionShape::Sphere
974         Вызывает SphereTransformGizmo->SetVisibility(true)
975         Записывает в CurrentActiveProxy значение SphereTransformProxy
976         Выходит из ближайшего цикла или switch — break;
977       Ветка EAggCollisionShape::Box
978         Вызывает BoxTransformGizmo->SetVisibility(true)
979         Вызывает BoxIntervalGizmo->SetVisibility(true)
980         Записывает в CurrentActiveProxy значение BoxTransformProxy
981         Выходит из ближайшего цикла или switch — break;
982       Ветка EAggCollisionShape::Sphyl
983         Вызывает CapsuleTransformGizmo->SetVisibility(true)
984         Вызывает CapsuleIntervalGizmo->SetVisibility(true)
985         Записывает в CurrentActiveProxy значение CapsuleTransformProxy
986         Выходит из ближайшего цикла или switch — break;
987       Ветка EAggCollisionShape::Convex
988         Вызывает FullTransformGizmo->SetVisibility(true)
989         Записывает в CurrentActiveProxy значение FullTransformProxy
990         Выходит из ближайшего цикла или switch — break;
991       Ветка EAggCollisionShape::LevelSet
992         Вызывает FullTransformGizmo->SetVisibility(true)
993         Записывает в CurrentActiveProxy значение FullTransformProxy
994         Выходит из ближайшего цикла или switch — break;
995       Ветка default
996         Вызывает ensure(false)
999   Иначе
1001     Вызывает TranslateTransformGizmo->SetVisibility(true)
```

<a id="sym-671740"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoVisibility::__anondc20c4e71902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 949 · function

```
UCollisionPrimitivesMechanic::UpdateGizmoVisibility::__anondc20c4e71902(TFunction<void(UCombinedTransformGizmo& Gizmo)> GizmoFunc)
```

Лямбда AST · строки 949–955

```
948 Захват лямбды — [this]
950 Вызывает GizmoFunc(*TranslateTransformGizmo)
951 Вызывает GizmoFunc(*SphereTransformGizmo)
952 Вызывает GizmoFunc(*BoxTransformGizmo)
953 Вызывает GizmoFunc(*CapsuleTransformGizmo)
954 Вызывает GizmoFunc(*FullTransformGizmo)
```

<a id="sym-671741"></a>

## UCollisionPrimitivesMechanic::UpdateGizmoVisibility::__anondc20c4e71a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 957 · function

```
UCollisionPrimitivesMechanic::UpdateGizmoVisibility::__anondc20c4e71a02(UCombinedTransformGizmo& Gizmo)
```

Лямбда AST · строки 957–959

```
956 Захват лямбды — []
958 Вызывает Gizmo.SetVisibility(false)
```

<a id="sym-671742"></a>

## UCollisionPrimitivesMechanic::DeselectPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1007 · function

```
bool UCollisionPrimitivesMechanic::DeselectPrimitive(int32 PrimitiveID)
```

AST · строки 1007–1010

```
1009 Возвращает SelectedPrimitiveIDs.Remove(PrimitiveID) != 0
```

<a id="sym-671743"></a>

## UCollisionPrimitivesMechanic::SelectPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1012 · function

```
void UCollisionPrimitivesMechanic::SelectPrimitive(int32 PrimitiveID)
```

Передаёт управление SelectedPrimitiveIDs.Add с аргументами PrimitiveID. Сам вызов записан как отдельная инструкция.

AST · строки 1012–1015

```
1014 Вызывает SelectedPrimitiveIDs.Add(PrimitiveID)
```

<a id="sym-671744"></a>

## UCollisionPrimitivesMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1017 · function

```
FInputRayHit UCollisionPrimitivesMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 1017–1022

```
1019 Объявляет — FInputRayHit Result;
1020 Вызывает HitTest(PressPos, Result)
1021 Возвращает Result
```

<a id="sym-671745"></a>

## UCollisionPrimitivesMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1024 · function

```
void UCollisionPrimitivesMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnUpdateHover с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 1024–1027

```
1026 Вызывает OnUpdateHover(DevicePos)
```

<a id="sym-671746"></a>

## UCollisionPrimitivesMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1029 · function

```
void UCollisionPrimitivesMechanic::ClearHover()
```

AST · строки 1029–1039

```
1031 Если (HoveredPrimitiveID >= 0)
1033   Цикл — for (int32 CurveId = PrimitiveRenderData[HoveredPrimitiveID].LineIndexStart; CurveId < PrimitiveRenderData[HoveredPrimitiveID].LineIndexEnd; ++CurveId)
1035     Вызывает DrawnPrimitiveEdges->SetLineColor(CurveId, PreHoverPrimitiveColor)
1037   Записывает в HoveredPrimitiveID значение -1
```

<a id="sym-671747"></a>

## UCollisionPrimitivesMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1041 · function

```
bool UCollisionPrimitivesMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1041–1074

```
1043 Объявляет — FGeometrySet3::FNearest Nearest;
1046 Если (GeometrySet.FindNearestCurveToRay((FRay3d)DevicePos.WorldRay, Nearest, GeometrySetToleranceTest))
1049   Если (Nearest.ID != HoveredPrimitiveID)
1051     Вызывает ClearHover()
1052     Записывает в HoveredPrimitiveID значение CurveToPrimitiveLookup[Nearest.ID]
1053     Если (SelectedPrimitiveIDs.Contains(HoveredPrimitiveID))
1055       Записывает в PreHoverPrimitiveColor значение SelectedColor
1057     Иначе
1059       Записывает в PreHoverPrimitiveColor значение PrimitiveRenderData[HoveredPrimitiveID].RenderColor
1061     Цикл — for (int32 CurveId = PrimitiveRenderData[HoveredPrimitiveID].LineIndexStart; CurveId < PrimitiveRenderData[HoveredPrimitiveID].LineIndexEnd; ++CurveId)
1063       Вызывает DrawnPrimitiveEdges->SetLineColor(CurveId, HoverColor)
1067 Иначе
1070   Возвращает false
1073 Возвращает true
```

<a id="sym-671748"></a>

## UCollisionPrimitivesMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1076 · function

```
void UCollisionPrimitivesMechanic::OnEndHover()
```

Передаёт управление ClearHover без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1076–1079

```
1078 Вызывает ClearHover()
```

<a id="sym-671749"></a>

## UCollisionPrimitivesMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1082 · function

```
void UCollisionPrimitivesMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 1082–1095

```
1084 Выбор ветви — switch (ModifierID)
1086   Ветка ShiftModifierID
1087     Записывает в bShiftToggle значение bIsOn
1088     Выходит из ближайшего цикла или switch — break;
1089   Ветка CtrlModifierID
1090     Записывает в bCtrlToggle значение bIsOn
1091     Выходит из ближайшего цикла или switch — break;
1092   Ветка default
1093     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-671750"></a>

## UCollisionPrimitivesMechanic::OnDragRectangleStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1098 · function

```
void UCollisionPrimitivesMechanic::OnDragRectangleStarted()
```

AST · строки 1098–1106

```
1100 Объявляет — using namespace CollisionPrimitivesMechanicLocals;
1102 Записывает в PreDragSelection значение SelectedPrimitiveIDs
1103 Записывает в bIsDraggingRectangle значение true
1104 Вызывает UpdateGizmoVisibility()
1105 Вызывает LongTransactions.Open(CollisionPrimitiveSelectionTransactionText, GetParentTool()->GetToolManager())
```

<a id="sym-671751"></a>

## UCollisionPrimitivesMechanic::OnDragRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1108 · function

```
void UCollisionPrimitivesMechanic::OnDragRectangleChanged(const FCameraRectangle & Rectangle)
```

AST · строки 1108–1146

```
1110 Объявляет — using namespace CollisionPrimitivesMechanicLocals;
1112 Объявляет — TSet<int> CurveSelection, PrimitiveSelection;
1113 Вызывает GeometrySet.ParallelFindAllCurvesSatisfying([&](const UE::Geometry::FPolyline3d& Segment) { return Rectangle.IsProjectedSegmentIntersectingRectangle(Segment.Start(), Segment.End()); }, CurveSelection)
1118 Перебор — for (int& Entry : CurveSelection)
1120   Вызывает PrimitiveSelection.Add(CurveToPrimitiveLookup[Entry])
1123 Если (ShouldAddToSelectionFunc())
1125   Записывает в SelectedPrimitiveIDs значение PreDragSelection
1126   Если (ShouldRemoveFromSelectionFunc())
1128     Вызывает Toggle(SelectedPrimitiveIDs, PrimitiveSelection)
1130   Иначе
1132     Вызывает SelectedPrimitiveIDs.Append(PrimitiveSelection)
1135 Иначе
1135   Если (ShouldRemoveFromSelectionFunc())
1137     Записывает в SelectedPrimitiveIDs значение PreDragSelection.Difference(PrimitiveSelection)
1139   Иначе
1142     Записывает в SelectedPrimitiveIDs значение PrimitiveSelection
1145 Вызывает UpdateDrawables()
```

<a id="sym-671752"></a>

## UCollisionPrimitivesMechanic::OnDragRectangleChanged::__anondc20c4e71b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1114 · function

```
UCollisionPrimitivesMechanic::OnDragRectangleChanged::__anondc20c4e71b02(const UE::Geometry::FPolyline3d& Segment)
```

Лямбда AST · строки 1114–1116

```
1113 Захват лямбды — [&]
1115 Возвращает Rectangle.IsProjectedSegmentIntersectingRectangle(Segment.Start(), Segment.End())
```

<a id="sym-671753"></a>

## UCollisionPrimitivesMechanic::OnDragRectangleFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1148 · function

```
void UCollisionPrimitivesMechanic::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

AST · строки 1148–1171

```
1150 Объявляет — using namespace CollisionPrimitivesMechanicLocals;
1152 Записывает в bIsDraggingRectangle значение false
1154 Если (!IsEqual(PreDragSelection, SelectedPrimitiveIDs))
1156   Вызывает checkSlow(CurrentActiveProxy)
1157   Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
1158   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreDragSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitiveDeselectionTransactionText)
1160   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitiveSelectionTransactionText)
1163   Вызывает OnSelectionChanged.Broadcast()
1166 Вызывает UpdateGizmoLocation()
1168 Вызывает LongTransactions.Close(GetParentTool()->GetToolManager())
1170 Вызывает UpdateDrawables()
```

<a id="sym-671754"></a>

## UCollisionPrimitivesMechanic::AddSphere

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1173 · function

```
void UCollisionPrimitivesMechanic::AddSphere()
```

AST · строки 1173–1209

```
1177 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
1178 Объявляет — TSharedPtr<FKAggregateGeom> PreAddGeometry = MakeShared<FKAggregateGeom>(PhysicsData->AggGeom);
1180 Вызывает AggGeom.SphereElems.Add(FKSphereElem(MeshBounds.MaxDim()/2.0))
1182 Объявляет — TSet<int32> PreAddSelection = SelectedPrimitiveIDs;
1183 Вызывает SelectedPrimitiveIDs.Empty()
1184 Вызывает SelectedPrimitiveIDs.Add(AggGeom.SphereElems.Num() - 1)
1186 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("AddSphereUndo", "Add Sphere Collision Primitive"))
1189 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicGeometryChange>( PreAddGeometry, MakeShared<FKAggregateGeom>(PhysicsData->AggGeom), CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveMovementTransactionText)
1192 Вызывает OnCollisionGeometryChanged.Broadcast()
1194 Вызывает checkSlow(CurrentActiveProxy)
1195 Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
1196 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreAddSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveDeselectionTransactionText)
1198 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveSelectionTransactionText)
1201 Вызывает OnSelectionChanged.Broadcast()
1203 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
1206 Вызывает RebuildDrawables(true)
1207 Вызывает UpdateGizmoLocation()
1208 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671755"></a>

## UCollisionPrimitivesMechanic::AddBox

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1211 · function

```
void UCollisionPrimitivesMechanic::AddBox()
```

AST · строки 1211–1247

```
1215 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
1216 Объявляет — TSharedPtr<FKAggregateGeom> PreAddGeometry = MakeShared<FKAggregateGeom>(PhysicsData->AggGeom);
1218 Вызывает AggGeom.BoxElems.Add(FKBoxElem(MeshBounds.Dimension(0), MeshBounds.Dimension(1), MeshBounds.Dimension(2)))
1220 Объявляет — TSet<int32> PreAddSelection = SelectedPrimitiveIDs;
1221 Вызывает SelectedPrimitiveIDs.Empty()
1222 Вызывает SelectedPrimitiveIDs.Add(AggGeom.SphereElems.Num() + AggGeom.BoxElems.Num() - 1)
1224 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("AddBoxUndo", "Add Box Collision Primitive"))
1227 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicGeometryChange>( PreAddGeometry, MakeShared<FKAggregateGeom>(PhysicsData->AggGeom), CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveMovementTransactionText)
1230 Вызывает OnCollisionGeometryChanged.Broadcast()
1232 Вызывает checkSlow(CurrentActiveProxy)
1233 Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
1234 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreAddSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveDeselectionTransactionText)
1236 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveSelectionTransactionText)
1239 Вызывает OnSelectionChanged.Broadcast()
1241 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
1244 Вызывает RebuildDrawables(true)
1245 Вызывает UpdateGizmoLocation()
1246 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671756"></a>

## UCollisionPrimitivesMechanic::AddCapsule

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1249 · function

```
void UCollisionPrimitivesMechanic::AddCapsule()
```

AST · строки 1249–1284

```
1253 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
1254 Объявляет — TSharedPtr<FKAggregateGeom> PreAddGeometry = MakeShared<FKAggregateGeom>(PhysicsData->AggGeom);
1256 Вызывает AggGeom.SphylElems.Add(FKSphylElem(FMath::Max(MeshBounds.Dimension(0), MeshBounds.Dimension(1)) / 2.0, MeshBounds.Dimension(2)))
1258 Объявляет — TSet<int32> PreAddSelection = SelectedPrimitiveIDs;
1259 Вызывает SelectedPrimitiveIDs.Empty()
1260 Вызывает SelectedPrimitiveIDs.Add(AggGeom.SphereElems.Num() + AggGeom.BoxElems.Num() + AggGeom.SphylElems.Num() - 1)
1262 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("AddCapsuleUndo", "Add Capsule Collision Primitive"))
1264 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicGeometryChange>( PreAddGeometry, MakeShared<FKAggregateGeom>(PhysicsData->AggGeom), CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveMovementTransactionText)
1267 Вызывает OnCollisionGeometryChanged.Broadcast()
1269 Вызывает checkSlow(CurrentActiveProxy)
1270 Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
1271 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreAddSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveDeselectionTransactionText)
1273 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveSelectionTransactionText)
1276 Вызывает OnSelectionChanged.Broadcast()
1278 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
1281 Вызывает RebuildDrawables(true)
1282 Вызывает UpdateGizmoLocation()
1283 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671757"></a>

## UCollisionPrimitivesMechanic::DuplicateSelectedPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1286 · function

```
void UCollisionPrimitivesMechanic::DuplicateSelectedPrimitive()
```

AST · строки 1286–1393

```
1288 Объявляет — using namespace CollisionPrimitivesMechanicLocals;
1290 Объявляет — TArray<FKSphereElem> NewSphereElems;
1291 Объявляет — TArray<FKBoxElem> NewBoxElems;
1292 Объявляет — TArray<FKSphylElem> NewSphylElems;
1293 Объявляет — TArray<FKConvexElem> NewConvexElems;
1294 Объявляет — TArray<FKLevelSetElem> NewLevelSetElems;
1296 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
1297 Объявляет — TSharedPtr<FKAggregateGeom> PreAddGeometry = MakeShared<FKAggregateGeom>(PhysicsData->AggGeom);
1299 Если (SelectedPrimitiveIDs.IsEmpty())
1301   Завершает вызов без значения
1304 Перебор — for (int32 PrimIndex : SelectedPrimitiveIDs)
1306   Объявляет — const FKShapeElem* Prim = AggGeom.GetElement(PrimIndex);
1307   Выбор ветви — switch (Prim->GetShapeType())
1309     Ветка EAggCollisionShape::Sphere
1310       Вызывает NewSphereElems.Add(FKSphereElem(*StaticCast<const FKSphereElem*>(Prim)))
1311       Выходит из ближайшего цикла или switch — break;
1312     Ветка EAggCollisionShape::Box
1313       Вызывает NewBoxElems.Add(FKBoxElem(*StaticCast<const FKBoxElem*>(Prim)))
1314       Выходит из ближайшего цикла или switch — break;
1315     Ветка EAggCollisionShape::Sphyl
1316       Вызывает NewSphylElems.Add(FKSphylElem(*StaticCast<const FKSphylElem*>(Prim)))
1317       Выходит из ближайшего цикла или switch — break;
1318     Ветка EAggCollisionShape::Convex
1319       Вызывает NewConvexElems.Add(FKConvexElem(*StaticCast<const FKConvexElem*>(Prim)))
1320       Выходит из ближайшего цикла или switch — break;
1321     Ветка EAggCollisionShape::LevelSet
1322       Вызывает NewLevelSetElems.Add(FKLevelSetElem(*StaticCast<const FKLevelSetElem*>(Prim)))
1323       Выходит из ближайшего цикла или switch — break;
1324     Ветка default
1325       Вызывает ensure(false)
1327   Операция — ;
1330 Объявляет — TSet<int32> NewSelectedIDs;
1331 Объявляет — TSet<int32> PreDuplicateSelection = SelectedPrimitiveIDs;
1332 Объявляет — int32 TotalIDs = 0;
1334 Цикл — for (int32 NewID = AggGeom.SphereElems.Num(); NewID < AggGeom.SphereElems.Num() + NewSphereElems.Num(); ++NewID)
1336   Вызывает NewSelectedIDs.Add(NewID)
1338 Вызывает AggGeom.SphereElems.Append(NewSphereElems)
1339 Обновляет TotalIDs операцией += с AggGeom.SphereElems.Num()
1341 Цикл — for (int32 NewID = AggGeom.BoxElems.Num()+TotalIDs; NewID < AggGeom.BoxElems.Num() + NewBoxElems.Num() + TotalIDs; ++NewID)
1343   Вызывает NewSelectedIDs.Add(NewID)
1345 Вызывает AggGeom.BoxElems.Append(NewBoxElems)
1346 Обновляет TotalIDs операцией += с AggGeom.BoxElems.Num()
1348 Цикл — for (int32 NewID = AggGeom.SphylElems.Num() + TotalIDs; NewID < AggGeom.SphylElems.Num() + NewSphylElems.Num() + TotalIDs; ++NewID)
1350   Вызывает NewSelectedIDs.Add(NewID)
1352 Вызывает AggGeom.SphylElems.Append(NewSphylElems)
1353 Обновляет TotalIDs операцией += с AggGeom.SphylElems.Num()
1355 Цикл — for (int32 NewID = AggGeom.ConvexElems.Num() + TotalIDs; NewID < AggGeom.ConvexElems.Num() + NewConvexElems.Num() + TotalIDs; ++NewID)
1357   Вызывает NewSelectedIDs.Add(NewID)
1359 Вызывает AggGeom.ConvexElems.Append(NewConvexElems)
1360 Обновляет TotalIDs операцией += с AggGeom.ConvexElems.Num()
1362 Цикл — for (int32 NewID = AggGeom.LevelSetElems.Num() + TotalIDs; NewID < AggGeom.LevelSetElems.Num() + NewLevelSetElems.Num() + TotalIDs; ++NewID)
1364   Вызывает NewSelectedIDs.Add(NewID)
1366 Вызывает AggGeom.LevelSetElems.Append(NewLevelSetElems)
1367 Обновляет TotalIDs операцией += с AggGeom.LevelSetElems.Num()
1369 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("DuplicateSelectionUndo", "Duplicate Selected Collision Primitives"))
1371 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicGeometryChange>( PreAddGeometry, MakeShared<FKAggregateGeom>(PhysicsData->AggGeom), CurrentChangeStamp), CollisionPrimitiveMovementTransactionText)
1374 Вызывает OnCollisionGeometryChanged.Broadcast()
1376 Записывает в SelectedPrimitiveIDs значение NewSelectedIDs
1378 Вызывает checkSlow(CurrentActiveProxy)
1379 Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
1380 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreDuplicateSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitiveDeselectionTransactionText)
1382 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitiveSelectionTransactionText)
1385 Вызывает OnSelectionChanged.Broadcast()
1387 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
1390 Вызывает RebuildDrawables(true)
1391 Вызывает UpdateGizmoLocation()
1392 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671758"></a>

## UCollisionPrimitivesMechanic::DeleteSelectedPrimitive

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1395 · function

```
void UCollisionPrimitivesMechanic::DeleteSelectedPrimitive()
```

AST · строки 1395–1477

```
1397 Объявляет — int32 PrimsDeleted = 0;
1398 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
1399 Объявляет — TSharedPtr<FKAggregateGeom> PreAddGeometry = MakeShared<FKAggregateGeom>(PhysicsData->AggGeom);
1402 Объявляет — TArray<int32> SortedSelectedIDs = SelectedPrimitiveIDs.Array();
1403 Вызывает SortedSelectedIDs.Sort()
1405 Перебор — for (int32 PrimIndex : SortedSelectedIDs)
1407   Объявляет — int Index = PrimIndex - PrimsDeleted;
1408   Вызывает ensure(Index < AggGeom.GetElementCount())
1409   Операция — PrimsDeleted++
1410   Если (Index < AggGeom.SphereElems.Num())
1412     Вызывает AggGeom.SphereElems.RemoveAt(Index)
1413     Переходит к следующей итерации — continue;
1415   Обновляет Index операцией -= с AggGeom.SphereElems.Num()
1416   Если (Index < AggGeom.BoxElems.Num())
1418     Вызывает AggGeom.BoxElems.RemoveAt(Index)
1419     Переходит к следующей итерации — continue;
1421   Обновляет Index операцией -= с AggGeom.BoxElems.Num()
1422   Если (Index < AggGeom.SphylElems.Num())
1424     Вызывает AggGeom.SphylElems.RemoveAt(Index)
1425     Переходит к следующей итерации — continue;
1427   Обновляет Index операцией -= с AggGeom.SphylElems.Num()
1428   Если (Index < AggGeom.ConvexElems.Num())
1430     Вызывает AggGeom.ConvexElems.RemoveAt(Index)
1431     Переходит к следующей итерации — continue;
1433   Обновляет Index операцией -= с AggGeom.ConvexElems.Num()
1434   Если (Index < AggGeom.TaperedCapsuleElems.Num())
1436     Вызывает AggGeom.TaperedCapsuleElems.RemoveAt(Index)
1437     Переходит к следующей итерации — continue;
1439   Обновляет Index операцией -= с AggGeom.TaperedCapsuleElems.Num()
1440   Если (Index < AggGeom.LevelSetElems.Num())
1442     Вызывает AggGeom.LevelSetElems.RemoveAt(Index)
1443     Переходит к следующей итерации — continue;
1445   Обновляет Index операцией -= с AggGeom.LevelSetElems.Num()
1446   Если (Index < AggGeom.SkinnedLevelSetElems.Num())
1448     Вызывает AggGeom.SkinnedLevelSetElems.RemoveAt(Index)
1449     Переходит к следующей итерации — continue;
1453 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("DeleteSelectionUndo", "Delete Selected Collision Primitives"))
1455 Объявляет — TSet<int32> PreDeleteSelection = SelectedPrimitiveIDs;
1456 Вызывает SelectedPrimitiveIDs.Empty()
1458 Вызывает checkSlow(CurrentActiveProxy)
1459 Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
1460 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreDeleteSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveDeselectionTransactionText)
1462 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveSelectionTransactionText)
1464 Вызывает OnSelectionChanged.Broadcast()
1466 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicGeometryChange>( PreAddGeometry, MakeShared<FKAggregateGeom>(PhysicsData->AggGeom), CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveMovementTransactionText)
1469 Вызывает OnCollisionGeometryChanged.Broadcast()
1471 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
1474 Вызывает RebuildDrawables(true)
1475 Вызывает UpdateGizmoLocation()
1476 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671759"></a>

## UCollisionPrimitivesMechanic::DeleteAllPrimitives

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1479 · function

```
void UCollisionPrimitivesMechanic::DeleteAllPrimitives()
```

AST · строки 1479–1510

```
1481 Объявляет — FKAggregateGeom& AggGeom = PhysicsData->AggGeom;
1482 Объявляет — TSharedPtr<FKAggregateGeom> PreAddGeometry = MakeShared<FKAggregateGeom>(PhysicsData->AggGeom);
1484 Вызывает AggGeom.EmptyElements()
1486 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LOCTEXT("DeleteAllUndo", "Delete All Collision Primitives"))
1488 Объявляет — TSet<int32> PreDeleteSelection = SelectedPrimitiveIDs;
1489 Вызывает SelectedPrimitiveIDs.Empty()
1491 Вызывает checkSlow(CurrentActiveProxy)
1492 Объявляет — const FTransform Transform = CurrentActiveProxy->GetTransform();
1493 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( PreDeleteSelection, false, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveDeselectionTransactionText)
1495 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicSelectionChange>( SelectedPrimitiveIDs, true, Transform, Transform, CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveSelectionTransactionText)
1497 Вызывает OnSelectionChanged.Broadcast()
1499 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCollisionPrimitivesMechanicGeometryChange>( PreAddGeometry, MakeShared<FKAggregateGeom>(PhysicsData->AggGeom), CurrentChangeStamp), CollisionPrimitivesMechanicLocals::CollisionPrimitiveMovementTransactionText)
1502 Вызывает OnCollisionGeometryChanged.Broadcast()
1504 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
1507 Вызывает RebuildDrawables(true)
1508 Вызывает UpdateGizmoLocation()
1509 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671760"></a>

## UCollisionPrimitivesMechanic::UpdateCollisionGeometry

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1512 · function

```
void UCollisionPrimitivesMechanic::UpdateCollisionGeometry(const FKAggregateGeom & NewGeometryIn)
```

AST · строки 1512–1519

```
1514 Записывает в PhysicsData->AggGeom значение NewGeometryIn
1516 Вызывает RebuildDrawables(true)
1517 Вызывает UpdateGizmoLocation()
1518 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671761"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1523 · function

```
UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange(int32 PrimitiveIDIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

Границы Ctags · строки 1523–1533

```
1533 Пустое тело функции.
```

<a id="sym-671762"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1535 · function

```
UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::FCollisionPrimitivesMechanicSelectionChange(const TSet<int32> & PrimitiveIDsIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

Границы Ctags · строки 1535–1545

```
1545 Пустое тело функции.
```

<a id="sym-671763"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1547 · function

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Apply(UObject * Object)
```

Границы Ctags · строки 1547–1565

```
1549 Объявляет — UCollisionPrimitivesMechanic* Mechanic = Cast<UCollisionPrimitivesMechanic>(Object);
1551 Перебор — for (int32 PrimitiveID : PrimitiveIDs)
1553   Если (bAdded)
1555     Вызывает Mechanic->SelectPrimitive(PrimitiveID)
1557   Иначе
1559     Вызывает Mechanic->DeselectPrimitive(PrimitiveID)
1563 Вызывает Mechanic->UpdateDrawables()
1564 Вызывает Mechanic->OnSelectionChanged.Broadcast()
```

<a id="sym-671764"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1567 · function

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::Revert(UObject * Object)
```

Границы Ctags · строки 1567–1584

```
1569 Объявляет — UCollisionPrimitivesMechanic* Mechanic = Cast<UCollisionPrimitivesMechanic>(Object);
1570 Перебор — for (int32 PrimitiveID : PrimitiveIDs)
1572   Если (bAdded)
1574     Вызывает Mechanic->DeselectPrimitive(PrimitiveID)
1576   Иначе
1578     Вызывает Mechanic->SelectPrimitive(PrimitiveID)
1582 Вызывает Mechanic->UpdateDrawables()
1583 Вызывает Mechanic->OnSelectionChanged.Broadcast()
```

<a id="sym-671765"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1586 · function

```
FString UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FCollisionPrimitivesMechanicSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1586–1589

```
1588 Возвращает TEXT("FCollisionPrimitivesMechanicSelectionChange")
```

<a id="sym-671766"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::FCollisionPrimitivesMechanicGeometryChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1592 · function

```
UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::FCollisionPrimitivesMechanicGeometryChange(TSharedPtr<FKAggregateGeom> GeometryPreviousIn,TSharedPtr<FKAggregateGeom> GeometryNewIn,int32 ChangeStampIn)
```

Границы Ctags · строки 1592–1600

```
1599 Пустое тело функции.
```

<a id="sym-671767"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1602 · function

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Apply(UObject * Object)
```

Границы Ctags · строки 1602–1607

```
1604 Объявляет — UCollisionPrimitivesMechanic* Mechanic = Cast<UCollisionPrimitivesMechanic>(Object);
1605 Вызывает Mechanic->UpdateCollisionGeometry(*GeometryNew)
1606 Вызывает Mechanic->OnCollisionGeometryChanged.Broadcast()
```

<a id="sym-671768"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1609 · function

```
void UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::Revert(UObject * Object)
```

Границы Ctags · строки 1609–1614

```
1611 Объявляет — UCollisionPrimitivesMechanic* Mechanic = Cast<UCollisionPrimitivesMechanic>(Object);
1612 Вызывает Mechanic->UpdateCollisionGeometry(*GeometryPrevious)
1613 Вызывает Mechanic->OnCollisionGeometryChanged.Broadcast()
```

<a id="sym-671769"></a>

## UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CollisionPrimitivesMechanic.cpp, строка 1616 · function

```
FString UCollisionPrimitivesMechanic::FCollisionPrimitivesMechanicGeometryChange::ToString() const
```

Возвращает результат TEXT с аргументами "FCollisionPrimitivesMechanicGeometryChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1616–1619

```
1618 Возвращает TEXT("FCollisionPrimitivesMechanicGeometryChange")
```

<a id="sym-671770"></a>

## UConstructionPlaneMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 17 · function

```
void UConstructionPlaneMechanic::Setup(UInteractiveTool * ParentToolIn)
```

Передаёт управление UInteractionMechanic::Setup с аргументами ParentToolIn. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UInteractionMechanic::Setup(ParentToolIn)
```

<a id="sym-671771"></a>

## UConstructionPlaneMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 22 · function

```
void UConstructionPlaneMechanic::Shutdown()
```

AST · строки 22–25

```
24 Вызывает GetParentTool()->GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
```

<a id="sym-671772"></a>

## UConstructionPlaneMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 29 · function

```
void UConstructionPlaneMechanic::Initialize(UWorld * TargetWorld,const FFrame3d & InitialPlane)
```

AST · строки 29–90

```
31 Записывает в Plane значение InitialPlane
34 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
36 Записывает в PlaneTransformProxy значение NewObject<UTransformProxy>(this)
37 Записывает в PlaneTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::StandardTranslateRotate, this)
39 Вызывает PlaneTransformProxy->OnTransformChanged.AddUObject(this, &UConstructionPlaneMechanic::TransformChanged)
41 Вызывает PlaneTransformGizmo->SetActiveTarget(PlaneTransformProxy, GetParentTool()->GetToolManager())
42 Вызывает PlaneTransformGizmo->ReinitializeGizmoTransform(Plane.ToFTransform())
45 Записывает в SetPlaneCtrlClickBehaviorTarget значение MakeUnique<FSelectClickedAction>()
46 Записывает в SetPlaneCtrlClickBehaviorTarget->SnapManager значение USceneSnappingManager::Find(GetParentTool()->GetToolManager())
47 Записывает в SetPlaneCtrlClickBehaviorTarget->OnClickedPositionFunc значение [this](const FHitResult& Hit) { SetDrawPlaneFromWorldPos(FVector3d(Hit.ImpactPoint), FVector3d(Hit.ImpactNormal), SetPlaneCtrlClickBehaviorTarget->bShiftModifierToggle); }
51 Записывает в SetPlaneCtrlClickBehaviorTarget->ExternalCanClickPredicate значение [this]() { return this->CanUpdatePlaneFunc(); }
53 Записывает в ClickToSetPlaneBehavior значение NewObject<USingleClickInputBehavior>()
54 Записывает в ClickToSetPlaneBehavior->ModifierCheckFunc значение FInputDeviceState::IsCtrlKeyDown
56 Вызывает ClickToSetPlaneBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsCtrlKeyDown)
57 Вызывает ClickToSetPlaneBehavior->Modifiers.RegisterModifier(FSelectClickedAction::ShiftModifier, FInputDeviceState::IsShiftKeyDown)
58 Вызывает ClickToSetPlaneBehavior->Initialize(SetPlaneCtrlClickBehaviorTarget.Get())
60 Вызывает GetParentTool()->AddInputBehavior(ClickToSetPlaneBehavior)
63 Записывает в MiddleClickToSetGizmoBehavior значение NewObject<ULocalSingleClickInputBehavior>()
64 Записывает в MiddleClickToSetGizmoBehavior->IsHitByClickFunc значение [this](const FInputDeviceRay& InputRay) { FInputRayHit OutResult; FVector3d HitPointOut; OutResult.bHit = Plane.RayPlaneIntersection(InputRay.WorldRay.Origin, InputRay.WorldRay.Direction, 2, HitPointOut); return OutResult; }
70 Записывает в MiddleClickToSetGizmoBehavior->OnClickedFunc значение [this](const FInputDeviceRay& ClickPos) { FVector3d HitPointOut; if (Plane.RayPlaneIntersection(ClickPos.WorldRay.Origin, ClickPos.WorldRay.Direction, 2, HitPointOut)) { FTransform NewTransform = PlaneTransformGizmo->GetGizmoTransform(); NewTransform.SetLocation(HitPointOut); // Note: The plane of this mechanic is not being updated and OnPlaneChanged is not being broadcasted here, but the // gizmo's position is. Anything listening for the gizmo's OnTransformChanged delegate however will be notified. PlaneTransformGizmo->SetNewGizmoTransform(NewTransform); } }
83 Записывает в MiddleClickToSetGizmoBehavior->ModifierCheckFunc значение FInputDeviceState::IsCtrlKeyDown
85 Вызывает MiddleClickToSetGizmoBehavior->Modifiers.RegisterModifier(-1, FInputDeviceState::IsCtrlKeyDown)
86 Вызывает MiddleClickToSetGizmoBehavior->SetUseMiddleMouseButton()
87 Вызывает MiddleClickToSetGizmoBehavior->Initialize()
89 Вызывает GetParentTool()->AddInputBehavior(MiddleClickToSetGizmoBehavior)
```

<a id="sym-671773"></a>

## UConstructionPlaneMechanic::Initialize::__anon5441812a0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 48 · function

```
UConstructionPlaneMechanic::Initialize::__anon5441812a0102(const FHitResult& Hit)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [this]
49 Вызывает SetDrawPlaneFromWorldPos(FVector3d(Hit.ImpactPoint), FVector3d(Hit.ImpactNormal), SetPlaneCtrlClickBehaviorTarget->bShiftModifierToggle)
```

<a id="sym-671774"></a>

## UConstructionPlaneMechanic::Initialize::__anon5441812a0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 51 · function

```
UConstructionPlaneMechanic::Initialize::__anon5441812a0202()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Возвращает this->CanUpdatePlaneFunc()
```

<a id="sym-671775"></a>

## UConstructionPlaneMechanic::Initialize::__anon5441812a0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 64 · function

```
UConstructionPlaneMechanic::Initialize::__anon5441812a0302(const FInputDeviceRay& InputRay)
```

Лямбда AST · строки 64–69

```
64 Захват лямбды — [this]
65 Объявляет — FInputRayHit OutResult;
66 Объявляет — FVector3d HitPointOut;
67 Записывает в OutResult.bHit значение Plane.RayPlaneIntersection(InputRay.WorldRay.Origin, InputRay.WorldRay.Direction, 2, HitPointOut)
68 Возвращает OutResult
```

<a id="sym-671776"></a>

## UConstructionPlaneMechanic::Initialize::__anon5441812a0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 71 · function

```
UConstructionPlaneMechanic::Initialize::__anon5441812a0402(const FInputDeviceRay& ClickPos)
```

Лямбда AST · строки 71–82

```
70 Захват лямбды — [this]
72 Объявляет — FVector3d HitPointOut;
73 Если (Plane.RayPlaneIntersection(ClickPos.WorldRay.Origin, ClickPos.WorldRay.Direction, 2, HitPointOut))
75   Объявляет — FTransform NewTransform = PlaneTransformGizmo->GetGizmoTransform();
76   Вызывает NewTransform.SetLocation(HitPointOut)
80   Вызывает PlaneTransformGizmo->SetNewGizmoTransform(NewTransform)
```

<a id="sym-671777"></a>

## UConstructionPlaneMechanic::UpdateClickPriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 94 · function

```
void UConstructionPlaneMechanic::UpdateClickPriority(FInputCapturePriority NewPriority)
```

AST · строки 94–101

```
96 Вызывает ensure(ClickToSetPlaneBehavior != nullptr)
97 Если (ClickToSetPlaneBehavior != nullptr)
99   Вызывает ClickToSetPlaneBehavior->SetDefaultPriority(NewPriority)
```

<a id="sym-671778"></a>

## UConstructionPlaneMechanic::TransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 103 · function

```
void UConstructionPlaneMechanic::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 103–109

```
105 Записывает в Plane.Rotation значение FQuaterniond(Transform.GetRotation())
106 Записывает в Plane.Origin значение FVector3d(Transform.GetTranslation())
108 Вызывает OnPlaneChanged.Broadcast()
```

<a id="sym-671779"></a>

## UConstructionPlaneMechanic::SetDrawPlaneFromWorldPos

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 112 · function

```
void UConstructionPlaneMechanic::SetDrawPlaneFromWorldPos(const FVector3d & Position,const FVector3d & Normal,bool bIgnoreNormal)
```

AST · строки 112–136

```
114 Записывает в Plane.Origin значение Position
115 Если (!bIgnoreNormal)
119   Если (1 - Normal.Dot(FVector3d::UnitZ()) < KINDA_SMALL_NUMBER)
121     Записывает в Plane.Rotation значение FQuaterniond::Identity()
123   Иначе
127     Объявляет — FVector3d FrameY = UE::Geometry::Normalized( Normal.Cross(FVector3d::UnitZ()) );
128     Объявляет — FVector3d FrameX = FrameY.Cross(Normal);
129     Записывает в Plane значение FFrame3d(Position, FrameX, FrameY, Normal)
132 Вызывает PlaneTransformGizmo->SetActiveTarget(PlaneTransformProxy, GetParentTool()->GetToolManager())
133 Вызывает PlaneTransformGizmo->SetNewGizmoTransform(Plane.ToFTransform())
135 Вызывает OnPlaneChanged.Broadcast()
```

<a id="sym-671780"></a>

## UConstructionPlaneMechanic::SetPlaneWithoutBroadcast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 138 · function

```
void UConstructionPlaneMechanic::SetPlaneWithoutBroadcast(const FFrame3d & PlaneIn)
```

AST · строки 138–142

```
140 Записывает в Plane значение PlaneIn
141 Вызывает PlaneTransformGizmo->ReinitializeGizmoTransform(Plane.ToFTransform())
```

<a id="sym-671781"></a>

## UConstructionPlaneMechanic::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 145 · function

```
void UConstructionPlaneMechanic::Tick(float DeltaTime)
```

AST · строки 145–151

```
147 Если (PlaneTransformGizmo != nullptr)
149   Вызывает PlaneTransformGizmo->SetVisibility(CanUpdatePlaneFunc())
```

<a id="sym-671782"></a>

## UConstructionPlaneMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/ConstructionPlaneMechanic.cpp, строка 153 · function

```
void UConstructionPlaneMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 153–204

```
155 Объявляет — const UModelingComponentsEditorSettings* Settings = GetMutableDefault<UModelingComponentsEditorSettings>();
156 Если (bShowGrid && Settings != nullptr)
158   Объявляет — const FViewCameraState CameraState = RenderAPI->GetCameraState();
159   Объявляет — const float PDIScale = CameraState.GetPDIScalingFactor();
161   Объявляет — const FFrame3d DrawFrame(PlaneTransformProxy->GetTransform().GetLocation(), Plane.Rotation);
162   Объявляет — const int32 NumGridLines = Settings->NumGridLines;
163   Объявляет — const float GridThickness = 0.75f * PDIScale;
164   Объявляет — constexpr FColor GridColor(128, 128, 128, 32);
165   Объявляет — static constexpr bool bDepthTested = false;
166   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
167   Объявляет — const FTransform DrawTransform = FTransform::Identity;
169   Выбор ветви — switch (Settings->GridMode)
171     Ветка EModelingComponentsPlaneVisualizationMode::SimpleGrid
173       Объявляет — const double GridSpacing = Settings->GridSpacing;
174       Вызывает MeshDebugDraw::DrawSimpleGrid(DrawFrame, NumGridLines, GridSpacing, GridThickness, GridColor, bDepthTested, PDI, DrawTransform)
175       Выходит из ближайшего цикла или switch — break;
178     Ветка EModelingComponentsPlaneVisualizationMode::HierarchicalGrid
180       Объявляет — const double ZoomFactor = Distance(CameraState.Position, DrawFrame.Origin);
181       Объявляет — const FVector WorldMaxBounds(ZoomFactor, ZoomFactor, 0);
182       Объявляет — const FVector WorldMinBounds(-WorldMaxBounds);
183       Объявляет — constexpr int32 Levels = 2;
185       Объявляет — TArray<FColor> Colors;
186       Вызывает Colors.Add(GridColor)
188       Объявляет — const double Scale = Settings->GridScale;
189       Объявляет — constexpr int32 MaxLevelDensity = 500;
190       Объявляет — constexpr int32 Subdivision = 5;
192       Вызывает MeshDebugDraw::DrawHierarchicalGrid(Scale, ZoomFactor / Scale, MaxLevelDensity, WorldMaxBounds, WorldMinBounds, Levels, Subdivision, Colors, DrawFrame, GridThickness, bDepthTested, PDI, DrawTransform)
193       Выходит из ближайшего цикла или switch — break;
196     Ветка EModelingComponentsPlaneVisualizationMode::FixedScreenAreaGrid
198       Объявляет — const double VisualAngleSpan = Settings->GridSize * 90.;
199       Вызывает MeshDebugDraw::DrawSimpleFixedScreenAreaGrid(CameraState, DrawFrame, NumGridLines, VisualAngleSpan, GridThickness, GridColor, bDepthTested, PDI, DrawTransform)
200       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-671783"></a>

## CubeGridLocals::Floor

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 12 · function

```
FVector3d CubeGridLocals::Floor(const FVector3d & VectorIn)
```

AST · строки 12–18

```
14 Возвращает FVector3d( FMath::Floor(VectorIn.X), FMath::Floor(VectorIn.Y), FMath::Floor(VectorIn.Z))
```

<a id="sym-671784"></a>

## CubeGridLocals::GetMultiplierForGridPower

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 20 · function

```
double CubeGridLocals::GetMultiplierForGridPower(bool bPowerOfTwo,uint8 GridPower)
```

AST · строки 20–36

```
22 Если (bPowerOfTwo)
26   Объявляет — uint32 ShiftedResult = static_cast<uint32>(1) << GridPower;
27   Возвращает ShiftedResult
29 Иначе
32   Объявляет — uint8 FloorHalfGridPower = GridPower / 2;
33   Объявляет — uint32 TwoMultiplier = static_cast<uint32>(1) << (GridPower - FloorHalfGridPower);
34   Возвращает TwoMultiplier * FMath::Pow(5.0, static_cast<double>(FloorHalfGridPower))
```

<a id="sym-671785"></a>

## FCubeGrid::FCubeFace::FCubeFace

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 39 · function

```
FCubeGrid::FCubeFace::FCubeFace(const FVector3d & PointOnFace,EFaceDirection DirectionIn,uint8 SourceCubeGridPower)
```

Границы Ctags · строки 39–48

```
43 Объявляет — FVector3d MinCorner = CubeGridLocals::Floor(PointOnFace);
45 Записывает в Center значение FVector3d(0.5, 0.5, 0.5)
46 Записывает в Center[DirToFlatDim(DirectionIn)] значение 0
47 Обновляет Center операцией += с MinCorner
```

<a id="sym-671786"></a>

## FCubeGrid::FCubeFace::GetMinCorner

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 50 · function

```
FVector3d FCubeGrid::FCubeFace::GetMinCorner() const
```

Возвращает результат CubeGridLocals::Floor с аргументами Center. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–53

```
52 Возвращает CubeGridLocals::Floor(Center)
```

<a id="sym-671787"></a>

## FCubeGrid::FCubeFace::GetMaxCorner

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 54 · function

```
FVector3d FCubeGrid::FCubeFace::GetMaxCorner() const
```

Границы Ctags · строки 54–60

```
56 Возвращает FVector3d( FMath::CeilToDouble(Center.X), FMath::CeilToDouble(Center.Y), FMath::CeilToDouble(Center.Z))
```

<a id="sym-671788"></a>

## FCubeGrid::SetCurrentGridCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 62 · function

```
void FCubeGrid::SetCurrentGridCellSize(double SizeIn)
```

AST · строки 62–69

```
64 Объявляет — using namespace CubeGridLocals;
66 Объявляет — double Multiplier = GetMultiplierForGridPower(GridPowerMode == EPowerMode::PowerOfTwo, CurrentGridPower);
67 Объявляет — double BaseGridSize = SizeIn / Multiplier;
68 Вызывает SetBaseGridCellSize(BaseGridSize)
```

<a id="sym-671789"></a>

## FCubeGrid::GetCellSize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 71 · function

```
double FCubeGrid::GetCellSize(uint8 GridPower) const
```

AST · строки 71–76

```
73 Объявляет — using namespace CubeGridLocals;
75 Возвращает BaseGridCellSize * GetMultiplierForGridPower(GridPowerMode == EPowerMode::PowerOfTwo, GridPower)
```

<a id="sym-671790"></a>

## FCubeGrid::GetHitGridFaceBasedOnRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CubeGrid.cpp, строка 78 · function

```
bool FCubeGrid::GetHitGridFaceBasedOnRay(const FVector3d & WorldHitPoint,const FVector3d & NormalOrTowardCameraRay,FCubeGrid::FCubeFace & FaceOut,bool bPierceToBack,double PlaneTolerance) const
```

AST · строки 78–159

```
83 Объявляет — FVector3d GridSpaceHitPoint = ToGridPoint(WorldHitPoint);
84 Объявляет — FVector3d GridSpaceRayDirection = GridFrame.ToFrameVector(NormalOrTowardCameraRay);
86 Объявляет — FVector3d CellMinCorner = CubeGridLocals::Floor(GridSpaceHitPoint);
94 Цикл — for (int32 i = 0; i < 3; ++i)
96   Объявляет — double LowerFace = CellMinCorner[i];
97   Объявляет — double UpperFace = LowerFace + 1;
99   Если ((UpperFace - GridSpaceHitPoint[i]) * CurrentCellSize <= PlaneTolerance)
101     Записывает в GridSpaceHitPoint[i] значение UpperFace
104     Обновляет CellMinCorner[i] операцией += с GridSpaceRayDirection[i] < 0 ? 1 : 0
106   Иначе
106     Если ((GridSpaceHitPoint[i] - LowerFace) * CurrentCellSize <= PlaneTolerance)
108       Записывает в GridSpaceHitPoint[i] значение LowerFace
111       Обновляет CellMinCorner[i] операцией += с GridSpaceRayDirection[i] > 0 ? -1 : 0
116 Обновляет GridSpaceRayDirection операцией *= с bPierceToBack ? -1 : 1
117 Объявляет — double BestT = TNumericLimits<double>::Max();
120 Цикл — for (int Dimension = 0; Dimension < 3; ++Dimension)
122   Цикл — for (int Face = 0; Face < 2; ++Face) // 0 for min, 1 for other side
124     Если (GridSpaceRayDirection[Dimension] == 0)
126       Переходит к следующей итерации — continue;
131     Объявляет — double PlaneCoordInDimension = CellMinCorner[Dimension] + Face;
132     Объявляет — double PlaneT = (PlaneCoordInDimension - GridSpaceHitPoint[Dimension]) / GridSpaceRayDirection[Dimension];
134     Если (PlaneT == 0 && bPierceToBack)
137       Переходит к следующей итерации — continue;
140     Если (PlaneT >= 0 && PlaneT < BestT)
142       Записывает в BestT значение PlaneT
144       Объявляет — FVector3d ArbitraryPointOnPlane = GridSpaceHitPoint;
145       Записывает в ArbitraryPointOnPlane[Dimension] значение PlaneCoordInDimension
147       Объявляет — EFaceDirection FaceDirection = static_cast<EFaceDirection>(Dimension + 1);
151       Записывает в FaceDirection значение (bPierceToBack ^ (Face == 0)) ? FlipDir(FaceDirection) : FaceDirection
153       Записывает в FaceOut значение FCubeGrid::FCubeFace(ArbitraryPointOnPlane, FaceDirection, GetGridPower())
158 Возвращает BestT >= 0 && BestT != TNumericLimits<double>::Max()
```

<a id="sym-671791"></a>

## UCurveControlPointsMechanic::~UCurveControlPointsMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 33 · function

```
UCurveControlPointsMechanic::~UCurveControlPointsMechanic()
```

AST · строки 33–36

```
35 Вызывает checkf(PreviewGeometryActor == nullptr, TEXT("Shutdown() should be called before UCurveControlPointsMechanic is destroyed."))
```

<a id="sym-671792"></a>

## UCurveControlPointsMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 38 · function

```
void UCurveControlPointsMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 38–133

```
40 Вызывает UInteractionMechanic::Setup(ParentToolIn)
42 Записывает в ClickBehavior значение NewObject<USingleClickInputBehavior>()
43 Вызывает ClickBehavior->Initialize(this)
44 Вызывает ClickBehavior->Modifiers.RegisterModifier(ShiftModifierId, FInputDeviceState::IsShiftKeyDown)
45 Вызывает ClickBehavior->Modifiers.RegisterModifier(CtrlModifierId, FInputDeviceState::IsCtrlKeyDown)
46 Вызывает ParentTool->AddInputBehavior(ClickBehavior)
48 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>()
49 Вызывает HoverBehavior->Initialize(this)
50 Вызывает HoverBehavior->Modifiers.RegisterModifier(ShiftModifierId, FInputDeviceState::IsShiftKeyDown)
51 Вызывает HoverBehavior->Modifiers.RegisterModifier(CtrlModifierId, FInputDeviceState::IsCtrlKeyDown)
52 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
56 Записывает в DrawnControlPoints значение NewObject<UPointSetComponent>()
57 Вызывает DrawnControlPoints->SetPointMaterial( ToolSetupUtil::GetDefaultPointComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ false))
59 Записывает в DrawnControlSegments значение NewObject<ULineSetComponent>()
60 Вызывает DrawnControlSegments->SetLineMaterial( ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ false))
62 Записывает в PreviewPoint значение NewObject<UPointSetComponent>()
63 Вызывает PreviewPoint->SetPointMaterial( ToolSetupUtil::GetDefaultPointComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ false))
65 Записывает в PreviewSegment значение NewObject<ULineSetComponent>()
66 Вызывает PreviewSegment->SetLineMaterial( ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ false))
69 Записывает в InitializationCurveColor значение FColor::Orange
70 Записывает в NormalCurveColor значение FColor::Red
71 Записывает в CurrentSegmentsColor значение bInteractiveInitializationMode ? InitializationCurveColor : NormalCurveColor
72 Записывает в SegmentsThickness значение 4.0f
73 Записывает в CurrentPointsColor значение bInteractiveInitializationMode ? InitializationCurveColor : NormalCurveColor
74 Записывает в PointsSize значение 8.0f
75 Записывает в HoverColor значение FColor::Green
76 Записывает в SelectedColor значение FColor::Yellow
77 Записывает в PreviewColor значение HoverColor
78 Записывает в SnapLineColor значение FColor::Yellow
79 Записывает в HighlightColor значение FColor::Yellow
80 Записывает в DepthBias значение 1.0f
82 Записывает в GeometrySetToleranceTest значение [this](const FVector3d& Position1, const FVector3d& Position2) { if (CameraState.bIsOrthographic) { // We could just always use ToolSceneQueriesUtil::PointSnapQuery. But in ortho viewports, we happen to know // that the only points that we will ever give this function will be the closest points between a ray and // some geometry, meaning that the vector between them will be orthogonal to the view ray. With this knowledge, // we can do the tolerance computation more efficiently than PointSnapQuery can, since we don't need to project // down to the view plane. // As in PointSnapQuery, we convert our angle-based tolerance to one we can use in an ortho viewport (instead of // dividing our field of view into 90 visual angle degrees, we divide the plane into 90 units). float OrthoTolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * CameraState.OrthoWorldCoordinateWidth / 90.0; return DistanceSquared(Position1, Position2) < OrthoTolerance * OrthoTolerance; } else { return ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2); } }
101 Записывает в SnapEngine.SnapMetricFunc значение [this](const FVector3d& Position1, const FVector3d& Position2) { return ToolSceneQueriesUtil::PointSnapMetric(this->CameraState, Position1, Position2); }
104 Записывает в SnapEngine.SnapMetricTolerance значение ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD()
109 Записывает в SnapEngine.bEnableSnapToKnownLengths значение false
111 Записывает в LineSnapIDMin значение FPointPlanarSnapSolver::BaseExternalLineID
112 Записывает в LineSnapPriority значение SnapEngine.MinInternalPriority() - 1
115 Записывает в FirstPointSnapID значение FPointPlanarSnapSolver::BaseExternalPointID
116 Записывает в LastPointSnapID значение FirstPointSnapID + 1
117 Записывает в EndpointSnapPriority значение LineSnapPriority - SnapEngine.IntersectionPriorityDelta - 1
119 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
120 Записывает в PointTransformProxy значение NewObject<UTransformProxy>(this)
121 Записывает в PointTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::TranslateAxisX | ETransformGizmoSubElements::TranslateAxisY | ETransformGizmoSubElements::TranslatePlaneXY, this)
124 Вызывает PointTransformProxy->OnTransformChanged.AddUObject(this, &UCurveControlPointsMechanic::GizmoTransformChanged)
125 Вызывает PointTransformProxy->OnBeginTransformEdit.AddUObject(this, &UCurveControlPointsMechanic::GizmoTransformStarted)
126 Вызывает PointTransformProxy->OnEndTransformEdit.AddUObject(this, &UCurveControlPointsMechanic::GizmoTransformEnded)
127 Вызывает PointTransformGizmo->SetActiveTarget(PointTransformProxy, GetParentTool()->GetToolManager())
128 Вызывает PointTransformGizmo->SetVisibility(false)
131 Записывает в PointTransformGizmo->bUseContextCoordinateSystem значение false
132 Записывает в PointTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
```

<a id="sym-671793"></a>

## UCurveControlPointsMechanic::Setup::__anon806666f20102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 82 · function

```
UCurveControlPointsMechanic::Setup::__anon806666f20102(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 82–99

```
82 Захват лямбды — [this]
83 Если (CameraState.bIsOrthographic)
92   Объявляет — float OrthoTolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * CameraState.OrthoWorldCoordinateWidth / 90.0;
93   Возвращает DistanceSquared(Position1, Position2) < OrthoTolerance * OrthoTolerance
95 Иначе
97   Возвращает ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2)
```

<a id="sym-671794"></a>

## UCurveControlPointsMechanic::Setup::__anon806666f20202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 101 · function

```
UCurveControlPointsMechanic::Setup::__anon806666f20202(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 101–103

```
101 Захват лямбды — [this]
102 Возвращает ToolSceneQueriesUtil::PointSnapMetric(this->CameraState, Position1, Position2)
```

<a id="sym-671795"></a>

## UCurveControlPointsMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 135 · function

```
void UCurveControlPointsMechanic::SetWorld(UWorld * World)
```

AST · строки 135–192

```
138 Если (PreviewGeometryActor)
140   Вызывает PreviewGeometryActor->Destroy()
144 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
145 Объявляет — FActorSpawnParameters SpawnInfo;
146 Записывает в PreviewGeometryActor значение World->SpawnActor<APreviewGeometryActor>(FVector::ZeroVector, Rotation, SpawnInfo)
149 Вызывает DrawnControlPoints->Rename(nullptr, PreviewGeometryActor)
150 Вызывает PreviewGeometryActor->SetRootComponent(DrawnControlPoints)
151 Если (DrawnControlPoints->IsRegistered())
153   Вызывает DrawnControlPoints->ReregisterComponent()
155 Иначе
157   Вызывает DrawnControlPoints->RegisterComponent()
160 Вызывает DrawnControlSegments->Rename(nullptr, PreviewGeometryActor)
161 Вызывает DrawnControlSegments->AttachToComponent(DrawnControlPoints, FAttachmentTransformRules::KeepWorldTransform)
162 Если (DrawnControlSegments->IsRegistered())
164   Вызывает DrawnControlSegments->ReregisterComponent()
166 Иначе
168   Вызывает DrawnControlSegments->RegisterComponent()
171 Вызывает PreviewPoint->Rename(nullptr, PreviewGeometryActor)
172 Вызывает PreviewPoint->AttachToComponent(DrawnControlPoints, FAttachmentTransformRules::KeepWorldTransform)
173 Если (PreviewPoint->IsRegistered())
175   Вызывает PreviewPoint->ReregisterComponent()
177 Иначе
179   Вызывает PreviewPoint->RegisterComponent()
182 Вызывает PreviewSegment->Rename(nullptr, PreviewGeometryActor)
183 Вызывает PreviewSegment->AttachToComponent(DrawnControlPoints, FAttachmentTransformRules::KeepWorldTransform)
184 Если (PreviewSegment->IsRegistered())
186   Вызывает PreviewSegment->ReregisterComponent()
188 Иначе
190   Вызывает PreviewSegment->RegisterComponent()
```

<a id="sym-671796"></a>

## UCurveControlPointsMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 194 · function

```
void UCurveControlPointsMechanic::Shutdown()
```

AST · строки 194–204

```
197 Вызывает GetParentTool()->GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
199 Если (PreviewGeometryActor)
201   Вызывает PreviewGeometryActor->Destroy()
202   Записывает в PreviewGeometryActor значение nullptr
```

<a id="sym-671797"></a>

## UCurveControlPointsMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 206 · function

```
void UCurveControlPointsMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 206–248

```
209 Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
212 Если (bSnappingEnabled && SnapEngine.HaveActiveSnap())
214   Объявляет — const int SNAP_LINE_HALF_LENGTH = 9999;
216   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
217   Объявляет — float PDIScale = RenderAPI->GetCameraState().GetPDIScalingFactor();
218   Если (SnapEngine.HaveActiveSnapLine())
220     Объявляет — FLine3d SnapLine = SnapEngine.GetActiveSnapLine();
221     Вызывает PDI->DrawLine((FVector)SnapLine.PointAt(-SNAP_LINE_HALF_LENGTH), (FVector)SnapLine.PointAt(SNAP_LINE_HALF_LENGTH), SnapLineColor, SDPG_Foreground, 0.5 * PDIScale, 0.0f, true)
224   Иначе
227     Если (SnapEngine.HaveActiveSnapIntersection())
230       Объявляет — FLine3d SnapLine = SnapEngine.GetActiveSnapLine();
231       Вызывает PDI->DrawLine((FVector)SnapLine.PointAt(-SNAP_LINE_HALF_LENGTH), (FVector)SnapLine.PointAt(SNAP_LINE_HALF_LENGTH), SnapLineColor, SDPG_Foreground, 0.5 * PDIScale, 0.0f, true)
233       Записывает в SnapLine значение SnapEngine.GetIntersectionSecondLine()
234       Вызывает PDI->DrawLine((FVector)SnapLine.PointAt(-SNAP_LINE_HALF_LENGTH), (FVector)SnapLine.PointAt(SNAP_LINE_HALF_LENGTH), SnapLineColor, SDPG_Foreground, 0.5 * PDIScale, 0.0f, true)
240 Если (SnapEngine.HaveActiveSnap() && (SnapEngine.GetActiveSnapTargetID() == FirstPointSnapID || SnapEngine.GetActiveSnapTargetID() == LastPointSnapID))
242   Вызывает DrawnControlSegments->SetAllLinesColor(HighlightColor)
244 Иначе
246   Вызывает DrawnControlSegments->SetAllLinesColor(CurrentSegmentsColor)
```

<a id="sym-671798"></a>

## UCurveControlPointsMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 250 · function

```
void UCurveControlPointsMechanic::Initialize(const TArray<FVector3d> & Points,bool bIsLoopIn)
```

AST · строки 250–264

```
253 Вызывает ClearPoints()
255 Перебор — for (const FVector3d& Point : Points)
257   Вызывает AppendPoint(Point)
260 Записывает в bIsLoop значение bIsLoopIn
262 Вызывает SnapEngine.UpdatePointHistory(Points)
263 Вызывает UpdateSnapTargetsForHover()
```

<a id="sym-671799"></a>

## UCurveControlPointsMechanic::ClearPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 266 · function

```
void UCurveControlPointsMechanic::ClearPoints()
```

AST · строки 266–276

```
268 Вызывает ClearSelection()
269 Вызывает ClearHover()
271 Вызывает ControlPoints.Empty()
272 Вызывает GeometrySet.Reset()
273 Вызывает DrawnControlSegments->Clear()
274 Вызывает DrawnControlPoints->Clear()
275 Вызывает SnapEngine.Reset()
```

<a id="sym-671800"></a>

## UCurveControlPointsMechanic::AppendPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 278 · function

```
int32 UCurveControlPointsMechanic::AppendPoint(const FVector3d & Point)
```

AST · строки 278–281

```
280 Возвращает InsertPointAt(ControlPoints.Num(), Point)
```

<a id="sym-671801"></a>

## UCurveControlPointsMechanic::InsertPointAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 283 · function

```
int32 UCurveControlPointsMechanic::InsertPointAt(int32 SequencePosition,const FVector3d & NewPointCoordinates,const int32 * KnownPointID)
```

AST · строки 283–352

```
286 Объявляет — int32 NewPointID = ControlPoints.InsertPointAt(SequencePosition, NewPointCoordinates, KnownPointID);
287 Вызывает GeometrySet.AddPoint(NewPointID, NewPointCoordinates)
288 Объявляет — FRenderablePoint RenderablePoint((FVector)NewPointCoordinates, CurrentPointsColor, PointsSize, DepthBias);
289 Вызывает DrawnControlPoints->InsertPoint(NewPointID, RenderablePoint)
292 Если (ControlPoints.Num() > 1)
294   Если (bIsLoop || SequencePosition != 0)
297     Объявляет — int32 PreviousSequencePosition = (SequencePosition + ControlPoints.Num() - 1) % ControlPoints.Num();
298     Объявляет — int32 PreviousID = ControlPoints.GetPointIDAt(PreviousSequencePosition);
300     Объявляет — FPolyline3d SegmentPolyline(ControlPoints.GetPointCoordinates(PreviousID), NewPointCoordinates);
302     Если (DrawnControlSegments->IsLineValid(PreviousID))
304       Вызывает DrawnControlSegments->SetLineEnd(PreviousID, (FVector)NewPointCoordinates)
306       Вызывает GeometrySet.UpdateCurve(PreviousID, SegmentPolyline)
308     Иначе
310       Объявляет — FRenderableLine RenderableSegment((FVector)ControlPoints.GetPointCoordinates(PreviousID), (FVector)NewPointCoordinates, CurrentSegmentsColor, SegmentsThickness, DepthBias);
312       Вызывает DrawnControlSegments->InsertLine(PreviousID, RenderableSegment)
314       Вызывает GeometrySet.AddCurve(PreviousID, SegmentPolyline)
317   Если (bIsLoop || SequencePosition != ControlPoints.Num() - 1)
320     Объявляет — int32 NextSequencePosition = (SequencePosition + 1) % ControlPoints.Num();
322     Объявляет — FPolyline3d SegmentPolyline(ControlPoints.GetPointCoordinatesAt(NextSequencePosition), NewPointCoordinates);
323     Вызывает GeometrySet.AddCurve(NewPointID, SegmentPolyline)
325     Объявляет — FRenderableLine RenderableSegment((FVector)NewPointCoordinates, (FVector)ControlPoints.GetPointCoordinatesAt(NextSequencePosition), CurrentSegmentsColor, SegmentsThickness, DepthBias);
327     Вызывает DrawnControlSegments->InsertLine(NewPointID, RenderableSegment)
332 Вызывает SnapEngine.InsertHistoryPoint(NewPointCoordinates, SequencePosition)
333 Если (bInteractiveInitializationMode)
336   Если (SequencePosition == ControlPoints.Num() - 1)
338     Вызывает SnapEngine.RemovePointTargetsByID(LastPointSnapID)
339     Вызывает SnapEngine.AddPointTarget(NewPointCoordinates, LastPointSnapID, EndpointSnapPriority)
342     Вызывает UpdateSnapTargetsForHover()
344   Если (SequencePosition == 0)
346     Вызывает SnapEngine.RemovePointTargetsByID(FirstPointSnapID)
347     Вызывает SnapEngine.AddPointTarget(NewPointCoordinates, FirstPointSnapID, EndpointSnapPriority)
351 Возвращает NewPointID
```

<a id="sym-671802"></a>

## UCurveControlPointsMechanic::SetIsLoop

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 354 · function

```
void UCurveControlPointsMechanic::SetIsLoop(bool bIsLoopIn)
```

AST · строки 354–381

```
357 Если (bIsLoopIn != bIsLoop)
360   Если (ControlPoints.Num() > 1)
362     Если (bIsLoopIn)
364       Объявляет — FPolyline3d SegmentPolyline(ControlPoints.GetPointCoordinates(ControlPoints.Last()), ControlPoints.GetPointCoordinates(ControlPoints.First()));
365       Вызывает GeometrySet.AddCurve(ControlPoints.Last(), SegmentPolyline)
367       Объявляет — FRenderableLine RenderableSegment((FVector)ControlPoints.GetPointCoordinates(ControlPoints.Last()), (FVector)ControlPoints.GetPointCoordinates(ControlPoints.First()), CurrentSegmentsColor, SegmentsThickness, DepthBias);
369       Вызывает DrawnControlSegments->InsertLine(ControlPoints.Last(), RenderableSegment)
371     Иначе
374       Вызывает GeometrySet.RemoveCurve(ControlPoints.Last())
375       Вызывает DrawnControlSegments->RemoveLine(ControlPoints.Last())
379   Записывает в bIsLoop значение bIsLoopIn
```

<a id="sym-671803"></a>

## UCurveControlPointsMechanic::ExtractPointPositions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 383 · function

```
void UCurveControlPointsMechanic::ExtractPointPositions(TArray<FVector3d> & PositionsOut)
```

AST · строки 383–389

```
385 Перебор — for (int32 PointID : ControlPoints.PointIDItr())
387   Вызывает PositionsOut.Add(ControlPoints.GetPointCoordinates(PointID))
```

<a id="sym-671804"></a>

## UCurveControlPointsMechanic::SetInteractiveInitialization

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 391 · function

```
void UCurveControlPointsMechanic::SetInteractiveInitialization(bool bOn)
```

AST · строки 391–428

```
394 Если (bInteractiveInitializationMode != bOn)
396   Записывает в bInteractiveInitializationMode значение bOn
399   Записывает в CurrentSegmentsColor значение bInteractiveInitializationMode ? InitializationCurveColor : NormalCurveColor
400   Записывает в CurrentPointsColor значение bInteractiveInitializationMode ? InitializationCurveColor : NormalCurveColor
401   Вызывает DrawnControlPoints->SetAllPointsColor(CurrentPointsColor)
402   Вызывает DrawnControlSegments->SetAllLinesColor(CurrentSegmentsColor)
404   Если (bOn)
407     Вызывает ClearSelection()
408     Вызывает ClearHover()
409     Вызывает SetIsLoop(false)
413     Если (ControlPoints.Num() > 0)
415       Вызывает SnapEngine.AddPointTarget(ControlPoints.GetPointCoordinates(ControlPoints.First()), FirstPointSnapID, EndpointSnapPriority)
416       Вызывает SnapEngine.AddPointTarget(ControlPoints.GetPointCoordinates(ControlPoints.Last()), LastPointSnapID, EndpointSnapPriority)
419     Вызывает SnapEngine.RegenerateTargetLinesAround(ControlPoints.Num())
421   Иначе
424     Вызывает SnapEngine.RemovePointTargetsByID(FirstPointSnapID)
425     Вызывает SnapEngine.RemovePointTargetsByID(LastPointSnapID)
```

<a id="sym-671805"></a>

## UCurveControlPointsMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 430 · function

```
void UCurveControlPointsMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

AST · строки 430–448

```
432 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(PointMovementTransactionText)
434 Записывает в GizmoStartPosition значение Proxy->GetTransform().GetTranslation()
436 Вызывает SelectedPointStartPositions.SetNum(SelectedPointIDs.Num())
437 Цикл — for (int32 i = 0; i < SelectedPointIDs.Num(); ++i)
439   Записывает в SelectedPointStartPositions[i] значение ControlPoints.GetPointCoordinates(SelectedPointIDs[i])
442 Если (SelectedPointIDs.Num() == 1)
444   Вызывает SnapEngine.RegenerateTargetLinesAround(ControlPoints.GetSequencePosition(SelectedPointIDs[0]), bIsLoop)
447 Записывает в bGizmoBeingDragged значение true
```

<a id="sym-671806"></a>

## UCurveControlPointsMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 450 · function

```
void UCurveControlPointsMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 450–496

```
452 Если (SelectedPointIDs.Num() == 0 || !bGizmoBeingDragged)
454   Завершает вызов без значения
457 Объявляет — bool bPointsChanged = false;
459 Объявляет — FVector Displacement = Transform.GetTranslation() - GizmoStartPosition;
460 Если (Displacement != FVector::ZeroVector)
463   Если (SelectedPointIDs.Num() == 1 && (bSnappingEnabled ^ bSnapToggle))
465     Объявляет — FVector3d NewLocation = SelectedPointStartPositions[0] + (FVector3d)Displacement;
466     Если (bSnappingEnabled ^ bSnapToggle)
468       Вызывает SnapEngine.UpdateSnappedPoint(NewLocation)
469       Если (SnapEngine.HaveActiveSnap())
471         Записывает в NewLocation значение SnapEngine.GetActiveSnapToPoint()
476     Если (ControlPoints.GetPointCoordinates(SelectedPointIDs[0]) != NewLocation)
478       Вызывает UpdatePointLocation(SelectedPointIDs[0], NewLocation)
479       Записывает в bPointsChanged значение true
482   Иначе
484     Цикл — for (int32 i = 0; i < SelectedPointIDs.Num(); ++i)
486       Вызывает UpdatePointLocation(SelectedPointIDs[i], SelectedPointStartPositions[i] + (FVector3d)Displacement)
488     Записывает в bPointsChanged значение true
492 Если (bPointsChanged)
494   Вызывает OnPointsChanged.Broadcast()
```

<a id="sym-671807"></a>

## UCurveControlPointsMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 498 · function

```
void UCurveControlPointsMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

AST · строки 498–526

```
500 Цикл — for (int32 i = 0; i < SelectedPointIDs.Num(); ++i)
502   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicMovementChange>( SelectedPointIDs[i], SelectedPointStartPositions[i], ControlPoints.GetPointCoordinates(SelectedPointIDs[i]), CurrentChangeStamp), PointMovementTransactionText)
510   Вызывает UpdateSnapHistoryPoint(ControlPoints.GetSequencePosition(SelectedPointIDs[i]), ControlPoints.GetPointCoordinates(SelectedPointIDs[i]))
513 Вызывает SelectedPointStartPositions.Reset()
516 Вызывает UpdateGizmoLocation()
519 Вызывает SnapEngine.ResetActiveSnap()
521 Вызывает UpdateSnapTargetsForHover()
523 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
525 Записывает в bGizmoBeingDragged значение false
```

<a id="sym-671808"></a>

## UCurveControlPointsMechanic::UpdatePointLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 528 · function

```
void UCurveControlPointsMechanic::UpdatePointLocation(int32 PointID,const FVector3d & NewLocation)
```

AST · строки 528–554

```
530 Вызывает ControlPoints.SetPointCoordinates(PointID, NewLocation)
531 Вызывает GeometrySet.UpdatePoint(PointID, NewLocation)
532 Вызывает DrawnControlPoints->SetPointPosition(PointID, (FVector)NewLocation)
534 Объявляет — int32 SequencePosition = ControlPoints.GetSequencePosition(PointID);
537 Если (bIsLoop || PointID != ControlPoints.First())
539   Объявляет — int32 PreviousSequencePosition = (SequencePosition + ControlPoints.Num() - 1) % ControlPoints.Num();
540   Вызывает DrawnControlSegments->SetLineEnd(ControlPoints.GetPointIDAt(PreviousSequencePosition), (FVector)NewLocation)
542   Объявляет — FPolyline3d SegmentPolyline(ControlPoints.GetPointCoordinatesAt(PreviousSequencePosition), NewLocation);
543   Вызывает GeometrySet.UpdateCurve(ControlPoints.GetPointIDAt(PreviousSequencePosition), SegmentPolyline)
547 Если (bIsLoop || PointID != ControlPoints.Last())
549   Вызывает DrawnControlSegments->SetLineStart(PointID, (FVector)NewLocation)
551   Объявляет — FPolyline3d SegmentPolyline(NewLocation, ControlPoints.GetPointCoordinatesAt((SequencePosition + 1) % ControlPoints.Num()));
552   Вызывает GeometrySet.UpdateCurve(PointID, SegmentPolyline)
```

<a id="sym-671809"></a>

## UCurveControlPointsMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 557 · function

```
bool UCurveControlPointsMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

AST · строки 557–591

```
559 Записывает в ResultOut значение FInputRayHit()
560 Объявляет — FGeometrySet3::FNearest Nearest;
563 Если (bInteractiveInitializationMode || (bInsertPointToggle && !bIsLoop && SelectedPointIDs.Num() == 1 && (SelectedPointIDs[0] == ControlPoints.First() || SelectedPointIDs[0] == ControlPoints.Last())))
567   Объявляет — FVector3d HitPoint;
568   Объявляет — bool bHit = DrawPlane.RayPlaneIntersection((FVector3d)ClickPos.WorldRay.Origin, (FVector3d)ClickPos.WorldRay.Direction, 2, HitPoint);
569   Если (bHit)
571     Записывает в ResultOut значение FInputRayHit(ClickPos.WorldRay.GetParameter((FVector)HitPoint))
573   Возвращает bHit
576 Иначе
576   Если (bInsertPointToggle)
578     Если (GeometrySet.FindNearestCurveToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
580       Записывает в ResultOut значение FInputRayHit(Nearest.RayParam)
581       Возвращает true
585   Иначе
585     Если (GeometrySet.FindNearestPointToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
587       Записывает в ResultOut значение FInputRayHit(Nearest.RayParam)
588       Возвращает true
590 Возвращает false
```

<a id="sym-671810"></a>

## UCurveControlPointsMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 593 · function

```
FInputRayHit UCurveControlPointsMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 593–598

```
595 Объявляет — FInputRayHit Result;
596 Вызывает HitTest(ClickPos, Result)
597 Возвращает Result
```

<a id="sym-671811"></a>

## UCurveControlPointsMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 600 · function

```
void UCurveControlPointsMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 600–729

```
602 Объявляет — FGeometrySet3::FNearest Nearest;
604 Если (bInteractiveInitializationMode)
606   Объявляет — FVector3d NewPointCoordinates;
607   Если (!DrawPlane.RayPlaneIntersection((FVector3d)ClickPos.WorldRay.Origin, (FVector3d)ClickPos.WorldRay.Direction, 2, NewPointCoordinates))
610     Завершает вызов без значения
614   Объявляет — bool bLeavingMode = false;
615   Вызывает SnapEngine.UpdateSnappedPoint(NewPointCoordinates)
616   Если (SnapEngine.HaveActiveSnap())
618     Если ((ControlPoints.Num() >= MinPointsForLoop && SnapEngine.GetActiveSnapTargetID() == FirstPointSnapID) || (ControlPoints.Num() >= MinPointsForNonLoop && SnapEngine.GetActiveSnapTargetID() == LastPointSnapID))
621       Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(InitializationCompletedTransactionText)
623       Объявляет — bool bClosedLoop = SnapEngine.GetActiveSnapTargetID() == FirstPointSnapID;
624       Вызывает SetIsLoop(bClosedLoop)
625       Вызывает SetInteractiveInitialization(false)
626       Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicModeChange>( true, bClosedLoop, CurrentChangeStamp), InitializationCompletedTransactionText)
629       Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
631       Записывает в bLeavingMode значение true
633     Иначе
633       Если (bSnappingEnabled ^ bSnapToggle)
635         Записывает в NewPointCoordinates значение SnapEngine.GetActiveSnapToPoint()
639     Вызывает SnapEngine.ResetActiveSnap()
642   Если (bLeavingMode)
644     Вызывает OnModeChanged.Broadcast()
646   Иначе
649     Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(PointAdditionTransactionText)
651     Объявляет — int32 NewPointID = InsertPointAt(ControlPoints.Num(), NewPointCoordinates);
652     Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicInsertionChange>( ControlPoints.Num() - 1, NewPointID, NewPointCoordinates, true, CurrentChangeStamp), PointAdditionTransactionText)
655     Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
656     Вызывает OnPointsChanged.Broadcast()
659     Вызывает UpdateSnapTargetsForHover()
663 Иначе
663   Если (bInsertPointToggle)
666     Если (GeometrySet.FindNearestCurveToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
668       Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(PointAdditionTransactionText)
670       Объявляет — int32 SequencePosition = ControlPoints.GetSequencePosition(Nearest.ID);
671       Объявляет — int32 NewPointID = InsertPointAt(SequencePosition + 1, Nearest.NearestGeoPoint);
672       Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicInsertionChange>( SequencePosition + 1, NewPointID, Nearest.NearestGeoPoint, true, CurrentChangeStamp), PointAdditionTransactionText)
675       Вызывает ChangeSelection(NewPointID, false)
677       Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
678       Вызывает OnPointsChanged.Broadcast()
682     Иначе
682       Если (SelectedPointIDs.Num() == 1 && !bIsLoop && (SelectedPointIDs[0] == ControlPoints.First() || SelectedPointIDs[0] == ControlPoints.Last()))
685         Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(PointAdditionTransactionText)
687         Объявляет — FVector3d NewPointCoordinates;
688         Вызывает DrawPlane.RayPlaneIntersection((FVector3d)ClickPos.WorldRay.Origin, (FVector3d)ClickPos.WorldRay.Direction, 2, NewPointCoordinates)
690         Если (bSnappingEnabled ^ bSnapToggle)
692           Вызывает SnapEngine.UpdateSnappedPoint(NewPointCoordinates)
693           Если (SnapEngine.HaveActiveSnap())
695             Записывает в NewPointCoordinates значение SnapEngine.GetActiveSnapToPoint()
696             Вызывает SnapEngine.ResetActiveSnap()
701         Объявляет — int32 NewPointID;
702         Если (SelectedPointIDs[0] == ControlPoints.First())
704           Записывает в NewPointID значение InsertPointAt(0, NewPointCoordinates)
705           Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicInsertionChange>( 0, NewPointID, NewPointCoordinates, true, CurrentChangeStamp), PointAdditionTransactionText)
708         Иначе
710           Записывает в NewPointID значение InsertPointAt(ControlPoints.Num(), NewPointCoordinates)
711           Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicInsertionChange>( ControlPoints.Num() - 1, NewPointID, NewPointCoordinates, true, CurrentChangeStamp), PointAdditionTransactionText)
714         Вызывает ChangeSelection(NewPointID, false)
716         Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
717         Вызывает OnPointsChanged.Broadcast()
721   Иначе
721     Если (GeometrySet.FindNearestPointToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
723       Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(PointSelectionTransactionText)
725       Вызывает ChangeSelection(Nearest.ID, bAddToSelectionToggle)
727       Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-671812"></a>

## UCurveControlPointsMechanic::ChangeSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 731 · function

```
void UCurveControlPointsMechanic::ChangeSelection(int32 NewPointID,bool bAddToSelection)
```

AST · строки 731–771

```
734 Если (!bAddToSelection && SelectedPointIDs.Num() > 0)
736   Перебор — for (int32 PointID : SelectedPointIDs)
740     Если (DrawnControlPoints->IsPointValid(PointID))
742       Вызывает DrawnControlPoints->SetPointColor(PointID, CurrentPointsColor)
744       Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicSelectionChange>( PointID, false, CurrentChangeStamp), PointDeselectionTransactionText)
749   Вызывает SelectedPointIDs.Empty()
754 Если (ControlPoints.IsValidPoint(NewPointID))
756   Если (bAddToSelection && DeselectPoint(NewPointID))
758     Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicSelectionChange>( NewPointID, false, CurrentChangeStamp), PointDeselectionTransactionText)
761   Иначе
763     Вызывает SelectPoint(NewPointID)
765     Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicSelectionChange>( NewPointID, true, CurrentChangeStamp), PointSelectionTransactionText)
770 Вызывает UpdateGizmoLocation()
```

<a id="sym-671813"></a>

## UCurveControlPointsMechanic::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 773 · function

```
void UCurveControlPointsMechanic::UpdateGizmoVisibility()
```

AST · строки 773–779

```
775 Если (PointTransformGizmo)
777   Вызывает PointTransformGizmo->SetVisibility( (SelectedPointIDs.Num() > 0) && (!bInsertPointToggle) )
```

<a id="sym-671814"></a>

## UCurveControlPointsMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 781 · function

```
void UCurveControlPointsMechanic::UpdateGizmoLocation()
```

AST · строки 781–801

```
783 Если (!PointTransformGizmo)
785   Завершает вызов без значения
788 Если (SelectedPointIDs.Num() > 0)
790   Объявляет — FVector3d NewGizmoLocation = FVector3d::Zero();
791   Перебор — for (int32 PointID : SelectedPointIDs)
793     Обновляет NewGizmoLocation операцией += с ControlPoints.GetPointCoordinates(PointID)
795   Обновляет NewGizmoLocation операцией /= с (double)SelectedPointIDs.Num()
797   Вызывает PointTransformGizmo->ReinitializeGizmoTransform(FTransform((FQuat)DrawPlane.Rotation, (FVector)NewGizmoLocation))
800 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671815"></a>

## UCurveControlPointsMechanic::SetPlane

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 803 · function

```
void UCurveControlPointsMechanic::SetPlane(const FFrame3d & DrawPlaneIn)
```

AST · строки 803–809

```
805 Записывает в DrawPlane значение DrawPlaneIn
806 Вызывает UpdateGizmoLocation()
808 Записывает в SnapEngine.Plane значение DrawPlane
```

<a id="sym-671816"></a>

## UCurveControlPointsMechanic::SetSnappingEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 811 · function

```
void UCurveControlPointsMechanic::SetSnappingEnabled(bool bOn)
```

Выполняет присваивание bSnappingEnabled из bOn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 811–814

```
813 Записывает в bSnappingEnabled значение bOn
```

<a id="sym-671817"></a>

## UCurveControlPointsMechanic::AddSnapLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 816 · function

```
void UCurveControlPointsMechanic::AddSnapLine(int32 LineID,const FLine3d & Line)
```

Передаёт управление SnapEngine.AddLineTarget с аргументами Line, LineSnapIDMin + LineID, LineSnapPriority. Сам вызов записан как отдельная инструкция.

AST · строки 816–819

```
818 Вызывает SnapEngine.AddLineTarget(Line, LineSnapIDMin + LineID, LineSnapPriority)
```

<a id="sym-671818"></a>

## UCurveControlPointsMechanic::RemoveSnapLine

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 821 · function

```
void UCurveControlPointsMechanic::RemoveSnapLine(int32 LineID)
```

Передаёт управление SnapEngine.RemoveLineTargetsByID с аргументами LineSnapIDMin + LineID. Сам вызов записан как отдельная инструкция.

AST · строки 821–824

```
823 Вызывает SnapEngine.RemoveLineTargetsByID(LineSnapIDMin + LineID)
```

<a id="sym-671819"></a>

## UCurveControlPointsMechanic::DeselectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 826 · function

```
bool UCurveControlPointsMechanic::DeselectPoint(int32 PointID)
```

AST · строки 826–841

```
828 Объявляет — bool PointFound = false;
829 Объявляет — int32 IndexInSelection;
830 Если (SelectedPointIDs.Find(PointID, IndexInSelection))
832   Вызывает SelectedPointIDs.RemoveAt(IndexInSelection)
833   Вызывает DrawnControlPoints->SetPointColor(PointID, CurrentPointsColor)
835   Записывает в PointFound значение true
837   Вызывает UpdateSnapTargetsForHover()
840 Возвращает PointFound
```

<a id="sym-671820"></a>

## UCurveControlPointsMechanic::SelectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 843 · function

```
void UCurveControlPointsMechanic::SelectPoint(int32 PointID)
```

AST · строки 843–849

```
845 Вызывает SelectedPointIDs.Add(PointID)
846 Вызывает DrawnControlPoints->SetPointColor(PointID, SelectedColor)
848 Вызывает UpdateSnapTargetsForHover()
```

<a id="sym-671821"></a>

## UCurveControlPointsMechanic::ClearSelection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 851 · function

```
void UCurveControlPointsMechanic::ClearSelection()
```

Передаёт управление ChangeSelection с аргументами -1, false. Сам вызов записан как отдельная инструкция.

AST · строки 851–854

```
853 Вызывает ChangeSelection(-1, false)
```

<a id="sym-671822"></a>

## UCurveControlPointsMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 856 · function

```
FInputRayHit UCurveControlPointsMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 856–861

```
858 Объявляет — FInputRayHit Result;
859 Вызывает HitTest(PressPos, Result)
860 Возвращает Result
```

<a id="sym-671823"></a>

## UCurveControlPointsMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 863 · function

```
void UCurveControlPointsMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnUpdateHover с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 863–866

```
865 Вызывает OnUpdateHover(DevicePos)
```

<a id="sym-671824"></a>

## UCurveControlPointsMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 868 · function

```
void UCurveControlPointsMechanic::ClearHover()
```

AST · строки 868–877

```
870 Если (HoveredPointID >= 0)
872   Вызывает DrawnControlPoints->SetPointColor(HoveredPointID, PreHoverPointColor)
873   Записывает в HoveredPointID значение -1
875 Вызывает PreviewPoint->Clear()
876 Вызывает PreviewSegment->Clear()
```

<a id="sym-671825"></a>

## UCurveControlPointsMechanic::UpdateSnapTargetsForHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 879 · function

```
void UCurveControlPointsMechanic::UpdateSnapTargetsForHover()
```

AST · строки 879–911

```
881 Если (ControlPoints.Num() == 0)
884   Вызывает SnapEngine.RegenerateTargetLines(false, false)
885   Завершает вызов без значения
888 Если (bInteractiveInitializationMode)
890   Вызывает SnapEngine.RegenerateTargetLinesAround(ControlPoints.Num())
892 Иначе
892   Если (SelectedPointIDs.Num() == 1)
894     Если (SelectedPointIDs[0] == ControlPoints.First())
896       Вызывает SnapEngine.RegenerateTargetLinesAround(-1)
898     Иначе
898       Если (SelectedPointIDs[0] == ControlPoints.Last())
900         Вызывает SnapEngine.RegenerateTargetLinesAround(ControlPoints.Num())
902       Иначе
904         Вызывает SnapEngine.RegenerateTargetLines(false, false)
907   Иначе
909     Вызывает SnapEngine.RegenerateTargetLines(false, false)
```

<a id="sym-671826"></a>

## UCurveControlPointsMechanic::UpdateSnapHistoryPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 913 · function

```
void UCurveControlPointsMechanic::UpdateSnapHistoryPoint(int32 Index,FVector3d NewPosition)
```

AST · строки 913–917

```
915 Вызывает SnapEngine.RemoveHistoryPoint(Index)
916 Вызывает SnapEngine.InsertHistoryPoint(NewPosition, Index)
```

<a id="sym-671827"></a>

## UCurveControlPointsMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 919 · function

```
bool UCurveControlPointsMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 919–1010

```
921 Объявляет — FGeometrySet3::FNearest Nearest;
924 Если (!bInteractiveInitializationMode && bInsertPointToggle && GeometrySet.FindNearestCurveToRay((FRay3d)DevicePos.WorldRay, Nearest, GeometrySetToleranceTest))
926   Вызывает ClearHover()
927   Объявляет — FRenderablePoint RenderablePoint((FVector)Nearest.NearestGeoPoint, PreviewColor, PointsSize, DepthBias);
928   Вызывает PreviewPoint->InsertPoint(0, RenderablePoint)
933 Иначе
933   Если (bInteractiveInitializationMode || (bInsertPointToggle && SelectedPointIDs.Num() == 1 && (SelectedPointIDs[0] == ControlPoints.First() || SelectedPointIDs[0] == ControlPoints.Last())))
936     Объявляет — FVector3d HitPoint;
937     Если (!DrawPlane.RayPlaneIntersection((FVector3d)DevicePos.WorldRay.Origin, (FVector3d)DevicePos.WorldRay.Direction, 2, HitPoint))
940       Возвращает false
942     Иначе
944       Объявляет — FColor LastSegmentColor = PreviewColor;
947       Если (bInteractiveInitializationMode || (bSnappingEnabled ^ bSnapToggle))
949         Вызывает SnapEngine.UpdateSnappedPoint(HitPoint)
950         Если (SnapEngine.HaveActiveSnap())
953           Объявляет — bool bEndingInitMode = (ControlPoints.Num() >= MinPointsForLoop && SnapEngine.GetActiveSnapTargetID() == FirstPointSnapID) || (ControlPoints.Num() >= MinPointsForNonLoop && SnapEngine.GetActiveSnapTargetID() == LastPointSnapID);
956           Если (bEndingInitMode)
958             Записывает в LastSegmentColor значение HighlightColor
963           Если ((bSnappingEnabled ^ bSnapToggle) || bEndingInitMode)
965             Записывает в HitPoint значение SnapEngine.GetActiveSnapToPoint()
967           Иначе
970             Вызывает SnapEngine.ResetActiveSnap()
976       Вызывает ClearHover()
977       Объявляет — FRenderablePoint RenderablePoint((FVector)HitPoint, PreviewColor, PointsSize, DepthBias);
978       Вызывает PreviewPoint->InsertPoint(0, RenderablePoint)
980       Если (ControlPoints.Num() > 0)
982         Объявляет — int32 OriginPointID = bInteractiveInitializationMode ? ControlPoints.Last() : SelectedPointIDs[0];
984         Объявляет — FRenderableLine RenderableLine((FVector)ControlPoints.GetPointCoordinates(OriginPointID), (FVector)HitPoint, LastSegmentColor, SegmentsThickness, DepthBias);
986         Вызывает PreviewSegment->InsertLine(0, RenderableLine)
992   Иначе
992     Если (!bInsertPointToggle && GeometrySet.FindNearestPointToRay((FRay3d)DevicePos.WorldRay, Nearest, GeometrySetToleranceTest))
995       Если (Nearest.ID != HoveredPointID)
997         Вызывает ClearHover()
998         Записывает в HoveredPointID значение Nearest.ID
999         Записывает в PreHoverPointColor значение DrawnControlPoints->GetPoint(HoveredPointID).Color
1000         Вызывает DrawnControlPoints->SetPointColor(HoveredPointID, HoverColor)
1003     Иначе
1006       Возвращает false
1009 Возвращает true
```

<a id="sym-671828"></a>

## UCurveControlPointsMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1012 · function

```
void UCurveControlPointsMechanic::OnEndHover()
```

AST · строки 1012–1016

```
1014 Вызывает ClearHover()
1015 Вызывает SnapEngine.ResetActiveSnap()
```

<a id="sym-671829"></a>

## UCurveControlPointsMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1019 · function

```
void UCurveControlPointsMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 1019–1031

```
1021 Если (ModifierID == ShiftModifierId)
1023   Записывает в bAddToSelectionToggle значение bIsOn
1024   Записывает в bSnapToggle значение bIsOn
1026 Иначе
1026   Если (ModifierID == CtrlModifierId)
1028     Записывает в bInsertPointToggle значение bIsOn
1029     Вызывает UpdateGizmoVisibility()
```

<a id="sym-671830"></a>

## UCurveControlPointsMechanic::DeleteSelectedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1034 · function

```
void UCurveControlPointsMechanic::DeleteSelectedPoints()
```

AST · строки 1034–1086

```
1036 Если (SelectedPointIDs.Num() == 0)
1038   Завершает вызов без значения
1041 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(PointDeletionTransactionText)
1053 Объявляет — TArray<int32> PointsToDelete = SelectedPointIDs;
1054 Вызывает ClearSelection()
1057 Если (bAutoRevertToInteractiveInitialization)
1059   Объявляет — int32 NumPointsRemaining = ControlPoints.Num() - PointsToDelete.Num();
1061   Если ((bIsLoop && NumPointsRemaining < MinPointsForLoop) || (!bIsLoop && NumPointsRemaining < MinPointsForNonLoop))
1066     Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicModeChange>( false, bIsLoop, CurrentChangeStamp), InitializationCompletedTransactionText)
1069     Вызывает SetInteractiveInitialization(true)
1070     Вызывает OnModeChanged.Broadcast()
1075 Перебор — for (int32 PointID : PointsToDelete)
1077   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FCurveControlPointsMechanicInsertionChange>( ControlPoints.GetSequencePosition(PointID), PointID, ControlPoints.GetPointCoordinates(PointID), false, CurrentChangeStamp), PointDeletionTransactionText)
1080   Вызывает DeletePoint(PointID)
1083 Вызывает OnPointsChanged.Broadcast()
1085 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
```

<a id="sym-671831"></a>

## UCurveControlPointsMechanic::DeletePoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1088 · function

```
int32 UCurveControlPointsMechanic::DeletePoint(int32 PointID)
```

AST · строки 1088–1155

```
1090 Объявляет — int32 SequencePosition = ControlPoints.GetSequencePosition(PointID);
1094 Если (ControlPoints.Num() > 1 && (bIsLoop || SequencePosition > 0))
1096   Объявляет — int32 PreviousPointID = ControlPoints.GetPointIDAt((SequencePosition + ControlPoints.Num() - 1) % ControlPoints.Num());
1099   Если (ControlPoints.Num() > 2 && (bIsLoop || SequencePosition < ControlPoints.Num() - 1))
1102     Объявляет — FVector3d NextPointCoordinates = ControlPoints.GetPointCoordinatesAt((SequencePosition + 1) % ControlPoints.Num());
1104     Вызывает DrawnControlSegments->SetLineEnd(PreviousPointID, (FVector)NextPointCoordinates)
1105     Объявляет — FPolyline3d SegmentPolyline(ControlPoints.GetPointCoordinates(PreviousPointID), NextPointCoordinates);
1106     Вызывает GeometrySet.UpdateCurve(PreviousPointID, SegmentPolyline)
1108   Иначе
1111     Вызывает GeometrySet.RemoveCurve(PreviousPointID)
1112     Вызывает DrawnControlSegments->RemoveLine(PreviousPointID)
1117 Если (DrawnControlSegments->IsLineValid(PointID))
1119   Вызывает GeometrySet.RemoveCurve(PointID)
1120   Вызывает DrawnControlSegments->RemoveLine(PointID)
1124 Вызывает GeometrySet.RemovePoint(PointID)
1125 Вызывает DrawnControlPoints->RemovePoint(PointID)
1126 Вызывает ControlPoints.RemovePointAt(SequencePosition)
1128 Вызывает SnapEngine.RemoveHistoryPoint(SequencePosition)
1131 Если (bInteractiveInitializationMode)
1134   Если (SequencePosition == ControlPoints.Num())
1136     Вызывает SnapEngine.RemovePointTargetsByID(LastPointSnapID)
1137     Если (ControlPoints.Num() > 0)
1139       Вызывает SnapEngine.AddPointTarget(ControlPoints.GetPointCoordinates(ControlPoints.Last()), LastPointSnapID, EndpointSnapPriority)
1142     Вызывает UpdateSnapTargetsForHover()
1144   Если (SequencePosition == 0)
1146     Вызывает SnapEngine.RemovePointTargetsByID(FirstPointSnapID)
1147     Если (ControlPoints.Num() > 0)
1149       Вызывает SnapEngine.AddPointTarget(ControlPoints.GetPointCoordinates(ControlPoints.First()), FirstPointSnapID, EndpointSnapPriority)
1154 Возвращает PointID
```

<a id="sym-671832"></a>

## FCurveControlPointsMechanicSelectionChange::FCurveControlPointsMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1160 · function

```
FCurveControlPointsMechanicSelectionChange::FCurveControlPointsMechanicSelectionChange(int32 PointIDIn,bool AddedIn,int32 ChangeStampIn)
```

AST · строки 1160–1165

```
1162 Инициализирует — : PointID(PointIDIn) , Added(AddedIn) , ChangeStamp(ChangeStampIn)
1165 Пустое тело функции.
```

<a id="sym-671833"></a>

## FCurveControlPointsMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1167 · function

```
void FCurveControlPointsMechanicSelectionChange::Apply(UObject * Object)
```

AST · строки 1167–1179

```
1169 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1170 Если (Added)
1172   Вызывает Mechanic->SelectPoint(PointID)
1174 Иначе
1176   Вызывает Mechanic->DeselectPoint(PointID)
1178 Вызывает Mechanic->UpdateGizmoLocation()
```

<a id="sym-671834"></a>

## FCurveControlPointsMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1181 · function

```
void FCurveControlPointsMechanicSelectionChange::Revert(UObject * Object)
```

AST · строки 1181–1193

```
1183 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1184 Если (Added)
1186   Вызывает Mechanic->DeselectPoint(PointID)
1188 Иначе
1190   Вызывает Mechanic->SelectPoint(PointID)
1192 Вызывает Mechanic->UpdateGizmoLocation()
```

<a id="sym-671835"></a>

## FCurveControlPointsMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1195 · function

```
FString FCurveControlPointsMechanicSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FCurveControlPointsMechanicSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1195–1198

```
1197 Возвращает TEXT("FCurveControlPointsMechanicSelectionChange")
```

<a id="sym-671836"></a>

## FCurveControlPointsMechanicInsertionChange::FCurveControlPointsMechanicInsertionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1201 · function

```
FCurveControlPointsMechanicInsertionChange::FCurveControlPointsMechanicInsertionChange(int32 SequencePositionIn,int32 PointIDIn,const FVector3d & CoordinatesIn,bool AddedIn,int32 ChangeStampIn)
```

AST · строки 1201–1208

```
1203 Инициализирует — : SequencePosition(SequencePositionIn) , PointID(PointIDIn) , Coordinates(CoordinatesIn) , Added(AddedIn) , ChangeStamp(ChangeStampIn)
1208 Пустое тело функции.
```

<a id="sym-671837"></a>

## FCurveControlPointsMechanicInsertionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1210 · function

```
void FCurveControlPointsMechanicInsertionChange::Apply(UObject * Object)
```

AST · строки 1210–1222

```
1212 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1213 Если (Added)
1215   Вызывает Mechanic->InsertPointAt(SequencePosition, Coordinates, &PointID)
1217 Иначе
1219   Вызывает Mechanic->DeletePoint(PointID)
1221 Вызывает Mechanic->OnPointsChanged.Broadcast()
```

<a id="sym-671838"></a>

## FCurveControlPointsMechanicInsertionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1224 · function

```
void FCurveControlPointsMechanicInsertionChange::Revert(UObject * Object)
```

AST · строки 1224–1236

```
1226 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1227 Если (Added)
1229   Вызывает Mechanic->DeletePoint(PointID)
1231 Иначе
1233   Вызывает Mechanic->InsertPointAt(SequencePosition, Coordinates, &PointID)
1235 Вызывает Mechanic->OnPointsChanged.Broadcast()
```

<a id="sym-671839"></a>

## FCurveControlPointsMechanicInsertionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1238 · function

```
FString FCurveControlPointsMechanicInsertionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FCurveControlPointsMechanicSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1238–1241

```
1240 Возвращает TEXT("FCurveControlPointsMechanicSelectionChange")
```

<a id="sym-671840"></a>

## FCurveControlPointsMechanicModeChange::FCurveControlPointsMechanicModeChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1243 · function

```
FCurveControlPointsMechanicModeChange::FCurveControlPointsMechanicModeChange(bool bDoneWithInitializationIn,bool bIsLoopIn,int32 ChangeStampIn)
```

AST · строки 1243–1247

```
1244 Инициализирует — : bDoneWithInitialization(bDoneWithInitializationIn) , bIsLoop(bIsLoopIn) , ChangeStamp(ChangeStampIn)
1247 Пустое тело функции.
```

<a id="sym-671841"></a>

## FCurveControlPointsMechanicModeChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1249 · function

```
void FCurveControlPointsMechanicModeChange::Apply(UObject * Object)
```

AST · строки 1249–1263

```
1251 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1252 Если (bDoneWithInitialization)
1254   Вызывает Mechanic->SetInteractiveInitialization(false)
1255   Вызывает Mechanic->SetIsLoop(bIsLoop)
1257 Иначе
1259   Вызывает Mechanic->SetInteractiveInitialization(true)
1260   Вызывает Mechanic->SetIsLoop(false)
1262 Вызывает Mechanic->OnModeChanged.Broadcast()
```

<a id="sym-671842"></a>

## FCurveControlPointsMechanicModeChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1265 · function

```
void FCurveControlPointsMechanicModeChange::Revert(UObject * Object)
```

AST · строки 1265–1279

```
1267 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1268 Если (bDoneWithInitialization)
1270   Вызывает Mechanic->SetInteractiveInitialization(true)
1271   Вызывает Mechanic->SetIsLoop(false)
1273 Иначе
1275   Вызывает Mechanic->SetInteractiveInitialization(false)
1276   Вызывает Mechanic->SetIsLoop(bIsLoop)
1278 Вызывает Mechanic->OnModeChanged.Broadcast()
```

<a id="sym-671843"></a>

## FCurveControlPointsMechanicModeChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1281 · function

```
FString FCurveControlPointsMechanicModeChange::ToString() const
```

Возвращает результат TEXT с аргументами "FCurveControlPointsMechanicModeChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1281–1284

```
1283 Возвращает TEXT("FCurveControlPointsMechanicModeChange")
```

<a id="sym-671844"></a>

## FCurveControlPointsMechanicMovementChange::FCurveControlPointsMechanicMovementChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1287 · function

```
FCurveControlPointsMechanicMovementChange::FCurveControlPointsMechanicMovementChange(int32 PointIDIn,const FVector3d & OriginalPositionIn,const FVector3d & NewPositionIn,int32 ChangeStampIn)
```

AST · строки 1287–1293

```
1289 Инициализирует — : PointID(PointIDIn) , OriginalPosition(OriginalPositionIn) , NewPosition(NewPositionIn) , ChangeStamp(ChangeStampIn)
1293 Пустое тело функции.
```

<a id="sym-671845"></a>

## FCurveControlPointsMechanicMovementChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1295 · function

```
void FCurveControlPointsMechanicMovementChange::Apply(UObject * Object)
```

AST · строки 1295–1303

```
1297 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1298 Вызывает Mechanic->UpdatePointLocation(PointID, NewPosition)
1299 Вызывает Mechanic->UpdateGizmoLocation()
1300 Вызывает Mechanic->UpdateSnapHistoryPoint(Mechanic->ControlPoints.GetSequencePosition(PointID), NewPosition)
1301 Вызывает Mechanic->UpdateSnapTargetsForHover()
1302 Вызывает Mechanic->OnPointsChanged.Broadcast()
```

<a id="sym-671846"></a>

## FCurveControlPointsMechanicMovementChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1305 · function

```
void FCurveControlPointsMechanicMovementChange::Revert(UObject * Object)
```

AST · строки 1305–1313

```
1307 Объявляет — UCurveControlPointsMechanic* Mechanic = Cast<UCurveControlPointsMechanic>(Object);
1308 Вызывает Mechanic->UpdatePointLocation(PointID, OriginalPosition)
1309 Вызывает Mechanic->UpdateGizmoLocation()
1310 Вызывает Mechanic->UpdateSnapHistoryPoint(Mechanic->ControlPoints.GetSequencePosition(PointID), OriginalPosition)
1311 Вызывает Mechanic->UpdateSnapTargetsForHover()
1312 Вызывает Mechanic->OnPointsChanged.Broadcast()
```

<a id="sym-671847"></a>

## FCurveControlPointsMechanicMovementChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1315 · function

```
FString FCurveControlPointsMechanicMovementChange::ToString() const
```

Возвращает результат TEXT с аргументами "FCurveControlPointsMechanicMovementChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1315–1318

```
1317 Возвращает TEXT("FCurveControlPointsMechanicMovementChange")
```

<a id="sym-671848"></a>

## UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1325 · function

```
UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints(const FOrderedPoints & ToCopy)
```

Границы Ctags · строки 1325–1329

```
1328 Пустое тело функции.
```

<a id="sym-671849"></a>

## UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1331 · function

```
UCurveControlPointsMechanic::FOrderedPoints::FOrderedPoints(const TArray<FVector3d> & PointSequence)
```

Передаёт управление ReInitialize с аргументами PointSequence. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1331–1334

```
1333 Вызывает ReInitialize(PointSequence)
```

<a id="sym-671850"></a>

## UCurveControlPointsMechanic::FOrderedPoints::AppendPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1336 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::AppendPoint(const FVector3d & PointCoordinates)
```

Границы Ctags · строки 1336–1342

```
1338 Объявляет — int32 PointID = Vertices.Add(PointCoordinates);
1339 Вызывает Sequence.Add(PointID)
1340 Вызывает PointIDToSequencePosition.Add(PointID, Sequence.Num()-1)
1341 Возвращает PointID
```

<a id="sym-671851"></a>

## UCurveControlPointsMechanic::FOrderedPoints::InsertPointAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1344 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::InsertPointAt(int32 SequencePosition,const FVector3d & VertCoordinates,const int32 * KnownPointID)
```

Границы Ctags · строки 1344–1367

```
1348 Цикл — for (int32 i = SequencePosition; i < Sequence.Num(); ++i)
1350   Операция — ++PointIDToSequencePosition[Sequence[i]]
1353 Объявляет — int32 PointID;
1354 Если (KnownPointID)
1356   Вызывает Vertices.Insert(*KnownPointID, VertCoordinates)
1357   Записывает в PointID значение *KnownPointID
1359 Иначе
1361   Записывает в PointID значение Vertices.Add(VertCoordinates)
1364 Вызывает Sequence.Insert(PointID, SequencePosition)
1365 Вызывает PointIDToSequencePosition.Add(PointID, SequencePosition)
1366 Возвращает PointID
```

<a id="sym-671852"></a>

## UCurveControlPointsMechanic::FOrderedPoints::RemovePointAt

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1369 · function

```
int32 UCurveControlPointsMechanic::FOrderedPoints::RemovePointAt(int32 SequencePosition)
```

Границы Ctags · строки 1369–1385

```
1371 Вызывает check(SequencePosition >= 0 && SequencePosition < Sequence.Num())
1374 Цикл — for (int32 i = SequencePosition + 1; i < Sequence.Num(); ++i)
1376   Операция — --PointIDToSequencePosition[Sequence[i]]
1379 Объявляет — int32 PointID = Sequence[SequencePosition];
1380 Вызывает Vertices.RemoveAt(PointID)
1381 Вызывает Sequence.RemoveAt(SequencePosition)
1382 Вызывает PointIDToSequencePosition.Remove(PointID)
1384 Возвращает PointID
```

<a id="sym-671853"></a>

## UCurveControlPointsMechanic::FOrderedPoints::Empty

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1387 · function

```
void UCurveControlPointsMechanic::FOrderedPoints::Empty()
```

Границы Ctags · строки 1387–1392

```
1389 Вызывает Vertices.Empty()
1390 Вызывает Sequence.Empty()
1391 Вызывает PointIDToSequencePosition.Empty()
```

<a id="sym-671854"></a>

## UCurveControlPointsMechanic::FOrderedPoints::ReInitialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/CurveControlPointsMechanic.cpp, строка 1394 · function

```
void UCurveControlPointsMechanic::FOrderedPoints::ReInitialize(const TArray<FVector3d> & PointSequence)
```

Границы Ctags · строки 1394–1407

```
1396 Вызывает Empty()
1398 Вызывает Vertices.Reserve(PointSequence.Num())
1399 Вызывает Sequence.Reserve(PointSequence.Num())
1400 Вызывает PointIDToSequencePosition.Reserve(PointSequence.Num())
1401 Цикл — for (int i = 0; i < PointSequence.Num(); ++i)
1403   Объявляет — int32 PointID = Vertices.Add(PointSequence[i]);
1404   Вызывает Sequence.Add(PointID)
1405   Вызывает PointIDToSequencePosition.Add(PointID, i)
```

<a id="sym-671855"></a>

## FDragAlignmentBase::AddToGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 22 · function

```
void FDragAlignmentBase::AddToGizmo(UCombinedTransformGizmo * TransformGizmo,const TArray<const UPrimitiveComponent * > * ComponentsToIgnoreInAlignment,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToIncludeInAlignment)
```

AST · строки 22–96

```
25 Если (!ensureMsgf(TransformGizmo && TransformGizmo->ActiveTarget, TEXT("Drag Alignment AddToGizmo method must " "be called on a gizmo that is already initialized.")))
28   Завершает вызов без значения
34 Объявляет — TSharedPtr<TArray<const UPrimitiveComponent*>> GizmoComponentsToIgnore = MakeShared<TArray<const UPrimitiveComponent*>>();
35 Если (ensure(TransformGizmo->GetGizmoActor()))
37   Вызывает TransformGizmo->GetGizmoActor()->GetComponents<const UPrimitiveComponent*>(*GizmoComponentsToIgnore)
40 Объявляет — TSharedPtr<TArray<const UPrimitiveComponent*>> CombinedComponentsToIgnore = GizmoComponentsToIgnore;
41 Если (ComponentsToIgnoreInAlignment)
45   Записывает в CombinedComponentsToIgnore значение MakeShared<TArray<const UPrimitiveComponent*>>(*ComponentsToIgnoreInAlignment)
46   Вызывает CombinedComponentsToIgnore->Append(*GizmoComponentsToIgnore)
50 Объявляет — TSharedPtr<TArray<const UPrimitiveComponent*>> ComponentsToInclude;
51 Если (InvisibleComponentsToIncludeInAlignment)
53   Записывает в ComponentsToInclude значение MakeShared<TArray<const UPrimitiveComponent*>>(*InvisibleComponentsToIncludeInAlignment)
58 Вызывает TransformGizmo->SetWorldAlignmentFunctions( [this]() { return GetAlignmentModeEnabled(); }, [this, CombinedComponentsToIgnore, ComponentsToInclude](const FRay& WorldRay, FVector& OutputPoint) { return CastRay(WorldRay, OutputPoint, CombinedComponentsToIgnore.Get(), ComponentsToInclude.Get(), true); })
69 Если (URepositionableTransformGizmo* RepositionableGizmo = Cast<URepositionableTransformGizmo>(TransformGizmo))
71   Вызывает RepositionableGizmo->SetPivotAlignmentFunctions( [this]() { return GetAlignmentModeEnabled(); }, [this, GizmoComponentsToIgnore, ComponentsToInclude](const FRay& WorldRay, FVector& OutputPoint) { return CastRay(WorldRay, OutputPoint, GizmoComponentsToIgnore.Get(), ComponentsToInclude.Get(), /*bUseFilter*/ false); })
80 Вызывает TransformGizmo->ActiveTarget->OnTransformChanged.AddWeakLambda(GetUObjectContainer(), [this](UTransformProxy*, FTransform NewTransform) { OnGizmoTransformChanged(NewTransform); })
83 Вызывает TransformGizmo->ActiveTarget->OnPivotChanged.AddWeakLambda(GetUObjectContainer(), [this](UTransformProxy*, FTransform NewTransform) { OnGizmoTransformChanged(NewTransform); })
88 Вызывает TransformGizmo->ActiveTarget->OnEndTransformEdit.AddWeakLambda(GetUObjectContainer(), [this](UTransformProxy*) { bPreviewEndpointsValid = false; bWaitingOnProjectedResult = false; })
92 Вызывает TransformGizmo->ActiveTarget->OnEndPivotEdit.AddWeakLambda(GetUObjectContainer(), [this](UTransformProxy*) { bPreviewEndpointsValid = false; bWaitingOnProjectedResult = false; })
```

<a id="sym-671856"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 59 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0102()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Возвращает GetAlignmentModeEnabled()
```

<a id="sym-671857"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 60 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0202(const FRay& WorldRay, FVector& OutputPoint)
```

Лямбда AST · строки 60–62

```
60 Захват лямбды — [this, CombinedComponentsToIgnore, ComponentsToInclude]
61 Возвращает CastRay(WorldRay, OutputPoint, CombinedComponentsToIgnore.Get(), ComponentsToInclude.Get(), true)
```

<a id="sym-671858"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 72 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0302()
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [this]
72 Возвращает GetAlignmentModeEnabled()
```

<a id="sym-671859"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 73 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0402(const FRay& WorldRay, FVector& OutputPoint)
```

Лямбда AST · строки 73–75

```
73 Захват лямбды — [this, GizmoComponentsToIgnore, ComponentsToInclude]
74 Возвращает CastRay(WorldRay, OutputPoint, GizmoComponentsToIgnore.Get(), ComponentsToInclude.Get(), /*bUseFilter*/ false)
```

<a id="sym-671860"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 80 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0502(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 80–82

```
80 Захват лямбды — [this]
81 Вызывает OnGizmoTransformChanged(NewTransform)
```

<a id="sym-671861"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 83 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0602(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 83–85

```
83 Захват лямбды — [this]
84 Вызывает OnGizmoTransformChanged(NewTransform)
```

<a id="sym-671862"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0702

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 88 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0702(UTransformProxy*)
```

Лямбда AST · строки 88–91

```
88 Захват лямбды — [this]
89 Записывает в bPreviewEndpointsValid значение false
90 Записывает в bWaitingOnProjectedResult значение false
```

<a id="sym-671863"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0802

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 92 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0802(UTransformProxy*)
```

Лямбда AST · строки 92–95

```
92 Захват лямбды — [this]
93 Записывает в bPreviewEndpointsValid значение false
94 Записывает в bWaitingOnProjectedResult значение false
```

<a id="sym-671864"></a>

## FDragAlignmentBase::AddToGizmo

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 98 · function

```
void FDragAlignmentBase::AddToGizmo(UIntervalGizmo * IntervalGizmo,const TArray<const UPrimitiveComponent * > * ComponentsToIgnoreInAlignment,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToIncludeInAlignment)
```

AST · строки 98–134

```
103 Объявляет — TSharedPtr<TArray<const UPrimitiveComponent*>> ComponentsToIgnorePersistent;
104 Если (ComponentsToIgnoreInAlignment)
106   Записывает в ComponentsToIgnorePersistent значение MakeShared<TArray<const UPrimitiveComponent*>>(*ComponentsToIgnoreInAlignment)
108 Объявляет — TSharedPtr<TArray<const UPrimitiveComponent*>> ComponentsToIncludePersistent;
109 Если (InvisibleComponentsToIncludeInAlignment)
111   Записывает в ComponentsToIncludePersistent значение MakeShared<TArray<const UPrimitiveComponent*>>(*InvisibleComponentsToIncludeInAlignment)
115 Вызывает IntervalGizmo->SetWorldAlignmentFunctions( [this]() { return GetAlignmentModeEnabled(); }, [this, ComponentsToIgnorePersistent, ComponentsToIncludePersistent](const FRay& WorldRay, FVector& OutputPoint) { return CastRay(WorldRay, OutputPoint, ComponentsToIgnorePersistent.Get(), ComponentsToIncludePersistent.Get(), true); })
123 Вызывает IntervalGizmo->OnIntervalChanged.AddWeakLambda(GetUObjectContainer(), [this](UIntervalGizmo* Gizmo, FVector Direction, float NewParam) { FTransform Transform = Gizmo->GetGizmoTransform(); Transform.AddToTranslation(Transform.Rotator().RotateVector(Direction) * NewParam); OnGizmoTransformChanged(Transform); })
130 Вызывает IntervalGizmo->OnEndIntervalGizmoEdit.AddWeakLambda(GetUObjectContainer(), [this](UIntervalGizmo*) { bPreviewEndpointsValid = false; bWaitingOnProjectedResult = false; })
```

<a id="sym-671865"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0902

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 116 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0902()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Возвращает GetAlignmentModeEnabled()
```

<a id="sym-671866"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0a02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 117 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0a02(const FRay& WorldRay, FVector& OutputPoint)
```

Лямбда AST · строки 117–119

```
117 Захват лямбды — [this, ComponentsToIgnorePersistent, ComponentsToIncludePersistent]
118 Возвращает CastRay(WorldRay, OutputPoint, ComponentsToIgnorePersistent.Get(), ComponentsToIncludePersistent.Get(), true)
```

<a id="sym-671867"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0b02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 123 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0b02(UIntervalGizmo* Gizmo, FVector Direction, float NewParam)
```

Лямбда AST · строки 123–127

```
123 Захват лямбды — [this]
124 Объявляет — FTransform Transform = Gizmo->GetGizmoTransform();
125 Вызывает Transform.AddToTranslation(Transform.Rotator().RotateVector(Direction) * NewParam)
126 Вызывает OnGizmoTransformChanged(Transform)
```

<a id="sym-671868"></a>

## FDragAlignmentBase::AddToGizmo::__anonddcb946c0c02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 130 · function

```
FDragAlignmentBase::AddToGizmo::__anonddcb946c0c02(UIntervalGizmo*)
```

Лямбда AST · строки 130–133

```
130 Захват лямбды — [this]
131 Записывает в bPreviewEndpointsValid значение false
132 Записывает в bWaitingOnProjectedResult значение false
```

<a id="sym-671869"></a>

## FDragAlignmentBase::OnGizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 136 · function

```
void FDragAlignmentBase::OnGizmoTransformChanged(FTransform NewTransform)
```

AST · строки 136–145

```
139 Если (bWaitingOnProjectedResult)
141   Записывает в LastProjectedResult значение (FVector3d)NewTransform.GetLocation()
142   Записывает в bPreviewEndpointsValid значение true
144 Записывает в bWaitingOnProjectedResult значение false
```

<a id="sym-671870"></a>

## FDragAlignmentBase::InitializeDeformedMeshRayCast

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 147 · function

```
void FDragAlignmentBase::InitializeDeformedMeshRayCast(TFunction<FDynamicMeshAABBTree3 * ()> GetSpatialIn,const FTransform3d & TargetTransform,const FGroupTopologyDeformer * LinearDeformer)
```

AST · строки 147–238

```
150 Если (LinearDeformer)
153   Объявляет — const FDynamicMesh3* Mesh = LinearDeformer->GetMesh();
154   Записывает в MeshRayCastTriangleFilter значение [Mesh, LinearDeformer](int32 Tid) { FIndex3i Vids = Mesh->GetTriangle(Tid); for (int32 i = 0; i < 3; ++i) { if (LinearDeformer->GetModifiedVertices().Contains(Vids[i])) { return false; } } return true; }
169 Записывает в MeshRayCast значение [this, GetSpatialIn, TargetTransform](const FRay& WorldRay, FHitResult& HitResult, bool bUseFilter) { // Transform ray into local space FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction)); UE::Geometry::Normalize(LocalRay.Direction); FDynamicMeshAABBTree3* Spatial = GetSpatialIn(); const FDynamicMesh3* Mesh = Spatial->GetMesh(); // Do the actual ray cast. Note that if we're using the filter, then we're presumably deforming the // mesh, and the aabb tree will not be updated. In that case, we want to tell it to not perform // that check, since we'll be relying on the filter to make sure that we're not hitting anything // invalid. double RayTValue; int32 HitTid; IMeshSpatial::FQueryOptions Options; if (bUseFilter) { Options.TriangleFilterF = [this](int32 Tid) { return MeshRayCastTriangleFilter(Tid); }; Options.bAllowUnsafeModifiedMeshQueries = true; } if (!Spatial->FindNearestHitTriangle(LocalRay, RayTValue, HitTid, Options)) { return false; } // See if we're close enough to one of the triangle's vertices to snap to it. We have // to do this check in world space since scaling will affect things. FVector3d WorldHitPoint = (FVector3d)WorldRay.PointAt(RayTValue); FVector3d Vert1, Vert2, Vert3; Mesh->GetTriVertices(HitTid, Vert1, Vert2, Vert3); Vert1 = TargetTransform.TransformPosition(Vert1); Vert2 = TargetTransform.TransformPosition(Vert2); Vert3 = TargetTransform.TransformPosition(Vert3); FVector3d* ClosestVert = &Vert1; double MinDistSquared = DistanceSquared(WorldHitPoint, Vert1); double DistSquared = DistanceSquared(WorldHitPoint, Vert2); if (DistSquared < MinDistSquared) { ClosestVert = &Vert2; MinDistSquared = DistSquared; } DistSquared = DistanceSquared(WorldHitPoint, Vert3); if (DistSquared < MinDistSquared) { ClosestVert = &Vert3; } // Check if we're close enough to snap. if (ToolSceneQueriesUtil::PointSnapQuery(CachedCameraState, WorldHitPoint, *ClosestVert, VisualAngleSnapThreshold)) { HitResult = FHitResult(WorldRay.Origin, (FVector)*ClosestVert); HitResult.ImpactPoint = (FVector)*ClosestVert; HitResult.Item = VERT_HIT_TYPE_ID; } else { HitResult = FHitResult(WorldRay.Origin, (FVector)WorldHitPoint); HitResult.ImpactPoint = (FVector)WorldHitPoint; HitResult.Item = TRIANGLE_HIT_TYPE_ID; } HitResult.Distance = WorldRay.GetParameter(HitResult.ImpactPoint); HitResult.ImpactNormal = (FVector)Mesh->GetTriNormal(HitTid); return true; }
```

<a id="sym-671871"></a>

## FDragAlignmentBase::InitializeDeformedMeshRayCast::__anonddcb946c0d02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 155 · function

```
FDragAlignmentBase::InitializeDeformedMeshRayCast::__anonddcb946c0d02(int32 Tid)
```

Лямбда AST · строки 155–165

```
154 Захват лямбды — [Mesh, LinearDeformer]
156 Объявляет — FIndex3i Vids = Mesh->GetTriangle(Tid);
157 Цикл — for (int32 i = 0; i < 3; ++i)
159   Если (LinearDeformer->GetModifiedVertices().Contains(Vids[i]))
161     Возвращает false
164 Возвращает true
```

<a id="sym-671872"></a>

## FDragAlignmentBase::InitializeDeformedMeshRayCast::__anonddcb946c0e02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 170 · function

```
FDragAlignmentBase::InitializeDeformedMeshRayCast::__anonddcb946c0e02(const FRay& WorldRay, FHitResult& HitResult, bool bUseFilter)
```

Лямбда AST · строки 170–237

```
169 Захват лямбды — [this, GetSpatialIn, TargetTransform]
172 Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
174 Вызывает UE::Geometry::Normalize(LocalRay.Direction)
176 Объявляет — FDynamicMeshAABBTree3* Spatial = GetSpatialIn();
177 Объявляет — const FDynamicMesh3* Mesh = Spatial->GetMesh();
183 Объявляет — double RayTValue;
184 Объявляет — int32 HitTid;
185 Объявляет — IMeshSpatial::FQueryOptions Options;
186 Если (bUseFilter)
188   Записывает в Options.TriangleFilterF значение [this](int32 Tid) { return MeshRayCastTriangleFilter(Tid); }
189   Записывает в Options.bAllowUnsafeModifiedMeshQueries значение true
191 Если (!Spatial->FindNearestHitTriangle(LocalRay, RayTValue, HitTid, Options))
193   Возвращает false
198 Объявляет — FVector3d WorldHitPoint = (FVector3d)WorldRay.PointAt(RayTValue);
200 Объявляет — FVector3d Vert1, Vert2, Vert3;
201 Вызывает Mesh->GetTriVertices(HitTid, Vert1, Vert2, Vert3)
202 Записывает в Vert1 значение TargetTransform.TransformPosition(Vert1)
203 Записывает в Vert2 значение TargetTransform.TransformPosition(Vert2)
204 Записывает в Vert3 значение TargetTransform.TransformPosition(Vert3)
206 Объявляет — FVector3d* ClosestVert = &Vert1;
207 Объявляет — double MinDistSquared = DistanceSquared(WorldHitPoint, Vert1);
208 Объявляет — double DistSquared = DistanceSquared(WorldHitPoint, Vert2);
209 Если (DistSquared < MinDistSquared)
211   Записывает в ClosestVert значение &Vert2
212   Записывает в MinDistSquared значение DistSquared
214 Записывает в DistSquared значение DistanceSquared(WorldHitPoint, Vert3)
215 Если (DistSquared < MinDistSquared)
217   Записывает в ClosestVert значение &Vert3
221 Если (ToolSceneQueriesUtil::PointSnapQuery(CachedCameraState, WorldHitPoint, *ClosestVert, VisualAngleSnapThreshold))
223   Записывает в HitResult значение FHitResult(WorldRay.Origin, (FVector)*ClosestVert)
224   Записывает в HitResult.ImpactPoint значение (FVector)*ClosestVert
225   Записывает в HitResult.Item значение VERT_HIT_TYPE_ID
227 Иначе
229   Записывает в HitResult значение FHitResult(WorldRay.Origin, (FVector)WorldHitPoint)
230   Записывает в HitResult.ImpactPoint значение (FVector)WorldHitPoint
231   Записывает в HitResult.Item значение TRIANGLE_HIT_TYPE_ID
233 Записывает в HitResult.Distance значение WorldRay.GetParameter(HitResult.ImpactPoint)
234 Записывает в HitResult.ImpactNormal значение (FVector)Mesh->GetTriNormal(HitTid)
236 Возвращает true
```

<a id="sym-671873"></a>

## FDragAlignmentBase::InitializeDeformedMeshRayCast::__anonddcb946c0e02::__anonddcb946c0f02

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 188 · function

```
FDragAlignmentBase::InitializeDeformedMeshRayCast::__anonddcb946c0e02::__anonddcb946c0f02(int32 Tid)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [this]
188 Возвращает MeshRayCastTriangleFilter(Tid)
```

<a id="sym-671874"></a>

## FDragAlignmentBase::CastRay

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 248 · function

```
bool FDragAlignmentBase::CastRay(const FRay & WorldRay,FVector & OutputPoint,const TArray<const UPrimitiveComponent * > * ComponentsToIgnore,const TArray<const UPrimitiveComponent * > * InvisibleComponentsToInclude,bool bUseFilter)
```

AST · строки 248–278

```
253 Объявляет — bool bHit = false;
254 Объявляет — FHitResult MeshHitResult;
255 Если (MeshRayCast && MeshRayCast(WorldRay, MeshHitResult, bUseFilter))
257   Записывает в bHit значение true
258   Записывает в LastHitResult значение MeshHitResult
259   Записывает в OutputPoint значение LastHitResult.ImpactPoint
262 Объявляет — FHitResult WorldHitResult;
263 Если (WorldRayCast && WorldRayCast(WorldRay, WorldHitResult, ComponentsToIgnore, InvisibleComponentsToInclude) && (!bHit || WorldHitResult.Distance < MeshHitResult.Distance))
267   Записывает в bHit значение true
268   Записывает в LastHitResult значение WorldHitResult
269   Записывает в OutputPoint значение LastHitResult.ImpactPoint
275 Записывает в bWaitingOnProjectedResult значение bHit
276 Записывает в bPreviewEndpointsValid значение false
277 Возвращает bHit
```

<a id="sym-671875"></a>

## FDragAlignmentBase::SetupInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 285 · function

```
void FDragAlignmentBase::SetupInternal()
```

AST · строки 285–327

```
288 Записывает в WorldRayCast значение [this](const FRay& WorldRay, FHitResult& HitResult, const TArray<const UPrimitiveComponent*>* ComponentsToIgnore, const TArray<const UPrimitiveComponent*>* InvisibleComponentsToInclude) { bool bSuccess = false; FVector3d QueryPoint = (FVector3d)WorldRay.PointAt(1); FVector3d SnapPoint; ToolSceneQueriesUtil::FSnapGeometry SnapGeometry; // Try to snap to visible vertices/edges first ToolSceneQueriesUtil::FFindSceneSnapPointParams SnapParams; SnapParams.SnappingManager = GetSnappingManager(); SnapParams.CameraState = CachedCameraState; SnapParams.Point = &QueryPoint; SnapParams.SnapPointOut = &SnapPoint; SnapParams.bEdges = true; SnapParams.bVertices = true; SnapParams.VisualAngleThreshold = VisualAngleSnapThreshold; SnapParams.SnapGeometryOut = &SnapGeometry; SnapParams.ComponentsToIgnore = ComponentsToIgnore; SnapParams.InvisibleComponentsToInclude = InvisibleComponentsToInclude; if (ToolSceneQueriesUtil::FindSceneSnapPoint(SnapParams)) { HitResult = FHitResult(WorldRay.Origin, (FVector)SnapPoint); HitResult.ImpactPoint = (FVector)SnapPoint; HitResult.Distance = WorldRay.GetParameter(HitResult.ImpactPoint); HitResult.Item = SnapGeometry.PointCount == 1 ? VERT_HIT_TYPE_ID : EDGE_HIT_TYPE_ID; bSuccess = true; } // If we failed, try to hit a simple triangle else if (ToolSceneQueriesUtil::FindNearestVisibleObjectHit(GetSnappingManager(), HitResult, WorldRay, ComponentsToIgnore)) { HitResult.Item = TRIANGLE_HIT_TYPE_ID; bSuccess = true; } return bSuccess; }
```

<a id="sym-671876"></a>

## FDragAlignmentBase::SetupInternal::__anonddcb946c1002

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 291 · function

```
FDragAlignmentBase::SetupInternal::__anonddcb946c1002(const FRay& WorldRay, FHitResult& HitResult, const TArray<const UPrimitiveComponent*>* ComponentsToIgnore, const TArray<const UPrimitiveComponent*>* InvisibleComponentsToInclude)
```

Лямбда AST · строки 291–326

```
288 Захват лямбды — [this]
292 Объявляет — bool bSuccess = false;
293 Объявляет — FVector3d QueryPoint = (FVector3d)WorldRay.PointAt(1);
294 Объявляет — FVector3d SnapPoint;
295 Объявляет — ToolSceneQueriesUtil::FSnapGeometry SnapGeometry;
298 Объявляет — ToolSceneQueriesUtil::FFindSceneSnapPointParams SnapParams;
299 Записывает в SnapParams.SnappingManager значение GetSnappingManager()
300 Записывает в SnapParams.CameraState значение CachedCameraState
301 Записывает в SnapParams.Point значение &QueryPoint
302 Записывает в SnapParams.SnapPointOut значение &SnapPoint
303 Записывает в SnapParams.bEdges значение true
304 Записывает в SnapParams.bVertices значение true
305 Записывает в SnapParams.VisualAngleThreshold значение VisualAngleSnapThreshold
306 Записывает в SnapParams.SnapGeometryOut значение &SnapGeometry
307 Записывает в SnapParams.ComponentsToIgnore значение ComponentsToIgnore
308 Записывает в SnapParams.InvisibleComponentsToInclude значение InvisibleComponentsToInclude
310 Если (ToolSceneQueriesUtil::FindSceneSnapPoint(SnapParams))
312   Записывает в HitResult значение FHitResult(WorldRay.Origin, (FVector)SnapPoint)
313   Записывает в HitResult.ImpactPoint значение (FVector)SnapPoint
314   Записывает в HitResult.Distance значение WorldRay.GetParameter(HitResult.ImpactPoint)
315   Записывает в HitResult.Item значение SnapGeometry.PointCount == 1 ? VERT_HIT_TYPE_ID : EDGE_HIT_TYPE_ID
316   Записывает в bSuccess значение true
319 Иначе
319   Если (ToolSceneQueriesUtil::FindNearestVisibleObjectHit(GetSnappingManager(), HitResult, WorldRay, ComponentsToIgnore))
321     Записывает в HitResult.Item значение TRIANGLE_HIT_TYPE_ID
322     Записывает в bSuccess значение true
325 Возвращает bSuccess
```

<a id="sym-671877"></a>

## FDragAlignmentBase::RenderInternal

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 330 · function

```
void FDragAlignmentBase::RenderInternal(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 330–382

```
333 Записывает в CachedCameraState значение GetCameraState()
335 Если (!bPreviewEndpointsValid)
337   Завершает вызов без значения
340 Объявляет — FColor Color = FColor::Orange;
341 Объявляет — FViewCameraState CameraState = RenderAPI->GetCameraState();
342 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
344 Объявляет — float PDIScale = CameraState.GetPDIScalingFactor();
345 Объявляет — double VisualAngleRenderThreshold = 0.5;
347 Объявляет — FToolDataVisualizer Renderer;
348 Вызывает Renderer.BeginFrame(RenderAPI, CameraState)
350 Если (LastHitResult.Item == TRIANGLE_HIT_TYPE_ID)
353   Объявляет — FFrame3d HitFrame = FFrame3d((FVector3d)LastHitResult.ImpactPoint, (FVector3d)LastHitResult.ImpactNormal);
355   Объявляет — float TickLength = (float)ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, HitFrame.Origin, 0.8);
356   Объявляет — float TickThickness = 4 * PDIScale;
358   Вызывает Renderer.DrawLine( HitFrame.PointAt(-TickLength, -TickLength, 0), HitFrame.PointAt(TickLength, TickLength, 0), Color, TickThickness, false)
361   Вызывает Renderer.DrawLine( HitFrame.PointAt(-TickLength, TickLength, 0), HitFrame.PointAt(TickLength, -TickLength, 0), Color, TickThickness, false)
365   Вызывает Renderer.DrawCircle( HitFrame.Origin, HitFrame.Z(), 2.0 * TickLength, 8, Color, 1.0, false)
368 Иначе
370   Вызывает PDI->DrawPoint(LastHitResult.ImpactPoint, Color, 10.0f * PDIScale, SDPG_Foreground)
374 Если (ToolSceneQueriesUtil::CalculateNormalizedViewVisualAngleD( CameraState, (FVector3d)LastHitResult.ImpactPoint, LastProjectedResult) > VisualAngleRenderThreshold)
377   Вызывает PDI->DrawLine(LastHitResult.ImpactPoint, (FVector)LastProjectedResult, Color, SDPG_Foreground, 0.5f * PDIScale, 0.0f, true)
381 Вызывает Renderer.EndFrame()
```

<a id="sym-671878"></a>

## UDragAlignmentMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 387 · function

```
void UDragAlignmentMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 387–397

```
389 Вызывает UInteractionMechanic::Setup(ParentToolIn)
392 Объявляет — UKeyAsModifierInputBehavior* AlignmentToggleBehavior = NewObject<UKeyAsModifierInputBehavior>();
393 Вызывает AlignmentToggleBehavior->Initialize(this, AlignmentModifierID, FInputDeviceState::IsCtrlKeyDown)
394 Вызывает ParentTool->AddInputBehavior(AlignmentToggleBehavior)
396 Вызывает SetupInternal()
```

<a id="sym-671879"></a>

## UDragAlignmentMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 399 · function

```
void UDragAlignmentMechanic::Shutdown()
```

AST · строки 399–401

```
400 Пустое тело функции.
```

<a id="sym-671880"></a>

## UDragAlignmentMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 404 · function

```
void UDragAlignmentMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление RenderInternal с аргументами RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 404–407

```
406 Вызывает RenderInternal(RenderAPI)
```

<a id="sym-671881"></a>

## UDragAlignmentMechanic::GetSnappingManager

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 409 · function

```
USceneSnappingManager * UDragAlignmentMechanic::GetSnappingManager()
```

AST · строки 409–412

```
411 Возвращает USceneSnappingManager::Find(GetParentTool()->GetToolManager())
```

<a id="sym-671882"></a>

## UDragAlignmentMechanic::GetCameraState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 414 · function

```
FViewCameraState UDragAlignmentMechanic::GetCameraState()
```

AST · строки 414–419

```
416 Объявляет — FViewCameraState CurState;
417 Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CurState)
418 Возвращает CurState
```

<a id="sym-671883"></a>

## UDragAlignmentMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 421 · function

```
void UDragAlignmentMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 421–431

```
423 Если (ModifierID == AlignmentModifierID)
425   Записывает в bAlignmentToggle значение bIsOn
427 Если (!bAlignmentToggle)
429   Записывает в bPreviewEndpointsValid значение false
```

<a id="sym-671884"></a>

## UDragAlignmentInteraction::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 436 · function

```
void UDragAlignmentInteraction::Setup(USceneSnappingManager * SnappingManager)
```

AST · строки 436–440

```
438 Записывает в this->SceneSnappingManager значение SnappingManager
439 Вызывает SetupInternal()
```

<a id="sym-671885"></a>

## UDragAlignmentInteraction::RegisterAsBehaviorTarget

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 442 · function

```
void UDragAlignmentInteraction::RegisterAsBehaviorTarget(UKeyAsModifierInputBehavior * KeyModifierBehavior)
```

Передаёт управление KeyModifierBehavior->Initialize с аргументами this, AlignmentModifierID, FInputDeviceState::IsCtrlKeyDown. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает KeyModifierBehavior->Initialize(this, AlignmentModifierID, FInputDeviceState::IsCtrlKeyDown)
```

<a id="sym-671886"></a>

## UDragAlignmentInteraction::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 448 · function

```
void UDragAlignmentInteraction::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 448–458

```
450 Если (ModifierID == AlignmentModifierID)
452   Записывает в bAlignmentToggle значение bIsOn
454 Если (!bAlignmentToggle)
456   Записывает в bPreviewEndpointsValid значение false
```

<a id="sym-671887"></a>

## UDragAlignmentInteraction::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/DragAlignmentMechanic.cpp, строка 459 · function

```
void UDragAlignmentInteraction::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 459–463

```
461 Записывает в LastRenderCameraState значение RenderAPI->GetCameraState()
462 Вызывает RenderInternal(RenderAPI)
```

<a id="sym-671888"></a>

## LatticeControlPointMechanicLocals::Toggle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 30 · function

```
void LatticeControlPointMechanicLocals::Toggle(TSet<int> & Selection,const TSet<int> & NewSelection)
```

AST · строки 30–39

```
32 Перебор — for (const int& NewElement : NewSelection)
34   Если (Selection.Remove(NewElement) == 0)
36     Вызывает Selection.Add(NewElement)
```

<a id="sym-671889"></a>

## LatticeControlPointMechanicLocals::IsEqual

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 42 · function

```
bool LatticeControlPointMechanicLocals::IsEqual(const TSet<int32> & A,const TSet<int32> & B)
```

AST · строки 42–51

```
44 Если (A.Num() != B.Num())
46   Возвращает false
50 Возвращает A.Includes(B)
```

<a id="sym-671890"></a>

## ULatticeControlPointsMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 55 · function

```
void ULatticeControlPointsMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 55–123

```
57 Вызывает UInteractionMechanic::Setup(ParentToolIn)
59 Записывает в MarqueeMechanic значение NewObject<URectangleMarqueeMechanic>(this)
60 Записывает в MarqueeMechanic->bUseExternalClickDragBehavior значение true
61 Вызывает MarqueeMechanic->Setup(ParentToolIn)
62 Вызывает MarqueeMechanic->OnDragRectangleStarted.AddUObject(this, &ULatticeControlPointsMechanic::OnDragRectangleStarted)
63 Вызывает MarqueeMechanic->OnDragRectangleChanged.AddUObject(this, &ULatticeControlPointsMechanic::OnDragRectangleChanged)
64 Вызывает MarqueeMechanic->OnDragRectangleFinished.AddUObject(this, &ULatticeControlPointsMechanic::OnDragRectangleFinished)
66 Объявляет — USingleClickOrDragInputBehavior* ClickOrDragBehavior = NewObject<USingleClickOrDragInputBehavior>();
67 Вызывает ClickOrDragBehavior->Initialize(this, MarqueeMechanic)
68 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
69 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
70 Вызывает ParentTool->AddInputBehavior(ClickOrDragBehavior)
72 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
73 Вызывает HoverBehavior->Initialize(this)
74 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
76 Записывает в DrawnControlPoints значение NewObject<UPointSetComponent>()
77 Вызывает DrawnControlPoints->SetPointMaterial( ToolSetupUtil::GetDefaultPointComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ true))
79 Записывает в DrawnLatticeEdges значение NewObject<ULineSetComponent>()
80 Вызывает DrawnLatticeEdges->SetLineMaterial( ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ true))
83 Записывает в NormalPointColor значение FColor::Red
84 Записывает в NormalSegmentColor значение FColor::Red
85 Записывает в HoverColor значение FColor::Green
86 Записывает в SelectedColor значение FColor::Yellow
87 Записывает в SegmentsThickness значение 1.0f
88 Записывает в PointsSize значение 6.0f
90 Записывает в GeometrySetToleranceTest значение [this](const FVector3d& Position1, const FVector3d& Position2) { if (CachedCameraState.bIsOrthographic) { // We could just always use ToolSceneQueriesUtil::PointSnapQuery. But in ortho viewports, we happen to know // that the only points that we will ever give this function will be the closest points between a ray and // some geometry, meaning that the vector between them will be orthogonal to the view ray. With this knowledge, // we can do the tolerance computation more efficiently than PointSnapQuery can, since we don't need to project // down to the view plane. // As in PointSnapQuery, we convert our angle-based tolerance to one we can use in an ortho viewport (instead of // dividing our field of view into 90 visual angle degrees, we divide the plane into 90 units). float OrthoTolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * CachedCameraState.OrthoWorldCoordinateWidth / 90.0; return DistanceSquared(Position1, Position2) < OrthoTolerance * OrthoTolerance; } else { return ToolSceneQueriesUtil::PointSnapQuery(CachedCameraState, Position1, Position2); } }
109 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
110 Записывает в PointTransformProxy значение NewObject<UTransformProxy>(this)
113 Записывает в PointTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::FullTranslateRotateScale, this)
116 Вызывает PointTransformProxy->OnTransformChanged.AddUObject(this, &ULatticeControlPointsMechanic::GizmoTransformChanged)
117 Вызывает PointTransformProxy->OnBeginTransformEdit.AddUObject(this, &ULatticeControlPointsMechanic::GizmoTransformStarted)
118 Вызывает PointTransformProxy->OnEndTransformEdit.AddUObject(this, &ULatticeControlPointsMechanic::GizmoTransformEnded)
119 Вызывает PointTransformGizmo->SetActiveTarget(PointTransformProxy)
120 Вызывает PointTransformGizmo->SetVisibility(false)
121 Записывает в PointTransformGizmo->bUseContextCoordinateSystem значение false
122 Записывает в PointTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
```

<a id="sym-671891"></a>

## ULatticeControlPointsMechanic::Setup::__anon9c78e1730102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 90 · function

```
ULatticeControlPointsMechanic::Setup::__anon9c78e1730102(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 90–107

```
90 Захват лямбды — [this]
91 Если (CachedCameraState.bIsOrthographic)
100   Объявляет — float OrthoTolerance = ToolSceneQueriesUtil::GetDefaultVisualAngleSnapThreshD() * CachedCameraState.OrthoWorldCoordinateWidth / 90.0;
101   Возвращает DistanceSquared(Position1, Position2) < OrthoTolerance * OrthoTolerance
103 Иначе
105   Возвращает ToolSceneQueriesUtil::PointSnapQuery(CachedCameraState, Position1, Position2)
```

<a id="sym-671892"></a>

## ULatticeControlPointsMechanic::SetCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 125 · function

```
void ULatticeControlPointsMechanic::SetCoordinateSystem(EToolContextCoordinateSystem InCoordinateSystem)
```

AST · строки 125–129

```
127 Записывает в PointTransformGizmo->CurrentCoordinateSystem значение InCoordinateSystem
128 Вызывает UpdateGizmoLocation()
```

<a id="sym-671893"></a>

## ULatticeControlPointsMechanic::GetCoordinateSystem

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 131 · function

```
EToolContextCoordinateSystem ULatticeControlPointsMechanic::GetCoordinateSystem() const
```

AST · строки 131–134

```
133 Возвращает PointTransformGizmo->CurrentCoordinateSystem
```

<a id="sym-671894"></a>

## ULatticeControlPointsMechanic::UpdateSetPivotMode

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 137 · function

```
void ULatticeControlPointsMechanic::UpdateSetPivotMode(bool bInSetPivotMode)
```

Выполняет присваивание PointTransformProxy->bSetPivotMode из bInSetPivotMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в PointTransformProxy->bSetPivotMode значение bInSetPivotMode
```

<a id="sym-671895"></a>

## ULatticeControlPointsMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 143 · function

```
void ULatticeControlPointsMechanic::Initialize(const TArray<FVector3d> & Points,const TArray<FVector2i> & Edges,const FTransform3d & InLocalToWorldTransform)
```

AST · строки 143–155

```
147 Записывает в LocalToWorldTransform значение InLocalToWorldTransform
148 Записывает в ControlPoints значение Points
149 Вызывает SelectedPointIDs.Empty()
150 Записывает в LatticeEdges значение Edges
151 Вызывает UpdateGizmoLocation()
152 Вызывает RebuildDrawables()
153 Операция — ++CurrentChangeStamp
154 Записывает в bHasChanged значение false
```

<a id="sym-671896"></a>

## ULatticeControlPointsMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 157 · function

```
void ULatticeControlPointsMechanic::SetWorld(UWorld * World)
```

AST · строки 157–192

```
160 Если (PreviewGeometryActor)
162   Вызывает PreviewGeometryActor->Destroy()
166 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
167 Объявляет — FActorSpawnParameters SpawnInfo;
168 Записывает в PreviewGeometryActor значение World->SpawnActor<APreviewGeometryActor>(FVector::ZeroVector, Rotation, SpawnInfo)
171 Вызывает DrawnControlPoints->Rename(nullptr, PreviewGeometryActor)
172 Вызывает PreviewGeometryActor->SetRootComponent(DrawnControlPoints)
173 Если (DrawnControlPoints->IsRegistered())
175   Вызывает DrawnControlPoints->ReregisterComponent()
177 Иначе
179   Вызывает DrawnControlPoints->RegisterComponent()
182 Вызывает DrawnLatticeEdges->Rename(nullptr, PreviewGeometryActor)
183 Вызывает DrawnLatticeEdges->AttachToComponent(DrawnControlPoints, FAttachmentTransformRules::KeepWorldTransform)
184 Если (DrawnLatticeEdges->IsRegistered())
186   Вызывает DrawnLatticeEdges->ReregisterComponent()
188 Иначе
190   Вызывает DrawnLatticeEdges->RegisterComponent()
```

<a id="sym-671897"></a>

## ULatticeControlPointsMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 194 · function

```
void ULatticeControlPointsMechanic::Shutdown()
```

AST · строки 194–207

```
196 Вызывает LongTransactions.CloseAll(GetParentTool()->GetToolManager())
198 Если (PreviewGeometryActor)
200   Вызывает PreviewGeometryActor->Destroy()
201   Записывает в PreviewGeometryActor значение nullptr
205 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
206 Вызывает GizmoManager->DestroyAllGizmosByOwner(this)
```

<a id="sym-671898"></a>

## ULatticeControlPointsMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 210 · function

```
void ULatticeControlPointsMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 210–216

```
213 Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CachedCameraState)
215 Вызывает MarqueeMechanic->Render(RenderAPI)
```

<a id="sym-671899"></a>

## ULatticeControlPointsMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 218 · function

```
void ULatticeControlPointsMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление MarqueeMechanic->DrawHUD с аргументами Canvas, RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает MarqueeMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-671900"></a>

## ULatticeControlPointsMechanic::RebuildDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 224 · function

```
void ULatticeControlPointsMechanic::RebuildDrawables()
```

AST · строки 224–256

```
226 Вызывает DrawnControlPoints->Clear()
227 Вызывает GeometrySet.Reset()
228 Цикл — for (int32 PointIndex = 0; PointIndex < ControlPoints.Num(); ++PointIndex)
230   Объявляет — const FVector3d& P = ControlPoints[PointIndex];
231   Вызывает DrawnControlPoints->InsertPoint(PointIndex, FRenderablePoint(static_cast<FVector>(P), NormalPointColor, PointsSize))
232   Вызывает GeometrySet.AddPoint(PointIndex, P)
235 Перебор — for (int32 PointID : SelectedPointIDs)
237   Если (DrawnControlPoints->IsPointValid(PointID))
239     Вызывает DrawnControlPoints->SetPointColor(PointID, SelectedColor)
243 Перебор — for (const TPair<int32, FColor>& Override : ColorOverrides)
245   Вызывает DrawnControlPoints->SetPointColor(Override.Key, Override.Value)
248 Вызывает DrawnLatticeEdges->Clear()
249 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < LatticeEdges.Num(); ++EdgeIndex)
251   Объявляет — const FVector3d& A = ControlPoints[LatticeEdges[EdgeIndex].X];
252   Объявляет — const FVector3d& B = ControlPoints[LatticeEdges[EdgeIndex].Y];
253   Объявляет — int32 SegmentID = DrawnLatticeEdges->AddLine(FVector(A), FVector(B), NormalSegmentColor, SegmentsThickness);
254   Вызывает check(SegmentID == EdgeIndex)
```

<a id="sym-671901"></a>

## ULatticeControlPointsMechanic::UpdateDrawables

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 259 · function

```
void ULatticeControlPointsMechanic::UpdateDrawables()
```

AST · строки 259–292

```
261 Вызывает UpdateGizmoVisibility()
263 Цикл — for (int32 PointIndex = 0; PointIndex < ControlPoints.Num(); ++PointIndex)
265   Объявляет — const FVector3d& P = ControlPoints[PointIndex];
266   Вызывает DrawnControlPoints->SetPointPosition(PointIndex, static_cast<FVector>(P))
267   Вызывает DrawnControlPoints->SetPointColor(PointIndex, NormalPointColor)
269   Вызывает GeometrySet.UpdatePoint(PointIndex, P)
272 Перебор — for (int32 PointID : SelectedPointIDs)
274   Если (DrawnControlPoints->IsPointValid(PointID))
276     Вызывает DrawnControlPoints->SetPointColor(PointID, SelectedColor)
280 Перебор — for (const TPair<int32, FColor>& Override : ColorOverrides)
282   Вызывает DrawnControlPoints->SetPointColor(Override.Key, Override.Value)
285 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < LatticeEdges.Num(); ++EdgeIndex)
287   Объявляет — const FVector3d& A = ControlPoints[LatticeEdges[EdgeIndex].X];
288   Объявляет — const FVector3d& B = ControlPoints[LatticeEdges[EdgeIndex].Y];
289   Вызывает DrawnLatticeEdges->SetLineStart(EdgeIndex, FVector(A))
290   Вызывает DrawnLatticeEdges->SetLineEnd(EdgeIndex, FVector(B))
```

<a id="sym-671902"></a>

## ULatticeControlPointsMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 295 · function

```
void ULatticeControlPointsMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

AST · строки 295–310

```
297 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LatticePointMovementTransactionText)
299 Записывает в GizmoStartPosition значение Proxy->GetTransform().GetTranslation()
300 Записывает в GizmoStartRotation значение Proxy->GetTransform().GetRotation()
301 Записывает в GizmoStartScale значение Proxy->GetTransform().GetScale3D()
303 Вызывает SelectedPointStartPositions.Empty()
304 Перебор — for (int32 PointID : SelectedPointIDs)
306   Вызывает SelectedPointStartPositions.Add(PointID, ControlPoints[PointID])
309 Записывает в bGizmoBeingDragged значение true
```

<a id="sym-671903"></a>

## ULatticeControlPointsMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 312 · function

```
void ULatticeControlPointsMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 312–347

```
314 Если (SelectedPointIDs.Num() == 0 || !bGizmoBeingDragged)
316   Завершает вызов без значения
319 Если (PointTransformProxy->bSetPivotMode)
321   Завершает вызов без значения
324 Объявляет — FQuaterniond DeltaRotation = FQuaterniond(Transform.GetRotation() * GizmoStartRotation.Inverse());
325 Объявляет — FVector DeltaScale = Transform.GetScale3D() / GizmoStartScale;
327 Объявляет — FTransformSRT3d DeltaTransform;
328 Вызывает DeltaTransform.SetRotation((FQuaterniond)DeltaRotation)
329 Вызывает DeltaTransform.SetTranslation((FVector3d)Transform.GetTranslation())
331 Перебор — for (int32 PointID : SelectedPointIDs)
333   Объявляет — FVector3d PointPosition = SelectedPointStartPositions[PointID];
336   Обновляет PointPosition операцией -= с (FVector3d)GizmoStartPosition
338   Записывает в PointPosition значение GizmoStartRotation * (DeltaScale * (GizmoStartRotation.Inverse() * PointPosition))
339   Записывает в PointPosition значение DeltaTransform.TransformPosition(PointPosition)
341   Записывает в ControlPoints[PointID] значение PointPosition
344 Вызывает UpdateDrawables()
346 Вызывает OnPointsChanged.Broadcast()
```

<a id="sym-671904"></a>

## ULatticeControlPointsMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 349 · function

```
void ULatticeControlPointsMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

AST · строки 349–377

```
351 Объявляет — TMap<int32, FVector3d> SelectedPointNewPositions;
352 Перебор — for (int32 PointID : SelectedPointIDs)
354   Вызывает SelectedPointNewPositions.Add(PointID, ControlPoints[PointID])
357 Объявляет — bool bFirstMovement = !bHasChanged;
358 Записывает в bHasChanged значение true
360 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FLatticeControlPointsMechanicMovementChange>( SelectedPointStartPositions, SelectedPointNewPositions, CurrentChangeStamp, bFirstMovement), LatticePointMovementTransactionText)
364 Вызывает SelectedPointStartPositions.Reset()
370 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
374 Вызывает OnPointsChanged.Broadcast()
376 Записывает в bGizmoBeingDragged значение false
```

<a id="sym-671905"></a>

## ULatticeControlPointsMechanic::UpdatePointLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 379 · function

```
void ULatticeControlPointsMechanic::UpdatePointLocations(const TMap<int32,FVector3d> & NewLocations)
```

AST · строки 379–386

```
381 Перебор — for ( const TPair<int32, FVector3d>& NewLocationPair : NewLocations )
383   Записывает в ControlPoints[NewLocationPair.Key] значение NewLocationPair.Value
385 Вызывает UpdateDrawables()
```

<a id="sym-671906"></a>

## ULatticeControlPointsMechanic::UpdatePointLocations

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 388 · function

```
void ULatticeControlPointsMechanic::UpdatePointLocations(const TArray<FVector3d> & NewLocations)
```

AST · строки 388–395

```
390 Если (ControlPoints.Num() == NewLocations.Num())
392   Записывает в ControlPoints значение NewLocations
394 Вызывает UpdateDrawables()
```

<a id="sym-671907"></a>

## ULatticeControlPointsMechanic::HitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 397 · function

```
bool ULatticeControlPointsMechanic::HitTest(const FInputDeviceRay & ClickPos,FInputRayHit & ResultOut)
```

AST · строки 397–408

```
399 Объявляет — FGeometrySet3::FNearest Nearest;
402 Если (GeometrySet.FindNearestPointToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
404   Записывает в ResultOut значение FInputRayHit(Nearest.RayParam)
405   Возвращает true
407 Возвращает false
```

<a id="sym-671908"></a>

## ULatticeControlPointsMechanic::IsHitByClick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 410 · function

```
FInputRayHit ULatticeControlPointsMechanic::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 410–420

```
412 Объявляет — FInputRayHit Result;
413 Если (HitTest(ClickPos, Result))
415   Возвращает Result
419 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-671909"></a>

## ULatticeControlPointsMechanic::OnClicked

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 422 · function

```
void ULatticeControlPointsMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 422–473

```
424 Объявляет — using namespace LatticeControlPointMechanicLocals;
426 Вызывает ParentTool->GetToolManager()->BeginUndoTransaction(LatticePointSelectionTransactionText)
428 Объявляет — const TSet<int32> PreClickSelection = SelectedPointIDs;
430 Объявляет — FGeometrySet3::FNearest Nearest;
431 Если (GeometrySet.FindNearestPointToRay((FRay3d)ClickPos.WorldRay, Nearest, GeometrySetToleranceTest))
433   Если (ShouldAddToSelectionFunc())
435     Если (ShouldRemoveFromSelectionFunc())
437       Вызывает Toggle(SelectedPointIDs, TSet<int>{Nearest.ID})
439     Иначе
441       Вызывает SelectedPointIDs.Add(Nearest.ID)
444   Иначе
444     Если (ShouldRemoveFromSelectionFunc())
446       Вызывает SelectedPointIDs.Remove(Nearest.ID)
448     Иначе
451       Записывает в SelectedPointIDs значение TSet<int>{Nearest.ID}
454 Иначе
456   Вызывает SelectedPointIDs.Empty()
459 Если (!IsEqual(PreClickSelection, SelectedPointIDs))
461   Объявляет — const FTransform Transform = PointTransformProxy->GetTransform();
462   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FLatticeControlPointsMechanicSelectionChange>( PreClickSelection, false, Transform, Transform, CurrentChangeStamp), LatticePointDeselectionTransactionText)
464   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FLatticeControlPointsMechanicSelectionChange>( SelectedPointIDs, true, Transform, Transform, CurrentChangeStamp), LatticePointSelectionTransactionText)
466   Вызывает UpdateGizmoLocation()
467   Вызывает OnSelectionChanged.Broadcast()
470 Вызывает ParentTool->GetToolManager()->EndUndoTransaction()
472 Вызывает UpdateDrawables()
```

<a id="sym-671910"></a>

## ULatticeControlPointsMechanic::UpdateGizmoLocation

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 475 · function

```
void ULatticeControlPointsMechanic::UpdateGizmoLocation()
```

AST · строки 475–505

```
477 Если (!PointTransformGizmo)
479   Завершает вызов без значения
482 Объявляет — FVector3d NewGizmoLocation(0, 0, 0);
484 Если (SelectedPointIDs.Num() == 0)
486   Вызывает PointTransformGizmo->ReinitializeGizmoTransform(FTransform())
488 Иначе
490   Перебор — for (int32 PointID : SelectedPointIDs)
492     Обновляет NewGizmoLocation операцией += с ControlPoints[PointID]
494   Обновляет NewGizmoLocation операцией /= с (double)SelectedPointIDs.Num()
497 Вызывает UpdateGizmoVisibility()
499 Объявляет — FTransform NewTransform(FQuat(LocalToWorldTransform.GetRotation()), (FVector)NewGizmoLocation);
500 Вызывает PointTransformGizmo->ReinitializeGizmoTransform(NewTransform)
503 Объявляет — FVector GizmoScale{ 1.0, 1.0, 1.0 };
504 Вызывает PointTransformGizmo->SetNewChildScale(GizmoScale)
```

<a id="sym-671911"></a>

## ULatticeControlPointsMechanic::UpdateGizmoVisibility

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 508 · function

```
void ULatticeControlPointsMechanic::UpdateGizmoVisibility()
```

AST · строки 508–531

```
510 Если (!PointTransformGizmo)
512   Завершает вызов без значения
515 Если (SelectedPointIDs.Num() == 0)
517   Вызывает PointTransformGizmo->SetVisibility(false)
519 Иначе
519   Если (bIsDraggingRectangle)
521     Вызывает PointTransformGizmo->SetVisibility(false)
523   Иначе
523     Если (ShouldHideGizmo.IsBound() && ShouldHideGizmo.Execute())
525       Вызывает PointTransformGizmo->SetVisibility(false)
527     Иначе
529       Вызывает PointTransformGizmo->SetVisibility(true)
```

<a id="sym-671912"></a>

## ULatticeControlPointsMechanic::DeselectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 534 · function

```
bool ULatticeControlPointsMechanic::DeselectPoint(int32 PointID)
```

AST · строки 534–552

```
536 Объявляет — bool PointFound = false;
538 Если (SelectedPointIDs.Remove(PointID) != 0)
540   Если (ColorOverrides.Contains(PointID))
542     Вызывает DrawnControlPoints->SetPointColor(PointID, ColorOverrides[PointID])
544   Иначе
546     Вызывает DrawnControlPoints->SetPointColor(PointID, NormalPointColor)
548   Записывает в PointFound значение true
551 Возвращает PointFound
```

<a id="sym-671913"></a>

## ULatticeControlPointsMechanic::SelectPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 554 · function

```
void ULatticeControlPointsMechanic::SelectPoint(int32 PointID)
```

AST · строки 554–566

```
556 Вызывает SelectedPointIDs.Add(PointID)
558 Если (ColorOverrides.Contains(PointID))
560   Вызывает DrawnControlPoints->SetPointColor(PointID, ColorOverrides[PointID])
562 Иначе
564   Вызывает DrawnControlPoints->SetPointColor(PointID, SelectedColor)
```

<a id="sym-671914"></a>

## ULatticeControlPointsMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 568 · function

```
FInputRayHit ULatticeControlPointsMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 568–573

```
570 Объявляет — FInputRayHit Result;
571 Вызывает HitTest(PressPos, Result)
572 Возвращает Result
```

<a id="sym-671915"></a>

## ULatticeControlPointsMechanic::OnBeginHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 575 · function

```
void ULatticeControlPointsMechanic::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnUpdateHover с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 575–578

```
577 Вызывает OnUpdateHover(DevicePos)
```

<a id="sym-671916"></a>

## ULatticeControlPointsMechanic::ClearHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 580 · function

```
void ULatticeControlPointsMechanic::ClearHover()
```

AST · строки 580–587

```
582 Если (HoveredPointID >= 0)
584   Вызывает DrawnControlPoints->SetPointColor(HoveredPointID, PreHoverPointColor)
585   Записывает в HoveredPointID значение -1
```

<a id="sym-671917"></a>

## ULatticeControlPointsMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 590 · function

```
bool ULatticeControlPointsMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 590–613

```
592 Объявляет — FGeometrySet3::FNearest Nearest;
595 Если (GeometrySet.FindNearestPointToRay((FRay3d)DevicePos.WorldRay, Nearest, GeometrySetToleranceTest))
598   Если (Nearest.ID != HoveredPointID)
600     Вызывает ClearHover()
601     Записывает в HoveredPointID значение Nearest.ID
602     Записывает в PreHoverPointColor значение DrawnControlPoints->GetPoint(HoveredPointID).Color
603     Вызывает DrawnControlPoints->SetPointColor(HoveredPointID, HoverColor)
606 Иначе
609   Возвращает false
612 Возвращает true
```

<a id="sym-671918"></a>

## ULatticeControlPointsMechanic::OnEndHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 615 · function

```
void ULatticeControlPointsMechanic::OnEndHover()
```

Передаёт управление ClearHover без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает ClearHover()
```

<a id="sym-671919"></a>

## ULatticeControlPointsMechanic::OnUpdateModifierState

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 621 · function

```
void ULatticeControlPointsMechanic::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 621–634

```
623 Выбор ветви — switch (ModifierID)
625   Ветка ShiftModifierID
626     Записывает в bShiftToggle значение bIsOn
627     Выходит из ближайшего цикла или switch — break;
628   Ветка CtrlModifierID
629     Записывает в bCtrlToggle значение bIsOn
630     Выходит из ближайшего цикла или switch — break;
631   Ветка default
632     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-671920"></a>

## ULatticeControlPointsMechanic::OnDragRectangleStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 637 · function

```
void ULatticeControlPointsMechanic::OnDragRectangleStarted()
```

AST · строки 637–643

```
639 Записывает в PreDragSelection значение SelectedPointIDs
640 Записывает в bIsDraggingRectangle значение true
641 Вызывает LongTransactions.Open(LatticePointSelectionTransactionText, GetParentTool()->GetToolManager())
642 Вызывает UpdateGizmoVisibility()
```

<a id="sym-671921"></a>

## ULatticeControlPointsMechanic::OnDragRectangleChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 645 · function

```
void ULatticeControlPointsMechanic::OnDragRectangleChanged(const FCameraRectangle & Rectangle)
```

AST · строки 645–682

```
647 Объявляет — using namespace LatticeControlPointMechanicLocals;
649 Объявляет — TSet<int> DragSelection;
650 Цикл — for (int32 PointID = 0; PointID < ControlPoints.Num(); ++PointID)
652   Объявляет — FVector PointPosition = DrawnControlPoints->GetPoint(PointID).Position;
653   Если (Rectangle.IsProjectedPointInRectangle(PointPosition))
655     Вызывает DragSelection.Add(PointID)
659 Если (ShouldAddToSelectionFunc())
661   Записывает в SelectedPointIDs значение PreDragSelection
662   Если (ShouldRemoveFromSelectionFunc())
664     Вызывает Toggle(SelectedPointIDs, DragSelection)
666   Иначе
668     Вызывает SelectedPointIDs.Append(DragSelection)
671 Иначе
671   Если (ShouldRemoveFromSelectionFunc())
673     Записывает в SelectedPointIDs значение PreDragSelection.Difference(DragSelection)
675   Иначе
678     Записывает в SelectedPointIDs значение DragSelection
681 Вызывает UpdateDrawables()
```

<a id="sym-671922"></a>

## ULatticeControlPointsMechanic::OnDragRectangleFinished

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 684 · function

```
void ULatticeControlPointsMechanic::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

AST · строки 684–707

```
686 Объявляет — using namespace LatticeControlPointMechanicLocals;
688 Записывает в bIsDraggingRectangle значение false
691 Если (!IsEqual(PreDragSelection, SelectedPointIDs))
693   Объявляет — const FTransform Transform = PointTransformProxy->GetTransform();
694   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FLatticeControlPointsMechanicSelectionChange>( PreDragSelection, false, Transform, Transform, CurrentChangeStamp), LatticePointDeselectionTransactionText)
696   Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MakeUnique<FLatticeControlPointsMechanicSelectionChange>( SelectedPointIDs, true, Transform, Transform, CurrentChangeStamp), LatticePointSelectionTransactionText)
699   Вызывает OnSelectionChanged.Broadcast()
702 Вызывает UpdateGizmoLocation()
704 Вызывает LongTransactions.Close(GetParentTool()->GetToolManager())
706 Вызывает UpdateDrawables()
```

<a id="sym-671923"></a>

## ULatticeControlPointsMechanic::GetControlPoints

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 709 · function

```
const TArray<FVector3d> & ULatticeControlPointsMechanic::GetControlPoints() const
```

Границы Ctags · строки 709–712

```
711 Возвращает ControlPoints
```

<a id="sym-671924"></a>

## ULatticeControlPointsMechanic::UpdateControlPointPositions

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 714 · function

```
void ULatticeControlPointsMechanic::UpdateControlPointPositions(const TArray<FVector3d> & NewPoints)
```

AST · строки 714–723

```
716 Если (!ensure(NewPoints.Num() == ControlPoints.Num()))
718   Завершает вызов без значения
721 Записывает в ControlPoints значение NewPoints
722 Вызывает UpdateDrawables()
```

<a id="sym-671925"></a>

## FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 728 · function

```
FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange(int32 PointIDIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

AST · строки 728–738

```
733 Инициализирует — : PointIDs{ PointIDIn } , bAdded(bAddedIn) , PreviousTransform(PreviousTransformIn) , NewTransform(NewTransformIn) , ChangeStamp(ChangeStampIn)
738 Пустое тело функции.
```

<a id="sym-671926"></a>

## FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 740 · function

```
FLatticeControlPointsMechanicSelectionChange::FLatticeControlPointsMechanicSelectionChange(const TSet<int32> & PointIDsIn,bool bAddedIn,const FTransform & PreviousTransformIn,const FTransform & NewTransformIn,int32 ChangeStampIn)
```

AST · строки 740–750

```
745 Инициализирует — : PointIDs(PointIDsIn) , bAdded(bAddedIn) , PreviousTransform(PreviousTransformIn) , NewTransform(NewTransformIn) , ChangeStamp(ChangeStampIn)
750 Пустое тело функции.
```

<a id="sym-671927"></a>

## FLatticeControlPointsMechanicSelectionChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 752 · function

```
void FLatticeControlPointsMechanicSelectionChange::Apply(UObject * Object)
```

AST · строки 752–773

```
754 Объявляет — ULatticeControlPointsMechanic* Mechanic = Cast<ULatticeControlPointsMechanic>(Object);
756 Перебор — for (int32 PointID : PointIDs)
758   Если (bAdded)
760     Вызывает Mechanic->SelectPoint(PointID)
762   Иначе
764     Вызывает Mechanic->DeselectPoint(PointID)
768 Вызывает Mechanic->PointTransformGizmo->ReinitializeGizmoTransform(NewTransform)
769 Вызывает Mechanic->PointTransformGizmo->SetNewChildScale(FVector{ 1.0, 1.0, 1.0 })
771 Вызывает Mechanic->UpdateGizmoVisibility()
772 Вызывает Mechanic->OnSelectionChanged.Broadcast()
```

<a id="sym-671928"></a>

## FLatticeControlPointsMechanicSelectionChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 775 · function

```
void FLatticeControlPointsMechanicSelectionChange::Revert(UObject * Object)
```

AST · строки 775–795

```
777 Объявляет — ULatticeControlPointsMechanic* Mechanic = Cast<ULatticeControlPointsMechanic>(Object);
778 Перебор — for (int32 PointID : PointIDs)
780   Если (bAdded)
782     Вызывает Mechanic->DeselectPoint(PointID)
784   Иначе
786     Вызывает Mechanic->SelectPoint(PointID)
790 Вызывает Mechanic->PointTransformGizmo->ReinitializeGizmoTransform(PreviousTransform)
791 Вызывает Mechanic->PointTransformGizmo->SetNewChildScale(FVector{ 1.0, 1.0, 1.0 })
793 Вызывает Mechanic->UpdateGizmoVisibility()
794 Вызывает Mechanic->OnSelectionChanged.Broadcast()
```

<a id="sym-671929"></a>

## FLatticeControlPointsMechanicSelectionChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 797 · function

```
FString FLatticeControlPointsMechanicSelectionChange::ToString() const
```

Возвращает результат TEXT с аргументами "FLatticeControlPointsMechanicSelectionChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–800

```
799 Возвращает TEXT("FLatticeControlPointsMechanicSelectionChange")
```

<a id="sym-671930"></a>

## FLatticeControlPointsMechanicMovementChange::FLatticeControlPointsMechanicMovementChange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 803 · function

```
FLatticeControlPointsMechanicMovementChange::FLatticeControlPointsMechanicMovementChange(const TMap<int32,FVector3d> & OriginalPositionsIn,const TMap<int32,FVector3d> & NewPositionsIn,int32 ChangeStampIn,bool bFirstMovementIn)
```

AST · строки 803–813

```
807 Инициализирует — : OriginalPositions{ OriginalPositionsIn } , NewPositions{ NewPositionsIn } , ChangeStamp(ChangeStampIn) , bFirstMovement(bFirstMovementIn)
812 Пустое тело функции.
```

<a id="sym-671931"></a>

## FLatticeControlPointsMechanicMovementChange::Apply

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 815 · function

```
void FLatticeControlPointsMechanicMovementChange::Apply(UObject * Object)
```

AST · строки 815–821

```
817 Объявляет — ULatticeControlPointsMechanic* Mechanic = Cast<ULatticeControlPointsMechanic>(Object);
818 Вызывает Mechanic->UpdatePointLocations(NewPositions)
819 Записывает в Mechanic->bHasChanged значение true
820 Вызывает Mechanic->OnPointsChanged.Broadcast()
```

<a id="sym-671932"></a>

## FLatticeControlPointsMechanicMovementChange::Revert

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 823 · function

```
void FLatticeControlPointsMechanicMovementChange::Revert(UObject * Object)
```

AST · строки 823–833

```
825 Объявляет — ULatticeControlPointsMechanic* Mechanic = Cast<ULatticeControlPointsMechanic>(Object);
826 Вызывает Mechanic->UpdatePointLocations(OriginalPositions)
827 Если (bFirstMovement)
830   Записывает в Mechanic->bHasChanged значение false
832 Вызывает Mechanic->OnPointsChanged.Broadcast()
```

<a id="sym-671933"></a>

## FLatticeControlPointsMechanicMovementChange::ToString

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/LatticeControlPointsMechanic.cpp, строка 835 · function

```
FString FLatticeControlPointsMechanicMovementChange::ToString() const
```

Возвращает результат TEXT с аргументами "FLatticeControlPointsMechanicMovementChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–838

```
837 Возвращает TEXT("FLatticeControlPointsMechanicMovementChange")
```

<a id="sym-671934"></a>

## UPlaneDistanceFromHitMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PlaneDistanceFromHitMechanic.cpp, строка 15 · function

```
void UPlaneDistanceFromHitMechanic::Setup(UInteractiveTool * ParentToolIn)
```

Передаёт управление UInteractionMechanic::Setup с аргументами ParentToolIn. Сам вызов записан как отдельная инструкция.

AST · строки 15–29

```
17 Вызывает UInteractionMechanic::Setup(ParentToolIn)
```

<a id="sym-671935"></a>

## UPlaneDistanceFromHitMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PlaneDistanceFromHitMechanic.cpp, строка 32 · function

```
void UPlaneDistanceFromHitMechanic::Initialize(FDynamicMesh3 && HitTargetMesh,const FFrame3d & PlaneFrameWorld,bool bMeshInWorldCoords)
```

AST · строки 32–43

```
34 Записывает в PreviewHeightFrame значение PlaneFrameWorld
36 Записывает в PreviewHeightTarget значение MoveTemp(HitTargetMesh)
37 Если (bMeshInWorldCoords)
39   Вызывает MeshTransforms::WorldToFrameCoords(PreviewHeightTarget, PreviewHeightFrame)
42 Вызывает PreviewHeightTargetAABB.SetMesh(&PreviewHeightTarget)
```

<a id="sym-671936"></a>

## UPlaneDistanceFromHitMechanic::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PlaneDistanceFromHitMechanic.cpp, строка 46 · function

```
void UPlaneDistanceFromHitMechanic::Initialize(FDynamicMesh3 && HitTargetMesh,const FFrame3d & PlaneFrameWorld,const FTransform & MeshToPlaneFrame)
```

AST · строки 46–54

```
48 Записывает в PreviewHeightFrame значение PlaneFrameWorld
50 Записывает в PreviewHeightTarget значение MoveTemp(HitTargetMesh)
51 Вызывает MeshTransforms::ApplyTransform(PreviewHeightTarget, MeshToPlaneFrame)
53 Вызывает PreviewHeightTargetAABB.SetMesh(&PreviewHeightTarget)
```

<a id="sym-671937"></a>

## UPlaneDistanceFromHitMechanic::UpdateCurrentDistance

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PlaneDistanceFromHitMechanic.cpp, строка 58 · function

```
void UPlaneDistanceFromHitMechanic::UpdateCurrentDistance(const FRay & WorldRay)
```

AST · строки 58–142

```
60 Объявляет — float NearestHitDist = TNumericLimits<float>::Max();
61 Объявляет — float NearestHitHeight = 1.0f;
62 Объявляет — FFrame3d NearestHitFrameWorld;
63 Объявляет — bool bFoundHit = false;
65 Записывает в bCurrentHitIsWorldHit значение false
68 Объявляет — FRay3d LocalRay = PreviewHeightFrame.ToFrame((FRay3d)WorldRay);
69 Объявляет — int HitTID = PreviewHeightTargetAABB.FindNearestHitTriangle(LocalRay);
70 Если (HitTID >= 0)
72   Объявляет — FIntrRay3Triangle3d IntrQuery = TMeshQueries<FDynamicMesh3>::TriangleIntersection(PreviewHeightTarget, HitTID, LocalRay);
74   Объявляет — FVector3d HitPosLocal = LocalRay.PointAt(IntrQuery.RayParameter);
75   Объявляет — FVector3d HitNormalLocal = PreviewHeightTarget.GetTriNormal(HitTID);
77   Записывает в NearestHitFrameWorld значение FFrame3d( PreviewHeightFrame.FromFramePoint(HitPosLocal), PreviewHeightFrame.FromFrameVector(HitNormalLocal))
80   Записывает в NearestHitHeight значение HitPosLocal.Z
81   Записывает в NearestHitDist значение WorldRay.GetParameter((FVector)NearestHitFrameWorld.Origin)
83   Записывает в bFoundHit значение true
88 Если (WorldHitQueryFunc)
90   Объявляет — FHitResult WorldHitResult;
91   Объявляет — bool bHitWorld = WorldHitQueryFunc(WorldRay, WorldHitResult);
92   Если (bHitWorld)
94     Объявляет — float WorldHitDist = WorldRay.GetParameter(WorldHitResult.ImpactPoint);
95     Если (WorldHitDist < NearestHitDist)
97       Записывает в NearestHitFrameWorld значение FFrame3d((FVector3d)WorldHitResult.ImpactPoint, (FVector3d)WorldHitResult.ImpactNormal)
98       Объявляет — FVector3d HitPosLocal = PreviewHeightFrame.ToFramePoint(FVector3d(WorldHitResult.ImpactPoint));
99       Записывает в NearestHitHeight значение HitPosLocal.Z
100       Записывает в NearestHitDist значение WorldHitDist
101       Записывает в LastActiveWorldHit значение WorldHitResult
102       Записывает в bFoundHit значение true
103       Записывает в bCurrentHitIsWorldHit значение true
108 Если (bFoundHit == false && bFallbackToLineAxisPoint)
110   Объявляет — FDistLine3Ray3d Distance(FLine3d(PreviewHeightFrame.Origin, PreviewHeightFrame.Z()), FRay3d(WorldRay));
111   Вызывает Distance.ComputeResult()
112   Объявляет — float WorldHitDist = WorldRay.GetParameter( (FVector)Distance.RayClosestPoint );
113   Записывает в NearestHitFrameWorld значение FFrame3d(Distance.RayClosestPoint, UE::Geometry::Normalized(Distance.RayClosestPoint - Distance.LineClosestPoint) )
114   Объявляет — FVector3d HitPosLocal = PreviewHeightFrame.ToFramePoint(Distance.RayClosestPoint);
115   Записывает в NearestHitHeight значение HitPosLocal.Z
116   Записывает в NearestHitDist значение WorldHitDist
117   Записывает в bFoundHit значение true
118   Записывает в bCurrentHitIsWorldHit значение false
121 Если (bFoundHit)
123   Если ( WorldPointSnapFunc)
125     Объявляет — FVector3d SnapPosWorld;
126     Если ( WorldPointSnapFunc(NearestHitFrameWorld.Origin, SnapPosWorld) )
128       Записывает в NearestHitFrameWorld.Origin значение SnapPosWorld
129       Объявляет — FVector3d LocalPos = PreviewHeightFrame.ToFramePoint((FVector3d)NearestHitFrameWorld.Origin);
130       Записывает в NearestHitHeight значение (float)LocalPos.Z
134   Записывает в CurrentHitPosFrameWorld значение NearestHitFrameWorld
135   Записывает в CurrentHeight значение NearestHitHeight
137 Иначе
```

<a id="sym-671938"></a>

## UPlaneDistanceFromHitMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PlaneDistanceFromHitMechanic.cpp, строка 146 · function

```
void UPlaneDistanceFromHitMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 146–187

```
148 Объявляет — FViewCameraState CameraState = RenderAPI->GetCameraState();
149 Объявляет — float PDIScale = CameraState.GetPDIScalingFactor();
151 Объявляет — FToolDataVisualizer Renderer;
152 Вызывает Renderer.BeginFrame(RenderAPI, CameraState)
154 Объявляет — float TickLength = (float)ToolSceneQueriesUtil::CalculateDimensionFromVisualAngleD(CameraState, CurrentHitPosFrameWorld.Origin, 0.8);
155 Объявляет — float TickThickness = 2.0;
156 Объявляет — FColor HitFrameColor(0, 128, 128);
157 Объявляет — FColor AxisColor(128, 128, 0);
158 Объявляет — FColor HeightPosColor(128, 0, 128);
160 Если (bCurrentHitIsWorldHit)
162   Записывает в HitFrameColor значение FColor(255, 128, 0)
163   Записывает в TickThickness значение 4 * PDIScale
165 Вызывает Renderer.DrawLine( CurrentHitPosFrameWorld.PointAt(-TickLength, -TickLength, 0), CurrentHitPosFrameWorld.PointAt(TickLength, TickLength, 0), HitFrameColor, TickThickness, false)
168 Вызывает Renderer.DrawLine( CurrentHitPosFrameWorld.PointAt(-TickLength, TickLength, 0), CurrentHitPosFrameWorld.PointAt(TickLength, -TickLength, 0), HitFrameColor, TickThickness, false)
171 Если (bCurrentHitIsWorldHit)
173   Вызывает Renderer.DrawCircle( CurrentHitPosFrameWorld.Origin, CurrentHitPosFrameWorld.Z(), 2.0*TickLength, 8, HitFrameColor, 1.0, false)
178 Объявляет — FVector3d PreviewOrigin = PreviewHeightFrame.Origin;
179 Объявляет — FVector3d DrawPlaneNormal = PreviewHeightFrame.Z();
181 Вызывает Renderer.DrawLine<FVector3d>( PreviewOrigin - 1000*DrawPlaneNormal, PreviewOrigin + 1000*DrawPlaneNormal, AxisColor, 1.0, false)
183 Вызывает Renderer.DrawLine<FVector3d>( PreviewOrigin + (double)CurrentHeight*DrawPlaneNormal, CurrentHitPosFrameWorld.Origin, HeightPosColor, 1.0, false)
186 Вызывает Renderer.EndFrame()
```

<a id="sym-671939"></a>

## FCameraPolyLasso::FCameraPolyLasso

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 27 · function

```
FCameraPolyLasso::FCameraPolyLasso(const FViewCameraState & CachedCameraState)
```

AST · строки 27–37

```
30 Записывает в CameraOrigin значение CachedCameraState.Position
31 Записывает в CameraPlane значение FPlane(CachedCameraState.Position + CachedCameraState.Forward(), CachedCameraState.Forward())
32 Записывает в bCameraIsOrthographic значение CachedCameraState.bIsOrthographic
35 Записывает в UBasisVector значение CachedCameraState.Right()
36 Записывает в VBasisVector значение CachedCameraState.Up()
```

<a id="sym-671940"></a>

## FCameraPolyLasso::AddPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 40 · function

```
void FCameraPolyLasso::AddPoint(const FRay & WorldRay)
```

AST · строки 40–44

```
42 Объявляет — FVector Intersection = FMath::RayPlaneIntersection(WorldRay.Origin, WorldRay.Direction, CameraPlane);
43 Вызывает Polyline.Add(PlaneCoordinates(Intersection))
```

<a id="sym-671941"></a>

## FCameraPolyLasso::GetProjectedPoint

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 47 · function

```
FVector2D FCameraPolyLasso::GetProjectedPoint(const FVector & Point) const
```

AST · строки 47–64

```
49 Объявляет — FVector ProjectedPoint;
50 Если (bCameraIsOrthographic)
53   Записывает в ProjectedPoint значение FVector::PointPlaneProject(Point, CameraPlane)
55 Иначе
58   Записывает в ProjectedPoint значение FMath::RayPlaneIntersection(CameraOrigin, Point - CameraOrigin, CameraPlane)
63 Возвращает PlaneCoordinates(ProjectedPoint)
```

<a id="sym-671942"></a>

## UPolyLassoMarqueeMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 70 · function

```
void UPolyLassoMarqueeMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 70–85

```
72 Вызывает UInteractionMechanic::Setup(ParentToolIn)
74 Записывает в ClickDragBehavior значение NewObject<UClickDragInputBehavior>(this)
75 Вызывает ClickDragBehavior->SetDefaultPriority(BasePriority)
76 Вызывает ClickDragBehavior->Initialize(this)
77 Вызывает ParentTool->AddInputBehavior(ClickDragBehavior, this)
79 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>()
80 Вызывает HoverBehavior->SetDefaultPriority(BasePriority)
81 Вызывает HoverBehavior->Initialize(this)
82 Вызывает ParentTool->AddInputBehavior(HoverBehavior, this)
84 Вызывает SetIsEnabled(true)
```

<a id="sym-671943"></a>

## UPolyLassoMarqueeMechanic::IsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 87 · function

```
bool UPolyLassoMarqueeMechanic::IsEnabled() const
```

AST · строки 87–90

```
89 Возвращает bIsEnabled
```

<a id="sym-671944"></a>

## UPolyLassoMarqueeMechanic::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 92 · function

```
void UPolyLassoMarqueeMechanic::SetIsEnabled(bool bOn)
```

AST · строки 92–100

```
94 Если ((bIsDragging || bIsInMultiClickPolygon) && !bOn)
96   Вызывает OnTerminateDragSequence()
99 Записывает в bIsEnabled значение bOn
```

<a id="sym-671945"></a>

## UPolyLassoMarqueeMechanic::SetBasePriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 102 · function

```
void UPolyLassoMarqueeMechanic::SetBasePriority(const FInputCapturePriority & Priority)
```

AST · строки 102–109

```
104 Записывает в BasePriority значение Priority
105 Если (ClickDragBehavior)
107   Вызывает ClickDragBehavior->SetDefaultPriority(Priority)
```

<a id="sym-671946"></a>

## UPolyLassoMarqueeMechanic::GetPriorityRange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 111 · function

```
TPair<FInputCapturePriority,FInputCapturePriority> UPolyLassoMarqueeMechanic::GetPriorityRange() const
```

AST · строки 111–114

```
113 Возвращает TPair<FInputCapturePriority, FInputCapturePriority>(BasePriority, BasePriority)
```

<a id="sym-671947"></a>

## UPolyLassoMarqueeMechanic::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 118 · function

```
FInputRayHit UPolyLassoMarqueeMechanic::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 118–128

```
120 Если (bIsEnabled && (bEnableFreehandPolygons || bEnableMultiClickPolygons))
122   Возвращает FInputRayHit(TNumericLimits<float>::Max())
124 Иначе
126   Возвращает FInputRayHit()
```

<a id="sym-671948"></a>

## UPolyLassoMarqueeMechanic::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 131 · function

```
void UPolyLassoMarqueeMechanic::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 131–159

```
133 Если (!PressPos.bHas2D)
135   Записывает в bIsDragging значение false
136   Завершает вызов без значения
139 Если (bIsInMultiClickPolygon)
142   Записывает в DragCurrentScreenPosition значение PressPos.ScreenPosition
144 Иначе
146   Вызывает PolyPathPoints.Reset()
147   Вызывает PolyPathPoints.Add(PressPos)
148   Записывает в DragCurrentScreenPosition значение PressPos.ScreenPosition
150   Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CachedCameraState)
151   Записывает в CurrentPolyLasso значение FCameraPolyLasso(CachedCameraState)
152   Вызывает CurrentPolyLasso.AddPoint(PressPos.WorldRay)
154   Если (bEnableFreehandPolygons)
156     Вызывает OnDrawPolyLassoStarted.Broadcast()
```

<a id="sym-671949"></a>

## UPolyLassoMarqueeMechanic::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 161 · function

```
void UPolyLassoMarqueeMechanic::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 161–190

```
163 Если (!DragPos.bHas2D)
165   Завершает вызов без значения
168 Если (bIsInMultiClickPolygon)
170   Записывает в DragCurrentScreenPosition значение DragPos.ScreenPosition
172 Иначе
175   Записывает в bIsDragging значение true
176   Записывает в DragCurrentScreenPosition значение DragPos.ScreenPosition
178   Если (bEnableFreehandPolygons)
180     Объявляет — float DistSqr = FVector2D::DistSquared(DragPos.ScreenPosition, PolyPathPoints.Last().ScreenPosition);
181     Если (DistSqr > SpacingTolerance * SpacingTolerance)
183       Вызывает PolyPathPoints.Add(DragPos)
184       Вызывает CurrentPolyLasso.AddPoint(DragPos.WorldRay)
187     Вызывает OnDrawPolyLassoChanged.Broadcast(CurrentPolyLasso)
```

<a id="sym-671950"></a>

## UPolyLassoMarqueeMechanic::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 192 · function

```
void UPolyLassoMarqueeMechanic::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 192–232

```
196 Если (bIsInMultiClickPolygon)
198   Если (WillCloseCurrentLasso(ReleasePos))
200     Вызывает CurrentPolyLasso.AddPoint(PolyPathPoints[0].WorldRay)
201     Вызывает OnDrawPolyLassoFinished.Broadcast(CurrentPolyLasso, false)
202     Записывает в bIsInMultiClickPolygon значение false
204   Иначе
206     Вызывает PolyPathPoints.Add(ReleasePos)
207     Вызывает CurrentPolyLasso.AddPoint(ReleasePos.WorldRay)
208     Вызывает OnDrawPolyLassoChanged.Broadcast(CurrentPolyLasso)
212 Иначе
214   Записывает в bIsDragging значение false
217   Если (PolyPathPoints.Num() == 1 && this->bEnableMultiClickPolygons)
219     Объявляет — float DistSqr = FVector2D::DistSquared(ReleasePos.ScreenPosition, PolyPathPoints.Last().ScreenPosition);
220     Если (DistSqr < SpacingTolerance * SpacingTolerance)
222       Записывает в bIsInMultiClickPolygon значение true
223       Завершает вызов без значения
227   Если (bEnableFreehandPolygons)
229     Вызывает OnDrawPolyLassoFinished.Broadcast(CurrentPolyLasso, false)
```

<a id="sym-671951"></a>

## UPolyLassoMarqueeMechanic::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 234 · function

```
void UPolyLassoMarqueeMechanic::OnTerminateDragSequence()
```

AST · строки 234–246

```
236 Записывает в bIsDragging значение false
237 Если (bIsInMultiClickPolygon)
239   Записывает в bIsInMultiClickPolygon значение false
242 Иначе
244   Вызывает OnDrawPolyLassoFinished.Broadcast(CurrentPolyLasso, true)
```

<a id="sym-671952"></a>

## UPolyLassoMarqueeMechanic::BeginHoverSequenceHitTest

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 250 · function

```
FInputRayHit UPolyLassoMarqueeMechanic::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 250–266

```
252 Если (bIsInMultiClickPolygon)
255   Объявляет — FViewCameraState CurCameraState;
256   Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CurCameraState)
257   Если (CurCameraState.Position != CachedCameraState.Position || CurCameraState.Orientation != CachedCameraState.Orientation)
259     Вызывает OnTerminateDragSequence()
260     Возвращает FInputRayHit()
263   Возвращает FInputRayHit(0)
265 Возвращает FInputRayHit()
```

<a id="sym-671953"></a>

## UPolyLassoMarqueeMechanic::OnUpdateHover

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 269 · function

```
bool UPolyLassoMarqueeMechanic::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 269–278

```
271 Если (bIsInMultiClickPolygon)
273   Записывает в DragCurrentScreenPosition значение DevicePos.ScreenPosition
274   Записывает в bIsMultiClickPolygonClosed значение WillCloseCurrentLasso(DevicePos)
275   Возвращает true
277 Возвращает false
```

<a id="sym-671954"></a>

## UPolyLassoMarqueeMechanic::WillCloseCurrentLasso

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 281 · function

```
bool UPolyLassoMarqueeMechanic::WillCloseCurrentLasso(const FInputDeviceRay & DevicePos) const
```

AST · строки 281–286

```
283 Объявляет — float UseTol = 2.0 * SpacingTolerance;
284 Объявляет — float DistSqr = FVector2D::DistSquared(DevicePos.ScreenPosition, PolyPathPoints[0].ScreenPosition);
285 Возвращает (DistSqr < UseTol* UseTol)
```

<a id="sym-671955"></a>

## UPolyLassoMarqueeMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 289 · function

```
void UPolyLassoMarqueeMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 289–316

```
291 Объявляет — EViewInteractionState State = RenderAPI->GetViewInteractionState();
292 Объявляет — bool bThisViewHasFocus = !!(State & EViewInteractionState::Focused);
293 Если (bThisViewHasFocus && (bIsDragging || bIsInMultiClickPolygon) )
295   Объявляет — FLinearColor UseColor = (bIsInMultiClickPolygon && bIsMultiClickPolygonClosed) ? this->ClosedColor : this->LineColor;
297   Объявляет — float DPIScale = Canvas->GetDPIScale();
298   Объявляет — int32 NumPoints = PolyPathPoints.Num();
299   Объявляет — FVector2D LastPoint = PolyPathPoints[0].ScreenPosition / DPIScale;
300   Цикл — for (int32 k = 1; k < NumPoints; ++k)
302     Объявляет — FVector2D NextPoint = PolyPathPoints[k].ScreenPosition / DPIScale;
303     Объявляет — FCanvasLineItem LineItem(LastPoint, NextPoint);
304     Записывает в LineItem.LineThickness значение this->LineThickness
305     Вызывает LineItem.SetColor(UseColor)
306     Вызывает Canvas->DrawItem(LineItem)
307     Записывает в LastPoint значение NextPoint
310   Объявляет — FVector2D CurPoint = DragCurrentScreenPosition / DPIScale;
311   Объявляет — FCanvasLineItem CurLineItem(LastPoint, CurPoint);
312   Записывает в CurLineItem.LineThickness значение this->LineThickness
313   Вызывает CurLineItem.SetColor(UseColor)
314   Вызывает Canvas->DrawItem(CurLineItem)
```

<a id="sym-671956"></a>

## UELocal::FindPolylineSelfIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 325 · function

```
bool UELocal::FindPolylineSelfIntersection(const TArray<FVector2D> & Polyline,FVector2D & IntersectionPointOut,FIndex2i & IntersectionIndexOut,bool bParallel=true)
```

AST · строки 325–355

```
331 Объявляет — int32 N = Polyline.Num();
332 Объявляет — std::atomic<bool> bSelfIntersects(false);
333 Вызывает ParallelFor(N - 1, [&](int32 i) { FSegment2d SegA(Polyline[i], Polyline[i + 1]); for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j) { FSegment2d SegB(Polyline[j], Polyline[j + 1]); if (SegA.Intersects(SegB) && bSelfIntersects == false) { bool ExpectedValue = false; if (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true)) { FIntrSegment2Segment2d Intersection(SegA, SegB); Intersection.Find(); IntersectionPointOut = Intersection.Point0; IntersectionIndexOut = FIndex2i(i, j); return; } } } }, (bParallel) ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread )
354 Возвращает bSelfIntersects
```

<a id="sym-671957"></a>

## UELocal::FindPolylineSelfIntersection::__anonf47cb4450102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 334 · function

```
UELocal::FindPolylineSelfIntersection::__anonf47cb4450102(int32 i)
```

Лямбда AST · строки 334–352

```
333 Захват лямбды — [&]
335 Объявляет — FSegment2d SegA(Polyline[i], Polyline[i + 1]);
336 Цикл — for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j)
338   Объявляет — FSegment2d SegB(Polyline[j], Polyline[j + 1]);
339   Если (SegA.Intersects(SegB) && bSelfIntersects == false)
341     Объявляет — bool ExpectedValue = false;
342     Если (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true))
344       Объявляет — FIntrSegment2Segment2d Intersection(SegA, SegB);
345       Вызывает Intersection.Find()
346       Записывает в IntersectionPointOut значение Intersection.Point0
347       Записывает в IntersectionIndexOut значение FIndex2i(i, j)
348       Завершает вызов без значения
```

<a id="sym-671958"></a>

## UELocal::FindPolylineSegmentIntersection

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 359 · function

```
bool UELocal::FindPolylineSegmentIntersection(const TArray<FVector2D> & Polyline,const UE::Geometry::FSegment2d & Segment,FVector2D & IntersectionPointOut,int & IntersectionIndexOut)
```

AST · строки 359–379

```
365 Объявляет — int32 N = Polyline.Num();
366 Цикл — for (int32 i = 0; i < N - 1; ++i)
368   Объявляет — FSegment2d PolySeg(Polyline[i], Polyline[i + 1]);
369   Если (Segment.Intersects(PolySeg))
371     Объявляет — FIntrSegment2Segment2d Intersection(Segment, PolySeg);
372     Вызывает Intersection.Find()
373     Записывает в IntersectionPointOut значение Intersection.Point0
374     Записывает в IntersectionIndexOut значение i
375     Возвращает true
378 Возвращает false
```

<a id="sym-671959"></a>

## UPolyLassoMarqueeMechanic::ApproximateSelfClipPolyline

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/PolyLassoMarqueeMechanic.cpp, строка 384 · function

```
bool UPolyLassoMarqueeMechanic::ApproximateSelfClipPolyline(TArray<FVector2D> & Polyline)
```

AST · строки 384–466

```
386 Объявляет — int32 N = Polyline.Num();
389 Если (Distance(Polyline[0], Polyline[N - 1]) < 0.0001)
391   Возвращает true
394 Объявляет — FVector2d IntersectPoint;
395 Объявляет — FIndex2i IntersectionIndex(-1, -1);
396 Объявляет — bool bSelfIntersects = UELocal::FindPolylineSelfIntersection(Polyline, IntersectPoint, IntersectionIndex);
397 Если (bSelfIntersects)
399   Объявляет — TArray<FVector2D> NewPolyline;
400   Вызывает NewPolyline.Add(IntersectPoint)
401   Цикл — for (int32 i = IntersectionIndex.A; i <= IntersectionIndex.B; ++i)
403     Вызывает NewPolyline.Add(Polyline[i])
405   Вызывает NewPolyline.Add(IntersectPoint)
406   Записывает в Polyline значение MoveTemp(NewPolyline)
407   Возвращает true
411 Объявляет — FVector2d StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
412 Объявляет — FLine2d StartLine(Polyline[0], StartDirOut);
413 Объявляет — FVector2d EndDirOut = UE::Geometry::Normalized(Polyline[N - 1] - Polyline[N - 2]);
414 Объявляет — FLine2d EndLine(Polyline[N - 1], EndDirOut);
415 Объявляет — FIntrLine2Line2d LineIntr(StartLine, EndLine);
416 Объявляет — bool bIntersects = false;
417 Если (LineIntr.Find())
419   Записывает в bIntersects значение LineIntr.IsSimpleIntersection() && (LineIntr.Segment1Parameter > 0) && (LineIntr.Segment2Parameter > 0)
420   Если (bIntersects)
422     Вызывает Polyline.Add(StartLine.PointAt(LineIntr.Segment1Parameter))
423     Вызывает Polyline.Add(StartLine.Origin)
424     Возвращает true
429 Объявляет — FAxisAlignedBox2d Bounds;
430 Перебор — for (const FVector2d& P : Polyline)
432   Вызывает Bounds.Contain(P)
434 Объявляет — double Size = Bounds.DiagonalLength();
436 Объявляет — FVector2d StartPos = Polyline[0] + 0.001 * StartDirOut;
437 Если (UELocal::FindPolylineSegmentIntersection(Polyline, FSegment2d(StartPos, StartPos + 2 * Size * StartDirOut), IntersectPoint, IntersectionIndex.A))
447   Возвращает true
450 Объявляет — FVector2d EndPos = Polyline[N - 1] + 0.001 * EndDirOut;
451 Если (UELocal::FindPolylineSegmentIntersection(Polyline, FSegment2d(EndPos, EndPos + 2 * Size * EndDirOut), IntersectPoint, IntersectionIndex.A))
462   Возвращает true
465 Возвращает false
```

<a id="sym-671960"></a>

## FCameraRectangle::Initialize

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 19 · function

```
void FCameraRectangle::Initialize()
```

AST · строки 19–24

```
21 Записывает в bIsInitialized значение true
22 Записывает в SelectionDomain.Plane значение FPlane3(CameraState.Forward(), CameraState.Position + CameraState.Forward())
23 Записывает в SelectionDomain.Rectangle значение ProjectSelectionDomain().Rectangle
```

<a id="sym-671961"></a>

## FCameraRectangle::ProjectSelectionDomain

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 26 · function

```
FCameraRectangle::FRectangleInPlane FCameraRectangle::ProjectSelectionDomain(double OffsetFromSelectionDomain) const
```

AST · строки 26–45

```
28 Вызывает ensure(bIsInitialized)
30 Объявляет — FRectangleInPlane Result;
32 Записывает в Result.Plane значение SelectionDomain.Plane
33 Обновляет Result.Plane.Constant операцией += с OffsetFromSelectionDomain
35 Объявляет — FVector ProjectedStart = FMath::RayPlaneIntersection(RectangleStartRay.WorldRay.Origin, RectangleStartRay.WorldRay.Direction, (FPlane)Result.Plane);
36 Объявляет — FVector ProjectedEnd = FMath::RayPlaneIntersection(RectangleEndRay.WorldRay.Origin, RectangleEndRay.WorldRay.Direction, (FPlane)Result.Plane);
37 Объявляет — FVector2 StartUV = Point3DToPointUV(Result.Plane, ProjectedStart);
38 Объявляет — FVector2 EndUV = Point3DToPointUV(Result.Plane, ProjectedEnd);
41 Вызывает Result.Rectangle.Contain(StartUV)
42 Вызывает Result.Rectangle.Contain(EndUV)
44 Возвращает Result
```

<a id="sym-671962"></a>

## FCameraRectangle::IsProjectedPointInRectangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 47 · function

```
bool FCameraRectangle::IsProjectedPointInRectangle(const FVector & Point) const
```

AST · строки 47–68

```
49 Вызывает ensure(bIsInitialized)
51 Объявляет — FVector ProjectedPoint;
52 Если (CameraState.bIsOrthographic)
54   Записывает в ProjectedPoint значение OrthographicProjection(SelectionDomain.Plane, Point)
56 Иначе
59   Если (SelectionDomain.Plane.DistanceTo(Point) <= 0)
61     Возвращает false
63   Записывает в ProjectedPoint значение PerspectiveProjection(SelectionDomain.Plane, Point)
66 Объявляет — FVector2 PointUV = Point3DToPointUV(SelectionDomain.Plane, ProjectedPoint);
67 Возвращает SelectionDomain.Rectangle.Contains(PointUV)
```

<a id="sym-671963"></a>

## FCameraRectangle::IsProjectedSegmentIntersectingRectangle

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 70 · function

```
bool FCameraRectangle::IsProjectedSegmentIntersectingRectangle(const FVector & Endpoint1,const FVector & Endpoint2) const
```

AST · строки 70–114

```
72 Вызывает ensure(bIsInitialized)
74 Объявляет — FVector ProjectedEndpoint1;
75 Объявляет — FVector ProjectedEndpoint2;
77 Если (CameraState.bIsOrthographic)
79   Записывает в ProjectedEndpoint1 значение OrthographicProjection(SelectionDomain.Plane, Endpoint1)
80   Записывает в ProjectedEndpoint2 значение OrthographicProjection(SelectionDomain.Plane, Endpoint2)
82 Иначе
84   Записывает в ProjectedEndpoint1 значение Endpoint1
85   Записывает в ProjectedEndpoint2 значение Endpoint2
88   Объявляет — FPlane3::EClipSegmentType ClipType = SelectionDomain.Plane.ClipSegment(ProjectedEndpoint1, ProjectedEndpoint2);
91   Выбор ветви — switch (ClipType)
93     Ветка FPlane3::FullyClipped
94       Возвращает false
95     Ветка FPlane3::FirstClipped
96       Записывает в ProjectedEndpoint2 значение PerspectiveProjection(SelectionDomain.Plane, ProjectedEndpoint2)
97       Выходит из ближайшего цикла или switch — break;
98     Ветка FPlane3::SecondClipped
99       Записывает в ProjectedEndpoint1 значение PerspectiveProjection(SelectionDomain.Plane, ProjectedEndpoint1)
100       Выходит из ближайшего цикла или switch — break;
101     Ветка FPlane3::NotClipped
102     Ветка default
103       Записывает в ProjectedEndpoint1 значение PerspectiveProjection(SelectionDomain.Plane, ProjectedEndpoint1)
104       Записывает в ProjectedEndpoint2 значение PerspectiveProjection(SelectionDomain.Plane, ProjectedEndpoint2)
105       Выходит из ближайшего цикла или switch — break;
109 Объявляет — FVector2 Endpoint1UV = Point3DToPointUV(SelectionDomain.Plane, ProjectedEndpoint1);
110 Объявляет — FVector2 Endpoint2UV = Point3DToPointUV(SelectionDomain.Plane, ProjectedEndpoint2);
111 Объявляет — FSegment2 ProjectedSegmentUV(Endpoint1UV, Endpoint2UV);
113 Возвращает TestIntersection(ProjectedSegmentUV, SelectionDomain.Rectangle)
```

<a id="sym-671964"></a>

## FCameraRectangle::FrustumAsConvexVolume

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 116 · function

```
FConvexVolume FCameraRectangle::FrustumAsConvexVolume() const
```

AST · строки 116–181

```
118 Объявляет — FConvexVolume OutFrustum;
119 Вызывает ensure(bIsInitialized)
120 Объявляет — FVector2 Point[4] { SelectionDomain.Rectangle.Min, FVector2(SelectionDomain.Rectangle.Min.X, SelectionDomain.Rectangle.Max.Y), SelectionDomain.Rectangle.Max, FVector2(SelectionDomain.Rectangle.Max.X, SelectionDomain.Rectangle.Min.Y) };
128 Объявляет — FVector BoxPoint[4];
129 Цикл — for (int32 i = 0; i < 4; i++)
131   Записывает в BoxPoint[i] значение PointUVToPoint3D(SelectionDomain.Plane, Point[i])
134 Если (!CameraState.bIsOrthographic)
136   Объявляет — FVector CamPoint = CameraState.Position;
137   Объявляет — FVector WorldDir[4];
138   Цикл — for (int32 i = 0; i < 4; i++)
140     Записывает в WorldDir[i] значение (BoxPoint[i] - CamPoint).GetSafeNormal()
143   Объявляет — FPlane TopPlane(BoxPoint[0], BoxPoint[1], CamPoint);
144   Объявляет — FPlane RightPlane(BoxPoint[1], BoxPoint[2], CamPoint);
145   Объявляет — FPlane BottomPlane(BoxPoint[2], BoxPoint[3], CamPoint);
146   Объявляет — FPlane LeftPlane(BoxPoint[3], BoxPoint[0], CamPoint);
149   Объявляет — FPlane NearPlane(-SelectionDomain.Plane.Normal, -SelectionDomain.Plane.Constant);
154   Вызывает OutFrustum.Planes.Empty()
155   Вызывает OutFrustum.Planes.Add(TopPlane)
156   Вызывает OutFrustum.Planes.Add(RightPlane)
157   Вызывает OutFrustum.Planes.Add(BottomPlane)
158   Вызывает OutFrustum.Planes.Add(LeftPlane)
159   Вызывает OutFrustum.Planes.Add(NearPlane)
161 Иначе
163   Объявляет — FVector CamOffset = -SelectionDomain.Plane.Normal;
165   Объявляет — FPlane TopPlane(BoxPoint[0], BoxPoint[1], BoxPoint[0] + CamOffset);
166   Объявляет — FPlane RightPlane(BoxPoint[1], BoxPoint[2], BoxPoint[1] + CamOffset);
167   Объявляет — FPlane BottomPlane(BoxPoint[2], BoxPoint[3], BoxPoint[2] + CamOffset);
168   Объявляет — FPlane LeftPlane(BoxPoint[3], BoxPoint[0], BoxPoint[3] + CamOffset);
170   Вызывает OutFrustum.Planes.Empty()
171   Вызывает OutFrustum.Planes.Add(TopPlane)
172   Вызывает OutFrustum.Planes.Add(RightPlane)
173   Вызывает OutFrustum.Planes.Add(BottomPlane)
174   Вызывает OutFrustum.Planes.Add(LeftPlane)
179 Вызывает OutFrustum.Init()
180 Возвращает OutFrustum
```

<a id="sym-671965"></a>

## URectangleMarqueeInteraction::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 189 · function

```
FInputRayHit URectangleMarqueeInteraction::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 189–192

```
191 Возвращает FInputRayHit(TNumericLimits<float>::Max())
```

<a id="sym-671966"></a>

## URectangleMarqueeInteraction::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 194 · function

```
void URectangleMarqueeInteraction::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 194–208

```
196 Если (!PressPos.bHas2D)
198   Записывает в bIsDragging значение false
199   Завершает вызов без значения
202 Записывает в CameraRectangle.RectangleStartRay значение PressPos
203 Записывает в CameraRectangle.RectangleEndRay значение PressPos
204 Вызывает CameraRectangle.Initialize()
206 Вызывает OnDragRectangleStarted.Broadcast()
```

<a id="sym-671967"></a>

## URectangleMarqueeInteraction::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 210 · function

```
void URectangleMarqueeInteraction::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 210–225

```
212 Если (!DragPos.bHas2D)
214   Завершает вызов без значения
220 Записывает в bIsDragging значение true
221 Записывает в CameraRectangle.RectangleEndRay значение DragPos
222 Вызывает CameraRectangle.Initialize()
224 Вызывает OnDragRectangleChanged.Broadcast(CameraRectangle)
```

<a id="sym-671968"></a>

## URectangleMarqueeInteraction::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 227 · function

```
void URectangleMarqueeInteraction::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 227–231

```
229 Записывает в bIsDragging значение false
230 Вызывает OnDragRectangleFinished.Broadcast(CameraRectangle, false)
```

<a id="sym-671969"></a>

## URectangleMarqueeInteraction::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 233 · function

```
void URectangleMarqueeInteraction::OnTerminateDragSequence()
```

AST · строки 233–237

```
235 Записывает в bIsDragging значение false
236 Вызывает OnDragRectangleFinished.Broadcast(CameraRectangle, true)
```

<a id="sym-671970"></a>

## URectangleMarqueeInteraction::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 240 · function

```
void URectangleMarqueeInteraction::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 240–254

```
242 Записывает в CurrentCameraState значение RenderAPI->GetCameraState()
244 Объявляет — EViewInteractionState State = RenderAPI->GetViewInteractionState();
245 Объявляет — bool bThisViewHasFocus = !!(State & EViewInteractionState::Focused);
246 Если (bThisViewHasFocus && bIsDragging)
248   Объявляет — FVector2D Start = CameraRectangle.RectangleStartRay.ScreenPosition;
249   Объявляет — FVector2D Curr = CameraRectangle.RectangleEndRay.ScreenPosition;
250   Объявляет — FCanvasBoxItem BoxItem(Start / Canvas->GetDPIScale(), (Curr - Start) / Canvas->GetDPIScale());
251   Вызывает BoxItem.SetColor(FLinearColor::White)
252   Вызывает Canvas->DrawItem(BoxItem)
```

<a id="sym-671971"></a>

## URectangleMarqueeMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 264 · function

```
void URectangleMarqueeMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 264–276

```
266 Вызывает UInteractionMechanic::Setup(ParentToolIn)
268 Если (bUseExternalClickDragBehavior == false)
270   Записывает в ClickDragBehavior значение NewObject<UClickDragInputBehavior>(this)
271   Вызывает ClickDragBehavior->SetDefaultPriority(BasePriority)
272   Вызывает ClickDragBehavior->Initialize(this)
273   Вызывает ParentTool->AddInputBehavior(ClickDragBehavior, this)
275 Вызывает SetIsEnabled(true)
```

<a id="sym-671972"></a>

## URectangleMarqueeMechanic::IsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 278 · function

```
bool URectangleMarqueeMechanic::IsEnabled()
```

AST · строки 278–281

```
280 Возвращает bIsEnabled
```

<a id="sym-671973"></a>

## URectangleMarqueeMechanic::SetIsEnabled

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 283 · function

```
void URectangleMarqueeMechanic::SetIsEnabled(bool bOn)
```

AST · строки 283–291

```
285 Если (bIsDragging && !bOn)
287   Вызывает OnTerminateDragSequence()
290 Записывает в bIsEnabled значение bOn
```

<a id="sym-671974"></a>

## URectangleMarqueeMechanic::SetBasePriority

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 293 · function

```
void URectangleMarqueeMechanic::SetBasePriority(const FInputCapturePriority & Priority)
```

AST · строки 293–300

```
295 Записывает в BasePriority значение Priority
296 Если (ClickDragBehavior)
298   Вызывает ClickDragBehavior->SetDefaultPriority(Priority)
```

<a id="sym-671975"></a>

## URectangleMarqueeMechanic::GetPriorityRange

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 302 · function

```
TPair<FInputCapturePriority,FInputCapturePriority> URectangleMarqueeMechanic::GetPriorityRange() const
```

AST · строки 302–305

```
304 Возвращает TPair<FInputCapturePriority, FInputCapturePriority>(BasePriority, BasePriority)
```

<a id="sym-671976"></a>

## URectangleMarqueeMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 307 · function

```
void URectangleMarqueeMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 307–318

```
310 Если (bUseExternalUpdateCameraState && ensureMsgf(UpdateCameraStateFunc, TEXT("bUseExternalUpdateCameraState is requested, but no update function has been provided.")))
312   Записывает в CameraRectangle.CameraState значение UpdateCameraStateFunc()
314 Иначе
316   Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraRectangle.CameraState)
```

<a id="sym-671977"></a>

## URectangleMarqueeMechanic::CanBeginClickDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 320 · function

```
FInputRayHit URectangleMarqueeMechanic::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 320–325

```
322 Возвращает bIsEnabled ? FInputRayHit(TNumericLimits<float>::Max()) // bHit is true. Depth is max to lose the standard tiebreaker. : FInputRayHit()
```

<a id="sym-671978"></a>

## URectangleMarqueeMechanic::OnClickPress

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 327 · function

```
void URectangleMarqueeMechanic::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 327–341

```
329 Если (!PressPos.bHas2D)
331   Записывает в bIsDragging значение false
332   Завершает вызов без значения
335 Записывает в CameraRectangle.RectangleStartRay значение PressPos
336 Записывает в CameraRectangle.RectangleEndRay значение PressPos
337 Вызывает CameraRectangle.Initialize()
339 Записывает в bIsOnDragRectangleChangedDeferred значение false
340 Вызывает OnDragRectangleStarted.Broadcast()
```

<a id="sym-671979"></a>

## URectangleMarqueeMechanic::OnClickDrag

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 343 · function

```
void URectangleMarqueeMechanic::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 343–368

```
345 Если (!DragPos.bHas2D)
347   Завершает вызов без значения
350 Записывает в bIsDragging значение true
351 Записывает в CameraRectangle.RectangleEndRay значение DragPos
352 Вызывает CameraRectangle.Initialize()
354 Если (bIsOnDragRectangleChangedDeferred)
356   Завершает вызов без значения
359 Объявляет — double Time = 0.0;
360 Объявляет — FDurationTimer Timer(Time);
361 Вызывает OnDragRectangleChanged.Broadcast(CameraRectangle)
362 Вызывает Timer.Stop()
364 Если (Time > OnDragRectangleChangedDeferredThreshold)
366   Записывает в bIsOnDragRectangleChangedDeferred значение true
```

<a id="sym-671980"></a>

## URectangleMarqueeMechanic::OnClickRelease

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 370 · function

```
void URectangleMarqueeMechanic::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 370–380

```
372 Если (bIsOnDragRectangleChangedDeferred)
374   Записывает в bIsOnDragRectangleChangedDeferred значение false
375   Вызывает OnClickDrag(ReleasePos)
378 Записывает в bIsDragging значение false
379 Вызывает OnDragRectangleFinished.Broadcast(CameraRectangle, false)
```

<a id="sym-671981"></a>

## URectangleMarqueeMechanic::OnTerminateDragSequence

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 382 · function

```
void URectangleMarqueeMechanic::OnTerminateDragSequence()
```

AST · строки 382–386

```
384 Записывает в bIsDragging значение false
385 Вызывает OnDragRectangleFinished.Broadcast(CameraRectangle, true)
```

<a id="sym-671982"></a>

## URectangleMarqueeMechanic::DrawHUD

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/RectangleMarqueeMechanic.cpp, строка 389 · function

```
void URectangleMarqueeMechanic::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 389–401

```
391 Объявляет — EViewInteractionState State = RenderAPI->GetViewInteractionState();
392 Объявляет — bool bThisViewHasFocus = !!(State & EViewInteractionState::Focused);
393 Если (bThisViewHasFocus && bIsDragging)
395   Объявляет — FVector2D Start = CameraRectangle.RectangleStartRay.ScreenPosition;
396   Объявляет — FVector2D Curr = CameraRectangle.RectangleEndRay.ScreenPosition;
397   Объявляет — FCanvasBoxItem BoxItem(Start / Canvas->GetDPIScale(), (Curr - Start) / Canvas->GetDPIScale());
398   Вызывает BoxItem.SetColor(FLinearColor::White)
399   Вызывает Canvas->DrawItem(BoxItem)
```

<a id="sym-671983"></a>

## USpaceCurveDeformationMechanic::~USpaceCurveDeformationMechanic

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 30 · function

```
USpaceCurveDeformationMechanic::~USpaceCurveDeformationMechanic()
```

AST · строки 30–33

```
32 Вызывает checkf(PreviewGeometryActor == nullptr, TEXT("Shutdown() should be called before USpaceCurveDeformationMechanic is destroyed."))
```

<a id="sym-671984"></a>

## USpaceCurveDeformationMechanic::Setup

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 35 · function

```
void USpaceCurveDeformationMechanic::Setup(UInteractiveTool * ParentToolIn)
```

AST · строки 35–96

```
37 Вызывает UInteractionMechanic::Setup(ParentToolIn)
39 Записывает в ClickBehavior значение NewObject<USingleClickInputBehavior>()
40 Вызывает ClickBehavior->Initialize(this)
41 Вызывает ClickBehavior->Modifiers.RegisterModifier(ShiftModifierId, FInputDeviceState::IsShiftKeyDown)
42 Вызывает ClickBehavior->Modifiers.RegisterModifier(CtrlModifierId, FInputDeviceState::IsCtrlKeyDown)
43 Вызывает ParentTool->AddInputBehavior(ClickBehavior)
45 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>()
46 Вызывает HoverBehavior->Initialize(this)
47 Вызывает HoverBehavior->Modifiers.RegisterModifier(ShiftModifierId, FInputDeviceState::IsShiftKeyDown)
48 Вызывает HoverBehavior->Modifiers.RegisterModifier(CtrlModifierId, FInputDeviceState::IsCtrlKeyDown)
49 Вызывает ParentTool->AddInputBehavior(HoverBehavior)
53 Записывает в RenderPoints значение NewObject<UPointSetComponent>()
54 Вызывает RenderPoints->SetPointMaterial( ToolSetupUtil::GetDefaultPointComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ false))
56 Записывает в RenderSegments значение NewObject<ULineSetComponent>()
57 Вызывает RenderSegments->SetLineMaterial( ToolSetupUtil::GetDefaultLineComponentMaterial(GetParentTool()->GetToolManager(), /*bDepthTested*/ false))
60 Записывает в NormalCurveColor значение FColor::Red
61 Записывает в CurrentSegmentsColor значение FColor::Orange
62 Записывает в SegmentsThickness значение 4.0f
63 Записывает в CurrentPointsColor значение FColor::Black
64 Записывает в PointsSize значение 8.0f
65 Записывает в HoverColor значение FColor::Green
66 Записывает в SelectedColor значение FColor::Yellow
67 Записывает в PreviewColor значение HoverColor
68 Записывает в DepthBias значение 1.0f
70 Записывает в GeometrySetToleranceTest значение [this](const FVector3d& Position1, const FVector3d& Position2) { return ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2); }
74 Объявляет — UInteractiveGizmoManager* GizmoManager = GetParentTool()->GetToolManager()->GetPairedGizmoManager();
75 Записывает в PointTransformProxy значение NewObject<UTransformProxy>(this)
76 Записывает в PointTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::StandardTranslateRotate, GetParentTool())
77 Вызывает PointTransformProxy->OnTransformChanged.AddUObject(this, &USpaceCurveDeformationMechanic::GizmoTransformChanged)
78 Вызывает PointTransformProxy->OnBeginTransformEdit.AddUObject(this, &USpaceCurveDeformationMechanic::GizmoTransformStarted)
79 Вызывает PointTransformProxy->OnEndTransformEdit.AddUObject(this, &USpaceCurveDeformationMechanic::GizmoTransformEnded)
80 Вызывает PointTransformGizmo->SetActiveTarget(PointTransformProxy)
81 Вызывает PointTransformGizmo->SetVisibility(false)
83 Записывает в PointTransformGizmo->bUseContextCoordinateSystem значение false
84 Записывает в PointTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
88 Записывает в TransformProperties значение NewObject<USpaceCurveDeformationMechanicPropertySet>(this)
89 Вызывает TransformProperties->WatchProperty(TransformProperties->TransformMode, [this](ESpaceCurveControlPointTransformMode NewMode) { UpdateGizmoLocation(); })
91 Вызывает TransformProperties->WatchProperty(TransformProperties->TransformOrigin, [this](ESpaceCurveControlPointOriginMode NewMode) { UpdateGizmoLocation(); })
95 Вызывает ClearCurveSource()
```

<a id="sym-671985"></a>

## USpaceCurveDeformationMechanic::Setup::__anonbe416d780102

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 70 · function

```
USpaceCurveDeformationMechanic::Setup::__anonbe416d780102(const FVector3d& Position1, const FVector3d& Position2)
```

Лямбда AST · строки 70–72

```
70 Захват лямбды — [this]
71 Возвращает ToolSceneQueriesUtil::PointSnapQuery(CameraState, Position1, Position2)
```

<a id="sym-671986"></a>

## USpaceCurveDeformationMechanic::Setup::__anonbe416d780202

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 90 · function

```
USpaceCurveDeformationMechanic::Setup::__anonbe416d780202(ESpaceCurveControlPointTransformMode NewMode)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [this]
90 Вызывает UpdateGizmoLocation()
```

<a id="sym-671987"></a>

## USpaceCurveDeformationMechanic::Setup::__anonbe416d780302

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 92 · function

```
USpaceCurveDeformationMechanic::Setup::__anonbe416d780302(ESpaceCurveControlPointOriginMode NewMode)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Вызывает UpdateGizmoLocation()
```

<a id="sym-671988"></a>

## USpaceCurveDeformationMechanic::SetWorld

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 98 · function

```
void USpaceCurveDeformationMechanic::SetWorld(UWorld * World)
```

AST · строки 98–134

```
101 Если (PreviewGeometryActor)
103   Вызывает PreviewGeometryActor->Destroy()
107 Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
108 Объявляет — FActorSpawnParameters SpawnInfo;
109 Записывает в PreviewGeometryActor значение World->SpawnActor<APreviewGeometryActor>(FVector::ZeroVector, Rotation, SpawnInfo)
112 Вызывает RenderPoints->Rename(nullptr, PreviewGeometryActor)
113 Вызывает PreviewGeometryActor->SetRootComponent(RenderPoints)
114 Если (RenderPoints->IsRegistered())
116   Вызывает RenderPoints->ReregisterComponent()
118 Иначе
120   Вызывает RenderPoints->RegisterComponent()
123 Вызывает RenderSegments->Rename(nullptr, PreviewGeometryActor)
124 Вызывает RenderSegments->AttachToComponent(RenderPoints, FAttachmentTransformRules::KeepWorldTransform)
125 Если (RenderSegments->IsRegistered())
127   Вызывает RenderSegments->ReregisterComponent()
129 Иначе
131   Вызывает RenderSegments->RegisterComponent()
```

<a id="sym-671989"></a>

## USpaceCurveDeformationMechanic::Shutdown

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 136 · function

```
void USpaceCurveDeformationMechanic::Shutdown()
```

AST · строки 136–149

```
138 Если (PreviewGeometryActor)
140   Вызывает PreviewGeometryActor->Destroy()
141   Записывает в PreviewGeometryActor значение nullptr
144 Если (PointTransformGizmo)
146   Вызывает GetParentTool()->GetToolManager()->GetPairedGizmoManager()->DestroyGizmo(PointTransformGizmo)
147   Записывает в PointTransformGizmo значение nullptr
```

<a id="sym-671990"></a>

## USpaceCurveDeformationMechanic::Render

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 151 · function

```
void USpaceCurveDeformationMechanic::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 151–163

```
153 Если (HoveredPointID >= 0)
155   Если (HoveredPointID < CurvePoints.Num())
157     Объявляет — FToolDataVisualizer Visualizer;
158     Вызывает Visualizer.BeginFrame(RenderAPI)
159     Вызывает Visualizer.DrawPoint(CurvePoints[HoveredPointID].Origin, FLinearColor::White, 2.0*PointsSize, false)
160     Вызывает Visualizer.EndFrame()
```

<a id="sym-671991"></a>

## USpaceCurveDeformationMechanic::Tick

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 166 · function

```
void USpaceCurveDeformationMechanic::Tick(float DeltaTime)
```

AST · строки 166–187

```
168 Вызывает GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
170 Если (bSpatialValid == false)
172   Вызывает UpdateSpatial()
175 Если (bRenderGeometryValid == false)
177   Вызывает UpdateRenderGeometry()
182 Если (PointTransformGizmo)
184   Объявляет — bool bShowXRotate = (TransformProperties->TransformMode != ESpaceCurveControlPointTransformMode::PerVertex);
185   Вызывает PointTransformGizmo->GetGizmoActor()->RotateX->SetVisibility(bShowXRotate)
```

<a id="sym-671992"></a>

## USpaceCurveDeformationMechanic::SetCurveSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 190 · function

```
void USpaceCurveDeformationMechanic::SetCurveSource(TSharedPtr<FSpaceCurveSource> CurveSourceIn)
```

AST · строки 190–208

```
192 Записывает в CurveSource значение CurveSourceIn
194 Объявляет — TArray<int32> EmptySelection;
195 Вызывает UpdateSelection(EmptySelection)
197 Вызывает ClearHover()
199 Объявляет — int32 NumPoints = CurveSource->GetPointCount();
200 Вызывает CurvePoints.SetNum(NumPoints)
201 Цикл — for (int32 k = 0; k < NumPoints; ++k)
203   Записывает в CurvePoints[k] значение CurveSource->GetPoint(k)
206 Записывает в bSpatialValid значение false
207 Записывает в bRenderGeometryValid значение false
```

<a id="sym-671993"></a>

## USpaceCurveDeformationMechanic::ClearCurveSource

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 211 · function

```
void USpaceCurveDeformationMechanic::ClearCurveSource()
```

AST · строки 211–222

```
213 Если (!EmptyCurveSource)
215   Записывает в EmptyCurveSource значение MakeShared<FSpaceCurveSource>()
216   Записывает в EmptyCurveSource->GetPointCount значение []() { return 0; }
217   Записывает в EmptyCurveSource->GetPoint значение [](int32) { return FFrame3d(); }
218   Записывает в EmptyCurveSource->IsLoop значение []() { return false; }
221 Вызывает SetCurveSource(EmptyCurveSource)
```

<a id="sym-671994"></a>

## USpaceCurveDeformationMechanic::ClearCurveSource::__anonbe416d780402

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 216 · function

```
USpaceCurveDeformationMechanic::ClearCurveSource::__anonbe416d780402()
```

Лямбда AST · строки 216–216

```
216 Захват лямбды — []
216 Возвращает 0
```

<a id="sym-671995"></a>

## USpaceCurveDeformationMechanic::ClearCurveSource::__anonbe416d780502

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 217 · function

```
USpaceCurveDeformationMechanic::ClearCurveSource::__anonbe416d780502(int32)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает FFrame3d()
```

<a id="sym-671996"></a>

## USpaceCurveDeformationMechanic::ClearCurveSource::__anonbe416d780602

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 218 · function

```
USpaceCurveDeformationMechanic::ClearCurveSource::__anonbe416d780602()
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — []
218 Возвращает false
```

<a id="sym-671997"></a>

## USpaceCurveDeformationMechanic::GizmoTransformStarted

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 226 · function

```
void USpaceCurveDeformationMechanic::GizmoTransformStarted(UTransformProxy * Proxy)
```

AST · строки 226–235

```
230 Записывает в GizmoStartPosition значение FFrame3d(Proxy->GetTransform())
232 Записывает в CurveStartPositions значение CurvePoints
234 Записывает в bGizmoBeingDragged значение true
```

<a id="sym-671998"></a>

## SafeSlerp

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 239 · function

```
FQuaterniond SafeSlerp(FQuaterniond From,FQuaterniond To,double InterpT)
```

AST · строки 239–273

```
241 Вызывает From.Normalize()
242 Вызывает To.Normalize()
244 Объявляет — double X, Y, Z, W;
245 Объявляет — double cs = From.Dot(To);
247 Если (cs < -0.99)
249   Записывает в From значение -From
252 Объявляет — double angle = (double)acos(cs);
253 Если (FMathd::Abs(angle) >= FMathd::ZeroTolerance)
255   Объявляет — double sn = (double)sin(angle);
256   Объявляет — double invSn = 1 / sn;
257   Объявляет — double tAngle = InterpT * angle;
258   Объявляет — double coeff0 = (double)sin(angle - tAngle) * invSn;
259   Объявляет — double coeff1 = (double)sin(tAngle) * invSn;
260   Записывает в X значение coeff0 * From.X + coeff1 * To.X
261   Записывает в Y значение coeff0 * From.Y + coeff1 * To.Y
262   Записывает в Z значение coeff0 * From.Z + coeff1 * To.Z
263   Записывает в W значение coeff0 * From.W + coeff1 * To.W
265 Иначе
267   Записывает в X значение From.X
268   Записывает в Y значение From.Y
269   Записывает в Z значение From.Z
270   Записывает в W значение From.W
272 Возвращает FQuaterniond(X, Y, Z, W).Normalized()
```

<a id="sym-671999"></a>

## USpaceCurveDeformationMechanic::GizmoTransformChanged

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 279 · function

```
void USpaceCurveDeformationMechanic::GizmoTransformChanged(UTransformProxy * Proxy,FTransform NewGizmoTransform)
```

AST · строки 279–388

```
281 Если (SelectedPointIDs.Num() == 0 || !bGizmoBeingDragged)
281   Завершает вызов без значения
283 Объявляет — FFrame3d GizmoCurFrame(NewGizmoTransform);
286 Объявляет — FFrame3d GizmoRelTransform = GizmoStartPosition.ToFrame(GizmoCurFrame);
291 Объявляет — TArray<int32> OrderedPoints = SelectedPointIDs;
292 Вызывает OrderedPoints.Sort()
293 Объявляет — int32 NumPoints = OrderedPoints.Num();
295 Объявляет — TArray<double> Distances;
296 Объявляет — bool bApplyFalloff = (TransformProperties->Softness > 0) && (TransformProperties->TransformOrigin != ESpaceCurveControlPointOriginMode::Shared || TransformProperties->TransformMode == ESpaceCurveControlPointTransformMode::PerVertex);
298 Если (bApplyFalloff)
300   Объявляет — int32 CenterID = SelectedPointIDs[0];
301   Если (TransformProperties->TransformOrigin == ESpaceCurveControlPointOriginMode::Last)
303     Записывает в CenterID значение SelectedPointIDs.Last()
306   Объявляет — int32 CenterIndex = 0;
307   Вызывает Distances.SetNum(NumPoints)
308   Записывает в Distances[0] значение 0
309   Объявляет — double AccumDist = 0;
310   Цикл — for (int32 k = 1; k < NumPoints; ++k)
312     Объявляет — double Dist = Distance( CurveStartPositions[OrderedPoints[k]].Origin, CurveStartPositions[OrderedPoints[k-1]].Origin );
313     Обновляет AccumDist операцией += с Dist
314     Записывает в Distances[k] значение AccumDist
315     Если (OrderedPoints[k] == CenterID)
317       Записывает в CenterIndex значение k
321   Объявляет — double CenterDistance = Distances[CenterIndex];
322   Объявляет — FInterval1d DistInterval(0, 0);
323   Цикл — for (int32 k = 0; k < NumPoints; ++k)
325     Записывает в Distances[k] значение Distances[k] - CenterDistance
326     Вызывает DistInterval.Contain(Distances[k])
328   Цикл — for (int32 k = 0; k < NumPoints; ++k)
330     Если (k != CenterIndex)
332       Объявляет — double Divisor = (Distances[k] < 0) ? DistInterval.Min : DistInterval.Max;
333       Вызывает check(Divisor != 0)
334       Обновляет Distances[k] операцией /= с Divisor
339 Цикл — for (int32 i = 0; i < NumPoints; ++i)
341   Объявляет — int32 Index = OrderedPoints[i];
342   Объявляет — FFrame3d InitialFrame = CurveStartPositions[Index];
344   Объявляет — FFrame3d NewFrame = InitialFrame;
346   Если (TransformProperties->TransformMode == ESpaceCurveControlPointTransformMode::PerVertex)
351     Записывает в NewFrame значение InitialFrame.FromFrame(GizmoRelTransform)
353   Иначе
356     Объявляет — FFrame3d GizmoInitRelFrame = GizmoStartPosition.ToFrame(InitialFrame);
357     Объявляет — FFrame3d TransformedFrame = GizmoCurFrame.FromFrame(GizmoInitRelFrame);
358     Записывает в NewFrame значение TransformedFrame
361   Если (bApplyFalloff)
363     Объявляет — double t = Distances[i];
364     Вызывает check(t >= 0 && t <= 1.0)
365     Обновляет t операцией *= с TransformProperties->Softness
367     Если (TransformProperties->SoftFalloff == ESpaceCurveControlPointFalloffType::Smooth)
369       Записывает в t значение 1.0 - t * t
370       Записывает в t значение t * t * t
372     Иначе
374       Записывает в t значение 1.0 - t
377     Записывает в NewFrame.Origin значение UE::Geometry::Lerp(InitialFrame.Origin, NewFrame.Origin, t)
378     Вызывает NewFrame.Rotation.SetToSlerp(InitialFrame.Rotation, NewFrame.Rotation, t)
382   Записывает в CurvePoints[OrderedPoints[i]] значение NewFrame
385 Записывает в bRenderGeometryValid значение false
387 Вызывает OnPointsChanged.Broadcast()
```

<a id="sym-672000"></a>

## USpaceCurveDeformationMechanic::GizmoTransformEnded

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/Private/Mechanics/SpaceCurveDeformationMechanic.cpp, строка 391 · function

```
void USpaceCurveDeformationMechanic::GizmoTransformEnded(UTransformProxy * Proxy)
```

AST · строки 391–401

```
393 Объявляет — TUniquePtr<FSpaceCurveDeformationMechanicMovementChange> MoveChange = MakeUnique< FSpaceCurveDeformationMechanicMovementChange>(CurveStartPositions, CurvePoints);
395 Вызывает ParentTool->GetToolManager()->EmitObjectChange(this, MoveTemp(MoveChange), SpaceCurvePointMovementTransactionText)
397 Вызывает CurveStartPositions.Reset()
399 Записывает в bGizmoBeingDragged значение false
400 Записывает в bSpatialValid значение false
```

