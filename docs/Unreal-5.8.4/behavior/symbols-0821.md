# Записи 820001–821000

[По модулям](README.md) · [Предыдущий том](symbols-0820.md) · [Следующий том](symbols-0822.md)

<a id="sym-820001"></a>

## FTG_Editor::RefreshNodePreview

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 108 · prototype

```
void FTG_Editor::RefreshNodePreview(const TSet<class UObject * > & NewSelection,const FInvalidationDetails * Details,bool bUpdateOnly)
```

[Разбор связанной реализации](symbols-0820.md#sym-819968)

Комментарий исходника

```
Called to update the selection view
```

<a id="sym-820002"></a>

## FTG_Editor::SetMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 110 · prototype

```
void FTG_Editor::SetMesh(class UMeshComponent * InPreviewMesh,class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0820.md#sym-819969)

<a id="sym-820003"></a>

## FTG_Editor::SetPreviewAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 111 · prototype

```
bool FTG_Editor::SetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0820.md#sym-819971)

<a id="sym-820004"></a>

## FTG_Editor::RefreshDetailsView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 114 · prototype

```
void FTG_Editor::RefreshDetailsView() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819944)

Комментарий исходника

```
Force Refresh Details View *
```

<a id="sym-820005"></a>

## FTG_Editor::GetCurrentSelectedTG_EdGraphNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 117 · prototype

```
TArray<UTG_EdGraphNode * > FTG_Editor::GetCurrentSelectedTG_EdGraphNodes() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819896)

<a id="sym-820006"></a>

## FTG_Editor::OnSelectedNodesChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 121 · prototype

```
void FTG_Editor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0820.md#sym-819925)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-820007"></a>

## FTG_Editor::OnNodeDoubleClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 123 · prototype

```
void FTG_Editor::OnNodeDoubleClicked(UEdGraphNode * EdGraphNode)
```

[Разбор связанной реализации](symbols-0820.md#sym-819926)

Комментарий исходника

```
Called when a node is double clicked
```

<a id="sym-820008"></a>

## FTG_Editor::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 125 · prototype

```
void FTG_Editor::RefreshViewport()
```

[Разбор связанной реализации](symbols-0820.md#sym-819942)

<a id="sym-820009"></a>

## FTG_Editor::RefreshTool

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 127 · prototype

```
void FTG_Editor::RefreshTool()
```

[Разбор связанной реализации](symbols-0820.md#sym-819943)

<a id="sym-820010"></a>

## FTG_Editor::SaveAsset_Execute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 132 · prototype

```
void FTG_Editor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0820.md#sym-819945)

Комментарий исходника

```
Called when "Save" is clicked for this asset
```

<a id="sym-820011"></a>

## FTG_Editor::SaveAssetAs_Execute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 133 · prototype

```
void FTG_Editor::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-0820.md#sym-819946)

<a id="sym-820012"></a>

## FTG_Editor::OnRequestClose

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 134 · prototype

```
bool FTG_Editor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0820.md#sym-819947)

<a id="sym-820013"></a>

## FTG_Editor::OnClose

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 135 · prototype

```
void FTG_Editor::OnClose()
```

[Разбор связанной реализации](symbols-0820.md#sym-819948)

<a id="sym-820014"></a>

## FTG_Editor::UpdateOriginalTextureGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 138 · prototype

```
bool FTG_Editor::UpdateOriginalTextureGraph()
```

[Разбор связанной реализации](symbols-0820.md#sym-819949)

<a id="sym-820015"></a>

## FTG_Editor::RegisterToolbar

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 142 · prototype

```
void FTG_Editor::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0820.md#sym-819873)

Комментарий исходника

```
Register TG_ specific toolbar for the editor
```

<a id="sym-820016"></a>

## FTG_Editor::PostInitAssetEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 144 · prototype

```
void FTG_Editor::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0820.md#sym-819881)

<a id="sym-820017"></a>

## FTG_Editor::OnRenameNodeClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 146 · prototype

```
void FTG_Editor::OnRenameNodeClicked()
```

[Разбор связанной реализации](symbols-0820.md#sym-819897)

<a id="sym-820018"></a>

## FTG_Editor::CanRenameNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 147 · prototype

```
bool FTG_Editor::CanRenameNode() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819898)

<a id="sym-820019"></a>

## FTG_Editor::BindCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 149 · prototype

```
void FTG_Editor::BindCommands()
```

[Разбор связанной реализации](symbols-0820.md#sym-819882)

Комментарий исходника

```
Bind commands to delegates
```

<a id="sym-820020"></a>

## FTG_Editor::SetShowNodeHistogramView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 150 · prototype

```
void FTG_Editor::SetShowNodeHistogramView(bool bValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-820021"></a>

## FTG_Editor::SetShowPaletteView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 151 · prototype

```
void FTG_Editor::SetShowPaletteView(bool bValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-820022"></a>

## FTG_Editor::OnGraphChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 153 · prototype

```
void FTG_Editor::OnGraphChanged(UTG_Graph * InGraph,UTG_Node * InNode,bool Tweaking)
```

[Разбор связанной реализации](symbols-0820.md#sym-819959)

<a id="sym-820023"></a>

## FTG_Editor::OnNodeAdded

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 155 · prototype

```
void FTG_Editor::OnNodeAdded(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0820.md#sym-819961)

<a id="sym-820024"></a>

## FTG_Editor::OnNodeRemoved

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 156 · prototype

```
void FTG_Editor::OnNodeRemoved(UTG_Node * InNode,FName Name)
```

[Разбор связанной реализации](symbols-0820.md#sym-819962)

<a id="sym-820025"></a>

## FTG_Editor::OnNodeRenamed

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 157 · prototype

```
void FTG_Editor::OnNodeRenamed(UTG_Node * InNode,FName OldName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819964)

<a id="sym-820026"></a>

## FTG_Editor::IsOutputNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 158 · prototype

```
bool FTG_Editor::IsOutputNode(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0820.md#sym-819965)

<a id="sym-820027"></a>

## FTG_Editor::UpdateMixSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 159 · prototype

```
void FTG_Editor::UpdateMixSettings()
```

[Разбор связанной реализации](symbols-0820.md#sym-819960)

<a id="sym-820028"></a>

## FTG_Editor::OnPinSelectionUpdated

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 161 · prototype

```
void FTG_Editor::OnPinSelectionUpdated(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0820.md#sym-819966)

<a id="sym-820029"></a>

## FTG_Editor::OnRunGraph_Clicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 163 · prototype

```
void FTG_Editor::OnRunGraph_Clicked()
```

[Разбор связанной реализации](symbols-0820.md#sym-819883)

Комментарий исходника

```
Run Graph by invoking the graph notifications
```

<a id="sym-820030"></a>

## FTG_Editor::ToggleAutoUpdate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 166 · prototype

```
void FTG_Editor::ToggleAutoUpdate()
```

[Разбор связанной реализации](symbols-0820.md#sym-819879)

<a id="sym-820031"></a>

## FTG_Editor::IsShowingAutoUpdate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 167 · prototype

```
bool FTG_Editor::IsShowingAutoUpdate() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819878)

<a id="sym-820032"></a>

## FTG_Editor::HandleTabWindowSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 169 · prototype

```
void FTG_Editor::HandleTabWindowSelected(const FName TabID,const FString OuputName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819876)

<a id="sym-820033"></a>

## FTG_Editor::GetTabSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 170 · prototype

```
bool FTG_Editor::GetTabSelected(const FName TabID)
```

[Разбор связанной реализации](symbols-0820.md#sym-819877)

<a id="sym-820034"></a>

## FTG_Editor::OnRenderingDone

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 172 · prototype

```
void FTG_Editor::OnRenderingDone(UMixInterface * TextureGraph,const FInvalidationDetails * Details)
```

[Разбор связанной реализации](symbols-0820.md#sym-819884)

<a id="sym-820035"></a>

## FTG_Editor::OnBatchQueued

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 173 · prototype

```
void FTG_Editor::OnBatchQueued(UMixInterface * TextureGraph,const FInvalidationDetails * Details)
```

[Разбор связанной реализации](symbols-0820.md#sym-819885)

<a id="sym-820036"></a>

## FTG_Editor::OnPreviewMeshChangedEvent

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 174 · prototype

```
void FTG_Editor::OnPreviewMeshChangedEvent()
```

[Разбор связанной реализации](symbols-0820.md#sym-819886)

<a id="sym-820037"></a>

## FTG_Editor::OnViewportMaterialChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 175 · prototype

```
void FTG_Editor::OnViewportMaterialChanged()
```

[Разбор связанной реализации](symbols-0820.md#sym-819887)

<a id="sym-820038"></a>

## FTG_Editor::OnMaterialMappingChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 176 · prototype

```
void FTG_Editor::OnMaterialMappingChanged()
```

[Разбор связанной реализации](symbols-0820.md#sym-819889)

<a id="sym-820039"></a>

## FTG_Editor::OnLogGraph_Clicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 178 · prototype

```
void FTG_Editor::OnLogGraph_Clicked()
```

[Разбор связанной реализации](symbols-0820.md#sym-819890)

Комментарий исходника

```
Log Graph in console
```

<a id="sym-820040"></a>

## FTG_Editor::UndoGraphAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 181 · prototype

```
void FTG_Editor::UndoGraphAction()
```

[Разбор связанной реализации](symbols-0820.md#sym-819891)

Комментарий исходника

```
Called to undo the last action
```

<a id="sym-820041"></a>

## FTG_Editor::RedoGraphAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 184 · prototype

```
void FTG_Editor::RedoGraphAction()
```

[Разбор связанной реализации](symbols-0820.md#sym-819893)

Комментарий исходника

```
Called to redo the last undone action
```

<a id="sym-820042"></a>

## FTG_Editor::ReplicateExtraNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 186 · prototype

```
void FTG_Editor::ReplicateExtraNodes() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819894)

<a id="sym-820043"></a>

## FTG_Editor::OnCreateComment

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 187 · prototype

```
void FTG_Editor::OnCreateComment()
```

[Разбор связанной реализации](symbols-0820.md#sym-819895)

<a id="sym-820044"></a>

## FTG_Editor::OnConvertInputParameterToFromConstant

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 190 · prototype

```
void FTG_Editor::OnConvertInputParameterToFromConstant()
```

[Разбор связанной реализации](symbols-0820.md#sym-819899)

Комментарий исходника

```
Called when converting an INputParm node from / to constant
```

<a id="sym-820045"></a>

## FTG_Editor::OnVerifyNodeTextCommit

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 192 · prototype

```
bool FTG_Editor::OnVerifyNodeTextCommit(const FText & Text,UEdGraphNode * EdGraphNode,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0820.md#sym-819900)

<a id="sym-820046"></a>

## FTG_Editor::CreateGraphEditorWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 194 · prototype

```
TSharedRef<class SGraphEditor> FTG_Editor::CreateGraphEditorWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819901)

Комментарий исходника

```
Create new graph editor widget
```

<a id="sym-820047"></a>

## FTG_Editor::OnCreateGraphActionMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 196 · prototype

```
FActionMenuContent FTG_Editor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0820.md#sym-819902)

<a id="sym-820048"></a>

## FTG_Editor::CreateNodePreviewWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 199 · prototype

```
TSharedRef<class STG_NodePreviewWidget> FTG_Editor::CreateNodePreviewWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819903)

Комментарий исходника

```
Create Node preview widget
```

<a id="sym-820049"></a>

## FTG_Editor::CreateTextureDetailsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 202 · prototype

```
TSharedRef<class STG_TextureDetails> FTG_Editor::CreateTextureDetailsWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819904)

Комментарий исходника

```
Create Texture details widget
```

<a id="sym-820050"></a>

## FTG_Editor::GetGraphAppearance

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 205 · prototype

```
FGraphAppearanceInfo FTG_Editor::GetGraphAppearance() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819905)

Комментарий исходника

```
Gets the current TG_ Graph's appearance
```

<a id="sym-820051"></a>

## FTG_Editor::BuildSubTools

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 208 · prototype

```
void FTG_Editor::BuildSubTools()
```

[Разбор связанной реализации](symbols-0820.md#sym-819906)

Комментарий исходника

```
Builds the sub-tools that are a part of the texture graph editor.
```

<a id="sym-820052"></a>

## FTG_Editor::OnEditorLayoutChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 211 · prototype

```
void FTG_Editor::OnEditorLayoutChanged()
```

[Разбор связанной реализации](symbols-0820.md#sym-819907)

Комментарий исходника

```
Called when the Viewport Layout has changed.
```

<a id="sym-820053"></a>

## FTG_Editor::OnFinishedChangingProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 213 · prototype

```
void FTG_Editor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819952)

<a id="sym-820054"></a>

## FTG_Editor::OnFinishedChangingSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 215 · prototype

```
void FTG_Editor::OnFinishedChangingSettings(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819953)

<a id="sym-820055"></a>

## FTG_Editor::OnFinishedChangingOutput

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 217 · prototype

```
void FTG_Editor::OnFinishedChangingOutput(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819954)

<a id="sym-820056"></a>

## FTG_Editor::UpdateParametersUI

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 219 · prototype

```
void FTG_Editor::UpdateParametersUI()
```

[Разбор связанной реализации](symbols-0820.md#sym-819955)

<a id="sym-820057"></a>

## FTG_Editor::GetCurrentFolderInContentBrowser

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 222 · prototype

```
FString FTG_Editor::GetCurrentFolderInContentBrowser()
```

[Разбор связанной реализации](symbols-0820.md#sym-819972)

Комментарий исходника

```
Get the Current selected folder from content browser
```

<a id="sym-820058"></a>

## FTG_Editor::DeleteSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 224 · prototype

```
void FTG_Editor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0820.md#sym-819927)

Комментарий исходника

```
Delete all selected nodes in the graph
```

<a id="sym-820059"></a>

## FTG_Editor::DeleteNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 226 · prototype

```
bool FTG_Editor::DeleteNodes(TArray<class UEdGraphNode * > NodesToDelete,bool ForceDelete=false)
```

[Разбор связанной реализации](symbols-0820.md#sym-819928)

Комментарий исходника

```
Deletes the list of provided nodes. Force delete override CanUserDeleteNode check
```

<a id="sym-820060"></a>

## FTG_Editor::CanDeleteSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 228 · prototype

```
bool FTG_Editor::CanDeleteSelectedNodes() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819929)

Комментарий исходника

```
Whether we can delete all selected nodes
```

<a id="sym-820061"></a>

## FTG_Editor::CopySelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 230 · prototype

```
void FTG_Editor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0820.md#sym-819930)

Комментарий исходника

```
Copy all selected nodes in the graph
```

<a id="sym-820062"></a>

## FTG_Editor::CanCopySelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 232 · prototype

```
bool FTG_Editor::CanCopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819931)

Комментарий исходника

```
Whether we can copy all selected nodes
```

<a id="sym-820063"></a>

## FTG_Editor::CutSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 234 · prototype

```
void FTG_Editor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0820.md#sym-819932)

<a id="sym-820064"></a>

## FTG_Editor::CanCutSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 236 · prototype

```
bool FTG_Editor::CanCutSelectedNodes() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819933)

<a id="sym-820065"></a>

## FTG_Editor::DuplicateSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 238 · prototype

```
void FTG_Editor::DuplicateSelectedNodes()
```

[Разбор связанной реализации](symbols-0820.md#sym-819934)

<a id="sym-820066"></a>

## FTG_Editor::CanDuplicateSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 240 · prototype

```
bool FTG_Editor::CanDuplicateSelectedNodes() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819935)

<a id="sym-820067"></a>

## FTG_Editor::PasteNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 241 · prototype

```
void FTG_Editor::PasteNodes()
```

[Разбор связанной реализации](symbols-0820.md#sym-819936)

<a id="sym-820068"></a>

## FTG_Editor::DeleteSelectedDuplicatableNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 243 · prototype

```
void FTG_Editor::DeleteSelectedDuplicatableNodes()
```

[Разбор связанной реализации](symbols-0820.md#sym-819941)

<a id="sym-820069"></a>

## FTG_Editor::PasteNodesHere

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 244 · prototype

```
void FTG_Editor::PasteNodesHere(const FVector2D & Location,const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0820.md#sym-819937)

<a id="sym-820070"></a>

## FTG_Editor::CanPasteNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 246 · prototype

```
bool FTG_Editor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819938)

<a id="sym-820071"></a>

## FTG_Editor::OnNodeTitleCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 249 · prototype

```
void FTG_Editor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0820.md#sym-819939)

Комментарий исходника

```
Called when the title of a node is changed
```

<a id="sym-820072"></a>

## FTG_Editor::OnSelectedBlobChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 252 · prototype

```
void FTG_Editor::OnSelectedBlobChanged(BlobPtr Blob)
```

[Разбор связанной реализации](symbols-0820.md#sym-819940)

Комментарий исходника

```
Called when blob gets updated for the Texture Selection Preview
```

<a id="sym-820073"></a>

## FTG_Editor::SpawnTab_GraphEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 255 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_GraphEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819908)

<a id="sym-820074"></a>

## FTG_Editor::SpawnTab_Viewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 256 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819910)

<a id="sym-820075"></a>

## FTG_Editor::SpawnTab_TG_Properties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 257 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_TG_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819912)

<a id="sym-820076"></a>

## FTG_Editor::SpawnTab_Palette

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 258 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Palette(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819913)

<a id="sym-820077"></a>

## FTG_Editor::SpawnTab_Find

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 259 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Find(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819914)

<a id="sym-820078"></a>

## FTG_Editor::SpawnTab_PreviewSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 260 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819921)

<a id="sym-820079"></a>

## FTG_Editor::SpawnTab_ParameterDefaults

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 261 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_ParameterDefaults(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819916)

<a id="sym-820080"></a>

## FTG_Editor::SpawnTab_NodePreview

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 262 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_NodePreview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819917)

<a id="sym-820081"></a>

## FTG_Editor::SpawnTab_Output

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 263 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Output(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819918)

<a id="sym-820082"></a>

## FTG_Editor::SpawnTab_PreviewSceneSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 264 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819915)

<a id="sym-820083"></a>

## FTG_Editor::SpawnTab_Errors

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 265 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Errors(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819922)

<a id="sym-820084"></a>

## FTG_Editor::SpawnTab_TextureDetails

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 266 · prototype

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_TextureDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0820.md#sym-819923)

<a id="sym-820085"></a>

## FTG_Editor::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 268 · prototype

```
void FTG_Editor::ExportAsUAsset()
```

[Разбор связанной реализации](symbols-0820.md#sym-819919)

<a id="sym-820086"></a>

## FTG_Editor::OnExportClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 269 · prototype

```
FReply FTG_Editor::OnExportClick()
```

[Разбор связанной реализации](symbols-0820.md#sym-819920)

<a id="sym-820087"></a>

## FTG_Editor::GetEditorViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 271 · prototype

```
TSharedPtr<class STG_EditorViewport> FTG_Editor::GetEditorViewport() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819924)

<a id="sym-820088"></a>

## FTG_Editor::SetViewportPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 272 · prototype

```
void FTG_Editor::SetViewportPreviewMesh()
```

[Разбор связанной реализации](symbols-0820.md#sym-819909)

<a id="sym-820089"></a>

## FTG_Editor::CanEnableOnRun

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 274 · prototype

```
bool FTG_Editor::CanEnableOnRun()
```

[Разбор связанной реализации](symbols-0820.md#sym-819880)

<a id="sym-820090"></a>

## FTG_Editor::UpdateGenerator

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 276 · prototype

```
void FTG_Editor::UpdateGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-820091"></a>

## FTG_Editor::RunGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 277 · prototype

```
void FTG_Editor::RunGraph(bool Tweaking)
```

[Разбор связанной реализации](symbols-0820.md#sym-819956)

<a id="sym-820092"></a>

## FTG_Editor::JumpToNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 278 · prototype

```
void FTG_Editor::JumpToNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0820.md#sym-819957)

<a id="sym-820093"></a>

## FTG_Editor::OnMessageLogLinkActivated

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 279 · prototype

```
void FTG_Editor::OnMessageLogLinkActivated(const class TSharedRef<IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-0820.md#sym-819958)

<a id="sym-820094"></a>

## FTG_Editor::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 281 · prototype

```
void FTG_Editor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0820.md#sym-819892)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-820095"></a>

## FTG_Editor::PostRedo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 282 · function

```
void FTG_Editor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 282–282

```
282 Вызывает PostUndo(bSuccess)
```

<a id="sym-820096"></a>

## FTG_EditorCommands::FTG_EditorCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_EditorCommands.cpp, строка 11 · function

```
FTG_EditorCommands::FTG_EditorCommands()
```

AST · строки 11–19

```
12 Инициализирует — : TCommands<FTG_EditorCommands>( "TG_Editor", NSLOCTEXT("Contexts", "TG_Editor", "Texture Graph Editor"), NAME_None, FTG_Style::Get().GetStyleSetName())
18 Пустое тело функции.
```

<a id="sym-820097"></a>

## FTG_EditorCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_EditorCommands.cpp, строка 21 · function

```
void FTG_EditorCommands::RegisterCommands()
```

AST · строки 21–36

```
23 Вызывает UI_COMMAND(RunGraph, "Update", "Update the current graph.", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(AutoUpdateGraph, "Auto Update", "Toggles to update graph automatically or not.", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(LogGraph, "Log", "Log the current graph.", EUserInterfaceActionType::Button, FInputChord(EKeys::L, EModifierKey::Alt))
26 Вызывает UI_COMMAND(ExportAsUAsset, "Export", "Export all the output nodes as Texture UAssets", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ConvertInputParameterToConstant, "Convert input to Constant", "Convert input parameter to or from a constant.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ConvertInputParameterFromConstant, "Convert input to Parameter", "Convert input parameter to or from a constant.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(SetCylinderPreview, "Cylinder", "Sets the preview mesh to a cylinder primitive.", EUserInterfaceActionType::ToggleButton, FInputChord())
30 Вызывает UI_COMMAND(SetSpherePreview, "Sphere", "Sets the preview mesh to a sphere primitive.", EUserInterfaceActionType::ToggleButton, FInputChord())
31 Вызывает UI_COMMAND(SetPlanePreview, "Plane", "Sets the preview mesh to a plane primitive.", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND(SetCubePreview, "Cube", "Sets the preview mesh to a cube primitive.", EUserInterfaceActionType::ToggleButton, FInputChord())
33 Вызывает UI_COMMAND(SetPreviewMeshFromSelection, "Mesh", "Sets the preview mesh based on the current content browser selection.", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(TogglePreviewGrid, "Grid", "Toggles the preview pane's grid.", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(TogglePreviewBackground, "Background", "Toggles the preview pane's background.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-820098"></a>

## FTG_EditorCommands::FTG_EditorCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_EditorCommands.h, строка 11 · prototype

```
FTG_EditorCommands::FTG_EditorCommands()
```

[Разбор связанной реализации](symbols-0821.md#sym-820096)

<a id="sym-820099"></a>

## FTG_EditorCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_EditorCommands.h, строка 14 · prototype

```
void FTG_EditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0821.md#sym-820097)

Комментарий исходника

```
~Begin TCommands<> interface
```

<a id="sym-820100"></a>

## FTG_EditorTabs::FTG_EditorTabs

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_EditorTabs.h, строка 26 · prototype

```
FTG_EditorTabs::FTG_EditorTabs()
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-820101"></a>

## FTG_ExporterCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 65 · function

```
void FTG_ExporterCommands::RegisterCommands()
```

AST · строки 65–73

```
67 Вызывает UI_COMMAND(ShowOutputPreview, "Node Preview", "Toggles visibility of the Output Preview", EUserInterfaceActionType::Check, FInputChord())
68 Вызывает UI_COMMAND(Show3DPreview, "3D Preview", "Toggles visibility of the 3D Preview window", EUserInterfaceActionType::Check, FInputChord())
69 Вызывает UI_COMMAND(Show3DPreviewSettings, "3D Preview Settings", "Toggles visibility of the 3D Preview Settings window", EUserInterfaceActionType::Check, FInputChord())
70 Вызывает UI_COMMAND(ShowParameters, "Parameters", "Toggles visibility of the Parameters window", EUserInterfaceActionType::Check, FInputChord())
71 Вызывает UI_COMMAND(ShowExportSettings, "Export Settings", "Toggles visibility of the Export Settings window", EUserInterfaceActionType::Check, FInputChord())
72 Вызывает UI_COMMAND(ShowDetails, "Property Settings", "Toggles visibility of the Property Detail Settings window", EUserInterfaceActionType::Check, FInputChord())
```

<a id="sym-820102"></a>

## FTG_InstanceImpl::FTG_InstanceImpl

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 74 · function

```
FTG_InstanceImpl::FTG_InstanceImpl()
```

AST · строки 74–77

```
74 Инициализирует — : TargetExportSettings(MakeShared<FExportSettings>())
76 Пустое тело функции.
```

<a id="sym-820103"></a>

## FTG_InstanceImpl::~FTG_InstanceImpl

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 79 · function

```
FTG_InstanceImpl::~FTG_InstanceImpl()
```

AST · строки 79–101

```
81 Вызывает Cleanup()
82 Вызывает DetailsView.Reset()
83 Вызывает ExportSettingsView.Reset()
84 Вызывает PreviewSettingsView.Reset()
85 Вызывает PreviewSceneSettingsView.Reset()
86 Вызывает ParametersView.Reset()
89 Если (Parameters && Parameters->IsValidLowLevel())
91   Вызывает Parameters->Parameters.Empty()
92   Записывает в Parameters значение nullptr
94 Если (ExportSettings && ExportSettings->IsValidLowLevel())
96   Вызывает ExportSettings->OutputExpressionsInfos.Empty()
97   Записывает в ExportSettings значение nullptr
99 Вызывает OutputNodesComboBoxWidget.Reset()
```

<a id="sym-820104"></a>

## FTG_InstanceImpl::Cleanup

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 103 · function

```
void FTG_InstanceImpl::Cleanup(bool bFlushMixInvalidations)
```

AST · строки 103–128

```
105 Если (TextureGraphInstance && TextureGraphInstance->IsValidLowLevel())
108   Если (UMixSettings* Settings = TextureGraphInstance->GetSettings())
110     Вызывает Settings->GetViewportSettings().OnViewportMaterialChangedEvent.RemoveAll(this)
111     Вызывает Settings->GetViewportSettings().OnMaterialMappingChangedEvent.RemoveAll(this)
112     Вызывает Settings->OnPreviewMeshChangedEvent.RemoveAll(this)
114   Если (bFlushMixInvalidations)
116     Вызывает TextureGraphInstance->FlushInvalidations()
118   Если (UTG_Graph* Graph = TextureGraphInstance->Graph())
120     Вызывает Graph->OnGraphChangedDelegate.RemoveAll(this)
122   Вызывает TextureGraphInstance->OnRenderDone.Unbind()
123   Записывает в TextureGraphInstance значение nullptr
126 Вызывает OutputNodesList.Empty()
127 Записывает в SelectedNode значение nullptr
```

<a id="sym-820105"></a>

## FTG_InstanceImpl::NotifyPostChange

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 130 · function

```
void FTG_InstanceImpl::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 130–140

```
132 Если (PropertyThatChanged != nullptr && PropertyThatChanged->GetName() == GET_MEMBER_NAME_CHECKED(UTextureGraphInstance, ParentTextureGraph))
135   Вызывает TextureGraphInstance->SetParent(TextureGraphInstance->ParentTextureGraph)
138   Вызывает SetTextureGraphToExport(TextureGraphInstance, false)
```

<a id="sym-820106"></a>

## FTG_InstanceImpl::RegisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 142 · function

```
void FTG_InstanceImpl::RegisterTabSpawners(const TSharedPtr<FTabManager> InTabManager)
```

AST · строки 142–172

```
144 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::ViewportTabId, FOnSpawnTab::CreateRaw(this, &FTG_InstanceImpl::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "3D Preview")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
148 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::ParameterDefaultsTabId, FOnSpawnTab::CreateRaw(this, &FTG_InstanceImpl::SpawnTab_ParameterDefaults)) .SetDisplayName(LOCTEXT("ParametersTab", "Parameters")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
152 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::NodePreviewTabId, FOnSpawnTab::CreateRaw(this, &FTG_InstanceImpl::SpawnTab_NodePreview)) .SetDisplayName(LOCTEXT("NodePreviewTab", "Node Preview")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
156 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::PreviewSettingsTabId, FOnSpawnTab::CreateRaw(this, &FTG_InstanceImpl::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSettingsTab", "3D Preview Settings")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
160 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::PreviewSceneSettingsTabId, FOnSpawnTab::CreateRaw(this, &FTG_InstanceImpl::SpawnTab_PreviewSceneSettings)) .SetDisplayName(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
164 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::OutputTabId, FOnSpawnTab::CreateRaw(this, &FTG_InstanceImpl::SpawnTab_ExportSettings)) .SetDisplayName(LOCTEXT("ExportSettingsTab", "Export Settings")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
168 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::PropertiesTabId, FOnSpawnTab::CreateRaw(this, &FTG_InstanceImpl::SpawnTab_TG_Properties)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-820107"></a>

## FTG_InstanceImpl::UnregisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 174 · function

```
void FTG_InstanceImpl::UnregisterTabSpawners(const TSharedPtr<FTabManager> InTabManager)
```

AST · строки 174–183

```
176 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::ViewportTabId)
177 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::ParameterDefaultsTabId)
178 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::NodePreviewTabId)
179 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::OutputTabId)
180 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::PreviewSettingsTabId)
181 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::PreviewSceneSettingsTabId)
182 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::PropertiesTabId)
```

<a id="sym-820108"></a>

## FTG_InstanceImpl::SetMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 185 · function

```
void FTG_InstanceImpl::SetMesh(class UMeshComponent * InPreviewMesh,class UWorld * InWorld)
```

AST · строки 185–191

```
187 Вызывает TextureGraphInstance->SetEditorMesh(Cast<UStaticMeshComponent>(InPreviewMesh), InWorld).then([this]() { GetEditorViewport()->InitRenderModes(TextureGraphInstance); })
```

<a id="sym-820109"></a>

## FTG_InstanceImpl::SetMesh::__anon80f05b0f0102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 188 · function

```
FTG_InstanceImpl::SetMesh::__anon80f05b0f0102()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this]
189 Вызывает GetEditorViewport()->InitRenderModes(TextureGraphInstance)
```

<a id="sym-820110"></a>

## FTG_InstanceImpl::SetPreviewAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 193 · function

```
bool FTG_InstanceImpl::SetPreviewAsset(UObject * InAsset)
```

AST · строки 193–200

```
195 Если (GetEditorViewport().IsValid())
197   Возвращает GetEditorViewport()->SetPreviewAsset(InAsset)
199 Возвращает false
```

<a id="sym-820111"></a>

## FTG_InstanceImpl::GetEditorViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 201 · function

```
TSharedPtr<STG_EditorViewport> FTG_InstanceImpl::GetEditorViewport() const
```

AST · строки 201–210

```
203 Если (ViewportTabContent.IsValid())
206   Возвращает StaticCastSharedPtr<STG_EditorViewport>(ViewportTabContent->GetFirstViewport())
209 Возвращает nullptr
```

<a id="sym-820112"></a>

## FTG_InstanceImpl::SpawnTab_PreviewSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 211 · function

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 211–226

```
213 Вызывает check(Args.GetTabId() == FTG_EditorTabs::PreviewSettingsTabId)
215 Объявляет — TSharedPtr<SDockTab> PreviewSettingsTab = SNew(SDockTab) [ PreviewSettingsView.ToSharedRef() ];
220 Если (TextureGraphInstance)
222   Вызывает GetPreviewSettingsView()->SetObject(TextureGraphInstance->GetSettings(), true)
225 Возвращает PreviewSettingsTab.ToSharedRef()
```

<a id="sym-820113"></a>

## FTG_InstanceImpl::SpawnTab_PreviewSceneSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 228 · function

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

AST · строки 228–236

```
230 Вызывает check( Args.GetTabId() == FTG_EditorTabs::PreviewSceneSettingsTabId )
231 Возвращает SAssignNew(PreviewSceneSettingsDockTab, SDockTab) .Label( LOCTEXT("TG_EditorPreviewSceneSettings_TabTitle", "Preview Scene Settings") ) [ AdvancedPreviewSettingsWidget.IsValid() ? AdvancedPreviewSettingsWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-820114"></a>

## FTG_InstanceImpl::SpawnTab_TG_Properties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 238 · function

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_TG_Properties(const FSpawnTabArgs & Args)
```

AST · строки 238–252

```
240 Вызывает check(Args.GetTabId() == FTG_EditorTabs::PropertiesTabId)
242 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) [ DetailsView.ToSharedRef() ];
247 Если (TextureGraphInstance)
249   Вызывает DetailsView->SetObject(TextureGraphInstance, true)
251 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-820115"></a>

## FTG_InstanceImpl::SpawnTab_ExportSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 254 · function

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_ExportSettings(const FSpawnTabArgs & Args)
```

AST · строки 254–294

```
256 Вызывает check(Args.GetTabId() == FTG_EditorTabs::OutputTabId)
258 Объявляет — TSharedPtr<SDockTab> SettingsTab = SNew(SDockTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) +SScrollBox::Slot() .VAlign(VAlign_Fill) .FillSize(1.0) [ ExportSettingsView.ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SPrimaryButton) .Text(LOCTEXT("Export", "Export")) .OnClicked_Raw(this, &FTG_InstanceImpl::OnExportClicked, EAppReturnType::Ok) ] ];
288 Если (TextureGraphInstance)
290   Вызывает GetExportSettingsView()->SetObject(ExportSettings, true)
293 Возвращает SettingsTab.ToSharedRef()
```

<a id="sym-820116"></a>

## FTG_InstanceImpl::SpawnTab_Viewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 295 · function

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 295–319

```
297 Вызывает check(Args.GetTabId() == FTG_EditorTabs::ViewportTabId)
299 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab);
302 Объявляет — AssetEditorViewportFactoryFunction MakeViewportFunc = [this](const FAssetEditorViewportConstructionArgs& InArgs) { return SNew(STG_EditorViewport) .InTextureGraph(TextureGraphInstance); };
309 Записывает в ViewportTabContent значение MakeShared<FEditorViewportTabContent>()
310 Вызывает ViewportTabContent->OnViewportTabContentLayoutChanged().AddRaw(this, &FTG_InstanceImpl::OnEditorLayoutChanged)
312 Объявляет — const FString LayoutId = FString("TG_EditorViewport");
313 Вызывает ViewportTabContent->Initialize(MakeViewportFunc, DockableTab, LayoutId)
316 Вызывает SetViewportPreviewMesh()
318 Возвращает DockableTab
```

<a id="sym-820117"></a>

## FTG_InstanceImpl::SpawnTab_Viewport::__anon80f05b0f0202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 303 · function

```
FTG_InstanceImpl::SpawnTab_Viewport::__anon80f05b0f0202(const FAssetEditorViewportConstructionArgs& InArgs)
```

Лямбда AST · строки 303–306

```
302 Захват лямбды — [this]
304 Возвращает SNew(STG_EditorViewport) .InTextureGraph(TextureGraphInstance)
```

<a id="sym-820118"></a>

## FTG_InstanceImpl::BuildSubTools

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 320 · function

```
void FTG_InstanceImpl::BuildSubTools()
```

AST · строки 320–332

```
322 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
324 Объявляет — TArray<FAdvancedPreviewSceneModule::FDetailDelegates> Delegates;
325 Вызывает Delegates.Add({ OnPreviewSceneChangedDelegate })
326 Записывает в AdvancedPreviewSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(GetEditorViewport()->GetPreviewScene(), nullptr, TArray<FAdvancedPreviewSceneModule::FDetailCustomizationInfo>(), TArray<FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo>(), Delegates)
328 Если (PreviewSceneSettingsDockTab.IsValid())
330   Вызывает PreviewSceneSettingsDockTab.Pin()->SetContent(AdvancedPreviewSettingsWidget.ToSharedRef())
```

<a id="sym-820119"></a>

## FTG_InstanceImpl::OnEditorLayoutChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 334 · function

```
void FTG_InstanceImpl::OnEditorLayoutChanged()
```

AST · строки 334–339

```
336 Вызывает BuildSubTools()
338 Вызывает OnPreviewSceneChangedDelegate.Broadcast(GetEditorViewport()->GetPreviewScene())
```

<a id="sym-820120"></a>

## FTG_InstanceImpl::SpawnTab_ParameterDefaults

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 340 · function

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_ParameterDefaults(const FSpawnTabArgs & Args)
```

AST · строки 340–351

```
342 Вызывает check(Args.GetTabId() == FTG_EditorTabs::ParameterDefaultsTabId)
344 Возвращает SNew(SDockTab) [ SNew(SBox) [ ParametersView.ToSharedRef() ] ]
```

<a id="sym-820121"></a>

## FTG_InstanceImpl::SpawnTab_NodePreview

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 354 · function

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_NodePreview(const FSpawnTabArgs & Args)
```

AST · строки 354–396

```
356 Вызывает check(Args.GetTabId() == FTG_EditorTabs::NodePreviewTabId)
358 Объявляет — TSharedRef<STG_NodePreviewWidget> NodePreview = SNew(STG_NodePreviewWidget);
359 Записывает в NodePreviewPtr значение NodePreview
361 Возвращает SNew(SDockTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(OutputNodesComboBoxWidget, SComboBox<TSharedPtr<FName>>) .OptionsSource(&OutputNodesList) .OnGenerateWidget_Raw(this, &FTG_InstanceImpl::GenerateOutputComboItem) .OnSelectionChanged_Raw(this, &FTG_InstanceImpl::OnOutputSelectionChanged) [ SNew(STextBlock) .Text_Lambda([this] () { FText ComboTitleText = FText::FromString(TEXT("No TextureGraph selected, or it has no Outputs")); if (IsValid(SelectedNode)) { ComboTitleText = FText::FromName(SelectedNode->GetExpression()->GetTitleName()); } else if (!OutputNodesList.IsEmpty()) { ComboTitleText = FText::FromName(*OutputNodesList[0]); } return ComboTitleText; }) ] ] + SVerticalBox::Slot() [ NodePreview ] ]
```

<a id="sym-820122"></a>

## FTG_InstanceImpl::SpawnTab_NodePreview::__anon80f05b0f0302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 375 · function

```
FTG_InstanceImpl::SpawnTab_NodePreview::__anon80f05b0f0302()
```

Лямбда AST · строки 375–386

```
374 Захват лямбды — [this]
376 Объявляет — FText ComboTitleText = FText::FromString(TEXT("No TextureGraph selected, or it has no Outputs"));
377 Если (IsValid(SelectedNode))
379   Записывает в ComboTitleText значение FText::FromName(SelectedNode->GetExpression()->GetTitleName())
381 Иначе
381   Если (!OutputNodesList.IsEmpty())
383     Записывает в ComboTitleText значение FText::FromName(*OutputNodesList[0])
385 Возвращает ComboTitleText
```

<a id="sym-820123"></a>

## FTG_InstanceImpl::SetViewportPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 397 · function

```
void FTG_InstanceImpl::SetViewportPreviewMesh()
```

AST · строки 397–409

```
399 Если (TextureGraphInstance)
401   Объявляет — TObjectPtr<UStaticMesh> PreviewMesh = TextureGraphInstance->GetSettings()->GetPreviewMesh();
403   Если (!PreviewMesh || !SetPreviewAsset(PreviewMesh))
406     Вызывает GetEditorViewport()->InitPreviewMesh()
```

<a id="sym-820124"></a>

## FTG_InstanceImpl::UpdatePreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 411 · function

```
void FTG_InstanceImpl::UpdatePreviewMesh()
```

AST · строки 411–419

```
413 Если (GetEditorViewport())
415   Вызывает GetEditorViewport()->SetTextureGraph(TextureGraphInstance)
417   Вызывает SetViewportPreviewMesh()
```

<a id="sym-820125"></a>

## FTG_InstanceImpl::CleanupSlateReferences

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 421 · function

```
void FTG_InstanceImpl::CleanupSlateReferences()
```

AST · строки 421–425

```
423 Вызывает ViewportTabContent.Reset()
424 Вызывает AdvancedPreviewSettingsWidget.Reset()
```

<a id="sym-820126"></a>

## FTG_InstanceImpl::GenerateOutputComboItem

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 428 · function

```
TSharedRef<SWidget> FTG_InstanceImpl::GenerateOutputComboItem(TSharedPtr<FName> InItem)
```

AST · строки 428–431

```
430 Возвращает SNew(STextBlock).Text(FText::FromName(*InItem))
```

<a id="sym-820127"></a>

## FTG_InstanceImpl::OnOutputSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 434 · function

```
void FTG_InstanceImpl::OnOutputSelectionChanged(TSharedPtr<FName> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 434–464

```
436 Если (SelectedItem.IsValid())
438   Объявляет — FName SelectedNodeName = *SelectedItem;
439   Объявляет — FTG_Id SelectedNodeId = FTG_Id::INVALID;
441   Вызывает TextureGraphInstance->Graph()->ForEachNodes([this, &SelectedNodeId, SelectedNodeName](const UTG_Node* Node, uint32 Index) { if (Node && Node->GetExpression()->IsA(UTG_Expression_Output::StaticClass())) { // choose a default node if (!SelectedNodeId.IsValid()) SelectedNodeId = Node->GetId(); // check if this is our selected node if (Node->GetExpression()->GetTitleName() == SelectedNodeName) { SelectedNodeId = Node->GetId(); } } })
457   Записывает в SelectedNode значение TextureGraphInstance->Graph()->GetNode(SelectedNodeId)
458   Если (NodePreviewPtr.IsValid())
460     Вызывает NodePreviewPtr.Pin()->SelectionChanged(SelectedNode)
```

<a id="sym-820128"></a>

## FTG_InstanceImpl::OnOutputSelectionChanged::__anon80f05b0f0402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 442 · function

```
FTG_InstanceImpl::OnOutputSelectionChanged::__anon80f05b0f0402(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 442–455

```
441 Захват лямбды — [this, &SelectedNodeId, SelectedNodeName]
443 Если (Node && Node->GetExpression()->IsA(UTG_Expression_Output::StaticClass()))
446   Если (!SelectedNodeId.IsValid())
447     Записывает в SelectedNodeId значение Node->GetId()
450   Если (Node->GetExpression()->GetTitleName() == SelectedNodeName)
452     Записывает в SelectedNodeId значение Node->GetId()
```

<a id="sym-820129"></a>

## FTG_InstanceImpl::OnExportClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 466 · function

```
FReply FTG_InstanceImpl::OnExportClicked(EAppReturnType::Type ButtonID)
```

AST · строки 466–473

```
468 Если (TextureGraphInstance)
470   Вызывает FTG_HelperFunctions::ExportAsync(TextureGraphInstance, "", "", *TargetExportSettings, false)
472 Возвращает FReply::Handled()
```

<a id="sym-820130"></a>

## FTG_InstanceImpl::SetTextureGraphToExport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 475 · function

```
void FTG_InstanceImpl::SetTextureGraphToExport(UTextureGraphInstance * InTextureGraph,bool bClearPreviousMixInvalidations)
```

AST · строки 475–530

```
477 Если (!InTextureGraph)
479   Завершает вызов без значения
482 Вызывает Cleanup(bClearPreviousMixInvalidations)
484 Записывает в TextureGraphInstance значение InTextureGraph
487 Вызывает TextureGraphInstance->OnRenderDone.BindRaw(this, &FTG_InstanceImpl::OnRenderingDone)
489 Вызывает DetailsView->SetObject(TextureGraphInstance, true)
491 Вызывает UpdateParametersUI()
493 Вызывает UpdateExportSettingsUI()
496 Вызывает OutputNodesList.Empty()
497 Если (UTG_Graph* Graph = TextureGraphInstance->Graph())
499   Вызывает Graph->ForEachNodes( [&](const UTG_Node* node, uint32 index) { if(UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(node->GetExpression())) { OutputNodesList.Add(MakeShared<FName>(OutputExpression->GetTitleName())); } })
508   Вызывает Graph->OnGraphChangedDelegate.AddRaw(this, &FTG_InstanceImpl::OnGraphChanged)
510 Если (OutputNodesComboBoxWidget.IsValid())
512   Если (!OutputNodesList.IsEmpty())
514     Вызывает OutputNodesComboBoxWidget->SetSelectedItem(OutputNodesList[0])
516   Вызывает OutputNodesComboBoxWidget->RefreshOptions()
519 Объявляет — FViewportSettings& ViewportSettings = TextureGraphInstance->GetSettings()->GetViewportSettings();
521 Вызывает ViewportSettings.OnViewportMaterialChangedEvent.AddRaw(this, &FTG_InstanceImpl::OnViewportMaterialChanged)
522 Вызывает ViewportSettings.OnMaterialMappingChangedEvent.AddRaw(this, &FTG_InstanceImpl::OnMaterialMappingChanged)
523 Вызывает TextureGraphInstance->GetSettings()->OnPreviewMeshChangedEvent.AddRaw(this, &FTG_InstanceImpl::SetViewportPreviewMesh)
525 Вызывает GetPreviewSettingsView()->SetObject(TextureGraphInstance->GetSettings(), true)
527 Вызывает UpdatePreviewMesh()
528 Вызывает TextureGraphEngine::RegisterErrorReporter(TextureGraphInstance, std::make_shared<FTextureGraphErrorReporter>())
```

<a id="sym-820131"></a>

## FTG_InstanceImpl::SetTextureGraphToExport::__anon80f05b0f0502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 501 · function

```
FTG_InstanceImpl::SetTextureGraphToExport::__anon80f05b0f0502(const UTG_Node* node, uint32 index)
```

Лямбда AST · строки 501–506

```
500 Захват лямбды — [&]
502 Если (UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(node->GetExpression()))
504   Вызывает OutputNodesList.Add(MakeShared<FName>(OutputExpression->GetTitleName()))
```

<a id="sym-820132"></a>

## FTG_InstanceImpl::OnGraphChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 531 · function

```
void FTG_InstanceImpl::OnGraphChanged(UTG_Graph * InGraph,UTG_Node * InNode,bool Tweaking)
```

AST · строки 531–542

```
533 Если (TextureGraphInstance)
535   Вызывает TextureGraphInstance->TriggerUpdate(Tweaking)
536   Если (InNode && InNode->IsA<UTG_Expression_Output>())
538     Вызывает TextureGraphInstance->UpdateGlobalTGSettings()
540   Вызывает RefreshViewport()
```

<a id="sym-820133"></a>

## FTG_InstanceImpl::GetDefaultLayout

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 544 · function

```
TSharedRef<FTabManager::FLayout> FTG_InstanceImpl::GetDefaultLayout()
```

AST · строки 544–588

```
546 Возвращает FTabManager::NewLayout("Standalone_TextureGraphExporter_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->AddTab(FTG_EditorTabs::ParameterDefaultsTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(FTG_EditorTabs::PropertiesTabId, ETabState::OpenedTab) ->AddTab(FTG_EditorTabs::OutputTabId, ETabState::OpenedTab) ->SetForegroundTab(FTG_EditorTabs::OutputTabId) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(FTG_EditorTabs::NodePreviewTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(FTG_EditorTabs::ViewportTabId, ETabState::OpenedTab) ->AddTab(FTG_EditorTabs::PreviewSettingsTabId, ETabState::OpenedTab) ->SetForegroundTab(FTG_EditorTabs::ViewportTabId) ) ) ) )
```

<a id="sym-820134"></a>

## FTG_InstanceImpl::Initialize

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 590 · function

```
void FTG_InstanceImpl::Initialize()
```

AST · строки 590–619

```
592 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
593 Объявляет — FDetailsViewArgs ParameterViewArgs;
594 Записывает в ParameterViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
595 Записывает в ParameterViewArgs.bHideSelectionTip значение true
596 Записывает в ParameterViewArgs.ColumnWidth значение 0.70f
597 Записывает в ParametersView значение PropertyEditorModule.CreateDetailView(ParameterViewArgs)
600 Объявляет — FDetailsViewArgs ExportSettingsViewArgs;
601 Записывает в ExportSettingsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
602 Записывает в ExportSettingsViewArgs.bHideSelectionTip значение true
603 Записывает в ExportSettingsView значение PropertyEditorModule.CreateDetailView(ExportSettingsViewArgs)
606 Объявляет — FDetailsViewArgs SettingsViewArgs;
607 Записывает в SettingsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
608 Записывает в SettingsViewArgs.bHideSelectionTip значение true
609 Записывает в PreviewSettingsView значение PropertyEditorModule.CreateDetailView(SettingsViewArgs)
611 Объявляет — FDetailsViewArgs DetailsViewArgs;
612 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
613 Записывает в DetailsViewArgs.bShowObjectLabel значение false
614 Записывает в DetailsViewArgs.bHideSelectionTip значение true
615 Записывает в DetailsViewArgs.NotifyHook значение this
616 Записывает в DetailsViewArgs.ColumnWidth значение 0.70f
617 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-820135"></a>

## FTG_InstanceImpl::OnRenderingDone

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 621 · function

```
void FTG_InstanceImpl::OnRenderingDone(UMixInterface * TextureGraph,const FInvalidationDetails * Details)
```

AST · строки 621–629

```
623 Если (TextureGraph != nullptr && TextureGraph == TextureGraphInstance && NodePreviewPtr.IsValid())
626   Вызывает NodePreviewPtr.Pin()->Update()
627   Вызывает GetEditorViewport()->UpdateRenderMode()
```

<a id="sym-820136"></a>

## FTG_InstanceImpl::OnViewportMaterialChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 630 · function

```
void FTG_InstanceImpl::OnViewportMaterialChanged()
```

AST · строки 630–653

```
632 Объявляет — const UTG_Node* FirstTargetNode = nullptr;
633 Вызывает TextureGraphInstance->Graph()->ForEachNodes([&](const UTG_Node* node, uint32 index) { if (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(node->GetExpression())) { if (!FirstTargetNode) { FirstTargetNode = node; } } })
644 Объявляет — FViewportSettings& ViewportSettings = TextureGraphInstance->GetSettings()->GetViewportSettings();
646 Если (FirstTargetNode && ViewportSettings.MaterialMappingInfos.Num() > 0)
648   Вызывает ViewportSettings.SetDefaultTarget(FirstTargetNode->GetNodeName())
651 Вызывает GetEditorViewport()->GenerateRendermodeToolbar()
652 Вызывает GetEditorViewport()->InitRenderModes(TextureGraphInstance)
```

<a id="sym-820137"></a>

## FTG_InstanceImpl::OnViewportMaterialChanged::__anon80f05b0f0602

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 634 · function

```
FTG_InstanceImpl::OnViewportMaterialChanged::__anon80f05b0f0602(const UTG_Node* node, uint32 index)
```

Лямбда AST · строки 634–642

```
633 Захват лямбды — [&]
635 Если (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(node->GetExpression()))
637   Если (!FirstTargetNode)
639     Записывает в FirstTargetNode значение node
```

<a id="sym-820138"></a>

## FTG_InstanceImpl::OnMaterialMappingChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 655 · function

```
void FTG_InstanceImpl::OnMaterialMappingChanged()
```

AST · строки 655–658

```
657 Вызывает GetEditorViewport()->UpdateRenderMode()
```

<a id="sym-820139"></a>

## FTG_InstanceImpl::UpdateExportSettingsUI

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 660 · function

```
void FTG_InstanceImpl::UpdateExportSettingsUI()
```

AST · строки 660–676

```
663 Записывает в ExportSettings значение NewObject<UTG_ExportSettings>(TextureGraphInstance)
665 Если (UTG_Graph* Graph = TextureGraphInstance->Graph())
667   Вызывает Graph->ForEachNodes([&](const UTG_Node* node, uint32 index) { if (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(node->GetExpression())) { ExportSettings->OutputExpressionsInfos.Add(FOutputExpressionInfo{OutputExpression->GetTitleName(), node->GetId()}); } })
675 Вызывает GetExportSettingsView()->SetObject(ExportSettings)
```

<a id="sym-820140"></a>

## FTG_InstanceImpl::UpdateExportSettingsUI::__anon80f05b0f0702

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 668 · function

```
FTG_InstanceImpl::UpdateExportSettingsUI::__anon80f05b0f0702(const UTG_Node* node, uint32 index)
```

Лямбда AST · строки 668–673

```
667 Захват лямбды — [&]
669 Если (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(node->GetExpression()))
671   Вызывает ExportSettings->OutputExpressionsInfos.Add(FOutputExpressionInfo{OutputExpression->GetTitleName(), node->GetId()})
```

<a id="sym-820141"></a>

## FTG_InstanceImpl::UpdateParametersUI

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 677 · function

```
void FTG_InstanceImpl::UpdateParametersUI()
```

AST · строки 677–700

```
680 Записывает в Parameters значение NewObject<UTG_Parameters>()
682 Если (UTG_Graph* Graph = TextureGraphInstance->Graph())
684   Объявляет — FTG_Ids Ids = Graph->GetParamIds();
686   Перебор — for (const FTG_Id& id : Ids)
688     Объявляет — UTG_Pin* Pin = Graph->GetPin(id);
690     Если (Pin && (Pin->IsInput() || Pin->IsSetting()))
692       Объявляет — FTG_ParameterInfo Info{ id, Pin->GetAliasName() };
693       Вызывает Parameters->Parameters.Add(Info)
696   Записывает в Parameters->TextureGraph значение Graph
699 Вызывает GetParametersView()->SetObject(Parameters)
```

<a id="sym-820142"></a>

## FTG_InstanceImpl::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 701 · function

```
void FTG_InstanceImpl::Tick(float DeltaTime)
```

Передаёт управление RefreshViewport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 701–704

```
703 Вызывает RefreshViewport()
```

<a id="sym-820143"></a>

## FTG_InstanceImpl::GetStatId

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 706 · function

```
TStatId FTG_InstanceImpl::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает TStatId()
```

<a id="sym-820144"></a>

## FTG_InstanceImpl::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 711 · function

```
void FTG_InstanceImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 711–716

```
713 Вызывает Collector.AddReferencedObject(Parameters)
714 Вызывает Collector.AddReferencedObject(TextureGraphInstance)
715 Вызывает Collector.AddReferencedObject(ExportSettings)
```

<a id="sym-820145"></a>

## FTG_InstanceImpl::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 718 · function

```
void FTG_InstanceImpl::RefreshViewport()
```

AST · строки 718–724

```
720 Если (GetEditorViewport().IsValid())
722   Вызывает GetEditorViewport()->RefreshViewport()
```

<a id="sym-820146"></a>

## FTG_ExporterUtility::FTG_ExporterUtility

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 727 · function

```
FTG_ExporterUtility::FTG_ExporterUtility()
```

AST · строки 727–742

```
728 Инициализирует — : Impl(MakeUnique<FTG_InstanceImpl>())
730 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
732 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FTG_EditorTabs::TextureExporterTabId, FOnSpawnTab::CreateRaw(this, &FTG_ExporterUtility::CreateTGExporterTab)) .SetDisplayName(NSLOCTEXT("TextureGraphExporter", "TabTitle", "Texture Graph Exporter")) .SetTooltipText(NSLOCTEXT("TextureGraphExporter", "TooltipText", "Open the Texture Graph Exporter tab.")) .SetGroup(MenuStructure.GetDeveloperToolsMiscCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Texture2D"))
738 Если (FSlateApplication::IsInitialized())
740   Вызывает FSlateApplication::Get().OnPreShutdown().AddRaw(this, &FTG_ExporterUtility::Cleanup)
```

<a id="sym-820147"></a>

## FTG_ExporterUtility::Cleanup

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 744 · function

```
void FTG_ExporterUtility::Cleanup()
```

AST · строки 744–758

```
746 Если (FSlateApplication::IsInitialized())
748   Если (TGExporterTabManager.IsValid())
750     Вызывает Impl->CleanupSlateReferences()
751     Вызывает Impl->UnregisterTabSpawners(TGExporterTabManager)
753   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FTG_EditorTabs::TextureExporterTabId)
755   Вызывает FSlateApplication::Get().OnPreShutdown().RemoveAll(this)
```

<a id="sym-820148"></a>

## FTG_ExporterUtility::~FTG_ExporterUtility

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 760 · function

```
FTG_ExporterUtility::~FTG_ExporterUtility()
```

AST · строки 760–762

```
761 Пустое тело функции.
```

<a id="sym-820149"></a>

## FTG_ExporterUtility::CreateTGExporterTab

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 764 · function

```
TSharedRef<SDockTab> FTG_ExporterUtility::CreateTGExporterTab(const FSpawnTabArgs & Args)
```

AST · строки 764–997

```
766 Объявляет — const TSharedRef<SDockTab> NomadTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(NSLOCTEXT("TextureGraphExporter", "TabTitle", "Texture Graph Exporter"));
770 Записывает в TGExporterTabManager значение FGlobalTabmanager::Get()->NewTabManager(NomadTab)
772 Вызывает TGExporterTabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
785 Объявляет — TWeakPtr<FTabManager> TGExporterTabManagerWeak = TGExporterTabManager;
789 Вызывает NomadTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda( [this](TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> TabManager) { TSharedPtr<FTabManager> OwningTabManager = TabManager.Pin(); if (OwningTabManager.IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout()); OwningTabManager->CloseAllAreas(); } Impl->Cleanup(); } , TGExporterTabManagerWeak ))
802 Вызывает Impl->RegisterTabSpawners(TGExporterTabManager)
803 Вызывает Impl->Initialize()
805 Записывает в TGExporterLayout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Impl->GetDefaultLayout())
806 Объявляет — TSharedRef<SWidget> TabContents = TGExporterTabManager->RestoreFrom(TGExporterLayout.ToSharedRef(), TSharedPtr<SWindow>()).ToSharedRef();
809 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShareable(new FUICommandList());
811 Объявляет — TWeakPtr<FTabManager> TGExportManagerWeak = TGExporterTabManager;
813 Объявляет — const auto ToggleTabVisibility = [](TWeakPtr<FTabManager> InTGExportManagerWeak, FName InTabName) { TSharedPtr<FTabManager> InTGExportManager = InTGExportManagerWeak.Pin(); if (InTGExportManager.IsValid()) { TSharedPtr<SDockTab> ExistingTab = InTGExportManager->FindExistingLiveTab(InTabName); if (ExistingTab.IsValid()) { ExistingTab->RequestCloseTab(); } else { InTGExportManager->TryInvokeTab(InTabName); } } };
830 Объявляет — const auto IsTabVisible = [](TWeakPtr<FTabManager> InTGExportManagerWeak, FName InTabName) { TSharedPtr<FTabManager> InTGExportManager = InTGExportManagerWeak.Pin(); if (InTGExportManager.IsValid()) { return InTGExportManager->FindExistingLiveTab(InTabName).IsValid(); } return false; };
840 Объявляет — auto CurrentViewportTab = TGExporterTabManager->FindExistingLiveTab(FTG_EditorTabs::ViewportTabId);
841 Объявляет — bool bViewportIsOff = CurrentViewportTab == nullptr;
844 Если (bViewportIsOff)
846   Записывает в CurrentViewportTab значение TGExporterTabManager->TryInvokeTab(FTG_EditorTabs::ViewportTabId)
849 Вызывает Impl->SetViewportPreviewMesh()
851 Вызывает CommandList->MapAction( FTG_ExporterCommands::Get().Show3DPreview, FExecuteAction::CreateStatic( ToggleTabVisibility, TGExportManagerWeak, FTG_EditorTabs::ViewportTabId ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, TGExportManagerWeak, FTG_EditorTabs::ViewportTabId ) )
868 Вызывает CommandList->MapAction( FTG_ExporterCommands::Get().Show3DPreviewSettings, FExecuteAction::CreateStatic( ToggleTabVisibility, TGExportManagerWeak, FTG_EditorTabs::PreviewSettingsTabId ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, TGExportManagerWeak, FTG_EditorTabs::PreviewSettingsTabId ) )
885 Вызывает CommandList->MapAction( FTG_ExporterCommands::Get().ShowParameters, FExecuteAction::CreateStatic( ToggleTabVisibility, TGExportManagerWeak, FTG_EditorTabs::ParameterDefaultsTabId ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, TGExportManagerWeak, FTG_EditorTabs::ParameterDefaultsTabId ) )
902 Вызывает CommandList->MapAction( FTG_ExporterCommands::Get().ShowOutputPreview, FExecuteAction::CreateStatic( ToggleTabVisibility, TGExportManagerWeak, FTG_EditorTabs::NodePreviewTabId ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, TGExportManagerWeak, FTG_EditorTabs::NodePreviewTabId ) )
919 Вызывает CommandList->MapAction( FTG_ExporterCommands::Get().ShowExportSettings, FExecuteAction::CreateStatic( ToggleTabVisibility, TGExportManagerWeak, FTG_EditorTabs::OutputTabId ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, TGExportManagerWeak, FTG_EditorTabs::OutputTabId ) )
936 Вызывает CommandList->MapAction( FTG_ExporterCommands::Get().ShowDetails, FExecuteAction::CreateStatic( ToggleTabVisibility, TGExportManagerWeak, FTG_EditorTabs::PropertiesTabId ), FCanExecuteAction::CreateStatic( []() { return true; } ), FIsActionChecked::CreateStatic( IsTabVisible, TGExportManagerWeak, FTG_EditorTabs::PropertiesTabId ) )
953 Объявляет — FMenuBarBuilder MenuBarBuilder(CommandList);
954 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateLambda([](FMenuBuilder& Builder) { Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowOutputPreview); Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowParameters); Builder.AddMenuEntry(FTG_ExporterCommands::Get().Show3DPreviewSettings); Builder.AddMenuEntry(FTG_ExporterCommands::Get().Show3DPreview); Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowExportSettings); Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowDetails); }) )
968 Объявляет — TSharedRef<SWidget> MenuBarWidget = MenuBarBuilder.MakeWidget();
971 Вызывает NomadTab->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MenuBarWidget ] +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(FMargin(0.f, 2.f)) [ TabContents ] ] )
991 Вызывает TGExporterTabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuBarWidget)
993 Записывает в TextureGraphInstance значение NewObject<UTextureGraphInstance>()
994 Вызывает TextureGraphInstance->Construct(FString())
995 Вызывает Impl->SetTextureGraphToExport(TextureGraphInstance, true)
996 Возвращает NomadTab
```

<a id="sym-820150"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0802

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 775 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0802(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 775–780

```
774 Захват лямбды — []
776 Если (InLayout->GetPrimaryArea().Pin().IsValid())
778   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-820151"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0902

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 791 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0902(TSharedRef<SDockTab> Self, TWeakPtr<FTabManager> TabManager)
```

Лямбда AST · строки 791–799

```
790 Захват лямбды — [this]
792 Объявляет — TSharedPtr<FTabManager> OwningTabManager = TabManager.Pin();
793 Если (OwningTabManager.IsValid())
795   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, OwningTabManager->PersistLayout())
796   Вызывает OwningTabManager->CloseAllAreas()
798 Вызывает Impl->Cleanup()
```

<a id="sym-820152"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0a02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 814 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0a02(TWeakPtr<FTabManager> InTGExportManagerWeak, FName InTabName)
```

Лямбда AST · строки 814–828

```
813 Захват лямбды — []
815 Объявляет — TSharedPtr<FTabManager> InTGExportManager = InTGExportManagerWeak.Pin();
816 Если (InTGExportManager.IsValid())
818   Объявляет — TSharedPtr<SDockTab> ExistingTab = InTGExportManager->FindExistingLiveTab(InTabName);
819   Если (ExistingTab.IsValid())
821     Вызывает ExistingTab->RequestCloseTab()
823   Иначе
825     Вызывает InTGExportManager->TryInvokeTab(InTabName)
```

<a id="sym-820153"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0b02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 831 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0b02(TWeakPtr<FTabManager> InTGExportManagerWeak, FName InTabName)
```

Лямбда AST · строки 831–838

```
830 Захват лямбды — []
832 Объявляет — TSharedPtr<FTabManager> InTGExportManager = InTGExportManagerWeak.Pin();
833 Если (InTGExportManager.IsValid())
835   Возвращает InTGExportManager->FindExistingLiveTab(InTabName).IsValid()
837 Возвращает false
```

<a id="sym-820154"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0c02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 859 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0c02()
```

Лямбда AST · строки 859–859

```
859 Захват лямбды — []
859 Возвращает true
```

<a id="sym-820155"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0d02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 876 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0d02()
```

Лямбда AST · строки 876–876

```
876 Захват лямбды — []
876 Возвращает true
```

<a id="sym-820156"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0e02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 893 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0e02()
```

Лямбда AST · строки 893–893

```
893 Захват лямбды — []
893 Возвращает true
```

<a id="sym-820157"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0f02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 910 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f0f02()
```

Лямбда AST · строки 910–910

```
910 Захват лямбды — []
910 Возвращает true
```

<a id="sym-820158"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f1002

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 927 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f1002()
```

Лямбда AST · строки 927–927

```
927 Захват лямбды — []
927 Возвращает true
```

<a id="sym-820159"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f1102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 944 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f1102()
```

Лямбда AST · строки 944–944

```
944 Захват лямбды — []
944 Возвращает true
```

<a id="sym-820160"></a>

## FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f1202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 957 · function

```
FTG_ExporterUtility::CreateTGExporterTab::__anon80f05b0f1202(FMenuBuilder& Builder)
```

Лямбда AST · строки 957–964

```
957 Захват лямбды — []
958 Вызывает Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowOutputPreview)
959 Вызывает Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowParameters)
960 Вызывает Builder.AddMenuEntry(FTG_ExporterCommands::Get().Show3DPreviewSettings)
961 Вызывает Builder.AddMenuEntry(FTG_ExporterCommands::Get().Show3DPreview)
962 Вызывает Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowExportSettings)
963 Вызывает Builder.AddMenuEntry(FTG_ExporterCommands::Get().ShowDetails)
```

<a id="sym-820161"></a>

## FTG_ExporterUtility::SetTextureGraphToExport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Exporter.cpp, строка 999 · function

```
void FTG_ExporterUtility::SetTextureGraphToExport(UTextureGraphBase * InTextureGraph)
```

AST · строки 999–1020

```
1002 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTG_EditorTabs::TextureExporterTabId)
1004 Если (InTextureGraph->IsA<UTextureGraph>())
1006   Записывает в TextureGraphInstance значение NewObject<UTextureGraphInstance>()
1007   Вызывает TextureGraphInstance->Construct(FString())
1008   Вызывает TextureGraphInstance->SetParent(Cast<UTextureGraph>(InTextureGraph))
1010 Иначе
1010   Если (InTextureGraph->IsA<UTextureGraphInstance>())
1012     Записывает в TextureGraphInstance значение DuplicateObject(Cast<UTextureGraphInstance>(InTextureGraph), GetTransientPackage())
1013     Если (!InTextureGraph->Graph())
1015       Вызывает TextureGraphInstance->Construct(FString())
1017     Вызывает TextureGraphInstance->Initialize()
1019 Вызывает Impl->SetTextureGraphToExport(TextureGraphInstance, true)
```

<a id="sym-820162"></a>

## UTG_Factory::UTG_Factory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Factory.cpp, строка 9 · function

```
UTG_Factory::UTG_Factory()
```

AST · строки 9–14

```
11 Записывает в SupportedClass значение UTextureGraph::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-820163"></a>

## UTG_Factory::FactoryCreateNew

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Factory.cpp, строка 16 · function

```
UObject * UTG_Factory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–25

```
18 Объявляет — UTextureGraph* TextureGraph = NewObject<UTextureGraph>(InParent, Class, Name, Flags, Context);
20 Вызывает check(TextureGraph)
22 Вызывает TextureGraph->Construct(Name.GetPlainNameString())
24 Возвращает TextureGraph
```

<a id="sym-820164"></a>

## UTG_Factory::UTG_Factory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Factory.h, строка 13 · prototype

```
UTG_Factory::UTG_Factory()
```

[Разбор связанной реализации](symbols-0821.md#sym-820162)

<a id="sym-820165"></a>

## UTG_Factory::FactoryCreateNew

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Factory.h, строка 14 · prototype

```
UObject * UTG_Factory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0821.md#sym-820163)

<a id="sym-820166"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureGraphInstanceEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-820167"></a>

## FTG_InstanceEditor::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 28 · function

```
void FTG_InstanceEditor::RefreshViewport()
```

AST · строки 28–34

```
30 Если (InstanceImpl)
32   Вызывает InstanceImpl->RefreshViewport()
```

<a id="sym-820168"></a>

## FTG_InstanceEditor::RefreshTool

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 36 · function

```
void FTG_InstanceEditor::RefreshTool()
```

Передаёт управление RefreshViewport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает RefreshViewport()
```

<a id="sym-820169"></a>

## FTG_InstanceEditor::SetMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 40 · function

```
void FTG_InstanceEditor::SetMesh(class UMeshComponent * InPreviewMesh,class UWorld * InWorld)
```

AST · строки 40–46

```
41 Пустое тело функции.
```

<a id="sym-820170"></a>

## FTG_InstanceEditor::RegisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 48 · function

```
void FTG_InstanceEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 48–55

```
50 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
51 Если (InstanceImpl)
53   Вызывает InstanceImpl->RegisterTabSpawners(InTabManager)
```

<a id="sym-820171"></a>

## FTG_InstanceEditor::UnregisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 57 · function

```
void FTG_InstanceEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 57–64

```
59 Если (InstanceImpl)
61   Вызывает InstanceImpl->UnregisterTabSpawners(InTabManager)
63 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-820172"></a>

## FTG_InstanceEditor::OnTextureGraphPreSave

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 66 · function

```
void FTG_InstanceEditor::OnTextureGraphPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 66–70

```
68 Если (TextureGraphInstance == Object)
69   Вызывает TextureGraphInstance->TriggerUpdate(false)
```

<a id="sym-820173"></a>

## FTG_InstanceEditor::InitEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 72 · function

```
void FTG_InstanceEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTextureGraphInstance * InTextureGraph)
```

AST · строки 72–101

```
74 Если (!InTextureGraph)
76   Завершает вызов без значения
80 Вызывает InTextureGraph->Initialize()
82 Записывает в InstanceImpl значение MakeUnique<FTG_InstanceImpl>()
83 Вызывает InstanceImpl->Initialize()
85 Записывает в TextureGraphInstance значение InTextureGraph
86 Если (!InTextureGraph->Graph())
88   Вызывает TextureGraphInstance->Construct(FString())
90 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, TG_InstanceEditorAppIdentifier, InstanceImpl->GetDefaultLayout(), /*bCreateDefaultToolbar*/ true, /*bCreateDefaultStandaloneMenu*/ true, TextureGraphInstance)
92 Вызывает InstanceImpl->SetTextureGraphToExport(TextureGraphInstance, true)
```

<a id="sym-820174"></a>

## FTG_InstanceEditor::FTG_InstanceEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 103 · function

```
FTG_InstanceEditor::FTG_InstanceEditor()
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-820175"></a>

## FTG_InstanceEditor::~FTG_InstanceEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 107 · function

```
FTG_InstanceEditor::~FTG_InstanceEditor()
```

AST · строки 107–111

```
109 Вызывает InstanceImpl.Reset()
110 Записывает в TextureGraphInstance значение nullptr
```

<a id="sym-820176"></a>

## FTG_InstanceEditor::GetWorldCentricTabColorScale

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 113 · function

```
FLinearColor FTG_InstanceEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-820177"></a>

## FTG_InstanceEditor::GetToolkitFName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 118 · function

```
FName FTG_InstanceEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TG_InstanceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FName("TG_InstanceEditor")
```

<a id="sym-820178"></a>

## FTG_InstanceEditor::GetBaseToolkitName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 123 · function

```
FText FTG_InstanceEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "TG_ InstanceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает LOCTEXT("AppLabel", "TG_ InstanceEditor")
```

<a id="sym-820179"></a>

## FTG_InstanceEditor::GetWorldCentricTabPrefix

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 128 · function

```
FString FTG_InstanceEditor::GetWorldCentricTabPrefix() const
```

AST · строки 128–131

```
130 Возвращает LOCTEXT("WorldCentricTabPrefix", "TG_ ").ToString()
```

<a id="sym-820180"></a>

## FTG_InstanceEditor::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 133 · function

```
void FTG_InstanceEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами TextureGraphInstance. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Collector.AddReferencedObject(TextureGraphInstance)
```

<a id="sym-820181"></a>

## FTG_InstanceEditor::GetTextureGraphInterface

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 138 · function

```
UMixInterface * FTG_InstanceEditor::GetTextureGraphInterface() const
```

AST · строки 138–141

```
140 Возвращает TextureGraphInstance
```

<a id="sym-820182"></a>

## FTG_InstanceEditor::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 143 · function

```
void FTG_InstanceEditor::Tick(float DeltaTime)
```

Передаёт управление RefreshViewport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает RefreshViewport()
```

<a id="sym-820183"></a>

## FTG_InstanceEditor::GetStatId

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 148 · function

```
TStatId FTG_InstanceEditor::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TStatId()
```

<a id="sym-820184"></a>

## FTG_InstanceEditor::GetOriginalObjectName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 153 · function

```
FText FTG_InstanceEditor::GetOriginalObjectName() const
```

AST · строки 153–156

```
155 Возвращает FText::FromString(GetEditingObjects()[0]->GetName())
```

<a id="sym-820185"></a>

## FTG_InstanceEditor::MakeAssetReferenceFilter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 158 · function

```
TSharedPtr<IAssetReferenceFilter> FTG_InstanceEditor::MakeAssetReferenceFilter() const
```

AST · строки 158–168

```
160 Если (GEditor)
162   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
163   Вызывает AssetReferenceFilterContext.AddReferencingAssets(GetEditingObjects())
164   Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
167 Возвращает {}
```

<a id="sym-820186"></a>

## FTG_InstanceEditor::OnClose

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.cpp, строка 170 · function

```
void FTG_InstanceEditor::OnClose()
```

AST · строки 170–191

```
182 Если (TextureGraphInstance)
187   Вызывает TextureGraphInstance->FlushInvalidations()
190 Записывает в InstanceImpl значение nullptr
```

<a id="sym-820187"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureGraphInstanceEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-820188"></a>

## FTG_InstanceEditor::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 31 · prototype

```
void FTG_InstanceEditor::RefreshViewport()
```

[Разбор связанной реализации](symbols-0821.md#sym-820167)

<a id="sym-820189"></a>

## FTG_InstanceEditor::RefreshTool

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 32 · prototype

```
void FTG_InstanceEditor::RefreshTool()
```

[Разбор связанной реализации](symbols-0821.md#sym-820168)

<a id="sym-820190"></a>

## FTG_InstanceEditor::SetMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 35 · prototype

```
void FTG_InstanceEditor::SetMesh(UMeshComponent * PreviewMesh,UWorld * World)
```

[Разбор связанной реализации](symbols-0821.md#sym-820169)

<a id="sym-820191"></a>

## FTG_InstanceEditor::RegisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 37 · prototype

```
void FTG_InstanceEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0821.md#sym-820170)

<a id="sym-820192"></a>

## FTG_InstanceEditor::UnregisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 38 · prototype

```
void FTG_InstanceEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0821.md#sym-820171)

<a id="sym-820193"></a>

## FTG_InstanceEditor::OnTextureGraphPreSave

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 39 · prototype

```
void FTG_InstanceEditor::OnTextureGraphPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0821.md#sym-820172)

<a id="sym-820194"></a>

## FTG_InstanceEditor::SpawnTab_TG_Properties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 41 · prototype

```
TSharedRef<SDockTab> FTG_InstanceEditor::SpawnTab_TG_Properties(const FSpawnTabArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-820195"></a>

## FTG_InstanceEditor::InitEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 49 · prototype

```
void FTG_InstanceEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTextureGraphInstance * TG_Script)
```

[Разбор связанной реализации](symbols-0821.md#sym-820173)

Комментарий исходника

```
Edits the specified static TSX Asset object

@param	Mode								Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost						When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit						The TSX Asset to edit
```

<a id="sym-820196"></a>

## FTG_InstanceEditor::FTG_InstanceEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 52 · prototype

```
FTG_InstanceEditor::FTG_InstanceEditor()
```

[Разбор связанной реализации](symbols-0821.md#sym-820174)

Комментарий исходника

```
Constructor
```

<a id="sym-820197"></a>

## FTG_InstanceEditor::GetWorldCentricTabColorScale

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 57 · prototype

```
FLinearColor FTG_InstanceEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820176)

Комментарий исходника

```
Inherited via ITG_Editor
```

<a id="sym-820198"></a>

## FTG_InstanceEditor::GetToolkitFName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 58 · prototype

```
FName FTG_InstanceEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820177)

<a id="sym-820199"></a>

## FTG_InstanceEditor::GetBaseToolkitName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 59 · prototype

```
FText FTG_InstanceEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820178)

<a id="sym-820200"></a>

## FTG_InstanceEditor::GetWorldCentricTabPrefix

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 60 · prototype

```
FString FTG_InstanceEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820179)

<a id="sym-820201"></a>

## FTG_InstanceEditor::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 63 · prototype

```
void FTG_InstanceEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0821.md#sym-820180)

Комментарий исходника

```
Inherited via FGCObject
```

<a id="sym-820202"></a>

## FTG_InstanceEditor::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 65 · function

```
FString FTG_InstanceEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTextureScriptEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("FTextureScriptEditor")
```

<a id="sym-820203"></a>

## FTG_InstanceEditor::GetTextureGraphInterface

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 67 · prototype

```
class:UMixInterface * FTG_InstanceEditor::GetTextureGraphInterface() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820181)

<a id="sym-820204"></a>

## FTG_InstanceEditor::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 70 · prototype

```
void FTG_InstanceEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0821.md#sym-820182)

Комментарий исходника

```
Inherited via FTickableGameObject
```

<a id="sym-820205"></a>

## FTG_InstanceEditor::GetTickableTickType

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 72 · function

```
ETickableTickType FTG_InstanceEditor::GetTickableTickType() const
```

AST · строки 72–72

```
72 Возвращает ETickableTickType::Always
```

<a id="sym-820206"></a>

## FTG_InstanceEditor::IsTickableWhenPaused

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 74 · function

```
bool FTG_InstanceEditor::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-820207"></a>

## FTG_InstanceEditor::IsTickableInEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 76 · function

```
bool FTG_InstanceEditor::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-820208"></a>

## FTG_InstanceEditor::GetStatId

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 78 · prototype

```
TStatId FTG_InstanceEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820183)

<a id="sym-820209"></a>

## FTG_InstanceEditor::GetOriginalObjectName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 80 · prototype

```
FText FTG_InstanceEditor::GetOriginalObjectName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820184)

<a id="sym-820210"></a>

## FTG_InstanceEditor::MakeAssetReferenceFilter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 82 · prototype

```
TSharedPtr<IAssetReferenceFilter> FTG_InstanceEditor::MakeAssetReferenceFilter() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820185)

<a id="sym-820211"></a>

## FTG_InstanceEditor::OnClose

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceEditor.h, строка 85 · prototype

```
void FTG_InstanceEditor::OnClose()
```

[Разбор связанной реализации](symbols-0821.md#sym-820186)

Комментарий исходника

```
~Begin FAssetEditorToolkit interface
```

<a id="sym-820212"></a>

## UTG_InstanceFactory::UTG_InstanceFactory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceFactory.cpp, строка 9 · function

```
UTG_InstanceFactory::UTG_InstanceFactory()
```

AST · строки 9–14

```
11 Записывает в SupportedClass значение UTextureGraphInstance::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-820213"></a>

## UTG_InstanceFactory::FactoryCreateNew

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceFactory.cpp, строка 16 · function

```
UObject * UTG_InstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–24

```
18 Объявляет — UTextureGraphInstance* TextureGraphInstance = NewObject<UTextureGraphInstance>(InParent, Class, Name, Flags, Context);
20 Вызывает check(TextureGraphInstance)
21 Вызывает TextureGraphInstance->Construct(Name.GetPlainNameString())
22 Вызывает TextureGraphInstance->SetParent(InitialParent)
23 Возвращает TextureGraphInstance
```

<a id="sym-820214"></a>

## UTG_InstanceFactory::UTG_InstanceFactory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceFactory.h, строка 17 · prototype

```
UTG_InstanceFactory::UTG_InstanceFactory()
```

[Разбор связанной реализации](symbols-0821.md#sym-820212)

<a id="sym-820215"></a>

## UTG_InstanceFactory::FactoryCreateNew

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_InstanceFactory.h, строка 18 · prototype

```
UObject * UTG_InstanceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0821.md#sym-820213)

<a id="sym-820216"></a>

## TG_RenderModeManager::TG_RenderModeManager

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 18 · function

```
TG_RenderModeManager::TG_RenderModeManager()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-820217"></a>

## TG_RenderModeManager::~TG_RenderModeManager

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 22 · function

```
TG_RenderModeManager::~TG_RenderModeManager()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-820218"></a>

## TG_RenderModeManager::ChangeRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 27 · function

```
void TG_RenderModeManager::ChangeRenderMode(FName NewRenderMode,UTextureGraphBase * TextureGraph)
```

AST · строки 27–32

```
29 Записывает в _lastRenderMode значение _currentRenderMode
30 Записывает в _currentRenderMode значение NewRenderMode
31 Вызывает UpdateRenderMode(TextureGraph)
```

<a id="sym-820219"></a>

## TG_RenderModeManager::UpdateRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 34 · function

```
void TG_RenderModeManager::UpdateRenderMode(UTextureGraphBase * TextureGraph)
```

AST · строки 34–69

```
36 Объявляет — UMixSettings* settings = TextureGraph->GetSettings();
37 Объявляет — size_t NumTargets = settings->NumTargets();
38 Объявляет — const FName MaterialName = settings->GetViewportSettings().GetMaterialName();
39 Объявляет — const int32 NumRenderModeMappings = _renderModeMaterials.Num();
41 Если (NumTargets != NumRenderModeMappings)
43   Вызывает InitializeDefaultMaterials(NumTargets, TextureGraph)
46 Цикл — for (size_t ti = 0; ti < NumTargets; ti++)
48   Объявляет — RenderMaterial_BPPtr renderMaterial = GetTargetRenderModeMaterial(ti,_currentRenderMode);
50   Объявляет — const TargetTextureSetPtr& target = settings->Target(ti);
52   Если (MaterialName == _currentRenderMode)
54     Вызывает target->BindTo( std::static_pointer_cast<RenderMaterial_BP>(renderMaterial), settings->GetViewportSettings().MaterialMappingInfos)
56   Иначе
58     Объявляет — const FName Target = settings->GetViewportSettings().GetMaterialMappingInfo(_currentRenderMode);
60     Объявляет — FMaterialMappingInfo MaterialMappingInfo;
61     Записывает в MaterialMappingInfo.MaterialInput значение "Source"
62     Записывает в MaterialMappingInfo.Target значение Target
64     Вызывает target->BindTo( std::static_pointer_cast<RenderMaterial_BP>(renderMaterial), MaterialMappingInfo)
66   Объявляет — UMaterialInterface* umaterial = std::static_pointer_cast<RenderMaterial_BP>(renderMaterial)->Instance();
67   Вызывает target->GetMesh()->SetMaterial(umaterial)
```

<a id="sym-820220"></a>

## TG_RenderModeManager::BindBlobToMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 71 · function

```
void TG_RenderModeManager::BindBlobToMaterial(RenderMaterialPtr renderMaterial,TiledBlobPtr blobToBind,const FName & targetName)
```

AST · строки 71–81

```
73 Объявляет — ResourceBindInfo bindInfo;
74 Записывает в bindInfo.Dev значение Device_FX::Get()
75 Записывает в bindInfo.Target значение targetName.ToString()
76 Вызывает blobToBind->OnFinalise().then([=]() { renderMaterial->Bind(blobToBind, bindInfo); })
```

<a id="sym-820221"></a>

## TG_RenderModeManager::BindBlobToMaterial::__anon7fd27d760102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 77 · function

```
TG_RenderModeManager::BindBlobToMaterial::__anon7fd27d760102()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [=]
78 Вызывает renderMaterial->Bind(blobToBind, bindInfo)
```

<a id="sym-820222"></a>

## TG_RenderModeManager::IsCurrentRenderModelLit

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 83 · function

```
bool TG_RenderModeManager::IsCurrentRenderModelLit(int targetId)
```

AST · строки 83–93

```
85 Объявляет — const RenderMaterial_BPPtr RenderMaterial = GetTargetRenderModeMaterial(targetId, GetCurrentRenderMode());
87 Если (RenderMaterial)
89   Возвращает RenderMaterial->GetMaterial()->GetShadingModels().IsLit()
92 Возвращает false
```

<a id="sym-820223"></a>

## TG_RenderModeManager::InitializeDefaultMaterials

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 96 · function

```
void TG_RenderModeManager::InitializeDefaultMaterials(int totalTargets,UTextureGraphBase * TextureGraph)
```

AST · строки 96–117

```
98 Вызывает _renderModeMaterials.Empty()
100 Объявляет — auto Settings = TextureGraph->GetSettings();
102 Объявляет — const TObjectPtr<UMaterial> ViewportMaterial = Settings->GetViewportSettings().Material;
103 Объявляет — const TArray<FMaterialMappingInfo>& MaterialMappingInfos = Settings->GetViewportSettings().MaterialMappingInfos;
105 Цикл — for (int targetId = 0; targetId < totalTargets; targetId++)
107   Объявляет — TMap<FName, RenderMaterial_BPPtr> TargetMaterialsMap;
108   Вызывает TargetMaterialsMap.Add(ViewportMaterial.GetFName(), TextureGraphEngine::GetMaterialManager()->CreateMaterial_BP(ViewportMaterial.GetName(), ViewportMaterial))
110   Перебор — for(const FMaterialMappingInfo& MaterialMappingInfo : MaterialMappingInfos)
112     Вызывает TargetMaterialsMap.Add(MaterialMappingInfo.MaterialInput, TextureGraphEngine::GetMaterialManager()->CreateMaterial_BP(MaterialMappingInfo.MaterialInput.ToString(), TEXT("Scene/RendermodeSource")))
115   Вызывает _renderModeMaterials.Add(targetId, TargetMaterialsMap)
```

<a id="sym-820224"></a>

## TG_RenderModeManager::GetTargetRenderModeMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 119 · function

```
RenderMaterial_BPPtr TG_RenderModeManager::GetTargetRenderModeMaterial(int targetId,FName RenderMode)
```

AST · строки 119–143

```
121 Если (_renderModeMaterials.Num() > 0)
123   Вызывает check(_renderModeMaterials.Contains(targetId))
125   Объявляет — auto targetMaterials = _renderModeMaterials.Find(targetId);
127   Вызывает check(targetMaterials)
129   Если (targetMaterials != nullptr)
131     Если (targetMaterials->Contains(RenderMode))
133       Объявляет — RenderMaterial_BPPtr renderModeMaterial = (*targetMaterials)[RenderMode];
135       Вызывает check(renderModeMaterial)
137       Возвращает renderModeMaterial
142 Возвращает nullptr
```

<a id="sym-820225"></a>

## TG_RenderModeManager::Clear

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.cpp, строка 145 · function

```
void TG_RenderModeManager::Clear()
```

Передаёт управление _renderModeMaterials.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает _renderModeMaterials.Empty()
```

<a id="sym-820226"></a>

## TG_RenderModeManager::InitializeDefaultMaterials

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 45 · prototype

```
void TG_RenderModeManager::InitializeDefaultMaterials(int totalTargets,UTextureGraphBase * TextureGraph)
```

[Разбор связанной реализации](symbols-0821.md#sym-820223)

<a id="sym-820227"></a>

## TG_RenderModeManager::GetTargetRenderModeMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 46 · prototype

```
RenderMaterial_BPPtr TG_RenderModeManager::GetTargetRenderModeMaterial(int targetId,FName renderMode)
```

[Разбор связанной реализации](symbols-0821.md#sym-820224)

<a id="sym-820228"></a>

## TG_RenderModeManager::BindBlobToMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 47 · prototype

```
void TG_RenderModeManager::BindBlobToMaterial(RenderMaterialPtr renderMaterial,TiledBlobPtr blobToBind,const FName & targetName)
```

[Разбор связанной реализации](symbols-0821.md#sym-820220)

<a id="sym-820229"></a>

## TG_RenderModeManager::UpdateRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 48 · prototype

```
void TG_RenderModeManager::UpdateRenderMode(UTextureGraphBase * TextureGraph)
```

[Разбор связанной реализации](symbols-0821.md#sym-820219)

<a id="sym-820230"></a>

## TG_RenderModeManager::TG_RenderModeManager

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 50 · prototype

```
TG_RenderModeManager::TG_RenderModeManager()
```

[Разбор связанной реализации](symbols-0821.md#sym-820216)

<a id="sym-820231"></a>

## TG_RenderModeManager::~TG_RenderModeManager

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 51 · prototype

```
TG_RenderModeManager::~TG_RenderModeManager()
```

[Разбор связанной реализации](symbols-0821.md#sym-820217)

<a id="sym-820232"></a>

## TG_RenderModeManager::ChangeRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 52 · prototype

```
void TG_RenderModeManager::ChangeRenderMode(FName NewRenderMode,UTextureGraphBase * TextureGraph)
```

[Разбор связанной реализации](symbols-0821.md#sym-820218)

<a id="sym-820233"></a>

## TG_RenderModeManager::Clear

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 53 · prototype

```
void TG_RenderModeManager::Clear()
```

[Разбор связанной реализации](symbols-0821.md#sym-820225)

<a id="sym-820234"></a>

## TG_RenderModeManager::IsCurrentRenderModelLit

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 54 · prototype

```
bool TG_RenderModeManager::IsCurrentRenderModelLit(int targetId=0)
```

[Разбор связанной реализации](symbols-0821.md#sym-820222)

<a id="sym-820235"></a>

## TG_RenderModeManager::GetCurrentRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 59 · function

```
FName TG_RenderModeManager::GetCurrentRenderMode()
```

AST · строки 59–59

```
59 Возвращает _currentRenderMode
```

<a id="sym-820236"></a>

## TG_RenderModeManager::GetLastRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_RenderModeManager.h, строка 60 · function

```
FName TG_RenderModeManager::GetLastRenderMode()
```

AST · строки 60–60

```
60 Возвращает _lastRenderMode
```

<a id="sym-820237"></a>

## FTG_Style::Register

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.cpp, строка 18 · function

```
void FTG_Style::Register()
```

AST · строки 18–21

```
20 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-820238"></a>

## FTG_Style::Unregister

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.cpp, строка 23 · function

```
void FTG_Style::Unregister()
```

AST · строки 23–26

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-820239"></a>

## FTG_Style::GetPaletteIconNames

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.cpp, строка 28 · function

```
TArray<FString> FTG_Style::GetPaletteIconNames()
```

AST · строки 28–53

```
30 Объявляет — FString FolderPath = FPaths::Combine(IPluginManager::Get().FindPlugin("TextureGraph")->GetBaseDir() , TEXT("Content/Style/Palette/") );
31 Объявляет — FString FileExtension = ".svg";
33 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
34 Объявляет — TArray<FString> ImageFileNames;
36 Если (PlatformFile.DirectoryExists(*FolderPath))
38   Объявляет — IFileManager& FileManager = IFileManager::Get();
41   Объявляет — TArray<FString> FileNames;
42   Вызывает FileManager.FindFiles(FileNames, *FolderPath, *FileExtension)
45   Перебор — for (const FString& FileName : FileNames)
47     Объявляет — FString BaseName = FPaths::GetBaseFilename(FileName);
48     Вызывает ImageFileNames.Add(BaseName)
52 Возвращает ImageFileNames
```

<a id="sym-820240"></a>

## FTG_Style::HasKey

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.cpp, строка 55 · function

```
const bool FTG_Style::HasKey(FName StyleName) const
```

AST · строки 55–59

```
57 Объявляет — auto Key = GetStyleKeys().Find(FName(StyleName));
58 Возвращает Key != nullptr
```

<a id="sym-820241"></a>

## FTG_Style::FTG_Style

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.cpp, строка 61 · function

```
FTG_Style::FTG_Style()
```

AST · строки 61–177

```
61 Инициализирует — : FSlateStyleSet("TG_Style")
64 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
65 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
66 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
67 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
68 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
70 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
71 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
75 Объявляет — FSlateFontInfo ChannelButtonFont = FStyleFonts::Get().NormalBold;
76 Записывает в ChannelButtonFont.Size значение 10
77 Вызывает Set("TG_Editor.ChannelButtonFont", ChannelButtonFont)
79 Вызывает Set("TG_Editor.SetCylinderPreview", new IMAGE_BRUSH("Icons/icon_MatEd_Cylinder_40x", Icon40x40))
80 Вызывает Set("TG_Editor.SetCylinderPreview.Small", new IMAGE_BRUSH("Icons/icon_MatEd_Cylinder_40x", Icon20x20))
81 Вызывает Set("TG_Editor.SetSpherePreview", new IMAGE_BRUSH("Icons/icon_MatEd_Sphere_40x", Icon40x40))
82 Вызывает Set("TG_Editor.SetSpherePreview.Small", new IMAGE_BRUSH("Icons/icon_MatEd_Sphere_40x", Icon20x20))
83 Вызывает Set("TG_Editor.SetPlanePreview", new IMAGE_BRUSH("Icons/icon_MatEd_Plane_40x", Icon40x40))
84 Вызывает Set("TG_Editor.SetPlanePreview.Small", new IMAGE_BRUSH("Icons/icon_MatEd_Plane_40x", Icon20x20))
85 Вызывает Set("TG_Editor.SetCubePreview", new IMAGE_BRUSH("Icons/icon_MatEd_Cube_40x", Icon40x40))
86 Вызывает Set("TG_Editor.SetCubePreview.Small", new IMAGE_BRUSH("Icons/icon_MatEd_Cube_40x", Icon20x20))
87 Вызывает Set("TG_Editor.SetPreviewMeshFromSelection", new IMAGE_BRUSH("Icons/icon_MatEd_Mesh_40x", Icon40x40))
88 Вызывает Set("TG_Editor.SetPreviewMeshFromSelection.Small", new IMAGE_BRUSH("Icons/icon_MatEd_Mesh_40x", Icon20x20))
89 Вызывает Set("TG_Editor.TogglePreviewGrid", new IMAGE_BRUSH("Icons/icon_MatEd_Grid_40x", Icon40x40))
90 Вызывает Set("TG_Editor.TogglePreviewGrid.Small", new IMAGE_BRUSH("Icons/icon_MatEd_Grid_40x", Icon20x20))
93 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
94 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin("TextureGraph")->GetBaseDir() / TEXT("Content"))
96 Объявляет — const FVector2D PinSize(20.45f, 15.0f);
97 Вызывает Set(TSEditorStyleConstants::Pin_Generic_Image_C, new IMAGE_BRUSH_SVG("Style/TG_Pin_Generic_C", PinSize))
98 Вызывает Set(TSEditorStyleConstants::Pin_Generic_Image_DC, new IMAGE_BRUSH_SVG("Style/TG_Pin_Generic_DC", FVector2D(15,15)))
99 Вызывает Set(TSEditorStyleConstants::Pin_IN_Image_C, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Image_C", PinSize))
100 Вызывает Set(TSEditorStyleConstants::Pin_IN_Image_DC, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Image_Unplugged", PinSize))
101 Вызывает Set(TSEditorStyleConstants::Pin_IN_Vector_C, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Vector_C", PinSize))
102 Вызывает Set(TSEditorStyleConstants::Pin_IN_Vector_DC, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Vector_Unplugged", PinSize))
103 Вызывает Set(TSEditorStyleConstants::Pin_IN_Scalar_C, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Scalar_C", PinSize))
104 Вызывает Set(TSEditorStyleConstants::Pin_IN_Scalar_DC, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Scalar_Unplugged", PinSize))
107 Вызывает Set(TSEditorStyleConstants::Pin_OUT_Image_C, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Image_C", PinSize))
108 Вызывает Set(TSEditorStyleConstants::Pin_OUT_Image_DC, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Image_Unplugged", PinSize))
109 Вызывает Set(TSEditorStyleConstants::Pin_OUT_Vector_C, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Vector_C", PinSize))
110 Вызывает Set(TSEditorStyleConstants::Pin_OUT_Vector_DC, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Vector_Unplugged", PinSize))
111 Вызывает Set(TSEditorStyleConstants::Pin_OUT_Scalar_C, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Scalar_C", PinSize))
112 Вызывает Set(TSEditorStyleConstants::Pin_OUT_Scalar_DC, new IMAGE_BRUSH_SVG("Style/TG_Pin_IN_Scalar_Unplugged", PinSize))
114 Вызывает Set("TG_Editor.TileIcon", new IMAGE_BRUSH_SVG("Style/TileIcon", Icon20x20))
115 Вызывает Set("TG_Editor.ListIcon", new IMAGE_BRUSH_SVG("Style/ListIcon", Icon20x20))
118 Перебор — for (auto PlatteIconName : GetPaletteIconNames())
120   Объявляет — FString Path = "Style/Palette/" + PlatteIconName;
121   Объявляет — FString PropertyName = "TG_Editor.Palette." + PlatteIconName;
123   Вызывает Set(FName(PropertyName), new IMAGE_BRUSH_SVG(Path, Icon16x16))
126 Объявляет — const FLinearColor NoSpillColor(1, 1, 1, 1.0);
127 Объявляет — const int BodyRadius = 10;
128 Объявляет — const int NodeHeaderRadius = 7;
129 Объявляет — const int PalleteRadius = 4;
130 Объявляет — const int NodeTitleEdiboxRadius = 4;
132 Вызывает Set("TG.Graph.Node.BodyBackground", new FSlateRoundedBoxBrush(NoSpillColor, BodyRadius))
133 Вызывает Set("TG.Graph.Node.BodyBorder", new FSlateRoundedBoxBrush(NoSpillColor, BodyRadius))
134 Вызывает Set("TG.Graph.Node.AssetBackground", new FSlateRoundedBoxBrush(NoSpillColor, BodyRadius))
136 Вызывает Set("TG.Graph.Node.Body", new FSlateRoundedBoxBrush(NoSpillColor, BodyRadius, NoSpillColor, 2.0))
137 Вызывает Set("TG.Graph.Node.Header", new FSlateRoundedBoxBrush(NoSpillColor, NodeHeaderRadius, NoSpillColor, 2.0))
138 Вызывает Set("TG.Graph.Node.ShadowSelected", new BOX_BRUSH("Style/TG_shadow_selected", FMargin(18.0/64.0)))
140 Вызывает Set("TG.Palette.Background", new FSlateRoundedBoxBrush(NoSpillColor, PalleteRadius, NoSpillColor, 2.0))
142 Вызывает SetParentStyleName("EditorStyle")
143 Объявляет — FTextBlockStyle NormalText = GetParentStyle()->GetWidgetStyle<FTextBlockStyle>("NormalText");
145 Вызывает Set("TG.Graph.Node.NodeTitleExtraLines", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Italic", 8)) .SetColorAndOpacity(FLinearColor::FromSRGBColor(FColor::FromHex(TEXT("CBCBCB")))) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.7f)) )
152 Объявляет — FTextBlockStyle GraphNodeTitleText = FTextBlockStyle() .SetColorAndOpacity(FLinearColor(1.0, 1.0,1.0)) .SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 12)) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.7f));
157 Вызывает Set("TG.Graph.Node.Title", GraphNodeTitleText)
159 Объявляет — FEditableTextBoxStyle GraphActionNodeTitleEditableText = FEditableTextBoxStyle() .SetFont(NormalText.Font) .SetForegroundColor(FStyleColors::Input) .SetBackgroundImageNormal(FSlateRoundedBoxBrush(FStyleColors::Foreground, NodeTitleEdiboxRadius, FStyleColors::Secondary, 1.0f)) .SetBackgroundImageHovered(FSlateRoundedBoxBrush(FStyleColors::Foreground, NodeTitleEdiboxRadius, FStyleColors::Hover, 1.0f)) .SetBackgroundImageFocused(FSlateRoundedBoxBrush(FStyleColors::Foreground, NodeTitleEdiboxRadius, FStyleColors::Primary, 1.0f)) .SetBackgroundImageReadOnly(FSlateRoundedBoxBrush(FStyleColors::Header, NodeTitleEdiboxRadius, FStyleColors::InputOutline, 1.0f)) .SetForegroundColor(FStyleColors::Background) .SetBackgroundColor(FStyleColors::White) .SetReadOnlyForegroundColor(FStyleColors::Foreground) .SetFocusedForegroundColor(FStyleColors::Background);
171 Вызывает Set("TG.Graph.Node.NodeTitleEditableText", GraphActionNodeTitleEditableText)
173 Вызывает Set("TG.Graph.Node.NodeTitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(GraphNodeTitleText) .SetEditableTextBoxStyle(GraphActionNodeTitleEditableText) )
```

<a id="sym-820242"></a>

## FTG_Style::Get

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.cpp, строка 179 · function

```
const FTG_Style & FTG_Style::Get()
```

Границы Ctags · строки 179–183

```
181 Объявляет — static FTG_Style Instance;
182 Возвращает Instance
```

<a id="sym-820243"></a>

## FTG_Style::Register

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.h, строка 13 · prototype

```
void FTG_Style::Register()
```

[Разбор связанной реализации](symbols-0821.md#sym-820237)

<a id="sym-820244"></a>

## FTG_Style::Unregister

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.h, строка 14 · prototype

```
void FTG_Style::Unregister()
```

[Разбор связанной реализации](symbols-0821.md#sym-820238)

<a id="sym-820245"></a>

## FTG_Style::GetPaletteIconNames

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.h, строка 15 · prototype

```
TArray<FString> FTG_Style::GetPaletteIconNames()
```

[Разбор связанной реализации](symbols-0821.md#sym-820239)

<a id="sym-820246"></a>

## FTG_Style::Get

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.h, строка 16 · prototype

```
const FTG_Style & FTG_Style::Get()
```

[Разбор связанной реализации](symbols-0821.md#sym-820242)

<a id="sym-820247"></a>

## FTG_Style::HasKey

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.h, строка 18 · prototype

```
const bool FTG_Style::HasKey(FName StyleName) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820240)

<a id="sym-820248"></a>

## FTG_Style::FTG_Style

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Style.h, строка 20 · prototype

```
FTG_Style::FTG_Style()
```

[Разбор связанной реализации](symbols-0821.md#sym-820241)

<a id="sym-820249"></a>

## FTextureGraphEditorModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 31 · function

```
void FTextureGraphEditorModule::StartupModule()
```

AST · строки 31–64

```
35 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
37 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
38 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TG_ParameterInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_ParameterInfoCustomization::Create))
39 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TG_Texture", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_TextureCustomization::Create))
40 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TG_Material", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_MaterialCustomization::Create))
41 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TG_Variant", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_VariantCustomization::Create))
42 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("FloatProperty", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_ScalarCustomization::Create), MakeShared<FTG_ScalarTypeIdentifier>())
43 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("MaterialMappingInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_MaterialMappingInfoCustomization::Create))
44 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("ViewportSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_ViewportSettingsCustomization::Create))
45 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("OutputSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_OutputSettingsCustomization::Create))
46 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TG_LevelsSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_LevelsSettingsCustomization::Create))
47 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("OutputExpressionInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTG_OutputExpressionInfoCustomization::Create))
48 Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
51 Вызывает FTG_Style::Register()
52 Вызывает FTG_EditorCommands::Register()
53 Вызывает FTG_ExporterCommands::Register()
55 Записывает в GraphNodeFactory значение MakeShareable(new FTG_EditorGraphNodeFactory())
56 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(GraphNodeFactory)
58 Записывает в GraphPanelPinFactory значение MakeShared<FTG_EditorGraphPanelPinFactory>()
59 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPanelPinFactory)
61 Записывает в TG_Exporter значение MakeUnique<FTG_ExporterUtility>()
63 Вызывает StartTextureGraphEngine()
```

<a id="sym-820250"></a>

## FTextureGraphEditorModule::ShutdownModule

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 66 · function

```
void FTextureGraphEditorModule::ShutdownModule()
```

AST · строки 66–97

```
72 Вызывает UnRegisterAllAssetTypeActions()
73 Вызывает FTG_EditorCommands::Unregister()
74 Вызывает FTG_ExporterCommands::Unregister()
76 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
78 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
80   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("TG_ParameterInfo")
81   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("TG_Texture")
82   Объявляет — auto ScalarIdentifier = MakeShared<FTG_ScalarTypeIdentifier>();
83   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("FloatProperty", ScalarIdentifier)
84   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("MaterialMappingInfo")
85   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("OutputSettings")
86   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("TG_LevelsSettings")
87   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("TG_OutputExpressionInfoCustomization")
89   Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
91 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPanelPinFactory)
92 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(GraphNodeFactory)
94 Вызывает FTG_Style::Unregister()
96 Вызывает ShutdownTextureGraphEngine()
```

<a id="sym-820251"></a>

## FTextureGraphEditorModule::StartTextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 99 · function

```
void FTextureGraphEditorModule::StartTextureGraphEngine()
```

AST · строки 99–110

```
101 Если (!TextureGraphEngine::GetInstance())
105   Вызывает TextureGraphEngine::Create(false)
106   Вызывает check(TextureGraphEngine::GetInstance())
108 Записывает в TickDelegate значение FTickerDelegate::CreateRaw(this, &FTextureGraphEditorModule::Tick)
109 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickDelegate)
```

<a id="sym-820252"></a>

## FTextureGraphEditorModule::ShutdownTextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 111 · function

```
void FTextureGraphEditorModule::ShutdownTextureGraphEngine()
```

AST · строки 111–119

```
113 Если (TextureGraphEngine::GetInstance())
115   Вызывает TextureGraphEngine::Destroy()
116   Вызывает check(!TextureGraphEngine::GetInstance())
117   Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
```

<a id="sym-820253"></a>

## FTextureGraphEditorModule::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 120 · function

```
bool FTextureGraphEditorModule::Tick(float deltaTime)
```

AST · строки 120–125

```
122 Если (TextureGraphEngine::GetInstance())
123   Вызывает TextureGraphEngine::Update(deltaTime)
124 Возвращает true
```

<a id="sym-820254"></a>

## FTextureGraphEditorModule::RegisterAssetTypeAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 126 · function

```
void FTextureGraphEditorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

AST · строки 126–130

```
128 Вызывает AssetTools.RegisterAssetTypeActions(Action)
129 Вызывает CreatedAssetTypeActions.Add(Action)
```

<a id="sym-820255"></a>

## FTextureGraphEditorModule::UnRegisterAllAssetTypeActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 131 · function

```
void FTextureGraphEditorModule::UnRegisterAllAssetTypeActions()
```

AST · строки 131–142

```
133 Если (FModuleManager::Get().IsModuleLoaded("AssetTools"))
135   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
136   Цикл — for (int32 Index = 0; Index < CreatedAssetTypeActions.Num(); ++Index)
138     Вызывает AssetTools.UnregisterAssetTypeActions(CreatedAssetTypeActions[Index].ToSharedRef())
141 Вызывает CreatedAssetTypeActions.Empty()
```

<a id="sym-820256"></a>

## FTextureGraphEditorModule::CreateTextureGraphEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 143 · function

```
TSharedRef<ITG_Editor> FTextureGraphEditorModule::CreateTextureGraphEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UTextureGraph * InTextureGraph)
```

AST · строки 143–149

```
145 Объявляет — TSharedRef<FTG_Editor> NewEditor(new FTG_Editor());
146 Вызывает NewEditor->InitEditor(Mode, InitToolkitHost, InTextureGraph)
148 Возвращает NewEditor
```

<a id="sym-820257"></a>

## FTextureGraphEditorModule::CreateTextureGraphInstanceEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TextureGraphEditorModule.cpp, строка 150 · function

```
TSharedRef<ITG_Editor> FTextureGraphEditorModule::CreateTextureGraphInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UTextureGraphInstance * InTextureGraphInstance)
```

AST · строки 150–156

```
152 Объявляет — TSharedRef<FTG_InstanceEditor> NewEditor(new FTG_InstanceEditor());
153 Вызывает NewEditor->InitEditor(Mode, InitToolkitHost, InTextureGraphInstance)
155 Возвращает NewEditor
```

<a id="sym-820258"></a>

## STG_CategoryHeaderExpanderArrow::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 58 · function

```
STG_CategoryHeaderExpanderArrow::SLATE_BEGIN_ARGS(STG_CategoryHeaderExpanderArrow)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-820259"></a>

## STG_CategoryHeaderExpanderArrow::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 60 · function

```
STG_CategoryHeaderExpanderArrow::SLATE_ARGUMENT(bool,LeftAligned)
```

Границы Ctags · строки 60–82

```
67 Записывает в bLeftAligned значение InArgs._LeftAligned
68 Записывает в bAlwaysVisible значение InArgs._AlwaysVisible
69 Записывает в OwnerTreeView значение TreeView
70 Записывает в OwnerItem значение Item
72 Вызывает SExpanderArrow::Construct( SExpanderArrow::FArguments() .BaseIndentLevel(1), TableRow)
77 Вызывает ExpanderArrow->SetOnClicked(FOnClicked::CreateSP(this, &STG_CategoryHeaderExpanderArrow::OnClick))
80 Вызывает ExpanderArrow->SetVisibility( TAttribute<EVisibility>(this, &STG_CategoryHeaderExpanderArrow::GetExpanderVisibility_Extended))
```

<a id="sym-820260"></a>

## STG_CategoryHeaderExpanderArrow::GetExpanderVisibility_Extended

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 84 · function

```
EVisibility STG_CategoryHeaderExpanderArrow::GetExpanderVisibility_Extended() const
```

AST · строки 84–91

```
86 Если (bAlwaysVisible)
88   Возвращает EVisibility::Visible
90 Возвращает SExpanderArrow::GetExpanderVisibility()
```

<a id="sym-820261"></a>

## STG_CategoryHeaderExpanderArrow::OnClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 93 · function

```
FReply STG_CategoryHeaderExpanderArrow::OnClick()
```

AST · строки 93–98

```
95 Вызывает OwnerTreeView.Pin()->SetItemExpansion(OwnerItem.Pin(), !OwnerTreeView.Pin()->IsItemExpanded(OwnerItem.Pin()))
97 Возвращает FReply::Handled()
```

<a id="sym-820262"></a>

## STG_CategoryHeaderExpanderArrow::OnCursorQuery

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 100 · function

```
FCursorReply STG_CategoryHeaderExpanderArrow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-820263"></a>

## STG_CategoryHeaderTableRow::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 115 · function

```
STG_CategoryHeaderTableRow::SLATE_BEGIN_ARGS(STG_CategoryHeaderTableRow)
```

AST · строки 115–116

```
116 Пустое тело функции.
```

<a id="sym-820264"></a>

## STG_CategoryHeaderTableRow::SLATE_DEFAULT_SLOT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 117 · function

```
STG_CategoryHeaderTableRow::SLATE_DEFAULT_SLOT(typename STG_CategoryHeaderTableRow::FArguments,Content)
```

Границы Ctags с фрагментами · строки 117–152

```
122 Операция — STableRow<ItemType>::ChildSlot .Padding(0.0f, 2.0f, .0f, 0.0f) [ SAssignNew(ContentBorder, SBorder) .BorderImage(this, &STG_CategoryHeaderTableRow::GetBackgroundImage) .Padding(FMargin(3.0f, 5.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.0f) .AutoWidth() [ SNew(SExpanderArrow, STableRow< ItemType >::SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InArgs._Content.Widget ] ] ]
146 Фрагмент с неоднозначным синтаксисом — STableRow < ItemType >::ConstructInternal( typename STableRow< ItemType >::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
151 Операция — ;
```

<a id="sym-820265"></a>

## STG_CategoryHeaderTableRow::GetBackgroundImage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 154 · function

```
const FSlateBrush * STG_CategoryHeaderTableRow::GetBackgroundImage() const
```

AST · строки 154–164

```
156 Если (STableRow<ItemType>::IsHovered())
158   Возвращает FAppStyle::Get().GetBrush("Brushes.Secondary")
160 Иначе
162   Возвращает FAppStyle::Get().GetBrush("Brushes.Header")
```

<a id="sym-820266"></a>

## STG_CategoryHeaderTableRow::SetContent

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 166 · function

```
void STG_CategoryHeaderTableRow::SetContent(TSharedRef<SWidget> InContent)
```

Передаёт управление ContentBorder->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает ContentBorder->SetContent(InContent)
```

<a id="sym-820267"></a>

## STG_CategoryHeaderTableRow::SetRowContent

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 171 · function

```
void STG_CategoryHeaderTableRow::SetRowContent(TSharedRef<SWidget> InContent)
```

Передаёт управление ContentBorder->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает ContentBorder->SetContent(InContent)
```

<a id="sym-820268"></a>

## STG_CategoryHeaderTableRow::GetBorder

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 176 · function

```
const FSlateBrush * STG_CategoryHeaderTableRow::GetBorder() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 176–179

```
178 Возвращает nullptr
```

<a id="sym-820269"></a>

## STG_CategoryHeaderTableRow::OnMouseButtonDown

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 181 · function

```
FReply STG_CategoryHeaderTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 181–192

```
183 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
185   Вызывает STableRow<ItemType>::ToggleExpansion()
186   Возвращает FReply::Handled()
188 Иначе
190   Возвращает FReply::Unhandled()
```

<a id="sym-820270"></a>

## STG_GraphActionCategoryWidget::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 199 · function

```
STG_GraphActionCategoryWidget::SLATE_BEGIN_ARGS(STG_GraphActionCategoryWidget)
```

AST · строки 199–200

```
200 Пустое тело функции.
```

<a id="sym-820271"></a>

## STG_GraphActionCategoryWidget::SLATE_ATTRIBUTE

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 201 · prototype

```
STG_GraphActionCategoryWidget::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-820272"></a>

## STG_GraphActionCategoryWidget::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 212 · function

```
void STG_GraphActionCategoryWidget::Construct(const FArguments & InArgs,TSharedPtr<FGraphActionNode> InActionNode)
```

AST · строки 212–239

```
214 Записывает в ActionNode значение InActionNode
216 Объявляет — FText CategoryTooltip;
217 Объявляет — FString CategoryLink, CategoryExcerpt;
218 Вызывает FEditorCategoryUtils::GetCategoryTooltipInfo(*InActionNode->GetDisplayName().ToString(), CategoryTooltip, CategoryLink, CategoryExcerpt)
220 Объявляет — TSharedRef<SToolTip> ToolTipWidget = IDocumentation::Get()->CreateToolTip(CategoryTooltip, NULL, CategoryLink, CategoryExcerpt);
221 Записывает в IsReadOnly значение InArgs._IsReadOnly
223 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .Text(FEditorCategoryUtils::GetCategoryDisplayString(InActionNode->GetDisplayName())) .ToolTip(ToolTipWidget) .HighlightText(InArgs._HighlightText) .OnTextCommitted(InArgs._OnTextCommitted) .IsSelected(InArgs._IsSelected) .IsReadOnly(InArgs._IsReadOnly) ] ]
```

<a id="sym-820273"></a>

## STG_GraphActionCategoryWidget::OnDrop

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 242 · function

```
FReply STG_GraphActionCategoryWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 242–251

```
244 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
245 Если (GraphDropOp.IsValid())
247   Вызывает GraphDropOp->DroppedOnCategory(ActionNode.Pin()->GetCategoryPath())
248   Возвращает FReply::Handled()
250 Возвращает FReply::Unhandled()
```

<a id="sym-820274"></a>

## STG_GraphActionCategoryWidget::OnDragEnter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 253 · function

```
void STG_GraphActionCategoryWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 253–260

```
255 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
256 Если (GraphDropOp.IsValid())
258   Вызывает GraphDropOp->SetHoveredCategoryName(ActionNode.Pin()->GetDisplayName())
```

<a id="sym-820275"></a>

## STG_GraphActionCategoryWidget::OnDragLeave

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 262 · function

```
void STG_GraphActionCategoryWidget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 262–269

```
264 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
265 Если (GraphDropOp.IsValid())
267   Вызывает GraphDropOp->SetHoveredCategoryName(FText::GetEmpty())
```

<a id="sym-820276"></a>

## STG_ActionMenuTileView::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 277 · function

```
void STG_ActionMenuTileView::Construct(const FArguments & InArgs,bool bIsReadOnly)
```

AST · строки 277–380

```
279 Записывает в this->SelectedSuggestionScore значение TNumericLimits<float>::Lowest()
280 Записывает в this->SelectedSuggestionSourceIndex значение INDEX_NONE
281 Записывает в this->SelectedSuggestion значение INDEX_NONE
282 Записывает в this->bIgnoreUIUpdate значение false
283 Записывает в this->bUseSectionStyling значение InArgs._UseSectionStyling
284 Записывает в this->bAllowPreselectedItemActivation значение InArgs._bAllowPreselectedItemActivation
286 Записывает в this->bAutoExpandActionMenu значение InArgs._AutoExpandActionMenu
287 Записывает в this->bShowFilterTextBox значение InArgs._ShowFilterTextBox
288 Записывает в this->bAlphaSortItems значение InArgs._AlphaSortItems
289 Записывает в this->bSortItemsRecursively значение InArgs._SortItemsRecursively
290 Записывает в this->OnActionSelected значение InArgs._OnActionSelected
291 Записывает в this->OnActionDoubleClicked значение InArgs._OnActionDoubleClicked
292 Записывает в this->OnActionDragged значение InArgs._OnActionDragged
293 Записывает в this->OnCategoryDragged значение InArgs._OnCategoryDragged
294 Записывает в this->OnCreateWidgetForAction значение InArgs._OnCreateWidgetForAction
295 Записывает в this->OnCreateCustomRowExpander значение InArgs._OnCreateCustomRowExpander
296 Записывает в this->OnGetActionList значение InArgs._OnGetActionList
297 Записывает в this->OnCollectAllActions значение InArgs._OnCollectAllActions
298 Записывает в this->OnCollectStaticSections значение InArgs._OnCollectStaticSections
299 Записывает в this->OnCategoryTextCommitted значение InArgs._OnCategoryTextCommitted
300 Записывает в this->OnCanRenameSelectedAction значение InArgs._OnCanRenameSelectedAction
301 Записывает в this->OnGetSectionTitle значение InArgs._OnGetSectionTitle
302 Записывает в this->OnGetSectionToolTip значение InArgs._OnGetSectionToolTip
303 Записывает в this->OnGetSectionWidget значение InArgs._OnGetSectionWidget
304 Записывает в this->FilteredRootAction значение FGraphActionNode::NewRootNode()
305 Записывает в this->OnActionMatchesName значение InArgs._OnActionMatchesName
306 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
307 Записывает в this->GraphObj значение InArgs._GraphObj
310 Записывает в AllActions значение MakeShared<FGraphActionListBuilderBase>()
312 Если (OnGetActionList.IsBound())
315   Если (!ensureMsgf(!OnCollectAllActions.IsBound(), TEXT("The OnCollectAllActions delegate is bound, but will not be invoked, because OnGetActionList has also been bound and will be used to obtain the action list for this menu. To resolve this, one of these events should be removed from its construction.")))
317     Вызывает OnCollectAllActions.Unbind()
322 Если (InArgs._OnGetFilterText.IsBound())
324   Записывает в this->OnGetFilterText значение InArgs._OnGetFilterText
327 Записывает в TreeView значение SNew(STreeView< TSharedPtr<FGraphActionNode> >) .TreeItemsSource(&(this->FilteredRootAction->Children)) .OnGenerateRow(this, &STG_ActionMenuTileView::GenerateChildForTree, bIsReadOnly) .OnSelectionChanged(this, &STG_ActionMenuTileView::OnItemSelected) .OnMouseButtonDoubleClick(this, &STG_ActionMenuTileView::OnItemDoubleClicked) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnGetChildren(this, &STG_ActionMenuTileView::OnGetChildrenForCategory) .SelectionMode(ESelectionMode::Single) .OnSetExpansionRecursive(this, &STG_ActionMenuTileView::OnSetExpansionRecursive) .HighlightParentNodesForSelection(true)
338 Операция — this->ChildSlot [ SNew(SVerticalBox) // FILTER BOX + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FilterTextBox, SSearchBox) // If there is an external filter delegate, do not display this filter box .Visibility(InArgs._OnGetFilterText.IsBound() ? EVisibility::Collapsed : EVisibility::Visible) .OnTextChanged(this, &STG_ActionMenuTileView::OnFilterTextChanged) .OnTextCommitted(this, &STG_ActionMenuTileView::OnFilterTextCommitted) .DelayChangeNotificationsWhileTyping(false) ] // ACTION LIST + SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) .VAlign(VAlign_Fill) .FillHeight(1.0) [ SNew(SScrollBox/*, TreeView.ToSharedRef()*/) +SScrollBox::Slot() .VAlign(VAlign_Fill) .FillSize(1.0) [ TreeView.ToSharedRef() ] ] ]
371 Вызывает FilterTextBox->SetOnKeyDownHandler(FOnKeyDown::CreateSP(this, &STG_ActionMenuTileView::OnKeyDown))
373 Если (!InArgs._ShowFilterTextBox)
375   Вызывает FilterTextBox->SetVisibility(EVisibility::Collapsed)
379 Вызывает RefreshAllActions(false)
```

<a id="sym-820277"></a>

## STG_ActionMenuTileView::RefreshAllActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 382 · function

```
void STG_ActionMenuTileView::RefreshAllActions(bool bPreserveExpansion,bool bHandleOnSelectionEvent)
```

AST · строки 382–422

```
384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STG_ActionMenuTileView::RefreshAllActions)
387 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = GetSelectedItems();
388 Объявляет — TSharedPtr<FGraphActionNode> SelectedAction = SelectedNodes.Num() > 0 ? SelectedNodes[0] : nullptr;
390 Если (OnGetActionList.IsBound())
393   Записывает в AllActions значение OnGetActionList.Execute()
395 Иначе
397   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STG_ActionMenuTileView::CollectAllActions)
400   Вызывает AllActions->Empty()
401   Вызывает OnCollectAllActions.ExecuteIfBound(*AllActions)
404 Вызывает GenerateFilteredItems(bPreserveExpansion)
407 Если (SelectedAction.IsValid())
410   Вызывает TreeView->ClearSelection()
412   Если (bHandleOnSelectionEvent)
414     Вызывает SelectItemByName(*SelectedAction->GetDisplayName().ToString(), ESelectInfo::OnMouseClick, SelectedAction->SectionID, SelectedNodes[0]->IsCategoryNode())
416   Иначе
419     Вызывает SelectItemByName(*SelectedAction->GetDisplayName().ToString(), ESelectInfo::Direct, SelectedAction->SectionID, SelectedNodes[0]->IsCategoryNode())
```

<a id="sym-820278"></a>

## STG_ActionMenuTileView::GetSectionExpansion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 424 · function

```
void STG_ActionMenuTileView::GetSectionExpansion(TMap<int32,bool> & SectionExpansion) const
```

AST · строки 424–427

```
425 Пустое тело функции.
```

<a id="sym-820279"></a>

## STG_ActionMenuTileView::SetSectionExpansion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 429 · function

```
void STG_ActionMenuTileView::SetSectionExpansion(const TMap<int32,bool> & InSectionExpansion)
```

AST · строки 429–442

```
431 Перебор — for (auto& PossibleSection : FilteredRootAction->Children)
433   Если (PossibleSection->IsSectionHeadingNode())
435     Объявляет — const bool* IsExpanded = InSectionExpansion.Find(PossibleSection->SectionID);
436     Если (IsExpanded != nullptr)
438       Вызывает TreeView->SetItemExpansion(PossibleSection, *IsExpanded)
```

<a id="sym-820280"></a>

## STG_ActionMenuTileView::GetFilterTextBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 444 · function

```
TSharedRef<SEditableTextBox> STG_ActionMenuTileView::GetFilterTextBox()
```

Возвращает результат FilterTextBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает FilterTextBox.ToSharedRef()
```

<a id="sym-820281"></a>

## STG_ActionMenuTileView::GetSelectedActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 449 · function

```
void STG_ActionMenuTileView::GetSelectedActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutSelectedActions) const
```

AST · строки 449–461

```
451 Вызывает OutSelectedActions.Empty()
453 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = GetSelectedItems();
454 Если (SelectedNodes.Num() > 0)
456   Цикл — for (int32 NodeIndex = 0; NodeIndex < SelectedNodes.Num(); NodeIndex++)
458     Вызывает OutSelectedActions.Add(SelectedNodes[NodeIndex]->Action)
```

<a id="sym-820282"></a>

## STG_ActionMenuTileView::OnRequestRenameOnActionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 463 · function

```
void STG_ActionMenuTileView::OnRequestRenameOnActionNode()
```

AST · строки 463–473

```
465 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = GetSelectedItems();
466 Если (SelectedNodes.Num() > 0)
468   Если (!SelectedNodes[0]->BroadcastRenameRequest())
470     Вызывает TreeView->RequestScrollIntoView(SelectedNodes[0])
```

<a id="sym-820283"></a>

## STG_ActionMenuTileView::CanRequestRenameOnActionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 475 · function

```
bool STG_ActionMenuTileView::CanRequestRenameOnActionNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 475–478

```
477 Возвращает false
```

<a id="sym-820284"></a>

## STG_ActionMenuTileView::GetSelectedCategoryName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 480 · function

```
FString STG_ActionMenuTileView::GetSelectedCategoryName() const
```

AST · строки 480–484

```
482 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = GetSelectedItems();
483 Возвращает (SelectedNodes.Num() > 0) ? SelectedNodes[0]->GetDisplayName().ToString() : FString()
```

<a id="sym-820285"></a>

## STG_ActionMenuTileView::GetSelectedCategorySubActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 486 · function

```
void STG_ActionMenuTileView::GetSelectedCategorySubActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

AST · строки 486–496

```
488 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = GetSelectedItems();
489 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < SelectedNodes.Num(); SelectionIndex++)
491   Если (SelectedNodes[SelectionIndex].IsValid())
493     Вызывает GetCategorySubActions(SelectedNodes[SelectionIndex], OutActions)
```

<a id="sym-820286"></a>

## STG_ActionMenuTileView::GetCategorySubActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 498 · function

```
void STG_ActionMenuTileView::GetCategorySubActions(TWeakPtr<FGraphActionNode> InAction,TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

AST · строки 498–516

```
500 Если (InAction.IsValid())
502   Объявляет — TSharedPtr<FGraphActionNode> CategoryNode = InAction.Pin();
503   Объявляет — TArray<TSharedPtr<FGraphActionNode>> Children;
504   Вызывает CategoryNode->GetLeafNodes(Children)
506   Цикл — for (int32 i = 0; i < Children.Num(); ++i)
508     Объявляет — TSharedPtr<FGraphActionNode> CurrentChild = Children[i];
510     Если (CurrentChild.IsValid() && CurrentChild->IsActionNode())
512       Вызывает OutActions.Add(CurrentChild->Action)
```

<a id="sym-820287"></a>

## STG_ActionMenuTileView::SelectItemByName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 518 · function

```
bool STG_ActionMenuTileView::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo,int32 SectionId,bool bIsCategory)
```

AST · строки 518–608

```
520 Если (ItemName != NAME_None)
522   Объявляет — TSharedPtr<FGraphActionNode> SelectionNode;
524   Объявляет — TArray<TSharedPtr<FGraphActionNode>> GraphNodes;
525   Вызывает FilteredRootAction->GetAllNodes(GraphNodes)
526   Цикл — for (int32 i = 0; i < GraphNodes.Num() && !SelectionNode.IsValid(); ++i)
528     Объявляет — TSharedPtr<FGraphActionNode> CurrentGraphNode = GraphNodes[i];
529     Объявляет — FEdGraphSchemaAction* GraphAction = CurrentGraphNode->GetPrimaryAction().Get();
532     Если (CurrentGraphNode->IsCategoryNode() == bIsCategory)
534       Если (SectionId == INDEX_NONE || CurrentGraphNode->SectionID == SectionId)
536         Если (GraphAction)
538           Если ((OnActionMatchesName.IsBound() && OnActionMatchesName.Execute(GraphAction, ItemName)) /*|| GraphActionMenuHelpers::ActionMatchesName(GraphAction, ItemName)*/)
540             Записывает в SelectionNode значение GraphNodes[i]
542             Выходит из ближайшего цикла или switch — break;
546         Если (CurrentGraphNode->GetDisplayName().ToString() == FName::NameToDisplayString(ItemName.ToString(), false))
548           Записывает в SelectionNode значение CurrentGraphNode
550           Выходит из ближайшего цикла или switch — break;
556     Цикл — for (int32 ChildIdx = 0; ChildIdx < CurrentGraphNode->Children.Num() && !SelectionNode.IsValid(); ++ChildIdx)
558       Объявляет — TSharedPtr<FGraphActionNode> CurrentChildNode = CurrentGraphNode->Children[ChildIdx];
560       Если (FEdGraphSchemaAction* ChildGraphAction = CurrentChildNode->Action.Get())
563         Если (CurrentChildNode->IsCategoryNode() == bIsCategory)
565           Если (SectionId == INDEX_NONE || CurrentChildNode->SectionID == SectionId)
567             Если (ChildGraphAction)
569               Если ((OnActionMatchesName.IsBound() && OnActionMatchesName.Execute(ChildGraphAction, ItemName)) /*|| GraphActionMenuHelpers::ActionMatchesName(ChildGraphAction, ItemName)*/)
571                 Записывает в SelectionNode значение GraphNodes[i]->Children[ChildIdx]
573                 Выходит из ближайшего цикла или switch — break;
576             Иначе
576               Если (CurrentChildNode->GetDisplayName().ToString() == FName::NameToDisplayString(ItemName.ToString(), false))
578                 Записывает в SelectionNode значение CurrentChildNode
580                 Выходит из ближайшего цикла или switch — break;
588   Если (SelectionNode.IsValid())
591     Цикл — for (TSharedPtr<FGraphActionNode> ParentAction = SelectionNode->GetParentNode().Pin(); ParentAction.IsValid(); ParentAction = ParentAction->GetParentNode().Pin())
593       Вызывает TreeView->SetItemExpansion(ParentAction, true)
597     Вызывает TreeView->SetSelection(SelectionNode, SelectInfo)
598     Вызывает TreeView->RequestScrollIntoView(SelectionNode)
599     Возвращает true
602 Иначе
604   Вызывает TreeView->ClearSelection()
605   Возвращает true
607 Возвращает false
```

<a id="sym-820288"></a>

## STG_ActionMenuTileView::ExpandCategory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 610 · function

```
void STG_ActionMenuTileView::ExpandCategory(const FText & CategoryName)
```

AST · строки 610–624

```
612 Если (!CategoryName.IsEmpty())
614   Объявляет — TArray<TSharedPtr<FGraphActionNode>> GraphNodes;
615   Вызывает FilteredRootAction->GetAllNodes(GraphNodes)
616   Цикл — for (int32 i = 0; i < GraphNodes.Num(); ++i)
618     Если (GraphNodes[i]->GetDisplayName().EqualTo(CategoryName))
620       Вызывает GraphNodes[i]->ExpandAllChildren(TreeView)
```

<a id="sym-820289"></a>

## CompareGraphActionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 626 · function

```
bool CompareGraphActionNode(TSharedPtr<FGraphActionNode> A,TSharedPtr<FGraphActionNode> B)
```

AST · строки 626–654

```
628 Вызывает check(A.IsValid())
629 Вызывает check(B.IsValid())
632 Если (A->GetDisplayName().ToString() != B->GetDisplayName().ToString())
634   Возвращает false
637 Если (A->SectionID != B->SectionID)
639   Возвращает false
642 Если (A->HasValidAction() && B->HasValidAction())
644   Возвращает A->GetPrimaryAction()->GetMenuDescription().CompareTo(B->GetPrimaryAction()->GetMenuDescription()) == 0
646 Иначе
646   Если (!A->HasValidAction() && !B->HasValidAction())
648     Возвращает true
650   Иначе
652     Возвращает false
```

<a id="sym-820290"></a>

## RestoreExpansionState

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 657 · function

```
void RestoreExpansionState(TSharedPtr<STreeView<ItemType>> InTree,const TArray<ItemType> & ItemSource,const TSet<ItemType> & OldExpansionState,ComparisonType ComparisonFunction)
```

AST · строки 657–678

```
659 Вызывает check(InTree.IsValid())
662 Цикл — for (int32 ItemIdx = 0; ItemIdx < ItemSource.Num(); ItemIdx++)
664   Объявляет — ItemType NewItem = ItemSource[ItemIdx];
667   Цикл — for (typename TSet<ItemType>::TConstIterator OldExpansionIter(OldExpansionState); OldExpansionIter; ++OldExpansionIter)
669     Объявляет — const ItemType OldItem = *OldExpansionIter;
671     Если (ComparisonFunction(OldItem, NewItem))
674       Вызывает InTree->SetItemExpansion(NewItem, true)
```

<a id="sym-820291"></a>

## STG_ActionMenuTileView::UpdateForNewActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 680 · function

```
void STG_ActionMenuTileView::UpdateForNewActions(int32 IdxStart)
```

AST · строки 680–694

```
682 Вызывает check(bAlphaSortItems && bSortItemsRecursively)
684 Объявляет — FScoreResults Results = ScoreAndAddActions(IdxStart);
685 Вызывает UpdateActiveSelection(Results)
687 Если (ShouldExpandNodes())
690   Вызывает FilteredRootAction->ExpandAllChildren(TreeView)
693 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-820292"></a>

## STG_ActionMenuTileView::GenerateFilteredItems

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 696 · function

```
void STG_ActionMenuTileView::GenerateFilteredItems(bool bPreserveExpansion)
```

AST · строки 696–747

```
698 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STG_ActionMenuTileView::GenerateFilteredItems)
700 Записывает в SelectedSuggestionScore значение TNumericLimits<float>::Lowest()
701 Записывает в SelectedSuggestionSourceIndex значение INDEX_NONE
704 Объявляет — TSet< TSharedPtr<FGraphActionNode> > OldExpansionState;
705 Если (bPreserveExpansion)
707   Вызывает TreeView->GetExpandedItems(OldExpansionState)
711 Вызывает FilteredRootAction->ClearChildren()
714 Если (OnCollectStaticSections.IsBound())
716   Объявляет — TArray<int32> StaticSectionIDs;
717   Вызывает OnCollectStaticSections.Execute(StaticSectionIDs)
719   Цикл — for (int32 i = 0; i < StaticSectionIDs.Num(); i++)
721     Вызывает FilteredRootAction->AddSection(0, StaticSectionIDs[i])
725 Объявляет — FScoreResults Results = ScoreAndAddActions();
727 Вызывает FilteredRootAction->SortChildren(bAlphaSortItems, bSortItemsRecursively)
729 Вызывает TreeView->RequestTreeRefresh()
731 Вызывает UpdateActiveSelection(Results)
733 Если (ShouldExpandNodes())
736   Вызывает FilteredRootAction->ExpandAllChildren(TreeView)
738 Иначе
741   Объявляет — TArray< TSharedPtr<FGraphActionNode> > AllNodes;
742   Вызывает FilteredRootAction->GetAllNodes(AllNodes)
745   Вызывает RestoreExpansionState< TSharedPtr<FGraphActionNode> >(TreeView, AllNodes, OldExpansionState, CompareGraphActionNode)
```

<a id="sym-820293"></a>

## STG_ActionMenuTileView::ShouldExpandNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 750 · function

```
bool STG_ActionMenuTileView::ShouldExpandNodes() const
```

AST · строки 750–757

```
753 Объявляет — const bool bFilterActive = !GetFilterText().IsEmpty();
754 Объявляет — const bool bOnlyAFewTotal = AllActions->GetNumActions() < 10;
756 Возвращает bFilterActive || bOnlyAFewTotal || bAutoExpandActionMenu
```

<a id="sym-820294"></a>

## STG_ActionMenuTileView::CanRenameNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 759 · function

```
bool STG_ActionMenuTileView::CanRenameNode(TWeakPtr<FGraphActionNode> InNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 759–762

```
761 Возвращает false
```

<a id="sym-820295"></a>

## STG_ActionMenuTileView::OnFilterTextChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 764 · function

```
void STG_ActionMenuTileView::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 764–772

```
767 Если (InFilterText.IsEmpty() == true)
769   Записывает в SelectedSuggestion значение INDEX_NONE
771 Вызывает GenerateFilteredItems(false)
```

<a id="sym-820296"></a>

## STG_ActionMenuTileView::OnFilterTextCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 774 · function

```
void STG_ActionMenuTileView::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 774–780

```
776 Если (CommitInfo == ETextCommit::OnEnter)
778   Вызывает TryToSpawnActiveSuggestion()
```

<a id="sym-820297"></a>

## STG_ActionMenuTileView::TryToSpawnActiveSuggestion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 782 · function

```
bool STG_ActionMenuTileView::TryToSpawnActiveSuggestion()
```

AST · строки 782–799

```
784 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectionList = GetSelectedItems();
786 Если (SelectionList.Num() == 1)
789   Вызывает OnItemSelected(SelectionList[0], ESelectInfo::OnKeyPress)
790   Возвращает true
792 Иначе
792   Если (FilteredActionNodes.Num() == 1)
794     Вызывает OnItemSelected(FilteredActionNodes[0], ESelectInfo::OnKeyPress)
795     Возвращает true
798 Возвращает false
```

<a id="sym-820298"></a>

## STG_ActionMenuTileView::OnGetChildrenForCategory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 801 · function

```
void STG_ActionMenuTileView::OnGetChildrenForCategory(TSharedPtr<FGraphActionNode> InItem,TArray<TSharedPtr<FGraphActionNode>> & OutChildren)
```

AST · строки 801–804

```
802 Пустое тело функции.
```

<a id="sym-820299"></a>

## STG_ActionMenuTileView::MakeWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 806 · function

```
TSharedRef<ITableRow> STG_ActionMenuTileView::MakeWidget(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bIsReadOnly,bool bMakeTiles)
```

AST · строки 806–999

```
808 Объявляет — TSharedPtr<IToolTip> SectionToolTip;
810 Если (InItem->IsSectionHeadingNode())
812   Если (OnGetSectionToolTip.IsBound())
814     Записывает в SectionToolTip значение OnGetSectionToolTip.Execute(InItem->SectionID)
824 Объявляет — TSharedPtr< STableRow< TSharedPtr<FGraphActionNode> > > TableRow;
826 Если (InItem->IsSectionHeadingNode())
828   Записывает в TableRow значение SNew(STG_CategoryHeaderTableRow< TSharedPtr<FGraphActionNode> >, OwnerTable) .ToolTip(SectionToolTip)
831 Иначе
833   Если (bMakeTiles)
835     Записывает в TableRow значение SNew(STableRow< TSharedPtr<FGraphActionNode> >, OwnerTable) .Style(FAppStyle::Get(), "ContentBrowser.AssetListView.TileTableRow") .OnDragDetected(this, &STG_ActionMenuTileView::OnItemDragDetected) .ShowSelection(!InItem->IsSeparator()) .bAllowPreselectedItemActivation(bAllowPreselectedItemActivation) .Cursor( EMouseCursor::GrabHand)
842   Иначе
844     Записывает в TableRow значение SNew(STableRow< TSharedPtr<FGraphActionNode> >, OwnerTable) .ShowSelection(!InItem->IsSeparator()) .bAllowPreselectedItemActivation(bAllowPreselectedItemActivation)
850 Объявляет — TSharedPtr<SHorizontalBox> RowContainer;
851 Вызывает TableRow->SetRowContent ( SAssignNew(RowContainer, SHorizontalBox) )
856 Объявляет — TSharedPtr<SWidget> RowContent;
857 Объявляет — FMargin RowPadding = FMargin(0,4,0,0);
859 Если (InItem->IsActionNode())
863   Если (!bMakeTiles)
865     Вызывает TableRow->SetVisibility(EVisibility::Collapsed)
868   Вызывает check(InItem->HasValidAction())
870   Объявляет — FCreateWidgetForActionData CreateData(&InItem->OnRenameRequest());
871   Записывает в CreateData.Action значение InItem->GetPrimaryAction()
872   Записывает в CreateData.HighlightText значение TAttribute<FText>(this, &STG_ActionMenuTileView::GetFilterText)
873   Записывает в CreateData.MouseButtonDownDelegate значение FCreateWidgetMouseButtonDown::CreateSP(this, &STG_ActionMenuTileView::OnMouseButtonDownEvent)
875   Если (OnCreateWidgetForAction.IsBound() && bMakeTiles)
877     Записывает в CreateData.IsRowSelectedDelegate значение FIsSelected::CreateSP(TableRow.Get(), &STableRow< TSharedPtr<FGraphActionNode> >::IsSelected)
878     Записывает в CreateData.bIsReadOnly значение bIsReadOnly
879     Записывает в CreateData.bHandleMouseButtonDown значение false
880     Записывает в RowContent значение OnCreateWidgetForAction.Execute(&CreateData)
881     Записывает в RowPadding значение FMargin(0, 0)
883   Иначе
885     Записывает в RowPadding значение FMargin(0, 0)
886     Записывает в RowContent значение SNullWidget::NullWidget
889 Иначе
889   Если (InItem->IsCategoryNode())
891     Объявляет — TWeakPtr< FGraphActionNode > WeakItem = InItem;
893     Объявляет — STG_GraphActionCategoryWidget::FArguments ReadOnlyArgument;
894     Если (bIsReadOnly)
896       Вызывает ReadOnlyArgument.IsReadOnly(bIsReadOnly)
898     Иначе
900       Вызывает ReadOnlyArgument.IsReadOnly(this, &STG_ActionMenuTileView::CanRenameNode, WeakItem)
903     Объявляет — TSharedRef<STG_GraphActionCategoryWidget> CategoryWidget = SNew(STG_GraphActionCategoryWidget, InItem) .HighlightText(this, &STG_ActionMenuTileView::GetFilterText) .IsSelected(TableRow.Get(), &STableRow< TSharedPtr<FGraphActionNode> >::IsSelectedExclusively) .IsReadOnly(ReadOnlyArgument._IsReadOnly);
909     Если (!bIsReadOnly)
911       Вызывает InItem->OnRenameRequest().BindSP(CategoryWidget->InlineWidget.Pin().Get(), &SInlineEditableTextBlock::EnterEditingMode)
914     Объявляет — FString ChildCount = FString::Format(TEXT("{0} Items"), { InItem->Children.Num() });
916     Записывает в RowContent значение CategoryWidget
917     Объявляет — auto TileView = SNew(STileView<TSharedPtr<FGraphActionNode>>) .ListItemsSource(&InItem->Children) .OnGenerateTile(this, &STG_ActionMenuTileView::GenerateTileForChildItem) .OnSelectionChanged(this, &STG_ActionMenuTileView::OnTileItemSelected) .ItemWidth(this,&STG_ActionMenuTileView::GetTileViewItemWidth) .SelectionMode(ESelectionMode::Single) .ItemHeight(TileHeight) .ScrollbarVisibility(EVisibility::Collapsed);
926     Объявляет — auto ChildWidget = SNew(SBorder) .BorderBackgroundColor(FStyleColors::Recessed) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .Padding(FMargin(6.0f, 2.0f, 5.0f, 2.0f)) .Visibility_Lambda([=]() { if (TableRow->IsItemExpanded()) { return EVisibility::Visible; } return EVisibility::Collapsed; }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ TileView ] ];
947     Вызывает TreeTileViewMap.Emplace(InItem, TileView)
949     Вызывает TableRow->SetRowContent ( SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(EStyleColor::Recessed) [ RowContainer.ToSharedRef() ] ] + SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() [ ChildWidget ] )
976 Если (!bMakeTiles && InItem->IsCategoryNode())
978   Объявляет — TSharedPtr<STG_CategoryHeaderExpanderArrow> ExpanderWidget = SNew(STG_CategoryHeaderExpanderArrow, TableRow , TreeView, InItem) .AlwaysVisible(true);
982   Операция — RowContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Right) [ ExpanderWidget.ToSharedRef() ]
991 Операция — RowContainer->AddSlot() .FillWidth(1.0) .Padding(RowPadding) [ RowContent.ToSharedRef() ]
998 Возвращает TableRow.ToSharedRef()
```

<a id="sym-820300"></a>

## STG_ActionMenuTileView::MakeWidget::__anon230a28440102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 930 · function

```
STG_ActionMenuTileView::MakeWidget::__anon230a28440102()
```

Лямбда AST · строки 930–936

```
930 Захват лямбды — [=]
931 Если (TableRow->IsItemExpanded())
933   Возвращает EVisibility::Visible
935 Возвращает EVisibility::Collapsed
```

<a id="sym-820301"></a>

## STG_ActionMenuTileView::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1001 · function

```
void STG_ActionMenuTileView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление CalculateFillScale с аргументами AllottedGeometry. Сам вызов записан как отдельная инструкция.

AST · строки 1001–1004

```
1003 Вызывает CalculateFillScale(AllottedGeometry)
```

<a id="sym-820302"></a>

## STG_ActionMenuTileView::CalculateFillScale

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1006 · function

```
void STG_ActionMenuTileView::CalculateFillScale(const FGeometry & AllottedGeometry)
```

AST · строки 1006–1028

```
1008 Объявляет — float ItemWidth = TileWidth;
1011 Объявляет — const float ScrollbarWidth = 16 + 1 + 8;
1012 Объявляет — float TotalWidth = AllottedGeometry.GetLocalSize().X - (ScrollbarWidth);
1013 Объявляет — float Coverage = TotalWidth / ItemWidth;
1014 Объявляет — int32 Items = (int)(TotalWidth / ItemWidth);
1017 Если (Items > 0)
1019   Объявляет — float GapSpace = ItemWidth * (Coverage - (float)Items);
1020   Объявляет — float ExpandAmount = GapSpace / (float)Items;
1021   Записывает в FillScale значение (ItemWidth + ExpandAmount) / ItemWidth
1022   Записывает в FillScale значение FMath::Max(1.0f, FillScale)
1024 Иначе
1026   Записывает в FillScale значение 1.0f
```

<a id="sym-820303"></a>

## STG_ActionMenuTileView::GetTileViewItemWidth

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1030 · function

```
float STG_ActionMenuTileView::GetTileViewItemWidth() const
```

AST · строки 1030–1033

```
1032 Возвращает (float)(TileWidth * FillScale)
```

<a id="sym-820304"></a>

## STG_ActionMenuTileView::GenerateChildForTree

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1035 · function

```
TSharedRef<ITableRow> STG_ActionMenuTileView::GenerateChildForTree(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bIsReadOnly)
```

Возвращает результат MakeWidget с аргументами InItem, OwnerTable, bIsReadOnly, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1035–1038

```
1037 Возвращает MakeWidget(InItem, OwnerTable, bIsReadOnly, false)
```

<a id="sym-820305"></a>

## STG_ActionMenuTileView::GenerateTileForChildItem

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1040 · function

```
TSharedRef<ITableRow> STG_ActionMenuTileView::GenerateTileForChildItem(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат MakeWidget с аргументами InItem, OwnerTable, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1043

```
1042 Возвращает MakeWidget(InItem, OwnerTable, false, true)
```

<a id="sym-820306"></a>

## STG_ActionMenuTileView::GetFilterText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1045 · function

```
FText STG_ActionMenuTileView::GetFilterText() const
```

AST · строки 1045–1054

```
1048 Если (OnGetFilterText.IsBound())
1050   Возвращает OnGetFilterText.Execute()
1053 Возвращает FilterTextBox->GetText()
```

<a id="sym-820307"></a>

## STG_ActionMenuTileView::OnItemSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1056 · function

```
void STG_ActionMenuTileView::OnItemSelected(TSharedPtr<FGraphActionNode> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1056–1062

```
1058 Если (!bIgnoreUIUpdate)
1060   Вызывает HandleSelection(InSelectedItem, SelectInfo)
```

<a id="sym-820308"></a>

## STG_ActionMenuTileView::OnTileItemSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1064 · function

```
void STG_ActionMenuTileView::OnTileItemSelected(TSharedPtr<FGraphActionNode> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1064–1079

```
1066 Если (!bIgnoreUIUpdate)
1068   Если (InSelectedItem.IsValid())
1070     Перебор — for (auto TileViewPair : TreeTileViewMap)
1072       Если (TileViewPair.Key != InSelectedItem->GetParentNode())
1073         Вызывает TileViewPair.Value->ClearSelection()
1075     Вызывает TreeView->ClearSelection()
1077   Вызывает HandleSelection(InSelectedItem, SelectInfo)
```

<a id="sym-820309"></a>

## STG_ActionMenuTileView::GetSelectedItems

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1081 · function

```
TArray<TSharedPtr<FGraphActionNode>> STG_ActionMenuTileView::GetSelectedItems() const
```

AST · строки 1081–1092

```
1083 Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedItems;
1084 Перебор — for (auto TileViewPair : TreeTileViewMap)
1086   Перебор — for (auto SelectedItem : TileViewPair.Value->GetSelectedItems())
1088     Вызывает SelectedItems.Add(SelectedItem)
1091 Возвращает SelectedItems
```

<a id="sym-820310"></a>

## STG_ActionMenuTileView::OnItemDoubleClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1094 · function

```
void STG_ActionMenuTileView::OnItemDoubleClicked(TSharedPtr<FGraphActionNode> InClickedItem)
```

AST · строки 1094–1107

```
1096 Если (InClickedItem.IsValid() && !bIgnoreUIUpdate)
1098   Если (InClickedItem->IsActionNode())
1100     Вызывает OnActionDoubleClicked.ExecuteIfBound({InClickedItem->Action})
1102   Иначе
1102     Если (InClickedItem->Children.Num())
1104       Вызывает TreeView->SetItemExpansion(InClickedItem, !TreeView->IsItemExpanded(InClickedItem))
```

<a id="sym-820311"></a>

## STG_ActionMenuTileView::OnItemDragDetected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1109 · function

```
FReply STG_ActionMenuTileView::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1109–1140

```
1112 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1114   Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectedNodes = GetSelectedItems();
1115   Если (SelectedNodes.Num() > 0)
1117     Объявляет — TSharedPtr<FGraphActionNode> Node = SelectedNodes[0];
1119     Если (Node.IsValid() && Node->IsCategoryNode())
1121       Если (OnCategoryDragged.IsBound())
1123         Возвращает OnCategoryDragged.Execute(Node->GetCategoryPath(), MouseEvent)
1127     Иначе
1129       Если (OnActionDragged.IsBound())
1131         Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > Actions;
1132         Вызывает GetSelectedActions(Actions)
1133         Возвращает OnActionDragged.Execute(Actions, MouseEvent)
1139 Возвращает FReply::Unhandled()
```

<a id="sym-820312"></a>

## STG_ActionMenuTileView::OnMouseButtonDownEvent

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1142 · function

```
bool STG_ActionMenuTileView::OnMouseButtonDownEvent(TWeakPtr<FEdGraphSchemaAction> InAction)
```

AST · строки 1142–1166

```
1144 Объявляет — bool bResult = false;
1145 Если ((!bIgnoreUIUpdate) && InAction.IsValid())
1147   Объявляет — TArray< TSharedPtr<FGraphActionNode> > SelectionList = GetSelectedItems();
1148   Объявляет — TSharedPtr<FGraphActionNode> SelectedNode;
1149   Если (SelectionList.Num() == 1)
1151     Записывает в SelectedNode значение SelectionList[0]
1153   Иначе
1153     Если (FilteredActionNodes.Num() == 1)
1155       Записывает в SelectedNode значение FilteredActionNodes[0]
1157   Если (SelectedNode.IsValid() && SelectedNode->HasValidAction())
1159     Если (SelectedNode->GetPrimaryAction().Get() == InAction.Pin().Get())
1161       Записывает в bResult значение HandleSelection(SelectedNode, ESelectInfo::OnMouseClick)
1165 Возвращает bResult
```

<a id="sym-820313"></a>

## STG_ActionMenuTileView::OnKeyDown

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1168 · function

```
FReply STG_ActionMenuTileView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 1168–1229

```
1170 Объявляет — int32 SelectionDelta = 0;
1173 Если (KeyEvent.GetKey() == EKeys::Escape)
1175   Вызывает FSlateApplication::Get().DismissAllMenus()
1176   Возвращает FReply::Handled()
1178 Иначе
1178   Если ((KeyEvent.GetKey() == EKeys::Enter) && !bIgnoreUIUpdate)
1180     Возвращает TryToSpawnActiveSuggestion() ? FReply::Handled() : FReply::Unhandled()
1182   Иначе
1182     Если (!FilterTextBox->GetText().IsEmpty())
1185       Если (FilteredActionNodes.Num() == 0)
1187         Возвращает FReply::Unhandled()
1190       Если (KeyEvent.GetKey() == EKeys::Up)
1192         Записывает в SelectedSuggestion значение FMath::Max(0, SelectedSuggestion - 1)
1194       Иначе
1194         Если (KeyEvent.GetKey() == EKeys::Down)
1196           Записывает в SelectedSuggestion значение FMath::Min(FilteredActionNodes.Num() - 1, SelectedSuggestion + 1)
1198         Иначе
1198           Если (KeyEvent.GetKey() == EKeys::PageUp)
1200             Объявляет — const int32 NumItemsInAPage = 15;
1201             Записывает в SelectedSuggestion значение FMath::Max(0, SelectedSuggestion - NumItemsInAPage)
1203           Иначе
1203             Если (KeyEvent.GetKey() == EKeys::PageDown)
1205               Объявляет — const int32 NumItemsInAPage = 15;
1206               Записывает в SelectedSuggestion значение FMath::Min(FilteredActionNodes.Num() - 1, SelectedSuggestion + NumItemsInAPage)
1208             Иначе
1208               Если (KeyEvent.GetKey() == EKeys::Home && KeyEvent.IsControlDown())
1210                 Записывает в SelectedSuggestion значение 0
1212               Иначе
1212                 Если (KeyEvent.GetKey() == EKeys::End && KeyEvent.IsControlDown())
1214                   Записывает в SelectedSuggestion значение FilteredActionNodes.Num() - 1
1216                 Иначе
1218                   Возвращает FReply::Unhandled()
1221       Вызывает MarkActiveSuggestion()
1222       Возвращает FReply::Handled()
1224     Иначе
1227       Возвращает TreeView->OnKeyDown(FindChildGeometry(MyGeometry, TreeView.ToSharedRef()), KeyEvent)
```

<a id="sym-820314"></a>

## STG_ActionMenuTileView::MarkActiveSuggestion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1231 · function

```
void STG_ActionMenuTileView::MarkActiveSuggestion()
```

AST · строки 1231–1246

```
1233 Объявляет — TGuardValue<bool> PreventSelectionFromTriggeringCommit(bIgnoreUIUpdate, true);
1235 Если (SelectedSuggestion >= 0)
1237   Объявляет — TSharedPtr<FGraphActionNode>& ActionToSelect = FilteredActionNodes[SelectedSuggestion];
1239   Вызывает TreeView->SetSelection(ActionToSelect)
1240   Вызывает TreeView->RequestScrollIntoView(ActionToSelect)
1242 Иначе
1244   Вызывает TreeView->ClearSelection()
```

<a id="sym-820315"></a>

## STG_ActionMenuTileView::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1248 · function

```
void STG_ActionMenuTileView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1248–1255

```
1250 Цикл — for (int32 CurTypeIndex = 0; CurTypeIndex < AllActions->GetNumActions(); ++CurTypeIndex)
1252   Объявляет — TSharedPtr<FEdGraphSchemaAction>& Action = AllActions->GetSchemaAction(CurTypeIndex);
1253   Вызывает Action->AddReferencedObjects(Collector)
```

<a id="sym-820316"></a>

## STG_ActionMenuTileView::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1257 · function

```
FString STG_ActionMenuTileView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STG_ActionMenuTileView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1257–1260

```
1259 Возвращает TEXT("STG_ActionMenuTileView")
```

<a id="sym-820317"></a>

## STG_ActionMenuTileView::HandleSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1262 · function

```
bool STG_ActionMenuTileView::HandleSelection(TSharedPtr<FGraphActionNode> & InSelectedItem,ESelectInfo::Type InSelectionType)
```

AST · строки 1262–1279

```
1264 Объявляет — bool bResult = false;
1265 Если (OnActionSelected.IsBound())
1267   Если (InSelectedItem.IsValid() && InSelectedItem->IsActionNode())
1269     Вызывает OnActionSelected.Execute({InSelectedItem->Action}, InSelectionType)
1270     Записывает в bResult значение true
1272   Иначе
1274     Вызывает OnActionSelected.Execute(TArray< TSharedPtr<FEdGraphSchemaAction> >(), InSelectionType)
1275     Записывает в bResult значение true
1278 Возвращает bResult
```

<a id="sym-820318"></a>

## STG_ActionMenuTileView::OnSetExpansionRecursive

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1281 · function

```
void STG_ActionMenuTileView::OnSetExpansionRecursive(TSharedPtr<FGraphActionNode> InTreeNode,bool bInIsItemExpanded)
```

AST · строки 1281–1292

```
1283 Если (InTreeNode.IsValid() && InTreeNode->Children.Num())
1285   Вызывает TreeView->SetItemExpansion(InTreeNode, bInIsItemExpanded)
1287   Перебор — for (TSharedPtr<FGraphActionNode> Child : InTreeNode->Children)
1289     Вызывает OnSetExpansionRecursive(Child, bInIsItemExpanded)
```

<a id="sym-820319"></a>

## STG_ActionMenuTileView::ScoreAndAddActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1294 · function

```
STG_ActionMenuTileView::FScoreResults STG_ActionMenuTileView::ScoreAndAddActions(int32 StartingIndex)
```

AST · строки 1294–1373

```
1297 Объявляет — FString TrimmedFilterString = FText::TrimPrecedingAndTrailing(GetFilterText()).ToString();
1300 Записывает в LastUsedFilterText значение TrimmedFilterString
1303 Объявляет — TArray<FString> FilterTerms;
1304 Вызывает TrimmedFilterString.ParseIntoArray(FilterTerms, TEXT(" "), true)
1305 Перебор — for (FString& String : FilterTerms)
1307   Записывает в String значение String.ToLower()
1311 Объявляет — TArray<FString> SanitizedFilterTerms;
1312 Цикл — for (int32 iFilters = 0; iFilters < FilterTerms.Num(); iFilters++)
1314   Объявляет — FString EachString = FName::NameToDisplayString(FilterTerms[iFilters], false);
1315   Записывает в EachString значение EachString.Replace(TEXT(" "), TEXT(""))
1316   Вызывает SanitizedFilterTerms.Add(EachString)
1318 Вызывает ensure(SanitizedFilterTerms.Num() == FilterTerms.Num())
1320 Объявляет — const bool bRequiresFiltering = FilterTerms.Num() > 0;
1321 Объявляет — float BestMatchCount = SelectedSuggestionScore;
1322 Объявляет — int32 BestMatchIndex = SelectedSuggestionSourceIndex;
1325 Объявляет — const UEdGraphSchema* ActionSchema = GraphObj ? GraphObj->GetSchema() : GetDefault<UEdGraphSchema>();
1326 Вызывает check(ActionSchema)
1328 Объявляет — bool bIsPartialBuild = StartingIndex != INDEX_NONE;
1329 Объявляет — const int32 NumActions = AllActions->GetNumActions();
1330 Цикл — for (int32 CurTypeIndex = bIsPartialBuild ? StartingIndex : 0; CurTypeIndex < NumActions; ++CurTypeIndex)
1332   Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = AllActions->GetSchemaAction(CurTypeIndex);
1335   Объявляет — bool bShowAction = true;
1336   Объявляет — float EachWeight = TNumericLimits<float>::Lowest();
1338   Объявляет — const FString& SearchText = CurrentAction->GetFullSearchText();
1339   Цикл — for (int32 FilterIndex = 0; (FilterIndex < FilterTerms.Num()) && bShowAction; ++FilterIndex)
1341     Объявляет — const bool bMatchesTerm = (SearchText.Contains(FilterTerms[FilterIndex], ESearchCase::CaseSensitive) || (SearchText.Contains(SanitizedFilterTerms[FilterIndex], ESearchCase::CaseSensitive) == true));
1342     Записывает в bShowAction значение bMatchesTerm
1345   Если (!bShowAction)
1347     Переходит к следующей итерации — continue;
1350   Если (bRequiresFiltering)
1353     Записывает в EachWeight значение ActionSchema->GetActionFilteredWeight(*CurrentAction, FilterTerms, SanitizedFilterTerms, DraggedFromPins)
1355     Если (EachWeight > BestMatchCount)
1357       Записывает в BestMatchCount значение EachWeight
1358       Записывает в BestMatchIndex значение CurTypeIndex
1362   Если (bIsPartialBuild)
1364     Вызывает FilteredRootAction->AddChildAlphabetical(CurrentAction)
1366   Иначе
1368     Вызывает FilteredRootAction->AddChild(CurrentAction)
1372 Возвращает { BestMatchIndex, BestMatchCount }
```

<a id="sym-820320"></a>

## STG_ActionMenuTileView::UpdateActiveSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.cpp, строка 1375 · function

```
void STG_ActionMenuTileView::UpdateActiveSelection(STG_ActionMenuTileView::FScoreResults ForResults)
```

AST · строки 1375–1414

```
1377 Объявляет — int32 BestMatchIndex = ForResults.BestMatchIndex;
1378 Объявляет — float BestMatchCount = ForResults.BestMatchScore;
1380 Вызывает FilteredActionNodes.Reset()
1381 Вызывает FilteredRootAction->GetLeafNodes(FilteredActionNodes)
1384 Если (BestMatchIndex != INDEX_NONE)
1386   Объявляет — TSharedPtr<FEdGraphSchemaAction>& Action = AllActions->GetSchemaAction(BestMatchIndex);
1387   Если (Action.IsValid() == true)
1389     Цикл — for (int32 iNode = 0; iNode < FilteredActionNodes.Num(); iNode++)
1391       Если (FilteredActionNodes[iNode].Get()->GetPrimaryAction() == Action)
1393         Записывает в SelectedSuggestion значение iNode
1394         Записывает в SelectedSuggestionScore значение BestMatchCount
1395         Записывает в SelectedSuggestionSourceIndex значение BestMatchIndex
1402 Если ((SelectedSuggestion >= 0) && (FilteredActionNodes.Num() > 0))
1405   Записывает в SelectedSuggestion значение FMath::Clamp<int32>(SelectedSuggestion, 0, FilteredActionNodes.Num() - 1)
1406   Вызывает MarkActiveSuggestion()
1408 Иначе
1410   Записывает в SelectedSuggestionScore значение TNumericLimits<float>::Lowest()
1411   Записывает в SelectedSuggestionSourceIndex значение INDEX_NONE
1412   Записывает в SelectedSuggestion значение INDEX_NONE
```

<a id="sym-820321"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 61 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnCreateWidgetForAction,FCreateWidgetForActionData * const)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnCreateWidgetForAction,FCreateWidgetForActionData * const). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-820322"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 63 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SExpanderArrow>,FOnCreateCustomRowExpander,FCustomExpanderData const &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SExpanderArrow>,FOnCreateCustomRowExpander,FCustomExpanderData const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-820323"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 65 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_TwoParams(FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActionSelected,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-820324"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 67 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_OneParam(FOnActionDoubleClicked,const TArray<TSharedPtr<FEdGraphSchemaAction>> &)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActionDoubleClicked,const TArray<TSharedPtr<FEdGraphSchemaAction>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-820325"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 69 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnActionDragged,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,const FPointerEvent &)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnActionDragged,const TArray<TSharedPtr<FEdGraphSchemaAction>> &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-820326"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 71 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnCategoryDragged,const FText &,const FPointerEvent &)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnCategoryDragged,const FText &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-820327"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 73 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_OneParam(FOnCollectAllActions,FGraphActionListBuilderBase &)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectAllActions,FGraphActionListBuilderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-820328"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 75 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_OneParam(FOnCollectStaticSections,TArray<int32> &)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectStaticSections,TArray<int32> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-820329"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 79 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanRenameSelectedAction,TWeakPtr<FGraphActionNode>)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanRenameSelectedAction,TWeakPtr<FGraphActionNode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-820330"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 81 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetSectionTitle,int32)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetSectionTitle,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-820331"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 83 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IToolTip>,FGetSectionToolTip,int32)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IToolTip>,FGetSectionToolTip,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-820332"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 85 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FGetSectionWidget,TSharedRef<SWidget>,int32)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetSectionWidget,TSharedRef<SWidget>,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-820333"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 87 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal(FText,FGetFilterText)
```

Явное объявление · строки 87–87

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetFilterText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-820334"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 89 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnActionMatchesName,FEdGraphSchemaAction *,const FName &)
```

Явное объявление · строки 89–89

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnActionMatchesName,FEdGraphSchemaAction *,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-820335"></a>

## STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 91 · prototype

```
STG_ActionMenuTileView::DECLARE_DELEGATE_RetVal(TSharedRef<FGraphActionListBuilderBase>,FOnGetActionList)
```

Явное объявление · строки 91–91

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FGraphActionListBuilderBase>,FOnGetActionList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-820336"></a>

## STG_ActionMenuTileView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 93 · function

```
STG_ActionMenuTileView::SLATE_BEGIN_ARGS(STG_ActionMenuTileView)
```

AST · строки 93–101

```
94 Инициализирует — : _AutoExpandActionMenu(false) , _AlphaSortItems(true) , _SortItemsRecursively(true) , _ShowFilterTextBox(true) , _UseSectionStyling(false) , _bAllowPreselectedItemActivation(false) , _GraphObj(nullptr)
101 Пустое тело функции.
```

<a id="sym-820337"></a>

## STG_ActionMenuTileView::SLATE_EVENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 103 · prototype

```
STG_ActionMenuTileView::SLATE_EVENT(FOnActionSelected,OnActionSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-820338"></a>

## STG_ActionMenuTileView::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 134 · prototype

```
void STG_ActionMenuTileView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0821.md#sym-820315)

Комментарий исходника

```
FGCObject override
```

<a id="sym-820339"></a>

## STG_ActionMenuTileView::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 135 · prototype

```
FString STG_ActionMenuTileView::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820316)

<a id="sym-820340"></a>

## STG_ActionMenuTileView::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 136 · prototype

```
void STG_ActionMenuTileView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0821.md#sym-820301)

<a id="sym-820341"></a>

## STG_ActionMenuTileView::RefreshAllActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 143 · prototype

```
void STG_ActionMenuTileView::RefreshAllActions(bool bPreserveExpansion,bool bHandleOnSelectionEvent=true)
```

[Разбор связанной реализации](symbols-0821.md#sym-820277)

Комментарий исходника

```
Refreshes the actions that this widget should display

@param bPreserveExpansion		TRUE if the expansion state of the tree should be preserved
@param bHandleOnSelectionEvent		TRUE if the item should be selected and any actions that occur with selection will be handled. FALSE and only selection will occur
```

<a id="sym-820342"></a>

## STG_ActionMenuTileView::GetSectionExpansion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 146 · prototype

```
void STG_ActionMenuTileView::GetSectionExpansion(TMap<int32,bool> & SectionExpansion) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820278)

Комментарий исходника

```
Returns a map of all top level sections and their current expansion state.
```

<a id="sym-820343"></a>

## STG_ActionMenuTileView::SetSectionExpansion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 149 · prototype

```
void STG_ActionMenuTileView::SetSectionExpansion(const TMap<int32,bool> & SectionExpansion)
```

[Разбор связанной реализации](symbols-0821.md#sym-820279)

Комментарий исходника

```
Sets the sections to be expanded of all top level sections.
```

<a id="sym-820344"></a>

## STG_ActionMenuTileView::CalculateFillScale

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 151 · prototype

```
void STG_ActionMenuTileView::CalculateFillScale(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-0821.md#sym-820302)

<a id="sym-820345"></a>

## STG_ActionMenuTileView::GetTileViewItemWidth

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 153 · prototype

```
float STG_ActionMenuTileView::GetTileViewItemWidth() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820303)

<a id="sym-820346"></a>

## STG_ActionMenuTileView::OnKeyDown

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 230 · prototype

```
FReply STG_ActionMenuTileView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0821.md#sym-820313)

Комментарий исходника

```
SWidget interface
```

<a id="sym-820347"></a>

## STG_ActionMenuTileView::GetFilterTextBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 234 · prototype

```
TSharedRef<SEditableTextBox> STG_ActionMenuTileView::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0821.md#sym-820280)

Комментарий исходника

```
Get filter text box widget
```

<a id="sym-820348"></a>

## STG_ActionMenuTileView::GetSelectedActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 237 · prototype

```
void STG_ActionMenuTileView::GetSelectedActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutSelectedActions) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820281)

Комментарий исходника

```
Get action that is currently selected
```

<a id="sym-820349"></a>

## STG_ActionMenuTileView::OnRequestRenameOnActionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 240 · prototype

```
void STG_ActionMenuTileView::OnRequestRenameOnActionNode()
```

[Разбор связанной реализации](symbols-0821.md#sym-820282)

Комментарий исходника

```
Initiates a rename on the selected action node, if possible
```

<a id="sym-820350"></a>

## STG_ActionMenuTileView::CanRequestRenameOnActionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 243 · prototype

```
bool STG_ActionMenuTileView::CanRequestRenameOnActionNode() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820283)

Комментарий исходника

```
Queries if a rename on the selected action node is possible
```

<a id="sym-820351"></a>

## STG_ActionMenuTileView::GetSelectedCategoryName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 246 · prototype

```
FString STG_ActionMenuTileView::GetSelectedCategoryName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820284)

Комментарий исходника

```
Get category that is currently selected
```

<a id="sym-820352"></a>

## STG_ActionMenuTileView::GetSelectedCategorySubActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 249 · prototype

```
void STG_ActionMenuTileView::GetSelectedCategorySubActions(TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820285)

Комментарий исходника

```
Get category child actions that is currently selected
```

<a id="sym-820353"></a>

## STG_ActionMenuTileView::GetCategorySubActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 252 · prototype

```
void STG_ActionMenuTileView::GetCategorySubActions(TWeakPtr<FGraphActionNode> InAction,TArray<TSharedPtr<FEdGraphSchemaAction>> & OutActions) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820286)

Комментарий исходника

```
Get category child actions for the passed in action
```

<a id="sym-820354"></a>

## STG_ActionMenuTileView::SelectItemByName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 263 · prototype

```
bool STG_ActionMenuTileView::SelectItemByName(const FName & ItemName,ESelectInfo::Type SelectInfo=ESelectInfo::Direct,int32 SectionId=INDEX_NONE,bool bIsCategory=false)
```

[Разбор связанной реализации](symbols-0821.md#sym-820287)

Комментарий исходника

```
Selects an non-creation item in the list, searching by FName, deselects if name is none

@param	ItemName		The name of the item to select
@param	SelectInfo		The selection type
@param	SectionId		If known, the section Id to restrict the selection to, useful in the case of categories where they can exist multiple times
@param	bIsCategory		TRUE if the selection is a category, categories obey different rules and it's hard to re-select properly without this knowledge
@return					TRUE if the item was successfully selected or the tree cleared, FALSE if unsuccessful
```

<a id="sym-820355"></a>

## STG_ActionMenuTileView::ExpandCategory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 266 · prototype

```
void STG_ActionMenuTileView::ExpandCategory(const FText & CategoryName)
```

[Разбор связанной реализации](symbols-0821.md#sym-820288)

Комментарий исходника

```
Expands any category with the associated name
```

<a id="sym-820356"></a>

## STG_ActionMenuTileView::OnMouseButtonDownEvent

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 269 · prototype

```
bool STG_ActionMenuTileView::OnMouseButtonDownEvent(TWeakPtr<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-0821.md#sym-820312)

Комментарий исходника

```
Handler for mouse button going down
```

<a id="sym-820357"></a>

## STG_ActionMenuTileView::UpdateForNewActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 272 · prototype

```
void STG_ActionMenuTileView::UpdateForNewActions(int32 IdxStart)
```

[Разбор связанной реализации](symbols-0821.md#sym-820291)

Комментарий исходника

```
Updates the displayed list starting from IdxStart, useful for async building the display list of actions
```

<a id="sym-820358"></a>

## STG_ActionMenuTileView::GenerateFilteredItems

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 274 · prototype

```
void STG_ActionMenuTileView::GenerateFilteredItems(bool bPreserveExpansion)
```

[Разбор связанной реализации](symbols-0821.md#sym-820292)

Комментарий исходника

```
Regenerated filtered results (FilteredRootAction and FilteredActionNodes) based on filter text
```

<a id="sym-820359"></a>

## STG_ActionMenuTileView::GetFilterText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 281 · prototype

```
FText STG_ActionMenuTileView::GetFilterText() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820306)

Комментарий исходника

```
Get current filter text
```

<a id="sym-820360"></a>

## STG_ActionMenuTileView::MarkActiveSuggestion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 284 · prototype

```
void STG_ActionMenuTileView::MarkActiveSuggestion()
```

[Разбор связанной реализации](symbols-0821.md#sym-820314)

Комментарий исходника

```
Change the selection to reflect the active suggestion
```

<a id="sym-820361"></a>

## STG_ActionMenuTileView::TryToSpawnActiveSuggestion

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 287 · prototype

```
bool STG_ActionMenuTileView::TryToSpawnActiveSuggestion()
```

[Разбор связанной реализации](symbols-0821.md#sym-820297)

Комментарий исходника

```
Try to spawn the node reflected by the active suggestion
```

<a id="sym-820362"></a>

## STG_ActionMenuTileView::ShouldExpandNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 290 · prototype

```
bool STG_ActionMenuTileView::ShouldExpandNodes() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820293)

Комментарий исходника

```
Returns true if the tree should be autoexpanded
```

<a id="sym-820363"></a>

## STG_ActionMenuTileView::CanRenameNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 293 · prototype

```
bool STG_ActionMenuTileView::CanRenameNode(TWeakPtr<FGraphActionNode> InNode) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820294)

Комментарий исходника

```
Checks if the passed in node is safe for renaming
```

<a id="sym-820364"></a>

## STG_ActionMenuTileView::OnFilterTextChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 298 · prototype

```
void STG_ActionMenuTileView::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0821.md#sym-820295)

Комментарий исходника

```
Called when filter text changes
```

<a id="sym-820365"></a>

## STG_ActionMenuTileView::OnFilterTextCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 300 · prototype

```
void STG_ActionMenuTileView::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0821.md#sym-820296)

Комментарий исходника

```
Called when enter is hit in search box
```

<a id="sym-820366"></a>

## STG_ActionMenuTileView::OnGetChildrenForCategory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 302 · prototype

```
void STG_ActionMenuTileView::OnGetChildrenForCategory(TSharedPtr<FGraphActionNode> InItem,TArray<TSharedPtr<FGraphActionNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0821.md#sym-820298)

Комментарий исходника

```
Get children
```

<a id="sym-820367"></a>

## STG_ActionMenuTileView::MakeWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 304 · prototype

```
TSharedRef<ITableRow> STG_ActionMenuTileView::MakeWidget(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bIsReadOnly,bool bMakeTiles)
```

[Разбор связанной реализации](symbols-0821.md#sym-820299)

Комментарий исходника

```
Create widget for the supplied node
```

<a id="sym-820368"></a>

## STG_ActionMenuTileView::GenerateChildForTree

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 306 · prototype

```
TSharedRef<ITableRow> STG_ActionMenuTileView::GenerateChildForTree(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bIsReadOnly)
```

[Разбор связанной реализации](symbols-0821.md#sym-820304)

Комментарий исходника

```
Create the widget for the Child node of the Tree hooked up with treeview
```

<a id="sym-820369"></a>

## STG_ActionMenuTileView::GenerateTileForChildItem

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 308 · prototype

```
TSharedRef<ITableRow> STG_ActionMenuTileView::GenerateTileForChildItem(TSharedPtr<FGraphActionNode> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0821.md#sym-820305)

Комментарий исходника

```
Create the widget for the child of tile view inside the tree's category node, hooked up with tile view of each category node
```

<a id="sym-820370"></a>

## STG_ActionMenuTileView::OnItemSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 315 · prototype

```
void STG_ActionMenuTileView::OnItemSelected(TSharedPtr<FGraphActionNode> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0821.md#sym-820307)

Комментарий исходника

```
Called when tree item is selected

@param	InSelectedItem	The action node that is being selected
@param	SelectInfo		Selection type - Only OnMouseClick and OnKeyPress will trigger a call to HandleSelection
```

<a id="sym-820371"></a>

## STG_ActionMenuTileView::OnTileItemSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 322 · prototype

```
void STG_ActionMenuTileView::OnTileItemSelected(TSharedPtr<FGraphActionNode> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0821.md#sym-820308)

Комментарий исходника

```
Called when Tile view item is selected

@param	InSelectedItem	The action node that is being selected
@param	SelectInfo		Selection type - Only OnMouseClick and OnKeyPress will trigger a call to HandleSelection
```

<a id="sym-820372"></a>

## STG_ActionMenuTileView::GetSelectedItems

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 324 · prototype

```
TArray<TSharedPtr<FGraphActionNode>> STG_ActionMenuTileView::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820309)

<a id="sym-820373"></a>

## STG_ActionMenuTileView::HandleSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 332 · prototype

```
bool STG_ActionMenuTileView::HandleSelection(TSharedPtr<FGraphActionNode> & InSelectedItem,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0821.md#sym-820317)

Комментарий исходника

```
Executes the selection delegate providing it has been bound, and the provided action node given is valid and is an action node

@param InselectedItem	The graph action node selected

@return true if item selection delegate was executed
```

<a id="sym-820374"></a>

## STG_ActionMenuTileView::OnItemDoubleClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 335 · prototype

```
void STG_ActionMenuTileView::OnItemDoubleClicked(TSharedPtr<FGraphActionNode> InClickedItem)
```

[Разбор связанной реализации](symbols-0821.md#sym-820310)

Комментарий исходника

```
Called when tree item is double clicked
```

<a id="sym-820375"></a>

## STG_ActionMenuTileView::OnItemDragDetected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 337 · prototype

```
FReply STG_ActionMenuTileView::OnItemDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0821.md#sym-820311)

Комментарий исходника

```
Called when tree item dragged
```

<a id="sym-820376"></a>

## STG_ActionMenuTileView::OnNameTextCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 339 · prototype

```
void STG_ActionMenuTileView::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit,TWeakPtr<FGraphActionNode> InAction)
```

Комментарий исходника

```
Callback when rename text is committed
```

<a id="sym-820377"></a>

## STG_ActionMenuTileView::OnItemScrolledIntoView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 341 · prototype

```
void STG_ActionMenuTileView::OnItemScrolledIntoView(TSharedPtr<FGraphActionNode> InActionNode,const TSharedPtr<ITableRow> & InWidget)
```

Комментарий исходника

```
Handler for when an item has scrolled into view after having been requested to do so
```

<a id="sym-820378"></a>

## STG_ActionMenuTileView::OnSetExpansionRecursive

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 343 · prototype

```
void STG_ActionMenuTileView::OnSetExpansionRecursive(TSharedPtr<FGraphActionNode> InTreeNode,bool bInIsItemExpanded)
```

[Разбор связанной реализации](symbols-0821.md#sym-820318)

Комментарий исходника

```
Callback for expanding tree items recursively
```

<a id="sym-820379"></a>

## STG_ActionMenuTileView::ScoreAndAddActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 350 · prototype

```
FScoreResults STG_ActionMenuTileView::ScoreAndAddActions(int32 StartingIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0821.md#sym-820319)

<a id="sym-820380"></a>

## STG_ActionMenuTileView::UpdateActiveSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_ActionMenuTileView.h, строка 352 · prototype

```
void STG_ActionMenuTileView::UpdateActiveSelection(FScoreResults ForResults)
```

Комментарий исходника

```
Helper function to update the active selection after updating the displayed tree
```

<a id="sym-820381"></a>

## STG_GraphActionMenu::~STG_GraphActionMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.cpp, строка 22 · function

```
STG_GraphActionMenu::~STG_GraphActionMenu()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-820382"></a>

## STG_GraphActionMenu::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.cpp, строка 27 · function

```
void STG_GraphActionMenu::Construct(const FArguments & InArgs)
```

AST · строки 27–71

```
29 Записывает в this->GraphObj значение InArgs._GraphObj
30 Записывает в this->bSpwanOnSelect значение InArgs._bSpwanOnSelect
31 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
32 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
33 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
34 Записывает в this->AutoExpandActionMenu значение InArgs._AutoExpandActionMenu
36 Объявляет — FLinearColor FillColor = UTG_EdGraphSchema::NodeBodyColor;
38 Если (bSpwanOnSelect)
40   Записывает в Brush значение *FTG_Style::Get().GetBrush("TG.Palette.Background")
41   Записывает в Brush.OutlineSettings.Color значение FSlateColor(FillColor * UTG_EdGraphSchema::NodeOutlineColorMultiplier)
43 Иначе
45   Записывает в Brush значение *FCoreStyle::Get().GetBrush("WhiteBrush")
46   Записывает в Brush.OutlineSettings.Color значение FSlateColor(FillColor)
50 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(&Brush) .BorderBackgroundColor(FillColor) .Padding(2) [ // Achieving fixed width by nesting items within a fixed width box. SNew(SBox) .WidthOverride(400) .HeightOverride(400) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &STG_GraphActionMenu::OnActionSelected) .OnCollectAllActions(this, &STG_GraphActionMenu::CollectAllActions) .OnCreateWidgetForAction(this, &STG_GraphActionMenu::OnCreateWidgetForAction) .AutoExpandActionMenu(AutoExpandActionMenu) .DraggedFromPins(DraggedFromPins) .OnActionDragged(InArgs._OnActionDragged) .GraphObj(GraphObj) .DefaultRowExpanderBaseIndentLevel(10) ] ])
```

<a id="sym-820383"></a>

## STG_GraphActionMenu::CollectAllActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.cpp, строка 73 · function

```
void STG_GraphActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 73–88

```
76 Объявляет — FGraphContextMenuBuilder ContextMenuBuilder(GraphObj);
77 Если (DraggedFromPins.Num() > 0)
79   Записывает в ContextMenuBuilder.FromPin значение DraggedFromPins[0]
83 Вызывает GraphObj->GetSchema()->GetGraphContextActions(ContextMenuBuilder)
87 Вызывает OutAllActions.Append(ContextMenuBuilder)
```

<a id="sym-820384"></a>

## STG_GraphActionMenu::OnCreateWidgetForAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.cpp, строка 90 · function

```
TSharedRef<SWidget> STG_GraphActionMenu::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 90–99

```
92 Если (!bSpwanOnSelect)
95   Вызывает InCreateData->MouseButtonDownDelegate.Unbind()
98 Возвращает SNew(STG_PaletteItem, InCreateData)
```

<a id="sym-820385"></a>

## STG_GraphActionMenu::GetFilterTextBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.cpp, строка 101 · function

```
TSharedRef<SEditableTextBox> STG_GraphActionMenu::GetFilterTextBox()
```

Возвращает результат GraphActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает GraphActionMenu->GetFilterTextBox()
```

<a id="sym-820386"></a>

## STG_GraphActionMenu::OnActionSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.cpp, строка 107 · function

```
void STG_GraphActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

AST · строки 107–132

```
109 Если (bSpwanOnSelect && (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedAction.Num() == 0))
111   Объявляет — bool bDoDismissMenus = true;
113   Если (GraphObj != NULL)
115     Цикл — for (int32 ActionIndex = 0; ActionIndex < SelectedAction.Num(); ActionIndex++)
117       Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedAction[ActionIndex];
119       Если (CurrentAction.IsValid())
121         Если (bDoDismissMenus)
123           Вызывает FSlateApplication::Get().DismissAllMenus()
124           Записывает в bDoDismissMenus значение false
127         Вызывает CurrentAction->PerformAction(GraphObj, DraggedFromPins, NewNodePosition)
```

<a id="sym-820387"></a>

## STG_GraphActionMenu::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.h, строка 31 · function

```
STG_GraphActionMenu::SLATE_BEGIN_ARGS(STG_GraphActionMenu)
```

AST · строки 31–36

```
32 Инициализирует — : _GraphObj(static_cast<UEdGraph*>(NULL)) , _bSpwanOnSelect(true) , _NewNodePosition(FVector2D::ZeroVector) , _AutoExpandActionMenu(false)
36 Пустое тело функции.
```

<a id="sym-820388"></a>

## STG_GraphActionMenu::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.h, строка 38 · prototype

```
STG_GraphActionMenu::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-820389"></a>

## STG_GraphActionMenu::~STG_GraphActionMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.h, строка 52 · prototype

```
STG_GraphActionMenu::~STG_GraphActionMenu()
```

[Разбор связанной реализации](symbols-0821.md#sym-820381)

<a id="sym-820390"></a>

## STG_GraphActionMenu::GetFilterTextBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.h, строка 54 · prototype

```
TSharedRef<SEditableTextBox> STG_GraphActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0821.md#sym-820385)

<a id="sym-820391"></a>

## STG_GraphActionMenu::OnCreateWidgetForAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.h, строка 55 · prototype

```
TSharedRef<SWidget> STG_GraphActionMenu::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0821.md#sym-820384)

<a id="sym-820392"></a>

## STG_GraphActionMenu::OnActionSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.h, строка 75 · prototype

```
void STG_GraphActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0821.md#sym-820386)

<a id="sym-820393"></a>

## STG_GraphActionMenu::CollectAllActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/ActionMenuWidgets/STG_GraphActionMenu.h, строка 78 · prototype

```
void STG_GraphActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0821.md#sym-820383)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-820394"></a>

## STG_Blob::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.cpp, строка 12 · function

```
void STG_Blob::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-820395"></a>

## STG_Blob::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.cpp, строка 17 · function

```
FString STG_Blob::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STG_Blob". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("STG_Blob")
```

<a id="sym-820396"></a>

## STG_Blob::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.cpp, строка 23 · function

```
void STG_Blob::Construct(const FArguments & InArgs)
```

AST · строки 23–42

```
25 Записывает в BrushName значение InArgs._BrushName
26 Записывает в Brush значение MakeShareable( new FSlateDynamicImageBrush( (UTexture2D*) nullptr, FVector2D(InArgs._Width, InArgs._Height), //desiredSize, BrushName, FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), ESlateBrushTileType::NoTile, ESlateBrushImageType::Linear ) )
37 Объявляет — UMaterial* material = GetMaterial();
38 Записывает в BrushMaterial значение (UMaterialInstanceDynamic::Create(material, nullptr))
40 Записывает в Position значение FVector2D(100.0f, 100.0f)
41 Вызывает UpdateBlob(InArgs._Blob)
```

<a id="sym-820397"></a>

## STG_Blob::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.cpp, строка 44 · function

```
UMaterial * STG_Blob::GetMaterial()
```

AST · строки 44–47

```
46 Возвращает LoadObject<UMaterial>(nullptr, TEXT("/TextureGraph/Materials/Util/RoundedThumb"))
```

<a id="sym-820398"></a>

## STG_Blob::GetTextureFromBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.cpp, строка 49 · function

```
UTexture * STG_Blob::GetTextureFromBlob(BlobPtr InBlob)
```

AST · строки 49–76

```
51 Объявляет — UTexture* BlobTexture = nullptr;
53 Если (InBlob)
55   Вызывает check(InBlob->IsFinalised())
56   Объявляет — DeviceBufferPtr Buffer = InBlob->GetBufferRef().GetPtr();
57   Вызывает check(Buffer)
59   Объявляет — auto FXBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Buffer);
63   Если (FXBuffer)
65     Объявляет — auto Tex = FXBuffer->GetTexture();
66     Вызывает check(Tex)
67     Вызывает Tex->SetFilter(TextureFilter::TF_Nearest)
68     Записывает в BlobTexture значение Tex->GetTexture()
75 Возвращает BlobTexture
```

<a id="sym-820399"></a>

## STG_Blob::UpdateParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.cpp, строка 78 · function

```
void STG_Blob::UpdateParams(BlobPtr InBlob)
```

AST · строки 78–108

```
80 Объявляет — UTexture* BlobTexture = GetTextureFromBlob(InBlob);
83 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(BlobTexture);
84 Объявляет — UTextureRenderTarget2D* TextureRT2D = Cast<UTextureRenderTarget2D>(BlobTexture);
86 Объявляет — float ShowChecker = 1.0;
87 Если (BlobTexture)
89   Записывает в ShowChecker значение 0.0
90   Вызывает BrushMaterial->SetTextureParameterValue("ThumbTex", BlobTexture)
93 Объявляет — float SingleChannel = 0.0;
95 Если (Texture2D)
97   Записывает в SingleChannel значение GPixelFormats[Texture2D->GetPixelFormat()].NumComponents == 1 ? 1.0 : 0.0
100 Если (TextureRT2D)
102   Записывает в SingleChannel значение GPixelFormats[TextureRT2D->GetFormat()].NumComponents == 1 ? 1.0 : 0.0
105 Вызывает BrushMaterial->SetScalarParameterValue("ShowChecker", ShowChecker)
106 Вызывает BrushMaterial->SetScalarParameterValue("SingleChannel", SingleChannel)
107 Вызывает Brush->SetResourceObject(BrushMaterial)
```

<a id="sym-820400"></a>

## STG_Blob::UpdateBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.cpp, строка 110 · function

```
void STG_Blob::UpdateBlob(BlobPtr InBlob)
```

AST · строки 110–124

```
112 Вызывает UpdateParams(InBlob)
114 Объявляет — TSharedPtr<SOverlay> overlay;
115 Операция — ChildSlot [ SAssignNew(overlay, SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(Brush.Get()) ] ]
```

<a id="sym-820401"></a>

## STG_Blob::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 17 · function

```
STG_Blob::SLATE_BEGIN_ARGS(STG_Blob)
```

AST · строки 17–22

```
18 Инициализирует — :_Blob(nullptr) ,_BrushName("Blob") ,_Width(RenderMaterial_Thumbnail::GThumbWidth) ,_Height(RenderMaterial_Thumbnail::GThumbHeight)
22 Пустое тело функции.
```

<a id="sym-820402"></a>

## STG_Blob::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 24 · prototype

```
STG_Blob::SLATE_ARGUMENT(TiledBlobPtr,Blob)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-820403"></a>

## STG_Blob::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 31 · prototype

```
FString STG_Blob::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820395)

<a id="sym-820404"></a>

## STG_Blob::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 34 · prototype

```
void STG_Blob::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0821.md#sym-820396)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-820405"></a>

## STG_Blob::UpdateBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 36 · prototype

```
void STG_Blob::UpdateBlob(BlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0821.md#sym-820400)

<a id="sym-820406"></a>

## STG_Blob::UpdateParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 37 · prototype

```
void STG_Blob::UpdateParams(BlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0821.md#sym-820399)

<a id="sym-820407"></a>

## STG_Blob::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 38 · prototype

```
UMaterial * STG_Blob::GetMaterial()
```

[Разбор связанной реализации](symbols-0821.md#sym-820397)

<a id="sym-820408"></a>

## STG_Blob::GetTextureFromBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_Blob.h, строка 39 · prototype

```
UTexture * STG_Blob::GetTextureFromBlob(BlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0821.md#sym-820398)

<a id="sym-820409"></a>

## STG_HistogramBlob::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.cpp, строка 14 · function

```
void STG_HistogramBlob::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-820410"></a>

## STG_HistogramBlob::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.cpp, строка 19 · function

```
FString STG_HistogramBlob::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STG_HistogramBlob". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает TEXT("STG_HistogramBlob")
```

<a id="sym-820411"></a>

## STG_HistogramBlob::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.cpp, строка 24 · function

```
void STG_HistogramBlob::Construct(const FArguments & InArgs)
```

AST · строки 24–37

```
26 Объявляет — auto BlobArgs = STG_Blob::FArguments();
27 Записывает в BlobArgs._Height значение InArgs._Height
28 Записывает в BlobArgs._Width значение InArgs._Width
29 Записывает в BlobArgs._Blob значение InArgs._HistogramResult
30 Записывает в BlobArgs._BrushName значение InArgs._BrushName
33 Записывает в Curves значение InArgs._Curves
35 Вызывает STG_Blob::Construct(BlobArgs)
36 Вызывает Clear()
```

<a id="sym-820412"></a>

## STG_HistogramBlob::Clear

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.cpp, строка 39 · function

```
void STG_HistogramBlob::Clear()
```

AST · строки 39–46

```
42 Операция — ChildSlot [ SNew( SOverlay) ]
```

<a id="sym-820413"></a>

## STG_HistogramBlob::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.cpp, строка 48 · function

```
UMaterial * STG_HistogramBlob::GetMaterial()
```

AST · строки 48–51

```
50 Возвращает LoadObject<UMaterial>(nullptr, TEXT("/TextureGraph/Materials/Util/HistogramView"))
```

<a id="sym-820414"></a>

## STG_HistogramBlob::UpdateParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.cpp, строка 53 · function

```
void STG_HistogramBlob::UpdateParams(BlobPtr InBlob)
```

AST · строки 53–79

```
55 Объявляет — UTexture* BlobTexture = GetTextureFromBlob(InBlob);
57 Если (BlobTexture)
59   Вызывает BrushMaterial->SetTextureParameterValue("HistogramTexture", BlobTexture)
62 Вызывает BrushMaterial->SetScalarParameterValue("ShowR", Curves == ETG_HistogramCurves::R || Curves == ETG_HistogramCurves::RGB ? 1.0 : 0.0)
63 Вызывает BrushMaterial->SetScalarParameterValue("ShowG", Curves == ETG_HistogramCurves::G || Curves == ETG_HistogramCurves::RGB ? 1.0 : 0.0)
64 Вызывает BrushMaterial->SetScalarParameterValue("ShowB", Curves == ETG_HistogramCurves::B || Curves == ETG_HistogramCurves::RGB ? 1.0 : 0.0)
65 Вызывает BrushMaterial->SetScalarParameterValue("ShowLuma", Curves == ETG_HistogramCurves::Luma )
66 Вызывает BrushMaterial->SetScalarParameterValue("GraphOpcaity", 0.75)
78 Вызывает Brush->SetResourceObject(BrushMaterial)
```

<a id="sym-820415"></a>

## STG_HistogramBlob::Update

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.cpp, строка 81 · function

```
void STG_HistogramBlob::Update(TiledBlobPtr InHistogramResult)
```

Передаёт управление UpdateBlob с аргументами InHistogramResult. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает UpdateBlob(InHistogramResult)
```

<a id="sym-820416"></a>

## STG_HistogramBlob::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 29 · function

```
STG_HistogramBlob::SLATE_BEGIN_ARGS(STG_HistogramBlob)
```

AST · строки 29–35

```
30 Инициализирует — :_HistogramResult(nullptr) ,_BrushName("HistogramBlob") , _Width(512) , _Height(512) , _Curves(ETG_HistogramCurves::RGB)
35 Пустое тело функции.
```

<a id="sym-820417"></a>

## STG_HistogramBlob::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 37 · prototype

```
STG_HistogramBlob::SLATE_ARGUMENT(TiledBlobPtr,HistogramResult)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-820418"></a>

## STG_HistogramBlob::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 45 · prototype

```
FString STG_HistogramBlob::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820410)

<a id="sym-820419"></a>

## STG_HistogramBlob::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 47 · prototype

```
void STG_HistogramBlob::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0821.md#sym-820411)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-820420"></a>

## STG_HistogramBlob::Clear

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 49 · prototype

```
void STG_HistogramBlob::Clear()
```

[Разбор связанной реализации](symbols-0821.md#sym-820412)

<a id="sym-820421"></a>

## STG_HistogramBlob::UpdateParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 50 · prototype

```
void STG_HistogramBlob::UpdateParams(BlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0821.md#sym-820414)

<a id="sym-820422"></a>

## STG_HistogramBlob::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 51 · prototype

```
UMaterial * STG_HistogramBlob::GetMaterial()
```

[Разбор связанной реализации](symbols-0821.md#sym-820413)

<a id="sym-820423"></a>

## STG_HistogramBlob::Update

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_HistogramBlob.h, строка 53 · prototype

```
void STG_HistogramBlob::Update(TiledBlobPtr InHistogramResult)
```

[Разбор связанной реализации](symbols-0821.md#sym-820415)

<a id="sym-820424"></a>

## STG_RGBAButtons::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.cpp, строка 9 · function

```
void STG_RGBAButtons::Construct(const FArguments & InArgs)
```

AST · строки 9–15

```
11 Операция — ChildSlot [ MakeChannelControlWidget() ]
```

<a id="sym-820425"></a>

## STG_RGBAButtons::MakeChannelControlWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.cpp, строка 17 · function

```
TSharedRef<SWidget> STG_RGBAButtons::MakeChannelControlWidget()
```

AST · строки 17–55

```
19 Записывает в CheckedBrush значение new FSlateRoundedBoxBrush(FLinearColor(0.039f, 0.039f, 0.039f, 1), CoreStyleConstants::InputFocusRadius)
21 Объявляет — TSharedRef<SWidget> ChannelControl = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(1.0f) .AutoWidth() [ CreateChannelWidget(ETSChannelButton::Red, "R", LOCTEXT("RBAButton_R_Channel_ToolTip", "Toggle the preview of R Channel of the texture")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(1.0f) .AutoWidth() [ CreateChannelWidget(ETSChannelButton::Green, "G", LOCTEXT("RBAButton_G_Channel_ToolTip", "Toggle the preview of G Channel of the texture")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(1.0f) .AutoWidth() [ CreateChannelWidget(ETSChannelButton::Blue, "B", LOCTEXT("RBAButton_B_Channel_ToolTip", "Toggle the preview of B Channel of the texture")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(1.0f) .AutoWidth() [ CreateChannelWidget(ETSChannelButton::Alpha, "A", LOCTEXT("RBAButton_A_Channel_ToolTip", "Toggle the preview of A Channel of the texture")) ] ;
54 Возвращает ChannelControl
```

<a id="sym-820426"></a>

## STG_RGBAButtons::CreateChannelWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.cpp, строка 57 · function

```
TSharedRef<SWidget> STG_RGBAButtons::CreateChannelWidget(ETSChannelButton Type,FString Name,FText TooltipText)
```

AST · строки 57–89

```
59 Объявляет — auto OnChannelCheckStateChanged = [this](ECheckBoxState NewState, ETSChannelButton Button) { OnChannelButtonCheckStateChanged(Button); };
64 Возвращает SNew(SBox) .MinDesiredWidth(24) .MaxDesiredWidth(24) .MinDesiredHeight(24) .MinDesiredHeight(24) .Padding(0) [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DetailsView.ChannelToggleButton")) .Type(ESlateCheckBoxType::ToggleButton) .CheckedImage(CheckedBrush) .CheckedHoveredImage(CheckedBrush) .Padding(FMargin(0, 4)) .OnCheckStateChanged_Lambda(OnChannelCheckStateChanged, Type) .IsChecked(this, &STG_RGBAButtons::OnGetChannelButtonCheckState, Type) //.IsEnabled(this, &STG_SelectionPreview::IsChannelButtonEnabled, ETSChannelButton::Red) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("TG_Editor.ChannelButtonFont")) .Justification(ETextJustify::Center) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(FText::FromString(Name)) ] ] .ToolTipText(TooltipText)
```

<a id="sym-820427"></a>

## STG_RGBAButtons::CreateChannelWidget::__anon50f7d41a0102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.cpp, строка 60 · function

```
STG_RGBAButtons::CreateChannelWidget::__anon50f7d41a0102(ECheckBoxState NewState, ETSChannelButton Button)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Вызывает OnChannelButtonCheckStateChanged(Button)
```

<a id="sym-820428"></a>

## STG_RGBAButtons::OnChannelButtonCheckStateChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.cpp, строка 91 · function

```
void STG_RGBAButtons::OnChannelButtonCheckStateChanged(ETSChannelButton Button)
```

AST · строки 91–111

```
93 Выбор ветви — switch (Button)
95   Ветка ETSChannelButton::Red
96     Записывает в bIsRedChannel значение !bIsRedChannel
97     Выходит из ближайшего цикла или switch — break;
98   Ветка ETSChannelButton::Green
99     Записывает в bIsGreenChannel значение !bIsGreenChannel
100     Выходит из ближайшего цикла или switch — break;
101   Ветка ETSChannelButton::Blue
102     Записывает в bIsBlueChannel значение !bIsBlueChannel
103     Выходит из ближайшего цикла или switch — break;
104   Ветка ETSChannelButton::Alpha
105     Записывает в bIsAlphaChannel значение !bIsAlphaChannel
106     Выходит из ближайшего цикла или switch — break;
107   Ветка default
108     Вызывает check(false)
109     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-820429"></a>

## STG_RGBAButtons::OnGetChannelButtonCheckState

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.cpp, строка 113 · function

```
ECheckBoxState STG_RGBAButtons::OnGetChannelButtonCheckState(ETSChannelButton Button) const
```

AST · строки 113–129

```
115 Выбор ветви — switch (Button)
117   Ветка ETSChannelButton::Red
118     Возвращает bIsRedChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
119   Ветка ETSChannelButton::Green
120     Возвращает bIsGreenChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
121   Ветка ETSChannelButton::Blue
122     Возвращает bIsBlueChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
123   Ветка ETSChannelButton::Alpha
124     Возвращает bIsAlphaChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
125   Ветка default
126     Вызывает check(false)
127     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-820430"></a>

## STG_RGBAButtons::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 25 · function

```
STG_RGBAButtons::SLATE_BEGIN_ARGS(STG_RGBAButtons)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-820431"></a>

## STG_RGBAButtons::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 27 · prototype

```
STG_RGBAButtons::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-820432"></a>

## STG_RGBAButtons::GetIsRChannel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 31 · function

```
bool STG_RGBAButtons::GetIsRChannel() const
```

AST · строки 31–31

```
31 Возвращает bIsRedChannel
```

<a id="sym-820433"></a>

## STG_RGBAButtons::GetIsGChannel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 32 · function

```
bool STG_RGBAButtons::GetIsGChannel() const
```

AST · строки 32–32

```
32 Возвращает bIsGreenChannel
```

<a id="sym-820434"></a>

## STG_RGBAButtons::GetIsBChannel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 33 · function

```
bool STG_RGBAButtons::GetIsBChannel() const
```

AST · строки 33–33

```
33 Возвращает bIsBlueChannel
```

<a id="sym-820435"></a>

## STG_RGBAButtons::GetIsAChannel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 34 · function

```
bool STG_RGBAButtons::GetIsAChannel() const
```

AST · строки 34–34

```
34 Возвращает bIsAlphaChannel
```

<a id="sym-820436"></a>

## STG_RGBAButtons::MakeChannelControlWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 42 · prototype

```
TSharedRef<SWidget> STG_RGBAButtons::MakeChannelControlWidget()
```

[Разбор связанной реализации](symbols-0821.md#sym-820425)

<a id="sym-820437"></a>

## STG_RGBAButtons::CreateChannelWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 43 · prototype

```
TSharedRef<SWidget> STG_RGBAButtons::CreateChannelWidget(ETSChannelButton Type,FString Name,FText ToolTipText)
```

[Разбор связанной реализации](symbols-0821.md#sym-820426)

<a id="sym-820438"></a>

## STG_RGBAButtons::OnChannelButtonCheckStateChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 44 · prototype

```
void STG_RGBAButtons::OnChannelButtonCheckStateChanged(ETSChannelButton Button)
```

[Разбор связанной реализации](symbols-0821.md#sym-820428)

<a id="sym-820439"></a>

## STG_RGBAButtons::OnGetChannelButtonCheckState

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Widgets/STG_RGBAButtons.h, строка 45 · prototype

```
ECheckBoxState STG_RGBAButtons::OnGetChannelButtonCheckState(ETSChannelButton Button) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820429)

<a id="sym-820440"></a>

## UTG_EdGraph::InitializeFromTextureGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 32 · prototype

```
void UTG_EdGraph::InitializeFromTextureGraph(UTextureGraph * InTextureGraph,TWeakPtr<class FTG_Editor> InTGEditor)
```

[Разбор связанной реализации](symbols-0820.md#sym-819070)

Комментарий исходника

```
Initialize the EdGrpah from the model TextureGraph
Generate the viewmodel graph matching the source model

@param TextureGraph
```

<a id="sym-820441"></a>

## UTG_EdGraph::AddModelNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 41 · prototype

```
UTG_EdGraphNode * UTG_EdGraph::AddModelNode(UTG_Node * ModelNode,bool bUserInvoked,const FVector2D & Location)
```

[Разбор связанной реализации](symbols-0820.md#sym-819077)

Комментарий исходника

```
Add a TG_Node to the Graph and create a EdGraphNode controlling it

@param	ModelNode	Ts_Node to be added

@return	UTG_EdGraphNode*	Newly created ViewModelNode holding a pointer to ModelNode and representing it in the graph
```

<a id="sym-820442"></a>

## UTG_EdGraph::GetViewModelNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 49 · prototype

```
UTG_EdGraphNode * UTG_EdGraph::GetViewModelNode(FTG_Id NodeId)
```

[Разбор связанной реализации](symbols-0820.md#sym-819078)

Комментарий исходника

```
Find the TG_EdGraphNode from the FTG_Id representing a TG_Node

@param NodeId 
@return ViewModelNode or nullptr if not found
```

<a id="sym-820443"></a>

## UTG_EdGraph::RefreshEditorDetails

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 54 · prototype

```
void UTG_EdGraph::RefreshEditorDetails() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819080)

Комментарий исходника

```
Force refresh Editor details
```

<a id="sym-820444"></a>

## UTG_EdGraph::OnNodeCreateThumbnail

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 61 · prototype

```
void UTG_EdGraph::OnNodeCreateThumbnail(UTG_Node * Node,const FTG_EvaluationContext * EvaluationContext)
```

[Разбор связанной реализации](symbols-0820.md#sym-819081)

Комментарий исходника

```
Tells the node to create a thumbnail for its output pins
@param Node 
@param EvaluationContext
```

<a id="sym-820445"></a>

## UTG_EdGraph::CacheThumbBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 70 · prototype

```
void UTG_EdGraph::CacheThumbBlob(FTG_Id PinId,TiledBlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0820.md#sym-819072)

<a id="sym-820446"></a>

## UTG_EdGraph::GetCachedThumbBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 71 · prototype

```
TiledBlobPtr UTG_EdGraph::GetCachedThumbBlob(FTG_Id PinId)
```

[Разбор связанной реализации](symbols-0820.md#sym-819073)

<a id="sym-820447"></a>

## UTG_EdGraph::BuildEdGraphViewmodel

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 75 · prototype

```
void UTG_EdGraph::BuildEdGraphViewmodel()
```

[Разбор связанной реализации](symbols-0820.md#sym-819074)

Комментарий исходника

```
Generate the viewmodel matching the Script
```

<a id="sym-820448"></a>

## UTG_EdGraph::CreateViewModelLinkFromModelPins

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 76 · prototype

```
bool UTG_EdGraph::CreateViewModelLinkFromModelPins(const UTG_Pin * pinFrom,const UTG_Pin * pinTo)
```

[Разбор связанной реализации](symbols-0820.md#sym-819071)

<a id="sym-820449"></a>

## UTG_EdGraph::OnNodeSignatureChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 78 · prototype

```
void UTG_EdGraph::OnNodeSignatureChanged(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0820.md#sym-819084)

<a id="sym-820450"></a>

## UTG_EdGraph::OnNodePostEvaluation

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 79 · prototype

```
void UTG_EdGraph::OnNodePostEvaluation(UTG_Node * InNode,const FTG_EvaluationContext * Context)
```

[Разбор связанной реализации](symbols-0820.md#sym-819085)

<a id="sym-820451"></a>

## UTG_EdGraph::GraphChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 81 · prototype

```
void UTG_EdGraph::GraphChanged(UTG_Graph * InGraph,UTG_Node * InNode,bool Tweaking)
```

[Разбор связанной реализации](symbols-0820.md#sym-819082)

<a id="sym-820452"></a>

## UTG_EdGraph::FixDuplicatedNodesPinConnections

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraph.h, строка 85 · prototype

```
void UTG_EdGraph::FixDuplicatedNodesPinConnections(TSet<UEdGraphNode * > & PastedNodes)
```

[Разбор связанной реализации](symbols-0820.md#sym-819083)

<a id="sym-820453"></a>

## UTG_EdGraphNode::DECLARE_MULTICAST_DELEGATE

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 37 · prototype

```
UTG_EdGraphNode::DECLARE_MULTICAST_DELEGATE(FOnTSEditorGraphNodeChanged)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTSEditorGraphNodeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-820454"></a>

## UTG_EdGraphNode::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 39 · prototype

```
UTG_EdGraphNode::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodePostEvaluateDelegate,const FTG_EvaluationContext *)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodePostEvaluateDelegate,const FTG_EvaluationContext *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-820455"></a>

## UTG_EdGraphNode::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 41 · prototype

```
UTG_EdGraphNode::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPinSelectionChangeDelegate,UEdGraphPin *)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinSelectionChangeDelegate,UEdGraphPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-820456"></a>

## UTG_EdGraphNode::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 44 · prototype

```
void UTG_EdGraphNode::Construct(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0820.md#sym-819086)

<a id="sym-820457"></a>

## UTG_EdGraphNode::BeginDestroy

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 47 · prototype

```
void UTG_EdGraphNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0820.md#sym-819087)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-820458"></a>

## UTG_EdGraphNode::PostTransacted

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 48 · prototype

```
void UTG_EdGraphNode::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819121)

<a id="sym-820459"></a>

## UTG_EdGraphNode::GetNodeTitle

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 54 · prototype

```
FText UTG_EdGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819110)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-820460"></a>

## UTG_EdGraphNode::OnRenameNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 55 · prototype

```
void UTG_EdGraphNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819111)

<a id="sym-820461"></a>

## UTG_EdGraphNode::GetNodeContextMenuActions

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 56 · prototype

```
void UTG_EdGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819092)

<a id="sym-820462"></a>

## UTG_EdGraphNode::GetNodeTitleColor

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 57 · prototype

```
FLinearColor UTG_EdGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819114)

<a id="sym-820463"></a>

## UTG_EdGraphNode::GetNodeBodyTintColor

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 58 · prototype

```
FLinearColor UTG_EdGraphNode::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819115)

<a id="sym-820464"></a>

## UTG_EdGraphNode::AllocateDefaultPins

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 59 · prototype

```
void UTG_EdGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0820.md#sym-819095)

<a id="sym-820465"></a>

## UTG_EdGraphNode::GetPinCategory

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 60 · prototype

```
FName UTG_EdGraphNode::GetPinCategory(UTG_Pin * Pin,TWeakObjectPtr<UObject> & PinSubCategoryObject)
```

[Разбор связанной реализации](symbols-0820.md#sym-819096)

<a id="sym-820466"></a>

## UTG_EdGraphNode::CanUserDeleteNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 61 · prototype

```
bool UTG_EdGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819101)

<a id="sym-820467"></a>

## UTG_EdGraphNode::PrepareForCopying

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 62 · prototype

```
void UTG_EdGraphNode::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0820.md#sym-819100)

<a id="sym-820468"></a>

## UTG_EdGraphNode::PostCopyNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 63 · prototype

```
void UTG_EdGraphNode::PostCopyNode()
```

[Разбор связанной реализации](symbols-0820.md#sym-819102)

<a id="sym-820469"></a>

## UTG_EdGraphNode::PostPasteNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 64 · prototype

```
void UTG_EdGraphNode::PostPasteNode()
```

[Разбор связанной реализации](symbols-0820.md#sym-819103)

<a id="sym-820470"></a>

## UTG_EdGraphNode::UpdatePinVisibility

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 67 · prototype

```
void UTG_EdGraphNode::UpdatePinVisibility(UEdGraphPin * Pin,UTG_Pin * TGPin) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819104)

<a id="sym-820471"></a>

## UTG_EdGraphNode::UpdateInputPinsVisibility

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 68 · prototype

```
void UTG_EdGraphNode::UpdateInputPinsVisibility() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819105)

<a id="sym-820472"></a>

## UTG_EdGraphNode::UpdatePinsEditCondition

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 69 · prototype

```
void UTG_EdGraphNode::UpdatePinsEditCondition() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819106)

<a id="sym-820473"></a>

## UTG_EdGraphNode::PinDefaultValueChangedWithTweaking

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 73 · prototype

```
void UTG_EdGraphNode::PinDefaultValueChangedWithTweaking(UEdGraphPin * Pin,bool bIsTweaking)
```

[Разбор связанной реализации](symbols-0820.md#sym-819107)

Комментарий исходника

```
Called when the DefaultValue of one of the pins of this node is changed in the editor
```

<a id="sym-820474"></a>

## UTG_EdGraphNode::PinConnectionListChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 74 · prototype

```
void UTG_EdGraphNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0820.md#sym-819108)

<a id="sym-820475"></a>

## UTG_EdGraphNode::AutowireNewNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 75 · prototype

```
void UTG_EdGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0820.md#sym-819109)

<a id="sym-820476"></a>

## UTG_EdGraphNode::ReconstructNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 78 · prototype

```
void UTG_EdGraphNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0820.md#sym-819097)

<a id="sym-820477"></a>

## UTG_EdGraphNode::GetTitleDetail

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 79 · prototype

```
FString UTG_EdGraphNode::GetTitleDetail()
```

[Разбор связанной реализации](symbols-0820.md#sym-819099)

<a id="sym-820478"></a>

## UTG_EdGraphNode::OnNodeChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 80 · prototype

```
void UTG_EdGraphNode::OnNodeChanged(UTG_Node * InNode)
```

[Разбор связанной реализации](symbols-0820.md#sym-819120)

<a id="sym-820479"></a>

## UTG_EdGraphNode::GetNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 82 · function

```
UTG_Node * UTG_EdGraphNode::GetNode() const
```

AST · строки 82–82

```
82 Возвращает Node
```

<a id="sym-820480"></a>

## UTG_EdGraphNode::GetTooltipText

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 83 · prototype

```
FText UTG_EdGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819089)

<a id="sym-820481"></a>

## UTG_EdGraphNode::GetDetailsObject

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 86 · prototype

```
UObject * UTG_EdGraphNode::GetDetailsObject()
```

[Разбор связанной реализации](symbols-0820.md#sym-819088)

<a id="sym-820482"></a>

## UTG_EdGraphNode::SelectPin

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 91 · prototype

```
void UTG_EdGraphNode::SelectPin(UEdGraphPin * Pin,bool IsSelected)
```

[Разбор связанной реализации](symbols-0820.md#sym-819090)

Комментарий исходника

```
Sets the selected pin for Node
```

<a id="sym-820483"></a>

## UTG_EdGraphNode::GetSelectedPin

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 93 · prototype

```
const UEdGraphPin * UTG_EdGraphNode::GetSelectedPin() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819091)

<a id="sym-820484"></a>

## UTG_EdGraphNode::GetOutputPins

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 96 · prototype

```
TArray<UEdGraphPin * > UTG_EdGraphNode::GetOutputPins() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819125)

<a id="sym-820485"></a>

## UTG_EdGraphNode::GetTextureOutputPins

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 97 · prototype

```
TArray<UEdGraphPin * > UTG_EdGraphNode::GetTextureOutputPins() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819126)

<a id="sym-820486"></a>

## UTG_EdGraphNode::UpdatePosition

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 103 · prototype

```
void UTG_EdGraphNode::UpdatePosition()
```

[Разбор связанной реализации](symbols-0820.md#sym-819116)

Комментарий исходника

```
Copy the edNode position to the model node
```

<a id="sym-820487"></a>

## UTG_EdGraphNode::OnNodePostEvaluate

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 105 · prototype

```
void UTG_EdGraphNode::OnNodePostEvaluate(const FTG_EvaluationContext * Fts_EvaluationContext)
```

[Разбор связанной реализации](symbols-0820.md#sym-819117)

<a id="sym-820488"></a>

## UTG_EdGraphNode::UpdateEdPinDefaultValue

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 106 · prototype

```
bool UTG_EdGraphNode::UpdateEdPinDefaultValue(UEdGraphPin * EdPin,const UTG_EdGraphSchema * Schema)
```

[Разбор связанной реализации](symbols-0820.md#sym-819118)

<a id="sym-820489"></a>

## UTG_EdGraphNode::UpdatePinsAndReconstructNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 107 · prototype

```
void UTG_EdGraphNode::UpdatePinsAndReconstructNode()
```

[Разбор связанной реализации](symbols-0820.md#sym-819119)

<a id="sym-820490"></a>

## UTG_EdGraphNode::OnUpdateCommentText

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 109 · prototype

```
void UTG_EdGraphNode::OnUpdateCommentText(const FString & NewComment)
```

[Разбор связанной реализации](symbols-0820.md#sym-819122)

<a id="sym-820491"></a>

## UTG_EdGraphNode::OnCommentBubbleToggled

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 110 · prototype

```
void UTG_EdGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

[Разбор связанной реализации](symbols-0820.md#sym-819123)

<a id="sym-820492"></a>

## UTG_EdGraphNode::UpdateCommentBubblePinned

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 111 · prototype

```
void UTG_EdGraphNode::UpdateCommentBubblePinned()
```

[Разбор связанной реализации](symbols-0820.md#sym-819124)

<a id="sym-820493"></a>

## UTG_EdGraphNode::GetTitleColor

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 112 · prototype

```
FLinearColor UTG_EdGraphNode::GetTitleColor() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819113)

<a id="sym-820494"></a>

## UTG_EdGraphNode::GetNodeAlpha

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EdGraphNode.h, строка 113 · prototype

```
float UTG_EdGraphNode::GetNodeAlpha() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819112)

<a id="sym-820495"></a>

## FTG_EditorGraphNodeFactory::CreateNode

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EditorGraphNodeFactory.h, строка 12 · prototype

```
TSharedPtr<SGraphNode> FTG_EditorGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819198)

<a id="sym-820496"></a>

## FTG_EditorGraphPanelPinFactory::CreatePin

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EditorGraphPanelPinFactory.h, строка 14 · prototype

```
TSharedPtr<class SGraphPin> FTG_EditorGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819199)

Комментарий исходника

```
FGraphPanelPinFactory interface
```

<a id="sym-820497"></a>

## FTG_EditorGraphPanelPinFactory::CreateEnumPin

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EditorGraphPanelPinFactory.h, строка 17 · prototype

```
TSharedPtr<class SGraphPin> FTG_EditorGraphPanelPinFactory::CreateEnumPin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819201)

<a id="sym-820498"></a>

## FTG_EditorGraphPanelPinFactory::FindWidgetInChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_EditorGraphPanelPinFactory.h, строка 18 · prototype

```
TSharedPtr<SWidget> FTG_EditorGraphPanelPinFactory::FindWidgetInChildren(TSharedPtr<SWidget> Parent,FName ChildType) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819202)

<a id="sym-820499"></a>

## FTG_PinSelectionManager::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_PinSelectionManager.h, строка 23 · prototype

```
void FTG_PinSelectionManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0820.md#sym-819203)

<a id="sym-820500"></a>

## FTG_PinSelectionManager::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_PinSelectionManager.h, строка 24 · function

```
FString FTG_PinSelectionManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTG_PinSelectionManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("FTG_PinSelectionManager")
```

<a id="sym-820501"></a>

## FTG_PinSelectionManager::UpdateSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_PinSelectionManager.h, строка 29 · prototype

```
void FTG_PinSelectionManager::UpdateSelection(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0820.md#sym-819204)

<a id="sym-820502"></a>

## FTG_PinSelectionManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Public/EdGraph/TG_PinSelectionManager.h, строка 31 · prototype

```
FTG_PinSelectionManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPinSelectionUpdated,UEdGraphPin *)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPinSelectionUpdated,UEdGraphPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-820503"></a>

## ITG_Editor::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Public/ITG_Editor.h, строка 20 · prototype

```
void ITG_Editor::RefreshViewport()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-820504"></a>

## ITG_Editor::RefreshTool

Plugins/TextureGraph/Source/TextureGraphEditor/Public/ITG_Editor.h, строка 25 · prototype

```
void ITG_Editor::RefreshTool()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-820505"></a>

## ITG_Editor::CreateNewExpression

Plugins/TextureGraph/Source/TextureGraphEditor/Public/ITG_Editor.h, строка 40 · function

```
UTG_Expression * ITG_Editor::CreateNewExpression(UClass * NewExpressionClass,const FVector2D & NodePos,bool bAutoSelect,bool bAutoAssignResource,const class UEdGraph * Graph=nullptr)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-820506"></a>

## ITG_Editor::GetOriginalObjectName

Plugins/TextureGraph/Source/TextureGraphEditor/Public/ITG_Editor.h, строка 46 · function

```
FText ITG_Editor::GetOriginalObjectName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FText::GetEmpty()
```

<a id="sym-820507"></a>

## ITG_Editor::MakeAssetReferenceFilter

Plugins/TextureGraph/Source/TextureGraphEditor/Public/ITG_Editor.h, строка 51 · function

```
TSharedPtr<IAssetReferenceFilter> ITG_Editor::MakeAssetReferenceFilter() const
```

AST · строки 51–51

```
51 Возвращает {}
```

<a id="sym-820508"></a>

## ITG_Editor::GetTextureGraphInterface

Plugins/TextureGraph/Source/TextureGraphEditor/Public/ITG_Editor.h, строка 54 · prototype

```
class:UMixInterface * ITG_Editor::GetTextureGraphInterface() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-820509"></a>

## ITG_Editor::SetMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Public/ITG_Editor.h, строка 59 · prototype

```
void ITG_Editor::SetMesh(class UMeshComponent * PreviewMesh,class UWorld * World)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-820510"></a>

## STextureHistogram::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 57 · function

```
STextureHistogram::SLATE_BEGIN_ARGS(STextureHistogram)
```

AST · строки 57–71

```
57 Инициализирует — : _NumBins(256), _NumVerticalScaleLines(3), _NumHorizontalScaleLines(8), _bDrawScaleLines(true), _bDrawBackground(true), _ScaleLineColor(TextureHistogramUtils::LinearWhite), _RCurveColor(TextureHistogramUtils::LinearRed), _GCurveColor(TextureHistogramUtils::LinearGreen), _BCurveColor(TextureHistogramUtils::LinearBlue), _ACurveColor(TextureHistogramUtils::LinearWhite), _DrawLayout(ETextureHistogramLayout::Split), _DrawStyle(ETextureHistogramStyle::Curve), _Height(20.0)
71 Пустое тело функции.
```

<a id="sym-820511"></a>

## STextureHistogram::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 72 · prototype

```
STextureHistogram::SLATE_ARGUMENT(int32,NumBins)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-820512"></a>

## STextureHistogram::SetHistogramData

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 88 · prototype

```
void STextureHistogram::SetHistogramData(TArray<FVector4> InHistogramData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819832)

<a id="sym-820513"></a>

## STextureHistogram::DrawCombineHistogramCurves

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 92 · prototype

```
void STextureHistogram::DrawCombineHistogramCurves(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819828)

<a id="sym-820514"></a>

## STextureHistogram::DrawSplitHistogramCurves

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 93 · prototype

```
void STextureHistogram::DrawSplitHistogramCurves(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819829)

<a id="sym-820515"></a>

## STextureHistogram::AddCurveWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 94 · prototype

```
void STextureHistogram::AddCurveWidget(const FArguments & InArgs,TSharedRef<SWidget> ReferenceLineWidget,TSharedRef<SWidget> CurveWidget)
```

Реализация для этой записи пока не установлена.

<a id="sym-820516"></a>

## STextureHistogram::DrawCombineBarHistogram

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 95 · prototype

```
void STextureHistogram::DrawCombineBarHistogram(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819830)

<a id="sym-820517"></a>

## STextureHistogram::DrawSplitBarHistogram

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 96 · prototype

```
void STextureHistogram::DrawSplitBarHistogram(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819831)

<a id="sym-820518"></a>

## STextureHistogram::GetMaxBin

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 98 · prototype

```
int STextureHistogram::GetMaxBin()
```

[Разбор связанной реализации](symbols-0820.md#sym-819833)

<a id="sym-820519"></a>

## STextureHistogram::GetRValues

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 99 · prototype

```
TArray<int32> STextureHistogram::GetRValues() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819834)

<a id="sym-820520"></a>

## STextureHistogram::GetGValues

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 100 · prototype

```
TArray<int32> STextureHistogram::GetGValues() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819835)

<a id="sym-820521"></a>

## STextureHistogram::GetBValues

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 101 · prototype

```
TArray<int32> STextureHistogram::GetBValues() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819836)

<a id="sym-820522"></a>

## STextureHistogram::GetLuminanceValues

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 102 · prototype

```
TArray<int32> STextureHistogram::GetLuminanceValues() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819837)

<a id="sym-820523"></a>

## STextureHistogramCurve::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 129 · function

```
STextureHistogramCurve::SLATE_BEGIN_ARGS(STextureHistogramCurve)
```

AST · строки 129–133

```
129 Инициализирует — : _bShadeCurve(true), _LineColor(FLinearColor::Red), _Height(20.0)
133 Пустое тело функции.
```

<a id="sym-820524"></a>

## STextureHistogramCurve::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 134 · prototype

```
STextureHistogramCurve::SLATE_ARGUMENT(bool,bShadeCurve)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-820525"></a>

## STextureHistogramCurve::SetHistogramData

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 140 · prototype

```
void STextureHistogramCurve::SetHistogramData(const TArray<int32> & InHistogramData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819839)

<a id="sym-820526"></a>

## STextureHistogramCurve::SetMax

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 141 · function

```
void STextureHistogramCurve::SetMax(int MaxValue)
```

Выполняет присваивание Max из MaxValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в Max значение MaxValue
```

<a id="sym-820527"></a>

## STextureHistogramCurve::GetMaxBin

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 143 · prototype

```
int STextureHistogramCurve::GetMaxBin()
```

[Разбор связанной реализации](symbols-0820.md#sym-819840)

<a id="sym-820528"></a>

## STextureHistogramCurve::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 145 · prototype

```
void STextureHistogramCurve::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0820.md#sym-819841)

<a id="sym-820529"></a>

## STextureHistogramCurve::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 146 · prototype

```
int32 STextureHistogramCurve::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819842)

<a id="sym-820530"></a>

## STextureHistogramCurve::DrawHistogramCurve

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 147 · prototype

```
void STextureHistogramCurve::DrawHistogramCurve(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId,TArray<int32> Values) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819843)

<a id="sym-820531"></a>

## STextureHistogramCurve::DrawShadeForCurve

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 148 · prototype

```
void STextureHistogramCurve::DrawShadeForCurve(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId,TArray<FVector2D> ShadePoints) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819844)

<a id="sym-820532"></a>

## STextureHistogramBars::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 163 · function

```
STextureHistogramBars::SLATE_BEGIN_ARGS(STextureHistogramBars)
```

AST · строки 163–166

```
163 Инициализирует — : _ShadeColor(FLinearColor::Red), _Height(20.0)
166 Пустое тело функции.
```

<a id="sym-820533"></a>

## STextureHistogramBars::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 167 · prototype

```
STextureHistogramBars::SLATE_ARGUMENT(FLinearColor,ShadeColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-820534"></a>

## STextureHistogramBars::SetHistogramData

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 172 · prototype

```
void STextureHistogramBars::SetHistogramData(const TArray<int32> & InHistogramData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819846)

<a id="sym-820535"></a>

## STextureHistogramBars::SetMax

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 173 · function

```
void STextureHistogramBars::SetMax(int MaxValue)
```

Выполняет присваивание Max из MaxValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в Max значение MaxValue
```

<a id="sym-820536"></a>

## STextureHistogramBars::GetMaxBin

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 174 · prototype

```
int STextureHistogramBars::GetMaxBin()
```

[Разбор связанной реализации](symbols-0820.md#sym-819847)

<a id="sym-820537"></a>

## STextureHistogramBars::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 176 · prototype

```
void STextureHistogramBars::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0820.md#sym-819848)

<a id="sym-820538"></a>

## STextureHistogramBars::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 177 · prototype

```
int32 STextureHistogramBars::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819849)

<a id="sym-820539"></a>

## STextureHistogramBars::DrawHistogramBars

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 178 · prototype

```
void STextureHistogramBars::DrawHistogramBars(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId,TArray<int32> Values,FLinearColor BarColor) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819850)

<a id="sym-820540"></a>

## STextureHistogramReferenceLines::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 191 · function

```
STextureHistogramReferenceLines::SLATE_BEGIN_ARGS(STextureHistogramReferenceLines)
```

AST · строки 191–200

```
191 Инициализирует — : _Color(FLinearColor::White), _NumBins(256), _NumVerticalScaleLines(3), _NumHorizontalScaleLines(8), _bDraw(true), _bDrawBackground(true), _Height(20.0), _Label("Histogram")
200 Пустое тело функции.
```

<a id="sym-820541"></a>

## STextureHistogramReferenceLines::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 201 · prototype

```
STextureHistogramReferenceLines::SLATE_ARGUMENT(FLinearColor,Color)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-820542"></a>

## STextureHistogramReferenceLines::SetMax

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 212 · function

```
void STextureHistogramReferenceLines::SetMax(int MaxValue)
```

Выполняет присваивание Max из MaxValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–212

```
212 Записывает в Max значение MaxValue
```

<a id="sym-820543"></a>

## STextureHistogramReferenceLines::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 214 · prototype

```
void STextureHistogramReferenceLines::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0820.md#sym-819852)

<a id="sym-820544"></a>

## STextureHistogramReferenceLines::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 215 · prototype

```
int32 STextureHistogramReferenceLines::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819853)

<a id="sym-820545"></a>

## STextureHistogramReferenceLines::DrawReferenceLines

Plugins/TextureGraph/Source/TextureGraphEditor/Public/STextureHistogram.h, строка 216 · prototype

```
void STextureHistogramReferenceLines::DrawReferenceLines(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819854)

<a id="sym-820546"></a>

## FTG_ExporterUtility::FTG_ExporterUtility

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 19 · prototype

```
FTG_ExporterUtility::FTG_ExporterUtility()
```

[Разбор связанной реализации](symbols-0821.md#sym-820146)

Комментарий исходника

```
Initializes the global state of the exporter (commands, tab spawners, etc):
```

<a id="sym-820547"></a>

## FTG_ExporterUtility::Cleanup

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 20 · prototype

```
void FTG_ExporterUtility::Cleanup()
```

[Разбор связанной реализации](symbols-0821.md#sym-820147)

<a id="sym-820548"></a>

## FTG_ExporterUtility::~FTG_ExporterUtility

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 23 · prototype

```
FTG_ExporterUtility::~FTG_ExporterUtility()
```

[Разбор связанной реализации](symbols-0821.md#sym-820148)

Комментарий исходника

```
Destructor declaration purely so that we can pimpl:
```

<a id="sym-820549"></a>

## FTG_ExporterUtility::SetTextureGraphToExport

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 26 · prototype

```
void FTG_ExporterUtility::SetTextureGraphToExport(UTextureGraphBase * InTextureGraph)
```

[Разбор связанной реализации](symbols-0821.md#sym-820161)

Комментарий исходника

```
Sets the current texture graph to be used with the exporter
```

<a id="sym-820550"></a>

## FTG_ExporterUtility::CreateTGExporterTab

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 29 · prototype

```
TSharedRef<SDockTab> FTG_ExporterUtility::CreateTGExporterTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820149)

Комментарий исходника

```
Function registered with tab manager to create the Texture Graph Exporter
```

<a id="sym-820551"></a>

## FTG_ExporterUtility::FTG_ExporterUtility

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 39 · prototype

```
FTG_ExporterUtility::FTG_ExporterUtility(const FTG_ExporterUtility &)
```

Комментарий исходника

```
prevent copying:
```

<a id="sym-820552"></a>

## FTG_ExporterUtility::FTG_ExporterUtility

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 40 · prototype

```
FTG_ExporterUtility::FTG_ExporterUtility(FTG_ExporterUtility &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-820553"></a>

## FTG_ExporterUtility::operator =

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 41 · prototype

```
FTG_ExporterUtility & FTG_ExporterUtility::operator =(FTG_ExporterUtility const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-820554"></a>

## FTG_ExporterUtility::operator =

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 42 · prototype

```
FTG_ExporterUtility & FTG_ExporterUtility::operator =(FTG_ExporterUtility &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-820555"></a>

## FTG_ExporterCommands::FTG_ExporterCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 48 · function

```
FTG_ExporterCommands::FTG_ExporterCommands()
```

AST · строки 48–56

```
49 Инициализирует — : TCommands<FTG_ExporterCommands>( TEXT("TextureGraphExporter"), // Context name for fast lookup LOCTEXT("TextureGraphExporter", "Texture Graph Exporter"), // Localized context name for displaying NAME_None, // Parent FCoreStyle::Get().GetStyleSetName() // Icon Style Set )
55 Пустое тело функции.
```

<a id="sym-820556"></a>

## FTG_ExporterCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 59 · prototype

```
void FTG_ExporterCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0821.md#sym-820101)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-820557"></a>

## FTG_InstanceImpl::FTG_InstanceImpl

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 79 · prototype

```
FTG_InstanceImpl::FTG_InstanceImpl()
```

[Разбор связанной реализации](symbols-0821.md#sym-820102)

<a id="sym-820558"></a>

## FTG_InstanceImpl::Cleanup

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 82 · prototype

```
void FTG_InstanceImpl::Cleanup(bool bFlushMixInvalidations=true)
```

[Разбор связанной реализации](symbols-0821.md#sym-820104)

<a id="sym-820559"></a>

## FTG_InstanceImpl::SetTextureGraphToExport

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 84 · prototype

```
void FTG_InstanceImpl::SetTextureGraphToExport(UTextureGraphInstance * InTextureGraph,bool bClearPreviousMixInvalidations)
```

[Разбор связанной реализации](symbols-0821.md#sym-820130)

Комментарий исходника

```
Sets the Texture Graph to be exported in the Exporter
```

<a id="sym-820560"></a>

## FTG_InstanceImpl::OnGraphChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 85 · prototype

```
void FTG_InstanceImpl::OnGraphChanged(UTG_Graph * InGraph,UTG_Node * InNode,bool Tweaking)
```

[Разбор связанной реализации](symbols-0821.md#sym-820132)

<a id="sym-820561"></a>

## FTG_InstanceImpl::GetDefaultLayout

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 86 · prototype

```
TSharedRef<FTabManager::FLayout> FTG_InstanceImpl::GetDefaultLayout()
```

[Разбор связанной реализации](symbols-0821.md#sym-820133)

<a id="sym-820562"></a>

## FTG_InstanceImpl::Initialize

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 87 · prototype

```
void FTG_InstanceImpl::Initialize()
```

[Разбор связанной реализации](symbols-0821.md#sym-820134)

<a id="sym-820563"></a>

## FTG_InstanceImpl::RegisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 88 · prototype

```
void FTG_InstanceImpl::RegisterTabSpawners(const TSharedPtr<FTabManager>)
```

[Разбор связанной реализации](symbols-0821.md#sym-820106)

<a id="sym-820564"></a>

## FTG_InstanceImpl::UnregisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 89 · prototype

```
void FTG_InstanceImpl::UnregisterTabSpawners(const TSharedPtr<FTabManager>)
```

[Разбор связанной реализации](symbols-0821.md#sym-820107)

<a id="sym-820565"></a>

## FTG_InstanceImpl::SetMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 90 · prototype

```
void FTG_InstanceImpl::SetMesh(class UMeshComponent * InPreviewMesh,class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0821.md#sym-820108)

<a id="sym-820566"></a>

## FTG_InstanceImpl::SetViewportPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 91 · prototype

```
void FTG_InstanceImpl::SetViewportPreviewMesh()
```

[Разбор связанной реализации](symbols-0821.md#sym-820123)

<a id="sym-820567"></a>

## FTG_InstanceImpl::UpdatePreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 92 · prototype

```
void FTG_InstanceImpl::UpdatePreviewMesh()
```

[Разбор связанной реализации](symbols-0821.md#sym-820124)

<a id="sym-820568"></a>

## FTG_InstanceImpl::CleanupSlateReferences

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 93 · prototype

```
void FTG_InstanceImpl::CleanupSlateReferences()
```

[Разбор связанной реализации](symbols-0821.md#sym-820125)

<a id="sym-820569"></a>

## FTG_InstanceImpl::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 123 · prototype

```
void FTG_InstanceImpl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0821.md#sym-820142)

Комментарий исходника

```
Inherited via FTickableGameObject
```

<a id="sym-820570"></a>

## FTG_InstanceImpl::GetTickableTickType

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 125 · function

```
ETickableTickType FTG_InstanceImpl::GetTickableTickType() const
```

AST · строки 125–125

```
125 Возвращает ETickableTickType::Always
```

<a id="sym-820571"></a>

## FTG_InstanceImpl::IsTickableWhenPaused

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 127 · function

```
bool FTG_InstanceImpl::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–127

```
127 Возвращает true
```

<a id="sym-820572"></a>

## FTG_InstanceImpl::IsTickableInEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 129 · function

```
bool FTG_InstanceImpl::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 129–129

```
129 Возвращает true
```

<a id="sym-820573"></a>

## FTG_InstanceImpl::GetStatId

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 131 · prototype

```
TStatId FTG_InstanceImpl::GetStatId() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820143)

<a id="sym-820574"></a>

## FTG_InstanceImpl::NotifyPostChange

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 134 · prototype

```
void FTG_InstanceImpl::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0821.md#sym-820105)

Комментарий исходника

```
Post edit change notify for properties.
```

<a id="sym-820575"></a>

## FTG_InstanceImpl::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 137 · prototype

```
void FTG_InstanceImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0821.md#sym-820144)

Комментарий исходника

```
Inherited via FGCObject
```

<a id="sym-820576"></a>

## FTG_InstanceImpl::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 138 · function

```
FString FTG_InstanceImpl::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTextureGraphExporter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает TEXT("FTextureGraphExporter")
```

<a id="sym-820577"></a>

## FTG_InstanceImpl::BuildSubTools

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 143 · prototype

```
void FTG_InstanceImpl::BuildSubTools()
```

[Разбор связанной реализации](symbols-0821.md#sym-820118)

Комментарий исходника

```
Builds the sub-tools that are a part of the texture graph editor.
```

<a id="sym-820578"></a>

## FTG_InstanceImpl::OnEditorLayoutChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 146 · prototype

```
void FTG_InstanceImpl::OnEditorLayoutChanged()
```

[Разбор связанной реализации](symbols-0821.md#sym-820119)

Комментарий исходника

```
Called when the Viewport Layout has changed.
```

<a id="sym-820579"></a>

## FTG_InstanceImpl::SpawnTab_Viewport

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 148 · prototype

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820116)

<a id="sym-820580"></a>

## FTG_InstanceImpl::SpawnTab_ParameterDefaults

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 149 · prototype

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_ParameterDefaults(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820120)

<a id="sym-820581"></a>

## FTG_InstanceImpl::SpawnTab_NodePreview

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 150 · prototype

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_NodePreview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820121)

<a id="sym-820582"></a>

## FTG_InstanceImpl::SpawnTab_ExportSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 151 · prototype

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_ExportSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820115)

<a id="sym-820583"></a>

## FTG_InstanceImpl::SpawnTab_TG_Properties

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 152 · prototype

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_TG_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820114)

<a id="sym-820584"></a>

## FTG_InstanceImpl::SpawnTab_PreviewSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 153 · prototype

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820112)

<a id="sym-820585"></a>

## FTG_InstanceImpl::SpawnTab_PreviewSceneSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 154 · prototype

```
TSharedRef<SDockTab> FTG_InstanceImpl::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0821.md#sym-820113)

<a id="sym-820586"></a>

## FTG_InstanceImpl::GetEditorViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 155 · prototype

```
TSharedPtr<class STG_EditorViewport> FTG_InstanceImpl::GetEditorViewport() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820111)

<a id="sym-820587"></a>

## FTG_InstanceImpl::SetPreviewAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 157 · prototype

```
bool FTG_InstanceImpl::SetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0821.md#sym-820110)

<a id="sym-820588"></a>

## FTG_InstanceImpl::GetDetailsView

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 158 · function

```
TSharedRef<class IDetailsView> FTG_InstanceImpl::GetDetailsView() const
```

Возвращает результат DetailsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-820589"></a>

## FTG_InstanceImpl::GetPreviewSettingsView

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 159 · function

```
TSharedRef<class IDetailsView> FTG_InstanceImpl::GetPreviewSettingsView() const
```

Возвращает результат PreviewSettingsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает PreviewSettingsView.ToSharedRef()
```

<a id="sym-820590"></a>

## FTG_InstanceImpl::GetPreviewSceneSettingsView

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 160 · function

```
TSharedRef<class IDetailsView> FTG_InstanceImpl::GetPreviewSceneSettingsView() const
```

Возвращает результат PreviewSceneSettingsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает PreviewSceneSettingsView.ToSharedRef()
```

<a id="sym-820591"></a>

## FTG_InstanceImpl::GetExportSettingsView

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 161 · function

```
TSharedRef<class IDetailsView> FTG_InstanceImpl::GetExportSettingsView() const
```

Возвращает результат ExportSettingsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает ExportSettingsView.ToSharedRef()
```

<a id="sym-820592"></a>

## FTG_InstanceImpl::GetParametersView

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 162 · function

```
TSharedRef<class IDetailsView> FTG_InstanceImpl::GetParametersView() const
```

Возвращает результат ParametersView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает ParametersView.ToSharedRef()
```

<a id="sym-820593"></a>

## FTG_InstanceImpl::OnViewportMaterialChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 163 · prototype

```
void FTG_InstanceImpl::OnViewportMaterialChanged()
```

[Разбор связанной реализации](symbols-0821.md#sym-820136)

<a id="sym-820594"></a>

## FTG_InstanceImpl::OnMaterialMappingChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 164 · prototype

```
void FTG_InstanceImpl::OnMaterialMappingChanged()
```

[Разбор связанной реализации](symbols-0821.md#sym-820138)

<a id="sym-820595"></a>

## FTG_InstanceImpl::UpdateExportSettingsUI

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 165 · prototype

```
void FTG_InstanceImpl::UpdateExportSettingsUI()
```

[Разбор связанной реализации](symbols-0821.md#sym-820139)

<a id="sym-820596"></a>

## FTG_InstanceImpl::UpdateParametersUI

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 166 · prototype

```
void FTG_InstanceImpl::UpdateParametersUI()
```

[Разбор связанной реализации](symbols-0821.md#sym-820141)

<a id="sym-820597"></a>

## FTG_InstanceImpl::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 167 · prototype

```
void FTG_InstanceImpl::RefreshViewport()
```

[Разбор связанной реализации](symbols-0821.md#sym-820145)

<a id="sym-820598"></a>

## FTG_InstanceImpl::OnRenderingDone

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 168 · prototype

```
void FTG_InstanceImpl::OnRenderingDone(class UMixInterface * TextureGraph,const struct FInvalidationDetails * Details)
```

[Разбор связанной реализации](symbols-0821.md#sym-820135)

<a id="sym-820599"></a>

## FTG_InstanceImpl::GenerateOutputComboItem

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 169 · prototype

```
TSharedRef<SWidget> FTG_InstanceImpl::GenerateOutputComboItem(TSharedPtr<FName> String)
```

[Разбор связанной реализации](symbols-0821.md#sym-820126)

<a id="sym-820600"></a>

## FTG_InstanceImpl::OnOutputSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 170 · prototype

```
void FTG_InstanceImpl::OnOutputSelectionChanged(TSharedPtr<FName> String,ESelectInfo::Type Arg)
```

[Разбор связанной реализации](symbols-0821.md#sym-820127)

<a id="sym-820601"></a>

## FTG_InstanceImpl::OnExportClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 171 · prototype

```
FReply FTG_InstanceImpl::OnExportClicked(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0821.md#sym-820129)

<a id="sym-820602"></a>

## FTG_InstanceImpl::FTG_InstanceImpl

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 174 · prototype

```
FTG_InstanceImpl::FTG_InstanceImpl(const FTG_InstanceImpl &)
```

Комментарий исходника

```
prevent copying:
```

<a id="sym-820603"></a>

## FTG_InstanceImpl::FTG_InstanceImpl

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 175 · prototype

```
FTG_InstanceImpl::FTG_InstanceImpl(FTG_InstanceImpl &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-820604"></a>

## FTG_InstanceImpl::operator =

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 176 · prototype

```
FTG_InstanceImpl & FTG_InstanceImpl::operator =(FTG_InstanceImpl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-820605"></a>

## FTG_InstanceImpl::operator =

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TG_Exporter.h, строка 177 · prototype

```
FTG_InstanceImpl & FTG_InstanceImpl::operator =(FTG_InstanceImpl &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-820606"></a>

## FTextureGraphEditorModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 37 · prototype

```
UE_API void FTextureGraphEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0821.md#sym-820249)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-820607"></a>

## FTextureGraphEditorModule::ShutdownModule

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 38 · prototype

```
UE_API void FTextureGraphEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0821.md#sym-820250)

<a id="sym-820608"></a>

## FTextureGraphEditorModule::StartTextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 41 · prototype

```
UE_API void FTextureGraphEditorModule::StartTextureGraphEngine()
```

[Разбор связанной реализации](symbols-0821.md#sym-820251)

<a id="sym-820609"></a>

## FTextureGraphEditorModule::ShutdownTextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 42 · prototype

```
UE_API void FTextureGraphEditorModule::ShutdownTextureGraphEngine()
```

[Разбор связанной реализации](symbols-0821.md#sym-820252)

<a id="sym-820610"></a>

## FTextureGraphEditorModule::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 43 · prototype

```
UE_API bool FTextureGraphEditorModule::Tick(float deltaTime)
```

[Разбор связанной реализации](symbols-0821.md#sym-820253)

<a id="sym-820611"></a>

## FTextureGraphEditorModule::RegisterAssetTypeAction

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 44 · prototype

```
UE_API void FTextureGraphEditorModule::RegisterAssetTypeAction(IAssetTools & AssetTools,TSharedRef<IAssetTypeActions> Action)
```

[Разбор связанной реализации](symbols-0821.md#sym-820254)

<a id="sym-820612"></a>

## FTextureGraphEditorModule::UnRegisterAllAssetTypeActions

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 45 · prototype

```
UE_API void FTextureGraphEditorModule::UnRegisterAllAssetTypeActions()
```

[Разбор связанной реализации](symbols-0821.md#sym-820255)

<a id="sym-820613"></a>

## FTextureGraphEditorModule::CreateTextureGraphEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 46 · prototype

```
UE_API TSharedRef<ITG_Editor> FTextureGraphEditorModule::CreateTextureGraphEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTextureGraph * InTextureGraph)
```

[Разбор связанной реализации](symbols-0821.md#sym-820256)

<a id="sym-820614"></a>

## FTextureGraphEditorModule::CreateTextureGraphInstanceEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 47 · prototype

```
UE_API TSharedRef<ITG_Editor> FTextureGraphEditorModule::CreateTextureGraphInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTextureGraphInstance * InTextureGraphInstance)
```

[Разбор связанной реализации](symbols-0821.md#sym-820257)

<a id="sym-820615"></a>

## FTextureGraphEditorModule::GetTextureExporter

Plugins/TextureGraph/Source/TextureGraphEditor/Public/TextureGraphEditorModule.h, строка 50 · function

```
const TUniquePtr<FTG_ExporterUtility> & FTextureGraphEditorModule::GetTextureExporter() const
```

Границы Ctags · строки 50–50

```
50 Возвращает TG_Exporter
```

<a id="sym-820616"></a>

## GetTextureSetMapCS

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 17 · prototype

```
FCriticalSection & GetTextureSetMapCS()
```

Комментарий исходника

```
Defined in TextureSet.cpp: the shared lock that serializes all texture-map access across the
render and game threads (see the note there). Declared here so this translation unit locks the
same instance. The maps are protected; callbacks are always fired outside the lock because they
self-defer to the game thread and touch material/RHI state.
```

<a id="sym-820617"></a>

## TargetTextureSet::TargetTextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 19 · function

```
TargetTextureSet::TargetTextureSet(int32 InId,const FString & InName,RenderMeshPtr InMesh,int32 InWidth,int32 InHeight)
```

AST · строки 19–26

```
20 Инициализирует — : TextureSet(InWidth, InHeight) , Id(InId) , Name(InName) , Mesh(InMesh)
24 Пустое тело функции.
```

<a id="sym-820618"></a>

## TargetTextureSet::~TargetTextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 28 · function

```
TargetTextureSet::~TargetTextureSet()
```

AST · строки 28–32

```
30 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
31 Вызывает Callbacks.Empty()
```

<a id="sym-820619"></a>

## TargetTextureSet::InitTex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 34 · function

```
void TargetTextureSet::InitTex(int32 InTypeIndex)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 34–41

```
40 Вызывает check(false)
```

<a id="sym-820620"></a>

## TargetTextureSet::BindTo

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 43 · function

```
AsyncBufferResultPtr TargetTextureSet::BindTo(RenderMaterial_BPPtr Material,TArray<FMaterialMappingInfo> MaterialMappingInfo)
```

AST · строки 43–61

```
45 Операция — RenderCount++
49 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
50 Вызывает Callbacks.Empty()
55 Перебор — for(const FMaterialMappingInfo MappingInfo : MaterialMappingInfo)
57   Вызывает BindOnTextureUpdate(Material, MappingInfo)
60 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-820621"></a>

## TargetTextureSet::BindTo

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 63 · function

```
AsyncBufferResultPtr TargetTextureSet::BindTo(RenderMaterial_BPPtr Material,FMaterialMappingInfo MaterialMappingInfo)
```

AST · строки 63–70

```
65 Операция — RenderCount++
67 Вызывает BindOnTextureUpdate(Material, MaterialMappingInfo)
69 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-820622"></a>

## TargetTextureSet::UnbindFrom

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 72 · function

```
AsyncBufferResultPtr TargetTextureSet::UnbindFrom(RenderMaterial_BPPtr Material)
```

AST · строки 72–90

```
74 Объявляет — ResourceBindInfo BindInfo;
75 Записывает в BindInfo.Dev значение Device_FX::Get()
77 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
79 Перебор — for(auto TextureEntry : TexturesMap)
81   Если (TexturesMap.Contains(TextureEntry.Key) && !TexturesMap[TextureEntry.Key].expired())
84     Записывает в BindInfo.Target значение TextureEntry.Key.ToString()
85     Вызывает TexturesMap[TextureEntry.Key].lock()->Unbind(Material.get(), BindInfo)
89 Возвращает cti::make_ready_continuable(std::make_shared<BufferResult>())
```

<a id="sym-820623"></a>

## TargetTextureSet::SetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 92 · function

```
void TargetTextureSet::SetMesh(RenderMeshPtr InMesh)
```

Выполняет присваивание Mesh из InMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в Mesh значение InMesh
```

<a id="sym-820624"></a>

## TargetTextureSet::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 97 · function

```
void TargetTextureSet::SetTexture(FName TextureName,TiledBlobRef InTexture)
```

AST · строки 97–130

```
102 Объявляет — TArray<TextureReadyCallback> CallbacksToFire;
105 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
107 Вызывает TextureSet::SetTexture(TextureName, InTexture)
109 Если (BoundTexturesMap.Contains(TextureName))
111   Записывает в BoundTexturesMap[TextureName] значение InTexture
113 Иначе
115   Вызывает BoundTexturesMap.Add(TextureName, InTexture)
118 Если (Callbacks.Contains(TextureName))
120   Записывает в CallbacksToFire значение Callbacks[TextureName]
126 Перебор — for (TextureReadyCallback& Callback : CallbacksToFire)
128   Вызывает Callback(InTexture)
```

<a id="sym-820625"></a>

## TargetTextureSet::FreeAt

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 132 · function

```
void TargetTextureSet::FreeAt(FName TextureName)
```

AST · строки 132–146

```
136 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
138 Вызывает UnRegisterCallback(TextureName)
140 Если (BoundTexturesMap.Contains(TextureName))
142   Вызывает BoundTexturesMap.Remove(TextureName)
145 Вызывает TextureSet::FreeAt(TextureName)
```

<a id="sym-820626"></a>

## TargetTextureSet::Free

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 148 · function

```
void TargetTextureSet::Free()
```

AST · строки 148–160

```
150 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
152 Перебор — for(auto TextureEntry : BoundTexturesMap)
154   Записывает в BoundTexturesMap[TextureEntry.Key] значение TiledBlobRef()
157 Вызывает BoundTexturesMap.Empty()
159 Вызывает TextureSet::Free()
```

<a id="sym-820627"></a>

## TargetTextureSet::BindOnTextureUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 162 · function

```
void TargetTextureSet::BindOnTextureUpdate(RenderMaterial_BPPtr InMaterial,FMaterialMappingInfo MaterialMappingInfo) const
```

AST · строки 162–194

```
164 Объявляет — TextureReadyCallback bindCallback = [this, InMaterial, MaterialMappingInfo](TiledBlobRef Texture) mutable { Util::OnGameThread([this, Texture, InMaterial, MaterialMappingInfo]() { ResourceBindInfo BindInfo; BindInfo.Dev = Device_FX::Get(); if (Texture) { BindInfo.Target = MaterialMappingInfo.MaterialInput.ToString(); //TODO: Need to move it into the Resource Bind Info // Linear textures are now being displayed in linear gamma. // So turning off the conversion to match UE's convention. // InMaterial->SetInt(TEXT("sRGB"), Texture.get()->GetDescriptor().bIsSRGB ? 1 : 0); FString GrayScaleParam = "Is" + BindInfo.Target + "GrayScale"; InMaterial->SetInt(FName(GrayScaleParam), Texture.get()->GetDescriptor().ItemsPerPoint == 1 ? 1 : 0); Texture->OnFinalise().then([=]() { Texture->Bind(InMaterial.get(), BindInfo); }); } }); };
190 Если (MaterialMappingInfo.HasTarget())
192   Вызывает RegisterCallback(bindCallback, MaterialMappingInfo)
```

<a id="sym-820628"></a>

## TargetTextureSet::BindOnTextureUpdate::__anone03f8dea0102

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 165 · function

```
TargetTextureSet::BindOnTextureUpdate::__anone03f8dea0102(TiledBlobRef Texture)
```

Лямбда AST · строки 165–188

```
164 Захват лямбды — [this, InMaterial, MaterialMappingInfo]
166 Вызывает Util::OnGameThread([this, Texture, InMaterial, MaterialMappingInfo]() { ResourceBindInfo BindInfo; BindInfo.Dev = Device_FX::Get(); if (Texture) { BindInfo.Target = MaterialMappingInfo.MaterialInput.ToString(); //TODO: Need to move it into the Resource Bind Info // Linear textures are now being displayed in linear gamma. // So turning off the conversion to match UE's convention. // InMaterial->SetInt(TEXT("sRGB"), Texture.get()->GetDescriptor().bIsSRGB ? 1 : 0); FString GrayScaleParam = "Is" + BindInfo.Target + "GrayScale"; InMaterial->SetInt(FName(GrayScaleParam), Texture.get()->GetDescriptor().ItemsPerPoint == 1 ? 1 : 0); Texture->OnFinalise().then([=]() { Texture->Bind(InMaterial.get(), BindInfo); }); } })
```

<a id="sym-820629"></a>

## TargetTextureSet::BindOnTextureUpdate::__anone03f8dea0102::__anone03f8dea0202

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 167 · function

```
TargetTextureSet::BindOnTextureUpdate::__anone03f8dea0102::__anone03f8dea0202()
```

Лямбда AST · строки 167–187

```
166 Захват лямбды — [this, Texture, InMaterial, MaterialMappingInfo]
168 Объявляет — ResourceBindInfo BindInfo;
169 Записывает в BindInfo.Dev значение Device_FX::Get()
170 Если (Texture)
172   Записывает в BindInfo.Target значение MaterialMappingInfo.MaterialInput.ToString()
178   Объявляет — FString GrayScaleParam = "Is" + BindInfo.Target + "GrayScale";
180   Вызывает InMaterial->SetInt(FName(GrayScaleParam), Texture.get()->GetDescriptor().ItemsPerPoint == 1 ? 1 : 0)
182   Вызывает Texture->OnFinalise().then([=]() { Texture->Bind(InMaterial.get(), BindInfo); })
```

<a id="sym-820630"></a>

## TargetTextureSet::BindOnTextureUpdate::__anone03f8dea0102::__anone03f8dea0202::__anone03f8dea0302

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 183 · function

```
TargetTextureSet::BindOnTextureUpdate::__anone03f8dea0102::__anone03f8dea0202::__anone03f8dea0302()
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [=]
184 Вызывает Texture->Bind(InMaterial.get(), BindInfo)
```

<a id="sym-820631"></a>

## TargetTextureSet::RegisterCallback

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 196 · function

```
void TargetTextureSet::RegisterCallback(TextureReadyCallback Callback,FMaterialMappingInfo MaterialMappingInfo) const
```

AST · строки 196–227

```
198 Объявляет — TiledBlobRef ExistingTexture;
199 Объявляет — bool bHasExisting = false;
202 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
205 Если (BoundTexturesMap.Contains(MaterialMappingInfo.Target))
207   Записывает в ExistingTexture значение BoundTexturesMap[MaterialMappingInfo.Target]
208   Записывает в bHasExisting значение true
212 Если (Callbacks.Contains(MaterialMappingInfo.Target))
214   Вызывает Callbacks[MaterialMappingInfo.Target].Add(Callback)
216 Иначе
218   Вызывает Callbacks.Add(MaterialMappingInfo.Target, TArray<TextureReadyCallback>{Callback})
223 Если (bHasExisting)
225   Вызывает Callback(ExistingTexture)
```

<a id="sym-820632"></a>

## TargetTextureSet::UnRegisterCallback

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.cpp, строка 229 · function

```
void TargetTextureSet::UnRegisterCallback(FName TextureName) const
```

AST · строки 229–237

```
231 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
233 Если (Callbacks.Contains(TextureName))
235   Вызывает Callbacks.Remove(TextureName)
```

<a id="sym-820633"></a>

## TargetTextureSet::InitTex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 34 · prototype

```
UE_API void TargetTextureSet::InitTex(int32 InTypeIndex)
```

[Разбор связанной реализации](symbols-0821.md#sym-820619)

<a id="sym-820634"></a>

## TargetTextureSet::BindOnTextureUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 35 · prototype

```
UE_API void TargetTextureSet::BindOnTextureUpdate(RenderMaterial_BPPtr InMaterial,FMaterialMappingInfo MaterialMappingInfo) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820627)

<a id="sym-820635"></a>

## TargetTextureSet::RegisterCallback

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 36 · prototype

```
UE_API void TargetTextureSet::RegisterCallback(TextureReadyCallback Callback,FMaterialMappingInfo MaterialMappingInfo) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820631)

<a id="sym-820636"></a>

## TargetTextureSet::UnRegisterCallback

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 37 · prototype

```
UE_API void TargetTextureSet::UnRegisterCallback(FName TextureName) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820632)

<a id="sym-820637"></a>

## TargetTextureSet::TargetTextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 39 · prototype

```
UE_API TargetTextureSet::TargetTextureSet(int32 InId,const FString & InName,RenderMeshPtr InMesh,int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0821.md#sym-820617)

<a id="sym-820638"></a>

## TargetTextureSet::~TargetTextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 40 · prototype

```
UE_API TargetTextureSet::~TargetTextureSet()
```

[Разбор связанной реализации](symbols-0821.md#sym-820618)

<a id="sym-820639"></a>

## TargetTextureSet::SetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 42 · prototype

```
UE_API void TargetTextureSet::SetMesh(RenderMeshPtr InMesh)
```

[Разбор связанной реализации](symbols-0821.md#sym-820623)

<a id="sym-820640"></a>

## TargetTextureSet::BindTo

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 44 · prototype

```
UE_API AsyncBufferResultPtr TargetTextureSet::BindTo(RenderMaterial_BPPtr Material,TArray<struct FMaterialMappingInfo> MaterialMappingInfos)
```

[Разбор связанной реализации](symbols-0821.md#sym-820620)

<a id="sym-820641"></a>

## TargetTextureSet::BindTo

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 45 · prototype

```
UE_API AsyncBufferResultPtr TargetTextureSet::BindTo(RenderMaterial_BPPtr Material,struct FMaterialMappingInfo MaterialMappingInfo)
```

[Разбор связанной реализации](symbols-0821.md#sym-820621)

<a id="sym-820642"></a>

## TargetTextureSet::UnbindFrom

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 46 · prototype

```
UE_API AsyncBufferResultPtr TargetTextureSet::UnbindFrom(RenderMaterial_BPPtr Material)
```

[Разбор связанной реализации](symbols-0821.md#sym-820622)

<a id="sym-820643"></a>

## TargetTextureSet::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 48 · prototype

```
UE_API void TargetTextureSet::SetTexture(FName TextureName,TiledBlobRef InTexture)
```

[Разбор связанной реализации](symbols-0821.md#sym-820624)

<a id="sym-820644"></a>

## TargetTextureSet::FreeAt

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 49 · prototype

```
UE_API void TargetTextureSet::FreeAt(FName TextureName)
```

[Разбор связанной реализации](symbols-0821.md#sym-820625)

<a id="sym-820645"></a>

## TargetTextureSet::Free

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 50 · prototype

```
UE_API void TargetTextureSet::Free()
```

[Разбор связанной реализации](symbols-0821.md#sym-820626)

<a id="sym-820646"></a>

## TargetTextureSet::GetId

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 54 · function

```
int32 TargetTextureSet::GetId() const
```

AST · строки 54–54

```
54 Возвращает Id
```

<a id="sym-820647"></a>

## TargetTextureSet::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 55 · function

```
FString TargetTextureSet::GetName() const
```

AST · строки 55–55

```
55 Возвращает Name
```

<a id="sym-820648"></a>

## TargetTextureSet::GetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 56 · function

```
RenderMeshPtr TargetTextureSet::GetMesh() const
```

AST · строки 56–56

```
56 Возвращает Mesh
```

<a id="sym-820649"></a>

## TargetTextureSet::GetRenderCount

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TargetTextureSet.h, строка 57 · function

```
int32 TargetTextureSet::GetRenderCount() const
```

AST · строки 57–57

```
57 Возвращает RenderCount
```

<a id="sym-820650"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 57 · function

```
TexDescriptor::TexDescriptor()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-820651"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 61 · function

```
TexDescriptor::TexDescriptor(uint32 InWidth,uint32 InHeight,EPixelFormat InFormat)
```

AST · строки 61–68

```
62 Инициализирует — : Name(Util::RandomID()) , Width(InWidth) , Height(InHeight) , Format(InFormat) , NumChannels(TextureHelper::GetChannelsFromPixelFormat(InFormat))
67 Пустое тело функции.
```

<a id="sym-820652"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 70 · function

```
TexDescriptor::TexDescriptor(uint32 InWidth,uint32 InHeight,EPixelFormat InFormat,bool bInSRGB)
```

AST · строки 70–78

```
71 Инициализирует — : Name(Util::RandomID()) , Width(InWidth) , Height(InHeight) , Format(InFormat) , NumChannels(TextureHelper::GetChannelsFromPixelFormat(InFormat)) , bIsSRGB(bInSRGB)
77 Пустое тело функции.
```

<a id="sym-820653"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 80 · function

```
TexDescriptor::TexDescriptor(uint32 InWidth,uint32 InHeight,EPixelFormat InFormat,bool bInMipMaps,bool bInAutoGenerateMipMaps,bool bInSRGB)
```

AST · строки 80–90

```
81 Инициализирует — : Name(Util::RandomID()) , Width(InWidth) , Height(InHeight) , Format(InFormat) , NumChannels(TextureHelper::GetChannelsFromPixelFormat(InFormat)) , bMipMaps(bInMipMaps) , bAutoGenerateMipMaps(bInAutoGenerateMipMaps) , bIsSRGB(bInSRGB)
89 Пустое тело функции.
```

<a id="sym-820654"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 92 · function

```
TexDescriptor::TexDescriptor(UTexture2D * TextureObj)
```

AST · строки 92–103

```
93 Инициализирует — : Name(TextureObj->GetName()) , Width(TextureObj->GetSizeX()) , Height(TextureObj->GetSizeY()) , Format(TextureObj->GetPixelFormat()) , NumChannels(TextureHelper::GetChannelsFromPixelFormat(Format)) , bMipMaps(TextureObj->GetNumMips() > 1) , bIsSRGB(TextureObj->SRGB != 0) , bCompress(!TextureObj->IsUncompressed()) , ClearColor(FLinearColor::Black)
102 Пустое тело функции.
```

<a id="sym-820655"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 105 · function

```
TexDescriptor::TexDescriptor(UTextureRenderTarget2D * RT)
```

AST · строки 105–115

```
106 Инициализирует — : Name(RT->GetName()) , Width((uint32)RT->GetSurfaceWidth()) , Height((uint32)RT->GetSurfaceHeight()) , Format(TextureHelper::GetPixelFormatFromRenderTargetFormat(RT->RenderTargetFormat)) , NumChannels(TextureHelper::GetChannelsFromPixelFormat(Format)) , bMipMaps(RT->GetNumMips() > 1) , bIsSRGB(RT->IsSRGB()) , ClearColor(RT->ClearColor)
114 Пустое тело функции.
```

<a id="sym-820656"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 117 · function

```
TexDescriptor::TexDescriptor(const BufferDescriptor & InDesc)
```

AST · строки 117–129

```
118 Инициализирует — : Name(InDesc.Name) , Width(InDesc.Width) , Height(InDesc.Height) , Format(InDesc.PixelFormat()) , NumChannels(InDesc.ItemsPerPoint) , bMipMaps(InDesc.bMipMaps) , bIsSRGB(InDesc.bIsSRGB) , bUAV(InDesc.RequiresUAV()) , ClearColor(InDesc.DefaultValue)
127 Пустое тело функции.
```

<a id="sym-820657"></a>

## TexDescriptor::HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 131 · function

```
HashType TexDescriptor::HashValue() const
```

AST · строки 131–143

```
133 Объявляет — HashTypeVec Sources = { Format_HashValue(), MX_HASH_VAL_DEF(ClearColor.R), MX_HASH_VAL_DEF(ClearColor.G), MX_HASH_VAL_DEF(ClearColor.B), MX_HASH_VAL_DEF(ClearColor.A), };
142 Возвращает DataUtil::Hash(Sources)
```

<a id="sym-820658"></a>

## TexDescriptor::Format_HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 145 · function

```
HashType TexDescriptor::Format_HashValue() const
```

AST · строки 145–158

```
147 Объявляет — HashTypeVec Sources = { MX_HASH_VAL_DEF(Width), MX_HASH_VAL_DEF(Height), MX_HASH_VAL_DEF(Format), MX_HASH_VAL_DEF(NumChannels), MX_HASH_VAL_DEF(bIsSRGB), MX_HASH_VAL_DEF(bCompress), };
157 Возвращает DataUtil::Hash(Sources)
```

<a id="sym-820659"></a>

## TexDescriptor::ToBufferDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 160 · function

```
BufferDescriptor TexDescriptor::ToBufferDescriptor(uint32 NewWidth,uint32 NewHeight) const
```

AST · строки 160–176

```
162 Если (!NewWidth)
163   Записывает в NewWidth значение Width
164 Если (!NewHeight)
165   Записывает в NewHeight значение Height
167 Объявляет — BufferFormat BufferFormat = BufferDescriptor::BufferFormatFromPixelFormat(Format);
168 Объявляет — uint32 ItemsPerPoint = NumChannels;
170 Объявляет — BufferDescriptor Desc(NewWidth, NewHeight, ItemsPerPoint, BufferFormat, ClearColor, BufferType::Image, bMipMaps, bIsSRGB);
171 Записывает в Desc.Name значение Name
172 Если (bUAV)
173   Вызывает Desc.AddMetadata(RawBufferMetadataDefs::G_FX_UAV)
175 Возвращает Desc
```

<a id="sym-820660"></a>

## TexDescriptor::GetPitch

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 178 · function

```
size_t TexDescriptor::GetPitch() const
```

AST · строки 178–181

```
180 Возвращает Width * TextureHelper::GetBppFromPixelFormat(Format) / 8
```

<a id="sym-820661"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 186 · function

```
Tex::Tex(int32 Width,int32 Height,EPixelFormat PixelFormat)
```

AST · строки 186–192

```
187 Инициализирует — : Desc(Width, Height, PixelFormat) , bNoCache(TextureGraphEngine::GetBlobber() && !TextureGraphEngine::GetBlobber()->IsCacheEnabled())
190 Вызывает Free()
191 Вызывает InitRT()
```

<a id="sym-820662"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 194 · function

```
Tex::Tex(const TexDescriptor & InDesc)
```

AST · строки 194–198

```
195 Инициализирует — : Desc(InDesc) , bNoCache(TextureGraphEngine::GetBlobber() && !TextureGraphEngine::GetBlobber()->IsCacheEnabled())
197 Пустое тело функции.
```

<a id="sym-820663"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 200 · function

```
Tex::Tex(RawBufferPtr RawObj)
```

AST · строки 200–205

```
201 Инициализирует — : Desc(RawObj->GetDescriptor()) , bNoCache(TextureGraphEngine::GetBlobber() && !TextureGraphEngine::GetBlobber()->IsCacheEnabled())
204 Вызывает LoadRaw(RawObj)
```

<a id="sym-820664"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 207 · function

```
Tex::Tex(UTexture2D * Texture)
```

AST · строки 207–212

```
208 Инициализирует — : Texture(Texture) , Desc(Texture) , bNoCache(TextureGraphEngine::GetBlobber() && !TextureGraphEngine::GetBlobber()->IsCacheEnabled())
211 Пустое тело функции.
```

<a id="sym-820665"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 214 · function

```
Tex::Tex(UTextureRenderTarget2D * RT)
```

AST · строки 214–219

```
215 Инициализирует — : RT(RT) , Desc(RT) , bNoCache(TextureGraphEngine::GetBlobber() && !TextureGraphEngine::GetBlobber()->IsCacheEnabled())
218 Пустое тело функции.
```

<a id="sym-820666"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 221 · function

```
Tex::Tex()
```

AST · строки 221–223

```
221 Инициализирует — : bNoCache(TextureGraphEngine::GetBlobber() && !TextureGraphEngine::GetBlobber()->IsCacheEnabled())
222 Пустое тело функции.
```

<a id="sym-820667"></a>

## Tex::~Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 225 · function

```
Tex::~Tex()
```

Передаёт управление Free без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает Free()
```

<a id="sym-820668"></a>

## Tex::FreeTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 230 · function

```
void Tex::FreeTexture(UTexture2D ** Texture)
```

AST · строки 230–236

```
232 Если (Texture && *Texture)
234   Записывает в (*Texture) значение nullptr
```

<a id="sym-820669"></a>

## Tex::FreeGenericTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 238 · function

```
void Tex::FreeGenericTexture(UTexture ** Texture)
```

AST · строки 238–250

```
240 Если (Texture && *Texture)
242   Вызывает UE_LOGF(LogTexture, Verbose, "Deleting Texture: %ls [Ptr = 0x%llx]", *((*Texture)->GetName()), (*Texture))
243   Объявляет — FTextureResource* TextureResource = (*Texture)->GetResource();
245   Если (!TextureGraphEngine::IsDestroying() && TextureResource && TextureResource->IsInitialized())
246     Вызывает (*Texture)->ReleaseResource()
248   Записывает в (*Texture) значение nullptr
```

<a id="sym-820670"></a>

## Tex::FreeRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 252 · function

```
void Tex::FreeRT(UTextureRenderTarget2D ** RT)
```

AST · строки 252–264

```
254 Если (RT && *RT)
256   Вызывает UE_LOGF(LogTexture, Verbose, "Deleting render target: %ls [Ptr = 0x%llx]", *((*RT)->GetName()), (*RT))
257   Объявляет — FTextureResource* RTResource = (*RT)->GetResource();
259   Если (!TextureGraphEngine::IsDestroying() && RTResource && RTResource->IsInitialized())
260     Вызывает (*RT)->ReleaseResource()
262   Записывает в (*RT) значение nullptr
```

<a id="sym-820671"></a>

## Tex::Free

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 266 · function

```
void Tex::Free()
```

AST · строки 266–277

```
268 Вызывает check(IsInGameThread())
270 Ветка препроцессора — #if WITH_EDITOR
272   Если (TextureGraphEngine::IsDestroying())
273     Завершает вызов без значения
275 Вызывает FreeTexture(ToRawPtr(MutableView(Texture)))
276 Вызывает FreeRT(ToRawPtr(MutableView(RT)))
```

<a id="sym-820672"></a>

## Tex::InvalidateCached

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 279 · function

```
void Tex::InvalidateCached()
```

AST · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-820673"></a>

## Tex::SetFilter

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 283 · function

```
void Tex::SetFilter(TextureFilter FilterValue)
```

AST · строки 283–292

```
285 Записывает в Filter значение FilterValue
287 Если (RT)
288   Записывает в RT->Filter значение TEnumAsByte<TextureFilter>(Filter)
290 Если (Texture)
291   Записывает в Texture->Filter значение TEnumAsByte<TextureFilter>(Filter)
```

<a id="sym-820674"></a>

## Tex::InitTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 294 · function

```
void Tex::InitTexture(const uint8 * SrcPixels,size_t Length)
```

AST · строки 294–312

```
296 Вызывает check(IsInGameThread())
298 Вызывает Free()
301 Объявляет — auto Package = Util::GetTexturesPackage();
302 Объявляет — FName Name = *Desc.Name;
304 Если (Desc.Name.IsEmpty())
305   Записывает в Name значение MakeUniqueObjectName(Package, UTexture2D::StaticClass())
307 Записывает в Texture значение CreateTexture(Desc.Width, Desc.Height, Desc.Format, Desc.bIsSRGB, Package)
310 Если (SrcPixels)
311   Вызывает UpdateRaw(SrcPixels, Length)
```

<a id="sym-820675"></a>

## Tex::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 314 · function

```
void Tex::UpdateRaw(const uint8 * Data,size_t Length)
```

AST · строки 314–335

```
316 Объявляет — auto Package = Util::GetTexturesPackage();
318 Вызывает check(Texture)
319 Вызывает check(Texture->GetPlatformData())
320 Вызывает check(Texture->GetPlatformData()->Mips.Num() > 0)
322 Объявляет — uint8* MipData = static_cast<uint8*>(Texture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
323 Объявляет — size_t DataSize = Texture->GetPlatformData()->Mips[0].BulkData.GetBulkDataSize();
325 Вызывает check(Length >= DataSize)
328 Вызывает FMemory::Memcpy(MipData, Data, DataSize)
330 Вызывает Texture->GetPlatformData()->Mips[0].BulkData.Unlock()
332 Вызывает SetFilter(Filter)
334 Вызывает Texture->UpdateResource()
```

<a id="sym-820676"></a>

## Tex::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 337 · function

```
void Tex::UpdateRaw(RawBufferPtr RawObj)
```

AST · строки 337–347

```
339 Вызывает check(IsInGameThread())
341 Записывает в Desc значение TexDescriptor(RawObj->GetDescriptor())
343 Объявляет — const uint8* Data = RawObj->GetData();
344 Объявляет — const size_t Length = RawObj->GetLength();
346 Вызывает UpdateRaw(Data, Length)
```

<a id="sym-820677"></a>

## Tex::InitRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 349 · function

```
void Tex::InitRT(bool ForceFloat)
```

AST с фрагментами · строки 349–399

```
351 Вызывает SCOPE_CYCLE_COUNTER(STAT_Tex_InitRT)
352 Вызывает check(IsInGameThread())
353 Вызывает check(Desc.Width > 0 && Desc.Height > 0)
355 Вызывает UE_LOGF(LogTexture, VeryVerbose, "InitRT: Freeing existing Texture: %ls", *Desc.Name)
357 Вызывает Free()
359 Вызывает UE_LOGF(LogTexture, VeryVerbose, "InitRT: Existing Texture freed: %ls", *Desc.Name)
361 Если (ForceFloat)
363   Объявляет — BufferDescriptor BuffDesc = Desc.ToBufferDescriptor();
365   Если (BuffDesc.Format != BufferFormat::Float)
367     Записывает в BuffDesc.Format значение BufferFormat::Float
368     Записывает в Desc.Format значение BuffDesc.PixelFormat()
372 Объявляет — FString DescName = Desc.Name.Left(std::min(NAME_SIZE / 2, Desc.Name.Len()));
373 Объявляет — const FName Name = *FString::Printf(TEXT("%s [RT]"), *DescName);
374 Объявляет — const auto Package = Util::GetRenderTargetPackage();
375 Объявляет — const FName UniqueName = MakeUniqueObjectName(Package, UTextureRenderTarget2D::StaticClass(), Name);
376 Записывает в RT значение NewObject<UTextureRenderTarget2D>(Package, UniqueName)
378 Вызывает UE_LOGF(LogTexture, VeryVerbose, "InitRT: Creating new render target: %ls", *Name.ToString())
380 Вызывает check(RT)
382 Записывает в RT->ClearColor значение Desc.ClearColor
384 Если (Desc.bMipMaps && Desc.bAutoGenerateMipMaps)
386   Записывает в RT->bAutoGenerateMips значение true
389 Записывает в RT->MipsSamplerFilter значение Filter
390 Записывает в RT->SRGB значение Desc.bIsSRGB
391 Записывает в RT->bForceLinearGamma значение !Desc.bIsSRGB
392 Записывает в RT->bCanCreateUAV значение Desc.bUAV
393 Записывает в RT->RenderTargetFormat значение TextureHelper::GetRenderTargetFormatFromPixelFormat(Desc.Format)
394 Записывает в RT->OverrideFormat значение Desc.Format
395 Записывает в RT->LODBias значение 0
396 Записывает в RT->SizeX значение Desc.Width
397 Записывает в RT->SizeY значение Desc.Height
398 Вызывает RT->UpdateResource()
```

<a id="sym-820678"></a>

## Tex::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 401 · function

```
FString Tex::GetReferencerName() const
```

AST · строки 401–404

```
403 Возвращает Desc.Name
```

<a id="sym-820679"></a>

## Tex::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 406 · function

```
void Tex::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 406–422

```
409 Если (!TextureGraphEngine::GetBlobber()->IsCacheEnabled() || bNoCache)
412   Записывает в RT значение nullptr
413   Записывает в Texture значение nullptr
414   Завершает вызов без значения
417 Если (RT)
418   Вызывает Collector.AddReferencedObject(RT)
420 Если (Texture)
421   Вызывает Collector.AddReferencedObject(Texture)
```

<a id="sym-820680"></a>

## Tex::LoadRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 424 · function

```
AsyncActionResultPtr Tex::LoadRaw(RawBufferPtr RawObj)
```

AST · строки 424–445

```
426 Вызывает check(IsInGameThread())
428 Если (RawObj)
430   Записывает в Desc значение TexDescriptor(RawObj->GetDescriptor())
431   Обновляет Desc.Name операцией += с FString::Printf(TEXT(".%llu"), RawObj->Hash()->Value())
438 Объявляет — const uint8* Data = RawObj ? RawObj->GetData() : nullptr;
439 Объявляет — const size_t DataLength = RawObj ? RawObj->GetLength() : 0;
441 Вызывает InitTexture(Data, DataLength)
444 Возвращает cti::make_ready_continuable(std::make_shared<ActionResult>(nullptr))
```

<a id="sym-820681"></a>

## Tex::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 447 · function

```
bool Tex::IsNull() const
```

AST · строки 447–456

```
449 Если (RT || Texture)
450   Возвращает false
455 Возвращает true
```

<a id="sym-820682"></a>

## Tex::ReadPixels

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 458 · function

```
TArray<FColor> Tex::ReadPixels()
```

AST · строки 458–474

```
460 Объявляет — TArray<FColor> Colors;
461 Если (RT)
463   Объявляет — FTextureRenderTargetResource* RenderTarget = RT->GameThread_GetRenderTargetResource();
464   Вызывает RenderTarget->ReadPixels(Colors)
467 Если (Texture)
470   Вызывает check(false)
473 Возвращает Colors
```

<a id="sym-820683"></a>

## Tex::LoadFlat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 476 · function

```
AsyncActionResultPtr Tex::LoadFlat()
```

AST · строки 476–516

```
478 Вызывает check(IsInGameThread())
480 Если (!IsValid(RT))
481   Вызывает InitRT(false)
494 Возвращает cti::make_continuable<ActionResultPtr>([this](auto&& Promise) mutable { try { Device_FX::Get()->Use().then([this, Promise = std::forward<decltype(Promise)>(Promise)]() mutable { Clear(Device_FX::Get()->RHI()); Util::OnGameThread([this, Promise = std::forward<decltype(Promise)>(Promise)]() mutable { /// Go back to the game thread Promise.set_value(std::make_shared<ActionResult>(nullptr)); }); }); } catch (...) { Promise.set_exception(std::current_exception()); } })
```

<a id="sym-820684"></a>

## Tex::LoadFlat::__anon75353ad70102

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 495 · function

```
Tex::LoadFlat::__anon75353ad70102(auto&& Promise)
```

Лямбда AST · строки 495–515

```
494 Захват лямбды — [this]
496 Защищённый блок — try
498   Вызывает Device_FX::Get()->Use().then([this, Promise = std::forward<decltype(Promise)>(Promise)]() mutable { Clear(Device_FX::Get()->RHI()); Util::OnGameThread([this, Promise = std::forward<decltype(Promise)>(Promise)]() mutable { /// Go back to the game thread Promise.set_value(std::make_shared<ActionResult>(nullptr)); }); })
510   Обработчик исключения — catch (...)
512     Вызывает Promise.set_exception(std::current_exception())
```

<a id="sym-820685"></a>

## Tex::LoadFlat::__anon75353ad70102::__anon75353ad70202

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 499 · function

```
Tex::LoadFlat::__anon75353ad70102::__anon75353ad70202()
```

Лямбда AST · строки 499–507

```
498 Захват лямбды — [this, Promise = std::forward<decltype(Promise)>(Promise)]
500 Вызывает Clear(Device_FX::Get()->RHI())
502 Вызывает Util::OnGameThread([this, Promise = std::forward<decltype(Promise)>(Promise)]() mutable { /// Go back to the game thread Promise.set_value(std::make_shared<ActionResult>(nullptr)); })
```

<a id="sym-820686"></a>

## Tex::LoadFlat::__anon75353ad70102::__anon75353ad70202::__anon75353ad70302

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 503 · function

```
Tex::LoadFlat::__anon75353ad70102::__anon75353ad70202::__anon75353ad70302()
```

Лямбда AST · строки 503–506

```
502 Захват лямбды — [this, Promise = std::forward<decltype(Promise)>(Promise)]
505 Вызывает Promise.set_value(std::make_shared<ActionResult>(nullptr))
```

<a id="sym-820687"></a>

## Tex::CreateTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 518 · function

```
UTexture2D * Tex::CreateTexture(uint32 Width,uint32 Height,EPixelFormat Format,bool sRGB,UObject * Package)
```

AST · строки 518–583

```
520 Объявляет — UTexture2D* NewTexture = nullptr;
522 Если (Width > 0 && Height > 0 && (Width % GPixelFormats[Format].BlockSizeX) == 0 && (Height % GPixelFormats[Format].BlockSizeY) == 0)
526   Если (!Package)
527     Записывает в Package значение Util::GetTexturesPackage()
529   Объявляет — const FName UniqueName = MakeUniqueObjectName(Package, UTexture2D::StaticClass(), *Desc.Name);
530   Записывает в NewTexture значение NewObject<UTexture2D>(Package, UniqueName)
531   Записывает в NewTexture->SRGB значение sRGB
533   Объявляет — const int32 NumBlocksX = Width / GPixelFormats[Format].BlockSizeX;
534   Объявляет — const int32 NumBlocksY = Height / GPixelFormats[Format].BlockSizeY;
536   Если (Width <= 0 || Height <= 0)
538     Вызывает UE_LOGF(LogTexture, Warning, "Negative size specified for UTexture2D::CreateTransient()")
539     Возвращает nullptr
542   Если ((Width % GPixelFormats[Format].BlockSizeX) || (Height % GPixelFormats[Format].BlockSizeY))
545     Вызывает UE_LOGF(LogTexture, Warning, "Size specified isn't valid for block-based pixel format in UTexture2D::CreateTransient()")
546     Возвращает nullptr
549   Объявляет — FGuardedInt64 BytesForImageValidation = FGuardedInt64(NumBlocksX) * NumBlocksY * GPixelFormats[Format].BlockBytes;
550   Если (BytesForImageValidation.IsValid() == false)
552     Вызывает UE_LOGF(LogTexture, Warning, "Size specified overflows in UTexture2D::CreateTransient()")
553     Возвращает nullptr
556   Объявляет — int64 BytesForImage = BytesForImageValidation.Get(0);
558   Вызывает NewTexture->SetPlatformData(new FTexturePlatformData())
559   Записывает в NewTexture->GetPlatformData()->SizeX значение Width
560   Записывает в NewTexture->GetPlatformData()->SizeY значение Height
561   Вызывает NewTexture->GetPlatformData()->SetNumSlices(1)
562   Записывает в NewTexture->GetPlatformData()->PixelFormat значение Format
565   Объявляет — FTexture2DMipMap* Mip = new FTexture2DMipMap(Width, Height, 1);
566   Вызывает NewTexture->GetPlatformData()->Mips.Add(Mip)
567   Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
568   Объявляет — void* DestImageData = Mip->BulkData.Realloc(BytesForImage);
569   Вызывает memset(DestImageData, 0, BytesForImage)
570   Вызывает Mip->BulkData.Unlock()
572   Вызывает NewTexture->UpdateResource()
574   Возвращает NewTexture
577 Иначе
579   Вызывает UE_LOGF(LogTexture, Warning, "Invalid parameters specified for UTexture2D::CreateTransient()")
582 Возвращает NewTexture
```

<a id="sym-820688"></a>

## Tex::InitTextureHDR

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 632 · function

```
UTexture2D * Tex::InitTextureHDR(const TArray<uint8> & Buffer,UPackage * Package)
```

AST · строки 632–692

```
639 Объявляет — FImage Image;
640 Если ( ! FImageUtils::DecompressImage(Buffer.GetData(),Buffer.Num(),Image) )
642   Возвращает nullptr
645 Объявляет — ERawImageFormat::Type NewFormat;
646 Объявляет — EPixelFormat PixelFormat = FImageCoreUtils::GetPixelFormatForRawImageFormat(Image.Format,&NewFormat);
647 Если ( Image.Format != NewFormat )
650   Вызывает Image.ChangeFormat(NewFormat, ERawImageFormat::GetDefaultGammaSpace(NewFormat) )
652   Записывает в PixelFormat значение FImageCoreUtils::GetPixelFormatForRawImageFormat(Image.Format)
655 Если (Desc.Name.IsEmpty())
657   Записывает в Desc.Name значение MakeUniqueObjectName(Package, UTexture2D::StaticClass()).ToString()
660 Объявляет — const int32 Width = Image.GetWidth();
661 Объявляет — const int32 Height = Image.GetHeight();
663 Объявляет — UTexture2D* NewTexture = CreateTexture(Width, Height, PixelFormat, Desc.bIsSRGB, Package);
665 Если ( !NewTexture)
667   Возвращает nullptr
670 Объявляет — void * MipData = NewTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
671 Вызывает check(MipData)
674 Объявляет — int64 BulkDataSize = NewTexture->GetPlatformData()->Mips[0].BulkData.GetBulkDataSize();
675 Вызывает check(BulkDataSize == Image.RawData.Num())
677 Если ( BulkDataSize == Image.RawData.Num())
679   Вызывает FMemory::Memcpy(MipData, Image.RawData.GetData(), BulkDataSize)
682 Вызывает NewTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
689 Вызывает NewTexture->UpdateResource()
691 Возвращает NewTexture
```

<a id="sym-820689"></a>

## Tex::InitTextureDefault

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 694 · function

```
UTexture2D * Tex::InitTextureDefault(int32 Width,int32 Height,EPixelFormat PixelFormat,const uint8 * UncompressedData,size_t UncompressedDataSize,UObject * Package)
```

AST · строки 694–738

```
696 Вызывает check(IsInGameThread())
697 Вызывает check(UncompressedData)
699 Обновляет Desc.Name операцией += с MakeUniqueObjectName(Package, UTexture2D::StaticClass()).ToString()
701 Объявляет — UTexture2D* NewTexture = CreateTexture(Width, Height, PixelFormat, Desc.bIsSRGB, Package);
703 Если (NewTexture)
705   Ветка препроцессора — #if 0
706     Вызывает check(UncompressedData && UncompressedDataSize)
708     Вызывает NewTexture->SetPlatformData(new FTexturePlatformData())
709     Записывает в NewTexture->GetPlatformData()->SizeX значение Width
710     Записывает в NewTexture->GetPlatformData()->SizeY значение Height
711     Вызывает NewTexture->GetPlatformData()->SetNumSlices(1)
712     Записывает в NewTexture->GetPlatformData()->PixelFormat значение PixelFormat
715     Объявляет — FTexture2DMipMap* Mip = new FTexture2DMipMap(Width, Height, 1);
716     Вызывает NewTexture->GetPlatformData()->Mips.Add(Mip)
718     Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
719     Объявляет — void* DestImageData = Mip->BulkData.Realloc(UncompressedDataSize);
720     Вызывает FMemory::Memcpy(DestImageData, UncompressedData, UncompressedDataSize)
721     Вызывает Mip->BulkData.Unlock()
722     Вызывает NewTexture->UpdateResource()
725   Объявляет — uint8* MipData = static_cast<uint8*>(NewTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
726   Объявляет — int64 MipSize = NewTexture->GetPlatformData()->Mips[0].BulkData.GetBulkDataSize();
728   Вызывает check(MipSize == UncompressedDataSize)
731   Вызывает FMemory::Memcpy(MipData, UncompressedData, MipSize)
732   Вызывает NewTexture->GetPlatformData()->Mips[0].BulkData.Unlock()
734   Вызывает NewTexture->UpdateResource()
737 Возвращает NewTexture
```

<a id="sym-820690"></a>

## UncompressJpeg

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 740 · function

```
bool UncompressJpeg(const ERGBFormat Format,int32 BitDepth,int32 Width,int32 Height,TArray<uint8> & compressedData,TArray<uint8> & UncompressedData)
```

AST · строки 740–801

```
744 Объявляет — int TJPixelFormat;
745 Выбор ветви — switch (Format)
747   Ветка ERGBFormat::BGRA
748     Записывает в TJPixelFormat значение TJPF_BGRA
749     Выходит из ближайшего цикла или switch — break;
750   Ветка ERGBFormat::Gray
751     Записывает в TJPixelFormat значение TJPF_GRAY
752     Выходит из ближайшего цикла или switch — break;
753   Ветка ERGBFormat::RGBA
754     Записывает в TJPixelFormat значение TJPF_RGBA
755     Выходит из ближайшего цикла или switch — break;
756   Ветка default
757     Записывает в TJPixelFormat значение TJPF_RGBA
758     Выходит из ближайшего цикла или switch — break;
761 Вызывает check(UncompressedData.Num() == 0)
764 Объявляет — int NumChannels = 0;
765 Если ((Format == ERGBFormat::RGBA || Format == ERGBFormat::BGRA))
767   Записывает в NumChannels значение 4
769 Иначе
769   Если (Format == ERGBFormat::Gray)
771     Записывает в NumChannels значение 1
773   Иначе
775     Возвращает false
778 Объявляет — void* Decompressor(tjInitDecompress());
779 Вызывает check(Decompressor)
780 Вызывает check(compressedData.Num())
782 Вызывает UncompressedData.Reset(Width * Height * NumChannels)
783 Вызывает UncompressedData.AddUninitialized(Width * Height * NumChannels)
785 Объявляет — int Flag = TJFLAG_PROGRESSIVE;
786 Если (tjDecompress2(Decompressor, compressedData.GetData(), compressedData.Num(), UncompressedData.GetData(), Width, 0, Height, TJPixelFormat, Flag) != 0)
789   Возвращает false
800 Возвращает true
```

<a id="sym-820691"></a>

## Tex::CopyImageToBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 803 · function

```
bool Tex::CopyImageToBuffer(EPixelFormat & PixelFormat,int32 & Width,int32 & Height,TArray<uint8> & InputBuffer,TArray<uint8> & OutputBuffer)
```

AST · строки 803–875

```
807 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
809 Объявляет — EImageFormat ImageFormat = ImageWrapperModule.DetectImageFormat(InputBuffer.GetData(), InputBuffer.GetAllocatedSize());
811 Если (ImageFormat != EImageFormat::Invalid)
813   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
815   Объявляет — bool isOperationSuccess = ImageWrapper->SetCompressed((void*)InputBuffer.GetData(), InputBuffer.GetAllocatedSize());
817   Если (isOperationSuccess)
819     Записывает в PixelFormat значение PF_Unknown
820     Объявляет — ERGBFormat RGBFormat = ImageWrapper->GetFormat();
822     Объявляет — int32 BitDepth = ImageWrapper->GetBitDepth();
824     Записывает в Width значение ImageWrapper->GetWidth()
825     Записывает в Height значение ImageWrapper->GetHeight()
827     Если (BitDepth == 16)
829       Если (RGBFormat == ERGBFormat::GrayF)
831         Записывает в PixelFormat значение PF_R16F
832         Записывает в RGBFormat значение ERGBFormat::GrayF
834       Иначе
836         Записывает в PixelFormat значение PF_FloatRGBA
837         Записывает в RGBFormat значение ERGBFormat::RGBAF
840     Иначе
840       Если (BitDepth == 8)
842         Записывает в PixelFormat значение PF_B8G8R8A8
843         Записывает в RGBFormat значение ERGBFormat::BGRA
846         Если (ImageFormat == EImageFormat::JPEG)
848           Вызывает UncompressJpeg(RGBFormat, BitDepth, Width, Height, InputBuffer, OutputBuffer)
849           Возвращает true
852       Иначе
852         Если (BitDepth == 32)
854           Если (RGBFormat == ERGBFormat::GrayF)
856             Записывает в PixelFormat значение PF_R32_FLOAT
857             Записывает в RGBFormat значение ERGBFormat::GrayF
859           Иначе
861             Записывает в PixelFormat значение PF_A32B32G32R32F
862             Записывает в RGBFormat значение ERGBFormat::RGBAF
865         Иначе
867           Вызывает UE_LOGF(LogTexture, Warning, "Error creating Texture. Bit depth is unsupported. (%d)", BitDepth)
868           Возвращает false
871     Возвращает ImageWrapper->GetRaw(RGBFormat, BitDepth, OutputBuffer)
874 Возвращает false
```

<a id="sym-820692"></a>

## Tex::GenerateMips

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 882 · function

```
void Tex::GenerateMips()
```

AST · строки 882–898

```
884 Если (!Desc.bMipMaps)
885   Завершает вызов без значения
888 Вызывает check(RT)
889 Вызывает Util::OnRenderingThread([this](FRHICommandListImmediate& RHI) mutable { FRDGBuilder GraphBuilder(RHI); TRefCountPtr<IPooledRenderTarget> PooledRenderTarget = CreateRenderTarget(GetRHITexture(), TEXT("MipGeneration")); FRDGTextureRef TextureRDG = GraphBuilder.RegisterExternalTexture(PooledRenderTarget); // TODO: get FeatureLevel from an outside source. ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel; FGenerateMips::Execute(GraphBuilder, FeatureLevel, TextureRDG); })
```

<a id="sym-820693"></a>

## Tex::GenerateMips::__anon75353ad70402

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 890 · function

```
Tex::GenerateMips::__anon75353ad70402(FRHICommandListImmediate& RHI)
```

Лямбда AST · строки 890–897

```
889 Захват лямбды — [this]
891 Объявляет — FRDGBuilder GraphBuilder(RHI);
892 Объявляет — TRefCountPtr<IPooledRenderTarget> PooledRenderTarget = CreateRenderTarget(GetRHITexture(), TEXT("MipGeneration"));
893 Объявляет — FRDGTextureRef TextureRDG = GraphBuilder.RegisterExternalTexture(PooledRenderTarget);
895 Объявляет — ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
896 Вызывает FGenerateMips::Execute(GraphBuilder, FeatureLevel, TextureRDG)
```

<a id="sym-820694"></a>

## Tex::Raw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 900 · function

```
RawBufferPtr Tex::Raw(const BufferDescriptor * SrcDesc) const
```

AST · строки 900–912

```
902 Вызывает check(RT || Texture)
904 Объявляет — auto TexDesc = Desc.ToBufferDescriptor();
905 Если (SrcDesc)
906   Записывает в TexDesc значение *SrcDesc
908 Если (Texture)
909   Возвращает TextureHelper::RawFromTexture(Texture, TexDesc)
911 Возвращает TextureHelper::RawFromRT(RT, TexDesc)
```

<a id="sym-820695"></a>

## Tex::GetMemSize

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 914 · function

```
size_t Tex::GetMemSize() const
```

AST · строки 914–919

```
916 Если (Texture || RT)
917   Возвращает Desc.ToBufferDescriptor().Size()
918 Возвращает 0
```

<a id="sym-820696"></a>

## Tex::TransferTextureToRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 921 · function

```
void Tex::TransferTextureToRT(FRHICommandListImmediate & RHI,UTexture2D ** TextureToTransfer,bool FreeAfterUse)
```

AST · строки 921–942

```
923 Вызывает check(IsInRenderingThread())
926 Вызывает check(RT)
928 Записывает в RT->Filter значение Texture->Filter
930 Объявляет — const RenderMaterialPtr DefaultMaterial = GetDefaultMaterial();
932 Вызывает DefaultMaterial->SetSourceTexture(*TextureToTransfer)
933 Вызывает DefaultMaterial->BlitTo(RHI, RT)
935 Если (FreeAfterUse)
937   Вызывает Util::OnGameThread([=]() { FreeTexture(TextureToTransfer); })
```

<a id="sym-820697"></a>

## Tex::TransferTextureToRT::__anon75353ad70502

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 938 · function

```
Tex::TransferTextureToRT::__anon75353ad70502()
```

Лямбда AST · строки 938–940

```
937 Захват лямбды — [=]
939 Вызывает FreeTexture(TextureToTransfer)
```

<a id="sym-820698"></a>

## Tex::TransferVirtualTextureToRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 944 · function

```
void Tex::TransferVirtualTextureToRT(FRHICommandListImmediate & RHI,UTexture2D ** TextureToTransfer,bool FreeAfterUse)
```

AST · строки 944–1009

```
946 Вызывает check(IsInRenderingThread())
948 Вызывает check(RT)
949 Записывает в RT->Filter значение Texture->Filter
950 Объявляет — auto VTexture = (*TextureToTransfer);
952 Вызывает check(VTexture)
953 Вызывает check(VTexture->IsCurrentlyVirtualTextured())
957 Вызывает VTexture->SetForceMipLevelsToBeResident(30.0f)
958 Вызывает VTexture->WaitForStreaming()
960 Объявляет — FVirtualTexture2DResource* VTResource = static_cast<FVirtualTexture2DResource*>(VTexture->GetResource());
961 Объявляет — FVector2D ScreenSpaceSize = FIntPoint(VTResource->GetSizeX(), VTResource->GetSizeY());
962 Объявляет — const FVector2D ViewportPosition = FVector2D(0, 0);
963 Объявляет — const FVector2D UV0 = FVector2D(0, 0);
964 Объявляет — const FVector2D UV1 = FVector2D(1, 1);
966 Объявляет — const ERHIFeatureLevel::Type InFeatureLevel = GMaxRHIFeatureLevel;
967 Объявляет — const int32 MipLevel = -1;
970 Объявляет — IAllocatedVirtualTexture* AllocatedVT = VTResource->AcquireAllocatedVT();
973 Объявляет — IRendererModule& RenderModule = GetRendererModule();
974 Вызывает RenderModule.RequestVirtualTextureTiles(ScreenSpaceSize, MipLevel)
975 Вызывает RenderModule.LoadPendingVirtualTextureTiles(RHI, InFeatureLevel)
979 Объявляет — FSH_SimpleVT::FParameters FSHParams;
981 Записывает в FSHParams.InPhysicalTexture значение AllocatedVT->GetPhysicalTextureSRV((uint32)0, VTexture->SRGB)
982 Записывает в FSHParams.InTextureSampler значение VTResource->SamplerStateRHI.GetReference()
984 Записывает в FSHParams.InPageTableTexture0 значение AllocatedVT->GetPageTableTexture(0u)
985 Записывает в FSHParams.InPageTableTexture1 значение AllocatedVT->GetNumPageTableTextures() > 1u ? AllocatedVT->GetPageTableTexture(1u) : GBlackTexture->TextureRHI.GetReference()
987 Объявляет — FUintVector4 VTPackedPageTableUniform[2];
988 Объявляет — FUintVector4 VTPackedUniform;
990 Вызывает AllocatedVT->GetPackedPageTableUniform(VTPackedPageTableUniform)
991 Вызывает AllocatedVT->GetPackedUniform(&VTPackedUniform, (uint32)0)
993 Записывает в FSHParams.VTPackedPageTableUniform[0] значение VTPackedPageTableUniform[0]
994 Записывает в FSHParams.VTPackedPageTableUniform[1] значение VTPackedPageTableUniform[1]
995 Записывает в FSHParams.VTPackedUniform значение VTPackedUniform
997 Объявляет — std::shared_ptr<Fx_FullScreenCopyVT> Mat = std::make_shared<Fx_FullScreenCopyVT>(FSHParams);
998 Объявляет — RenderMaterialPtr DefaultMaterial = std::make_shared<RenderMaterial_FX>(TEXT("Tex::FullScreenCopyVT"), (Mat));
1000 Вызывает DefaultMaterial->BlitTo(RHI, RT)
1002 Если (FreeAfterUse)
1004   Вызывает Util::OnGameThread([=]() { FreeTexture(TextureToTransfer); })
```

<a id="sym-820699"></a>

## Tex::TransferVirtualTextureToRT::__anon75353ad70602

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1005 · function

```
Tex::TransferVirtualTextureToRT::__anon75353ad70602()
```

Лямбда AST · строки 1005–1007

```
1004 Захват лямбды — [=]
1006 Вызывает FreeTexture(TextureToTransfer)
```

<a id="sym-820700"></a>

## Tex::ToSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1011 · function

```
AsyncTiledBlobRef Tex::ToSingleBlob(CHashPtr Hash,bool TransferToRT,bool ResolveOnRenderThread,bool NoCache)
```

AST · строки 1011–1096

```
1016 Ветка препроцессора — #if 0 /// TODO: Read above ^^^
1017   Если (_desc.mipmaps && IsValid(_texture))
1018     Записывает в TransferToRT значение true
1020 Ветка препроцессора — #if WITH_EDITOR
1022   Если (TextureGraphEngine::BlockCommandlets())
1023     Возвращает static_cast<AsyncTiledBlobRef>(cti::make_ready_continuable<TiledBlobRef>(TiledBlobRef()))
1025   Если ((TransferToRT && !IsValid(RT)) || !IsValid(Texture) || IsValidVirtualTexture())
1027     Объявляет — UTexture2D* saveTexture = Texture;
1028     Записывает в Texture значение nullptr
1029     Вызывает InitRT(false)
1030     Записывает в Texture значение saveTexture
1033   Вызывает check(!Hash || !HashObj || *HashObj == *Hash)
1035   Возвращает Device_FX::Get()->Use() .then([=, this]() mutable { auto& RHI = Device_FX::Get()->RHI(); if (IsValidVirtualTexture()) { TransferVirtualTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true); } else if (TransferToRT) { TransferTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true); } else if (IsValid(RT)) { //Clear it with default color Clear(RHI); } const bool IsNowRT = RT != nullptr; // Have we shifted to being an RT now? check(RT || Texture); /// Transfer the RT over to the device const DeviceBufferRef Buffer = IsNowRT ? Device_FX::Get()->CreateFromRT(RT, Desc.ToBufferDescriptor()) : Device_FX::Get()->CreateFromTexture(Texture, Desc.ToBufferDescriptor()); HashObj = TextureGraphEngine::GetBlobber()->AddGloballyUniqueHash(Buffer->Hash()); const BlobRef BlobObj = TextureGraphEngine::GetBlobber()->Create(Buffer, NoCache); BlobPtrTiles Tiles(1, 1); Tiles[0][0] = BlobObj; auto TiledBlobObj = TiledBlob::InitFromTiles(Desc.ToBufferDescriptor(), Tiles); check(TiledBlobObj); CHashPtr BlobHash = TiledBlobObj->Hash(); TiledBlobRef FinalBlobRef = TiledBlobObj; if (!NoCache) { FinalBlobRef = TextureGraphEngine::GetBlobber()->AddTiledResult(BlobHash, std::move(TiledBlobObj)); } check(FinalBlobRef); /// We don't own this anymore since its been transferred to the device RT = nullptr; Texture = nullptr; if (!ResolveOnRenderThread) { return static_cast<AsyncTiledBlobRef>(PromiseUtil::OnGameThread().then([=]() { return FinalBlobRef; })); } return static_cast<AsyncTiledBlobRef>(cti::make_ready_continuable<TiledBlobRef>(std::move(FinalBlobRef))); })
1093   Ветка препроцессора — #else
1094     Возвращает static_cast<AsyncTiledBlobRef>(cti::make_ready_continuable<TiledBlobRef>(TiledBlobRef()))
```

<a id="sym-820701"></a>

## Tex::ToSingleBlob::__anon75353ad70702

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1037 · function

```
Tex::ToSingleBlob::__anon75353ad70702()
```

Лямбда AST · строки 1037–1092

```
1036 Захват лямбды — [=, this]
1038 Объявляет — auto& RHI = Device_FX::Get()->RHI();
1039 Если (IsValidVirtualTexture())
1041   Вызывает TransferVirtualTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true)
1043 Иначе
1043   Если (TransferToRT)
1045     Вызывает TransferTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true)
1047   Иначе
1047     Если (IsValid(RT))
1050       Вызывает Clear(RHI)
1053 Объявляет — const bool IsNowRT = RT != nullptr;
1055 Вызывает check(RT || Texture)
1058 Объявляет — const DeviceBufferRef Buffer = IsNowRT ? Device_FX::Get()->CreateFromRT(RT, Desc.ToBufferDescriptor()) : Device_FX::Get()->CreateFromTexture(Texture, Desc.ToBufferDescriptor());
1059 Записывает в HashObj значение TextureGraphEngine::GetBlobber()->AddGloballyUniqueHash(Buffer->Hash())
1061 Объявляет — const BlobRef BlobObj = TextureGraphEngine::GetBlobber()->Create(Buffer, NoCache);
1063 Объявляет — BlobPtrTiles Tiles(1, 1);
1064 Записывает в Tiles[0][0] значение BlobObj
1066 Объявляет — auto TiledBlobObj = TiledBlob::InitFromTiles(Desc.ToBufferDescriptor(), Tiles);
1067 Вызывает check(TiledBlobObj)
1069 Объявляет — CHashPtr BlobHash = TiledBlobObj->Hash();
1070 Объявляет — TiledBlobRef FinalBlobRef = TiledBlobObj;
1072 Если (!NoCache)
1074   Записывает в FinalBlobRef значение TextureGraphEngine::GetBlobber()->AddTiledResult(BlobHash, std::move(TiledBlobObj))
1077 Вызывает check(FinalBlobRef)
1080 Записывает в RT значение nullptr
1081 Записывает в Texture значение nullptr
1083 Если (!ResolveOnRenderThread)
1085   Возвращает static_cast<AsyncTiledBlobRef>(PromiseUtil::OnGameThread().then([=]() { return FinalBlobRef; }))
1091 Возвращает static_cast<AsyncTiledBlobRef>(cti::make_ready_continuable<TiledBlobRef>(std::move(FinalBlobRef)))
```

<a id="sym-820702"></a>

## Tex::ToSingleBlob::__anon75353ad70702::__anon75353ad70802

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1086 · function

```
Tex::ToSingleBlob::__anon75353ad70702::__anon75353ad70802()
```

Лямбда AST · строки 1086–1088

```
1085 Захват лямбды — [=]
1087 Возвращает FinalBlobRef
```

<a id="sym-820703"></a>

## Tex::ToBlob

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1098 · function

```
AsyncTiledBlobRef Tex::ToBlob(int32 NumRows,int32 NumCols,uint32 Width,uint32 Height,bool TransferToRT)
```

AST · строки 1098–1253

```
1100 Вызывает check(IsInGameThread())
1103 Вызывает check(Texture || RT)
1105 Если (!Width)
1106   Записывает в Width значение GetWidth()
1107 Если (!Height)
1108   Записывает в Height значение GetHeight()
1110 Записывает в Desc.Width значение Width
1111 Записывает в Desc.Height значение Height
1113 Объявляет — int32 CheckSizeX = Width;
1114 Объявляет — int32 CheckSizeY = Height;
1116 Ветка препроцессора — #if WITH_EDITOR
1117   Если (Texture->Source.IsValid())
1119     Записывает в CheckSizeX значение Texture->Source.GetSizeX()
1120     Записывает в CheckSizeY значение Texture->Source.GetSizeY()
1124 Если (!TextureHelper::CanSplitToTiles(CheckSizeX, CheckSizeY, NumRows, NumCols))
1127   Возвращает ToSingleBlob(nullptr, TransferToRT)
1130 Объявляет — bool ForceFloat = false;
1132 Если (Desc.bMipMaps && IsValid(Texture))
1133   Записывает в TransferToRT значение true
1135 Объявляет — uint32 WidthTilesOffset = Width % NumCols;
1136 Если (WidthTilesOffset != 0)
1138   Обновляет Width операцией += с (NumCols - WidthTilesOffset)
1139   Записывает в Desc.Width значение Width
1140   Записывает в TransferToRT значение true
1143 Объявляет — uint32 HeightTilesOffset = Height % NumRows;
1144 Если (HeightTilesOffset != 0)
1146   Обновляет Height операцией += с (NumRows - HeightTilesOffset)
1147   Записывает в Desc.Height значение Height
1148   Записывает в TransferToRT значение true
1151 Объявляет — uint32 TileWidth = Width / NumRows;
1152 Объявляет — uint32 TileHeight = Height / NumCols;
1154 Если ((TransferToRT && !IsValid(RT)) || !IsValid(Texture) || IsValidVirtualTexture())
1156   Объявляет — UTexture2D* SaveTexture = Texture;
1157   Записывает в Texture значение nullptr
1158   Вызывает InitRT(ForceFloat)
1159   Записывает в Texture значение SaveTexture
1163 Объявляет — T_Tiles<BlobPtr>* TilesPtr = new T_Tiles<BlobPtr>(NumRows, NumCols);
1164 Объявляет — const BufferDescriptor TileDesc = Desc.ToBufferDescriptor(TileWidth, TileHeight);
1166 Вызывает Device_FX::InitTiles_Texture(TilesPtr, TileDesc, false)
1168 Возвращает Device_FX::Get()->Use() .then([=, this]() mutable { auto& RHI = Device_FX::Get()->RHI(); if (IsValidVirtualTexture()) { TransferVirtualTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true); } else if (TransferToRT) { TransferTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true); } else if (IsValid(RT)) { Clear(RHI); } bool bIsNowRT = RT != nullptr; // Have we shifted to being an RT now? DeviceBufferRef Buffer = bIsNowRT ? Device_FX::Get()->CreateFromRT(RT, Desc.ToBufferDescriptor()) : Device_FX::Get()->CreateFromTexture(Texture, Desc.ToBufferDescriptor()); T_Tiles<DeviceBufferRef> TileBuffers(NumRows, NumCols); for (int32 RowId = 0; RowId < NumRows; RowId++) { for (int32 ColId = 0; ColId < NumCols; ColId++) { BlobPtr& Tile = (*TilesPtr)[RowId][ColId]; check(Tile); TileBuffers[RowId][ColId] = Tile->GetBufferRef(); } } // Make sure that a Hash has been calculated for the BlobObj HashObj = Buffer->Hash(false); check(HashObj && HashObj->IsFinal()); CombineSplitArgs SplitArgs { Buffer, TileBuffers }; return Device::SplitToTiles_Generic(SplitArgs); }) .then([=, this]() mutable { BlobPtrTiles ResultTiles(NumRows, NumCols); for (int32 RowId = 0; RowId < NumRows; RowId++) { for (int32 ColId = 0; ColId < NumCols; ColId++) { BlobPtr& Tile = (*TilesPtr)[RowId][ColId]; // [RowId * NumCols + ColId] ; check(Tile); //check(Tile->IsFinalised()); /// make sure that there's a Hash CHashPtr TileHash = Tile->Hash(); check(TileHash && TileHash->IsValid() && TileHash->IsFinal()); TextureGraphEngine::GetBlobber()->AddGloballyUniqueHash(TileHash); /// Add the tiled blobs to blobber for re-using later /// We do this here since the SplitToTiles function is where the RawObj Hash is updated and we add to blobber after that. ResultTiles[RowId][ColId] = TextureGraphEngine::GetBlobber()->AddResult(TileHash, Tile); } } BufferDescriptor BlobDesc = ResultTiles[0][0]->GetDescriptor(); BlobDesc.Width = Desc.Width; BlobDesc.Height = Desc.Height; BlobDesc.Name = Desc.Name; TiledBlobPtr TiledBlobObj = TiledBlob::InitFromTiles(BlobDesc, ResultTiles); TiledBlobObj->FinaliseNow(false, nullptr); if (HashObj && HashObj->IsFinal()) { TextureGraphEngine::GetBlobber()->AddResult(HashObj, TiledBlobObj); } auto TiledBlobRef = TextureGraphEngine::GetBlobber()->AddTiledResult(TiledBlobObj); delete TilesPtr; return TiledBlobRef; })
```

<a id="sym-820704"></a>

## Tex::ToBlob::__anon75353ad70902

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1170 · function

```
Tex::ToBlob::__anon75353ad70902()
```

Лямбда AST · строки 1170–1208

```
1169 Захват лямбды — [=, this]
1171 Объявляет — auto& RHI = Device_FX::Get()->RHI();
1173 Если (IsValidVirtualTexture())
1175   Вызывает TransferVirtualTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true)
1177 Иначе
1177   Если (TransferToRT)
1179     Вызывает TransferTextureToRT(RHI, ToRawPtr(MutableView(Texture)), true)
1181   Иначе
1181     Если (IsValid(RT))
1183       Вызывает Clear(RHI)
1186 Объявляет — bool bIsNowRT = RT != nullptr;
1188 Объявляет — DeviceBufferRef Buffer = bIsNowRT ? Device_FX::Get()->CreateFromRT(RT, Desc.ToBufferDescriptor()) : Device_FX::Get()->CreateFromTexture(Texture, Desc.ToBufferDescriptor());
1189 Объявляет — T_Tiles<DeviceBufferRef> TileBuffers(NumRows, NumCols);
1191 Цикл — for (int32 RowId = 0; RowId < NumRows; RowId++)
1193   Цикл — for (int32 ColId = 0; ColId < NumCols; ColId++)
1195     Объявляет — BlobPtr& Tile = (*TilesPtr)[RowId][ColId];
1196     Вызывает check(Tile)
1197     Записывает в TileBuffers[RowId][ColId] значение Tile->GetBufferRef()
1202 Записывает в HashObj значение Buffer->Hash(false)
1203 Вызывает check(HashObj && HashObj->IsFinal())
1205 Объявляет — CombineSplitArgs SplitArgs { Buffer, TileBuffers };
1207 Возвращает Device::SplitToTiles_Generic(SplitArgs)
```

<a id="sym-820705"></a>

## Tex::ToBlob::__anon75353ad70a02

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1210 · function

```
Tex::ToBlob::__anon75353ad70a02()
```

Лямбда AST · строки 1210–1252

```
1209 Захват лямбды — [=, this]
1211 Объявляет — BlobPtrTiles ResultTiles(NumRows, NumCols);
1213 Цикл — for (int32 RowId = 0; RowId < NumRows; RowId++)
1215   Цикл — for (int32 ColId = 0; ColId < NumCols; ColId++)
1217     Объявляет — BlobPtr& Tile = (*TilesPtr)[RowId][ColId];
1218     Вызывает check(Tile)
1223     Объявляет — CHashPtr TileHash = Tile->Hash();
1224     Вызывает check(TileHash && TileHash->IsValid() && TileHash->IsFinal())
1226     Вызывает TextureGraphEngine::GetBlobber()->AddGloballyUniqueHash(TileHash)
1230     Записывает в ResultTiles[RowId][ColId] значение TextureGraphEngine::GetBlobber()->AddResult(TileHash, Tile)
1234 Объявляет — BufferDescriptor BlobDesc = ResultTiles[0][0]->GetDescriptor();
1235 Записывает в BlobDesc.Width значение Desc.Width
1236 Записывает в BlobDesc.Height значение Desc.Height
1237 Записывает в BlobDesc.Name значение Desc.Name
1239 Объявляет — TiledBlobPtr TiledBlobObj = TiledBlob::InitFromTiles(BlobDesc, ResultTiles);
1240 Вызывает TiledBlobObj->FinaliseNow(false, nullptr)
1242 Если (HashObj && HashObj->IsFinal())
1244   Вызывает TextureGraphEngine::GetBlobber()->AddResult(HashObj, TiledBlobObj)
1247 Объявляет — auto TiledBlobRef = TextureGraphEngine::GetBlobber()->AddTiledResult(TiledBlobObj);
1249 Операция — delete TilesPtr
1251 Возвращает TiledBlobRef
```

<a id="sym-820706"></a>

## Tex::IsValidVirtualTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1255 · function

```
bool Tex::IsValidVirtualTexture()
```

AST · строки 1255–1258

```
1257 Возвращает (IsValid(Texture) && Texture->IsCurrentlyVirtualTextured())
```

<a id="sym-820707"></a>

## Tex::LoadAsset

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1260 · function

```
bool Tex::LoadAsset(FSoftObjectPath & SoftPath,const DesiredImageProperties * Props)
```

AST · строки 1260–1314

```
1262 Вызывает check(IsInGameThread())
1264 Если (Props)
1266   Если (Props->bIsLinear)
1267     Записывает в Desc.bIsSRGB значение false
1268   Если (Props->bForceSRGB)
1269     Записывает в Desc.bIsSRGB значение true
1270   Если (!Props->Name.IsEmpty())
1271     Записывает в Desc.Name значение Props->Name
1272   Если (Props->bMipMaps)
1273     Записывает в Desc.bMipMaps значение true
1276 Объявляет — UObject* Obj = SoftPath.TryLoad();
1277 Вызывает check(Obj)
1279 Записывает в Texture значение static_cast<UTexture2D*>(Obj)
1283 Если (Texture->IsCurrentlyVirtualTextured())
1285   Записывает в Texture значение (UTexture2D*)StaticDuplicateObject(Obj, GetTransientPackage(), NAME_None, RF_Transient, UTexture2D::StaticClass())
1286   Вызывает Texture->Modify()
1287   Записывает в Texture->VirtualTextureStreaming значение false
1290 Записывает в Desc значение TexDescriptor(Texture)
1293 Ветка препроцессора — #if WITH_EDITOR
1294   Вызывает check(Texture->Source.IsValid())
1295   Записывает в Desc.Width значение Texture->Source.GetSizeX()
1296   Записывает в Desc.Height значение Texture->Source.GetSizeY()
1297   Ветка препроцессора — #else
1298     Записывает в Desc.Width значение Texture->GetSizeX()
1299     Записывает в Desc.Height значение Texture->GetSizeY()
1302 Записывает в Desc.bMipMaps значение false
1304 Ветка препроцессора — #if WITH_EDITOR
1305   Объявляет — EPixelFormat OutPixelFormat;
1306   Объявляет — uint32 OutNumChannels;
1307   Объявляет — const bool ValidConversion = TextureHelper::GetPixelFormatFromTextureSourceFormat(Texture->Source.GetFormat(0), OutPixelFormat, OutNumChannels);
1308   Вызывает check(ValidConversion)
1309   Записывает в Desc.NumChannels значение OutNumChannels
1310   Записывает в Desc.Format значение OutPixelFormat
1313 Возвращает true
```

<a id="sym-820708"></a>

## Tex::LoadFile

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1316 · function

```
bool Tex::LoadFile(const FString & Filename,const DesiredImageProperties * Props)
```

AST · строки 1316–1389

```
1318 Если (Props)
1320   Если (Props->bIsLinear)
1321     Записывает в Desc.bIsSRGB значение false
1322   Если (Props->bForceSRGB)
1323     Записывает в Desc.bIsSRGB значение true
1324   Если (!Props->Name.IsEmpty())
1325     Записывает в Desc.Name значение Props->Name
1326   Если (Props->bMipMaps)
1327     Записывает в Desc.bMipMaps значение true
1330 Объявляет — TArray<uint8> Buffer;
1331 Вызывает UE_LOGF(LogTexture, Log, "Trying to load file %ls", *Filename)
1332 Объявляет — bool DidLoadBuffer = false;
1334 Если (FFileHelper::LoadFileToArray(Buffer, *Filename))
1336   Объявляет — EPixelFormat PixelFormat;
1337   Объявляет — int32 Width;
1338   Объявляет — int32 Height;
1339   Объявляет — TArray<uint8> UncompressedData;
1341   Объявляет — bool Success = CopyImageToBuffer(PixelFormat, Width, Height, Buffer, UncompressedData);
1343   Если (Success)
1345     Записывает в DidLoadBuffer значение true
1346     Вызывает UE_LOGF(LogTexture, Log, "Loading file %ls Success", *Filename)
1348     Защищённый блок — try
1350       Объявляет — auto Package = Util::GetTexturesPackage();
1351       Объявляет — UTexture2D* NewTexture = nullptr;
1353       Если (FPaths::GetExtension(Filename) == TEXT("HDR"))
1357       Иначе
1359         Записывает в NewTexture значение InitTextureDefault(Width, Height, PixelFormat, UncompressedData.GetData(), UncompressedData.Num(), Package)
1362       Объявляет — TexDescriptor NewDesc(NewTexture);
1364       Записывает в NewDesc.ClearColor значение Desc.ClearColor
1365       Записывает в NewDesc.bMipMaps значение Desc.bMipMaps
1366       Записывает в Desc значение NewDesc
1368       Записывает в Texture значение NewTexture
1370       Обработчик исключения — catch (const std::exception_ptr e)
1372         Вызывает UE_LOGF(LogTexture, Error, "Exception while loading filename: %ls", *Filename)
1373         Возвращает false
1376   Иначе
1378     Вызывает UE_LOGF(LogTexture, Log, "CopyImageToBuffer failed for file: %ls", *Filename)
1379     Возвращает false
1382 Иначе
1384   Вызывает UE_LOGF(LogTexture, Log, "FFileHelper::LoadFileToArray failed for file: %ls", *Filename)
1385   Возвращает false
1388 Возвращает true
```

<a id="sym-820709"></a>

## Tex::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1391 · function

```
UTexture * Tex::GetTexture() const
```

AST · строки 1391–1399

```
1393 Если (Texture)
1394   Возвращает Texture
1395 Иначе
1395   Если (RT)
1396     Возвращает RT
1398 Возвращает nullptr
```

<a id="sym-820710"></a>

## Tex::GetRHITexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1411 · function

```
FRHITexture * Tex::GetRHITexture() const
```

AST · строки 1411–1419

```
1413 Если (RT)
1414   Возвращает RT->GetResource()->GetTextureRHI()
1415 Иначе
1415   Если (Texture)
1416     Возвращает Texture->GetResource()->GetTexture2DRHI()
1418 Возвращает nullptr
```

<a id="sym-820711"></a>

## Tex::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1421 · function

```
void Tex::Bind(FName Name,std::shared_ptr<RenderMaterial> Material) const
```

AST · строки 1421–1430

```
1424 Вызывает Material->SetTexture(Name, GetTexture())
```

<a id="sym-820712"></a>

## Tex::Release

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1432 · function

```
void Tex::Release()
```

AST · строки 1432–1437

```
1435 Вызывает ReleaseTexture()
1436 Вызывает ReleaseRT()
```

<a id="sym-820713"></a>

## Tex::ReleaseRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1439 · function

```
void Tex::ReleaseRT()
```

Выполняет присваивание RT из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1439–1442

```
1441 Записывает в RT значение nullptr
```

<a id="sym-820714"></a>

## Tex::ReleaseTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1444 · function

```
void Tex::ReleaseTexture()
```

Выполняет присваивание Texture из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1444–1447

```
1446 Записывает в Texture значение nullptr
```

<a id="sym-820715"></a>

## Tex::SaveImage

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1449 · function

```
bool Tex::SaveImage(UTextureRenderTarget2D * RT,const FString & Path,const FString & Filename,bool bIsHDR)
```

AST · строки 1449–1513

```
1451 Объявляет — bool bSuccess = false;
1452 Объявляет — const FString TotalFileName = FPaths::Combine(*Path, *Filename);
1453 Объявляет — FText PathError;
1454 Вызывает FPaths::ValidatePath(TotalFileName, &PathError)
1456 Если (!RT)
1458   Вызывает UE_LOGF(LogTexture, Warning, "TextureRenderTarget must be non-null.")
1460 Иначе
1460   Если (!RT->GetResource())
1462     Вызывает UE_LOGF(LogTexture, Warning, "TextureRenderTarget has been released")
1464   Иначе
1464     Если (!PathError.IsEmpty())
1466       Вызывает UE_LOGF(LogTexture, Warning, "Path is invalid - %ls",*PathError.ToString())
1468     Иначе
1468       Если (Filename.IsEmpty())
1470         Вызывает UE_LOGF(LogTexture, Warning, "No filename specified. Please provide filename with extension")
1472       Иначе
1474         Объявляет — FArchive* Ar = IFileManager::Get().CreateFileWriter(*TotalFileName);
1476         Если (Ar)
1478           Объявляет — FBufferArchive Buffer;
1481           Если (RT->RenderTargetFormat == RTF_RGBA16f)
1484             Если (FPaths::GetExtension(TotalFileName) == TEXT("HDR") || bIsHDR)
1486               Записывает в bSuccess значение FImageUtils::ExportRenderTarget2DAsHDR(RT, Buffer)
1488             Иначе
1490               Записывает в bSuccess значение FImageUtils::ExportRenderTarget2DAsEXR(RT, Buffer)
1494           Иначе
1494             Если (RT->GetFormat() == PF_B8G8R8A8)
1496               Записывает в bSuccess значение FImageUtils::ExportRenderTarget2DAsPNG(RT, Buffer)
1500           Если (bSuccess)
1502             Вызывает Ar->Serialize(const_cast<uint8*>(Buffer.GetData()), Buffer.Num())
1505           Операция — delete Ar
1507         Иначе
1509           Вызывает UE_LOGF(LogTexture, Warning, "Failed to access path or file")
1512 Возвращает bSuccess
```

<a id="sym-820716"></a>

## Tex::GetDefaultMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1515 · function

```
RenderMaterialPtr Tex::GetDefaultMaterial()
```

AST · строки 1515–1525

```
1517 Если (CopyMat)
1518   Возвращает CopyMat
1521 Записывает в CopyMat значение TextureGraphEngine::GetMaterialManager()->CreateMaterialOfType_FX<Fx_FullScreenCopy>(TEXT("Tex::FullScreenCopy"))
1522 Вызывает check(CopyMat)
1524 Возвращает CopyMat
```

<a id="sym-820717"></a>

## Tex::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1527 · function

```
void Tex::Clear(FRHICommandList & RHI)
```

Передаёт управление Clear с аргументами RHI, Desc.ClearColor. Сам вызов записан как отдельная инструкция.

AST · строки 1527–1530

```
1529 Вызывает Clear(RHI, Desc.ClearColor)
```

<a id="sym-820718"></a>

## Tex::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1532 · function

```
void Tex::Clear(FRHICommandList & RHI,FLinearColor Color)
```

AST · строки 1532–1536

```
1534 Вызывает verify(RT)
1535 Вызывает TextureHelper::ClearRT(RHI, RT, Color)
```

<a id="sym-820719"></a>

## Tex::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1538 · function

```
void Tex::Clear()
```

AST · строки 1538–1544

```
1540 Вызывает Device_FX::Get()->Use().then([this]() mutable { Clear(Device_FX::Get()->RHI()); })
```

<a id="sym-820720"></a>

## Tex::Clear::__anon75353ad70b02

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.cpp, строка 1541 · function

```
Tex::Clear::__anon75353ad70b02()
```

Лямбда AST · строки 1541–1543

```
1540 Захват лямбды — [this]
1542 Вызывает Clear(Device_FX::Get()->RHI())
```

<a id="sym-820721"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 62 · prototype

```
TexDescriptor::TexDescriptor()
```

[Разбор связанной реализации](symbols-0821.md#sym-820650)

<a id="sym-820722"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 63 · prototype

```
TexDescriptor::TexDescriptor(uint32 InWidth,uint32 InHeight,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820651)

<a id="sym-820723"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 64 · prototype

```
TexDescriptor::TexDescriptor(uint32 InWidth,uint32 InHeight,EPixelFormat InFormat,bool bInSRGB)
```

[Разбор связанной реализации](symbols-0821.md#sym-820652)

<a id="sym-820724"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 65 · prototype

```
TexDescriptor::TexDescriptor(uint32 InWidth,uint32 InHeight,EPixelFormat InFormat,bool bInMipMaps,bool bInAutoGenerateMipMaps,bool bInSRGB)
```

[Разбор связанной реализации](symbols-0821.md#sym-820653)

<a id="sym-820725"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 66 · prototype

```
TexDescriptor::TexDescriptor(UTexture2D * TextureObj)
```

[Разбор связанной реализации](symbols-0821.md#sym-820654)

<a id="sym-820726"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 67 · prototype

```
TexDescriptor::TexDescriptor(UTextureRenderTarget2D * RT)
```

[Разбор связанной реализации](symbols-0821.md#sym-820655)

<a id="sym-820727"></a>

## TexDescriptor::TexDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 68 · prototype

```
TexDescriptor::TexDescriptor(const BufferDescriptor & BufferDesc)
```

[Разбор связанной реализации](symbols-0821.md#sym-820656)

<a id="sym-820728"></a>

## TexDescriptor::ToBufferDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 70 · prototype

```
BufferDescriptor TexDescriptor::ToBufferDescriptor(uint32 NewWidth=0,uint32 NewHeight=0) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820659)

<a id="sym-820729"></a>

## TexDescriptor::GetPitch

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 71 · prototype

```
size_t TexDescriptor::GetPitch() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820660)

<a id="sym-820730"></a>

## TexDescriptor::Size

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 72 · function

```
size_t TexDescriptor::Size() const
```

AST · строки 72–72

```
72 Возвращает GetPitch() * Height
```

<a id="sym-820731"></a>

## TexDescriptor::HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 73 · prototype

```
HashType TexDescriptor::HashValue() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820657)

<a id="sym-820732"></a>

## TexDescriptor::Format_HashValue

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 74 · prototype

```
HashType TexDescriptor::Format_HashValue() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820658)

<a id="sym-820733"></a>

## Tex::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 94 · prototype

```
UE_API void Tex::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0821.md#sym-820679)

Комментарий исходника

```

FGCObject
```

<a id="sym-820734"></a>

## Tex::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 95 · prototype

```
UE_API FString Tex::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820678)

<a id="sym-820735"></a>

## Tex::InitTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 109 · prototype

```
UE_API void Tex::InitTexture(const uint8 * Pixels,size_t Length)
```

[Разбор связанной реализации](symbols-0821.md#sym-820674)

<a id="sym-820736"></a>

## Tex::CreateTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 110 · prototype

```
UE_API UTexture2D * Tex::CreateTexture(uint32 Width,uint32 Height,EPixelFormat PixelFormat,bool sRGB,UObject * Package)
```

[Разбор связанной реализации](symbols-0821.md#sym-820687)

<a id="sym-820737"></a>

## Tex::InitTextureDefault

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 111 · prototype

```
UE_API UTexture2D * Tex::InitTextureDefault(int32 Width,int32 Height,EPixelFormat PixelFormat,const uint8 * uncompressedData,size_t uncompressedDataSize,UObject * Package)
```

[Разбор связанной реализации](symbols-0821.md#sym-820689)

<a id="sym-820738"></a>

## Tex::CopyImageToBuffer

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 113 · prototype

```
UE_API bool Tex::CopyImageToBuffer(EPixelFormat & PixelFormat,int32 & Width,int32 & Height,TArray<uint8> & inputBuffer,TArray<uint8> & OutputBuffer)
```

[Разбор связанной реализации](symbols-0821.md#sym-820691)

<a id="sym-820739"></a>

## Tex::InitTextureHDR

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 115 · prototype

```
UE_API UTexture2D * Tex::InitTextureHDR(const TArray<uint8> & Buffer,UPackage * Package)
```

[Разбор связанной реализации](symbols-0821.md#sym-820688)

<a id="sym-820740"></a>

## Tex::InvalidateCached

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 118 · prototype

```
UE_API void Tex::InvalidateCached()
```

[Разбор связанной реализации](symbols-0821.md#sym-820672)

<a id="sym-820741"></a>

## Tex::GetDefaultMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 119 · prototype

```
UE_API RenderMaterialPtr Tex::GetDefaultMaterial()
```

[Разбор связанной реализации](symbols-0821.md#sym-820716)

<a id="sym-820742"></a>

## Tex::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 120 · prototype

```
UE_API void Tex::UpdateRaw(const uint8 * SrcPixels,size_t Length)
```

[Разбор связанной реализации](symbols-0821.md#sym-820675)

<a id="sym-820743"></a>

## Tex::IsValidVirtualTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 121 · prototype

```
UE_API bool Tex::IsValidVirtualTexture()
```

[Разбор связанной реализации](symbols-0821.md#sym-820706)

<a id="sym-820744"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 125 · prototype

```
UE_API Tex::Tex(int32 Width,int32 Height,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820661)

<a id="sym-820745"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 126 · prototype

```
UE_API Tex::Tex(const TexDescriptor & InDesc)
```

[Разбор связанной реализации](symbols-0821.md#sym-820662)

<a id="sym-820746"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 127 · prototype

```
UE_API Tex::Tex(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0821.md#sym-820664)

<a id="sym-820747"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 128 · prototype

```
UE_API Tex::Tex(RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0821.md#sym-820663)

<a id="sym-820748"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 129 · prototype

```
UE_API Tex::Tex(UTextureRenderTarget2D * RT)
```

[Разбор связанной реализации](symbols-0821.md#sym-820665)

<a id="sym-820749"></a>

## Tex::Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 130 · prototype

```
UE_API Tex::Tex()
```

[Разбор связанной реализации](symbols-0821.md#sym-820666)

<a id="sym-820750"></a>

## Tex::~Tex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 131 · prototype

```
UE_API Tex::~Tex()
```

[Разбор связанной реализации](symbols-0821.md#sym-820667)

<a id="sym-820751"></a>

## Tex::FreeGenericTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 136 · prototype

```
UE_API void Tex::FreeGenericTexture(UTexture ** Texture)
```

[Разбор связанной реализации](symbols-0821.md#sym-820669)

Комментарий исходника

```

Others
```

<a id="sym-820752"></a>

## Tex::FreeTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 137 · prototype

```
UE_API void Tex::FreeTexture(UTexture2D ** Texture)
```

[Разбор связанной реализации](symbols-0821.md#sym-820668)

<a id="sym-820753"></a>

## Tex::FreeRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 138 · prototype

```
UE_API void Tex::FreeRT(UTextureRenderTarget2D ** RT)
```

[Разбор связанной реализации](symbols-0821.md#sym-820670)

<a id="sym-820754"></a>

## Tex::InitRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 140 · prototype

```
UE_API void Tex::InitRT(bool ForceFloat=false)
```

[Разбор связанной реализации](symbols-0821.md#sym-820677)

<a id="sym-820755"></a>

## Tex::Release

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 142 · prototype

```
UE_API void Tex::Release()
```

[Разбор связанной реализации](symbols-0821.md#sym-820712)

<a id="sym-820756"></a>

## Tex::ReleaseRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 143 · prototype

```
UE_API void Tex::ReleaseRT()
```

[Разбор связанной реализации](symbols-0821.md#sym-820713)

<a id="sym-820757"></a>

## Tex::ReleaseTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 144 · prototype

```
UE_API void Tex::ReleaseTexture()
```

[Разбор связанной реализации](symbols-0821.md#sym-820714)

<a id="sym-820758"></a>

## Tex::TransferTextureToRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 145 · prototype

```
UE_API void Tex::TransferTextureToRT(FRHICommandListImmediate & RHI,UTexture2D ** PrevTexture,bool FreeAfterUse)
```

[Разбор связанной реализации](symbols-0821.md#sym-820696)

<a id="sym-820759"></a>

## Tex::TransferVirtualTextureToRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 146 · prototype

```
UE_API void Tex::TransferVirtualTextureToRT(FRHICommandListImmediate & RHI,UTexture2D ** TextureToTransfer,bool FreeAfterUse)
```

[Разбор связанной реализации](symbols-0821.md#sym-820698)

<a id="sym-820760"></a>

## Tex::LoadAsset

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 147 · prototype

```
UE_API bool Tex::LoadAsset(FSoftObjectPath & SoftPath,const DesiredImageProperties * Props=nullptr)
```

[Разбор связанной реализации](symbols-0821.md#sym-820707)

<a id="sym-820761"></a>

## Tex::LoadFile

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 148 · prototype

```
UE_API bool Tex::LoadFile(const FString & Filename,const DesiredImageProperties * Props=nullptr)
```

[Разбор связанной реализации](symbols-0821.md#sym-820708)

<a id="sym-820762"></a>

## Tex::LoadFlat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 149 · prototype

```
UE_API AsyncActionResultPtr Tex::LoadFlat()
```

[Разбор связанной реализации](symbols-0821.md#sym-820683)

<a id="sym-820763"></a>

## Tex::ToBlob

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 150 · prototype

```
UE_API AsyncTiledBlobRef Tex::ToBlob(int32 XTiles,int32 YTiles,uint32 Width=0,uint32 Height=0,bool TransferToRT=false)
```

[Разбор связанной реализации](symbols-0821.md#sym-820703)

<a id="sym-820764"></a>

## Tex::ToSingleBlob

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 151 · prototype

```
UE_API AsyncTiledBlobRef Tex::ToSingleBlob(CHashPtr Hash,bool TransferToRT=false,bool ResolveOnRenderThread=false,bool NoCache=false)
```

[Разбор связанной реализации](symbols-0821.md#sym-820700)

<a id="sym-820765"></a>

## Tex::LoadRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 152 · prototype

```
UE_API AsyncActionResultPtr Tex::LoadRaw(RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0821.md#sym-820680)

<a id="sym-820766"></a>

## Tex::UpdateRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 153 · prototype

```
UE_API void Tex::UpdateRaw(RawBufferPtr RawObj)
```

[Разбор связанной реализации](symbols-0821.md#sym-820676)

<a id="sym-820767"></a>

## Tex::SetFilter

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 155 · prototype

```
UE_API void Tex::SetFilter(TextureFilter FilterValue)
```

[Разбор связанной реализации](symbols-0821.md#sym-820673)

<a id="sym-820768"></a>

## Tex::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 157 · prototype

```
UE_API void Tex::Bind(FName Name,std::shared_ptr<RenderMaterial> Material) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820711)

<a id="sym-820769"></a>

## Tex::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 158 · prototype

```
UE_API void Tex::Clear()
```

[Разбор связанной реализации](symbols-0821.md#sym-820719)

<a id="sym-820770"></a>

## Tex::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 159 · prototype

```
UE_API void Tex::Clear(FRHICommandList & RHI)
```

[Разбор связанной реализации](symbols-0821.md#sym-820717)

<a id="sym-820771"></a>

## Tex::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 160 · prototype

```
UE_API void Tex::Clear(FRHICommandList & RHI,FLinearColor Color)
```

[Разбор связанной реализации](symbols-0821.md#sym-820718)

<a id="sym-820772"></a>

## Tex::Free

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 162 · prototype

```
UE_API void Tex::Free()
```

[Разбор связанной реализации](symbols-0821.md#sym-820671)

<a id="sym-820773"></a>

## Tex::GetMemSize

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 163 · prototype

```
UE_API size_t Tex::GetMemSize() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820695)

<a id="sym-820774"></a>

## Tex::Raw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 164 · prototype

```
UE_API RawBufferPtr Tex::Raw(const BufferDescriptor * SrcDesc=nullptr) const
```

[Разбор связанной реализации](symbols-0821.md#sym-820694)

<a id="sym-820775"></a>

## Tex::GenerateMips

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 165 · prototype

```
UE_API void Tex::GenerateMips()
```

[Разбор связанной реализации](symbols-0821.md#sym-820692)

<a id="sym-820776"></a>

## Tex::IsArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 167 · function

```
bool Tex::IsArray()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-820777"></a>

## Tex::GetRHITexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 168 · prototype

```
UE_API FRHITexture * Tex::GetRHITexture() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820710)

<a id="sym-820778"></a>

## Tex::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 169 · prototype

```
UE_API UTexture * Tex::GetTexture() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820709)

<a id="sym-820779"></a>

## Tex::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 171 · prototype

```
UE_API bool Tex::IsNull() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820681)

<a id="sym-820780"></a>

## Tex::ReadPixels

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 173 · prototype

```
UE_API TArray<FColor> Tex::ReadPixels()
```

[Разбор связанной реализации](symbols-0821.md#sym-820682)

<a id="sym-820781"></a>

## Tex::SaveImage

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 186 · prototype

```
UE_API bool Tex::SaveImage(UTextureRenderTarget2D * RT,const FString & Path,const FString & Filename,bool bIsHDR=true)
```

[Разбор связанной реализации](symbols-0821.md#sym-820715)

Комментарий исходника

```
Saves render target to given path and filename (path, filename).

@param	RenderTarget Input render target to save
@param	Path		 receives the value of the path where the file needs to be saved
@param	Filename	 filename with extension to save in particular format
@param	bIsHDR		whether to save RTF_16 in HDR or EXR (discarded when trying to save PF_B8G8R8A8)
```

<a id="sym-820782"></a>

## Tex::ClearColor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 192 · function

```
FLinearColor Tex::ClearColor() const
```

AST · строки 192–192

```
192 Возвращает Desc.ClearColor
```

<a id="sym-820783"></a>

## Tex::ClearColor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 193 · function

```
FLinearColor & Tex::ClearColor()
```

Границы Ctags · строки 193–193

```
193 Возвращает Desc.ClearColor
```

<a id="sym-820784"></a>

## Tex::GetSize

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 194 · function

```
FIntPoint Tex::GetSize() const
```

Возвращает результат FIntPoint с аргументами Desc.Width, Desc.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает FIntPoint(Desc.Width, Desc.Height)
```

<a id="sym-820785"></a>

## Tex::operator FRHITexture*

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 195 · function

```
Tex::operator FRHITexture*() const
```

Возвращает результат GetRHITexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает GetRHITexture()
```

<a id="sym-820786"></a>

## Tex::operator UTexture*

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 197 · function

```
Tex::operator UTexture*() const
```

Возвращает результат GetTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает GetTexture()
```

<a id="sym-820787"></a>

## Tex::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 198 · function

```
FString Tex::GetName() const
```

AST · строки 198–198

```
198 Возвращает GetTexture()->GetName()
```

<a id="sym-820788"></a>

## Tex::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 199 · function

```
const TexDescriptor & Tex::GetDescriptor() const
```

Границы Ctags · строки 199–199

```
199 Возвращает Desc
```

<a id="sym-820789"></a>

## Tex::GetFilter

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 200 · function

```
TextureFilter Tex::GetFilter() const
```

AST · строки 200–200

```
200 Возвращает Filter
```

<a id="sym-820790"></a>

## Tex::GetWidth

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 201 · function

```
uint32 Tex::GetWidth() const
```

AST · строки 201–201

```
201 Возвращает Desc.Width
```

<a id="sym-820791"></a>

## Tex::GetHeight

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 202 · function

```
uint32 Tex::GetHeight() const
```

AST · строки 202–202

```
202 Возвращает Desc.Height
```

<a id="sym-820792"></a>

## Tex::IsRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 203 · function

```
bool Tex::IsRenderTarget() const
```

AST · строки 203–203

```
203 Возвращает !Texture && RT
```

<a id="sym-820793"></a>

## Tex::GetTexture2D

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 204 · function

```
UTexture2D * Tex::GetTexture2D() const
```

AST · строки 204–204

```
204 Возвращает Texture
```

<a id="sym-820794"></a>

## Tex::GetRenderTarget

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 205 · function

```
UTextureRenderTarget2D * Tex::GetRenderTarget() const
```

AST · строки 205–205

```
205 Возвращает RT
```

<a id="sym-820795"></a>

## Tex::SetHash

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 206 · function

```
void Tex::SetHash(CHashPtr Hash)
```

Выполняет присваивание HashObj из Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–206

```
206 Записывает в HashObj значение Hash
```

<a id="sym-820796"></a>

## Tex::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/2D/Tex.h, строка 207 · function

```
CHashPtr Tex::Hash() const
```

AST · строки 207–207

```
207 Возвращает HashObj
```

<a id="sym-820797"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 5 · function

```
TexArray::TexArray(const TexDescriptor & Desc,int32 XTilesTotal,int32 YTilesTotal)
```

AST · строки 5–11

```
5 Инициализирует — : Tex(Desc), XTiles(XTilesTotal), YTiles(YTilesTotal)
10 Вызывает InitRTArray()
```

<a id="sym-820798"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 13 · function

```
TexArray::TexArray()
```

Передаёт управление InitRTArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает InitRTArray()
```

<a id="sym-820799"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 18 · function

```
TexArray::TexArray(Tex & TexObj,int32 XTilesTotal,int32 YTilesTotal)
```

AST · строки 18–24

```
18 Инициализирует — : Tex(TexObj), XTiles(XTilesTotal), YTiles(YTilesTotal)
23 Вызывает InitRTArray()
```

<a id="sym-820800"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 26 · function

```
TexArray::TexArray(const TexDescriptor & Desc,UTextureRenderTarget2DArray * rtArray)
```

AST · строки 26–30

```
26 Инициализирует — : Tex(Desc), RTArray(rtArray)
29 Пустое тело функции.
```

<a id="sym-820801"></a>

## TexArray::~TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 32 · function

```
TexArray::~TexArray()
```

AST · строки 32–35

```
33 Пустое тело функции.
```

<a id="sym-820802"></a>

## TexArray::InitRTArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 37 · function

```
void TexArray::InitRTArray(bool ForceFloat)
```

AST · строки 37–61

```
39 Вызывает check(IsInGameThread())
41 Если (RTArray)
42   Завершает вызов без значения
44 Объявляет — FName Name = *FString::Printf(TEXT("%s [RTArr]"), *Desc.Name);
45 Объявляет — auto Package = Util::GetRenderTargetPackage();
46 Объявляет — FName UniqueName = MakeUniqueObjectName(Package, UTextureRenderTarget2DArray::StaticClass(), Name);
47 Записывает в RTArray значение NewObject<UTextureRenderTarget2DArray>(Package, UniqueName)
48 Вызывает check(RTArray)
50 Записывает в RTArray->ClearColor значение Desc.ClearColor
52 Записывает в RTArray->bForceLinearGamma значение !Desc.bIsSRGB ? true : false
53 Записывает в RTArray->OverrideFormat значение Desc.Format
54 Записывает в RTArray->LODBias значение 0
56 Записывает в RTArray->SizeX значение Desc.Width / XTiles
57 Записывает в RTArray->SizeY значение Desc.Height / YTiles
58 Записывает в RTArray->Slices значение XTiles * YTiles
60 Вызывает UE_LOGF(LogTexture, Log, "Init RT Array : %ls , 0x%llx", *Desc.Name, RTArray.Get())
```

<a id="sym-820803"></a>

## TexArray::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 63 · function

```
UTexture * TexArray::GetTexture() const
```

AST · строки 63–66

```
65 Возвращает RTArray ? RTArray : Tex::GetTexture()
```

<a id="sym-820804"></a>

## TexArray::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 68 · function

```
bool TexArray::IsNull() const
```

Выбирает возвращаемое выражение по условию RTArray. При истинном условии вычисляется true, при ложном — false.

AST · строки 68–71

```
70 Возвращает RTArray ? true : false
```

<a id="sym-820805"></a>

## TexArray::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.cpp, строка 73 · function

```
void TexArray::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 73–79

```
75 Если (RTArray)
77   Вызывает Collector.AddReferencedObject(RTArray)
```

<a id="sym-820806"></a>

## TexArray::InitRTArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 26 · prototype

```
UE_API void TexArray::InitRTArray(bool ForceFloat=false)
```

[Разбор связанной реализации](symbols-0821.md#sym-820802)

<a id="sym-820807"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 29 · prototype

```
UE_API TexArray::TexArray()
```

[Разбор связанной реализации](symbols-0821.md#sym-820798)

<a id="sym-820808"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 30 · prototype

```
UE_API TexArray::TexArray(Tex & TexObj,int32 XTilesTotal,int32 YTilesTotal)
```

[Разбор связанной реализации](symbols-0821.md#sym-820799)

<a id="sym-820809"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 31 · prototype

```
UE_API TexArray::TexArray(const TexDescriptor & Desc,UTextureRenderTarget2DArray * rtArray)
```

[Разбор связанной реализации](symbols-0821.md#sym-820800)

<a id="sym-820810"></a>

## TexArray::TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 32 · prototype

```
UE_API TexArray::TexArray(const TexDescriptor & Desc,int32 XTilesTotal,int32 YTilesTotal)
```

[Разбор связанной реализации](symbols-0821.md#sym-820797)

<a id="sym-820811"></a>

## TexArray::~TexArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 33 · prototype

```
UE_API TexArray::~TexArray()
```

[Разбор связанной реализации](symbols-0821.md#sym-820801)

<a id="sym-820812"></a>

## TexArray::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 34 · prototype

```
UE_API void TexArray::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0821.md#sym-820805)

<a id="sym-820813"></a>

## TexArray::IsArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 36 · function

```
bool TexArray::IsArray()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-820814"></a>

## TexArray::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 37 · prototype

```
UE_API UTexture * TexArray::GetTexture() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820803)

<a id="sym-820815"></a>

## TexArray::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 38 · prototype

```
UE_API bool TexArray::IsNull() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820804)

<a id="sym-820816"></a>

## TexArray::GetRenderTargetArray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TexArray.h, строка 43 · function

```
UTextureRenderTarget2DArray * TexArray::GetRenderTargetArray() const
```

AST · строки 43–43

```
43 Возвращает RTArray
```

<a id="sym-820817"></a>

## TextureHelper::InitSolidTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 62 · function

```
cti::continuable<bool> TextureHelper::InitSolidTexture(TiledBlobPtr * BlobObj,FLinearColor clr,FString Name,TexDescriptor Desc)
```

AST · строки 62–103

```
64 Ветка препроцессора — #if WITH_EDITOR
65   Если (!GEditor)
66     Возвращает cti::make_ready_continuable(false)
68   Записывает в Desc.Width значение s_maxSolidTextureSize
69   Записывает в Desc.Height значение s_maxSolidTextureSize
70   Записывает в Desc.ClearColor значение clr
71   Записывает в Desc.Name значение Name
73   Объявляет — Tex* TexObj = new Tex(Desc);
75   Возвращает TexObj->ToSingleBlob(std::make_shared<CHash>(TexObj->GetDescriptor().HashValue(), true), false, true, true) .then([TexObj, BlobObj](TiledBlobRef Result) { check(Result); Result->GetTile(0, 0)->GetBufferRef()->SetDeviceTransferChain({ DeviceType::FX }, true); *BlobObj = Result; Util::OnGameThread([=]() { delete TexObj; }); return true; }) .fail([TexObj, BlobObj](std::exception_ptr e) { *BlobObj = nullptr; Util::OnGameThread([=]() { delete TexObj; }); throw e; })
100   Ветка препроцессора — #else
101     Возвращает cti::make_ready_continuable(false)
```

<a id="sym-820818"></a>

## TextureHelper::InitSolidTexture::__anon119ffa170102

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 77 · function

```
TextureHelper::InitSolidTexture::__anon119ffa170102(TiledBlobRef Result)
```

Лямбда AST · строки 77–88

```
76 Захват лямбды — [TexObj, BlobObj]
78 Вызывает check(Result)
79 Вызывает Result->GetTile(0, 0)->GetBufferRef()->SetDeviceTransferChain({ DeviceType::FX }, true)
80 Записывает в *BlobObj значение Result
82 Вызывает Util::OnGameThread([=]() { delete TexObj; })
87 Возвращает true
```

<a id="sym-820819"></a>

## TextureHelper::InitSolidTexture::__anon119ffa170102::__anon119ffa170202

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 83 · function

```
TextureHelper::InitSolidTexture::__anon119ffa170102::__anon119ffa170202()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [=]
84 Операция — delete TexObj
```

<a id="sym-820820"></a>

## TextureHelper::InitSolidTexture::__anon119ffa170302

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 90 · function

```
TextureHelper::InitSolidTexture::__anon119ffa170302(std::exception_ptr e)
```

Лямбда AST · строки 90–99

```
89 Захват лямбды — [TexObj, BlobObj]
91 Записывает в *BlobObj значение nullptr
93 Вызывает Util::OnGameThread([=]() { delete TexObj; })
98 Выбрасывает исключение — throw e;
```

<a id="sym-820821"></a>

## TextureHelper::InitSolidTexture::__anon119ffa170302::__anon119ffa170402

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 94 · function

```
TextureHelper::InitSolidTexture::__anon119ffa170302::__anon119ffa170402()
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [=]
95 Операция — delete TexObj
```

<a id="sym-820822"></a>

## TextureHelper::InitStockTextures

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 106 · function

```
void TextureHelper::InitStockTextures()
```

AST · строки 106–157

```
108 Ветка препроцессора — #if WITH_EDITOR
110   Если (!GEditor)
112     Завершает вызов без значения
115   Вызывает check(IsInGameThread())
117   Вызывает UE_LOGF(LogTemp, Log, "Init stock textures ...")
120   Если (GBlack)
122     Завершает вызов без значения
125   Объявляет — TextureType Type = TextureHelper::TextureContentToTextureType(TextureContent::Albedo);
126   Объявляет — TexDescriptor AlbedoDesc(TextureSet::GDesc[(int32)Type]);
130   Объявляет — TexDescriptor LinearDesc(TextureSet::GDesc[(int32)Type]);
131   Записывает в LinearDesc.bIsSRGB значение false
133   Объявляет — std::vector<cti::continuable<bool>> Promises;
136   Вызывает Promises.push_back(InitSolidTexture(&GTransparent, FLinearColor::Transparent, TEXT("TRANSPARENT"), AlbedoDesc))
137   Вызывает Promises.push_back(InitSolidTexture(&GBlack, FLinearColor::Black, TEXT("BLACK"), AlbedoDesc))
138   Вызывает Promises.push_back(InitSolidTexture(&GWhite, FLinearColor::White, TEXT("WHITE"), LinearDesc))
139   Вызывает Promises.push_back(InitSolidTexture(&GGray, FLinearColor::Gray, TEXT("GRAY"), AlbedoDesc))
140   Вызывает Promises.push_back(InitSolidTexture(&GRed, FLinearColor::Red, TEXT("RED"), AlbedoDesc))
141   Вызывает Promises.push_back(InitSolidTexture(&GGreen, FLinearColor::Green, TEXT("GREEN"), AlbedoDesc))
142   Вызывает Promises.push_back(InitSolidTexture(&GBlue, FLinearColor::Blue, TEXT("BLUE"), AlbedoDesc))
143   Вызывает Promises.push_back(InitSolidTexture(&GYellow, FLinearColor::Yellow, TEXT("YELLOW"), AlbedoDesc))
144   Вызывает Promises.push_back(InitSolidTexture(&GMagenta, FLinearColor(1, 0, 1, 1), TEXT("MAGENTA"), AlbedoDesc))
145   Вызывает Promises.push_back(InitSolidTexture(&GDefaultNormal, ColorUtil::DefaultNormal(), TEXT("DefaultNormal"), AlbedoDesc))
147   Объявляет — TexDescriptor MaskDesc(1, 1, PF_G8, false, false, false);
148   Записывает в MaskDesc.NumChannels значение 1
150   Вызывает Promises.push_back(InitSolidTexture(&GWhiteMask, FLinearColor::White, TEXT("WhiteMask"), MaskDesc))
151   Вызывает Promises.push_back(InitSolidTexture(&GBlackMask, FLinearColor::Black, TEXT("BlackMask"), MaskDesc))
153   Вызывает cti::when_all(Promises.begin(), Promises.end()).apply(cti::transforms::wait())
155   Вызывает UE_LOGF(LogTemp, Log, "Stock textures init complete!")
```

<a id="sym-820823"></a>

## TextureHelper::FreeStockTextures

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 159 · function

```
void TextureHelper::FreeStockTextures()
```

AST · строки 159–172

```
161 Вызывает check(IsInGameThread())
163 Записывает в GTransparent значение nullptr
164 Записывает в GBlack значение nullptr
165 Записывает в GWhite значение nullptr
166 Записывает в GGray значение nullptr
167 Записывает в GRed значение nullptr
168 Записывает в GGreen значение nullptr
169 Записывает в GBlue значение nullptr
170 Записывает в GYellow значение nullptr
171 Записывает в GDefaultNormal значение nullptr
```

<a id="sym-820824"></a>

## TextureHelper::GetChannelsFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 174 · function

```
uint32 TextureHelper::GetChannelsFromPixelFormat(EPixelFormat InPixelFormat)
```

AST · строки 174–232

```
176 Выбор ветви — switch (InPixelFormat)
178   Ветка PF_Unknown
179   Ветка PF_A32B32G32R32F
180   Ветка PF_B8G8R8A8
181   Ветка PF_FloatRGBA
182   Ветка PF_A2B10G10R10
183   Ветка PF_A16B16G16R16
184   Ветка PF_R16G16B16A16_UINT
185   Ветка PF_R16G16B16A16_SINT
186   Ветка PF_R32G32B32A32_UINT
187   Ветка PF_R8G8B8A8_UINT
188   Ветка PF_R8G8B8A8_SNORM
189   Ветка PF_R16G16B16A16_UNORM
190   Ветка PF_R16G16B16A16_SNORM
191   Ветка PF_R8G8B8A8
192   Ветка PF_A8R8G8B8
193     Возвращает 4
195   Ветка PF_FloatR11G11B10
196   Ветка PF_FloatRGB
197   Ветка PF_R32G32B32F
198   Ветка PF_ETC2_RGB
199   Ветка PF_ATC_RGB
200   Ветка PF_R5G6B5_UNORM
201     Возвращает 3
203   Ветка PF_G16R16
204   Ветка PF_G16R16F
205   Ветка PF_G16R16F_FILTER
206   Ветка PF_G32R32F
207   Ветка PF_DepthStencil
208   Ветка PF_V8U8
209   Ветка PF_R8G8
210   Ветка PF_R32G32_UINT
212     Возвращает 2
214   Ветка PF_G8
215   Ветка PF_G16
216   Ветка PF_ShadowDepth
217   Ветка PF_R32_FLOAT
218   Ветка PF_D24
219   Ветка PF_R16F
220   Ветка PF_R16F_FILTER
221   Ветка PF_A8
222   Ветка PF_R32_UINT
223   Ветка PF_R32_SINT
224   Ветка PF_A1
225   Ветка PF_R16_UINT
226   Ветка PF_R16_SINT
227     Возвращает 1
229   Ветка default
230     Возвращает 4
```

<a id="sym-820825"></a>

## TextureHelper::GetBppFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 234 · function

```
uint32 TextureHelper::GetBppFromPixelFormat(EPixelFormat InPixelFormat)
```

AST · строки 234–322

```
236 Выбор ветви — switch (InPixelFormat)
238   Ветка PF_Unknown
239   Ветка PF_A32B32G32R32F
240     Возвращает 4 * sizeof(float) * 8
241   Ветка PF_R32G32B32F
242     Возвращает 3 * sizeof(float) * 8
243   Ветка PF_B8G8R8A8
244     Возвращает 4 * sizeof(char) * 8
245   Ветка PF_A2B10G10R10
246     Возвращает 32
247   Ветка PF_A16B16G16R16
248     Возвращает 4 * 16
249   Ветка PF_R16G16B16A16_UINT
250     Возвращает 4 * 16
251   Ветка PF_R16G16B16A16_SINT
252     Возвращает 4 * 16
253   Ветка PF_R32G32B32A32_UINT
254     Возвращает 4 * 32
255   Ветка PF_R8G8B8A8_UINT
256     Возвращает 4 * 8
257   Ветка PF_R8G8B8A8_SNORM
258     Возвращает 4 * 8
259   Ветка PF_R16G16B16A16_UNORM
260     Возвращает 4 * 16
261   Ветка PF_R16G16B16A16_SNORM
262     Возвращает 4 * 16
263   Ветка PF_R8G8B8A8
264     Возвращает 4 * 8
265   Ветка PF_A8R8G8B8
266     Возвращает 4 * 8
268   Ветка PF_FloatR11G11B10
269     Возвращает 32
270   Ветка PF_FloatRGB
271     Возвращает 3 * 16
272   Ветка PF_FloatRGBA
273     Возвращает 4 * 16
275   Ветка PF_G16R16
276     Возвращает 2 * 16
277   Ветка PF_G16R16F
278     Возвращает 2 * 16
279   Ветка PF_G16R16F_FILTER
280     Возвращает 2 * 16
281   Ветка PF_G32R32F
282     Возвращает 2 * 32
283   Ветка PF_DepthStencil
284     Возвращает 24
285   Ветка PF_V8U8
286     Возвращает 2 * 8
287   Ветка PF_R8G8
288     Возвращает 2 * 8
289   Ветка PF_R32G32_UINT
290     Возвращает 2 * 32
292   Ветка PF_R8
293   Ветка PF_G8
294   Ветка PF_A8
295     Возвращает 8
296   Ветка PF_G16
297     Возвращает 16
298   Ветка PF_ShadowDepth
299     Возвращает 16
300   Ветка PF_R32_FLOAT
301     Возвращает 32
302   Ветка PF_D24
303     Возвращает 24
304   Ветка PF_R16F
305     Возвращает 16
306   Ветка PF_R16F_FILTER
307     Возвращает 16
308   Ветка PF_R32_UINT
309     Возвращает 32
310   Ветка PF_R32_SINT
311     Возвращает 32
312   Ветка PF_A1
313     Возвращает 1
314   Ветка PF_R16_UINT
315     Возвращает 16
316   Ветка PF_R16_SINT
317     Возвращает 16
319   Ветка default
320     Возвращает 0
```

<a id="sym-820826"></a>

## TextureHelper::GetPixelFormatFromRenderTargetFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 324 · function

```
EPixelFormat TextureHelper::GetPixelFormatFromRenderTargetFormat(ETextureRenderTargetFormat RTFormat)
```

AST · строки 324–327

```
326 Возвращает ::GetPixelFormatFromRenderTargetFormat(RTFormat)
```

<a id="sym-820827"></a>

## TextureHelper::IsFloatRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 329 · function

```
bool TextureHelper::IsFloatRT(UTextureRenderTarget2D * RenderTarget)
```

AST · строки 329–336

```
331 Вызывает check(RenderTarget)
332 Возвращает RenderTarget->RenderTargetFormat == ETextureRenderTargetFormat::RTF_R32f || RenderTarget->RenderTargetFormat == ETextureRenderTargetFormat::RTF_RG32f || RenderTarget->RenderTargetFormat == ETextureRenderTargetFormat::RTF_RGBA32f
```

<a id="sym-820828"></a>

## TextureHelper::GetRenderTargetFormatFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 338 · function

```
ETextureRenderTargetFormat TextureHelper::GetRenderTargetFormatFromPixelFormat(EPixelFormat InPixelFormat)
```

AST · строки 338–369

```
340 Выбор ветви — switch (InPixelFormat)
342   Ветка PF_G8
343     Возвращает ETextureRenderTargetFormat::RTF_R8
344   Ветка PF_R8G8
345     Возвращает ETextureRenderTargetFormat::RTF_RG8
346   Ветка PF_B8G8R8A8
347     Возвращает ETextureRenderTargetFormat::RTF_RGBA8
348   Ветка PF_R16F
349     Возвращает ETextureRenderTargetFormat::RTF_R16f
350   Ветка PF_G16R16F
351     Возвращает ETextureRenderTargetFormat::RTF_RG16f
352   Ветка PF_R32_FLOAT
353     Возвращает ETextureRenderTargetFormat::RTF_R32f
354   Ветка PF_G32R32F
355     Возвращает ETextureRenderTargetFormat::RTF_RG32f
356   Ветка PF_A32B32G32R32F
357     Возвращает ETextureRenderTargetFormat::RTF_RGBA32f
358   Ветка PF_A2B10G10R10
359     Возвращает ETextureRenderTargetFormat::RTF_RGB10A2
360   Ветка PF_R32G32B32F
361     Возвращает ETextureRenderTargetFormat::RTF_RGBA32f
362   Ветка PF_A16B16G16R16
363   Ветка PF_FloatRGBA
364     Возвращает ETextureRenderTargetFormat::RTF_RGBA16f
365   Ветка default
366     Выходит из ближайшего цикла или switch — break;
368 Возвращает ETextureRenderTargetFormat::RTF_RGBA8
```

<a id="sym-820829"></a>

## TextureHelper::GetSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 372 · function

```
ETextureSourceFormat TextureHelper::GetSourceFormat(ETG_TextureFormat TGTextureFormat)
```

AST · строки 372–398

```
374 Выбор ветви — switch (TGTextureFormat)
377   Ветка ETG_TextureFormat::RGBA16F
378     Возвращает ETextureSourceFormat::TSF_RGBA16F
380   Ветка ETG_TextureFormat::BGRA8
381     Возвращает ETextureSourceFormat::TSF_BGRA8
383   Ветка ETG_TextureFormat::G8
384     Возвращает ETextureSourceFormat::TSF_G8
386   Ветка ETG_TextureFormat::R16F
387     Возвращает ETextureSourceFormat::TSF_R16F
389   Ветка ETG_TextureFormat::R32F
390     Возвращает ETextureSourceFormat::TSF_R32F
392   Ветка ETG_TextureFormat::RGBA32F
393     Возвращает ETextureSourceFormat::TSF_RGBA32F
395   Ветка default
396     Возвращает ETextureSourceFormat::TSF_BGRA8
```

<a id="sym-820830"></a>

## TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 400 · function

```
bool TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(ETG_TextureFormat Format,BufferFormat & OutBufferFormat,uint32 & OutBufferChannels)
```

AST · строки 400–443

```
402 Выбор ветви — switch (Format)
404   Ветка ETG_TextureFormat::Auto
405     Записывает в OutBufferFormat значение BufferFormat::Auto
406     Записывает в OutBufferChannels значение 0
407     Выходит из ближайшего цикла или switch — break;
409   Ветка ETG_TextureFormat::RGBA16F
410     Записывает в OutBufferFormat значение BufferFormat::Half
411     Записывает в OutBufferChannels значение 4
412     Выходит из ближайшего цикла или switch — break;
414   Ветка ETG_TextureFormat::BGRA8
415     Записывает в OutBufferFormat значение BufferFormat::Byte
416     Записывает в OutBufferChannels значение 4
417     Выходит из ближайшего цикла или switch — break;
419   Ветка ETG_TextureFormat::G8
420     Записывает в OutBufferFormat значение BufferFormat::Byte
421     Записывает в OutBufferChannels значение 1
422     Выходит из ближайшего цикла или switch — break;
424   Ветка ETG_TextureFormat::R16F
425     Записывает в OutBufferFormat значение BufferFormat::Half
426     Записывает в OutBufferChannels значение 1
427     Выходит из ближайшего цикла или switch — break;
429   Ветка ETG_TextureFormat::R32F
430     Записывает в OutBufferFormat значение BufferFormat::Float
431     Записывает в OutBufferChannels значение 1
432     Выходит из ближайшего цикла или switch — break;
434   Ветка ETG_TextureFormat::RGBA32F
435     Записывает в OutBufferFormat значение BufferFormat::Float
436     Записывает в OutBufferChannels значение 4
437     Выходит из ближайшего цикла или switch — break;
438   Ветка default
439     Возвращает false
442 Возвращает true
```

<a id="sym-820831"></a>

## TextureHelper::GetTGTextureFormatFromChannelsAndFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 445 · function

```
ETG_TextureFormat TextureHelper::GetTGTextureFormatFromChannelsAndFormat(uint32 ItemsPerPoint,BufferFormat Format)
```

AST · строки 445–486

```
447 Объявляет — ETG_TextureFormat TextureFormat = ETG_TextureFormat::Auto;
448 Если (ItemsPerPoint == 0 || ItemsPerPoint == 3 || ItemsPerPoint == 4)
451   Выбор ветви — switch (Format)
453     Ветка default
454     Ветка BufferFormat::Auto
455     Ветка BufferFormat::Byte
456       Записывает в TextureFormat значение ETG_TextureFormat::BGRA8
457       Выходит из ближайшего цикла или switch — break;
458     Ветка BufferFormat::Half
459       Записывает в TextureFormat значение ETG_TextureFormat::RGBA16F
460       Выходит из ближайшего цикла или switch — break;
461     Ветка BufferFormat::Float
462       Записывает в TextureFormat значение ETG_TextureFormat::RGBA32F
463       Выходит из ближайшего цикла или switch — break;
466 Иначе
466   Если (ItemsPerPoint == 1 || ItemsPerPoint == 2)
469     Выбор ветви — switch (Format)
471       Ветка default
472       Ветка BufferFormat::Auto
473       Ветка BufferFormat::Byte
474         Записывает в TextureFormat значение ETG_TextureFormat::G8
475         Выходит из ближайшего цикла или switch — break;
476       Ветка BufferFormat::Half
477         Записывает в TextureFormat значение ETG_TextureFormat::R16F
478         Выходит из ближайшего цикла или switch — break;
479       Ветка BufferFormat::Float
480         Записывает в TextureFormat значение ETG_TextureFormat::R32F
481         Выходит из ближайшего цикла или switch — break;
485 Возвращает TextureFormat
```

<a id="sym-820832"></a>

## TextureHelper::GetNumChannelsFromTGTextureFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 488 · function

```
uint32 TextureHelper::GetNumChannelsFromTGTextureFormat(ETG_TextureFormat TextureFormat)
```

AST · строки 488–506

```
490 Выбор ветви — switch(TextureFormat)
492   Ветка default
493   Ветка ETG_TextureFormat::Auto
494     Возвращает 0
496   Ветка ETG_TextureFormat::G8
497   Ветка ETG_TextureFormat::R16F
498   Ветка ETG_TextureFormat::R32F
499     Возвращает 1
501   Ветка ETG_TextureFormat::BGRA8
502   Ветка ETG_TextureFormat::RGBA16F
503   Ветка ETG_TextureFormat::RGBA32F
504     Возвращает 4
```

<a id="sym-820833"></a>

## TextureHelper::GetChannelsTextFromItemsPerPoint

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 508 · function

```
FString TextureHelper::GetChannelsTextFromItemsPerPoint(const int32 InItemsPerPoint)
```

AST · строки 508–528

```
510 Объявляет — FString Channel = "R";
511 Выбор ветви — switch (InItemsPerPoint)
513   Ветка 2
514     Записывает в Channel значение "RG"
515     Выходит из ближайшего цикла или switch — break;
516   Ветка 3
517     Записывает в Channel значение "RGB"
518     Выходит из ближайшего цикла или switch — break;
519   Ветка 4
520     Записывает в Channel значение "RGBA"
521     Выходит из ближайшего цикла или switch — break;
522   Ветка default
523     Записывает в Channel значение "R"
524     Выходит из ближайшего цикла или switch — break;
527 Возвращает Channel
```

<a id="sym-820834"></a>

## TextureHelper::ClearRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 530 · function

```
void TextureHelper::ClearRT(FRHICommandList & RHI,UTextureRenderTarget2D * RenderTarget,FLinearColor Color)
```

AST · строки 530–545

```
532 Вызывает UE_LOGF(LogTexture, VeryVerbose, "Clear RT: %ls", *RenderTarget->GetName())
534 Объявляет — FTextureRenderTarget2DResource* RTRes = (FTextureRenderTarget2DResource*)RenderTarget->GetRenderTargetResource();
537 Если (!RTRes)
538   Завершает вызов без значения
540 Объявляет — FRHIRenderPassInfo RenderPassInfo(RTRes->GetRenderTargetTexture(), ERenderTargetActions::DontLoad_Store);
541 Вызывает TransitionRenderPassTargets(RHI, RenderPassInfo)
542 Вызывает RHI.BeginRenderPass(RenderPassInfo, TEXT("ClearRT"))
543 Вызывает DrawClearQuad(RHI, Color)
544 Вызывает RHI.EndRenderPass()
```

<a id="sym-820835"></a>

## TextureHelper::ClearRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 547 · function

```
void TextureHelper::ClearRT(UTextureRenderTarget2D * RenderTarget,FLinearColor Color)
```

AST · строки 547–553

```
549 Вызывает ENQUEUE_RENDER_COMMAND(ClearRTCommand)([RenderTarget, Color](FRHICommandList& RHI) { TextureHelper::ClearRT(RHI, RenderTarget, Color); })
```

<a id="sym-820836"></a>

## TextureHelper::ClearRT::__anon119ffa170502

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 550 · function

```
TextureHelper::ClearRT::__anon119ffa170502(FRHICommandList& RHI)
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [RenderTarget, Color]
551 Вызывает TextureHelper::ClearRT(RHI, RenderTarget, Color)
```

<a id="sym-820837"></a>

## TextureHelper::TextureTypeToString

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 555 · function

```
const char * TextureHelper::TextureTypeToString(TextureType Type)
```

AST · строки 555–575

```
557 Выбор ветви — switch (Type)
559   Ветка TextureType::Diffuse
559     Возвращает "Diffuse"
560   Ветка TextureType::Specular
560     Возвращает "Specular"
561   Ветка TextureType::Albedo
561     Возвращает "Albedo"
562   Ветка TextureType::Metalness
562     Возвращает "Metalness"
563   Ветка TextureType::Normal
563     Возвращает "Normal"
564   Ветка TextureType::Displacement
564     Возвращает "Displacement"
565   Ветка TextureType::Opacity
565     Возвращает "Opacity"
566   Ветка TextureType::Roughness
566     Возвращает "Roughness"
567   Ветка TextureType::AO
567     Возвращает "AO"
568   Ветка TextureType::Curvature
568     Возвращает "Curvature"
569   Ветка TextureType::Preview
569     Возвращает "Preview"
571   Ветка default
571     Выходит из ближайшего цикла или switch — break;
574 Возвращает ""
```

<a id="sym-820838"></a>

## TextureHelper::TextureTypeToMegascansType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 577 · function

```
const char * TextureHelper::TextureTypeToMegascansType(TextureType Type)
```

AST · строки 577–597

```
579 Выбор ветви — switch (Type)
581   Ветка TextureType::Diffuse
581     Возвращает "diffuse"
582   Ветка TextureType::Specular
582     Возвращает "specular"
583   Ветка TextureType::Albedo
583     Возвращает "albedo"
584   Ветка TextureType::Metalness
584     Возвращает "metalness"
585   Ветка TextureType::Normal
585     Возвращает "normal"
586   Ветка TextureType::Displacement
586     Возвращает "displacement"
587   Ветка TextureType::Opacity
587     Возвращает "opacity"
588   Ветка TextureType::Roughness
588     Возвращает "roughness"
589   Ветка TextureType::AO
589     Возвращает "ao"
590   Ветка TextureType::Curvature
590     Возвращает "curvature"
591   Ветка TextureType::Preview
591     Возвращает "preview"
593   Ветка default
593     Выходит из ближайшего цикла или switch — break;
596 Возвращает ""
```

<a id="sym-820839"></a>

## TextureHelper::TextureContentToTextureType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 599 · function

```
TextureType TextureHelper::TextureContentToTextureType(TextureContent Content)
```

AST · строки 599–628

```
601 Выбор ветви — switch (Content)
603   Ветка TextureContent::Diffuse
604     Возвращает TextureType::Diffuse
605   Ветка TextureContent::Specular
606     Возвращает TextureType::Specular
607   Ветка TextureContent::AO
608     Возвращает TextureType::AO
609   Ветка TextureContent::Normal
610     Возвращает TextureType::Normal
611   Ветка TextureContent::Displacement
612     Возвращает TextureType::Displacement
613   Ветка TextureContent::Roughness
614     Возвращает TextureType::Roughness
615   Ветка TextureContent::Metalness
616     Возвращает TextureType::Metalness
617   Ветка TextureContent::Albedo
618     Возвращает TextureType::Albedo
619   Ветка TextureContent::Opacity
620     Возвращает TextureType::Opacity
621   Ветка TextureContent::Curvature
622     Возвращает TextureType::Curvature
623   Ветка TextureContent::Preview
624     Возвращает TextureType::Preview
627 Возвращает TextureType::Unknown
```

<a id="sym-820840"></a>

## TextureHelper::TextureTypeToTextureContent

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 630 · function

```
TextureContent TextureHelper::TextureTypeToTextureContent(TextureType Type)
```

AST · строки 630–659

```
632 Выбор ветви — switch (Type)
634   Ветка TextureType::Diffuse
635     Возвращает TextureContent::Diffuse
636   Ветка TextureType::Specular
637     Возвращает TextureContent::Specular
638   Ветка TextureType::Normal
639     Возвращает TextureContent::Normal
640   Ветка TextureType::Displacement
641     Возвращает TextureContent::Displacement
642   Ветка TextureType::Roughness
643     Возвращает TextureContent::Roughness
644   Ветка TextureType::AO
645     Возвращает TextureContent::AO
646   Ветка TextureType::Metalness
647     Возвращает TextureContent::Metalness
648   Ветка TextureType::Albedo
649     Возвращает TextureContent::Albedo
650   Ветка TextureType::Opacity
651     Возвращает TextureContent::Opacity
652   Ветка TextureType::Curvature
653     Возвращает TextureContent::Curvature
654   Ветка TextureType::Preview
655     Возвращает TextureContent::Preview
658 Возвращает TextureContent::None
```

<a id="sym-820841"></a>

## TextureHelper::TextureContentToMaskType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 661 · function

```
MaskType TextureHelper::TextureContentToMaskType(TextureContent Content)
```

AST · строки 661–684

```
663 Выбор ветви — switch (Content)
665   Ветка TextureContent::PaintMask
666     Возвращает MaskType::PaintMask
667   Ветка TextureContent::SolidMask
668     Возвращает MaskType::SolidMask
669   Ветка TextureContent::ImageMask
670     Возвращает MaskType::ImageMask
671   Ветка TextureContent::NoiseMask
672     Возвращает MaskType::NoiseMask
673   Ветка TextureContent::PatternMask
674     Возвращает MaskType::PatternMask
675   Ветка TextureContent::NormalMask
676     Возвращает MaskType::NormalMask
677   Ветка TextureContent::CurvatureMask
678     Возвращает MaskType::CurvatureMask
679   Ветка TextureContent::PositionGradient
680     Возвращает MaskType::PositionGradient
683 Возвращает MaskType::MasksTypeCount
```

<a id="sym-820842"></a>

## TextureHelper::MaskTypeToTextureContent

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 686 · function

```
TextureContent TextureHelper::MaskTypeToTextureContent(MaskType Type)
```

AST · строки 686–709

```
688 Выбор ветви — switch (Type)
690   Ветка MaskType::PaintMask
691     Возвращает TextureContent::PaintMask
692   Ветка MaskType::SolidMask
693     Возвращает TextureContent::SolidMask
694   Ветка MaskType::ImageMask
695     Возвращает TextureContent::ImageMask
696   Ветка MaskType::NoiseMask
697     Возвращает TextureContent::NoiseMask
698   Ветка MaskType::PatternMask
699     Возвращает TextureContent::PatternMask
700   Ветка MaskType::NormalMask
701     Возвращает TextureContent::NormalMask
702   Ветка MaskType::CurvatureMask
703     Возвращает TextureContent::CurvatureMask
704   Ветка MaskType::PositionGradient
705     Возвращает TextureContent::PositionGradient
708 Возвращает TextureContent::None
```

<a id="sym-820843"></a>

## TextureHelper::TextureContentToMaskModifier

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 711 · function

```
MaskModifierType TextureHelper::TextureContentToMaskModifier(TextureContent Content)
```

AST · строки 711–733

```
714 Выбор ветви — switch (Content)
716   Ветка TextureContent::BrightnessMaskModifier
717     Возвращает MaskModifierType::BrightnessMaskModifier
718   Ветка TextureContent::ClampMaskModifier
719     Возвращает MaskModifierType::ClampMaskModifier
720   Ветка TextureContent::InvertMaskModifier
721     Возвращает MaskModifierType::InvertMaskModifier
722   Ветка TextureContent::NormalizeMaskModifier
723     Возвращает MaskModifierType::NormalizeMaskModifier
724   Ветка TextureContent::GradientRemapMaskModifier
725     Возвращает MaskModifierType::GradientRemapMaskModifier
726   Ветка TextureContent::PosterizeMaskModifier
727     Возвращает MaskModifierType::PosterizeMaskModifier
728   Ветка TextureContent::ScatterMaskModifier
729     Возвращает MaskModifierType::ScatterMaskModifier
732 Возвращает MaskModifierType::MaskModifiersTypeCount
```

<a id="sym-820844"></a>

## TextureHelper::MaskModifierToTextureContent

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 735 · function

```
TextureContent TextureHelper::MaskModifierToTextureContent(MaskModifierType Type)
```

AST · строки 735–754

```
737 Выбор ветви — switch (Type)
739   Ветка MaskModifierType::BrightnessMaskModifier
740     Возвращает TextureContent::BrightnessMaskModifier
741   Ветка MaskModifierType::InvertMaskModifier
742     Возвращает TextureContent::InvertMaskModifier
743   Ветка MaskModifierType::NormalizeMaskModifier
744     Возвращает TextureContent::NormalizeMaskModifier
745   Ветка MaskModifierType::GradientRemapMaskModifier
746     Возвращает TextureContent::GradientRemapMaskModifier
747   Ветка MaskModifierType::PosterizeMaskModifier
748     Возвращает TextureContent::PosterizeMaskModifier
749   Ветка MaskModifierType::ScatterMaskModifier
750     Возвращает TextureContent::ScatterMaskModifier
753 Возвращает TextureContent::None
```

<a id="sym-820845"></a>

## TextureHelper::TextureStringToType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 756 · function

```
TextureType TextureHelper::TextureStringToType(const FString & TypeString)
```

AST · строки 756–768

```
758 Цикл — for (int i = 0; i < (int)TextureType::Count; i++)
760   Объявляет — TextureType Type = (TextureType)i;
761   Объявляет — FString CurrentTypeString = TextureHelper::TextureTypeToString(Type);
762   Если (CurrentTypeString.Equals(TypeString))
764     Возвращает Type
767 Возвращает TextureType::Count
```

<a id="sym-820846"></a>

## TextureHelper::RawFromRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 770 · function

```
RawBufferPtr TextureHelper::RawFromRT(UTextureRenderTarget2D * RenderTarget,const BufferDescriptor & Desc)
```

AST · строки 770–774

```
773 Возвращает RawFromResource(FTextureRHIRef(((FTexture2DResource*)RenderTarget->GetResource())->GetTexture2DRHI()), Desc)
```

<a id="sym-820847"></a>

## TextureHelper::RawFromTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 776 · function

```
RawBufferPtr TextureHelper::RawFromTexture(UTexture2D * Texture,const BufferDescriptor & Desc)
```

AST · строки 776–819

```
778 Вызывает check(IsInRenderingThread())
780 Объявляет — uint8* RawData = nullptr;
781 Объявляет — size_t DataSize = 0;
784 Ветка препроцессора — #if WITH_EDITOR
785   Если (Texture->Source.IsValid())
793     Объявляет — TArray64<uint8> MipDataSrc;
794     Вызывает Texture->Source.GetMipData(MipDataSrc, 0)
795     Записывает в DataSize значение MipDataSrc.Num()
796     Записывает в RawData значение new uint8[DataSize]
797     Вызывает FMemory::Memcpy(RawData, MipDataSrc.GetData(), DataSize)
801 Если (!RawData)
803   Объявляет — const uint8* MipData = static_cast<uint8*>(Texture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_ONLY));
804   Записывает в DataSize значение Texture->GetPlatformData()->Mips[0].BulkData.GetBulkDataSize()
806   Если (DataSize != 0)
808     Объявляет — size_t DescSize = Desc.Size();
809     Вызывает check(DataSize == DescSize)
810     Записывает в RawData значение new uint8[DataSize]
813     Вызывает FMemory::Memcpy(RawData, MipData, DataSize)
814     Вызывает Texture->GetPlatformData()->Mips[0].BulkData.Unlock()
818 Возвращает std::make_shared<RawBuffer>(RawData, DataSize, Desc)
```

<a id="sym-820848"></a>

## TextureHelper::RoundUpTo

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 821 · function

```
size_t TextureHelper::RoundUpTo(size_t Size,size_t DesiredRounding)
```

AST · строки 821–832

```
823 Объявляет — size_t RoundedSize = Size;
824 Объявляет — size_t Remainder = RoundedSize % DesiredRounding;
826 Если (Remainder != 0)
828   Записывает в RoundedSize значение Size + DesiredRounding - Remainder
831 Возвращает RoundedSize
```

<a id="sym-820849"></a>

## TextureHelper::RawFromResource

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 834 · function

```
RawBufferPtr TextureHelper::RawFromResource(const FTextureRHIRef & ResourceRHI,const BufferDescriptor & Desc)
```

AST · строки 834–911

```
836 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
838 Защищённый блок — try
840   Объявляет — RawBufferPtr RawObj;
842   Объявляет — const EPixelFormat PixelFormat = Desc.PixelFormat();
845   Вызывает check(TextureHelper::GetBppFromPixelFormat(ResourceRHI->GetFormat()) == TextureHelper::GetBppFromPixelFormat(PixelFormat))
847   Объявляет — const uint32 BitsPerPixel = TextureHelper::GetBppFromPixelFormat(PixelFormat);
848   Вызывает check(BitsPerPixel % 8 == 0)
849   Объявляет — const uint32 BytesPerPixel = BitsPerPixel / 8;
851   Объявляет — const TUniquePtr<FRHIGPUTextureReadback> TextureReadback = MakeUnique<FRHIGPUTextureReadback>(TEXT("RawFromResourceTextureReadback"));
852   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
854   Вызывает RHICmdList.Transition(FRHITransitionInfo(ResourceRHI, ERHIAccess::Unknown, ERHIAccess::CopySrc))
856   Вызывает TextureReadback->EnqueueCopy(RHICmdList, ResourceRHI)
858   Вызывает RHICmdList.Transition(FRHITransitionInfo(ResourceRHI, ERHIAccess::CopySrc, ERHIAccess::SRVMask))
860   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
864   Объявляет — const size_t DstDataLength = Desc.Width * Desc.Height * BytesPerPixel;
865   Объявляет — uint8* const DstData = new uint8[DstDataLength];
867   Объявляет — int32 OutBufferRowPitchInPixels, OutBufferHeight;
868   Объявляет — const uint8* SrcData = static_cast<const uint8*>(TextureReadback->Lock(OutBufferRowPitchInPixels, &OutBufferHeight));
869   Вызывает check(SrcData)
870   Вызывает check(static_cast<uint32>(OutBufferRowPitchInPixels) >= Desc.Width && static_cast<uint32>(OutBufferHeight) >= Desc.Height)
872   Если (OutBufferRowPitchInPixels == Desc.Width)
876     Вызывает FMemory::Memcpy(DstData, SrcData, DstDataLength)
878   Иначе
882     Объявляет — uint8* RowDstPtr = DstData;
883     Объявляет — const size_t RowDstLength = Desc.Width * BytesPerPixel;
884     Объявляет — const uint8* RowSrcPtr = SrcData;
885     Объявляет — const size_t RowSrcLength = OutBufferRowPitchInPixels * BytesPerPixel;
887     Цикл — for (uint32 Row = 0; Row < Desc.Height; ++Row)
889       Вызывает FMemory::Memcpy(RowDstPtr, RowSrcPtr, RowDstLength)
891       Обновляет RowDstPtr операцией += с RowDstLength
892       Обновляет RowSrcPtr операцией += с RowSrcLength
896   Вызывает TextureReadback->Unlock()
898   Записывает в RawObj значение std::make_shared<RawBuffer>(DstData, DstDataLength, Desc)
901   Возвращает RawObj
903   Обработчик исключения — catch (const std::exception&)
905     Вызывает check(0)
908 Объявляет — uint8* DstData = new uint8[1];
910 Возвращает std::make_shared<RawBuffer>(DstData, 0, Desc, nullptr)
```

<a id="sym-820850"></a>

## TextureHelper::RawFromRT_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 913 · function

```
void TextureHelper::RawFromRT_Tiled(UTextureRenderTarget2D * RenderTarget,const BufferDescriptor & Desc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & Tiles)
```

AST · строки 913–918

```
915 Вызывает check(IsInRenderingThread())
916 Объявляет — FTextureRHIRef ResourceRHI = ((FTextureRenderTarget2DResource*)RenderTarget->GetResource())->GetTextureRHI();
917 Возвращает RawFromResource_Tiled(ResourceRHI, Desc, TileSizeX, TileSizeY, Tiles)
```

<a id="sym-820851"></a>

## TextureHelper::RawFromTexture_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 920 · function

```
void TextureHelper::RawFromTexture_Tiled(UTexture2D * Texture,const BufferDescriptor & Desc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & Tiles)
```

AST · строки 920–925

```
922 Вызывает check(IsInRenderingThread())
923 Объявляет — FTextureRHIRef ResourceRHI = ((FTexture2DResource*)Texture->GetResource())->GetTexture2DRHI();
924 Возвращает RawFromResource_Tiled(ResourceRHI, Desc, TileSizeX, TileSizeY, Tiles)
```

<a id="sym-820852"></a>

## TextureHelper::RawFromResource_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 927 · function

```
void TextureHelper::RawFromResource_Tiled(FTextureRHIRef ResourceRHI,const BufferDescriptor & Desc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & Tiles)
```

AST · строки 927–947

```
930 Если (Desc.Width < TileSizeX && Desc.Height < TileSizeY)
932   Объявляет — auto raw = RawFromResource(ResourceRHI, Desc);
933   Вызывает Tiles.Resize(1, 1)
934   Записывает в Tiles[0][0] значение raw
935   Завершает вызов без значения
938 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
940 Объявляет — uint32 stride;
941 Объявляет — const uint8* SrcData = (const uint8*)RHICmdList.LockTexture2D(ResourceRHI, 0, RLM_ReadOnly, stride, false);
942 Объявляет — size_t srcDataLength = Desc.Size();
944 Вызывает RawFromMem_Tiled(SrcData, srcDataLength, Desc, TileSizeX, TileSizeY, Tiles)
946 Вызывает RHICmdList.UnlockTexture2D(ResourceRHI, 0, false)
```

<a id="sym-820853"></a>

## TextureHelper::FindOptimalSupportedFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 949 · function

```
BufferFormat TextureHelper::FindOptimalSupportedFormat(BufferFormat SrcFormat)
```

AST · строки 949–954

```
951 Если (SrcFormat == BufferFormat::Short)
952   Возвращает BufferFormat::Float
953 Возвращает SrcFormat
```

<a id="sym-820854"></a>

## DefaultDataConverter

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 960 · function

```
void DefaultDataConverter(uint8 * Dst,size_t DstLength,const BufferDescriptor & DstDesc,const uint8 * Src,size_t SrcLength,const BufferDescriptor & SrcDesc)
```

AST · строки 960–964

```
962 Вызывает check(SrcLength == DstLength)
963 Вызывает FMemory::Memcpy(Dst, Src, SrcLength)
```

<a id="sym-820855"></a>

## ShortToHalf_DataConverter

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 966 · function

```
void ShortToHalf_DataConverter(uint8 * Dst,size_t DstLength,const BufferDescriptor & DstDesc,const uint8 * Src,size_t SrcLength,const BufferDescriptor & SrcDesc)
```

AST · строки 966–984

```
968 Вызывает check(SrcDesc.Format == BufferFormat::Short)
969 Вызывает check(DstDesc.Format == BufferFormat::Half)
971 Объявляет — const size_t DstFormatSize = DstDesc.FormatSize();
972 Объявляет — const size_t SrcFormatSize = SrcDesc.FormatSize();
973 Объявляет — const size_t DstCount = DstLength / DstFormatSize;
974 Объявляет — const size_t SrcCount = SrcLength / SrcFormatSize;
975 Вызывает check(DstCount == SrcCount)
977 Цикл — for (size_t PixelIndex = 0; PixelIndex < DstCount; PixelIndex++)
979   Объявляет — FFloat16* DstPixel = reinterpret_cast<FFloat16*>(Dst + PixelIndex * DstFormatSize);
980   Объявляет — const uint16_t* SrcPixel = reinterpret_cast<const uint16_t*>(Src + PixelIndex * SrcFormatSize);
981   Объявляет — float SrcPixelF = float(*SrcPixel) / 65536.0f;
982   Записывает в *DstPixel значение SrcPixelF
```

<a id="sym-820856"></a>

## ShortToFloat_DataConverter

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 986 · function

```
void ShortToFloat_DataConverter(uint8 * Dst,size_t DstLength,const BufferDescriptor & DstDesc,const uint8 * Src,size_t SrcLength,const BufferDescriptor & SrcDesc)
```

AST · строки 986–1003

```
988 Вызывает check(SrcDesc.Format == BufferFormat::Short)
989 Вызывает check(DstDesc.Format == BufferFormat::Float)
991 Объявляет — const size_t DstFormatSize = DstDesc.FormatSize();
992 Объявляет — const size_t SrcFormatSize = SrcDesc.FormatSize();
993 Объявляет — const size_t DstCount = DstLength / DstFormatSize;
994 Объявляет — const size_t SrcCount = SrcLength / SrcFormatSize;
995 Вызывает check(DstCount == SrcCount)
997 Цикл — for (size_t PixelIndex = 0; PixelIndex < DstCount; PixelIndex++)
999   Объявляет — float* DstPixel = reinterpret_cast<float*>(Dst + PixelIndex * DstFormatSize);
1000   Объявляет — const uint16_t* SrcPixel = reinterpret_cast<const uint16_t*>(Src + PixelIndex * SrcFormatSize);
1001   Записывает в *DstPixel значение float(*SrcPixel) / 65536.0f
```

<a id="sym-820857"></a>

## GetDataConverter

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1005 · function

```
DataConverter GetDataConverter(BufferFormat SrcFormat,BufferFormat DstFormat)
```

AST · строки 1005–1030

```
1007 Вызывает check(static_cast<int32>(SrcFormat) >= 0 && SrcFormat < BufferFormat::Count)
1008 Вызывает check(static_cast<int32>(DstFormat) >= 0 && DstFormat < BufferFormat::Count)
1011 Если (!GDataConverters[0][0])
1013   Цикл — for (int32 fx = 0; fx < static_cast<int32>(BufferFormat::Count); fx++)
1015     Цикл — for (int32 fy = 0; fy < static_cast<int32>(BufferFormat::Count); fy++)
1017       Записывает в GDataConverters[fx][fy] значение std::bind(&DefaultDataConverter, std::placeholders::_1, std::placeholders::_2, std::placeholders::_3, std::placeholders::_4, std::placeholders::_5, std::placeholders::_6)
1022   Записывает в GDataConverters[(int)BufferFormat::Short][(int)BufferFormat::Half] значение std::bind(&ShortToHalf_DataConverter, std::placeholders::_1, std::placeholders::_2, std::placeholders::_3, std::placeholders::_4, std::placeholders::_5, std::placeholders::_6)
1025   Записывает в GDataConverters[(int)BufferFormat::Short][(int)BufferFormat::Float] значение std::bind(&ShortToFloat_DataConverter, std::placeholders::_1, std::placeholders::_2, std::placeholders::_3, std::placeholders::_4, std::placeholders::_5, std::placeholders::_6)
1029 Возвращает GDataConverters[(int)SrcFormat][(int)DstFormat]
```

<a id="sym-820858"></a>

## TextureHelper::RawFromMem_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1032 · function

```
void TextureHelper::RawFromMem_Tiled(const uint8 * SrcData,size_t SrcDataLength,const BufferDescriptor & SrcDesc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & RawTiles)
```

AST · строки 1032–1104

```
1034 Объявляет — int SourceWidth = SrcDesc.Width;
1035 Объявляет — int SourceHeight = SrcDesc.Height;
1037 Объявляет — int TileWidth = TileSizeX;
1038 Объявляет — int TileHeight = TileSizeY;
1040 Объявляет — BufferDescriptor DstTileDesc = SrcDesc;
1041 Записывает в DstTileDesc.Width значение TileSizeX
1042 Записывает в DstTileDesc.Height значение TileSizeY
1043 Записывает в DstTileDesc.Format значение FindOptimalSupportedFormat(SrcDesc.Format)
1045 Объявляет — size_t NumCols = SrcDesc.Width / TileSizeX;
1046 Объявляет — size_t NumRows = SrcDesc.Height / TileSizeY;
1048 Объявляет — T_Tiles<uint8*> Tiles(NumRows, NumCols);
1049 Объявляет — size_t SrcFormatSize = SrcDesc.FormatSize();
1050 Объявляет — size_t SrcTilePitch = TileWidth * SrcFormatSize * SrcDesc.ItemsPerPoint;
1052 Вызывает check(SrcDataLength % SrcDesc.Height == 0)
1053 Объявляет — size_t SrcPitch = SrcDataLength / SrcDesc.Height;
1055 Объявляет — size_t DstFormatSize = DstTileDesc.FormatSize();
1056 Объявляет — size_t DstTilePitch = TileWidth * DstFormatSize * DstTileDesc.ItemsPerPoint;
1057 Объявляет — size_t ActualTileSize = DstTilePitch * TileSizeY;
1058 Объявляет — size_t TileSize = ActualTileSize;
1060 Вызывает RawTiles.Resize(NumRows, NumCols)
1062 Цикл — for (size_t RowIndex = 0; RowIndex < NumRows; RowIndex++)
1064   Цикл — for (size_t ColIndex = 0; ColIndex < NumCols; ColIndex++)
1066     Объявляет — uint8* DstData = new uint8[TileSize];
1067     Вызывает memset(DstData, 0, TileSize)
1069     Записывает в Tiles[RowIndex][ColIndex] значение DstData
1071     Объявляет — BufferDescriptor ThisTileDesc = DstTileDesc;
1072     Записывает в ThisTileDesc.Name значение TextureHelper::CreateTileName(SrcDesc.Name, ColIndex, RowIndex)
1076 Объявляет — auto Converter = GetDataConverter(SrcDesc.Format, DstTileDesc.Format);
1077 Вызывает check(Converter != nullptr)
1079 Вызывает ParallelFor(SourceHeight, [&](int32 Y) { int RowIndex = FMath::Abs(Y / TileHeight); for (int ColIndex = 0; ColIndex < NumCols; ColIndex++) { uint8* Tile = Tiles[RowIndex][ColIndex]; uint8* Dst = Tile + ((Y % TileHeight) * DstTilePitch); const uint8* Src = SrcData + (ColIndex * SrcTilePitch) + (Y * SrcPitch); Converter(Dst, DstTilePitch, DstTileDesc, Src, SrcTilePitch, SrcDesc); } })
1091 Цикл — for (size_t RowId = 0; RowId < NumRows; RowId++)
1093   Цикл — for (size_t ColId = 0; ColId < NumCols; ColId++)
1095     Объявляет — BufferDescriptor ThisTileDesc = DstTileDesc;
1096     Записывает в ThisTileDesc.Name значение TextureHelper::CreateTileName(SrcDesc.Name, RowId, ColId)
1099     Объявляет — HashType TileHashValue = DataUtil::Hash(Tiles[RowId][ColId], TileSize);
1100     Объявляет — CHashPtr TileHash = std::make_shared<CHash>(TileHashValue, true);
1101     Записывает в RawTiles[RowId][ColId] значение std::make_shared<RawBuffer>(Tiles[RowId][ColId], ActualTileSize, ThisTileDesc, TileHash)
```

<a id="sym-820859"></a>

## TextureHelper::RawFromMem_Tiled::__anon119ffa170602

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1080 · function

```
TextureHelper::RawFromMem_Tiled::__anon119ffa170602(int32 Y)
```

Лямбда AST · строки 1080–1089

```
1079 Захват лямбды — [&]
1081 Объявляет — int RowIndex = FMath::Abs(Y / TileHeight);
1082 Цикл — for (int ColIndex = 0; ColIndex < NumCols; ColIndex++)
1084   Объявляет — uint8* Tile = Tiles[RowIndex][ColIndex];
1085   Объявляет — uint8* Dst = Tile + ((Y % TileHeight) * DstTilePitch);
1086   Объявляет — const uint8* Src = SrcData + (ColIndex * SrcTilePitch) + (Y * SrcPitch);
1087   Вызывает Converter(Dst, DstTilePitch, DstTileDesc, Src, SrcTilePitch, SrcDesc)
```

<a id="sym-820860"></a>

## TextureHelper::CombineRaw_Tiles

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1106 · function

```
RawBufferPtr TextureHelper::CombineRaw_Tiles(const RawBufferPtrTiles & Tiles,CHashPtr HashValue,bool bIsTransient)
```

AST · строки 1106–1196

```
1108 Объявляет — uint8* Data = nullptr;
1109 Объявляет — size_t DataLength = 0;
1111 Защищённый блок — try
1113   Вызывает check(Tiles.Rows() && Tiles.Cols())
1115   Объявляет — size_t NumRows = Tiles.Rows();
1116   Объявляет — size_t NumCols = Tiles.Cols();
1118   Объявляет — RawBufferPtr Tile0 = Tiles[0][0];
1119   Объявляет — BufferDescriptor TileDesc = Tile0->GetDescriptor();
1120   Объявляет — BufferDescriptor Desc = Tile0->GetDescriptor();
1122   Записывает в Desc.Width значение NumRows * TileDesc.Width
1123   Записывает в Desc.Height значение NumCols * TileDesc.Height
1124   Записывает в Desc.bIsTransient значение bIsTransient
1126   Объявляет — size_t TotalTiles = NumRows * NumCols;
1129   Цикл — for (size_t RowIndex = 0; RowIndex < NumRows; RowIndex++)
1131     Цикл — for (size_t ColIndex = 0; ColIndex < NumCols; ColIndex++)
1133       Объявляет — RawBufferPtr Tile = Tiles[RowIndex][ColIndex];
1136       Вызывает check(Tile->Width() == TileDesc.Width)
1137       Вызывает check(Tile->Height() == TileDesc.Height)
1144   Объявляет — size_t TilePitch = TileDesc.Pitch();
1145   Объявляет — size_t DstPitch = Desc.Pitch();
1147   Записывает в Data значение new uint8 [DstPitch * Desc.Height]
1148   Объявляет — T_Tiles<CHashPtr> TileHashes(0, 0);
1150   Если (HashValue == nullptr || HashValue->IsNull())
1151     Вызывает TileHashes.Resize(NumRows, NumCols)
1153   Вызывает ParallelFor(TotalTiles, [&](int32 TileIndex) { int32 RowIndex = (int32)(TileIndex / NumRows); int32 ColIndex = TileIndex - (RowIndex * NumRows); RawBufferPtr Tile = Tiles[RowIndex][ColIndex]; const uint8* SrcBase = Tile->GetData(); int32 DstOffset = ColIndex * DstPitch * Tile->Height() + RowIndex * TilePitch; uint8* DstBase = Data + DstOffset; //UE_LOGF(LogData, Log, "Combining slice: [%d, %d] - [Tile Base: 0x%x] => %d ", xi, yi, srcBase, dstOffset); for (size_t TileRow = 0; TileRow < Tile->Height(); TileRow++) memcpy(DstBase + (TileRow * DstPitch), SrcBase + (TileRow * TilePitch), TilePitch); if (HashValue == nullptr || HashValue->IsNull()) { CHashPtr TileHash = Tile->Hash(); TileHashes[RowIndex][ColIndex] = TileHash; } })
1174   Если (HashValue == nullptr || HashValue->IsNull())
1175     Записывает в HashValue значение CHash::ConstructFromSources(TileHashes.Tiles())
1177   Записывает в DataLength значение Desc.Size()
1179   Возвращает std::make_shared<RawBuffer>(Data, DataLength, Desc, HashValue)
1181   Обработчик исключения — catch (const std::exception& Ex)
1183     Операция — delete[] Data
1184     Записывает в Data значение nullptr
1186     Выбрасывает исключение — throw Ex;
1188   Обработчик исключения — catch (...)
1191     Операция — delete[] Data
1192     Записывает в Data значение nullptr
1195 Возвращает nullptr
```

<a id="sym-820861"></a>

## TextureHelper::CombineRaw_Tiles::__anon119ffa170702

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1154 · function

```
TextureHelper::CombineRaw_Tiles::__anon119ffa170702(int32 TileIndex)
```

Лямбда AST · строки 1154–1172

```
1153 Захват лямбды — [&]
1155 Объявляет — int32 RowIndex = (int32)(TileIndex / NumRows);
1156 Объявляет — int32 ColIndex = TileIndex - (RowIndex * NumRows);
1157 Объявляет — RawBufferPtr Tile = Tiles[RowIndex][ColIndex];
1158 Объявляет — const uint8* SrcBase = Tile->GetData();
1159 Объявляет — int32 DstOffset = ColIndex * DstPitch * Tile->Height() + RowIndex * TilePitch;
1160 Объявляет — uint8* DstBase = Data + DstOffset;
1164 Цикл — for (size_t TileRow = 0; TileRow < Tile->Height(); TileRow++)
1165   Вызывает memcpy(DstBase + (TileRow * DstPitch), SrcBase + (TileRow * TilePitch), TilePitch)
1167 Если (HashValue == nullptr || HashValue->IsNull())
1169   Объявляет — CHashPtr TileHash = Tile->Hash();
1170   Записывает в TileHashes[RowIndex][ColIndex] значение TileHash
```

<a id="sym-820862"></a>

## sRGBToLinear

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1198 · function

```
void sRGBToLinear(uint8 * Value,float BitDepth)
```

AST · строки 1198–1213

```
1200 Объявляет — bool IsHalf = BitDepth == 16;
1201 Если (IsHalf)
1203   Объявляет — uint16_t* HalfVal = (uint16_t*)Value;
1204   Объявляет — uint16_t LinearVal = std::pow(((*HalfVal + 0.055) / 1.055), 2.4);
1205   Записывает в *Value значение LinearVal
1207 Иначе
1209   Объявляет — float* ValFloat = (float*)Value;
1210   Объявляет — float LinearVal = std::pow(((*ValFloat + 0.055) /1.055), 2.4);
1211   Записывает в *ValFloat значение LinearVal
```

<a id="sym-820863"></a>

## TextureHelper::GetPixelValueFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1215 · function

```
FLinearColor TextureHelper::GetPixelValueFromRaw(RawBufferPtr RawObj,int32 Width,int32 Height,int32 X,int32 Y)
```

AST · строки 1215–1224

```
1217 Вызывает check(RawObj)
1218 Объявляет — const uint8* Data = RawObj->GetData();
1219 Вызывает check(Data)
1221 Объявляет — auto PixelIndex = X + (Y * Width);
1223 Возвращает RawObj->GetAsLinearColor(PixelIndex)
```

<a id="sym-820864"></a>

## TextureHelper::ExportRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1226 · function

```
AsyncBool TextureHelper::ExportRaw(RawBufferPtr RawObj,const FString & CompletePath)
```

AST · строки 1226–1441

```
1228 Возвращает cti::make_continuable<bool>([RawObj, CompletePath](auto Promise) mutable { check((!TextureGraphEngine::IsDestroying())); FText PathError; FPaths::ValidatePath(CompletePath, &PathError); if (CompletePath.IsEmpty()) { UE_LOGF(LogTexture, Warning, "Provide path is empty!"); Promise.set_value(false); } else if (!PathError.IsEmpty()) { UE_LOGF(LogTexture, Warning, "Invalid file path provided: %ls", *(PathError.ToString())); Promise.set_value(false); } bool bSuccess = false; if (RawObj->IsPadded()) { const EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint); const int32 NumBlocksX = RawObj->Width() / GPixelFormats[PixelFormat].BlockSizeX; const int32 NumBlocksY = RawObj->Height() / GPixelFormats[PixelFormat].BlockSizeY; const uint32 DestStride = NumBlocksX * GPixelFormats[PixelFormat].BlockBytes; const int64 DestSize = DestStride * NumBlocksY; uint8* DstData = new uint8 [DestSize]; RawObj->CopyUnpaddedBytes(DstData); // overwrite the RawBufferPtr to now use the newly created one without padding RawObj = std::make_shared<RawBuffer>(DstData, DestSize, RawObj->GetDescriptor()); } const uint8* RawDataPtr = RawObj->GetData(); if (RawDataPtr == nullptr) Promise.set_value(false); EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint); EImageFormat ImageFormat = EImageFormat::EXR; if (PixelFormat == PF_B8G8R8A8 || PixelFormat == PF_R8G8B8A8 || PixelFormat == PF_G8 || PixelFormat == PF_R8) ImageFormat = EImageFormat::PNG; bool bIsPng = ImageFormat == EImageFormat::PNG; FString OutputPath = CompletePath; if (FPaths::GetExtension(OutputPath).IsEmpty()) OutputPath += bIsPng ? ".png" : ".exr"; FArchive* FileArchive = IFileManager::Get().CreateFileWriter(*OutputPath); if (FileArchive) { IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper")); ERGBFormat RGBFormat = ERGBFormat::BGRA; bool FlipGreenAndRed = false; bool ConvertToRGBA = false; bool ExtractOneComponentToGrayF = false; int32 ComponentSentToGrey = 0; int32 BitDepth = TextureHelper::GetBppFromPixelFormat(PixelFormat) / RawObj->GetDescriptor().ItemsPerPoint; // in the case we recognize metadata in the descriptor, enforce the export format if (RawObj->GetDescriptor().HasMetadata(RawBufferMetadataDefs::G_LAYER_MASK)) { RGBFormat = ERGBFormat::GrayF; ExtractOneComponentToGrayF = true; ComponentSentToGrey = 1; // export Green component } // Else export the raw buffer matching the export file and format as close as possible to the pixel format else { if (PixelFormat == PF_B8G8R8A8) { const uint8 ClearColor = RawObj->GetDescriptor().DefaultValue.ToFColor(false).A; size_t Count = RawObj->GetLength() / 4; ParallelFor(Count, [&](size_t pixel) { uint8* PA = const_cast<uint8*>(RawDataPtr) + (pixel * 4) + 3; *PA = ClearColor; }); } else if (RawObj->GetDescriptor().ItemsPerPoint == 1) { FlipGreenAndRed = true; if (PixelFormat == PF_R32_FLOAT) RGBFormat = ERGBFormat::GrayF; else RGBFormat = ERGBFormat::Gray; } else if (RawObj->GetDescriptor().ItemsPerPoint == 2) { ConvertToRGBA = true; RGBFormat = ERGBFormat::RGBAF; } else { RGBFormat = ERGBFormat::RGBAF; } } // If texels are sRGB and we are supposed to save in exr format then convert to linear color space if (RawObj->GetDescriptor().bIsSRGB && ImageFormat == EImageFormat::EXR) { // Adjustment for linear images ParallelFor(RawObj->Width() * RawObj->Height(), [&](int32 pixel) { int32 ItemsPerPoint = RawObj->GetDescriptor().ItemsPerPoint; uint8* Location = const_cast<uint8*>(RawDataPtr) + pixel * (BitDepth / 8) * ItemsPerPoint; uint8* Red = Location; sRGBToLinear(Red, BitDepth); if (ItemsPerPoint >= 2) { uint8* Green = Location + (1 * BitDepth / 8); sRGBToLinear(Green, BitDepth); } if (ItemsPerPoint >= 3) { uint8* Blue = Location + (2 * BitDepth / 8); sRGBToLinear(Blue, BitDepth); } }); } if (ExtractOneComponentToGrayF) { int32 ItemsPerPoint = RawObj->GetDescriptor().ItemsPerPoint; int32 ByteDepth = BitDepth / 8; uint64 NumPixels = (RawObj->GetLength() / (ItemsPerPoint * ByteDepth)); const float* SrcData = (float*)RawDataPtr; int32 DestPixelByteSize = ByteDepth; float* Greys = new float[NumPixels]; //for 4 components float AlphaValue = 1.0; ParallelFor(NumPixels, [&](size_t PixelNum) { const float* SrcLocation = SrcData + PixelNum * (ItemsPerPoint); float srcV = SrcLocation[ComponentSentToGrey]; Greys[PixelNum] = srcV; }); RawDataPtr = (uint8*) Greys; RawObj = std::make_shared<RawBuffer>(RawDataPtr, NumPixels * ByteDepth, BufferDescriptor{ RawObj->Width(), RawObj->Height(), 1 }, nullptr, false); } if (ConvertToRGBA) { int32 ItemsPerPoint = RawObj->GetDescriptor().ItemsPerPoint; static constexpr int32 FullColorPoint = 4; uint64 DataSize = (RawObj->GetLength() / ItemsPerPoint) * FullColorPoint; //RGBA uint8* NewRaw = new uint8[DataSize]; static constexpr float Zero = 0; static constexpr float One = 1; ParallelFor(RawObj->Width() * RawObj->Height(), [&](int32 Pixel) { uint8* SrcLocation = const_cast<uint8*>(RawDataPtr) + Pixel * (BitDepth / 8) * ItemsPerPoint; uint8* SrcRed = SrcLocation; uint8* DstRed = NewRaw + Pixel * (BitDepth / 8) * FullColorPoint; FMemory::Memcpy(DstRed, SrcRed, BitDepth / 8); uint8* SrcGreen = nullptr; uint8* SrcBlue = nullptr; uint8* SrcAlpha = nullptr; uint8* DstGreen = DstRed + (1 * BitDepth / 8); uint8* DstBlue = DstRed + (2 * BitDepth / 8); uint8* DstAlpha = DstRed + (3 * BitDepth / 8); SrcGreen = SrcLocation + (1 * BitDepth / 8); FMemory::Memcpy(DstGreen, SrcGreen, BitDepth / 8); FMemory::Memcpy(DstBlue, &Zero, BitDepth / 8); FMemory::Memcpy(DstAlpha, &One, BitDepth / 8); }); RawObj = std::make_shared<RawBuffer>(NewRaw, DataSize, BufferDescriptor{RawObj->Width(), RawObj->Height(), 4}, nullptr, false ); RawDataPtr = NewRaw; } TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat); ImageWrapper->SetRaw(RawDataPtr, RawObj->GetLength(), RawObj->Width(), RawObj->Height(), RGBFormat, BitDepth); const TArray64<uint8>& CompressedData = ImageWrapper->GetCompressed(); if (FlipGreenAndRed) { *((char*)CompressedData.GetData() + 28) = 'R'; } FileArchive->Serialize((void*)CompressedData.GetData(), CompressedData.GetAllocatedSize()); bSuccess = true; delete FileArchive; FileArchive = nullptr; } check((!TextureGraphEngine::IsDestroying())); Promise.set_value(bSuccess); })
```

<a id="sym-820865"></a>

## TextureHelper::ExportRaw::__anon119ffa170802

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1229 · function

```
TextureHelper::ExportRaw::__anon119ffa170802(auto Promise)
```

Лямбда AST · строки 1229–1440

```
1228 Захват лямбды — [RawObj, CompletePath]
1230 Вызывает check((!TextureGraphEngine::IsDestroying()))
1232 Объявляет — FText PathError;
1233 Вызывает FPaths::ValidatePath(CompletePath, &PathError)
1235 Если (CompletePath.IsEmpty())
1237   Вызывает UE_LOGF(LogTexture, Warning, "Provide path is empty!")
1238   Вызывает Promise.set_value(false)
1240 Иначе
1240   Если (!PathError.IsEmpty())
1242     Вызывает UE_LOGF(LogTexture, Warning, "Invalid file path provided: %ls", *(PathError.ToString()))
1243     Вызывает Promise.set_value(false)
1246 Объявляет — bool bSuccess = false;
1249 Если (RawObj->IsPadded())
1251   Объявляет — const EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint);
1252   Объявляет — const int32 NumBlocksX = RawObj->Width() / GPixelFormats[PixelFormat].BlockSizeX;
1253   Объявляет — const int32 NumBlocksY = RawObj->Height() / GPixelFormats[PixelFormat].BlockSizeY;
1254   Объявляет — const uint32 DestStride = NumBlocksX * GPixelFormats[PixelFormat].BlockBytes;
1255   Объявляет — const int64 DestSize = DestStride * NumBlocksY;
1257   Объявляет — uint8* DstData = new uint8 [DestSize];
1258   Вызывает RawObj->CopyUnpaddedBytes(DstData)
1261   Записывает в RawObj значение std::make_shared<RawBuffer>(DstData, DestSize, RawObj->GetDescriptor())
1264 Объявляет — const uint8* RawDataPtr = RawObj->GetData();
1265 Если (RawDataPtr == nullptr)
1266   Вызывает Promise.set_value(false)
1268 Объявляет — EPixelFormat PixelFormat = BufferDescriptor::BufferPixelFormat(RawObj->GetDescriptor().Format, RawObj->GetDescriptor().ItemsPerPoint);
1269 Объявляет — EImageFormat ImageFormat = EImageFormat::EXR;
1271 Если (PixelFormat == PF_B8G8R8A8 || PixelFormat == PF_R8G8B8A8 || PixelFormat == PF_G8 || PixelFormat == PF_R8)
1272   Записывает в ImageFormat значение EImageFormat::PNG
1274 Объявляет — bool bIsPng = ImageFormat == EImageFormat::PNG;
1276 Объявляет — FString OutputPath = CompletePath;
1277 Если (FPaths::GetExtension(OutputPath).IsEmpty())
1278   Обновляет OutputPath операцией += с bIsPng ? ".png" : ".exr"
1280 Объявляет — FArchive* FileArchive = IFileManager::Get().CreateFileWriter(*OutputPath);
1282 Если (FileArchive)
1284   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
1286   Объявляет — ERGBFormat RGBFormat = ERGBFormat::BGRA;
1287   Объявляет — bool FlipGreenAndRed = false;
1288   Объявляет — bool ConvertToRGBA = false;
1289   Объявляет — bool ExtractOneComponentToGrayF = false;
1290   Объявляет — int32 ComponentSentToGrey = 0;
1291   Объявляет — int32 BitDepth = TextureHelper::GetBppFromPixelFormat(PixelFormat) / RawObj->GetDescriptor().ItemsPerPoint;
1294   Если (RawObj->GetDescriptor().HasMetadata(RawBufferMetadataDefs::G_LAYER_MASK))
1296     Записывает в RGBFormat значение ERGBFormat::GrayF
1297     Записывает в ExtractOneComponentToGrayF значение true
1298     Записывает в ComponentSentToGrey значение 1
1301   Иначе
1304     Если (PixelFormat == PF_B8G8R8A8)
1306       Объявляет — const uint8 ClearColor = RawObj->GetDescriptor().DefaultValue.ToFColor(false).A;
1307       Объявляет — size_t Count = RawObj->GetLength() / 4;
1308       Вызывает ParallelFor(Count, [&](size_t pixel) { uint8* PA = const_cast<uint8*>(RawDataPtr) + (pixel * 4) + 3; *PA = ClearColor; })
1314     Иначе
1314       Если (RawObj->GetDescriptor().ItemsPerPoint == 1)
1316         Записывает в FlipGreenAndRed значение true
1318         Если (PixelFormat == PF_R32_FLOAT)
1319           Записывает в RGBFormat значение ERGBFormat::GrayF
1320         Иначе
1321           Записывает в RGBFormat значение ERGBFormat::Gray
1323       Иначе
1323         Если (RawObj->GetDescriptor().ItemsPerPoint == 2)
1325           Записывает в ConvertToRGBA значение true
1326           Записывает в RGBFormat значение ERGBFormat::RGBAF
1328         Иначе
1330           Записывает в RGBFormat значение ERGBFormat::RGBAF
1336   Если (RawObj->GetDescriptor().bIsSRGB && ImageFormat == EImageFormat::EXR)
1339     Вызывает ParallelFor(RawObj->Width() * RawObj->Height(), [&](int32 pixel) { int32 ItemsPerPoint = RawObj->GetDescriptor().ItemsPerPoint; uint8* Location = const_cast<uint8*>(RawDataPtr) + pixel * (BitDepth / 8) * ItemsPerPoint; uint8* Red = Location; sRGBToLinear(Red, BitDepth); if (ItemsPerPoint >= 2) { uint8* Green = Location + (1 * BitDepth / 8); sRGBToLinear(Green, BitDepth); } if (ItemsPerPoint >= 3) { uint8* Blue = Location + (2 * BitDepth / 8); sRGBToLinear(Blue, BitDepth); } })
1361   Если (ExtractOneComponentToGrayF)
1363     Объявляет — int32 ItemsPerPoint = RawObj->GetDescriptor().ItemsPerPoint;
1364     Объявляет — int32 ByteDepth = BitDepth / 8;
1365     Объявляет — uint64 NumPixels = (RawObj->GetLength() / (ItemsPerPoint * ByteDepth));
1366     Объявляет — const float* SrcData = (float*)RawDataPtr;
1368     Объявляет — int32 DestPixelByteSize = ByteDepth;
1369     Объявляет — float* Greys = new float[NumPixels];
1370     Объявляет — float AlphaValue = 1.0;
1372     Вызывает ParallelFor(NumPixels, [&](size_t PixelNum) { const float* SrcLocation = SrcData + PixelNum * (ItemsPerPoint); float srcV = SrcLocation[ComponentSentToGrey]; Greys[PixelNum] = srcV; })
1379     Записывает в RawDataPtr значение (uint8*) Greys
1380     Записывает в RawObj значение std::make_shared<RawBuffer>(RawDataPtr, NumPixels * ByteDepth, BufferDescriptor{ RawObj->Width(), RawObj->Height(), 1 }, nullptr, false)
1383   Если (ConvertToRGBA)
1385     Объявляет — int32 ItemsPerPoint = RawObj->GetDescriptor().ItemsPerPoint;
1386     Объявляет — static constexpr int32 FullColorPoint = 4;
1387     Объявляет — uint64 DataSize = (RawObj->GetLength() / ItemsPerPoint) * FullColorPoint;
1388     Объявляет — uint8* NewRaw = new uint8[DataSize];
1389     Объявляет — static constexpr float Zero = 0;
1390     Объявляет — static constexpr float One = 1;
1392     Вызывает ParallelFor(RawObj->Width() * RawObj->Height(), [&](int32 Pixel) { uint8* SrcLocation = const_cast<uint8*>(RawDataPtr) + Pixel * (BitDepth / 8) * ItemsPerPoint; uint8* SrcRed = SrcLocation; uint8* DstRed = NewRaw + Pixel * (BitDepth / 8) * FullColorPoint; FMemory::Memcpy(DstRed, SrcRed, BitDepth / 8); uint8* SrcGreen = nullptr; uint8* SrcBlue = nullptr; uint8* SrcAlpha = nullptr; uint8* DstGreen = DstRed + (1 * BitDepth / 8); uint8* DstBlue = DstRed + (2 * BitDepth / 8); uint8* DstAlpha = DstRed + (3 * BitDepth / 8); SrcGreen = SrcLocation + (1 * BitDepth / 8); FMemory::Memcpy(DstGreen, SrcGreen, BitDepth / 8); FMemory::Memcpy(DstBlue, &Zero, BitDepth / 8); FMemory::Memcpy(DstAlpha, &One, BitDepth / 8); })
1415     Записывает в RawObj значение std::make_shared<RawBuffer>(NewRaw, DataSize, BufferDescriptor{RawObj->Width(), RawObj->Height(), 4}, nullptr, false )
1416     Записывает в RawDataPtr значение NewRaw
1419   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
1421   Вызывает ImageWrapper->SetRaw(RawDataPtr, RawObj->GetLength(), RawObj->Width(), RawObj->Height(), RGBFormat, BitDepth)
1423   Объявляет — const TArray64<uint8>& CompressedData = ImageWrapper->GetCompressed();
1425   Если (FlipGreenAndRed)
1427     Записывает в *((char*)CompressedData.GetData() + 28) значение 'R'
1430   Вызывает FileArchive->Serialize((void*)CompressedData.GetData(), CompressedData.GetAllocatedSize())
1432   Записывает в bSuccess значение true
1433   Операция — delete FileArchive
1434   Записывает в FileArchive значение nullptr
1437 Вызывает check((!TextureGraphEngine::IsDestroying()))
1439 Вызывает Promise.set_value(bSuccess)
```

<a id="sym-820866"></a>

## TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170902

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1309 · function

```
TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170902(size_t pixel)
```

Лямбда AST · строки 1309–1312

```
1308 Захват лямбды — [&]
1310 Объявляет — uint8* PA = const_cast<uint8*>(RawDataPtr) + (pixel * 4) + 3;
1311 Записывает в *PA значение ClearColor
```

<a id="sym-820867"></a>

## TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170a02

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1340 · function

```
TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170a02(int32 pixel)
```

Лямбда AST · строки 1340–1358

```
1339 Захват лямбды — [&]
1341 Объявляет — int32 ItemsPerPoint = RawObj->GetDescriptor().ItemsPerPoint;
1342 Объявляет — uint8* Location = const_cast<uint8*>(RawDataPtr) + pixel * (BitDepth / 8) * ItemsPerPoint;
1343 Объявляет — uint8* Red = Location;
1345 Вызывает sRGBToLinear(Red, BitDepth)
1347 Если (ItemsPerPoint >= 2)
1349   Объявляет — uint8* Green = Location + (1 * BitDepth / 8);
1350   Вызывает sRGBToLinear(Green, BitDepth)
1353 Если (ItemsPerPoint >= 3)
1355   Объявляет — uint8* Blue = Location + (2 * BitDepth / 8);
1356   Вызывает sRGBToLinear(Blue, BitDepth)
```

<a id="sym-820868"></a>

## TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170b02

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1373 · function

```
TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170b02(size_t PixelNum)
```

Лямбда AST · строки 1373–1377

```
1372 Захват лямбды — [&]
1374 Объявляет — const float* SrcLocation = SrcData + PixelNum * (ItemsPerPoint);
1375 Объявляет — float srcV = SrcLocation[ComponentSentToGrey];
1376 Записывает в Greys[PixelNum] значение srcV
```

<a id="sym-820869"></a>

## TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170c02

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1393 · function

```
TextureHelper::ExportRaw::__anon119ffa170802::__anon119ffa170c02(int32 Pixel)
```

Лямбда AST · строки 1393–1413

```
1392 Захват лямбды — [&]
1394 Объявляет — uint8* SrcLocation = const_cast<uint8*>(RawDataPtr) + Pixel * (BitDepth / 8) * ItemsPerPoint;
1395 Объявляет — uint8* SrcRed = SrcLocation;
1397 Объявляет — uint8* DstRed = NewRaw + Pixel * (BitDepth / 8) * FullColorPoint;
1398 Вызывает FMemory::Memcpy(DstRed, SrcRed, BitDepth / 8)
1400 Объявляет — uint8* SrcGreen = nullptr;
1401 Объявляет — uint8* SrcBlue = nullptr;
1402 Объявляет — uint8* SrcAlpha = nullptr;
1403 Объявляет — uint8* DstGreen = DstRed + (1 * BitDepth / 8);
1404 Объявляет — uint8* DstBlue = DstRed + (2 * BitDepth / 8);
1405 Объявляет — uint8* DstAlpha = DstRed + (3 * BitDepth / 8);
1407 Записывает в SrcGreen значение SrcLocation + (1 * BitDepth / 8)
1408 Вызывает FMemory::Memcpy(DstGreen, SrcGreen, BitDepth / 8)
1410 Вызывает FMemory::Memcpy(DstBlue, &Zero, BitDepth / 8)
1412 Вызывает FMemory::Memcpy(DstAlpha, &One, BitDepth / 8)
```

<a id="sym-820870"></a>

## TextureHelper::CanSupportTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1443 · function

```
bool TextureHelper::CanSupportTexture(UTexture * Tex)
```

AST · строки 1443–1459

```
1445 Объявляет — bool CanSupport = false;
1446 Если (Tex != nullptr)
1448   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Tex);
1449   Объявляет — UTextureLightProfile* LightProfileTexture = Cast<UTextureLightProfile>(Tex);
1450   Объявляет — UCurveLinearColorAtlas* CurveAtlas = Cast<UCurveLinearColorAtlas>(Tex);
1452   Если (Texture2D != nullptr && !LightProfileTexture && !CurveAtlas/*&& !Texture2D->VirtualTextureStreaming*/)
1454     Записывает в CanSupport значение true
1458 Возвращает CanSupport
```

<a id="sym-820871"></a>

## TextureHelper::CanSplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1461 · function

```
bool TextureHelper::CanSplitToTiles(int Width,int Height,int TilesX,int TilesY)
```

AST · строки 1461–1475

```
1463 Объявляет — bool bSplitToTiles = true;
1465 Объявляет — bool bSingleTile = (TilesX == 1 && TilesY == 1);
1467 Объявляет — bool bSizeNotBigEnough = (Width <= TilesX || Height <= TilesY);
1469 Если (bSingleTile || bSizeNotBigEnough)
1471   Записывает в bSplitToTiles значение false
1474 Возвращает bSplitToTiles
```

<a id="sym-820872"></a>

## TextureHelper::GetPixelFormatFromTextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1477 · function

```
bool TextureHelper::GetPixelFormatFromTextureSourceFormat(ETextureSourceFormat SourceFormat,EPixelFormat & OutPixelFormat,uint32 & OutNumChannels)
```

AST · строки 1477–1509

```
1479 Выбор ветви — switch (SourceFormat)
1482   Ветка ETextureSourceFormat::TSF_RGBA16F
1483     Записывает в OutPixelFormat значение PF_FloatRGBA
1484     Записывает в OutNumChannels значение 4
1485     Выходит из ближайшего цикла или switch — break;
1487   Ветка ETextureSourceFormat::TSF_RGBA32F
1488   Ветка ETextureSourceFormat::TSF_RGBA16
1489   Ветка ETextureSourceFormat::TSF_BGRA8
1490   Ветка ETextureSourceFormat::TSF_BGRE8
1491   Ветка ETextureSourceFormat::TSF_R32F
1492   Ветка ETextureSourceFormat::TSF_R16F
1493   Ветка ETextureSourceFormat::TSF_G16
1494   Ветка ETextureSourceFormat::TSF_G8
1499     Записывает в OutPixelFormat значение GTextureSourceFormats[SourceFormat].PixelFormat
1500     Записывает в OutNumChannels значение GTextureSourceFormats[SourceFormat].NumComponents
1501     Выходит из ближайшего цикла или switch — break;
1503   Ветка ETextureSourceFormat::TSF_Invalid
1504   Ветка default
1505     Возвращает false
1508 Возвращает true
```

<a id="sym-820873"></a>

## TextureHelper::GetTextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.cpp, строка 1511 · function

```
ETextureSourceFormat TextureHelper::GetTextureSourceFormat(BufferFormat Format,uint32 ItemsPerPoint)
```

AST · строки 1511–1543

```
1513 Объявляет — ETextureSourceFormat SourceFormat = ETextureSourceFormat::TSF_Invalid;
1515 Если (ItemsPerPoint == 1)
1517   Выбор ветви — switch (Format)
1519     Ветка BufferFormat::Byte
1520       Возвращает ETextureSourceFormat::TSF_G8
1521     Ветка BufferFormat::Float
1522       Возвращает ETextureSourceFormat::TSF_R32F
1523     Ветка BufferFormat::Half
1524       Возвращает ETextureSourceFormat::TSF_R16F
1527 Иначе
1527   Если (ItemsPerPoint == 4)
1529     Выбор ветви — switch (Format)
1531       Ветка BufferFormat::Byte
1532         Возвращает ETextureSourceFormat::TSF_BGRA8
1533       Ветка BufferFormat::Float
1534         Возвращает ETextureSourceFormat::TSF_RGBA32F
1535       Ветка BufferFormat::Half
1536         Возвращает ETextureSourceFormat::TSF_RGBA16F
1537       Ветка BufferFormat::Short
1538         Возвращает ETextureSourceFormat::TSF_RGBA16
1542 Возвращает SourceFormat
```

<a id="sym-820874"></a>

## TextureHelper::InitSolidTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 43 · prototype

```
UE_API cti::continuable<bool> TextureHelper::InitSolidTexture(TiledBlobPtr * BlobObj,FLinearColor Color,FString Name,struct TexDescriptor Desc)
```

[Разбор связанной реализации](symbols-0821.md#sym-820817)

<a id="sym-820875"></a>

## TextureHelper::InitStockTextures

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 44 · prototype

```
UE_API void TextureHelper::InitStockTextures()
```

[Разбор связанной реализации](symbols-0821.md#sym-820822)

<a id="sym-820876"></a>

## TextureHelper::FreeStockTextures

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 45 · prototype

```
UE_API void TextureHelper::FreeStockTextures()
```

[Разбор связанной реализации](symbols-0821.md#sym-820823)

<a id="sym-820877"></a>

## TextureHelper::GetTransparent

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 47 · function

```
TiledBlobPtr TextureHelper::GetTransparent()
```

AST · строки 47–47

```
47 Вызывает check(GTransparent)
47 Возвращает GTransparent
```

<a id="sym-820878"></a>

## TextureHelper::GetBlack

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 48 · function

```
TiledBlobPtr TextureHelper::GetBlack()
```

AST · строки 48–48

```
48 Вызывает check(GBlack)
48 Возвращает GBlack
```

<a id="sym-820879"></a>

## TextureHelper::GetWhite

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 49 · function

```
TiledBlobPtr TextureHelper::GetWhite()
```

AST · строки 49–49

```
49 Вызывает check(GWhite)
49 Возвращает GWhite
```

<a id="sym-820880"></a>

## TextureHelper::GetGray

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 50 · function

```
TiledBlobPtr TextureHelper::GetGray()
```

AST · строки 50–50

```
50 Вызывает check(GGray)
50 Возвращает GGray
```

<a id="sym-820881"></a>

## TextureHelper::GetRed

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 51 · function

```
TiledBlobPtr TextureHelper::GetRed()
```

AST · строки 51–51

```
51 Вызывает check(GRed)
51 Возвращает GRed
```

<a id="sym-820882"></a>

## TextureHelper::GetGreen

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 52 · function

```
TiledBlobPtr TextureHelper::GetGreen()
```

AST · строки 52–52

```
52 Вызывает check(GGreen)
52 Возвращает GGreen
```

<a id="sym-820883"></a>

## TextureHelper::GetBlue

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 53 · function

```
TiledBlobPtr TextureHelper::GetBlue()
```

AST · строки 53–53

```
53 Вызывает check(GBlue)
53 Возвращает GBlue
```

<a id="sym-820884"></a>

## TextureHelper::GetYellow

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 54 · function

```
TiledBlobPtr TextureHelper::GetYellow()
```

AST · строки 54–54

```
54 Вызывает check(GYellow)
54 Возвращает GYellow
```

<a id="sym-820885"></a>

## TextureHelper::GetMagenta

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 55 · function

```
TiledBlobPtr TextureHelper::GetMagenta()
```

AST · строки 55–55

```
55 Вызывает check(GMagenta)
55 Возвращает GMagenta
```

<a id="sym-820886"></a>

## TextureHelper::GetErrorBlob

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 56 · function

```
TiledBlobPtr TextureHelper::GetErrorBlob()
```

Возвращает результат GetMagenta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает GetMagenta()
```

<a id="sym-820887"></a>

## TextureHelper::GetDefaultNormal

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 57 · function

```
TiledBlobPtr TextureHelper::GetDefaultNormal()
```

AST · строки 57–57

```
57 Вызывает check(GDefaultNormal)
57 Возвращает GDefaultNormal
```

<a id="sym-820888"></a>

## TextureHelper::GetWhiteMask

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 58 · function

```
TiledBlobPtr TextureHelper::GetWhiteMask()
```

AST · строки 58–58

```
58 Вызывает check(GWhiteMask)
58 Возвращает GWhiteMask
```

<a id="sym-820889"></a>

## TextureHelper::GetBlackMask

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 59 · function

```
TiledBlobPtr TextureHelper::GetBlackMask()
```

AST · строки 59–59

```
59 Вызывает check(GBlackMask)
59 Возвращает GBlackMask
```

<a id="sym-820890"></a>

## TextureHelper::GetChannelsFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 62 · prototype

```
UE_API uint32 TextureHelper::GetChannelsFromPixelFormat(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820824)

<a id="sym-820891"></a>

## TextureHelper::GetBppFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 63 · prototype

```
UE_API uint32 TextureHelper::GetBppFromPixelFormat(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820825)

<a id="sym-820892"></a>

## TextureHelper::GetRenderTargetFormatFromPixelFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 64 · prototype

```
UE_API ETextureRenderTargetFormat TextureHelper::GetRenderTargetFormatFromPixelFormat(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820828)

<a id="sym-820893"></a>

## TextureHelper::GetSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 65 · prototype

```
UE_API ETextureSourceFormat TextureHelper::GetSourceFormat(ETG_TextureFormat TGTextureFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820829)

<a id="sym-820894"></a>

## TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 66 · prototype

```
UE_API bool TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(ETG_TextureFormat Format,BufferFormat & OutBufferFormat,uint32 & OutBufferChannels)
```

[Разбор связанной реализации](symbols-0821.md#sym-820830)

<a id="sym-820895"></a>

## TextureHelper::GetPixelFormatFromRenderTargetFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 67 · prototype

```
UE_API EPixelFormat TextureHelper::GetPixelFormatFromRenderTargetFormat(ETextureRenderTargetFormat RTFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820826)

<a id="sym-820896"></a>

## TextureHelper::GetPixelFormatFromTextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 68 · prototype

```
UE_API bool TextureHelper::GetPixelFormatFromTextureSourceFormat(ETextureSourceFormat SourceFormat,EPixelFormat & OutPixelFormat,uint32 & OutNumChannels)
```

[Разбор связанной реализации](symbols-0821.md#sym-820872)

<a id="sym-820897"></a>

## TextureHelper::GetTextureSourceFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 69 · prototype

```
UE_API ETextureSourceFormat TextureHelper::GetTextureSourceFormat(BufferFormat Format,uint32 ItemsPerPoint)
```

[Разбор связанной реализации](symbols-0821.md#sym-820873)

<a id="sym-820898"></a>

## TextureHelper::GetTGTextureFormatFromChannelsAndFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 70 · prototype

```
UE_API ETG_TextureFormat TextureHelper::GetTGTextureFormatFromChannelsAndFormat(uint32 ItemsPerPoint,BufferFormat Format)
```

[Разбор связанной реализации](symbols-0821.md#sym-820831)

<a id="sym-820899"></a>

## TextureHelper::GetNumChannelsFromTGTextureFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 71 · prototype

```
UE_API uint32 TextureHelper::GetNumChannelsFromTGTextureFormat(ETG_TextureFormat TextureFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820832)

<a id="sym-820900"></a>

## TextureHelper::GetChannelsTextFromItemsPerPoint

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 72 · prototype

```
UE_API FString TextureHelper::GetChannelsTextFromItemsPerPoint(const int32 InItemsPerPoint)
```

[Разбор связанной реализации](symbols-0821.md#sym-820833)

<a id="sym-820901"></a>

## TextureHelper::ClearRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 73 · prototype

```
UE_API void TextureHelper::ClearRT(UTextureRenderTarget2D * RenderTarget,FLinearColor Color=FLinearColor::Transparent)
```

[Разбор связанной реализации](symbols-0821.md#sym-820835)

<a id="sym-820902"></a>

## TextureHelper::ClearRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 74 · prototype

```
UE_API void TextureHelper::ClearRT(FRHICommandList & RHI,UTextureRenderTarget2D * RenderTarget,FLinearColor Color=FLinearColor::Transparent)
```

[Разбор связанной реализации](symbols-0821.md#sym-820834)

<a id="sym-820903"></a>

## TextureHelper::TextureTypeToString

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 76 · prototype

```
UE_API const char * TextureHelper::TextureTypeToString(TextureType Type)
```

[Разбор связанной реализации](symbols-0821.md#sym-820837)

<a id="sym-820904"></a>

## TextureHelper::TextureStringToType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 77 · prototype

```
UE_API TextureType TextureHelper::TextureStringToType(const FString & TypeString)
```

[Разбор связанной реализации](symbols-0821.md#sym-820845)

<a id="sym-820905"></a>

## TextureHelper::TextureTypeToMegascansType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 78 · prototype

```
UE_API const char * TextureHelper::TextureTypeToMegascansType(TextureType Type)
```

[Разбор связанной реализации](symbols-0821.md#sym-820838)

<a id="sym-820906"></a>

## TextureHelper::TextureContentToTextureType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 80 · prototype

```
UE_API TextureType TextureHelper::TextureContentToTextureType(TextureContent Content)
```

[Разбор связанной реализации](symbols-0821.md#sym-820839)

<a id="sym-820907"></a>

## TextureHelper::TextureTypeToTextureContent

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 81 · prototype

```
UE_API TextureContent TextureHelper::TextureTypeToTextureContent(TextureType Type)
```

[Разбор связанной реализации](symbols-0821.md#sym-820840)

<a id="sym-820908"></a>

## TextureHelper::TextureContentToMaskType

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 82 · prototype

```
UE_API MaskType TextureHelper::TextureContentToMaskType(TextureContent Content)
```

[Разбор связанной реализации](symbols-0821.md#sym-820841)

<a id="sym-820909"></a>

## TextureHelper::MaskTypeToTextureContent

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 83 · prototype

```
UE_API TextureContent TextureHelper::MaskTypeToTextureContent(MaskType Type)
```

[Разбор связанной реализации](symbols-0821.md#sym-820842)

<a id="sym-820910"></a>

## TextureHelper::TextureContentToMaskModifier

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 84 · prototype

```
UE_API MaskModifierType TextureHelper::TextureContentToMaskModifier(TextureContent Content)
```

[Разбор связанной реализации](symbols-0821.md#sym-820843)

<a id="sym-820911"></a>

## TextureHelper::MaskModifierToTextureContent

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 85 · prototype

```
UE_API TextureContent TextureHelper::MaskModifierToTextureContent(MaskModifierType Type)
```

[Разбор связанной реализации](symbols-0821.md#sym-820844)

<a id="sym-820912"></a>

## TextureHelper::RawFromRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 87 · prototype

```
UE_API RawBufferPtr TextureHelper::RawFromRT(UTextureRenderTarget2D * RenderTarget,const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0821.md#sym-820846)

<a id="sym-820913"></a>

## TextureHelper::RawFromTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 88 · prototype

```
UE_API RawBufferPtr TextureHelper::RawFromTexture(UTexture2D * Texture,const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0821.md#sym-820847)

<a id="sym-820914"></a>

## TextureHelper::RawFromResource

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 89 · prototype

```
UE_API RawBufferPtr TextureHelper::RawFromResource(const FTextureRHIRef & ResourceRHI,const BufferDescriptor & Desc)
```

[Разбор связанной реализации](symbols-0821.md#sym-820849)

<a id="sym-820915"></a>

## TextureHelper::FindOptimalSupportedFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 90 · prototype

```
UE_API BufferFormat TextureHelper::FindOptimalSupportedFormat(BufferFormat SrcFormat)
```

[Разбор связанной реализации](symbols-0821.md#sym-820853)

<a id="sym-820916"></a>

## TextureHelper::RawFromRT_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 92 · prototype

```
UE_API void TextureHelper::RawFromRT_Tiled(UTextureRenderTarget2D * RenderTarget,const BufferDescriptor & Desc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & Tiles)
```

[Разбор связанной реализации](symbols-0821.md#sym-820850)

<a id="sym-820917"></a>

## TextureHelper::RawFromTexture_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 93 · prototype

```
UE_API void TextureHelper::RawFromTexture_Tiled(UTexture2D * Texture,const BufferDescriptor & Desc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & Tiles)
```

[Разбор связанной реализации](symbols-0821.md#sym-820851)

<a id="sym-820918"></a>

## TextureHelper::RawFromResource_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 94 · prototype

```
UE_API void TextureHelper::RawFromResource_Tiled(FTextureRHIRef ResourceRHI,const BufferDescriptor & Desc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & Tiles)
```

[Разбор связанной реализации](symbols-0821.md#sym-820852)

<a id="sym-820919"></a>

## TextureHelper::RawFromMem_Tiled

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 95 · prototype

```
UE_API void TextureHelper::RawFromMem_Tiled(const uint8 * SrcData,size_t SrcDataLength,const BufferDescriptor & SrcDesc,size_t TileSizeX,size_t TileSizeY,RawBufferPtrTiles & Tiles)
```

[Разбор связанной реализации](symbols-0821.md#sym-820858)

<a id="sym-820920"></a>

## TextureHelper::CombineRaw_Tiles

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 96 · prototype

```
UE_API RawBufferPtr TextureHelper::CombineRaw_Tiles(const RawBufferPtrTiles & Tiles,CHashPtr HashValue=nullptr,bool bIsTransient=false)
```

[Разбор связанной реализации](symbols-0821.md#sym-820860)

<a id="sym-820921"></a>

## TextureHelper::IsFloatRT

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 98 · prototype

```
UE_API bool TextureHelper::IsFloatRT(UTextureRenderTarget2D * RenderTarget)
```

[Разбор связанной реализации](symbols-0821.md#sym-820827)

<a id="sym-820922"></a>

## TextureHelper::GetPixelValueFromRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 99 · prototype

```
UE_API FLinearColor TextureHelper::GetPixelValueFromRaw(RawBufferPtr RawObj,int32 Width,int32 Height,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0821.md#sym-820863)

<a id="sym-820923"></a>

## TextureHelper::ExportRaw

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 100 · prototype

```
UE_API AsyncBool TextureHelper::ExportRaw(RawBufferPtr RawObj,const FString & CompletePath)
```

[Разбор связанной реализации](symbols-0821.md#sym-820864)

<a id="sym-820924"></a>

## TextureHelper::CanSupportTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 101 · prototype

```
UE_API bool TextureHelper::CanSupportTexture(UTexture * Tex)
```

[Разбор связанной реализации](symbols-0821.md#sym-820870)

<a id="sym-820925"></a>

## TextureHelper::CanSplitToTiles

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 102 · prototype

```
UE_API bool TextureHelper::CanSplitToTiles(int Width,int Height,int TilesX,int TilesY)
```

[Разбор связанной реализации](symbols-0821.md#sym-820871)

<a id="sym-820926"></a>

## TextureHelper::RoundUpTo

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 103 · prototype

```
UE_API size_t TextureHelper::RoundUpTo(size_t Size,size_t DesiredRounding)
```

[Разбор связанной реализации](symbols-0821.md#sym-820848)

<a id="sym-820927"></a>

## TextureHelper::CreateTileName

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 108 · function

```
FString TextureHelper::CreateTileName(const FString & BaseName,int32 TileX,int32 TileY)
```

AST · строки 108–111

```
110 Возвращает FString::Printf(TEXT("%s-%d,%d"), *BaseName, TileX, TileY)
```

<a id="sym-820928"></a>

## TextureHelper::IsPowerOf2

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 114 · function

```
bool TextureHelper::IsPowerOf2(T Value)
```

AST · строки 114–117

```
116 Возвращает Value > 0 && (Value & (Value - 1)) == 0
```

<a id="sym-820929"></a>

## TextureHelper::FloorToPowerOf2

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 120 · function

```
T TextureHelper::FloorToPowerOf2(T Value)
```

AST · строки 120–128

```
122 Записывает в Value значение Value | (Value >> 1)
123 Записывает в Value значение Value | (Value >> 2)
124 Записывает в Value значение Value | (Value >> 4)
125 Записывает в Value значение Value | (Value >> 8)
126 Записывает в Value значение Value | (Value >> 16)
127 Возвращает Value - (Value >> 1)
127 Операция — ;
```

<a id="sym-820930"></a>

## TextureHelper::CeilToPowerOf2

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 131 · function

```
T TextureHelper::CeilToPowerOf2(T Value)
```

AST · строки 131–143

```
133 Операция — Value--
135 Обновляет Value операцией |= с Value >> 1
136 Обновляет Value операцией |= с Value >> 2
137 Обновляет Value операцией |= с Value >> 4
138 Обновляет Value операцией |= с Value >> 8
139 Обновляет Value операцией |= с Value >> 16
140 Операция — Value++
142 Возвращает Value
```

<a id="sym-820931"></a>

## TextureHelper::CalcNumMipLevels

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureHelper.h, строка 148 · function

```
uint32 TextureHelper::CalcNumMipLevels(uint32 BaseSize)
```

AST · строки 148–151

```
150 Возвращает (uint32)(ceil(log2(double(BaseSize))) + 1.0)
```

<a id="sym-820932"></a>

## GetTextureSetMapCS

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 21 · function

```
FCriticalSection & GetTextureSetMapCS()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static FCriticalSection MapCS;
24 Возвращает MapCS
```

<a id="sym-820933"></a>

## TextureSet::TextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 42 · function

```
TextureSet::TextureSet(int32 InWidth,int32 InHeight)
```

AST · строки 42–49

```
42 Инициализирует — : Width(InWidth), Height(InHeight)
45 Цикл — for (int32 ti = 0; ti < GMaxTextures; ti++)
47   Вызывает InitBufferDescriptor(ti)
```

<a id="sym-820934"></a>

## TextureSet::InitBufferDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 51 · function

```
void TextureSet::InitBufferDescriptor(int32 ti)
```

AST · строки 51–58

```
53 Записывает в Desc[ti] значение GDesc[ti]
54 Записывает в Desc[ti].Width значение Width
55 Записывает в Desc[ti].Height значение Height
56 Записывает в Desc[ti].DefaultValue значение ColorUtil::DefaultColor((TextureType)ti)
57 Записывает в Desc[ti].Name значение FString(TextureHelper::TextureTypeToString((TextureType)ti))
```

<a id="sym-820935"></a>

## TextureSet::GetTextureList

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 60 · function

```
TSet<FName> TextureSet::GetTextureList() const
```

AST · строки 60–69

```
62 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
64 Объявляет — TSet<FName> TextureSet;
66 Вызывает TexturesMap.GetKeys(TextureSet)
68 Возвращает TextureSet
```

<a id="sym-820936"></a>

## TextureSet::~TextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 71 · function

```
TextureSet::~TextureSet()
```

AST · строки 71–76

```
74 Вызывает check(IsInGameThread() || IsInRenderingThread())
75 Вызывает TextureSet::Free()
```

<a id="sym-820937"></a>

## TextureSet::Init

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 78 · function

```
void TextureSet::Init()
```

AST · строки 78–86

```
80 Вызывает verify(IsInGameThread())
```

<a id="sym-820938"></a>

## TextureSet::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 88 · function

```
void TextureSet::SetTexture(FName TextureName,TiledBlobRef Texture)
```

AST · строки 88–105

```
90 Вызывает check(Texture)
93 Вызывает check(Texture.IsKeepStrong() || TextureGraphEngine::GetBlobber()->Find(Texture->Hash()->Value()))
95 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
97 Если (TexturesMap.Contains(TextureName))
99   Записывает в TexturesMap[TextureName] значение Texture
101 Иначе
103   Вызывает TexturesMap.Add(TextureName, Texture)
```

<a id="sym-820939"></a>

## TextureSet::RenameTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 107 · function

```
bool TextureSet::RenameTexture(FName TextureName,FName NewName)
```

AST · строки 107–123

```
110 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
112 Если (TexturesMap.Contains(NewName))
113   Возвращает false
115 Если (TexturesMap.Contains(TextureName) && !TexturesMap.Contains(NewName))
117   Объявляет — TiledBlobRef Texture = TexturesMap[TextureName];
118   Вызывает FreeAt(TextureName)
119   Вызывает SetTexture(NewName, Texture)
122 Возвращает true
```

<a id="sym-820940"></a>

## TextureSet::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 125 · function

```
void TextureSet::SetTexture(int32 TypeIndex,TiledBlobRef texture)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 125–132

```
131 Вызывает check(false)
```

<a id="sym-820941"></a>

## TextureSet::InitTex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 134 · function

```
void TextureSet::InitTex(int32 InTypeIndex)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 134–141

```
140 Вызывает check(false)
```

<a id="sym-820942"></a>

## TextureSet::InitTexFromFile

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 143 · function

```
void TextureSet::InitTexFromFile(int32 InTypeIndex,const FString & FileName,int32 NumTilesX,int32 NumTilesY)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 143–150

```
149 Вызывает check(false)
```

<a id="sym-820943"></a>

## TextureSet::Invalidate

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 152 · function

```
void TextureSet::Invalidate(TextureType InType,bool bRecreate)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает check(false)
```

<a id="sym-820944"></a>

## TextureSet::Invalidate

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 157 · function

```
void TextureSet::Invalidate(FName TextureName,bool bRecreate)
```

AST · строки 157–169

```
159 Вызывает check(false)
161 Записывает в OwnedTexturesMap[TextureName] значение TiledBlobRef()
162 Записывает в TexturesMap[TextureName] значение TiledBlobRef()
164 Если (bRecreate)
```

<a id="sym-820945"></a>

## TextureSet::ChangeFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 171 · function

```
void TextureSet::ChangeFormat(TextureType InType,EPixelFormat InPixelFormat,bool bRecreate)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 171–186

```
174 Вызывает check(false)
```

<a id="sym-820946"></a>

## TextureSet::ChangeResolution

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 188 · function

```
void TextureSet::ChangeResolution(int32 InWidth,int32 InHeight,bool bRecreate)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 188–208

```
191 Вызывает check(false)
```

<a id="sym-820947"></a>

## TextureSet::Free

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 210 · function

```
void TextureSet::Free()
```

AST · строки 210–220

```
212 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
214 Перебор — for (auto TextureEntry : TexturesMap)
216   Записывает в TexturesMap[TextureEntry.Key] значение TiledBlobRef()
219 Вызывает TexturesMap.Empty()
```

<a id="sym-820948"></a>

## TextureSet::FreeAt

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 222 · function

```
void TextureSet::FreeAt(FName TextureName)
```

AST · строки 222–230

```
224 Объявляет — FScopeLock Lock(&GetTextureSetMapCS());
226 Если (TexturesMap.Contains(TextureName))
228   Вызывает TexturesMap.Remove(TextureName)
```

<a id="sym-820949"></a>

## TextureSet::FreeAt

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 232 · function

```
void TextureSet::FreeAt(TextureType type)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает check(false)
```

<a id="sym-820950"></a>

## TextureSet::Update

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.cpp, строка 237 · function

```
void TextureSet::Update(MixUpdateCyclePtr cycle,int32 targetId)
```

AST · строки 237–240

```
238 Пустое тело функции.
```

<a id="sym-820951"></a>

## TextureSet::InitTex

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 31 · prototype

```
UE_API void TextureSet::InitTex(int32 InTypeIndex)
```

[Разбор связанной реализации](symbols-0821.md#sym-820941)

<a id="sym-820952"></a>

## TextureSet::InitTexFromFile

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 32 · prototype

```
UE_API void TextureSet::InitTexFromFile(int32 InTypeIndex,const FString & FileName,int32 NumTilesX,int32 NumTilesY)
```

[Разбор связанной реализации](symbols-0821.md#sym-820942)

<a id="sym-820953"></a>

## TextureSet::InitBufferDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 33 · prototype

```
UE_API void TextureSet::InitBufferDescriptor(int32 ti)
```

[Разбор связанной реализации](symbols-0821.md#sym-820934)

<a id="sym-820954"></a>

## TextureSet::GetTextureList

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 34 · prototype

```
UE_API TSet<FName> TextureSet::GetTextureList() const
```

[Разбор связанной реализации](symbols-0821.md#sym-820935)

<a id="sym-820955"></a>

## TextureSet::TextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 37 · prototype

```
UE_API TextureSet::TextureSet(int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0821.md#sym-820933)

<a id="sym-820956"></a>

## TextureSet::~TextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 40 · prototype

```
UE_API TextureSet::~TextureSet()
```

[Разбор связанной реализации](symbols-0821.md#sym-820936)

<a id="sym-820957"></a>

## TextureSet::Init

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 42 · prototype

```
UE_API void TextureSet::Init()
```

[Разбор связанной реализации](symbols-0821.md#sym-820937)

<a id="sym-820958"></a>

## TextureSet::Free

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 43 · prototype

```
UE_API void TextureSet::Free()
```

[Разбор связанной реализации](symbols-0821.md#sym-820947)

<a id="sym-820959"></a>

## TextureSet::FreeAt

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 44 · prototype

```
UE_API void TextureSet::FreeAt(FName TextureName)
```

[Разбор связанной реализации](symbols-0821.md#sym-820948)

<a id="sym-820960"></a>

## TextureSet::FreeAt

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 45 · prototype

```
UE_API void TextureSet::FreeAt(TextureType type)
```

[Разбор связанной реализации](symbols-0821.md#sym-820949)

<a id="sym-820961"></a>

## TextureSet::ChangeFormat

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 47 · prototype

```
UE_API void TextureSet::ChangeFormat(TextureType InType,EPixelFormat InPixelFormat,bool bRecreate)
```

[Разбор связанной реализации](symbols-0821.md#sym-820945)

<a id="sym-820962"></a>

## TextureSet::ChangeResolution

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 48 · prototype

```
UE_API void TextureSet::ChangeResolution(int32 InWidth,int32 InHeight,bool bRecreate)
```

[Разбор связанной реализации](symbols-0821.md#sym-820946)

<a id="sym-820963"></a>

## TextureSet::Invalidate

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 49 · prototype

```
UE_API void TextureSet::Invalidate(FName TextureName,bool bRecreate)
```

[Разбор связанной реализации](symbols-0821.md#sym-820944)

<a id="sym-820964"></a>

## TextureSet::Invalidate

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 50 · prototype

```
UE_API void TextureSet::Invalidate(TextureType InType,bool bRecreate)
```

[Разбор связанной реализации](symbols-0821.md#sym-820943)

<a id="sym-820965"></a>

## TextureSet::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 52 · prototype

```
UE_API void TextureSet::SetTexture(FName TextureName,TiledBlobRef Texture)
```

[Разбор связанной реализации](symbols-0821.md#sym-820938)

<a id="sym-820966"></a>

## TextureSet::RenameTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 53 · prototype

```
UE_API bool TextureSet::RenameTexture(FName TextureName,FName NewName)
```

[Разбор связанной реализации](symbols-0821.md#sym-820939)

<a id="sym-820967"></a>

## TextureSet::SetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 54 · prototype

```
UE_API void TextureSet::SetTexture(int32 TypeIndex,TiledBlobRef texture)
```

[Разбор связанной реализации](symbols-0821.md#sym-820940)

<a id="sym-820968"></a>

## TextureSet::Update

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 56 · prototype

```
UE_API void TextureSet::Update(MixUpdateCyclePtr cycle,int32 targetId)
```

[Разбор связанной реализации](symbols-0821.md#sym-820950)

<a id="sym-820969"></a>

## TextureSet::ContainsTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 59 · function

```
bool TextureSet::ContainsTexture(FName TextureName)
```

Возвращает результат TexturesMap.Contains с аргументами TextureName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает TexturesMap.Contains(TextureName)
```

<a id="sym-820970"></a>

## TextureSet::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 60 · function

```
TiledBlobRef TextureSet::GetTexture(FName TextureName) const
```

AST · строки 60–60

```
60 Возвращает TexturesMap.Contains(TextureName) ? TexturesMap[TextureName] : TiledBlobRef()
```

<a id="sym-820971"></a>

## TextureSet::GetOwnedTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 61 · function

```
TiledBlobRef TextureSet::GetOwnedTexture(FName TextureName) const
```

AST · строки 61–61

```
61 Возвращает OwnedTexturesMap.Contains(TextureName)? OwnedTexturesMap[TextureName] : TiledBlobRef()
```

<a id="sym-820972"></a>

## TextureSet::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 62 · function

```
TiledBlobRef TextureSet::GetTexture(TextureType type) const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TiledBlobRef()
```

<a id="sym-820973"></a>

## TextureSet::GetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 63 · function

```
TiledBlobRef TextureSet::GetTexture(int32 TypeIndex) const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает TiledBlobRef()
```

<a id="sym-820974"></a>

## TextureSet::GetOwnedTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 64 · function

```
TiledBlobRef TextureSet::GetOwnedTexture(int32 TypeIndex) const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает TiledBlobRef()
```

<a id="sym-820975"></a>

## TextureSet::CheckAndGetTexture

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 66 · function

```
TiledBlobRef TextureSet::CheckAndGetTexture(FName TextureName) const
```

AST · строки 66–66

```
66 Вызывает check(!TexturesMap.Contains(TextureName))
66 Возвращает TexturesMap[TextureName]
```

<a id="sym-820976"></a>

## TextureSet::GetDiffuse

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 75 · function

```
TiledBlobRef TextureSet::GetDiffuse() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает TiledBlobRef()
```

<a id="sym-820977"></a>

## TextureSet::GetSpecular

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 76 · function

```
TiledBlobRef TextureSet::GetSpecular() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает TiledBlobRef()
```

<a id="sym-820978"></a>

## TextureSet::GetAlbedo

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 77 · function

```
TiledBlobRef TextureSet::GetAlbedo() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает TiledBlobRef()
```

<a id="sym-820979"></a>

## TextureSet::GetMetalness

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 78 · function

```
TiledBlobRef TextureSet::GetMetalness() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает TiledBlobRef()
```

<a id="sym-820980"></a>

## TextureSet::GetNormal

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 79 · function

```
TiledBlobRef TextureSet::GetNormal() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает TiledBlobRef()
```

<a id="sym-820981"></a>

## TextureSet::GetDisplacement

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 80 · function

```
TiledBlobRef TextureSet::GetDisplacement() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает TiledBlobRef()
```

<a id="sym-820982"></a>

## TextureSet::GetOpacity

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 81 · function

```
TiledBlobRef TextureSet::GetOpacity() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает TiledBlobRef()
```

<a id="sym-820983"></a>

## TextureSet::GetRoughness

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 82 · function

```
TiledBlobRef TextureSet::GetRoughness() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает TiledBlobRef()
```

<a id="sym-820984"></a>

## TextureSet::GetAO

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 83 · function

```
TiledBlobRef TextureSet::GetAO() const
```

Возвращает результат TiledBlobRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает TiledBlobRef()
```

<a id="sym-820985"></a>

## TextureSet::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 85 · function

```
bool TextureSet::IsValid(FName TextureName) const
```

AST · строки 85–85

```
85 Возвращает GetTexture(TextureName) != nullptr ? true : false
```

<a id="sym-820986"></a>

## TextureSet::GetWidth

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 88 · function

```
int32 TextureSet::GetWidth() const
```

AST · строки 88–88

```
88 Возвращает Width
```

<a id="sym-820987"></a>

## TextureSet::GetHeight

Plugins/TextureGraph/Source/TextureGraphEngine/2D/TextureSet.h, строка 89 · function

```
int32 TextureSet::GetHeight() const
```

AST · строки 89–89

```
89 Возвращает Height
```

<a id="sym-820988"></a>

## CoreMeshVertex_Decl::InitRHI

Plugins/TextureGraph/Source/TextureGraphEngine/3D/CoreMesh.cpp, строка 8 · function

```
void CoreMeshVertex_Decl::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 8–20

```
10 Объявляет — FVertexDeclarationElementList elements;
11 Объявляет — uint16 stride = sizeof(CoreMeshVertex);
13 Вызывает elements.Add(FVertexElement(0, STRUCT_OFFSET(CoreMeshVertex, position), VET_Float3, 0, stride))
14 Вызывает elements.Add(FVertexElement(0, STRUCT_OFFSET(CoreMeshVertex, uv), VET_Float2, 1, stride))
15 Вызывает elements.Add(FVertexElement(0, STRUCT_OFFSET(CoreMeshVertex, normal), VET_Float3, 2, stride))
16 Вызывает elements.Add(FVertexElement(0, STRUCT_OFFSET(CoreMeshVertex, tangent), VET_Float4, 3, stride))
17 Вызывает elements.Add(FVertexElement(0, STRUCT_OFFSET(CoreMeshVertex, color), VET_Color, 4, stride))
19 Записывает в _rhiDecl значение PipelineStateCache::GetOrCreateVertexDeclaration(elements)
```

<a id="sym-820989"></a>

## CoreMeshVertex_Decl::ReleaseRHI

Plugins/TextureGraph/Source/TextureGraphEngine/3D/CoreMesh.cpp, строка 22 · function

```
void CoreMeshVertex_Decl::ReleaseRHI()
```

Передаёт управление _rhiDecl.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает _rhiDecl.SafeRelease()
```

<a id="sym-820990"></a>

## CoreMeshVertex_Decl::~CoreMeshVertex_Decl

Plugins/TextureGraph/Source/TextureGraphEngine/3D/CoreMesh.h, строка 47 · prototype

```
CoreMeshVertex_Decl::~CoreMeshVertex_Decl()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-820991"></a>

## CoreMeshVertex_Decl::InitRHI

Plugins/TextureGraph/Source/TextureGraphEngine/3D/CoreMesh.h, строка 49 · prototype

```
void CoreMeshVertex_Decl::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0821.md#sym-820988)

<a id="sym-820992"></a>

## CoreMeshVertex_Decl::ReleaseRHI

Plugins/TextureGraph/Source/TextureGraphEngine/3D/CoreMesh.h, строка 50 · prototype

```
void CoreMeshVertex_Decl::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0821.md#sym-820989)

<a id="sym-820993"></a>

## CoreMeshVertex_Decl::RHI_Decl

Plugins/TextureGraph/Source/TextureGraphEngine/3D/CoreMesh.h, строка 53 · function

```
FVertexDeclarationRHIRef CoreMeshVertex_Decl::RHI_Decl() const
```

AST · строки 53–53

```
53 Возвращает _rhiDecl
```

<a id="sym-820994"></a>

## MeshDetails::MeshDetails

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 5 · function

```
MeshDetails::MeshDetails(MeshInfo * mesh)
```

AST · строки 5–7

```
5 Инициализирует — : Mesh(mesh)
6 Пустое тело функции.
```

<a id="sym-820995"></a>

## MeshDetails::~MeshDetails

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 9 · function

```
MeshDetails::~MeshDetails()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-820996"></a>

## MeshDetails::CalculateTri

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 13 · function

```
void MeshDetails::CalculateTri(size_t ti)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-820997"></a>

## MeshDetails::CalculateVertex

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 17 · function

```
void MeshDetails::CalculateVertex(size_t vi)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-820998"></a>

## MeshDetails::Calculate

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 21 · function

```
MeshDetailsPAsync MeshDetails::Calculate()
```

AST · строки 21–30

```
23 Цикл — for (size_t ti = 0; ti < Mesh->NumTriangles(); ti++)
24   Вызывает CalculateTri(ti)
26 Цикл — for (size_t vi = 0; vi < Mesh->NumVertices(); vi++)
27   Вызывает CalculateVertex(vi)
29 Возвращает cti::make_ready_continuable(this)
```

<a id="sym-820999"></a>

## MeshDetails::Finalise

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 32 · function

```
MeshDetailsPAsync MeshDetails::Finalise()
```

AST · строки 32–36

```
34 Записывает в bIsFinalised значение true
35 Возвращает cti::make_ready_continuable(this)
```

<a id="sym-821000"></a>

## MeshDetails::RenderDebug

Plugins/TextureGraph/Source/TextureGraphEngine/3D/MeshDetails/MeshDetails.cpp, строка 38 · function

```
void MeshDetails::RenderDebug()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

