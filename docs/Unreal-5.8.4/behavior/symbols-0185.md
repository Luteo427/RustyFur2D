# Записи 184001–185000

[По модулям](README.md) · [Предыдущий том](symbols-0184.md) · [Следующий том](symbols-0186.md)

<a id="sym-184001"></a>

## UUVEditorToolMeshInput::UpdateCanonicalFromPreviews

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 202 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateCanonicalFromPreviews(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183365)

Комментарий исходника

```
Updates the non-preview meshes from their preview counterparts. Useful, for instance, after the completion of a drag
to update the canonical objects.
```

<a id="sym-184002"></a>

## UUVEditorToolMeshInput::UpdatePreviewsFromCanonical

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 208 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdatePreviewsFromCanonical(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183366)

Комментарий исходника

```
Updates the preview meshes from their canonical counterparts. Useful mainly as a way to reset the previews.
```

<a id="sym-184003"></a>

## UUVEditorToolMeshInput::UpdateAllFromUnwrapPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 216 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateAllFromUnwrapPreview(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183369)

Комментарий исходника

```
Updates the other meshes using the mesh in UnwrapPreview. Assumes that the overlay in UnwrapPreview is updated.
Used to update everything when the applied preview was not being updated in tandem with the unwrap preview (otherwise one 
would use UpdateCanonicalFromPreviews).
```

<a id="sym-184004"></a>

## UUVEditorToolMeshInput::UpdateAllFromUnwrapCanonical

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 223 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateAllFromUnwrapCanonical(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183370)

Комментарий исходника

```
Updates the other meshes using the mesh in UnwrapCanonical. Useful when immediately applying an operation that
operates directly on the unwrap mesh.
```

<a id="sym-184005"></a>

## UUVEditorToolMeshInput::UpdateAllFromAppliedCanonical

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 230 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateAllFromAppliedCanonical(const TArray<int32> * ChangedVids=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183371)

Комментарий исходника

```
Updates the other meshes using the mesh in AppliedCanonical. Useful when switching UV layer indices or otherwise
resetting the collection from the "original" data.
```

<a id="sym-184006"></a>

## UUVEditorToolMeshInput::UpdateAllFromAppliedPreview

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 236 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateAllFromAppliedPreview(const TArray<int32> * ChangedElementIDs=nullptr,const TArray<int32> * ChangedConnectivityTids=nullptr,const TArray<int32> * FastRenderUpdateTids=nullptr,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183372)

Комментарий исходника

```
Updates the other meshes using the UV overlay in the live preview.
```

<a id="sym-184007"></a>

## UUVEditorToolMeshInput::UpdateFromCanonicalUnwrapUsingMeshChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 243 · prototype

```
UE_API void UUVEditorToolMeshInput::UpdateFromCanonicalUnwrapUsingMeshChange(const UE::Geometry::FDynamicMeshChange & UnwrapCanonicalMeshChange,bool bBroadcast=true)
```

Комментарий исходника

```
Uses the stored triangles/vertices in the mesh change to update everything from the canonical unwrap. 
Assumes the change has already been applied to the canonical unwrap.
```

<a id="sym-184008"></a>

## UUVEditorToolMeshInput::UnwrapVidToAppliedVid

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 249 · prototype

```
UE_API int32 UUVEditorToolMeshInput::UnwrapVidToAppliedVid(int32 UnwrapVid)
```

[Разбор связанной реализации](symbols-0184.md#sym-183374)

Комментарий исходника

```
Convert a vid in the unwrap mesh to the corresponding vid in the applied mesh (i.e., parent vertex of the
element corresponding to the unwrap vertex).
```

<a id="sym-184009"></a>

## UUVEditorToolMeshInput::AppliedVidToUnwrapVids

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 255 · prototype

```
UE_API void UUVEditorToolMeshInput::AppliedVidToUnwrapVids(int32 AppliedVid,TArray<int32> & UnwrapVidsOut)
```

[Разбор связанной реализации](symbols-0184.md#sym-183375)

Комментарий исходника

```
Get the unwrap vids corresponding to a given applied vid. These will be multiple if the vertex is
a seam vertex and therefore has multiple UV elements associated with it.
```

<a id="sym-184010"></a>

## UUVEditorToolMeshInput::IsToolTargetValid

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 262 · prototype

```
UE_API bool UUVEditorToolMeshInput::IsToolTargetValid() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183354)

Комментарий исходника

```
Returns whether or not the underlying source ToolTarget is still valid.
This is separated from IsValid, which also checks the ToolTarget, in case
we are interested in the status of just the ToolTarget.
```

<a id="sym-184011"></a>

## UUVEditorToolMeshInput::AreMeshesValid

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 269 · prototype

```
UE_API bool UUVEditorToolMeshInput::AreMeshesValid() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183353)

Комментарий исходника

```
Returns whether or not the canonical and preview meshes are still valid.
This is separated from IsValid, in case we are interested in the status
of just the canonical and preview meshes.
```

<a id="sym-184012"></a>

## UUVEditorToolMeshInput::IsValid

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 272 · prototype

```
UE_API bool UUVEditorToolMeshInput::IsValid() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183355)

Комментарий исходника

```
UToolTarget
```

<a id="sym-184013"></a>

## UUVEditorToolMeshInput::GetUnwrapUpdateAttributeFlags

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 279 · prototype

```
UE_API EMeshRenderAttributeFlags UUVEditorToolMeshInput::GetUnwrapUpdateAttributeFlags() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183376)

Комментарий исходника

```
Returns the currently configured mesh attribute buffer flags enabled on this target for updating the unwrap previews
```

<a id="sym-184014"></a>

## UUVEditorToolMeshInput::GetAppliedUpdateAttributeFlags

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/ToolTargets/UVEditorToolMeshInput.h, строка 284 · prototype

```
UE_API EMeshRenderAttributeFlags UUVEditorToolMeshInput::GetAppliedUpdateAttributeFlags() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183377)

Комментарий исходника

```
Returns the currently configured mesh attribute buffer flags enabled on this target for updating the applied previews
```

<a id="sym-184015"></a>

## UUVEditorBrushSelectTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 69 · prototype

```
UE_API void UUVEditorBrushSelectTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183380)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-184016"></a>

## UUVEditorBrushSelectTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 70 · prototype

```
UE_API void UUVEditorBrushSelectTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183401)

<a id="sym-184017"></a>

## UUVEditorBrushSelectTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 71 · prototype

```
UE_API void UUVEditorBrushSelectTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183402)

<a id="sym-184018"></a>

## UUVEditorBrushSelectTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 72 · prototype

```
UE_API void UUVEditorBrushSelectTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183403)

<a id="sym-184019"></a>

## UUVEditorBrushSelectTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 73 · function

```
bool UUVEditorBrushSelectTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-184020"></a>

## UUVEditorBrushSelectTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 74 · function

```
bool UUVEditorBrushSelectTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-184021"></a>

## UUVEditorBrushSelectTool::RegisterActions

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 75 · prototype

```
UE_API void UUVEditorBrushSelectTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0184.md#sym-183409)

<a id="sym-184022"></a>

## UUVEditorBrushSelectTool::SupportsNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 78 · function

```
bool UUVEditorBrushSelectTool::SupportsNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-184023"></a>

## UUVEditorBrushSelectTool::CanCurrentlyNestedCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 79 · prototype

```
UE_API bool UUVEditorBrushSelectTool::CanCurrentlyNestedCancel()
```

[Разбор связанной реализации](symbols-0184.md#sym-183415)

<a id="sym-184024"></a>

## UUVEditorBrushSelectTool::ExecuteNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 80 · prototype

```
UE_API bool UUVEditorBrushSelectTool::ExecuteNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0184.md#sym-183416)

<a id="sym-184025"></a>

## UUVEditorBrushSelectTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 83 · function

```
void UUVEditorBrushSelectTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в Targets значение TargetsIn
```

<a id="sym-184026"></a>

## UUVEditorBrushSelectTool::SupportsUnsetElementAppliedMeshSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 88 · function

```
bool UUVEditorBrushSelectTool::SupportsUnsetElementAppliedMeshSelections() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-184027"></a>

## UUVEditorBrushSelectTool::ClearSelections

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 126 · prototype

```
UE_API void UUVEditorBrushSelectTool::ClearSelections(bool bBroadcastAndEmit=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183404)

Комментарий исходника

```
Updates internal structures in addition to the actual selection api
```

<a id="sym-184028"></a>

## UUVEditorBrushSelectTool::ProcessPendingUnwrapHits

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 128 · prototype

```
UE_API void UUVEditorBrushSelectTool::ProcessPendingUnwrapHits()
```

[Разбор связанной реализации](symbols-0184.md#sym-183405)

<a id="sym-184029"></a>

## UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 129 · prototype

```
UE_API void UUVEditorBrushSelectTool::ProcessPendingLivePreviewHits()
```

[Разбор связанной реализации](symbols-0184.md#sym-183406)

<a id="sym-184030"></a>

## UUVEditorBrushSelectTool::UpdateViewportStateFromHoverOrDragEvent

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 159 · prototype

```
UE_API void UUVEditorBrushSelectTool::UpdateViewportStateFromHoverOrDragEvent(bool bFromUnwrap,bool bIsEndEvent,bool bDragging)
```

[Разбор связанной реализации](symbols-0184.md#sym-183412)

<a id="sym-184031"></a>

## UUVEditorBrushSelectTool::IncreaseBrushRadiusAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 161 · prototype

```
UE_API void UUVEditorBrushSelectTool::IncreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0184.md#sym-183413)

<a id="sym-184032"></a>

## UUVEditorBrushSelectTool::DecreaseBrushRadiusAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorBrushSelectTool.h, строка 162 · prototype

```
UE_API void UUVEditorBrushSelectTool::DecreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0184.md#sym-183414)

<a id="sym-184033"></a>

## UUVEditorChannelEditToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 25 · prototype

```
UE_API bool UUVEditorChannelEditToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183433)

<a id="sym-184034"></a>

## UUVEditorChannelEditToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 26 · prototype

```
UE_API UInteractiveTool * UUVEditorChannelEditToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183434)

<a id="sym-184035"></a>

## UUVEditorChannelEditTargetProperties::GetAssetNames

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 64 · prototype

```
UE_API const TArray<FString> & UUVEditorChannelEditTargetProperties::GetAssetNames()
```

[Разбор связанной реализации](symbols-0184.md#sym-183436)

<a id="sym-184036"></a>

## UUVEditorChannelEditTargetProperties::GetUVChannelNames

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 73 · prototype

```
UE_API const TArray<FString> & UUVEditorChannelEditTargetProperties::GetUVChannelNames()
```

[Разбор связанной реализации](symbols-0184.md#sym-183437)

<a id="sym-184037"></a>

## UUVEditorChannelEditTargetProperties::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 91 · prototype

```
UE_API void UUVEditorChannelEditTargetProperties::Initialize(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn,bool bInitializeSelection)
```

[Разбор связанной реализации](symbols-0184.md#sym-183435)

<a id="sym-184038"></a>

## UUVEditorChannelEditTargetProperties::SetUsageFlags

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 95 · prototype

```
UE_API void UUVEditorChannelEditTargetProperties::SetUsageFlags(EChannelEditToolAction Action)
```

[Разбор связанной реализации](symbols-0184.md#sym-183443)

<a id="sym-184039"></a>

## UUVEditorChannelEditTargetProperties::ValidateUVAssetSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 102 · prototype

```
UE_API bool UUVEditorChannelEditTargetProperties::ValidateUVAssetSelection(bool bUpdateIfInvalid)
```

[Разбор связанной реализации](symbols-0184.md#sym-183438)

Комментарий исходника

```
Verify that the UV asset selection is valid
@param bUpdateIfInvalid if selection is not valid, reset UVAsset to Asset0 or empty if no assets exist
@return true if selection in UVAsset is an entry in UVAssetNames.
```

<a id="sym-184040"></a>

## UUVEditorChannelEditTargetProperties::ValidateUVChannelSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 109 · prototype

```
UE_API bool UUVEditorChannelEditTargetProperties::ValidateUVChannelSelection(bool bUpdateIfInvalid)
```

[Разбор связанной реализации](symbols-0184.md#sym-183439)

Комментарий исходника

```
Verify that the UV channel selection is valid
@param bUpdateIfInvalid if selection is not valid, UVChannel to UV0 or empty if no UV channels exist
@return true if selection in UVChannel is an entry in UVChannelNamesList.
```

<a id="sym-184041"></a>

## UUVEditorChannelEditTargetProperties::GetSelectedAssetID

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 115 · prototype

```
UE_API int32 UUVEditorChannelEditTargetProperties::GetSelectedAssetID()
```

[Разбор связанной реализации](symbols-0184.md#sym-183441)

Комментарий исходника

```
@return selected UV asset ID, or -1 if invalid selection
```

<a id="sym-184042"></a>

## UUVEditorChannelEditTargetProperties::GetSelectedChannelIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 122 · prototype

```
UE_API int32 UUVEditorChannelEditTargetProperties::GetSelectedChannelIndex(bool bForceToZeroOnFailure=false,bool bUseReference=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183442)

Комментарий исходника

```
@param bForceToZeroOnFailure if true, then instead of returning -1 we return 0 so calling code can fallback to default UV paths
@param bUseReference if true, get the selected reference channel index, otherwise return the target channel's index.
@return selected UV channel index, or -1 if invalid selection, or 0 if invalid selection and bool bForceToZeroOnFailure = true
```

<a id="sym-184043"></a>

## UUVEditorChannelEditToolActionPropertySet::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 157 · function

```
void UUVEditorChannelEditToolActionPropertySet::Initialize(UUVEditorChannelEditTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–157

```
157 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-184044"></a>

## UUVEditorChannelEditToolActionPropertySet::PostAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 158 · prototype

```
UE_API void UUVEditorChannelEditToolActionPropertySet::PostAction(EChannelEditToolAction Action)
```

[Разбор связанной реализации](symbols-0184.md#sym-183445)

<a id="sym-184045"></a>

## UUVEditorChannelEditToolActionPropertySet::Apply

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 161 · prototype

```
UE_API void UUVEditorChannelEditToolActionPropertySet::Apply()
```

[Разбор связанной реализации](symbols-0184.md#sym-183444)

<a id="sym-184046"></a>

## UUVEditorChannelEditTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 177 · function

```
void UUVEditorChannelEditTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–180

```
179 Записывает в Targets значение TargetsIn
```

<a id="sym-184047"></a>

## UUVEditorChannelEditTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 182 · prototype

```
UE_API void UUVEditorChannelEditTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183446)

<a id="sym-184048"></a>

## UUVEditorChannelEditTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 183 · prototype

```
UE_API void UUVEditorChannelEditTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183451)

<a id="sym-184049"></a>

## UUVEditorChannelEditTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 185 · prototype

```
UE_API void UUVEditorChannelEditTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183453)

<a id="sym-184050"></a>

## UUVEditorChannelEditTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 187 · function

```
bool UUVEditorChannelEditTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–187

```
187 Возвращает false
```

<a id="sym-184051"></a>

## UUVEditorChannelEditTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 188 · function

```
bool UUVEditorChannelEditTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-184052"></a>

## UUVEditorChannelEditTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 189 · function

```
bool UUVEditorChannelEditTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–189

```
189 Возвращает false
```

<a id="sym-184053"></a>

## UUVEditorChannelEditTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 191 · prototype

```
UE_API void UUVEditorChannelEditTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0184.md#sym-183455)

<a id="sym-184054"></a>

## UUVEditorChannelEditTool::RequestAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 193 · prototype

```
UE_API void UUVEditorChannelEditTool::RequestAction(EChannelEditToolAction ActionType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183457)

<a id="sym-184055"></a>

## UUVEditorChannelEditTool::ActiveAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 194 · prototype

```
UE_API EChannelEditToolAction UUVEditorChannelEditTool::ActiveAction() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183456)

<a id="sym-184056"></a>

## UUVEditorChannelEditTool::ApplyVisbleChannelChange

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 198 · prototype

```
UE_API void UUVEditorChannelEditTool::ApplyVisbleChannelChange()
```

[Разбор связанной реализации](symbols-0184.md#sym-183454)

<a id="sym-184057"></a>

## UUVEditorChannelEditTool::UpdateChannelSelectionProperties

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 199 · prototype

```
UE_API void UUVEditorChannelEditTool::UpdateChannelSelectionProperties(int32 ChangingAsset)
```

[Разбор связанной реализации](symbols-0184.md#sym-183452)

<a id="sym-184058"></a>

## UUVEditorChannelEditTool::AddChannel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 201 · prototype

```
UE_API void UUVEditorChannelEditTool::AddChannel()
```

[Разбор связанной реализации](symbols-0184.md#sym-183458)

<a id="sym-184059"></a>

## UUVEditorChannelEditTool::CopyChannel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 202 · prototype

```
UE_API void UUVEditorChannelEditTool::CopyChannel()
```

[Разбор связанной реализации](symbols-0184.md#sym-183459)

<a id="sym-184060"></a>

## UUVEditorChannelEditTool::DeleteChannel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 203 · prototype

```
UE_API void UUVEditorChannelEditTool::DeleteChannel()
```

[Разбор связанной реализации](symbols-0184.md#sym-183460)

<a id="sym-184061"></a>

## UUVEditorChannelEditTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayerEditTool.h, строка 259 · prototype

```
UE_API void UUVEditorChannelEditTool::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0184.md#sym-183461)

<a id="sym-184062"></a>

## UUVEditorLayoutToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 27 · prototype

```
UE_API bool UUVEditorLayoutToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183463)

<a id="sym-184063"></a>

## UUVEditorLayoutToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 28 · prototype

```
UE_API UInteractiveTool * UUVEditorLayoutToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183464)

<a id="sym-184064"></a>

## UUVEditorLayoutTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 48 · function

```
void UUVEditorLayoutTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в Targets значение TargetsIn
```

<a id="sym-184065"></a>

## UUVEditorLayoutTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 53 · prototype

```
UE_API void UUVEditorLayoutTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183465)

<a id="sym-184066"></a>

## UUVEditorLayoutTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 54 · prototype

```
UE_API void UUVEditorLayoutTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183469)

<a id="sym-184067"></a>

## UUVEditorLayoutTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 56 · prototype

```
UE_API void UUVEditorLayoutTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183470)

<a id="sym-184068"></a>

## UUVEditorLayoutTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 58 · function

```
bool UUVEditorLayoutTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-184069"></a>

## UUVEditorLayoutTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 59 · function

```
bool UUVEditorLayoutTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-184070"></a>

## UUVEditorLayoutTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 60 · prototype

```
UE_API bool UUVEditorLayoutTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183472)

<a id="sym-184071"></a>

## UUVEditorLayoutTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 62 · prototype

```
UE_API void UUVEditorLayoutTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0184.md#sym-183471)

<a id="sym-184072"></a>

## UUVEditorLayoutTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLayoutTool.h, строка 87 · prototype

```
UE_API void UUVEditorLayoutTool::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0184.md#sym-183473)

<a id="sym-184073"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogUVEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-184074"></a>

## UUVEditorMechanicAdapterTool::GetToolManager

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorMechanicAdapterTool.h, строка 27 · function

```
UInteractiveToolManager * UUVEditorMechanicAdapterTool::GetToolManager() const
```

AST · строки 27–27

```
27 Возвращает ToolManager
```

<a id="sym-184075"></a>

## UUVEditorRecomputeUVsToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 36 · prototype

```
UE_API bool UUVEditorRecomputeUVsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183475)

<a id="sym-184076"></a>

## UUVEditorRecomputeUVsToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 37 · prototype

```
UE_API UInteractiveTool * UUVEditorRecomputeUVsToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183476)

<a id="sym-184077"></a>

## UUVEditorRecomputeUVsTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 54 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183477)

<a id="sym-184078"></a>

## UUVEditorRecomputeUVsTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 55 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183483)

<a id="sym-184079"></a>

## UUVEditorRecomputeUVsTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 57 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183484)

<a id="sym-184080"></a>

## UUVEditorRecomputeUVsTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 59 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183485)

<a id="sym-184081"></a>

## UUVEditorRecomputeUVsTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 61 · function

```
bool UUVEditorRecomputeUVsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-184082"></a>

## UUVEditorRecomputeUVsTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 62 · function

```
bool UUVEditorRecomputeUVsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-184083"></a>

## UUVEditorRecomputeUVsTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 63 · prototype

```
UE_API bool UUVEditorRecomputeUVsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183486)

<a id="sym-184084"></a>

## UUVEditorRecomputeUVsTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 65 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0184.md#sym-183482)

<a id="sym-184085"></a>

## UUVEditorRecomputeUVsTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 71 · function

```
void UUVEditorRecomputeUVsTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в Targets значение TargetsIn
```

<a id="sym-184086"></a>

## UUVEditorRecomputeUVsTool::OnSelectedGroupLayerChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 94 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::OnSelectedGroupLayerChanged()
```

[Разбор связанной реализации](symbols-0184.md#sym-183487)

<a id="sym-184087"></a>

## UUVEditorRecomputeUVsTool::UpdateActiveGroupLayer

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 95 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::UpdateActiveGroupLayer(bool bUpdateFactories=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183488)

<a id="sym-184088"></a>

## UUVEditorRecomputeUVsTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorRecomputeUVsTool.h, строка 103 · prototype

```
UE_API void UUVEditorRecomputeUVsTool::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0184.md#sym-183489)

<a id="sym-184089"></a>

## PREDECLARE_GEOMETRY

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 27 · prototype

```
PREDECLARE_GEOMETRY(class FDynamicMesh)
```

[Одноимённые определения макроса](macros.md#macro-1653)

<a id="sym-184090"></a>

## UUVEditorSeamToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 65 · prototype

```
UE_API bool UUVEditorSeamToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183505)

<a id="sym-184091"></a>

## UUVEditorSeamToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 66 · prototype

```
UE_API UInteractiveTool * UUVEditorSeamToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183506)

<a id="sym-184092"></a>

## UUVEditorSeamTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 82 · prototype

```
UE_API void UUVEditorSeamTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183507)

<a id="sym-184093"></a>

## UUVEditorSeamTool::EditLockedPath

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 85 · prototype

```
UE_API void UUVEditorSeamTool::EditLockedPath(TUniqueFunction<void (TArray<int32> & LockedPathInOut)> EditFunction,int32 MeshIndex)
```

[Разбор связанной реализации](symbols-0184.md#sym-183540)

Комментарий исходника

```
For use by undo/redo
```

<a id="sym-184094"></a>

## UUVEditorSeamTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 89 · prototype

```
UE_API void UUVEditorSeamTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183508)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-184095"></a>

## UUVEditorSeamTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 90 · prototype

```
UE_API void UUVEditorSeamTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183527)

<a id="sym-184096"></a>

## UUVEditorSeamTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 91 · prototype

```
UE_API void UUVEditorSeamTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183528)

<a id="sym-184097"></a>

## UUVEditorSeamTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 92 · function

```
bool UUVEditorSeamTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-184098"></a>

## UUVEditorSeamTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 93 · function

```
bool UUVEditorSeamTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-184099"></a>

## UUVEditorSeamTool::SupportsNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 96 · function

```
bool UUVEditorSeamTool::SupportsNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-184100"></a>

## UUVEditorSeamTool::CanCurrentlyNestedCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 97 · prototype

```
UE_API bool UUVEditorSeamTool::CanCurrentlyNestedCancel()
```

[Разбор связанной реализации](symbols-0184.md#sym-183541)

<a id="sym-184101"></a>

## UUVEditorSeamTool::ExecuteNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 98 · prototype

```
UE_API bool UUVEditorSeamTool::ExecuteNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0184.md#sym-183542)

<a id="sym-184102"></a>

## UUVEditorSeamTool::SupportsNestedAcceptCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 99 · function

```
bool UUVEditorSeamTool::SupportsNestedAcceptCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-184103"></a>

## UUVEditorSeamTool::CanCurrentlyNestedAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 100 · prototype

```
UE_API bool UUVEditorSeamTool::CanCurrentlyNestedAccept()
```

[Разбор связанной реализации](symbols-0184.md#sym-183543)

<a id="sym-184104"></a>

## UUVEditorSeamTool::ExecuteNestedAcceptCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 101 · prototype

```
UE_API bool UUVEditorSeamTool::ExecuteNestedAcceptCommand()
```

[Разбор связанной реализации](symbols-0184.md#sym-183544)

<a id="sym-184105"></a>

## UUVEditorSeamTool::ReconstructExistingSeamsVisualization

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 103 · prototype

```
UE_API void UUVEditorSeamTool::ReconstructExistingSeamsVisualization()
```

[Разбор связанной реализации](symbols-0184.md#sym-183524)

<a id="sym-184106"></a>

## UUVEditorSeamTool::ReconstructLockedPathVisualization

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 104 · prototype

```
UE_API void UUVEditorSeamTool::ReconstructLockedPathVisualization()
```

[Разбор связанной реализации](symbols-0184.md#sym-183525)

<a id="sym-184107"></a>

## UUVEditorSeamTool::Get2DHitVertex

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 106 · prototype

```
UE_API int32 UUVEditorSeamTool::Get2DHitVertex(const FRay & WorldRayIn,int32 * IndexOf2DSpatialOut=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183535)

<a id="sym-184108"></a>

## UUVEditorSeamTool::Get3DHitVertex

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 107 · prototype

```
UE_API int32 UUVEditorSeamTool::Get3DHitVertex(const FRay & WorldRayIn,int32 * IndexOf3DSpatialOut=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183536)

<a id="sym-184109"></a>

## UUVEditorSeamTool::OnMeshVertexClicked

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 109 · prototype

```
UE_API void UUVEditorSeamTool::OnMeshVertexClicked(int32 Vid,int32 IndexOfMesh,bool bVidIsFromUnwrap)
```

[Разбор связанной реализации](symbols-0184.md#sym-183538)

<a id="sym-184110"></a>

## UUVEditorSeamTool::OnMeshVertexHovered

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 110 · prototype

```
UE_API void UUVEditorSeamTool::OnMeshVertexHovered(int32 Vid,int32 IndexOfMesh,bool bVidIsFromUnwrap)
```

[Разбор связанной реализации](symbols-0184.md#sym-183539)

<a id="sym-184111"></a>

## UUVEditorSeamTool::UpdateHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 111 · prototype

```
UE_API void UUVEditorSeamTool::UpdateHover()
```

[Разбор связанной реализации](symbols-0184.md#sym-183529)

<a id="sym-184112"></a>

## UUVEditorSeamTool::ClearHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 113 · prototype

```
UE_API void UUVEditorSeamTool::ClearHover(bool bClearHoverInfo=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183530)

Комментарий исходника

```
@param bClearHoverInfo If true, also clears HoverVid, etc in addition to just clearing display.
```

<a id="sym-184113"></a>

## UUVEditorSeamTool::ResetPreviewColors

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 114 · prototype

```
UE_API void UUVEditorSeamTool::ResetPreviewColors()
```

[Разбор связанной реализации](symbols-0184.md#sym-183531)

<a id="sym-184114"></a>

## UUVEditorSeamTool::ApplyClick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 115 · prototype

```
UE_API void UUVEditorSeamTool::ApplyClick()
```

[Разбор связанной реализации](symbols-0184.md#sym-183532)

<a id="sym-184115"></a>

## UUVEditorSeamTool::ApplySeam

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 117 · prototype

```
UE_API void UUVEditorSeamTool::ApplySeam(const TArray<int32> & AppliedVidsIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183533)

Комментарий исходника

```
Clears LockedAppliedVids, but builds seam off of AppliedVidsIn
```

<a id="sym-184116"></a>

## UUVEditorSeamTool::ClearLockedPath

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 118 · prototype

```
UE_API void UUVEditorSeamTool::ClearLockedPath(bool bEmitChange=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183534)

<a id="sym-184117"></a>

## UUVEditorSeamTool::UpdateToolMessage

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 120 · prototype

```
UE_API void UUVEditorSeamTool::UpdateToolMessage()
```

[Разбор связанной реализации](symbols-0184.md#sym-183526)

<a id="sym-184118"></a>

## UUVEditorSeamTool::IsInJoinMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 124 · prototype

```
UE_API bool UUVEditorSeamTool::IsInJoinMode() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183547)

<a id="sym-184119"></a>

## UUVEditorSeamTool::OnSeamModeChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 125 · prototype

```
UE_API void UUVEditorSeamTool::OnSeamModeChanged()
```

[Разбор связанной реализации](symbols-0184.md#sym-183548)

<a id="sym-184120"></a>

## UUVEditorSeamTool::GetLockedPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 186 · prototype

```
UE_API FColor UUVEditorSeamTool::GetLockedPathColor() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183545)

<a id="sym-184121"></a>

## UUVEditorSeamTool::GetExtendPathColor

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 187 · prototype

```
UE_API FColor UUVEditorSeamTool::GetExtendPathColor() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183546)

<a id="sym-184122"></a>

## UUVEditorSeamTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 199 · prototype

```
UE_API void UUVEditorSeamTool::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0184.md#sym-183549)

<a id="sym-184123"></a>

## UUVEditorSeamTool::GetVidPath

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorSeamTool.h, строка 202 · prototype

```
UE_API void UUVEditorSeamTool::GetVidPath(const UUVEditorToolMeshInput & Target,bool bUnwrapMeshSource,const TArray<int32> & StartVids,int32 EndVid,TArray<int32> & VidPathOut)
```

[Разбор связанной реализации](symbols-0184.md#sym-183550)

<a id="sym-184124"></a>

## FUVEditorStyle::Get

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorStyle.h, строка 20 · prototype

```
UE_API FUVEditorStyle & FUVEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0184.md#sym-183557)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-184125"></a>

## FUVEditorStyle::FUVEditorStyle

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorStyle.h, строка 24 · prototype

```
UE_API FUVEditorStyle::FUVEditorStyle()
```

[Разбор связанной реализации](symbols-0184.md#sym-183555)

<a id="sym-184126"></a>

## FUVEditorStyle::~FUVEditorStyle

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorStyle.h, строка 25 · prototype

```
UE_API FUVEditorStyle::~FUVEditorStyle()
```

[Разбор связанной реализации](symbols-0184.md#sym-183556)

<a id="sym-184127"></a>

## UUVEditorTexelDensityToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 42 · prototype

```
UE_API bool UUVEditorTexelDensityToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183558)

<a id="sym-184128"></a>

## UUVEditorTexelDensityToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 43 · prototype

```
UE_API UInteractiveTool * UUVEditorTexelDensityToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183559)

<a id="sym-184129"></a>

## UUVEditorTexelDensityActionSettings::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 69 · function

```
void UUVEditorTexelDensityActionSettings::Initialize(UUVEditorTexelDensityTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-184130"></a>

## UUVEditorTexelDensityActionSettings::PostAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 70 · prototype

```
UE_API void UUVEditorTexelDensityActionSettings::PostAction(ETexelDensityToolAction Action)
```

[Разбор связанной реализации](symbols-0184.md#sym-183560)

<a id="sym-184131"></a>

## UUVEditorTexelDensityActionSettings::SampleTexelDensity

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 73 · prototype

```
UE_API void UUVEditorTexelDensityActionSettings::SampleTexelDensity()
```

[Разбор связанной реализации](symbols-0184.md#sym-183561)

<a id="sym-184132"></a>

## UUVEditorTexelDensityToolSettings::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 83 · function

```
void UUVEditorTexelDensityToolSettings::Initialize(UUVEditorTexelDensityTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-184133"></a>

## UUVEditorTexelDensityToolSettings::InSamplingMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 85 · prototype

```
UE_API bool UUVEditorTexelDensityToolSettings::InSamplingMode() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183562)

<a id="sym-184134"></a>

## UUVEditorTexelDensityTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 97 · prototype

```
UE_API void UUVEditorTexelDensityTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183563)

<a id="sym-184135"></a>

## UUVEditorTexelDensityTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 98 · prototype

```
UE_API void UUVEditorTexelDensityTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183586)

<a id="sym-184136"></a>

## UUVEditorTexelDensityTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 100 · prototype

```
UE_API void UUVEditorTexelDensityTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183587)

<a id="sym-184137"></a>

## UUVEditorTexelDensityTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 102 · prototype

```
UE_API void UUVEditorTexelDensityTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183588)

<a id="sym-184138"></a>

## UUVEditorTexelDensityTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 104 · function

```
bool UUVEditorTexelDensityTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–104

```
104 Возвращает true
```

<a id="sym-184139"></a>

## UUVEditorTexelDensityTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 105 · function

```
bool UUVEditorTexelDensityTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-184140"></a>

## UUVEditorTexelDensityTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 106 · prototype

```
UE_API bool UUVEditorTexelDensityTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183589)

<a id="sym-184141"></a>

## UUVEditorTexelDensityTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 108 · prototype

```
UE_API void UUVEditorTexelDensityTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0184.md#sym-183590)

<a id="sym-184142"></a>

## UUVEditorTexelDensityTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 114 · function

```
void UUVEditorTexelDensityTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в Targets значение TargetsIn
```

<a id="sym-184143"></a>

## UUVEditorTexelDensityTool::RequestAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 120 · prototype

```
UE_API void UUVEditorTexelDensityTool::RequestAction(ETexelDensityToolAction ActionType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183591)

<a id="sym-184144"></a>

## UUVEditorTexelDensityTool::ActiveAction

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 121 · prototype

```
UE_API ETexelDensityToolAction UUVEditorTexelDensityTool::ActiveAction() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183592)

<a id="sym-184145"></a>

## UUVEditorTexelDensityTool::PerformBackgroundScalingTask

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 152 · prototype

```
UE_API void UUVEditorTexelDensityTool::PerformBackgroundScalingTask()
```

[Разбор связанной реализации](symbols-0184.md#sym-183593)

<a id="sym-184146"></a>

## UUVEditorTexelDensityTool::OnSelectedGroupLayerChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 177 · prototype

```
UE_API void UUVEditorTexelDensityTool::OnSelectedGroupLayerChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-184147"></a>

## UUVEditorTexelDensityTool::UpdateActiveGroupLayer

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 178 · prototype

```
UE_API void UUVEditorTexelDensityTool::UpdateActiveGroupLayer(bool bUpdateFactories=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-184148"></a>

## UUVEditorTexelDensityTool::Get2DHitTriangle

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 180 · prototype

```
UE_API int32 UUVEditorTexelDensityTool::Get2DHitTriangle(const FRay & WorldRayIn,int32 * IndexOf2DSpatialOut=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183579)

<a id="sym-184149"></a>

## UUVEditorTexelDensityTool::Get3DHitTriangle

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 181 · prototype

```
UE_API int32 UUVEditorTexelDensityTool::Get3DHitTriangle(const FRay & WorldRayIn,int32 * IndexOf2DSpatialOut=nullptr)
```

[Разбор связанной реализации](symbols-0184.md#sym-183580)

<a id="sym-184150"></a>

## UUVEditorTexelDensityTool::OnMeshTriangleClicked

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 183 · prototype

```
UE_API void UUVEditorTexelDensityTool::OnMeshTriangleClicked(int32 Tid,int32 IndexOfMesh,bool bTidIsFromUnwrap)
```

[Разбор связанной реализации](symbols-0184.md#sym-183581)

<a id="sym-184151"></a>

## UUVEditorTexelDensityTool::OnMeshTriangleHovered

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 184 · prototype

```
UE_API void UUVEditorTexelDensityTool::OnMeshTriangleHovered(int32 Tid,int32 IndexOfMesh,bool bTidIsFromUnwrap)
```

[Разбор связанной реализации](symbols-0184.md#sym-183582)

<a id="sym-184152"></a>

## UUVEditorTexelDensityTool::UpdateHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 185 · prototype

```
UE_API void UUVEditorTexelDensityTool::UpdateHover()
```

[Разбор связанной реализации](symbols-0184.md#sym-183583)

<a id="sym-184153"></a>

## UUVEditorTexelDensityTool::ClearHover

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 187 · prototype

```
UE_API void UUVEditorTexelDensityTool::ClearHover(bool bClearHoverInfo=true)
```

[Разбор связанной реализации](symbols-0184.md#sym-183584)

Комментарий исходника

```
@param bClearHoverInfo If true, also clears HoverVid, etc in addition to just clearing display.
```

<a id="sym-184154"></a>

## UUVEditorTexelDensityTool::ApplyClick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 189 · prototype

```
UE_API void UUVEditorTexelDensityTool::ApplyClick()
```

[Разбор связанной реализации](symbols-0184.md#sym-183585)

<a id="sym-184155"></a>

## UUVEditorTexelDensityTool::UpdateToolMessage

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 190 · prototype

```
UE_API void UUVEditorTexelDensityTool::UpdateToolMessage()
```

[Разбор связанной реализации](symbols-0184.md#sym-183594)

<a id="sym-184156"></a>

## UUVEditorTexelDensityTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTexelDensityTool.h, строка 211 · prototype

```
UE_API void UUVEditorTexelDensityTool::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0184.md#sym-183595)

<a id="sym-184157"></a>

## UE::Geometry::UVEditorAnalytics::AnalyticsEventAttributeEnum

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolAnalyticsUtils.h, строка 20 · function

```
FAnalyticsEventAttribute UE::Geometry::UVEditorAnalytics::AnalyticsEventAttributeEnum(const FString & AttributeName,EnumType EnumValue)
```

AST · строки 20–25

```
22 Операция — static_assert(TIsEnum<EnumType>::Value, "");
23 Объявляет — const FString EnumValueName = StaticEnum<EnumType>()->GetNameStringByValue(static_cast<int64>(EnumValue));
24 Возвращает FAnalyticsEventAttribute(AttributeName, EnumValueName)
```

<a id="sym-184158"></a>

## UE::Geometry::UVEditorAnalytics::UVEditorAnalyticsEventName

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolAnalyticsUtils.h, строка 27 · prototype

```
FString UE::Geometry::UVEditorAnalytics::UVEditorAnalyticsEventName(const FString & ToolEventName)
```

[Разбор связанной реализации](symbols-0184.md#sym-183596)

<a id="sym-184159"></a>

## UE::Geometry::UVEditorAnalytics::FTargetAnalytics::AppendToAttributes

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolAnalyticsUtils.h, строка 42 · prototype

```
UE_API void UE::Geometry::UVEditorAnalytics::FTargetAnalytics::AppendToAttributes(TArray<FAnalyticsEventAttribute> & Attributes,FString Prefix="") const
```

[Разбор связанной реализации](symbols-0184.md#sym-183597)

<a id="sym-184160"></a>

## UE::Geometry::UVEditorAnalytics::CollectTargetAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolAnalyticsUtils.h, строка 45 · prototype

```
FTargetAnalytics UE::Geometry::UVEditorAnalytics::CollectTargetAnalytics(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & Targets)
```

[Разбор связанной реализации](symbols-0184.md#sym-183598)

<a id="sym-184161"></a>

## IUVEditorGenericBuildableTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolBase.h, строка 30 · prototype

```
void IUVEditorGenericBuildableTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-184162"></a>

## UGenericUVEditorToolBuilder::Initialize

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolBase.h, строка 47 · prototype

```
UE_API void UGenericUVEditorToolBuilder::Initialize(TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn,TSubclassOf<UInteractiveTool> ToolClassIn)
```

[Разбор связанной реализации](symbols-0184.md#sym-183599)

Комментарий исходника

```
@param ToolClassIn Must implement IUVEditorGenericBuildableTool.
```

<a id="sym-184163"></a>

## UGenericUVEditorToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolBase.h, строка 49 · prototype

```
UE_API bool UGenericUVEditorToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183600)

<a id="sym-184164"></a>

## UGenericUVEditorToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolBase.h, строка 50 · prototype

```
UE_API UInteractiveTool * UGenericUVEditorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183601)

<a id="sym-184165"></a>

## FUVEditorToolsModule::StartupModule

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolsModule.h, строка 13 · prototype

```
void FUVEditorToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0184.md#sym-183602)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-184166"></a>

## FUVEditorToolsModule::ShutdownModule

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorToolsModule.h, строка 14 · prototype

```
void FUVEditorToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0184.md#sym-183603)

<a id="sym-184167"></a>

## UUVEditorBaseTransformToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 43 · prototype

```
UE_API bool UUVEditorBaseTransformToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183608)

<a id="sym-184168"></a>

## UUVEditorBaseTransformToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 44 · prototype

```
UE_API UInteractiveTool * UUVEditorBaseTransformToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183609)

<a id="sym-184169"></a>

## UUVEditorBaseTransformToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 51 · prototype

```
UE_API void UUVEditorBaseTransformToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183610)

<a id="sym-184170"></a>

## UUVEditorTransformToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 60 · prototype

```
UE_API void UUVEditorTransformToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183611)

<a id="sym-184171"></a>

## UUVEditorAlignToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 69 · prototype

```
UE_API void UUVEditorAlignToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183612)

<a id="sym-184172"></a>

## UUVEditorDistributeToolBuilder::ConfigureTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 78 · prototype

```
UE_API void UUVEditorDistributeToolBuilder::ConfigureTool(UUVEditorTransformTool * NewTool) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183613)

<a id="sym-184173"></a>

## UUVEditorTransformTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 94 · function

```
void UUVEditorTransformTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в Targets значение TargetsIn
```

<a id="sym-184174"></a>

## UUVEditorTransformTool::SetToolMode

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 99 · prototype

```
UE_API void UUVEditorTransformTool::SetToolMode(const EUVEditorUVTransformType & Mode)
```

[Разбор связанной реализации](symbols-0184.md#sym-183614)

<a id="sym-184175"></a>

## UUVEditorTransformTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 101 · prototype

```
UE_API void UUVEditorTransformTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183615)

<a id="sym-184176"></a>

## UUVEditorTransformTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 102 · prototype

```
UE_API void UUVEditorTransformTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183621)

<a id="sym-184177"></a>

## UUVEditorTransformTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 104 · prototype

```
UE_API void UUVEditorTransformTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183622)

<a id="sym-184178"></a>

## UUVEditorTransformTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 106 · function

```
bool UUVEditorTransformTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-184179"></a>

## UUVEditorTransformTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 107 · function

```
bool UUVEditorTransformTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-184180"></a>

## UUVEditorTransformTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 108 · prototype

```
UE_API bool UUVEditorTransformTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183624)

<a id="sym-184181"></a>

## UUVEditorTransformTool::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 110 · prototype

```
UE_API void UUVEditorTransformTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183625)

<a id="sym-184182"></a>

## UUVEditorTransformTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 112 · prototype

```
UE_API void UUVEditorTransformTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0184.md#sym-183623)

<a id="sym-184183"></a>

## UUVEditorTransformTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorTransformTool.h, строка 141 · prototype

```
UE_API void UUVEditorTransformTool::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0184.md#sym-183627)

<a id="sym-184184"></a>

## UUVEditorUVSnapshotToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 28 · prototype

```
UE_API bool UUVEditorUVSnapshotToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183628)

<a id="sym-184185"></a>

## UUVEditorUVSnapshotToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 29 · prototype

```
UE_API UInteractiveTool * UUVEditorUVSnapshotToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183629)

<a id="sym-184186"></a>

## UUVEditorUVSnapshotTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 47 · prototype

```
UE_API void UUVEditorUVSnapshotTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183632)

Комментарий исходника

```
Begin UInteractiveTool interface
```

<a id="sym-184187"></a>

## UUVEditorUVSnapshotTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 48 · prototype

```
UE_API void UUVEditorUVSnapshotTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183641)

<a id="sym-184188"></a>

## UUVEditorUVSnapshotTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 50 · prototype

```
UE_API void UUVEditorUVSnapshotTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183642)

<a id="sym-184189"></a>

## UUVEditorUVSnapshotTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 51 · function

```
void UUVEditorUVSnapshotTool::Render(IToolsContextRenderAPI * RenderAPI)
```

Границы Ctags · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-184190"></a>

## UUVEditorUVSnapshotTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 52 · function

```
bool UUVEditorUVSnapshotTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-184191"></a>

## UUVEditorUVSnapshotTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 53 · function

```
bool UUVEditorUVSnapshotTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-184192"></a>

## UUVEditorUVSnapshotTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 54 · prototype

```
UE_API bool UUVEditorUVSnapshotTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183643)

<a id="sym-184193"></a>

## UUVEditorUVSnapshotTool::MakeNewOperator

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 58 · prototype

```
UE_API TUniquePtr<UE::Geometry::TGenericDataOperator<UE::Geometry::FMeshMapBaker>> UUVEditorUVSnapshotTool::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0184.md#sym-183644)

Комментарий исходника

```
Begin IGenericDataOperatorFactory interface
```

<a id="sym-184194"></a>

## UUVEditorUVSnapshotTool::SetTarget

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 64 · function

```
void UUVEditorUVSnapshotTool::SetTarget(const TObjectPtr<UUVEditorToolMeshInput> & TargetIn)
```

Выполняет присваивание Target из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Target значение TargetIn
```

<a id="sym-184195"></a>

## UUVEditorUVSnapshotTool::OnMapUpdated

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 101 · prototype

```
UE_API void UUVEditorUVSnapshotTool::OnMapUpdated(const TUniquePtr<UE::Geometry::FMeshMapBaker> & NewResult)
```

[Разбор связанной реализации](symbols-0184.md#sym-183645)

Комментарий исходника

```
Retrieves the result of the FMeshMapBaker and generated UTexture2D into the CachedUVMap

@param NewResult the resulting FMeshMapBaker from the background compute
```

<a id="sym-184196"></a>

## UUVEditorUVSnapshotTool::UpdateVisualization

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 108 · prototype

```
UE_API void UUVEditorUVSnapshotTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0184.md#sym-183646)

Комментарий исходника

```
Updates the preview material on the preview quad with the
computed results. Invoked by OnMapsUpdated.
Also sets the result to what is currently in CachedUVMap
```

<a id="sym-184197"></a>

## UUVEditorUVSnapshotTool::SetUpPreviewQuad

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 119 · prototype

```
UE_API void UUVEditorUVSnapshotTool::SetUpPreviewQuad()
```

[Разбор связанной реализации](symbols-0184.md#sym-183647)

Комментарий исходника

```
Uses Preview Geometry to draw a preview of the bake in the unwrap viewport
```

<a id="sym-184198"></a>

## UUVEditorUVSnapshotTool::GetMaterialForQuad

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 124 · prototype

```
UE_API UMaterialInstanceDynamic * UUVEditorUVSnapshotTool::GetMaterialForQuad()
```

[Разбор связанной реализации](symbols-0184.md#sym-183649)

Комментарий исходника

```
Retrieves the Material for the preview quad, or the preview result
```

<a id="sym-184199"></a>

## UUVEditorUVSnapshotTool::CreateTextureAsset

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 130 · prototype

```
UE_API void UUVEditorUVSnapshotTool::CreateTextureAsset(const TObjectPtr<UTexture2D> & Texture) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183650)

Комментарий исходника

```
Create texture asset from our result Texture2D
@param Texture the result texture to create
```

<a id="sym-184200"></a>

## UUVEditorUVSnapshotTool::InitializeUVLayerNames

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 135 · prototype

```
UE_API void UUVEditorUVSnapshotTool::InitializeUVLayerNames(TArray<FString> & UVLayerNamesList,const int16 NumUVLayers)
```

[Разбор связанной реализации](symbols-0184.md#sym-183651)

Комментарий исходника

```
Initialize the list of all UV Layer names
```

<a id="sym-184201"></a>

## UUVEditorBakeUVShellProperties::GetTargetUVLayerNamesFunc

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUVSnapshotTool.h, строка 180 · function

```
const TArray<FString> & UUVEditorBakeUVShellProperties::GetTargetUVLayerNamesFunc() const
```

Границы Ctags · строки 180–183

```
182 Возвращает TargetUVLayerNamesList
```

<a id="sym-184202"></a>

## FUVEditorUXSettings::GetTriangleColorByTargetIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 43 · prototype

```
UE_API FLinearColor FUVEditorUXSettings::GetTriangleColorByTargetIndex(int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0184.md#sym-183663)

<a id="sym-184203"></a>

## FUVEditorUXSettings::GetWireframeColorByTargetIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 44 · prototype

```
UE_API FLinearColor FUVEditorUXSettings::GetWireframeColorByTargetIndex(int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0184.md#sym-183664)

<a id="sym-184204"></a>

## FUVEditorUXSettings::GetBoundaryColorByTargetIndex

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 45 · prototype

```
UE_API FLinearColor FUVEditorUXSettings::GetBoundaryColorByTargetIndex(int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0184.md#sym-183665)

<a id="sym-184205"></a>

## FUVEditorUXSettings::MakeCividisColorFromScalar

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 49 · prototype

```
UE_API FColor FUVEditorUXSettings::MakeCividisColorFromScalar(float Scalar)
```

[Разбор связанной реализации](symbols-0184.md#sym-183666)

Комментарий исходника

```
Provides a color blindness friendly ramp for visualizing metrics and other data
Domain is [0 , 1]
```

<a id="sym-184206"></a>

## FUVEditorUXSettings::MakeTurboColorFromScalar

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 53 · prototype

```
UE_API FColor FUVEditorUXSettings::MakeTurboColorFromScalar(float Scalar)
```

[Разбор связанной реализации](symbols-0184.md#sym-183667)

Комментарий исходника

```
Provides a color blindness friendly ramp for visualizing diverging metrics and other data
Domain is [-0.5, 0.5]
```

<a id="sym-184207"></a>

## FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 141 · prototype

```
UE_API FVector3d FUVEditorUXSettings::ExternalUVToUnwrapWorldPosition(const FVector2f & UV)
```

[Разбор связанной реализации](symbols-0184.md#sym-183668)

Комментарий исходника

```
Converts from UV value as displayed to user or seen before import, to point in unwrap world space. This
is useful for mapping visualizations to world unwrap space.

Like other world-UV conversion functions, clients should not know about the details of this conversion.
```

<a id="sym-184208"></a>

## FUVEditorUXSettings::UnwrapWorldPositionToExternalUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 150 · prototype

```
UE_API FVector2f FUVEditorUXSettings::UnwrapWorldPositionToExternalUV(const FVector3d & VertPosition)
```

[Разбор связанной реализации](symbols-0184.md#sym-183669)

Комментарий исходника

```
Converts from point in unwrap world space, to UV value as displayed to user or seen before import. This
is useful for labeling UV values in the unwrap world, even though the UV values are stored slightly differently
inside the mesh itself.

Like other world-UV conversion functions, clients should not know about the details of this conversion.
```

<a id="sym-184209"></a>

## FUVEditorUXSettings::ExternalUVToInternalUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 155 · prototype

```
UE_API FVector2f FUVEditorUXSettings::ExternalUVToInternalUV(const FVector2f & UV)
```

[Разбор связанной реализации](symbols-0184.md#sym-183670)

Комментарий исходника

```
Converts from UV value as displayed to user or seen before import, to UV as stored on a mesh in Unreal.
```

<a id="sym-184210"></a>

## FUVEditorUXSettings::InternalUVToExternalUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 160 · prototype

```
UE_API FVector2f FUVEditorUXSettings::InternalUVToExternalUV(const FVector2f & UV)
```

[Разбор связанной реализации](symbols-0184.md#sym-183671)

Комментарий исходника

```
Converts from UV as stored on a mesh in Unreal to UV as displayed to user or seen in an external program.
```

<a id="sym-184211"></a>

## FUVEditorUXSettings::UVToVertPosition

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 168 · prototype

```
UE_API FVector3d FUVEditorUXSettings::UVToVertPosition(const FVector2f & UV)
```

[Разбор связанной реализации](symbols-0184.md#sym-183672)

Комментарий исходника

```
Convert from UV as stored on a mesh in Unreal to world position in the UV editor unwrap world. This allows
changes in UVs of a mesh to be mapped to its unwrap representation.

Like other world-UV conversion functions, clients should not know about the details of this conversion.
```

<a id="sym-184212"></a>

## FUVEditorUXSettings::VertPositionToUV

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 176 · prototype

```
UE_API FVector2f FUVEditorUXSettings::VertPositionToUV(const FVector3d & VertPosition)
```

[Разбор связанной реализации](symbols-0184.md#sym-183673)

Комментарий исходника

```
Converts from position in UV editor unwrap world to UV value as stored on a mesh in Unreal. This allows
changes in the unwrap world to be mapped to actual mesh UVs.

Like other world-UV conversion functions, clients should not know about the details of this conversion.
```

<a id="sym-184213"></a>

## FUVEditorUXSettings::LocationSnapValue

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 188 · prototype

```
UE_API float FUVEditorUXSettings::LocationSnapValue(int32 LocationSnapMenuIndex)
```

[Разбор связанной реализации](symbols-0184.md#sym-183674)

Комментарий исходника

```
--------------------------------
Values for Snapping
--------------------------------
```

<a id="sym-184214"></a>

## FUVEditorUXSettings::MaxLocationSnapValue

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 189 · prototype

```
UE_API int32 FUVEditorUXSettings::MaxLocationSnapValue()
```

[Разбор связанной реализации](symbols-0184.md#sym-183675)

<a id="sym-184215"></a>

## FUVEditorUXSettings::FUVEditorUXSettings

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 193 · prototype

```
UE_API FUVEditorUXSettings::FUVEditorUXSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-184216"></a>

## FUVEditorUXSettings::~FUVEditorUXSettings

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVEditorUXSettings.h, строка 194 · prototype

```
UE_API FUVEditorUXSettings::~FUVEditorUXSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-184217"></a>

## UUVSelectToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 31 · prototype

```
UE_API bool UUVSelectToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183686)

<a id="sym-184218"></a>

## UUVSelectToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 32 · prototype

```
UE_API UInteractiveTool * UUVSelectToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0184.md#sym-183687)

<a id="sym-184219"></a>

## UUVSelectTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 54 · function

```
void UUVSelectTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в Targets значение TargetsIn
```

<a id="sym-184220"></a>

## UUVSelectTool::SelectAll

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 59 · prototype

```
UE_API void UUVSelectTool::SelectAll()
```

[Разбор связанной реализации](symbols-0184.md#sym-183709)

<a id="sym-184221"></a>

## UUVSelectTool::GetGizmoTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 62 · prototype

```
UE_API FTransform UUVSelectTool::GetGizmoTransform() const
```

[Разбор связанной реализации](symbols-0184.md#sym-183693)

Комментарий исходника

```
Used by undo/redo.
```

<a id="sym-184222"></a>

## UUVSelectTool::SetGizmoTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 63 · prototype

```
UE_API void UUVSelectTool::SetGizmoTransform(const FTransform & NewTransform)
```

[Разбор связанной реализации](symbols-0184.md#sym-183694)

<a id="sym-184223"></a>

## UUVSelectTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 66 · prototype

```
UE_API void UUVSelectTool::Setup()
```

[Разбор связанной реализации](symbols-0184.md#sym-183688)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-184224"></a>

## UUVSelectTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 67 · prototype

```
UE_API void UUVSelectTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183692)

<a id="sym-184225"></a>

## UUVSelectTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 68 · prototype

```
UE_API void UUVSelectTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0184.md#sym-183695)

<a id="sym-184226"></a>

## UUVSelectTool::Render

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 69 · prototype

```
UE_API void UUVSelectTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183704)

<a id="sym-184227"></a>

## UUVSelectTool::DrawHUD

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 70 · prototype

```
UE_API void UUVSelectTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0184.md#sym-183705)

<a id="sym-184228"></a>

## UUVSelectTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 71 · prototype

```
UE_API void UUVSelectTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0184.md#sym-183706)

<a id="sym-184229"></a>

## UUVSelectTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 72 · function

```
bool UUVSelectTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-184230"></a>

## UUVSelectTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 73 · function

```
bool UUVSelectTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-184231"></a>

## UUVSelectTool::SupportsNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 76 · function

```
bool UUVSelectTool::SupportsNestedCancelCommand()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-184232"></a>

## UUVSelectTool::CanCurrentlyNestedCancel

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 77 · prototype

```
UE_API bool UUVSelectTool::CanCurrentlyNestedCancel()
```

[Разбор связанной реализации](symbols-0184.md#sym-183707)

<a id="sym-184233"></a>

## UUVSelectTool::ExecuteNestedCancelCommand

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 78 · prototype

```
UE_API bool UUVSelectTool::ExecuteNestedCancelCommand()
```

[Разбор связанной реализации](symbols-0184.md#sym-183708)

<a id="sym-184234"></a>

## UUVSelectTool::OnSelectionChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 81 · prototype

```
UE_API void UUVSelectTool::OnSelectionChanged(bool bEmitChangeAllowed,uint32 SelectionChangeType)
```

[Разбор связанной реализации](symbols-0184.md#sym-183697)

<a id="sym-184235"></a>

## UUVSelectTool::GizmoTransformChanged

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 84 · prototype

```
UE_API void UUVSelectTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0184.md#sym-183700)

Комментарий исходника

```
Callbacks we'll receive from the gizmo proxy
```

<a id="sym-184236"></a>

## UUVSelectTool::GizmoTransformStarted

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 85 · prototype

```
UE_API void UUVSelectTool::GizmoTransformStarted(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0184.md#sym-183699)

<a id="sym-184237"></a>

## UUVSelectTool::GizmoTransformEnded

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 86 · prototype

```
UE_API void UUVSelectTool::GizmoTransformEnded(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0184.md#sym-183701)

<a id="sym-184238"></a>

## UUVSelectTool::ApplyGizmoTransform

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 88 · prototype

```
UE_API void UUVSelectTool::ApplyGizmoTransform()
```

[Разбор связанной реализации](symbols-0184.md#sym-183702)

<a id="sym-184239"></a>

## UUVSelectTool::UpdateGizmo

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 89 · prototype

```
UE_API void UUVSelectTool::UpdateGizmo(bool bForceRecomputeSelectionCenters=false)
```

[Разбор связанной реализации](symbols-0184.md#sym-183696)

<a id="sym-184240"></a>

## UUVSelectTool::ReinitializeFromSelection

Plugins/Editor/UVEditor/Source/UVEditorTools/Public/UVSelectTool.h, строка 123 · prototype

```
UE_API void UUVSelectTool::ReinitializeFromSelection(bool bForceRecomputeSelectionCenters)
```

[Разбор связанной реализации](symbols-0184.md#sym-183698)

<a id="sym-184241"></a>

## FUVEditorSeamToolPropertiesDetailsLocal::GetPropertyValueAsEnum

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 29 · function

```
FPropertyAccess::Result FUVEditorSeamToolPropertiesDetailsLocal::GetPropertyValueAsEnum(const TSharedPtr<IPropertyHandle> Property,UENUM_TYPE & Value)
```

AST · строки 29–57

```
31 Объявляет — FPropertyAccess::Result Result;
32 Если (Property.IsValid())
34   Объявляет — uint8 ValueAsInt8;
35   Записывает в Result значение Property->GetValue(/*out*/ ValueAsInt8)
36   Если (Result == FPropertyAccess::Success)
38     Записывает в Value значение (UENUM_TYPE)ValueAsInt8
39     Возвращает FPropertyAccess::Success
41   Объявляет — uint16 ValueAsInt16;
42   Записывает в Result значение Property->GetValue(/*out*/ ValueAsInt16)
43   Если (Result == FPropertyAccess::Success)
45     Записывает в Value значение (UENUM_TYPE)ValueAsInt16
46     Возвращает FPropertyAccess::Success
48   Объявляет — uint32 ValueAsInt32;
49   Записывает в Result значение Property->GetValue(/*out*/ ValueAsInt32)
50   Если (Result == FPropertyAccess::Success)
52     Записывает в Value значение (UENUM_TYPE)ValueAsInt32
53     Возвращает FPropertyAccess::Success
56 Возвращает FPropertyAccess::Fail
```

<a id="sym-184242"></a>

## FUVEditorSeamToolPropertiesDetailsLocal::SetPropertyValueAsEnum

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 60 · function

```
FPropertyAccess::Result FUVEditorSeamToolPropertiesDetailsLocal::SetPropertyValueAsEnum(const TSharedPtr<IPropertyHandle> Property,const UENUM_TYPE & Value)
```

AST · строки 60–86

```
62 Объявляет — FPropertyAccess::Result Result;
64 Если (Property.IsValid())
66   Объявляет — uint32 ValueAsInt32 = (uint32)Value;
66   Операция — ;
67   Записывает в Result значение Property->SetValue(ValueAsInt32)
68   Если (Result == FPropertyAccess::Success)
70     Возвращает Result
72   Объявляет — uint16 ValueAsInt16 = (uint16)Value;
72   Операция — ;
73   Записывает в Result значение Property->SetValue(ValueAsInt16)
74   Если (Result == FPropertyAccess::Success)
76     Возвращает Result
78   Объявляет — uint8 ValueAsInt8 = (uint8)Value;
78   Операция — ;
79   Записывает в Result значение Property->SetValue(ValueAsInt8)
80   Если (Result == FPropertyAccess::Success)
82     Возвращает Result
85 Возвращает FPropertyAccess::Fail
```

<a id="sym-184243"></a>

## FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 89 · function

```
void FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum(PROPERTIES_TYPE & Properties,TOOLBARBUILDER_TYPE & ToolbarBuilder,TSharedPtr<IPropertyHandle> EnumPropertyHandle,UENUM_TYPE ButtonValue,FText Label,FName IconName)
```

AST · строки 89–110

```
91 Вызывает ToolbarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateWeakLambda(Properties, [EnumPropertyHandle, ButtonValue]() { SetPropertyValueAsEnum(EnumPropertyHandle, ButtonValue); }), FCanExecuteAction::CreateWeakLambda(Properties, [EnumPropertyHandle]() { return EnumPropertyHandle->IsEditable(); }), FIsActionChecked::CreateWeakLambda(Properties, [EnumPropertyHandle, ButtonValue]() { UENUM_TYPE Value; GetPropertyValueAsEnum(EnumPropertyHandle, Value); return Value == ButtonValue; })), NAME_None, // Extension hook TAttribute<FText>(Label), // Label TAttribute<FText>(Label), // Tooltip TAttribute<FSlateIcon>(FSlateIcon(FUVEditorStyle::Get().GetStyleSetName(), IconName)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-184244"></a>

## FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum::__anonb7c21ec60102

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 93 · function

```
FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum::__anonb7c21ec60102()
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [EnumPropertyHandle, ButtonValue]
94 Вызывает SetPropertyValueAsEnum(EnumPropertyHandle, ButtonValue)
```

<a id="sym-184245"></a>

## FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum::__anonb7c21ec60202

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 96 · function

```
FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum::__anonb7c21ec60202()
```

Лямбда AST · строки 96–98

```
96 Захват лямбды — [EnumPropertyHandle]
97 Возвращает EnumPropertyHandle->IsEditable()
```

<a id="sym-184246"></a>

## FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum::__anonb7c21ec60302

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 100 · function

```
FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum::__anonb7c21ec60302()
```

Лямбда AST · строки 100–104

```
99 Захват лямбды — [EnumPropertyHandle, ButtonValue]
101 Объявляет — UENUM_TYPE Value;
102 Вызывает GetPropertyValueAsEnum(EnumPropertyHandle, Value)
103 Возвращает Value == ButtonValue
```

<a id="sym-184247"></a>

## FUVEditorSeamToolPropertiesDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 120 · function

```
TSharedRef<IDetailCustomization> FUVEditorSeamToolPropertiesDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FUVEditorSeamToolPropertiesDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает MakeShareable(new FUVEditorSeamToolPropertiesDetails)
```

<a id="sym-184248"></a>

## FUVEditorSeamToolPropertiesDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 126 · function

```
void FUVEditorSeamToolPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 126–184

```
128 Объявляет — using namespace FUVEditorSeamToolPropertiesDetailsLocal;
130 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
131 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
132 Вызывает check(ObjectsBeingCustomized.Num() > 0)
133 Объявляет — UUVEditorSeamToolProperties* Properties = CastChecked<UUVEditorSeamToolProperties>(ObjectsBeingCustomized[0]);
135 Объявляет — const FName OptionsCategoryName = "Options";
136 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(OptionsCategoryName);
138 Объявляет — TSharedRef<IPropertyHandle> ModeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorSeamToolProperties, Mode), UUVEditorSeamToolProperties::StaticClass());
139 Вызывает ensure(ModeHandle->IsValidHandle())
140 Вызывает ModeHandle->MarkHiddenByCustomization()
143 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShared<FUICommandList>();
144 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
146 Объявляет — FName ToolBarStyle = "SeamTool.ModeToolbar";
147 Вызывает ToolbarBuilder.SetStyle(&FUVEditorStyle::Get(), ToolBarStyle)
148 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Visible)
150 Вызывает ToolbarBuilder.BeginSection("Tool Mode")
151 Вызывает ToolbarBuilder.BeginBlockGroup()
153 Вызывает FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum(Properties, ToolbarBuilder, ModeHandle, EUVEditorSeamMode::Cut, LOCTEXT("SeamToolSplitMode", "Split"), "UVEditor.SplitAction")
154 Вызывает FUVEditorSeamToolPropertiesDetailsLocal::AddToggleButtonForEnum(Properties, ToolbarBuilder, ModeHandle, EUVEditorSeamMode::Join, LOCTEXT("SeamToolSewMode", "Sew"), "UVEditor.SewAction")
156 Вызывает ToolbarBuilder.EndBlockGroup()
157 Вызывает ToolbarBuilder.EndSection()
159 Объявляет — FDetailWidgetRow& CustomRow = CategoryBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SeamToolModeLabel", "Mode")) ] .ValueContent() [ SNew(SBox) [ SNew(SSegmentedControl<EUVEditorSeamMode>) .Value(this, &FUVEditorSeamToolPropertiesDetails::GetCurrentMode, ModeHandle) .OnValueChanged(this, &FUVEditorSeamToolPropertiesDetails::OnCurrentModeChanged, ModeHandle) + SSegmentedControl<EUVEditorSeamMode>::Slot(EUVEditorSeamMode::Cut) .Text(LOCTEXT("SeamToolSplitMode", "Split")) .Icon(FUVEditorStyle::Get().GetBrush("UVEditor.SplitAction")) .ToolTip(LOCTEXT("SeamToolSplitMode", "Split")) + SSegmentedControl<EUVEditorSeamMode>::Slot(EUVEditorSeamMode::Join) .Text(LOCTEXT("SeamToolSewMode", "Sew")) .Icon(FUVEditorStyle::Get().GetBrush("UVEditor.SewAction")) .ToolTip(LOCTEXT("SeamToolSewMode", "Sew")) ] ];
```

<a id="sym-184249"></a>

## FUVEditorSeamToolPropertiesDetails::GetCurrentMode

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 187 · function

```
EUVEditorSeamMode FUVEditorSeamToolPropertiesDetails::GetCurrentMode(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 187–192

```
189 Объявляет — EUVEditorSeamMode ModeValue = EUVEditorSeamMode::Cut;
190 Вызывает FUVEditorSeamToolPropertiesDetailsLocal::GetPropertyValueAsEnum(PropertyHandle, ModeValue)
191 Возвращает ModeValue
```

<a id="sym-184250"></a>

## FUVEditorSeamToolPropertiesDetails::OnCurrentModeChanged

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVEditorSeamToolCustomizations.cpp, строка 194 · function

```
void FUVEditorSeamToolPropertiesDetails::OnCurrentModeChanged(EUVEditorSeamMode ModeValue,TSharedRef<IPropertyHandle> PropertyHandle)
```

Передаёт управление FUVEditorSeamToolPropertiesDetailsLocal::SetPropertyValueAsEnum с аргументами PropertyHandle, ModeValue. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает FUVEditorSeamToolPropertiesDetailsLocal::SetPropertyValueAsEnum(PropertyHandle, ModeValue)
```

<a id="sym-184251"></a>

## UVEditorTransformDetailsCustomizationLocal::CustomSortTransformToolCategories

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 32 · function

```
void UVEditorTransformDetailsCustomizationLocal::CustomSortTransformToolCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

AST · строки 32–37

```
34 Вызывает (*AllCategoryMap.Find(FName("Quick Translate")))->SetSortOrder(0)
35 Вызывает (*AllCategoryMap.Find(FName("Quick Rotate")))->SetSortOrder(1)
36 Вызывает (*AllCategoryMap.Find(FName("Quick Transform")))->SetSortOrder(2)
```

<a id="sym-184252"></a>

## UVEditorTransformDetailsCustomizationLocal::GetPropertyValueAsEnum

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 40 · function

```
FPropertyAccess::Result UVEditorTransformDetailsCustomizationLocal::GetPropertyValueAsEnum(const TSharedPtr<IPropertyHandle> Property,UENUM_TYPE & Value)
```

AST · строки 40–68

```
42 Объявляет — FPropertyAccess::Result Result;
43 Если (Property.IsValid())
45   Объявляет — uint8 ValueAsInt8;
46   Записывает в Result значение Property->GetValue(/*out*/ ValueAsInt8)
47   Если (Result == FPropertyAccess::Success)
49     Записывает в Value значение (UENUM_TYPE)ValueAsInt8
50     Возвращает FPropertyAccess::Success
52   Объявляет — uint16 ValueAsInt16;
53   Записывает в Result значение Property->GetValue(/*out*/ ValueAsInt16)
54   Если (Result == FPropertyAccess::Success)
56     Записывает в Value значение (UENUM_TYPE)ValueAsInt16
57     Возвращает FPropertyAccess::Success
59   Объявляет — uint32 ValueAsInt32;
60   Записывает в Result значение Property->GetValue(/*out*/ ValueAsInt32)
61   Если (Result == FPropertyAccess::Success)
63     Записывает в Value значение (UENUM_TYPE)ValueAsInt32
64     Возвращает FPropertyAccess::Success
67 Возвращает FPropertyAccess::Fail
```

<a id="sym-184253"></a>

## UVEditorTransformDetailsCustomizationLocal::SetPropertyValueAsEnum

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 71 · function

```
FPropertyAccess::Result UVEditorTransformDetailsCustomizationLocal::SetPropertyValueAsEnum(const TSharedPtr<IPropertyHandle> Property,const UENUM_TYPE & Value)
```

AST · строки 71–97

```
73 Объявляет — FPropertyAccess::Result Result;
75 Если (Property.IsValid())
77   Объявляет — uint32 ValueAsInt32 = (uint32)Value;
77   Операция — ;
78   Записывает в Result значение Property->SetValue(ValueAsInt32)
79   Если (Result == FPropertyAccess::Success)
81     Возвращает Result
83   Объявляет — uint16 ValueAsInt16 = (uint16)Value;
83   Операция — ;
84   Записывает в Result значение Property->SetValue(ValueAsInt16)
85   Если (Result == FPropertyAccess::Success)
87     Возвращает Result
89   Объявляет — uint8 ValueAsInt8 = (uint8)Value;
89   Операция — ;
90   Записывает в Result значение Property->SetValue(ValueAsInt8)
91   Если (Result == FPropertyAccess::Success)
93     Возвращает Result
96 Возвращает FPropertyAccess::Fail
```

<a id="sym-184254"></a>

## FUVEditorUVTransformToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 106 · function

```
TSharedRef<IDetailCustomization> FUVEditorUVTransformToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FUVEditorUVTransformToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает MakeShareable(new FUVEditorUVTransformToolDetails)
```

<a id="sym-184255"></a>

## FUVEditorUVTransformToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 112 · function

```
void FUVEditorUVTransformToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 112–124

```
114 Объявляет — using namespace UVEditorTransformDetailsCustomizationLocal;
116 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
117 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
118 Вызывает DetailBuilder.EditCategory("AdvancedTransform", LOCTEXT("AdvancedTransformCategoryName", "Advanced Transform"))
119 Вызывает check(ObjectsBeingCustomized.Num() > 0)
120 Вызывает BuildQuickTranslateMenu(DetailBuilder)
121 Вызывает BuildQuickRotateMenu(DetailBuilder)
123 Вызывает DetailBuilder.SortCategories(&CustomSortTransformToolCategories)
```

<a id="sym-184256"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 126 · function

```
void FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 126–238

```
128 Объявляет — const FName QuickTranslateCategoryName = "Quick Translate";
129 Объявляет — const FText QuickTranslateCategoryLocName = LOCTEXT("QuickTranslateCategoryName", "Quick Translate");
130 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(QuickTranslateCategoryName, QuickTranslateCategoryLocName);
132 Объявляет — TSharedPtr<IPropertyHandle> QuickTranslateOffsetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVTransformProperties, QuickTranslateOffset), UUVEditorUVTransformProperties::StaticClass());
133 Вызывает ensure(QuickTranslateOffsetHandle->IsValidHandle())
134 Вызывает QuickTranslateOffsetHandle->MarkHiddenByCustomization()
136 Объявляет — TSharedPtr<IPropertyHandle> QuickTranslateHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVTransformProperties, QuickTranslation), UUVEditorUVTransformProperties::StaticClass());
137 Вызывает ensure(QuickTranslateHandle->IsValidHandle())
138 Вызывает QuickTranslateHandle->MarkHiddenByCustomization()
140 Объявляет — auto ApplyTranslation = [this, QuickTranslateHandle, QuickTranslateOffsetHandle](FText TransactionDescription, const FVector2D& Direction) { GEditor->BeginTransaction(TransactionDescription); float TranslationValue; FVector2D TotalTranslationValue; QuickTranslateOffsetHandle->GetValue(TranslationValue); QuickTranslateHandle->GetValue(TotalTranslationValue); QuickTranslateHandle->SetValue(TotalTranslationValue + (Direction * TranslationValue) ); GEditor->EndTransaction(); return FReply::Handled(); };
152 Объявляет — FDetailWidgetRow& CustomRow = CategoryBuilder.AddCustomRow(FText::GetEmpty()) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(5.0f)) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveTopLeft", "TL")) .ToolTipText(LOCTEXT("QuickMoveTopLeftToolTip", "Applies the translation offset in the negative X axis and the positive Y axis")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionTopLeft", "Top Left Translation"), FVector2D(-1.0, 1.0)); }) ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveTop", "T")) .ToolTipText(LOCTEXT("QuickMoveTopToolTip", "Applies the translation offset in the positive Y axis.")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionTop", "Top Translation"), FVector2D(0.0, 1.0)); }) ] + SUniformGridPanel::Slot(2, 0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveTopRight", "TR")) .ToolTipText(LOCTEXT("QuickMoveTopRightToolTip", "Applies the translation offset in the positive X axis and the positive Y axis.")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionTopRight", "Top Right Translation"), FVector2D(1.0, 1.0)); }) ] + SUniformGridPanel::Slot(0, 1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveLeft", "L")) .ToolTipText(LOCTEXT("QuickMoveLeftToolTip", "Applies the translation offset in the negative X axis.")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionLeft", "Left Translation"), FVector2D(-1.0, 0.0)); }) ] + SUniformGridPanel::Slot(1, 1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SProperty, QuickTranslateOffsetHandle) .ShouldDisplayName(false) ] + SUniformGridPanel::Slot(2, 1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveRight", "R")) .ToolTipText(LOCTEXT("QuickMoveRightToolTip", "Applies the translation offset in the positive X axis.")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionRight", "Right Translation"), FVector2D(1.0, 0.0)); }) ] + SUniformGridPanel::Slot(0, 2) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveBottomLeft", "BL")) .ToolTipText(LOCTEXT("QuickMoveBottomLeftToolTip", "Applies the translation offset in the negative X axis and the negative Y axis")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionBottomLeft", "Bottom Left Translation"), FVector2D(-1.0, -1.0)); }) ] + SUniformGridPanel::Slot(1, 2) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveBottom", "B")) .ToolTipText(LOCTEXT("QuickMoveBottomToolTip", "Applies the translation offset in the negative Y axis.")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionBottom", "Bottom Translation"), FVector2D(0.0, -1.0)); }) ] + SUniformGridPanel::Slot(2, 2) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickMoveBottomRight", "BR")) .ToolTipText(LOCTEXT("QuickMoveBottomRightToolTip", "Applies the translation offset in the positive X axis and the negative Y axis.")) .OnClicked_Lambda([ApplyTranslation]() { return ApplyTranslation(LOCTEXT("TransactionBottomRight", "Bottom Right Translation"), FVector2D(1.0, -1.0)); }) ] ];
```

<a id="sym-184257"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50102

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 141 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50102(FText TransactionDescription, const FVector2D& Direction)
```

Лямбда AST · строки 141–150

```
140 Захват лямбды — [this, QuickTranslateHandle, QuickTranslateOffsetHandle]
142 Вызывает GEditor->BeginTransaction(TransactionDescription)
143 Объявляет — float TranslationValue;
144 Объявляет — FVector2D TotalTranslationValue;
145 Вызывает QuickTranslateOffsetHandle->GetValue(TranslationValue)
146 Вызывает QuickTranslateHandle->GetValue(TotalTranslationValue)
147 Вызывает QuickTranslateHandle->SetValue(TotalTranslationValue + (Direction * TranslationValue) )
148 Вызывает GEditor->EndTransaction()
149 Возвращает FReply::Handled()
```

<a id="sym-184258"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50202

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 163 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50202()
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [ApplyTranslation]
163 Возвращает ApplyTranslation(LOCTEXT("TransactionTopLeft", "Top Left Translation"), FVector2D(-1.0, 1.0))
```

<a id="sym-184259"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50302

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 172 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50302()
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [ApplyTranslation]
172 Возвращает ApplyTranslation(LOCTEXT("TransactionTop", "Top Translation"), FVector2D(0.0, 1.0))
```

<a id="sym-184260"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50402

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 181 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50402()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [ApplyTranslation]
181 Возвращает ApplyTranslation(LOCTEXT("TransactionTopRight", "Top Right Translation"), FVector2D(1.0, 1.0))
```

<a id="sym-184261"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50502

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 190 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50502()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [ApplyTranslation]
190 Возвращает ApplyTranslation(LOCTEXT("TransactionLeft", "Left Translation"), FVector2D(-1.0, 0.0))
```

<a id="sym-184262"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50602

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 206 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50602()
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [ApplyTranslation]
206 Возвращает ApplyTranslation(LOCTEXT("TransactionRight", "Right Translation"), FVector2D(1.0, 0.0))
```

<a id="sym-184263"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50702

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 215 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50702()
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [ApplyTranslation]
215 Возвращает ApplyTranslation(LOCTEXT("TransactionBottomLeft", "Bottom Left Translation"), FVector2D(-1.0, -1.0))
```

<a id="sym-184264"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50802

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 224 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50802()
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [ApplyTranslation]
224 Возвращает ApplyTranslation(LOCTEXT("TransactionBottom", "Bottom Translation"), FVector2D(0.0, -1.0))
```

<a id="sym-184265"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50902

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 233 · function

```
FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu::__anon7b3103b50902()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [ApplyTranslation]
233 Возвращает ApplyTranslation(LOCTEXT("TransactionBottomRight", "Bottom Right Translation"), FVector2D(1.0, -1.0))
```

<a id="sym-184266"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 241 · function

```
void FUVEditorUVTransformToolDetails::BuildQuickRotateMenu(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 241–356

```
243 Объявляет — const FName QuickRotateCategoryName = "Quick Rotate";
244 Объявляет — const FText QuickRotateCategoryLocName = LOCTEXT("QuickRotateCategoryName", "Quick Rotate");
245 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(QuickRotateCategoryName, QuickRotateCategoryLocName);
247 Объявляет — TSharedPtr<IPropertyHandle> QuickRotationOffsetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVTransformProperties, QuickRotationOffset), UUVEditorUVTransformProperties::StaticClass());
248 Вызывает ensure(QuickRotationOffsetHandle->IsValidHandle())
249 Вызывает QuickRotationOffsetHandle->MarkHiddenByCustomization()
251 Объявляет — TSharedPtr<IPropertyHandle> QuickRotationHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVTransformProperties, QuickRotation), UUVEditorUVTransformProperties::StaticClass());
252 Вызывает ensure(QuickRotationHandle->IsValidHandle())
253 Вызывает QuickRotationHandle->MarkHiddenByCustomization()
255 Объявляет — auto ApplyRotation = [this, QuickRotationHandle](const float& RotationOffset) { float TotalRotationValue; QuickRotationHandle->GetValue(TotalRotationValue); QuickRotationHandle->SetValue(TotalRotationValue + RotationOffset); return FReply::Handled(); };
263 Объявляет — FDetailWidgetRow& CustomRow = CategoryBuilder.AddCustomRow(FText::GetEmpty()) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(5.0f)) + SUniformGridPanel::Slot(2, 0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateClockwise", "CW")) .ToolTipText(LOCTEXT("QuickRotateClockwiseToolTip", "Applies the rotation in a clockwise orientation")) .OnClicked_Lambda([this, QuickRotationOffsetHandle, ApplyRotation]() { float RotationValue; QuickRotationOffsetHandle->GetValue(RotationValue); return ApplyRotation(RotationValue); }) ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SProperty, QuickRotationOffsetHandle) .ShouldDisplayName(false) ] + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateCounterclockwise", "CCW")) .ToolTipText(LOCTEXT("QuickRotateCounterclockwiseToolTip", "Applies the rotation in a counter clockwise orientation")) .OnClicked_Lambda([this, QuickRotationOffsetHandle, ApplyRotation]() { float RotationValue; QuickRotationOffsetHandle->GetValue(RotationValue); return ApplyRotation(-RotationValue); }) ] + SUniformGridPanel::Slot(2, 1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateClockwise10Deg", "10°")) .ToolTipText(LOCTEXT("QuickRotateClockwise10DegToolTip", "Applies a 10 degree clockwise orientation")) .OnClicked_Lambda([this, ApplyRotation]() { return ApplyRotation(10.0); }) ] + SUniformGridPanel::Slot(0, 1) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateCounterclockwise10Deg", "-10°")) .ToolTipText(LOCTEXT("QuickRotateCounterclockwise10DegToolTip", "Applies a 10 degree counter clockwise orientation")) .OnClicked_Lambda([this, ApplyRotation]() { return ApplyRotation(-10.0); }) ] + SUniformGridPanel::Slot(2, 2) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateClockwise45Deg", "45°")) .ToolTipText(LOCTEXT("QuickRotateClockwise45DegToolTip", "Applies a 45 degree clockwise orientation")) .OnClicked_Lambda([this, ApplyRotation]() { return ApplyRotation(45.0); }) ] + SUniformGridPanel::Slot(0, 2) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateCounterclockwise45Deg", "-45°")) .ToolTipText(LOCTEXT("QuickRotateCounterclockwise45DegToolTip", "Applies a 45 degree counter clockwise orientation")) .OnClicked_Lambda([this, ApplyRotation]() { return ApplyRotation(-45.0); }) ] + SUniformGridPanel::Slot(2, 3) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateClockwise90Deg", "90°")) .ToolTipText(LOCTEXT("QuickRotateClockwise90DegToolTip", "Applies a 90 degree clockwise orientation")) .OnClicked_Lambda([this, ApplyRotation]() { return ApplyRotation(90.0); }) ] + SUniformGridPanel::Slot(0, 3) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("QuickRotateCounterclockwise90Deg", "-90°")) .ToolTipText(LOCTEXT("QuickRotateCounterclockwise90DegToolTip", "Applies a 90 degree counter clockwise orientation")) .OnClicked_Lambda([this, ApplyRotation]() { return ApplyRotation(-90.0); }) ] ];
```

<a id="sym-184267"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50a02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 256 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50a02(const float& RotationOffset)
```

Лямбда AST · строки 256–261

```
255 Захват лямбды — [this, QuickRotationHandle]
257 Объявляет — float TotalRotationValue;
258 Вызывает QuickRotationHandle->GetValue(TotalRotationValue)
259 Вызывает QuickRotationHandle->SetValue(TotalRotationValue + RotationOffset)
260 Возвращает FReply::Handled()
```

<a id="sym-184268"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50b02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 274 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50b02()
```

Лямбда AST · строки 274–278

```
274 Захват лямбды — [this, QuickRotationOffsetHandle, ApplyRotation]
275 Объявляет — float RotationValue;
276 Вызывает QuickRotationOffsetHandle->GetValue(RotationValue)
277 Возвращает ApplyRotation(RotationValue)
```

<a id="sym-184269"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50c02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 294 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50c02()
```

Лямбда AST · строки 294–298

```
294 Захват лямбды — [this, QuickRotationOffsetHandle, ApplyRotation]
295 Объявляет — float RotationValue;
296 Вызывает QuickRotationOffsetHandle->GetValue(RotationValue)
297 Возвращает ApplyRotation(-RotationValue)
```

<a id="sym-184270"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50d02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 308 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50d02()
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [this, ApplyRotation]
308 Возвращает ApplyRotation(10.0)
```

<a id="sym-184271"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50e02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 317 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50e02()
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this, ApplyRotation]
317 Возвращает ApplyRotation(-10.0)
```

<a id="sym-184272"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50f02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 326 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b50f02()
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — [this, ApplyRotation]
326 Возвращает ApplyRotation(45.0)
```

<a id="sym-184273"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b51002

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 335 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b51002()
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [this, ApplyRotation]
335 Возвращает ApplyRotation(-45.0)
```

<a id="sym-184274"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b51102

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 344 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b51102()
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [this, ApplyRotation]
344 Возвращает ApplyRotation(90.0)
```

<a id="sym-184275"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b51202

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 353 · function

```
FUVEditorUVTransformToolDetails::BuildQuickRotateMenu::__anon7b3103b51202()
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this, ApplyRotation]
353 Возвращает ApplyRotation(-90.0)
```

<a id="sym-184276"></a>

## FUVEditorUVQuickTransformToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 363 · function

```
TSharedRef<IDetailCustomization> FUVEditorUVQuickTransformToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FUVEditorUVTransformToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает MakeShareable(new FUVEditorUVTransformToolDetails)
```

<a id="sym-184277"></a>

## FUVEditorUVQuickTransformToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 369 · function

```
void FUVEditorUVQuickTransformToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 369–383

```
371 Объявляет — using namespace UVEditorTransformDetailsCustomizationLocal;
373 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
374 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
375 Вызывает check(ObjectsBeingCustomized.Num() > 0)
377 Вызывает DetailBuilder.HideCategory("Advanced Transform")
379 Вызывает BuildQuickTranslateMenu(DetailBuilder)
380 Вызывает BuildQuickRotateMenu(DetailBuilder)
382 Вызывает DetailBuilder.SortCategories(&CustomSortTransformToolCategories)
```

<a id="sym-184278"></a>

## FUVEditorUVDistributeToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 390 · function

```
TSharedRef<IDetailCustomization> FUVEditorUVDistributeToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FUVEditorUVDistributeToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает MakeShareable(new FUVEditorUVDistributeToolDetails)
```

<a id="sym-184279"></a>

## FUVEditorUVDistributeToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 396 · function

```
void FUVEditorUVDistributeToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 396–404

```
398 Объявляет — using namespace UVEditorTransformDetailsCustomizationLocal;
400 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
401 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
402 Вызывает check(ObjectsBeingCustomized.Num() > 0)
403 Вызывает BuildDistributeModeButtons(DetailBuilder)
```

<a id="sym-184280"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 406 · function

```
void FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 406–672

```
408 Объявляет — using namespace UVEditorTransformDetailsCustomizationLocal;
410 Объявляет — const FName DistributeCategoryName = "Distribute";
411 Объявляет — const FText DistributeCategoryLocName = LOCTEXT("DistributeCategoryName", "Distribute");
412 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(DistributeCategoryName, DistributeCategoryLocName);
414 Записывает в DistributeModeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVDistributeProperties, DistributeMode), UUVEditorUVDistributeProperties::StaticClass())
415 Вызывает ensure(DistributeModeHandle->IsValidHandle())
416 Вызывает DistributeModeHandle->MarkHiddenByCustomization()
418 Объявляет — TSharedPtr<IPropertyHandle> GroupingHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVDistributeProperties, Grouping), UUVEditorUVDistributeProperties::StaticClass());
419 Вызывает ensure(GroupingHandle->IsValidHandle())
421 Записывает в EnableManualDistancesHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVDistributeProperties, bEnableManualDistances), UUVEditorUVDistributeProperties::StaticClass())
422 Вызывает ensure(EnableManualDistancesHandle->IsValidHandle())
424 Записывает в OrigManualExtentHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVDistributeProperties, ManualExtent), UUVEditorUVDistributeProperties::StaticClass())
425 Вызывает ensure(OrigManualExtentHandle->IsValidHandle())
427 Записывает в OrigManualSpacingHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVDistributeProperties, ManualSpacing), UUVEditorUVDistributeProperties::StaticClass())
428 Вызывает ensure(OrigManualSpacingHandle->IsValidHandle())
431 Объявляет — auto BuildButton = [this](const FName& Icon, const FText& Tooltip, TFunction<FReply()> OnClickCallback) { TSharedRef<SLayeredImage> IconWidget = SNew(SLayeredImage) .Visibility(EVisibility::HitTestInvisible) .Image(FUVEditorStyle::Get().GetBrush(Icon)); TSharedRef<SWidget> ButtonContent = SNullWidget::NullWidget; ButtonContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(0) .VAlign(VAlign_Center) [ SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .FillHeight(1) .Padding(0) .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] ]; TSharedRef<SWidget> Button = SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ContentPadding(FMargin(0, 5.0)) .ContentScale(FVector2D(1, 1)) .ToolTipText(Tooltip) .OnClicked_Lambda(OnClickCallback) [ ButtonContent ]; return Button; };
472 Объявляет — FDetailWidgetRow& CustomRow = CategoryBuilder.AddCustomRow(FText::GetEmpty()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) .SlotPadding(FMargin(5.0f)) .EvenRowDistribution(true) + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeSpaceVertically", LOCTEXT("DistributeVerticalSpaceToolTip", "Distributes objects so that vertical space between them is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::VerticalSpace); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeSpaceHorizontally", LOCTEXT("DistributeHorizontalSpaceToolTip", "Distributes objects so that horizontal space between them is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::HorizontalSpace); return FReply::Handled(); } ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) .SlotPadding(FMargin(5.0f)) .EvenRowDistribution(true) + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeTopEdges", LOCTEXT("DistributeTopEdgesToolTip", "Distributes objects so that distance between top edges is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::TopEdges); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeBottomEdges", LOCTEXT("DistributeBottomEdgesToolTip", "Distributes objects so that distance between bottom edges is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::BottomEdges); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeLeftEdges", LOCTEXT("DistributeLeftEdgesToolTip", "Distributes objects so that distance between left edges is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::LeftEdges); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeRightEdges", LOCTEXT("DistributeRightEdgesToolTip", "Distributes objects so that distance between right edges is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::RightEdges); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeCentersHorizontally", LOCTEXT("DistributeCenterHorizontalToolTip", "Distributes objects so that distance between horizontal centers is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::CentersHorizontally); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeCentersVertically", LOCTEXT("DistributeCenterVerticalToolTip", "Distributes objects so that distance between vertical centers is equal."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::CentersVertically); return FReply::Handled(); } ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) .SlotPadding(FMargin(5.0f)) .EvenRowDistribution(true) + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.DistributeRemoveOverlap", LOCTEXT("DistributeMinimalOverlapToolTip", "Distributes objects so that overlap is removed, moving objects minimally as possible."), [this]() { SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::MinimallyRemoveOverlap); return FReply::Handled(); } ) ] ] ];
616 Объявляет — static FText RestrictReason = LOCTEXT("GroupingRestrictionText", "Not supported in Distribute Tool.");
617 Объявляет — TSharedPtr<FPropertyRestriction> GroupingEnumRestriction = MakeShareable(new FPropertyRestriction(RestrictReason));
618 Вызывает GroupingHandle->AddRestriction(GroupingEnumRestriction.ToSharedRef())
619 Вызывает GroupingEnumRestriction->AddHiddenValue("EnclosingBoundingBox")
621 Вызывает CategoryBuilder.AddProperty(GroupingHandle)
623 Вызывает CategoryBuilder.AddProperty(EnableManualDistancesHandle)
624 Объявляет — IDetailPropertyRow& ManualSpacingRow = CategoryBuilder.AddProperty(OrigManualSpacingHandle);
625 Объявляет — IDetailPropertyRow& ManualExtentRow = CategoryBuilder.AddProperty(OrigManualExtentHandle);
627 Вызывает ManualSpacingRow.Visibility(TAttribute<EVisibility>::CreateLambda([this]() { bool bManualDistance; EnableManualDistancesHandle->GetValue(bManualDistance); EUVEditorDistributeMode DistributeMode; GetPropertyValueAsEnum(DistributeModeHandle, DistributeMode); EVisibility Visibility; if (bManualDistance) { if (DistributeMode == EUVEditorDistributeMode::VerticalSpace || DistributeMode == EUVEditorDistributeMode::HorizontalSpace || DistributeMode == EUVEditorDistributeMode::MinimallyRemoveOverlap) { return EVisibility::Visible; } } return EVisibility::Collapsed; }))
649 Вызывает ManualExtentRow.Visibility(TAttribute<EVisibility>::CreateLambda([this]() { bool bManualDistance; EnableManualDistancesHandle->GetValue(bManualDistance); EUVEditorDistributeMode DistributeMode; GetPropertyValueAsEnum(DistributeModeHandle, DistributeMode); if (bManualDistance) { if (DistributeMode == EUVEditorDistributeMode::TopEdges || DistributeMode == EUVEditorDistributeMode::BottomEdges || DistributeMode == EUVEditorDistributeMode::LeftEdges || DistributeMode == EUVEditorDistributeMode::RightEdges || DistributeMode == EUVEditorDistributeMode::CentersHorizontally || DistributeMode == EUVEditorDistributeMode::CentersVertically) { return EVisibility::Visible; } } return EVisibility::Collapsed; }))
```

<a id="sym-184281"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51302

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 432 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51302(const FName& Icon, const FText& Tooltip, TFunction<FReply()> OnClickCallback)
```

Лямбда AST · строки 432–470

```
431 Захват лямбды — [this]
434 Объявляет — TSharedRef<SLayeredImage> IconWidget = SNew(SLayeredImage) .Visibility(EVisibility::HitTestInvisible) .Image(FUVEditorStyle::Get().GetBrush(Icon));
439 Объявляет — TSharedRef<SWidget> ButtonContent = SNullWidget::NullWidget;
441 Записывает в ButtonContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(0) .VAlign(VAlign_Center) [ SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .FillHeight(1) .Padding(0) .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] ]
460 Объявляет — TSharedRef<SWidget> Button = SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ContentPadding(FMargin(0, 5.0)) .ContentScale(FVector2D(1, 1)) .ToolTipText(Tooltip) .OnClicked_Lambda(OnClickCallback) [ ButtonContent ];
469 Возвращает Button
```

<a id="sym-184282"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51402

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 488 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51402()
```

Лямбда AST · строки 488–491

```
487 Захват лямбды — [this]
489 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::VerticalSpace)
490 Возвращает FReply::Handled()
```

<a id="sym-184283"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51502

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 501 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51502()
```

Лямбда AST · строки 501–504

```
500 Захват лямбды — [this]
502 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::HorizontalSpace)
503 Возвращает FReply::Handled()
```

<a id="sym-184284"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51602

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 521 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51602()
```

Лямбда AST · строки 521–524

```
520 Захват лямбды — [this]
522 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::TopEdges)
523 Возвращает FReply::Handled()
```

<a id="sym-184285"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51702

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 534 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51702()
```

Лямбда AST · строки 534–537

```
533 Захват лямбды — [this]
535 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::BottomEdges)
536 Возвращает FReply::Handled()
```

<a id="sym-184286"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51802

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 547 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51802()
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — [this]
548 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::LeftEdges)
549 Возвращает FReply::Handled()
```

<a id="sym-184287"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51902

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 560 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51902()
```

Лямбда AST · строки 560–563

```
559 Захват лямбды — [this]
561 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::RightEdges)
562 Возвращает FReply::Handled()
```

<a id="sym-184288"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51a02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 573 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51a02()
```

Лямбда AST · строки 573–576

```
572 Захват лямбды — [this]
574 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::CentersHorizontally)
575 Возвращает FReply::Handled()
```

<a id="sym-184289"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51b02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 586 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51b02()
```

Лямбда AST · строки 586–589

```
585 Захват лямбды — [this]
587 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::CentersVertically)
588 Возвращает FReply::Handled()
```

<a id="sym-184290"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51c02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 606 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51c02()
```

Лямбда AST · строки 606–609

```
605 Захват лямбды — [this]
607 Вызывает SetPropertyValueAsEnum(DistributeModeHandle, EUVEditorDistributeMode::MinimallyRemoveOverlap)
608 Возвращает FReply::Handled()
```

<a id="sym-184291"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51d02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 628 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51d02()
```

Лямбда AST · строки 628–647

```
627 Захват лямбды — [this]
629 Объявляет — bool bManualDistance;
630 Вызывает EnableManualDistancesHandle->GetValue(bManualDistance)
632 Объявляет — EUVEditorDistributeMode DistributeMode;
633 Вызывает GetPropertyValueAsEnum(DistributeModeHandle, DistributeMode)
635 Объявляет — EVisibility Visibility;
637 Если (bManualDistance)
639   Если (DistributeMode == EUVEditorDistributeMode::VerticalSpace || DistributeMode == EUVEditorDistributeMode::HorizontalSpace || DistributeMode == EUVEditorDistributeMode::MinimallyRemoveOverlap)
643     Возвращает EVisibility::Visible
646 Возвращает EVisibility::Collapsed
```

<a id="sym-184292"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51e02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 650 · function

```
FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons::__anon7b3103b51e02()
```

Лямбда AST · строки 650–670

```
649 Захват лямбды — [this]
651 Объявляет — bool bManualDistance;
652 Вызывает EnableManualDistancesHandle->GetValue(bManualDistance)
654 Объявляет — EUVEditorDistributeMode DistributeMode;
655 Вызывает GetPropertyValueAsEnum(DistributeModeHandle, DistributeMode)
657 Если (bManualDistance)
659   Если (DistributeMode == EUVEditorDistributeMode::TopEdges || DistributeMode == EUVEditorDistributeMode::BottomEdges || DistributeMode == EUVEditorDistributeMode::LeftEdges || DistributeMode == EUVEditorDistributeMode::RightEdges || DistributeMode == EUVEditorDistributeMode::CentersHorizontally || DistributeMode == EUVEditorDistributeMode::CentersVertically)
666     Возвращает EVisibility::Visible
669 Возвращает EVisibility::Collapsed
```

<a id="sym-184293"></a>

## FUVEditorUVAlignToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 678 · function

```
TSharedRef<IDetailCustomization> FUVEditorUVAlignToolDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FUVEditorUVAlignToolDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает MakeShareable(new FUVEditorUVAlignToolDetails)
```

<a id="sym-184294"></a>

## FUVEditorUVAlignToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 684 · function

```
void FUVEditorUVAlignToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 684–692

```
686 Объявляет — using namespace UVEditorTransformDetailsCustomizationLocal;
688 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
689 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
690 Вызывает check(ObjectsBeingCustomized.Num() > 0)
691 Вызывает BuildAlignModeButtons(DetailBuilder)
```

<a id="sym-184295"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 694 · function

```
void FUVEditorUVAlignToolDetails::BuildAlignModeButtons(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 694–858

```
696 Объявляет — using namespace UVEditorTransformDetailsCustomizationLocal;
698 Объявляет — const FName AlignCategoryName = "Align";
699 Объявляет — const FText AlignCategoryLocName = LOCTEXT("AlignCategoryName", "Align");
700 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(AlignCategoryName, AlignCategoryLocName);
702 Записывает в AlignDirectionHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVAlignProperties, AlignDirection), UUVEditorUVAlignProperties::StaticClass())
703 Вызывает ensure(AlignDirectionHandle->IsValidHandle())
704 Вызывает AlignDirectionHandle->MarkHiddenByCustomization()
706 Объявляет — TSharedPtr<IPropertyHandle> GroupingHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVAlignProperties, Grouping), UUVEditorUVAlignProperties::StaticClass());
707 Вызывает ensure(GroupingHandle->IsValidHandle())
709 Объявляет — TSharedPtr<IPropertyHandle> AlignAnchorHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVAlignProperties, AlignAnchor), UUVEditorUVAlignProperties::StaticClass());
710 Вызывает ensure(AlignAnchorHandle->IsValidHandle())
712 Объявляет — TSharedPtr<IPropertyHandle> ManualAnchorHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UUVEditorUVAlignProperties, ManualAnchor), UUVEditorUVAlignProperties::StaticClass());
713 Вызывает ensure(ManualAnchorHandle->IsValidHandle())
715 Объявляет — auto BuildButton = [this](const FName& Icon, const FText& Tooltip, TFunction<FReply()> OnClickCallback) { TSharedRef<SLayeredImage> IconWidget = SNew(SLayeredImage) .Visibility(EVisibility::HitTestInvisible) .Image(FUVEditorStyle::Get().GetBrush(Icon)); TSharedRef<SWidget> ButtonContent = SNullWidget::NullWidget; ButtonContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(0) .VAlign(VAlign_Center) [ SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .FillHeight(1) .Padding(0) .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] ]; TSharedRef<SWidget> Button = SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ContentPadding(FMargin(0, 5.0)) .ContentScale(FVector2D(1, 1)) .ToolTipText(Tooltip) .OnClicked_Lambda(OnClickCallback) [ ButtonContent ]; return Button; };
757 Объявляет — FDetailWidgetRow& CustomRow = CategoryBuilder.AddCustomRow(FText::GetEmpty()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) .SlotPadding(FMargin(5.0f)) .EvenRowDistribution(true) + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.AlignDirectionTopEdges", LOCTEXT("AlignTopEdgesToolTip", "Aligns the top edges of objects with the reference point."), [this]() { SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Top); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.AlignDirectionBottomEdges", LOCTEXT("AlignBottomEdgesToolTip", "Aligns the bottom edges of objects with the reference point."), [this]() { SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Bottom); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.AlignDirectionLeftEdges", LOCTEXT("AlignLeftEdgesToolTip", "Aligns the left edges of objects with the reference point."), [this]() { SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Left); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.AlignDirectionRightEdges", LOCTEXT("AlignRightEdgesToolTip", "Aligns the right edges of objects with the reference point."), [this]() { SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Right); return FReply::Handled(); } ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) .SlotPadding(FMargin(5.0f)) .EvenRowDistribution(true) + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.AlignDirectionCentersVertically", LOCTEXT("AlignCenterVerticalToolTip", "Aligns the vertical centerline of objects with the reference point."), [this]() { SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::CenterVertically); return FReply::Handled(); } ) ] + SUniformWrapPanel::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ BuildButton("UVEditor.AlignDirectionCentersHorizontally", LOCTEXT("AlignCenterHorizontalToolTip", "Aligns the horizontal centerline of objects with the reference point."), [this]() { SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::CenterHorizontally); return FReply::Handled(); } ) ] ] ];
855 Вызывает CategoryBuilder.AddProperty(AlignAnchorHandle)
856 Вызывает CategoryBuilder.AddProperty(ManualAnchorHandle)
857 Вызывает CategoryBuilder.AddProperty(GroupingHandle)
```

<a id="sym-184296"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b51f02

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 716 · function

```
FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b51f02(const FName& Icon, const FText& Tooltip, TFunction<FReply()> OnClickCallback)
```

Лямбда AST · строки 716–754

```
715 Захват лямбды — [this]
718 Объявляет — TSharedRef<SLayeredImage> IconWidget = SNew(SLayeredImage) .Visibility(EVisibility::HitTestInvisible) .Image(FUVEditorStyle::Get().GetBrush(Icon));
723 Объявляет — TSharedRef<SWidget> ButtonContent = SNullWidget::NullWidget;
725 Записывает в ButtonContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(0) .VAlign(VAlign_Center) [ SNew(SVerticalBox) // Icon image + SVerticalBox::Slot() .FillHeight(1) .Padding(0) .HAlign(HAlign_Center) // Center the icon horizontally, so that large labels don't stretch out the artwork [ IconWidget ] ]
744 Объявляет — TSharedRef<SWidget> Button = SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ContentPadding(FMargin(0, 5.0)) .ContentScale(FVector2D(1, 1)) .ToolTipText(Tooltip) .OnClicked_Lambda(OnClickCallback) [ ButtonContent ];
753 Возвращает Button
```

<a id="sym-184297"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52002

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 773 · function

```
FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52002()
```

Лямбда AST · строки 773–776

```
772 Захват лямбды — [this]
774 Вызывает SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Top)
775 Возвращает FReply::Handled()
```

<a id="sym-184298"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52102

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 786 · function

```
FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52102()
```

Лямбда AST · строки 786–789

```
785 Захват лямбды — [this]
787 Вызывает SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Bottom)
788 Возвращает FReply::Handled()
```

<a id="sym-184299"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52202

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 799 · function

```
FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52202()
```

Лямбда AST · строки 799–802

```
798 Захват лямбды — [this]
800 Вызывает SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Left)
801 Возвращает FReply::Handled()
```

<a id="sym-184300"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52302

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 812 · function

```
FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52302()
```

Лямбда AST · строки 812–815

```
811 Захват лямбды — [this]
813 Вызывает SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::Right)
814 Возвращает FReply::Handled()
```

<a id="sym-184301"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52402

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 832 · function

```
FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52402()
```

Лямбда AST · строки 832–835

```
831 Захват лямбды — [this]
833 Вызывает SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::CenterVertically)
834 Возвращает FReply::Handled()
```

<a id="sym-184302"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52502

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/DetailsCustomizations/UVTransformToolCustomizations.cpp, строка 845 · function

```
FUVEditorUVAlignToolDetails::BuildAlignModeButtons::__anon7b3103b52502()
```

Лямбда AST · строки 845–848

```
844 Захват лямбды — [this]
846 Вызывает SetPropertyValueAsEnum(AlignDirectionHandle, EUVEditorAlignDirection::CenterHorizontally)
847 Возвращает FReply::Handled()
```

<a id="sym-184303"></a>

## UUVEditorParameterizeMeshToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 27 · function

```
bool UUVEditorParameterizeMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 27–30

```
29 Возвращает Targets && Targets->Num() >= 1
```

<a id="sym-184304"></a>

## UUVEditorParameterizeMeshToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 32 · function

```
UInteractiveTool * UUVEditorParameterizeMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 32–38

```
34 Объявляет — UUVEditorParameterizeMeshTool* NewTool = NewObject<UUVEditorParameterizeMeshTool>(SceneState.ToolManager);
35 Вызывает NewTool->SetTargets(*Targets)
37 Возвращает NewTool
```

<a id="sym-184305"></a>

## UUVEditorParameterizeMeshTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 46 · function

```
void UUVEditorParameterizeMeshTool::Setup()
```

AST · строки 46–148

```
48 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorParameterizeMeshTool_Setup)
50 Записывает в ToolStartTimeAnalytics значение FDateTime::UtcNow()
52 Вызывает check(Targets.Num() >= 1)
54 Вызывает UInteractiveTool::Setup()
57 Записывает в Settings значение NewObject<UParameterizeMeshToolProperties>(this)
58 Вызывает Settings->RestoreProperties(this)
59 Вызывает AddToolPropertySource(Settings)
60 Вызывает Settings->WatchProperty(Settings->Method, [&](EParameterizeMeshUVMethod) { OnMethodTypeChanged(); })
62 Записывает в UVAtlasProperties значение NewObject<UParameterizeMeshToolUVAtlasProperties>(this)
63 Вызывает UVAtlasProperties->RestoreProperties(this)
64 Вызывает AddToolPropertySource(UVAtlasProperties)
65 Вызывает SetToolPropertySourceEnabled(UVAtlasProperties, true)
67 Записывает в XAtlasProperties значение NewObject<UParameterizeMeshToolXAtlasProperties>(this)
68 Вызывает XAtlasProperties->RestoreProperties(this)
69 Вызывает AddToolPropertySource(XAtlasProperties)
70 Вызывает SetToolPropertySourceEnabled(XAtlasProperties, true)
72 Записывает в PatchBuilderProperties значение NewObject<UParameterizeMeshToolPatchBuilderProperties>(this)
73 Вызывает PatchBuilderProperties->RestoreProperties(this)
74 Вызывает AddToolPropertySource(PatchBuilderProperties)
75 Вызывает SetToolPropertySourceEnabled(PatchBuilderProperties, true)
77 Если (Targets.Num() == 1)
79   Записывает в PolygroupLayerProperties значение NewObject<UPolygroupLayersProperties>(this)
80   Вызывает PolygroupLayerProperties->RestoreProperties(this, TEXT("UVEditorRecomputeUVsTool"))
81   Вызывает PolygroupLayerProperties->InitializeGroupLayers(Targets[0]->AppliedCanonical.Get())
82   Вызывает AddToolPropertySource(PolygroupLayerProperties)
83   Записывает в PatchBuilderProperties->bPolygroupsEnabled значение true
84   Записывает в UVAtlasProperties->bPolygroupsEnabled значение true
85   Вызывает SetToolPropertySourceEnabled(PolygroupLayerProperties, (Settings->Method == EParameterizeMeshUVMethod::PatchBuilder && PatchBuilderProperties->bUsePolygroups) || (Settings->Method == EParameterizeMeshUVMethod::UVAtlas && UVAtlasProperties->bUsePolygroups))
90 Иначе
92   Записывает в PatchBuilderProperties->bPolygroupsEnabled значение false
93   Записывает в UVAtlasProperties->bPolygroupsEnabled значение false
96 Записывает в PatchBuilderProperties->bUDIMsEnabled значение (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0)
97 Записывает в UVAtlasProperties->bUDIMsEnabled значение (FUVEditorUXSettings::CVarEnablePrototypeUDIMSupport.GetValueOnGameThread() > 0)
100 Вызывает Factories.SetNum(Targets.Num())
101 Цикл — for (int32 TargetIndex = 0; TargetIndex < Targets.Num(); ++TargetIndex)
103   Объявляет — TObjectPtr<UUVEditorToolMeshInput> Target = Targets[TargetIndex];
104   Записывает в Factories[TargetIndex] значение NewObject<UParameterizeMeshOperatorFactory>()
105   Записывает в Factories[TargetIndex]->TargetTransform значение Target->AppliedPreview->PreviewMesh->GetTransform()
106   Записывает в Factories[TargetIndex]->Settings значение Settings
107   Записывает в Factories[TargetIndex]->GetPolygroups значение [this]() -> TSharedPtr<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe> { if (Targets.Num() == 1) { if (PolygroupLayerProperties->HasSelectedPolygroup() == false) { return MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(Targets[0]->AppliedCanonical.Get()); } else { FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer; FDynamicMeshPolygroupAttribute* FoundAttrib = UE::Geometry::FindPolygroupLayerByName(*Targets[0]->AppliedCanonical, SelectedName); ensureMsgf(FoundAttrib, TEXT("Selected attribute not found! Falling back to Default group layer.")); return MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(Targets[0]->AppliedCanonical.Get(), FoundAttrib); } } else { return nullptr; } }
127   Записывает в Factories[TargetIndex]->UVAtlasProperties значение UVAtlasProperties
128   Записывает в Factories[TargetIndex]->XAtlasProperties значение XAtlasProperties
129   Записывает в Factories[TargetIndex]->PatchBuilderProperties значение PatchBuilderProperties
130   Записывает в Factories[TargetIndex]->OriginalMesh значение Target->AppliedCanonical
131   Записывает в Factories[TargetIndex]->GetSelectedUVChannel значение [Target]() { return Target->UVLayerIndex; }
133   Вызывает Target->AppliedPreview->ChangeOpFactory(Factories[TargetIndex])
134   Вызывает Target->AppliedPreview->OnMeshUpdated.AddWeakLambda(this, [Target](UMeshOpPreviewWithBackgroundCompute* Preview) { Target->UpdateUnwrapPreviewFromAppliedPreview(); })
138   Вызывает Target->AppliedPreview->InvalidateResult()
141 Вызывает SetToolDisplayName(LOCTEXT("ToolNameGlobal", "AutoUV"))
142 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool_Global", "Automatically partition the selected Mesh into UV islands, flatten, and pack into a single UV chart"), EToolMessageLevel::UserNotification)
147 Записывает в InputTargetAnalytics значение UVEditorAnalytics::CollectTargetAnalytics(Targets)
```

<a id="sym-184306"></a>

## UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090102

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 60 · function

```
UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090102(EParameterizeMeshUVMethod)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [&]
60 Вызывает OnMethodTypeChanged()
```

<a id="sym-184307"></a>

## UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090202

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 107 · function

```
TSharedPtr<UE::Geometry::FPolygroupSet,ESPMode::ThreadSafe> UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090202()
```

Лямбда AST · строки 107–126

```
107 Захват лямбды — [this]
108 Если (Targets.Num() == 1)
110   Если (PolygroupLayerProperties->HasSelectedPolygroup() == false)
112     Возвращает MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(Targets[0]->AppliedCanonical.Get())
114   Иначе
116     Объявляет — FName SelectedName = PolygroupLayerProperties->ActiveGroupLayer;
117     Объявляет — FDynamicMeshPolygroupAttribute* FoundAttrib = UE::Geometry::FindPolygroupLayerByName(*Targets[0]->AppliedCanonical, SelectedName);
118     Вызывает ensureMsgf(FoundAttrib, TEXT("Selected attribute not found! Falling back to Default group layer."))
119     Возвращает MakeShared<UE::Geometry::FPolygroupSet, ESPMode::ThreadSafe>(Targets[0]->AppliedCanonical.Get(), FoundAttrib)
122 Иначе
124   Возвращает nullptr
```

<a id="sym-184308"></a>

## UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090302

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 131 · function

```
UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090302()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [Target]
131 Возвращает Target->UVLayerIndex
```

<a id="sym-184309"></a>

## UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090402

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 134 · function

```
UUVEditorParameterizeMeshTool::Setup::__anonc6c2f3090402(UMeshOpPreviewWithBackgroundCompute* Preview)
```

Лямбда AST · строки 134–136

```
134 Захват лямбды — [Target]
135 Вызывает Target->UpdateUnwrapPreviewFromAppliedPreview()
```

<a id="sym-184310"></a>

## UUVEditorParameterizeMeshTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 150 · function

```
void UUVEditorParameterizeMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 150–164

```
152 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorParameterizeMeshTool_OnPropertyModified)
154 Вызывает SetToolPropertySourceEnabled(PolygroupLayerProperties, (Settings->Method == EParameterizeMeshUVMethod::PatchBuilder && PatchBuilderProperties->bUsePolygroups) || (Settings->Method == EParameterizeMeshUVMethod::UVAtlas && UVAtlasProperties->bUsePolygroups))
159 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
161   Вызывает Target->AppliedPreview->InvalidateResult()
```

<a id="sym-184311"></a>

## UUVEditorParameterizeMeshTool::OnMethodTypeChanged

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 167 · function

```
void UUVEditorParameterizeMeshTool::OnMethodTypeChanged()
```

AST · строки 167–179

```
169 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorParameterizeMeshTool_OnMethodTypeChanged)
171 Вызывает SetToolPropertySourceEnabled(UVAtlasProperties, Settings->Method == EParameterizeMeshUVMethod::UVAtlas)
172 Вызывает SetToolPropertySourceEnabled(XAtlasProperties, Settings->Method == EParameterizeMeshUVMethod::XAtlas)
173 Вызывает SetToolPropertySourceEnabled(PatchBuilderProperties, Settings->Method == EParameterizeMeshUVMethod::PatchBuilder)
175 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
177   Вызывает Target->AppliedPreview->InvalidateResult()
```

<a id="sym-184312"></a>

## UUVEditorParameterizeMeshTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 182 · function

```
void UUVEditorParameterizeMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 182–245

```
184 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVEditorParameterizeMeshTool_Shutdown)
186 Вызывает Settings->SaveProperties(this)
187 Вызывает UVAtlasProperties->SaveProperties(this)
188 Вызывает XAtlasProperties->SaveProperties(this)
189 Вызывает PatchBuilderProperties->SaveProperties(this)
191 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
193   Вызывает Target->AppliedPreview->OnMeshUpdated.RemoveAll(this)
196 Если (ShutdownType == EToolShutdownType::Accept)
198   Объявляет — UUVToolEmitChangeAPI* ChangeAPI = GetToolManager()->GetContextObjectStore()->FindContext<UUVToolEmitChangeAPI>();
199   Объявляет — const FText TransactionName(LOCTEXT("ParameterizeMeshTransactionName", "Auto UV Tool"));
200   Вызывает ChangeAPI->BeginUndoTransaction(TransactionName)
202   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
205     Объявляет — FDynamicMeshChangeTracker ChangeTracker(Target->UnwrapCanonical.Get());
206     Вызывает ChangeTracker.BeginChange()
208     Перебор — for (int32 Tid : Target->UnwrapCanonical->TriangleIndicesItr())
210       Вызывает ChangeTracker.SaveTriangle(Tid, true)
213     Вызывает Target->UpdateCanonicalFromPreviews()
215     Вызывает ChangeAPI->EmitToolIndependentUnwrapCanonicalChange(Target, ChangeTracker.EndChange(), LOCTEXT("ApplyParameterizeMeshTool", "Auto UV Tool"))
218   Вызывает ChangeAPI->EndUndoTransaction()
221   Вызывает RecordAnalytics()
223 Иначе
226   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
228     Вызывает Target->UpdatePreviewsFromCanonical()
232 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
234   Вызывает Target->AppliedPreview->ClearOpFactory()
235   Записывает в Target->AppliedPreview->OverrideMaterial значение nullptr
238 Цикл — for (int32 FactoryIndex = 0; FactoryIndex < Factories.Num(); ++FactoryIndex)
240   Записывает в Factories[FactoryIndex] значение nullptr
243 Записывает в Settings значение nullptr
244 Вызывает Targets.Empty()
```

<a id="sym-184313"></a>

## UUVEditorParameterizeMeshTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 247 · function

```
void UUVEditorParameterizeMeshTool::OnTick(float DeltaTime)
```

AST · строки 247–253

```
249 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
251   Вызывает Target->AppliedPreview->Tick(DeltaTime)
```

<a id="sym-184314"></a>

## UUVEditorParameterizeMeshTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 255 · function

```
bool UUVEditorParameterizeMeshTool::CanAccept() const
```

AST · строки 255–265

```
257 Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
259   Если (!Target->AppliedPreview->HaveValidResult())
261     Возвращает false
264 Возвращает true
```

<a id="sym-184315"></a>

## UUVEditorParameterizeMeshTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorParameterizeMeshTool.cpp, строка 267 · function

```
void UUVEditorParameterizeMeshTool::RecordAnalytics()
```

AST · строки 267–337

```
269 Объявляет — using namespace UVEditorAnalytics;
271 Если (!FEngineAnalytics::IsAvailable())
273   Завершает вызов без значения
276 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
277 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Timestamp"), FDateTime::UtcNow().ToString()))
280 Вызывает InputTargetAnalytics.AppendToAttributes(Attributes, "Input")
283 Объявляет — const FTargetAnalytics OutputTargetAnalytics = CollectTargetAnalytics(Targets);
284 Вызывает OutputTargetAnalytics.AppendToAttributes(Attributes, "Output")
287 Если (CanAccept())
289   Объявляет — TArray<double> PerAssetValidResultComputeTimes;
290   Перебор — for (const TObjectPtr<UUVEditorToolMeshInput>& Target : Targets)
293     Вызывает PerAssetValidResultComputeTimes.Add(Target->AppliedPreview->GetValidResultComputeTime())
295   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.PerAsset.ComputeTimeSeconds"), PerAssetValidResultComputeTimes))
297 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Stats.ToolActiveDuration"), (FDateTime::UtcNow() - ToolStartTimeAnalytics).ToString()))
300 Объявляет — const FString MethodName = StaticEnum<EParameterizeMeshUVMethod>()->GetNameStringByIndex(static_cast<int>(Settings->Method));
301 Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("Settings.Method"), MethodName))
302 Выбор ветви — switch (Settings->Method)
304   Ветка EParameterizeMeshUVMethod::PatchBuilder
305     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.InitialPatches"), *MethodName), PatchBuilderProperties->InitialPatches))
306     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.CurvatureAlignment"), *MethodName), PatchBuilderProperties->CurvatureAlignment))
307     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.MergingDistortionThreshold"), *MethodName), PatchBuilderProperties->MergingDistortionThreshold))
308     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.MergingAngleThreshold"), *MethodName), PatchBuilderProperties->MergingAngleThreshold))
309     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.SmoothingSteps"), *MethodName), PatchBuilderProperties->SmoothingSteps))
310     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.SmoothingAlpha"), *MethodName), PatchBuilderProperties->SmoothingAlpha))
311     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.Repack"), *MethodName), PatchBuilderProperties->bRepack))
312     Если (PatchBuilderProperties->bRepack)
314       Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.TextureResolution"), *MethodName), PatchBuilderProperties->TextureResolution))
316     Выходит из ближайшего цикла или switch — break;
317   Ветка EParameterizeMeshUVMethod::UVAtlas
318     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.IslandStretch"), *MethodName), UVAtlasProperties->IslandStretch))
319     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.NumIslands"), *MethodName), UVAtlasProperties->NumIslands))
320     Выходит из ближайшего цикла или switch — break;
321   Ветка EParameterizeMeshUVMethod::XAtlas
322     Вызывает Attributes.Add(FAnalyticsEventAttribute(FString::Printf(TEXT("Settings.%s.MaxIterations"), *MethodName), XAtlasProperties->MaxIterations))
323     Выходит из ближайшего цикла или switch — break;
324   Ветка default
325     Выходит из ближайшего цикла или switch — break;
328 Вызывает FEngineAnalytics::GetProvider().RecordEvent(UVEditorAnalyticsEventName(TEXT("AutoUVTool")), Attributes)
330 Если (false)
332   Перебор — for (const FAnalyticsEventAttribute& Attr : Attributes)
334     Вызывает UE_LOGF(LogGeometry, Log, "Debug %ls.%ls = %ls", *UVEditorAnalyticsEventName(TEXT("AutoUVTool")), *Attr.GetName(), *Attr.GetValue())
```

<a id="sym-184316"></a>

## FUVEditorToolsEditorOnlyModule::StartupModule

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorToolsEditorOnlyModule.cpp, строка 17 · function

```
void FUVEditorToolsEditorOnlyModule::StartupModule()
```

AST · строки 17–23

```
21 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FUVEditorToolsEditorOnlyModule::OnPostEngineInit)
```

<a id="sym-184317"></a>

## FUVEditorToolsEditorOnlyModule::ShutdownModule

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorToolsEditorOnlyModule.cpp, строка 25 · function

```
void FUVEditorToolsEditorOnlyModule::ShutdownModule()
```

AST · строки 25–46

```
31 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
34 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
35 Если (PropertyEditorModule)
37   Перебор — for (const FName& ClassName : ClassesToUnregisterOnShutdown)
39     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
41   Перебор — for (const FName& PropertyName : PropertiesToUnregisterOnShutdown)
43     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(PropertyName)
```

<a id="sym-184318"></a>

## FUVEditorToolsEditorOnlyModule::OnPostEngineInit

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Private/UVEditorToolsEditorOnlyModule.cpp, строка 48 · function

```
void FUVEditorToolsEditorOnlyModule::OnPostEngineInit()
```

AST · строки 48–78

```
52 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
55 Вызывает PropertyModule.RegisterCustomClassLayout(UUVEditorUVTransformProperties::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FUVEditorUVTransformToolDetails::MakeInstance))
57 Вызывает ClassesToUnregisterOnShutdown.Add(UUVEditorUVTransformProperties::StaticClass()->GetFName())
60 Вызывает PropertyModule.RegisterCustomClassLayout(UUVEditorUVQuickTransformProperties::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FUVEditorUVQuickTransformToolDetails::MakeInstance))
62 Вызывает ClassesToUnregisterOnShutdown.Add(UUVEditorUVQuickTransformProperties::StaticClass()->GetFName())
65 Вызывает PropertyModule.RegisterCustomClassLayout(UUVEditorUVAlignProperties::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FUVEditorUVAlignToolDetails::MakeInstance))
67 Вызывает ClassesToUnregisterOnShutdown.Add(UUVEditorUVAlignProperties::StaticClass()->GetFName())
70 Вызывает PropertyModule.RegisterCustomClassLayout(UUVEditorUVDistributeProperties::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FUVEditorUVDistributeToolDetails::MakeInstance))
72 Вызывает ClassesToUnregisterOnShutdown.Add(UUVEditorUVDistributeProperties::StaticClass()->GetFName())
75 Вызывает PropertyModule.RegisterCustomClassLayout(UUVEditorSeamToolProperties::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FUVEditorSeamToolPropertiesDetails::MakeInstance))
77 Вызывает ClassesToUnregisterOnShutdown.Add(UUVEditorSeamToolProperties::StaticClass()->GetFName())
```

<a id="sym-184319"></a>

## FUVEditorSeamToolPropertiesDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVEditorSeamToolCustomizations.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FUVEditorSeamToolPropertiesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0185.md#sym-184247)

<a id="sym-184320"></a>

## FUVEditorSeamToolPropertiesDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVEditorSeamToolCustomizations.h, строка 20 · prototype

```
void FUVEditorSeamToolPropertiesDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184248)

<a id="sym-184321"></a>

## FUVEditorSeamToolPropertiesDetails::GetCurrentMode

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVEditorSeamToolCustomizations.h, строка 22 · prototype

```
EUVEditorSeamMode FUVEditorSeamToolPropertiesDetails::GetCurrentMode(TSharedRef<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184249)

<a id="sym-184322"></a>

## FUVEditorSeamToolPropertiesDetails::OnCurrentModeChanged

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVEditorSeamToolCustomizations.h, строка 23 · prototype

```
void FUVEditorSeamToolPropertiesDetails::OnCurrentModeChanged(EUVEditorSeamMode Mode,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0185.md#sym-184250)

<a id="sym-184323"></a>

## FUVEditorUVTransformToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FUVEditorUVTransformToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0185.md#sym-184254)

<a id="sym-184324"></a>

## FUVEditorUVTransformToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 19 · prototype

```
void FUVEditorUVTransformToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184255)

<a id="sym-184325"></a>

## FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 22 · prototype

```
void FUVEditorUVTransformToolDetails::BuildQuickTranslateMenu(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184256)

<a id="sym-184326"></a>

## FUVEditorUVTransformToolDetails::BuildQuickRotateMenu

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 23 · prototype

```
void FUVEditorUVTransformToolDetails::BuildQuickRotateMenu(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184266)

<a id="sym-184327"></a>

## FUVEditorUVQuickTransformToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 30 · prototype

```
TSharedRef<IDetailCustomization> FUVEditorUVQuickTransformToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0185.md#sym-184276)

<a id="sym-184328"></a>

## FUVEditorUVQuickTransformToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 31 · prototype

```
void FUVEditorUVQuickTransformToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184277)

<a id="sym-184329"></a>

## FUVEditorUVDistributeToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 38 · prototype

```
TSharedRef<IDetailCustomization> FUVEditorUVDistributeToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0185.md#sym-184278)

<a id="sym-184330"></a>

## FUVEditorUVDistributeToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 39 · prototype

```
void FUVEditorUVDistributeToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184279)

<a id="sym-184331"></a>

## FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 49 · prototype

```
void FUVEditorUVDistributeToolDetails::BuildDistributeModeButtons(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184280)

<a id="sym-184332"></a>

## FUVEditorUVAlignToolDetails::MakeInstance

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 57 · prototype

```
TSharedRef<IDetailCustomization> FUVEditorUVAlignToolDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0185.md#sym-184293)

<a id="sym-184333"></a>

## FUVEditorUVAlignToolDetails::CustomizeDetails

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 58 · prototype

```
void FUVEditorUVAlignToolDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184294)

<a id="sym-184334"></a>

## FUVEditorUVAlignToolDetails::BuildAlignModeButtons

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/DetailsCustomizations/UVTransformToolCustomizations.h, строка 64 · prototype

```
void FUVEditorUVAlignToolDetails::BuildAlignModeButtons(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0185.md#sym-184295)

<a id="sym-184335"></a>

## UUVEditorParameterizeMeshToolBuilder::CanBuildTool

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 38 · prototype

```
UE_API bool UUVEditorParameterizeMeshToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184303)

<a id="sym-184336"></a>

## UUVEditorParameterizeMeshToolBuilder::BuildTool

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 39 · prototype

```
UE_API UInteractiveTool * UUVEditorParameterizeMeshToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184304)

<a id="sym-184337"></a>

## UUVEditorParameterizeMeshTool::SetTargets

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 60 · function

```
void UUVEditorParameterizeMeshTool::SetTargets(const TArray<TObjectPtr<UUVEditorToolMeshInput>> & TargetsIn)
```

Выполняет присваивание Targets из TargetsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в Targets значение TargetsIn
```

<a id="sym-184338"></a>

## UUVEditorParameterizeMeshTool::Setup

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 66 · prototype

```
UE_API void UUVEditorParameterizeMeshTool::Setup()
```

[Разбор связанной реализации](symbols-0185.md#sym-184305)

<a id="sym-184339"></a>

## UUVEditorParameterizeMeshTool::Shutdown

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 67 · prototype

```
UE_API void UUVEditorParameterizeMeshTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0185.md#sym-184312)

<a id="sym-184340"></a>

## UUVEditorParameterizeMeshTool::OnTick

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 69 · prototype

```
UE_API void UUVEditorParameterizeMeshTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0185.md#sym-184313)

<a id="sym-184341"></a>

## UUVEditorParameterizeMeshTool::HasCancel

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 71 · function

```
bool UUVEditorParameterizeMeshTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-184342"></a>

## UUVEditorParameterizeMeshTool::HasAccept

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 72 · function

```
bool UUVEditorParameterizeMeshTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-184343"></a>

## UUVEditorParameterizeMeshTool::CanAccept

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 73 · prototype

```
UE_API bool UUVEditorParameterizeMeshTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184314)

<a id="sym-184344"></a>

## UUVEditorParameterizeMeshTool::OnPropertyModified

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 75 · prototype

```
UE_API void UUVEditorParameterizeMeshTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0185.md#sym-184310)

<a id="sym-184345"></a>

## UUVEditorParameterizeMeshTool::OnMethodTypeChanged

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 99 · prototype

```
UE_API void UUVEditorParameterizeMeshTool::OnMethodTypeChanged()
```

[Разбор связанной реализации](symbols-0185.md#sym-184311)

<a id="sym-184346"></a>

## UUVEditorParameterizeMeshTool::RecordAnalytics

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorParameterizeMeshTool.h, строка 107 · prototype

```
UE_API void UUVEditorParameterizeMeshTool::RecordAnalytics()
```

[Разбор связанной реализации](symbols-0185.md#sym-184315)

<a id="sym-184347"></a>

## FUVEditorToolsEditorOnlyModule::StartupModule

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorToolsEditorOnlyModule.h, строка 13 · prototype

```
void FUVEditorToolsEditorOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0185.md#sym-184316)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-184348"></a>

## FUVEditorToolsEditorOnlyModule::ShutdownModule

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorToolsEditorOnlyModule.h, строка 14 · prototype

```
void FUVEditorToolsEditorOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0185.md#sym-184317)

<a id="sym-184349"></a>

## FUVEditorToolsEditorOnlyModule::OnPostEngineInit

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/Public/UVEditorToolsEditorOnlyModule.h, строка 16 · prototype

```
void FUVEditorToolsEditorOnlyModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0185.md#sym-184318)

<a id="sym-184350"></a>

## IWaveformEditorDetailsProvider::GetHandlesForUObjectProperties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/IWaveformEditorDetailsProvider.h, строка 13 · prototype

```
void IWaveformEditorDetailsProvider::GetHandlesForUObjectProperties(const TObjectPtr<UObject> InUObject,TArray<TSharedRef<IPropertyHandle>> & OutPropertyHandles)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-184351"></a>

## UResaveSoundWaveLoudnessCommandlet::UResaveSoundWaveLoudnessCommandlet

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.cpp, строка 14 · function

```
UResaveSoundWaveLoudnessCommandlet::UResaveSoundWaveLoudnessCommandlet()
```

AST · строки 14–22

```
17 Записывает в HelpDescription значение TEXT("Migrates legacy SoundWave assets by computing missing loudness metadata (LUFS and SamplePeakDB).")
18 Записывает в HelpUsage значение TEXT("UnrealEditor.exe Project.uproject -run=ResaveSoundWaveLoudness [-PACKAGEFOLDER=/Game/Audio] [-AutoCheckOut] [-AutoCheckIn]")
21 Записывает в bOnlySaveDirtyPackages значение true
```

<a id="sym-184352"></a>

## UResaveSoundWaveLoudnessCommandlet::Main

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.cpp, строка 24 · function

```
int32 UResaveSoundWaveLoudnessCommandlet::Main(const FString & Params)
```

AST · строки 24–39

```
27 Объявляет — const int32 Result = Super::Main(Params);
30 Вызывает UE_LOGF(LogWaveformEditor, Display, "")
31 Вызывает UE_LOGF(LogWaveformEditor, Display, "=== SoundWave Loudness Migration Summary ===")
32 Вызывает UE_LOGF(LogWaveformEditor, Display, "  Migrated : %d (loudness computed and package resaved)", NumMigrated)
33 Вызывает UE_LOGF(LogWaveformEditor, Display, "  Skipped  : %d (already had loudness data)", NumSkipped)
34 Вызывает UE_LOGF(LogWaveformEditor, Display, "  Failed   : %d (could not read raw PCM data)", NumFailed)
35 Вызывает UE_LOGF(LogWaveformEditor, Display, "  Total    : %d", NumMigrated + NumSkipped + NumFailed)
36 Вызывает UE_LOGF(LogWaveformEditor, Display, "=============================================")
38 Возвращает Result
```

<a id="sym-184353"></a>

## UResaveSoundWaveLoudnessCommandlet::ShouldSkipPackage

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.cpp, строка 41 · function

```
bool UResaveSoundWaveLoudnessCommandlet::ShouldSkipPackage(const FString & Filename)
```

AST · строки 41–70

```
43 Если (Super::ShouldSkipPackage(Filename))
45   Возвращает true
48 Объявляет — FString PackageName;
49 Если (!FPackageName::TryConvertFilenameToLongPackageName(Filename, PackageName))
51   Возвращает true
54 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
56 Объявляет — TArray<FAssetData> Assets;
57 Вызывает AssetRegistry.GetAssetsByPackageName(FName(*PackageName), Assets, true)
59 Перебор — for (const FAssetData& Asset : Assets)
61   Если (Asset.IsInstanceOf(USoundWave::StaticClass()) && !Asset.IsInstanceOf(USoundWaveProcedural::StaticClass()) && !Asset.IsInstanceOf(USoundSourceBus::StaticClass()))
65     Возвращает false
69 Возвращает true
```

<a id="sym-184354"></a>

## UResaveSoundWaveLoudnessCommandlet::PerformAdditionalOperations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.cpp, строка 72 · function

```
void UResaveSoundWaveLoudnessCommandlet::PerformAdditionalOperations(UObject * Object,bool & bSavePackage)
```

AST · строки 72–105

```
74 Вызывает Super::PerformAdditionalOperations(Object, bSavePackage)
76 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(Object);
78 Если (!SoundWave)
80   Завершает вызов без значения
84 Вызывает check(!SoundWave->IsA<USoundWaveProcedural>() && !SoundWave->IsA<USoundSourceBus>())
87 Если (SoundWave->LUFS != 0.f || SoundWave->SamplePeakDB != 0.f)
89   Операция — NumSkipped++
90   Завершает вызов без значения
94 Если (!WaveformAnalysis::AnalyzeSoundWaveLoudness(SoundWave))
96   Вызывает UE_LOGF(LogWaveformEditor, Warning, "  FAILED: '%ls' - could not analyze raw PCM data", *SoundWave->GetPathName())
97   Операция — NumFailed++
98   Завершает вызов без значения
101 Записывает в bSavePackage значение true
103 Вызывает UE_LOGF(LogWaveformEditor, Display, "  Migrated: '%ls' (LUFS=%.1f, PeakDB=%.1f)", *SoundWave->GetPathName(), SoundWave->LUFS, SoundWave->SamplePeakDB)
104 Операция — NumMigrated++
```

<a id="sym-184355"></a>

## UResaveSoundWaveLoudnessCommandlet::UResaveSoundWaveLoudnessCommandlet

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.h, строка 31 · prototype

```
UResaveSoundWaveLoudnessCommandlet::UResaveSoundWaveLoudnessCommandlet()
```

[Разбор связанной реализации](symbols-0185.md#sym-184351)

<a id="sym-184356"></a>

## UResaveSoundWaveLoudnessCommandlet::Main

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.h, строка 34 · prototype

```
int32 UResaveSoundWaveLoudnessCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0185.md#sym-184352)

Комментарий исходника

```
UCommandlet interface
```

<a id="sym-184357"></a>

## UResaveSoundWaveLoudnessCommandlet::ShouldSkipPackage

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.h, строка 38 · prototype

```
bool UResaveSoundWaveLoudnessCommandlet::ShouldSkipPackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-0185.md#sym-184353)

Комментарий исходника

```
UResavePackagesCommandlet interface
```

<a id="sym-184358"></a>

## UResaveSoundWaveLoudnessCommandlet::PerformAdditionalOperations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/ResaveSoundWaveLoudnessCommandlet.h, строка 39 · prototype

```
void UResaveSoundWaveLoudnessCommandlet::PerformAdditionalOperations(UObject * Object,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-0185.md#sym-184354)

<a id="sym-184359"></a>

## FTransformedWaveformViewFactory::Get

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 15 · function

```
FTransformedWaveformViewFactory & FTransformedWaveformViewFactory::Get()
```

Границы Ctags · строки 15–19

```
17 Вызывает check(Instance)
18 Возвращает *Instance
```

<a id="sym-184360"></a>

## FTransformedWaveformViewFactory::Create

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 21 · function

```
void FTransformedWaveformViewFactory::Create()
```

AST · строки 21–27

```
23 Если (Instance == nullptr)
25   Записывает в Instance значение MakeUnique<FTransformedWaveformViewFactory>()
```

<a id="sym-184361"></a>

## FTransformedWaveformViewFactory::GetTransformedView

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 29 · function

```
FTransformedWaveformView FTransformedWaveformViewFactory::GetTransformedView(TObjectPtr<USoundWave> SoundWaveToView,TSharedRef<FSparseSampledSequenceTransportCoordinator> TransportCoordinator,FNotifyHook * OwnerNotifyHook,TSharedPtr<FWaveformEditorZoomController> InZoomController)
```

AST · строки 29–52

```
31 Объявляет — TSharedPtr<FWaveformEditorSequenceDataProvider> WaveformDataProvider = MakeShared<FWaveformEditorSequenceDataProvider>(SoundWaveToView);
32 Вызывает WaveformDataProvider->UpdateRenderElements()
34 Объявляет — FFixedSampledSequenceView SequenceView = WaveformDataProvider->RequestSequenceView(TRange<double>::Inclusive(0, 1));
36 Объявляет — TFunction<float(const float)> TransformationsOverlayZoomConverter = [TransportCoordinator](const float InAnchorRatio) { return TransportCoordinator->ConvertAbsoluteRatioToZoomed(InAnchorRatio); };
41 Объявляет — TSharedPtr<SWaveformTransformationsOverlay> TransformationsOverlay = SNew(SWaveformTransformationsOverlay, WaveformDataProvider->GetTransformLayers(), InZoomController).AnchorsRatioConverter(TransformationsOverlayZoomConverter);
43 Объявляет — TSharedPtr<STransformedWaveformViewPanel> WaveformPanel = SNew(STransformedWaveformViewPanel, SequenceView).TransformationsOverlay(TransformationsOverlay).ZoomController(InZoomController);
44 Вызывает SetUpWaveformPanelInteractions(WaveformPanel.ToSharedRef(), TransportCoordinator, InZoomController, TransformationsOverlay)
46 Вызывает WaveformDataProvider->OnLayersChainGenerated.AddSP(TransformationsOverlay.Get(), &SWaveformTransformationsOverlay::OnLayerChainGenerated)
47 Вызывает WaveformDataProvider->OnRenderElementsUpdated.AddSP(TransformationsOverlay.Get(), &SWaveformTransformationsOverlay::UpdateLayerConstraints)
48 Вызывает WaveformDataProvider->OnDataViewGenerated.AddSP(WaveformPanel.Get(), &STransformedWaveformViewPanel::ReceiveSequenceView)
50 Возвращает FTransformedWaveformView{ WaveformPanel, WaveformDataProvider}
```

<a id="sym-184362"></a>

## FTransformedWaveformViewFactory::GetTransformedView::__anon8ea6dc200102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 37 · function

```
FTransformedWaveformViewFactory::GetTransformedView::__anon8ea6dc200102(const float InAnchorRatio)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [TransportCoordinator]
38 Возвращает TransportCoordinator->ConvertAbsoluteRatioToZoomed(InAnchorRatio)
```

<a id="sym-184363"></a>

## FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 54 · function

```
void FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions(TSharedRef<STransformedWaveformViewPanel> WaveformPanel,TSharedRef<FSparseSampledSequenceTransportCoordinator> TransportCoordinator,TSharedPtr<FWaveformEditorZoomController> InZoomController,TSharedPtr<SWaveformTransformationsOverlay> InTransformationsOverlay)
```

AST · строки 54–161

```
56 Объявляет — FPointerEventHandler HandlePlayheadOverlayMouseButtonUp = FPointerEventHandler::CreateLambda([TransportCoordinator](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { const bool HandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton; if (HandleLeftMouseButton) { const float LocalWidth = Geometry.GetLocalSize().X; if (LocalWidth > 0.f) { const float NewPosition = Geometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / LocalWidth; TransportCoordinator->ScrubFocusPoint(NewPosition, false); } } return FReply::Handled(); });
74 Объявляет — FPointerEventHandler HandleTimeRulerMouseButtonUp = FPointerEventHandler::CreateLambda([WaveformPanel, TransportCoordinator, this](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { TSharedRef<SWidget> WavePanelChildSlot = WaveformPanel->GetChildren()->GetChildAt(0); const bool HandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton; if (HandleRightMouseButton) { return WaveformPanel->LaunchTimeRulerContextMenu(); } for (int32 ChildIndex = 0; ChildIndex < WavePanelChildSlot->GetChildren()->Num(); ++ChildIndex) { TSharedRef<SWidget> RulerWidget = WavePanelChildSlot->GetChildren()->GetChildAt(ChildIndex); if (RulerWidget->GetType() == TimeRulerWidgetName) { return HandleTimeRulerInteraction(TransformedWaveformViewFactory::EReceivedInteractionType::MouseButtonUp, TransportCoordinator, RulerWidget, MouseEvent, Geometry); } } return FReply::Unhandled(); });
98 Объявляет — FPointerEventHandler HandleTimeRulerMouseButtonDown = FPointerEventHandler::CreateLambda([WaveformPanel, TransportCoordinator, this](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { TSharedRef<SWidget> WavePanelChildSlot = WaveformPanel->GetChildren()->GetChildAt(0); for (int32 ChildIndex = 0; ChildIndex < WavePanelChildSlot->GetChildren()->Num(); ++ChildIndex) { TSharedRef<SWidget> RulerWidget = WavePanelChildSlot->GetChildren()->GetChildAt(ChildIndex); if (RulerWidget->GetType() == TimeRulerWidgetName) { return HandleTimeRulerInteraction(TransformedWaveformViewFactory::EReceivedInteractionType::MouseButtonDown, TransportCoordinator, RulerWidget, MouseEvent, Geometry); } } return FReply::Unhandled(); });
114 Объявляет — FPointerEventHandler HandleTimeRulerMouseMove = FPointerEventHandler::CreateLambda([WaveformPanel, TransportCoordinator, this](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { TSharedRef<SWidget> WavePanelChildSlot = WaveformPanel->GetChildren()->GetChildAt(0); for (int32 ChildIndex = 0; ChildIndex < WavePanelChildSlot->GetChildren()->Num(); ++ChildIndex) { TSharedRef<SWidget> RulerWidget = WavePanelChildSlot->GetChildren()->GetChildAt(ChildIndex); if (RulerWidget->GetType() == TimeRulerWidgetName) { return HandleTimeRulerInteraction(TransformedWaveformViewFactory::EReceivedInteractionType::MouseMove, TransportCoordinator, RulerWidget, MouseEvent, Geometry); } } return FReply::Unhandled(); });
132 Объявляет — FPointerEventHandler HandleMouseWheel = FPointerEventHandler::CreateLambda([InZoomController , InTransformationsOverlay](const FGeometry& Geometry, const FPointerEvent& MouseEvent) { if (InTransformationsOverlay) { FReply TransformationsOverlayReply = InTransformationsOverlay->OnMouseWheel(Geometry, MouseEvent); if (TransformationsOverlayReply.IsEventHandled()) { return TransformationsOverlayReply; } } if (InZoomController) { InZoomController->ZoomByDelta(MouseEvent.GetWheelDelta()); return FReply::Handled(); } return FReply::Unhandled(); });
154 Вызывает WaveformPanel->SetOnMouseWheel(HandleMouseWheel)
157 Вызывает WaveformPanel->SetOnPlayheadOverlayMouseButtonUp(HandlePlayheadOverlayMouseButtonUp)
158 Вызывает WaveformPanel->SetOnTimeRulerMouseButtonUp(HandleTimeRulerMouseButtonUp)
159 Вызывает WaveformPanel->SetOnTimeRulerMouseButtonDown(HandleTimeRulerMouseButtonDown)
160 Вызывает WaveformPanel->SetOnTimeRulerMouseMove(HandleTimeRulerMouseMove)
```

<a id="sym-184364"></a>

## FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 57 · function

```
FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200202(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 57–72

```
56 Захват лямбды — [TransportCoordinator]
58 Объявляет — const bool HandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
59 Если (HandleLeftMouseButton)
61   Объявляет — const float LocalWidth = Geometry.GetLocalSize().X;
63   Если (LocalWidth > 0.f)
66     Объявляет — const float NewPosition = Geometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / LocalWidth;
67     Вызывает TransportCoordinator->ScrubFocusPoint(NewPosition, false)
71 Возвращает FReply::Handled()
```

<a id="sym-184365"></a>

## FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200302

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 75 · function

```
FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200302(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 75–96

```
74 Захват лямбды — [WaveformPanel, TransportCoordinator, this]
76 Объявляет — TSharedRef<SWidget> WavePanelChildSlot = WaveformPanel->GetChildren()->GetChildAt(0);
78 Объявляет — const bool HandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
80 Если (HandleRightMouseButton)
82   Возвращает WaveformPanel->LaunchTimeRulerContextMenu()
85 Цикл — for (int32 ChildIndex = 0; ChildIndex < WavePanelChildSlot->GetChildren()->Num(); ++ChildIndex)
87   Объявляет — TSharedRef<SWidget> RulerWidget = WavePanelChildSlot->GetChildren()->GetChildAt(ChildIndex);
89   Если (RulerWidget->GetType() == TimeRulerWidgetName)
91     Возвращает HandleTimeRulerInteraction(TransformedWaveformViewFactory::EReceivedInteractionType::MouseButtonUp, TransportCoordinator, RulerWidget, MouseEvent, Geometry)
95 Возвращает FReply::Unhandled()
```

<a id="sym-184366"></a>

## FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200402

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 99 · function

```
FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200402(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 99–112

```
98 Захват лямбды — [WaveformPanel, TransportCoordinator, this]
100 Объявляет — TSharedRef<SWidget> WavePanelChildSlot = WaveformPanel->GetChildren()->GetChildAt(0);
102 Цикл — for (int32 ChildIndex = 0; ChildIndex < WavePanelChildSlot->GetChildren()->Num(); ++ChildIndex)
104   Объявляет — TSharedRef<SWidget> RulerWidget = WavePanelChildSlot->GetChildren()->GetChildAt(ChildIndex);
105   Если (RulerWidget->GetType() == TimeRulerWidgetName)
107     Возвращает HandleTimeRulerInteraction(TransformedWaveformViewFactory::EReceivedInteractionType::MouseButtonDown, TransportCoordinator, RulerWidget, MouseEvent, Geometry)
111 Возвращает FReply::Unhandled()
```

<a id="sym-184367"></a>

## FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200502

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 115 · function

```
FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200502(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 115–129

```
114 Захват лямбды — [WaveformPanel, TransportCoordinator, this]
116 Объявляет — TSharedRef<SWidget> WavePanelChildSlot = WaveformPanel->GetChildren()->GetChildAt(0);
118 Цикл — for (int32 ChildIndex = 0; ChildIndex < WavePanelChildSlot->GetChildren()->Num(); ++ChildIndex)
120   Объявляет — TSharedRef<SWidget> RulerWidget = WavePanelChildSlot->GetChildren()->GetChildAt(ChildIndex);
121   Если (RulerWidget->GetType() == TimeRulerWidgetName)
123     Возвращает HandleTimeRulerInteraction(TransformedWaveformViewFactory::EReceivedInteractionType::MouseMove, TransportCoordinator, RulerWidget, MouseEvent, Geometry)
127 Возвращает FReply::Unhandled()
```

<a id="sym-184368"></a>

## FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200602

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 133 · function

```
FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions::__anon8ea6dc200602(const FGeometry& Geometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 133–152

```
132 Захват лямбды — [InZoomController , InTransformationsOverlay]
134 Если (InTransformationsOverlay)
136   Объявляет — FReply TransformationsOverlayReply = InTransformationsOverlay->OnMouseWheel(Geometry, MouseEvent);
138   Если (TransformationsOverlayReply.IsEventHandled())
140     Возвращает TransformationsOverlayReply
144 Если (InZoomController)
146   Вызывает InZoomController->ZoomByDelta(MouseEvent.GetWheelDelta())
147   Возвращает FReply::Handled()
150 Возвращает FReply::Unhandled()
```

<a id="sym-184369"></a>

## FTransformedWaveformViewFactory::HandleTimeRulerInteraction

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.cpp, строка 163 · function

```
FReply FTransformedWaveformViewFactory::HandleTimeRulerInteraction(const TransformedWaveformViewFactory::EReceivedInteractionType MouseInteractionType,TSharedRef<FSparseSampledSequenceTransportCoordinator> TransportCoordinator,const TSharedRef<SWidget> TimeRulerWidget,const FPointerEvent & MouseEvent,const FGeometry & Geometry)
```

AST · строки 163–203

```
166 Объявляет — const float LocalWidth = Geometry.GetLocalSize().X;
168 Если (LocalWidth > 0.f)
170   Объявляет — const FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
171   Объявляет — const FVector2D CursorPosition = Geometry.AbsoluteToLocal(ScreenSpacePosition);
172   Объявляет — const float CursorXRatio = CursorPosition.X / LocalWidth;
174   Выбор ветви — switch (MouseInteractionType)
176     Ветка TransformedWaveformViewFactory::EReceivedInteractionType::MouseButtonDown
177       Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
179         Возвращает FReply::Handled().CaptureMouse(TimeRulerWidget).PreventThrottling()
181       Выходит из ближайшего цикла или switch — break;
182     Ветка TransformedWaveformViewFactory::EReceivedInteractionType::MouseMove
183       Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
185         Вызывает TransportCoordinator->ScrubFocusPoint(CursorXRatio, true)
186         Возвращает FReply::Handled().CaptureMouse(TimeRulerWidget)
188       Выходит из ближайшего цикла или switch — break;
189     Ветка TransformedWaveformViewFactory::EReceivedInteractionType::MouseButtonUp
190       Если (TimeRulerWidget->HasMouseCapture())
192         Вызывает TransportCoordinator->ScrubFocusPoint(CursorXRatio, false)
193         Возвращает FReply::Handled().ReleaseMouseCapture()
195       Выходит из ближайшего цикла или switch — break;
196     Ветка default
197     Операция — static_assert(static_cast<int32>(TransformedWaveformViewFactory::EReceivedInteractionType::COUNT) == 3, "Possible missing switch case coverage for 'EReceivedInteractionType'");
198     Выходит из ближайшего цикла или switch — break;
202 Возвращает FReply::Handled()
```

<a id="sym-184370"></a>

## FTransformedWaveformViewFactory::Get

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.h, строка 36 · prototype

```
UE_API FTransformedWaveformViewFactory & FTransformedWaveformViewFactory::Get()
```

[Разбор связанной реализации](symbols-0185.md#sym-184359)

<a id="sym-184371"></a>

## FTransformedWaveformViewFactory::Create

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.h, строка 37 · prototype

```
UE_API void FTransformedWaveformViewFactory::Create()
```

[Разбор связанной реализации](symbols-0185.md#sym-184360)

<a id="sym-184372"></a>

## FTransformedWaveformViewFactory::GetTransformedView

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.h, строка 39 · prototype

```
UE_API FTransformedWaveformView FTransformedWaveformViewFactory::GetTransformedView(TObjectPtr<USoundWave> SoundWaveToView,TSharedRef<FSparseSampledSequenceTransportCoordinator> TransportCoordinator,FNotifyHook * OwnerNotifyHook=nullptr,TSharedPtr<FWaveformEditorZoomController> InZoomController=nullptr)
```

[Разбор связанной реализации](symbols-0185.md#sym-184361)

<a id="sym-184373"></a>

## FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.h, строка 42 · prototype

```
UE_API void FTransformedWaveformViewFactory::SetUpWaveformPanelInteractions(TSharedRef<STransformedWaveformViewPanel> WaveformPanel,TSharedRef<FSparseSampledSequenceTransportCoordinator> TransportCoordinator,TSharedPtr<FWaveformEditorZoomController> InZoomController=nullptr,TSharedPtr<SWaveformTransformationsOverlay> InTransformationsOverlay=nullptr)
```

[Разбор связанной реализации](symbols-0185.md#sym-184363)

<a id="sym-184374"></a>

## FTransformedWaveformViewFactory::HandleTimeRulerInteraction

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/TransformedWaveformViewFactory.h, строка 43 · prototype

```
UE_API FReply FTransformedWaveformViewFactory::HandleTimeRulerInteraction(const TransformedWaveformViewFactory::EReceivedInteractionType MouseInteractionType,TSharedRef<FSparseSampledSequenceTransportCoordinator> TransportCoordinator,const TSharedRef<SWidget> TimeRulerWidget,const FPointerEvent & MouseEvent,const FGeometry & Geometry)
```

[Разбор связанной реализации](symbols-0185.md#sym-184369)

<a id="sym-184375"></a>

## FWaveformEditor::Init

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 50 · function

```
bool FWaveformEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundWave * SoundWaveToEdit)
```

AST · строки 50–188

```
52 Вызывает checkf(SoundWaveToEdit, TEXT("Tried to open a Soundwave Editor from a null soundwave"))
54 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = SetupStandaloneLayout();
56 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
57 Объявляет — const bool bCreateDefaultToolbar = true;
58 Объявляет — const bool bToolbarFocusable = false;
59 Объявляет — const bool bUseSmallIcons = true;
61 Записывает в SoundWave значение SoundWaveToEdit
63 Объявляет — bool bIsInitialized = false;
67 Если (FMath::IsNearlyZero(SoundWave->GetDuration()) || FMath::IsNearlyZero(SoundWave->TotalSamples))
69   Вызывает UE_LOGF(LogWaveformEditor, Warning, "Waveform Editor attempted to open Zero-Length SoundWave: %ls", *SoundWave->GetName())
71   Записывает в bIsInitialized значение false
73 Иначе
75   Записывает в bIsInitialized значение true
77   Обновляет bIsInitialized операцией &= с CreateDetailsViews()
78   Обновляет bIsInitialized операцией &= с CreateTransportCoordinator()
79   Обновляет bIsInitialized операцией &= с InitializeZoom()
80   Обновляет bIsInitialized операцией &= с CreateWaveformView()
81   Обновляет bIsInitialized операцией &= с InitializeAudioComponent()
82   Обновляет bIsInitialized операцией &= с CreateTransportController()
83   Обновляет bIsInitialized операцией &= с CreateWaveWriter()
84   Обновляет bIsInitialized операцией &= с BindDelegates()
85   Обновляет bIsInitialized операцией &= с SetUpAssetReimport()
87   Обновляет bIsInitialized операцией &= с RegisterToolbar()
88   Обновляет bIsInitialized операцией &= с BindCommands()
92 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, AppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, SoundWaveToEdit, bToolbarFocusable, bUseSmallIcons)
103 Если (bIsInitialized)
105   Если (GEditor)
107     Вызывает GEditor->RegisterForUndo(this)
111   Если (SoundWave->Transformations.Num() == 0)
113     Вызывает AddDefaultTransformations()
115   Иначе
117     Записывает в TransformationChainConfig значение SoundWave->UpdateTransformations()
122   Объявляет — TObjectPtr<UWaveformTransformationTrimFade> TrimFadeTransformation = GetOrAddTrimFadeTransformation(false);
123   Вызывает check(TrimFadeTransformation != nullptr)
125   Если (FMath::IsNearlyEqual(TrimFadeTransformation->EndTime, EndTimeInvalid))
127     Записывает в TrimFadeTransformation->EndTime значение SoundWave->Duration
131   Вызывает check(WaveformView.DataProvider != nullptr)
132   Вызывает WaveformView.DataProvider->GenerateLayersChain()
133   Вызывает WaveformView.DataProvider->UpdateRenderElements()
134   Записывает в PlaybackTimeBeforeTransformInteraction значение 0
135   Записывает в StartTimeBeforeTransformInteraction значение TransformationChainConfig.StartTime
136   Вызывает check(TransportController != nullptr)
137   Вызывает TransportController->CacheStartTime(PlaybackTimeBeforeTransformInteraction)
138   Вызывает check(TransportCoordinator != nullptr)
139   Вызывает TransportCoordinator->SetProgressRatio(0.0f)
141   Объявляет — TWeakPtr<FWaveformEditor> WeakWaveformEditor = SharedThis(this);
142   Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation();
144   Если (MarkerTransformation)
146     Записывает в bMarkerTransformationIsActive значение true
148     Если (!bCueChangeRegisteredByWaveformEditor)
150       Вызывает MarkerTransformation->Markers->CueChanged.BindLambda([WeakWaveformEditor]() { if (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin()) { PinnedEditor->RegenerateTransformations(); } })
158       Записывает в bCueChangeRegisteredByWaveformEditor значение true
161   Иначе
163     Записывает в bCueChangeRegisteredByWaveformEditor значение false
164     Записывает в bMarkerTransformationIsActive значение false
167   Вызывает BindDelegatesForActiveTransformations()
169   Ветка препроцессора — #if WITH_EDITOR
170     Если (SoundWave->LUFS == 0.f && SoundWave->SamplePeakDB == 0.f)
173       Объявляет — const bool bWasAlreadyDirty = SoundWave->GetPackage()->IsDirty();
175       Вызывает UpdateSoundWaveProperties()
177       Если (!bWasAlreadyDirty)
179         Вызывает SoundWave->GetPackage()->ClearDirtyFlag()
184   Вызывает FSlateApplication::Get().SetKeyboardFocus(TransformationsDetails)
187 Возвращает bIsInitialized
```

<a id="sym-184376"></a>

## FWaveformEditor::Init::__anon2b7552af0102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 151 · function

```
FWaveformEditor::Init::__anon2b7552af0102()
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — [WeakWaveformEditor]
152 Если (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin())
154   Вызывает PinnedEditor->RegenerateTransformations()
```

<a id="sym-184377"></a>

## FWaveformEditor::CloseWindow

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 190 · function

```
bool FWaveformEditor::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

AST · строки 190–200

```
192 Если (InCloseReason == EAssetEditorCloseReason::CloseAllEditorsForAsset || InCloseReason == EAssetEditorCloseReason::AssetUnloadingOrInvalid || InCloseReason == EAssetEditorCloseReason::AssetForceDeleted)
196   Записывает в bSoundWaveBeingDeleted значение true
199 Возвращает FAssetEditorToolkit::CloseWindow(InCloseReason)
```

<a id="sym-184378"></a>

## FWaveformEditor::~FWaveformEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 202 · function

```
FWaveformEditor::~FWaveformEditor()
```

AST · строки 202–279

```
205 Записывает в bDeferredRenderUpdatePending значение false
206 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(DeferredRenderTickerHandle)
207 Вызывает DeferredRenderTickerHandle.Reset()
209 Если (ChangeCuePointOriginNotificationItem.IsValid())
211   Вызывает ChangeCuePointOriginNotificationItem->Fadeout()
214 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation();
216 Если (MarkerTransformation)
218   Если (bCueChangeRegisteredByWaveformEditor)
220     Вызывает check(MarkerTransformation->Markers)
221     Вызывает MarkerTransformation->Markers->CueChanged.Unbind()
225   Если (!bSoundWaveBeingDeleted && TransformationChainConfig.bIsPreviewingLoopRegion)
228     Вызывает check(SoundWave)
229     Вызывает SoundWave->Modify()
230     Записывает в SoundWave->bLooping значение TransformationChainConfig.bCachedSoundWaveLoopState
232     Вызывает MarkerTransformation->ResetLoopPreviewing()
233     Вызывает SoundWave->UpdateTransformations()
235     Вызывает NotifySoundWavePostEditChangeProperty(GET_MEMBER_NAME_CHECKED(USoundWave, bLooping))
239 Объявляет — TObjectPtr<UWaveformTransformationTrimFade> TrimFadeTransformation = bSoundWaveBeingDeleted ? nullptr : GetTrimFadeTransformation();
241 Если (TrimFadeTransformation)
244   Вызывает check(TrimFadeTransformation != nullptr)
245   Вызывает check(TrimFadeTransformation->FadeTransformation != nullptr)
246   Вызывает check(SoundWave != nullptr)
249   Объявляет — const uint32 ImportedSampleRate = SoundWave->GetImportedSampleRate();
250   Вызывает check(ImportedSampleRate > 0)
252   Объявляет — const double ErrorTolerance = (1.0f / ImportedSampleRate) * 0.5f;
254   Если (FMath::IsNearlyEqual(TrimFadeTransformation->StartTime, 0, ErrorTolerance) && FMath::IsNearlyEqual(TrimFadeTransformation->EndTime, SoundWave->Duration, ErrorTolerance))
256     Если (TrimFadeTransformation->FadeTransformation->GetFadeRegionsNum() != 1 || (TrimFadeTransformation->GetFadeRegion().FadeIn && FMath::IsNearlyEqual(TrimFadeTransformation->GetFadeRegion().FadeIn->Duration, 0, ErrorTolerance) && TrimFadeTransformation->GetFadeRegion().FadeOut && FMath::IsNearlyEqual(TrimFadeTransformation->GetFadeRegion().FadeOut->Duration, 0, ErrorTolerance)) || (TrimFadeTransformation->GetFadeRegion().FadeIn == nullptr && TrimFadeTransformation->GetFadeRegion().FadeOut == nullptr))
263       Вызывает SoundWave->Transformations.Remove(TrimFadeTransformation)
268 Вызывает UnBindDelegatesForActiveTransformations()
270 Если (FReimportManager::Instance())
272   Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
275 Если (GEditor)
277   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-184379"></a>

## FWaveformEditor::AddDefaultTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 281 · function

```
void FWaveformEditor::AddDefaultTransformations()
```

AST · строки 281–327

```
283 Если (!ensure(SoundWave))
285   Завершает вызов без значения
288 Если (SoundWave->Transformations.Num() == 0)
290   Объявляет — const UWaveformEditorTransformationsSettings* TransformationsSettings = GetWaveformEditorTransformationsSettings();
291   Перебор — for (const TSubclassOf<UWaveformTransformationBase>& TransformationClass : TransformationsSettings->LaunchTransformations)
295     Вызывает SoundWave->Modify()
297     Если (TransformationClass)
299       Если (TransformationClass == UWaveformTransformationTrimFade::StaticClass())
301         Вызывает UE_LOGF(LogWaveformEditor, Warning, "UWaveformTransformationTrimFade is already added automatically and removed if unused. Remove it from LaunchTransformations TSet.")
303         Переходит к следующей итерации — continue;
306       Объявляет — EObjectFlags MaskedOuterFlags = SoundWave ? SoundWave->GetMaskedFlags(RF_PropagateToSubObjects) : RF_NoFlags;
308       Если (SoundWave->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
310         Обновляет MaskedOuterFlags операцией |= с RF_ArchetypeObject
313       Объявляет — UWaveformTransformationBase* TransformationToAdd = NewObject<UWaveformTransformationBase>(SoundWave, TransformationClass.Get(), NAME_None, MaskedOuterFlags);
314       Вызывает SoundWave->Transformations.Add(TransformationToAdd)
316     Иначе
318       Вызывает SoundWave->Transformations.Add(nullptr)
322     Вызывает NotifySoundWavePostEditChangeProperty(GET_MEMBER_NAME_CHECKED(USoundWave, Transformations), EPropertyChangeType::ArrayAdd)
325   Записывает в TransformationChainConfig значение SoundWave->UpdateTransformations()
```

<a id="sym-184380"></a>

## FWaveformEditor::NotifyPostTransformationChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 329 · function

```
void FWaveformEditor::NotifyPostTransformationChange(const EPropertyChangeType::Type & PropertyChangeType)
```

AST · строки 329–347

```
331 Вызывает check(SoundWave)
333 Объявляет — FProperty* TransformationsProperty = FindFProperty<FProperty>(USoundWave::StaticClass(), GET_MEMBER_NAME_CHECKED(USoundWave, Transformations));
335 Объявляет — FEditPropertyChain PropertyChain;
336 Вызывает PropertyChain.AddHead(TransformationsProperty)
337 Вызывает PropertyChain.SetActivePropertyNode(TransformationsProperty)
339 Объявляет — FPropertyChangedEvent PropertyChangedEvent(TransformationsProperty, PropertyChangeType);
341 Вызывает NotifyPostChange(PropertyChangedEvent, &PropertyChain)
344 Вызывает NotifySoundWavePostEditChangeProperty(GET_MEMBER_NAME_CHECKED(USoundWave, Transformations), PropertyChangeType)
346 Записывает в TransformationChainConfig значение SoundWave->UpdateTransformations()
```

<a id="sym-184381"></a>

## FWaveformEditor::GetOrAddTrimFadeTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 349 · function

```
TObjectPtr<UWaveformTransformationTrimFade> FWaveformEditor::GetOrAddTrimFadeTransformation(const bool bMarkModify)
```

AST · строки 349–393

```
351 Вызывает check(SoundWave)
353 Объявляет — TObjectPtr<UWaveformTransformationTrimFade> TrimFadeTransformation = GetTrimFadeTransformation();
355 Если (TrimFadeTransformation == nullptr)
357   Объявляет — EObjectFlags MaskedOuterFlags = SoundWave ? SoundWave->GetMaskedFlags(RF_PropagateToSubObjects) : RF_NoFlags;
359   Если (SoundWave->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
361     Обновляет MaskedOuterFlags операцией |= с RF_ArchetypeObject
364   Записывает в TrimFadeTransformation значение NewObject<UWaveformTransformationTrimFade>(SoundWave, UWaveformTransformationTrimFade::StaticClass(), NAME_None, MaskedOuterFlags)
366   Вызывает check(TrimFadeTransformation)
367   Если (bMarkModify)
369     Вызывает SoundWave->Modify()
370     Вызывает SoundWave->Transformations.Add(TrimFadeTransformation)
371     Вызывает NotifyPostTransformationChange()
373   Иначе
375     Вызывает SoundWave->Transformations.Add(TrimFadeTransformation)
378   Вызывает check(TrimFadeTransformation->FadeTransformation)
379   Вызывает check(TrimFadeTransformation->FadeTransformation->GetFadeRegionsNum() == 1)
381   Записывает в TrimFadeTransformation->GetMutableFadeRegion().FadeIn значение NewObject<UTransformationFadeFunction>(TrimFadeTransformation->FadeTransformation.Get(), FadeInType.Get(), NAME_None, RF_Transactional)
382   Вызывает check(TrimFadeTransformation->GetFadeRegion().FadeIn)
383   Записывает в TrimFadeTransformation->GetMutableFadeRegion().FadeOut значение NewObject<UTransformationFadeFunction>(TrimFadeTransformation->FadeTransformation.Get(), FadeOutType.Get(), NAME_None, RF_Transactional)
384   Вызывает check(TrimFadeTransformation->GetFadeRegion().FadeOut)
386   Записывает в TrimFadeTransformation->GetFadeRegion().FadeIn->Duration значение 0.f
387   Записывает в TrimFadeTransformation->GetFadeRegion().FadeOut->Duration значение 0.f
389   Записывает в TransformationChainConfig значение SoundWave->UpdateTransformations()
392 Возвращает TrimFadeTransformation
```

<a id="sym-184382"></a>

## FWaveformEditor::GetTrimFadeTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 395 · function

```
TObjectPtr<UWaveformTransformationTrimFade> FWaveformEditor::GetTrimFadeTransformation() const
```

AST · строки 395–414

```
397 Если (SoundWave == nullptr)
399   Возвращает nullptr
403 Объявляет — TObjectPtr<UWaveformTransformationBase>* TrimFadeTransformation = SoundWave->Transformations.FindByPredicate([](const TObjectPtr<UWaveformTransformationBase>& Transformation) { return Transformation.IsA<UWaveformTransformationTrimFade>(); });
408 Если (TrimFadeTransformation)
410   Возвращает CastChecked<UWaveformTransformationTrimFade>(*TrimFadeTransformation)
413 Возвращает nullptr
```

<a id="sym-184383"></a>

## FWaveformEditor::GetTrimFadeTransformation::__anon2b7552af0202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 404 · function

```
FWaveformEditor::GetTrimFadeTransformation::__anon2b7552af0202(const TObjectPtr<UWaveformTransformationBase>& Transformation)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — []
405 Возвращает Transformation.IsA<UWaveformTransformationTrimFade>()
```

<a id="sym-184384"></a>

## FWaveformEditor::GetOrAddMarkerTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 416 · function

```
TObjectPtr<UWaveformTransformationMarkers> FWaveformEditor::GetOrAddMarkerTransformation()
```

AST · строки 416–429

```
418 Вызывает check(SoundWave)
420 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkersTransformation = GetMarkerTransformation();
422 Если (MarkersTransformation == nullptr)
424   Записывает в MarkersTransformation значение AddMarkerTransformation()
425   Вызывает PromptToChangeCuePointOrigin()
428 Возвращает MarkersTransformation
```

<a id="sym-184385"></a>

## FWaveformEditor::GetMarkerTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 431 · function

```
TObjectPtr<UWaveformTransformationMarkers> FWaveformEditor::GetMarkerTransformation() const
```

AST · строки 431–450

```
433 Если (SoundWave == nullptr)
435   Возвращает nullptr
439 Объявляет — TObjectPtr<UWaveformTransformationBase>* MarkersTransformation = SoundWave->Transformations.FindByPredicate([](const TObjectPtr<UWaveformTransformationBase>& Transformation) { return Transformation.IsA<UWaveformTransformationMarkers>(); });
444 Если (MarkersTransformation)
446   Возвращает CastChecked<UWaveformTransformationMarkers>(*MarkersTransformation)
449 Возвращает nullptr
```

<a id="sym-184386"></a>

## FWaveformEditor::GetMarkerTransformation::__anon2b7552af0302

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 440 · function

```
FWaveformEditor::GetMarkerTransformation::__anon2b7552af0302(const TObjectPtr<UWaveformTransformationBase>& Transformation)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — []
441 Возвращает Transformation.IsA<UWaveformTransformationMarkers>()
```

<a id="sym-184387"></a>

## FWaveformEditor::AddMarkerTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 452 · function

```
TObjectPtr<UWaveformTransformationMarkers> FWaveformEditor::AddMarkerTransformation()
```

AST · строки 452–470

```
454 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkersTransformation;
455 Объявляет — EObjectFlags MaskedOuterFlags = SoundWave ? SoundWave->GetMaskedFlags(RF_PropagateToSubObjects) : RF_NoFlags;
457 Если (SoundWave->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
459   Обновляет MaskedOuterFlags операцией |= с RF_ArchetypeObject
462 Записывает в MarkersTransformation значение NewObject<UWaveformTransformationMarkers>(SoundWave, UWaveformTransformationMarkers::StaticClass(), NAME_None, MaskedOuterFlags)
464 Вызывает SoundWave->Modify()
465 Вызывает SoundWave->Transformations.Add(MarkersTransformation)
467 Вызывает NotifyPostTransformationChange()
469 Возвращает MarkersTransformation
```

<a id="sym-184388"></a>

## FWaveformEditor::BindDelegatesForActiveTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 472 · function

```
void FWaveformEditor::BindDelegatesForActiveTransformations()
```

AST · строки 472–504

```
474 Вызывает check(SoundWave)
475 Объявляет — TWeakPtr<FWaveformEditor> WeakWaveformEditor = SharedThis(this);
477 Перебор — for (const TObjectPtr<UWaveformTransformationBase>& Transformation : SoundWave->Transformations)
479   Если (Transformation != nullptr)
481     Если (!Transformation->OnTransformationChanged.IsBound())
483       Вызывает Transformation->OnTransformationChanged.BindLambda([WeakWaveformEditor](bool bModify) { if (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin()) { PinnedEditor->UpdateTransformations(bModify); } })
492     Если (!Transformation->OnTransformationRenderChanged.IsBound())
494       Вызывает Transformation->OnTransformationRenderChanged.BindLambda([WeakWaveformEditor]() { if (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin()) { PinnedEditor->UpdateRenderElements(); } })
```

<a id="sym-184389"></a>

## FWaveformEditor::BindDelegatesForActiveTransformations::__anon2b7552af0402

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 484 · function

```
FWaveformEditor::BindDelegatesForActiveTransformations::__anon2b7552af0402(bool bModify)
```

Лямбда AST · строки 484–489

```
483 Захват лямбды — [WeakWaveformEditor]
485 Если (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin())
487   Вызывает PinnedEditor->UpdateTransformations(bModify)
```

<a id="sym-184390"></a>

## FWaveformEditor::BindDelegatesForActiveTransformations::__anon2b7552af0502

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 495 · function

```
FWaveformEditor::BindDelegatesForActiveTransformations::__anon2b7552af0502()
```

Лямбда AST · строки 495–500

```
494 Захват лямбды — [WeakWaveformEditor]
496 Если (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin())
498   Вызывает PinnedEditor->UpdateRenderElements()
```

<a id="sym-184391"></a>

## FWaveformEditor::UnBindDelegatesForActiveTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 506 · function

```
void FWaveformEditor::UnBindDelegatesForActiveTransformations()
```

AST · строки 506–523

```
508 Вызывает check(SoundWave)
509 Перебор — for (const TObjectPtr<UWaveformTransformationBase>& Transformation : SoundWave->Transformations)
511   Если (Transformation != nullptr)
513     Если (Transformation->OnTransformationChanged.IsBound())
515       Вызывает Transformation->OnTransformationChanged.Unbind()
517     Если (Transformation->OnTransformationRenderChanged.IsBound())
519       Вызывает Transformation->OnTransformationRenderChanged.Unbind()
```

<a id="sym-184392"></a>

## FWaveformEditor::ToggleFadeIn

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 525 · function

```
void FWaveformEditor::ToggleFadeIn()
```

AST · строки 525–577

```
527 Вызывает check(SoundWave)
528 Вызывает check(GEditor != nullptr)
530 Объявляет — TObjectPtr<UWaveformTransformationTrimFade> TrimFadeTransformation = GetOrAddTrimFadeTransformation();
531 Вызывает check(TrimFadeTransformation)
532 Вызывает check(TrimFadeTransformation->FadeTransformation)
533 Вызывает check(TrimFadeTransformation->FadeTransformation->GetFadeRegionsNum() == 1)
535 Объявляет — const FTransformationFadeFunctionData& ConstFadeRegion = TrimFadeTransformation->GetFadeRegion();
537 Если (ConstFadeRegion.FadeIn)
539   Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("SetNumericPropertyTransactionToggleFadeIn", "ToggleFadeIn"), nullptr)
540   Вызывает SoundWave->Modify()
541   Вызывает TrimFadeTransformation->Modify()
542   Вызывает ConstFadeRegion.FadeIn->Modify()
544   Если (ConstFadeRegion.FadeIn->Duration == 0.0f)
546     Вызывает check(DefaultFadeInAmount >= 0.0f)
548     Если (CachedFadeInAmount <= 0.0f)
550       Записывает в CachedFadeInAmount значение DefaultFadeInAmount
554     Если (!ConstFadeRegion.FadeIn.IsA(FadeInType.Get()))
556       Объявляет — FTransformationFadeFunctionData& MutableFadeRegion = TrimFadeTransformation->GetMutableFadeRegion();
557       Записывает в MutableFadeRegion.FadeIn значение NewObject<UTransformationFadeFunction>(TrimFadeTransformation->FadeTransformation.Get(), FadeInType.Get(), NAME_None, RF_Transactional)
558       Вызывает MutableFadeRegion.FadeIn->Modify()
560       Вызывает ensure(&ConstFadeRegion == &MutableFadeRegion)
563     Записывает в ConstFadeRegion.FadeIn->Duration значение CachedFadeInAmount
565   Иначе
568     Записывает в CachedFadeInAmount значение ConstFadeRegion.FadeIn->Duration
571     Записывает в ConstFadeRegion.FadeIn->Duration значение 0.0f
574   Вызывает NotifyPostTransformationChange(EPropertyChangeType::ValueSet)
575   Вызывает GEditor->EndTransaction()
```

<a id="sym-184393"></a>

## FWaveformEditor::CanFadeIn

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 579 · function

```
bool FWaveformEditor::CanFadeIn()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 579–582

```
581 Возвращает true
```

<a id="sym-184394"></a>

## FWaveformEditor::ToggleFadeOut

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 584 · function

```
void FWaveformEditor::ToggleFadeOut()
```

AST · строки 584–636

```
586 Вызывает check(SoundWave)
587 Вызывает check(GEditor != nullptr)
589 Объявляет — TObjectPtr<UWaveformTransformationTrimFade> TrimFadeTransformation = GetOrAddTrimFadeTransformation();
590 Вызывает check(TrimFadeTransformation)
591 Вызывает check(TrimFadeTransformation->FadeTransformation)
592 Вызывает check(TrimFadeTransformation->FadeTransformation->GetFadeRegionsNum() == 1)
594 Объявляет — const FTransformationFadeFunctionData& ConstFadeRegion = TrimFadeTransformation->GetFadeRegion();
596 Если (ConstFadeRegion.FadeOut)
598   Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("SetNumericPropertyTransactionToggleFadeOut", "ToggleFadeOut"), nullptr)
599   Вызывает SoundWave->Modify()
600   Вызывает TrimFadeTransformation->Modify()
601   Вызывает ConstFadeRegion.FadeOut->Modify()
603   Если (ConstFadeRegion.FadeOut->Duration == 0.0f)
605     Вызывает check(DefaultFadeOutAmount >= 0.0f)
607     Если (CachedFadeOutAmount <= 0.0f)
609       Записывает в CachedFadeOutAmount значение DefaultFadeOutAmount
613     Если (!ConstFadeRegion.FadeOut.IsA(FadeOutType.Get()))
615       Объявляет — FTransformationFadeFunctionData& MutableFadeRegion = TrimFadeTransformation->GetMutableFadeRegion();
616       Записывает в MutableFadeRegion.FadeOut значение NewObject<UTransformationFadeFunction>(TrimFadeTransformation->FadeTransformation.Get(), FadeOutType.Get(), NAME_None, RF_Transactional)
617       Вызывает MutableFadeRegion.FadeOut->Modify()
619       Вызывает ensure(&ConstFadeRegion == &MutableFadeRegion)
622     Записывает в ConstFadeRegion.FadeOut->Duration значение CachedFadeOutAmount
624   Иначе
627     Записывает в CachedFadeOutAmount значение ConstFadeRegion.FadeOut->Duration
630     Записывает в ConstFadeRegion.FadeOut->Duration значение 0.0f
633   Вызывает NotifyPostTransformationChange(EPropertyChangeType::ValueSet)
634   Вызывает GEditor->EndTransaction()
```

<a id="sym-184395"></a>

## FWaveformEditor::CanFadeOut

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 638 · function

```
bool FWaveformEditor::CanFadeOut()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 638–641

```
640 Возвращает true
```

<a id="sym-184396"></a>

## FWaveformEditor::CreateMarker

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 643 · function

```
void FWaveformEditor::CreateMarker(bool bIsLoopRegion)
```

AST · строки 643–678

```
645 Вызывает check(SoundWave)
646 Вызывает check(GEditor != nullptr)
647 Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("SetNumericPropertyTransactionCreateMarker", "CreateMarker"), nullptr)
648 Вызывает SoundWave->Modify()
650 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetOrAddMarkerTransformation();
651 Вызывает check(MarkerTransformation)
653 Объявляет — int32 HighestCueID = INDEX_NONE;
655 Вызывает MarkerTransformation->Markers->Modify()
657 Перебор — for (FSoundWaveCuePoint CuePoint : MarkerTransformation->Markers->CuesAndLoops)
659   Если (CuePoint.CuePointID > HighestCueID)
661     Записывает в HighestCueID значение CuePoint.CuePointID
665 Объявляет — FSoundWaveCuePoint NewCuePoint;
666 Записывает в NewCuePoint.CuePointID значение HighestCueID + 1
667 Записывает в NewCuePoint.FramePosition значение WaveformView.ViewWidget->GetPlayheadFramePosition()
669 Если (bIsLoopRegion)
671   Вызывает NewCuePoint.SetLoopRegion(true)
672   Записывает в NewCuePoint.FrameLength значение static_cast<int64>(SoundWave->TotalSamples * 0.1f)
675 Вызывает MarkerTransformation->Markers->CuesAndLoops.Add(NewCuePoint)
676 Вызывает NotifyPostTransformationChange(EPropertyChangeType::ValueSet)
677 Вызывает GEditor->EndTransaction()
```

<a id="sym-184397"></a>

## FWaveformEditor::DeleteMarker

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 680 · function

```
void FWaveformEditor::DeleteMarker()
```

AST · строки 680–726

```
682 Вызывает check(SoundWave)
683 Вызывает check(GEditor != nullptr)
685 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation();
687 Если (MarkerTransformation == nullptr)
689   Завершает вызов без значения
692 Вызывает check(MarkerTransformation->Markers)
694 Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("SetNumericPropertyTransactionDeleteMarker", "DeleteMarker"), nullptr)
695 Вызывает SoundWave->Modify()
697 Объявляет — int32 CueToDelete = MarkerTransformation->Markers->SelectedCue;
699 Вызывает MarkerTransformation->Markers->Modify()
701 Если (CueToDelete == INDEX_NONE)
703   Вызывает GEditor->EndTransaction()
704   Завершает вызов без значения
707 Цикл — for (int i = 0; i < MarkerTransformation->Markers->CuesAndLoops.Num(); i++)
709   Если (CueToDelete == MarkerTransformation->Markers->CuesAndLoops[i].CuePointID)
711     Если (MarkerTransformation->Markers->CuesAndLoops[i].IsLoopRegion())
713       Вызывает MarkerTransformation->ResetLoopPreviewing()
716     Вызывает MarkerTransformation->Markers->CuesAndLoops.RemoveAt(i)
717     Записывает в MarkerTransformation->Markers->SelectedCue значение INDEX_NONE
719     Выходит из ближайшего цикла или switch — break;
723 Вызывает NotifyPostTransformationChange(EPropertyChangeType::ValueSet)
725 Вызывает GEditor->EndTransaction()
```

<a id="sym-184398"></a>

## FWaveformEditor::SkipToNextMarker

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 728 · function

```
void FWaveformEditor::SkipToNextMarker()
```

AST · строки 728–767

```
730 Вызывает check(SoundWave != nullptr)
732 Если (TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetOrAddMarkerTransformation())
734   Вызывает check(TransportCoordinator != nullptr)
735   Вызывает check(SoundWave->TotalSamples > 0)
736   Объявляет — const int64 PlaybackFramePosition = WaveformView.ViewWidget->GetPlayheadFramePosition();
737   Объявляет — int64 NewPlaybackFramePosition = MAX_int64;
740   Вызывает check(MarkerTransformation->Markers != nullptr)
741   Цикл — for (int i = 0; i < MarkerTransformation->Markers->CuesAndLoops.Num(); i++)
743     Если (MarkerTransformation->Markers->CuesAndLoops[i].FramePosition > PlaybackFramePosition + 1)
745       Если (MarkerTransformation->Markers->CuesAndLoops[i].FramePosition < NewPlaybackFramePosition)
747         Записывает в NewPlaybackFramePosition значение MarkerTransformation->Markers->CuesAndLoops[i].FramePosition
752   Если (NewPlaybackFramePosition != MAX_int64)
754     Объявляет — float ActiveDuration = TransformationChainConfig.EndTime - TransformationChainConfig.StartTime;
755     Если (ActiveDuration <= 0.0f)
758       Записывает в ActiveDuration значение SoundWave->Duration
760     Если (ActiveDuration > 0)
762       Вызывает WaveformView.ViewWidget->SetPlayheadFramePosition(NewPlaybackFramePosition)
763       Вызывает WaveformView.ViewWidget->ResolveFromFramePosition()
```

<a id="sym-184399"></a>

## FWaveformEditor::SkipToNextZeroCrossing

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 769 · function

```
void FWaveformEditor::SkipToNextZeroCrossing()
```

AST · строки 769–802

```
771 Вызывает check(SoundWave != nullptr)
773 Объявляет — const TArray<float>& PCMArray = WaveformView.DataProvider->GetTransformedPCMData();
774 Объявляет — const int64 StartFrame = WaveformView.ViewWidget->GetPlayheadFramePosition();
776 Объявляет — float EndTime = TransformationChainConfig.EndTime;
777 Если (EndTime < 0)
779   Записывает в EndTime значение SoundWave->Duration
782 Вызывает check(TransformationChainConfig.SampleRate > 0)
783 Объявляет — const int64 EndFrame = FMath::Max(EndTime * TransformationChainConfig.SampleRate - 1, 0);
785 Если (EndFrame <= StartFrame || StartFrame < 0)
787   Завершает вызов без значения
790 Объявляет — const UWaveformEditorTransformationsSettings* TransformationsSettings = GetWaveformEditorTransformationsSettings();
791 Вызывает check(TransformationsSettings)
793 Объявляет — const float NoiseThresholdValue = powf(10.0f, TransformationsSettings->NoiseThreshold / 20.0f);
795 Вызывает check(PCMArray.Num() > 0)
796 Вызывает check(SoundWave->NumChannels > 0)
798 Объявляет — const int64 FramesToMove = UWaveformTransformationMarkers::GetFramesToNextZeroCrossing(StartFrame, EndFrame, PCMArray, true, NoiseThresholdValue, SoundWave->NumChannels);
800 Вызывает WaveformView.ViewWidget->SetPlayheadFramePosition(StartFrame + FramesToMove)
801 Вызывает WaveformView.ViewWidget->ResolveFromFramePosition()
```

<a id="sym-184400"></a>

## FWaveformEditor::RegenerateTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 804 · function

```
void FWaveformEditor::RegenerateTransformations()
```

AST · строки 804–812

```
806 Вызывает check(SoundWave)
807 Вызывает WaveformView.DataProvider->GenerateLayersChain()
808 Вызывает WaveformView.DataProvider->UpdateRenderElements()
809 Записывает в TransformationChainConfig значение SoundWave->UpdateTransformations()
811 Вызывает UpdateTransportState()
```

<a id="sym-184401"></a>

## FWaveformEditor::UpdateTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 814 · function

```
void FWaveformEditor::UpdateTransformations(bool bMarkDirty)
```

AST · строки 814–856

```
816 Вызывает check(TransportController)
817 Вызывает check(SoundWave)
819 Объявляет — bool bIsPlaying = TransportController->IsPlaying();
820 Объявляет — bool bWasAlreadyDirty = SoundWave->GetPackage()->IsDirty();
823 Объявляет — const EPropertyChangeType::Type ChangeType = bMarkDirty ? EPropertyChangeType::ValueSet : EPropertyChangeType::Interactive;
824 Вызывает NotifySoundWavePostEditChangeProperty(GET_MEMBER_NAME_CHECKED(USoundWave, Transformations), ChangeType)
826 Записывает в TransformationChainConfig значение SoundWave->UpdateTransformations()
828 Объявляет — FProperty* TransformationsProperty = FindFProperty<FProperty>(USoundWave::StaticClass(), GET_MEMBER_NAME_CHECKED(USoundWave, Transformations));
829 Вызывает check(TransformationsProperty)
831 Объявляет — FEditPropertyChain PropertyChain;
832 Вызывает PropertyChain.AddHead(TransformationsProperty)
833 Вызывает PropertyChain.SetActivePropertyNode(TransformationsProperty)
835 Объявляет — FPropertyChangedEvent PropertyChangedEvent(TransformationsProperty, ChangeType);
837 Вызывает NotifyPostChange(PropertyChangedEvent, &PropertyChain)
840 Если (bMarkDirty)
842   Ветка препроцессора — #if WITH_EDITOR
844     Вызывает UpdateSoundWaveProperties()
847 Иначе
847   Если (!bWasAlreadyDirty)
849     Вызывает SoundWave->GetPackage()->ClearDirtyFlag()
852 Если (bIsPlaying)
854   Вызывает TransportController->Play()
```

<a id="sym-184402"></a>

## FWaveformEditor::UpdateRenderElements

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 858 · function

```
void FWaveformEditor::UpdateRenderElements()
```

AST · строки 858–892

```
860 Вызывает check(SoundWave)
864 Если (!bDeferredRenderUpdatePending)
866   Записывает в bDeferredRenderUpdatePending значение true
867   Объявляет — TWeakPtr<FWaveformEditor> WeakSelf = SharedThis(this);
868   Объявляет — constexpr float DeferredUpdateDelaySeconds = 0.f;
870   Записывает в DeferredRenderTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakSelf](float /*DeltaTime*/) -> bool { if (TSharedPtr<FWaveformEditor> PinnedSelf = WeakSelf.Pin()) { PinnedSelf->DeferredRenderTickerHandle = FTSTicker::FDelegateHandle(); // Bail out if the editor is tearing down its SoundWave (asset-delete path) or the view has gone away, the asset-teardown window can fire between schedule and tick. if (!PinnedSelf->bDeferredRenderUpdatePending || PinnedSelf->bSoundWaveBeingDeleted || !IsValid(PinnedSelf->SoundWave) || !PinnedSelf->WaveformView.DataProvider.IsValid()) { PinnedSelf->bDeferredRenderUpdatePending = false; return false; } PinnedSelf->WaveformView.DataProvider->UpdateRenderElements(); PinnedSelf->TransformationChainConfig = PinnedSelf->SoundWave->UpdateTransformations(); PinnedSelf->bDeferredRenderUpdatePending = false; } return false; // one-shot }), DeferredUpdateDelaySeconds)
```

<a id="sym-184403"></a>

## FWaveformEditor::UpdateRenderElements::__anon2b7552af0602

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 871 · function

```
bool FWaveformEditor::UpdateRenderElements::__anon2b7552af0602(float )
```

Лямбда AST · строки 871–890

```
870 Захват лямбды — [WeakSelf]
872 Если (TSharedPtr<FWaveformEditor> PinnedSelf = WeakSelf.Pin())
874   Записывает в PinnedSelf->DeferredRenderTickerHandle значение FTSTicker::FDelegateHandle()
877   Если (!PinnedSelf->bDeferredRenderUpdatePending || PinnedSelf->bSoundWaveBeingDeleted || !IsValid(PinnedSelf->SoundWave) || !PinnedSelf->WaveformView.DataProvider.IsValid())
879     Записывает в PinnedSelf->bDeferredRenderUpdatePending значение false
881     Возвращает false
884   Вызывает PinnedSelf->WaveformView.DataProvider->UpdateRenderElements()
885   Записывает в PinnedSelf->TransformationChainConfig значение PinnedSelf->SoundWave->UpdateTransformations()
886   Записывает в PinnedSelf->bDeferredRenderUpdatePending значение false
889 Возвращает false
```

<a id="sym-184404"></a>

## FWaveformEditor::NotifySoundWavePostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 894 · function

```
void FWaveformEditor::NotifySoundWavePostEditChangeProperty(const FName & PropertyName,const EPropertyChangeType::Type PropertyChangeType)
```

AST · строки 894–908

```
896 Вызывает check(SoundWave)
898 Объявляет — FProperty* Property = USoundWave::StaticClass()->FindPropertyByName(PropertyName);
899 Вызывает check(Property)
901 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, PropertyChangeType);
902 Вызывает SoundWave->PostEditChangeProperty(PropertyChangedEvent)
904 Если (PropertyChangeType != EPropertyChangeType::Interactive)
906   Вызывает SoundWave->MarkPackageDirty()
```

<a id="sym-184405"></a>

## FWaveformEditor::ModifyMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 910 · function

```
void FWaveformEditor::ModifyMarkerLoopRegion(ELoopModificationControls Modification)
```

AST · строки 910–926

```
912 Вызывает check(SoundWave)
913 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkersTransformation = GetOrAddMarkerTransformation();
914 Вызывает check(MarkersTransformation)
915 Вызывает check(MarkersTransformation->Markers)
917 Объявляет — const TArray<float>& PCMArray = WaveformView.DataProvider->GetTransformedPCMData();
918 Вызывает check(PCMArray.Num() > 0)
920 Объявляет — const UWaveformEditorTransformationsSettings* TransformationsSettings = GetWaveformEditorTransformationsSettings();
921 Вызывает check(TransformationsSettings)
923 Объявляет — const float NoiseThresholdValue = powf(10.0f, TransformationsSettings->NoiseThreshold / 20.0f);
925 Вызывает MarkersTransformation->ModifyMarkerLoopRegion(Modification, PCMArray, NoiseThresholdValue)
```

<a id="sym-184406"></a>

## FWaveformEditor::CycleMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 928 · function

```
void FWaveformEditor::CycleMarkerLoopRegion(ELoopModificationControls Modification)
```

AST · строки 928–935

```
930 Вызывает check(SoundWave)
931 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkersTransformation = GetOrAddMarkerTransformation();
932 Вызывает check(MarkersTransformation)
934 Вызывает MarkersTransformation->CycleMarkerLoopRegion(Modification)
```

<a id="sym-184407"></a>

## FWaveformEditor::SetCuePointOrigin

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 937 · function

```
void FWaveformEditor::SetCuePointOrigin(TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation)
```

AST · строки 937–958

```
939 Если (GEditor)
941   Если (MarkerTransformation && SoundWave->GetCuePointOrigin() == ESoundWaveCuePointOrigin::WaveFile)
943     Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("SettingCuePointOrigin", "SetCuePointOrigin"), SoundWave)
944     Вызывает SoundWave->Modify()
945     Вызывает SoundWave->SetCuePointOrigin(ESoundWaveCuePointOrigin::MarkerTransformation)
946     Вызывает NotifySoundWavePostEditChangeProperty(USoundWave::GetCuePointOriginPropertyName())
947     Вызывает GEditor->EndTransaction()
949   Иначе
949     Если (SoundWave->GetCuePointOrigin() != ESoundWaveCuePointOrigin::WaveFile)
951       Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("SettingCuePointOrigin", "SetCuePointOrigin"), SoundWave)
952       Вызывает SoundWave->Modify()
953       Вызывает SoundWave->SetCuePointOrigin(ESoundWaveCuePointOrigin::WaveFile)
954       Вызывает NotifySoundWavePostEditChangeProperty(USoundWave::GetCuePointOriginPropertyName())
955       Вызывает GEditor->EndTransaction()
```

<a id="sym-184408"></a>

## FWaveformEditor::PromptToChangeCuePointOrigin

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 960 · function

```
void FWaveformEditor::PromptToChangeCuePointOrigin()
```

AST · строки 960–1027

```
962 Если (bMarkerTransformationIsActive)
964   Завершает вызов без значения
967 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation();
970 Если (MarkerTransformation && SoundWave->GetCuePointOrigin() == ESoundWaveCuePointOrigin::WaveFile && !ChangeCuePointOriginNotificationItem.IsValid())
972   Записывает в bMarkerTransformationIsActive значение true
974   Объявляет — FNotificationInfo Info(FText::FromString(TEXT("Do you want to set your soundwave to use cues and loops from your WaveformTransformations?")));
975   Записывает в Info.bFireAndForget значение true
976   Записывает в Info.ExpireDuration значение 15.0f
978   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( FText::FromString(TEXT("Yes")), FText::FromString(TEXT("Set Cue Point Origin to Waveform Transformation Markers")), FSimpleDelegate::CreateLambda([this]() { bool bSuccess = false; if (GEditor && SoundWave) { if (TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation()) { SetCuePointOrigin(MarkerTransformation); bSuccess = true; } } if (ChangeCuePointOriginNotificationItem.IsValid()) { if (bSuccess) { ChangeCuePointOriginNotificationItem->SetCompletionState(SNotificationItem::CS_Success); } else { ChangeCuePointOriginNotificationItem->SetCompletionState(SNotificationItem::CS_Fail); } ChangeCuePointOriginNotificationItem->Fadeout(); } }) ))
1007   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( FText::FromString(TEXT("No")), FText::FromString(TEXT("Dismiss this message")), FSimpleDelegate::CreateLambda([this]() { if (ChangeCuePointOriginNotificationItem.IsValid()) { ChangeCuePointOriginNotificationItem->SetCompletionState(SNotificationItem::CS_None); ChangeCuePointOriginNotificationItem->Fadeout(); } }) ))
1020   Записывает в ChangeCuePointOriginNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
1022   Если (ChangeCuePointOriginNotificationItem.IsValid())
1024     Вызывает ChangeCuePointOriginNotificationItem->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-184409"></a>

## FWaveformEditor::PromptToChangeCuePointOrigin::__anon2b7552af0702

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 982 · function

```
FWaveformEditor::PromptToChangeCuePointOrigin::__anon2b7552af0702()
```

Лямбда AST · строки 982–1004

```
981 Захват лямбды — [this]
983 Объявляет — bool bSuccess = false;
984 Если (GEditor && SoundWave)
986   Если (TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation())
988     Вызывает SetCuePointOrigin(MarkerTransformation)
989     Записывает в bSuccess значение true
992 Если (ChangeCuePointOriginNotificationItem.IsValid())
994   Если (bSuccess)
996     Вызывает ChangeCuePointOriginNotificationItem->SetCompletionState(SNotificationItem::CS_Success)
998   Иначе
1000     Вызывает ChangeCuePointOriginNotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
1002   Вызывает ChangeCuePointOriginNotificationItem->Fadeout()
```

<a id="sym-184410"></a>

## FWaveformEditor::PromptToChangeCuePointOrigin::__anon2b7552af0802

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1011 · function

```
FWaveformEditor::PromptToChangeCuePointOrigin::__anon2b7552af0802()
```

Лямбда AST · строки 1011–1017

```
1010 Захват лямбды — [this]
1012 Если (ChangeCuePointOriginNotificationItem.IsValid())
1014   Вызывает ChangeCuePointOriginNotificationItem->SetCompletionState(SNotificationItem::CS_None)
1015   Вызывает ChangeCuePointOriginNotificationItem->Fadeout()
```

<a id="sym-184411"></a>

## FWaveformEditor::InitializeAudioComponent

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1029 · function

```
bool FWaveformEditor::InitializeAudioComponent()
```

AST · строки 1029–1061

```
1031 Если (!ensure(SoundWave))
1033   Возвращает false
1036 Если (AudioComponent == nullptr)
1038   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
1040     Если (FAudioDevice* AudioDevice = AudioDeviceManager->GetMainAudioDeviceRaw())
1042       Объявляет — USoundBase* SoundBase = Cast<USoundBase>(SoundWave);
1043       Записывает в AudioComponent значение FAudioDevice::CreateComponent(SoundBase)
1047   Если (AudioComponent == nullptr)
1049     Возвращает false
1053 Записывает в AudioComponent->bAutoDestroy значение false
1054 Записывает в AudioComponent->bIsUISound значение true
1055 Записывает в AudioComponent->bAllowSpatialization значение false
1056 Записывает в AudioComponent->bReverb значение false
1057 Записывает в AudioComponent->bCenterChannelOnly значение false
1058 Записывает в AudioComponent->bIsPreviewSound значение true
1060 Возвращает true
```

<a id="sym-184412"></a>

## FWaveformEditor::CreateTransportController

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1063 · function

```
bool FWaveformEditor::CreateTransportController()
```

AST · строки 1063–1073

```
1065 Если (!ensure(AudioComponent))
1067   Вызывает UE_LOGF(LogWaveformEditor, Warning, "Trying to setup transport controls with a null audio component")
1068   Возвращает false
1071 Записывает в TransportController значение MakeShared<FWaveformEditorTransportController>(AudioComponent)
1072 Возвращает TransportController != nullptr
```

<a id="sym-184413"></a>

## FWaveformEditor::InitializeZoom

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1075 · function

```
bool FWaveformEditor::InitializeZoom()
```

AST с фрагментами · строки 1075–1083

```
1077 Записывает в ZoomManager значение MakeShared<FWaveformEditorZoomController>(TransportCoordinator)
1079 Вызывает check(TransportCoordinator)
1080 Вызывает ZoomManager->OnZoomRatioChanged.AddSP(TransportCoordinator.ToSharedRef(), &FSparseSampledSequenceTransportCoordinator::SetZoomRatio)
1082 Возвращает ZoomManager != nullptr
```

<a id="sym-184414"></a>

## FWaveformEditor::BindDelegates

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1085 · function

```
bool FWaveformEditor::BindDelegates()
```

AST · строки 1085–1097

```
1087 Если (!ensure(AudioComponent))
1089   Вызывает UE_LOGF(LogWaveformEditor, Warning, "Failed to bind to playback percentage change, audio component is null")
1090   Возвращает false
1093 Вызывает AudioComponent->OnAudioPlaybackPercentNative.AddSP(this, &FWaveformEditor::HandlePlaybackPercentageChange)
1094 Вызывает AudioComponent->OnAudioPlayStateChangedNative.AddSP(this, &FWaveformEditor::HandleAudioComponentPlayStateChanged)
1095 Вызывает TransportCoordinator->OnFocusPointScrubUpdate.AddSP(this, &FWaveformEditor::HandlePlayheadScrub)
1096 Возвращает true
```

<a id="sym-184415"></a>

## FWaveformEditor::SetUpAssetReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1099 · function

```
bool FWaveformEditor::SetUpAssetReimport()
```

AST · строки 1099–1108

```
1101 Если (!FReimportManager::Instance())
1103   Возвращает false
1106 Вызывает FReimportManager::Instance()->OnPostReimport().AddSP(this, &FWaveformEditor::OnAssetReimport)
1107 Возвращает true
```

<a id="sym-184416"></a>

## FWaveformEditor::ExecuteReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1110 · function

```
void FWaveformEditor::ExecuteReimport()
```

AST · строки 1110–1127

```
1112 Если (!CanExecuteReimport())
1114   Завершает вызов без значения
1117 Если (ReimportMode == EWaveEditorReimportMode::SameFileOverwrite)
1119   Вызывает ExecuteOverwriteTransformations()
1122 Объявляет — const bool bSelectNewAsset = ReimportMode == EWaveEditorReimportMode::SelectFile;
1124 Объявляет — TArray<UObject*> CopyOfSelectedAssets;
1125 Вызывает CopyOfSelectedAssets.Add(SoundWave)
1126 Вызывает FReimportManager::Instance()->ValidateAllSourceFileAndReimport(CopyOfSelectedAssets, true, -1, bSelectNewAsset)
```

<a id="sym-184417"></a>

## FWaveformEditor::ExecuteOverwriteTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1129 · function

```
void FWaveformEditor::ExecuteOverwriteTransformations()
```

AST · строки 1129–1138

```
1131 Перебор — for (TObjectPtr<UWaveformTransformationBase> Transformation : SoundWave->Transformations)
1133   Если (Transformation)
1135     Вызывает Transformation->OverwriteTransformation()
```

<a id="sym-184418"></a>

## FWaveformEditor::ResetPlaybackToStart

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1140 · function

```
void FWaveformEditor::ResetPlaybackToStart()
```

AST · строки 1140–1149

```
1142 Вызывает check(WaveformView.ViewWidget)
1143 Вызывает check(TransportController)
1145 Вызывает WaveformView.ViewWidget->SetPlayheadFramePosition(TransformationChainConfig.GetStartFrameOffset())
1146 Вызывает WaveformView.ViewWidget->ResolveFromFramePosition()
1148 Вызывает TransportController->CacheStartTime(0.0f)
```

<a id="sym-184419"></a>

## FWaveformEditor::RegisterTabSpawners

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1151 · function

```
void FWaveformEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1151–1177

```
1153 Если (TransformationsDetails == nullptr)
1155   Завершает вызов без значения
1158 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_WaveformEditor", "Sound Wave Editor"))
1160 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
1162 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FWaveformEditor::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1167 Вызывает InTabManager->RegisterTabSpawner(TransformationsTabId, FOnSpawnTab::CreateSP(this, &FWaveformEditor::SpawnTab_Transformations)) .SetDisplayName(LOCTEXT("ProcessingTab", "Processing")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
1172 Вызывает InTabManager->RegisterTabSpawner(WaveformDisplayTabId, FOnSpawnTab::CreateSP(this, &FWaveformEditor::SpawnTab_WaveformDisplay)) .SetDisplayName(LOCTEXT("WaveformDisplayTab", "WaveformDisplay")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-184420"></a>

## FWaveformEditor::UnregisterTabSpawners

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1179 · function

```
void FWaveformEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 1179–1183

```
1181 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
1182 Вызывает InTabManager->UnregisterTabSpawner(WaveformDisplayTabId)
```

<a id="sym-184421"></a>

## FWaveformEditor::RegisterToolbar

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1185 · function

```
bool FWaveformEditor::RegisterToolbar()
```

AST · строки 1185–1458

```
1187 Объявляет — const FName MenuName = FAssetEditorToolkit::GetToolMenuToolbarName();
1189 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
1191   Объявляет — const FWaveformEditorCommands& Commands = FWaveformEditorCommands::Get();
1192   Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(MenuName, "AssetEditor.DefaultToolBar", EMultiBoxType::ToolBar);
1194   Если (ToolBar == nullptr)
1196     Возвращает false
1199   Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
1200   Объявляет — FToolMenuSection& PlayBackSection = ToolBar->AddSection("Transport Controls", TAttribute<FText>(), InsertAfterAssetSection);
1202   Объявляет — FToolMenuEntry PlayEntry = FToolMenuEntry::InitToolBarButton( Commands.PlaySoundWave, FText(), LOCTEXT("WaveformEditorPlayButtonTooltip", "Plays this SoundWave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.PlayInViewport") );
1209   Записывает в PlayEntry.StyleNameOverride значение FName("Toolbar.BackplateLeftPlay")
1211   Объявляет — FToolMenuEntry PauseEntry = FToolMenuEntry::InitToolBarButton( Commands.PauseSoundWave, FText(), LOCTEXT("WaveformEditorPauseButtonTooltip", "Pauses this SoundWave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.PausePlaySession.Small") );
1218   Записывает в PauseEntry.StyleNameOverride значение FName("Toolbar.BackplateCenter")
1220   Объявляет — FToolMenuEntry StopEntry = FToolMenuEntry::InitToolBarButton( Commands.StopSoundWave, FText(), LOCTEXT("WaveformEditorStopButtonTooltip", "Stops this SoundWave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlayWorld.StopPlaySession.Small") );
1227   Записывает в StopEntry.StyleNameOverride значение FName("Toolbar.BackplateRight")
1229   Вызывает PlayBackSection.AddEntry(PlayEntry)
1230   Вызывает PlayBackSection.AddEntry(PauseEntry)
1231   Вызывает PlayBackSection.AddEntry(StopEntry)
1234   Объявляет — FToolMenuInsert InsertAfterPlaybackSection("Transport Controls", EToolMenuInsertType::After);
1235   Объявляет — FToolMenuSection& ZoomSection = ToolBar->AddSection("Zoom Controls", TAttribute<FText>(), InsertAfterPlaybackSection);
1237   Объявляет — FToolMenuEntry ZoomInEntry = FToolMenuEntry::InitToolBarButton( Commands.ZoomIn, FText(), LOCTEXT("WaveformEditorZoomInButtonTooltip", "Zooms into the soundwave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") );
1244   Объявляет — FToolMenuEntry ZoomOutEntry = FToolMenuEntry::InitToolBarButton( Commands.ZoomOut, FText(), LOCTEXT("WaveformEditorZoomOutButtonTooltip", "Zooms out the soundwave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Minus") );
1251   Вызывает ZoomSection.AddEntry(ZoomInEntry)
1252   Вызывает ZoomSection.AddEntry(ZoomOutEntry)
1254   Объявляет — FToolMenuInsert InsertAfterZoomSection("Zoom Controls", EToolMenuInsertType::After);
1255   Объявляет — FToolMenuSection& ExportSection = ToolBar->AddSection("Export Controls", TAttribute<FText>(), InsertAfterZoomSection);
1258   Вызывает ExportSection.AddDynamicEntry("ExportButton", FNewToolMenuSectionDelegate::CreateLambda([this, Commands](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin()) { FToolMenuEntry ExportEntry = FToolMenuEntry::InitToolBarButton( Commands.ExportWaveform, FText(), TAttribute< FText >::CreateRaw(LockedObserver.Get(), &FWaveformEditor::GetExportButtonToolTip), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll") ); InSection.AddEntry(ExportEntry); } }))
1275   Вызывает ExportSection.AddDynamicEntry("ExportOptions", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin()) { FToolMenuEntry ExportOptionsEntry = FToolMenuEntry::InitComboButton( "ExportsOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateExportOptionsMenu)), LOCTEXT("ExportsOptions_Label", "Export Options"), LOCTEXT("ExportsOptions_ToolTip", "Export options for this waveform"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll"), true ); InSection.AddEntry(ExportOptionsEntry); } }))
1295   Вызывает ExportSection.AddDynamicEntry("ImportButton", FNewToolMenuSectionDelegate::CreateLambda([this, Commands](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin()) { FToolMenuEntry ReimportEntry = FToolMenuEntry::InitToolBarButton( Commands.ReimportAsset, FText(), TAttribute< FText >::CreateRaw(LockedObserver.Get(), &FWaveformEditor::GetReimportButtonToolTip), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport")); InSection.AddEntry(ReimportEntry); } }))
1311   Вызывает ExportSection.AddDynamicEntry("ReimportOptions", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin()) { FToolMenuEntry ReimportOptionsEntry = FToolMenuEntry::InitComboButton( "ReimportOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateImportOptionsMenu)), LOCTEXT("ReimportOptions_Label", "Reimport Options"), LOCTEXT("ReimportOptions_ToolTip", "Reimport options for this USoundWave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), true ); InSection.AddEntry(ReimportOptionsEntry); } }))
1332   Объявляет — FToolMenuInsert InsertAfterExportSection("Export Controls", EToolMenuInsertType::After);
1333   Объявляет — FToolMenuSection& TransformationSection = ToolBar->AddSection("Transformation Controls", TAttribute<FText>(), InsertAfterExportSection);
1335   Вызывает TransformationSection.AddDynamicEntry("ToggleFadeInButton", FNewToolMenuSectionDelegate::CreateLambda([this, Commands](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (Context && Context->WaveformEditor.IsValid()) { FToolMenuEntry ToggleFadeIn = FToolMenuEntry::InitToolBarButton( Commands.ToggleFadeIn, FText(), LOCTEXT("WaveformEditorFadeInButtonTooltip", "Toggle Fade In Transformation onto the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeIn") ); InSection.AddEntry(ToggleFadeIn); } }))
1351   Вызывает TransformationSection.AddDynamicEntry("FadeInOptions", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin()) { FToolMenuEntry ExportOptionsEntry = FToolMenuEntry::InitComboButton( "FadeInOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateFadeInOptionsMenu)), LOCTEXT("FadeInOptions_Label", "Fade In Options"), LOCTEXT("FadeInOptions_ToolTip", "Fade In options for this waveform. Applied when Toggle Fade In is pressed"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll"), true ); InSection.AddEntry(ExportOptionsEntry); } }))
1371   Вызывает TransformationSection.AddDynamicEntry("ToggleFadeOutButton", FNewToolMenuSectionDelegate::CreateLambda([this, Commands](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (Context && Context->WaveformEditor.IsValid()) { FToolMenuEntry ToggleFadeOut = FToolMenuEntry::InitToolBarButton( Commands.ToggleFadeOut, FText(), LOCTEXT("WaveformEditorFadeOutButtonTooltip", "Toggle Fade Out Transformation onto the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOut") ); InSection.AddEntry(ToggleFadeOut); } }))
1387   Вызывает TransformationSection.AddDynamicEntry("FadeOutOptions", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin()) { FToolMenuEntry ExportOptionsEntry = FToolMenuEntry::InitComboButton( "FadeOutOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateFadeOutOptionsMenu)), LOCTEXT("FadeOutOptions_Label", "Fade Out Options"), LOCTEXT("FadeOutOptions_ToolTip", "Fade Out options for this waveform. Applied when Toggle Fade Out is pressed"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll"), true ); InSection.AddEntry(ExportOptionsEntry); } }))
1407   Вызывает TransformationSection.AddDynamicEntry("CreateMarkerButton", FNewToolMenuSectionDelegate::CreateLambda([this, Commands](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (Context && Context->WaveformEditor.IsValid()) { FToolMenuEntry CreateMarker = FToolMenuEntry::InitToolBarButton( Commands.CreateMarker, FText(), LOCTEXT("WaveformEditorCreateMarkerButtonTooltip", "Create a marker cue for the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.MarkerAdd") ); InSection.AddEntry(CreateMarker); } }))
1424   Вызывает TransformationSection.AddDynamicEntry("CreateLoopRegionButton", FNewToolMenuSectionDelegate::CreateLambda([this, Commands](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (Context && Context->WaveformEditor.IsValid()) { FToolMenuEntry CreateLoopRegion = FToolMenuEntry::InitToolBarButton( Commands.CreateLoopRegion, FText(), LOCTEXT("WaveformEditorCreateLoopRegionButtonTooltip", "Create a marker loop region for the soundwave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Transport.Looping") ); InSection.AddEntry(CreateLoopRegion); } }))
1440   Вызывает TransformationSection.AddDynamicEntry("DeleteMarkerButton", FNewToolMenuSectionDelegate::CreateLambda([this, Commands](FToolMenuSection& InSection) { const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>(); if (Context && Context->WaveformEditor.IsValid()) { FToolMenuEntry DeleteLoopRegion = FToolMenuEntry::InitToolBarButton( Commands.DeleteMarker, FText(), LOCTEXT("WaveformEditorDeleteMarkerButtonTooltip", "Delete a marker cue or loop region for the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.MarkerDelete") ); InSection.AddEntry(DeleteLoopRegion); } }))
1457 Возвращает true
```

<a id="sym-184422"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af0902

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1259 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af0902(FToolMenuSection& InSection)
```

Лямбда AST · строки 1259–1273

```
1258 Захват лямбды — [this, Commands]
1260 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1262 Если (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin())
1264   Объявляет — FToolMenuEntry ExportEntry = FToolMenuEntry::InitToolBarButton( Commands.ExportWaveform, FText(), TAttribute< FText >::CreateRaw(LockedObserver.Get(), &FWaveformEditor::GetExportButtonToolTip), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll") );
1271   Вызывает InSection.AddEntry(ExportEntry)
```

<a id="sym-184423"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af0a02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1276 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af0a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1276–1293

```
1275 Захват лямбды — [this]
1277 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1279 Если (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin())
1281   Объявляет — FToolMenuEntry ExportOptionsEntry = FToolMenuEntry::InitComboButton( "ExportsOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateExportOptionsMenu)), LOCTEXT("ExportsOptions_Label", "Export Options"), LOCTEXT("ExportsOptions_ToolTip", "Export options for this waveform"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll"), true );
1291   Вызывает InSection.AddEntry(ExportOptionsEntry)
```

<a id="sym-184424"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af0b02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1296 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af0b02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1296–1309

```
1295 Захват лямбды — [this, Commands]
1297 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1299 Если (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin())
1301   Объявляет — FToolMenuEntry ReimportEntry = FToolMenuEntry::InitToolBarButton( Commands.ReimportAsset, FText(), TAttribute< FText >::CreateRaw(LockedObserver.Get(), &FWaveformEditor::GetReimportButtonToolTip), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"));
1307   Вызывает InSection.AddEntry(ReimportEntry)
```

<a id="sym-184425"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af0c02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1312 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af0c02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1312–1330

```
1311 Захват лямбды — [this]
1313 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1315 Если (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin())
1317   Объявляет — FToolMenuEntry ReimportOptionsEntry = FToolMenuEntry::InitComboButton( "ReimportOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateImportOptionsMenu)), LOCTEXT("ReimportOptions_Label", "Reimport Options"), LOCTEXT("ReimportOptions_ToolTip", "Reimport options for this USoundWave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"), true );
1327   Вызывает InSection.AddEntry(ReimportOptionsEntry)
```

<a id="sym-184426"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af0d02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1336 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af0d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1336–1349

```
1335 Захват лямбды — [this, Commands]
1337 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1339 Если (Context && Context->WaveformEditor.IsValid())
1341   Объявляет — FToolMenuEntry ToggleFadeIn = FToolMenuEntry::InitToolBarButton( Commands.ToggleFadeIn, FText(), LOCTEXT("WaveformEditorFadeInButtonTooltip", "Toggle Fade In Transformation onto the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeIn") );
1347   Вызывает InSection.AddEntry(ToggleFadeIn)
```

<a id="sym-184427"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af0e02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1352 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af0e02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1352–1369

```
1351 Захват лямбды — [this]
1353 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1355 Если (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin())
1357   Объявляет — FToolMenuEntry ExportOptionsEntry = FToolMenuEntry::InitComboButton( "FadeInOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateFadeInOptionsMenu)), LOCTEXT("FadeInOptions_Label", "Fade In Options"), LOCTEXT("FadeInOptions_ToolTip", "Fade In options for this waveform. Applied when Toggle Fade In is pressed"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll"), true );
1367   Вызывает InSection.AddEntry(ExportOptionsEntry)
```

<a id="sym-184428"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af0f02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1372 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af0f02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1372–1385

```
1371 Захват лямбды — [this, Commands]
1373 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1375 Если (Context && Context->WaveformEditor.IsValid())
1377   Объявляет — FToolMenuEntry ToggleFadeOut = FToolMenuEntry::InitToolBarButton( Commands.ToggleFadeOut, FText(), LOCTEXT("WaveformEditorFadeOutButtonTooltip", "Toggle Fade Out Transformation onto the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOut") );
1383   Вызывает InSection.AddEntry(ToggleFadeOut)
```

<a id="sym-184429"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af1002

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1388 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af1002(FToolMenuSection& InSection)
```

Лямбда AST · строки 1388–1405

```
1387 Захват лямбды — [this]
1389 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1391 Если (TSharedPtr<FWaveformEditor> LockedObserver = Context->WaveformEditor.Pin())
1393   Объявляет — FToolMenuEntry ExportOptionsEntry = FToolMenuEntry::InitComboButton( "FadeOutOptionsCombo", FToolUIActionChoice(FUIAction()), FNewToolMenuChoice(FOnGetContent::CreateSP(LockedObserver.Get(), &FWaveformEditor::GenerateFadeOutOptionsMenu)), LOCTEXT("FadeOutOptions_Label", "Fade Out Options"), LOCTEXT("FadeOutOptions_ToolTip", "Fade Out options for this waveform. Applied when Toggle Fade Out is pressed"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll"), true );
1403   Вызывает InSection.AddEntry(ExportOptionsEntry)
```

<a id="sym-184430"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af1102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1408 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af1102(FToolMenuSection& InSection)
```

Лямбда AST · строки 1408–1421

```
1407 Захват лямбды — [this, Commands]
1409 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1411 Если (Context && Context->WaveformEditor.IsValid())
1413   Объявляет — FToolMenuEntry CreateMarker = FToolMenuEntry::InitToolBarButton( Commands.CreateMarker, FText(), LOCTEXT("WaveformEditorCreateMarkerButtonTooltip", "Create a marker cue for the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.MarkerAdd") );
1419   Вызывает InSection.AddEntry(CreateMarker)
```

<a id="sym-184431"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af1202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1425 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af1202(FToolMenuSection& InSection)
```

Лямбда AST · строки 1425–1438

```
1424 Захват лямбды — [this, Commands]
1426 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1428 Если (Context && Context->WaveformEditor.IsValid())
1430   Объявляет — FToolMenuEntry CreateLoopRegion = FToolMenuEntry::InitToolBarButton( Commands.CreateLoopRegion, FText(), LOCTEXT("WaveformEditorCreateLoopRegionButtonTooltip", "Create a marker loop region for the soundwave"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.Transport.Looping") );
1436   Вызывает InSection.AddEntry(CreateLoopRegion)
```

<a id="sym-184432"></a>

## FWaveformEditor::RegisterToolbar::__anon2b7552af1302

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1441 · function

```
FWaveformEditor::RegisterToolbar::__anon2b7552af1302(FToolMenuSection& InSection)
```

Лямбда AST · строки 1441–1454

```
1440 Захват лямбды — [this, Commands]
1442 Объявляет — const UWaveformEditorToolMenuContext* Context = InSection.FindContext<UWaveformEditorToolMenuContext>();
1444 Если (Context && Context->WaveformEditor.IsValid())
1446   Объявляет — FToolMenuEntry DeleteLoopRegion = FToolMenuEntry::InitToolBarButton( Commands.DeleteMarker, FText(), LOCTEXT("WaveformEditorDeleteMarkerButtonTooltip", "Delete a marker cue or loop region for the soundwave"), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.MarkerDelete") );
1452   Вызывает InSection.AddEntry(DeleteLoopRegion)
```

<a id="sym-184433"></a>

## FWaveformEditor::GenerateFadeInOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1460 · function

```
TSharedRef<SWidget> FWaveformEditor::GenerateFadeInOptionsMenu()
```

AST · строки 1460–1475

```
1462 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1463 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetToolkitCommands());
1465 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FadeInOptionsSection_Label", "Fade In Options"))
1467 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeInLinear, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInLinear"))
1468 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeInExponential, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInExponential"))
1469 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeInLogarithmic, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInLogarithmic"))
1470 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeInSigmoid, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInSigmoid"))
1472 Вызывает MenuBuilder.EndSection()
1474 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-184434"></a>

## FWaveformEditor::GenerateFadeOutOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1477 · function

```
TSharedRef<SWidget> FWaveformEditor::GenerateFadeOutOptionsMenu()
```

AST · строки 1477–1492

```
1479 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1480 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetToolkitCommands());
1482 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FadeOutOptionsSection_Label", "Fade Out Options"))
1484 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeOutLinear, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutLinear"))
1485 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeOutExponential, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutExponential"))
1486 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeOutLogarithmic, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutLogarithmic"))
1487 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().FadeOutSigmoid, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutSigmoid"))
1489 Вызывает MenuBuilder.EndSection()
1491 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-184435"></a>

## FWaveformEditor::GenerateExportOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1494 · function

```
TSharedRef<SWidget> FWaveformEditor::GenerateExportOptionsMenu()
```

AST · строки 1494–1507

```
1496 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1497 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetToolkitCommands());
1499 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ChannelSection_Label", "Export Channel Format"))
1501 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().ExportFormatMono)
1502 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().ExportFormatStereo)
1504 Вызывает MenuBuilder.EndSection()
1506 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-184436"></a>

## FWaveformEditor::GenerateImportOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1509 · function

```
TSharedRef<SWidget> FWaveformEditor::GenerateImportOptionsMenu()
```

AST · строки 1509–1523

```
1511 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1512 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, GetToolkitCommands());
1514 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ReimportMode_Label", "Reimport Mode"))
1516 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().ReimportModeSameFile)
1517 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().ReimportModeSameFileOverwriteTransformations)
1518 Вызывает MenuBuilder.AddMenuEntry(FWaveformEditorCommands::Get().ReimportModeNewFile)
1520 Вызывает MenuBuilder.EndSection()
1522 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-184437"></a>

## FWaveformEditor::CanExecuteReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1525 · function

```
bool FWaveformEditor::CanExecuteReimport() const
```

AST · строки 1525–1533

```
1527 Если (FReimportManager::Instance() == nullptr)
1529   Возвращает false
1532 Возвращает FReimportManager::Instance()->CanReimport(SoundWave)
```

<a id="sym-184438"></a>

## FWaveformEditor::BindCommands

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1535 · function

```
bool FWaveformEditor::BindCommands()
```

AST · строки 1535–1769

```
1537 Вызывает check(TransportController.IsValid())
1538 Вызывает check(ZoomManager.IsValid())
1539 Вызывает check(WaveWriter.IsValid())
1541 Объявляет — const FWaveformEditorCommands& Commands = FWaveformEditorCommands::Get();
1543 Вызывает ToolkitCommands->MapAction( Commands.PlaySoundWave, FExecuteAction::CreateSP(TransportController.ToSharedRef(), &FWaveformEditorTransportController::Play), FCanExecuteAction::CreateSP(this, &FWaveformEditor::CanPressPlayButton))
1548 Вызывает ToolkitCommands->MapAction( Commands.StopSoundWave, FExecuteAction::CreateSP(TransportController.ToSharedRef(), &FWaveformEditorTransportController::Stop), FCanExecuteAction::CreateSP(TransportController.ToSharedRef(), &FWaveformEditorTransportController::CanStop))
1553 Вызывает ToolkitCommands->MapAction( Commands.TogglePlayback, FExecuteAction::CreateSP(TransportController.ToSharedRef(), &FWaveformEditorTransportController::TogglePlayback))
1557 Вызывает ToolkitCommands->MapAction( Commands.PauseSoundWave, FExecuteAction::CreateSP(TransportController.ToSharedRef(), &FWaveformEditorTransportController::Pause), FCanExecuteAction::CreateSP(TransportController.ToSharedRef(), &FWaveformEditorTransportController::IsPlaying))
1562 Вызывает ToolkitCommands->MapAction( Commands.ReturnToStart, FExecuteAction::CreateSP(this, &FWaveformEditor::ResetPlaybackToStart))
1566 Вызывает ToolkitCommands->MapAction( Commands.ZoomIn, FExecuteAction::CreateSP(ZoomManager.ToSharedRef(), &FWaveformEditorZoomController::ZoomIn), FCanExecuteAction::CreateSP(ZoomManager.ToSharedRef(), &FWaveformEditorZoomController::CanZoomIn))
1571 Вызывает ToolkitCommands->MapAction( Commands.ZoomOut, FExecuteAction::CreateSP(ZoomManager.ToSharedRef(), &FWaveformEditorZoomController::ZoomOut), FCanExecuteAction::CreateSP(ZoomManager.ToSharedRef(), &FWaveformEditorZoomController::CanZoomOut))
1576 Объявляет — constexpr bool bIsAsync = true;
1578 Вызывает ToolkitCommands->MapAction( Commands.ExportWaveform, FExecuteAction::CreateSP(this, &FWaveformEditor::ExportWaveform, bIsAsync), FCanExecuteAction::CreateSP(WaveWriter.ToSharedRef(), &FWaveformEditorWaveWriter::CanCreateSoundWaveAsset))
1583 Вызывает ToolkitCommands->MapAction( Commands.ExportFormatMono, FExecuteAction::CreateLambda([this] { (WaveWriter->SetExportChannelsFormat(WaveformEditorWaveWriter::EChannelFormat::Mono)); }), FCanExecuteAction::CreateLambda([this] {return WaveWriter.IsValid(); }), FIsActionChecked::CreateLambda([this] {return WaveWriter->GetExportChannelsFormat() == WaveformEditorWaveWriter::EChannelFormat::Mono; }))
1589 Вызывает ToolkitCommands->MapAction( Commands.ExportFormatStereo, FExecuteAction::CreateLambda([this] { (WaveWriter->SetExportChannelsFormat(WaveformEditorWaveWriter::EChannelFormat::Stereo)); }), FCanExecuteAction::CreateLambda([this] {return WaveWriter.IsValid(); }), FIsActionChecked::CreateLambda([this] {return WaveWriter->GetExportChannelsFormat() == WaveformEditorWaveWriter::EChannelFormat::Stereo; }))
1595 Вызывает ToolkitCommands->MapAction( Commands.ReimportAsset, FExecuteAction::CreateSP(this, &FWaveformEditor::ExecuteReimport), FCanExecuteAction::CreateSP(this, &FWaveformEditor::CanExecuteReimport))
1600 Вызывает ToolkitCommands->MapAction( Commands.ReimportModeSameFile, FExecuteAction::CreateLambda([this] { ReimportMode = EWaveEditorReimportMode::SameFile; }), FCanExecuteAction::CreateLambda([this] { return CanExecuteReimport(); }), FIsActionChecked::CreateLambda([this] {return ReimportMode == EWaveEditorReimportMode::SameFile; }))
1606 Вызывает ToolkitCommands->MapAction( Commands.ReimportModeSameFileOverwriteTransformations, FExecuteAction::CreateLambda([this] { ReimportMode = EWaveEditorReimportMode::SameFileOverwrite; }), FCanExecuteAction::CreateLambda([this] { return CanExecuteReimport(); }), FIsActionChecked::CreateLambda([this] {return ReimportMode == EWaveEditorReimportMode::SameFileOverwrite; }))
1612 Вызывает ToolkitCommands->MapAction( Commands.ReimportModeNewFile, FExecuteAction::CreateLambda([this] { ReimportMode = EWaveEditorReimportMode::SelectFile; }), FCanExecuteAction::CreateLambda([this] { return CanExecuteReimport(); }), FIsActionChecked::CreateLambda([this] { return ReimportMode == EWaveEditorReimportMode::SelectFile; }))
1618 Вызывает ToolkitCommands->MapAction( Commands.ToggleFadeIn, FExecuteAction::CreateSP(this, &FWaveformEditor::ToggleFadeIn), FCanExecuteAction::CreateSP(this, &FWaveformEditor::CanFadeIn))
1623 Вызывает ToolkitCommands->MapAction( Commands.FadeInLinear, FExecuteAction::CreateLambda([this] { FadeInType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]; }), FCanExecuteAction::CreateLambda([this] { return true; }), FIsActionChecked::CreateLambda([this] { return FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]; }))
1632 Вызывает ToolkitCommands->MapAction( Commands.FadeInExponential, FExecuteAction::CreateLambda([this] { FadeInType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]; }), FCanExecuteAction::CreateLambda([this] { return true; }), FIsActionChecked::CreateLambda([this] { return FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]; }))
1641 Вызывает ToolkitCommands->MapAction( Commands.FadeInLogarithmic, FExecuteAction::CreateLambda([this] { FadeInType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]; }), FCanExecuteAction::CreateLambda([this] { return true; }), FIsActionChecked::CreateLambda([this] { return FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]; }))
1650 Вызывает ToolkitCommands->MapAction( Commands.FadeInSigmoid, FExecuteAction::CreateLambda([this] { FadeInType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]; }), FCanExecuteAction::CreateLambda([this] { return true; }), FIsActionChecked::CreateLambda([this] { return FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]; }))
1659 Вызывает ToolkitCommands->MapAction( Commands.ToggleFadeOut, FExecuteAction::CreateSP(this, &FWaveformEditor::ToggleFadeOut), FCanExecuteAction::CreateSP(this, &FWaveformEditor::CanFadeOut))
1664 Вызывает ToolkitCommands->MapAction( Commands.FadeOutLinear, FExecuteAction::CreateLambda([this] { FadeOutType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]; }), FCanExecuteAction::CreateLambda([this] {return true; }), FIsActionChecked::CreateLambda([this] {return FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]; }))
1673 Вызывает ToolkitCommands->MapAction( Commands.FadeOutExponential, FExecuteAction::CreateLambda([this] { FadeOutType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]; }), FCanExecuteAction::CreateLambda([this] {return true; }), FIsActionChecked::CreateLambda([this] {return FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]; }))
1682 Вызывает ToolkitCommands->MapAction( Commands.FadeOutLogarithmic, FExecuteAction::CreateLambda([this] { FadeOutType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]; }), FCanExecuteAction::CreateLambda([this] {return true; }), FIsActionChecked::CreateLambda([this] {return FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]; }))
1691 Вызывает ToolkitCommands->MapAction( Commands.FadeOutSigmoid, FExecuteAction::CreateLambda([this] { FadeOutType = UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]; }), FCanExecuteAction::CreateLambda([this] {return true; }), FIsActionChecked::CreateLambda([this] {return FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]; }))
1700 Вызывает ToolkitCommands->MapAction( Commands.LeftBoundsIncrease, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandleIncrement); }))
1704 Вызывает ToolkitCommands->MapAction( Commands.LeftBoundsDecrease, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandleDecrement); }))
1708 Вызывает ToolkitCommands->MapAction( Commands.RightBoundsIncrease, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::RightHandleIncrement); }))
1712 Вызывает ToolkitCommands->MapAction( Commands.RightBoundsDecrease, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::RightHandleDecrement); }))
1716 Вызывает ToolkitCommands->MapAction( Commands.LeftBoundsNextZeroCrossing, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandleNextZeroCrossing); }))
1720 Вызывает ToolkitCommands->MapAction( Commands.LeftBoundsPreviousZeroCrossing, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandlePreviousZeroCrossing); }))
1724 Вызывает ToolkitCommands->MapAction( Commands.RightBoundsNextZeroCrossing, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::RightHandleNextZeroCrossing); }))
1728 Вызывает ToolkitCommands->MapAction( Commands.RightBoundsPreviousZeroCrossing, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::RightHandlePreviousZeroCrossing); }))
1732 Вызывает ToolkitCommands->MapAction( Commands.BoundsIncrementIncrease, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::IncreaseIncrement); }))
1736 Вызывает ToolkitCommands->MapAction( Commands.BoundsIncrementDecrease, FExecuteAction::CreateLambda([this] { ModifyMarkerLoopRegion(ELoopModificationControls::DecreaseIncrement); }))
1740 Вызывает ToolkitCommands->MapAction( Commands.SelectNextLoop, FExecuteAction::CreateLambda([this] { CycleMarkerLoopRegion(ELoopModificationControls::SelectNextLoop); }))
1744 Вызывает ToolkitCommands->MapAction( Commands.SelectPreviousLoop, FExecuteAction::CreateLambda([this] { CycleMarkerLoopRegion(ELoopModificationControls::SelectPreviousLoop); }))
1748 Вызывает ToolkitCommands->MapAction( Commands.CreateMarker, FExecuteAction::CreateLambda([this] { FWaveformEditor::CreateMarker(false); }))
1752 Вызывает ToolkitCommands->MapAction( Commands.CreateLoopRegion, FExecuteAction::CreateLambda([this] { FWaveformEditor::CreateMarker(true); }))
1756 Вызывает ToolkitCommands->MapAction( Commands.DeleteMarker, FExecuteAction::CreateSP(this, &FWaveformEditor::DeleteMarker))
1760 Вызывает ToolkitCommands->MapAction( Commands.SkipToNextMarker, FExecuteAction::CreateSP(this, &FWaveformEditor::SkipToNextMarker))
1764 Вызывает ToolkitCommands->MapAction( Commands.SkipToNextZeroCrossing, FExecuteAction::CreateSP(this, &FWaveformEditor::SkipToNextZeroCrossing))
1768 Возвращает true
```

<a id="sym-184439"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1402

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1585 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1402
```

Лямбда AST · строки 1585–1585

```
1585 Захват лямбды — [this]
1585 Операция — (WaveWriter->SetExportChannelsFormat(WaveformEditorWaveWriter::EChannelFormat::Mono))
```

<a id="sym-184440"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1502

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1586 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1502
```

Лямбда AST · строки 1586–1586

```
1586 Захват лямбды — [this]
1586 Возвращает WaveWriter.IsValid()
```

<a id="sym-184441"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1602

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1587 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1602
```

Лямбда AST · строки 1587–1587

```
1587 Захват лямбды — [this]
1587 Возвращает WaveWriter->GetExportChannelsFormat() == WaveformEditorWaveWriter::EChannelFormat::Mono
```

<a id="sym-184442"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1702

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1591 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1702
```

Лямбда AST · строки 1591–1591

```
1591 Захват лямбды — [this]
1591 Операция — (WaveWriter->SetExportChannelsFormat(WaveformEditorWaveWriter::EChannelFormat::Stereo))
```

<a id="sym-184443"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1802

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1592 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1802
```

Лямбда AST · строки 1592–1592

```
1592 Захват лямбды — [this]
1592 Возвращает WaveWriter.IsValid()
```

<a id="sym-184444"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1902

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1593 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1902
```

Лямбда AST · строки 1593–1593

```
1593 Захват лямбды — [this]
1593 Возвращает WaveWriter->GetExportChannelsFormat() == WaveformEditorWaveWriter::EChannelFormat::Stereo
```

<a id="sym-184445"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1a02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1602 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1a02
```

Лямбда AST · строки 1602–1602

```
1602 Захват лямбды — [this]
1602 Записывает в ReimportMode значение EWaveEditorReimportMode::SameFile
```

<a id="sym-184446"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1b02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1603 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1b02
```

Лямбда AST · строки 1603–1603

```
1603 Захват лямбды — [this]
1603 Возвращает CanExecuteReimport()
```

<a id="sym-184447"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1c02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1604 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1c02
```

Лямбда AST · строки 1604–1604

```
1604 Захват лямбды — [this]
1604 Возвращает ReimportMode == EWaveEditorReimportMode::SameFile
```

<a id="sym-184448"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1d02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1608 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1d02
```

Лямбда AST · строки 1608–1608

```
1608 Захват лямбды — [this]
1608 Записывает в ReimportMode значение EWaveEditorReimportMode::SameFileOverwrite
```

<a id="sym-184449"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1e02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1609 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1e02
```

Лямбда AST · строки 1609–1609

```
1609 Захват лямбды — [this]
1609 Возвращает CanExecuteReimport()
```

<a id="sym-184450"></a>

## FWaveformEditor::BindCommands::__anon2b7552af1f02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1610 · function

```
FWaveformEditor::BindCommands::__anon2b7552af1f02
```

Лямбда AST · строки 1610–1610

```
1610 Захват лямбды — [this]
1610 Возвращает ReimportMode == EWaveEditorReimportMode::SameFileOverwrite
```

<a id="sym-184451"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2002

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1614 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2002
```

Лямбда AST · строки 1614–1614

```
1614 Захват лямбды — [this]
1614 Записывает в ReimportMode значение EWaveEditorReimportMode::SelectFile
```

<a id="sym-184452"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1615 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2102
```

Лямбда AST · строки 1615–1615

```
1615 Захват лямбды — [this]
1615 Возвращает CanExecuteReimport()
```

<a id="sym-184453"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1616 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2202
```

Лямбда AST · строки 1616–1616

```
1616 Захват лямбды — [this]
1616 Возвращает ReimportMode == EWaveEditorReimportMode::SelectFile
```

<a id="sym-184454"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2302

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1626 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2302
```

Лямбда AST · строки 1626–1628

```
1625 Захват лямбды — [this]
1627 Записывает в FadeInType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]
```

<a id="sym-184455"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2402

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1629 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2402
```

Лямбда AST · строки 1629–1629

```
1629 Захват лямбды — [this]
1629 Возвращает true
```

<a id="sym-184456"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2502

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1630 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2502
```

Лямбда AST · строки 1630–1630

```
1630 Захват лямбды — [this]
1630 Возвращает FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]
```

<a id="sym-184457"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2602

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1635 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2602
```

Лямбда AST · строки 1635–1637

```
1634 Захват лямбды — [this]
1636 Записывает в FadeInType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]
```

<a id="sym-184458"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2702

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1638 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2702
```

Лямбда AST · строки 1638–1638

```
1638 Захват лямбды — [this]
1638 Возвращает true
```

<a id="sym-184459"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2802

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1639 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2802
```

Лямбда AST · строки 1639–1639

```
1639 Захват лямбды — [this]
1639 Возвращает FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]
```

<a id="sym-184460"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2902

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1644 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2902
```

Лямбда AST · строки 1644–1646

```
1643 Захват лямбды — [this]
1645 Записывает в FadeInType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]
```

<a id="sym-184461"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2a02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1647 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2a02
```

Лямбда AST · строки 1647–1647

```
1647 Захват лямбды — [this]
1647 Возвращает true
```

<a id="sym-184462"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2b02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1648 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2b02
```

Лямбда AST · строки 1648–1648

```
1648 Захват лямбды — [this]
1648 Возвращает FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]
```

<a id="sym-184463"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2c02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1653 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2c02
```

Лямбда AST · строки 1653–1655

```
1652 Захват лямбды — [this]
1654 Записывает в FadeInType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]
```

<a id="sym-184464"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2d02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1656 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2d02
```

Лямбда AST · строки 1656–1656

```
1656 Захват лямбды — [this]
1656 Возвращает true
```

<a id="sym-184465"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2e02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1657 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2e02
```

Лямбда AST · строки 1657–1657

```
1657 Захват лямбды — [this]
1657 Возвращает FadeInType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]
```

<a id="sym-184466"></a>

## FWaveformEditor::BindCommands::__anon2b7552af2f02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1667 · function

```
FWaveformEditor::BindCommands::__anon2b7552af2f02
```

Лямбда AST · строки 1667–1669

```
1666 Захват лямбды — [this]
1668 Записывает в FadeOutType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]
```

<a id="sym-184467"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3002

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1670 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3002
```

Лямбда AST · строки 1670–1670

```
1670 Захват лямбды — [this]
1670 Возвращает true
```

<a id="sym-184468"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1671 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3102
```

Лямбда AST · строки 1671–1671

```
1671 Захват лямбды — [this]
1671 Возвращает FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Linear]
```

<a id="sym-184469"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1676 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3202
```

Лямбда AST · строки 1676–1678

```
1675 Захват лямбды — [this]
1677 Записывает в FadeOutType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]
```

<a id="sym-184470"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3302

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1679 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3302
```

Лямбда AST · строки 1679–1679

```
1679 Захват лямбды — [this]
1679 Возвращает true
```

<a id="sym-184471"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3402

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1680 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3402
```

Лямбда AST · строки 1680–1680

```
1680 Захват лямбды — [this]
1680 Возвращает FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Exponential]
```

<a id="sym-184472"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3502

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1685 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3502
```

Лямбда AST · строки 1685–1687

```
1684 Захват лямбды — [this]
1686 Записывает в FadeOutType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]
```

<a id="sym-184473"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3602

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1688 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3602
```

Лямбда AST · строки 1688–1688

```
1688 Захват лямбды — [this]
1688 Возвращает true
```

<a id="sym-184474"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3702

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1689 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3702
```

Лямбда AST · строки 1689–1689

```
1689 Захват лямбды — [this]
1689 Возвращает FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Logarithmic]
```

<a id="sym-184475"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3802

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1694 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3802
```

Лямбда AST · строки 1694–1696

```
1693 Захват лямбды — [this]
1695 Записывает в FadeOutType значение UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]
```

<a id="sym-184476"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3902

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1697 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3902
```

Лямбда AST · строки 1697–1697

```
1697 Захват лямбды — [this]
1697 Возвращает true
```

<a id="sym-184477"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3a02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1698 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3a02
```

Лямбда AST · строки 1698–1698

```
1698 Захват лямбды — [this]
1698 Возвращает FadeOutType == UWaveformTransformationFade::FadeModeToFadeFunctionMap[EWaveEditorTransformationFadeMode::Sigmoid]
```

<a id="sym-184478"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3b02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1702 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3b02
```

Лямбда AST · строки 1702–1702

```
1702 Захват лямбды — [this]
1702 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandleIncrement)
```

<a id="sym-184479"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3c02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1706 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3c02
```

Лямбда AST · строки 1706–1706

```
1706 Захват лямбды — [this]
1706 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandleDecrement)
```

<a id="sym-184480"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3d02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1710 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3d02
```

Лямбда AST · строки 1710–1710

```
1710 Захват лямбды — [this]
1710 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::RightHandleIncrement)
```

<a id="sym-184481"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3e02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1714 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3e02
```

Лямбда AST · строки 1714–1714

```
1714 Захват лямбды — [this]
1714 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::RightHandleDecrement)
```

<a id="sym-184482"></a>

## FWaveformEditor::BindCommands::__anon2b7552af3f02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1718 · function

```
FWaveformEditor::BindCommands::__anon2b7552af3f02
```

Лямбда AST · строки 1718–1718

```
1718 Захват лямбды — [this]
1718 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandleNextZeroCrossing)
```

<a id="sym-184483"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4002

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1722 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4002
```

Лямбда AST · строки 1722–1722

```
1722 Захват лямбды — [this]
1722 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::LeftHandlePreviousZeroCrossing)
```

<a id="sym-184484"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1726 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4102
```

Лямбда AST · строки 1726–1726

```
1726 Захват лямбды — [this]
1726 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::RightHandleNextZeroCrossing)
```

<a id="sym-184485"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1730 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4202
```

Лямбда AST · строки 1730–1730

```
1730 Захват лямбды — [this]
1730 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::RightHandlePreviousZeroCrossing)
```

<a id="sym-184486"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4302

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1734 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4302
```

Лямбда AST · строки 1734–1734

```
1734 Захват лямбды — [this]
1734 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::IncreaseIncrement)
```

<a id="sym-184487"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4402

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1738 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4402
```

Лямбда AST · строки 1738–1738

```
1738 Захват лямбды — [this]
1738 Вызывает ModifyMarkerLoopRegion(ELoopModificationControls::DecreaseIncrement)
```

<a id="sym-184488"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4502

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1742 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4502
```

Лямбда AST · строки 1742–1742

```
1742 Захват лямбды — [this]
1742 Вызывает CycleMarkerLoopRegion(ELoopModificationControls::SelectNextLoop)
```

<a id="sym-184489"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4602

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1746 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4602
```

Лямбда AST · строки 1746–1746

```
1746 Захват лямбды — [this]
1746 Вызывает CycleMarkerLoopRegion(ELoopModificationControls::SelectPreviousLoop)
```

<a id="sym-184490"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4702

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1750 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4702
```

Лямбда AST · строки 1750–1750

```
1750 Захват лямбды — [this]
1750 Вызывает FWaveformEditor::CreateMarker(false)
```

<a id="sym-184491"></a>

## FWaveformEditor::BindCommands::__anon2b7552af4802

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1754 · function

```
FWaveformEditor::BindCommands::__anon2b7552af4802
```

Лямбда AST · строки 1754–1754

```
1754 Захват лямбды — [this]
1754 Вызывает FWaveformEditor::CreateMarker(true)
```

<a id="sym-184492"></a>

## FWaveformEditor::GetEditorName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1772 · function

```
FName FWaveformEditor::GetEditorName() const
```

AST · строки 1772–1775

```
1774 Возвращает EditorName
```

<a id="sym-184493"></a>

## FWaveformEditor::GetToolkitFName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1777 · function

```
FName FWaveformEditor::GetToolkitFName() const
```

AST · строки 1777–1780

```
1779 Возвращает ToolkitFName
```

<a id="sym-184494"></a>

## FWaveformEditor::GetBaseToolkitName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1782 · function

```
FText FWaveformEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Waveform Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1782–1785

```
1784 Возвращает LOCTEXT("AppLabel", "Waveform Editor")
```

<a id="sym-184495"></a>

## FWaveformEditor::GetVisibilityWhileAssetCompiling

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1787 · function

```
EVisibility FWaveformEditor::GetVisibilityWhileAssetCompiling() const
```

AST · строки 1787–1790

```
1789 Возвращает EVisibility::Visible
```

<a id="sym-184496"></a>

## FWaveformEditor::GetWorldCentricTabPrefix

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1792 · function

```
FString FWaveformEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1792–1795

```
1794 Возвращает LOCTEXT("WorldCentricTabPrefix", "Waveform Editor").ToString()
```

<a id="sym-184497"></a>

## FWaveformEditor::GetWorldCentricTabColorScale

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1797 · function

```
FLinearColor FWaveformEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1797–1800

```
1799 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-184498"></a>

## FWaveformEditor::OnAssetReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1802 · function

```
void FWaveformEditor::OnAssetReimport(UObject * ReimportedObject,bool bSuccessfullReimport)
```

AST · строки 1802–1829

```
1804 Если (!bSuccessfullReimport)
1806   Завершает вызов без значения
1809 Если (ReimportedObject->IsA<USoundWave>() && ReimportedObject->GetPathName() == SoundWave->GetPathName())
1811   Вызывает check(SoundWave)
1816   Записывает в TransformationChainConfig значение SoundWave->UpdateTransformations()
1817   Вызывает CreateWaveformView()
1819   Вызывает check(WaveformView.DataProvider)
1820   Вызывает check(WaveformView.ViewWidget)
1821   Вызывает WaveformView.DataProvider->RequestSequenceView(TransportCoordinator->GetDisplayRange())
1822   Вызывает WaveformView.ViewWidget->SetPlayheadRatio(TransportCoordinator->GetFocusPoint())
1824   Если (TSharedPtr<SDockTab> LiveTab = this->TabManager->FindExistingLiveTab(WaveformDisplayTabId))
1826     Вызывает LiveTab->SetContent(WaveformView.ViewWidget.ToSharedRef())
```

<a id="sym-184499"></a>

## FWaveformEditor::NotifyPreChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1832 · function

```
void FWaveformEditor::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 1832–1836

```
1834 Вызывает check(TransportController != nullptr)
1835 Записывает в bWasPlayingBeforeChange значение TransportController->IsPlaying()
```

<a id="sym-184500"></a>

## FWaveformEditor::NotifyPostChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1838 · function

```
void FWaveformEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 1838–1929

```
1840 Объявляет — TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* PropertyNode = PropertyThatChanged->GetActiveMemberNode();
1842 Если (!PropertyNode)
1844   Завершает вызов без значения
1847 Объявляет — bool bIsTransformation = false;
1849 Тело цикла — do
1851   Обновляет bIsTransformation операцией |= с PropertyNode->GetValue()->GetName() == TEXT("Transformations")
1852   Записывает в PropertyNode значение PropertyNode->GetPrevNode()
1849 Условие продолжения — (PropertyNode != nullptr)
1855 Если (!bIsTransformation)
1857   Завершает вызов без значения
1860 Объявляет — const bool bIsInteractive = (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive);
1862 Если (bIsInteractive)
1864   Записывает в bIsInteractingWithTransformations значение true
1866   Если (TransportController->IsPlaying() || TransportController->IsPaused())
1868     Записывает в TransformInteractionPlayState значение AudioComponent->GetPlayState()
1869     Записывает в PlaybackTimeBeforeTransformInteraction значение LastReceivedPlaybackPercent * (TransformationChainConfig.EndTime - TransformationChainConfig.StartTime)
1870     Записывает в StartTimeBeforeTransformInteraction значение TransformationChainConfig.StartTime
1871     Вызывает AudioComponent->Stop()
1872     Записывает в bWasPlayingBeforeChange значение false
1876 Объявляет — const bool bUpdateTransformationChain = PropertyChangedEvent.GetPropertyName() == TEXT("Transformations");
1877 Если (bUpdateTransformationChain)
1879   Вызывает WaveformView.DataProvider->GenerateLayersChain()
1883 Если (bIsInteractive)
1885   Вызывает UpdateRenderElements()
1887 Иначе
1890   Записывает в bDeferredRenderUpdatePending значение false
1891   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(DeferredRenderTickerHandle)
1892   Записывает в DeferredRenderTickerHandle значение FTSTicker::FDelegateHandle()
1893   Вызывает WaveformView.DataProvider->UpdateRenderElements()
1896 Записывает в TransformationChainConfig значение SoundWave->GetTransformationChainConfig()
1898 Объявляет — TWeakPtr<FWaveformEditor> WeakWaveformEditor = SharedThis(this);
1899 Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation();
1901 Если (MarkerTransformation != nullptr)
1903   Если (!bCueChangeRegisteredByWaveformEditor)
1905     Вызывает MarkerTransformation->Markers->CueChanged.BindLambda([WeakWaveformEditor]() { if (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin()) { PinnedEditor->RegenerateTransformations(); } })
1913     Записывает в bCueChangeRegisteredByWaveformEditor значение true
1916 Иначе
1918   Записывает в bCueChangeRegisteredByWaveformEditor значение false
1919   Записывает в bMarkerTransformationIsActive значение false
1922 Вызывает BindDelegatesForActiveTransformations()
1924 Вызывает UpdateTransportState()
1926 Записывает в bIsInteractingWithTransformations значение false
1928 Вызывает PromptToChangeCuePointOrigin()
```

<a id="sym-184501"></a>

## FWaveformEditor::NotifyPostChange::__anon2b7552af4902

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1906 · function

```
FWaveformEditor::NotifyPostChange::__anon2b7552af4902()
```

Лямбда AST · строки 1906–1911

```
1905 Захват лямбды — [WeakWaveformEditor]
1907 Если (TSharedPtr<FWaveformEditor> PinnedEditor = WeakWaveformEditor.Pin())
1909   Вызывает PinnedEditor->RegenerateTransformations()
```

<a id="sym-184502"></a>

## FWaveformEditor::UpdateTransportState

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 1931 · function

```
void FWaveformEditor::UpdateTransportState()
```

AST · строки 1931–1998

```
1933 Если (!TransportController->IsPlaying())
1936   Объявляет — const float TransformationDuration = TransformationChainConfig.EndTime - TransformationChainConfig.StartTime;
1940   Если ((PlaybackTimeBeforeTransformInteraction + StartTimeBeforeTransformInteraction - TransformationChainConfig.StartTime <= 0) || (TransformationDuration > 0.0f && PlaybackTimeBeforeTransformInteraction + StartTimeBeforeTransformInteraction - TransformationChainConfig.StartTime >= TransformationDuration))
1943     Записывает в PlaybackTimeBeforeTransformInteraction значение 0
1944     Записывает в StartTimeBeforeTransformInteraction значение TransformationChainConfig.StartTime
1946   Объявляет — const float StartTimeDifference = StartTimeBeforeTransformInteraction - TransformationChainConfig.StartTime;
1947   Объявляет — const float AdjustedPlaybackTime = PlaybackTimeBeforeTransformInteraction + StartTimeDifference;
1949   Выбор ветви — switch (TransformInteractionPlayState)
1951     Ветка EAudioComponentPlayState::Playing
1952       Вызывает TransportController->Play(AdjustedPlaybackTime)
1953       Записывает в TransformInteractionPlayState значение EAudioComponentPlayState::Stopped
1954       Выходит из ближайшего цикла или switch — break;
1955     Ветка EAudioComponentPlayState::Paused
1956       Записывает в TransformInteractionPlayState значение EAudioComponentPlayState::Stopped
1957     Ветка EAudioComponentPlayState::Stopped
1960       Если (!TransportCoordinator->IsScrubbing() && !TransportCoordinator->IsScrolling())
1962         Вызывает check(SoundWave->GetImportedSampleRate() > 0)
1963         Объявляет — const float PlayheadTime = static_cast<float>(WaveformView.ViewWidget->GetPlayheadFramePosition()) / static_cast<float>(SoundWave->GetImportedSampleRate());
1966         Если (PlayheadTime > TransformationChainConfig.EndTime)
1968           Вызывает TransportController->CacheStartTime(TransformationChainConfig.EndTime - TransformationChainConfig.StartTime)
1969           Вызывает TransportCoordinator->SetProgressRatio(1.0f)
1972           Записывает в StartTimeBeforeTransformInteraction значение TransformationChainConfig.EndTime
1974         Иначе
1974           Если (PlayheadTime < TransformationChainConfig.StartTime)
1976             Объявляет — const float CachedAudioStartTimeAsPercentage = TransportController->GetCachedAudioStartTimeAsPercentage();
1977             Вызывает TransportCoordinator->SetProgressRatio(CachedAudioStartTimeAsPercentage)
1979           Иначе
1981             Вызывает TransportController->CacheStartTime(AdjustedPlaybackTime)
1984       Иначе
1986         Вызывает TransportController->CacheStartTime(AdjustedPlaybackTime)
1988       Выходит из ближайшего цикла или switch — break;
1989     Ветка default
1990       Выходит из ближайшего цикла или switch — break;
1993   Если (bWasPlayingBeforeChange)
1995     Вызывает AudioComponent->Play()
```

<a id="sym-184503"></a>

## FWaveformEditor::UpdateSoundWaveProperties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2001 · function

```
void FWaveformEditor::UpdateSoundWaveProperties()
```

AST · строки 2001–2028

```
2003 Вызывает check(SoundWave)
2004 Вызывает check(WaveformView.DataProvider)
2006 Объявляет — const TArray<float>& TransformedPCMData = WaveformView.DataProvider->GetTransformedPCMData();
2007 Объявляет — const uint32 SampleRate = TransformationChainConfig.SampleRate != 0 ? TransformationChainConfig.SampleRate : SoundWave->GetImportedSampleRate();
2010 Если (TransformedPCMData.IsEmpty() || SampleRate == 0)
2012   Завершает вызов без значения
2015 Объявляет — const int64 StartSample = FMath::RoundToInt64(TransformationChainConfig.StartTime * SampleRate * TransformationChainConfig.NumChannels);
2016 Объявляет — const int64 EndSample = FMath::RoundToInt64(TransformationChainConfig.EndTime * SampleRate * TransformationChainConfig.NumChannels);
2018 Объявляет — const Audio::FAlignedFloatBuffer AudioBuffer(TransformedPCMData.GetData() + StartSample, FMath::Clamp(EndSample - StartSample, 0, TransformedPCMData.Num() - StartSample));
2020 Объявляет — const float SamplePeakDB = WaveformAudioAnalysis::GetPeakSampleValue(AudioBuffer);
2021 Объявляет — const float LUFS = WaveformAudioAnalysis::GetLUFS(AudioBuffer, SampleRate, TransformationChainConfig.NumChannels);
2023 Вызывает SoundWave->SetLoudnessValues(LUFS, SamplePeakDB)
2027 Вызывает IAssetRegistry::GetChecked().AssetUpdateTags(SoundWave, EAssetRegistryTagsCaller::FullUpdate)
```

<a id="sym-184504"></a>

## FWaveformEditor::PostUndo

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2031 · function

```
void FWaveformEditor::PostUndo(bool bSuccess)
```

AST · строки 2031–2050

```
2033 Если (bSuccess)
2035   Вызывает WaveformView.DataProvider->GenerateLayersChain()
2036   Вызывает WaveformView.DataProvider->UpdateRenderElements()
2038   Объявляет — TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation = GetMarkerTransformation();
2040   Если (MarkerTransformation != nullptr && !bCueChangeRegisteredByWaveformEditor)
2042     Вызывает MarkerTransformation->Markers->CueChanged.BindLambda([this]() { RegenerateTransformations(); })
2043     Записывает в bCueChangeRegisteredByWaveformEditor значение true
2045   Иначе
2045     Если (MarkerTransformation == nullptr)
2047       Записывает в bCueChangeRegisteredByWaveformEditor значение false
```

<a id="sym-184505"></a>

## FWaveformEditor::PostUndo::__anon2b7552af4a02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2042 · function

```
FWaveformEditor::PostUndo::__anon2b7552af4a02()
```

Лямбда AST · строки 2042–2042

```
2042 Захват лямбды — [this]
2042 Вызывает RegenerateTransformations()
```

<a id="sym-184506"></a>

## FWaveformEditor::PostRedo

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2052 · function

```
void FWaveformEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 2052–2055

```
2054 Вызывает PostUndo(bSuccess)
```

<a id="sym-184507"></a>

## FWaveformEditor::MatchesContext

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2057 · function

```
bool FWaveformEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 2057–2072

```
2059 Объявляет — bool bShouldUndo = false;
2060 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjectContexts)
2062   Если (const UObject* Object = TransactionObjectPair.Key)
2064     Если (const UClass* ObjectClass = Object->GetClass())
2066       Обновляет bShouldUndo операцией |= с ObjectClass->IsChildOf(UWaveformTransformationBase::StaticClass()) || ObjectClass->IsChildOf(USoundWave::StaticClass())
2071 Возвращает bShouldUndo
```

<a id="sym-184508"></a>

## FWaveformEditor::InitToolMenuContext

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2074 · function

```
void FWaveformEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 2074–2081

```
2076 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
2078 Объявляет — UWaveformEditorToolMenuContext* Context = NewObject<UWaveformEditorToolMenuContext>();
2079 Записывает в Context->WaveformEditor значение SharedThis(this)
2080 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-184509"></a>

## FWaveformEditor::ExportWaveform

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2083 · function

```
void FWaveformEditor::ExportWaveform(bool bIsAsync)
```

AST · строки 2083–2087

```
2085 Вызывает check(WaveWriter)
2086 Вызывает WaveWriter->ExportTransformedWaveform(bIsAsync)
```

<a id="sym-184510"></a>

## FWaveformEditor::CreateDetailsViews

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2089 · function

```
bool FWaveformEditor::CreateDetailsViews()
```

AST · строки 2089–2115

```
2091 Если (!ensure(SoundWave))
2093   Вызывает UE_LOGF(LogWaveformEditor, Warning, "Trying to setup wav editor properties view from a null SoundWave")
2094   Возвращает false
2097 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
2098 Объявляет — FDetailsViewArgs Args;
2099 Записывает в Args.bHideSelectionTip значение true
2100 Записывает в Args.NotifyHook значение this
2102 Записывает в PropertiesDetails значение PropertyModule.CreateDetailView(Args)
2103 Вызывает PropertiesDetails->SetObject(SoundWave)
2105 Записывает в TransformationsDetails значение PropertyModule.CreateDetailView(Args)
2106 Объявляет — FOnGetDetailCustomizationInstance TransformationsDetailsCustomizationInstance = FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FWaveformTransformationsDetailsCustomization>(); } );
2111 Вызывает TransformationsDetails->RegisterInstancedCustomPropertyLayout(SoundWave->GetClass(), TransformationsDetailsCustomizationInstance)
2112 Вызывает TransformationsDetails->SetObject(SoundWave)
2114 Возвращает true
```

<a id="sym-184511"></a>

## FWaveformEditor::CreateDetailsViews::__anon2b7552af4b02

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2106 · function

```
FWaveformEditor::CreateDetailsViews::__anon2b7552af4b02()
```

Лямбда AST · строки 2106–2108

```
2106 Захват лямбды — []
2107 Возвращает MakeShared<FWaveformTransformationsDetailsCustomization>()
```

<a id="sym-184512"></a>

## FWaveformEditor::SpawnTab_WaveformDisplay

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2117 · function

```
TSharedRef<SDockTab> FWaveformEditor::SpawnTab_WaveformDisplay(const FSpawnTabArgs & Args)
```

AST · строки 2117–2126

```
2119 Вызывает check(Args.GetTabId() == WaveformDisplayTabId)
2121 Возвращает SNew(SDockTab) .Label(LOCTEXT("WaveformDisplayTitle", "Waveform Display")) [ WaveformView.ViewWidget.ToSharedRef() ]
```

<a id="sym-184513"></a>

## FWaveformEditor::SetupStandaloneLayout

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2128 · function

```
const TSharedRef<FTabManager::FLayout> FWaveformEditor::SetupStandaloneLayout()
```

AST · строки 2128–2157

```
2130 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_WaveformEditor_v2") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ->AddTab(TransformationsTabId, ETabState::OpenedTab) ->SetForegroundTab(PropertiesTabId) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(WaveformDisplayTabId, ETabState::OpenedTab) ) ) );
2156 Возвращает StandaloneDefaultLayout
```

<a id="sym-184514"></a>

## FWaveformEditor::SpawnTab_Properties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2159 · function

```
TSharedRef<SDockTab> FWaveformEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 2159–2168

```
2161 Вызывает check(Args.GetTabId() == PropertiesTabId)
2163 Возвращает SNew(SDockTab) .Label(LOCTEXT("SoundWaveDetailsTitle", "Details")) [ PropertiesDetails.ToSharedRef() ]
```

<a id="sym-184515"></a>

## FWaveformEditor::SpawnTab_Transformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2170 · function

```
TSharedRef<SDockTab> FWaveformEditor::SpawnTab_Transformations(const FSpawnTabArgs & Args)
```

AST · строки 2170–2179

```
2172 Вызывает check(Args.GetTabId() == TransformationsTabId)
2174 Возвращает SNew(SDockTab) .Label(LOCTEXT("SoundWaveProcessingTitle", "Processing")) [ TransformationsDetails.ToSharedRef() ]
```

<a id="sym-184516"></a>

## FWaveformEditor::CreateWaveformView

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2181 · function

```
bool FWaveformEditor::CreateWaveformView()
```

AST с фрагментами · строки 2181–2204

```
2183 Если (!ensure(SoundWave))
2185   Вызывает UE_LOGF(LogWaveformEditor, Warning, "Trying to setup waveform panel from a null SoundWave")
2186   Возвращает false
2189 Если (WaveformView.IsValid())
2191   Вызывает RemoveWaveformViewDelegates(*WaveformView.DataProvider, *WaveformView.ViewWidget)
2194 Записывает в WaveformView значение FTransformedWaveformViewFactory::Get().GetTransformedView(SoundWave, TransportCoordinator.ToSharedRef(), this, ZoomManager)
2196 Вызывает check(ZoomManager)
2198 Вызывает BindWaveformViewDelegates(*WaveformView.DataProvider, *WaveformView.ViewWidget)
2200 Вызывает ZoomManager->OnZoomRatioChanged.AddSP(TransportCoordinator.ToSharedRef(), &FSparseSampledSequenceTransportCoordinator::SetZoomRatio)
2201 Вызывает TransportCoordinator->OnDisplayRangeUpdated.AddSP(this, &FWaveformEditor::HandleDisplayRangeUpdate)
2203 Возвращает WaveformView.IsValid()
```

<a id="sym-184517"></a>

## FWaveformEditor::BindWaveformViewDelegates

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2206 · function

```
void FWaveformEditor::BindWaveformViewDelegates(FWaveformEditorSequenceDataProvider & ViewDataProvider,STransformedWaveformViewPanel & ViewWidget)
```

AST с фрагментами · строки 2206–2212

```
2208 Вызывает check(TransportCoordinator)
2210 Вызывает ViewDataProvider.OnRenderElementsUpdated.AddSP(this, &FWaveformEditor::HandleRenderDataUpdate)
2211 Вызывает TransportCoordinator->OnFocusPointMoved.AddSP(&ViewWidget, &STransformedWaveformViewPanel::SetPlayheadRatio)
```

<a id="sym-184518"></a>

## FWaveformEditor::RemoveWaveformViewDelegates

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2214 · function

```
void FWaveformEditor::RemoveWaveformViewDelegates(FWaveformEditorSequenceDataProvider & ViewDataProvider,STransformedWaveformViewPanel & ViewWidget)
```

AST с фрагментами · строки 2214–2220

```
2216 Вызывает check(TransportCoordinator)
2218 Вызывает ViewDataProvider.OnRenderElementsUpdated.RemoveAll(this)
2219 Вызывает TransportCoordinator->OnFocusPointMoved.RemoveAll(&ViewWidget)
```

<a id="sym-184519"></a>

## FWaveformEditor::CreateTransportCoordinator

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2222 · function

```
bool FWaveformEditor::CreateTransportCoordinator()
```

AST · строки 2222–2228

```
2224 Записывает в TransportCoordinator значение MakeShared<FSparseSampledSequenceTransportCoordinator>()
2225 Вызывает TransportCoordinator->OnDisplayRangeUpdated.AddSP(this, &FWaveformEditor::HandleDisplayRangeUpdate)
2227 Возвращает TransportCoordinator != nullptr
```

<a id="sym-184520"></a>

## FWaveformEditor::HandlePlaybackPercentageChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2230 · function

```
void FWaveformEditor::HandlePlaybackPercentageChange(const UAudioComponent * InComponent,const USoundWave * InSoundWave,const float InPlaybackPercentage)
```

AST · строки 2230–2245

```
2232 Объявляет — const bool bIsStopped = AudioComponent->GetPlayState() == EAudioComponentPlayState::Stopped;
2233 Объявляет — const bool bIsPaused = AudioComponent->GetPlayState() == EAudioComponentPlayState::Paused;
2234 Объявляет — const bool bPropagatePercentage = !bIsStopped && !bIsPaused;
2235 Записывает в LastReceivedPlaybackPercent значение InPlaybackPercentage
2237 Если (InComponent == AudioComponent && bPropagatePercentage)
2239   Если (TransportCoordinator.IsValid())
2241     Объявляет — const float ClampedPlayBackPercentage = FGenericPlatformMath::Fmod(InPlaybackPercentage, 1.f);
2242     Вызывает TransportCoordinator->SetProgressRatio(ClampedPlayBackPercentage)
```

<a id="sym-184521"></a>

## FWaveformEditor::HandleAudioComponentPlayStateChanged

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2247 · function

```
void FWaveformEditor::HandleAudioComponentPlayStateChanged(const UAudioComponent * InAudioComponent,EAudioComponentPlayState NewPlayState)
```

AST · строки 2247–2274

```
2249 Если (InAudioComponent != AudioComponent)
2251   Завершает вызов без значения
2254 Выбор ветви — switch (NewPlayState)
2256   Ветка default
2257     Выходит из ближайшего цикла или switch — break;
2258   Ветка EAudioComponentPlayState::Stopped
2259     Если (!TransportCoordinator->IsScrubbing() && !TransportCoordinator->IsScrolling())
2264       Вызывает AudioComponent->SetPaused(false)
2266       Если (!bIsInteractingWithTransformations)
2268         Объявляет — const float CachedAudioStartTimeAsPercentage = TransportController->GetCachedAudioStartTimeAsPercentage();
2269         Вызывает TransportCoordinator->SetProgressRatio(CachedAudioStartTimeAsPercentage)
2272     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-184522"></a>

## FWaveformEditor::HandleRenderDataUpdate

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2276 · function

```
void FWaveformEditor::HandleRenderDataUpdate()
```

AST · строки 2276–2284

```
2278 Если (TransportCoordinator != nullptr)
2280   Вызывает TransportCoordinator->UpdatePlaybackRange(WaveformView.DataProvider->GetTransformedWaveformBounds())
2281   Вызывает WaveformView.DataProvider->RequestSequenceView(TransportCoordinator->GetDisplayRange())
2282   Вызывает WaveformView.ViewWidget->ResolveFromFramePosition()
```

<a id="sym-184523"></a>

## FWaveformEditor::HandleDisplayRangeUpdate

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2286 · function

```
void FWaveformEditor::HandleDisplayRangeUpdate(const TRange<double> NewRange)
```

AST · строки 2286–2290

```
2288 Вызывает WaveformView.DataProvider->RequestSequenceView(NewRange)
2289 Вызывает WaveformView.ViewWidget->ResolveFromFramePosition()
```

<a id="sym-184524"></a>

## FWaveformEditor::HandlePlayheadScrub

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2292 · function

```
void FWaveformEditor::HandlePlayheadScrub(const float InTargetPlayBackRatio,const bool bIsMoving)
```

AST · строки 2292–2332

```
2294 Если (bIsMoving)
2296   Если (TransportController->IsPlaying())
2298     Вызывает TransportController->Stop()
2299     Записывает в bWasPlayingBeforeScrubbing значение true
2302 Иначе
2304   Объявляет — float ActiveDuration = TransformationChainConfig.EndTime - TransformationChainConfig.StartTime;
2305   Если (ActiveDuration <= 0.0f)
2308     Записывает в ActiveDuration значение SoundWave->Duration
2310   Объявляет — const float ClampedTargetPlayBackRatio = FMath::Max(InTargetPlayBackRatio, 0.0f);
2311   Объявляет — const float NewTime = FGenericPlatformMath::Fmod(ClampedTargetPlayBackRatio, 1.0f) * ActiveDuration;
2313   Записывает в PlaybackTimeBeforeTransformInteraction значение NewTime
2314   Записывает в StartTimeBeforeTransformInteraction значение TransformationChainConfig.StartTime
2316   Если (TransportController->IsPlaying())
2318     Вызывает TransportController->Seek(NewTime)
2319     Завершает вызов без значения
2322   Если (bWasPlayingBeforeScrubbing)
2324     Вызывает TransportController->Play(NewTime)
2325     Записывает в bWasPlayingBeforeScrubbing значение false
2327   Иначе
2329     Вызывает TransportController->CacheStartTime(NewTime)
```

<a id="sym-184525"></a>

## FWaveformEditor::AddReferencedObjects

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2334 · function

```
void FWaveformEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 2334–2338

```
2336 Вызывает Collector.AddReferencedObject(SoundWave)
2337 Вызывает Collector.AddReferencedObject(AudioComponent)
```

<a id="sym-184526"></a>

## FWaveformEditor::GetReferencerName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2340 · function

```
FString FWaveformEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWaveformEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2340–2343

```
2342 Возвращает TEXT("FWaveformEditor")
```

<a id="sym-184527"></a>

## FWaveformEditor::CanPressPlayButton

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2345 · function

```
bool FWaveformEditor::CanPressPlayButton() const
```

AST · строки 2345–2348

```
2347 Возвращает TransportController->CanPlay() && (TransportController->IsPaused() || !TransportController->IsPlaying())
```

<a id="sym-184528"></a>

## FWaveformEditor::CreateWaveWriter

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2350 · function

```
bool FWaveformEditor::CreateWaveWriter()
```

AST · строки 2350–2359

```
2352 Если (!ensure(SoundWave))
2354   Возвращает false
2357 Записывает в WaveWriter значение MakeShared<FWaveformEditorWaveWriter>(SoundWave)
2358 Возвращает WaveWriter != nullptr
```

<a id="sym-184529"></a>

## FWaveformEditor::GetWaveformEditorTransformationsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2361 · function

```
const UWaveformEditorTransformationsSettings * FWaveformEditor::GetWaveformEditorTransformationsSettings() const
```

AST с фрагментами · строки 2361–2367

```
2363 Объявляет — const UWaveformEditorTransformationsSettings* WaveformEditorTransformationsSettings = GetDefault<UWaveformEditorTransformationsSettings>();
2364 Вызывает check(WaveformEditorTransformationsSettings)
2366 Возвращает WaveformEditorTransformationsSettings
```

<a id="sym-184530"></a>

## FWaveformEditor::GetReimportButtonToolTip

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2369 · function

```
FText FWaveformEditor::GetReimportButtonToolTip() const
```

AST · строки 2369–2390

```
2371 Объявляет — FText ReimportModeText;
2373 Выбор ветви — switch (ReimportMode)
2375   Ветка (EWaveEditorReimportMode::SelectFile)
2376     Записывает в ReimportModeText значение LOCTEXT("SelectFile", "Reimport from new file")
2377     Выходит из ближайшего цикла или switch — break;
2378   Ветка (EWaveEditorReimportMode::SameFile)
2379     Записывает в ReimportModeText значение LOCTEXT("SameFile", "Reimport from same file")
2380     Выходит из ближайшего цикла или switch — break;
2381   Ветка (EWaveEditorReimportMode::SameFileOverwrite)
2382     Записывает в ReimportModeText значение LOCTEXT("SameFileOverwrite", "Reimport from same file and overwrite transformations")
2383     Выходит из ближайшего цикла или switch — break;
2384   Ветка default
2385   Операция — static_assert(static_cast<int32>(EWaveEditorReimportMode::COUNT) == 3, "Possible missing switch case coverage for 'EWaveEditorReimportMode'");
2386   Выходит из ближайшего цикла или switch — break;
2389 Возвращает FText::Format(LOCTEXT("WaveformEditorReimportButtonTooltip", "{0}."), ReimportModeText)
```

<a id="sym-184531"></a>

## FWaveformEditor::GetExportButtonToolTip

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditor.cpp, строка 2392 · function

```
FText FWaveformEditor::GetExportButtonToolTip() const
```

AST · строки 2392–2415

```
2395 Объявляет — FText ExportModeText;
2397 Если (!WaveWriter)
2399   Возвращает ExportModeText
2402 Выбор ветви — switch (WaveWriter->GetExportChannelsFormat())
2404   Ветка (WaveformEditorWaveWriter::EChannelFormat::Stereo)
2405     Записывает в ExportModeText значение LOCTEXT("ExportModeStereo", "stereo")
2406     Выходит из ближайшего цикла или switch — break;
2407   Ветка (WaveformEditorWaveWriter::EChannelFormat::Mono)
2408     Записывает в ExportModeText значение LOCTEXT("ExportModeMono", "mono")
2409     Выходит из ближайшего цикла или switch — break;
2410   Ветка default
2411     Выходит из ближайшего цикла или switch — break;
2414 Возвращает FText::Format(LOCTEXT("WaveformEditorExportButtonTooltip", "Exports the edited waveform to a {0} USoundWave asset."), ExportModeText)
```

<a id="sym-184532"></a>

## FWaveformEditorCommands::FWaveformEditorCommands

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorCommands.cpp, строка 7 · function

```
FWaveformEditorCommands::FWaveformEditorCommands()
```

AST · строки 7–14

```
8 Инициализирует — : TCommands<FWaveformEditorCommands>( TEXT("WaveformEditor"), NSLOCTEXT("Contexts", "WaveformEditor", "Waveform Editor"), NAME_None, "AudioStyleSet" )
14 Пустое тело функции.
```

<a id="sym-184533"></a>

## FWaveformEditorCommands::RegisterCommands

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorCommands.cpp, строка 16 · function

```
void FWaveformEditorCommands::RegisterCommands()
```

AST · строки 16–69

```
18 Вызывает UI_COMMAND(PlaySoundWave, "Play", "Play this sound wave", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(PauseSoundWave, "Pause", "Pause this sound wave", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(StopSoundWave, "Stop", "Stops playback and rewinds to beginning of file", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter))
21 Вызывает UI_COMMAND(TogglePlayback, "TogglePlayback", "Toggles between play and pause", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
22 Вызывает UI_COMMAND(ReturnToStart, "Return To Start", "Sets playhead to start of waveform", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar, EModifierKey::Shift))
24 Вызывает UI_COMMAND(ZoomIn, "Zoom In", "Zooms into the sound wave", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(ZoomOut, "Zoom Out", "Zooms out from the sound wave", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ExportWaveform, "Export Waveform", "Exports the edited waveform to a new sound wave uasset", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ExportFormatMono, "Mono", "Sets the export format to mono", EUserInterfaceActionType::RadioButton, FInputChord())
29 Вызывает UI_COMMAND(ExportFormatStereo, "Stereo", "Sets the export format to stereo", EUserInterfaceActionType::RadioButton, FInputChord())
31 Вызывает UI_COMMAND(ReimportAsset, "Reimport Asset", "Reimports the inspected sound wave uasset", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(ReimportModeSameFile, "Reimports asset via referenced .wav file", "Reimports asset from the original .wav file", EUserInterfaceActionType::RadioButton, FInputChord())
33 Вызывает UI_COMMAND(ReimportModeSameFileOverwriteTransformations, "Reimport asset via referenced .wav file and overwrite transformations", "Reimport from the original .wav file and overwrite transformations", EUserInterfaceActionType::RadioButton, FInputChord())
34 Вызывает UI_COMMAND(ReimportModeNewFile, "Reimport from a selected .wav file", "Reimports asset from a selected .wav file", EUserInterfaceActionType::RadioButton, FInputChord())
36 Вызывает UI_COMMAND(ToggleFadeIn, "Toggle Fade In", "Toggle adding Fade In Transformation onto the sound wave", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(FadeInLinear, "Linear Fade In", "Fade In Curve type applied when Toggle Fade In pressed", EUserInterfaceActionType::RadioButton, FInputChord())
38 Вызывает UI_COMMAND(FadeInExponential, "Exponential Fade In", "Fade In Curve type applied when Toggle Fade In pressed", EUserInterfaceActionType::RadioButton, FInputChord())
39 Вызывает UI_COMMAND(FadeInLogarithmic, "Logarithmic Fade In", "Fade In Curve type applied when Toggle Fade In pressed", EUserInterfaceActionType::RadioButton, FInputChord())
40 Вызывает UI_COMMAND(FadeInSigmoid, "Sigmoid Fade In", "Fade In S-Shaped Curve type applied when Toggle Fade In pressed", EUserInterfaceActionType::RadioButton, FInputChord())
42 Вызывает UI_COMMAND(ToggleFadeOut, "Toggle Fade Out", "Toggle adding Fade Out Transformation onto the sound wave", EUserInterfaceActionType::Button, FInputChord())
43 Вызывает UI_COMMAND(FadeOutLinear, "Linear Fade Out", "Fade Out Curve type applied when Toggle Fade Out pressed", EUserInterfaceActionType::RadioButton, FInputChord())
44 Вызывает UI_COMMAND(FadeOutExponential, "Exponential Fade Out", "Fade Out Curve type applied when Toggle Fade Out pressed", EUserInterfaceActionType::RadioButton, FInputChord())
45 Вызывает UI_COMMAND(FadeOutLogarithmic, "Logarithmic Fade Out", "Fade Out Curve type applied when Toggle Fade Out pressed", EUserInterfaceActionType::RadioButton, FInputChord())
46 Вызывает UI_COMMAND(FadeOutSigmoid, "Sigmoid Fade Out", "Fade Out S-Shaped Curve type applied when Toggle Fade Out pressed", EUserInterfaceActionType::RadioButton, FInputChord())
48 Вызывает UI_COMMAND(LeftBoundsIncrease, "Increase Left Loop Bounds", "Moves the start of the loop region earlier", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma))
49 Вызывает UI_COMMAND(LeftBoundsDecrease, "Decrease Left Loop Bounds", "Moves the start of the loop region later", EUserInterfaceActionType::Button, FInputChord(EKeys::Period))
50 Вызывает UI_COMMAND(RightBoundsIncrease, "Increase Right Loop Bounds", "Moves the end of the loop region earlier", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket))
51 Вызывает UI_COMMAND(RightBoundsDecrease, "Decrease Right Loop Bounds", "Moves the end of the loop region later", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket))
53 Вызывает UI_COMMAND(LeftBoundsNextZeroCrossing, "Increase Left Loop Bounds To Next Zero Crossing", "Moves the start of the loop region earlier", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Comma))
54 Вызывает UI_COMMAND(LeftBoundsPreviousZeroCrossing, "Decrease Left Loop Bounds To Previous Zero Crossing", "Moves the start of the loop region later", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::Period))
55 Вызывает UI_COMMAND(RightBoundsNextZeroCrossing, "Increase Right Loop Bounds To Next Zero Crossing", "Moves the end of the loop region earlier", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::RightBracket))
56 Вызывает UI_COMMAND(RightBoundsPreviousZeroCrossing, "Decrease Right Loop Bounds To Previous Zero Crossing", "Moves the end of the loop region later", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::LeftBracket))
58 Вызывает UI_COMMAND(BoundsIncrementIncrease, "Increase Bound Increment", "Increases the increment to shift the loop bounds", EUserInterfaceActionType::Button, FInputChord(EKeys::Equals))
59 Вызывает UI_COMMAND(BoundsIncrementDecrease, "Decrease Bound Increment", "Increases the increment to shift the loop bounds", EUserInterfaceActionType::Button, FInputChord(EKeys::Hyphen))
60 Вызывает UI_COMMAND(SelectNextLoop, "Select Next Loop", "Selects the next loop marker", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
61 Вызывает UI_COMMAND(SelectPreviousLoop, "Select Previous Loop", "Selects the previous loop marker", EUserInterfaceActionType::Button, FInputChord(EKeys::B))
63 Вызывает UI_COMMAND(CreateMarker, "Create Marker", "Toggle adding Marker Cue Transformation onto the sound wave", EUserInterfaceActionType::Button, FInputChord())
64 Вызывает UI_COMMAND(CreateLoopRegion, "Create Loop Region", "Toggle adding Marker Loop Region Transformation onto the sound wave", EUserInterfaceActionType::Button, FInputChord())
65 Вызывает UI_COMMAND(DeleteMarker, "Delete Marker Or Loop Region", "Delete a selected Marker Cue or Loop Region from the sound wave", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
67 Вызывает UI_COMMAND(SkipToNextMarker, "Skip To Next Marker", "Skips the playhead to the next marker", EUserInterfaceActionType::Button, FInputChord(EKeys::G))
68 Вызывает UI_COMMAND(SkipToNextZeroCrossing, "Skip To Next Zero Crossing", "Skips the playhead to the next zero crossing", EUserInterfaceActionType::Button, FInputChord(EKeys::H))
```

<a id="sym-184534"></a>

## FWaveformEditorCommands::Get

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorCommands.cpp, строка 71 · function

```
const FWaveformEditorCommands & FWaveformEditorCommands::Get()
```

Границы Ctags · строки 71–74

```
73 Возвращает TCommands<FWaveformEditorCommands>::Get()
```

<a id="sym-184535"></a>

## WaveformTransformationsDetails::GetUClassProperties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.cpp, строка 13 · function

```
void WaveformTransformationsDetails::GetUClassProperties(const UStruct * InClass,TArray<FProperty * > & OutProperties)
```

AST · строки 13–21

```
15 Вызывает OutProperties.Empty()
17 Цикл — for (TFieldIterator<FProperty> PropertyIterator(InClass); PropertyIterator; ++PropertyIterator)
19   Вызывает OutProperties.Add(*PropertyIterator)
```

<a id="sym-184536"></a>

## WaveformTransformationsDetails::BuildDetailsView

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.cpp, строка 23 · function

```
void WaveformTransformationsDetails::BuildDetailsView(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 23–39

```
25 Объявляет — TArray<FName> CategoryNames;
26 Вызывает DetailLayout.GetCategoryNames(CategoryNames)
28 Перебор — for (FName& CategoryName : CategoryNames)
30   Если (CategoryName != WaveformTransformationsDetails::TransformationsCategoryName)
32     Вызывает DetailLayout.HideCategory(CategoryName)
36 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailLayout.EditCategory("Waveform Processing");
37 Вызывает CategoryBuilder.InitiallyCollapsed(false)
38 Вызывает CategoryBuilder.RestoreExpansionState(true)
```

<a id="sym-184537"></a>

## FWaveformTransformationsDetailsCustomization::CustomizeDetails

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.cpp, строка 42 · function

```
void FWaveformTransformationsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Передаёт управление WaveformTransformationsDetails::BuildDetailsView с аргументами DetailLayout. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает WaveformTransformationsDetails::BuildDetailsView(DetailLayout)
```

<a id="sym-184538"></a>

## FWaveformTransformationsDetailsProvider::CustomizeDetails

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.cpp, строка 47 · function

```
void FWaveformTransformationsDetailsProvider::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 47–51

```
49 Вызывает WaveformTransformationsDetails::BuildDetailsView(DetailLayout)
50 Записывает в CachedTransformationsHandle значение DetailLayout.GetProperty("Transformations")
```

<a id="sym-184539"></a>

## FWaveformTransformationsDetailsProvider::GetHandlesForUObjectProperties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.cpp, строка 53 · function

```
void FWaveformTransformationsDetailsProvider::GetHandlesForUObjectProperties(const TObjectPtr<UObject> InUObject,TArray<TSharedRef<IPropertyHandle>> & OutPropertyHandles)
```

AST · строки 53–98

```
55 Вызывает check(CachedTransformationsHandle->IsValidHandle())
57 Вызывает OutPropertyHandles.Empty()
59 Объявляет — TArray<FProperty*> ObjProperties;
60 Объявляет — TArray<const FName> PropertiesPaths;
63 Объявляет — uint32 NumTransformations = 0;
65 Вызывает CachedTransformationsHandle->GetNumChildren(NumTransformations)
66 Объявляет — TSharedPtr<IPropertyHandle> TargetHandle;
68 Цикл — for (uint32 TransformIndex = 0; TransformIndex < NumTransformations; ++TransformIndex)
70   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = CachedTransformationsHandle->GetChildHandle(TransformIndex);
72   Объявляет — UObject* UObjPtr = nullptr;
73   Вызывает ChildHandle->GetValue(UObjPtr)
75   Если (UObjPtr && UObjPtr == InUObject.Get())
77     Записывает в TargetHandle значение ChildHandle
78     Выходит из ближайшего цикла или switch — break;
83 Если (TargetHandle == nullptr)
85   Завершает вызов без значения
88 Вызывает WaveformTransformationsDetails::GetUClassProperties(InUObject->GetClass(), ObjProperties)
90 Перебор — for (const FProperty* Property : ObjProperties)
92   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = TargetHandle->GetChildHandle(Property->GetFName());
93   Если (PropertyHandle->IsValidHandle())
95     Вызывает OutPropertyHandles.Add(PropertyHandle.ToSharedRef())
```

<a id="sym-184540"></a>

## FWaveformTransformationsDetailsCustomization::CustomizeDetails

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.h, строка 15 · prototype

```
void FWaveformTransformationsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0185.md#sym-184537)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-184541"></a>

## FWaveformTransformationsDetailsProvider::CustomizeDetails

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.h, строка 23 · prototype

```
void FWaveformTransformationsDetailsProvider::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0185.md#sym-184538)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-184542"></a>

## FWaveformTransformationsDetailsProvider::GetHandlesForUObjectProperties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorDetailsCustomization.h, строка 27 · prototype

```
void FWaveformTransformationsDetailsProvider::GetHandlesForUObjectProperties(const TObjectPtr<UObject> InUObject,TArray<TSharedRef<IPropertyHandle>> & OutPropertyHandles)
```

[Разбор связанной реализации](symbols-0185.md#sym-184539)

Комментарий исходника

```
IWaveformEditorDetailsProvider interface
```

<a id="sym-184543"></a>

## WaveEditorInstantiatorPrivate::__anonda2d5f8f0102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 27 · function

```
WaveEditorInstantiatorPrivate::__anonda2d5f8f0102(const FAssetData& AssetData)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — []
27 Возвращает !AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-184544"></a>

## FWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 30 · function

```
void FWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu()
```

AST · строки 30–50

```
32 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USoundWave::StaticClass());
33 Вызывает check(Menu)
34 Объявляет — FToolMenuSection& ImportSection = Menu->FindOrAddSection("ImportedAssetActions");
35 Вызывает ImportSection.AddDynamicEntry("SoundWaveEditing_ReimportAndOverwriteTransformations", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { if (Algo::AnyOf(Context->SelectedAssets, WaveEditorInstantiatorPrivate::FilterUnwantedAssets)) { const TAttribute<FText> Label = LOCTEXT("SoundWave_ReimportAndOverwriteTransformations", "Reimport And Overwrite Transformations"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_ReimportAndOverwriteTransformations_Tooltip", "Reimport And Overwrite Transformations"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateSP(this, &FWaveformEditorInstantiator::ExecuteReImportAndOverwriteTransformations); InSection.AddMenuEntry("SoundWave_ReimportAndOverwriteTransformations", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-184545"></a>

## FWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu::__anonda2d5f8f0202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 36 · function

```
FWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu::__anonda2d5f8f0202(FToolMenuSection& InSection)
```

Лямбда AST · строки 36–49

```
35 Захват лямбды — [this]
37 Если (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
39   Если (Algo::AnyOf(Context->SelectedAssets, WaveEditorInstantiatorPrivate::FilterUnwantedAssets))
41     Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundWave_ReimportAndOverwriteTransformations", "Reimport And Overwrite Transformations");
42     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_ReimportAndOverwriteTransformations_Tooltip", "Reimport And Overwrite Transformations");
43     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport");
44     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateSP(this, &FWaveformEditorInstantiator::ExecuteReImportAndOverwriteTransformations);
46     Вызывает InSection.AddMenuEntry("SoundWave_ReimportAndOverwriteTransformations", Label, ToolTip, Icon, UIAction)
```

<a id="sym-184546"></a>

## FWaveformEditorInstantiator::RegisterAsSoundwaveEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 52 · function

```
void FWaveformEditorInstantiator::RegisterAsSoundwaveEditor()
```

AST · строки 52–61

```
54 Объявляет — IAudioEditorModule& AudioEditorModule = FModuleManager::LoadModuleChecked<IAudioEditorModule>( "AudioEditor" );
57 Если (!AudioEditorModule.IsRestrictedMode())
59   Вызывает AudioEditorModule.SoundWaveEditorOpen.BindSP(this, &FWaveformEditorInstantiator::CreateWaveformEditor)
```

<a id="sym-184547"></a>

## FWaveformEditorInstantiator::ExecuteReImportAndOverwriteTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 63 · function

```
void FWaveformEditorInstantiator::ExecuteReImportAndOverwriteTransformations(const FToolMenuContext & MenuContext)
```

AST · строки 63–84

```
65 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
67   Объявляет — TArray<USoundWave*> SoundWavesToEdit = Context->LoadSelectedObjectsIf<USoundWave>(WaveEditorInstantiatorPrivate::FilterUnwantedAssets);
68   Объявляет — TArray<UObject*> ObjectArray;
70   Перебор — for (USoundWave* SoundWave : SoundWavesToEdit)
72     Объявляет — UObject* SelectedAsset = CastChecked<UObject>(SoundWave);
74     Вызывает ObjectArray.Emplace(SelectedAsset)
76     Перебор — for (TObjectPtr<UWaveformTransformationBase> Transformation : SoundWave->Transformations)
78       Вызывает Transformation->OverwriteTransformation()
82   Вызывает FReimportManager::Instance()->ValidateAllSourceFileAndReimport(ObjectArray)
```

<a id="sym-184548"></a>

## FWaveformEditorInstantiator::CanSoundWaveBeOpenedInEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 86 · function

```
bool FWaveformEditorInstantiator::CanSoundWaveBeOpenedInEditor(const USoundWave * SoundWaveToEdit)
```

AST · строки 86–127

```
88 Объявляет — bool bCanOpenWaveEditor = true;
90 Объявляет — FText ErrorText = LOCTEXT("WaveformEditorOpeningError", "Could not open waveform editor for Selected SoundWave");
92 Если (SoundWaveToEdit == nullptr)
94   Записывает в ErrorText значение LOCTEXT("WaveformEditorOpeningError_NullSoundWave", "Could not open waveform editor. Selected SoundWave was null.")
95   Записывает в bCanOpenWaveEditor значение false
97 Иначе
99   Объявляет — FText SoundWaveNameText = FText::FromString(*(SoundWaveToEdit->GetName()));
101   Если (SoundWaveToEdit->GetDuration() == 0.f)
103     Записывает в ErrorText значение FText::Format(LOCTEXT("WaveformEditorOpeningError_ZeroDuration", "Could not open waveform editor for SoundWave '{0}': duration is 0"), SoundWaveNameText)
104     Записывает в bCanOpenWaveEditor значение false
107   Если (SoundWaveToEdit->NumChannels == 0)
109     Записывает в ErrorText значение FText::Format(LOCTEXT("WaveformEditorOpeningError_ZeroChannels", "Could not open waveform editor for SoundWave '{0}': channel count is 0"), SoundWaveNameText)
110     Записывает в bCanOpenWaveEditor значение false
113   Если (SoundWaveToEdit->TotalSamples == 0)
115     Записывает в ErrorText значение FText::Format(LOCTEXT("WaveformEditorOpeningError_ZeroSamples", "Could not open waveform editor for SoundWave '{0}': found 0 total samples.\n\nConsider reimporting the asset to fix it."), SoundWaveNameText)
116     Записывает в bCanOpenWaveEditor значение false
121 Если (!bCanOpenWaveEditor)
123   Вызывает DisplayErrorDialog(ErrorText)
126 Возвращает bCanOpenWaveEditor
```

<a id="sym-184549"></a>

## FWaveformEditorInstantiator::DisplayErrorDialog

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 129 · function

```
void FWaveformEditorInstantiator::DisplayErrorDialog(const FText & ErrorMessage) const
```

AST с фрагментами · строки 129–152

```
131 Вызывает UE_LOGF(LogWaveformEditor, Warning, "%ls", *ErrorMessage.ToString())
133 Объявляет — TSharedPtr<SWindow> OpeningErrorWindow = SNew(SWindow) .Title(LOCTEXT("WaveEditorErrorWindowTitle", "Waveform Editor")) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::Autosized);
140 Вызывает OpeningErrorWindow->SetContent(SNew(SWaveformEditorMessageDialog).ParentWindow(OpeningErrorWindow).MessageToDisplay(ErrorMessage))
142 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
144 Если (RootWindow.IsValid())
146   Вызывает FSlateApplication::Get().AddModalWindow(OpeningErrorWindow.ToSharedRef(), RootWindow)
148 Иначе
150   Вызывает FSlateApplication::Get().AddWindow(OpeningErrorWindow.ToSharedRef())
```

<a id="sym-184550"></a>

## FWaveformEditorInstantiator::CreateWaveformEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.cpp, строка 154 · function

```
void FWaveformEditorInstantiator::CreateWaveformEditor(TArray<USoundWave * > SoundWavesToEdit)
```

AST · строки 154–173

```
156 Перебор — for (USoundWave* SoundWavePtr : SoundWavesToEdit)
158   Если (CanSoundWaveBeOpenedInEditor(SoundWavePtr))
160     Объявляет — TSharedPtr<FWaveformEditor> WaveformEditor = MakeShared<FWaveformEditor>();
162     Если (WaveformEditor == nullptr || !WaveformEditor->Init(EToolkitMode::Standalone, nullptr, SoundWavePtr))
164       Вызывает UE_LOGF(LogWaveformEditor, Warning, "Could not open waveform editor for soundwave %ls, initialization failed", *(SoundWavePtr->GetName()))
166       Если (WaveformEditor)
168         Вызывает WaveformEditor->CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
```

<a id="sym-184551"></a>

## FWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.h, строка 14 · prototype

```
void FWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu()
```

[Разбор связанной реализации](symbols-0185.md#sym-184544)

<a id="sym-184552"></a>

## FWaveformEditorInstantiator::RegisterAsSoundwaveEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.h, строка 17 · prototype

```
void FWaveformEditorInstantiator::RegisterAsSoundwaveEditor()
```

[Разбор связанной реализации](symbols-0185.md#sym-184546)

Комментарий исходника

```
Registers using a delegate as the default editor for soundwave assets without main engine referencing waveform plugin in Sound Wave Asset Definition
```

<a id="sym-184553"></a>

## FWaveformEditorInstantiator::~FWaveformEditorInstantiator

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.h, строка 18 · prototype

```
FWaveformEditorInstantiator::~FWaveformEditorInstantiator()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-184554"></a>

## FWaveformEditorInstantiator::CreateWaveformEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.h, строка 21 · prototype

```
void FWaveformEditorInstantiator::CreateWaveformEditor(TArray<USoundWave * > SoundWavesToEdit)
```

[Разбор связанной реализации](symbols-0185.md#sym-184550)

<a id="sym-184555"></a>

## FWaveformEditorInstantiator::ExecuteReImportAndOverwriteTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.h, строка 22 · prototype

```
void FWaveformEditorInstantiator::ExecuteReImportAndOverwriteTransformations(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0185.md#sym-184547)

<a id="sym-184556"></a>

## FWaveformEditorInstantiator::CanSoundWaveBeOpenedInEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.h, строка 23 · prototype

```
bool FWaveformEditorInstantiator::CanSoundWaveBeOpenedInEditor(const USoundWave * SoundWaveToEdit)
```

[Разбор связанной реализации](symbols-0185.md#sym-184548)

<a id="sym-184557"></a>

## FWaveformEditorInstantiator::DisplayErrorDialog

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorInstantiator.h, строка 24 · prototype

```
void FWaveformEditorInstantiator::DisplayErrorDialog(const FText & ErrorMessage) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184549)

<a id="sym-184558"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogWaveformEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-184559"></a>

## WaveformAnalysis::AnalyzeSoundWaveLoudness

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 28 · function

```
bool WaveformAnalysis::AnalyzeSoundWaveLoudness(UObject * Object,bool bMarkDirty)
```

AST · строки 28–72

```
30 Если (Object && Object->IsA<USoundWave>() && !Object->IsA<USoundWaveProcedural>())
32   Объявляет — TObjectPtr<USoundWave> SoundWave = CastChecked<USoundWave>(Object);
34   Объявляет — TArray<uint8> ImportedRawPCMData;
35   Объявляет — uint32 BufferSampleRate = 0;
36   Объявляет — uint16 ImportedNumChannels = 0;
38   Объявляет — Audio::FAlignedFloatBuffer AudioBuffer;
40   Если (!SoundWave->GetImportedSoundWaveData(ImportedRawPCMData, BufferSampleRate, ImportedNumChannels) || BufferSampleRate == 0)
42     Вызывает UE_LOGF(LogWaveformEditor, Warning, "Soundwave loudness analyzation failed, could not import raw PCM data.")
44     Возвращает false
47   Объявляет — const int64 NumWaveformSamples = ImportedRawPCMData.Num() * sizeof(uint8) / sizeof(int16);
48   Вызывает AudioBuffer.SetNumUninitialized(NumWaveformSamples)
49   Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((int16*)ImportedRawPCMData.GetData(), NumWaveformSamples), AudioBuffer)
51   Объявляет — const float SamplePeakDB = WaveformAudioAnalysis::GetPeakSampleValue(AudioBuffer);
52   Объявляет — const float LUFS = WaveformAudioAnalysis::GetLUFS(AudioBuffer, BufferSampleRate, ImportedNumChannels);
54   Вызывает SoundWave->SetLoudnessValues(LUFS, SamplePeakDB)
58   Вызывает IAssetRegistry::GetChecked().AssetUpdateTags(SoundWave, EAssetRegistryTagsCaller::FullUpdate)
61   Если (bMarkDirty)
63     Вызывает SoundWave->MarkPackageDirty()
66 Иначе
68   Возвращает false
71 Возвращает true
```

<a id="sym-184560"></a>

## FWaveformEditorModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 75 · function

```
void FWaveformEditorModule::StartupModule()
```

AST · строки 75–143

```
77 Вызывает FWaveformEditorCommands::Register()
78 Вызывает FTransformedWaveformViewFactory::Create()
80 Записывает в WaveformEditorInstantiator значение MakeShared<FWaveformEditorInstantiator>()
81 Вызывает RegisterContentBrowserExtensions(WaveformEditorInstantiator.Get())
82 Вызывает WaveformEditorInstantiator->RegisterAsSoundwaveEditor()
84 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::LoadModulePtr<FPropertyEditorModule>("PropertyEditor"))
86   Вызывает PropertyEditorModule->RegisterCustomClassLayout( UWaveformEditorTransformationsSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FWaveformEditorTransformationsSettingsCustomization::MakeInstance))
90   Вызывает PropertyEditorModule->NotifyCustomizationModuleChanged()
93 Записывает в OnPostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { if (GEditor) { if (TObjectPtr<UImportSubsystem> ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>()) { OnAssetPostImportHandle = ImportSubsystem->OnAssetPostImport.AddLambda([&](UFactory* Factory, UObject* Object) { WaveformAnalysis::AnalyzeSoundWaveLoudness(Object); }); } OnSoundBasePreviewHandle = GEditor->OnSoundBasePreview.AddLambda([](TObjectPtr<USoundBase> SoundBase) { if (SoundBase && SoundBase->IsA<USoundWave>()) { TObjectPtr<USoundWave> SoundWave = CastChecked<USoundWave>(SoundBase); if (SoundWave->LUFS == 0.f && SoundWave->SamplePeakDB == 0.f) { // Pass bMarkDirty=false: previewing a sound should not dirty the package. WaveformAnalysis::AnalyzeSoundWaveLoudness(SoundBase, /*bMarkDirty=*/ false); } } }); } OnPackageReloadedHandle = FCoreUObjectDelegates::OnPackageReloaded.AddLambda([](EPackageReloadPhase Phase, FPackageReloadedEvent* ReloadedEvent) { if (Phase == EPackageReloadPhase::PostPackageFixup) { check(ReloadedEvent); const UPackage* ReloadedPackage = ReloadedEvent->GetNewPackage(); if (ReloadedPackage == nullptr) { return; } TArray<UObject*> ObjectsInPackage; GetObjectsWithOuter(ReloadedPackage, ObjectsInPackage, EGetObjectsFlags::IncludeNestedObjects); for (UObject* Object : ObjectsInPackage) { WaveformAnalysis::AnalyzeSoundWaveLoudness(Object); } } }); })
```

<a id="sym-184561"></a>

## FWaveformEditorModule::StartupModule::__anon59d02a750102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 94 · function

```
FWaveformEditorModule::StartupModule::__anon59d02a750102()
```

Лямбда AST · строки 94–142

```
93 Захват лямбды — [this]
95 Если (GEditor)
97   Если (TObjectPtr<UImportSubsystem> ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>())
99     Записывает в OnAssetPostImportHandle значение ImportSubsystem->OnAssetPostImport.AddLambda([&](UFactory* Factory, UObject* Object) { WaveformAnalysis::AnalyzeSoundWaveLoudness(Object); })
105   Записывает в OnSoundBasePreviewHandle значение GEditor->OnSoundBasePreview.AddLambda([](TObjectPtr<USoundBase> SoundBase) { if (SoundBase && SoundBase->IsA<USoundWave>()) { TObjectPtr<USoundWave> SoundWave = CastChecked<USoundWave>(SoundBase); if (SoundWave->LUFS == 0.f && SoundWave->SamplePeakDB == 0.f) { // Pass bMarkDirty=false: previewing a sound should not dirty the package. WaveformAnalysis::AnalyzeSoundWaveLoudness(SoundBase, /*bMarkDirty=*/ false); } } })
120 Записывает в OnPackageReloadedHandle значение FCoreUObjectDelegates::OnPackageReloaded.AddLambda([](EPackageReloadPhase Phase, FPackageReloadedEvent* ReloadedEvent) { if (Phase == EPackageReloadPhase::PostPackageFixup) { check(ReloadedEvent); const UPackage* ReloadedPackage = ReloadedEvent->GetNewPackage(); if (ReloadedPackage == nullptr) { return; } TArray<UObject*> ObjectsInPackage; GetObjectsWithOuter(ReloadedPackage, ObjectsInPackage, EGetObjectsFlags::IncludeNestedObjects); for (UObject* Object : ObjectsInPackage) { WaveformAnalysis::AnalyzeSoundWaveLoudness(Object); } } })
```

<a id="sym-184562"></a>

## FWaveformEditorModule::StartupModule::__anon59d02a750102::__anon59d02a750202

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 100 · function

```
FWaveformEditorModule::StartupModule::__anon59d02a750102::__anon59d02a750202(UFactory* Factory, UObject* Object)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&]
101 Вызывает WaveformAnalysis::AnalyzeSoundWaveLoudness(Object)
```

<a id="sym-184563"></a>

## FWaveformEditorModule::StartupModule::__anon59d02a750102::__anon59d02a750302

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 106 · function

```
FWaveformEditorModule::StartupModule::__anon59d02a750102::__anon59d02a750302(TObjectPtr<USoundBase> SoundBase)
```

Лямбда AST · строки 106–117

```
105 Захват лямбды — []
107 Если (SoundBase && SoundBase->IsA<USoundWave>())
109   Объявляет — TObjectPtr<USoundWave> SoundWave = CastChecked<USoundWave>(SoundBase);
111   Если (SoundWave->LUFS == 0.f && SoundWave->SamplePeakDB == 0.f)
114     Вызывает WaveformAnalysis::AnalyzeSoundWaveLoudness(SoundBase, /*bMarkDirty=*/ false)
```

<a id="sym-184564"></a>

## FWaveformEditorModule::StartupModule::__anon59d02a750102::__anon59d02a750402

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 121 · function

```
FWaveformEditorModule::StartupModule::__anon59d02a750102::__anon59d02a750402(EPackageReloadPhase Phase, FPackageReloadedEvent* ReloadedEvent)
```

Лямбда AST · строки 121–141

```
120 Захват лямбды — []
122 Если (Phase == EPackageReloadPhase::PostPackageFixup)
124   Вызывает check(ReloadedEvent)
126   Объявляет — const UPackage* ReloadedPackage = ReloadedEvent->GetNewPackage();
128   Если (ReloadedPackage == nullptr)
130     Завершает вызов без значения
133   Объявляет — TArray<UObject*> ObjectsInPackage;
134   Вызывает GetObjectsWithOuter(ReloadedPackage, ObjectsInPackage, EGetObjectsFlags::IncludeNestedObjects)
136   Перебор — for (UObject* Object : ObjectsInPackage)
138     Вызывает WaveformAnalysis::AnalyzeSoundWaveLoudness(Object)
```

<a id="sym-184565"></a>

## FWaveformEditorModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 145 · function

```
void FWaveformEditorModule::ShutdownModule()
```

AST · строки 145–169

```
147 Вызывает FWaveformEditorCommands::Unregister()
149 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
151   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
152   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(UWaveformEditorTransformationsSettings::StaticClass()->GetFName())
153   Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
156 Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(OnPostEngineInitHandle)
158 Если (GEditor)
160   Если (TObjectPtr<UImportSubsystem> ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>())
162     Вызывает ImportSubsystem->OnAssetPostImport.Remove(OnAssetPostImportHandle)
165   Вызывает GEditor->OnSoundBasePreview.Remove(OnSoundBasePreviewHandle)
168 Вызывает FCoreUObjectDelegates::OnPackageReloaded.Remove(OnPackageReloadedHandle)
```

<a id="sym-184566"></a>

## FWaveformEditorModule::RegisterContentBrowserExtensions

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 171 · function

```
void FWaveformEditorModule::RegisterContentBrowserExtensions(IWaveformEditorInstantiator * Instantiator)
```

Передаёт управление WaveformEditorInstantiator->ExtendContentBrowserSelectionMenu без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает WaveformEditorInstantiator->ExtendContentBrowserSelectionMenu()
```

<a id="sym-184567"></a>

## IMPLEMENT_MODULE

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorModule.cpp, строка 176 · prototype

```
IMPLEMENT_MODULE(FWaveformEditorModule,WaveformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-184568"></a>

## UWaveformEditorTransformationsSettings::GetCategoryName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettings.cpp, строка 8 · function

```
FName UWaveformEditorTransformationsSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает TEXT("Plugins")
```

<a id="sym-184569"></a>

## UWaveformEditorTransformationsSettings::GetSectionText

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettings.cpp, строка 15 · function

```
FText UWaveformEditorTransformationsSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "WaveformEditorTransformations", "WaveformEditorTransformationsSettingsSection", "Waveform Editor Transformations". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает NSLOCTEXT("WaveformEditorTransformations", "WaveformEditorTransformationsSettingsSection", "Waveform Editor Transformations")
```

<a id="sym-184570"></a>

## UWaveformEditorTransformationsSettings::GetSectionName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettings.cpp, строка 20 · function

```
FName UWaveformEditorTransformationsSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Waveform Editor Transformations". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("Waveform Editor Transformations")
```

<a id="sym-184571"></a>

## UWaveformEditorTransformationsSettings::GetCategoryName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettings.h, строка 21 · prototype

```
FName UWaveformEditorTransformationsSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184568)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-184572"></a>

## UWaveformEditorTransformationsSettings::GetSectionText

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettings.h, строка 24 · prototype

```
FText UWaveformEditorTransformationsSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184569)

<a id="sym-184573"></a>

## UWaveformEditorTransformationsSettings::GetSectionName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettings.h, строка 25 · prototype

```
FName UWaveformEditorTransformationsSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184570)

<a id="sym-184574"></a>

## __anon86924be30111::IsForLaunchTransformationsProperty

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.cpp, строка 15 · function

```
bool __anon86924be30111::IsForLaunchTransformationsProperty(const TSharedPtr<IPropertyHandle> & InHandle)
```

AST · строки 15–30

```
17 Объявляет — static const FName LaunchTransformationsName = GET_MEMBER_NAME_CHECKED(UWaveformEditorTransformationsSettings, LaunchTransformations);
19 Цикл — for (TSharedPtr<IPropertyHandle> Current = InHandle; Current.IsValid(); Current = Current->GetParentHandle())
21   Если (const FProperty* Property = Current->GetProperty())
23     Если (Property->GetFName() == LaunchTransformationsName)
25       Возвращает true
29 Возвращает false
```

<a id="sym-184575"></a>

## FWaveformTransformationLaunchClassFilter::IsClassAllowed

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.cpp, строка 33 · function

```
bool FWaveformTransformationLaunchClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 33–41

```
35 Если (!IsForLaunchTransformationsProperty(InInitOptions.PropertyHandle))
37   Возвращает true
40 Возвращает !InClass->IsChildOf(UWaveformTransformationTrimFade::StaticClass())
```

<a id="sym-184576"></a>

## FWaveformTransformationLaunchClassFilter::IsUnloadedClassAllowed

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.cpp, строка 43 · function

```
bool FWaveformTransformationLaunchClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 43–51

```
45 Если (!IsForLaunchTransformationsProperty(InInitOptions.PropertyHandle))
47   Возвращает true
50 Возвращает !InUnloadedClassData->IsChildOf(UWaveformTransformationTrimFade::StaticClass())
```

<a id="sym-184577"></a>

## FWaveformEditorTransformationsSettingsCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.cpp, строка 53 · function

```
TSharedRef<IDetailCustomization> FWaveformEditorTransformationsSettingsCustomization::MakeInstance()
```

AST · строки 53–56

```
55 Возвращает MakeShared<FWaveformEditorTransformationsSettingsCustomization>()
```

<a id="sym-184578"></a>

## FWaveformEditorTransformationsSettingsCustomization::CustomizeDetails

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.cpp, строка 58 · function

```
void FWaveformEditorTransformationsSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 58–71

```
60 Объявляет — const TSharedPtr<IDetailsView> DetailsView = DetailLayout.GetDetailsViewSharedPtr();
61 Если (!DetailsView.IsValid())
63   Завершает вызов без значения
66 Объявляет — TArray<TSharedRef<IClassViewerFilter>> Filters;
69 Вызывает Filters.Add(MakeShared<FWaveformTransformationLaunchClassFilter>())
70 Вызывает DetailsView->SetClassViewerFilters(Filters)
```

<a id="sym-184579"></a>

## FWaveformTransformationLaunchClassFilter::IsClassAllowed

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.h, строка 15 · prototype

```
bool FWaveformTransformationLaunchClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-0185.md#sym-184575)

<a id="sym-184580"></a>

## FWaveformTransformationLaunchClassFilter::IsUnloadedClassAllowed

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.h, строка 16 · prototype

```
bool FWaveformTransformationLaunchClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-0185.md#sym-184576)

<a id="sym-184581"></a>

## FWaveformEditorTransformationsSettingsCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FWaveformEditorTransformationsSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0185.md#sym-184577)

<a id="sym-184582"></a>

## FWaveformEditorTransformationsSettingsCustomization::CustomizeDetails

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransformationsSettingsCustomization.h, строка 25 · prototype

```
void FWaveformEditorTransformationsSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0185.md#sym-184578)

<a id="sym-184583"></a>

## FWaveformEditorTransportController::FWaveformEditorTransportController

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 10 · function

```
FWaveformEditorTransportController::FWaveformEditorTransportController(UAudioComponent * InAudioComponent)
```

AST · строки 10–15

```
11 Инициализирует — : AudioComponent(InAudioComponent)
13 Вызывает check(InAudioComponent != nullptr)
14 Записывает в AudioComponentPlayStateChangedDelegateHandle значение InAudioComponent->OnAudioPlayStateChangedNative.AddRaw(this, &FWaveformEditorTransportController::HandleAudioComponentPlayStateChanged)
```

<a id="sym-184584"></a>

## FWaveformEditorTransportController::~FWaveformEditorTransportController

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 17 · function

```
FWaveformEditorTransportController::~FWaveformEditorTransportController()
```

AST · строки 17–22

```
19 Вызывает Stop()
20 Вызывает check(AudioComponent != nullptr)
21 Вызывает AudioComponent->OnAudioPlayStateChangedNative.Remove(AudioComponentPlayStateChangedDelegateHandle)
```

<a id="sym-184585"></a>

## FWaveformEditorTransportController::Play

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 24 · function

```
void FWaveformEditorTransportController::Play()
```

AST · строки 24–43

```
26 Если (!CanPlay())
28   Завершает вызов без значения
31 Если (IsPaused())
33   Вызывает AudioComponent->SetPaused(false)
35   Если (!bCachedTimeDuringPause)
37     Завершает вызов без значения
42 Вызывает AudioComponent->Play(CachedAudioStartTime)
```

<a id="sym-184586"></a>

## FWaveformEditorTransportController::Play

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 45 · function

```
void FWaveformEditorTransportController::Play(const float StartTime)
```

AST · строки 45–59

```
47 Если (!CanPlay())
49   Завершает вызов без значения
52 Если (IsPaused())
54   Вызывает AudioComponent->SetPaused(false)
57 Вызывает CacheStartTime(StartTime)
58 Вызывает AudioComponent->Play(CachedAudioStartTime)
```

<a id="sym-184587"></a>

## FWaveformEditorTransportController::Pause

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 61 · function

```
void FWaveformEditorTransportController::Pause()
```

Передаёт управление AudioComponent->SetPaused с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает AudioComponent->SetPaused(true)
```

<a id="sym-184588"></a>

## FWaveformEditorTransportController::Stop

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 67 · function

```
void FWaveformEditorTransportController::Stop()
```

AST · строки 67–82

```
69 Если (!CanStop())
71   Завершает вызов без значения
74 Вызывает AudioComponent->Stop()
76 Если (IsPaused())
78   Вызывает AudioComponent->SetPaused(false)
81 Записывает в bCachedTimeDuringPause значение false
```

<a id="sym-184589"></a>

## FWaveformEditorTransportController::TogglePlayback

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 84 · function

```
void FWaveformEditorTransportController::TogglePlayback()
```

AST · строки 84–94

```
86 Если (IsPlaying())
88   Вызывает Pause()
90 Иначе
92   Вызывает Play()
```

<a id="sym-184590"></a>

## FWaveformEditorTransportController::CanPlay

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 96 · function

```
bool FWaveformEditorTransportController::CanPlay() const
```

Возвращает результат SoundBaseIsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает SoundBaseIsValid()
```

<a id="sym-184591"></a>

## FWaveformEditorTransportController::CanStop

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 101 · function

```
bool FWaveformEditorTransportController::CanStop() const
```

AST · строки 101–104

```
103 Возвращает (IsPlaying() || IsPaused())
```

<a id="sym-184592"></a>

## FWaveformEditorTransportController::IsPaused

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 106 · function

```
bool FWaveformEditorTransportController::IsPaused() const
```

AST · строки 106–109

```
108 Возвращает AudioComponent->GetPlayState() == EAudioComponentPlayState::Paused
```

<a id="sym-184593"></a>

## FWaveformEditorTransportController::IsPlaying

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 111 · function

```
bool FWaveformEditorTransportController::IsPlaying() const
```

AST · строки 111–114

```
113 Возвращает AudioComponent->GetPlayState() == EAudioComponentPlayState::Playing
```

<a id="sym-184594"></a>

## FWaveformEditorTransportController::CacheStartTime

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 116 · function

```
void FWaveformEditorTransportController::CacheStartTime(const float StartTime)
```

AST · строки 116–129

```
118 Вызывает ensure(StartTime >= 0.0f)
119 Записывает в CachedAudioStartTime значение StartTime
121 Если (IsPaused())
123   Записывает в bCachedTimeDuringPause значение true
125 Иначе
127   Записывает в bCachedTimeDuringPause значение false
```

<a id="sym-184595"></a>

## FWaveformEditorTransportController::Seek

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 131 · function

```
void FWaveformEditorTransportController::Seek(const float SeekTime)
```

Передаёт управление AudioComponent->Play с аргументами SeekTime. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает AudioComponent->Play(SeekTime)
```

<a id="sym-184596"></a>

## FWaveformEditorTransportController::GetCachedAudioStartTimeAsPercentage

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 136 · function

```
float FWaveformEditorTransportController::GetCachedAudioStartTimeAsPercentage() const
```

AST · строки 136–164

```
138 Вызывает check(AudioComponent != nullptr)
140 Объявляет — float CachedAudioStartTimeAsPercentage = 0.0f;
142 Если (AudioComponent->Sound != nullptr)
144   Объявляет — TObjectPtr<USoundWave> AudioComponentSoundWave = Cast<USoundWave>(AudioComponent->Sound);
145   Если (AudioComponentSoundWave)
147     Объявляет — const FWaveTransformUObjectConfiguration& SoundWaveTransformationChainConfig = AudioComponentSoundWave->GetTransformationChainConfig();
148     Объявляет — float ActiveDuration = SoundWaveTransformationChainConfig.EndTime - SoundWaveTransformationChainConfig.StartTime;
149     Если (ActiveDuration <= 0.0f)
152       Записывает в ActiveDuration значение AudioComponent->Sound->Duration
154     Если (ActiveDuration > 0.0f)
156       Вызывает ensure(CachedAudioStartTime >= 0.0f)
157       Объявляет — const float PlaybackPercentage = CachedAudioStartTime / ActiveDuration;
158       Записывает в CachedAudioStartTimeAsPercentage значение FGenericPlatformMath::Fmod(PlaybackPercentage, 1.0f)
163 Возвращает CachedAudioStartTimeAsPercentage
```

<a id="sym-184597"></a>

## FWaveformEditorTransportController::SoundBaseIsValid

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 166 · function

```
const bool FWaveformEditorTransportController::SoundBaseIsValid() const
```

AST · строки 166–169

```
168 Возвращает AudioComponent->GetSound() != nullptr
```

<a id="sym-184598"></a>

## FWaveformEditorTransportController::HandleAudioComponentPlayStateChanged

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorTransportController.cpp, строка 171 · function

```
void FWaveformEditorTransportController::HandleAudioComponentPlayStateChanged(const UAudioComponent * InAudioComponent,EAudioComponentPlayState NewPlayState)
```

AST · строки 171–183

```
173 Вызывает ensure(InAudioComponent == AudioComponent)
175 Выбор ветви — switch (NewPlayState)
177   Ветка default
178     Выходит из ближайшего цикла или switch — break;
179   Ветка EAudioComponentPlayState::Stopped
180     Записывает в bCachedTimeDuringPause значение false
181     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-184599"></a>

## FWaveformEditorWaveWriter::FWaveformEditorWaveWriter

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 12 · function

```
FWaveformEditorWaveWriter::FWaveformEditorWaveWriter(USoundWave * InSoundWave)
```

AST · строки 12–17

```
13 Инициализирует — : SourceSoundWave(InSoundWave) , WaveWriter(MakeUnique<Audio::FSoundWavePCMWriter>()) , TargetChannelsFormat(GetSupportedFormatFromChannelCount(InSoundWave->NumChannels))
16 Пустое тело функции.
```

<a id="sym-184600"></a>

## FWaveformEditorWaveWriter::CanCreateSoundWaveAsset

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 19 · function

```
bool FWaveformEditorWaveWriter::CanCreateSoundWaveAsset() const
```

AST · строки 19–22

```
21 Возвращает SourceSoundWave != nullptr && WaveWriter != nullptr && WaveWriter->IsDone()
```

<a id="sym-184601"></a>

## FWaveformEditorWaveWriter::ExportTransformedWaveform

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 24 · function

```
void FWaveformEditorWaveWriter::ExportTransformedWaveform(bool bIsAsync)
```

AST · строки 24–95

```
26 Вызывает check(SourceSoundWave)
27 Вызывает check(WaveWriter)
29 Объявляет — const FString DefaultSuffix = TEXT("_Edited");
31 Объявляет — FString AssetName;
32 Объявляет — FString PackageName;
34 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
35 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(SourceSoundWave->GetOutermost()->GetName(), DefaultSuffix, PackageName, AssetName)
37 Объявляет — FString AssetPath = FPaths::GetPath(PackageName);
40 Записывает в AssetPath значение AssetPath.Replace(TEXT("/Game"), TEXT(""), ESearchCase::CaseSensitive)
42 Объявляет — Audio::TSampleBuffer<> BufferToWrite = GenerateSampleBuffer();
44 Объявляет — TFunction<void(const USoundWave*)> OnSoundWaveWritten = [AssetName, AssetPath](const USoundWave* ResultingWave) { UE_LOGF(LogWaveformEditor, Log, "Finished Exporting edited soundwave %ls/%ls", *AssetPath, *AssetName); TArray<UPackage*> PackagesToSave; if (ResultingWave == nullptr) { UE_LOGF(LogWaveformEditor, Warning, "Resulting Exported soundwave is null: %ls/%ls", *AssetPath, *AssetName); return; } if (!ResultingWave->IsValidLowLevel()) { UE_LOGF(LogWaveformEditor, Warning, "Resulting Exported soundwave is invalid: %ls/%ls", *AssetPath, *AssetName); return; } if (UPackage* SoundWavePackage = ResultingWave->GetPackage()) { PackagesToSave.Add(SoundWavePackage); SoundWavePackage->SetDirtyFlag(true); const FString PackageFileName = FPackageName::LongPackageNameToFilename(SoundWavePackage->GetName(), FPackageName::GetAssetPackageExtension()); const bool bSuccess = UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, false); if (bSuccess) { UE_LOGF(LogWaveformEditor, Log, "Exported soundwave saving succeeded: % ls / % ls", *AssetPath, *AssetName); } else { UE_LOGF(LogWaveformEditor, Warning, "Exported soundwave saving failed: %ls/%ls", *AssetPath, *AssetName); } } };
81 Если (bIsAsync)
83   Если (!WaveWriter->BeginWriteToSoundWave(AssetName, BufferToWrite, AssetPath, OnSoundWaveWritten, SourceSoundWave))
85     Вызывает UE_LOGF(LogWaveformEditor, Log, "Exporting async edited soundwave to %ls/%ls failed", *AssetPath, *AssetName)
88 Иначе
90   Если (!WaveWriter->SynchronouslyWriteSoundWave(BufferToWrite, &AssetName, &AssetPath, SourceSoundWave))
92     Вызывает UE_LOGF(LogWaveformEditor, Log, "Exporting edited soundwave to %ls/%ls failed", *AssetPath, *AssetName)
```

<a id="sym-184602"></a>

## FWaveformEditorWaveWriter::ExportTransformedWaveform::__anone28fa27f0102

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 44 · function

```
FWaveformEditorWaveWriter::ExportTransformedWaveform::__anone28fa27f0102(const USoundWave* ResultingWave)
```

Лямбда AST · строки 44–79

```
44 Захват лямбды — [AssetName, AssetPath]
45 Вызывает UE_LOGF(LogWaveformEditor, Log, "Finished Exporting edited soundwave %ls/%ls", *AssetPath, *AssetName)
46 Объявляет — TArray<UPackage*> PackagesToSave;
48 Если (ResultingWave == nullptr)
50   Вызывает UE_LOGF(LogWaveformEditor, Warning, "Resulting Exported soundwave is null: %ls/%ls", *AssetPath, *AssetName)
52   Завершает вызов без значения
55 Если (!ResultingWave->IsValidLowLevel())
57   Вызывает UE_LOGF(LogWaveformEditor, Warning, "Resulting Exported soundwave is invalid: %ls/%ls", *AssetPath, *AssetName)
59   Завершает вызов без значения
62 Если (UPackage* SoundWavePackage = ResultingWave->GetPackage())
64   Вызывает PackagesToSave.Add(SoundWavePackage)
66   Вызывает SoundWavePackage->SetDirtyFlag(true)
67   Объявляет — const FString PackageFileName = FPackageName::LongPackageNameToFilename(SoundWavePackage->GetName(), FPackageName::GetAssetPackageExtension());
68   Объявляет — const bool bSuccess = UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, false);
70   Если (bSuccess)
72     Вызывает UE_LOGF(LogWaveformEditor, Log, "Exported soundwave saving succeeded: % ls / % ls", *AssetPath, *AssetName)
74   Иначе
76     Вызывает UE_LOGF(LogWaveformEditor, Warning, "Exported soundwave saving failed: %ls/%ls", *AssetPath, *AssetName)
```

<a id="sym-184603"></a>

## FWaveformEditorWaveWriter::GetExportChannelsFormat

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 97 · function

```
WaveformEditorWaveWriter::EChannelFormat FWaveformEditorWaveWriter::GetExportChannelsFormat() const
```

AST · строки 97–100

```
99 Возвращает TargetChannelsFormat
```

<a id="sym-184604"></a>

## FWaveformEditorWaveWriter::SetExportChannelsFormat

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 102 · function

```
void FWaveformEditorWaveWriter::SetExportChannelsFormat(const WaveformEditorWaveWriter::EChannelFormat InTargetChannelFormat)
```

Выполняет присваивание TargetChannelsFormat из InTargetChannelFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в TargetChannelsFormat значение InTargetChannelFormat
```

<a id="sym-184605"></a>

## FWaveformEditorWaveWriter::GetSupportedFormatFromChannelCount

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 107 · function

```
WaveformEditorWaveWriter::EChannelFormat FWaveformEditorWaveWriter::GetSupportedFormatFromChannelCount(const int InChannelCount) const
```

AST · строки 107–124

```
109 Объявляет — WaveformEditorWaveWriter::EChannelFormat OutSupportedFormat = DefaultExportFormat;
111 Выбор ветви — switch (InChannelCount)
113   Ветка 1
114     Записывает в OutSupportedFormat значение WaveformEditorWaveWriter::EChannelFormat::Mono
115     Выходит из ближайшего цикла или switch — break;
116   Ветка 2
117     Записывает в OutSupportedFormat значение WaveformEditorWaveWriter::EChannelFormat::Stereo
118     Выходит из ближайшего цикла или switch — break;
119   Ветка default
120     Выходит из ближайшего цикла или switch — break;
123 Возвращает OutSupportedFormat
```

<a id="sym-184606"></a>

## FWaveformEditorWaveWriter::GenerateSampleBuffer

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 126 · function

```
Audio::TSampleBuffer<int16> FWaveformEditorWaveWriter::GenerateSampleBuffer() const
```

AST · строки 126–187

```
128 Объявляет — TArray<uint8> RawPCMData;
129 Объявляет — uint16 NumChannels;
130 Объявляет — uint32 SampleRate;
132 Если (!SourceSoundWave->GetImportedSoundWaveData(RawPCMData, SampleRate, NumChannels))
134   Вызывает UE_LOGF(LogInit, Warning, "Failed to get imported soundwave data for file: %ls. Edited waveform will not be rendered.", *SourceSoundWave->GetPathName())
135   Возвращает Audio::TSampleBuffer<>()
138 Объявляет — uint32 NumSamples = RawPCMData.Num() * sizeof(uint8) / sizeof(int16);
140 Объявляет — Audio::FAlignedFloatBuffer Buffer;
141 Вызывает Buffer.SetNumUninitialized(NumSamples)
143 Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((int16*)RawPCMData.GetData(), NumSamples), Buffer)
145 Если (SourceSoundWave->Transformations.Num() > 0)
147   Объявляет — Audio::FWaveformTransformationWaveInfo TransformationInfo;
149   Записывает в TransformationInfo.Audio значение &Buffer
150   Записывает в TransformationInfo.NumChannels значение NumChannels
151   Записывает в TransformationInfo.SampleRate значение SampleRate
153   Объявляет — TArray<Audio::FTransformationPtr> Transformations = SourceSoundWave->CreateTransformations();
155   Перебор — for (const Audio::FTransformationPtr& Transformation : Transformations)
157     Вызывает Transformation->ProcessAudio(TransformationInfo)
160   Вызывает NormalizeBufferToValue(Buffer, 1.f)
162   Записывает в SampleRate значение TransformationInfo.SampleRate
163   Записывает в NumChannels значение TransformationInfo.NumChannels
164   Записывает в NumSamples значение Buffer.Num()
166   Вызывает check(NumChannels > 0)
167   Вызывает check(SampleRate > 0)
170 Если (GetSupportedFormatFromChannelCount(NumChannels) == TargetChannelsFormat)
172   Объявляет — Audio::TSampleBuffer<> OutBuffer(Buffer, NumChannels, SampleRate);
173   Возвращает MoveTemp(OutBuffer)
177 Выбор ветви — switch (TargetChannelsFormat)
179   Ветка WaveformEditorWaveWriter::EChannelFormat::Mono
180     Возвращает DownmixBufferToMono(Buffer, NumChannels, SampleRate)
181   Ветка WaveformEditorWaveWriter::EChannelFormat::Stereo
182     Возвращает UpmixBufferToStereo(Buffer, NumChannels, SampleRate)
183   Ветка default
184     Объявляет — Audio::TSampleBuffer<int16> OutBuffer(Buffer, NumChannels, SampleRate);
185     Возвращает MoveTemp(OutBuffer)
```

<a id="sym-184607"></a>

## FWaveformEditorWaveWriter::DownmixBufferToMono

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 189 · function

```
Audio::TSampleBuffer<int16> FWaveformEditorWaveWriter::DownmixBufferToMono(const Audio::FAlignedFloatBuffer & InSampleBuffer,const uint32 InNumChannels,const uint32 InSampleRate) const
```

AST с фрагментами · строки 189–209

```
191 Вызывает check(InNumChannels > 0)
193 Если (InNumChannels < 2)
195   Объявляет — Audio::TSampleBuffer<int16> OutBuffer(InSampleBuffer, InNumChannels, InSampleRate);
196   Возвращает MoveTemp(OutBuffer)
199 Объявляет — Audio::TSampleBuffer<float> FloatSampleBuffer(InSampleBuffer, InNumChannels, InSampleRate);
200 Вызывает FloatSampleBuffer.MixBufferToChannels(1)
201 Объявляет — Audio::FAlignedFloatBuffer MonoBuffer;
202 Вызывает MonoBuffer.SetNumUninitialized(FloatSampleBuffer.GetNumSamples())
203 Записывает в MonoBuffer значение FloatSampleBuffer.GetArrayView()
204 Вызывает NormalizeBufferToValue(MonoBuffer, 1.f)
206 Объявляет — Audio::TSampleBuffer<int16> OutMonoBuffer = Audio::TSampleBuffer<int16>(MonoBuffer, 1, FloatSampleBuffer.GetSampleRate());
208 Возвращает MoveTemp(OutMonoBuffer)
```

<a id="sym-184608"></a>

## FWaveformEditorWaveWriter::UpmixBufferToStereo

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 211 · function

```
Audio::TSampleBuffer<int16> FWaveformEditorWaveWriter::UpmixBufferToStereo(const Audio::FAlignedFloatBuffer & InSampleBuffer,const uint32 InNumChannels,const uint32 InSampleRate) const
```

AST с фрагментами · строки 211–235

```
213 Вызывает check(InNumChannels > 0)
215 Если (InNumChannels > 1)
217   Объявляет — Audio::TSampleBuffer<int16> OutBuffer(InSampleBuffer, InNumChannels, InSampleRate);
218   Возвращает MoveTemp(OutBuffer)
221 Объявляет — Audio::FAlignedFloatBuffer StereoBuffer;
222 Вызывает StereoBuffer.SetNumUninitialized(InSampleBuffer.Num() * 2)
224 Цикл — for (int32 i = 0; i < InSampleBuffer.Num(); ++i)
226   Объявляет — const uint32 StereoFrameIndex = i * 2;
227   Записывает в StereoBuffer[StereoFrameIndex] значение InSampleBuffer[i]
228   Записывает в StereoBuffer[StereoFrameIndex + 1] значение InSampleBuffer[i]
231 Вызывает NormalizeBufferToValue(StereoBuffer, 1.f)
233 Объявляет — Audio::TSampleBuffer<int16> OutBuffer(StereoBuffer, 2, InSampleRate);
234 Возвращает MoveTemp(OutBuffer)
```

<a id="sym-184609"></a>

## FWaveformEditorWaveWriter::NormalizeBufferToValue

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.cpp, строка 237 · function

```
void FWaveformEditorWaveWriter::NormalizeBufferToValue(Audio::FAlignedFloatBuffer & InOutBuffer,const float InTargetMaxValue) const
```

AST · строки 237–245

```
239 Объявляет — const float MaxValue = Audio::ArrayMaxAbsValue(InOutBuffer);
241 Если (MaxValue > InTargetMaxValue)
243   Вызывает Audio::ArrayMultiplyByConstantInPlace(InOutBuffer, InTargetMaxValue / MaxValue)
```

<a id="sym-184610"></a>

## FWaveformEditorWaveWriter::FWaveformEditorWaveWriter

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 22 · prototype

```
FWaveformEditorWaveWriter::FWaveformEditorWaveWriter(USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0185.md#sym-184599)

<a id="sym-184611"></a>

## FWaveformEditorWaveWriter::CanCreateSoundWaveAsset

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 24 · prototype

```
bool FWaveformEditorWaveWriter::CanCreateSoundWaveAsset() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184600)

<a id="sym-184612"></a>

## FWaveformEditorWaveWriter::ExportTransformedWaveform

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 27 · prototype

```
void FWaveformEditorWaveWriter::ExportTransformedWaveform(bool bIsAsync)
```

[Разбор связанной реализации](symbols-0185.md#sym-184601)

Комментарий исходника

```
bIsAsync allows the editor to not hang per file say on bulk operations vs. specific cases that must have sync behaviour like tests
```

<a id="sym-184613"></a>

## FWaveformEditorWaveWriter::GetExportChannelsFormat

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 29 · prototype

```
WaveformEditorWaveWriter::EChannelFormat FWaveformEditorWaveWriter::GetExportChannelsFormat() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184603)

<a id="sym-184614"></a>

## FWaveformEditorWaveWriter::SetExportChannelsFormat

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 30 · prototype

```
void FWaveformEditorWaveWriter::SetExportChannelsFormat(const WaveformEditorWaveWriter::EChannelFormat InTargetChannelFormat)
```

[Разбор связанной реализации](symbols-0185.md#sym-184604)

<a id="sym-184615"></a>

## FWaveformEditorWaveWriter::GetSupportedFormatFromChannelCount

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 33 · prototype

```
WaveformEditorWaveWriter::EChannelFormat FWaveformEditorWaveWriter::GetSupportedFormatFromChannelCount(const int InChannelCount) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184605)

<a id="sym-184616"></a>

## FWaveformEditorWaveWriter::GenerateSampleBuffer

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 35 · prototype

```
Audio::TSampleBuffer<int16> FWaveformEditorWaveWriter::GenerateSampleBuffer() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184606)

<a id="sym-184617"></a>

## FWaveformEditorWaveWriter::DownmixBufferToMono

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 36 · prototype

```
Audio::TSampleBuffer<int16> FWaveformEditorWaveWriter::DownmixBufferToMono(const Audio::FAlignedFloatBuffer & InSampleBuffer,const uint32 InNumChannels,const uint32 InSampleRate) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184607)

<a id="sym-184618"></a>

## FWaveformEditorWaveWriter::UpmixBufferToStereo

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 37 · prototype

```
Audio::TSampleBuffer<int16> FWaveformEditorWaveWriter::UpmixBufferToStereo(const Audio::FAlignedFloatBuffer & InSampleBuffer,const uint32 InNumChannels,const uint32 InSampleRate) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184608)

<a id="sym-184619"></a>

## FWaveformEditorWaveWriter::NormalizeBufferToValue

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Private/WaveformEditorWaveWriter.h, строка 39 · prototype

```
void FWaveformEditorWaveWriter::NormalizeBufferToValue(Audio::FAlignedFloatBuffer & InOutBuffer,const float InTargetMaxValue) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184609)

<a id="sym-184620"></a>

## IWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/IWaveformEditorInstantiator.h, строка 12 · prototype

```
void IWaveformEditorInstantiator::ExtendContentBrowserSelectionMenu()
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-184621"></a>

## IWaveformEditorInstantiator::RegisterAsSoundwaveEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/IWaveformEditorInstantiator.h, строка 13 · prototype

```
void IWaveformEditorInstantiator::RegisterAsSoundwaveEditor()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-184622"></a>

## IWaveformEditorInstantiator::CreateWaveformEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/IWaveformEditorInstantiator.h, строка 16 · prototype

```
void IWaveformEditorInstantiator::CreateWaveformEditor(TArray<USoundWave * > SoundWavesToEdit)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-184623"></a>

## IWaveformEditorModule::RegisterContentBrowserExtensions

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/IWaveformEditorModule.h, строка 12 · prototype

```
void IWaveformEditorModule::RegisterContentBrowserExtensions(IWaveformEditorInstantiator * Instantiator)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-184624"></a>

## FTransformedWaveformView::IsValid

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/TransformedWaveformView.h, строка 13 · function

```
bool FTransformedWaveformView::IsValid()
```

AST · строки 13–16

```
15 Возвращает ViewWidget.IsValid() && DataProvider.IsValid()
```

<a id="sym-184625"></a>

## FWaveformEditor::Init

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 31 · prototype

```
UE_API bool FWaveformEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundWave * SoundWaveToEdit)
```

[Разбор связанной реализации](symbols-0185.md#sym-184375)

<a id="sym-184626"></a>

## FWaveformEditor::~FWaveformEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 32 · prototype

```
UE_API FWaveformEditor::~FWaveformEditor()
```

[Разбор связанной реализации](symbols-0185.md#sym-184378)

<a id="sym-184627"></a>

## FWaveformEditor::CloseWindow

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 35 · prototype

```
UE_API bool FWaveformEditor::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0185.md#sym-184377)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-184628"></a>

## FWaveformEditor::RegisterTabSpawners

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 36 · prototype

```
UE_API void FWaveformEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0185.md#sym-184419)

<a id="sym-184629"></a>

## FWaveformEditor::UnregisterTabSpawners

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 37 · prototype

```
UE_API void FWaveformEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0185.md#sym-184420)

<a id="sym-184630"></a>

## FWaveformEditor::GetEditorName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 38 · prototype

```
UE_API FName FWaveformEditor::GetEditorName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184492)

<a id="sym-184631"></a>

## FWaveformEditor::GetToolkitFName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 39 · prototype

```
UE_API FName FWaveformEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184493)

<a id="sym-184632"></a>

## FWaveformEditor::GetBaseToolkitName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 40 · prototype

```
UE_API FText FWaveformEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184494)

<a id="sym-184633"></a>

## FWaveformEditor::GetVisibilityWhileAssetCompiling

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 41 · prototype

```
UE_API EVisibility FWaveformEditor::GetVisibilityWhileAssetCompiling() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184495)

<a id="sym-184634"></a>

## FWaveformEditor::GetWorldCentricTabPrefix

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 42 · prototype

```
UE_API FString FWaveformEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184496)

<a id="sym-184635"></a>

## FWaveformEditor::GetWorldCentricTabColorScale

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 43 · prototype

```
UE_API FLinearColor FWaveformEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184497)

<a id="sym-184636"></a>

## FWaveformEditor::OnAssetReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 45 · prototype

```
UE_API void FWaveformEditor::OnAssetReimport(UObject * ReimportedObject,bool bSuccessfullReimport)
```

[Разбор связанной реализации](symbols-0185.md#sym-184498)

<a id="sym-184637"></a>

## FWaveformEditor::NotifyPreChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 48 · prototype

```
UE_API void FWaveformEditor::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0185.md#sym-184499)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-184638"></a>

## FWaveformEditor::NotifyPostChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 49 · prototype

```
UE_API void FWaveformEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0185.md#sym-184500)

<a id="sym-184639"></a>

## FWaveformEditor::PostUndo

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 52 · prototype

```
UE_API void FWaveformEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0185.md#sym-184504)

Комментарий исходника

```
FEditorUndo interface
```

<a id="sym-184640"></a>

## FWaveformEditor::PostRedo

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 53 · prototype

```
UE_API void FWaveformEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0185.md#sym-184506)

<a id="sym-184641"></a>

## FWaveformEditor::MatchesContext

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 54 · prototype

```
UE_API bool FWaveformEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184507)

<a id="sym-184642"></a>

## FWaveformEditor::InitToolMenuContext

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 55 · prototype

```
UE_API void FWaveformEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0185.md#sym-184508)

<a id="sym-184643"></a>

## FWaveformEditor::ExportWaveform

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 57 · prototype

```
UE_API void FWaveformEditor::ExportWaveform(bool bIsAsync)
```

[Разбор связанной реализации](symbols-0185.md#sym-184509)

<a id="sym-184644"></a>

## FWaveformEditor::SkipToNextMarker

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 60 · prototype

```
UE_API void FWaveformEditor::SkipToNextMarker()
```

[Разбор связанной реализации](symbols-0185.md#sym-184398)

Комментарий исходника

```
Skips the playhead to the next marker
```

<a id="sym-184645"></a>

## FWaveformEditor::ResetPlaybackToStart

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 61 · prototype

```
UE_API void FWaveformEditor::ResetPlaybackToStart()
```

[Разбор связанной реализации](symbols-0185.md#sym-184418)

<a id="sym-184646"></a>

## FWaveformEditor::GetTransportCoordinator

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 63 · function

```
TSharedPtr<class FSparseSampledSequenceTransportCoordinator> FWaveformEditor::GetTransportCoordinator()
```

AST · строки 63–63

```
63 Возвращает TransportCoordinator
```

<a id="sym-184647"></a>

## FWaveformEditor::GetPlayheadFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 64 · function

```
const int64 FWaveformEditor::GetPlayheadFramePosition() const
```

AST · строки 64–64

```
64 Возвращает WaveformView.ViewWidget.IsValid() ? WaveformView.ViewWidget->GetPlayheadFramePosition() : 0
```

<a id="sym-184648"></a>

## FWaveformEditor::InitializeAudioComponent

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 69 · prototype

```
UE_API bool FWaveformEditor::InitializeAudioComponent()
```

[Разбор связанной реализации](symbols-0185.md#sym-184411)

<a id="sym-184649"></a>

## FWaveformEditor::CreateTransportController

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 70 · prototype

```
UE_API bool FWaveformEditor::CreateTransportController()
```

[Разбор связанной реализации](symbols-0185.md#sym-184412)

<a id="sym-184650"></a>

## FWaveformEditor::InitializeZoom

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 71 · prototype

```
UE_API bool FWaveformEditor::InitializeZoom()
```

[Разбор связанной реализации](symbols-0185.md#sym-184413)

<a id="sym-184651"></a>

## FWaveformEditor::BindDelegates

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 72 · prototype

```
UE_API bool FWaveformEditor::BindDelegates()
```

[Разбор связанной реализации](symbols-0185.md#sym-184414)

<a id="sym-184652"></a>

## FWaveformEditor::SetUpAssetReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 73 · prototype

```
UE_API bool FWaveformEditor::SetUpAssetReimport()
```

[Разбор связанной реализации](symbols-0185.md#sym-184415)

<a id="sym-184653"></a>

## FWaveformEditor::ExecuteReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 74 · prototype

```
UE_API void FWaveformEditor::ExecuteReimport()
```

[Разбор связанной реализации](symbols-0185.md#sym-184416)

<a id="sym-184654"></a>

## FWaveformEditor::ExecuteOverwriteTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 75 · prototype

```
UE_API void FWaveformEditor::ExecuteOverwriteTransformations()
```

[Разбор связанной реализации](symbols-0185.md#sym-184417)

<a id="sym-184655"></a>

## FWaveformEditor::SetupStandaloneLayout

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 78 · prototype

```
UE_API const TSharedRef<FTabManager::FLayout> FWaveformEditor::SetupStandaloneLayout()
```

[Разбор связанной реализации](symbols-0185.md#sym-184513)

Комментарий исходника

```
Sets the wave editor layout
```

<a id="sym-184656"></a>

## FWaveformEditor::RegisterToolbar

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 81 · prototype

```
UE_API bool FWaveformEditor::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0185.md#sym-184421)

Комментарий исходника

```
Toolbar Setup
```

<a id="sym-184657"></a>

## FWaveformEditor::BindCommands

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 82 · prototype

```
UE_API bool FWaveformEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0185.md#sym-184438)

<a id="sym-184658"></a>

## FWaveformEditor::GenerateFadeInOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 83 · prototype

```
UE_API TSharedRef<SWidget> FWaveformEditor::GenerateFadeInOptionsMenu()
```

[Разбор связанной реализации](symbols-0185.md#sym-184433)

<a id="sym-184659"></a>

## FWaveformEditor::GenerateFadeOutOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 84 · prototype

```
UE_API TSharedRef<SWidget> FWaveformEditor::GenerateFadeOutOptionsMenu()
```

[Разбор связанной реализации](symbols-0185.md#sym-184434)

<a id="sym-184660"></a>

## FWaveformEditor::GenerateExportOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 85 · prototype

```
UE_API TSharedRef<SWidget> FWaveformEditor::GenerateExportOptionsMenu()
```

[Разбор связанной реализации](symbols-0185.md#sym-184435)

<a id="sym-184661"></a>

## FWaveformEditor::GenerateImportOptionsMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 86 · prototype

```
UE_API TSharedRef<SWidget> FWaveformEditor::GenerateImportOptionsMenu()
```

[Разбор связанной реализации](symbols-0185.md#sym-184436)

<a id="sym-184662"></a>

## FWaveformEditor::CanExecuteReimport

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 87 · prototype

```
UE_API bool FWaveformEditor::CanExecuteReimport() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184437)

<a id="sym-184663"></a>

## FWaveformEditor::SpawnTab_Properties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 90 · prototype

```
UE_API TSharedRef<SDockTab> FWaveformEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0185.md#sym-184514)

Комментарий исходника

```
Details tabs set up
```

<a id="sym-184664"></a>

## FWaveformEditor::SpawnTab_Transformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 91 · prototype

```
UE_API TSharedRef<SDockTab> FWaveformEditor::SpawnTab_Transformations(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0185.md#sym-184515)

<a id="sym-184665"></a>

## FWaveformEditor::CreateDetailsViews

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 92 · prototype

```
UE_API bool FWaveformEditor::CreateDetailsViews()
```

[Разбор связанной реализации](symbols-0185.md#sym-184510)

<a id="sym-184666"></a>

## FWaveformEditor::SpawnTab_WaveformDisplay

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 95 · prototype

```
UE_API TSharedRef<SDockTab> FWaveformEditor::SpawnTab_WaveformDisplay(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0185.md#sym-184512)

Комментарий исходника

```
Waveform view tab setup
```

<a id="sym-184667"></a>

## FWaveformEditor::CreateWaveformView

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 96 · prototype

```
UE_API bool FWaveformEditor::CreateWaveformView()
```

[Разбор связанной реализации](symbols-0185.md#sym-184516)

<a id="sym-184668"></a>

## FWaveformEditor::CreateTransportCoordinator

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 97 · prototype

```
UE_API bool FWaveformEditor::CreateTransportCoordinator()
```

[Разбор связанной реализации](symbols-0185.md#sym-184519)

<a id="sym-184669"></a>

## FWaveformEditor::BindWaveformViewDelegates

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 98 · prototype

```
UE_API void FWaveformEditor::BindWaveformViewDelegates(FWaveformEditorSequenceDataProvider & ViewDataProvider,STransformedWaveformViewPanel & ViewWidget)
```

[Разбор связанной реализации](symbols-0185.md#sym-184517)

<a id="sym-184670"></a>

## FWaveformEditor::RemoveWaveformViewDelegates

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 99 · prototype

```
UE_API void FWaveformEditor::RemoveWaveformViewDelegates(FWaveformEditorSequenceDataProvider & ViewDataProvider,STransformedWaveformViewPanel & ViewWidget)
```

[Разбор связанной реализации](symbols-0185.md#sym-184518)

<a id="sym-184671"></a>

## FWaveformEditor::HandlePlaybackPercentageChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 102 · prototype

```
UE_API void FWaveformEditor::HandlePlaybackPercentageChange(const UAudioComponent * InComponent,const USoundWave * InSoundWave,const float InPlaybackPercentage)
```

[Разбор связанной реализации](symbols-0185.md#sym-184520)

Комментарий исходника

```
Playback delegates handlers
```

<a id="sym-184672"></a>

## FWaveformEditor::HandleAudioComponentPlayStateChanged

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 103 · prototype

```
UE_API void FWaveformEditor::HandleAudioComponentPlayStateChanged(const UAudioComponent * InAudioComponent,EAudioComponentPlayState NewPlayState)
```

[Разбор связанной реализации](symbols-0185.md#sym-184521)

<a id="sym-184673"></a>

## FWaveformEditor::HandlePlayheadScrub

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 104 · prototype

```
UE_API void FWaveformEditor::HandlePlayheadScrub(const float InTargetPlayBackRatio,const bool bIsMoving)
```

[Разбор связанной реализации](symbols-0185.md#sym-184524)

<a id="sym-184674"></a>

## FWaveformEditor::HandleRenderDataUpdate

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 107 · prototype

```
UE_API void FWaveformEditor::HandleRenderDataUpdate()
```

[Разбор связанной реализации](symbols-0185.md#sym-184522)

Комментарий исходника

```
Data View Delegates Handlers
```

<a id="sym-184675"></a>

## FWaveformEditor::HandleDisplayRangeUpdate

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 108 · prototype

```
UE_API void FWaveformEditor::HandleDisplayRangeUpdate(const TRange<double>)
```

[Разбор связанной реализации](symbols-0185.md#sym-184523)

<a id="sym-184676"></a>

## FWaveformEditor::AddReferencedObjects

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 111 · prototype

```
UE_API void FWaveformEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0185.md#sym-184525)

Комментарий исходника

```
FGCObject overrides
```

<a id="sym-184677"></a>

## FWaveformEditor::GetReferencerName

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 112 · prototype

```
UE_API FString FWaveformEditor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184526)

<a id="sym-184678"></a>

## FWaveformEditor::CanPressPlayButton

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 113 · prototype

```
UE_API bool FWaveformEditor::CanPressPlayButton() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184527)

<a id="sym-184679"></a>

## FWaveformEditor::CreateWaveWriter

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 114 · prototype

```
UE_API bool FWaveformEditor::CreateWaveWriter()
```

[Разбор связанной реализации](symbols-0185.md#sym-184528)

<a id="sym-184680"></a>

## FWaveformEditor::GetWaveformEditorTransformationsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 115 · prototype

```
UE_API const UWaveformEditorTransformationsSettings * FWaveformEditor::GetWaveformEditorTransformationsSettings() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184529)

<a id="sym-184681"></a>

## FWaveformEditor::AddDefaultTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 116 · prototype

```
UE_API void FWaveformEditor::AddDefaultTransformations()
```

[Разбор связанной реализации](symbols-0185.md#sym-184379)

<a id="sym-184682"></a>

## FWaveformEditor::NotifyPostTransformationChange

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 119 · prototype

```
UE_API void FWaveformEditor::NotifyPostTransformationChange(const EPropertyChangeType::Type & PropertyChangeType=EPropertyChangeType::ArrayAdd)
```

[Разбор связанной реализации](symbols-0185.md#sym-184380)

Комментарий исходника

```
Transformation Functions
```

<a id="sym-184683"></a>

## FWaveformEditor::GetTrimFadeTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 121 · prototype

```
UE_API TObjectPtr<UWaveformTransformationTrimFade> FWaveformEditor::GetTrimFadeTransformation() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184382)

Комментарий исходника

```
Relies on there being only one TrimFade Transformation on the soundwave
```

<a id="sym-184684"></a>

## FWaveformEditor::GetOrAddTrimFadeTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 122 · prototype

```
UE_API TObjectPtr<UWaveformTransformationTrimFade> FWaveformEditor::GetOrAddTrimFadeTransformation(const bool bMarkModify=true)
```

[Разбор связанной реализации](symbols-0185.md#sym-184381)

<a id="sym-184685"></a>

## FWaveformEditor::GetOrAddMarkerTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 124 · prototype

```
UE_API TObjectPtr<UWaveformTransformationMarkers> FWaveformEditor::GetOrAddMarkerTransformation()
```

[Разбор связанной реализации](symbols-0185.md#sym-184384)

<a id="sym-184686"></a>

## FWaveformEditor::GetMarkerTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 126 · prototype

```
UE_API TObjectPtr<UWaveformTransformationMarkers> FWaveformEditor::GetMarkerTransformation() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184385)

Комментарий исходника

```
Relies on there being only one Marker Transformation on the soundwave
```

<a id="sym-184687"></a>

## FWaveformEditor::AddMarkerTransformation

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 127 · prototype

```
UE_API TObjectPtr<UWaveformTransformationMarkers> FWaveformEditor::AddMarkerTransformation()
```

[Разбор связанной реализации](symbols-0185.md#sym-184387)

<a id="sym-184688"></a>

## FWaveformEditor::BindDelegatesForActiveTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 130 · prototype

```
UE_API void FWaveformEditor::BindDelegatesForActiveTransformations()
```

[Разбор связанной реализации](symbols-0185.md#sym-184388)

Комментарий исходника

```
Get all active transformations and bind the waveform editor delegates
```

<a id="sym-184689"></a>

## FWaveformEditor::UnBindDelegatesForActiveTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 131 · prototype

```
UE_API void FWaveformEditor::UnBindDelegatesForActiveTransformations()
```

[Разбор связанной реализации](symbols-0185.md#sym-184391)

<a id="sym-184690"></a>

## FWaveformEditor::ToggleFadeIn

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 133 · prototype

```
UE_API void FWaveformEditor::ToggleFadeIn()
```

[Разбор связанной реализации](symbols-0185.md#sym-184392)

<a id="sym-184691"></a>

## FWaveformEditor::CanFadeIn

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 134 · prototype

```
UE_API bool FWaveformEditor::CanFadeIn()
```

[Разбор связанной реализации](symbols-0185.md#sym-184393)

<a id="sym-184692"></a>

## FWaveformEditor::ToggleFadeOut

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 136 · prototype

```
UE_API void FWaveformEditor::ToggleFadeOut()
```

[Разбор связанной реализации](symbols-0185.md#sym-184394)

<a id="sym-184693"></a>

## FWaveformEditor::CanFadeOut

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 137 · prototype

```
UE_API bool FWaveformEditor::CanFadeOut()
```

[Разбор связанной реализации](symbols-0185.md#sym-184395)

<a id="sym-184694"></a>

## FWaveformEditor::CreateMarker

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 138 · prototype

```
UE_API void FWaveformEditor::CreateMarker(bool bIsLoopRegion)
```

[Разбор связанной реализации](symbols-0185.md#sym-184396)

<a id="sym-184695"></a>

## FWaveformEditor::DeleteMarker

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 139 · prototype

```
UE_API void FWaveformEditor::DeleteMarker()
```

[Разбор связанной реализации](symbols-0185.md#sym-184397)

<a id="sym-184696"></a>

## FWaveformEditor::SkipToNextZeroCrossing

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 140 · prototype

```
UE_API void FWaveformEditor::SkipToNextZeroCrossing()
```

[Разбор связанной реализации](symbols-0185.md#sym-184399)

<a id="sym-184697"></a>

## FWaveformEditor::RegenerateTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 141 · prototype

```
UE_API void FWaveformEditor::RegenerateTransformations()
```

[Разбор связанной реализации](symbols-0185.md#sym-184400)

<a id="sym-184698"></a>

## FWaveformEditor::UpdateTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 142 · prototype

```
UE_API void FWaveformEditor::UpdateTransformations(bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0185.md#sym-184401)

<a id="sym-184699"></a>

## FWaveformEditor::UpdateRenderElements

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 143 · prototype

```
UE_API void FWaveformEditor::UpdateRenderElements()
```

[Разбор связанной реализации](symbols-0185.md#sym-184402)

<a id="sym-184700"></a>

## FWaveformEditor::UpdateTransportState

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 144 · prototype

```
UE_API void FWaveformEditor::UpdateTransportState()
```

[Разбор связанной реализации](symbols-0185.md#sym-184502)

<a id="sym-184701"></a>

## FWaveformEditor::UpdateSoundWaveProperties

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 148 · prototype

```
UE_API void FWaveformEditor::UpdateSoundWaveProperties()
```

[Разбор связанной реализации](symbols-0185.md#sym-184503)

Комментарий исходника

```
Update SoundWave LUFS and SamplePeak values
```

<a id="sym-184702"></a>

## FWaveformEditor::NotifySoundWavePostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 153 · prototype

```
UE_API void FWaveformEditor::NotifySoundWavePostEditChangeProperty(const FName & PropertyName,const EPropertyChangeType::Type PropertyChangeType=EPropertyChangeType::ValueSet)
```

[Разбор связанной реализации](symbols-0185.md#sym-184404)

Комментарий исходника

```
SoundWave->PostEditChange() calls UpdateAsset() which kills all playback of the sound asset.
Calling SoundWave->PostEditChangeProperty(PropertyChangedEvent) with a valid property event avoids this.
```

<a id="sym-184703"></a>

## FWaveformEditor::ModifyMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 155 · prototype

```
UE_API void FWaveformEditor::ModifyMarkerLoopRegion(ELoopModificationControls Modification)
```

[Разбор связанной реализации](symbols-0185.md#sym-184405)

<a id="sym-184704"></a>

## FWaveformEditor::CycleMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 156 · prototype

```
UE_API void FWaveformEditor::CycleMarkerLoopRegion(ELoopModificationControls Modification)
```

[Разбор связанной реализации](symbols-0185.md#sym-184406)

<a id="sym-184705"></a>

## FWaveformEditor::SetCuePointOrigin

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 158 · prototype

```
UE_API void FWaveformEditor::SetCuePointOrigin(TObjectPtr<UWaveformTransformationMarkers> MarkerTransformation)
```

[Разбор связанной реализации](symbols-0185.md#sym-184407)

<a id="sym-184706"></a>

## FWaveformEditor::PromptToChangeCuePointOrigin

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 159 · prototype

```
UE_API void FWaveformEditor::PromptToChangeCuePointOrigin()
```

[Разбор связанной реализации](symbols-0185.md#sym-184408)

<a id="sym-184707"></a>

## FWaveformEditor::GetReimportButtonToolTip

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 226 · prototype

```
UE_API FText FWaveformEditor::GetReimportButtonToolTip() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184530)

<a id="sym-184708"></a>

## FWaveformEditor::GetExportButtonToolTip

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditor.h, строка 227 · prototype

```
UE_API FText FWaveformEditor::GetExportButtonToolTip() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184531)

<a id="sym-184709"></a>

## FWaveformEditorCommands::FWaveformEditorCommands

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorCommands.h, строка 12 · prototype

```
FWaveformEditorCommands::FWaveformEditorCommands()
```

[Разбор связанной реализации](symbols-0185.md#sym-184532)

<a id="sym-184710"></a>

## FWaveformEditorCommands::RegisterCommands

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorCommands.h, строка 14 · prototype

```
void FWaveformEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0185.md#sym-184533)

<a id="sym-184711"></a>

## FWaveformEditorCommands::Get

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorCommands.h, строка 15 · prototype

```
const FWaveformEditorCommands & FWaveformEditorCommands::Get()
```

[Разбор связанной реализации](symbols-0185.md#sym-184534)

<a id="sym-184712"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWaveformEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-184713"></a>

## WaveformAnalysis::AnalyzeSoundWaveLoudness

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorModule.h, строка 16 · prototype

```
bool WaveformAnalysis::AnalyzeSoundWaveLoudness(UObject * Object,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0185.md#sym-184559)

Комментарий исходника

```
Analyzes loudness of a sound wave and sets LUFS/SamplePeakDB values. 
 Returns true if a soundwave was analyzed.
```

<a id="sym-184714"></a>

## FWaveformEditorModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorModule.h, строка 22 · prototype

```
void FWaveformEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0185.md#sym-184560)

<a id="sym-184715"></a>

## FWaveformEditorModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorModule.h, строка 23 · prototype

```
void FWaveformEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0185.md#sym-184565)

<a id="sym-184716"></a>

## FWaveformEditorModule::RegisterContentBrowserExtensions

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorModule.h, строка 26 · prototype

```
void FWaveformEditorModule::RegisterContentBrowserExtensions(IWaveformEditorInstantiator * Instantiator)
```

[Разбор связанной реализации](symbols-0185.md#sym-184566)

<a id="sym-184717"></a>

## FWaveformEditorTransportController::FWaveformEditorTransportController

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 11 · prototype

```
FWaveformEditorTransportController::FWaveformEditorTransportController(UAudioComponent * InAudioComponent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184583)

<a id="sym-184718"></a>

## FWaveformEditorTransportController::~FWaveformEditorTransportController

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 12 · prototype

```
FWaveformEditorTransportController::~FWaveformEditorTransportController()
```

[Разбор связанной реализации](symbols-0185.md#sym-184584)

<a id="sym-184719"></a>

## FWaveformEditorTransportController::Play

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 14 · prototype

```
void FWaveformEditorTransportController::Play()
```

[Разбор связанной реализации](symbols-0185.md#sym-184585)

<a id="sym-184720"></a>

## FWaveformEditorTransportController::Play

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 15 · prototype

```
void FWaveformEditorTransportController::Play(const float StartTime)
```

[Разбор связанной реализации](symbols-0185.md#sym-184586)

<a id="sym-184721"></a>

## FWaveformEditorTransportController::Pause

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 16 · prototype

```
void FWaveformEditorTransportController::Pause()
```

[Разбор связанной реализации](symbols-0185.md#sym-184587)

<a id="sym-184722"></a>

## FWaveformEditorTransportController::Stop

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 17 · prototype

```
void FWaveformEditorTransportController::Stop()
```

[Разбор связанной реализации](symbols-0185.md#sym-184588)

<a id="sym-184723"></a>

## FWaveformEditorTransportController::TogglePlayback

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 18 · prototype

```
void FWaveformEditorTransportController::TogglePlayback()
```

[Разбор связанной реализации](symbols-0185.md#sym-184589)

<a id="sym-184724"></a>

## FWaveformEditorTransportController::CanPlay

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 19 · prototype

```
bool FWaveformEditorTransportController::CanPlay() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184590)

<a id="sym-184725"></a>

## FWaveformEditorTransportController::CanStop

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 20 · prototype

```
bool FWaveformEditorTransportController::CanStop() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184591)

<a id="sym-184726"></a>

## FWaveformEditorTransportController::IsPaused

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 21 · prototype

```
bool FWaveformEditorTransportController::IsPaused() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184592)

<a id="sym-184727"></a>

## FWaveformEditorTransportController::IsPlaying

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 22 · prototype

```
bool FWaveformEditorTransportController::IsPlaying() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184593)

<a id="sym-184728"></a>

## FWaveformEditorTransportController::CacheStartTime

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 23 · prototype

```
void FWaveformEditorTransportController::CacheStartTime(const float StartTime)
```

[Разбор связанной реализации](symbols-0185.md#sym-184594)

<a id="sym-184729"></a>

## FWaveformEditorTransportController::Seek

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 24 · prototype

```
void FWaveformEditorTransportController::Seek(const float SeekTime)
```

[Разбор связанной реализации](symbols-0185.md#sym-184595)

<a id="sym-184730"></a>

## FWaveformEditorTransportController::GetCachedAudioStartTimeAsPercentage

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 25 · prototype

```
float FWaveformEditorTransportController::GetCachedAudioStartTimeAsPercentage() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184596)

<a id="sym-184731"></a>

## FWaveformEditorTransportController::SoundBaseIsValid

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 28 · prototype

```
const bool FWaveformEditorTransportController::SoundBaseIsValid() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184597)

<a id="sym-184732"></a>

## FWaveformEditorTransportController::HandleAudioComponentPlayStateChanged

Plugins/Editor/WaveformEditor/Source/WaveformEditor/Public/WaveformEditorTransportController.h, строка 30 · prototype

```
void FWaveformEditorTransportController::HandleAudioComponentPlayStateChanged(const UAudioComponent * InAudioComponent,EAudioComponentPlayState NewPlayState)
```

[Разбор связанной реализации](symbols-0185.md#sym-184598)

Комментарий исходника

```
Playback delegates handlers
```

<a id="sym-184733"></a>

## STransformedWaveformViewPanel::Construct

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 24 · function

```
void STransformedWaveformViewPanel::Construct(const FArguments & InArgs,const FFixedSampledSequenceView & InData)
```

AST с фрагментами · строки 24–57

```
26 Записывает в DisplayUnit значение ESampledSequenceDisplayUnit::Seconds
27 Записывает в DataView значение InData
29 Записывает в WaveformEditorStyle значение &FWaveformEditorStyle::Get()
30 Вызывает check(WaveformEditorStyle)
32 Вызывает SetUpGridData()
33 Вызывает SetUpBackground()
34 Вызывает SetUpWaveformViewer(GridData.ToSharedRef(), DataView)
35 Вызывает SetUpValueGridOverlay()
37 Если (InArgs._TransformationsOverlay)
39   Записывает в WaveformTransformationsOverlay значение InArgs._TransformationsOverlay
42 Если (InArgs._ZoomController)
44   Записывает в ZoomController значение InArgs._ZoomController
47 Вызывает SetupPlayheadOverlay()
48 Вызывает SetUpInputRoutingOverlay()
49 Вызывает SetUpTimeRuler(GridData.ToSharedRef())
50 Вызывает SetUpInputOverrides(InArgs)
52 Объявляет — const UWaveformEditorWidgetsSettings* Settings = GetWaveformEditorWidgetsSettings();
53 Вызывает check(Settings) Settings->OnSettingChanged().AddSP(this, &STransformedWaveformViewPanel::OnWaveEditorWidgetSettingsUpdated)
56 Вызывает CreateLayout()
```

<a id="sym-184734"></a>

## STransformedWaveformViewPanel::CreateLayout

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 59 · function

```
void STransformedWaveformViewPanel::CreateLayout()
```

AST · строки 59–113

```
61 Вызывает check(TimeRuler)
62 Вызывает check(WaveformViewer)
63 Вызывает check(InputRoutingOverlay)
65 Объявляет — TSharedPtr<SOverlay> WaveformView = SNew(SOverlay);
67 Операция — WaveformView->AddSlot() [ BackgroundBorder.ToSharedRef() ]
72 Операция — WaveformView->AddSlot() [ ValueGridOverlay.ToSharedRef() ]
77 Операция — WaveformView->AddSlot() [ WaveformViewer.ToSharedRef() ]
82 Если (WaveformTransformationsOverlay)
84   Операция — WaveformView->AddSlot() [ WaveformTransformationsOverlay.ToSharedRef() ]
90 Операция — WaveformView->AddSlot() [ PlayheadOverlay.ToSharedRef() ]
95 Операция — WaveformView->AddSlot() [ InputRoutingOverlay.ToSharedRef() ]
101 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ TimeRuler.ToSharedRef() ] + SVerticalBox::Slot() [ WaveformView.ToSharedRef() ] ]
```

<a id="sym-184735"></a>

## STransformedWaveformViewPanel::SetUpTimeRuler

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 115 · function

```
void STransformedWaveformViewPanel::SetUpTimeRuler(TSharedRef<FWaveformEditorGridData> InGridData)
```

AST · строки 115–123

```
117 Объявляет — const FFixedSampleSequenceRulerStyle& TimeRulerStyle = WaveformEditorStyle->GetWidgetStyle<FFixedSampleSequenceRulerStyle>("WaveformEditorRuler.Style");
119 Записывает в TimeRuler значение SNew(SFixedSampledSequenceRuler, InGridData).DisplayUnit(DisplayUnit).Style(&TimeRulerStyle)
120 Вызывает GridData->OnGridMetricsUpdated.AddSP(TimeRuler.ToSharedRef(), &SFixedSampledSequenceRuler::UpdateGridMetrics)
121 Вызывает WaveformEditorStyle->OnNewTimeRulerStyle.AddSP(TimeRuler.ToSharedRef(), &SFixedSampledSequenceRuler::OnStyleUpdated)
122 Вызывает TimeRuler->OnTimeUnitMenuSelection.AddSP(this, &STransformedWaveformViewPanel::UpdateDisplayUnit)
```

<a id="sym-184736"></a>

## STransformedWaveformViewPanel::SetUpInputRoutingOverlay

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 125 · function

```
void STransformedWaveformViewPanel::SetUpInputRoutingOverlay()
```

AST с фрагментами · строки 125–139

```
127 Объявляет — const FSampledSequenceViewerStyle& ViewerStyle = WaveformEditorStyle->GetWidgetStyle<FSampledSequenceViewerStyle>("WaveformViewer.Style");
129 Объявляет — TArray<TSharedPtr<SWidget>> OverlaidWidgets;
131 Если (WaveformTransformationsOverlay)
133   Вызывает OverlaidWidgets.Add(WaveformTransformationsOverlay)
136 Вызывает check(PlayheadOverlay)
137 Вызывает OverlaidWidgets.Add(PlayheadOverlay)
138 Записывает в InputRoutingOverlay значение SNew(SWaveformEditorInputRoutingOverlay, OverlaidWidgets).Style(&ViewerStyle)
```

<a id="sym-184737"></a>

## STransformedWaveformViewPanel::SetupPlayheadOverlay

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 141 · function

```
void STransformedWaveformViewPanel::SetupPlayheadOverlay()
```

AST · строки 141–146

```
143 Объявляет — const FPlayheadOverlayStyle& PlayheadOverlayStyle = WaveformEditorStyle->GetWidgetStyle<FPlayheadOverlayStyle>("WaveformEditorPlayheadOverlay.Style");
144 Записывает в PlayheadOverlay значение SNew(SPlayheadOverlay).Style(&PlayheadOverlayStyle)
145 Вызывает WaveformEditorStyle->OnNewPlayheadOverlayStyle.AddSP(PlayheadOverlay.ToSharedRef(), &SPlayheadOverlay::OnStyleUpdated)
```

<a id="sym-184738"></a>

## STransformedWaveformViewPanel::SetUpWaveformViewer

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 148 · function

```
void STransformedWaveformViewPanel::SetUpWaveformViewer(TSharedRef<FWaveformEditorGridData> InGridData,const FFixedSampledSequenceView & InData)
```

AST · строки 148–156

```
150 Объявляет — const FSampledSequenceViewerStyle& WaveViewerStyle = WaveformEditorStyle->GetWidgetStyle<FSampledSequenceViewerStyle>("WaveformViewer.Style");
152 Записывает в WaveformViewer значение SNew(SFixedSampledSequenceViewer, InData.SampleData, InData.NumDimensions, InGridData).Style(&WaveViewerStyle).HideBackground(true)
154 Вызывает WaveformEditorStyle->OnNewWaveformViewerStyle.AddSP(WaveformViewer.ToSharedRef(), &SFixedSampledSequenceViewer::OnStyleUpdated)
155 Вызывает GridData->OnGridMetricsUpdated.AddSP(WaveformViewer.ToSharedRef(), &SFixedSampledSequenceViewer::UpdateGridMetrics)
```

<a id="sym-184739"></a>

## STransformedWaveformViewPanel::SetUpGridData

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 158 · function

```
void STransformedWaveformViewPanel::SetUpGridData()
```

AST · строки 158–163

```
160 Объявляет — const FFixedSampleSequenceRulerStyle& RulerStyle = WaveformEditorStyle->GetWidgetStyle<FFixedSampleSequenceRulerStyle>("WaveformEditorRuler.Style");
162 Записывает в GridData значение MakeShared<FWaveformEditorGridData>(DataView.SampleData.Num() / DataView.NumDimensions, DataView.SampleRate, RulerStyle.DesiredWidth, &RulerStyle.TicksTextFont)
```

<a id="sym-184740"></a>

## STransformedWaveformViewPanel::ReceiveSequenceView

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 165 · function

```
void STransformedWaveformViewPanel::ReceiveSequenceView(const FFixedSampledSequenceView InView,const uint32 FirstSampleIndex)
```

AST · строки 165–189

```
167 Записывает в DataView значение InView
168 Если (GridData)
170   Объявляет — const uint32 FirstRenderedFrame = FirstSampleIndex / InView.NumDimensions;
171   Объявляет — const uint32 NumFrames = InView.SampleData.Num() / InView.NumDimensions;
172   Вызывает GridData->UpdateDisplayRange(TRange<uint32>(FirstRenderedFrame, FirstRenderedFrame + NumFrames))
175 Если (WaveformTransformationsOverlay)
177   Вызывает WaveformTransformationsOverlay->UpdateLayerConstraints()
180 Если (WaveformViewer)
182   Вызывает WaveformViewer->UpdateView(InView.SampleData, InView.NumDimensions)
185 Если (ValueGridOverlay)
187   Вызывает ValueGridOverlay->ForceRedraw()
```

<a id="sym-184741"></a>

## STransformedWaveformViewPanel::SetPlayheadRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 191 · function

```
void STransformedWaveformViewPanel::SetPlayheadRatio(const double InRatio)
```

AST · строки 191–197

```
193 Вызывает check(InRatio >= 0.0 && InRatio <= 1.0)
194 Записывает в CachedPlayheadRatio значение InRatio
195 Вызывает check(GridData)
196 Записывает в CachedPlayheadFramePosition значение GridData->GetFramePositionFromRatio(InRatio)
```

<a id="sym-184742"></a>

## STransformedWaveformViewPanel::SetPlayheadFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 199 · function

```
void STransformedWaveformViewPanel::SetPlayheadFramePosition(const int64 FramePosition)
```

Выполняет присваивание CachedPlayheadFramePosition из FramePosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–202

```
201 Записывает в CachedPlayheadFramePosition значение FramePosition
```

<a id="sym-184743"></a>

## STransformedWaveformViewPanel::ResolveFromFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 204 · function

```
void STransformedWaveformViewPanel::ResolveFromFramePosition()
```

AST · строки 204–208

```
206 Вызывает check(GridData)
207 Записывает в CachedPlayheadRatio значение GridData->GetRatioFromFramePosition(CachedPlayheadFramePosition)
```

<a id="sym-184744"></a>

## STransformedWaveformViewPanel::SetOnPlayheadOverlayMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 210 · function

```
void STransformedWaveformViewPanel::SetOnPlayheadOverlayMouseButtonUp(FPointerEventHandler InEventHandler)
```

AST с фрагментами · строки 210–214

```
212 Вызывает check(PlayheadOverlay)
213 Вызывает PlayheadOverlay->SetOnMouseButtonUp(InEventHandler)
```

<a id="sym-184745"></a>

## STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 216 · function

```
void STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonUp(FPointerEventHandler InEventHandler)
```

AST с фрагментами · строки 216–220

```
218 Вызывает check(TimeRuler) TimeRuler->SetOnMouseButtonUp(InEventHandler)
```

<a id="sym-184746"></a>

## STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 222 · function

```
void STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonDown(FPointerEventHandler InEventHandler)
```

AST с фрагментами · строки 222–226

```
224 Вызывает check(TimeRuler) TimeRuler->SetOnMouseButtonDown(InEventHandler)
```

<a id="sym-184747"></a>

## STransformedWaveformViewPanel::SetOnTimeRulerMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 228 · function

```
void STransformedWaveformViewPanel::SetOnTimeRulerMouseMove(FPointerEventHandler InEventHandler)
```

AST с фрагментами · строки 228–232

```
230 Вызывает check(TimeRuler) TimeRuler->SetOnMouseMove(InEventHandler)
```

<a id="sym-184748"></a>

## STransformedWaveformViewPanel::SetOnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 234 · function

```
void STransformedWaveformViewPanel::SetOnMouseWheel(FPointerEventHandler InEventHandler)
```

AST с фрагментами · строки 234–238

```
236 Вызывает check(InputRoutingOverlay)
237 Записывает в InputRoutingOverlay->OnMouseWheelDelegate значение InEventHandler
```

<a id="sym-184749"></a>

## STransformedWaveformViewPanel::LaunchTimeRulerContextMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 240 · function

```
FReply STransformedWaveformViewPanel::LaunchTimeRulerContextMenu()
```

AST · строки 240–248

```
242 Если (TimeRuler)
244   Возвращает TimeRuler->LaunchContextMenu()
247 Возвращает FReply::Unhandled()
```

<a id="sym-184750"></a>

## STransformedWaveformViewPanel::UpdateDisplayUnit

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 250 · function

```
void STransformedWaveformViewPanel::UpdateDisplayUnit(const ESampledSequenceDisplayUnit InDisplayUnit)
```

AST · строки 250–254

```
252 Записывает в DisplayUnit значение InDisplayUnit
253 Вызывает TimeRuler->UpdateDisplayUnit(DisplayUnit)
```

<a id="sym-184751"></a>

## STransformedWaveformViewPanel::Tick

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 256 · function

```
void STransformedWaveformViewPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 256–286

```
258 Объявляет — const float PaintedWidth = AllottedGeometry.GetLocalSize().X;
260 Если (PaintedWidth != CachedPixelWidth)
262   Записывает в CachedPixelWidth значение PaintedWidth
264   Если (GridData)
266     Вызывает GridData->UpdateGridMetrics(PaintedWidth)
270 Если (PlayheadOverlay && GridData)
272   Вызывает PlayheadOverlay->SetPlayheadVisible(GridData->IsFramePositionInDisplayRange(CachedPlayheadFramePosition))
275 Если (TimeRuler && GridData)
277   Вызывает TimeRuler->SetPlayheadVisible(GridData->IsFramePositionInDisplayRange(CachedPlayheadFramePosition))
280 Вызывает UpdatePlayheadPosition(PaintedWidth)
282 Если (ZoomController)
284   Вызывает ZoomController->CheckBounds(AllottedGeometry)
```

<a id="sym-184752"></a>

## STransformedWaveformViewPanel::UpdatePlayheadPosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 288 · function

```
void STransformedWaveformViewPanel::UpdatePlayheadPosition(const float PaintedWidth)
```

AST · строки 288–308

```
291 Если (GridData != nullptr && !GridData->IsFramePositionInDisplayRange(CachedPlayheadFramePosition))
293   Завершает вызов без значения
296 Объявляет — float PlayheadX = CachedPlayheadRatio * PaintedWidth;
297 Записывает в PlayheadX значение GridData ? GridData->SnapPositionToClosestFrame(PlayheadX) : PlayheadX
299 Если (PlayheadOverlay)
301   Вызывает PlayheadOverlay->SetPlayheadPosition(PlayheadX)
304 Если (TimeRuler)
306   Вызывает TimeRuler->SetPlayheadPosition(PlayheadX)
```

<a id="sym-184753"></a>

## STransformedWaveformViewPanel::UpdateBackground

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 310 · function

```
void STransformedWaveformViewPanel::UpdateBackground(const FSampledSequenceViewerStyle UpdatedStyle)
```

Передаёт управление BackgroundBorder->SetBorderBackgroundColor с аргументами UpdatedStyle.SequenceBackgroundColor. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает BackgroundBorder->SetBorderBackgroundColor(UpdatedStyle.SequenceBackgroundColor)
```

<a id="sym-184754"></a>

## STransformedWaveformViewPanel::OnWaveEditorWidgetSettingsUpdated

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 315 · function

```
void STransformedWaveformViewPanel::OnWaveEditorWidgetSettingsUpdated(const FName & PropertyName,const UWaveformEditorWidgetsSettings * Settings)
```

AST · строки 315–338

```
317 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, ShowLoudnessGrid))
319   Если (ValueGridOverlay)
321     Вызывает ValueGridOverlay->SetHideGrid(!Settings->ShowLoudnessGrid)
324 Иначе
324   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, ShowLoudnessGridDecibelValues))
326     Если (ValueGridOverlay)
328       Вызывает ValueGridOverlay->SetHideLabels(!Settings->ShowLoudnessGridDecibelValues)
331   Иначе
331     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, MaxLoudnessGridDivisions))
333       Если (ValueGridOverlay)
335         Вызывает ValueGridOverlay->SetMaxDivisionParameter(Settings->MaxLoudnessGridDivisions)
```

<a id="sym-184755"></a>

## STransformedWaveformViewPanel::GetWaveformEditorWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 340 · function

```
const UWaveformEditorWidgetsSettings * STransformedWaveformViewPanel::GetWaveformEditorWidgetsSettings()
```

AST · строки 340–346

```
342 Объявляет — const UWaveformEditorWidgetsSettings* WaveformEditorWidgetsSettings = GetDefault<UWaveformEditorWidgetsSettings>();
343 Вызывает check(WaveformEditorWidgetsSettings)
345 Возвращает WaveformEditorWidgetsSettings
```

<a id="sym-184756"></a>

## STransformedWaveformViewPanel::SetUpBackground

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 348 · function

```
void STransformedWaveformViewPanel::SetUpBackground()
```

AST · строки 348–357

```
350 Вызывает WaveformEditorStyle->OnNewWaveformViewerStyle.AddSP(this, &STransformedWaveformViewPanel::UpdateBackground)
352 Объявляет — const FSampledSequenceViewerStyle& ViewerStyle = WaveformEditorStyle->GetWidgetStyle<FSampledSequenceViewerStyle>("WaveformViewer.Style");
354 Записывает в BackgroundBorder значение SNew(SBorder) .BorderImage(&ViewerStyle.BackgroundBrush) .BorderBackgroundColor(ViewerStyle.SequenceBackgroundColor)
```

<a id="sym-184757"></a>

## STransformedWaveformViewPanel::SetUpInputOverrides

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 359 · function

```
void STransformedWaveformViewPanel::SetUpInputOverrides(const FArguments & InArgs)
```

AST · строки 359–368

```
361 Вызывает SetOnPlayheadOverlayMouseButtonUp(InArgs._OnPlayheadOverlayMouseButtonUp)
363 Вызывает SetOnTimeRulerMouseButtonUp(InArgs._OnTimeRulerMouseButtonUp)
364 Вызывает SetOnTimeRulerMouseButtonDown(InArgs._OnTimeRulerMouseButtonDown)
365 Вызывает SetOnTimeRulerMouseMove(InArgs._OnTimeRulerMouseMove)
367 Вызывает SetOnMouseWheel(InArgs._OnMouseWheel)
```

<a id="sym-184758"></a>

## STransformedWaveformViewPanel::SetUpValueGridOverlay

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 370 · function

```
void STransformedWaveformViewPanel::SetUpValueGridOverlay()
```

AST · строки 370–401

```
372 Объявляет — auto ValueGridDBConverter = [](const double InLabelValue) { const float AbsAmplitude = FMath::Abs(InLabelValue * 2.f - 1); const float GridLineValue = Audio::ConvertToDecibels(AbsAmplitude); const float MinDecibelNumericLimit = -160; FNumberFormattingOptions Formatting; Formatting.SetMaximumFractionalDigits(1); return FText::Format(LOCTEXT("WaveformEditorValueGridLabel", "{0}"), (GridLineValue <= MinDecibelNumericLimit ? LOCTEXT("WaveformEditorValueGridNegativeInf", "-inf") : FText::AsNumber(GridLineValue, &Formatting))); };
383 Объявляет — const UWaveformEditorWidgetsSettings* Settings = GetWaveformEditorWidgetsSettings();
384 Объявляет — const bool bShowGrid = Settings ? Settings->ShowLoudnessGrid : true;
385 Объявляет — const bool bShowLabels = Settings ? Settings->ShowLoudnessGridDecibelValues : true;
386 Объявляет — const uint32 NumValueGridDivision = Settings ? Settings->MaxLoudnessGridDivisions : 3;
389 Объявляет — const FSampledSequenceValueGridOverlayStyle& ValueGridStyle = WaveformEditorStyle->GetWidgetStyle<FSampledSequenceValueGridOverlayStyle>("WaveformEditorValueGrid.Style");
391 Записывает в ValueGridOverlay значение SNew(SSampledSequenceValueGridOverlay) .DivideMode(SampledSequenceValueGridOverlay::EGridDivideMode::MidSplit) .ValueGridLabelGenerator(ValueGridDBConverter) .NumDimensions(DataView.NumDimensions) .MaxDivisionParameter(NumValueGridDivision) .HideLabels(!bShowLabels) .HideGrid(!bShowGrid) .Style(&ValueGridStyle)
400 Вызывает WaveformEditorStyle->OnNewValueGridOverlayStyle.AddSP(ValueGridOverlay.ToSharedRef(), &SSampledSequenceValueGridOverlay::OnStyleUpdated)
```

<a id="sym-184759"></a>

## STransformedWaveformViewPanel::SetUpValueGridOverlay::__anonf9aa97220102

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/STransformedWaveformViewPanel.cpp, строка 373 · function

```
STransformedWaveformViewPanel::SetUpValueGridOverlay::__anonf9aa97220102(const double InLabelValue)
```

Лямбда AST · строки 373–381

```
372 Захват лямбды — []
375 Объявляет — const float AbsAmplitude = FMath::Abs(InLabelValue * 2.f - 1);
376 Объявляет — const float GridLineValue = Audio::ConvertToDecibels(AbsAmplitude);
377 Объявляет — const float MinDecibelNumericLimit = -160;
378 Объявляет — FNumberFormattingOptions Formatting;
379 Вызывает Formatting.SetMaximumFractionalDigits(1)
380 Возвращает FText::Format(LOCTEXT("WaveformEditorValueGridLabel", "{0}"), (GridLineValue <= MinDecibelNumericLimit ? LOCTEXT("WaveformEditorValueGridNegativeInf", "-inf") : FText::AsNumber(GridLineValue, &Formatting)))
```

<a id="sym-184760"></a>

## SWaveformEditorInputRoutingOverlay::Construct

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 8 · function

```
void SWaveformEditorInputRoutingOverlay::Construct(const FArguments & InArgs,const TArray<TSharedPtr<SWidget>> & InOverlaidWidgets)
```

AST · строки 8–18

```
10 Если (InArgs._Style)
12   Записывает в Style значение InArgs._Style
13   Записывает в DesiredWidth значение Style->DesiredWidth
14   Записывает в DesiredHeight значение Style->DesiredHeight
17 Записывает в OverlaidWidgets значение InOverlaidWidgets
```

<a id="sym-184761"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 20 · function

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 20–23

```
22 Возвращает AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseButtonDown, MouseEvent, MakeArrayView(OverlaidWidgets.GetData(), OverlaidWidgets.Num()))
```

<a id="sym-184762"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 25 · function

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 25–28

```
27 Возвращает AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseButtonUp, MouseEvent, MakeArrayView(OverlaidWidgets.GetData(), OverlaidWidgets.Num()))
```

<a id="sym-184763"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 30 · function

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 30–33

```
32 Возвращает AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseMove, MouseEvent, MakeArrayView(OverlaidWidgets.GetData(), OverlaidWidgets.Num()))
```

<a id="sym-184764"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 35 · function

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 35–43

```
37 Если (OnMouseWheelDelegate.IsBound())
39   Возвращает OnMouseWheelDelegate.Execute(MyGeometry, MouseEvent)
42 Возвращает AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseWheel, MouseEvent, MakeArrayView(OverlaidWidgets.GetData(), OverlaidWidgets.Num()))
```

<a id="sym-184765"></a>

## SWaveformEditorInputRoutingOverlay::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 45 · function

```
FCursorReply SWaveformEditorInputRoutingOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 45–48

```
47 Возвращает AudioWidgetsUtils::RouteCursorQuery(CursorEvent, MakeArrayView(OverlaidWidgets.GetData(), OverlaidWidgets.Num()))
```

<a id="sym-184766"></a>

## SWaveformEditorInputRoutingOverlay::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 50 · function

```
int32 SWaveformEditorInputRoutingOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 50–53

```
52 Возвращает ++LayerId
```

<a id="sym-184767"></a>

## SWaveformEditorInputRoutingOverlay::ComputeDesiredSize

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.cpp, строка 55 · function

```
FVector2D SWaveformEditorInputRoutingOverlay::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами DesiredWidth, DesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FVector2D(DesiredWidth, DesiredHeight)
```

<a id="sym-184768"></a>

## SWaveformEditorInputRoutingOverlay::SLATE_BEGIN_ARGS

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 16 · function

```
SWaveformEditorInputRoutingOverlay::SLATE_BEGIN_ARGS(SWaveformEditorInputRoutingOverlay)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-184769"></a>

## SWaveformEditorInputRoutingOverlay::SLATE_STYLE_ARGUMENT

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 20 · prototype

```
SWaveformEditorInputRoutingOverlay::SLATE_STYLE_ARGUMENT(FSampledSequenceViewerStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-184770"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 26 · prototype

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184761)

<a id="sym-184771"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 27 · prototype

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184762)

<a id="sym-184772"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 28 · prototype

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184764)

<a id="sym-184773"></a>

## SWaveformEditorInputRoutingOverlay::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 29 · prototype

```
FReply SWaveformEditorInputRoutingOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184763)

<a id="sym-184774"></a>

## SWaveformEditorInputRoutingOverlay::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 30 · prototype

```
FCursorReply SWaveformEditorInputRoutingOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184765)

<a id="sym-184775"></a>

## SWaveformEditorInputRoutingOverlay::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 35 · prototype

```
int32 SWaveformEditorInputRoutingOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184766)

<a id="sym-184776"></a>

## SWaveformEditorInputRoutingOverlay::ComputeDesiredSize

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorInputRoutingOverlay.h, строка 36 · prototype

```
FVector2D SWaveformEditorInputRoutingOverlay::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184767)

<a id="sym-184777"></a>

## SWaveformEditorMessageDialog::Construct

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorMessageDialog.cpp, строка 12 · function

```
void SWaveformEditorMessageDialog::Construct(const FArguments & InArgs)
```

AST · строки 12–54

```
14 Записывает в ParentWindowPtr значение InArgs._ParentWindow
15 Объявляет — FText DisplayMessage = InArgs._MessageToDisplay;
17 Операция — ChildSlot [ SNew(SBox) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(16.0f, 16.0f, 16.0f, 0.0f) [ SNew(STextBlock) .WrapTextAt(450.0f) .Text(DisplayMessage) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .Padding(8.0f, 16.f, 8.0f, 16.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("CloseWaveformEditorErrorMessageDialog", "Close")) .OnClicked(this, &SWaveformEditorMessageDialog::OnCloseButtonPressed) .IsEnabled(this, &SWaveformEditorMessageDialog::CanPressCloseButton) ] ] ] ] ]
```

<a id="sym-184778"></a>

## SWaveformEditorMessageDialog::CanPressCloseButton

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorMessageDialog.cpp, строка 57 · function

```
bool SWaveformEditorMessageDialog::CanPressCloseButton() const
```

Возвращает результат ParentWindowPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает ParentWindowPtr.IsValid()
```

<a id="sym-184779"></a>

## SWaveformEditorMessageDialog::OnCloseButtonPressed

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformEditorMessageDialog.cpp, строка 62 · function

```
FReply SWaveformEditorMessageDialog::OnCloseButtonPressed() const
```

AST · строки 62–70

```
64 Если (ParentWindowPtr.IsValid())
66   Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
69 Возвращает FReply::Handled()
```

<a id="sym-184780"></a>

## SWaveformTransformationRenderLayer::PrivateRegisterAttributes

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 8 · function

```
void SWaveformTransformationRenderLayer::PrivateRegisterAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-184781"></a>

## SWaveformTransformationRenderLayer::Construct

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 12 · function

```
void SWaveformTransformationRenderLayer::Construct(const FArguments & InArgs,TSharedRef<IWaveformTransformationRenderer> InTransformationRenderer)
```

Выполняет присваивание TransformationRenderer из InTransformationRenderer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в TransformationRenderer значение InTransformationRenderer
```

<a id="sym-184782"></a>

## SWaveformTransformationRenderLayer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 17 · function

```
int32 SWaveformTransformationRenderLayer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат TransformationRenderer->OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TransformationRenderer->OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-184783"></a>

## SWaveformTransformationRenderLayer::ComputeDesiredSize

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 22 · function

```
FVector2D SWaveformTransformationRenderLayer::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 1280, 720. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FVector2D(1280, 720)
```

<a id="sym-184784"></a>

## SWaveformTransformationRenderLayer::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 27 · function

```
FCursorReply SWaveformTransformationRenderLayer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат TransformationRenderer->OnCursorQuery с аргументами MyGeometry, CursorEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TransformationRenderer->OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-184785"></a>

## SWaveformTransformationRenderLayer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 32 · function

```
void SWaveformTransformationRenderLayer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Возвращает результат TransformationRenderer->Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TransformationRenderer->Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-184786"></a>

## SWaveformTransformationRenderLayer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 37 · function

```
FReply SWaveformTransformationRenderLayer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TransformationRenderer->OnMouseButtonDown с аргументами *this, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TransformationRenderer->OnMouseButtonDown(*this, MyGeometry, MouseEvent)
```

<a id="sym-184787"></a>

## SWaveformTransformationRenderLayer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 42 · function

```
FReply SWaveformTransformationRenderLayer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 42–46

```
44 Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(this))
45 Возвращает TransformationRenderer->OnMouseButtonUp(*this, MyGeometry, MouseEvent)
```

<a id="sym-184788"></a>

## SWaveformTransformationRenderLayer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 48 · function

```
FReply SWaveformTransformationRenderLayer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TransformationRenderer->OnMouseMove с аргументами *this, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает TransformationRenderer->OnMouseMove(*this, MyGeometry, MouseEvent)
```

<a id="sym-184789"></a>

## SWaveformTransformationRenderLayer::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 53 · function

```
FReply SWaveformTransformationRenderLayer::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TransformationRenderer->OnMouseWheel с аргументами *this, MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает TransformationRenderer->OnMouseWheel(*this, MyGeometry, MouseEvent)
```

<a id="sym-184790"></a>

## SWaveformTransformationRenderLayer::OnMouseButtonDoubleClick

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 58 · function

```
FReply SWaveformTransformationRenderLayer::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат TransformationRenderer->OnMouseButtonDoubleClick с аргументами *this, InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TransformationRenderer->OnMouseButtonDoubleClick(*this, InMyGeometry, InMouseEvent)
```

<a id="sym-184791"></a>

## SWaveformTransformationRenderLayer::OnMouseEnter

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 63 · function

```
void SWaveformTransformationRenderLayer::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат TransformationRenderer->OnMouseEnter с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает TransformationRenderer->OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-184792"></a>

## SWaveformTransformationRenderLayer::OnMouseLeave

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 68 · function

```
void SWaveformTransformationRenderLayer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Возвращает результат TransformationRenderer->OnMouseLeave с аргументами MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TransformationRenderer->OnMouseLeave(MouseEvent)
```

<a id="sym-184793"></a>

## SWaveformTransformationRenderLayer::OnKeyUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationRenderLayer.cpp, строка 73 · function

```
FReply SWaveformTransformationRenderLayer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат TransformationRenderer->OnKeyUp с аргументами MyGeometry, InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает TransformationRenderer->OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-184794"></a>

## SWaveformTransformationsOverlay::Construct

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 11 · function

```
void SWaveformTransformationsOverlay::Construct(const FArguments & InArgs,TArrayView<const FTransformationLayerRenderInfo> InTransformationRenderers,TSharedPtr<FWaveformEditorZoomController> InZoomController)
```

AST · строки 11–19

```
13 Записывает в TransformationRenderers значение InTransformationRenderers
14 Записывает в AnchorsRatioConverter значение InArgs._AnchorsRatioConverter
16 Вызывает check(InZoomController.IsValid())
17 Записывает в ZoomController значение InZoomController
18 Вызывает CreateLayout()
```

<a id="sym-184795"></a>

## SWaveformTransformationsOverlay::CreateLayout

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 21 · function

```
void SWaveformTransformationsOverlay::CreateLayout()
```

AST · строки 21–67

```
23 Объявляет — const int32 NumLayers = TransformationRenderers.Num();
24 Вызывает TransformationLayers.Empty()
25 Вызывает TransformationLayers.SetNumZeroed(NumLayers)
26 Вызывает LayersSlots.Empty()
27 Вызывает LayersSlots.SetNumUninitialized(NumLayers)
29 Операция — ChildSlot [ SAssignNew(MainOverlayPtr, SOverlay) ]
34 Цикл — for (int32 i = 0; i < NumLayers; ++i)
36   Объявляет — const FTransformationLayerRenderInfo& LayerRenderInfo = TransformationRenderers[i];
38   Если (LayerRenderInfo.Key)
40     Объявляет — float LeftAnchor = AnchorsRatioConverter(LayerRenderInfo.Value.Key);
41     Объявляет — float RightAnchor = AnchorsRatioConverter(LayerRenderInfo.Value.Value);
43     Объявляет — SConstraintCanvas::FSlot* SlotPtr = nullptr;
45     Объявляет — TSharedPtr<SConstraintCanvas> ConstraintCanvasPtr = SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Anchors(FAnchors(LeftAnchor, 0.f, RightAnchor, 1.f)) .Expose(SlotPtr) [ SAssignNew(TransformationLayers[i], SWaveformTransformationRenderLayer, LayerRenderInfo.Key.ToSharedRef()) ];
53     Операция — MainOverlayPtr->AddSlot() [ ConstraintCanvasPtr.ToSharedRef() ]
58     Записывает в LayersSlots[i] значение SlotPtr
61   Иначе
63     Записывает в TransformationLayers[i] значение nullptr
64     Записывает в LayersSlots[i] значение nullptr
```

<a id="sym-184796"></a>

## SWaveformTransformationsOverlay::UpdateAnchors

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 69 · function

```
void SWaveformTransformationsOverlay::UpdateAnchors()
```

AST с фрагментами · строки 69–85

```
71 Вызывает check(TransformationRenderers.Num() == LayersSlots.Num())
73 Цикл — for (int32 i = 0; i < TransformationRenderers.Num(); ++i)
75   Объявляет — const FTransformationLayerRenderInfo& Layer = TransformationRenderers[i];
77   Если (Layer.Key)
79     Объявляет — float LeftAnchor = AnchorsRatioConverter(Layer.Value.Key);
80     Объявляет — float RightAnchor = AnchorsRatioConverter(Layer.Value.Value);
82     Вызывает LayersSlots[i]->SetAnchors(FAnchors(LeftAnchor, 0.f, RightAnchor, 1.f))
```

<a id="sym-184797"></a>

## SWaveformTransformationsOverlay::OnLayerChainGenerated

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 87 · function

```
void SWaveformTransformationsOverlay::OnLayerChainGenerated(FTransformationLayerRenderInfo * FirstLayerPtr,const int32 NLayers)
```

AST · строки 87–91

```
89 Записывает в TransformationRenderers значение MakeArrayView(FirstLayerPtr, NLayers)
90 Вызывает CreateLayout()
```

<a id="sym-184798"></a>

## SWaveformTransformationsOverlay::UpdateLayerConstraints

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 93 · function

```
void SWaveformTransformationsOverlay::UpdateLayerConstraints()
```

Передаёт управление UpdateAnchors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает UpdateAnchors()
```

<a id="sym-184799"></a>

## SWaveformTransformationsOverlay::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 98 · function

```
FReply SWaveformTransformationsOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 98–110

```
100 Объявляет — FReply InputReply = AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseButtonDown, MouseEvent, MakeArrayView(TransformationLayers.GetData(), TransformationLayers.Num()), false);
103 Если (!InputReply.IsEventHandled())
105   Вызывает check(ZoomController != nullptr)
106   Записывает в InputReply значение ZoomController->OnMouseButtonDown(MyGeometry, MouseEvent)
109 Возвращает InputReply
```

<a id="sym-184800"></a>

## SWaveformTransformationsOverlay::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 112 · function

```
FReply SWaveformTransformationsOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 112–116

```
114 Вызывает ZoomController->OnMouseButtonUp(MyGeometry, MouseEvent)
115 Возвращает AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseButtonUp, MouseEvent, MakeArrayView(TransformationLayers.GetData(), TransformationLayers.Num()), false)
```

<a id="sym-184801"></a>

## SWaveformTransformationsOverlay::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 118 · function

```
FReply SWaveformTransformationsOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 118–122

```
120 Вызывает ZoomController->OnMouseMove(MyGeometry, MouseEvent)
121 Возвращает AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseMove, MouseEvent, MakeArrayView(TransformationLayers.GetData(), TransformationLayers.Num()), false)
```

<a id="sym-184802"></a>

## SWaveformTransformationsOverlay::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 124 · function

```
FReply SWaveformTransformationsOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 124–127

```
126 Возвращает AudioWidgetsUtils::RouteMouseInput(&SWidget::OnMouseWheel, MouseEvent, MakeArrayView(TransformationLayers.GetData(), TransformationLayers.Num()), false)
```

<a id="sym-184803"></a>

## SWaveformTransformationsOverlay::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/SWaveformTransformationsOverlay.cpp, строка 129 · function

```
FCursorReply SWaveformTransformationsOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 129–132

```
131 Возвращает AudioWidgetsUtils::RouteCursorQuery(CursorEvent, MakeArrayView(TransformationLayers.GetData(), TransformationLayers.Num()), false)
```

<a id="sym-184804"></a>

## FWaveformEditorGridData::FWaveformEditorGridData

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 9 · function

```
FWaveformEditorGridData::FWaveformEditorGridData(const uint32 InTotalFrames,const uint32 InSampleRateHz,const float InGridSizePixels,const FSlateFontInfo * InTicksTimeFont)
```

AST · строки 9–17

```
10 Инициализирует — : TotalFrames(InTotalFrames) , DisplayRange(TRange<uint32>::Inclusive(0, InTotalFrames)) , GridSizePixels(InGridSizePixels) , TicksTimeFont(InTicksTimeFont) , GridFrameRate(InSampleRateHz, 1)
16 Вызывает UpdateGridMetrics(GridSizePixels)
```

<a id="sym-184805"></a>

## FWaveformEditorGridData::UpdateDisplayRange

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 19 · function

```
void FWaveformEditorGridData::UpdateDisplayRange(const TRange<uint32> InDisplayRange)
```

AST с фрагментами · строки 19–24

```
21 Вызывает check(DisplayRange.Size<uint32>() >= 2)
22 Записывает в DisplayRange значение InDisplayRange
23 Вызывает UpdateGridMetrics(GridSizePixels)
```

<a id="sym-184806"></a>

## FWaveformEditorGridData::UpdateGridMetrics

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 26 · function

```
bool FWaveformEditorGridData::UpdateGridMetrics(const float InGridSizePixels)
```

AST · строки 26–68

```
28 Если (GridSizePixels != InGridSizePixels)
30   Записывает в GridSizePixels значение InGridSizePixels
33 Объявляет — const float WaveformDurationSeconds = TotalFrames / (double) GridFrameRate.Numerator;
34 Объявляет — const double StartTimeSeconds = DisplayRange.GetLowerBoundValue() / (double) GridFrameRate.Numerator;
35 Объявляет — const double DisplayedDuration = (DisplayRange.Size<double>() - 1) / GridFrameRate.Numerator;
36 Объявляет — const double PixelsPerSecond = GridSizePixels / DisplayedDuration;
37 Объявляет — double MajorGridStepSeconds = 0.0;
38 Объявляет — float MinTicksPixelSpacing = 30.0f;
40 Если (TicksTimeFont)
42   Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
43   Объявляет — FString LongestDisplayedTimeString = FString::Printf(TEXT("%.3f"), WaveformDurationSeconds * DisplayRange.GetUpperBoundValue());
44   Объявляет — FVector2D MaxTextSize = FontMeasureService->Measure(LongestDisplayedTimeString, *TicksTimeFont);
45   Записывает в MinTicksPixelSpacing значение MaxTextSize.X
49 Если (!GridFrameRate.ComputeGridSpacing(PixelsPerSecond, MajorGridStepSeconds, GridMetrics.NumMinorGridDivisions, MinTicksPixelSpacing + 5.f))
51   Возвращает false
54 Объявляет — const bool bZeroGridOffset = DisplayRange.Size<uint32>() < GridSizePixels;
55 Объявляет — const double GridOffset = bZeroGridOffset ? 0 : FGenericPlatformMath::Fmod(StartTimeSeconds, MajorGridStepSeconds);
56 Записывает в GridMetrics.FirstMajorTickX значение (0.f - GridOffset) * PixelsPerSecond
57 Записывает в GridMetrics.MajorGridXStep значение MajorGridStepSeconds * PixelsPerSecond
58 Записывает в GridMetrics.StartFrame значение DisplayRange.GetLowerBoundValue()
59 Записывает в GridMetrics.PixelsPerFrame значение PixelsPerSecond / GridFrameRate.Numerator
60 Записывает в GridMetrics.SampleRate значение GridFrameRate.Numerator
62 Если (OnGridMetricsUpdated.IsBound())
64   Вызывает OnGridMetricsUpdated.Broadcast()
67 Возвращает true
```

<a id="sym-184807"></a>

## FWaveformEditorGridData::GetGridMetrics

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 70 · function

```
const FFixedSampledSequenceGridMetrics FWaveformEditorGridData::GetGridMetrics() const
```

AST · строки 70–73

```
72 Возвращает GridMetrics
```

<a id="sym-184808"></a>

## FWaveformEditorGridData::SetTicksTimeFont

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 75 · function

```
void FWaveformEditorGridData::SetTicksTimeFont(const FSlateFontInfo * InNewFont)
```

Выполняет присваивание TicksTimeFont из InNewFont. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в TicksTimeFont значение InNewFont
```

<a id="sym-184809"></a>

## FWaveformEditorGridData::SnapPositionToClosestFrame

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 80 · function

```
const float FWaveformEditorGridData::SnapPositionToClosestFrame(const float InPixelPosition) const
```

AST · строки 80–97

```
82 Объявляет — const float DistanceFromPreviousSample = FGenericPlatformMath::Fmod(InPixelPosition, GridMetrics.PixelsPerFrame);
83 Объявляет — const bool bSnapToNext = DistanceFromPreviousSample > GridMetrics.PixelsPerFrame / 2.f;
84 Объявляет — float SnappedPosition = 0.f;
86 Если (bSnapToNext)
88   Записывает в SnappedPosition значение InPixelPosition + (GridMetrics.PixelsPerFrame - DistanceFromPreviousSample)
90 Иначе
92   Записывает в SnappedPosition значение InPixelPosition - DistanceFromPreviousSample
96 Возвращает SnappedPosition
```

<a id="sym-184810"></a>

## FWaveformEditorGridData::GetFramePositionFromRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 99 · function

```
const int64 FWaveformEditorGridData::GetFramePositionFromRatio(double Ratio) const
```

AST · строки 99–106

```
101 Объявляет — const int64 DisplayedFrames = DisplayRange.GetUpperBoundValue() - DisplayRange.GetLowerBoundValue();
103 Объявляет — const int64 FramePosition = FMath::RoundToInt64(Ratio * DisplayedFrames) + DisplayRange.GetLowerBoundValue();
105 Возвращает FramePosition
```

<a id="sym-184811"></a>

## FWaveformEditorGridData::GetRatioFromFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 108 · function

```
const double FWaveformEditorGridData::GetRatioFromFramePosition(int64 FramePosition) const
```

AST · строки 108–122

```
110 Если (!IsFramePositionInDisplayRange(FramePosition))
112   Возвращает -1
115 Объявляет — const int64 PositionInDisplay = FramePosition - DisplayRange.GetLowerBoundValue();
116 Объявляет — const double Range = DisplayRange.Size<double>();
119 Вызывает check(Range > 0)
121 Возвращает PositionInDisplay / Range
```

<a id="sym-184812"></a>

## FWaveformEditorGridData::IsFramePositionInDisplayRange

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorGridData.cpp, строка 124 · function

```
const bool FWaveformEditorGridData::IsFramePositionInDisplayRange(int64 FramePosition) const
```

AST · строки 124–127

```
126 Возвращает FramePosition >= DisplayRange.GetLowerBoundValue() && FramePosition <= DisplayRange.GetUpperBoundValue()
```

<a id="sym-184813"></a>

## FWaveformEditorSequenceDataProvider::FWaveformEditorSequenceDataProvider

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 12 · function

```
FWaveformEditorSequenceDataProvider::FWaveformEditorSequenceDataProvider(TObjectPtr<USoundWave> InSoundWave)
```

AST · строки 12–23

```
13 Инициализирует — : SoundWaveToRender(InSoundWave) , LayersFactory(MakeUnique<FWaveformTransformationRenderLayerFactory>())
16 Вызывает GenerateLayersChain()
18 Если (!SoundWaveToRender->GetImportedSoundWaveData(ImportedRawPCMData, ImportedSampleRate, ImportedNumChannels))
20   Вызывает UE_LOGF(LogAudio, Warning, "Failed to get transformations render data for: %ls", *SoundWaveToRender->GetPathName())
21   Завершает вызов без значения
```

<a id="sym-184814"></a>

## FWaveformEditorSequenceDataProvider::RequestSequenceView

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 25 · function

```
FFixedSampledSequenceView FWaveformEditorSequenceDataProvider::RequestSequenceView(const TRange<double> DataRatioRange)
```

AST с фрагментами · строки 25–49

```
27 Вызывает check(DataRatioRange.GetLowerBoundValue() >= 0)
28 Вызывает check(DataRatioRange.GetUpperBoundValue() <= 1)
29 Вызывает check(DataRatioRange.GetLowerBoundValue() != DataRatioRange.GetUpperBoundValue())
31 Объявляет — const int32 NumChannels = ImportedNumChannels;
32 Объявляет — const uint8 MinFramesToDisplay = 2;
33 Объявляет — const uint32 MinSamplesToDisplay = MinFramesToDisplay * NumChannels;
34 Объявляет — const uint32 NumOriginalSamples = TransformedPCMData.Num();
35 Объявляет — const uint32 NumOriginalFrames = NumOriginalSamples / NumChannels;
37 Объявляет — const uint32 FirstRenderedSample = FMath::Clamp(FMath::RoundToInt32(NumOriginalFrames * DataRatioRange.GetLowerBoundValue()), 0, NumOriginalFrames - MinFramesToDisplay) * NumChannels;
38 Объявляет — const uint32 NumFramesToRender = FMath::RoundToInt32(NumOriginalFrames * DataRatioRange.Size<double>());
39 Объявляет — const uint32 NumSamplesToRender = FMath::Clamp(NumFramesToRender * NumChannels, MinSamplesToDisplay, NumOriginalSamples - FirstRenderedSample);
41 Вызывает check(NumSamplesToRender % NumChannels == 0 && FirstRenderedSample % NumChannels == 0)
42 Операция — ;
43 Объявляет — TArrayView<const float> SampleData = MakeArrayView(TransformedPCMData.GetData(), TransformedPCMData.Num()).Slice(FirstRenderedSample, NumSamplesToRender);
45 Объявляет — FFixedSampledSequenceView DataView{ SampleData , NumChannels, ImportedSampleRate};
46 Вызывает OnDataViewGenerated.Broadcast(DataView, FirstRenderedSample)
48 Возвращает DataView
```

<a id="sym-184815"></a>

## FWaveformEditorSequenceDataProvider::GenerateLayersChain

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 51 · function

```
void FWaveformEditorSequenceDataProvider::GenerateLayersChain()
```

AST · строки 51–100

```
53 Вызывает check(SoundWaveToRender)
55 Если (SoundWaveToRender->Transformations.IsEmpty())
57   Вызывает TransformationsToRender.Empty()
58   Вызывает RenderLayers.Empty()
60   Вызывает OnLayersChainGenerated.Broadcast(RenderLayers.GetData(), RenderLayers.Num())
63 Объявляет — TArray<TObjectPtr<UWaveformTransformationBase>> TempTransformationsToRender;
64 Объявляет — TArray<FTransformationRenderLayerInfo> TempRenderLayers;
66 Перебор — for (const TObjectPtr<UWaveformTransformationBase>& Transformation : SoundWaveToRender->Transformations)
68   Если (Transformation != nullptr)
70     Вызывает TempTransformationsToRender.Add(Transformation)
71     Объявляет — TSharedPtr<IWaveformTransformationRenderer> TransformationUI = LayersFactory->Create(Transformation);
72     Объявляет — FTransformationRenderLayerInfo RenderLayerInfo = FTransformationRenderLayerInfo(TransformationUI, FTransformationLayerConstraints(0.f, 1.f));
73     Вызывает TempRenderLayers.Add(RenderLayerInfo)
77 Объявляет — bool bTransformationIsSame = true;
78 Объявляет — constexpr SIZE_T AccountForDurationLayer = 1;
79 Если (TempTransformationsToRender.Num() == TransformationsToRender.Num() && TempRenderLayers.Num() == RenderLayers.Num() - AccountForDurationLayer)
81   Цикл — for (int32 Index = 0; Index < TempTransformationsToRender.Num(); ++Index)
83     Если (TempTransformationsToRender[Index] != TransformationsToRender[Index])
85       Записывает в bTransformationIsSame значение false
89   Если (bTransformationIsSame)
91     Завершает вызов без значения
95 Записывает в TransformationsToRender значение MoveTemp(TempTransformationsToRender)
96 Записывает в RenderLayers значение MoveTemp(TempRenderLayers)
98 Вызывает CreateDurationHighlightLayer()
99 Вызывает OnLayersChainGenerated.Broadcast(RenderLayers.GetData(), RenderLayers.Num())
```

<a id="sym-184816"></a>

## FWaveformEditorSequenceDataProvider::UpdateRenderElements

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 102 · function

```
void FWaveformEditorSequenceDataProvider::UpdateRenderElements()
```

AST · строки 102–106

```
104 Вызывает GenerateSequenceDataInternal()
105 Вызывает OnRenderElementsUpdated.Broadcast()
```

<a id="sym-184817"></a>

## FWaveformEditorSequenceDataProvider::GenerateSequenceDataInternal

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 108 · function

```
void FWaveformEditorSequenceDataProvider::GenerateSequenceDataInternal()
```

AST с фрагментами · строки 108–236

```
110 Вызывает check(SoundWaveToRender)
111 Вызывает check(ImportedNumChannels > 0)
113 Объявляет — int64 NumWaveformSamples = ImportedRawPCMData.Num() * sizeof(uint8) / sizeof(int16);
114 Вызывает check(NumWaveformSamples >= ImportedNumChannels)
116 Записывает в NumOriginalWaveformFrames значение NumWaveformSamples / ImportedNumChannels
117 Объявляет — int64 FirstEditedSample = 0;
118 Объявляет — int64 LastEditedSample = NumWaveformSamples;
120 Если (TransformationsToRender.Num() > 0)
122   Объявляет — Audio::FWaveformTransformationWaveInfo TransformationInfo;
125   Объявляет — Audio::FAlignedFloatBuffer TransformationsBuffer;
127   Объявляет — Audio::FAlignedFloatBuffer OutputBuffer;
129   Вызывает TransformationsBuffer.SetNumUninitialized(NumWaveformSamples)
131   Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((int16*)ImportedRawPCMData.GetData(), NumWaveformSamples), TransformationsBuffer)
132   Записывает в OutputBuffer значение TransformationsBuffer
133   Вызывает check(OutputBuffer.Num() >= ImportedNumChannels)
135   Записывает в TransformationInfo.Audio значение &TransformationsBuffer
136   Записывает в TransformationInfo.NumChannels значение ImportedNumChannels
137   Записывает в TransformationInfo.SampleRate значение ImportedSampleRate
139   Объявляет — TArray<Audio::FTransformationPtr> Transformations = CreateTransformations();
140   Объявляет — const bool bChainChangesFileLength = CanChainChangeFileLength(Transformations);
142   Цикл — for (int32 i = 0; i < Transformations.Num(); ++i)
144     Вызывает Transformations[i]->ProcessAudio(TransformationInfo)
146     Если (RenderLayers[i].Key)
148       Объявляет — FWaveformTransformationRenderInfo RenderLayerInfo{ TransformationInfo.SampleRate, TransformationInfo.NumChannels, FirstEditedSample, NumWaveformSamples, LastEditedSample - FirstEditedSample };
149       Вызывает RenderLayers[i].Key->SetTransformationWaveInfo(MoveTemp(RenderLayerInfo))
152       Записывает в RenderLayers[i].Value значение FTransformationLayerConstraints(0, 1)
155     Если (Transformations[i]->FileChangeLengthPriority() != Audio::ETransformationPriority::None)
157       Обновляет FirstEditedSample операцией += с TransformationInfo.StartSampleOffset
159       Вызывает check(FirstEditedSample <= OutputBuffer.Num() - ImportedNumChannels)
160       Вызывает check(FirstEditedSample >= 0)
163       Если (Transformations[i]->FileChangeLengthPriority() == Audio::ETransformationPriority::High || (Transformations[i]->FileChangeLengthPriority() != Audio::ETransformationPriority::None && FirstEditedSample + TransformationsBuffer.Num() < LastEditedSample))
167         Записывает в LastEditedSample значение FirstEditedSample + TransformationsBuffer.Num()
171     Вызывает check(TransformationsBuffer.Num() >= ImportedNumChannels)
172     Вызывает check(TransformationsBuffer.Num() == (LastEditedSample - FirstEditedSample))
173     Вызывает check(TransformationsBuffer.Num() <= (OutputBuffer.Num() - FirstEditedSample))
174     Вызывает check(TransformationsBuffer.Num() > 0)
175     Вызывает check(FirstEditedSample >= 0)
177     Объявляет — const int64 DestNum = static_cast<int64>(OutputBuffer.Num()) - FirstEditedSample;
178     Объявляет — const SIZE_T DestSize = static_cast<uint64>(DestNum * sizeof(float));
179     Объявляет — const SIZE_T CopySize = static_cast<uint64>(TransformationsBuffer.Num() * sizeof(float));
180     Вызывает check(DestSize >= CopySize)
182     Вызывает FMemory::Memcpy(&OutputBuffer.GetData()[FirstEditedSample], TransformationsBuffer.GetData(), CopySize)
184     Записывает в TransformationInfo.NumEditedSamples значение 0
185     Записывает в TransformationInfo.StartSampleOffset значение 0
188   Вызывает check(DurationHiglightLayer)
189   Объявляет — FWaveformTransformationRenderInfo DurationLayerInfo{ TransformationInfo.SampleRate, TransformationInfo.NumChannels, FirstEditedSample, LastEditedSample - FirstEditedSample };
190   Вызывает DurationHiglightLayer->SetTransformationWaveInfo(MoveTemp(DurationLayerInfo))
191   Вызывает DurationHiglightLayer->SetOriginalWaveformFrames(NumOriginalWaveformFrames)
194   Вызывает UpdateTransformedWaveformBounds(FirstEditedSample, LastEditedSample, NumWaveformSamples)
196   Если (!bChainChangesFileLength)
198     Если (TransformedPCMData.Num() != TransformationsBuffer.Num())
200       Вызывает TransformedPCMData.SetNumUninitialized(TransformationsBuffer.Num())
203     Объявляет — const SIZE_T CopySize = static_cast<uint64>(TransformationsBuffer.Num() * sizeof(float));
204     Вызывает FMemory::Memcpy(TransformedPCMData.GetData(), TransformationsBuffer.GetData(), CopySize)
206   Иначе
208     Если (TransformedPCMData.Num() != OutputBuffer.Num())
210       Вызывает TransformedPCMData.SetNumUninitialized(OutputBuffer.Num())
213     Объявляет — const SIZE_T CopySize = static_cast<uint64>(OutputBuffer.Num() * sizeof(float));
214     Вызывает FMemory::Memcpy(TransformedPCMData.GetData(), OutputBuffer.GetData(), CopySize)
217   Объявляет — const float MaxValue = Audio::ArrayMaxAbsValue(TransformedPCMData);
219   Если (MaxValue > 1.f)
221     Вызывает Audio::ArrayMultiplyByConstantInPlace(TransformedPCMData, 1.f / MaxValue)
224   Вызывает check(TransformationInfo.NumChannels > 0)
225   Вызывает check(TransformationInfo.SampleRate > 0)
227 Иначе
229   Если (TransformedPCMData.Num() != NumWaveformSamples)
231     Вызывает TransformedPCMData.SetNumUninitialized(NumWaveformSamples)
234   Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView((int16*)ImportedRawPCMData.GetData(), NumWaveformSamples), TransformedPCMData)
```

<a id="sym-184818"></a>

## FWaveformEditorSequenceDataProvider::UpdateTransformedWaveformBounds

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 238 · function

```
void FWaveformEditorSequenceDataProvider::UpdateTransformedWaveformBounds(const uint32 FirstEditedSample,const uint32 LastEditedSample,const uint32 NumOriginalSamples)
```

AST · строки 238–245

```
240 Объявляет — const double FirstEditedSampleOffset = FirstEditedSample / (double) NumOriginalSamples;
241 Объявляет — const double LastEditedSampleOffset = (NumOriginalSamples - LastEditedSample) / (double) NumOriginalSamples;
243 Вызывает TransformedWaveformBounds.SetLowerBoundValue(FirstEditedSampleOffset)
244 Вызывает TransformedWaveformBounds.SetUpperBoundValue(1 - LastEditedSampleOffset)
```

<a id="sym-184819"></a>

## FWaveformEditorSequenceDataProvider::CreateTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 247 · function

```
TArray<Audio::FTransformationPtr> FWaveformEditorSequenceDataProvider::CreateTransformations() const
```

AST · строки 247–260

```
249 Объявляет — TArray<Audio::FTransformationPtr> TransformationPtrs;
251 Перебор — for (const TObjectPtr<UWaveformTransformationBase>& TransformationBase : TransformationsToRender)
253   Если (TransformationBase)
255     Вызывает TransformationPtrs.Add(TransformationBase->CreateTransformation())
259 Возвращает TransformationPtrs
```

<a id="sym-184820"></a>

## FWaveformEditorSequenceDataProvider::CanChainChangeFileLength

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 262 · function

```
const bool FWaveformEditorSequenceDataProvider::CanChainChangeFileLength(const TArray<Audio::FTransformationPtr> & TransformationChain) const
```

AST · строки 262–272

```
264 Объявляет — bool bCanChainChangeFileLength = false;
266 Перебор — for (const Audio::FTransformationPtr& Transformation : TransformationChain)
268   Обновляет bCanChainChangeFileLength операцией |= с Transformation->FileChangeLengthPriority() != Audio::ETransformationPriority::None
271 Возвращает bCanChainChangeFileLength
```

<a id="sym-184821"></a>

## FWaveformEditorSequenceDataProvider::GetTransformLayers

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 274 · function

```
TArrayView<const FTransformationRenderLayerInfo> FWaveformEditorSequenceDataProvider::GetTransformLayers() const
```

AST · строки 274–277

```
276 Возвращает MakeArrayView(RenderLayers.GetData(), RenderLayers.Num())
```

<a id="sym-184822"></a>

## FWaveformEditorSequenceDataProvider::GetTransformedWaveformBounds

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 279 · function

```
const TRange<double> FWaveformEditorSequenceDataProvider::GetTransformedWaveformBounds() const
```

AST · строки 279–282

```
281 Возвращает TransformedWaveformBounds
```

<a id="sym-184823"></a>

## FWaveformEditorSequenceDataProvider::CreateDurationHighlightLayer

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorSequenceDataProvider.cpp, строка 284 · function

```
void FWaveformEditorSequenceDataProvider::CreateDurationHighlightLayer()
```

AST · строки 284–293

```
286 Если (!DurationHiglightLayer)
288   Записывает в DurationHiglightLayer значение MakeShared<FWaveformTransformationDurationRenderer>(NumOriginalWaveformFrames)
291 Вызывает DurationHiglightLayer->SetTransformationWaveInfo(FWaveformTransformationRenderInfo())
292 Вызывает RenderLayers.Emplace(DurationHiglightLayer, FTransformationLayerConstraints(0.f,1.f))
```

<a id="sym-184824"></a>

## FWaveformEditorStyle::FWaveformEditorStyle

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 22 · function

```
FWaveformEditorStyle::FWaveformEditorStyle()
```

AST · строки 22–25

```
23 Инициализирует — : FSlateStyleSet(StyleName)
24 Пустое тело функции.
```

<a id="sym-184825"></a>

## FWaveformEditorStyle::~FWaveformEditorStyle

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 27 · function

```
FWaveformEditorStyle::~FWaveformEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-184826"></a>

## FWaveformEditorStyle::Get

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 32 · function

```
FWaveformEditorStyle & FWaveformEditorStyle::Get()
```

Границы Ctags · строки 32–36

```
34 Вызывает check(StyleInstance)
35 Возвращает *StyleInstance
```

<a id="sym-184827"></a>

## FWaveformEditorStyle::Init

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 38 · function

```
void FWaveformEditorStyle::Init()
```

AST · строки 38–68

```
40 Если (StyleInstance == nullptr)
42   Записывает в StyleInstance значение MakeUnique<FWaveformEditorStyle>()
45 Объявляет — const UWaveformEditorWidgetsSettings* Settings = GetWidgetsSettings();
47 Вызывает check(Settings)
48 Вызывает Settings->OnSettingChanged().AddStatic(&FWaveformEditorStyle::OnWidgetSettingsUpdated)
49 Вызывает StyleInstance->SetParentStyleName("CoreStyle")
52 Объявляет — FSampledSequenceViewerStyle WaveViewerStyle = CreateWaveformViewerStyleFromSettings(*Settings);
53 Вызывает StyleInstance->Set(WaveformViewerStyleName, WaveViewerStyle)
56 Объявляет — FPlayheadOverlayStyle PlayheadOverlayStyle = CreatePlayheadOverlayStyleFromSettings(*Settings);
57 Вызывает StyleInstance->Set(PlayheadOverlayStyleName, PlayheadOverlayStyle)
60 Объявляет — FFixedSampleSequenceRulerStyle TimeRulerStyle = CreateTimeRulerStyleFromSettings(*Settings);
61 Вызывает StyleInstance->Set(WaveformEditorRulerStyleName, TimeRulerStyle)
64 Объявляет — FSampledSequenceValueGridOverlayStyle ValueGridOverlayStyle = CreateValueGridOverlayStyleFromSettings(*Settings);
65 Вызывает StyleInstance->Set(ValueGridOverlayStyleName, ValueGridOverlayStyle)
67 Вызывает FSlateStyleRegistry::RegisterSlateStyle(StyleInstance->Get())
```

<a id="sym-184828"></a>

## FWaveformEditorStyle::GetWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 70 · function

```
const UWaveformEditorWidgetsSettings * FWaveformEditorStyle::GetWidgetsSettings()
```

AST · строки 70–76

```
72 Объявляет — const UWaveformEditorWidgetsSettings* WaveformEditorWidgetsSettings = GetDefault<UWaveformEditorWidgetsSettings>();
73 Вызывает check(WaveformEditorWidgetsSettings)
75 Возвращает WaveformEditorWidgetsSettings
```

<a id="sym-184829"></a>

## FWaveformEditorStyle::OnWidgetSettingsUpdated

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 78 · function

```
void FWaveformEditorStyle::OnWidgetSettingsUpdated(const FName & PropertyName,const UWaveformEditorWidgetsSettings * Settings)
```

AST с фрагментами · строки 78–149

```
80 Вызывает check(Settings)
82 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, WaveformColor))
84   Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
86 Иначе
86   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, WaveformBackgroundColor))
88     Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
90   Иначе
90     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, WaveformLineThickness))
92       Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
94     Иначе
94       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, SampleMarkersSize))
96         Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
98       Иначе
98         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, MajorGridColor))
100           Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
102         Иначе
102           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, MinorGridColor))
104             Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
106           Иначе
106             Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, ZeroCrossingLineThickness))
108               Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
110             Иначе
110               Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, PlayheadColor))
112                 Вызывает CreatePlayheadOverlayStyleFromSettings(*Settings)
113                 Вызывает CreateTimeRulerStyleFromSettings(*Settings)
115               Иначе
115                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, RulerBackgroundColor))
117                   Вызывает CreateTimeRulerStyleFromSettings(*Settings)
119                 Иначе
119                   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, RulerTicksColor))
121                     Вызывает CreateTimeRulerStyleFromSettings(*Settings)
123                   Иначе
123                     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, RulerTextColor))
125                       Вызывает CreateTimeRulerStyleFromSettings(*Settings)
127                     Иначе
127                       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, RulerFontSize))
129                         Вызывает CreateTimeRulerStyleFromSettings(*Settings)
131                       Иначе
131                         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, LoudnessGridColor))
133                           Вызывает CreateValueGridOverlayStyleFromSettings(*Settings)
134                           Вызывает CreateWaveformViewerStyleFromSettings(*Settings)
136                         Иначе
136                           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, LoudnessGridThickness))
138                             Вызывает CreateValueGridOverlayStyleFromSettings(*Settings)
140                           Иначе
140                             Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, LoudnessGridTextColor))
142                               Вызывает CreateValueGridOverlayStyleFromSettings(*Settings)
144                             Иначе
144                               Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformEditorWidgetsSettings, LoudnessGridTextSize))
146                                 Вызывает CreateValueGridOverlayStyleFromSettings(*Settings)
```

<a id="sym-184830"></a>

## FWaveformEditorStyle::CreateWaveformViewerStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 151 · function

```
FSampledSequenceViewerStyle FWaveformEditorStyle::CreateWaveformViewerStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

AST · строки 151–166

```
153 Объявляет — FSampledSequenceViewerStyle WaveViewerStyle = FSampledSequenceViewerStyle() .SetSequenceColor(InSettings.WaveformColor) .SetBackgroundColor(InSettings.WaveformBackgroundColor) .SetSequenceLineThickness(InSettings.WaveformLineThickness) .SetSampleMarkersSize(InSettings.SampleMarkersSize) .SetMajorGridLineColor(InSettings.MajorGridColor) .SetMinorGridLineColor(InSettings.MinorGridColor) .SetZeroCrossingLineColor(InSettings.LoudnessGridColor) .SetZeroCrossingLineThickness(InSettings.ZeroCrossingLineThickness);
163 Вызывает OnNewWaveformViewerStyle.Broadcast(WaveViewerStyle)
165 Возвращает WaveViewerStyle
```

<a id="sym-184831"></a>

## FWaveformEditorStyle::CreatePlayheadOverlayStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 168 · function

```
FPlayheadOverlayStyle FWaveformEditorStyle::CreatePlayheadOverlayStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

AST · строки 168–175

```
170 Объявляет — FPlayheadOverlayStyle PlayheadOverlayStyle = FPlayheadOverlayStyle().SetPlayheadColor(InSettings.PlayheadColor);
172 Вызывает OnNewPlayheadOverlayStyle.Broadcast(PlayheadOverlayStyle)
174 Возвращает PlayheadOverlayStyle
```

<a id="sym-184832"></a>

## FWaveformEditorStyle::CreateTimeRulerStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 177 · function

```
FFixedSampleSequenceRulerStyle FWaveformEditorStyle::CreateTimeRulerStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

AST · строки 177–196

```
179 Объявляет — FFixedSampleSequenceRulerStyle TimeRulerStyle = FFixedSampleSequenceRulerStyle() .SetHandleColor(InSettings.PlayheadColor) .SetTicksColor(InSettings.RulerTicksColor) .SetTicksTextColor(InSettings.RulerTextColor) .SetHandleColor(InSettings.PlayheadColor) .SetFontSize(InSettings.RulerFontSize) .SetBackgroundColor(InSettings.RulerBackgroundColor);
187 Объявляет — const ISlateStyle* AudioWidgetsStyle = FSlateStyleRegistry::FindSlateStyle("AudioWidgetsStyle");
188 Если (ensure(AudioWidgetsStyle))
190   Вызывает TimeRulerStyle.SetHandleBrush(*AudioWidgetsStyle->GetBrush("SampledSequenceRuler.VanillaScrubHandleDown"))
193 Вызывает OnNewTimeRulerStyle.Broadcast(TimeRulerStyle)
195 Возвращает TimeRulerStyle
```

<a id="sym-184833"></a>

## FWaveformEditorStyle::CreateValueGridOverlayStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorStyle.cpp, строка 198 · function

```
FSampledSequenceValueGridOverlayStyle FWaveformEditorStyle::CreateValueGridOverlayStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

AST · строки 198–209

```
200 Объявляет — FSampledSequenceValueGridOverlayStyle ValueGridOverlayStyle = FSampledSequenceValueGridOverlayStyle() .SetGridColor(InSettings.LoudnessGridColor) .SetGridThickness(InSettings.LoudnessGridThickness) .SetLabelTextColor(InSettings.LoudnessGridTextColor) .SetLabelTextFontSize(InSettings.LoudnessGridTextSize);
206 Вызывает OnNewValueGridOverlayStyle.Broadcast(ValueGridOverlayStyle)
208 Возвращает ValueGridOverlayStyle
```

<a id="sym-184834"></a>

## FWaveformEditorWidgetsModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsModule.cpp, строка 9 · function

```
void FWaveformEditorWidgetsModule::StartupModule()
```

AST · строки 9–14

```
12 Вызывает FWaveformEditorStyle::Init()
13 Вызывает FWaveformTransformationRendererMapper::Init()
```

<a id="sym-184835"></a>

## FWaveformEditorWidgetsModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsModule.cpp, строка 16 · function

```
void FWaveformEditorWidgetsModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-184836"></a>

## UWaveformEditorWidgetsSettings::UWaveformEditorWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.cpp, строка 7 · function

```
UWaveformEditorWidgetsSettings::UWaveformEditorWidgetsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–30

```
8 Инициализирует — : Super(ObjectInitializer) , PlayheadColor(FLinearColor(255.f, 0.1f, 0.2f, 1.f)) , WaveformColor(FLinearColor::White) , WaveformLineThickness(1.f) , SampleMarkersSize(2.5f) , WaveformBackgroundColor(FLinearColor(0.02f, 0.02f, 0.02f, 1.f)) , ZeroCrossingLineThickness(1.f) , MajorGridColor(FLinearColor::Black) , MinorGridColor(FLinearColor(0.f, 0.f, 0.f, 0.5f)) , RulerBackgroundColor(FLinearColor::Black) , RulerTicksColor(FLinearColor(1.f, 1.f, 1.f, 0.9f)) , RulerTextColor(FLinearColor(1.f, 1.f, 1.f, 0.9f)) , RulerFontSize(10.f) , ShowLoudnessGrid(true) , ShowLoudnessGridDecibelValues(true) , MaxLoudnessGridDivisions(3) , LoudnessGridThickness(1.f) , LoudnessGridColor(FLinearColor::Black) , LoudnessGridTextColor(FLinearColor(1.f, 1.f, 1.f, 0.9f)) , LoudnessGridTextSize(10.f)
29 Пустое тело функции.
```

<a id="sym-184837"></a>

## UWaveformEditorWidgetsSettings::GetCategoryName

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.cpp, строка 32 · function

```
FName UWaveformEditorWidgetsSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("Plugins")
```

<a id="sym-184838"></a>

## UWaveformEditorWidgetsSettings::GetSectionText

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.cpp, строка 37 · function

```
FText UWaveformEditorWidgetsSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "WaveformEditorDisplay", "WaveformEditorDisplaySettingsSection", "Waveform Editor Display". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает NSLOCTEXT("WaveformEditorDisplay", "WaveformEditorDisplaySettingsSection", "Waveform Editor Display")
```

<a id="sym-184839"></a>

## UWaveformEditorWidgetsSettings::GetSectionName

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.cpp, строка 42 · function

```
FName UWaveformEditorWidgetsSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Waveform Editor Display". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TEXT("Waveform Editor Display")
```

<a id="sym-184840"></a>

## UWaveformEditorWidgetsSettings::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.cpp, строка 47 · function

```
void UWaveformEditorWidgetsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 47–55

```
49 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
51 Если (PropertyChangedEvent.Property != nullptr)
53   Вызывает SettingsChangedDelegate.Broadcast(PropertyChangedEvent.GetPropertyName(), this)
```

<a id="sym-184841"></a>

## UWaveformEditorWidgetsSettings::OnSettingChanged

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.cpp, строка 57 · function

```
FOnWaveformEditorWidgetsSettingsChanged & UWaveformEditorWidgetsSettings::OnSettingChanged()
```

Границы Ctags · строки 57–60

```
59 Возвращает SettingsChangedDelegate
```

<a id="sym-184842"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.h, строка 9 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWaveformEditorWidgetsSettingsChanged,const FName &,const UWaveformEditorWidgetsSettings *)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWaveformEditorWidgetsSettingsChanged,const FName &,const UWaveformEditorWidgetsSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-184843"></a>

## UWaveformEditorWidgetsSettings::UWaveformEditorWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.h, строка 18 · prototype

```
UWaveformEditorWidgetsSettings::UWaveformEditorWidgetsSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0185.md#sym-184836)

<a id="sym-184844"></a>

## UWaveformEditorWidgetsSettings::GetCategoryName

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.h, строка 21 · prototype

```
FName UWaveformEditorWidgetsSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184837)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-184845"></a>

## UWaveformEditorWidgetsSettings::GetSectionText

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.h, строка 24 · prototype

```
FText UWaveformEditorWidgetsSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184838)

<a id="sym-184846"></a>

## UWaveformEditorWidgetsSettings::GetSectionName

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.h, строка 26 · prototype

```
FName UWaveformEditorWidgetsSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184839)

<a id="sym-184847"></a>

## UWaveformEditorWidgetsSettings::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.h, строка 28 · prototype

```
void UWaveformEditorWidgetsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184840)

<a id="sym-184848"></a>

## UWaveformEditorWidgetsSettings::OnSettingChanged

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorWidgetsSettings.h, строка 33 · prototype

```
FOnWaveformEditorWidgetsSettingsChanged & UWaveformEditorWidgetsSettings::OnSettingChanged()
```

[Разбор связанной реализации](symbols-0185.md#sym-184841)

<a id="sym-184849"></a>

## FWaveformEditorZoomController::FWaveformEditorZoomController

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 9 · function

```
FWaveformEditorZoomController::FWaveformEditorZoomController(TSharedPtr<FSparseSampledSequenceTransportCoordinator> TransportCoordinator)
```

AST · строки 9–13

```
11 Вызывает check(TransportCoordinator)
12 Записывает в TransportController значение TransportCoordinator
```

<a id="sym-184850"></a>

## FWaveformEditorZoomController::ZoomIn

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 15 · function

```
void FWaveformEditorZoomController::ZoomIn()
```

AST · строки 15–23

```
17 Если (CanZoomIn())
19   Записывает в ZoomLevel значение FMath::Clamp(ZoomLevel += ZoomLevelStep, 0, LogRatioBase)
20   Вызывает ApplyZoom()
```

<a id="sym-184851"></a>

## FWaveformEditorZoomController::CanZoomIn

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 25 · function

```
bool FWaveformEditorZoomController::CanZoomIn() const
```

AST · строки 25–28

```
27 Возвращает ZoomLevel + ZoomLevelStep <= LogRatioBase + ZoomLevelInitValue
```

<a id="sym-184852"></a>

## FWaveformEditorZoomController::ZoomOut

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 30 · function

```
void FWaveformEditorZoomController::ZoomOut()
```

AST · строки 30–37

```
32 Если (CanZoomOut())
34   Записывает в ZoomLevel значение FMath::Clamp(ZoomLevel -= ZoomLevelStep, 0, LogRatioBase)
35   Вызывает ApplyZoom()
```

<a id="sym-184853"></a>

## FWaveformEditorZoomController::CanZoomOut

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 39 · function

```
bool FWaveformEditorZoomController::CanZoomOut() const
```

AST · строки 39–42

```
41 Возвращает ZoomLevel - ZoomLevelStep >= 0
```

<a id="sym-184854"></a>

## FWaveformEditorZoomController::ZoomByDelta

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 45 · function

```
void FWaveformEditorZoomController::ZoomByDelta(const float Delta)
```

AST · строки 45–55

```
47 Если (Delta >= 0.f)
49   Вызывает ZoomIn()
51 Иначе
53   Вызывает ZoomOut()
```

<a id="sym-184855"></a>

## FWaveformEditorZoomController::GetZoomRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 57 · function

```
float FWaveformEditorZoomController::GetZoomRatio() const
```

AST · строки 57–60

```
59 Возвращает 1 - ConvertZoomLevelToLogRatio()
```

<a id="sym-184856"></a>

## FWaveformEditorZoomController::CheckBounds

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 62 · function

```
void FWaveformEditorZoomController::CheckBounds(const FGeometry & AllottedGeometry)
```

AST · строки 62–76

```
64 Если (bIsScrolling)
66   Объявляет — FVector2D MouseAbsolutePosition = UWidgetLayoutLibrary::GetMousePositionOnPlatform();
68   Если (!AllottedGeometry.IsUnderLocation(MouseAbsolutePosition))
70     Записывает в bIsScrolling значение false
72     Вызывает check(TransportController)
73     Вызывает TransportController->SetScrolling(false)
```

<a id="sym-184857"></a>

## FWaveformEditorZoomController::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 78 · function

```
FReply FWaveformEditorZoomController::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 78–94

```
80 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
82   Объявляет — const FVector2D LocalCursorPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
83   Записывает в LocalCursorXPosition значение FMath::Clamp(LocalCursorPosition.X, 0.f, MyGeometry.GetLocalSize().X)
85   Записывает в bIsScrolling значение true
87   Вызывает check(TransportController)
88   Вызывает TransportController->SetScrolling(true)
90   Возвращает FReply::Handled()
93 Возвращает FReply::Unhandled()
```

<a id="sym-184858"></a>

## FWaveformEditorZoomController::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 96 · function

```
FReply FWaveformEditorZoomController::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 96–109

```
98 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
100   Записывает в bIsScrolling значение false
102   Вызывает check(TransportController)
103   Вызывает TransportController->SetScrolling(false)
105   Возвращает FReply::Handled()
108 Возвращает FReply::Unhandled()
```

<a id="sym-184859"></a>

## FWaveformEditorZoomController::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 111 · function

```
FReply FWaveformEditorZoomController::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 111–129

```
113 Если (bIsScrolling)
115   Вызывает check(TransportController)
116   Вызывает check(MyGeometry.GetLocalSize().X > 0)
118   Объявляет — const FVector2D LocalCursorPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
119   Объявляет — const float LocalCursorXClamped = FMath::Clamp(LocalCursorPosition.X, 0.f, MyGeometry.GetLocalSize().X);
120   Объявляет — const float MovementDifference = (LocalCursorXClamped - LocalCursorXPosition);
121   Объявляет — const float MoveRatio = MovementDifference / MyGeometry.GetLocalSize().X;
123   Вызывает TransportController->MoveWaveformView(-MoveRatio)
125   Записывает в LocalCursorXPosition значение LocalCursorXClamped
128 Возвращает FReply::Unhandled()
```

<a id="sym-184860"></a>

## FWaveformEditorZoomController::ApplyZoom

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 131 · function

```
void FWaveformEditorZoomController::ApplyZoom()
```

AST · строки 131–134

```
133 Вызывает OnZoomRatioChanged.Broadcast(1 - ConvertZoomLevelToLogRatio())
```

<a id="sym-184861"></a>

## FWaveformEditorZoomController::ConvertZoomLevelToLogRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformEditorZoomController.cpp, строка 136 · function

```
float FWaveformEditorZoomController::ConvertZoomLevelToLogRatio() const
```

AST · строки 136–139

```
138 Возвращает FMath::Clamp(FMath::LogX(LogRatioBase, ZoomLevel), 0.f, 1.f)
```

<a id="sym-184862"></a>

## FWaveformTransformationRenderLayerFactory::Create

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformTransformationRenderLayerFactory.cpp, строка 9 · function

```
TSharedPtr<IWaveformTransformationRenderer> FWaveformTransformationRenderLayerFactory::Create(TObjectPtr<UWaveformTransformationBase> InTransformationToRender)
```

AST · строки 9–27

```
11 Объявляет — TSharedPtr<IWaveformTransformationRenderer> OutRenderer = nullptr;
12 Объявляет — UClass* TransformationClass = InTransformationToRender->GetClass();
14 Объявляет — FWaveformTransformRendererInstantiator* Instantiator = FWaveformTransformationRendererMapper::Get().GetRenderer(InTransformationToRender->GetClass());
16 Если (Instantiator)
18   Записывает в OutRenderer значение (*Instantiator)()
20   Если (OutRenderer)
22     Вызывает OutRenderer->SetWaveformTransformation(InTransformationToRender)
26 Возвращает OutRenderer
```

<a id="sym-184863"></a>

## FWaveformTransformationRenderLayerFactory::Create

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Private/WaveformTransformationRenderLayerFactory.cpp, строка 29 · function

```
TSharedPtr<IWaveformTransformationRenderer> FWaveformTransformationRenderLayerFactory::Create(TObjectPtr<UWaveformTransformationBase> InTransformationToRender,TArray<TSharedRef<IPropertyHandle>> & TransformationsProperties)
```

AST с фрагментами · строки 29–41

```
31 Объявляет — TSharedPtr<IWaveformTransformationRenderer> OutRenderer = Create(InTransformationToRender);
33 Если (OutRenderer)
35   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutRenderer->SetPropertyHandles(TransformationsProperties);
37   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
40 Возвращает OutRenderer
```

<a id="sym-184864"></a>

## STransformedWaveformViewPanel::SLATE_BEGIN_ARGS

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 32 · function

```
STransformedWaveformViewPanel::SLATE_BEGIN_ARGS(STransformedWaveformViewPanel)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-184865"></a>

## STransformedWaveformViewPanel::SLATE_DEFAULT_SLOT

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 34 · prototype

```
STransformedWaveformViewPanel::SLATE_DEFAULT_SLOT(FArguments,InArgs)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-184866"></a>

## STransformedWaveformViewPanel::Tick

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 53 · prototype

```
UE_API void STransformedWaveformViewPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0185.md#sym-184751)

<a id="sym-184867"></a>

## STransformedWaveformViewPanel::ReceiveSequenceView

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 54 · prototype

```
UE_API void STransformedWaveformViewPanel::ReceiveSequenceView(const FFixedSampledSequenceView InView,const uint32 FirstSampleIndex=0)
```

[Разбор связанной реализации](symbols-0185.md#sym-184740)

<a id="sym-184868"></a>

## STransformedWaveformViewPanel::SetPlayheadRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 55 · prototype

```
UE_API void STransformedWaveformViewPanel::SetPlayheadRatio(const double InRatio)
```

[Разбор связанной реализации](symbols-0185.md#sym-184741)

<a id="sym-184869"></a>

## STransformedWaveformViewPanel::SetPlayheadFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 56 · prototype

```
UE_API void STransformedWaveformViewPanel::SetPlayheadFramePosition(const int64 FramePosition)
```

[Разбор связанной реализации](symbols-0185.md#sym-184742)

<a id="sym-184870"></a>

## STransformedWaveformViewPanel::ResolveFromFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 57 · prototype

```
UE_API void STransformedWaveformViewPanel::ResolveFromFramePosition()
```

[Разбор связанной реализации](symbols-0185.md#sym-184743)

<a id="sym-184871"></a>

## STransformedWaveformViewPanel::SetOnPlayheadOverlayMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 59 · prototype

```
UE_API void STransformedWaveformViewPanel::SetOnPlayheadOverlayMouseButtonUp(FPointerEventHandler InEventHandler)
```

[Разбор связанной реализации](symbols-0185.md#sym-184744)

<a id="sym-184872"></a>

## STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 60 · prototype

```
UE_API void STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonUp(FPointerEventHandler InEventHandler)
```

[Разбор связанной реализации](symbols-0185.md#sym-184745)

<a id="sym-184873"></a>

## STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 61 · prototype

```
UE_API void STransformedWaveformViewPanel::SetOnTimeRulerMouseButtonDown(FPointerEventHandler InEventHandler)
```

[Разбор связанной реализации](symbols-0185.md#sym-184746)

<a id="sym-184874"></a>

## STransformedWaveformViewPanel::SetOnTimeRulerMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 62 · prototype

```
UE_API void STransformedWaveformViewPanel::SetOnTimeRulerMouseMove(FPointerEventHandler InEventHandler)
```

[Разбор связанной реализации](symbols-0185.md#sym-184747)

<a id="sym-184875"></a>

## STransformedWaveformViewPanel::SetOnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 63 · prototype

```
UE_API void STransformedWaveformViewPanel::SetOnMouseWheel(FPointerEventHandler InEventHandler)
```

[Разбор связанной реализации](symbols-0185.md#sym-184748)

<a id="sym-184876"></a>

## STransformedWaveformViewPanel::LaunchTimeRulerContextMenu

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 65 · prototype

```
UE_API FReply STransformedWaveformViewPanel::LaunchTimeRulerContextMenu()
```

[Разбор связанной реализации](symbols-0185.md#sym-184749)

<a id="sym-184877"></a>

## STransformedWaveformViewPanel::GetPlayheadFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 67 · function

```
const int64 STransformedWaveformViewPanel::GetPlayheadFramePosition()
```

AST · строки 67–67

```
67 Возвращает CachedPlayheadFramePosition
```

<a id="sym-184878"></a>

## STransformedWaveformViewPanel::CreateLayout

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 70 · prototype

```
UE_API void STransformedWaveformViewPanel::CreateLayout()
```

[Разбор связанной реализации](symbols-0185.md#sym-184734)

<a id="sym-184879"></a>

## STransformedWaveformViewPanel::SetUpGridData

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 72 · prototype

```
UE_API void STransformedWaveformViewPanel::SetUpGridData()
```

[Разбор связанной реализации](symbols-0185.md#sym-184739)

<a id="sym-184880"></a>

## STransformedWaveformViewPanel::SetupPlayheadOverlay

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 73 · prototype

```
UE_API void STransformedWaveformViewPanel::SetupPlayheadOverlay()
```

[Разбор связанной реализации](symbols-0185.md#sym-184737)

<a id="sym-184881"></a>

## STransformedWaveformViewPanel::SetUpTimeRuler

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 74 · prototype

```
UE_API void STransformedWaveformViewPanel::SetUpTimeRuler(TSharedRef<FWaveformEditorGridData> InGridData)
```

[Разбор связанной реализации](symbols-0185.md#sym-184735)

<a id="sym-184882"></a>

## STransformedWaveformViewPanel::SetUpWaveformViewer

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 75 · prototype

```
UE_API void STransformedWaveformViewPanel::SetUpWaveformViewer(TSharedRef<FWaveformEditorGridData> InGridData,const FFixedSampledSequenceView & InView)
```

[Разбор связанной реализации](symbols-0185.md#sym-184738)

<a id="sym-184883"></a>

## STransformedWaveformViewPanel::SetUpInputRoutingOverlay

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 76 · prototype

```
UE_API void STransformedWaveformViewPanel::SetUpInputRoutingOverlay()
```

[Разбор связанной реализации](symbols-0185.md#sym-184736)

<a id="sym-184884"></a>

## STransformedWaveformViewPanel::SetUpInputOverrides

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 77 · prototype

```
UE_API void STransformedWaveformViewPanel::SetUpInputOverrides(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0185.md#sym-184757)

<a id="sym-184885"></a>

## STransformedWaveformViewPanel::SetUpValueGridOverlay

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 78 · prototype

```
UE_API void STransformedWaveformViewPanel::SetUpValueGridOverlay()
```

[Разбор связанной реализации](symbols-0185.md#sym-184758)

<a id="sym-184886"></a>

## STransformedWaveformViewPanel::SetUpBackground

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 79 · prototype

```
UE_API void STransformedWaveformViewPanel::SetUpBackground()
```

[Разбор связанной реализации](symbols-0185.md#sym-184756)

<a id="sym-184887"></a>

## STransformedWaveformViewPanel::UpdateDisplayUnit

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 82 · prototype

```
UE_API void STransformedWaveformViewPanel::UpdateDisplayUnit(const ESampledSequenceDisplayUnit InDisplayUnit)
```

[Разбор связанной реализации](symbols-0185.md#sym-184750)

<a id="sym-184888"></a>

## STransformedWaveformViewPanel::UpdatePlayheadPosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 83 · prototype

```
UE_API void STransformedWaveformViewPanel::UpdatePlayheadPosition(const float PaintedWidth)
```

[Разбор связанной реализации](symbols-0185.md#sym-184752)

<a id="sym-184889"></a>

## STransformedWaveformViewPanel::UpdateBackground

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 84 · prototype

```
UE_API void STransformedWaveformViewPanel::UpdateBackground(const FSampledSequenceViewerStyle UpdatedStyle)
```

[Разбор связанной реализации](symbols-0185.md#sym-184753)

<a id="sym-184890"></a>

## STransformedWaveformViewPanel::OnWaveEditorWidgetSettingsUpdated

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 86 · prototype

```
UE_API void STransformedWaveformViewPanel::OnWaveEditorWidgetSettingsUpdated(const FName & PropertyName,const UWaveformEditorWidgetsSettings * Settings)
```

[Разбор связанной реализации](symbols-0185.md#sym-184754)

<a id="sym-184891"></a>

## STransformedWaveformViewPanel::GetWaveformEditorWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/STransformedWaveformViewPanel.h, строка 109 · prototype

```
UE_API const UWaveformEditorWidgetsSettings * STransformedWaveformViewPanel::GetWaveformEditorWidgetsSettings()
```

[Разбор связанной реализации](symbols-0185.md#sym-184755)

<a id="sym-184892"></a>

## SWaveformEditorMessageDialog::SLATE_BEGIN_ARGS

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformEditorMessageDialog.h, строка 15 · function

```
SWaveformEditorMessageDialog::SLATE_BEGIN_ARGS(SWaveformEditorMessageDialog)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-184893"></a>

## SWaveformEditorMessageDialog::SLATE_ARGUMENT

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformEditorMessageDialog.h, строка 18 · prototype

```
SWaveformEditorMessageDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A reference to the parent window
```

<a id="sym-184894"></a>

## SWaveformEditorMessageDialog::CanPressCloseButton

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformEditorMessageDialog.h, строка 31 · prototype

```
UE_API bool SWaveformEditorMessageDialog::CanPressCloseButton() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184778)

<a id="sym-184895"></a>

## SWaveformEditorMessageDialog::OnCloseButtonPressed

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformEditorMessageDialog.h, строка 33 · prototype

```
UE_API FReply SWaveformEditorMessageDialog::OnCloseButtonPressed() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184779)

<a id="sym-184896"></a>

## SWaveformTransformationRenderLayer::SLATE_BEGIN_ARGS

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 15 · function

```
SWaveformTransformationRenderLayer::SLATE_BEGIN_ARGS(SWaveformTransformationRenderLayer)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-184897"></a>

## SWaveformTransformationRenderLayer::SLATE_DEFAULT_SLOT

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 16 · prototype

```
SWaveformTransformationRenderLayer::SLATE_DEFAULT_SLOT(FArguments,InArgs)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-184898"></a>

## SWaveformTransformationRenderLayer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 21 · prototype

```
UE_API int32 SWaveformTransformationRenderLayer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184782)

<a id="sym-184899"></a>

## SWaveformTransformationRenderLayer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 22 · prototype

```
UE_API void SWaveformTransformationRenderLayer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0185.md#sym-184785)

<a id="sym-184900"></a>

## SWaveformTransformationRenderLayer::ComputeDesiredSize

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 23 · prototype

```
UE_API FVector2D SWaveformTransformationRenderLayer::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184783)

<a id="sym-184901"></a>

## SWaveformTransformationRenderLayer::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 24 · prototype

```
UE_API FCursorReply SWaveformTransformationRenderLayer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184784)

<a id="sym-184902"></a>

## SWaveformTransformationRenderLayer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 25 · prototype

```
UE_API FReply SWaveformTransformationRenderLayer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184786)

<a id="sym-184903"></a>

## SWaveformTransformationRenderLayer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 26 · prototype

```
UE_API FReply SWaveformTransformationRenderLayer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184787)

<a id="sym-184904"></a>

## SWaveformTransformationRenderLayer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 27 · prototype

```
UE_API FReply SWaveformTransformationRenderLayer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184788)

<a id="sym-184905"></a>

## SWaveformTransformationRenderLayer::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 28 · prototype

```
UE_API FReply SWaveformTransformationRenderLayer::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184789)

<a id="sym-184906"></a>

## SWaveformTransformationRenderLayer::OnMouseButtonDoubleClick

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 29 · prototype

```
UE_API FReply SWaveformTransformationRenderLayer::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184790)

<a id="sym-184907"></a>

## SWaveformTransformationRenderLayer::OnMouseEnter

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 30 · prototype

```
UE_API void SWaveformTransformationRenderLayer::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184791)

<a id="sym-184908"></a>

## SWaveformTransformationRenderLayer::OnMouseLeave

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 31 · prototype

```
UE_API void SWaveformTransformationRenderLayer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184792)

<a id="sym-184909"></a>

## SWaveformTransformationRenderLayer::OnKeyUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 32 · prototype

```
UE_API FReply SWaveformTransformationRenderLayer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184793)

<a id="sym-184910"></a>

## SWaveformTransformationRenderLayer::SupportsKeyboardFocus

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationRenderLayer.h, строка 33 · function

```
bool SWaveformTransformationRenderLayer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-184911"></a>

## SWaveformTransformationsOverlay::__anon996145270102

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 23 · function

```
SWaveformTransformationsOverlay::__anon996145270102(const float InRatio)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — []
23 Возвращает InRatio
```

<a id="sym-184912"></a>

## SWaveformTransformationsOverlay::SLATE_BEGIN_ARGS

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 22 · function

```
SWaveformTransformationsOverlay::SLATE_BEGIN_ARGS(SWaveformTransformationsOverlay)
```

AST · строки 22–25

```
23 Инициализирует — : _AnchorsRatioConverter([](const float InRatio) {return InRatio; })
24 Пустое тело функции.
```

<a id="sym-184913"></a>

## SWaveformTransformationsOverlay::SLATE_DEFAULT_SLOT

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 27 · prototype

```
SWaveformTransformationsOverlay::SLATE_DEFAULT_SLOT(FArguments,InArgs)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-184914"></a>

## SWaveformTransformationsOverlay::OnLayerChainGenerated

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 34 · prototype

```
UE_API void SWaveformTransformationsOverlay::OnLayerChainGenerated(FTransformationLayerRenderInfo * FirstLayerPtr,const int32 NLayers)
```

[Разбор связанной реализации](symbols-0185.md#sym-184797)

<a id="sym-184915"></a>

## SWaveformTransformationsOverlay::UpdateLayerConstraints

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 35 · prototype

```
UE_API void SWaveformTransformationsOverlay::UpdateLayerConstraints()
```

[Разбор связанной реализации](symbols-0185.md#sym-184798)

<a id="sym-184916"></a>

## SWaveformTransformationsOverlay::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 37 · prototype

```
UE_API FReply SWaveformTransformationsOverlay::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184799)

<a id="sym-184917"></a>

## SWaveformTransformationsOverlay::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 38 · prototype

```
UE_API FReply SWaveformTransformationsOverlay::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184800)

<a id="sym-184918"></a>

## SWaveformTransformationsOverlay::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 39 · prototype

```
UE_API FReply SWaveformTransformationsOverlay::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184801)

<a id="sym-184919"></a>

## SWaveformTransformationsOverlay::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 40 · prototype

```
UE_API FReply SWaveformTransformationsOverlay::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184802)

<a id="sym-184920"></a>

## SWaveformTransformationsOverlay::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 41 · prototype

```
UE_API FCursorReply SWaveformTransformationsOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184803)

<a id="sym-184921"></a>

## SWaveformTransformationsOverlay::CreateLayout

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 44 · prototype

```
UE_API void SWaveformTransformationsOverlay::CreateLayout()
```

[Разбор связанной реализации](symbols-0185.md#sym-184795)

<a id="sym-184922"></a>

## SWaveformTransformationsOverlay::UpdateAnchors

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/SWaveformTransformationsOverlay.h, строка 45 · prototype

```
UE_API void SWaveformTransformationsOverlay::UpdateAnchors()
```

[Разбор связанной реализации](symbols-0185.md#sym-184796)

<a id="sym-184923"></a>

## FWaveformEditorGridData::FWaveformEditorGridData

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 20 · prototype

```
UE_API FWaveformEditorGridData::FWaveformEditorGridData(const uint32 InTotalFrames,const uint32 InSampleRateHz,const float InGridSizePixels=1.f,const FSlateFontInfo * InTicksTimeFont=nullptr)
```

[Разбор связанной реализации](symbols-0185.md#sym-184804)

<a id="sym-184924"></a>

## FWaveformEditorGridData::UpdateDisplayRange

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 22 · prototype

```
UE_API void FWaveformEditorGridData::UpdateDisplayRange(const TRange<uint32> InDisplayRange)
```

[Разбор связанной реализации](symbols-0185.md#sym-184805)

<a id="sym-184925"></a>

## FWaveformEditorGridData::UpdateGridMetrics

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 23 · prototype

```
UE_API bool FWaveformEditorGridData::UpdateGridMetrics(const float InGridSizePixels)
```

[Разбор связанной реализации](symbols-0185.md#sym-184806)

<a id="sym-184926"></a>

## FWaveformEditorGridData::GetGridMetrics

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 24 · prototype

```
UE_API const FFixedSampledSequenceGridMetrics FWaveformEditorGridData::GetGridMetrics() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184807)

<a id="sym-184927"></a>

## FWaveformEditorGridData::SetTicksTimeFont

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 25 · prototype

```
UE_API void FWaveformEditorGridData::SetTicksTimeFont(const FSlateFontInfo * InNewFont)
```

[Разбор связанной реализации](symbols-0185.md#sym-184808)

<a id="sym-184928"></a>

## FWaveformEditorGridData::SnapPositionToClosestFrame

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 26 · prototype

```
UE_API const float FWaveformEditorGridData::SnapPositionToClosestFrame(const float InPixelPosition) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184809)

<a id="sym-184929"></a>

## FWaveformEditorGridData::GetFramePositionFromRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 27 · prototype

```
UE_API const int64 FWaveformEditorGridData::GetFramePositionFromRatio(double Ratio) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184810)

<a id="sym-184930"></a>

## FWaveformEditorGridData::GetRatioFromFramePosition

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 28 · prototype

```
UE_API const double FWaveformEditorGridData::GetRatioFromFramePosition(int64 FramePosition) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184811)

<a id="sym-184931"></a>

## FWaveformEditorGridData::IsFramePositionInDisplayRange

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 29 · prototype

```
UE_API const bool FWaveformEditorGridData::IsFramePositionInDisplayRange(int64 FramePosition) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184812)

<a id="sym-184932"></a>

## FWaveformEditorGridData::GetDisplayRange

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorGridData.h, строка 31 · function

```
const TRange<uint32> FWaveformEditorGridData::GetDisplayRange()
```

AST · строки 31–31

```
31 Возвращает DisplayRange
```

<a id="sym-184933"></a>

## FWaveformEditorSequenceDataProvider::FWaveformEditorSequenceDataProvider

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 58 · prototype

```
UE_API FWaveformEditorSequenceDataProvider::FWaveformEditorSequenceDataProvider(TObjectPtr<USoundWave> InSoundWave)
```

[Разбор связанной реализации](symbols-0185.md#sym-184813)

<a id="sym-184934"></a>

## FWaveformEditorSequenceDataProvider::RequestSequenceView

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 60 · prototype

```
UE_API FFixedSampledSequenceView FWaveformEditorSequenceDataProvider::RequestSequenceView(const TRange<double> DataRatioRange)
```

[Разбор связанной реализации](symbols-0185.md#sym-184814)

<a id="sym-184935"></a>

## FWaveformEditorSequenceDataProvider::GenerateLayersChain

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 64 · prototype

```
UE_API void FWaveformEditorSequenceDataProvider::GenerateLayersChain()
```

[Разбор связанной реализации](symbols-0185.md#sym-184815)

Комментарий исходника

```
Should be called when the waveform transformation chain is changed
```

<a id="sym-184936"></a>

## FWaveformEditorSequenceDataProvider::UpdateRenderElements

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 68 · prototype

```
UE_API void FWaveformEditorSequenceDataProvider::UpdateRenderElements()
```

[Разбор связанной реализации](symbols-0185.md#sym-184816)

Комментарий исходника

```
Should be called when the transformations parameters are changed
```

<a id="sym-184937"></a>

## FWaveformEditorSequenceDataProvider::GetTransformLayers

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 70 · prototype

```
UE_API TArrayView<const FTransformationRenderLayerInfo> FWaveformEditorSequenceDataProvider::GetTransformLayers() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184821)

<a id="sym-184938"></a>

## FWaveformEditorSequenceDataProvider::GetTransformedWaveformBounds

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 72 · prototype

```
UE_API const TRange<double> FWaveformEditorSequenceDataProvider::GetTransformedWaveformBounds() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184822)

<a id="sym-184939"></a>

## FWaveformEditorSequenceDataProvider::GetTransformedPCMData

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 74 · function

```
const TArray<float> & FWaveformEditorSequenceDataProvider::GetTransformedPCMData() const
```

Границы Ctags · строки 74–74

```
74 Возвращает TransformedPCMData
```

<a id="sym-184940"></a>

## FWaveformEditorSequenceDataProvider::GenerateSequenceDataInternal

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 86 · prototype

```
UE_API void FWaveformEditorSequenceDataProvider::GenerateSequenceDataInternal()
```

[Разбор связанной реализации](symbols-0185.md#sym-184817)

<a id="sym-184941"></a>

## FWaveformEditorSequenceDataProvider::UpdateTransformedWaveformBounds

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 88 · prototype

```
UE_API void FWaveformEditorSequenceDataProvider::UpdateTransformedWaveformBounds(const uint32 FirstEditedSample,const uint32 LastEditedSample,const uint32 NumOriginalSamples)
```

[Разбор связанной реализации](symbols-0185.md#sym-184818)

<a id="sym-184942"></a>

## FWaveformEditorSequenceDataProvider::CreateDurationHighlightLayer

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 90 · prototype

```
UE_API void FWaveformEditorSequenceDataProvider::CreateDurationHighlightLayer()
```

[Разбор связанной реализации](symbols-0185.md#sym-184823)

<a id="sym-184943"></a>

## FWaveformEditorSequenceDataProvider::CreateTransformations

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 92 · prototype

```
UE_API TArray<Audio::FTransformationPtr> FWaveformEditorSequenceDataProvider::CreateTransformations() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184819)

<a id="sym-184944"></a>

## FWaveformEditorSequenceDataProvider::CanChainChangeFileLength

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorSequenceDataProvider.h, строка 93 · prototype

```
UE_API const bool FWaveformEditorSequenceDataProvider::CanChainChangeFileLength(const TArray<Audio::FTransformationPtr> & TransformationArray) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184820)

<a id="sym-184945"></a>

## FWaveformEditorStyle::FWaveformEditorStyle

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 21 · prototype

```
FWaveformEditorStyle::FWaveformEditorStyle()
```

[Разбор связанной реализации](symbols-0185.md#sym-184824)

<a id="sym-184946"></a>

## FWaveformEditorStyle::~FWaveformEditorStyle

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 22 · prototype

```
FWaveformEditorStyle::~FWaveformEditorStyle()
```

[Разбор связанной реализации](symbols-0185.md#sym-184825)

<a id="sym-184947"></a>

## FWaveformEditorStyle::Get

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 27 · prototype

```
FWaveformEditorStyle & FWaveformEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0185.md#sym-184826)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-184948"></a>

## FWaveformEditorStyle::Init

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 28 · prototype

```
void FWaveformEditorStyle::Init()
```

[Разбор связанной реализации](symbols-0185.md#sym-184827)

<a id="sym-184949"></a>

## FWaveformEditorStyle::GetWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 38 · prototype

```
const UWaveformEditorWidgetsSettings * FWaveformEditorStyle::GetWidgetsSettings()
```

[Разбор связанной реализации](symbols-0185.md#sym-184828)

<a id="sym-184950"></a>

## FWaveformEditorStyle::OnWidgetSettingsUpdated

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 39 · prototype

```
void FWaveformEditorStyle::OnWidgetSettingsUpdated(const FName & PropertyName,const UWaveformEditorWidgetsSettings * Settings)
```

[Разбор связанной реализации](symbols-0185.md#sym-184829)

<a id="sym-184951"></a>

## FWaveformEditorStyle::CreateTimeRulerStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 41 · prototype

```
FFixedSampleSequenceRulerStyle FWaveformEditorStyle::CreateTimeRulerStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0185.md#sym-184832)

<a id="sym-184952"></a>

## FWaveformEditorStyle::CreatePlayheadOverlayStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 42 · prototype

```
FPlayheadOverlayStyle FWaveformEditorStyle::CreatePlayheadOverlayStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0185.md#sym-184831)

<a id="sym-184953"></a>

## FWaveformEditorStyle::CreateValueGridOverlayStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 43 · prototype

```
FSampledSequenceValueGridOverlayStyle FWaveformEditorStyle::CreateValueGridOverlayStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0185.md#sym-184833)

<a id="sym-184954"></a>

## FWaveformEditorStyle::CreateWaveformViewerStyleFromSettings

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorStyle.h, строка 44 · prototype

```
FSampledSequenceViewerStyle FWaveformEditorStyle::CreateWaveformViewerStyleFromSettings(const UWaveformEditorWidgetsSettings & InSettings)
```

[Разбор связанной реализации](symbols-0185.md#sym-184830)

<a id="sym-184955"></a>

## FWaveformEditorWidgetsModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorWidgetsModule.h, строка 11 · prototype

```
void FWaveformEditorWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0185.md#sym-184834)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-184956"></a>

## FWaveformEditorWidgetsModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorWidgetsModule.h, строка 12 · prototype

```
void FWaveformEditorWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0185.md#sym-184835)

<a id="sym-184957"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnZoomRatioChanged,const float)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnZoomRatioChanged,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-184958"></a>

## FWaveformEditorZoomController::SLATE_BEGIN_ARGS

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 19 · function

```
FWaveformEditorZoomController::SLATE_BEGIN_ARGS(FWaveformEditorZoomController)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-184959"></a>

## FWaveformEditorZoomController::SLATE_END_ARGS

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 23 · prototype

```
FWaveformEditorZoomController::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-184960"></a>

## FWaveformEditorZoomController::ZoomIn

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 26 · prototype

```
UE_API void FWaveformEditorZoomController::ZoomIn()
```

[Разбор связанной реализации](symbols-0185.md#sym-184850)

<a id="sym-184961"></a>

## FWaveformEditorZoomController::CanZoomIn

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 27 · prototype

```
UE_API bool FWaveformEditorZoomController::CanZoomIn() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184851)

<a id="sym-184962"></a>

## FWaveformEditorZoomController::ZoomOut

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 28 · prototype

```
UE_API void FWaveformEditorZoomController::ZoomOut()
```

[Разбор связанной реализации](symbols-0185.md#sym-184852)

<a id="sym-184963"></a>

## FWaveformEditorZoomController::CanZoomOut

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 29 · prototype

```
UE_API bool FWaveformEditorZoomController::CanZoomOut() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184853)

<a id="sym-184964"></a>

## FWaveformEditorZoomController::ZoomByDelta

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 30 · prototype

```
UE_API void FWaveformEditorZoomController::ZoomByDelta(const float Delta)
```

[Разбор связанной реализации](symbols-0185.md#sym-184854)

<a id="sym-184965"></a>

## FWaveformEditorZoomController::GetZoomRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 32 · prototype

```
UE_API float FWaveformEditorZoomController::GetZoomRatio() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184855)

<a id="sym-184966"></a>

## FWaveformEditorZoomController::CheckBounds

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 34 · prototype

```
UE_API void FWaveformEditorZoomController::CheckBounds(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-0185.md#sym-184856)

<a id="sym-184967"></a>

## FWaveformEditorZoomController::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 35 · prototype

```
UE_API FReply FWaveformEditorZoomController::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184857)

<a id="sym-184968"></a>

## FWaveformEditorZoomController::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 36 · prototype

```
UE_API FReply FWaveformEditorZoomController::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184858)

<a id="sym-184969"></a>

## FWaveformEditorZoomController::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 37 · prototype

```
UE_API FReply FWaveformEditorZoomController::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184859)

<a id="sym-184970"></a>

## FWaveformEditorZoomController::ApplyZoom

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 42 · prototype

```
UE_API void FWaveformEditorZoomController::ApplyZoom()
```

[Разбор связанной реализации](symbols-0185.md#sym-184860)

<a id="sym-184971"></a>

## FWaveformEditorZoomController::ConvertZoomLevelToLogRatio

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformEditorZoomController.h, строка 43 · prototype

```
UE_API float FWaveformEditorZoomController::ConvertZoomLevelToLogRatio() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184861)

<a id="sym-184972"></a>

## FWaveformTransformationRenderLayerFactory::~FWaveformTransformationRenderLayerFactory

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformTransformationRenderLayerFactory.h, строка 17 · prototype

```
FWaveformTransformationRenderLayerFactory::~FWaveformTransformationRenderLayerFactory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-184973"></a>

## FWaveformTransformationRenderLayerFactory::Create

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformTransformationRenderLayerFactory.h, строка 19 · prototype

```
UE_API TSharedPtr<IWaveformTransformationRenderer> FWaveformTransformationRenderLayerFactory::Create(TObjectPtr<UWaveformTransformationBase> InTransformationToRender)
```

[Разбор связанной реализации](symbols-0185.md#sym-184862)

<a id="sym-184974"></a>

## FWaveformTransformationRenderLayerFactory::Create

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/Public/WaveformTransformationRenderLayerFactory.h, строка 22 · prototype

```
UE_API TSharedPtr<IWaveformTransformationRenderer> FWaveformTransformationRenderLayerFactory::Create(TObjectPtr<UWaveformTransformationBase> InTransformationToRender,TArray<TSharedRef<IPropertyHandle>> & TransformationsProperties)
```

[Разбор связанной реализации](symbols-0185.md#sym-184863)

<a id="sym-184975"></a>

## WaveformAudioAnalysis::GetRMSPeak

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformAudioAnalysisFunctions.cpp, строка 18 · function

```
float WaveformAudioAnalysis::GetRMSPeak(const Audio::FAlignedFloatBuffer & InputAudio,float SampleRate,int32 NumChannels)
```

AST · строки 18–85

```
20 Вызывает check(NumChannels > 0)
21 Вызывает check(SampleRate > 0.f)
23 Объявляет — const float AudioLengthSeconds = InputAudio.Num() / NumChannels / SampleRate;
24 Объявляет — const float RMSAnalysisPeriod = 0.3f;
25 Объявляет — const bool bAnalyzeAsSingleBuffer = RMSAnalysisPeriod > AudioLengthSeconds;
27 Объявляет — Audio::FMeterSettings Settings;
28 Записывает в Settings.AnalysisPeriod значение bAnalyzeAsSingleBuffer ? AudioLengthSeconds : RMSAnalysisPeriod
30 Если (bAnalyzeAsSingleBuffer)
32   Объявляет — Audio::FMeterAnalyzer Analyzer(SampleRate, NumChannels, Settings);
33   Объявляет — Audio::FMeterAnalyzerResults Results = Analyzer.ProcessAudio(InputAudio);
34   Объявляет — const float* MeterValue = Algo::MaxElement(Results.MeterValues, [](const float A, const float B) { return A < B; });
39   Если (MeterValue)
41     Если (*MeterValue < NoiseFloor)
43       Возвращает DbMin
46     Возвращает *MeterValue
49 Иначе
51   Объявляет — Audio::FMeterFactory Analyzer;
52   Объявляет — TUniquePtr<Audio::IAnalyzerResult> Result = Analyzer.NewResult();
53   Объявляет — TUniquePtr<Audio::IAnalyzerWorker> AnalyzerWorker = Analyzer.NewWorker({ static_cast<int32>(SampleRate), NumChannels }, &Settings);
55   Если (AnalyzerWorker == nullptr)
57     Возвращает DbMin
60   Вызывает AnalyzerWorker->Analyze(MakeArrayView(InputAudio), Result.Get())
62   Объявляет — Audio::FMeterResult* MeterResult = static_cast<Audio::FMeterResult*>(Result.Get());
64   Если (MeterResult)
66     Объявляет — const TArray<Audio::FMeterEntry>& LoudnessArray = MeterResult->GetMeterArray();
67     Объявляет — auto MeterEntry = Algo::MaxElement(LoudnessArray, [](const Audio::FMeterEntry& A, const Audio::FMeterEntry& B) { return A.MeterValue < B.MeterValue; });
72     Если (MeterEntry)
74       Если (MeterEntry->MeterValue < NoiseFloor)
76         Возвращает DbMin
79       Возвращает MeterEntry->MeterValue
84 Возвращает DbMin
```

<a id="sym-184976"></a>

## WaveformAudioAnalysis::GetRMSPeak::__anon8781d41a0102

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformAudioAnalysisFunctions.cpp, строка 35 · function

```
WaveformAudioAnalysis::GetRMSPeak::__anon8781d41a0102(const float A, const float B)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — []
36 Возвращает A < B
```

<a id="sym-184977"></a>

## WaveformAudioAnalysis::GetRMSPeak::__anon8781d41a0202

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformAudioAnalysisFunctions.cpp, строка 68 · function

```
WaveformAudioAnalysis::GetRMSPeak::__anon8781d41a0202(const Audio::FMeterEntry& A, const Audio::FMeterEntry& B)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — []
69 Возвращает A.MeterValue < B.MeterValue
```

<a id="sym-184978"></a>

## WaveformAudioAnalysis::GetLoudnessPeak

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformAudioAnalysisFunctions.cpp, строка 87 · function

```
float WaveformAudioAnalysis::GetLoudnessPeak(const Audio::FAlignedFloatBuffer & InputAudio,float SampleRate,int32 NumChannels)
```

AST · строки 87–127

```
89 Объявляет — Audio::FLoudnessFactory Analyzer;
90 Объявляет — Audio::FLoudnessSettings Settings;
91 Записывает в Settings.AnalysisPeriod значение 1.f
95 Объявляет — TUniquePtr<Audio::IAnalyzerResult> Result = Analyzer.NewResult();
96 Объявляет — TUniquePtr<Audio::IAnalyzerWorker> AnalyzerWorker = Analyzer.NewWorker({ static_cast<int32>(SampleRate), NumChannels }, &Settings);
98 Если (AnalyzerWorker == nullptr)
100   Возвращает DbMin
103 Вызывает AnalyzerWorker->Analyze(MakeArrayView(InputAudio), Result.Get())
105 Объявляет — Audio::FLoudnessResult* LoudnessResult = static_cast<Audio::FLoudnessResult*>(Result.Get());
107 Если (LoudnessResult)
109   Объявляет — const TArray<Audio::FLoudnessEntry>& LoudnessArray = LoudnessResult->GetLoudnessArray();
110   Объявляет — auto LoudestEntry = Algo::MaxElement(LoudnessArray, [](const Audio::FLoudnessEntry& A, const Audio::FLoudnessEntry& B) { return A.Loudness < B.Loudness; });
115   Если (LoudestEntry)
117     Если (LoudestEntry->Loudness < NoiseFloor)
119       Возвращает DbMin
122     Возвращает LoudestEntry->Loudness
126 Возвращает DbMin
```

<a id="sym-184979"></a>

## WaveformAudioAnalysis::GetLoudnessPeak::__anon8781d41a0302

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformAudioAnalysisFunctions.cpp, строка 111 · function

```
WaveformAudioAnalysis::GetLoudnessPeak::__anon8781d41a0302(const Audio::FLoudnessEntry& A, const Audio::FLoudnessEntry& B)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — []
112 Возвращает A.Loudness < B.Loudness
```

<a id="sym-184980"></a>

## WaveformAudioAnalysis::GetPeakSampleValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformAudioAnalysisFunctions.cpp, строка 129 · function

```
float WaveformAudioAnalysis::GetPeakSampleValue(const Audio::FAlignedFloatBuffer & InputAudio)
```

AST · строки 129–140

```
131 Объявляет — const float MaxValue = Audio::ArrayMaxAbsValue(InputAudio);
132 Объявляет — float DbValue = Audio::ConvertToDecibels(MaxValue);
134 Если (DbValue < NoiseFloor)
136   Записывает в DbValue значение DbMin
139 Возвращает DbValue
```

<a id="sym-184981"></a>

## WaveformAudioAnalysis::GetLUFS

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformAudioAnalysisFunctions.cpp, строка 142 · function

```
float WaveformAudioAnalysis::GetLUFS(const Audio::FAlignedFloatBuffer & InputAudio,float SampleRate,int32 NumChannels)
```

AST · строки 142–175

```
144 Объявляет — Audio::FLKFSNRTFactory Factory;
145 Объявляет — Audio::FAnalyzerNRTParameters AnalyzerParameters(SampleRate, NumChannels);
146 Объявляет — Audio::FLKFSNRTSettings LKFSSettings;
148 Объявляет — TUniquePtr<Audio::IAnalyzerNRTResult> Result = Factory.NewResult();
149 Объявляет — TUniquePtr<Audio::IAnalyzerNRTWorker> Worker = Factory.NewWorker(AnalyzerParameters, &LKFSSettings);
151 Если (Worker == nullptr)
153   Возвращает DbMin
156 Вызывает Worker->Analyze(MakeArrayView(InputAudio), Result.Get())
157 Вызывает Worker->Finalize(Result.Get())
159 Объявляет — Audio::FLKFSNRTResult* LKFSResult = static_cast<Audio::FLKFSNRTResult*>(Result.Get());
161 Если (LKFSResult)
163   Объявляет — const float GatedLoudness = LKFSResult->FindAggregateLoudnessStats(LKFSResult->ChannelIndexOverall)->GatedLoudness;
165   Если (GatedLoudness == FLKFSNRTAggregateStats::InvalidLoudness || GatedLoudness < NoiseFloor)
168     Возвращает DbMin
171   Возвращает GatedLoudness
174 Возвращает DbMin
```

<a id="sym-184982"></a>

## FWaveTransformationEffectChain::FWaveTransformationEffectChain

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationEffectChain.cpp, строка 10 · function

```
FWaveTransformationEffectChain::FWaveTransformationEffectChain(TArray<TObjectPtr<USoundEffectSourcePreset>> & InEffectPresets)
```

AST · строки 10–19

```
12 Перебор — for(USoundEffectSourcePreset* Preset : InEffectPresets)
14   Если (Preset)
16     Вызывает Presets.Add(TStrongObjectPtr<USoundEffectSourcePreset>(Preset))
```

<a id="sym-184983"></a>

## FWaveTransformationEffectChain::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationEffectChain.cpp, строка 21 · function

```
void FWaveTransformationEffectChain::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

AST · строки 21–80

```
23 Вызывает check(InOutWaveInfo.Audio != nullptr)
24 Вызывает check(InOutWaveInfo.Audio->Num() % InOutWaveInfo.NumChannels == 0)
26 Объявляет — uint32 AudioDeviceId = GEngine->GetMainAudioDeviceID();
28 Объявляет — FSoundEffectSourceInitData InitData;
29 Записывает в InitData.SampleRate значение InOutWaveInfo.SampleRate
30 Записывает в InitData.AudioClock значение 0.0
31 Записывает в InitData.NumSourceChannels значение InOutWaveInfo.NumChannels
32 Записывает в InitData.AudioDeviceId значение AudioDeviceId
34 Объявляет — TArray<TSharedPtr<class FSoundEffectSource>> Effects;
36 Перебор — for(const TStrongObjectPtr<USoundEffectSourcePreset>& Preset : Presets)
38   Записывает в InitData.ParentPresetUniqueId значение Preset->GetUniqueID()
40   Объявляет — TSoundEffectSourcePtr Effect = USoundEffectPreset::CreateInstance<FSoundEffectSourceInitData, FSoundEffectSource>(InitData, *Preset);
41   Вызывает Effect->SetEnabled(true)
42   Вызывает Effects.Add(Effect)
45 Объявляет — Audio::FAlignedFloatBuffer& InputAudio = *InOutWaveInfo.Audio;
47 Объявляет — const int32 NumBlockSamples = 1024 * InOutWaveInfo.NumChannels;
49 Объявляет — Audio::FAlignedFloatBuffer OutputBuffer;
51 Вызывает OutputBuffer.AddUninitialized(NumBlockSamples)
53 Объявляет — FSoundEffectSourceInputData InputData;
54 Записывает в InputData.AudioClock значение 0.0
55 Записывает в InputData.CurrentPitch значение 1.f
56 Записывает в InputData.CurrentVolume значение 1.f
57 Записывает в InputData.NumSamples значение NumBlockSamples
58 Записывает в InputData.SpatParams значение FSpatializationParams()
59 Записывает в InputData.CurrentPlayFraction значение 0.f
60 Записывает в InputData.InputSourceEffectBufferPtr значение InputAudio.GetData()
62 Перебор — for(TSoundEffectSourcePtr& EffectPtr : Effects)
64   Вызывает EffectPtr->Update()
66   Объявляет — int32 SampleIndex = 0;
67   Объявляет — int32 SamplesToProcess = 0;
69   Цикл с условием — while(SampleIndex < InputAudio.Num())
71     Записывает в InputData.InputSourceEffectBufferPtr значение &InputAudio[SampleIndex]
72     Записывает в SamplesToProcess значение FMath::Clamp(InputAudio.Num() - SampleIndex, 0, NumBlockSamples)
74     Вызывает EffectPtr->ProcessAudio(InputData, OutputBuffer.GetData())
76     Вызывает FMemory::Memcpy(InputData.InputSourceEffectBufferPtr, OutputBuffer.GetData(), SamplesToProcess * sizeof(float))
77     Обновляет SampleIndex операцией += с SamplesToProcess
```

<a id="sym-184984"></a>

## UWaveformTransformationEffectChain::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationEffectChain.cpp, строка 82 · function

```
Audio::FTransformationPtr UWaveformTransformationEffectChain::CreateTransformation() const
```

AST с фрагментами · строки 82–108

```
84 Объявляет — TArray<TObjectPtr<USoundEffectSourcePreset>> Effects;
85 Если (EffectChain)
87   Перебор — for(FSourceEffectChainEntry Entry : EffectChain->Chain)
89     Если (Entry.bBypass == false && Entry.Preset != nullptr)
91       Вызывает Effects.Add(Entry.Preset)
95 Иначе
97   Перебор — for(USoundEffectSourcePreset* Preset : InlineEffects)
99     Если (Preset)
101       Вызывает Effects.Add(Preset)
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MakeUnique<FWaveTransformationEffectChain>(Effects);
107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-184985"></a>

## WaveformTransformationFadePrivate::ApplyFadeIn

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 18 · function

```
void WaveformTransformationFadePrivate::ApplyFadeIn(Audio::FAlignedFloatBuffer & InputAudio,const int64 AudioSizeInSamples,const FTransformationFadeFunctionData & FadeFunctions,const int32 NumChannels,const float SampleRate,const int64 StartFrameOffset)
```

AST · строки 18–70

```
20 Если (FadeFunctions.FadeIn == nullptr)
22   Завершает вызов без значения
25 Вызывает check(NumChannels > 0)
26 Вызывает check(SampleRate > 0.f)
29 Вызывает ensure(StartFrameOffset >= 0)
30 Вызывает ensure(StartFrameOffset == 0 || (INT64_MAX / StartFrameOffset) >= NumChannels)
31 Объявляет — const int64 StartSampleOffset = static_cast<int64>(StartFrameOffset * NumChannels);
32 Вызывает ensure(INT64_MAX - AudioSizeInSamples >= StartSampleOffset)
34 Объявляет — const int64 NumSamples = (AudioSizeInSamples + StartSampleOffset);
35 Объявляет — const int64 NumFrames = NumSamples / NumChannels;
37 Объявляет — const int64 StartFrame = FadeFunctions.FadeIn->FrameOffset - StartFrameOffset;
39 Если (StartFrame < 0)
41   Завершает вызов без значения
44 Объявляет — const float FadeDuration = FadeFunctions.FadeIn->Duration;
45 Объявляет — const int64 NumFramesAfterOffset = NumFrames - StartFrame;
46 Объявляет — const int64 FadeNumFrames = FMath::Min(FMath::FloorToInt64(FadeDuration * SampleRate), NumFramesAfterOffset);
48 Если (NumFrames <= 1 || FadeDuration < SMALL_NUMBER || FadeNumFrames == 0 || (StartFrame + FadeNumFrames) * NumChannels > InputAudio.Num())
50   Завершает вызов без значения
53 Объявляет — float* InputPtr = InputAudio.GetData() + StartFrame * NumChannels;
55 Цикл — for (int64 FrameIndex = 0; FrameIndex < FadeNumFrames; ++FrameIndex)
57   Объявляет — const float FadeFraction = static_cast<float>(FrameIndex) / static_cast<float>(FadeNumFrames);
58   Вызывает check(FadeFraction <= 1.0f)
59   Вызывает check(FadeFraction >= 0.0f)
61   Объявляет — const float EnvValue = FadeFunctions.FadeIn->GetFadeInCurveValue(FadeFraction);
63   Цикл — for (int64 ChannelIt = 0; ChannelIt < NumChannels; ++ChannelIt)
65     Обновляет *(InputPtr + ChannelIt) операцией *= с EnvValue
68   Обновляет InputPtr операцией += с NumChannels
```

<a id="sym-184986"></a>

## WaveformTransformationFadePrivate::ApplyFadeOut

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 72 · function

```
void WaveformTransformationFadePrivate::ApplyFadeOut(Audio::FAlignedFloatBuffer & InputAudio,const int64 AudioSizeInSamples,const FTransformationFadeFunctionData & FadeFunctions,const int32 NumChannels,const float SampleRate,const int64 EndFrameOffset)
```

AST · строки 72–133

```
74 Если (FadeFunctions.FadeOut == nullptr)
76   Завершает вызов без значения
79 Вызывает check(NumChannels > 0)
80 Вызывает check(SampleRate > 0.f)
83 Вызывает ensure(EndFrameOffset == 0 || (INT64_MAX / EndFrameOffset) >= NumChannels)
84 Объявляет — const int64 EndSampleOffset = static_cast<int64>(EndFrameOffset * NumChannels);
85 Вызывает ensure(INT64_MAX - AudioSizeInSamples >= EndSampleOffset)
87 Объявляет — const int64 NumSamples = (AudioSizeInSamples + EndSampleOffset);
88 Объявляет — const int64 NumFramesWithEndFrameOffset = NumSamples / NumChannels;
90 Объявляет — const int64 FrameOffset = FadeFunctions.FadeOut->FrameOffset;
92 Если (FrameOffset < 0)
94   Завершает вызов без значения
97 Объявляет — const float FadeDuration = FadeFunctions.FadeOut->Duration;
98 Объявляет — const int64 NumFramesAfterOffset = NumFramesWithEndFrameOffset - FrameOffset;
99 Объявляет — const int64 FadeNumFrames = FMath::Min(FMath::FloorToInt64(FadeDuration * SampleRate), NumFramesAfterOffset);
101 Если (NumFramesAfterOffset <= 1 || FadeDuration < SMALL_NUMBER || FadeNumFrames == 0)
103   Завершает вызов без значения
106 Объявляет — const int64 FadeNumFramesFromEnd = FMath::Min(FadeNumFrames + FrameOffset, NumFramesWithEndFrameOffset);
107 Объявляет — const int64 StartSampleIndex = NumSamples - (static_cast<int64>(FadeNumFramesFromEnd) * NumChannels);
108 Вызывает check(StartSampleIndex >= 0)
109 Вызывает check(AudioSizeInSamples <= InputAudio.Num())
111 Если (StartSampleIndex + (static_cast<int64>(FadeNumFrames) * NumChannels) > AudioSizeInSamples)
113   Завершает вызов без значения
116 Объявляет — float* InputPtr = &InputAudio[StartSampleIndex];
118 Цикл — for (int64 FrameIndex = 0; FrameIndex < FadeNumFrames; ++FrameIndex)
120   Объявляет — const float FadeFraction = static_cast<float>(FrameIndex) / static_cast<float>(FadeNumFrames);
121   Вызывает check(FadeFraction <= 1.0f)
122   Вызывает check(FadeFraction >= 0.0f)
124   Объявляет — const float EnvValue = FadeFunctions.FadeOut->GetFadeOutCurveValue(FadeFraction);
126   Цикл — for (int64 ChannelIt = 0; ChannelIt < NumChannels; ++ChannelIt)
128     Обновляет *(InputPtr + ChannelIt) операцией *= с EnvValue
131   Обновляет InputPtr операцией += с NumChannels
```

<a id="sym-184987"></a>

## FWaveTransformationFade::FWaveTransformationFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 144 · function

```
FWaveTransformationFade::FWaveTransformationFade(const TArray<FTransformationFadeFunctionData> & InFadeRegions,const int64 InStartFrameOffset,const int64 InEndFrameOffset)
```

AST · строки 144–147

```
145 Инициализирует — : FadeRegions(InFadeRegions) , StartFrameOffset(InStartFrameOffset) , EndFrameOffset(InEndFrameOffset)
147 Пустое тело функции.
```

<a id="sym-184988"></a>

## FWaveTransformationFade::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 149 · function

```
void FWaveTransformationFade::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

AST · строки 149–177

```
151 Вызывает check(InOutWaveInfo.SampleRate > 0.f && InOutWaveInfo.Audio != nullptr)
152 Вызывает check(InOutWaveInfo.NumChannels > 0)
154 Объявляет — Audio::FAlignedFloatBuffer& InputAudio = *InOutWaveInfo.Audio;
157 Объявляет — const int64 InputAudioNum = static_cast<int64>(InputAudio.Num());
158 Вызывает check(InputAudioNum >= InOutWaveInfo.NumChannels)
160 Записывает в InOutWaveInfo.NumEditedSamples значение InputAudioNum
162 Перебор — for (const FTransformationFadeFunctionData& Region : FadeRegions)
164   Объявляет — const bool bProcessFadeIn = Region.FadeIn && Region.FadeIn->Duration > 0.f;
165   Объявляет — const bool bProcessFadeOut = Region.FadeOut && Region.FadeOut->Duration > 0.f;
167   Если (bProcessFadeIn)
169     Вызывает WaveformTransformationFadePrivate::ApplyFadeIn(InputAudio, InputAudioNum, Region, InOutWaveInfo.NumChannels, InOutWaveInfo.SampleRate, StartFrameOffset)
172   Если (bProcessFadeOut)
174     Вызывает WaveformTransformationFadePrivate::ApplyFadeOut(InputAudio, InputAudioNum, Region, InOutWaveInfo.NumChannels, InOutWaveInfo.SampleRate, EndFrameOffset)
```

<a id="sym-184989"></a>

## UWaveformTransformationFade::UWaveformTransformationFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 179 · function

```
UWaveformTransformationFade::UWaveformTransformationFade(const FObjectInitializer & ObjectInitializer)
```

AST · строки 179–189

```
179 Инициализирует — : Super(ObjectInitializer)
181 Объявляет — FTransformationFadeFunctionData FadeRegion;
183 Записывает в FadeRegion.FadeIn значение CreateDefaultSubobject<UTransformationFadeCurveFunctionExponential>(TEXT("FadeInFunction"))
184 Записывает в FadeRegion.FadeIn->Duration значение 0.f
185 Записывает в FadeRegion.FadeOut значение CreateDefaultSubobject<UTransformationFadeCurveFunctionExponential>(TEXT("FadeOutFunction"))
186 Записывает в FadeRegion.FadeOut->Duration значение 0.f
188 Вызывает FadeRegions.Add(FadeRegion)
```

<a id="sym-184990"></a>

## UWaveformTransformationFade::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 192 · function

```
void UWaveformTransformationFade::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 192–243

```
194 Если (AvailableWaveformDuration >= 0.f)
197   Вызывает check(SampleRate > 0.f)
198   Объявляет — const float SoundDuration = OriginalNumFrames / SampleRate;
201   Объявляет — const int64 MaxFrameOffset = OriginalNumFrames;
203   Перебор — for (FTransformationFadeFunctionData& FadeRegion : FadeRegions)
205     Если (FadeRegion.FadeIn)
207       Записывает в FadeRegion.FadeIn->FrameOffset значение FMath::Clamp(FadeRegion.FadeIn->FrameOffset, 0, MaxFrameOffset)
209       Объявляет — const float MaxFadeInDuration = SoundDuration - (FadeRegion.FadeIn->FrameOffset / SampleRate);
210       Записывает в FadeRegion.FadeIn->Duration значение FMath::Clamp(FadeRegion.FadeIn->Duration, 0.f, MaxFadeInDuration)
212     Иначе
214       Записывает в FadeRegion.FadeIn значение NewObject<UTransformationFadeCurveFunctionExponential>(this, UTransformationFadeCurveFunctionExponential::StaticClass(), NAME_None, RF_Transactional)
215       Записывает в FadeRegion.FadeIn->Duration значение 0.f
218     Если (FadeRegion.FadeOut)
220       Записывает в FadeRegion.FadeOut->FrameOffset значение FMath::Clamp(FadeRegion.FadeOut->FrameOffset, 0, MaxFrameOffset)
222       Объявляет — const float MaxFadeOutDuration = SoundDuration - (FadeRegion.FadeOut->FrameOffset / SampleRate);
222       Операция — ;
224       Если (FadeRegion.bLinkDurations)
226         Записывает в FadeRegion.FadeOut->Duration значение FMath::Clamp(FadeRegion.FadeIn->Duration, 0, MaxFadeOutDuration)
228       Иначе
230         Записывает в FadeRegion.FadeOut->Duration значение FMath::Clamp(FadeRegion.FadeOut->Duration, 0.f, MaxFadeOutDuration)
233     Иначе
235       Записывает в FadeRegion.FadeOut значение NewObject<UTransformationFadeCurveFunctionExponential>(this, UTransformationFadeCurveFunctionExponential::StaticClass(), NAME_None, RF_Transactional)
236       Записывает в FadeRegion.FadeOut->Duration значение 0.f
242 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-184991"></a>

## UWaveformTransformationFade::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 245 · function

```
FString UWaveformTransformationFade::GetTransformationHash() const
```

AST · строки 245–307

```
247 Операция — using FPCU = FPlatformCompressionUtilities;
248 Объявляет — FString Hash;
250 Объявляет — float FadeInDuration = 0.f;
251 Объявляет — int64 FadeInFrameOffset = 0;
252 Объявляет — float FadeInCurve = WaveformTransformationFadePrivate::Linear;
254 Объявляет — float FadeOutDuration = 0.f;
255 Объявляет — int64 FadeOutFrameOffset = 0;
256 Объявляет — float FadeOutCurve = WaveformTransformationFadePrivate::Linear;
258 Если (FadeRegions.Num() > 0)
260   Вызывает FPCU::AppendHash(Hash, TEXT("FRC"), FadeRegions.Num())
263 Перебор — for (const FTransformationFadeFunctionData& FadeRegion : FadeRegions)
265   Вызывает FPCU::AppendHash(Hash, TEXT("FRLD"), FadeRegion.bLinkDurations)
267   Если (FadeRegion.FadeIn)
269     Записывает в FadeInDuration значение FadeRegion.FadeIn->Duration
270     Записывает в FadeInFrameOffset значение FadeRegion.FadeIn->FrameOffset
271     Если (FadeRegion.FadeIn.IsA<UTransformationFadeCurveFunction>())
273       Объявляет — TObjectPtr<UTransformationFadeCurveFunction> CurveFunction = CastChecked<UTransformationFadeCurveFunction>(FadeRegion.FadeIn);
274       Записывает в FadeInCurve значение CurveFunction->GetFadeCurve()
276     Иначе
278       Записывает в FadeInCurve значение WaveformTransformationFadePrivate::Linear
281     Вызывает FPCU::AppendHash(Hash, TEXT("FIC"), FadeInCurve)
282     Вызывает FPCU::AppendHash(Hash, TEXT("FID"), FadeInDuration)
283     Вызывает FPCU::AppendHash(Hash, TEXT("FIFO"), FadeInFrameOffset)
286   Если (FadeRegion.FadeOut)
288     Записывает в FadeOutDuration значение FadeRegion.FadeOut->Duration
289     Записывает в FadeOutFrameOffset значение FadeRegion.FadeOut->FrameOffset
290     Если (FadeRegion.FadeOut.IsA<UTransformationFadeCurveFunction>())
292       Объявляет — TObjectPtr<UTransformationFadeCurveFunction> CurveFunction = CastChecked<UTransformationFadeCurveFunction>(FadeRegion.FadeOut);
293       Записывает в FadeOutCurve значение CurveFunction->GetFadeCurve()
295     Иначе
297       Записывает в FadeOutCurve значение WaveformTransformationFadePrivate::Linear
300     Вызывает FPCU::AppendHash(Hash, TEXT("FOC"), FadeOutCurve)
301     Вызывает FPCU::AppendHash(Hash, TEXT("FOD"), FadeOutDuration)
302     Вызывает FPCU::AppendHash(Hash, TEXT("FOFO"), FadeOutFrameOffset)
306 Возвращает Hash
```

<a id="sym-184992"></a>

## UWaveformTransformationFade::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 310 · function

```
Audio::FTransformationPtr UWaveformTransformationFade::CreateTransformation() const
```

AST · строки 310–313

```
312 Возвращает MakeUnique<FWaveTransformationFade>(FadeRegions, StartFrameOffset, EndFrameOffset)
```

<a id="sym-184993"></a>

## UWaveformTransformationFade::UpdateConfiguration

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 315 · function

```
void UWaveformTransformationFade::UpdateConfiguration(FWaveTransformUObjectConfiguration & InOutConfiguration)
```

AST · строки 315–322

```
317 Вызывает UpdateDurationProperties(InOutConfiguration.EndTime - InOutConfiguration.StartTime)
318 Записывает в SampleRate значение InOutConfiguration.SampleRate
319 Записывает в StartFrameOffset значение InOutConfiguration.GetStartFrameOffset()
320 Записывает в EndFrameOffset значение InOutConfiguration.GetEndFrameOffset()
321 Записывает в OriginalNumFrames значение InOutConfiguration.GetOriginalNumFrames()
```

<a id="sym-184994"></a>

## UWaveformTransformationFade::LimitFadeRegionsToOne

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 324 · function

```
void UWaveformTransformationFade::LimitFadeRegionsToOne()
```

AST · строки 324–331

```
326 Если (FadeRegions.Num() > 1)
328   Вызывает FadeRegions.SetNum(1, EAllowShrinking::Yes)
329   Вызывает UE_LOGF(LogWaveformTransformation, Warning, "Fade Transformation had more than one fade region. REMOVING excess fade regions!")
```

<a id="sym-184995"></a>

## UWaveformTransformationFade::UpdateDurationProperties

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 333 · function

```
void UWaveformTransformationFade::UpdateDurationProperties(const float InAvailableDuration)
```

AST · строки 333–337

```
335 Вызывает check(InAvailableDuration >= 0.f)
336 Записывает в AvailableWaveformDuration значение InAvailableDuration
```

<a id="sym-184996"></a>

## UTransformationFadeFunctionLinear::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 339 · function

```
const double UTransformationFadeFunctionLinear::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 339–345

```
341 Вызывает check(FadeFraction <= 1.f)
342 Вызывает check(FadeFraction >= 0.f)
344 Возвращает FadeFraction
```

<a id="sym-184997"></a>

## UTransformationFadeFunctionLinear::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 347 · function

```
const double UTransformationFadeFunctionLinear::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 347–353

```
349 Вызывает check(FadeFraction <= 1.f)
350 Вызывает check(FadeFraction >= 0.f)
352 Возвращает 1.0 - FadeFraction
```

<a id="sym-184998"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 355 · function

```
const double UTransformationFadeCurveFunctionExponential::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 355–361

```
357 Вызывает check(FadeFraction <= 1.f)
358 Вызывает check(FadeFraction >= 0.f)
360 Возвращает FMath::Pow(FadeFraction, FadeCurve)
```

<a id="sym-184999"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 363 · function

```
const double UTransformationFadeCurveFunctionExponential::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 363–370

```
366 Вызывает check(FadeFraction <= 1.f)
367 Вызывает check(FadeFraction >= 0.f)
369 Возвращает FMath::Pow(-FadeFraction + 1.0, FadeCurve)
```

<a id="sym-185000"></a>

## UTransformationFadeCurveFunctionLogarithmic::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 372 · function

```
const double UTransformationFadeCurveFunctionLogarithmic::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 372–378

```
374 Вызывает check(FadeFraction <= 1.f)
375 Вызывает check(FadeFraction >= 0.f)
377 Возвращает FMath::Pow(FadeFraction, FadeCurve)
```

