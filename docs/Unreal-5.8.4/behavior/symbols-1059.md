# Записи 1058001–1059000

[По модулям](README.md) · [Предыдущий том](symbols-1058.md) · [Следующий том](symbols-1060.md)

<a id="sym-1058001"></a>

## FMaterialEditor::GetFirstSelectedGraphNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 754 · prototype

```
UMaterialGraphNode * FMaterialEditor::GetFirstSelectedGraphNode() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057736)

Комментарий исходника

```
Returns nullptr if nothing selected
```

<a id="sym-1058002"></a>

## FMaterialEditor::LoadEditorSettings

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 761 · prototype

```
void FMaterialEditor::LoadEditorSettings()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057598)

Комментарий исходника

```
Load editor settings from disk (docking state, window pos/size, option state, etc).
```

<a id="sym-1058003"></a>

## FMaterialEditor::SaveEditorSettings

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 766 · prototype

```
void FMaterialEditor::SaveEditorSettings()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057599)

Комментарий исходника

```
Saves editor settings to disk (docking state, window pos/size, option state, etc).
```

<a id="sym-1058004"></a>

## FMaterialEditor::BindCommands

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 777 · prototype

```
void FMaterialEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057611)

Комментарий исходника

```
Binds our UI commands to delegates
```

<a id="sym-1058005"></a>

## FMaterialEditor::OnApply

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 780 · prototype

```
void FMaterialEditor::OnApply()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057612)

Комментарий исходника

```
Command for the apply button
```

<a id="sym-1058006"></a>

## FMaterialEditor::OnApplyEnabled

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 781 · prototype

```
bool FMaterialEditor::OnApplyEnabled() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057613)

<a id="sym-1058007"></a>

## FMaterialEditor::OnCameraHome

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 783 · prototype

```
void FMaterialEditor::OnCameraHome()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057614)

Комментарий исходника

```
Command for the camera home button
```

<a id="sym-1058008"></a>

## FMaterialEditor::OnHideConnectors

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 785 · prototype

```
void FMaterialEditor::OnHideConnectors()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057615)

Комментарий исходника

```
Command for the hide unused connectors button
```

<a id="sym-1058009"></a>

## FMaterialEditor::IsOnHideConnectorsChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 786 · prototype

```
bool FMaterialEditor::IsOnHideConnectorsChecked() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057616)

<a id="sym-1058010"></a>

## FMaterialEditor::ToggleLivePreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 788 · prototype

```
void FMaterialEditor::ToggleLivePreview()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057617)

Комментарий исходника

```
Command for the Toggle Live Preview button
```

<a id="sym-1058011"></a>

## FMaterialEditor::IsToggleLivePreviewChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 789 · prototype

```
bool FMaterialEditor::IsToggleLivePreviewChecked() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057618)

<a id="sym-1058012"></a>

## FMaterialEditor::ToggleRealTimeExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 791 · prototype

```
void FMaterialEditor::ToggleRealTimeExpressions()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057619)

Комментарий исходника

```
Command for the Toggle Real Time button
```

<a id="sym-1058013"></a>

## FMaterialEditor::IsToggleRealTimeExpressionsChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 792 · prototype

```
bool FMaterialEditor::IsToggleRealTimeExpressionsChecked() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057620)

<a id="sym-1058014"></a>

## FMaterialEditor::OnAlwaysRefreshAllPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 794 · prototype

```
void FMaterialEditor::OnAlwaysRefreshAllPreviews()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057621)

Комментарий исходника

```
Command for the Refresh all previews button
```

<a id="sym-1058015"></a>

## FMaterialEditor::IsOnAlwaysRefreshAllPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 795 · prototype

```
bool FMaterialEditor::IsOnAlwaysRefreshAllPreviews() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057622)

<a id="sym-1058016"></a>

## FMaterialEditor::ToggleHideUnrelatedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 798 · prototype

```
void FMaterialEditor::ToggleHideUnrelatedNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057623)

Комментарий исходника

```
Make nodes which are unrelated to the selected nodes fade out
```

<a id="sym-1058017"></a>

## FMaterialEditor::IsToggleHideUnrelatedNodesChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 799 · prototype

```
bool FMaterialEditor::IsToggleHideUnrelatedNodesChecked() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057624)

<a id="sym-1058018"></a>

## FMaterialEditor::IsSelectFocusedNodesEnabled

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 800 · prototype

```
bool FMaterialEditor::IsSelectFocusedNodesEnabled() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057625)

<a id="sym-1058019"></a>

## FMaterialEditor::CollectDownstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 801 · prototype

```
void FMaterialEditor::CollectDownstreamNodes(UMaterialGraphNode * CurrentNode,TArray<UMaterialGraphNode * > & CollectedNodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057626)

<a id="sym-1058020"></a>

## FMaterialEditor::CollectUpstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 802 · prototype

```
void FMaterialEditor::CollectUpstreamNodes(UMaterialGraphNode * CurrentNode,TArray<UMaterialGraphNode * > & CollectedNodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057627)

<a id="sym-1058021"></a>

## FMaterialEditor::HideUnrelatedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 803 · prototype

```
void FMaterialEditor::HideUnrelatedNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057628)

<a id="sym-1058022"></a>

## FMaterialEditor::SelectMaterialGraphNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 804 · prototype

```
void FMaterialEditor::SelectMaterialGraphNodes(SGraphEditor & InGraphEd,const TArray<UMaterialGraphNode * > & InNodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057629)

<a id="sym-1058023"></a>

## FMaterialEditor::MakeHideUnrelatedNodesOptionsMenu

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 807 · prototype

```
void FMaterialEditor::MakeHideUnrelatedNodesOptionsMenu(class UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057630)

Комментарий исходника

```
Make a drop down menu to control the opacity of unrelated nodes
```

<a id="sym-1058024"></a>

## FMaterialEditor::OnLockNodeStateCheckStateChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 808 · prototype

```
void FMaterialEditor::OnLockNodeStateCheckStateChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057631)

<a id="sym-1058025"></a>

## FMaterialEditor::OnFocusWholeChainCheckStateChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 809 · prototype

```
void FMaterialEditor::OnFocusWholeChainCheckStateChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057632)

<a id="sym-1058026"></a>

## FMaterialEditor::OnSelectFocusedNodesCheckStateChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 810 · prototype

```
void FMaterialEditor::OnSelectFocusedNodesCheckStateChanged(ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057633)

<a id="sym-1058027"></a>

## FMaterialEditor::OnUseCurrentTexture

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 813 · prototype

```
void FMaterialEditor::OnUseCurrentTexture()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057634)

Комментарий исходника

```
Command for using currently selected texture
```

<a id="sym-1058028"></a>

## FMaterialEditor::OnConvertObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 815 · prototype

```
void FMaterialEditor::OnConvertObjects()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057636)

Комментарий исходника

```
Command for converting nodes to objects
```

<a id="sym-1058029"></a>

## FMaterialEditor::OnConvertTextures

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 817 · prototype

```
void FMaterialEditor::OnConvertTextures()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057637)

Комментарий исходника

```
Command for converting nodes to textures
```

<a id="sym-1058030"></a>

## FMaterialEditor::OnCollapseToFunction

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 819 · prototype

```
void FMaterialEditor::OnCollapseToFunction()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057638)

Комментарий исходника

```
Command for collapsing nodes to a function
```

<a id="sym-1058031"></a>

## FMaterialEditor::CanCollapseToFunction

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 820 · prototype

```
bool FMaterialEditor::CanCollapseToFunction() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057639)

<a id="sym-1058032"></a>

## FMaterialEditor::OnExpandMaterialFunctionNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 822 · prototype

```
void FMaterialEditor::OnExpandMaterialFunctionNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057640)

Комментарий исходника

```
Command for expanding a function
```

<a id="sym-1058033"></a>

## FMaterialEditor::CanExpandMaterialFunctionNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 823 · prototype

```
bool FMaterialEditor::CanExpandMaterialFunctionNode() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057641)

<a id="sym-1058034"></a>

## FMaterialEditor::OnPromoteObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 825 · prototype

```
void FMaterialEditor::OnPromoteObjects()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057635)

Комментарий исходника

```
Command for promoting nodes to double precision
```

<a id="sym-1058035"></a>

## FMaterialEditor::OnSelectNamedRerouteDeclaration

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 827 · prototype

```
void FMaterialEditor::OnSelectNamedRerouteDeclaration()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057642)

Комментарий исходника

```
Command to select local variable declaration
```

<a id="sym-1058036"></a>

## FMaterialEditor::OnSelectNamedRerouteUsages

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 829 · prototype

```
void FMaterialEditor::OnSelectNamedRerouteUsages()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057644)

Комментарий исходника

```
Command to select local variable usages
```

<a id="sym-1058037"></a>

## FMaterialEditor::OnCreateRerouteUsageFromDeclaration

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 831 · prototype

```
void FMaterialEditor::OnCreateRerouteUsageFromDeclaration()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057645)

Комментарий исходника

```
Command to create reroute usage node from declaration
```

<a id="sym-1058038"></a>

## FMaterialEditor::OnConvertRerouteToNamedReroute

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 833 · prototype

```
void FMaterialEditor::OnConvertRerouteToNamedReroute()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057646)

Комментарий исходника

```
Command to convert a reroute node to local variables
```

<a id="sym-1058039"></a>

## FMaterialEditor::OnConvertNamedRerouteToReroute

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 835 · prototype

```
void FMaterialEditor::OnConvertNamedRerouteToReroute()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057648)

Комментарий исходника

```
Command to convert local variables to a reroute node
```

<a id="sym-1058040"></a>

## FMaterialEditor::OnPreviewNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 837 · prototype

```
void FMaterialEditor::OnPreviewNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057649)

Комментарий исходника

```
Command for previewing a selected node
```

<a id="sym-1058041"></a>

## FMaterialEditor::OnPreviewHoveredNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 839 · prototype

```
void FMaterialEditor::OnPreviewHoveredNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057650)

Комментарий исходника

```
Command for previewing the currently-hovered node
```

<a id="sym-1058042"></a>

## FMaterialEditor::PreviewNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 845 · prototype

```
void FMaterialEditor::PreviewNode(UMaterialGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057651)

Комментарий исходника

```
Call to Preview a InGraphNode.
If InGraphNode is the currently-previewed node, will stop previewing
```

<a id="sym-1058043"></a>

## FMaterialEditor::SetCustomPrimitiveData

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 848 · prototype

```
void FMaterialEditor::SetCustomPrimitiveData(TConstArrayView<float> CustomFloats)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057652)

Комментарий исходника

```
Set the custom primitive data to use in the preview display area
```

<a id="sym-1058044"></a>

## FMaterialEditor::OnToggleRealtimePreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 851 · prototype

```
void FMaterialEditor::OnToggleRealtimePreview()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057653)

Комментарий исходника

```
Command for toggling real time preview of selected node
```

<a id="sym-1058045"></a>

## FMaterialEditor::OnSelectDownstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 853 · prototype

```
void FMaterialEditor::OnSelectDownstreamNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057654)

Комментарий исходника

```
Command to select nodes downstream of selected node
```

<a id="sym-1058046"></a>

## FMaterialEditor::OnSelectUpstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 855 · prototype

```
void FMaterialEditor::OnSelectUpstreamNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057655)

Комментарий исходника

```
Command to select nodes upstream of selected node
```

<a id="sym-1058047"></a>

## FMaterialEditor::OnForceRefreshPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 857 · prototype

```
void FMaterialEditor::OnForceRefreshPreviews()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057656)

Комментарий исходника

```
Command to force a refresh of all previews (triggered by space bar)
```

<a id="sym-1058048"></a>

## FMaterialEditor::OnCreateComment

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 859 · prototype

```
void FMaterialEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057657)

Комментарий исходника

```
Create comment node on graph
```

<a id="sym-1058049"></a>

## FMaterialEditor::OnCreateComponentMaskNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 861 · prototype

```
void FMaterialEditor::OnCreateComponentMaskNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057658)

Комментарий исходника

```
Create ComponentMask node on graph
```

<a id="sym-1058050"></a>

## FMaterialEditor::OnFindInMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 863 · prototype

```
void FMaterialEditor::OnFindInMaterial()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057659)

Комментарий исходника

```
Bring up the search tab
```

<a id="sym-1058051"></a>

## FMaterialEditor::OnPromoteToParameter

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 866 · prototype

```
void FMaterialEditor::OnPromoteToParameter(const FToolMenuContext & InMenuContext) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057663)

Комментарий исходника

```
Will promote selected pin to a parameter of the pin type
```

<a id="sym-1058052"></a>

## FMaterialEditor::OnCanPromoteToParameter

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 869 · prototype

```
bool FMaterialEditor::OnCanPromoteToParameter(const FToolMenuContext & InMenuContext) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057668)

Комментарий исходника

```
Used to know if we can promote selected pin to a parameter of the pin type
```

<a id="sym-1058053"></a>

## FMaterialEditor::GetOnPromoteToParameterClass

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 872 · prototype

```
UClass * FMaterialEditor::GetOnPromoteToParameterClass(const UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057662)

Комментарий исходника

```
Will  return the UClass to create from the Pin Type
```

<a id="sym-1058054"></a>

## FMaterialEditor::OnCanResetToDefault

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 875 · prototype

```
bool FMaterialEditor::OnCanResetToDefault(const FToolMenuContext & InMenuContext) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057664)

Комментарий исходника

```
Used to know if we can reset the selected pin to it's default value
```

<a id="sym-1058055"></a>

## FMaterialEditor::OnResetToDefault

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 878 · prototype

```
void FMaterialEditor::OnResetToDefault(const FToolMenuContext & InMenuContext) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057665)

Комментарий исходника

```
Will reset selected pin to it's default value
```

<a id="sym-1058056"></a>

## FMaterialEditor::OnCanDeletePin

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 881 · prototype

```
bool FMaterialEditor::OnCanDeletePin(const FToolMenuContext & InMenuContext) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057666)

Комментарий исходника

```
Used to know if we can delete the selected pin
```

<a id="sym-1058057"></a>

## FMaterialEditor::OnDeletePin

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 884 · prototype

```
void FMaterialEditor::OnDeletePin(const FToolMenuContext & InMenuContext) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057667)

Комментарий исходника

```
Will delete the selected pin
```

<a id="sym-1058058"></a>

## FMaterialEditor::OnCreateSubstrateNodeForPin

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 895 · prototype

```
void FMaterialEditor::OnCreateSubstrateNodeForPin(const FToolMenuContext & InMenuContext,ESubstrateNodeForPin NodeForPin) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057669)

Комментарий исходника

```
Will create a Substrate node as input to the pin
```

<a id="sym-1058059"></a>

## FMaterialEditor::OnCanCreateSubstrateNodeForPin

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 897 · prototype

```
bool FMaterialEditor::OnCanCreateSubstrateNodeForPin(const FToolMenuContext & InMenuContext,ESubstrateNodeForPin NodeForPin) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057670)

Комментарий исходника

```
Used to know if we can create a Substrate node as input to the pin
```

<a id="sym-1058060"></a>

## FMaterialEditor::OnGoToDocumentation

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 900 · prototype

```
void FMaterialEditor::OnGoToDocumentation()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057673)

Комментарий исходника

```
Open documentation for the selected node class
```

<a id="sym-1058061"></a>

## FMaterialEditor::CanGoToDocumentation

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 902 · prototype

```
bool FMaterialEditor::CanGoToDocumentation()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057674)

Комментарий исходника

```
Can we open documentation for the selected node
```

<a id="sym-1058062"></a>

## FMaterialEditor::OnGoToDefinition

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 905 · prototype

```
void FMaterialEditor::OnGoToDefinition()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057675)

Комментарий исходника

```
Open C++ header for the selected node class
```

<a id="sym-1058063"></a>

## FMaterialEditor::CanGoToDefinition

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 907 · prototype

```
bool FMaterialEditor::CanGoToDefinition() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057676)

Комментарий исходника

```
Can we open the C++ header for the selected node
```

<a id="sym-1058064"></a>

## FMaterialEditor::GetDocLinkForSelectedNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 910 · prototype

```
FString FMaterialEditor::GetDocLinkForSelectedNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057671)

Комментарий исходника

```
Util to try and get doc link for the currently selected node
```

<a id="sym-1058065"></a>

## FMaterialEditor::GetDocLinkBaseUrlForSelectedNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 913 · prototype

```
FString FMaterialEditor::GetDocLinkBaseUrlForSelectedNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057672)

Комментарий исходника

```
Util to try and get the base URL for the doc link for the currently selected node
```

<a id="sym-1058066"></a>

## FMaterialEditor::RenameAssetFromRegistry

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 916 · prototype

```
void FMaterialEditor::RenameAssetFromRegistry(const FAssetData & InAddedAssetData,const FString & InNewName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057677)

Комментарий исходника

```
Callback from the Asset Registry when an asset is renamed.
```

<a id="sym-1058067"></a>

## FMaterialEditor::OnMaterialUsageFlagsChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 919 · prototype

```
void FMaterialEditor::OnMaterialUsageFlagsChanged(class UMaterial * MaterialThatChanged,int32 FlagThatChanged)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057678)

Комментарий исходника

```
Callback to tell the Material Editor that a materials usage flags have been changed
```

<a id="sym-1058068"></a>

## FMaterialEditor::OnAssetPostImport

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 922 · prototype

```
void FMaterialEditor::OnAssetPostImport(UFactory * InFactory,UObject * InObject)
```

Комментарий исходника

```
Callback when an asset is imported
```

<a id="sym-1058069"></a>

## FMaterialEditor::OnNumericParameterDefaultChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 924 · prototype

```
void FMaterialEditor::OnNumericParameterDefaultChanged(class UMaterialExpression *,EMaterialParameterType Type,FName ParameterName,const UE::Shader::FValue & Value)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057682)

<a id="sym-1058070"></a>

## FMaterialEditor::OnParameterDefaultChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 925 · prototype

```
void FMaterialEditor::OnParameterDefaultChanged()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057683)

<a id="sym-1058071"></a>

## FMaterialEditor::SetNumericParameterDefaultOnDependentMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 927 · prototype

```
void FMaterialEditor::SetNumericParameterDefaultOnDependentMaterials(EMaterialParameterType Type,FName ParameterName,const UE::Shader::FValue & Value)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057680)

<a id="sym-1058072"></a>

## FMaterialEditor::ClearNumericParameterDefaultOnDependentMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 928 · prototype

```
void FMaterialEditor::ClearNumericParameterDefaultOnDependentMaterials(EMaterialParameterType Type,FName ParameterName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057681)

<a id="sym-1058073"></a>

## FMaterialEditor::PostUndo

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 931 · prototype

```
void FMaterialEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057763)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-1058074"></a>

## FMaterialEditor::PostRedo

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 932 · function

```
void FMaterialEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 932–932

```
932 Вызывает PostUndo(bSuccess)
```

<a id="sym-1058075"></a>

## FMaterialEditor::NotifyPreChange

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 935 · prototype

```
void FMaterialEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057764)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-1058076"></a>

## FMaterialEditor::NotifyPostChange

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 936 · prototype

```
void FMaterialEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057765)

<a id="sym-1058077"></a>

## FMaterialEditor::SetMaterialDirty

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 939 · function

```
void FMaterialEditor::SetMaterialDirty()
```

Выполняет присваивание bMaterialDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 939–939

```
939 Записывает в bMaterialDirty значение true
```

<a id="sym-1058078"></a>

## FMaterialEditor::ToggleCollapsed

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 942 · prototype

```
void FMaterialEditor::ToggleCollapsed(UMaterialExpression * MaterialExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057766)

Комментарий исходника

```
Toggles the collapsed flag of a Material Expression and updates preview
```

<a id="sym-1058079"></a>

## FMaterialEditor::RefreshExpressionPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 948 · prototype

```
void FMaterialEditor::RefreshExpressionPreviews(bool bForceRefreshAll=false)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057767)

Комментарий исходника

```
Refreshes material expression previews.  Refreshes all previews if bAlwaysRefreshAllPreviews is true.
Otherwise, refreshes only those previews that have a bRealtimePreview of true.
```

<a id="sym-1058080"></a>

## FMaterialEditor::RefreshGraphFromOriginal

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 950 · prototype

```
void FMaterialEditor::RefreshGraphFromOriginal()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057795)

<a id="sym-1058081"></a>

## FMaterialEditor::RefreshExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 958 · prototype

```
void FMaterialEditor::RefreshExpressionPreview(UMaterialExpression * MaterialExpression,bool bRecompile)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057768)

Комментарий исходника

```
Refreshes the preview for the specified material expression.  Does nothing if the specified expression
has a bRealtimePreview of false.

@param	MaterialExpression		The material expression to update.
```

<a id="sym-1058082"></a>

## FMaterialEditor::GetExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 963 · prototype

```
FMatExpressionPreview * FMaterialEditor::GetExpressionPreview(UMaterialExpression * MaterialExpression,bool & bNewlyCreated)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057769)

Комментарий исходника

```
Returns the expression preview for the specified material expression.
```

<a id="sym-1058083"></a>

## FMaterialEditor::OnColorPickerCommitted

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 967 · prototype

```
void FMaterialEditor::OnColorPickerCommitted(FLinearColor LinearColor,TWeakObjectPtr<UObject> ColorPickerObject)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057770)

Комментарий исходника

```
Called whenever the color picker is used and accepted.
```

<a id="sym-1058084"></a>

## FMaterialEditor::CreateGraphEditorWidget

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 970 · prototype

```
TSharedRef<class SGraphEditor> FMaterialEditor::CreateGraphEditorWidget(TSharedRef<class FTabInfo> InTabInfo,class UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057771)

Комментарий исходника

```
Create new graph editor widget
```

<a id="sym-1058085"></a>

## FMaterialEditor::GetGraphAppearance

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 973 · prototype

```
FGraphAppearanceInfo FMaterialEditor::GetGraphAppearance() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057772)

Комментарий исходника

```
Gets the current Material Graph's appearance
```

<a id="sym-1058086"></a>

## FMaterialEditor::GetSelectionRelatedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 976 · prototype

```
TArray<UMaterialGraphNode * > FMaterialEditor::GetSelectionRelatedNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057773)

Комментарий исходника

```
Gets the upstream and downstream nodes related to the current selection. *
```

<a id="sym-1058087"></a>

## FMaterialEditor::CleanUnusedExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 981 · prototype

```
void FMaterialEditor::CleanUnusedExpressions()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057776)

Комментарий исходника

```
Deletes any disconnected material expressions.
```

<a id="sym-1058088"></a>

## FMaterialEditor::FixupMismatchedSamplerExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 986 · prototype

```
void FMaterialEditor::FixupMismatchedSamplerExpressions()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057777)

Комментарий исходника

```
Fixes up the samplers for all broken texture sample expressions.
```

<a id="sym-1058089"></a>

## FMaterialEditor::OnWorldCleanup

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 991 · prototype

```
void FMaterialEditor::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057778)

Комментарий исходника

```
Cleans up any referenced resources.
```

<a id="sym-1058090"></a>

## FMaterialEditor::OnPostWorldCleanup

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 996 · prototype

```
void FMaterialEditor::OnPostWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057779)

Комментарий исходника

```
Refreshes editor after world cleanup.
```

<a id="sym-1058091"></a>

## FMaterialEditor::DeepCopyExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1006 · prototype

```
void FMaterialEditor::DeepCopyExpressions(UMaterialGraph * CopyGraph,UMaterialExpression * NewSubgraphExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057774)

Комментарий исходника

```
Perform a deep copy of all expressions within the given graph.

@param	CopyGraph, graph whose expression's need a deep copy
@param	NewSubgraphExpression, material expression that will be used as the subgraph expression for all
		deep copied expressions, and will become the graph's new subgraph expression
```

<a id="sym-1058092"></a>

## FMaterialEditor::CheckExpressionRemovalWarnings

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1015 · prototype

```
bool FMaterialEditor::CheckExpressionRemovalWarnings(const TArray<UEdGraphNode * > & NodesToRemove)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057780)

Комментарий исходника

```
Displays a warning message to the user if the expressions to remove would cause any issues

@param NodesToRemove The expression nodes we wish to remove

@return Whether the user agrees to remove these expressions
```

<a id="sym-1058093"></a>

## FMaterialEditor::RemoveSelectedExpressionFromFavorites

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1018 · prototype

```
void FMaterialEditor::RemoveSelectedExpressionFromFavorites()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057781)

Комментарий исходника

```
Removes the selected expression from the favorites list.
```

<a id="sym-1058094"></a>

## FMaterialEditor::AddSelectedExpressionToFavorites

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1020 · prototype

```
void FMaterialEditor::AddSelectedExpressionToFavorites()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057782)

Комментарий исходника

```
Adds the selected expression to the favorites list.
```

<a id="sym-1058095"></a>

## FMaterialEditor::SetEditorInstanceForWidgets

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1023 · prototype

```
void FMaterialEditor::SetEditorInstanceForWidgets() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057783)

Комментарий исходника

```
Updates internal material editor widgets
```

<a id="sym-1058096"></a>

## FMaterialEditor::JumpToNodeByGuid

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1026 · prototype

```
void FMaterialEditor::JumpToNodeByGuid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057784)

Комментарий исходника

```
Jumps to and selects the node corresponding to the given guid, even if it exists in another asset.
```

<a id="sym-1058097"></a>

## FMaterialEditor::SpawnTab_Preview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1029 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057685)

<a id="sym-1058098"></a>

## FMaterialEditor::SpawnTab_MaterialProperties

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1030 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_MaterialProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057686)

<a id="sym-1058099"></a>

## FMaterialEditor::SpawnTab_Palette

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1031 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Palette(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057687)

<a id="sym-1058100"></a>

## FMaterialEditor::SpawnTab_NamedReroutes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1032 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_NamedReroutes(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057688)

<a id="sym-1058101"></a>

## FMaterialEditor::SpawnTab_Find

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1033 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Find(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057689)

<a id="sym-1058102"></a>

## FMaterialEditor::SpawnTab_PreviewSettings

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1034 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057690)

<a id="sym-1058103"></a>

## FMaterialEditor::SpawnTab_ParameterDefaults

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1035 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_ParameterDefaults(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057691)

<a id="sym-1058104"></a>

## FMaterialEditor::SpawnTab_CustomPrimitiveData

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1036 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_CustomPrimitiveData(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057692)

<a id="sym-1058105"></a>

## FMaterialEditor::SpawnTab_LayerProperties

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1037 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_LayerProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057693)

<a id="sym-1058106"></a>

## FMaterialEditor::SpawnTab_Substrate

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1038 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Substrate(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057694)

<a id="sym-1058107"></a>

## FMaterialEditor::SpawnTab_MaterialExpressionsOverview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1039 · prototype

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_MaterialExpressionsOverview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057695)

<a id="sym-1058108"></a>

## FMaterialEditor::OnFinishedChangingProperties

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1041 · prototype

```
void FMaterialEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1058109"></a>

## FMaterialEditor::OnGraphChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1042 · prototype

```
void FMaterialEditor::OnGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057556)

<a id="sym-1058110"></a>

## FMaterialEditor::OnFinishedChangingParametersFromOverview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1043 · prototype

```
void FMaterialEditor::OnFinishedChangingParametersFromOverview(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057557)

<a id="sym-1058111"></a>

## FMaterialEditor::OnChangeBreadCrumbGraph

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1044 · prototype

```
void FMaterialEditor::OnChangeBreadCrumbGraph(class UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057558)

<a id="sym-1058112"></a>

## FMaterialEditor::GeneratorRowsRefreshed

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1045 · prototype

```
void FMaterialEditor::GeneratorRowsRefreshed()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057559)

<a id="sym-1058113"></a>

## FMaterialEditor::UpdateGenerator

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1046 · prototype

```
void FMaterialEditor::UpdateGenerator()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057532)

<a id="sym-1058114"></a>

## FMaterialEditor::NavigateTab

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 1047 · prototype

```
void FMaterialEditor::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057533)

<a id="sym-1058115"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/MaterialEditor/Private/MaterialEditorActions.cpp, строка 27 · function

```
UE_DEFINE_TCOMMANDS(FMaterialEditorCommands)
```

Границы Ctags · строки 27–108

```
31 Вызывает UI_COMMAND( Apply, "Apply", "Apply changes to original material and its use in the world.", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND( Flatten, "Flatten", "Flatten the material to a texture for mobile devices.", EUserInterfaceActionType::Button, FInputChord() )
34 Вызывает UI_COMMAND( ShowAllMaterialParameters, "Show Inactive", "Show the material instance parameters currently hidden behind static switches.", EUserInterfaceActionType::ToggleButton, FInputChord() )
36 Вызывает UI_COMMAND( SetCylinderPreview, "Cylinder", "Sets the preview mesh to a cylinder primitive.", EUserInterfaceActionType::RadioButton, FInputChord() )
37 Вызывает UI_COMMAND( SetSpherePreview, "Sphere", "Sets the preview mesh to a sphere primitive.", EUserInterfaceActionType::RadioButton, FInputChord() )
38 Вызывает UI_COMMAND( SetPlanePreview, "Plane", "Sets the preview mesh to a plane primitive.", EUserInterfaceActionType::RadioButton, FInputChord() )
39 Вызывает UI_COMMAND( SetCubePreview, "Cube", "Sets the preview mesh to a cube primitive.", EUserInterfaceActionType::RadioButton, FInputChord() )
40 Вызывает UI_COMMAND( SetShaderBallPreview, "ShaderBall", "Sets the preview mesh to a shader ball primitive.", EUserInterfaceActionType::RadioButton, FInputChord() )
41 Вызывает UI_COMMAND( SetPreviewMeshFromSelection, "Mesh", "Sets the preview mesh based on the current content browser selection.", EUserInterfaceActionType::RadioButton, FInputChord() )
42 Вызывает UI_COMMAND( SelectPreviewMeshMaterialSlots, "Mesh Slots", "Sets the preview mesh slots to apply the material to.", EUserInterfaceActionType::RadioButton, FInputChord() )
43 Вызывает UI_COMMAND( TogglePreviewBackground, "Background", "Toggles the preview pane's background.", EUserInterfaceActionType::ToggleButton, FInputChord() )
45 Вызывает UI_COMMAND( CameraHome, "Home", "Goes home on the canvas.", EUserInterfaceActionType::Button, FInputChord() )
46 Вызывает UI_COMMAND( CleanUnusedExpressions, "Clean Up", "Cleans up any unused Expressions.", EUserInterfaceActionType::Button, FInputChord() )
47 Вызывает UI_COMMAND( FixupMismatchedSamplers, "Fixup mismatched samplers", "Automatically fixes all texture samplers with the wrong type for their texture.", EUserInterfaceActionType::Button, FInputChord())
48 Вызывает UI_COMMAND( ShowHideConnectors, "Hide Unconnected Pins", "Hides all pins with no connections", EUserInterfaceActionType::ToggleButton, FInputChord())
49 Вызывает UI_COMMAND( ToggleLivePreview, "Preview Material", "Toggles real time update of the preview material.", EUserInterfaceActionType::ToggleButton, FInputChord())
50 Вызывает UI_COMMAND( ToggleRealtimeExpressions, "Realtime Nodes", "Nodes impacted by time-based functions such as panners, etc. will update realtime.", EUserInterfaceActionType::ToggleButton, FInputChord() )
51 Вызывает UI_COMMAND( AlwaysRefreshAllPreviews, "All Node Previews", "All node previews are updated upon any change to the graph.", EUserInterfaceActionType::ToggleButton, FInputChord() )
52 Вызывает UI_COMMAND( ToggleMaterialStats, "Stats", "Toggles displaying of the material's stats.", EUserInterfaceActionType::ToggleButton, FInputChord())
53 Вызывает UI_COMMAND( TogglePlatformStats, "Platform Stats", "Toggles the window that shows material stats and compilation errors for multiple platforms.", EUserInterfaceActionType::ToggleButton, FInputChord() )
54 Вызывает UI_COMMAND( ToggleHideUnrelatedNodes, "Hide Unrelated", "Toggles hiding nodes which are unrelated to the selected nodes automatically.", EUserInterfaceActionType::ToggleButton, FInputChord() )
55 Вызывает UI_COMMAND( NewComment, "New Comment", "Creates a new comment node.", EUserInterfaceActionType::Button, FInputChord() )
56 Вызывает UI_COMMAND( MatertialPasteHere, "Paste Here", "Pastes copied items at this location.", EUserInterfaceActionType::Button, FInputChord() )
57 Вызывает UI_COMMAND( UseCurrentTexture, "Use Current Texture", "Uses the current texture selected in the content browser.", EUserInterfaceActionType::Button, FInputChord() )
58 Вызывает UI_COMMAND( ConvertObjects, "Convert to Parameter", "Converts the objects to parameters.", EUserInterfaceActionType::Button, FInputChord() )
59 Вызывает UI_COMMAND( PromoteToDouble, "Promote to Double", "Converts the parameters to double precision.", EUserInterfaceActionType::Button, FInputChord())
60 Вызывает UI_COMMAND( PromoteToFloat, "Promote to Float", "Converts the parameters to float precision.", EUserInterfaceActionType::Button, FInputChord())
61 Вызывает UI_COMMAND( ConvertToConstant, "Convert to Constant", "Converts the parameters to constants.", EUserInterfaceActionType::Button, FInputChord() )
62 Вызывает UI_COMMAND( SelectNamedRerouteDeclaration, "Select Named Reroute Declaration", "Select this named reroute's declaration node.", EUserInterfaceActionType::Button, FInputChord() )
63 Вызывает UI_COMMAND( SelectNamedRerouteUsages, "Select Named Reroute Usages", "Select this named reroute's usage nodes.", EUserInterfaceActionType::Button, FInputChord() )
64 Вызывает UI_COMMAND( CreateRerouteUsageFromDeclaration, "Create Reroute Usage", "Create Reroute Usage From Declaration.", EUserInterfaceActionType::Button, FInputChord() )
65 Вызывает UI_COMMAND( ConvertRerouteToNamedReroute, "Convert to Named Reroute", "Replace this reroute with a named reroute.", EUserInterfaceActionType::Button, FInputChord() )
66 Вызывает UI_COMMAND( ConvertNamedRerouteToReroute, "Convert to Reroute", "Replace this named reroute with an (unnamed) reroute node.", EUserInterfaceActionType::Button, FInputChord() )
67 Вызывает UI_COMMAND( ConvertToTextureObjects, "Convert to Texture Object", "Converts the objects to texture objects.", EUserInterfaceActionType::Button, FInputChord() )
68 Вызывает UI_COMMAND( ConvertToTextureSamples, "Convert to Texture Sample", "Converts the objects to texture samples.", EUserInterfaceActionType::Button, FInputChord() )
69 Вызывает UI_COMMAND( StopPreviewNode, "Stop Previewing Node", "Stops the preview viewport from previewing this node", EUserInterfaceActionType::Button, FInputChord() )
70 Вызывает UI_COMMAND( StartPreviewNode, "Start Previewing Node", "Makes the preview viewport start previewing this node", EUserInterfaceActionType::Button, FInputChord() )
71 Вызывает UI_COMMAND(PreviewHoveredNode, "Preview Hovered Node", "Previews the currently-hovered node", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::SpaceBar) )
72 Вызывает UI_COMMAND( EnableRealtimePreviewNode, "Enable Realtime Preview", "Enables realtime previewing of this expression node", EUserInterfaceActionType::Button, FInputChord() )
73 Вызывает UI_COMMAND( DisableRealtimePreviewNode, "Disable Realtime Preview", "Disables realtime previewing of this expression node", EUserInterfaceActionType::Button, FInputChord() )
74 Вызывает UI_COMMAND( BreakAllLinks, "Break All Links", "Breaks all links leading out of this node.", EUserInterfaceActionType::Button, FInputChord() )
75 Вызывает UI_COMMAND( DuplicateObjects, "Duplicate Object(s)", "Duplicates the selected objects.", EUserInterfaceActionType::Button, FInputChord() )
76 Вызывает UI_COMMAND( DeleteObjects, "Delete Object(s)", "Deletes the selected objects.", EUserInterfaceActionType::Button, FInputChord() )
77 Вызывает UI_COMMAND( SelectDownstreamNodes, "Select Downstream Nodes", "Selects all nodes that use this node's outgoing links.", EUserInterfaceActionType::Button, FInputChord() )
78 Вызывает UI_COMMAND( SelectUpstreamNodes, "Select Upstream Nodes", "Selects all nodes that feed links into this node.", EUserInterfaceActionType::Button, FInputChord() )
79 Вызывает UI_COMMAND( RemoveFromFavorites, "Remove From Favorites", "Removes this expression from your favorites.", EUserInterfaceActionType::Button, FInputChord() )
80 Вызывает UI_COMMAND( AddToFavorites, "Add To Favorites", "Adds this expression to your favorites.", EUserInterfaceActionType::Button, FInputChord() )
81 Вызывает UI_COMMAND( BreakLink, "Break Link", "Deletes this link.", EUserInterfaceActionType::Button, FInputChord() )
82 Вызывает UI_COMMAND( ForceRefreshPreviews, "Force Refresh Previews", "Forces a refresh of all previews", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar) )
83 Вызывает UI_COMMAND( CreateComponentMaskNode, "Create ComponentMask Node", "Creates a ComponentMask node at the current cursor position.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::C))
84 Вызывает UI_COMMAND( FindInMaterial, "Search", "Finds expressions and comments in the current Material", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
87 Вызывает UI_COMMAND( PromoteToParameter, "Promote to Parameter", "Promote selected Pin to parameter of pin type", EUserInterfaceActionType::Button, FInputChord())
88 Вызывает UI_COMMAND( ResetToDefault, "Reset Pin to Default Value", "Reset pin value to default for that type", EUserInterfaceActionType::Button, FInputChord())
89 Вызывает UI_COMMAND(DeletePin, "Delete Pin", "Delete Selected Pin", EUserInterfaceActionType::Button, FInputChord())
92 Вызывает UI_COMMAND( CreateSlabNode, "Create Slab Node", "Create a Slab Node linked to the pin", EUserInterfaceActionType::Button, FInputChord())
93 Вызывает UI_COMMAND( CreateHorizontalMixNode, "Create Horizontal Mix Node", "Create a Horizontal Mix Node linked to the pin", EUserInterfaceActionType::Button, FInputChord())
94 Вызывает UI_COMMAND( CreateVerticalLayerNode, "Create Vertical Layer Node", "Create a Vertical Layer Node linked to the pin", EUserInterfaceActionType::Button, FInputChord())
95 Вызывает UI_COMMAND( CreateWeightNode, "Create Weight Node", "Create a Weight Node linked to the pin", EUserInterfaceActionType::Button, FInputChord())
96 Вызывает UI_COMMAND( CreateSelectNode, "Create Select Node", "Create a Select Node linked to the pin", EUserInterfaceActionType::Button, FInputChord())
98 Вызывает UI_COMMAND(QualityLevel_All, "All", "Sets node preview to show all quality levels.)", EUserInterfaceActionType::RadioButton, FInputChord())
99 Вызывает UI_COMMAND(QualityLevel_Epic, "Epic", "Sets node preview to Epic quality.", EUserInterfaceActionType::RadioButton, FInputChord())
100 Вызывает UI_COMMAND(QualityLevel_High, "High", "Sets node preview to high quality.", EUserInterfaceActionType::RadioButton, FInputChord())
101 Вызывает UI_COMMAND(QualityLevel_Medium, "Medium", "Sets node preview to medium quality.", EUserInterfaceActionType::RadioButton, FInputChord())
102 Вызывает UI_COMMAND(QualityLevel_Low, "Low", "Sets node preview to low quality.", EUserInterfaceActionType::RadioButton, FInputChord())
104 Вызывает UI_COMMAND(FeatureLevel_All, "All", "Sets node preview to show all feature levels.", EUserInterfaceActionType::RadioButton, FInputChord())
105 Вызывает UI_COMMAND(FeatureLevel_Mobile, "Mobile", "Sets node preview to show the Mobile feature level.", EUserInterfaceActionType::RadioButton, FInputChord())
106 Вызывает UI_COMMAND(FeatureLevel_SM5, "SM5", "Sets node preview to show the SM5 feature level.", EUserInterfaceActionType::RadioButton, FInputChord())
107 Вызывает UI_COMMAND(FeatureLevel_SM6, "SM6", "Sets node preview to show the SM6 feature level.", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-1058116"></a>

## FExpressionSpawnInfo::GetAction

Source/Editor/MaterialEditor/Private/MaterialEditorActions.cpp, строка 113 · function

```
TSharedPtr<FEdGraphSchemaAction> FExpressionSpawnInfo::GetAction(UEdGraph * InDestGraph)
```

AST · строки 113–125

```
115 Если (MaterialExpressionClass == UMaterialExpressionComment::StaticClass())
117   Возвращает MakeShareable(new FMaterialGraphSchemaAction_NewComment)
119 Иначе
121   Объявляет — TSharedPtr<FMaterialGraphSchemaAction_NewNode> NewNodeAction(new FMaterialGraphSchemaAction_NewNode);
122   Записывает в NewNodeAction->MaterialExpressionClass значение MaterialExpressionClass
123   Возвращает NewNodeAction
```

<a id="sym-1058117"></a>

## FMaterialEditorSpawnNodeCommands::RegisterCommands

Source/Editor/MaterialEditor/Private/MaterialEditorActions.cpp, строка 130 · function

```
void FMaterialEditorSpawnNodeCommands::RegisterCommands()
```

AST · строки 130–194

```
132 Объявляет — const FString ConfigSection = TEXT("MaterialEditorSpawnNodes");
133 Объявляет — const FString SettingName = TEXT("Node");
134 Объявляет — TArray< FString > NodeSpawns;
135 Вызывает GConfig->GetArray(*ConfigSection, *SettingName, NodeSpawns, GEditorPerProjectIni)
137 Цикл — for(int32 x = 0; x < NodeSpawns.Num(); ++x)
139   Объявляет — FString ClassName;
140   Если (!FParse::Value(*NodeSpawns[x], TEXT("Class="), ClassName))
143     Переходит к следующей итерации — continue;
146   Объявляет — FString CommandLabel;
147   Объявляет — UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName, EFindFirstObjectOptions::ExactClass);
148   Объявляет — TSharedPtr< FExpressionSpawnInfo > InfoPtr;
150   Если (FoundClass && FoundClass->IsChildOf(UMaterialExpression::StaticClass()))
153     Записывает в CommandLabel значение FoundClass->GetName()
155     Записывает в InfoPtr значение MakeShareable(new FExpressionSpawnInfo(FoundClass))
159   Если (InfoPtr.IsValid())
161     Объявляет — TSharedPtr< FUICommandInfo > CommandInfo;
163     Объявляет — FKey Key;
164     Объявляет — bool bShift = false;
165     Объявляет — bool bCtrl = false;
166     Объявляет — bool bAlt = false;
169     Объявляет — FString KeyString;
170     Если ( FParse::Value(*NodeSpawns[x], TEXT("Key="), KeyString) )
172       Записывает в Key значение *KeyString
175     Если ( Key.IsValid() )
177       Вызывает FParse::Bool(*NodeSpawns[x], TEXT("Shift="), bShift)
178       Вызывает FParse::Bool(*NodeSpawns[x], TEXT("Alt="), bAlt)
179       Вызывает FParse::Bool(*NodeSpawns[x], TEXT("Ctrl="), bCtrl)
182     Объявляет — FInputChord Chord(Key, EModifierKey::FromBools(bCtrl, bAlt, bShift, false));
184     Объявляет — const FText CommandLabelText = FText::FromString( CommandLabel );
185     Объявляет — const FText Description = FText::Format( NSLOCTEXT("MaterialEditor", "NodeSpawnDescription", "Hold down the bound keys and left click in the graph panel to spawn a {0} node."), CommandLabelText);
187     Вызывает FUICommandInfo::MakeCommandInfo( this->AsShared(), CommandInfo, FName(*NodeSpawns[x]), CommandLabelText, Description, FSlateIcon(FAppStyle::GetAppStyleSetName(), *FString::Printf(TEXT("%s.%s"), *this->GetContextName().ToString(), *NodeSpawns[x])), EUserInterfaceActionType::Button, Chord )
189     Записывает в InfoPtr->CommandInfo значение CommandInfo
191     Вызывает NodeCommands.Add(InfoPtr)
```

<a id="sym-1058118"></a>

## FMaterialEditorSpawnNodeCommands::GetGraphActionByChord

Source/Editor/MaterialEditor/Private/MaterialEditorActions.cpp, строка 196 · function

```
TSharedPtr<FEdGraphSchemaAction> FMaterialEditorSpawnNodeCommands::GetGraphActionByChord(FInputChord & InChord,UEdGraph * InDestGraph) const
```

AST · строки 196–210

```
198 Если (InChord.IsValidChord())
200   Цикл — for(int32 x = 0; x < NodeCommands.Num(); ++x)
202     Если (NodeCommands[x]->CommandInfo->HasActiveChord(InChord))
204       Возвращает NodeCommands[x]->GetAction(InDestGraph)
209 Возвращает TSharedPtr< FEdGraphSchemaAction >()
```

<a id="sym-1058119"></a>

## FMaterialEditorSpawnNodeCommands::GetChordByClass

Source/Editor/MaterialEditor/Private/MaterialEditorActions.cpp, строка 212 · function

```
const TSharedPtr<const FInputChord> FMaterialEditorSpawnNodeCommands::GetChordByClass(UClass * MaterialExpressionClass) const
```

AST · строки 212–224

```
214 Цикл — for(int32 Index = 0; Index < NodeCommands.Num(); ++Index)
216   Если (NodeCommands[Index]->GetClass() == MaterialExpressionClass && NodeCommands[Index]->CommandInfo->GetFirstValidChord()->IsValidChord())
219     Возвращает NodeCommands[Index]->CommandInfo->GetFirstValidChord()
223 Возвращает TSharedPtr< const FInputChord >()
```

<a id="sym-1058120"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MaterialEditor/Private/MaterialEditorDelegates.h, строка 10 · prototype

```
DECLARE_DELEGATE_OneParam(FSelectMaterialNode,const FGuid & InNodeGuid)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FSelectMaterialNode,const FGuid & InNodeGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1058121"></a>

## UpdateBlendModeEnum

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 66 · function

```
void UpdateBlendModeEnum()
```

AST · строки 66–99

```
68 Объявляет — UEnum* BlendModeEnum = StaticEnum<EBlendMode>();
69 Если (Substrate::IsSubstrateEnabled())
72   Вызывает BlendModeEnum->SetMetaData(TEXT("DisplayName"), TEXT("TranslucentGreyTransmittance"), BLEND_Translucent)
75   Вызывает BlendModeEnum->SetMetaData(TEXT("DisplayName"), TEXT("ColoredTransmittanceOnly"), BLEND_Modulate)
78   Вызывает BlendModeEnum->SetMetaData(TEXT("DisplayName"), TEXT("TranslucentColoredTransmittance"), BLEND_TranslucentColoredTransmittance)
80   Объявляет — static const FString ToolTipName = TEXT("ToolTip");
81   Объявляет — static const FString TranslucentToolTip = TEXT("Translucent surface accounting for coverage. Colored transmittance over the background is not possible and will be converted to grey scale transmittance.\nThis is the same as the legacy \"Translucent\" blend mode.");
82   Объявляет — static const FString ModulateToolTip = TEXT("Surface where only transmittance is applied over the background.\nThis is similar to the legacy \"Modulate\" blend mode.");
83   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, TEXT("Opaque surface"), BLEND_Opaque)
84   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, TEXT("Masked opaque surface, visible only when opacity is greater than the OpacityMaskClipValue from the material."), BLEND_Masked)
85   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, *TranslucentToolTip, BLEND_Translucent)
86   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, TEXT("Surface where only emissive and coverage are accounted for."), BLEND_Additive)
87   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, *ModulateToolTip, BLEND_Modulate)
88   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, TEXT("Translucent surface for which the throughput over the background can be overriden independently from the material itself."), BLEND_AlphaComposite)
89   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, TEXT("Alpha hold out blend mode use to punch holes in translucent surfaces."), BLEND_AlphaHoldout)
90   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, TEXT("Translucent surface accounting for coverage as well as colored transmittance over the background.\nThis is similar to the legacy \"ThinTranslucent\" shading model."), BLEND_TranslucentColoredTransmittance)
91   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, *TranslucentToolTip, BLEND_TranslucentGreyTransmittance)
92   Вызывает BlendModeEnum->SetMetaData(*ToolTipName, *ModulateToolTip, BLEND_ColoredTransmittanceOnly)
94 Иначе
97   Вызывает BlendModeEnum->SetMetaData(TEXT("Hidden"), TEXT("True"), BLEND_TranslucentColoredTransmittance)
```

<a id="sym-1058122"></a>

## FMaterialExpressionParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 101 · function

```
TSharedRef<IDetailCustomization> FMaterialExpressionParameterDetails::MakeInstance(FOnCollectParameterGroups InCollectGroupsDelegate)
```

AST · строки 101–104

```
103 Возвращает MakeShareable( new FMaterialExpressionParameterDetails(InCollectGroupsDelegate) )
```

<a id="sym-1058123"></a>

## FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 106 · function

```
FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails(FOnCollectParameterGroups InCollectGroupsDelegate)
```

AST · строки 106–109

```
107 Инициализирует — : CollectGroupsDelegate(InCollectGroupsDelegate)
108 Пустое тело функции.
```

<a id="sym-1058124"></a>

## FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 111 · function

```
FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1058125"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 115 · function

```
void FMaterialExpressionParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 115–555

```
118 Объявляет — FName DefaultCategory = NAME_None;
119 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory( DefaultCategory );
121 Объявляет — TArray< TWeakObjectPtr<UObject> > Objects;
122 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
124 Вызывает DefaultValueHandles.Reset()
125 Вызывает ScalarParameterObjects.Reset()
127 Объявляет — const FName MaterialExpressionCategory = TEXT("MaterialExpression");
128 Объявляет — IDetailCategoryBuilder& ExpressionCategory = DetailLayout.EditCategory(MaterialExpressionCategory);
130 Перебор — for (const auto& WeakObjectPtr : Objects)
132   Объявляет — UObject* Object = WeakObjectPtr.Get();
134   Объявляет — UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(Object);
136   Если (ScalarParameter)
139     Вызывает ScalarParameterObjects.Emplace(WeakObjectPtr)
141     Объявляет — TSharedPtr<IPropertyHandle> DefaultValueHandle = DetailLayout.GetProperty("DefaultValue", UMaterialExpressionScalarParameter::StaticClass());
142     Вызывает DefaultValueHandles.Emplace(DefaultValueHandle)
144     Если (DefaultValueHandle.IsValid() && DefaultValueHandle->IsValidHandle())
146       Если (!ScalarParameter->bUseCustomPrimitiveData && ScalarParameter->ControlType == EMaterialScalarParameterControlType::Enumeration && !ScalarParameter->Enumeration.IsNull())
149         Объявляет — IDetailPropertyRow& PropertyRow = *DetailLayout.EditDefaultProperty(DefaultValueHandle);
150         Операция — PropertyRow.CustomWidget() .NameContent() [ DefaultValueHandle->CreatePropertyNameWidget() ] .ValueContent() [ FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget(ScalarParameter->Enumeration, DefaultValueHandle) ]
162     Объявляет — TSharedPtr<IPropertyHandle> SliderMinHandle = DetailLayout.GetProperty("SliderMin", UMaterialExpressionScalarParameter::StaticClass());
164     Если (SliderMinHandle.IsValid() && SliderMinHandle->IsValidHandle())
167       Объявляет — FSimpleDelegate OnSliderMinMaxEditedDelegate = FSimpleDelegate::CreateSP(this, &FMaterialExpressionParameterDetails::OnSliderMinMaxEdited);
168       Вызывает SliderMinHandle->SetOnPropertyValueChanged(OnSliderMinMaxEditedDelegate)
171     Объявляет — TSharedPtr<IPropertyHandle> SliderMaxHandle = DetailLayout.GetProperty("SliderMax", UMaterialExpressionScalarParameter::StaticClass());
173     Если (SliderMaxHandle.IsValid() && SliderMaxHandle->IsValidHandle())
175       Объявляет — FSimpleDelegate OnSliderMinMaxEditedDelegate = FSimpleDelegate::CreateSP(this, &FMaterialExpressionParameterDetails::OnSliderMinMaxEdited);
176       Вызывает SliderMaxHandle->SetOnPropertyValueChanged(OnSliderMinMaxEditedDelegate)
179     Вызывает OnSliderMinMaxEdited()
182     Объявляет — auto ForceRefresh = FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); });
184     Объявляет — TSharedPtr<IPropertyHandle> ControlTypeHandle = DetailLayout.GetProperty("ControlType", UMaterialExpressionScalarParameter::StaticClass());
185     Если (ControlTypeHandle.IsValid() && ControlTypeHandle->IsValidHandle())
187       Вызывает ControlTypeHandle->SetOnPropertyValueChanged(ForceRefresh)
190     Объявляет — TSharedPtr<IPropertyHandle> EnumerationHandle = DetailLayout.GetProperty("Enumeration", UMaterialExpressionScalarParameter::StaticClass());
191     Если (EnumerationHandle.IsValid() && EnumerationHandle->IsValidHandle())
193       Вызывает EnumerationHandle->SetOnPropertyValueChanged(ForceRefresh)
196     Объявляет — TSharedPtr<IPropertyHandle> UseCustomPrimitiveDataPropertyHandle = DetailLayout.GetProperty("bUseCustomPrimitiveData", UMaterialExpressionScalarParameter::StaticClass());
197     Если (UseCustomPrimitiveDataPropertyHandle.IsValid() && UseCustomPrimitiveDataPropertyHandle->IsValidHandle())
199       Вызывает UseCustomPrimitiveDataPropertyHandle->SetOnPropertyValueChanged(ForceRefresh)
202     Если (ScalarParameter->IsUsedAsAtlasPosition())
204       Объявляет — UMaterialExpressionCurveAtlasRowParameter* ColorCurveParameter = Cast<UMaterialExpressionCurveAtlasRowParameter>(ScalarParameter);
205       Объявляет — TSharedPtr<IPropertyHandle> CurveHandle = DetailLayout.GetProperty("Curve", UMaterialExpressionCurveAtlasRowParameter::StaticClass());
206       Если (CurveHandle.IsValid() && CurveHandle->IsValidHandle())
208         Объявляет — const FName AtlasCategoryName = TEXT("MaterialExpressionCurveAtlasRowParameter");
209         Объявляет — IDetailCategoryBuilder& AtlasCategory = DetailLayout.EditCategory(AtlasCategoryName);
210         Объявляет — TSoftObjectPtr<UCurveLinearColorAtlas> Atlas = TSoftObjectPtr<UCurveLinearColorAtlas>(FSoftObjectPath(ColorCurveParameter->Atlas->GetPathName()));
211         Вызывает CurveHandle->MarkHiddenByCustomization()
212         Операция — AtlasCategory.AddCustomRow(CurveHandle->GetPropertyDisplayName()) .NameContent() [ SNew(STextBlock) .Text(CurveHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(400.0f) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(CurveHandle) .AllowedClass(UCurveLinearColor::StaticClass()) .NewAssetFactories(TArray<UFactory*>()) .DisplayThumbnail(true) .ThumbnailPool(DetailLayout.GetThumbnailPool()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateStatic(&FMaterialPropertyHelpers::OnShouldFilterCurveAsset, Atlas)) .OnShouldSetAsset(FOnShouldSetAsset::CreateStatic(&FMaterialPropertyHelpers::OnShouldSetCurveAsset, Atlas)) ]
234         Объявляет — TSharedPtr<IPropertyHandle> AtlasHandle = DetailLayout.GetProperty("Atlas", UMaterialExpressionCurveAtlasRowParameter::StaticClass());
235         Если (AtlasHandle.IsValid() && AtlasHandle->IsValidHandle())
237           Вызывает AtlasHandle->SetOnPropertyValueChanged(ForceRefresh)
242       Вызывает DetailLayout.HideCategory(NAME_UI)
243       Вызывает DetailLayout.HideCategory(TEXT("CustomPrimitiveData"))
246     Если (ScalarParameter->bUseCustomPrimitiveData)
248       Вызывает DetailLayout.HideCategory(MaterialExpressionCategory)
249       Вызывает DetailLayout.HideCategory(NAME_UI)
253   Объявляет — UMaterialExpressionVectorParameter* VectorParameter = Cast<UMaterialExpressionVectorParameter>(Object);
255   Если (VectorParameter)
257     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty("bUseCustomPrimitiveData", UMaterialExpressionVectorParameter::StaticClass());
258     Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
261       Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
267     Объявляет — TSharedPtr<IPropertyHandle> ChannelHandle = DetailLayout.GetProperty("ChannelNames", UMaterialExpressionVectorParameter::StaticClass());
268     Объявляет — TSharedPtr<IPropertyHandle> ValueHandle = DetailLayout.GetProperty("DefaultValue", UMaterialExpressionVectorParameter::StaticClass());
269     Если (ChannelHandle.IsValid() && ChannelHandle->IsValidHandle())
271       Объявляет — static const FName Red("R");
272       Объявляет — static const FName Green("G");
273       Объявляет — static const FName Blue("B");
274       Объявляет — static const FName Alpha("A");
276       Вызывает ChannelHandle->GetChildHandle(Red)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
281       Вызывает ChannelHandle->GetChildHandle(Green)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
286       Вызывает ChannelHandle->GetChildHandle(Blue)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
291       Вызывает ChannelHandle->GetChildHandle(Alpha)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
298     Если (VectorParameter->bUseCustomPrimitiveData)
300       Вызывает DetailLayout.HideCategory(TEXT("MaterialExpressionVectorParameter"))
301       Вызывает DetailLayout.HideCategory(MaterialExpressionCategory)
304     Если (ValueHandle.IsValid() && ValueHandle->IsValidHandle() && !VectorParameter->IsUsedAsChannelMask())
306       Объявляет — static const FName Red("R");
307       Объявляет — static const FName Green("G");
308       Объявляет — static const FName Blue("B");
309       Объявляет — static const FName Alpha("A");
310       Если (!VectorParameter->ChannelNames.R.IsEmpty())
312         Вызывает ValueHandle->GetChildHandle(Red)->SetPropertyDisplayName(VectorParameter->ChannelNames.R)
314       Если (!VectorParameter->ChannelNames.G.IsEmpty())
316         Вызывает ValueHandle->GetChildHandle(Green)->SetPropertyDisplayName(VectorParameter->ChannelNames.G)
318       Если (!VectorParameter->ChannelNames.B.IsEmpty())
320         Вызывает ValueHandle->GetChildHandle(Blue)->SetPropertyDisplayName(VectorParameter->ChannelNames.B)
322       Если (!VectorParameter->ChannelNames.A.IsEmpty())
324         Вызывает ValueHandle->GetChildHandle(Alpha)->SetPropertyDisplayName(VectorParameter->ChannelNames.A)
328     Если (VectorParameter->IsUsedAsChannelMask())
330       Объявляет — TSharedPtr<IPropertyHandle> ChannelNameHandle = DetailLayout.GetProperty("ChannelNames", UMaterialExpressionVectorParameter::StaticClass());
331       Вызывает ChannelNameHandle->MarkHiddenByCustomization()
335   Объявляет — UMaterialExpressionTextureSampleParameter* TextureParameter = Cast<UMaterialExpressionTextureSampleParameter>(Object);
337   Если (TextureParameter)
339     Объявляет — TSharedPtr<IPropertyHandle> ChannelHandle = DetailLayout.GetProperty("ChannelNames", UMaterialExpressionTextureSampleParameter::StaticClass());
340     Объявляет — TSharedPtr<IPropertyHandle> ValueHandle = DetailLayout.GetProperty("Texture", UMaterialExpressionTextureBase::StaticClass());
342     Если (ChannelHandle.IsValid() && ChannelHandle->IsValidHandle())
344       Объявляет — static const FName Red("R");
345       Объявляет — static const FName Green("G");
346       Объявляет — static const FName Blue("B");
347       Объявляет — static const FName Alpha("A");
349       Вызывает ChannelHandle->GetChildHandle(Red)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
353       Вызывает ChannelHandle->GetChildHandle(Green)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
357       Вызывает ChannelHandle->GetChildHandle(Blue)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
361       Вызывает ChannelHandle->GetChildHandle(Alpha)->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); }))
367     Если (ValueHandle.IsValid() && ValueHandle->IsValidHandle())
369       Объявляет — IDetailPropertyRow& PropertyRow = *DetailLayout.EditDefaultProperty(ValueHandle);
370       Объявляет — TSharedPtr<SWidget> NameWidget;
371       Объявляет — TSharedPtr<SWidget> ValueWidget;
372       Объявляет — FDetailWidgetRow DefaultRow;
373       Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, DefaultRow)
375       Объявляет — FDetailWidgetRow &DetailWidgetRow = PropertyRow.CustomWidget();
376       Объявляет — TSharedPtr<SVerticalBox> NameVerticalBox;
377       Операция — DetailWidgetRow.NameContent() [ SAssignNew(NameVerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::FromName(TextureParameter->ParameterName)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
389       Операция — DetailWidgetRow.ValueContent() .MinDesiredWidth(DefaultRow.ValueWidget.MinWidth) .MaxDesiredWidth(DefaultRow.ValueWidget.MaxWidth) [ ValueWidget.ToSharedRef() ]
396       Объявляет — static const FName Red("R");
397       Объявляет — static const FName Green("G");
398       Объявляет — static const FName Blue("B");
399       Объявляет — static const FName Alpha("A");
401       Если (!TextureParameter->ChannelNames.R.IsEmpty())
403         Операция — NameVerticalBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0, 2.0, 4.0, 2.0) [ SNew(STextBlock) .Text(FText::FromName(Red)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(4.0, 2.0) [ SNew(STextBlock) .Text(TextureParameter->ChannelNames.R) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
424       Если (!TextureParameter->ChannelNames.G.IsEmpty())
426         Операция — NameVerticalBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20.0, 2.0, 4.0, 2.0) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(Green)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(4.0, 2.0) [ SNew(STextBlock) .Text(TextureParameter->ChannelNames.G) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
447       Если (!TextureParameter->ChannelNames.B.IsEmpty())
449         Операция — NameVerticalBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20.0, 2.0, 4.0, 2.0) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(Blue)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(4.0, 2.0) [ SNew(STextBlock) .Text(TextureParameter->ChannelNames.B) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
470       Если (!TextureParameter->ChannelNames.A.IsEmpty())
472         Операция — NameVerticalBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20.0, 2.0, 4.0, 2.0) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(Alpha)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(4.0, 2.0) [ SNew(STextBlock) .Text(TextureParameter->ChannelNames.A) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
497 Вызывает check(ScalarParameterObjects.Num() == DefaultValueHandles.Num())
499 Вызывает Category.AddProperty("ParameterName")
504 Записывает в GroupPropertyHandle значение DetailLayout.GetProperty( "Group" )
506 Объявляет — TSharedPtr<SComboButton> NewComboButton;
507 Объявляет — TSharedPtr<SEditableText> NewEditBox;
508 Объявляет — TSharedPtr<SListView<TSharedPtr<FString>>> NewListView;
510 Если (GroupPropertyHandle->IsValidHandle())
512   Вызывает GroupPropertyHandle->MarkHiddenByCustomization()
514   Вызывает PopulateGroups()
516   Операция — ExpressionCategory.AddCustomRow(GroupPropertyHandle->GetPropertyDisplayName()) .NameContent() [ SNew(STextBlock) .Text(GroupPropertyHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(NewComboButton, SComboButton) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SAssignNew(NewEditBox, SEditableText) .Text(this, &FMaterialExpressionParameterDetails::OnGetText) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .OnTextCommitted(this, &FMaterialExpressionParameterDetails::OnTextCommitted) ] .MenuContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(NewListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&GroupsSource) .OnGenerateRow(this, &FMaterialExpressionParameterDetails::MakeDetailsGroupViewWidget) .OnSelectionChanged(this, &FMaterialExpressionParameterDetails::OnSelectionChanged) ] ] ]
549   Вызывает ExpressionCategory.AddProperty("SortPriority")
552 Записывает в GroupComboButton значение NewComboButton
553 Записывает в GroupEditBox значение NewEditBox
554 Записывает в GroupListView значение NewListView
```

<a id="sym-1058126"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0102

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 182 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0102()
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [&DetailLayout]
182 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058127"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0202

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 262 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0202()
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [&DetailLayout]
263 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058128"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0302

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 277 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0302()
```

Лямбда AST · строки 277–280

```
276 Захват лямбды — [&DetailLayout]
279 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058129"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0402

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 282 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0402()
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [&DetailLayout]
284 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058130"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0502

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 287 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0502()
```

Лямбда AST · строки 287–290

```
286 Захват лямбды — [&DetailLayout]
289 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058131"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0602

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 292 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0602()
```

Лямбда AST · строки 292–295

```
291 Захват лямбды — [&DetailLayout]
294 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058132"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0702

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 350 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0702()
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [&DetailLayout]
351 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058133"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0802

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 354 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0802()
```

Лямбда AST · строки 354–356

```
353 Захват лямбды — [&DetailLayout]
355 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058134"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0902

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 358 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0902()
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [&DetailLayout]
359 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058135"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0a02

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 362 · function

```
FMaterialExpressionParameterDetails::CustomizeDetails::__anon98d153bd0a02()
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [&DetailLayout]
363 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058136"></a>

## FMaterialExpressionParameterDetails::PopulateGroups

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 557 · function

```
void FMaterialExpressionParameterDetails::PopulateGroups()
```

AST · строки 557–570

```
559 Объявляет — TArray<FString> Groups;
560 Вызывает CollectGroupsDelegate.ExecuteIfBound(&Groups)
561 Вызывает Groups.Sort([&](const FString& A, const FString& B) { return A.ToLower() < B.ToLower(); })
565 Вызывает GroupsSource.Empty()
566 Цикл — for (int32 GroupIdx = 0; GroupIdx < Groups.Num(); ++GroupIdx)
568   Вызывает GroupsSource.Add(MakeShareable(new FString(Groups[GroupIdx])))
```

<a id="sym-1058137"></a>

## FMaterialExpressionParameterDetails::PopulateGroups::__anon98d153bd0b02

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 561 · function

```
FMaterialExpressionParameterDetails::PopulateGroups::__anon98d153bd0b02(const FString& A, const FString& B)
```

Лямбда AST · строки 561–563

```
561 Захват лямбды — [&]
562 Возвращает A.ToLower() < B.ToLower()
```

<a id="sym-1058138"></a>

## FMaterialExpressionParameterDetails::MakeDetailsGroupViewWidget

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 572 · function

```
TSharedRef<ITableRow> FMaterialExpressionParameterDetails::MakeDetailsGroupViewWidget(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 572–578

```
574 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromString(*Item.Get())) ]
```

<a id="sym-1058139"></a>

## FMaterialExpressionParameterDetails::OnSelectionChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 580 · function

```
void FMaterialExpressionParameterDetails::OnSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type)
```

AST · строки 580–588

```
582 Если (ProposedSelection.IsValid())
584   Вызывает GroupPropertyHandle->SetValue(*ProposedSelection.Get())
585   Вызывает GroupListView.Pin()->ClearSelection()
586   Вызывает GroupComboButton.Pin()->SetIsOpen(false)
```

<a id="sym-1058140"></a>

## FMaterialExpressionParameterDetails::OnTextCommitted

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 590 · function

```
void FMaterialExpressionParameterDetails::OnTextCommitted(const FText & InText,ETextCommit::Type)
```

AST · строки 590–594

```
592 Вызывает GroupPropertyHandle->SetValue(InText.ToString())
593 Вызывает PopulateGroups()
```

<a id="sym-1058141"></a>

## FMaterialExpressionParameterDetails::OnGetString

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 596 · function

```
FString FMaterialExpressionParameterDetails::OnGetString() const
```

AST · строки 596–604

```
598 Объявляет — FString OutText;
599 Если (GroupPropertyHandle->GetValue(OutText) == FPropertyAccess::MultipleValues)
601   Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
603 Возвращает OutText
```

<a id="sym-1058142"></a>

## FMaterialExpressionParameterDetails::OnGetText

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 606 · function

```
FText FMaterialExpressionParameterDetails::OnGetText() const
```

AST · строки 606–610

```
608 Объявляет — FString NewString = OnGetString();
609 Возвращает FText::FromString(NewString)
```

<a id="sym-1058143"></a>

## FMaterialExpressionParameterDetails::OnSliderMinMaxEdited

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 612 · function

```
void FMaterialExpressionParameterDetails::OnSliderMinMaxEdited()
```

AST · строки 612–635

```
614 Вызывает check(ScalarParameterObjects.Num() == DefaultValueHandles.Num())
615 Цикл — for (int32 Index = 0; Index < ScalarParameterObjects.Num(); Index++)
617   Объявляет — UMaterialExpressionScalarParameter* ScalarParameter = Cast<UMaterialExpressionScalarParameter>(ScalarParameterObjects[Index].Get());
619   Если (ScalarParameter && DefaultValueHandles[Index].IsValid() && DefaultValueHandles[Index]->IsValidHandle())
621     Если (ScalarParameter->SliderMax > ScalarParameter->SliderMin)
625       Вызывает DefaultValueHandles[Index]->SetInstanceMetaData("UIMin", FString::Printf(TEXT("%f"), ScalarParameter->SliderMin))
626       Вызывает DefaultValueHandles[Index]->SetInstanceMetaData("UIMax", FString::Printf(TEXT("%f"), ScalarParameter->SliderMax))
628     Иначе
630       Вызывает DefaultValueHandles[Index]->SetInstanceMetaData("UIMin", TEXT(""))
631       Вызывает DefaultValueHandles[Index]->SetInstanceMetaData("UIMax", TEXT(""))
```

<a id="sym-1058144"></a>

## FMaterialExpressionCollectionParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 637 · function

```
TSharedRef<IDetailCustomization> FMaterialExpressionCollectionParameterDetails::MakeInstance(bool bInIncludeScalars)
```

AST · строки 637–640

```
639 Возвращает MakeShareable( new FMaterialExpressionCollectionParameterDetails(bInIncludeScalars) )
```

<a id="sym-1058145"></a>

## FMaterialExpressionCollectionParameterDetails::FMaterialExpressionCollectionParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 642 · function

```
FMaterialExpressionCollectionParameterDetails::FMaterialExpressionCollectionParameterDetails(bool bInIncludeScalars)
```

AST · строки 642–645

```
643 Инициализирует — : bIncludeScalars(bInIncludeScalars)
644 Пустое тело функции.
```

<a id="sym-1058146"></a>

## FMaterialExpressionCollectionParameterDetails::GetToolTipText

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 647 · function

```
FText FMaterialExpressionCollectionParameterDetails::GetToolTipText() const
```

AST · строки 647–657

```
649 Если (ParametersSource.Num() == 1)
651   Возвращает LOCTEXT("SpecifyCollection", "Specify a Collection to get parameter options")
653 Иначе
655   Возвращает LOCTEXT("ChooseParameter", "Choose a parameter from the collection")
```

<a id="sym-1058147"></a>

## FMaterialExpressionCollectionParameterDetails::GetParameterNameString

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 659 · function

```
FText FMaterialExpressionCollectionParameterDetails::GetParameterNameString() const
```

AST · строки 659–670

```
661 Объявляет — FString CurrentParameterName;
663 Объявляет — FPropertyAccess::Result Result = ParameterNamePropertyHandle->GetValue(CurrentParameterName);
664 Если ( Result == FPropertyAccess::MultipleValues )
666   Возвращает NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")
669 Возвращает FText::FromString(CurrentParameterName)
```

<a id="sym-1058148"></a>

## FMaterialExpressionCollectionParameterDetails::IsParameterNameComboEnabled

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 672 · function

```
bool FMaterialExpressionCollectionParameterDetails::IsParameterNameComboEnabled() const
```

AST · строки 672–692

```
674 Объявляет — UMaterialParameterCollection* Collection = nullptr;
676 Если (CollectionPropertyHandle->IsValidHandle())
678   Объявляет — UObject* CollectionObject = nullptr;
679   Объявляет — FPropertyAccess::Result Result = CollectionPropertyHandle->GetValue(CollectionObject);
682   Если (Result == FPropertyAccess::MultipleValues)
684     Возвращает false
687   Вызывает verify(Result == FPropertyAccess::Success)
688   Записывает в Collection значение Cast<UMaterialParameterCollection>(CollectionObject)
691 Возвращает Collection != nullptr
```

<a id="sym-1058149"></a>

## FMaterialExpressionCollectionParameterDetails::OnCollectionChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 694 · function

```
void FMaterialExpressionCollectionParameterDetails::OnCollectionChanged()
```

AST · строки 694–697

```
696 Вызывает PopulateParameters(TEXT(""))
```

<a id="sym-1058150"></a>

## FMaterialExpressionCollectionParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 699 · function

```
void FMaterialExpressionCollectionParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 699–770

```
702 Объявляет — FName DefaultCategory = NAME_None;
703 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory( DefaultCategory );
706 Записывает в ParameterNamePropertyHandle значение DetailLayout.GetProperty( "ParameterName" )
707 Вызывает check(ParameterNamePropertyHandle.IsValid())
708 Записывает в CollectionPropertyHandle значение DetailLayout.GetProperty( "Collection" )
709 Вызывает check(CollectionPropertyHandle.IsValid())
712 Объявляет — FSimpleDelegate OnCollectionChangedDelegate = FSimpleDelegate::CreateSP( this, &FMaterialExpressionCollectionParameterDetails::OnCollectionChanged );
713 Вызывает CollectionPropertyHandle->SetOnPropertyValueChanged( OnCollectionChangedDelegate )
715 Вызывает ParameterNamePropertyHandle->MarkHiddenByCustomization()
716 Вызывает CollectionPropertyHandle->MarkHiddenByCustomization()
718 Вызывает PopulateParameters(TEXT(""))
720 Объявляет — TSharedPtr<SComboButton> NewComboButton;
721 Объявляет — TSharedPtr<SListView<TSharedPtr<FString>>> NewListView;
725 Вызывает Category.AddProperty(CollectionPropertyHandle)
727 Операция — Category.AddCustomRow( ParameterNamePropertyHandle->GetPropertyDisplayName() ) .NameContent() [ SNew( STextBlock ) .Text( ParameterNamePropertyHandle->GetPropertyDisplayName() ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] .ValueContent() [ SAssignNew(NewComboButton, SComboButton) .IsEnabled(this, &FMaterialExpressionCollectionParameterDetails::IsParameterNameComboEnabled) .ContentPadding(0) .ButtonContent() [ SNew(STextBlock) .Text(this, &FMaterialExpressionCollectionParameterDetails::GetParameterNameString ) ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(4.0f)) .AutoHeight() [ SAssignNew(ParameterSearchBox, SSearchBox) .OnTextChanged(this, &FMaterialExpressionCollectionParameterDetails::OnFilterTextChanged) ] +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(NewListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&ParametersSource) .OnGenerateRow(this, &FMaterialExpressionCollectionParameterDetails::MakeDetailsGroupViewWidget) .OnSelectionChanged(this, &FMaterialExpressionCollectionParameterDetails::OnSelectionChanged) ] ] ]
766 Записывает в ParameterComboButton значение NewComboButton
767 Записывает в ParameterListView значение NewListView
769 Вызывает NewComboButton->SetToolTipText(GetToolTipText())
```

<a id="sym-1058151"></a>

## FMaterialExpressionCollectionParameterDetails::PopulateParameters

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 772 · function

```
void FMaterialExpressionCollectionParameterDetails::PopulateParameters(const FString & TextFilter)
```

AST · строки 772–821

```
774 Объявляет — UMaterialParameterCollection* Collection = nullptr;
776 Если (CollectionPropertyHandle->IsValidHandle())
778   Объявляет — UObject* CollectionObject = nullptr;
779   Объявляет — FPropertyAccess::Result Result = CollectionPropertyHandle->GetValue(CollectionObject);
782   Если (Result == FPropertyAccess::MultipleValues)
784     Завершает вызов без значения
787   Вызывает verify(Result == FPropertyAccess::Success)
788   Записывает в Collection значение Cast<UMaterialParameterCollection>(CollectionObject)
791 Вызывает ParametersSource.Empty()
793 Если (Collection)
795   Объявляет — TArray<FName> NameList;
796   Если (bIncludeScalars)
798     Вызывает Collection->GetParameterNames(NameList, /*bVectorParameters=*/ false)
800   Вызывает Collection->GetParameterNames(NameList, /*bVectorParameters=*/ true)
802   Вызывает NameList.Sort([](const FName& A, const FName& B) { return A.LexicalLess(B); })
807   Перебор — for (const FName& Name : NameList)
809     Объявляет — TSharedPtr<FString> ParamNameString = MakeShareable(new FString(Name.ToString()));
810     Если (TextFilter.Len() == 0 || ParamNameString->Contains(TextFilter))
812       Вызывает ParametersSource.Add(ParamNameString)
817 Если (ParametersSource.Num() == 0)
819   Вызывает ParametersSource.Add(MakeShareable(new FString(LOCTEXT("NoParameter", "None").ToString())))
```

<a id="sym-1058152"></a>

## FMaterialExpressionCollectionParameterDetails::PopulateParameters::__anon98d153bd0c02

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 803 · function

```
FMaterialExpressionCollectionParameterDetails::PopulateParameters::__anon98d153bd0c02(const FName& A, const FName& B)
```

Лямбда AST · строки 803–805

```
802 Захват лямбды — []
804 Возвращает A.LexicalLess(B)
```

<a id="sym-1058153"></a>

## FMaterialExpressionCollectionParameterDetails::MakeDetailsGroupViewWidget

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 823 · function

```
TSharedRef<ITableRow> FMaterialExpressionCollectionParameterDetails::MakeDetailsGroupViewWidget(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 823–829

```
825 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromString(*Item.Get())) ]
```

<a id="sym-1058154"></a>

## FMaterialExpressionCollectionParameterDetails::OnSelectionChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 831 · function

```
void FMaterialExpressionCollectionParameterDetails::OnSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type)
```

AST · строки 831–839

```
833 Если (ProposedSelection.IsValid())
835   Вызывает ParameterNamePropertyHandle->SetValue(*ProposedSelection.Get())
836   Вызывает ParameterListView.Pin()->ClearSelection()
837   Вызывает ParameterComboButton.Pin()->SetIsOpen(false)
```

<a id="sym-1058155"></a>

## FMaterialExpressionCollectionParameterDetails::OnFilterTextChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 841 · function

```
void FMaterialExpressionCollectionParameterDetails::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 841–845

```
843 Вызывает PopulateParameters(InFilterText.ToString())
844 Вызывает ParameterListView.Pin()->RequestListRefresh()
```

<a id="sym-1058156"></a>

## FMaterialDetailCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 847 · function

```
TSharedRef<class IDetailCustomization> FMaterialDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FMaterialDetailCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–850

```
849 Возвращает MakeShareable( new FMaterialDetailCustomization )
```

<a id="sym-1058157"></a>

## HandleNewMaterialTranslatorToggleProperty

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 852 · function

```
void HandleNewMaterialTranslatorToggleProperty(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & MaterialCategory,TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 852–885

```
854 Объявляет — static const auto CVarMaterialTranslatorEnableNew = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.Material.Translator.EnableNew"));
857 Если (!CVarMaterialTranslatorEnableNew->GetValueOnAnyThread())
859   Вызывает DetailLayout.HideProperty(PropertyHandle)
860   Завершает вызов без значения
863 Объявляет — const FText WarningText = LOCTEXT( "NewMaterialTranslatorWarning", "The new material translator is enabled for this material. This path is still experimental and incomplete. Please do not use it for production." );
868 Операция — MaterialCategory.AddCustomRow(WarningText) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.f, 4.f)) .Visibility_Lambda([PropertyHandle]() { bool bEnabled = false; PropertyHandle->GetValue(bEnabled); return bEnabled ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(WarningText) ] ]
```

<a id="sym-1058158"></a>

## HandleNewMaterialTranslatorToggleProperty::__anon98d153bd0d02

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 874 · function

```
HandleNewMaterialTranslatorToggleProperty::__anon98d153bd0d02()
```

Лямбда AST · строки 874–878

```
873 Захват лямбды — [PropertyHandle]
875 Объявляет — bool bEnabled = false;
876 Вызывает PropertyHandle->GetValue(bEnabled)
877 Возвращает bEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058159"></a>

## FDetailGroupsPrioritiesBuilder::FDetailGroupsPrioritiesBuilder

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 891 · function

```
FDetailGroupsPrioritiesBuilder::FDetailGroupsPrioritiesBuilder(TSharedRef<IPropertyHandle> InBaseProperty,bool InGenerateHeader=true)
```

AST · строки 891–893

```
892 Инициализирует — : FDetailArrayBuilder(InBaseProperty, InGenerateHeader, false /* InDisplayResetToDefault */, false /* InDisplayElementNum */)
893 Пустое тело функции.
```

<a id="sym-1058160"></a>

## FDetailGroupsPrioritiesBuilder::GenerateHeaderRowContent

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 895 · function

```
void FDetailGroupsPrioritiesBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 895–919

```
897 Если (GetShouldGenerateHeader())
899   Объявляет — TSharedPtr<SHorizontalBox> ContentHorizontalBox;
900   Вызывает SAssignNew(ContentHorizontalBox, SHorizontalBox)
902   Операция — ContentHorizontalBox->AddSlot() [ SNew(SSearchBox) .OnTextChanged(this, &FDetailGroupsPrioritiesBuilder::OnFilterTextChanged) ]
908   Операция — NodeRow .FilterString(LOCTEXT("ParameterGroupsName", "Parameter Groups Priorities")) .NameContent() [ GetPropertyHandle()->CreatePropertyNameWidget(LOCTEXT("ParameterGroupsName", "Parameter Groups Priorities"), FText::GetEmpty()) ] .ValueContent() [ ContentHorizontalBox.ToSharedRef() ]
```

<a id="sym-1058161"></a>

## FDetailGroupsPrioritiesBuilder::OnFilterTextChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 921 · function

```
void FDetailGroupsPrioritiesBuilder::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 921–925

```
923 Записывает в CurrentFilterText значение InFilterText.ToString()
924 Вызывает RefreshChildren()
```

<a id="sym-1058162"></a>

## FDetailGroupsPrioritiesBuilder::GenerateChildContent

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 927 · function

```
void FDetailGroupsPrioritiesBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 927–940

```
929 Объявляет — TSharedPtr<IPropertyHandleArray> LocalArrayProperty = GetPropertyHandle()->AsArray();
931 Объявляет — uint32 NumChildren = 0;
932 Вызывает LocalArrayProperty->GetNumElements(NumChildren)
934 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
936   Объявляет — TSharedRef<IPropertyHandle> ElementHandle = LocalArrayProperty->GetElement(ChildIndex);
938   Вызывает GenerateSortingGroupsWidget(ElementHandle, ChildIndex, ChildrenBuilder)
```

<a id="sym-1058163"></a>

## FDetailGroupsPrioritiesBuilder::GenerateSortingGroupsWidget

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 942 · function

```
void FDetailGroupsPrioritiesBuilder::GenerateSortingGroupsWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 942–986

```
944 Объявляет — const TSharedPtr<IPropertyHandle> GroupNameProp = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParameterGroupData, GroupName));
946 Объявляет — FString PropDisplayValue;
947 Вызывает GroupNameProp->GetValueAsDisplayString(PropDisplayValue)
949 Если (!CurrentFilterText.IsEmpty())
951   Если (!PropDisplayValue.Contains(CurrentFilterText))
953     Завершает вызов без значения
957 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(PropertyHandle);
959 Объявляет — const TSharedPtr<IPropertyHandle> GroupPrioProp = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FParameterGroupData, GroupSortPriority));
961 Объявляет — FUIAction CopyAction;
962 Объявляет — FUIAction PasteAction;
963 Вызывает GroupPrioProp->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
965 Вызывает PropertyRow.CustomWidget(false) .OverrideResetToDefault(FResetToDefaultOverride::Create( true, FSimpleDelegate::CreateLambda([GroupPrioProp]() { if (GroupPrioProp) { GroupPrioProp->ResetToDefault(); } }))) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(PropDisplayValue)) ] .ValueContent() [ GroupPrioProp->CreatePropertyValueWidget() ] .CopyAction(CopyAction) .PasteAction(PasteAction)
```

<a id="sym-1058164"></a>

## FDetailGroupsPrioritiesBuilder::GenerateSortingGroupsWidget::__anon98d153bd0e02

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 969 · function

```
FDetailGroupsPrioritiesBuilder::GenerateSortingGroupsWidget::__anon98d153bd0e02()
```

Лямбда AST · строки 969–974

```
968 Захват лямбды — [GroupPrioProp]
970 Если (GroupPrioProp)
972   Вызывает GroupPrioProp->ResetToDefault()
```

<a id="sym-1058165"></a>

## FMaterialDetailCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 993 · function

```
void FMaterialDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST с фрагментами · строки 993–1173

```
995 Объявляет — TArray<TWeakObjectPtr<UObject> > Objects;
996 Вызывает DetailLayout.GetObjectsBeingCustomized( Objects )
998 Объявляет — bool bUIMaterial = true;
999 Объявляет — bool bIsShadingModelFromMaterialExpression = false;
1000 Объявляет — bool bIsAlphaHoldout = false;
1001 Перебор — for( TWeakObjectPtr<UObject>& Object : Objects )
1003   Объявляет — UMaterial* Material = Cast<UMaterial>( Object.Get() );
1004   Если ( Material )
1006     Обновляет bUIMaterial операцией &= с Material->IsUIMaterial()
1009     Обновляет bIsShadingModelFromMaterialExpression операцией |= с Material->IsShadingModelFromMaterialExpression()
1011     Обновляет bIsAlphaHoldout операцией |= с Material->BlendMode == BLEND_AlphaHoldout
1013   Иначе
1016     Записывает в bUIMaterial значение false
1022 Объявляет — IDetailCategoryBuilder& MaterialCategory = DetailLayout.EditCategory( TEXT("Material") );
1024 Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
1025 Вызывает MaterialCategory.GetDefaultProperties( AllProperties )
1027 Перебор — for( TSharedRef<IPropertyHandle>& PropertyHandle : AllProperties )
1029   Объявляет — FProperty* Property = PropertyHandle->GetProperty();
1030   Объявляет — FName PropertyName = Property->GetFName();
1032   Если (bUIMaterial)
1034     Если ( PropertyName != GET_MEMBER_NAME_CHECKED(UMaterial, MaterialDomain) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterial, BlendMode) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterial, OpacityMaskClipValue) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterial, NumCustomizedUVs) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterial, bEnableNewHLSLGenerator))
1040       Вызывает DetailLayout.HideProperty( PropertyHandle )
1044   Если (!Substrate::IsSubstrateEnabled())
1046     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterial, bIsThinSurface))
1048       Вызывает DetailLayout.HideProperty(PropertyHandle)
1053   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterial, BlendMode))
1056     Вызывает UpdateBlendModeEnum()
1058     Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailLayout]() { // Refresh to update translucency pass restrictions below DetailLayout.ForceRefreshDetails(); }))
1065   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterial, bEnableNewHLSLGenerator))
1067     Вызывает HandleNewMaterialTranslatorToggleProperty(DetailLayout, MaterialCategory, PropertyHandle)
1070   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1072     Если (!bIsShadingModelFromMaterialExpression && PropertyName == GET_MEMBER_NAME_CHECKED(UMaterial, UsedShadingModels))
1074       Вызывает DetailLayout.HideProperty(PropertyHandle)
1082 Объявляет — IDetailCategoryBuilder& TranslucencyCategory = DetailLayout.EditCategory(TEXT("Translucency"));
1084 Объявляет — TArray<TSharedRef<IPropertyHandle>> AdvancedProperties;
1085 Вызывает TranslucencyCategory.GetDefaultProperties(AdvancedProperties, false, true)
1087 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : AdvancedProperties)
1089   Объявляет — FProperty* Property = PropertyHandle->GetProperty();
1090   Объявляет — FName PropertyName = Property->GetFName();
1092   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterial, TranslucencyPass))
1094     Если (bIsAlphaHoldout)
1096       Объявляет — static FText RestrictReason = NSLOCTEXT("PropertyEditor", "TranslucencyPassRestriction", "Separate translucency pass should not be used with Alpha Holdout blend mode.");
1097       Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShared<FPropertyRestriction>(RestrictReason);
1099       Объявляет — FByteProperty* TranslucencyPassProperty = (FByteProperty*)Property;
1100       Вызывает EnumRestriction->AddDisabledValue(TranslucencyPassProperty->Enum->GetNameStringByValue(static_cast<int64>(MTP_AfterDOF)))
1101       Вызывает EnumRestriction->AddDisabledValue(TranslucencyPassProperty->Enum->GetNameStringByValue(static_cast<int64>(MTP_AfterMotionBlur)))
1103       Вызывает PropertyHandle->AddRestriction(EnumRestriction.ToSharedRef())
1110 Если ( bUIMaterial )
1112   Вызывает DetailLayout.HideCategory( TEXT("TranslucencySelfShadowing") )
1113   Вызывает DetailLayout.HideCategory( TEXT("Translucency") )
1114   Вызывает DetailLayout.HideCategory( TEXT("Tessellation") )
1115   Вызывает DetailLayout.HideCategory( TEXT("PostProcessMaterial") )
1116   Вызывает DetailLayout.HideCategory( TEXT("Lightmass") )
1117   Вызывает DetailLayout.HideCategory( TEXT("Thumbnail") )
1118   Вызывает DetailLayout.HideCategory( TEXT("MaterialInterface") )
1119   Вызывает DetailLayout.HideCategory( TEXT("PhysicalMaterial") )
1123   Объявляет — IDetailCategoryBuilder& UsageCategory = DetailLayout.EditCategory(TEXT("Usage"));
1125   Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
1126   Вызывает UsageCategory.GetDefaultProperties(AllProperties)
1129   Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : AllProperties)
1131     Объявляет — FProperty* Property = PropertyHandle->GetProperty();
1132     Объявляет — FName PropertyName = Property->GetFName();
1134     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PropertyName != GET_MEMBER_NAME_CHECKED(UMaterial, bUsedWithStaticMesh))
1137     Вызывает DetailLayout.HideProperty(PropertyHandle)
1139     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1145   Объявляет — IDetailCategoryBuilder& MobileCategory = DetailLayout.EditCategory(TEXT("Mobile"));
1147   Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
1148   Вызывает MobileCategory.GetDefaultProperties(AllProperties)
1150   Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : AllProperties)
1152     Объявляет — FProperty* Property = PropertyHandle->GetProperty();
1153     Объявляет — FName PropertyName = Property->GetFName();
1155     Если (PropertyName != GET_MEMBER_NAME_CHECKED(UMaterial, FloatPrecisionMode))
1157       Вызывает DetailLayout.HideProperty(PropertyHandle)
1163 Если (CVarMaterialEdUseGroupCustomUI.GetValueOnGameThread())
1165   Объявляет — IDetailCategoryBuilder& GroupSortingCategory = DetailLayout.EditCategory("Group Sorting");
1167   Объявляет — TSharedPtr<IPropertyHandle> SortingGroupDataProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialEditorOnlyData, ParameterGroupData), UMaterialEditorOnlyData::StaticClass());
1168   Вызывает check(SortingGroupDataProperty)
1170   Объявляет — TSharedRef<FDetailGroupsPrioritiesBuilder> SortingGroupDataBuilder = MakeShared<FDetailGroupsPrioritiesBuilder>(SortingGroupDataProperty.ToSharedRef());
1171   Вызывает GroupSortingCategory.AddCustomBuilder(SortingGroupDataBuilder)
```

<a id="sym-1058166"></a>

## FMaterialDetailCustomization::CustomizeDetails::__anon98d153bd0f02

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1059 · function

```
FMaterialDetailCustomization::CustomizeDetails::__anon98d153bd0f02()
```

Лямбда AST · строки 1059–1062

```
1058 Захват лямбды — [&DetailLayout]
1061 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058167"></a>

## FMaterialFunctionDetailCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1175 · function

```
TSharedRef<class IDetailCustomization> FMaterialFunctionDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialFunctionDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1175–1178

```
1177 Возвращает MakeShareable(new FMaterialFunctionDetailCustomization)
```

<a id="sym-1058168"></a>

## FMaterialFunctionDetailCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1180 · function

```
void FMaterialFunctionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1180–1227

```
1184 Объявляет — IDetailCategoryBuilder& MaterialCategory = DetailLayout.EditCategory(TEXT("MaterialFunction"));
1186 Объявляет — TArray<TSharedRef<IPropertyHandle>> AllProperties;
1187 Вызывает MaterialCategory.GetDefaultProperties(AllProperties)
1189 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : AllProperties)
1191   Объявляет — FProperty* Property = PropertyHandle->GetProperty();
1192   Объявляет — FName PropertyName = Property->GetFName();
1194   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMaterial, bEnableNewHLSLGenerator))
1196     Вызывает HandleNewMaterialTranslatorToggleProperty(DetailLayout, MaterialCategory, PropertyHandle)
1197     Выходит из ближайшего цикла или switch — break;
1204 Объявляет — TArray<TWeakObjectPtr<UObject> > Objects;
1205 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
1206 Объявляет — bool bUIMaterial = true;
1207 Перебор — for (TWeakObjectPtr<UObject>& Object : Objects)
1209   Объявляет — UMaterialFunction* MaterialFunction = Cast<UMaterialFunction>(Object.Get());
1210   Если (MaterialFunction)
1212     Обновляет bUIMaterial операцией &= с MaterialFunction->PreviewMaterialDomain == MD_UI
1214   Иначе
1217     Записывает в bUIMaterial значение false
1218     Выходит из ближайшего цикла или switch — break;
1222 Если (bUIMaterial)
1224   Вызывает DetailLayout.HideCategory(TEXT("Thumbnail"))
```

<a id="sym-1058169"></a>

## FMaterialExpressionLayersParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1229 · function

```
TSharedRef<class IDetailCustomization> FMaterialExpressionLayersParameterDetails::MakeInstance(FOnCollectParameterGroups InCollectGroupsDelegate)
```

AST · строки 1229–1232

```
1231 Возвращает MakeShareable(new FMaterialExpressionLayersParameterDetails(InCollectGroupsDelegate))
```

<a id="sym-1058170"></a>

## FMaterialExpressionLayersParameterDetails::FMaterialExpressionLayersParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1234 · function

```
FMaterialExpressionLayersParameterDetails::FMaterialExpressionLayersParameterDetails(FOnCollectParameterGroups InCollectGroupsDelegate)
```

Выполняет присваивание CollectGroupsDelegate из InCollectGroupsDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1234–1237

```
1236 Записывает в CollectGroupsDelegate значение InCollectGroupsDelegate
```

<a id="sym-1058171"></a>

## FMaterialExpressionLayersParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1239 · function

```
void FMaterialExpressionLayersParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1239–1252

```
1241 Вызывает FMaterialExpressionParameterDetails::CustomizeDetails(DetailLayout)
1244 Объявляет — FName LayerCategory = FName("Layers");
1245 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory(LayerCategory);
1247 Записывает в GroupPropertyHandle значение DetailLayout.GetProperty("DefaultLayers")
1248 Вызывает GroupPropertyHandle->MarkHiddenByCustomization()
1249 Объявляет — TSharedRef<FMaterialLayersFunctionsCustomization> MaterialLayersFunctionsCustomization = MakeShareable(new FMaterialLayersFunctionsCustomization(GroupPropertyHandle, &DetailLayout));
1250 Вызывает Category.AddCustomBuilder(MaterialLayersFunctionsCustomization)
```

<a id="sym-1058172"></a>

## FMaterialExpressionCompositeDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1254 · function

```
TSharedRef<class IDetailCustomization> FMaterialExpressionCompositeDetails::MakeInstance()
```

AST · строки 1254–1257

```
1256 Возвращает MakeShareable(new FMaterialExpressionCompositeDetails())
```

<a id="sym-1058173"></a>

## FMaterialExpressionCompositeDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1259 · function

```
void FMaterialExpressionCompositeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1259–1292

```
1261 Объявляет — FName DefaultCategory = NAME_None;
1262 Объявляет — IDetailCategoryBuilder& Category = DetailLayout.EditCategory(DefaultCategory);
1263 Вызывает Category.AddProperty("SubgraphName")
1265 Объявляет — const FName MaterialExpressionCategory = TEXT("MaterialExpression");
1266 Объявляет — IDetailCategoryBuilder& ExpressionCategory = DetailLayout.EditCategory(MaterialExpressionCategory);
1268 Объявляет — TArray< TWeakObjectPtr<UObject> > Objects;
1269 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
1271 Перебор — for (const auto& WeakObjectPtr : Objects)
1273   Объявляет — UObject* Object = WeakObjectPtr.Get();
1275   Объявляет — UMaterialExpressionComposite* Composite = Cast<UMaterialExpressionComposite>(Object);
1277   Если (Composite)
1279     Если (IDetailPropertyRow* PinBaseRow = ExpressionCategory.AddExternalObjectProperty({Composite->InputExpressions}, GET_MEMBER_NAME_CHECKED(UMaterialExpressionPinBase, ReroutePins)))
1281       Вызывает PinBaseRow->DisplayName(LOCTEXT("InputPinsComposite", "Input Pins"))
1282       Вызывает PinBaseRow->Visibility(EVisibility::Visible)
1285     Если (IDetailPropertyRow* PinBaseRow = ExpressionCategory.AddExternalObjectProperty({Composite->OutputExpressions }, GET_MEMBER_NAME_CHECKED(UMaterialExpressionPinBase, ReroutePins)))
1287       Вызывает PinBaseRow->DisplayName(LOCTEXT("OutPinsComposite", "Output Pins"))
1288       Вызывает PinBaseRow->Visibility(EVisibility::Visible)
```

<a id="sym-1058174"></a>

## FMaterialExpressionColorRampCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1294 · function

```
TSharedRef<class IDetailCustomization> FMaterialExpressionColorRampCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialExpressionColorRampCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1294–1297

```
1296 Возвращает MakeShareable(new FMaterialExpressionColorRampCustomization)
```

<a id="sym-1058175"></a>

## FMaterialExpressionColorRampCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1299 · function

```
void FMaterialExpressionColorRampCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 1299–1337

```
1301 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("MaterialExpressionColorRamp");
1304 Объявляет — TSharedPtr<IPropertyHandle> GradientProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialExpressionColorRamp, ColorCurve));
1305 Вызывает DetailBuilder.HideProperty(GradientProperty)
1307 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
1308 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
1309 Если (CustomizedObjects.Num() > 0)
1311   Объявляет — UMaterialExpressionColorRamp* ColorRamp = Cast<UMaterialExpressionColorRamp>(CustomizedObjects[0].Get());
1312   Если (ColorRamp)
1314     Объявляет — TSharedPtr<SColorGradientEditor> GradientEditor = SNew(SColorGradientEditor) .ViewMinInput(0.0f) .ViewMaxInput(1.0f) .ClampStopsToViewRange(true);
1318     Вызывает GradientEditor->SetCurveOwner(ColorRamp->ColorCurve)
1321     Вызывает ColorRamp->ColorCurve->OnUpdateCurve.AddUObject(ColorRamp, &UMaterialExpressionColorRamp::HandleCurvePropertyChanged)
1323     Операция — Category.AddCustomRow(FText::FromString("Color Gradient")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString("Color Gradient")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] .ValueContent() .MinDesiredWidth(300.f) [ GradientEditor.ToSharedRef() ]
```

<a id="sym-1058176"></a>

## FMaterialExpressionOperatorCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1339 · function

```
TSharedRef<IDetailCustomization> FMaterialExpressionOperatorCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMaterialExpressionOperatorCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1339–1342

```
1341 Возвращает MakeShareable(new FMaterialExpressionOperatorCustomization)
```

<a id="sym-1058177"></a>

## FMaterialExpressionOperatorCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.cpp, строка 1344 · function

```
void FMaterialExpressionOperatorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1344–1393

```
1347 Объявляет — TSharedRef<IPropertyHandle> DynamicInputsHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMaterialExpressionOperator, DynamicInputs));
1348 Вызывает DetailLayout.HideProperty(DynamicInputsHandle)
1351 Объявляет — UMaterialExpressionOperator* MaterialExpOperator = nullptr;
1352 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
1353 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
1354 Перебор — for (TWeakObjectPtr<UObject>& Obj : Objects)
1356   Если (auto* Test = Cast<UMaterialExpressionOperator>(Obj.Get()))
1358     Записывает в MaterialExpOperator значение Test
1359     Выходит из ближайшего цикла или switch — break;
1363 Если (MaterialExpOperator)
1365   Вызывает DetailLayout.EditCategory("MaterialExpressionOperator")
1366   Объявляет — IDetailCategoryBuilder& InputCategory = DetailLayout.EditCategory("MaterialExpressionOperatorInputs", LOCTEXT("InputsCategory", "Material Expression Operator Inputs"));
1369   Объявляет — uint32 NumInputs = 0;
1370   Вызывает DynamicInputsHandle->GetNumChildren(NumInputs)
1371   Цикл — for (uint32 Index = 0; Index < NumInputs; Index++)
1373     Объявляет — TSharedPtr<IPropertyHandle> ElementHandle = DynamicInputsHandle->GetChildHandle(Index);
1374     Объявляет — TSharedPtr<IPropertyHandle> ConstValueHandle = ElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMaterialExpressionOperatorInput, ConstValue));
1375     Объявляет — FText DisplayName = FText::FromName(MaterialExpOperator->GetInputName(Index));
1377     Операция — InputCategory.AddCustomRow(DisplayName) .IsEnabled(true) .NameContent() [ SNew(STextBlock) .Text(DisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) [ ConstValueHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1058178"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCollectParameterGroups,TArray<FString> *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCollectParameterGroups,TArray<FString> *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1058179"></a>

## FMaterialExpressionParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 22 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialExpressionParameterDetails::MakeInstance(FOnCollectParameterGroups InCollectGroupsDelegate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058122)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058180"></a>

## FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 25 · prototype

```
FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails(FOnCollectParameterGroups InCollectGroupsDelegate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058123)

Комментарий исходника

```
Constructor requires a delegate to populate group names with
```

<a id="sym-1058181"></a>

## FMaterialExpressionParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 28 · prototype

```
void FMaterialExpressionParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058125)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058182"></a>

## FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 32 · prototype

```
FMaterialExpressionParameterDetails::FMaterialExpressionParameterDetails()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058124)

Комментарий исходника

```
Default constructor for child overrides
```

<a id="sym-1058183"></a>

## FMaterialExpressionParameterDetails::PopulateGroups

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 35 · prototype

```
void FMaterialExpressionParameterDetails::PopulateGroups()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058136)

Комментарий исходника

```
Populates the group name that this parameter details uses
```

<a id="sym-1058184"></a>

## FMaterialExpressionParameterDetails::MakeDetailsGroupViewWidget

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 38 · prototype

```
TSharedRef<ITableRow> FMaterialExpressionParameterDetails::MakeDetailsGroupViewWidget(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058138)

Комментарий исходника

```
Functions used to make the custom combo button with editable text
```

<a id="sym-1058185"></a>

## FMaterialExpressionParameterDetails::OnSelectionChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 39 · prototype

```
void FMaterialExpressionParameterDetails::OnSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058139)

<a id="sym-1058186"></a>

## FMaterialExpressionParameterDetails::OnTextCommitted

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 40 · prototype

```
void FMaterialExpressionParameterDetails::OnTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058140)

<a id="sym-1058187"></a>

## FMaterialExpressionParameterDetails::OnGetString

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 41 · prototype

```
FString FMaterialExpressionParameterDetails::OnGetString() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058141)

<a id="sym-1058188"></a>

## FMaterialExpressionParameterDetails::OnGetText

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 42 · prototype

```
FText FMaterialExpressionParameterDetails::OnGetText() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058142)

<a id="sym-1058189"></a>

## FMaterialExpressionParameterDetails::OnSliderMinMaxEdited

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 43 · prototype

```
void FMaterialExpressionParameterDetails::OnSliderMinMaxEdited()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058143)

<a id="sym-1058190"></a>

## FMaterialExpressionLayersParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 69 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialExpressionLayersParameterDetails::MakeInstance(FOnCollectParameterGroups InCollectGroupsDelegate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058169)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058191"></a>

## FMaterialExpressionLayersParameterDetails::FMaterialExpressionLayersParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 72 · prototype

```
FMaterialExpressionLayersParameterDetails::FMaterialExpressionLayersParameterDetails(FOnCollectParameterGroups InCollectGroupsDelegate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058170)

Комментарий исходника

```
Constructor requires a delegate to populate group names with
```

<a id="sym-1058192"></a>

## FMaterialExpressionLayersParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 75 · prototype

```
void FMaterialExpressionLayersParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058171)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058193"></a>

## FMaterialExpressionLayersParameterDetails::ResetCategory

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 77 · prototype

```
void FMaterialExpressionLayersParameterDetails::ResetCategory(IDetailLayoutBuilder * DetailLayout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1058194"></a>

## FMaterialExpressionCollectionParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 89 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialExpressionCollectionParameterDetails::MakeInstance(bool bInIncludeScalars)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058144)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058195"></a>

## FMaterialExpressionCollectionParameterDetails::FMaterialExpressionCollectionParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 92 · prototype

```
FMaterialExpressionCollectionParameterDetails::FMaterialExpressionCollectionParameterDetails(bool bInIncludeScalars)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058145)

Комментарий исходника

```
Constructor requires a delegate to populate group names with
```

<a id="sym-1058196"></a>

## FMaterialExpressionCollectionParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 95 · prototype

```
void FMaterialExpressionCollectionParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058150)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058197"></a>

## FMaterialExpressionCollectionParameterDetails::PopulateParameters

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 99 · prototype

```
void FMaterialExpressionCollectionParameterDetails::PopulateParameters(const FString & FilterText)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058151)

Комментарий исходника

```
Populates the group name that this parameter details uses
```

<a id="sym-1058198"></a>

## FMaterialExpressionCollectionParameterDetails::MakeDetailsGroupViewWidget

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 102 · prototype

```
TSharedRef<ITableRow> FMaterialExpressionCollectionParameterDetails::MakeDetailsGroupViewWidget(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058153)

Комментарий исходника

```
Functions used to make the custom combo button with editable text
```

<a id="sym-1058199"></a>

## FMaterialExpressionCollectionParameterDetails::OnSelectionChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 103 · prototype

```
void FMaterialExpressionCollectionParameterDetails::OnSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058154)

<a id="sym-1058200"></a>

## FMaterialExpressionCollectionParameterDetails::OnFilterTextChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 104 · prototype

```
void FMaterialExpressionCollectionParameterDetails::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058155)

<a id="sym-1058201"></a>

## FMaterialExpressionCollectionParameterDetails::GetToolTipText

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 106 · prototype

```
FText FMaterialExpressionCollectionParameterDetails::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058146)

<a id="sym-1058202"></a>

## FMaterialExpressionCollectionParameterDetails::GetParameterNameString

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 107 · prototype

```
FText FMaterialExpressionCollectionParameterDetails::GetParameterNameString() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058147)

<a id="sym-1058203"></a>

## FMaterialExpressionCollectionParameterDetails::IsParameterNameComboEnabled

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 108 · prototype

```
bool FMaterialExpressionCollectionParameterDetails::IsParameterNameComboEnabled() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058148)

<a id="sym-1058204"></a>

## FMaterialExpressionCollectionParameterDetails::OnCollectionChanged

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 109 · prototype

```
void FMaterialExpressionCollectionParameterDetails::OnCollectionChanged()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058149)

<a id="sym-1058205"></a>

## FMaterialExpressionCompositeDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 140 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialExpressionCompositeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058172)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058206"></a>

## FMaterialExpressionCompositeDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 143 · prototype

```
void FMaterialExpressionCompositeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058173)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058207"></a>

## FMaterialExpressionColorRampCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 154 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialExpressionColorRampCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058174)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058208"></a>

## FMaterialExpressionColorRampCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 157 · prototype

```
void FMaterialExpressionColorRampCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058175)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058209"></a>

## FMaterialExpressionOperatorCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 167 · prototype

```
TSharedRef<IDetailCustomization> FMaterialExpressionOperatorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058176)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058210"></a>

## FMaterialExpressionOperatorCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 170 · prototype

```
void FMaterialExpressionOperatorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058177)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058211"></a>

## FMaterialDetailCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 178 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058156)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058212"></a>

## FMaterialDetailCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 181 · prototype

```
void FMaterialDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058165)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058213"></a>

## FMaterialFunctionDetailCustomization::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 189 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialFunctionDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058167)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058214"></a>

## FMaterialFunctionDetailCustomization::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorDetailCustomization.h, строка 192 · prototype

```
void FMaterialFunctionDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058168)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058215"></a>

## FMaterialEditorGraphPanelPinFactory::CreatePin

Source/Editor/MaterialEditor/Private/MaterialEditorGraphPanelPinFactory.cpp, строка 33 · function

```
TSharedPtr<class SGraphPin> FMaterialEditorGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 33–134

```
35 Если (const UMaterialGraphSchema* MaterialGraphSchema = Cast<const UMaterialGraphSchema>(InPin->GetSchema()))
37   Объявляет — UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(InPin->GetOwningNode()->GetGraph());
38   Если (InPin->PinType.PinCategory == MaterialGraphSchema->PC_Exec)
40     Возвращает SNew(SGraphPinExec, InPin)
42   Иначе
42     Если (!MaterialGraph->IsInputActive(InPin) && InPin->PinType.PinCategory == MaterialGraphSchema->PC_MaterialInput)
44       Возвращает SNew(SGraphPinMaterialInput, InPin)
46     Иначе
49       Объявляет — UObject* NodeOwner = CastChecked<UMaterialGraphNode_Base>(InPin->GetOuter())->GetMaterialNodeOwner();
51       Объявляет — TArray<FProperty*> InputProperties;
52       Если (NodeOwner->IsA<UMaterialExpression>())
54         Записывает в InputProperties значение CastChecked<UMaterialExpression>(NodeOwner)->GetInputPinProperty(InPin->SourceIndex)
56       Объявляет — FProperty* InProperty = InputProperties.Num() > 0 ? InputProperties[0] : nullptr;
58       Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_Red || InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_Float)
60         Возвращает SNew(SGraphPinNum<double>, InPin)
62       Иначе
62         Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_RG)
64           Возвращает SNew(SGraphPinVector2D<float>, InPin)
66         Иначе
66           Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_RGB)
68             Возвращает SNew(SGraphPinVector<float>, InPin)
70           Иначе
70             Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_RGBA)
72               Возвращает SNew(SGraphPinColor, InPin)
74             Иначе
74               Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_Vector4)
76                 Возвращает SNew(SGraphPinVector4<float>, InPin)
78               Иначе
78                 Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_Int)
80                   Возвращает SNew(SGraphPinInteger, InPin)
82                 Иначе
82                   Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_Byte)
85                     Если ((InPin->PinType.PinSubCategoryObject != NULL) && (InPin->PinType.PinSubCategoryObject->IsA(UEnum::StaticClass())))
90                       Объявляет — TArray<FString> ValidEnumValues;
93                       Объявляет — static const FName ValidEnumValuesName("ValidEnumValues");
97                       Если (InProperty && InProperty->HasMetaData(ValidEnumValuesName))
100                         Объявляет — TArray<FString> ValidEnumValuesAsString;
101                         Вызывает InProperty->GetMetaData(ValidEnumValuesName).ParseIntoArray(ValidEnumValuesAsString, TEXT(","))
104                         Перебор — for(FString& Value : ValidEnumValuesAsString)
106                           Вызывает Value.TrimStartAndEndInline()
107                           Вызывает ValidEnumValues.Add(Value)
112                       Возвращает SNew(SGraphPinEnum, InPin) .ValidEnumValues(ValidEnumValues)
115                     Иначе
117                       Возвращает SNew(SGraphPinInteger, InPin)
120                   Иначе
120                     Если (InPin->PinType.PinSubCategory == MaterialGraphSchema->PSC_Bool)
122                       Возвращает SNew(SGraphPinBool, InPin)
124                     Иначе
124                       Если (InPin->PinType.PinCategory == MaterialGraphSchema->PC_MaterialInput)
126                         Возвращает SNew(SGraphPinMaterialInput, InPin)
130   Возвращает SNew(SGraphPin, InPin)
133 Возвращает nullptr
```

<a id="sym-1058216"></a>

## FMaterialEditorHelpers::CollapseToFunction

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 20 · function

```
void FMaterialEditorHelpers::CollapseToFunction(FMaterialEditor & MaterialEditor)
```

AST · строки 20–381

```
22 Если (!ensure(MaterialEditor.OriginalMaterialObject))
24   Завершает вызов без значения
27 Объявляет — TSet<UEdGraphNode*> NodesToCollapse;
28 Перебор — for (UObject* NodeObject : MaterialEditor.GetSelectedNodes())
30   Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(NodeObject);
31   Если (GraphNode && GraphNode->CanDuplicateNode())
33     Вызывает NodesToCollapse.Add(GraphNode)
38 Объявляет — TMap<UEdGraphPin*, TArray<UEdGraphPin*>> Inputs;
40 Объявляет — TMap<UEdGraphPin*, TArray<UEdGraphPin*>> Outputs;
42 Объявляет — UEdGraph* OldGraph = nullptr;
44 Перебор — for (UEdGraphNode* Node : NodesToCollapse)
46   Записывает в OldGraph значение Node->GetGraph()
48   Перебор — for (UEdGraphPin* Pin : Node->Pins)
50     Перебор — for (UEdGraphPin* LinkedToPin : Pin->LinkedTo)
52       Если (!NodesToCollapse.Contains(LinkedToPin->GetOwningNode()))
54         Если (Pin->Direction == EGPD_Input)
56           Вызывает Inputs.FindOrAdd(LinkedToPin).Add(Pin)
58         Иначе
60           Вызывает check(Pin->Direction == EGPD_Output)
61           Вызывает Outputs.FindOrAdd(Pin).Add(LinkedToPin)
69 Объявляет — FBox2D NodeBounds = GetNodesBounds(MaterialEditor, NodesToCollapse);
70 Записывает в NodeBounds значение NodeBounds.ExpandBy(300)
75 Объявляет — const auto GetPinSortValue = [](UEdGraphPin* Pin) { return 100 * Pin->GetOwningNode()->NodePosY + Pin->GetOwningNode()->GetPinIndex(Pin); };
80 Вызывает Inputs.ValueSort([&](const TArray<UEdGraphPin*>& PinsA, const TArray<UEdGraphPin*>& PinsB) { float PositionA = 0; for (UEdGraphPin* Pin : PinsA) { PositionA += GetPinSortValue(Pin); } PositionA /= PinsA.Num(); float PositionB = 0; for (UEdGraphPin* Pin : PinsB) { PositionB += GetPinSortValue(Pin); } PositionB /= PinsB.Num(); return PositionA < PositionB; })
98 Вызывает Outputs.KeySort([&](UEdGraphPin& PinA, UEdGraphPin& PinB) { return GetPinSortValue(&PinA) < GetPinSortValue(&PinB); })
104 Если (Inputs.Num() == 0 && Outputs.Num() == 0)
107   Завершает вызов без значения
110 Объявляет — UMaterialFunction* NewMaterialFunction = nullptr;
111 Объявляет — UMaterialGraph* NewGraph = nullptr;
112 Объявляет — FMaterialEditor* NewMaterialEditor = nullptr;
116 Объявляет — const FString DefaultSuffix = TEXT("_Func");
118 Объявляет — FString Name;
119 Объявляет — FString PackageName;
120 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
121 Вызывает AssetTools.CreateUniqueAssetName(MaterialEditor.OriginalMaterialObject->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
123 Объявляет — UMaterialFunctionFactoryNew* Factory = NewObject<UMaterialFunctionFactoryNew>();
124 Объявляет — UObject* FunctionObject = AssetTools.CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialFunction::StaticClass(), Factory);
125 Если (!FunctionObject)
128   Завершает вызов без значения
131 Записывает в NewMaterialFunction значение Cast<UMaterialFunction>(FunctionObject)
132 Если (!ensure(NewMaterialFunction))
134   Завершает вызов без значения
140 Записывает в NewMaterialEditor значение OpenMaterialEditorForAsset(NewMaterialFunction)
141 Если (!ensure(NewMaterialEditor) || !ensure(NewMaterialEditor->Material) || !ensure(NewMaterialEditor->Material->MaterialGraph))
145   Завершает вызов без значения
148 Записывает в NewGraph значение NewMaterialEditor->Material->MaterialGraph
161 Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnCollapseToFunctionCreateNewFunction", "Collapse to function - create new function"));
163 Объявляет — TMap<FGuid, UMaterialGraphNode*> OldGuidToNewNode;
169 Объявляет — TArray<UEdGraphNode*> NodesCopy = NewGraph->Nodes;
170 Вызывает NewMaterialEditor->DeleteNodes(NodesCopy, false)
171 Вызывает ensure(NewGraph->Nodes.Num() == 0)
174 Объявляет — const FString Clipboard = MaterialEditor.CopyNodesToBuffer(NodesToCollapse);
178 Объявляет — TMap<FGuid, FGuid> OldToNewGuids;
179 Вызывает NewMaterialEditor->PasteNodesHereFromBuffer(FVector2D::ZeroVector, NewGraph, Clipboard, &OldToNewGuids)
181 Вызывает FindNewNodes(*NewMaterialEditor, OldGuidToNewNode, OldToNewGuids)
184 Объявляет — TSet<FName> UsedPinNames;
185 Объявляет — const auto GetFunctionPinName = [&](UEdGraphPin* Pin) { // For function inputs/outputs, we try to give them nice names based on the pin they are linked to FName Name = Pin->PinName; if (Name.IsNone() || Name == "Output") { // Pin doesn't have a name, fall back to the node title UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(Pin->GetOwningNode()); if (ensure(Node) && ensure(Node->MaterialExpression)) { TArray<FString> Captions; Node->MaterialExpression->GetCaption(Captions); if (Captions.Num() > 0) { Name = *Captions[0]; } } } // Ensure the function parameters are unique while (UsedPinNames.Contains(Name)) { Name.SetNumber(Name.GetNumber() + 1); } UsedPinNames.Add(Name); return Name; };
217 Объявляет — int32 InputIndex = 0;
218 Перебор — for (auto& It : Inputs)
221   Объявляет — UEdGraphPin* PinLinkedToInput = It.Key;
222   Объявляет — UMaterialGraphNode* GraphNodeLinkedToInput = CastChecked<UMaterialGraphNode>(PinLinkedToInput->GetOwningNode());
224   Объявляет — EMaterialValueType PinMaterialType = GraphNodeLinkedToInput->GetOutputValueType(PinLinkedToInput);
225   Объявляет — EFunctionInputType PinFunctionType = {};
228   Операция — static_assert(FunctionInput_MAX == 13, "Need to update");
229   Выбор ветви — switch (PinMaterialType)
231     Ветка MCT_Float1
231       Записывает в PinFunctionType значение FunctionInput_Scalar
231       Выходит из ближайшего цикла или switch — break;
232     Ветка MCT_Float2
232       Записывает в PinFunctionType значение FunctionInput_Vector2
232       Выходит из ближайшего цикла или switch — break;
233     Ветка MCT_Float3
233       Записывает в PinFunctionType значение FunctionInput_Vector3
233       Выходит из ближайшего цикла или switch — break;
234     Ветка MCT_Float4
234       Записывает в PinFunctionType значение FunctionInput_Vector4
234       Выходит из ближайшего цикла или switch — break;
235     Ветка MCT_Texture2D
235       Записывает в PinFunctionType значение FunctionInput_Texture2D
235       Выходит из ближайшего цикла или switch — break;
236     Ветка MCT_TextureCube
236       Записывает в PinFunctionType значение FunctionInput_TextureCube
236       Выходит из ближайшего цикла или switch — break;
237     Ветка MCT_Texture2DArray
237       Записывает в PinFunctionType значение FunctionInput_Texture2DArray
237       Выходит из ближайшего цикла или switch — break;
238     Ветка MCT_VolumeTexture
238       Записывает в PinFunctionType значение FunctionInput_VolumeTexture
238       Выходит из ближайшего цикла или switch — break;
239     Ветка MCT_StaticBool
239       Записывает в PinFunctionType значение FunctionInput_StaticBool
239       Выходит из ближайшего цикла или switch — break;
240     Ветка MCT_MaterialAttributes
240       Записывает в PinFunctionType значение FunctionInput_MaterialAttributes
240       Выходит из ближайшего цикла или switch — break;
241     Ветка MCT_TextureExternal
241       Записывает в PinFunctionType значение FunctionInput_TextureExternal
241       Выходит из ближайшего цикла или switch — break;
242     Ветка MCT_Bool
242       Записывает в PinFunctionType значение FunctionInput_Bool
242       Выходит из ближайшего цикла или switch — break;
243     Ветка MCT_Substrate
243       Записывает в PinFunctionType значение FunctionInput_Substrate
243       Выходит из ближайшего цикла или switch — break;
244     Ветка default
247       Записывает в PinFunctionType значение FunctionInput_Scalar
250   Объявляет — const FVector2D Location = FVector2D(-NodeBounds.GetExtent().X, (InputIndex - Inputs.Num() / 2) * 100);
252   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = FMaterialEditorUtilities::CreateNewMaterialExpression<UMaterialExpressionFunctionInput>( NewGraph, Location, false);
257   Записывает в FunctionInput->bCollapsed значение true
258   Записывает в FunctionInput->InputName значение GetFunctionPinName(PinLinkedToInput)
259   Записывает в FunctionInput->Id значение FGuid::NewGuid()
260   Записывает в FunctionInput->SortPriority значение 10 * InputIndex
261   Записывает в FunctionInput->InputType значение PinFunctionType
265   Объявляет — UMaterialGraphNode* FunctionInputGraphNode = CastChecked<UMaterialGraphNode>(FunctionInput->GraphNode);
266   Перебор — for (UEdGraphPin* OldPin : It.Value)
268     Объявляет — UEdGraphPin* NewPin = FindNewPin(OldPin, OldGuidToNewNode);
269     Если (!ensure(NewPin))
271       Переходит к следующей итерации — continue;
274     Вызывает FunctionInputGraphNode->GetOutputPin(0)->MakeLinkTo(NewPin)
277   Операция — InputIndex++
282 Объявляет — int32 OutputIndex = 0;
283 Перебор — for (auto& It : Outputs)
286   Объявляет — UEdGraphPin* OutputPin = It.Key;
288   Объявляет — const FVector2D Location = FVector2D(NodeBounds.GetExtent().X, (OutputIndex - Outputs.Num() / 2) * 100);
290   Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = FMaterialEditorUtilities::CreateNewMaterialExpression<UMaterialExpressionFunctionOutput>( NewGraph, Location, false);
295   Записывает в FunctionOutput->bCollapsed значение true
296   Записывает в FunctionOutput->OutputName значение GetFunctionPinName(OutputPin)
297   Записывает в FunctionOutput->Id значение FGuid::NewGuid()
298   Записывает в FunctionOutput->SortPriority значение 10 * OutputIndex
300   Объявляет — UMaterialGraphNode* FunctionOutputGraphNode = CastChecked<UMaterialGraphNode>(FunctionOutput->GraphNode);
302   Объявляет — UMaterialGraphNode* NewGraphNode = OldGuidToNewNode.FindRef(OutputPin->GetOwningNode()->NodeGuid);
303   Если (!ensure(NewGraphNode))
305     Переходит к следующей итерации — continue;
310   Объявляет — UEdGraphPin* NewPin = FindNewPin(OutputPin, OldGuidToNewNode);
311   Если (!ensure(NewPin))
313     Переходит к следующей итерации — continue;
315   Вызывает FunctionOutputGraphNode->GetInputPin(0)->MakeLinkTo(NewPin)
317   Операция — OutputIndex++
323 Вызывает NewMaterialEditor->JumpToNode(NewGraph->Nodes[0])
327 Вызывает NewMaterialEditor->UpdateOriginalMaterial()
329 Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnCollapseToFunction", "Collapse to function"));
331 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = FMaterialEditorUtilities::CreateNewMaterialExpression<UMaterialExpressionMaterialFunctionCall>( OldGraph, NodeBounds.GetCenter(), true);
335 Если (!ensure(FunctionCall->SetMaterialFunctionEx(nullptr, NewMaterialFunction)))
337   Завершает вызов без значения
340 Объявляет — UMaterialGraphNode* FunctionCallGraphNode = CastChecked<UMaterialGraphNode>(FunctionCall->GraphNode);
344 Объявляет — int32 InputIndex = 0;
345 Перебор — for (auto& It : Inputs)
347   Объявляет — UEdGraphPin* PinLinkedToInput = It.Key;
348   Объявляет — UEdGraphPin* InputPin = FunctionCallGraphNode->GetInputPin(InputIndex);
349   Если (ensure(InputPin))
351     Вызывает InputPin->MakeLinkTo(PinLinkedToInput)
354   Операция — InputIndex++
360 Объявляет — int32 OutputIndex = 0;
361 Перебор — for (auto& It : Outputs)
363   Перебор — for (UEdGraphPin* PinLinkedToOutput : It.Value)
365     Объявляет — UEdGraphPin* OutputPin = FunctionCallGraphNode->GetOutputPin(OutputIndex);
366     Если (ensure(OutputPin))
368       Вызывает OutputPin->MakeLinkTo(PinLinkedToOutput)
372   Операция — OutputIndex++
377 Вызывает MaterialEditor.DeleteNodes(NodesToCollapse.Array(), false)
380 Вызывает MaterialEditor.FocusWindow()
```

<a id="sym-1058217"></a>

## FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040102

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 76 · function

```
FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040102(UEdGraphPin* Pin)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает 100 * Pin->GetOwningNode()->NodePosY + Pin->GetOwningNode()->GetPinIndex(Pin)
```

<a id="sym-1058218"></a>

## FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040202

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 81 · function

```
FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040202(const TArray<UEdGraphPin*>& PinsA, const TArray<UEdGraphPin*>& PinsB)
```

Лямбда AST · строки 81–97

```
80 Захват лямбды — [&]
82 Объявляет — float PositionA = 0;
83 Перебор — for (UEdGraphPin* Pin : PinsA)
85   Обновляет PositionA операцией += с GetPinSortValue(Pin)
87 Обновляет PositionA операцией /= с PinsA.Num()
89 Объявляет — float PositionB = 0;
90 Перебор — for (UEdGraphPin* Pin : PinsB)
92   Обновляет PositionB операцией += с GetPinSortValue(Pin)
94 Обновляет PositionB операцией /= с PinsB.Num()
96 Возвращает PositionA < PositionB
```

<a id="sym-1058219"></a>

## FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040302

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 99 · function

```
FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040302(UEdGraphPin& PinA, UEdGraphPin& PinB)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&]
100 Возвращает GetPinSortValue(&PinA) < GetPinSortValue(&PinB)
```

<a id="sym-1058220"></a>

## FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040402

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 186 · function

```
FMaterialEditorHelpers::CollapseToFunction::__anonede0dd040402(UEdGraphPin* Pin)
```

Лямбда AST · строки 186–214

```
185 Захват лямбды — [&]
189 Объявляет — FName Name = Pin->PinName;
190 Если (Name.IsNone() || Name == "Output")
194   Объявляет — UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(Pin->GetOwningNode());
195   Если (ensure(Node) && ensure(Node->MaterialExpression))
197     Объявляет — TArray<FString> Captions;
198     Вызывает Node->MaterialExpression->GetCaption(Captions)
199     Если (Captions.Num() > 0)
201       Записывает в Name значение *Captions[0]
207 Цикл с условием — while (UsedPinNames.Contains(Name))
209   Вызывает Name.SetNumber(Name.GetNumber() + 1)
211 Вызывает UsedPinNames.Add(Name)
213 Возвращает Name
```

<a id="sym-1058221"></a>

## FMaterialEditorHelpers::ExpandNode

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 383 · function

```
void FMaterialEditorHelpers::ExpandNode(FMaterialEditor & MaterialEditor)
```

AST · строки 383–424

```
385 Объявляет — TMap<UMaterialGraphNode*, FMaterialEditor*> FunctionCalls;
386 Перебор — for (UObject* NodeObject : MaterialEditor.GetSelectedNodes())
388   Объявляет — UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(NodeObject);
389   Если (!Node)
391     Переходит к следующей итерации — continue;
394   Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCallExpression = Cast<UMaterialExpressionMaterialFunctionCall>(Node->MaterialExpression);
395   Если (!FunctionCallExpression)
397     Переходит к следующей итерации — continue;
400   Объявляет — UMaterialFunctionInterface* MaterialFunction = FunctionCallExpression->MaterialFunction;
401   Если (!MaterialFunction)
403     Переходит к следующей итерации — continue;
406   Объявляет — FMaterialEditor* FunctionMaterialEditor = OpenMaterialEditorForAsset(MaterialFunction);
407   Если (!ensure(FunctionMaterialEditor))
409     Переходит к следующей итерации — continue;
411   Вызывает FunctionCalls.Add(Node, FunctionMaterialEditor)
415 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ExpandNode", "Expand node"));
417 Перебор — for (auto& It : FunctionCalls)
419   Вызывает ExpandNode(MaterialEditor, *It.Value, It.Key)
423 Вызывает MaterialEditor.FocusWindow()
```

<a id="sym-1058222"></a>

## FMaterialEditorHelpers::ExpandNode

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 426 · function

```
void FMaterialEditorHelpers::ExpandNode(FMaterialEditor & MaterialEditor,FMaterialEditor & FunctionMaterialEditor,UMaterialGraphNode * FunctionCallNode)
```

AST · строки 426–696

```
428 Если (!ensure(MaterialEditor.Material) || !ensure(MaterialEditor.Material->MaterialGraph))
431   Завершает вызов без значения
433 Объявляет — UMaterialGraph* Graph = MaterialEditor.Material->MaterialGraph;
435 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCallExpression = CastChecked<UMaterialExpressionMaterialFunctionCall>(FunctionCallNode->MaterialExpression);
438 Объявляет — TMap<FGuid, UMaterialGraphNode*> OldGuidToNewNode;
439 Объявляет — TMap<FGuid, UMaterialExpressionFunctionInput*> IdsToFunctionInputs;
440 Объявляет — TMap<FGuid, UMaterialExpressionFunctionOutput*> IdsToFunctionOutputs;
441 Объявляет — FVector2D PastePositionOffset(ForceInit);
443 Если (!ensure(FunctionMaterialEditor.OriginalMaterial) || !ensure(FunctionMaterialEditor.OriginalMaterial->MaterialGraph))
446   Завершает вызов без значения
449 Объявляет — TSet<UEdGraphNode*> NodesToCopy(FunctionMaterialEditor.OriginalMaterial->MaterialGraph->Nodes);
452 Цикл — for (auto It = NodesToCopy.CreateIterator(); It; ++It)
454   Объявляет — UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(*It);
455   Если (!MaterialNode)
457     Переходит к следующей итерации — continue;
460   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Cast<UMaterialExpressionFunctionInput>(MaterialNode->MaterialExpression);
461   Если (FunctionInput)
463     Вызывает ensure(!IdsToFunctionInputs.Contains(FunctionInput->Id))
464     Вызывает IdsToFunctionInputs.Add(FunctionInput->Id, FunctionInput)
465     Вызывает It.RemoveCurrent()
466     Переходит к следующей итерации — continue;
469   Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(MaterialNode->MaterialExpression);
470   Если (FunctionOutput)
472     Вызывает ensure(!IdsToFunctionOutputs.Contains(FunctionOutput->Id))
473     Вызывает IdsToFunctionOutputs.Add(FunctionOutput->Id, FunctionOutput)
474     Вызывает It.RemoveCurrent()
475     Переходит к следующей итерации — continue;
479 Объявляет — const FString Clipboard = FunctionMaterialEditor.CopyNodesToBuffer(NodesToCopy);
480 Объявляет — const FVector2D PasteLocation(FunctionCallNode->NodePosX, FunctionCallNode->NodePosY);
483 Объявляет — FVector2D AveragePosition = FVector2D::ZeroVector;
484 Перебор — for (UEdGraphNode* Node : NodesToCopy)
486   Обновляет AveragePosition.X операцией += с Node->NodePosX
487   Обновляет AveragePosition.Y операцией += с Node->NodePosY
489 Обновляет AveragePosition операцией /= с NodesToCopy.Num()
490 Записывает в PastePositionOffset значение PasteLocation - AveragePosition
492 Объявляет — TMap<FGuid, FGuid> OldToNewGuids;
493 Вызывает MaterialEditor.PasteNodesHereFromBuffer(PasteLocation, Graph, Clipboard, &OldToNewGuids)
495 Вызывает FindNewNodes(MaterialEditor, OldGuidToNewNode, OldToNewGuids)
498 Объявляет — TArray<UEdGraphPin*> FunctionCallInputPins;
499 Объявляет — TArray<UEdGraphPin*> FunctionCallOutputPins;
501 Объявляет — TArray<UEdGraphPin*> Pins = FunctionCallNode->Pins;
502 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
504   Если (Pins[PinIndex]->Direction == EGPD_Input)
506     Вызывает FunctionCallInputPins.Add(Pins[PinIndex])
508   Иначе
510     Вызывает FunctionCallOutputPins.Add(Pins[PinIndex])
514 Если (!ensure(FunctionCallInputPins.Num() == FunctionCallExpression->FunctionInputs.Num()) || !ensure(FunctionCallOutputPins.Num() == FunctionCallExpression->FunctionOutputs.Num()))
517   Завершает вызов без значения
521 Цикл — for (int32 InputIndex = 0; InputIndex < FunctionCallInputPins.Num(); InputIndex++)
523   Объявляет — UEdGraphPin* FunctionCallInputPin = FunctionCallInputPins[InputIndex];
524   Объявляет — const FFunctionExpressionInput& FunctionCallInput = FunctionCallExpression->FunctionInputs[InputIndex];
525   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = IdsToFunctionInputs.FindRef(FunctionCallInput.ExpressionInputId);
526   Объявляет — UMaterialGraphNode* FunctionInputNode = FunctionInput ? Cast<UMaterialGraphNode>(FunctionInput->GraphNode) : nullptr;
528   Если (!ensure(FunctionInput) || !ensure(FunctionInputNode))
530     Переходит к следующей итерации — continue;
533   Объявляет — UEdGraphPin* PinLinkedToInput = nullptr;
534   Если (FunctionCallInputPin->LinkedTo.Num() > 0)
538     Вызывает ensure(FunctionCallInputPin->LinkedTo.Num() == 1)
539     Записывает в PinLinkedToInput значение FunctionCallInputPin->LinkedTo[0]
541   Иначе
546     Объявляет — TArray<UEdGraphPin*> InputPins;
547     Цикл — for (int32 PinIndex = 0; PinIndex < FunctionInputNode->Pins.Num(); PinIndex++)
549       Если (FunctionInputNode->Pins[PinIndex]->Direction == EGPD_Input)
551         Вызывает InputPins.Add(FunctionInputNode->Pins[PinIndex])
555     Если (!ensure(InputPins.Num() == 1))
557       Переходит к следующей итерации — continue;
560     Если (InputPins[0]->LinkedTo.Num() > 0)
562       Вызывает ensure(InputPins[0]->LinkedTo.Num() == 1)
563       Записывает в PinLinkedToInput значение FindNewPin(InputPins[0]->LinkedTo[0], OldGuidToNewNode)
565     Иначе
569       Объявляет — const FVector2D NewNodePosition = FVector2D(FunctionInputNode->NodePosX, FunctionInputNode->NodePosY) + PastePositionOffset;
571       Выбор ветви — switch (FunctionInput->InputType)
573         Ветка FunctionInput_Scalar
575           Объявляет — UMaterialExpressionConstant* Constant = FMaterialEditorUtilities::CreateNewMaterialExpression<UMaterialExpressionConstant>( Graph, NewNodePosition, false);
579           Записывает в Constant->R значение FunctionInput->PreviewValue.X
580           Записывает в PinLinkedToInput значение CastChecked<UMaterialGraphNode>(Constant->GraphNode)->GetOutputPin(0)
581           Выходит из ближайшего цикла или switch — break;
583         Ветка FunctionInput_Vector2
585           Объявляет — UMaterialExpressionConstant2Vector* Constant = FMaterialEditorUtilities::CreateNewMaterialExpression<UMaterialExpressionConstant2Vector>( Graph, NewNodePosition, false);
589           Записывает в Constant->R значение FunctionInput->PreviewValue.X
590           Записывает в Constant->G значение FunctionInput->PreviewValue.Y
591           Записывает в PinLinkedToInput значение CastChecked<UMaterialGraphNode>(Constant->GraphNode)->GetOutputPin(0)
592           Выходит из ближайшего цикла или switch — break;
594         Ветка FunctionInput_Vector3
596           Объявляет — UMaterialExpressionConstant3Vector* Constant = FMaterialEditorUtilities::CreateNewMaterialExpression<UMaterialExpressionConstant3Vector>( Graph, NewNodePosition, false);
600           Записывает в Constant->Constant значение FLinearColor(FunctionInput->PreviewValue)
601           Записывает в PinLinkedToInput значение CastChecked<UMaterialGraphNode>(Constant->GraphNode)->GetOutputPin(0)
602           Выходит из ближайшего цикла или switch — break;
604         Ветка FunctionInput_Vector4
606           Объявляет — UMaterialExpressionConstant4Vector* Constant = FMaterialEditorUtilities::CreateNewMaterialExpression<UMaterialExpressionConstant4Vector>( Graph, NewNodePosition, false);
610           Записывает в Constant->Constant значение FLinearColor(FunctionInput->PreviewValue)
611           Записывает в PinLinkedToInput значение CastChecked<UMaterialGraphNode>(Constant->GraphNode)->GetOutputPin(0)
612           Выходит из ближайшего цикла или switch — break;
614         Ветка default
614           Выходит из ближайшего цикла или switch — break;
619   Если (!PinLinkedToInput)
622     Переходит к следующей итерации — continue;
625   Объявляет — TArray<UEdGraphPin*> OutputPins;
626   Цикл — for (int32 PinIndex = 0; PinIndex < FunctionInputNode->Pins.Num(); PinIndex++)
628     Если (FunctionInputNode->Pins[PinIndex]->Direction == EGPD_Output)
630       Вызывает OutputPins.Add(FunctionInputNode->Pins[PinIndex])
634   Если (!ensure(OutputPins.Num() == 1))
636     Переходит к следующей итерации — continue;
639   Перебор — for (UEdGraphPin* LinkedToInMaterialFunction : OutputPins[0]->LinkedTo)
641     Объявляет — UEdGraphPin* LinkedToInPastedNodes = FindNewPin(LinkedToInMaterialFunction, OldGuidToNewNode);
642     Если (ensure(LinkedToInPastedNodes))
644       Вызывает PinLinkedToInput->MakeLinkTo(LinkedToInPastedNodes)
650 Цикл — for (int32 OutputIndex = 0; OutputIndex < FunctionCallOutputPins.Num(); OutputIndex++)
652   Объявляет — UEdGraphPin* FunctionCallOutputPin = FunctionCallOutputPins[OutputIndex];
653   Объявляет — const FFunctionExpressionOutput& FunctionCallOutput = FunctionCallExpression->FunctionOutputs[OutputIndex];
654   Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = IdsToFunctionOutputs.FindRef(FunctionCallOutput.ExpressionOutputId);
655   Объявляет — UMaterialGraphNode* FunctionOutputNode = FunctionOutput ? Cast<UMaterialGraphNode>(FunctionOutput->GraphNode) : nullptr;
657   Если (!ensure(FunctionOutput) || !ensure(FunctionOutputNode))
659     Переходит к следующей итерации — continue;
662   Объявляет — TArray<UEdGraphPin*> InputPins;
663   Цикл — for (int32 PinIndex = 0; PinIndex < FunctionOutputNode->Pins.Num(); PinIndex++)
665     Если (FunctionOutputNode->Pins[PinIndex]->Direction == EGPD_Input)
667       Вызывает InputPins.Add(FunctionOutputNode->Pins[PinIndex])
671   Если (!ensure(InputPins.Num() == 1))
673     Переходит к следующей итерации — continue;
675   Если (InputPins[0]->LinkedTo.Num() == 0)
678     Переходит к следующей итерации — continue;
680   Вызывает ensure(InputPins[0]->LinkedTo.Num() == 1)
682   Объявляет — UEdGraphPin* LinkedToInPastedNodes = FindNewPin(InputPins[0]->LinkedTo[0], OldGuidToNewNode);
683   Если (!ensure(LinkedToInPastedNodes))
685     Переходит к следующей итерации — continue;
688   Перебор — for (UEdGraphPin* PinLinkedToOutput : FunctionCallOutputPin->LinkedTo)
690     Вызывает PinLinkedToOutput->MakeLinkTo(LinkedToInPastedNodes)
695 Вызывает MaterialEditor.DeleteNodes({ FunctionCallNode }, false)
```

<a id="sym-1058223"></a>

## FMaterialEditorHelpers::GetNodesBounds

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 698 · function

```
FBox2D FMaterialEditorHelpers::GetNodesBounds(FMaterialEditor & MaterialEditor,const TSet<UEdGraphNode * > & Nodes)
```

AST · строки 698–710

```
700 Объявляет — FBox2D Bounds(ForceInit);
701 Перебор — for (UEdGraphNode* Node : Nodes)
703   Объявляет — FSlateRect Rect;
704   Вызывает MaterialEditor.GetBoundsForNode(Node, Rect, 0)
706   Обновляет Bounds операцией += с Rect.GetBottomLeft()
707   Обновляет Bounds операцией += с Rect.GetTopRight()
709 Возвращает Bounds
```

<a id="sym-1058224"></a>

## FMaterialEditorHelpers::FindNewNodes

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 712 · function

```
void FMaterialEditorHelpers::FindNewNodes(FMaterialEditor & MaterialEditor,TMap<FGuid,UMaterialGraphNode * > & OutOldGuidToNewNode,const TMap<FGuid,FGuid> & OldToNewGuids)
```

AST · строки 712–732

```
714 Если (!ensure(MaterialEditor.Material) || !ensure(MaterialEditor.Material->MaterialGraph))
717   Завершает вызов без значения
719 Объявляет — UMaterialGraph* Graph = MaterialEditor.Material->MaterialGraph;
721 Объявляет — TMap<FGuid, UMaterialGraphNode*> GuidToNode;
722 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
724   Вызывает GuidToNode.Add(Node->NodeGuid, Cast<UMaterialGraphNode>(Node))
727 Перебор — for (auto& It : OldToNewGuids)
729   Вызывает OutOldGuidToNewNode.Add(It.Key, GuidToNode.FindRef(It.Value))
```

<a id="sym-1058225"></a>

## FMaterialEditorHelpers::FindNewPin

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 734 · function

```
UEdGraphPin * FMaterialEditorHelpers::FindNewPin(UEdGraphPin * OldPin,const TMap<FGuid,UMaterialGraphNode * > & OldGuidToNewNode)
```

AST · строки 734–760

```
736 Если (!ensure(OldPin) || !ensure(OldPin->GetOwningNode()))
738   Возвращает nullptr
741 Объявляет — UMaterialGraphNode* NewGraphNode = OldGuidToNewNode.FindRef(OldPin->GetOwningNode()->NodeGuid);
742 Если (!ensure(NewGraphNode))
744   Возвращает nullptr
750 Объявляет — UEdGraphPin* NewPin = nullptr;
751 Перебор — for (UEdGraphPin* Pin : NewGraphNode->Pins)
753   Если (Pin->PinId == OldPin->PinId)
755     Записывает в NewPin значение Pin
758 Вызывает ensure(NewPin)
759 Возвращает NewPin
```

<a id="sym-1058226"></a>

## FMaterialEditorHelpers::OpenMaterialEditorForAsset

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.cpp, строка 762 · function

```
FMaterialEditor * FMaterialEditorHelpers::OpenMaterialEditorForAsset(UObject * Asset)
```

AST · строки 762–776

```
764 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
765 Вызывает AssetEditorSubsystem->OpenEditorForAsset(Asset)
767 Объявляет — IAssetEditorInstance* AssetEditor = AssetEditorSubsystem->FindEditorForAsset(Asset, true);
768 Если (!ensure(AssetEditor) || // Clumsy type safety check just in case - see FMaterialEditor::GetToolkitFName !ensure(AssetEditor->GetEditorName() == "MaterialEditor"))
772   Возвращает nullptr
775 Возвращает static_cast<FMaterialEditor*>(AssetEditor)
```

<a id="sym-1058227"></a>

## FMaterialEditorHelpers::CollapseToFunction

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.h, строка 15 · prototype

```
void FMaterialEditorHelpers::CollapseToFunction(FMaterialEditor & MaterialEditor)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058216)

<a id="sym-1058228"></a>

## FMaterialEditorHelpers::ExpandNode

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.h, строка 16 · prototype

```
void FMaterialEditorHelpers::ExpandNode(FMaterialEditor & MaterialEditor)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058221)

<a id="sym-1058229"></a>

## FMaterialEditorHelpers::ExpandNode

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.h, строка 17 · prototype

```
void FMaterialEditorHelpers::ExpandNode(FMaterialEditor & MaterialEditor,FMaterialEditor & FunctionMaterialEditor,UMaterialGraphNode * FunctionCallNode)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058222)

<a id="sym-1058230"></a>

## FMaterialEditorHelpers::OpenMaterialEditorForAsset

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.h, строка 18 · prototype

```
FMaterialEditor * FMaterialEditorHelpers::OpenMaterialEditorForAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058226)

<a id="sym-1058231"></a>

## FMaterialEditorHelpers::GetNodesBounds

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.h, строка 20 · prototype

```
FBox2D FMaterialEditorHelpers::GetNodesBounds(FMaterialEditor & MaterialEditor,const TSet<UEdGraphNode * > & Nodes)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058223)

<a id="sym-1058232"></a>

## FMaterialEditorHelpers::FindNewNodes

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.h, строка 21 · prototype

```
void FMaterialEditorHelpers::FindNewNodes(FMaterialEditor & MaterialEditor,TMap<FGuid,UMaterialGraphNode * > & OutOldGuidToNewNode,const TMap<FGuid,FGuid> & OldToNewGuids)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058224)

<a id="sym-1058233"></a>

## FMaterialEditorHelpers::FindNewPin

Source/Editor/MaterialEditor/Private/MaterialEditorHelpers.h, строка 22 · prototype

```
UEdGraphPin * FMaterialEditorHelpers::FindNewPin(UEdGraphPin * OldPin,const TMap<FGuid,UMaterialGraphNode * > & OldGuidToNewNode)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058225)

<a id="sym-1058234"></a>

## FMaterialInstanceParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 56 · function

```
TSharedRef<IDetailCustomization> FMaterialInstanceParameterDetails::MakeInstance(UMaterialEditorInstanceConstant * MaterialInstance,SMaterialLayersFunctionsInstanceWrapper * InMaterialLayersFunctionsInstance,FGetShowHiddenParameters InShowHiddenDelegate)
```

AST · строки 56–59

```
58 Возвращает MakeShareable(new FMaterialInstanceParameterDetails(MaterialInstance, InMaterialLayersFunctionsInstance, InShowHiddenDelegate))
```

<a id="sym-1058235"></a>

## FMaterialInstanceParameterDetails::FMaterialInstanceParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 61 · function

```
FMaterialInstanceParameterDetails::FMaterialInstanceParameterDetails(UMaterialEditorInstanceConstant * MaterialInstance,SMaterialLayersFunctionsInstanceWrapper * InMaterialLayersFunctionsInstance,FGetShowHiddenParameters InShowHiddenDelegate)
```

AST · строки 61–66

```
62 Инициализирует — : MaterialEditorInstance(MaterialInstance) , MaterialLayersFunctionsInstance(InMaterialLayersFunctionsInstance) , ShowHiddenDelegate(InShowHiddenDelegate)
65 Пустое тело функции.
```

<a id="sym-1058236"></a>

## FMaterialInstanceParameterDetails::GetFunctionParentPath

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 68 · function

```
FString FMaterialInstanceParameterDetails::GetFunctionParentPath() const
```

AST · строки 68–76

```
70 Объявляет — FString PathString;
71 Если (MaterialEditorInstance->SourceFunction)
73   Записывает в PathString значение MaterialEditorInstance->SourceFunction->Parent->GetPathName()
75 Возвращает PathString
```

<a id="sym-1058237"></a>

## UpdateBlendModeEnum

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 78 · prototype

```
void UpdateBlendModeEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1058238"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 80 · function

```
void FMaterialInstanceParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 80–379

```
82 Записывает в PropertyUtilities значение DetailLayout.GetPropertyUtilities()
85 Вызывает UpdateBlendModeEnum()
88 Объявляет — FName GroupsCategoryName = TEXT("ParameterGroups");
89 Объявляет — IDetailCategoryBuilder& GroupsCategory = DetailLayout.EditCategory(GroupsCategoryName, LOCTEXT("MICParamGroupsTitle", "Parameter Groups"));
91 Объявляет — FMaterialEditorValidatorContext ValidationContext;
93 Если (UMaterialEditorValidationSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMaterialEditorValidationSubsystem>())
95   Объявляет — const bool bWarn = !Subsystem->Validate(MaterialEditorInstance->GetMaterialInterface(), ValidationContext);
96   Если (bWarn)
99     Объявляет — const bool bHasHyperlink = ValidationContext.HyperlinkAction.IsBound();
100     Объявляет — const FSimpleDelegate HyperlinkAction = ValidationContext.HyperlinkAction;
101     Объявляет — const FText HyperlinkText = ValidationContext.HyperlinkText;
102     Операция — GroupsCategory.AddCustomRow(LOCTEXT("ValidationWarningRow", "Validation Warning")) .WholeRowContent() [ SNew(SWarningOrErrorBox) .Message(ValidationContext.Message) [ SNew(SButton) .ContentPadding(FMargin(4.0, 6.0)) .ToolTipText(HyperlinkText) .Visibility(bHasHyperlink ? EVisibility::Visible : EVisibility::Collapsed) .OnClicked_Lambda([HyperlinkAction]() { HyperlinkAction.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
127 Объявляет — TSharedRef<IPropertyHandle> ParameterGroupsProperty = DetailLayout.GetProperty("ParameterGroups");
128 Вызывает CreateGroupsWidget(ParameterGroupsProperty, GroupsCategory)
129 Вызывает CreateParameterCollectionOverrideCategory(ParameterGroupsProperty, DetailLayout)
132 Объявляет — const FName DefaultCategoryName = NAME_None;
133 Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailLayout.EditCategory(DefaultCategoryName);
134 Вызывает DetailLayout.HideProperty("MaterialLayersParameterValues")
135 Если (MaterialEditorInstance->bIsFunctionPreviewMaterial)
138   Объявляет — bool bShowParent = false;
139   Если (MaterialEditorInstance->SourceFunction->GetMaterialFunctionUsage() != EMaterialFunctionUsage::Default)
141     Записывает в bShowParent значение true
143   Если (bShowParent)
145     Объявляет — TSharedRef<IPropertyHandle> ParentPropertyHandle = DetailLayout.GetProperty("Parent");
146     Объявляет — IDetailPropertyRow& ParentPropertyRow = DefaultCategory.AddProperty(ParentPropertyHandle);
147     Вызывает ParentPropertyHandle->MarkResetToDefaultCustomized()
149     Объявляет — TSharedPtr<SWidget> NameWidget;
150     Объявляет — TSharedPtr<SWidget> ValueWidget;
151     Объявляет — FDetailWidgetRow Row;
153     Вызывает ParentPropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
155     Вызывает ParentPropertyHandle->ClearResetToDefaultCustomized()
157     Объявляет — const bool bShowChildren = true;
158     Операция — ParentPropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SObjectPropertyEntryBox) .ObjectPath(this, &FMaterialInstanceParameterDetails::GetFunctionParentPath) .AllowedClass(UMaterialFunctionInterface::StaticClass()) .ThumbnailPool(DetailLayout.GetThumbnailPool()) .AllowClear(true) .OnObjectChanged(this, &FMaterialInstanceParameterDetails::OnAssetChanged, ParentPropertyHandle) .OnShouldSetAsset(this, &FMaterialInstanceParameterDetails::OnShouldSetAsset) .NewAssetFactories(TArray<UFactory*>()) ]
179     Вызывает ValueWidget.Reset()
183   Иначе
185     Вызывает DetailLayout.HideProperty("Parent")
188   Вызывает DetailLayout.HideProperty("PostProcessOverrides")
189   Вызывает DetailLayout.HideProperty("PhysMaterial")
190   Вызывает DetailLayout.HideProperty("LightmassSettings")
191   Вызывает DetailLayout.HideProperty("bUseOldStyleMICEditorGroups")
192   Вызывает DetailLayout.HideProperty("ParameterGroups")
193   Вызывает DetailLayout.HideProperty("RefractionDepthBias")
194   Вызывает DetailLayout.HideProperty("bOverrideSubsurfaceProfile")
195   Вызывает DetailLayout.HideProperty("SubsurfaceProfile")
196   Вызывает DetailLayout.HideProperty("bOverrideSpecularProfile")
197   Вызывает DetailLayout.HideProperty("SpecularProfile")
198   Вызывает DetailLayout.HideProperty("bOverrideToonProfile")
199   Вызывает DetailLayout.HideProperty("ToonProfile")
200   Вызывает DetailLayout.HideProperty("BasePropertyOverrides")
202 Иначе
204   Вызывает DetailLayout.HideProperty("PostProcessOverrides")
205   Вызывает CreatePostProcessOverrideWidgets(DetailLayout)
208   Объявляет — TSharedRef<IPropertyHandle> ParentPropertyHandle = DetailLayout.GetProperty("Parent");
209   Объявляет — IDetailPropertyRow& ParentPropertyRow = DefaultCategory.AddProperty(ParentPropertyHandle);
211   Объявляет — TSharedRef<SObjectPropertyEntryBox> ParentValueWidget = SNew(SObjectPropertyEntryBox) .PropertyHandle(ParentPropertyHandle) .AllowedClass(UMaterialInterface::StaticClass()) .ThumbnailPool(DetailLayout.GetThumbnailPool()) .AllowClear(true) .OnShouldSetAsset(this, &FMaterialInstanceParameterDetails::OnShouldSetAsset);
218   Объявляет — float ParentValueMinDesiredWidth, ParentValueMaxDesiredWidth;
219   Вызывает ParentValueWidget->GetDesiredWidth(ParentValueMinDesiredWidth, ParentValueMaxDesiredWidth)
221   Объявляет — const bool bShowChildren = true;
222   Операция — ParentPropertyRow.CustomWidget(bShowChildren) .NameContent() [ ParentPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(ParentValueMinDesiredWidth) .MaxDesiredWidth(ParentValueMaxDesiredWidth) [ ParentValueWidget ]
235   Вызывает DetailLayout.HideProperty("PhysMaterial")
236   Вызывает DetailLayout.HideProperty("bOverridePhysMaterial")
240   Объявляет — TAttribute<bool> IsPhysMatOverrideEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this]() { return (bool)MaterialEditorInstance->bOverridePhysMaterial; }));
241   Объявляет — TSharedRef<IPropertyHandle> PhysMatPropHandle = DetailLayout.GetProperty("PhysMaterial");
242   Объявляет — IDetailPropertyRow& PhysMatPropertyRow = DefaultCategory.AddProperty(PhysMatPropHandle);
244   Объявляет — FResetToDefaultHandler ResetPhysMatPropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { if (MaterialEditorInstance->Parent) { InHandle->SetValue(MaterialEditorInstance->Parent->GetPhysicalMaterial()); } });
251   Объявляет — FResetToDefaultOverride ResetPhysMatPropertyOverride = FResetToDefaultOverride::Create(ResetPhysMatPropertyHandler);
253   Вызывает PhysMatPropertyRow .EditCondition(IsPhysMatOverrideEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->bOverridePhysMaterial = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .OverrideResetToDefault(ResetPhysMatPropertyOverride)
265   Вызывает DetailLayout.HideProperty("LightmassSettings")
266   Вызывает CreateLightmassOverrideWidgets(DetailLayout)
267   Вызывает DetailLayout.HideProperty("bUseOldStyleMICEditorGroups")
268   Вызывает DetailLayout.HideProperty("ParameterGroups")
271   Объявляет — FIsResetToDefaultVisible IsRefractionDepthBiasPropertyResetVisible = FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { float BiasValue; float ParentBiasValue; return MaterialEditorInstance->SourceInstance->GetRefractionSettings(BiasValue) && MaterialEditorInstance->Parent->GetRefractionSettings(ParentBiasValue) && BiasValue != ParentBiasValue; });
278   Объявляет — FResetToDefaultHandler ResetRefractionDepthBiasPropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { MaterialEditorInstance->Parent->GetRefractionSettings(MaterialEditorInstance->RefractionDepthBias); });
281   Объявляет — FResetToDefaultOverride ResetRefractionDepthBiasPropertyOverride = FResetToDefaultOverride::Create(IsRefractionDepthBiasPropertyResetVisible, ResetRefractionDepthBiasPropertyHandler);
282   Объявляет — IDetailPropertyRow& PropertyRow = DefaultCategory.AddProperty("RefractionDepthBias");
283   Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::ShouldShowMaterialRefractionSettings)))
284   Вызывает PropertyRow.OverrideResetToDefault(ResetRefractionDepthBiasPropertyOverride)
289   Объявляет — static FName GroupName(TEXT("MaterialPropertyOverrideGroup"));
290   Объявляет — IDetailGroup& MaterialPropertyOverrideGroup = DefaultCategory.AddGroup(GroupName, LOCTEXT("MaterialPropertyOverrideGroup", "Material Property Overrides"), false, false);
293   Вызывает DetailLayout.HideProperty("bOverrideSubsurfaceProfile")
294   Вызывает DetailLayout.HideProperty("SubsurfaceProfile")
295   Вызывает DetailLayout.HideProperty("bOverrideSpecularProfile")
296   Вызывает DetailLayout.HideProperty("SpecularProfile")
297   Вызывает DetailLayout.HideProperty("bOverrideToonProfile")
298   Вызывает DetailLayout.HideProperty("ToonProfile")
299   Вызывает DetailLayout.HideProperty("BasePropertyOverrides")
303   Объявляет — TAttribute<bool> IsParamEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this](){ return (bool)MaterialEditorInstance->bOverrideSubsurfaceProfile; }));
305   Объявляет — IDetailPropertyRow& PropertyRow = MaterialPropertyOverrideGroup.AddPropertyRow(DetailLayout.GetProperty("SubsurfaceProfile"));
306   Вызывает PropertyRow .EditCondition(IsParamEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->bOverrideSubsurfaceProfile = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::ShouldShowSubsurfaceProfile)))
317   Если (Substrate::IsSubstrateEnabled())
319     Объявляет — TAttribute<bool> IsSpecProfileParamEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this](){ return (bool)MaterialEditorInstance->bOverrideSpecularProfile; }));
321     Объявляет — IDetailPropertyRow& SpecProfilePropertyRow = MaterialPropertyOverrideGroup.AddPropertyRow(DetailLayout.GetProperty("SpecularProfile"));
322     Вызывает SpecProfilePropertyRow .EditCondition(IsSpecProfileParamEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->bOverrideSpecularProfile = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::ShouldShowSpecularProfile)))
332     Объявляет — TAttribute<bool> IsToonProfileParamEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this](){ return (bool)MaterialEditorInstance->bOverrideToonProfile; }));
334     Объявляет — IDetailPropertyRow& ToonProfilePropertyRow = MaterialPropertyOverrideGroup.AddPropertyRow(DetailLayout.GetProperty("ToonProfile"));
335     Вызывает ToonProfilePropertyRow .EditCondition(IsToonProfileParamEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->bOverrideToonProfile = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::ShouldShowToonProfile)))
346   Вызывает CreateBasePropertyOverrideWidgets(DetailLayout, MaterialPropertyOverrideGroup)
349   Вызывает MaterialPropertyOverrideGroup.AddPropertyRow(DetailLayout.GetProperty("NaniteOverrideMaterial"))
352   Вызывает CreateUsageFlagOverrideWidgets(DetailLayout, DefaultCategory)
357   Объявляет — IDetailPropertyRow& PropertyRow = DefaultCategory.AddProperty("EnumerationObjects");
358   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow.GetPropertyHandle();
359   Если (PropertyHandle->IsValidHandle())
362     Объявляет — auto ForceRefresh = FSimpleDelegate::CreateLambda([&DetailLayout]() { DetailLayout.ForceRefreshDetails(); });
363     Вызывает PropertyHandle->SetOnPropertyValueChanged(ForceRefresh)
364     Вызывает PropertyHandle->SetOnChildPropertyValueChanged(ForceRefresh)
370 Объявляет — FName PreviewingCategoryName = TEXT("Previewing");
371 Объявляет — IDetailCategoryBuilder& PreviewingCategory = DetailLayout.EditCategory(PreviewingCategoryName, LOCTEXT("MICPreviewingCategoryTitle", "Previewing"));
373 Объявляет — TArray<UObject*> ExternalObjects;
374 Вызывает ExternalObjects.Add(MaterialEditorInstance->SourceInstance)
376 Вызывает PreviewingCategory.AddExternalObjectProperty(ExternalObjects, TEXT("PreviewMesh"))
378 Вызывает DefaultCategory.AddExternalObjectProperty(ExternalObjects, TEXT("AssetUserData"), EPropertyLocation::Advanced)
```

<a id="sym-1058239"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20102

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 113 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20102()
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [HyperlinkAction]
114 Вызывает HyperlinkAction.ExecuteIfBound()
115 Возвращает FReply::Handled()
```

<a id="sym-1058240"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20202

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 240 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20202()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [this]
240 Возвращает (bool)MaterialEditorInstance->bOverridePhysMaterial
```

<a id="sym-1058241"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20302

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 244 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20302(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 244–249

```
244 Захват лямбды — [this]
245 Если (MaterialEditorInstance->Parent)
247   Вызывает InHandle->SetValue(MaterialEditorInstance->Parent->GetPhysicalMaterial())
```

<a id="sym-1058242"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20402

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 255 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20402(bool NewValue)
```

Лямбда AST · строки 255–259

```
255 Захват лямбды — [this]
256 Записывает в MaterialEditorInstance->bOverridePhysMaterial значение (uint32)NewValue
257 Вызывает MaterialEditorInstance->PostEditChange()
258 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058243"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20502

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 271 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20502(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 271–277

```
271 Захват лямбды — [this]
272 Объявляет — float BiasValue;
273 Объявляет — float ParentBiasValue;
274 Возвращает MaterialEditorInstance->SourceInstance->GetRefractionSettings(BiasValue) && MaterialEditorInstance->Parent->GetRefractionSettings(ParentBiasValue) && BiasValue != ParentBiasValue
```

<a id="sym-1058244"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20602

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 278 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20602(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 278–280

```
278 Захват лямбды — [this]
279 Вызывает MaterialEditorInstance->Parent->GetRefractionSettings(MaterialEditorInstance->RefractionDepthBias)
```

<a id="sym-1058245"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20702

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 303 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20702()
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [this]
303 Возвращает (bool)MaterialEditorInstance->bOverrideSubsurfaceProfile
```

<a id="sym-1058246"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20802

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 308 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20802(bool NewValue)
```

Лямбда AST · строки 308–312

```
308 Захват лямбды — [this]
309 Записывает в MaterialEditorInstance->bOverrideSubsurfaceProfile значение (uint32)NewValue
310 Вызывает MaterialEditorInstance->PostEditChange()
311 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058247"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20902

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 319 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20902()
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — [this]
319 Возвращает (bool)MaterialEditorInstance->bOverrideSpecularProfile
```

<a id="sym-1058248"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20a02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 324 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20a02(bool NewValue)
```

Лямбда AST · строки 324–328

```
324 Захват лямбды — [this]
325 Записывает в MaterialEditorInstance->bOverrideSpecularProfile значение (uint32)NewValue
326 Вызывает MaterialEditorInstance->PostEditChange()
327 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058249"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20b02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 332 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20b02()
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this]
332 Возвращает (bool)MaterialEditorInstance->bOverrideToonProfile
```

<a id="sym-1058250"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20c02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 337 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20c02(bool NewValue)
```

Лямбда AST · строки 337–341

```
337 Захват лямбды — [this]
338 Записывает в MaterialEditorInstance->bOverrideToonProfile значение (uint32)NewValue
339 Вызывает MaterialEditorInstance->PostEditChange()
340 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058251"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20d02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 362 · function

```
FMaterialInstanceParameterDetails::CustomizeDetails::__anon2ac7dbd20d02()
```

Лямбда AST · строки 362–362

```
362 Захват лямбды — [&DetailLayout]
362 Вызывает DetailLayout.ForceRefreshDetails()
```

<a id="sym-1058252"></a>

## FMaterialInstanceParameterDetails::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 381 · function

```
void FMaterialInstanceParameterDetails::CreateGroupsWidget(TSharedRef<IPropertyHandle> ParameterGroupsProperty,IDetailCategoryBuilder & GroupsCategory)
```

AST · строки 381–535

```
383 Объявляет — bool bShowSaveButtons = false;
384 Вызывает check(MaterialEditorInstance)
386 Операция — struct FGroupData { IDetailGroup* Group = nullptr; TArray<int32> AffectedGroupsIndices; }
391 Объявляет — TMap<FName, FGroupData> GroupNameToData;
393 Цикл — for (int32 GroupIdx = 0; GroupIdx < MaterialEditorInstance->ParameterGroups.Num(); ++GroupIdx)
395   Объявляет — FEditorParameterGroup& ParameterGroup = MaterialEditorInstance->ParameterGroups[GroupIdx];
396   Если (ParameterGroup.GroupAssociation != EMaterialParameterAssociation::GlobalParameter || ParameterGroup.GroupName == FMaterialPropertyHelpers::LayerParamName)
399     Переходит к следующей итерации — continue;
402   Записывает в bShowSaveButtons значение true
403   Объявляет — bool bCreateGroup = false;
404   Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num() && !bCreateGroup; ++ParamIdx)
406     Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
407     Объявляет — const bool bIsVisible = MaterialEditorInstance->VisibleExpressions.Contains(Parameter->ParameterInfo) && FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter(Parameter);
408     Записывает в bCreateGroup значение bIsVisible && (!MaterialEditorInstance->bShowOnlyOverrides || FMaterialPropertyHelpers::IsOverriddenExpression(Parameter))
411   Если (!bCreateGroup)
413     Переходит к следующей итерации — continue;
416   Объявляет — IDetailGroup* DetailGroup = nullptr;
417   Объявляет — TArray<FString> GroupParts;
418   Вызывает ParameterGroup.GroupName.ToString().ParseIntoArray(GroupParts, TEXT("|"))
420   Объявляет — FString Path;
421   Перебор — for (FString Part : GroupParts)
423     Вызывает Part.TrimStartAndEndInline()
425     Если (!Path.IsEmpty())
427       Обновляет Path операцией += с "|"
429     Обновляет Path операцией += с Part
431     Объявляет — FGroupData& GroupData = GroupNameToData.FindOrAdd(FName(Path));
432     Если (!GroupData.Group)
434       Если (!DetailGroup)
436         Записывает в GroupData.Group значение &GroupsCategory.AddGroup(FName(Part), FText::FromString(FName::NameToDisplayString(Part, false)), false, true)
438       Иначе
440         Записывает в GroupData.Group значение &DetailGroup->AddGroup(FName(Part), FText::FromString(FName::NameToDisplayString(Part, false)), true)
444     Записывает в DetailGroup значение GroupData.Group
445     Вызывает GroupData.AffectedGroupsIndices.Add(GroupIdx)
448   Вызывает check(DetailGroup)
449   Вызывает CreateSingleGroupWidget(ParameterGroup, ParameterGroupsProperty->GetChildHandle(GroupIdx), *DetailGroup)
452 Перебор — for (const TPair<FName, FGroupData>& It : GroupNameToData)
454   Объявляет — FUIAction CopyAction( FExecuteAction::CreateSP(this, &FMaterialInstanceParameterDetails::OnCopyParameterValues, It.Value.AffectedGroupsIndices), FCanExecuteAction::CreateSP(this, &FMaterialInstanceParameterDetails::CanCopyParameterValues, It.Value.AffectedGroupsIndices));
457   Объявляет — FUIAction PasteAction( FExecuteAction::CreateSP(this, &FMaterialInstanceParameterDetails::OnPasteParameterValues, It.Value.AffectedGroupsIndices), FCanExecuteAction::CreateSP(this, &FMaterialInstanceParameterDetails::CanPasteParameterValues, It.Value.AffectedGroupsIndices));
460   Объявляет — FDetailWidgetRow& HeaderRow = It.Value.Group->HeaderRow() .CopyAction(CopyAction) .PasteAction(PasteAction) .NameContent() [ SNew(STextBlock) .Text(FText::FromName(It.Value.Group->GetGroupName())) ];
469   Вызывает HeaderRow.AddCustomContextMenuAction(FUIAction( FExecuteAction::CreateSP(this, &FMaterialInstanceParameterDetails::EnableGroupParameters, It.Value.AffectedGroupsIndices, true)), LOCTEXT("ToggleParametersEnable", "Enable All Parameters"), LOCTEXT("ToggleParametersEnableTooltip", "Enable All Parameters in group"), FSlateIcon())
475   Вызывает HeaderRow.AddCustomContextMenuAction(FUIAction( FExecuteAction::CreateSP(this, &FMaterialInstanceParameterDetails::EnableGroupParameters, It.Value.AffectedGroupsIndices, false)), LOCTEXT("ToggleParametersDisable", "Disable All Parameters"), LOCTEXT("ToggleParametersDisableTooltip", "Disable All Parameters in group"), FSlateIcon())
485 Если (bShowSaveButtons)
487   Объявляет — FDetailWidgetRow& SaveInstanceRow = GroupsCategory.AddCustomRow(LOCTEXT("SaveInstances", "Save Instances"));
488   Объявляет — FOnClicked OnChildButtonClicked;
489   Объявляет — FOnClicked OnSiblingButtonClicked;
490   Объявляет — UMaterialInterface* LocalSourceInstance = MaterialEditorInstance->SourceInstance;
491   Объявляет — UObject* LocalEditorInstance = MaterialEditorInstance;
492   Если (!MaterialEditorInstance->bIsFunctionPreviewMaterial)
494     Записывает в OnChildButtonClicked значение FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance, LocalSourceInstance, LocalEditorInstance)
495     Записывает в OnSiblingButtonClicked значение FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance, ToRawPtr(MaterialEditorInstance->SourceInstance->Parent), LocalEditorInstance)
497   Иначе
499     Записывает в OnChildButtonClicked значение FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewFunctionInstance, ImplicitConv<UMaterialFunctionInterface*>(MaterialEditorInstance->SourceFunction), LocalSourceInstance, LocalEditorInstance)
501     Записывает в OnSiblingButtonClicked значение FOnClicked::CreateStatic(&FMaterialPropertyHelpers::OnClickedSaveNewFunctionInstance, ImplicitConv<UMaterialFunctionInterface*>(MaterialEditorInstance->SourceFunction->Parent), LocalSourceInstance, LocalEditorInstance)
504   Операция — SaveInstanceRow.ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("SaveSibling", "Save Sibling")) .HAlign(HAlign_Center) .OnClicked(OnSiblingButtonClicked) .ToolTipText(LOCTEXT("SaveToSiblingInstance", "Save to Sibling Instance")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SButton) .Text(LOCTEXT("SaveChild", "Save Child")) .HAlign(HAlign_Center) .OnClicked(OnChildButtonClicked) .ToolTipText(LOCTEXT("SaveToChildInstance", "Save to Child Instance")) ] ]
```

<a id="sym-1058253"></a>

## FMaterialInstanceParameterDetails::CreateParameterCollectionOverrideCategory

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 537 · function

```
void FMaterialInstanceParameterDetails::CreateParameterCollectionOverrideCategory(TSharedRef<IPropertyHandle> ParameterGroupsProperty,IDetailLayoutBuilder & DetailLayout)
```

AST · строки 537–622

```
539 Если (!MaterialEditorInstance || !MaterialEditorInstance->SourceInstance)
541   Завершает вызов без значения
544 Операция — struct FParameterEntry { UDEditorParameterCollectionParameterValue* ParameterValue; TSharedPtr<IPropertyHandle> ParameterValueProperty; }
550 Объявляет — TMap<UMaterialParameterCollection*, TArray<FParameterEntry>> ParameterCollectionSharedOverrideMap;
552 Цикл — for (int32 GroupIdx = 0; GroupIdx < MaterialEditorInstance->ParameterGroups.Num(); ++GroupIdx)
554   Объявляет — TSharedPtr<IPropertyHandle> ParameterGroupProperty = ParameterGroupsProperty->GetChildHandle(GroupIdx)->GetChildHandle("Parameters");
556   Объявляет — FEditorParameterGroup& ParameterGroup = MaterialEditorInstance->ParameterGroups[GroupIdx];
557   Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num(); ++ParamIdx)
559     Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
560     Если (UDEditorParameterCollectionParameterValue* ParameterCollectionParam = Cast<UDEditorParameterCollectionParameterValue>(Parameter))
563       Перебор — for (const FMaterialParameterCollectionInfo& CollectionInfo : MaterialEditorInstance->SourceInstance->GetCachedExpressionData().ParameterCollectionInfos)
565         Объявляет — FMaterialParameterMetadata Result;
566         Если (ParameterCollectionParam->GetValue(Result) && ensure(Result.Value.Type == EMaterialParameterType::ParameterCollection) && Result.Value.ParameterCollection && Result.Value.ParameterCollection->IsInstanceOf(CollectionInfo.StateId))
569           Объявляет — TSharedPtr<IPropertyHandle> ParameterValueProperty = ParameterGroupProperty->GetChildHandle(ParamIdx)->GetChildHandle("ParameterValue");
571           Объявляет — TArray<FParameterEntry>& ParameterIndices = ParameterCollectionSharedOverrideMap.FindOrAdd(CollectionInfo.ParameterCollection);
572           Вызывает ParameterIndices.Add({ ParameterCollectionParam, ParameterValueProperty })
573           Выходит из ближайшего цикла или switch — break;
580 Если (ParameterCollectionSharedOverrideMap.Num() == 0)
582   Завершает вызов без значения
586 Объявляет — FName ParamCollectionOverridesName = TEXT("ParameterCollectionOverrides");
587 Объявляет — IDetailCategoryBuilder& DetailGroup = DetailLayout.EditCategory(ParamCollectionOverridesName, LOCTEXT("MICParamCollectionOverridesGroupTitle", "Parameter Collection Overrides"));
589 Объявляет — FMaterialParameterPropertyRowOverrides RowOverrides;
590 Записывает в RowOverrides.ShowHiddenDelegate значение ShowHiddenDelegate
592 Перебор — for (auto& Entry : ParameterCollectionSharedOverrideMap)
594   Объявляет — UMaterialParameterCollection* ParameterCollection = Entry.Key;
595   Объявляет — const TArray<FParameterEntry>& ParameterEntries = Entry.Value;
596   Объявляет — int32 NumParameterEntries = ParameterEntries.Num();
597   Если (NumParameterEntries > 0)
599     Объявляет — const FParameterEntry& FirstParameterEntry = ParameterEntries[0];
601     Если (FirstParameterEntry.ParameterValueProperty)
604       Объявляет — TArray<TSharedRef<IPropertyHandle>> ValuePropertyHandles{ FirstParameterEntry.ParameterValueProperty.ToSharedRef() };
605       Цикл — for (int32 ParameterIndex = 1; ParameterIndex < NumParameterEntries; ++ParameterIndex)
607         Объявляет — const FParameterEntry& ParameterEntry = ParameterEntries[ParameterIndex];
608         Если (ParameterEntry.ParameterValueProperty)
610           Вызывает ValuePropertyHandles.Add(ParameterEntry.ParameterValueProperty.ToSharedRef())
615       Объявляет — IDetailPropertyRow& PropertyRow = DetailGroup.AddProperty(FirstParameterEntry.ParameterValueProperty.ToSharedRef());
617       Вызывает FMaterialPropertyHelpers::ConfigurePropertyRowForParameter(PropertyRow, FirstParameterEntry.ParameterValue, FirstParameterEntry.ParameterValueProperty, MaterialEditorInstance, RowOverrides)
618       Вызывает FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget(PropertyRow, FirstParameterEntry.ParameterValue, FirstParameterEntry.ParameterValueProperty, ParameterCollection, MoveTemp(ValuePropertyHandles))
```

<a id="sym-1058254"></a>

## FMaterialInstanceParameterDetails::EnableGroupParameters

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 624 · function

```
void FMaterialInstanceParameterDetails::EnableGroupParameters(const TArray<int32> ParameterGroupIndices,const bool bShouldEnable)
```

AST · строки 624–646

```
626 Если (!MaterialEditorInstance)
628   Завершает вызов без значения
632 Перебор — for (const int32 ParameterGroupIndex : ParameterGroupIndices)
634   Если (!MaterialEditorInstance->ParameterGroups.IsValidIndex(ParameterGroupIndex))
636     Переходит к следующей итерации — continue;
639   Объявляет — FEditorParameterGroup& ParameterGroup = MaterialEditorInstance->ParameterGroups[ParameterGroupIndex];
640   Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num(); ++ParamIdx)
642     Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
643     Записывает в Parameter->bOverride значение bShouldEnable
```

<a id="sym-1058255"></a>

## FMaterialInstanceParameterDetails::CreateSingleGroupWidget

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 648 · function

```
void FMaterialInstanceParameterDetails::CreateSingleGroupWidget(FEditorParameterGroup & ParameterGroup,TSharedPtr<IPropertyHandle> ParameterGroupProperty,IDetailGroup & DetailGroup,int32 GroupIndex,bool bForceShowParam)
```

AST · строки 648–679

```
650 Объявляет — TSharedPtr<IPropertyHandle> ParametersArrayProperty = ParameterGroupProperty->GetChildHandle("Parameters");
652 Объявляет — FMaterialParameterPropertyRowOverrides RowOverrides;
653 Записывает в RowOverrides.ShowHiddenDelegate значение ShowHiddenDelegate
656 Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num(); ++ParamIdx)
658   Объявляет — TSharedPtr<IPropertyHandle> ParameterProperty = ParametersArrayProperty->GetChildHandle(ParamIdx);
659   Объявляет — TSharedPtr<IPropertyHandle> ParameterValueProperty = ParameterProperty.IsValid() ? ParameterProperty->GetChildHandle("ParameterValue") : nullptr;
661   Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
662   Если (ParameterProperty.IsValid() && ParameterValueProperty.IsValid() && ParameterValueProperty->IsValidHandle() && (GroupIndex == INDEX_NONE || Parameter->ParameterInfo.Index == GroupIndex))
665     Если (Parameter->ParameterInfo.Association == EMaterialParameterAssociation::GlobalParameter || bForceShowParam)
667       Если (!FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter(Parameter))
669         Переходит к следующей итерации — continue;
672       Объявляет — IDetailPropertyRow& PropertyRow = DetailGroup.AddPropertyRow(ParameterValueProperty.ToSharedRef());
674       Вызывает FMaterialPropertyHelpers::ConfigurePropertyRowForParameter(PropertyRow, Parameter, ParameterValueProperty, MaterialEditorInstance, RowOverrides)
675       Вызывает FMaterialPropertyHelpers::SetPropertyRowParameterWidget(PropertyRow, Parameter, ParameterValueProperty, MaterialEditorInstance)
```

<a id="sym-1058256"></a>

## FMaterialInstanceParameterDetails::OnShouldSetAsset

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 681 · function

```
bool FMaterialInstanceParameterDetails::OnShouldSetAsset(const FAssetData & AssetData) const
```

AST · строки 681–725

```
683 Если (MaterialEditorInstance->bIsFunctionPreviewMaterial)
685   Если (MaterialEditorInstance->SourceFunction->GetMaterialFunctionUsage() == EMaterialFunctionUsage::Default)
687     Возвращает false
689   Иначе
691     Объявляет — UMaterialFunctionInstance* FunctionInstance = Cast<UMaterialFunctionInstance>(AssetData.GetAsset());
692     Если (FunctionInstance != nullptr)
694       Объявляет — bool bIsChild = FunctionInstance->IsDependent(MaterialEditorInstance->SourceFunction);
695       Если (bIsChild)
697         Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format(LOCTEXT("CannotSetExistingChildFunctionAsParent", "Cannot set {0} as a parent as it is already a child of this material function instance."), FText::FromName(AssetData.AssetName)))
701       Возвращает !bIsChild
706 Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(AssetData.GetAsset());
708 Если (MaterialInstance != nullptr)
710   Объявляет — bool bIsChild = MaterialInstance->IsChildOf(MaterialEditorInstance->SourceInstance);
711   Если (bIsChild)
713     Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format(LOCTEXT("CannotSetExistingChildAsParent", "Cannot set {0} as a parent as it is already a child of this material instance."), FText::FromName(AssetData.AssetName)))
718   Если (bIsChild)
720     Возвращает false
724 Возвращает true
```

<a id="sym-1058257"></a>

## FMaterialInstanceParameterDetails::OnAssetChanged

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 727 · function

```
void FMaterialInstanceParameterDetails::OnAssetChanged(const FAssetData & InAssetData,TSharedRef<IPropertyHandle> InHandle)
```

AST · строки 727–740

```
729 Если (MaterialEditorInstance->bIsFunctionPreviewMaterial && MaterialEditorInstance->SourceFunction->GetMaterialFunctionUsage() != EMaterialFunctionUsage::Default)
732   Объявляет — UMaterialFunctionInterface* NewParent = Cast<UMaterialFunctionInterface>(InAssetData.GetAsset());
733   Если (NewParent != nullptr)
735     Вызывает MaterialEditorInstance->SourceFunction->SetParent(NewParent)
736     Объявляет — FPropertyChangedEvent ParentChanged = FPropertyChangedEvent(InHandle->GetProperty());
737     Вызывает MaterialEditorInstance->PostEditChangeProperty(ParentChanged)
```

<a id="sym-1058258"></a>

## FMaterialInstanceParameterDetails::ShouldShowMaterialRefractionSettings

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 742 · function

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowMaterialRefractionSettings() const
```

AST · строки 742–745

```
744 Возвращает (MaterialEditorInstance->SourceInstance->GetMaterial()->bUsesDistortion && IsTranslucentBlendMode(*MaterialEditorInstance->SourceInstance)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058259"></a>

## FMaterialInstanceParameterDetails::ShouldShowSubsurfaceProfile

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 747 · function

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowSubsurfaceProfile() const
```

AST · строки 747–752

```
749 Объявляет — FMaterialShadingModelField ShadingModels = MaterialEditorInstance->SourceInstance->GetShadingModels();
751 Возвращает UseSubsurfaceProfile(ShadingModels) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058260"></a>

## FMaterialInstanceParameterDetails::ShouldShowSpecularProfile

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 754 · function

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowSpecularProfile() const
```

AST · строки 754–758

```
756 Объявляет — const bool bHasProfiles = Substrate::IsSubstrateEnabled() && (MaterialEditorInstance->SourceInstance->NumSpecularProfile_Internal() > 0 || MaterialEditorInstance->SourceInstance->GetSpecularProfileOverride_Internal() != nullptr);
757 Возвращает bHasProfiles ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058261"></a>

## FMaterialInstanceParameterDetails::ShouldShowToonProfile

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 760 · function

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowToonProfile() const
```

AST · строки 760–764

```
762 Объявляет — const bool bHasProfiles = Substrate::IsSubstrateEnabled() && (MaterialEditorInstance->SourceInstance->NumToonProfile_Internal() > 0 || MaterialEditorInstance->SourceInstance->GetToonProfileOverride_Internal() != nullptr);
763 Возвращает bHasProfiles ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058262"></a>

## FMaterialInstanceParameterDetails::OnCopyParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 766 · function

```
void FMaterialInstanceParameterDetails::OnCopyParameterValues(const TArray<int32> ParameterGroupIndices)
```

AST · строки 766–821

```
768 Если (!MaterialEditorInstance)
770   Завершает вызов без значения
773 Объявляет — TStringBuilder<4096> CombinedValue;
774 Перебор — for (const int32 ParameterGroupIndex : ParameterGroupIndices)
776   Если (!MaterialEditorInstance->ParameterGroups.IsValidIndex(ParameterGroupIndex))
778     Переходит к следующей итерации — continue;
781   Объявляет — FEditorParameterGroup& ParameterGroup = MaterialEditorInstance->ParameterGroups[ParameterGroupIndex];
783   Объявляет — const int32 NumParams = ParameterGroup.Parameters.Num();
784   Цикл — for (int32 ParamIdx = 0; ParamIdx < NumParams; ++ParamIdx)
786     Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
787     Объявляет — const FName ParamName = Parameter->ParameterInfo.Name;
789     Объявляет — const TCHAR* Prefix = (CombinedValue.Len() == 0) ? TEXT("") : TEXT(",");
792     Объявляет — const bool bOverride = FMaterialPropertyHelpers::IsOverriddenExpression(Parameter);
793     Если (bOverride)
795       Объявляет — FProperty* ParameterValueProperty = Parameter->GetClass()->FindPropertyByName("ParameterValue");
796       Если (ParameterValueProperty != nullptr)
798         Объявляет — FString ParameterValueString;
799         Если (ParameterValueProperty->ExportText_InContainer(0, ParameterValueString, Parameter, Parameter, Parameter, PPF_Copy))
801           Вызывает CombinedValue.Appendf(TEXT("%s%s.Override=True,%s.Value=\"%s\""), Prefix, *(ParamName.ToString()), *(ParamName.ToString()), *(ParameterValueString.ReplaceCharWithEscapedChar()))
809     Иначе
811       Вызывает CombinedValue.Appendf(TEXT("%s%s.Override=False"), Prefix, *(ParamName.ToString()))
816 Если (CombinedValue.Len())
819   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CombinedValue)
```

<a id="sym-1058263"></a>

## FMaterialInstanceParameterDetails::CanCopyParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 823 · function

```
bool FMaterialInstanceParameterDetails::CanCopyParameterValues(const TArray<int32> ParameterGroupIndices)
```

AST · строки 823–840

```
825 Если (!MaterialEditorInstance)
827   Возвращает false
830 Перебор — for (const int32 ParameterGroupIndex : ParameterGroupIndices)
832   Если (MaterialEditorInstance->ParameterGroups.IsValidIndex(ParameterGroupIndex) && MaterialEditorInstance->ParameterGroups[ParameterGroupIndex].Parameters.Num() > 0)
835     Возвращает true
839 Возвращает false
```

<a id="sym-1058264"></a>

## FMaterialInstanceParameterDetails::OnPasteParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 842 · function

```
void FMaterialInstanceParameterDetails::OnPasteParameterValues(const TArray<int32> ParameterGroupIndices)
```

AST · строки 842–914

```
844 Если (!MaterialEditorInstance)
846   Завершает вызов без значения
849 Объявляет — FString ClipboardContent;
850 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
851 Если (ClipboardContent.IsEmpty())
853   Завершает вызов без значения
856 Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteMaterialInstanceParameters", "Paste Material Instance Parameters"));
858 Объявляет — bool bIsValidTransaction = false;
860 Перебор — for (const int32 ParameterGroupIndex : ParameterGroupIndices)
862   Если (!MaterialEditorInstance->ParameterGroups.IsValidIndex(ParameterGroupIndex))
864     Переходит к следующей итерации — continue;
867   Если (!bIsValidTransaction)
869     Записывает в bIsValidTransaction значение true
870     Вызывает MaterialEditorInstance->Modify()
873   Объявляет — FEditorParameterGroup& ParameterGroup = MaterialEditorInstance->ParameterGroups[ParameterGroupIndex];
874   Цикл — for (int32 ParamIdx = 0; ParamIdx < ParameterGroup.Parameters.Num(); ++ParamIdx)
876     Объявляет — UDEditorParameterValue* Parameter = ParameterGroup.Parameters[ParamIdx];
877     Вызывает Parameter->Modify()
879     Объявляет — const FName ParamName = Parameter->ParameterInfo.Name;
881     Объявляет — const FString OverrideKey = FString::Printf(TEXT("%s.Override="), *(ParamName.ToString()));
882     Объявляет — bool bParsedOverride = false;
883     Если (FParse::Bool(*ClipboardContent, *OverrideKey, bParsedOverride))
885       Записывает в Parameter->bOverride значение bParsedOverride
886       Если (bParsedOverride)
889         Объявляет — const FString ValueKey = FString::Printf(TEXT("%s.Value="), *(ParamName.ToString()));
890         Объявляет — FString ParsedValueString;
891         Если (FParse::Value(*ClipboardContent, *ValueKey, ParsedValueString))
893           Записывает в ParsedValueString значение ParsedValueString.ReplaceEscapedCharWithChar()
894           Объявляет — FProperty* ParameterValueProperty = Parameter->GetClass()->FindPropertyByName("ParameterValue");
895           Если (ParameterValueProperty != nullptr)
897             Вызывает ParameterValueProperty->ImportText_InContainer(*ParsedValueString, Parameter, Parameter, PPF_Copy)
906 Если (!bIsValidTransaction)
908   Вызывает Transaction.Cancel()
909   Завершает вызов без значения
912 Вызывает MaterialEditorInstance->PostEditChange()
913 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058265"></a>

## FMaterialInstanceParameterDetails::CanPasteParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 916 · function

```
bool FMaterialInstanceParameterDetails::CanPasteParameterValues(const TArray<int32> ParameterGroupIndices)
```

AST · строки 916–928

```
919 Если (!CanCopyParameterValues(ParameterGroupIndices))
921   Возвращает false
925 Объявляет — FString ClipboardContent;
926 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
927 Возвращает !ClipboardContent.IsEmpty()
```

<a id="sym-1058266"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 930 · function

```
void FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 930–1036

```
932 Объявляет — IDetailCategoryBuilder& DetailCategory = DetailLayout.EditCategory(NAME_None);
934 Объявляет — static FName GroupName(TEXT("LightmassSettings"));
935 Объявляет — IDetailGroup& LightmassSettingsGroup = DetailCategory.AddGroup(GroupName, LOCTEXT("LightmassSettingsGroup", "Lightmass Settings"), false, false);
937 Объявляет — TAttribute<bool> IsOverrideCastShadowAsMaskedEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this] { return (bool)MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.bOverride; }));
938 Объявляет — TAttribute<bool> IsOverrideEmissiveBoostEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this] { return (bool)MaterialEditorInstance->LightmassSettings.EmissiveBoost.bOverride; }));
939 Объявляет — TAttribute<bool> IsOverrideDiffuseBoostEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this] { return (bool)MaterialEditorInstance->LightmassSettings.DiffuseBoost.bOverride; }));
940 Объявляет — TAttribute<bool> IsOverrideExportResolutionScaleEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this] { return (bool)MaterialEditorInstance->LightmassSettings.ExportResolutionScale.bOverride; }));
942 Объявляет — TSharedRef<IPropertyHandle> LightmassSettings = DetailLayout.GetProperty("LightmassSettings");
943 Объявляет — TSharedPtr<IPropertyHandle> CastShadowAsMaskedProperty = LightmassSettings->GetChildHandle("CastShadowAsMasked");
944 Объявляет — TSharedPtr<IPropertyHandle> EmissiveBoostProperty = LightmassSettings->GetChildHandle("EmissiveBoost");
945 Объявляет — TSharedPtr<IPropertyHandle> DiffuseBoostProperty = LightmassSettings->GetChildHandle("DiffuseBoost");
946 Объявляет — TSharedPtr<IPropertyHandle> ExportResolutionScaleProperty = LightmassSettings->GetChildHandle("ExportResolutionScale");
949 Объявляет — FIsResetToDefaultVisible IsCastShadowAsMaskedPropertyResetVisible = FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { return MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.ParameterValue != MaterialEditorInstance->Parent->GetCastShadowAsMasked() : false; });
952 Объявляет — FResetToDefaultHandler ResetCastShadowAsMaskedPropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { if (MaterialEditorInstance->Parent != nullptr) { MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.ParameterValue = MaterialEditorInstance->Parent->GetCastShadowAsMasked(); } });
958 Объявляет — FResetToDefaultOverride ResetCastShadowAsMaskedPropertyOverride = FResetToDefaultOverride::Create(IsCastShadowAsMaskedPropertyResetVisible, ResetCastShadowAsMaskedPropertyHandler);
959 Объявляет — IDetailPropertyRow& CastShadowAsMaskedPropertyRow = LightmassSettingsGroup.AddPropertyRow(CastShadowAsMaskedProperty->GetChildHandle(0).ToSharedRef());
960 Вызывает CastShadowAsMaskedPropertyRow .DisplayName(CastShadowAsMaskedProperty->GetPropertyDisplayName()) .ToolTip(CastShadowAsMaskedProperty->GetToolTipText()) .EditCondition(IsOverrideCastShadowAsMaskedEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.bOverride = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::IsOverriddenAndVisible, IsOverrideCastShadowAsMaskedEnabled))) .OverrideResetToDefault(ResetCastShadowAsMaskedPropertyOverride)
971 Объявляет — FIsResetToDefaultVisible IsEmissiveBoostPropertyResetVisible = FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { return MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.EmissiveBoost.ParameterValue != MaterialEditorInstance->Parent->GetEmissiveBoost() : false; });
974 Объявляет — FResetToDefaultHandler ResetEmissiveBoostPropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { if (MaterialEditorInstance->Parent != nullptr) { MaterialEditorInstance->LightmassSettings.EmissiveBoost.ParameterValue = MaterialEditorInstance->Parent->GetEmissiveBoost(); } });
980 Объявляет — FResetToDefaultOverride ResetEmissiveBoostPropertyOverride = FResetToDefaultOverride::Create(IsEmissiveBoostPropertyResetVisible, ResetEmissiveBoostPropertyHandler);
981 Объявляет — IDetailPropertyRow& EmissiveBoostPropertyRow = LightmassSettingsGroup.AddPropertyRow(EmissiveBoostProperty->GetChildHandle(0).ToSharedRef());
982 Вызывает EmissiveBoostPropertyRow .DisplayName(EmissiveBoostProperty->GetPropertyDisplayName()) .ToolTip(EmissiveBoostProperty->GetToolTipText()) .EditCondition(IsOverrideEmissiveBoostEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->LightmassSettings.EmissiveBoost.bOverride = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::IsOverriddenAndVisible, IsOverrideEmissiveBoostEnabled))) .OverrideResetToDefault(ResetEmissiveBoostPropertyOverride)
993 Объявляет — FIsResetToDefaultVisible IsDiffuseBoostPropertyResetVisible = FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { return MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.DiffuseBoost.ParameterValue != MaterialEditorInstance->Parent->GetDiffuseBoost() : false; });
996 Объявляет — FResetToDefaultHandler ResetDiffuseBoostPropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { if (MaterialEditorInstance->Parent != nullptr) { MaterialEditorInstance->LightmassSettings.DiffuseBoost.ParameterValue = MaterialEditorInstance->Parent->GetDiffuseBoost(); } });
1002 Объявляет — FResetToDefaultOverride ResetDiffuseBoostPropertyOverride = FResetToDefaultOverride::Create(IsDiffuseBoostPropertyResetVisible, ResetDiffuseBoostPropertyHandler);
1003 Объявляет — IDetailPropertyRow& DiffuseBoostPropertyRow = LightmassSettingsGroup.AddPropertyRow(DiffuseBoostProperty->GetChildHandle(0).ToSharedRef());
1004 Вызывает DiffuseBoostPropertyRow .DisplayName(DiffuseBoostProperty->GetPropertyDisplayName()) .ToolTip(DiffuseBoostProperty->GetToolTipText()) .EditCondition(IsOverrideDiffuseBoostEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->LightmassSettings.DiffuseBoost.bOverride = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::IsOverriddenAndVisible, IsOverrideDiffuseBoostEnabled))) .OverrideResetToDefault(ResetDiffuseBoostPropertyOverride)
1015 Объявляет — FIsResetToDefaultVisible IsExportResolutionScalePropertyResetVisible = FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { return MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.ExportResolutionScale.ParameterValue != MaterialEditorInstance->Parent->GetDiffuseBoost() : false; });
1018 Объявляет — FResetToDefaultHandler ResetExportResolutionScalePropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { if (MaterialEditorInstance->Parent != nullptr) { MaterialEditorInstance->LightmassSettings.ExportResolutionScale.ParameterValue = MaterialEditorInstance->Parent->GetDiffuseBoost(); } });
1024 Объявляет — FResetToDefaultOverride ResetExportResolutionScalePropertyOverride = FResetToDefaultOverride::Create(IsExportResolutionScalePropertyResetVisible, ResetExportResolutionScalePropertyHandler);
1025 Объявляет — IDetailPropertyRow& ExportResolutionScalePropertyRow = LightmassSettingsGroup.AddPropertyRow(ExportResolutionScaleProperty->GetChildHandle(0).ToSharedRef());
1026 Вызывает ExportResolutionScalePropertyRow .DisplayName(ExportResolutionScaleProperty->GetPropertyDisplayName()) .ToolTip(ExportResolutionScaleProperty->GetToolTipText()) .EditCondition(IsOverrideExportResolutionScaleEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->LightmassSettings.ExportResolutionScale.bOverride = (uint32)NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::IsOverriddenAndVisible, IsOverrideExportResolutionScaleEnabled))) .OverrideResetToDefault(ResetExportResolutionScalePropertyOverride)
```

<a id="sym-1058267"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd20e02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 937 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd20e02
```

Лямбда AST · строки 937–937

```
937 Захват лямбды — [this]
937 Возвращает (bool)MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.bOverride
```

<a id="sym-1058268"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd20f02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 938 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd20f02
```

Лямбда AST · строки 938–938

```
938 Захват лямбды — [this]
938 Возвращает (bool)MaterialEditorInstance->LightmassSettings.EmissiveBoost.bOverride
```

<a id="sym-1058269"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21002

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 939 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21002
```

Лямбда AST · строки 939–939

```
939 Захват лямбды — [this]
939 Возвращает (bool)MaterialEditorInstance->LightmassSettings.DiffuseBoost.bOverride
```

<a id="sym-1058270"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21102

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 940 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21102
```

Лямбда AST · строки 940–940

```
940 Захват лямбды — [this]
940 Возвращает (bool)MaterialEditorInstance->LightmassSettings.ExportResolutionScale.bOverride
```

<a id="sym-1058271"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21202

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 949 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21202(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 949–951

```
949 Захват лямбды — [this]
950 Возвращает MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.ParameterValue != MaterialEditorInstance->Parent->GetCastShadowAsMasked() : false
```

<a id="sym-1058272"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21302

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 952 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21302(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 952–957

```
952 Захват лямбды — [this]
953 Если (MaterialEditorInstance->Parent != nullptr)
955   Записывает в MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.ParameterValue значение MaterialEditorInstance->Parent->GetCastShadowAsMasked()
```

<a id="sym-1058273"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21402

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 963 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21402(bool NewValue)
```

Лямбда AST · строки 963–967

```
963 Захват лямбды — [this]
964 Записывает в MaterialEditorInstance->LightmassSettings.CastShadowAsMasked.bOverride значение (uint32)NewValue
965 Вызывает MaterialEditorInstance->PostEditChange()
966 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058274"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21502

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 971 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21502(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 971–973

```
971 Захват лямбды — [this]
972 Возвращает MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.EmissiveBoost.ParameterValue != MaterialEditorInstance->Parent->GetEmissiveBoost() : false
```

<a id="sym-1058275"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21602

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 974 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21602(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 974–979

```
974 Захват лямбды — [this]
975 Если (MaterialEditorInstance->Parent != nullptr)
977   Записывает в MaterialEditorInstance->LightmassSettings.EmissiveBoost.ParameterValue значение MaterialEditorInstance->Parent->GetEmissiveBoost()
```

<a id="sym-1058276"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21702

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 985 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21702(bool NewValue)
```

Лямбда AST · строки 985–989

```
985 Захват лямбды — [this]
986 Записывает в MaterialEditorInstance->LightmassSettings.EmissiveBoost.bOverride значение (uint32)NewValue
987 Вызывает MaterialEditorInstance->PostEditChange()
988 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058277"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21802

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 993 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21802(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 993–995

```
993 Захват лямбды — [this]
994 Возвращает MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.DiffuseBoost.ParameterValue != MaterialEditorInstance->Parent->GetDiffuseBoost() : false
```

<a id="sym-1058278"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21902

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 996 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21902(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 996–1001

```
996 Захват лямбды — [this]
997 Если (MaterialEditorInstance->Parent != nullptr)
999   Записывает в MaterialEditorInstance->LightmassSettings.DiffuseBoost.ParameterValue значение MaterialEditorInstance->Parent->GetDiffuseBoost()
```

<a id="sym-1058279"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21a02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1007 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21a02(bool NewValue)
```

Лямбда AST · строки 1007–1011

```
1007 Захват лямбды — [this]
1008 Записывает в MaterialEditorInstance->LightmassSettings.DiffuseBoost.bOverride значение (uint32)NewValue
1009 Вызывает MaterialEditorInstance->PostEditChange()
1010 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058280"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21b02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1015 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21b02(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1015–1017

```
1015 Захват лямбды — [this]
1016 Возвращает MaterialEditorInstance->Parent != nullptr ? MaterialEditorInstance->LightmassSettings.ExportResolutionScale.ParameterValue != MaterialEditorInstance->Parent->GetDiffuseBoost() : false
```

<a id="sym-1058281"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21c02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1018 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21c02(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1018–1023

```
1018 Захват лямбды — [this]
1019 Если (MaterialEditorInstance->Parent != nullptr)
1021   Записывает в MaterialEditorInstance->LightmassSettings.ExportResolutionScale.ParameterValue значение MaterialEditorInstance->Parent->GetDiffuseBoost()
```

<a id="sym-1058282"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21d02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1029 · function

```
FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets::__anon2ac7dbd21d02(bool NewValue)
```

Лямбда AST · строки 1029–1033

```
1029 Захват лямбды — [this]
1030 Записывает в MaterialEditorInstance->LightmassSettings.ExportResolutionScale.bOverride значение (uint32)NewValue
1031 Вызывает MaterialEditorInstance->PostEditChange()
1032 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058283"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1038 · function

```
void FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 1038–1132

```
1040 Если (MaterialEditorInstance->PostProcessOverrides.bIsOverrideable)
1042   Объявляет — FName PostProcessCategoryName = TEXT("PostProcessOverrides");
1043   Объявляет — IDetailCategoryBuilder& PostProcessCategory = DetailLayout.EditCategory(PostProcessCategoryName, LOCTEXT("MICPostProcessOverridesTitle", "Post Process Overrides"));
1044   Вызывает PostProcessCategory.InitiallyCollapsed(true)
1046   Объявляет — TAttribute<bool> IsOverrideLocationEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this] { return (bool)MaterialEditorInstance->PostProcessOverrides.bOverrideBlendableLocation; }));
1047   Объявляет — TAttribute<bool> IsOverridePriorityEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([this] { return (bool)MaterialEditorInstance->PostProcessOverrides.bOverrideBlendablePriority; }));
1049   Объявляет — TSharedRef<IPropertyHandle> PostProcessOverridesProperty = DetailLayout.GetProperty("PostProcessOverrides");
1050   Объявляет — TSharedPtr<IPropertyHandle> BlendableLocationProperty = PostProcessOverridesProperty->GetChildHandle("BlendableLocationOverride");
1051   Объявляет — TSharedPtr<IPropertyHandle> BlendablePriorityProperty = PostProcessOverridesProperty->GetChildHandle("BlendablePriorityOverride");
1052   Объявляет — TSharedPtr<IPropertyHandle> UserSceneTextureOutputProperty = PostProcessOverridesProperty->GetChildHandle("UserSceneTextureOutput");
1054   Объявляет — FIsResetToDefaultVisible IsBlendableLocationPropertyResetVisible = FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { return MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial() ? MaterialEditorInstance->PostProcessOverrides.BlendableLocationOverride != MaterialEditorInstance->Parent->GetMaterial()->BlendableLocation : false; });
1058   Объявляет — FResetToDefaultHandler ResetBlendableLocationPropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { if (MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial()) { MaterialEditorInstance->PostProcessOverrides.BlendableLocationOverride = MaterialEditorInstance->Parent->GetMaterial()->BlendableLocation; } });
1064   Объявляет — FResetToDefaultOverride ResetBlendableLocationPropertyOverride = FResetToDefaultOverride::Create(IsBlendableLocationPropertyResetVisible, ResetBlendableLocationPropertyHandler);
1066   Объявляет — IDetailPropertyRow& BlendableLocationPropertyRow = PostProcessCategory.AddProperty(BlendableLocationProperty);
1067   Вызывает BlendableLocationPropertyRow .DisplayName(BlendableLocationProperty->GetPropertyDisplayName()) .ToolTip(BlendableLocationProperty->GetToolTipText()) .EditCondition(IsOverrideLocationEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->PostProcessOverrides.bOverrideBlendableLocation = NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::IsOverriddenAndVisible, IsOverrideLocationEnabled))) .OverrideResetToDefault(ResetBlendableLocationPropertyOverride)
1078   Объявляет — FIsResetToDefaultVisible IsBlendablePriorityPropertyResetVisible = FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { return MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial() ? MaterialEditorInstance->PostProcessOverrides.BlendablePriorityOverride != MaterialEditorInstance->Parent->GetMaterial()->BlendablePriority : false; });
1082   Объявляет — FResetToDefaultHandler ResetBlendablePriorityPropertyHandler = FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InHandle) { if (MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial()) { MaterialEditorInstance->PostProcessOverrides.BlendablePriorityOverride = MaterialEditorInstance->Parent->GetMaterial()->BlendablePriority; } });
1088   Объявляет — FResetToDefaultOverride ResetBlendablePriorityPropertyOverride = FResetToDefaultOverride::Create(IsBlendablePriorityPropertyResetVisible, ResetBlendablePriorityPropertyHandler);
1090   Объявляет — IDetailPropertyRow& BlendablePriorityPropertyRow = PostProcessCategory.AddProperty(BlendablePriorityProperty);
1091   Вызывает BlendablePriorityPropertyRow .DisplayName(BlendablePriorityProperty->GetPropertyDisplayName()) .ToolTip(BlendablePriorityProperty->GetToolTipText()) .EditCondition(IsOverridePriorityEnabled, FOnBooleanValueChanged::CreateLambda([this](bool NewValue) { MaterialEditorInstance->PostProcessOverrides.bOverrideBlendablePriority = NewValue; MaterialEditorInstance->PostEditChange(); FEditorSupportDelegates::RedrawAllViewports.Broadcast(); })) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FMaterialInstanceParameterDetails::IsOverriddenAndVisible, IsOverridePriorityEnabled))) .OverrideResetToDefault(ResetBlendablePriorityPropertyOverride)
1102   Если (MaterialEditorInstance->PostProcessOverrides.UserSceneTextureInputs.Num())
1104     Объявляет — static FName GroupName(TEXT("UserSceneTextures"));
1105     Объявляет — IDetailGroup& UserSceneTexturesGroup = PostProcessCategory.AddGroup(GroupName, LOCTEXT("UserSceneTextureInputsGroup", "User Scene Texture Inputs"), false, true);
1107     Объявляет — TSharedPtr<IPropertyHandle> UserSceneTexturesArrayProperty = PostProcessOverridesProperty->GetChildHandle("UserSceneTextureInputs");
1109     Цикл — for (int32 UserSceneTextureIndex = 0; UserSceneTextureIndex < MaterialEditorInstance->PostProcessOverrides.UserSceneTextureInputs.Num(); ++UserSceneTextureIndex)
1111       Объявляет — TSharedPtr<IPropertyHandle> UserSceneTextureItemProperty = UserSceneTexturesArrayProperty->GetChildHandle(UserSceneTextureIndex);
1112       Объявляет — TSharedPtr<IPropertyHandle> UserSceneTextureValueProperty = UserSceneTextureItemProperty->GetChildHandle("Value");
1114       Объявляет — IDetailPropertyRow& PropertyRow = UserSceneTexturesGroup.AddPropertyRow(UserSceneTextureValueProperty.ToSharedRef());
1116       Операция — PropertyRow.CustomWidget() .NameContent() [ SNew(STextBlock) .Text(FText::FromName(MaterialEditorInstance->PostProcessOverrides.UserSceneTextureInputs[UserSceneTextureIndex].Key)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ UserSceneTextureValueProperty->CreatePropertyValueWidget() ]
1130   Вызывает PostProcessCategory.AddProperty(UserSceneTextureOutputProperty)
```

<a id="sym-1058284"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd21e02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1046 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd21e02
```

Лямбда AST · строки 1046–1046

```
1046 Захват лямбды — [this]
1046 Возвращает (bool)MaterialEditorInstance->PostProcessOverrides.bOverrideBlendableLocation
```

<a id="sym-1058285"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd21f02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1047 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd21f02
```

Лямбда AST · строки 1047–1047

```
1047 Захват лямбды — [this]
1047 Возвращает (bool)MaterialEditorInstance->PostProcessOverrides.bOverrideBlendablePriority
```

<a id="sym-1058286"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22002

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1054 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22002(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1054–1057

```
1054 Захват лямбды — [this]
1055 Возвращает MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial() ? MaterialEditorInstance->PostProcessOverrides.BlendableLocationOverride != MaterialEditorInstance->Parent->GetMaterial()->BlendableLocation : false
```

<a id="sym-1058287"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22102

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1058 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22102(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1058–1063

```
1058 Захват лямбды — [this]
1059 Если (MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial())
1061   Записывает в MaterialEditorInstance->PostProcessOverrides.BlendableLocationOverride значение MaterialEditorInstance->Parent->GetMaterial()->BlendableLocation
```

<a id="sym-1058288"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22202

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1070 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22202(bool NewValue)
```

Лямбда AST · строки 1070–1074

```
1070 Захват лямбды — [this]
1071 Записывает в MaterialEditorInstance->PostProcessOverrides.bOverrideBlendableLocation значение NewValue
1072 Вызывает MaterialEditorInstance->PostEditChange()
1073 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058289"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22302

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1078 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22302(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1078–1081

```
1078 Захват лямбды — [this]
1079 Возвращает MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial() ? MaterialEditorInstance->PostProcessOverrides.BlendablePriorityOverride != MaterialEditorInstance->Parent->GetMaterial()->BlendablePriority : false
```

<a id="sym-1058290"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22402

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1082 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22402(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1082–1087

```
1082 Захват лямбды — [this]
1083 Если (MaterialEditorInstance->Parent && MaterialEditorInstance->Parent->GetMaterial())
1085   Записывает в MaterialEditorInstance->PostProcessOverrides.BlendablePriorityOverride значение MaterialEditorInstance->Parent->GetMaterial()->BlendablePriority
```

<a id="sym-1058291"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22502

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1094 · function

```
FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets::__anon2ac7dbd22502(bool NewValue)
```

Лямбда AST · строки 1094–1098

```
1094 Захват лямбды — [this]
1095 Записывает в MaterialEditorInstance->PostProcessOverrides.bOverrideBlendablePriority значение NewValue
1096 Вызывает MaterialEditorInstance->PostEditChange()
1097 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1058292"></a>

## FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1134 · function

```
void FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets(IDetailLayoutBuilder & DetailLayout,IDetailGroup & MaterialPropertyOverrideGroup)
```

AST · строки 1134–1262

```
1136 Объявляет — IDetailGroup& BasePropertyOverrideGroup = MaterialPropertyOverrideGroup;
1137 Объявляет — TSharedRef<IPropertyHandle> BasePropertyOverrideProperty = DetailLayout.GetProperty("BasePropertyOverrides");
1138 Объявляет — FMaterialInstanceBasePropertyOverrides& BaseOverrides = MaterialEditorInstance->BasePropertyOverrides;
1139 Объявляет — TObjectPtr<UMaterialInterface> ParentMat = MaterialEditorInstance->Parent;
1140 Объявляет — const FText ParameterDisabledToolTipString = LOCTEXT("DisableParameterOverride", "This material instance parent restricts the creation of new shader permutations. Overriding this parameter would result in the generation of additional shader permutations.");
1141 Объявляет — const bool bStaticParametersOverrideDisabled = MaterialEditorInstance->SourceInstance->bDisallowStaticParameterPermutations;
1143 Объявляет — auto CreateBaseOverrideRow = [&] ( const char* PropertyName, auto&& OverrideBoolEnabledMemberFn, auto&& OverrideBoolChangedMemberFn, auto&& IsResetPropertyVisibleLambda, auto&& ResetPropertyHandlerLambda, auto&& OverrideAndVisibleMemberFn ) { TSharedPtr<IPropertyHandle> ValueProperty = BasePropertyOverrideProperty->GetChildHandle(PropertyName); check(ValueProperty.IsValid()); TAttribute<bool> OverrideBoolAttr = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, OverrideBoolEnabledMemberFn)); FIsResetToDefaultVisible IsResetPropertyVisible = FIsResetToDefaultVisible::CreateLambda(IsResetPropertyVisibleLambda); FResetToDefaultHandler ResetPropertyHandler = FResetToDefaultHandler::CreateLambda(ResetPropertyHandlerLambda); FResetToDefaultOverride ResetPropertyOverride = FResetToDefaultOverride::Create(IsResetPropertyVisible, ResetPropertyHandler); IDetailPropertyRow& PropertyRow = BasePropertyOverrideGroup.AddPropertyRow(ValueProperty.ToSharedRef()) .DisplayName(ValueProperty->GetPropertyDisplayName()) .ToolTip(bStaticParametersOverrideDisabled ? ParameterDisabledToolTipString : ValueProperty->GetToolTipText()) .EditCondition(OverrideBoolAttr, FOnBooleanValueChanged::CreateSP(this, OverrideBoolChangedMemberFn)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, OverrideAndVisibleMemberFn, OverrideBoolAttr))) .OverrideResetToDefault(ResetPropertyOverride); };
1166 Операция — #define CREATE_BASE_OVERRIDE_ROW_CUSTOM(PropertyName, PropertyVariableName, IsResetPropertyVisibleLambda, ResetPropertyHandlerLambda, IsOverriddenAndVisibleFn) \ CreateBaseOverrideRow ( \ #PropertyVariableName, \ &FMaterialInstanceParameterDetails::Override ## PropertyName ## Enabled, \ &FMaterialInstanceParameterDetails::OnOverride ## PropertyName ## Changed, \ IsResetPropertyVisibleLambda, \ ResetPropertyHandlerLambda, \ IsOverriddenAndVisibleFn \ )
1176 Операция — #define CREATE_BASE_OVERRIDE_ROW_OVERRIDEFN(PropertyName, PropertyVariableName, ValueGetterName, IsOverriddenAndVisibleFn) \ CREATE_BASE_OVERRIDE_ROW_CUSTOM( \ PropertyName, \ PropertyVariableName, \ [this] (TSharedPtr<IPropertyHandle> InHandle) { \ if (TObjectPtr<UMaterialInterface> ParentMat = MaterialEditorInstance->Parent) \ { \ return MaterialEditorInstance->BasePropertyOverrides.PropertyVariableName != ParentMat->ValueGetterName(); \ } \ else \ { \ return false; \ } \ }, \ [this] (TSharedPtr<IPropertyHandle> InHandle) { \ if (TObjectPtr<UMaterialInterface> ParentMat = MaterialEditorInstance->Parent) \ { \ MaterialEditorInstance->BasePropertyOverrides.PropertyVariableName = ParentMat->ValueGetterName(); \ } \ }, \ IsOverriddenAndVisibleFn \ )
1199 Операция — #define CREATE_BASE_OVERRIDE_ROW(PropertyName, PropertyVariableName, ValueGetterName) \ CREATE_BASE_OVERRIDE_ROW_OVERRIDEFN(PropertyName, PropertyVariableName, ValueGetterName, &FMaterialInstanceParameterDetails::IsOverriddenAndVisible)
1202 Операция — #define CREATE_BASE_OVERRIDE_ROW_BASIC(PropertyName) \ CREATE_BASE_OVERRIDE_ROW(PropertyName, PropertyName, Get ## PropertyName)
1204 Операция — #define CREATE_BASE_OVERRIDE_ROW_BOOL(PropertyName, GetterName) \ CREATE_BASE_OVERRIDE_ROW(PropertyName, b ## PropertyName, GetterName)
1206 Операция — #define CREATE_BASE_OVERRIDE_ROW_BASIC_BOOL(PropertyName) \ CREATE_BASE_OVERRIDE_ROW(PropertyName, b ## PropertyName, PropertyName)
1209 Вызывает CREATE_BASE_OVERRIDE_ROW_BASIC(OpacityMaskClipValue)
1210 Вызывает CREATE_BASE_OVERRIDE_ROW_BASIC(BlendMode)
1211 Вызывает CREATE_BASE_OVERRIDE_ROW_CUSTOM(ShadingModel, ShadingModel, [this](TSharedPtr<IPropertyHandle> InHandle) { if (TObjectPtr<UMaterialInterface> ParentMat = MaterialEditorInstance->Parent) { if (ParentMat->IsShadingModelFromMaterialExpression()) { return MaterialEditorInstance->BasePropertyOverrides.ShadingModel != MSM_FromMaterialExpression; } else { return MaterialEditorInstance->BasePropertyOverrides.ShadingModel != ParentMat->GetShadingModels().GetFirstShadingModel(); } } else { return false; } }, [this](TSharedPtr<IPropertyHandle> InHandle) { if (TObjectPtr<UMaterialInterface> ParentMat = MaterialEditorInstance->Parent) { if (ParentMat->IsShadingModelFromMaterialExpression()) { MaterialEditorInstance->BasePropertyOverrides.ShadingModel = MSM_FromMaterialExpression; } else { MaterialEditorInstance->BasePropertyOverrides.ShadingModel = ParentMat->GetShadingModels().GetFirstShadingModel(); } } }, &FMaterialInstanceParameterDetails::IsOverriddenAndVisibleShadingModels )
1244 Вызывает CREATE_BASE_OVERRIDE_ROW(TwoSided, TwoSided, IsTwoSided)
1245 Вызывает CREATE_BASE_OVERRIDE_ROW_OVERRIDEFN(IsThinSurface, bIsThinSurface, IsThinSurface, &FMaterialInstanceParameterDetails::IsOverriddenAndVisibleSubstrateOnly)
1246 Вызывает CREATE_BASE_OVERRIDE_ROW(DitheredLODTransition, DitheredLODTransition, IsDitheredLODTransition)
1247 Вызывает CREATE_BASE_OVERRIDE_ROW_BOOL(OutputTranslucentVelocity, IsTranslucencyWritingVelocity)
1248 Вызывает CREATE_BASE_OVERRIDE_ROW_BASIC_BOOL(HasPixelAnimation)
1249 Вызывает CREATE_BASE_OVERRIDE_ROW_BOOL(EnableTessellation, IsTessellationEnabled)
1250 Вызывает CREATE_BASE_OVERRIDE_ROW_BASIC(DisplacementScaling)
1251 Вызывает CREATE_BASE_OVERRIDE_ROW_BOOL(EnableDisplacementFade, IsDisplacementFadeEnabled)
1252 Вызывает CREATE_BASE_OVERRIDE_ROW_BASIC(DisplacementFadeRange)
1253 Вызывает CREATE_BASE_OVERRIDE_ROW_BASIC(MaxWorldPositionOffsetDisplacement)
1254 Вызывает CREATE_BASE_OVERRIDE_ROW_BOOL(CastDynamicShadowAsMasked, GetCastDynamicShadowAsMasked)
1255 Вызывает CREATE_BASE_OVERRIDE_ROW_BOOL(CompatibleWithLumenCardSharing, IsCompatibleWithLumenCardSharing)
1257 Операция — #undef CREATE_BASE_OVERRIDE_ROW_BASIC_BOOL
1258 Операция — #undef CREATE_BASE_OVERRIDE_ROW_BOOL
1259 Операция — #undef CREATE_BASE_OVERRIDE_ROW_BASIC
1260 Операция — #undef CREATE_BASE_OVERRIDE_ROW
1261 Операция — #undef CREATE_BASE_OVERRIDE_ROW_CUSTOM
```

<a id="sym-1058293"></a>

## FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets::__anon2ac7dbd22602

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1151 · function

```
FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets::__anon2ac7dbd22602( const char* PropertyName, auto&& OverrideBoolEnabledMemberFn, auto&& OverrideBoolChangedMemberFn, auto&& IsResetPropertyVisibleLambda, auto&& ResetPropertyHandlerLambda, auto&& OverrideAndVisibleMemberFn )
```

Лямбда AST · строки 1151–1164

```
1143 Захват лямбды — [&]
1152 Объявляет — TSharedPtr<IPropertyHandle> ValueProperty = BasePropertyOverrideProperty->GetChildHandle(PropertyName);
1153 Вызывает check(ValueProperty.IsValid())
1154 Объявляет — TAttribute<bool> OverrideBoolAttr = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, OverrideBoolEnabledMemberFn));
1155 Объявляет — FIsResetToDefaultVisible IsResetPropertyVisible = FIsResetToDefaultVisible::CreateLambda(IsResetPropertyVisibleLambda);
1156 Объявляет — FResetToDefaultHandler ResetPropertyHandler = FResetToDefaultHandler::CreateLambda(ResetPropertyHandlerLambda);
1157 Объявляет — FResetToDefaultOverride ResetPropertyOverride = FResetToDefaultOverride::Create(IsResetPropertyVisible, ResetPropertyHandler);
1158 Объявляет — IDetailPropertyRow& PropertyRow = BasePropertyOverrideGroup.AddPropertyRow(ValueProperty.ToSharedRef()) .DisplayName(ValueProperty->GetPropertyDisplayName()) .ToolTip(bStaticParametersOverrideDisabled ? ParameterDisabledToolTipString : ValueProperty->GetToolTipText()) .EditCondition(OverrideBoolAttr, FOnBooleanValueChanged::CreateSP(this, OverrideBoolChangedMemberFn)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, OverrideAndVisibleMemberFn, OverrideBoolAttr))) .OverrideResetToDefault(ResetPropertyOverride);
```

<a id="sym-1058294"></a>

## FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets::__anon2ac7dbd22702

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1212 · function

```
FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets::__anon2ac7dbd22702(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1212–1228

```
1212 Захват лямбды — [this]
1213 Если (TObjectPtr<UMaterialInterface> ParentMat = MaterialEditorInstance->Parent)
1215   Если (ParentMat->IsShadingModelFromMaterialExpression())
1217     Возвращает MaterialEditorInstance->BasePropertyOverrides.ShadingModel != MSM_FromMaterialExpression
1219   Иначе
1221     Возвращает MaterialEditorInstance->BasePropertyOverrides.ShadingModel != ParentMat->GetShadingModels().GetFirstShadingModel()
1224 Иначе
1226   Возвращает false
```

<a id="sym-1058295"></a>

## FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets::__anon2ac7dbd22802

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1229 · function

```
FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets::__anon2ac7dbd22802(TSharedPtr<IPropertyHandle> InHandle)
```

Лямбда AST · строки 1229–1241

```
1229 Захват лямбды — [this]
1230 Если (TObjectPtr<UMaterialInterface> ParentMat = MaterialEditorInstance->Parent)
1232   Если (ParentMat->IsShadingModelFromMaterialExpression())
1234     Записывает в MaterialEditorInstance->BasePropertyOverrides.ShadingModel значение MSM_FromMaterialExpression
1236   Иначе
1238     Записывает в MaterialEditorInstance->BasePropertyOverrides.ShadingModel значение ParentMat->GetShadingModels().GetFirstShadingModel()
```

<a id="sym-1058296"></a>

## FMaterialInstanceParameterDetails::IsOverriddenAndVisible

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1264 · function

```
EVisibility FMaterialInstanceParameterDetails::IsOverriddenAndVisible(TAttribute<bool> IsOverridden) const
```

AST · строки 1264–1272

```
1266 Объявляет — bool bShouldBeVisible = true;
1267 Если (MaterialEditorInstance->bShowOnlyOverrides)
1269   Записывает в bShouldBeVisible значение IsOverridden.Get()
1271 Возвращает bShouldBeVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058297"></a>

## FMaterialInstanceParameterDetails::IsOverriddenAndVisibleShadingModels

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1274 · function

```
EVisibility FMaterialInstanceParameterDetails::IsOverriddenAndVisibleShadingModels(TAttribute<bool> IsOverridden) const
```

AST · строки 1274–1288

```
1276 Объявляет — bool bShouldBeVisible = true;
1277 Если (MaterialEditorInstance->bShowOnlyOverrides)
1279   Записывает в bShouldBeVisible значение IsOverridden.Get()
1282 Если (Substrate::IsSubstrateEnabled())
1284   Объявляет — const UMaterial* ParentMaterial = MaterialEditorInstance->Parent ? MaterialEditorInstance->Parent->GetMaterial() : nullptr;
1285   Записывает в bShouldBeVisible значение ParentMaterial ? ParentMaterial->SupportsShadingModelOverride() : false
1287 Возвращает bShouldBeVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058298"></a>

## FMaterialInstanceParameterDetails::IsOverriddenAndVisibleSubstrateOnly

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1290 · function

```
EVisibility FMaterialInstanceParameterDetails::IsOverriddenAndVisibleSubstrateOnly(TAttribute<bool> IsOverridden) const
```

AST · строки 1290–1293

```
1292 Возвращает Substrate::IsSubstrateEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058299"></a>

## DoesSourceMaterialInstanceDisallowStaticParameterPermutation

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1298 · function

```
bool DoesSourceMaterialInstanceDisallowStaticParameterPermutation(const UMaterialEditorInstanceConstant * mi,bool NewValue)
```

AST · строки 1298–1305

```
1300 Если (NewValue && mi->SourceInstance->bDisallowStaticParameterPermutations)
1302   Возвращает true
1304 Возвращает false
```

<a id="sym-1058300"></a>

## IMPLEMENT_OVERRIDE_MEMBER_FUNCS

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1328 · function

```
IMPLEMENT_OVERRIDE_MEMBER_FUNCS(OpacityMaskClipValue,true)
```

Границы Ctags · строки 1328–1452

```
1350 Объявляет — static FName GroupName(TEXT("UsageFlagOverrideGroup"));
1351 Объявляет — IDetailGroup& Group = CategoryBuilder.AddGroup(GroupName, LOCTEXT("UsageFlagOverrideGroup", "Usage Flag Overrides"), false, false);
1352 Объявляет — TSharedRef<IPropertyHandle> ParentProperty = DetailLayout.GetProperty("BasePropertyOverrides");
1353 Объявляет — TSharedPtr<IPropertyHandle> OverrideProperty = ParentProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMaterialInstanceBasePropertyOverrides, bOverride_UsageFlags));
1354 Объявляет — TSharedPtr<IPropertyHandle> UsageProperty = ParentProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMaterialInstanceBasePropertyOverrides, UsageFlags));
1355 Объявляет — UEnum* UsageEnum = StaticEnum<EMaterialUsage>();
1358 Объявляет — const bool bIsWidgetDisabled = MaterialEditorInstance->SourceInstance->bDisallowStaticParameterPermutations;
1359 Объявляет — const FText DisabledToolTipText = LOCTEXT("DisableUsageOverride", "This material instance parent restricts the creation of new shader permutations. Overriding this usage flag would result in the generation of additional shader permutations.");
1361 Цикл — for (int32 UsageIndex = 0; UsageIndex < MATUSAGE_MAX; UsageIndex++)
1363   Объявляет — const FText UsageName = FText::FromString(UMaterialInterface::GetUsageName((EMaterialUsage)UsageIndex));
1364   Объявляет — const FText UsageToolTip = bIsWidgetDisabled ? DisabledToolTipText : FText::FromString(UsageEnum->GetMetaData(TEXT("ToolTip"), UsageIndex));
1366   Вызывает Group.AddWidgetRow() .PropertyHandleList({UsageProperty}) .IsEnabled(!bIsWidgetDisabled) .NameContent() [ SNew(STextBlock) .Text(UsageName) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTip(SNew(SToolTip).Text(UsageToolTip)) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([UsageProperty, UsageIndex]() -> ECheckBoxState { uint32 Value = 0; UsageProperty->GetValue(Value); return (Value & (1u << UsageIndex)) != 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([UsageProperty, UsageIndex](ECheckBoxState InState) { uint32 Value = 0; UsageProperty->GetValue(Value); if (InState == ECheckBoxState::Checked) { Value |= (1u << UsageIndex); } else { Value &= ~(1u << UsageIndex); } UsageProperty->SetValue(Value); }) ] .EditCondition( TAttribute<bool>::CreateLambda([OverrideProperty, UsageIndex] { uint32 Value = 0; OverrideProperty->GetValue(Value); return (Value & (1u << UsageIndex)) != 0; }), FOnBooleanValueChanged::CreateLambda([OverrideProperty, UsageIndex, bIsWidgetDisabled](bool bNewValue) { // Edit condition doesn't have a disabled flag and doesn't respect the row setting. So ignore changes when we are disabled. if (bIsWidgetDisabled) { return; } uint32 Value = 0; OverrideProperty->GetValue(Value); if (bNewValue) { Value |= (1u << UsageIndex); } else { Value &= ~(1u << UsageIndex); } OverrideProperty->SetValue(Value); }) ) .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([this, UsageIndex](TSharedPtr<IPropertyHandle>) { TObjectPtr<UMaterialInterface> Material = MaterialEditorInstance->GetMaterialInterface(); TObjectPtr<UMaterialInterface> ParentMaterial = MaterialEditorInstance->GetParentMaterialInterface(); if (!Material || !ParentMaterial) { return false; } return Material->GetUsageByFlag((EMaterialUsage)UsageIndex) != ParentMaterial->GetUsageByFlag((EMaterialUsage)UsageIndex); }), FResetToDefaultHandler::CreateLambda([UsageProperty, UsageIndex](TSharedPtr<IPropertyHandle>) { // Simply toggling the bit is enough here since we can call this after the // IsResetToDefaultVisible above returns that we are different to the parent uint32 Value = 0; UsageProperty->GetValue(Value); Value ^= (1u << UsageIndex); UsageProperty->SetValue(Value); })) )
```

<a id="sym-1058301"></a>

## IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22902

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1380 · function

```
ECheckBoxState IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22902()
```

Лямбда AST · строки 1380–1384

```
1379 Захват лямбды — [UsageProperty, UsageIndex]
1381 Объявляет — uint32 Value = 0;
1382 Вызывает UsageProperty->GetValue(Value)
1383 Возвращает (Value & (1u << UsageIndex)) != 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1058302"></a>

## IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22a02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1386 · function

```
IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22a02(ECheckBoxState InState)
```

Лямбда AST · строки 1386–1399

```
1385 Захват лямбды — [UsageProperty, UsageIndex]
1387 Объявляет — uint32 Value = 0;
1388 Вызывает UsageProperty->GetValue(Value)
1390 Если (InState == ECheckBoxState::Checked)
1392   Обновляет Value операцией |= с (1u << UsageIndex)
1394 Иначе
1396   Обновляет Value операцией &= с ~(1u << UsageIndex)
1398 Вызывает UsageProperty->SetValue(Value)
```

<a id="sym-1058303"></a>

## IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22b02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1403 · function

```
IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22b02
```

Лямбда AST · строки 1403–1407

```
1402 Захват лямбды — [OverrideProperty, UsageIndex]
1404 Объявляет — uint32 Value = 0;
1405 Вызывает OverrideProperty->GetValue(Value)
1406 Возвращает (Value & (1u << UsageIndex)) != 0
```

<a id="sym-1058304"></a>

## IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22c02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1409 · function

```
IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22c02(bool bNewValue)
```

Лямбда AST · строки 1409–1428

```
1408 Захват лямбды — [OverrideProperty, UsageIndex, bIsWidgetDisabled]
1411 Если (bIsWidgetDisabled)
1413   Завершает вызов без значения
1416 Объявляет — uint32 Value = 0;
1417 Вызывает OverrideProperty->GetValue(Value)
1419 Если (bNewValue)
1421   Обновляет Value операцией |= с (1u << UsageIndex)
1423 Иначе
1425   Обновляет Value операцией &= с ~(1u << UsageIndex)
1427 Вызывает OverrideProperty->SetValue(Value)
```

<a id="sym-1058305"></a>

## IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22d02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1432 · function

```
IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22d02(TSharedPtr<IPropertyHandle>)
```

Лямбда AST · строки 1432–1440

```
1431 Захват лямбды — [this, UsageIndex]
1433 Объявляет — TObjectPtr<UMaterialInterface> Material = MaterialEditorInstance->GetMaterialInterface();
1434 Объявляет — TObjectPtr<UMaterialInterface> ParentMaterial = MaterialEditorInstance->GetParentMaterialInterface();
1435 Если (!Material || !ParentMaterial)
1437   Возвращает false
1439 Возвращает Material->GetUsageByFlag((EMaterialUsage)UsageIndex) != ParentMaterial->GetUsageByFlag((EMaterialUsage)UsageIndex)
```

<a id="sym-1058306"></a>

## IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22e02

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.cpp, строка 1442 · function

```
IMPLEMENT_OVERRIDE_MEMBER_FUNCS::__anon2ac7dbd22e02(TSharedPtr<IPropertyHandle>)
```

Лямбда AST · строки 1442–1449

```
1441 Захват лямбды — [UsageProperty, UsageIndex]
1445 Объявляет — uint32 Value = 0;
1446 Вызывает UsageProperty->GetValue(Value)
1447 Обновляет Value операцией ^= с (1u << UsageIndex)
1448 Вызывает UsageProperty->SetValue(Value)
```

<a id="sym-1058307"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FGetShowHiddenParameters,bool &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetShowHiddenParameters,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1058308"></a>

## FMaterialInstanceParameterDetails::MakeInstance

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 31 · prototype

```
TSharedRef<class IDetailCustomization> FMaterialInstanceParameterDetails::MakeInstance(UMaterialEditorInstanceConstant * MaterialInstance,SMaterialLayersFunctionsInstanceWrapper * MaterialLayersFunctionsInstance,FGetShowHiddenParameters InShowHiddenDelegate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058234)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1058309"></a>

## FMaterialInstanceParameterDetails::FMaterialInstanceParameterDetails

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 34 · prototype

```
FMaterialInstanceParameterDetails::FMaterialInstanceParameterDetails(UMaterialEditorInstanceConstant * MaterialInstance,SMaterialLayersFunctionsInstanceWrapper * MaterialLayersFunctionsInstance,FGetShowHiddenParameters InShowHiddenDelegate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058235)

Комментарий исходника

```
Constructor
```

<a id="sym-1058310"></a>

## FMaterialInstanceParameterDetails::CustomizeDetails

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 37 · prototype

```
void FMaterialInstanceParameterDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058238)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1058311"></a>

## FMaterialInstanceParameterDetails::GetFunctionParentPath

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 41 · prototype

```
FString FMaterialInstanceParameterDetails::GetFunctionParentPath() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058236)

Комментарий исходника

```
Returns the function parent path
```

<a id="sym-1058312"></a>

## FMaterialInstanceParameterDetails::CreateGroupsWidget

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 44 · prototype

```
void FMaterialInstanceParameterDetails::CreateGroupsWidget(TSharedRef<IPropertyHandle> ParameterGroupsProperty,class IDetailCategoryBuilder & GroupsCategory)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058252)

Комментарий исходника

```
Builds the custom parameter groups category
```

<a id="sym-1058313"></a>

## FMaterialInstanceParameterDetails::CreateParameterCollectionOverrideCategory

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 45 · prototype

```
void FMaterialInstanceParameterDetails::CreateParameterCollectionOverrideCategory(TSharedRef<IPropertyHandle> ParameterGroupsProperty,class IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058253)

<a id="sym-1058314"></a>

## FMaterialInstanceParameterDetails::CreateSingleGroupWidget

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 48 · prototype

```
void FMaterialInstanceParameterDetails::CreateSingleGroupWidget(struct FEditorParameterGroup & ParameterGroup,TSharedPtr<IPropertyHandle> ParameterGroupProperty,class IDetailGroup & DetailGroup,int32 GroupIndex=-1,bool bForceShowParam=false)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058255)

Комментарий исходника

```
Builds the widget for an individual parameter group
```

<a id="sym-1058315"></a>

## FMaterialInstanceParameterDetails::EnableGroupParameters

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 51 · prototype

```
void FMaterialInstanceParameterDetails::EnableGroupParameters(TArray<int32> ParameterGroupIndices,bool bShouldEnable)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058254)

Комментарий исходника

```
Enable/Disable all parameter properties in a group
```

<a id="sym-1058316"></a>

## FMaterialInstanceParameterDetails::OnShouldSetAsset

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 54 · prototype

```
bool FMaterialInstanceParameterDetails::OnShouldSetAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058256)

Комментарий исходника

```
Called to check if an asset can be set as a parent
```

<a id="sym-1058317"></a>

## FMaterialInstanceParameterDetails::OnAssetChanged

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 57 · prototype

```
void FMaterialInstanceParameterDetails::OnAssetChanged(const FAssetData & InAssetData,TSharedRef<IPropertyHandle> InHandle)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058257)

Комментарий исходника

```
Called when an asset is set as a parent
```

<a id="sym-1058318"></a>

## FMaterialInstanceParameterDetails::ShouldShowMaterialRefractionSettings

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 60 · prototype

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowMaterialRefractionSettings() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058258)

Комментарий исходника

```
Returns true if the refraction options should be displayed
```

<a id="sym-1058319"></a>

## FMaterialInstanceParameterDetails::ShouldShowSubsurfaceProfile

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 63 · prototype

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowSubsurfaceProfile() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058259)

Комментарий исходника

```
Returns true if the Subsurface Profile options should be displayed
```

<a id="sym-1058320"></a>

## FMaterialInstanceParameterDetails::ShouldShowSpecularProfile

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 66 · prototype

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowSpecularProfile() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058260)

Комментарий исходника

```
Returns true if the Specular Profile options should be displayed
```

<a id="sym-1058321"></a>

## FMaterialInstanceParameterDetails::ShouldShowToonProfile

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 69 · prototype

```
EVisibility FMaterialInstanceParameterDetails::ShouldShowToonProfile() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058261)

Комментарий исходника

```
Returns true if the Toon Profile options should be displayed
```

<a id="sym-1058322"></a>

## FMaterialInstanceParameterDetails::OnCopyParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 77 · prototype

```
void FMaterialInstanceParameterDetails::OnCopyParameterValues(TArray<int32> ParameterGroupIndices)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058262)

Комментарий исходника

```
Copy all parameter values in a parameter group to the clipboard
in the format "Param1=\"Value1\"\nParams2=\"Value2\"..."
```

<a id="sym-1058323"></a>

## FMaterialInstanceParameterDetails::CanCopyParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 80 · prototype

```
bool FMaterialInstanceParameterDetails::CanCopyParameterValues(TArray<int32> ParameterGroupIndices)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058263)

Комментарий исходника

```
Whether it is possible to copy parameter values for the given parent group index
```

<a id="sym-1058324"></a>

## FMaterialInstanceParameterDetails::OnPasteParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 86 · prototype

```
void FMaterialInstanceParameterDetails::OnPasteParameterValues(TArray<int32> ParameterGroupIndices)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058264)

Комментарий исходника

```
Paste parameter values from the clipboard, assumed to be
in the format copied by CopyParameterValues.
```

<a id="sym-1058325"></a>

## FMaterialInstanceParameterDetails::CanPasteParameterValues

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 92 · prototype

```
bool FMaterialInstanceParameterDetails::CanPasteParameterValues(TArray<int32> ParameterGroupIndices)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058265)

Комментарий исходника

```
Whether it is possible to paste parameter values onto the given group index,
and if there is anything on the clipboard to paste from.
```

<a id="sym-1058326"></a>

## FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 95 · prototype

```
void FMaterialInstanceParameterDetails::CreateLightmassOverrideWidgets(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058266)

Комментарий исходника

```
Creates all the lightmass property override widgets.
```

<a id="sym-1058327"></a>

## FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 98 · prototype

```
void FMaterialInstanceParameterDetails::CreatePostProcessOverrideWidgets(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058283)

Комментарий исходника

```
Creates Blendable Location / Priority and UserSceneTexture input / output override widgets.
```

<a id="sym-1058328"></a>

## FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 103 · prototype

```
void FMaterialInstanceParameterDetails::CreateBasePropertyOverrideWidgets(IDetailLayoutBuilder & DetailLayout,IDetailGroup & MaterialPropertyOverrideGroup)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058292)

Комментарий исходника

```
Creates all the base property override widgets.
```

<a id="sym-1058329"></a>

## FMaterialInstanceParameterDetails::CreateUsageFlagOverrideWidgets

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 105 · prototype

```
void FMaterialInstanceParameterDetails::CreateUsageFlagOverrideWidgets(IDetailLayoutBuilder & DetailLayout,IDetailCategoryBuilder & CategoryBuilder)
```

Комментарий исходника

```
Creates all the usage flag override widgets.
```

<a id="sym-1058330"></a>

## FMaterialInstanceParameterDetails::IsOverriddenAndVisible

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 107 · prototype

```
EVisibility FMaterialInstanceParameterDetails::IsOverriddenAndVisible(TAttribute<bool> IsOverridden) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058296)

<a id="sym-1058331"></a>

## FMaterialInstanceParameterDetails::IsOverriddenAndVisibleShadingModels

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 108 · prototype

```
EVisibility FMaterialInstanceParameterDetails::IsOverriddenAndVisibleShadingModels(TAttribute<bool> IsOverridden) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058297)

<a id="sym-1058332"></a>

## FMaterialInstanceParameterDetails::IsOverriddenAndVisibleSubstrateOnly

Source/Editor/MaterialEditor/Private/MaterialEditorInstanceDetailCustomization.h, строка 109 · prototype

```
EVisibility FMaterialInstanceParameterDetails::IsOverriddenAndVisibleSubstrateOnly(TAttribute<bool> IsOverridden) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058298)

<a id="sym-1058333"></a>

## FMaterialEditorApplicationModes::GetDefaultEditorLayout

Source/Editor/MaterialEditor/Private/MaterialEditorModes.cpp, строка 20 · function

```
TSharedPtr<FTabManager::FLayout> FMaterialEditorApplicationModes::GetDefaultEditorLayout(TSharedPtr<FMaterialEditor> InMaterialEditor)
```

AST · строки 20–85

```
22 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_MaterialEditor_Layout_v17") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetHideTabWell( true ) ->AddTab( FMaterialEditorTabs::PreviewTabId, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->AddTab( FMaterialEditorTabs::PropertiesTabId, ETabState::OpenedTab ) ->AddTab( FMaterialEditorTabs::PreviewSettingsTabId, ETabState::ClosedTab ) ->AddTab( FMaterialEditorTabs::ParameterDefaultsTabId, ETabState::OpenedTab ) ->AddTab( FMaterialEditorTabs::CustomPrimitiveTabId, ETabState::ClosedTab ) ->AddTab( FMaterialEditorTabs::LayerPropertiesTabId, ETabState::ClosedTab ) ->AddTab( FMaterialEditorTabs::MaterialOverviewTabId, ETabState::OpenedTab ) ->SetForegroundTab( FMaterialEditorTabs::PropertiesTabId ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient(0.80f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell( true ) ->AddTab(FMaterialEditorTabs::GraphEditor, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.20f ) ->AddTab( FMaterialStats::GetGridStatsTabName(), ETabState::ClosedTab ) ->AddTab( FMaterialStats::GetGridOldStatsTabName(), ETabState::ClosedTab ) ->AddTab( FMaterialEditorTabs::FindTabId, ETabState::ClosedTab ) ->AddTab( FMaterialEditorTabs::SubstrateTabId, ETabState::OpenedTab ) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->AddTab( FMaterialEditorTabs::PaletteTabId, ETabState::SidebarTab, ESidebarLocation::Right, 0.14f ) ->AddTab( FMaterialEditorTabs::NamedReroutesTabId, ETabState::SidebarTab, ESidebarLocation::Right, 0.14f ) ) ) ) );
84 Возвращает StandaloneDefaultLayout
```

<a id="sym-1058334"></a>

## FMaterialEditorApplicationMode::FMaterialEditorApplicationMode

Source/Editor/MaterialEditor/Private/MaterialEditorModes.cpp, строка 87 · function

```
FMaterialEditorApplicationMode::FMaterialEditorApplicationMode(TSharedPtr<FMaterialEditor> InMaterialEditor)
```

AST · строки 87–93

```
88 Инициализирует — : FApplicationMode(FMaterialEditorApplicationModes::StandardMaterialEditorMode, FMaterialEditorApplicationModes::GetLocalizedMode)
90 Записывает в MyMaterialEditor значение InMaterialEditor
91 Вызывает MaterialEditorTabFactories.RegisterFactory(InMaterialEditor->GraphEditorTabFactoryPtr.Pin().ToSharedRef())
92 Записывает в TabLayout значение FMaterialEditorApplicationModes::GetDefaultEditorLayout(InMaterialEditor)
```

<a id="sym-1058335"></a>

## FMaterialEditorApplicationMode::RegisterTabFactories

Source/Editor/MaterialEditor/Private/MaterialEditorModes.cpp, строка 95 · function

```
void FMaterialEditorApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 95–103

```
97 Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = MyMaterialEditor.Pin();
99 Вызывает MaterialEditor->RegisterToolbarTab(InTabManager.ToSharedRef())
102 Вызывает MaterialEditor->PushTabFactories(MaterialEditorTabFactories)
```

<a id="sym-1058336"></a>

## FMaterialEditorModule::FMaterialEditorModule

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 48 · function

```
FMaterialEditorModule::FMaterialEditorModule()
```

AST · строки 48–59

```
51 Объявляет — IConsoleVariable* CVarPostProcessUserSceneTextureDebug = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.UserSceneTextureDebug"));
52 Если (CVarPostProcessUserSceneTextureDebug)
54   Вызывает CVarPostProcessUserSceneTextureDebug->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Variable) { FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials(nullptr, /* bRedrawOnly= */ true); }))
```

<a id="sym-1058337"></a>

## FMaterialEditorModule::FMaterialEditorModule::__anonb7574d570102

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 55 · function

```
FMaterialEditorModule::FMaterialEditorModule::__anonb7574d570102(IConsoleVariable* Variable)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials(nullptr, /* bRedrawOnly= */ true)
```

<a id="sym-1058338"></a>

## FMaterialEditorModule::StartupModule

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 64 · function

```
void FMaterialEditorModule::StartupModule()
```

AST · строки 64–114

```
66 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
67 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
69 Объявляет — ISettingsModule* SettingsModule = FModuleManager::LoadModulePtr<ISettingsModule>("Settings");
70 Если (SettingsModule)
72   Вызывает SettingsModule->RegisterSettings( MaterialEditorModuleConstants::SettingsContainerName, MaterialEditorModuleConstants::SettingsCategoryName, MaterialEditorModuleConstants::SettingsSectionName, NSLOCTEXT("MaterialEditorModule", "SettingsName", "Material Editor"), NSLOCTEXT("MaterialEditorModule", "SettingsDesc", "Settings related to the material editor."), GetMutableDefault<UMaterialEditorSettings>())
82 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
83 Вызывает PropertyModule.RegisterCustomClassLayout( "MaterialExpressionColorRamp", FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialExpressionColorRampCustomization::MakeInstance) )
87 Вызывает PropertyModule.RegisterCustomClassLayout( "MaterialExpressionOperator", FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialExpressionOperatorCustomization::MakeInstance) )
93 Записывает в OnPropertyMatrixAssetsSavedDelegateHandle значение PropertyModule.OnPropertyMatrixAssetsSaved().AddLambda([](const TArray<UObject*>& SavedObjects) { TArray<UMaterial*> Materials; Materials.Reserve(SavedObjects.Num()); for (UObject* Object : SavedObjects) { if (UMaterial* Material = Cast<UMaterial>(Object)) { Materials.Add(Material); } } UMaterialEditingLibrary::RecompileMaterials(Materials, UMaterialEditingLibrary::FOnItemComplete::CreateLambda([]() {})); })
107 Записывает в GraphPanelPinFactory значение MakeShared<FMaterialEditorGraphPanelPinFactory>()
108 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPanelPinFactory)
110 Записывает в GraphConnectionFactory значение MakeShared<FMaterialEditorGraphPinConnectionFactory>()
111 Вызывает FEdGraphUtilities::RegisterVisualPinConnectionFactory(GraphConnectionFactory)
113 Вызывает FSubstrateMaterialEditorStyle::Initialize()
```

<a id="sym-1058339"></a>

## FMaterialEditorModule::StartupModule::__anonb7574d570202

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 94 · function

```
FMaterialEditorModule::StartupModule::__anonb7574d570202(const TArray<UObject*>& SavedObjects)
```

Лямбда AST · строки 94–105

```
93 Захват лямбды — []
95 Объявляет — TArray<UMaterial*> Materials;
96 Вызывает Materials.Reserve(SavedObjects.Num())
97 Перебор — for (UObject* Object : SavedObjects)
99   Если (UMaterial* Material = Cast<UMaterial>(Object))
101     Вызывает Materials.Add(Material)
104 Вызывает UMaterialEditingLibrary::RecompileMaterials(Materials, UMaterialEditingLibrary::FOnItemComplete::CreateLambda([]() {}))
```

<a id="sym-1058340"></a>

## FMaterialEditorModule::StartupModule::__anonb7574d570202::__anonb7574d570302

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 104 · function

```
FMaterialEditorModule::StartupModule::__anonb7574d570202::__anonb7574d570302()
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Пустое тело функции.
```

<a id="sym-1058341"></a>

## FMaterialEditorModule::ShutdownModule

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 119 · function

```
void FMaterialEditorModule::ShutdownModule()
```

AST · строки 119–135

```
121 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPanelPinFactory)
123 Вызывает MenuExtensibilityManager.Reset()
124 Вызывает ToolBarExtensibilityManager.Reset()
126 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
128   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
129   Вызывает PropertyModule.UnregisterCustomClassLayout("MaterialExpressionColorRamp")
130   Вызывает PropertyModule.UnregisterCustomClassLayout("MaterialExpressionOperator")
131   Вызывает PropertyModule.OnPropertyMatrixAssetsSaved().Remove(OnPropertyMatrixAssetsSavedDelegateHandle)
134 Вызывает FSubstrateMaterialEditorStyle::Shutdown()
```

<a id="sym-1058342"></a>

## FMaterialEditorModule::CreateMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 140 · function

```
TSharedRef<IMaterialEditor> FMaterialEditorModule::CreateMaterialEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterial * Material)
```

AST · строки 140–148

```
142 Объявляет — TSharedRef<FMaterialEditor> NewMaterialEditor(new FMaterialEditor());
143 Вызывает Material->SetMarkTextureAsEditorStreamingPool(true)
144 Вызывает NewMaterialEditor->InitEditorForMaterial(Material)
145 Вызывает OnMaterialEditorOpened().Broadcast(NewMaterialEditor)
146 Вызывает NewMaterialEditor->InitMaterialEditor(Mode, InitToolkitHost, Material)
147 Возвращает NewMaterialEditor
```

<a id="sym-1058343"></a>

## FMaterialEditorModule::CreateMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 150 · function

```
TSharedRef<IMaterialEditor> FMaterialEditorModule::CreateMaterialEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterialFunction * MaterialFunction)
```

AST · строки 150–157

```
152 Объявляет — TSharedRef<FMaterialEditor> NewMaterialEditor(new FMaterialEditor());
153 Вызывает NewMaterialEditor->InitEditorForMaterialFunction(MaterialFunction)
154 Вызывает OnMaterialFunctionEditorOpened().Broadcast(NewMaterialEditor)
155 Вызывает NewMaterialEditor->InitMaterialEditor(Mode, InitToolkitHost, MaterialFunction)
156 Возвращает NewMaterialEditor
```

<a id="sym-1058344"></a>

## FMaterialEditorModule::CreateMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 159 · function

```
TSharedRef<IMaterialEditor> FMaterialEditorModule::CreateMaterialInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterialInstance * MaterialInstance)
```

AST · строки 159–167

```
161 Объявляет — TSharedRef<FMaterialInstanceEditor> NewMaterialInstanceEditor(new FMaterialInstanceEditor());
162 Вызывает MaterialInstance->SetMarkTextureAsEditorStreamingPool(true)
163 Вызывает NewMaterialInstanceEditor->InitEditorForMaterial(MaterialInstance)
164 Вызывает OnMaterialInstanceEditorOpened().Broadcast(NewMaterialInstanceEditor)
165 Вызывает NewMaterialInstanceEditor->InitMaterialInstanceEditor(Mode, InitToolkitHost, MaterialInstance)
166 Возвращает NewMaterialInstanceEditor
```

<a id="sym-1058345"></a>

## FMaterialEditorModule::CreateMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 169 · function

```
TSharedRef<IMaterialEditor> FMaterialEditorModule::CreateMaterialInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UMaterialFunctionInstance * MaterialFunction)
```

AST · строки 169–176

```
171 Объявляет — TSharedRef<FMaterialInstanceEditor> NewMaterialInstanceEditor(new FMaterialInstanceEditor());
172 Вызывает NewMaterialInstanceEditor->InitEditorForMaterialFunction(MaterialFunction)
173 Вызывает OnMaterialInstanceEditorOpened().Broadcast(NewMaterialInstanceEditor)
174 Вызывает NewMaterialInstanceEditor->InitMaterialInstanceEditor(Mode, InitToolkitHost, MaterialFunction)
175 Возвращает NewMaterialInstanceEditor
```

<a id="sym-1058346"></a>

## FMaterialEditorModule::GetVisibleMaterialParameters

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 178 · function

```
void FMaterialEditorModule::GetVisibleMaterialParameters(const class UMaterial * Material,class UMaterialInstance * MaterialInstance,TArray<FMaterialParameterInfo> & VisibleExpressions)
```

Передаёт управление FMaterialEditorUtilities::GetVisibleMaterialParameters с аргументами Material, MaterialInstance, VisibleExpressions. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает FMaterialEditorUtilities::GetVisibleMaterialParameters(Material, MaterialInstance, VisibleExpressions)
```

<a id="sym-1058347"></a>

## FMaterialEditorModule::GetMenuExtensibilityManager

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 184 · function

```
TSharedPtr<FExtensibilityManager> FMaterialEditorModule::GetMenuExtensibilityManager()
```

AST · строки 184–184

```
184 Возвращает MenuExtensibilityManager
```

<a id="sym-1058348"></a>

## FMaterialEditorModule::GetToolBarExtensibilityManager

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 185 · function

```
TSharedPtr<FExtensibilityManager> FMaterialEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 185–185

```
185 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1058349"></a>

## IMPLEMENT_MODULE

Source/Editor/MaterialEditor/Private/MaterialEditorModule.cpp, строка 195 · prototype

```
IMPLEMENT_MODULE(FMaterialEditorModule,MaterialEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1058350"></a>

## FMaterialEditorTabs::FMaterialEditorTabs

Source/Editor/MaterialEditor/Private/MaterialEditorTabs.h, строка 25 · prototype

```
FMaterialEditorTabs::FMaterialEditorTabs()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1058351"></a>

## FMaterialInstanceEditorTabs::FMaterialInstanceEditorTabs

Source/Editor/MaterialEditor/Private/MaterialEditorTabs.h, строка 37 · prototype

```
FMaterialInstanceEditorTabs::FMaterialInstanceEditorTabs()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1058352"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 51 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMaterialEditorUtilities,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1058353"></a>

## FMaterialEditorUtilities::CreateNewMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 53 · function

```
UMaterialExpression * FMaterialEditorUtilities::CreateNewMaterialExpression(const class UEdGraph * Graph,UClass * NewExpressionClass,const UE::Slate::FDeprecateVector2DParameter & NodePos,bool bAutoSelect,bool bAutoAssignResource)
```

AST · строки 53–61

```
55 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
56 Если (MaterialEditor.IsValid())
58   Возвращает MaterialEditor->CreateNewMaterialExpression(NewExpressionClass, FDeprecateSlateVector2D(NodePos), bAutoSelect, bAutoAssignResource, Graph)
60 Возвращает nullptr
```

<a id="sym-1058354"></a>

## FMaterialEditorUtilities::CreateNewMaterialExpressionComposite

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 63 · function

```
UMaterialExpressionComposite * FMaterialEditorUtilities::CreateNewMaterialExpressionComposite(const class UEdGraph * Graph,const FVector2D & NodePos)
```

AST · строки 63–71

```
65 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
66 Если (MaterialEditor.IsValid())
68   Возвращает MaterialEditor->CreateNewMaterialExpressionComposite(NodePos, Graph)
70 Возвращает nullptr
```

<a id="sym-1058355"></a>

## FMaterialEditorUtilities::CreateNewMaterialExpressionComment

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 73 · function

```
UMaterialExpressionComment * FMaterialEditorUtilities::CreateNewMaterialExpressionComment(const class UEdGraph * Graph,const FVector2D & NodePos)
```

AST · строки 73–81

```
75 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
76 Если (MaterialEditor.IsValid())
78   Возвращает MaterialEditor->CreateNewMaterialExpressionComment(NodePos, Graph)
80 Возвращает nullptr
```

<a id="sym-1058356"></a>

## FMaterialEditorUtilities::ForceRefreshExpressionPreviews

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 83 · function

```
void FMaterialEditorUtilities::ForceRefreshExpressionPreviews(const class UEdGraph * Graph)
```

AST · строки 83–90

```
85 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
86 Если (MaterialEditor.IsValid())
88   Вызывает MaterialEditor->ForceRefreshExpressionPreviews()
```

<a id="sym-1058357"></a>

## FMaterialEditorUtilities::AddToSelection

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 92 · function

```
void FMaterialEditorUtilities::AddToSelection(const class UEdGraph * Graph,UMaterialExpression * Expression)
```

AST · строки 92–99

```
94 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
95 Если (MaterialEditor.IsValid())
97   Вызывает MaterialEditor->AddToSelection(Expression)
```

<a id="sym-1058358"></a>

## FMaterialEditorUtilities::DeleteSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 101 · function

```
void FMaterialEditorUtilities::DeleteSelectedNodes(const class UEdGraph * Graph)
```

AST · строки 101–108

```
103 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
104 Если (MaterialEditor.IsValid())
106   Вызывает MaterialEditor->DeleteSelectedNodes()
```

<a id="sym-1058359"></a>

## FMaterialEditorUtilities::DeleteNodes

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 111 · function

```
void FMaterialEditorUtilities::DeleteNodes(const class UEdGraph * Graph,const TArray<UEdGraphNode * > & NodesToDelete)
```

AST · строки 111–118

```
113 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
114 Если (MaterialEditor.IsValid())
116   Вызывает MaterialEditor->DeleteNodes(NodesToDelete)
```

<a id="sym-1058360"></a>

## FMaterialEditorUtilities::GetOriginalObjectName

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 120 · function

```
FText FMaterialEditorUtilities::GetOriginalObjectName(const class UEdGraph * Graph)
```

AST · строки 120–136

```
122 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
123 Если (MaterialEditor.IsValid())
125   Возвращает MaterialEditor->GetOriginalObjectName()
130 Если (UMaterial* GraphMaterial = Cast<UMaterial>(Graph->GetOuter()))
132   Возвращает FText::FromString(GraphMaterial->GetName())
135 Возвращает FText::GetEmpty()
```

<a id="sym-1058361"></a>

## FMaterialEditorUtilities::MakeMaterialAssetReferenceFilter

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 138 · function

```
TSharedPtr<IAssetReferenceFilter> FMaterialEditorUtilities::MakeMaterialAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 138–146

```
140 Если (TSharedPtr<IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph))
142   Возвращает MaterialEditor->MakeAssetReferenceFilter()
145 Возвращает {}
```

<a id="sym-1058362"></a>

## FMaterialEditorUtilities::UpdateMaterialAfterGraphChange

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 148 · function

```
void FMaterialEditorUtilities::UpdateMaterialAfterGraphChange(const class UEdGraph * Graph)
```

AST · строки 148–155

```
150 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
151 Если (MaterialEditor.IsValid())
153   Вызывает MaterialEditor->UpdateMaterialAfterGraphChange()
```

<a id="sym-1058363"></a>

## FMaterialEditorUtilities::MarkMaterialDirty

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 157 · function

```
void FMaterialEditorUtilities::MarkMaterialDirty(const class UEdGraph * Graph)
```

AST · строки 157–164

```
159 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
160 Если (MaterialEditor.IsValid())
162   Вызывает MaterialEditor->MarkMaterialDirty()
```

<a id="sym-1058364"></a>

## FMaterialEditorUtilities::UpdateDetailView

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 166 · function

```
void FMaterialEditorUtilities::UpdateDetailView(const class UEdGraph * Graph)
```

AST · строки 166–173

```
168 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
169 Если (MaterialEditor.IsValid())
171   Вызывает MaterialEditor->UpdateDetailView()
```

<a id="sym-1058365"></a>

## FMaterialEditorUtilities::CanPasteNodes

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 175 · function

```
bool FMaterialEditorUtilities::CanPasteNodes(const class UEdGraph * Graph)
```

AST · строки 175–184

```
177 Объявляет — bool bCanPaste = false;
178 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
179 Если (MaterialEditor.IsValid())
181   Записывает в bCanPaste значение MaterialEditor->CanPasteNodes()
183 Возвращает bCanPaste
```

<a id="sym-1058366"></a>

## FMaterialEditorUtilities::PasteNodesHere

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 186 · function

```
void FMaterialEditorUtilities::PasteNodesHere(class UEdGraph * Graph,const FVector2D & Location)
```

AST · строки 186–193

```
188 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
189 Если (MaterialEditor.IsValid())
191   Вызывает MaterialEditor->PasteNodesHere(Location)
```

<a id="sym-1058367"></a>

## FMaterialEditorUtilities::GetNumberOfSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 195 · function

```
int32 FMaterialEditorUtilities::GetNumberOfSelectedNodes(const class UEdGraph * Graph)
```

AST · строки 195–204

```
197 Объявляет — int32 SelectedNodes = 0;
198 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
199 Если (MaterialEditor.IsValid())
201   Записывает в SelectedNodes значение MaterialEditor->GetNumberOfSelectedNodes()
203 Возвращает SelectedNodes
```

<a id="sym-1058368"></a>

## FMaterialEditorUtilities::GetMaterialExpressionActions

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 206 · function

```
void FMaterialEditorUtilities::GetMaterialExpressionActions(FGraphActionMenuBuilder & ActionMenuBuilder,bool bMaterialFunction)
```

AST · строки 206–210

```
208 Объявляет — UObject* MaterialOrFunction = bMaterialFunction ? UMaterialFunction::StaticClass()->GetDefaultObject() : UMaterial::StaticClass()->GetDefaultObject();
209 Вызывает GetMaterialExpressionActions(ActionMenuBuilder, MaterialOrFunction)
```

<a id="sym-1058369"></a>

## FMaterialEditorUtilities::GetMaterialExpressionActions

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 212 · function

```
void FMaterialEditorUtilities::GetMaterialExpressionActions(FGraphActionMenuBuilder & ActionMenuBuilder,const UObject * MaterialOrFunction)
```

AST · строки 212–239

```
214 Объявляет — bool bUseUnsortedMenus = false;
215 Объявляет — MaterialExpressionClasses* ExpressionClasses = MaterialExpressionClasses::Get();
217 Если (bUseUnsortedMenus)
219   Вызывает AddMaterialExpressionCategory(ActionMenuBuilder, FText::GetEmpty(), &ExpressionClasses->AllExpressionClasses, MaterialOrFunction)
221 Иначе
224   Объявляет — const FText FavouritesCategory = LOCTEXT("FavoritesMenu", "Favorites");
225   Вызывает AddMaterialExpressionCategory(ActionMenuBuilder, FavouritesCategory, &ExpressionClasses->FavoriteExpressionClasses, MaterialOrFunction)
228   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < ExpressionClasses->CategorizedExpressionClasses.Num(); ++CategoryIndex)
230     Объявляет — FCategorizedMaterialExpressionNode* CategoryNode = &(ExpressionClasses->CategorizedExpressionClasses[CategoryIndex]);
231     Вызывает AddMaterialExpressionCategory(ActionMenuBuilder, CategoryNode->CategoryName, &CategoryNode->MaterialExpressions, MaterialOrFunction)
234   Если (ExpressionClasses->UnassignedExpressionClasses.Num() > 0)
236     Вызывает AddMaterialExpressionCategory(ActionMenuBuilder, FText::GetEmpty(), &ExpressionClasses->UnassignedExpressionClasses, MaterialOrFunction)
```

<a id="sym-1058370"></a>

## FMaterialEditorUtilities::IsMaterialExpressionInFavorites

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 241 · function

```
bool FMaterialEditorUtilities::IsMaterialExpressionInFavorites(UMaterialExpression * InExpression)
```

AST · строки 241–244

```
243 Возвращает MaterialExpressionClasses::Get()->IsMaterialExpressionInFavorites(InExpression)
```

<a id="sym-1058371"></a>

## FMaterialEditorUtilities::GetExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 246 · function

```
FMaterialRenderProxy * FMaterialEditorUtilities::GetExpressionPreview(const class UEdGraph * Graph,UMaterialExpression * InExpression)
```

AST · строки 246–255

```
248 Объявляет — FMaterialRenderProxy* ExpressionPreview = NULL;
249 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
250 Если (MaterialEditor.IsValid())
252   Записывает в ExpressionPreview значение MaterialEditor->GetExpressionPreview(InExpression)
254 Возвращает ExpressionPreview
```

<a id="sym-1058372"></a>

## FMaterialEditorUtilities::UpdateSearchResults

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 257 · function

```
void FMaterialEditorUtilities::UpdateSearchResults(const class UEdGraph * Graph)
```

AST · строки 257–264

```
259 Объявляет — TSharedPtr<class IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(Graph);
260 Если (MaterialEditor.IsValid())
262   Вызывает MaterialEditor->UpdateSearch(false)
```

<a id="sym-1058373"></a>

## FMaterialEditorUtilities::GetVisibleMaterialParameters

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 269 · function

```
void FMaterialEditorUtilities::GetVisibleMaterialParameters(const UMaterial * Material,UMaterialInstance * MaterialInstance,TArray<FMaterialParameterInfo> & VisibleExpressions)
```

AST · строки 269–316

```
271 Вызывает check(Material)
272 Вызывает check(MaterialInstance)
274 Вызывает VisibleExpressions.Empty()
275 Если (Material->IsUsingNewHLSLGenerator())
279   Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
280   Объявляет — TArray<FGuid> ParamterGuid;
281   Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialParameterTypes; ++TypeIndex)
283     Вызывает MaterialInstance->GetAllParameterInfoOfType((EMaterialParameterType)TypeIndex, ParameterInfo, ParamterGuid)
284     Вызывает VisibleExpressions.Append(ParameterInfo)
286   Завершает вызов без значения
289 Объявляет — TUniquePtr<FGetVisibleMaterialParametersFunctionState> FunctionState = MakeUnique<FGetVisibleMaterialParametersFunctionState>(nullptr);
290 Объявляет — TArray<FGetVisibleMaterialParametersFunctionState*> FunctionStack;
291 Вызывает FunctionStack.Push(FunctionState.Get())
293 Цикл — for (uint32 i = 0; i < MP_MAX; ++i)
295   Объявляет — FExpressionInput* ExpressionInput = ((UMaterial*)Material)->GetExpressionInputForProperty((EMaterialProperty)i);
297   Если (ExpressionInput)
299     Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(ExpressionInput->Expression, ExpressionInput->OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
303 Объявляет — TArray<UMaterialExpressionCustomOutput*> CustomOutputExpressions;
304 Вызывает Material->GetAllCustomOutputExpressions(CustomOutputExpressions)
305 Перебор — for (UMaterialExpressionCustomOutput* Expression : CustomOutputExpressions)
307   Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(Expression, 0), MaterialInstance, VisibleExpressions, FunctionStack)
310 Объявляет — TArray<UMaterialExpressionFunctionOutput*> FunctionOutputExpressions;
311 Вызывает Material->GetAllFunctionOutputExpressions(FunctionOutputExpressions)
312 Перебор — for (UMaterialExpressionFunctionOutput* Expression : FunctionOutputExpressions)
314   Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(Expression, 0), MaterialInstance, VisibleExpressions, FunctionStack)
```

<a id="sym-1058374"></a>

## FMaterialEditorUtilities::GetStaticSwitchExpressionValue

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 318 · function

```
bool FMaterialEditorUtilities::GetStaticSwitchExpressionValue(UMaterialInstance * MaterialInstance,UMaterialExpression * SwitchValueExpression,bool & bOutValue,FGuid & OutExpressionID,TArray<FGetVisibleMaterialParametersFunctionState * > & FunctionStack)
```

AST · строки 318–388

```
321 Объявляет — UMaterialExpression* TracedExpression = SwitchValueExpression;
322 Если (UMaterialExpressionRerouteBase* Reroute = Cast<UMaterialExpressionRerouteBase>(TracedExpression))
324   Записывает в TracedExpression значение Reroute->TraceInputsToRealInput().Expression
328 Объявляет — UMaterialExpressionFunctionInput* FunctionInputExpression = Cast<UMaterialExpressionFunctionInput>(TracedExpression);
329 Если (FunctionInputExpression && FunctionInputExpression->InputType == FunctionInput_StaticBool)
331   Объявляет — FGetVisibleMaterialParametersFunctionState* TopmostFunctionState = FunctionStack.Pop();
332   Если (TopmostFunctionState->FunctionCall)
334     Объявляет — const TArray<FFunctionExpressionInput>* FunctionInputs = &TopmostFunctionState->FunctionCall->FunctionInputs;
337     Объявляет — const FFunctionExpressionInput* MatchingInput = FindInputById(FunctionInputExpression, *FunctionInputs);
338     Если (MatchingInput && (MatchingInput->Input.Expression || !FunctionInputExpression->bUsePreviewValueAsDefault))
340       Вызывает GetStaticSwitchExpressionValue(MaterialInstance, MatchingInput->Input.Expression, bOutValue, OutExpressionID, FunctionStack)
342     Иначе
344       Вызывает GetStaticSwitchExpressionValue(MaterialInstance, FunctionInputExpression->Preview.Expression, bOutValue, OutExpressionID, FunctionStack)
347   Вызывает FunctionStack.Push(TopmostFunctionState)
350 Если (TracedExpression)
352   Объявляет — UMaterialExpressionStaticBoolParameter* SwitchParamValue = Cast<UMaterialExpressionStaticBoolParameter>(TracedExpression);
353   Объявляет — UMaterialExpressionStaticBool* StaticBoolValue = Cast<UMaterialExpressionStaticBool>(TracedExpression);
354   Объявляет — UMaterialExpressionStaticSwitch* StaticSwitchValue = Cast<UMaterialExpressionStaticSwitch>(TracedExpression);
356   Если (SwitchParamValue)
359     Объявляет — FMaterialParameterInfo ParamInfo = FunctionStack.Top()->StackParameterInfo;
360     Записывает в ParamInfo.Name значение SwitchParamValue->ParameterName
361     Вызывает MaterialInstance->GetStaticSwitchParameterValue(ParamInfo, bOutValue, OutExpressionID)
362     Возвращает true
364   Иначе
364     Если (StaticBoolValue)
366       Записывает в bOutValue значение StaticBoolValue->Value
367       Возвращает true
369     Иначе
369       Если (StaticSwitchValue)
371         Объявляет — bool bSwitchValue = StaticSwitchValue->DefaultValue;
372         Вызывает GetStaticSwitchExpressionValue(MaterialInstance, StaticSwitchValue->Value.Expression, bSwitchValue, OutExpressionID, FunctionStack)
374         Если (bSwitchValue)
376           Вызывает GetStaticSwitchExpressionValue(MaterialInstance, StaticSwitchValue->A.Expression, bOutValue, OutExpressionID, FunctionStack)
378         Иначе
380           Вызывает GetStaticSwitchExpressionValue(MaterialInstance, StaticSwitchValue->B.Expression, bOutValue, OutExpressionID, FunctionStack)
383         Возвращает true
387 Возвращает false
```

<a id="sym-1058375"></a>

## FMaterialEditorUtilities::FindInputById

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 390 · function

```
const FFunctionExpressionInput * FMaterialEditorUtilities::FindInputById(const UMaterialExpressionFunctionInput * InputExpression,const TArray<FFunctionExpressionInput> & Inputs)
```

AST · строки 390–401

```
392 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); InputIndex++)
394   Объявляет — const FFunctionExpressionInput& CurrentInput = Inputs[InputIndex];
395   Если (CurrentInput.ExpressionInputId == InputExpression->Id && CurrentInput.ExpressionInput->GetOuter() == InputExpression->GetOuter())
397     Возвращает &CurrentInput
400 Возвращает NULL
```

<a id="sym-1058376"></a>

## FMaterialEditorUtilities::InitExpressions

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 403 · function

```
void FMaterialEditorUtilities::InitExpressions(UMaterial * Material)
```

AST · строки 403–444

```
405 Объявляет — FString ParmName;
407 Вызывает Material->GetExpressionCollection().Empty()
409 Объявляет — TArray<UObject*> ChildObjects;
410 Вызывает GetObjectsWithOuter(Material, ChildObjects, EGetObjectsFlags::None)
412 Цикл — for ( int32 ChildIdx = 0; ChildIdx < ChildObjects.Num(); ++ChildIdx )
414   Объявляет — UMaterialExpression* MaterialExpression = Cast<UMaterialExpression>(ChildObjects[ChildIdx]);
415   Если ( IsValid(MaterialExpression) )
418     Если ( MaterialExpression->IsA( UMaterialExpressionComment::StaticClass() ) )
420       Вызывает Material->GetExpressionCollection().AddComment( static_cast<UMaterialExpressionComment*>(MaterialExpression) )
422     Иначе
424       Вызывает Material->GetExpressionCollection().AddExpression( MaterialExpression )
429 Вызывает Material->BuildEditorParameterList()
432 Вызывает Material->SetFlags( RF_Transactional )
433 Перебор — for(UMaterialExpression* MaterialExpression : Material->GetExpressions())
435   Если (MaterialExpression)
437     Вызывает MaterialExpression->SetFlags( RF_Transactional )
440 Перебор — for(UMaterialExpressionComment* Comment : Material->GetEditorComments())
442   Вызывает Comment->SetFlags( RF_Transactional )
```

<a id="sym-1058377"></a>

## FMaterialEditorUtilities::GetVisibleMaterialParametersFromExpression

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 449 · function

```
void FMaterialEditorUtilities::GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey MaterialExpressionKey,UMaterialInstance * MaterialInstance,TArray<FMaterialParameterInfo> & VisibleExpressions,TArray<FGetVisibleMaterialParametersFunctionState * > & FunctionStack)
```

AST · строки 449–663

```
455 Если (!MaterialExpressionKey.Expression)
457   Завершает вызов без значения
460 Вызывает check(MaterialInstance)
463 Если (FunctionStack.Top()->VisitedExpressions.Contains(MaterialExpressionKey))
465   Завершает вызов без значения
468 Вызывает FunctionStack.Top()->VisitedExpressions.Add(MaterialExpressionKey)
469 Вызывает FunctionStack.Top()->ExpressionStack.Push(MaterialExpressionKey)
470 Объявляет — const int32 FunctionDepth = FunctionStack.Num();
471 Объявляет — FMaterialParameterInfo ParameterInfo = FunctionStack.Top()->StackParameterInfo;
473 Объявляет — UMaterial* BaseMaterial = MaterialInstance->GetBaseMaterial();
474 Объявляет — bool bCompilingFunctionPreview = BaseMaterial && BaseMaterial->bIsFunctionPreviewMaterial;
477 Объявляет — UMaterialExpressionParameter* Param = Cast<UMaterialExpressionParameter>( MaterialExpressionKey.Expression );
478 Объявляет — UMaterialExpressionTextureSampleParameter* TexParam = Cast<UMaterialExpressionTextureSampleParameter>( MaterialExpressionKey.Expression );
479 Объявляет — UMaterialExpressionTextureCollectionParameter* TextureCollectionParam = Cast<UMaterialExpressionTextureCollectionParameter>( MaterialExpressionKey.Expression );
480 Объявляет — UMaterialExpressionRuntimeVirtualTextureSampleParameter* RuntimeVirtualTexParam = Cast<UMaterialExpressionRuntimeVirtualTextureSampleParameter>(MaterialExpressionKey.Expression);
481 Объявляет — UMaterialExpressionSparseVolumeTextureSampleParameter* SparseVolumeTexParam = Cast<UMaterialExpressionSparseVolumeTextureSampleParameter>(MaterialExpressionKey.Expression);
482 Объявляет — UMaterialExpressionFontSampleParameter* FontParam = Cast<UMaterialExpressionFontSampleParameter>( MaterialExpressionKey.Expression );
483 Объявляет — UMaterialExpressionCollectionParameter* ParameterCollectionParam = Cast<UMaterialExpressionCollectionParameter>(MaterialExpressionKey.Expression);
485 Если (Param)
487   Записывает в ParameterInfo.Name значение Param->ParameterName
489 Иначе
489   Если (TexParam)
491     Записывает в ParameterInfo.Name значение TexParam->ParameterName
493   Иначе
493     Если (TextureCollectionParam)
495       Записывает в ParameterInfo.Name значение TextureCollectionParam->ParameterName
497     Иначе
497       Если (RuntimeVirtualTexParam)
499         Записывает в ParameterInfo.Name значение RuntimeVirtualTexParam->ParameterName
501       Иначе
501         Если (SparseVolumeTexParam)
503           Записывает в ParameterInfo.Name значение SparseVolumeTexParam->ParameterName
505         Иначе
505           Если (FontParam)
507             Записывает в ParameterInfo.Name значение FontParam->ParameterName
509           Иначе
509             Если (ParameterCollectionParam)
511               Записывает в ParameterInfo.Name значение ParameterCollectionParam->ParameterName
514 Если (Param || TexParam || TextureCollectionParam || FontParam || RuntimeVirtualTexParam || SparseVolumeTexParam || ParameterCollectionParam)
516   Вызывает VisibleExpressions.AddUnique(ParameterInfo)
520 Объявляет — UMaterialExpressionStaticSwitchParameter* StaticSwitchParamExpression = Cast<UMaterialExpressionStaticSwitchParameter>(MaterialExpressionKey.Expression);
521 Объявляет — UMaterialExpressionStaticSwitch* StaticSwitchExpression = Cast<UMaterialExpressionStaticSwitch>(MaterialExpressionKey.Expression);
522 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCallExpression = Cast<UMaterialExpressionMaterialFunctionCall>(MaterialExpressionKey.Expression);
523 Объявляет — UMaterialExpressionMaterialAttributeLayers* LayersExpression = Cast<UMaterialExpressionMaterialAttributeLayers>(MaterialExpressionKey.Expression);
524 Объявляет — UMaterialExpressionFunctionInput* FunctionInputExpression = Cast<UMaterialExpressionFunctionInput>(MaterialExpressionKey.Expression);
526 Если (StaticSwitchParamExpression)
528   Объявляет — bool Value = false;
529   Объявляет — FGuid ExpressionID;
531   Вызывает MaterialInstance->GetStaticSwitchParameterValue(ParameterInfo, Value, ExpressionID)
533   Если (Value)
535     Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(StaticSwitchParamExpression->A.Expression, StaticSwitchParamExpression->A.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
537   Иначе
539     Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(StaticSwitchParamExpression->B.Expression, StaticSwitchParamExpression->B.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
542 Иначе
542   Если (StaticSwitchExpression)
544     Объявляет — bool bValue = StaticSwitchExpression->DefaultValue;
545     Объявляет — FGuid ExpressionID;
547     Если (StaticSwitchExpression->Value.Expression)
549       Вызывает GetStaticSwitchExpressionValue(MaterialInstance, StaticSwitchExpression->Value.Expression, bValue, ExpressionID, FunctionStack)
550       Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(StaticSwitchExpression->Value.Expression, StaticSwitchExpression->Value.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
553     Если (bValue)
555       Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(StaticSwitchExpression->A.Expression, StaticSwitchExpression->A.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
557     Иначе
559       Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(StaticSwitchExpression->B.Expression, StaticSwitchExpression->B.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
562   Иначе
562     Если (FunctionCallExpression)
564       Если (FunctionCallExpression->MaterialFunction && FunctionCallExpression->FunctionOutputs.IsValidIndex(MaterialExpressionKey.OutputIndex))
566         Цикл — for (int32 FunctionCallIndex = 0; FunctionCallIndex < FunctionStack.Num(); FunctionCallIndex++)
568           Вызывает checkSlow(FunctionStack[FunctionCallIndex]->FunctionCall != FunctionCallExpression)
571         Объявляет — TUniquePtr<FGetVisibleMaterialParametersFunctionState> NewFunctionState = MakeUnique<FGetVisibleMaterialParametersFunctionState>(FunctionCallExpression);
572         Записывает в NewFunctionState->StackParameterInfo значение ParameterInfo
573         Вызывает FunctionStack.Push(NewFunctionState.Get())
575         Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(FunctionCallExpression->FunctionOutputs[MaterialExpressionKey.OutputIndex].ExpressionOutput, 0), MaterialInstance, VisibleExpressions, FunctionStack)
577         Вызывает check(FunctionStack.Top()->ExpressionStack.Num() == 0)
578         Вызывает FunctionStack.Pop()
581     Иначе
581       Если (LayersExpression)
587         Объявляет — FMaterialLayersFunctions LayersValue;
588         Если (MaterialInstance->GetMaterialLayers(LayersValue))
590           Вызывает LayersExpression->OverrideLayerGraph(&LayersValue)
591           Если (LayersExpression->bIsLayerGraphBuilt)
593             Объявляет — TArray<TObjectPtr<UMaterialExpressionMaterialFunctionCall>>& LayerCallers = LayersExpression->LayerCallers;
594             Объявляет — TArray<TObjectPtr<UMaterialExpressionMaterialFunctionCall>>& BlendCallers = LayersExpression->BlendCallers;
596             Перебор — for (auto& Layer : LayerCallers)
599               Если (Layer && Layer->MaterialFunction && Layer->FunctionOutputs.IsValidIndex(MaterialExpressionKey.OutputIndex))
601                 Объявляет — TUniquePtr<FGetVisibleMaterialParametersFunctionState> NewFunctionState = MakeUnique<FGetVisibleMaterialParametersFunctionState>(Layer);
602                 Вызывает FunctionStack.Push(NewFunctionState.Get())
603                 Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(Layer->FunctionOutputs[MaterialExpressionKey.OutputIndex].ExpressionOutput, 0), MaterialInstance, VisibleExpressions, FunctionStack)
605                 Вызывает check(FunctionStack.Top()->ExpressionStack.Num() == 0)
606                 Вызывает FunctionStack.Pop()
610             Перебор — for (auto& Blend : BlendCallers)
612               Если (Blend && Blend->MaterialFunction && Blend->FunctionOutputs.IsValidIndex(MaterialExpressionKey.OutputIndex))
614                 Объявляет — TUniquePtr<FGetVisibleMaterialParametersFunctionState> NewFunctionState = MakeUnique<FGetVisibleMaterialParametersFunctionState>(Blend);
615                 Вызывает FunctionStack.Push(NewFunctionState.Get())
617                 Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(Blend->FunctionOutputs[MaterialExpressionKey.OutputIndex].ExpressionOutput, 0), MaterialInstance, VisibleExpressions, FunctionStack)
619                 Вызывает check(FunctionStack.Top()->ExpressionStack.Num() == 0)
620                 Вызывает FunctionStack.Pop()
625           Вызывает LayersExpression->OverrideLayerGraph(nullptr)
628       Иначе
628         Если (FunctionInputExpression && FunctionStack.Num() > 1)
630           Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(FunctionInputExpression->Preview.Expression, FunctionInputExpression->Preview.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
632           Объявляет — FGetVisibleMaterialParametersFunctionState* FunctionState = FunctionStack.Pop();
634           Объявляет — const FFunctionExpressionInput* MatchingInput = FindInputById(FunctionInputExpression, FunctionState->FunctionCall->FunctionInputs);
635           Вызывает check(MatchingInput)
637           Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(MatchingInput->Input.Expression, MatchingInput->Input.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
639           Вызывает FunctionStack.Push(FunctionState)
641         Иначе
644           Если (const UMaterialExpressionRerouteBase* Reroute = Cast<UMaterialExpressionRerouteBase>(MaterialExpressionKey.Expression))
646             Объявляет — FExpressionInput Input = Reroute->TraceInputsToRealInput();
647             Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(Input.Expression, Input.OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
649           Иначе
652             Цикл — for (FExpressionInputIterator It{ MaterialExpressionKey.Expression }; It; ++It)
654               Вызывает GetVisibleMaterialParametersFromExpression(FMaterialExpressionKey(It->Expression, It->OutputIndex), MaterialInstance, VisibleExpressions, FunctionStack)
659 Объявляет — FMaterialExpressionKey TopExpressionKey = FunctionStack.Top()->ExpressionStack.Pop();
660 Вызывает check(FunctionDepth == FunctionStack.Num())
662 Вызывает check(MaterialExpressionKey == TopExpressionKey)
```

<a id="sym-1058378"></a>

## FMaterialEditorUtilities::GetIMaterialEditorForObject

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 665 · function

```
TSharedPtr<class IMaterialEditor> FMaterialEditorUtilities::GetIMaterialEditorForObject(const UObject * ObjectToFocusOn)
```

AST · строки 665–691

```
667 Вызывает check(ObjectToFocusOn)
670 Объявляет — UMaterial* Material = Cast<UMaterial>(ObjectToFocusOn->GetOuter());
673 Если (!Material)
675   Если (UMaterialGraphNode_Composite* Composite = Cast<UMaterialGraphNode_Composite>(ObjectToFocusOn->GetOuter()))
677     Записывает в Material значение Composite->MaterialExpression->Material
681 Объявляет — TSharedPtr<IMaterialEditor> MaterialEditor;
682 Если (Material != NULL)
684   Объявляет — TSharedPtr< IToolkit > FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(Material);
685   Если (FoundAssetEditor.IsValid())
687     Записывает в MaterialEditor значение StaticCastSharedPtr<IMaterialEditor>(FoundAssetEditor)
690 Возвращает MaterialEditor
```

<a id="sym-1058379"></a>

## FMaterialEditorUtilities::BringFocusAttentionOnObject

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 693 · function

```
void FMaterialEditorUtilities::BringFocusAttentionOnObject(const UObject * ObjectToFocusOn)
```

AST · строки 693–701

```
695 Объявляет — TSharedPtr<IMaterialEditor> MaterialEditor = GetIMaterialEditorForObject(ObjectToFocusOn);
696 Если (MaterialEditor.IsValid())
698   Вызывает MaterialEditor->FocusWindow()
699   Вызывает MaterialEditor->JumpToHyperlink(ObjectToFocusOn)
```

<a id="sym-1058380"></a>

## FMaterialEditorUtilities::AddMaterialExpressionCategory

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 703 · function

```
void FMaterialEditorUtilities::AddMaterialExpressionCategory(FGraphActionMenuBuilder & ActionMenuBuilder,FText CategoryName,TArray<struct FMaterialExpression> * MaterialExpressions,bool bMaterialFunction)
```

AST · строки 703–707

```
705 Объявляет — UObject* MaterialOrFunction = bMaterialFunction ? UMaterialFunction::StaticClass()->GetDefaultObject() : UMaterial::StaticClass()->GetDefaultObject();
706 Вызывает AddMaterialExpressionCategory(ActionMenuBuilder, CategoryName, MaterialExpressions, MaterialOrFunction)
```

<a id="sym-1058381"></a>

## FMaterialEditorUtilities::AddMaterialExpressionCategory

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 709 · function

```
void FMaterialEditorUtilities::AddMaterialExpressionCategory(FGraphActionMenuBuilder & ActionMenuBuilder,FText CategoryName,TArray<struct FMaterialExpression> * MaterialExpressions,const UObject * MaterialOrFunction)
```

AST · строки 709–758

```
712 Объявляет — EMaterialValueType FromPinType{};
713 Если (ActionMenuBuilder.FromPin)
715   Записывает в FromPinType значение UMaterialGraphSchema::GetMaterialIOValueType(ActionMenuBuilder.FromPin)
718 Объявляет — bool bMaterialFunction = Cast<UMaterialFunction>(MaterialOrFunction) != nullptr;
720 Цикл — for (int32 Index = 0; Index < MaterialExpressions->Num(); ++Index)
722   Объявляет — const FMaterialExpression& MaterialExpression = (*MaterialExpressions)[Index];
723   Объявляет — UMaterialExpression* DefaultExpression = CastChecked<UMaterialExpression>(MaterialExpression.MaterialClass->GetDefaultObject());
724   Если (DefaultExpression->IsAllowedIn(MaterialOrFunction) && MaterialExpression.MaterialClass != UMaterialExpressionComposite::StaticClass())
726     Если (!ActionMenuBuilder.FromPin || HasCompatibleConnection(MaterialExpression.MaterialClass, FromPinType, ActionMenuBuilder.FromPin->Direction, bMaterialFunction))
728       Объявляет — FText CreationName = FText::FromString(MaterialExpression.Name);
729       Объявляет — FFormatNamedArguments Arguments;
730       Вызывает Arguments.Add(TEXT("Name"), CreationName)
731       Объявляет — FText ToolTip = FText::Format(LOCTEXT("NewMaterialExpressionTooltip", "Adds a {Name} node here"), Arguments);
732       Если (!MaterialExpression.CreationDescription.IsEmpty())
734         Записывает в ToolTip значение MaterialExpression.CreationDescription
736       Если (!MaterialExpression.CreationName.IsEmpty())
738         Записывает в CreationName значение MaterialExpression.CreationName
741       Объявляет — UMaterialExpression* MaterialExpressionDefaultObject = CastChecked<UMaterialExpression>(MaterialExpression.MaterialClass->GetDefaultObject());
743       Объявляет — TSharedPtr<FMaterialGraphSchemaAction_NewNode> NewNodeAction(new FMaterialGraphSchemaAction_NewNode( CategoryName, CreationName, ToolTip, 0, MaterialExpressionDefaultObject->GetKeywords() ));
750       Записывает в NewNodeAction->MaterialExpressionClass значение MaterialExpression.MaterialClass
751       Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
754       Вызывает MaterialExpressionDefaultObject->RegisterAdditionalMenuActions(ActionMenuBuilder, CategoryName)
```

<a id="sym-1058382"></a>

## FMaterialEditorUtilities::HasCompatibleConnection

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 760 · function

```
bool FMaterialEditorUtilities::HasCompatibleConnection(UClass * ExpressionClass,uint32 TestType,EEdGraphPinDirection TestDirection,bool bMaterialFunction)
```

AST · строки 760–763

```
762 Возвращает HasCompatibleConnection(ExpressionClass, static_cast<EMaterialValueType>(TestType), TestDirection, bMaterialFunction)
```

<a id="sym-1058383"></a>

## FMaterialEditorUtilities::HasCompatibleConnection

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 765 · function

```
bool FMaterialEditorUtilities::HasCompatibleConnection(UClass * ExpressionClass,EMaterialValueType TestType,EEdGraphPinDirection TestDirection,bool bMaterialFunction)
```

AST · строки 765–815

```
767 Если (TestType != 0)
769   Объявляет — UMaterialExpression* DefaultExpression = CastChecked<UMaterialExpression>(ExpressionClass->GetDefaultObject());
770   Если (TestDirection == EGPD_Output)
772     Цикл — for (FExpressionInputIterator It{ DefaultExpression }; It; ++It)
774       Объявляет — EMaterialValueType InputType = DefaultExpression->GetInputValueType(It.Index);
775       Если (CanConnectMaterialValueTypes(InputType, TestType))
777         Возвращает true
781   Иначе
783     Объявляет — int32 NumOutputs = DefaultExpression->GetOutputs().Num();
784     Цикл — for (int32 Index = 0; Index < NumOutputs; ++Index)
786       Объявляет — EMaterialValueType OutputType = DefaultExpression->GetOutputValueType(Index);
787       Если (CanConnectMaterialValueTypes(TestType, OutputType))
789         Возвращает true
794   Если (bMaterialFunction)
797     Если (ExpressionClass == UMaterialExpressionTextureSample::StaticClass() && TestType & MCT_Texture && TestDirection == EGPD_Output)
799       Возвращает true
802     Иначе
802       Если (ExpressionClass == UMaterialExpressionFunctionInput::StaticClass())
804         Возвращает true
807       Иначе
807         Если (ExpressionClass == UMaterialExpressionFunctionOutput::StaticClass() && TestType & (MCT_Float|MCT_MaterialAttributes))
809           Возвращает true
814 Возвращает false
```

<a id="sym-1058384"></a>

## FMaterialEditorUtilities::BuildTextureStreamingData

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 817 · function

```
void FMaterialEditorUtilities::BuildTextureStreamingData(UMaterialInterface * UpdatedMaterial)
```

AST · строки 817–854

```
819 Объявляет — const EMaterialQualityLevel::Type QualityLevel = GetCachedScalabilityCVars().MaterialQualityLevel;
820 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = GMaxRHIFeatureLevel;
821 Объявляет — const EShaderPlatform ShaderPlatform = GMaxRHIShaderPlatform;
823 Если (UpdatedMaterial)
825   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
827   Объявляет — FScopedSlowTask SlowTask(2.f, (LOCTEXT("MaterialEditorUtilities_UpdatingTextureStreamingData", "Updating Texture Streaming Data")));
828   Вызывает SlowTask.MakeDialog(true)
831   Объявляет — const TArray<FMaterialTextureInfo> EmptyTextureStreamingData;
832   Вызывает UpdatedMaterial->SetTextureStreamingData(EmptyTextureStreamingData)
835   Объявляет — UMaterial* RootMaterial = UpdatedMaterial->GetMaterial();
836   Если (!RootMaterial || !RootMaterial->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
838     Объявляет — TSet<UMaterialInterface*> Materials;
839     Вызывает Materials.Add(UpdatedMaterial)
841     Если (CompileDebugViewModeShaders(DVSM_OutputMaterialTextureScales, QualityLevel, FeatureLevel, Materials, &SlowTask))
843       Объявляет — FMaterialUtilities::FExportErrorManager ExportErrors(ShaderPlatform);
844       Перебор — for (UMaterialInterface* MaterialInterface : Materials)
846         Вызывает FMaterialUtilities::ExportMaterialUVDensities(MaterialInterface, QualityLevel, ShaderPlatform, ExportErrors)
848       Вызывает ExportErrors.OutputToLog()
850       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-1058385"></a>

## FMaterialEditorUtilities::OnOpenMaterial

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 857 · function

```
void FMaterialEditorUtilities::OnOpenMaterial(const FAssetData InMaterial)
```

AST · строки 857–861

```
859 Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(InMaterial.GetAsset());
860 Вызывает OpenSelectedParentEditor(MaterialInterface)
```

<a id="sym-1058386"></a>

## FMaterialEditorUtilities::OnOpenFunction

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 863 · function

```
void FMaterialEditorUtilities::OnOpenFunction(const FAssetData InFunction)
```

AST · строки 863–867

```
865 Объявляет — UMaterialFunctionInterface* MaterialFunctionInterface = Cast<UMaterialFunctionInterface>(InFunction.GetAsset());
866 Вызывает OpenSelectedParentEditor(MaterialFunctionInterface)
```

<a id="sym-1058387"></a>

## FMaterialEditorUtilities::OnShowMaterialInContentBrowser

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 869 · function

```
void FMaterialEditorUtilities::OnShowMaterialInContentBrowser(const FAssetData InMaterial)
```

AST · строки 869–874

```
871 Объявляет — TArray<UObject*> SyncedObject;
872 Вызывает SyncedObject.Add(InMaterial.GetAsset())
873 Вызывает GEditor->SyncBrowserToObjects(SyncedObject)
```

<a id="sym-1058388"></a>

## FMaterialEditorUtilities::OnShowFunctionInContentBrowser

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 876 · function

```
void FMaterialEditorUtilities::OnShowFunctionInContentBrowser(const FAssetData InFunction)
```

AST · строки 876–881

```
878 Объявляет — TArray<UObject*> SyncedObject;
879 Вызывает SyncedObject.Add(InFunction.GetAsset())
880 Вызывает GEditor->SyncBrowserToObjects(SyncedObject)
```

<a id="sym-1058389"></a>

## FMaterialEditorUtilities::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 883 · function

```
void FMaterialEditorUtilities::OpenSelectedParentEditor(UMaterialInterface * InMaterialInterface)
```

AST · строки 883–901

```
886 Если (ensure(InMaterialInterface))
888   Если (InMaterialInterface->IsA(UMaterial::StaticClass()))
891     Объявляет — UMaterial* Material = Cast<UMaterial>(InMaterialInterface);
892     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Material)
894   Иначе
894     Если (InMaterialInterface->IsA(UMaterialInstance::StaticClass()))
897       Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InMaterialInterface);
898       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(MaterialInstance)
```

<a id="sym-1058390"></a>

## FMaterialEditorUtilities::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 903 · function

```
void FMaterialEditorUtilities::OpenSelectedParentEditor(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 903–920

```
906 Если (ensure(InMaterialFunction) )
908   Если (InMaterialFunction->IsA(UMaterialFunctionInstance::StaticClass()))
911     Объявляет — UMaterialFunctionInstance* FunctionInstance = Cast<UMaterialFunctionInstance>(InMaterialFunction);
912     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(FunctionInstance)
914   Иначе
917     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InMaterialFunction)
```

<a id="sym-1058391"></a>

## FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials

Source/Editor/MaterialEditor/Private/MaterialEditorUtilities.cpp, строка 922 · function

```
void FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials(UMaterialInterface * ExcludeMaterialInterface,bool bRedrawOnly)
```

AST · строки 922–980

```
924 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
925 Объявляет — TArray<UObject*> EditedAssets = AssetEditorSubsystem->GetAllEditedAssets();
926 Перебор — for (UObject* EditedAsset : EditedAssets)
928   Объявляет — UPreviewMaterial* EditedPreviewMaterial = Cast<UPreviewMaterial>(EditedAsset);
929   Если (EditedPreviewMaterial && EditedPreviewMaterial != ExcludeMaterialInterface)
931     Объявляет — UMaterial* EditedMaterial = EditedPreviewMaterial->GetMaterial();
932     Если (EditedMaterial->IsPostProcessMaterial())
934       Объявляет — TArray<IAssetEditorInstance*> Editors = AssetEditorSubsystem->FindEditorsForAsset(EditedAsset);
935       Перебор — for (IAssetEditorInstance* Editor : Editors)
937         Если (Editor->GetEditorName() == FName("MaterialEditor"))
939           Объявляет — FMaterialEditor* MaterialEditor = (FMaterialEditor*)Editor;
940           Если (bRedrawOnly)
942             Вызывает MaterialEditor->RefreshPreviewViewport()
944           Иначе
947             Вызывает MaterialEditor->SetPreviewMaterial(EditedPreviewMaterial)
954   Объявляет — UMaterialInstanceConstant* EditedMaterialInstance = Cast<UMaterialInstanceConstant>(EditedAsset);
955   Если (EditedMaterialInstance && EditedMaterialInstance != ExcludeMaterialInterface)
957     Объявляет — UMaterial* BaseMaterial = EditedMaterialInstance->GetBaseMaterial();
958     Если (BaseMaterial && BaseMaterial->IsPostProcessMaterial())
960       Объявляет — TArray<IAssetEditorInstance*> Editors = AssetEditorSubsystem->FindEditorsForAsset(EditedAsset);
961       Перебор — for (IAssetEditorInstance* Editor : Editors)
963         Если (Editor->GetEditorName() == FName("MaterialInstanceEditor"))
965           Объявляет — FMaterialInstanceEditor* MaterialEditor = (FMaterialInstanceEditor*)Editor;
966           Если (bRedrawOnly)
968             Вызывает MaterialEditor->RefreshPreviewViewport()
970           Иначе
973             Вызывает MaterialEditor->SetPreviewMaterial(EditedMaterialInstance)
```

<a id="sym-1058392"></a>

## UMaterialEditorValidationSubsystem::AddValidator

Source/Editor/MaterialEditor/Private/MaterialEditorValidation.cpp, строка 9 · function

```
void UMaterialEditorValidationSubsystem::AddValidator(UMaterialEditorValidatorBase * InValidator)
```

Передаёт управление Validators.AddUnique с аргументами InValidator. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает Validators.AddUnique(InValidator)
```

<a id="sym-1058393"></a>

## UMaterialEditorValidationSubsystem::RemoveValidator

Source/Editor/MaterialEditor/Private/MaterialEditorValidation.cpp, строка 14 · function

```
void UMaterialEditorValidationSubsystem::RemoveValidator(UMaterialEditorValidatorBase * InValidator)
```

Передаёт управление Validators.Remove с аргументами InValidator. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Validators.Remove(InValidator)
```

<a id="sym-1058394"></a>

## UMaterialEditorValidationSubsystem::Validate

Source/Editor/MaterialEditor/Private/MaterialEditorValidation.cpp, строка 19 · function

```
bool UMaterialEditorValidationSubsystem::Validate(UMaterialInterface * InMaterial,FMaterialEditorValidatorContext & InContext) const
```

AST · строки 19–30

```
21 Перебор — for (UMaterialEditorValidatorBase* Validator : Validators)
23   Если (Validator != nullptr && !Validator->Validate(InMaterial, InContext))
26     Возвращает false
29 Возвращает true
```

<a id="sym-1058395"></a>

## UE::MaterialEditor::Private::FillShowSubmenu

Source/Editor/MaterialEditor/Private/MaterialEditorViewportToolbarSections.cpp, строка 20 · function

```
void UE::MaterialEditor::Private::FillShowSubmenu(UToolMenu * InMenu,bool bInShowViewportStatsToggle)
```

AST · строки 20–42

```
22 Если (UUnrealEdViewportToolbarContext* const EditorViewportContext = InMenu->FindContext<UUnrealEdViewportToolbarContext>())
25   Если (TSharedPtr<SMaterialEditor3DPreviewViewport> StaticMeshEditorViewport = StaticCastSharedPtr<SMaterialEditor3DPreviewViewport>(EditorViewportContext->Viewport.Pin()))
28     Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
30     Если (bInShowViewportStatsToggle)
32       Вызывает UnnamedSection.AddMenuEntry( FEditorViewportCommands::Get().ToggleStats, LOCTEXT("ViewportStatsLabel", "Viewport Stats") )
36       Вызывает UnnamedSection.AddSeparator(NAME_None)
39     Вызывает UnnamedSection.AddMenuEntry(FMaterialEditorCommands::Get().ToggleMaterialStats)
```

<a id="sym-1058396"></a>

## UE::MaterialEditor::CreateShowMenuWidget

Source/Editor/MaterialEditor/Private/MaterialEditorViewportToolbarSections.cpp, строка 46 · function

```
TSharedRef<SWidget> UE::MaterialEditor::CreateShowMenuWidget(const TSharedRef<SMaterialEditor3DPreviewViewport> & InMaterialEditorViewport,bool bInShowViewportStatsToggle)
```

Границы Ctags · строки 46–89

```
49 Вызывает InMaterialEditorViewport->OnFloatingButtonClicked()
52 Объявляет — FName OldShowMenuName = "MaterialEditor.OldViewportToolbar.Show";
54 Если (!UToolMenus::Get()->IsMenuRegistered(OldShowMenuName))
56   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldShowMenuName, NAME_None, EMultiBoxType::Menu, false);
57   Вызывает Menu->AddDynamicSection( "BaseSection", FNewToolMenuDelegate::CreateLambda( [ViewportWeak = InMaterialEditorViewport.ToWeakPtr(), bInShowViewportStatsToggle](UToolMenu* InMenu) { if (TSharedPtr<SMaterialEditor3DPreviewViewport> Viewport = ViewportWeak.Pin()) { UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>(); ContextObject->Viewport = ViewportWeak; InMenu->Context.AddObject(ContextObject); Private::FillShowSubmenu(InMenu, bInShowViewportStatsToggle); } } ) )
75 Объявляет — FToolMenuContext MenuContext;
77 Вызывает MenuContext.AppendCommandList(InMaterialEditorViewport->GetCommandList())
81 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(InMaterialEditorViewport);
84 Вызывает MenuContext.AddObject(ContextObject)
88 Возвращает UToolMenus::Get()->GenerateWidget(OldShowMenuName, MenuContext)
```

<a id="sym-1058397"></a>

## UE::MaterialEditor::CreateShowMenuWidget::__anon512f50cc0102

Source/Editor/MaterialEditor/Private/MaterialEditorViewportToolbarSections.cpp, строка 61 · function

```
UE::MaterialEditor::CreateShowMenuWidget::__anon512f50cc0102(UToolMenu* InMenu)
```

Лямбда AST · строки 61–70

```
60 Захват лямбды — [ViewportWeak = InMaterialEditorViewport.ToWeakPtr(), bInShowViewportStatsToggle]
62 Если (TSharedPtr<SMaterialEditor3DPreviewViewport> Viewport = ViewportWeak.Pin())
64   Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
65   Записывает в ContextObject->Viewport значение ViewportWeak
66   Вызывает InMenu->Context.AddObject(ContextObject)
68   Вызывает Private::FillShowSubmenu(InMenu, bInShowViewportStatsToggle)
```

<a id="sym-1058398"></a>

## UE::MaterialEditor::ExtendPreviewSceneSettingsSubmenu

Source/Editor/MaterialEditor/Private/MaterialEditorViewportToolbarSections.cpp, строка 91 · function

```
void UE::MaterialEditor::ExtendPreviewSceneSettingsSubmenu(FName InSubmenuName)
```

Границы Ctags · строки 91–137

```
93 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InSubmenuName);
94 Если (!Submenu)
96   Завершает вызов без значения
99 Объявляет — FToolMenuSection& PreviewMeshSection = Submenu->FindOrAddSection( "AssetViewerPreviewMeshSection", LOCTEXT("AssetViewerPreviewMeshSectionLabel", "Preview Mesh Options") );
103 Объявляет — FToolMenuEntryToolBarData ToolbarData;
104 Записывает в ToolbarData.BlockGroupName значение "PreviewMeshOptions"
105 Записывает в ToolbarData.ResizeParams.ClippingPriority значение 2000
107 Объявляет — const FMaterialEditorCommands& MaterialEditorCommands = FMaterialEditorCommands::Get();
108 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> PreviewMeshCommands { MaterialEditorCommands.SetSpherePreview, MaterialEditorCommands.SetCylinderPreview, MaterialEditorCommands.SetPlanePreview, MaterialEditorCommands.SetCubePreview, MaterialEditorCommands.SetShaderBallPreview };
117 Перебор — for (const TSharedPtr<FUICommandInfo>& Command : PreviewMeshCommands)
119   Объявляет — FToolMenuEntry& Entry = PreviewMeshSection.AddMenuEntry(Command);
120   Вызывает Entry.SetShowInToolbarTopLevel(true)
121   Записывает в Entry.ToolBarData значение ToolbarData
124 Объявляет — FToolMenuEntry& MeshFromSelectionEntry = PreviewMeshSection.AddMenuEntry(MaterialEditorCommands.SetPreviewMeshFromSelection);
126 Записывает в MeshFromSelectionEntry.Label значение LOCTEXT("SetPreviewMeshFromSelectionLabel", "Static Mesh in Content Browser")
127 Записывает в MeshFromSelectionEntry.Icon значение FSlateIconFinder::FindIconForClass(UStaticMesh::StaticClass())
128 Вызывает MeshFromSelectionEntry.SetShowInToolbarTopLevel(true)
129 Записывает в MeshFromSelectionEntry.ToolBarData значение ToolbarData
131 Объявляет — FToolMenuEntry& MaterialSlotsEntry = PreviewMeshSection.AddMenuEntry(FMaterialEditorCommands::Get().SelectPreviewMeshMaterialSlots);
133 Записывает в MaterialSlotsEntry.Label значение LOCTEXT("SelectPreviewMeshMaterialSlotsLabel", "Mesh material slots to use when previewing material")
134 Записывает в MaterialSlotsEntry.Icon значение FSlateIconFinder::FindIconForClass(UMaterial::StaticClass())
135 Вызывает MaterialSlotsEntry.SetShowInToolbarTopLevel(true)
136 Записывает в MaterialSlotsEntry.ToolBarData значение ToolbarData
```

<a id="sym-1058399"></a>

## UE::MaterialEditor::CreateShowMenuWidget

Source/Editor/MaterialEditor/Private/MaterialEditorViewportToolbarSections.h, строка 12 · prototype

```
TSharedRef<SWidget> UE::MaterialEditor::CreateShowMenuWidget(const TSharedRef<SMaterialEditor3DPreviewViewport> & InMaterialEditorViewport,bool bInShowViewportStatsToggle=true)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058396)

<a id="sym-1058400"></a>

## UE::MaterialEditor::ExtendPreviewSceneSettingsSubmenu

Source/Editor/MaterialEditor/Private/MaterialEditorViewportToolbarSections.h, строка 13 · prototype

```
void UE::MaterialEditor::ExtendPreviewSceneSettingsSubmenu(FName InSubmenuName)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058398)

<a id="sym-1058401"></a>

## MaterialExpressionClasses::MaterialExpressionClasses

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 31 · function

```
MaterialExpressionClasses::MaterialExpressionClasses()
```

AST · строки 31–35

```
32 Инициализирует — : bInitialized( false )
33 Пустое тело функции.
```

<a id="sym-1058402"></a>

## MaterialExpressionClasses::~MaterialExpressionClasses

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 37 · function

```
MaterialExpressionClasses::~MaterialExpressionClasses()
```

AST · строки 37–40

```
38 Пустое тело функции.
```

<a id="sym-1058403"></a>

## MaterialExpressionClasses::Get

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 42 · function

```
MaterialExpressionClasses * MaterialExpressionClasses::Get()
```

AST · строки 42–47

```
44 Объявляет — static MaterialExpressionClasses Inst;
45 Вызывает Inst.InitMaterialExpressionClasses()
46 Возвращает &Inst
```

<a id="sym-1058404"></a>

## MaterialExpressionClasses::GetExpressionInputStruct

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 49 · function

```
const UStruct * MaterialExpressionClasses::GetExpressionInputStruct()
```

AST · строки 49–55

```
51 Объявляет — static const UStruct* ExpressionInputStruct = CastChecked<UStruct>( StaticFindObject( UStruct::StaticClass(), nullptr, TEXT("/Script/Engine.ExpressionInput")) );
53 Вызывает check( ExpressionInputStruct )
54 Возвращает ExpressionInputStruct
```

<a id="sym-1058405"></a>

## MaterialExpressionClasses::GetCategoryNode

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 57 · function

```
FCategorizedMaterialExpressionNode * MaterialExpressionClasses::GetCategoryNode(const FText & InCategoryName,bool bCreate)
```

AST · строки 57–78

```
59 Цикл — for (int32 CheckIndex = 0; CheckIndex < CategorizedExpressionClasses.Num(); CheckIndex++)
61   Объявляет — FCategorizedMaterialExpressionNode& CheckNode = CategorizedExpressionClasses[CheckIndex];
62   Если (CheckNode.CategoryName.EqualTo(InCategoryName))
64     Возвращает &CheckNode
68 Если (bCreate == true)
70   Объявляет — FCategorizedMaterialExpressionNode* NewNode = new(CategorizedExpressionClasses)FCategorizedMaterialExpressionNode;
71   Вызывает check(NewNode)
73   Записывает в NewNode->CategoryName значение InCategoryName
74   Возвращает NewNode
77 Возвращает NULL
```

<a id="sym-1058406"></a>

## MaterialExpressionClasses::InitMaterialExpressionClasses

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 80 · function

```
void MaterialExpressionClasses::InitMaterialExpressionClasses()
```

AST с фрагментами · строки 80–218

```
82 Если (!bInitialized)
84   Объявляет — static const auto CVarMaterialTranslatorEnableNew = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.Material.Translator.EnableNew"));
85   Объявляет — const bool bMaterialTranslatorEnableNew = CVarMaterialTranslatorEnableNew->GetValueOnAnyThread();
87   Объявляет — UMaterialEditorOptions* EditorOptions = UMaterialEditorOptions::Get();
88   Объявляет — UClass* BaseType = UMaterialExpression::StaticClass();
89   Если ( BaseType )
91     Объявляет — TArray<FStructProperty*> ExpressionInputs;
92     Объявляет — const UStruct* ExpressionInputStruct = GetExpressionInputStruct();
94     Цикл — for( TObjectIterator<UClass> It ; It ; ++It )
96       Объявляет — UClass* Class = *It;
97       Если ( !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated) )
99         Если ( Class->IsChildOf(UMaterialExpression::StaticClass()) )
101           Вызывает ExpressionInputs.Empty()
103           Если (Class == UMaterialExpressionMaterialLayerOutput::StaticClass())
105             Переходит к следующей итерации — continue;
108           Если (!bMaterialTranslatorEnableNew && Class->HasMetaData("NewMaterialTranslator"))
110             Переходит к следующей итерации — continue;
114           Если (Class->HasMetaData(TEXT("Private")))
116             Переходит к следующей итерации — continue;
120           Если ( Class != UMaterialExpressionComment::StaticClass() && Class != UMaterialExpressionParameter::StaticClass() && Class != UMaterialExpressionNamedRerouteUsage::StaticClass() )
124             Объявляет — FMaterialExpression MaterialExpression;
126             Объявляет — static const FString ExpressionPrefix = TEXT("MaterialExpression");
127             Объявляет — FString ClassName = *Class->GetName();
129             Если (Class->HasMetaData("DisplayName"))
131               Записывает в ClassName значение Class->GetDisplayNameText().ToString()
134             Если (ClassName.StartsWith(ExpressionPrefix, ESearchCase::CaseSensitive))
136               Вызывает ClassName.MidInline(ExpressionPrefix.Len(), MAX_int32, EAllowShrinking::No)
138             Записывает в MaterialExpression.Name значение ClassName
139             Записывает в MaterialExpression.MaterialClass значение Class
140             Объявляет — UMaterialExpression* TempObject = Cast<UMaterialExpression>(Class->GetDefaultObject());
141             Если (TempObject)
143               Записывает в MaterialExpression.CreationDescription значение TempObject->GetCreationDescription()
144               Записывает в MaterialExpression.CreationName значение TempObject->GetCreationName()
147             Вызывает AllExpressionClasses.Add(MaterialExpression)
150             Цикл — for( TFieldIterator<FStructProperty> InputIt(Class) ; InputIt ; ++InputIt )
152               Объявляет — FStructProperty* StructProp = *InputIt;
153               Если ( StructProp->Struct == ExpressionInputStruct )
155                 Вызывает ExpressionInputs.Add( StructProp )
160             Цикл — for (int32 FavoriteIndex = 0; FavoriteIndex < EditorOptions->FavoriteExpressions.Num(); FavoriteIndex++)
162               Если (Class->GetName() == EditorOptions->FavoriteExpressions[FavoriteIndex])
164                 Вызывает FavoriteExpressionClasses.AddUnique(MaterialExpression)
170             Если ((Class->IsChildOf(UMaterialExpressionSubstrateBSDF::StaticClass()) || Class->IsChildOf(UMaterialExpressionSubstrateUtilityBase::StaticClass())) && !Substrate::IsSubstrateEnabled())
172               Переходит к следующей итерации — continue;
176             Если (TempObject)
178               Если (TempObject->MenuCategories.Num() == 0)
180                 Вызывает UnassignedExpressionClasses.Add(MaterialExpression)
182               Иначе
184                 Цикл — for (int32 CategoryIndex = 0; CategoryIndex < TempObject->MenuCategories.Num(); CategoryIndex++)
186                   Объявляет — FCategorizedMaterialExpressionNode* CategoryNode = GetCategoryNode(TempObject->MenuCategories[CategoryIndex], true);
187                   Вызывает check(CategoryNode)
189                   Вызывает CategoryNode->MaterialExpressions.AddUnique(MaterialExpression)
199   Операция — struct FCompareFMaterialExpression { FORCEINLINE bool operator()( const FMaterialExpression& A, const FMaterialExpression& B ) const { return A.Name < B.Name; } }
206   Вызывает AllExpressionClasses.Sort(FCompareFMaterialExpression())
207   Операция — struct FCompareFCategorizedMaterialExpressionNode { FORCEINLINE bool operator()( const FCategorizedMaterialExpressionNode& A, const FCategorizedMaterialExpressionNode& B ) const { return A.CategoryName.CompareTo(B.CategoryName) < 0; } }
214   Вызывает CategorizedExpressionClasses.Sort( FCompareFCategorizedMaterialExpressionNode() )
216   Записывает в bInitialized значение true
```

<a id="sym-1058407"></a>

## MaterialExpressionClasses::InitMaterialExpressionClasses::FCompareFMaterialExpression::operator ()

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 201 · function

```
bool MaterialExpressionClasses::InitMaterialExpressionClasses::FCompareFMaterialExpression::operator ()(const FMaterialExpression & A,const FMaterialExpression & B) const
```

Результат определяет оператор < для левого операнда A.Name и правого операнда B.Name.

AST · строки 201–204

```
203 Возвращает A.Name < B.Name
```

<a id="sym-1058408"></a>

## MaterialExpressionClasses::InitMaterialExpressionClasses::FCompareFCategorizedMaterialExpressionNode::operator ()

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 209 · function

```
bool MaterialExpressionClasses::InitMaterialExpressionClasses::FCompareFCategorizedMaterialExpressionNode::operator ()(const FCategorizedMaterialExpressionNode & A,const FCategorizedMaterialExpressionNode & B) const
```

AST · строки 209–212

```
211 Возвращает A.CategoryName.CompareTo(B.CategoryName) < 0
```

<a id="sym-1058409"></a>

## MaterialExpressionClasses::IsMaterialExpressionInFavorites

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 220 · function

```
bool MaterialExpressionClasses::IsMaterialExpressionInFavorites(UMaterialExpression * InExpression)
```

AST · строки 220–231

```
222 Цикл — for (int32 CheckIndex = 0; CheckIndex < FavoriteExpressionClasses.Num(); CheckIndex++)
224   Если (FavoriteExpressionClasses[CheckIndex].MaterialClass == InExpression->GetClass())
226     Возвращает true
230 Возвращает false
```

<a id="sym-1058410"></a>

## MaterialExpressionClasses::RemoveMaterialExpressionFromFavorites

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 233 · function

```
void MaterialExpressionClasses::RemoveMaterialExpressionFromFavorites(UClass * InExpression)
```

AST · строки 233–242

```
235 Цикл — for (int32 i = 0; i < FavoriteExpressionClasses.Num(); ++i)
237   Если (FavoriteExpressionClasses[i].MaterialClass == InExpression)
239     Вызывает FavoriteExpressionClasses.RemoveAt(i)
```

<a id="sym-1058411"></a>

## MaterialExpressionClasses::AddMaterialExpressionToFavorites

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.cpp, строка 244 · function

```
void MaterialExpressionClasses::AddMaterialExpressionToFavorites(UClass * InExpression)
```

AST · строки 244–264

```
246 Объявляет — bool bIsUnique = true;
247 Цикл — for (int32 i = 0; i < FavoriteExpressionClasses.Num(); ++i)
249   Если (FavoriteExpressionClasses[i].MaterialClass == InExpression)
251     Записывает в bIsUnique значение false
252     Выходит из ближайшего цикла или switch — break;
255 Если (bIsUnique)
257   Объявляет — FMaterialExpression MaterialExpression;
259   Записывает в MaterialExpression.Name значение FString(*InExpression->GetName()).Mid(FCString::Strlen(TEXT("MaterialExpression")))
260   Записывает в MaterialExpression.MaterialClass значение InExpression
262   Вызывает FavoriteExpressionClasses.Add(MaterialExpression)
```

<a id="sym-1058412"></a>

## MaterialExpressionClasses::Get

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 13 · prototype

```
MaterialExpressionClasses * MaterialExpressionClasses::Get()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058403)

Комментарий исходника

```
Gets singleton instance
```

<a id="sym-1058413"></a>

## MaterialExpressionClasses::IsMaterialExpressionInFavorites

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 22 · prototype

```
bool MaterialExpressionClasses::IsMaterialExpressionInFavorites(UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058409)

Комментарий исходника

```
Checks if the given expression is in the favorites list...

@param	InExpression	The expression to check for.

@return	bool			true if it's in the list, false if not.
```

<a id="sym-1058414"></a>

## MaterialExpressionClasses::RemoveMaterialExpressionFromFavorites

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 27 · prototype

```
void MaterialExpressionClasses::RemoveMaterialExpressionFromFavorites(UClass * InExpression)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058410)

Комментарий исходника

```
Remove the expression from the favorites menu list.
```

<a id="sym-1058415"></a>

## MaterialExpressionClasses::AddMaterialExpressionToFavorites

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 32 · prototype

```
void MaterialExpressionClasses::AddMaterialExpressionToFavorites(UClass * InExpression)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058411)

Комментарий исходника

```
Add the expression to the favorites menu list.
```

<a id="sym-1058416"></a>

## MaterialExpressionClasses::MaterialExpressionClasses

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 43 · prototype

```
MaterialExpressionClasses::MaterialExpressionClasses()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058401)

<a id="sym-1058417"></a>

## MaterialExpressionClasses::~MaterialExpressionClasses

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 45 · prototype

```
MaterialExpressionClasses::~MaterialExpressionClasses()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058402)

<a id="sym-1058418"></a>

## MaterialExpressionClasses::GetExpressionInputStruct

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 50 · prototype

```
const UStruct * MaterialExpressionClasses::GetExpressionInputStruct()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058404)

<a id="sym-1058419"></a>

## MaterialExpressionClasses::GetCategoryNode

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 60 · prototype

```
struct:FCategorizedMaterialExpressionNode * MaterialExpressionClasses::GetCategoryNode(const FText & InCategoryName,bool bCreate)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058405)

Комментарий исходника

```
Grab the expression array for the given category.

@param	InCategoryName	The category to retrieve
@param	bCreate			If true, create the entry if not found.

@return	The category node.
```

<a id="sym-1058420"></a>

## MaterialExpressionClasses::InitMaterialExpressionClasses

Source/Editor/MaterialEditor/Private/MaterialExpressionClasses.h, строка 65 · prototype

```
void MaterialExpressionClasses::InitMaterialExpressionClasses()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058406)

Комментарий исходника

```
Initializes the list of UMaterialExpression-derived classes shared between all material editor instances.
```

<a id="sym-1058421"></a>

## FMaterialGraphConnectionDrawingPolicy::FMaterialGraphConnectionDrawingPolicy

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 31 · function

```
FMaterialGraphConnectionDrawingPolicy::FMaterialGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 31–42

```
32 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , MaterialGraph(CastChecked<UMaterialGraph>(InGraphObj)) , MaterialGraphSchema(CastChecked<UMaterialGraphSchema>(InGraphObj->GetSchema()))
37 Записывает в ArrowImage значение nullptr
38 Записывает в ArrowRadius значение FVector2f::ZeroVector
41 Записывает в HoverDeemphasisDarkFraction значение 0.4f
```

<a id="sym-1058422"></a>

## FMaterialGraphConnectionDrawingPolicy::FindPinCenter

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 44 · function

```
bool FMaterialGraphConnectionDrawingPolicy::FindPinCenter(UEdGraphPin * Pin,FVector2f & OutCenter) const
```

AST · строки 44–56

```
46 Если (const TSharedPtr<SGraphPin>* pPinWidget = PinToPinWidgetMap.Find(Pin))
48   Если (FArrangedWidget* pPinEntry = PinGeometries->Find((*pPinWidget).ToSharedRef()))
50     Записывает в OutCenter значение FGeometryHelper::CenterOf(pPinEntry->Geometry)
51     Возвращает true
55 Возвращает false
```

<a id="sym-1058423"></a>

## FMaterialGraphConnectionDrawingPolicy::GetAverageConnectedPosition

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 58 · function

```
bool FMaterialGraphConnectionDrawingPolicy::GetAverageConnectedPosition(class UMaterialGraphNode_Knot * Knot,EEdGraphPinDirection Direction,FVector2f & OutPos) const
```

AST · строки 58–83

```
60 Объявляет — FVector2f Result = FVector2f::ZeroVector;
61 Объявляет — int32 ResultCount = 0;
63 Объявляет — UEdGraphPin* Pin = (Direction == EGPD_Input) ? Knot->GetInputPin() : Knot->GetOutputPin();
64 Перебор — for (UEdGraphPin* LinkedPin : Pin->LinkedTo)
66   Объявляет — FVector2f CenterPoint;
67   Если (FindPinCenter(LinkedPin, /*out*/ CenterPoint))
69     Обновляет Result операцией += с CenterPoint
70     Операция — ResultCount++
74 Если (ResultCount > 0)
76   Записывает в OutPos значение Result * (1.0f / static_cast<float>(ResultCount))
77   Возвращает true
79 Иначе
81   Возвращает false
```

<a id="sym-1058424"></a>

## FMaterialGraphConnectionDrawingPolicy::ShouldChangeTangentForKnot

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 85 · function

```
bool FMaterialGraphConnectionDrawingPolicy::ShouldChangeTangentForKnot(UMaterialGraphNode_Knot * Knot)
```

AST · строки 85–122

```
87 Если (bool* pResult = KnotToReversedDirectionMap.Find(Knot))
89   Возвращает *pResult
91 Иначе
93   Объявляет — bool bPinReversed = false;
95   Объявляет — FVector2f AverageLeftPin;
96   Объявляет — FVector2f AverageRightPin;
97   Объявляет — FVector2f CenterPin;
98   Объявляет — bool bCenterValid = FindPinCenter(Knot->GetOutputPin(), /*out*/ CenterPin);
99   Объявляет — bool bLeftValid = GetAverageConnectedPosition(Knot, EGPD_Input, /*out*/ AverageLeftPin);
100   Объявляет — bool bRightValid = GetAverageConnectedPosition(Knot, EGPD_Output, /*out*/ AverageRightPin);
102   Если (bLeftValid && bRightValid)
104     Записывает в bPinReversed значение AverageRightPin.X < AverageLeftPin.X
106   Иначе
106     Если (bCenterValid)
108       Если (bLeftValid)
110         Записывает в bPinReversed значение CenterPin.X < AverageLeftPin.X
112       Иначе
112         Если (bRightValid)
114           Записывает в bPinReversed значение AverageRightPin.X < CenterPin.X
118   Вызывает KnotToReversedDirectionMap.Add(Knot, bPinReversed)
120   Возвращает bPinReversed
```

<a id="sym-1058425"></a>

## FMaterialGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 124 · function

```
void FMaterialGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 124–212

```
126 Записывает в Params.AssociatedPin1 значение OutputPin
127 Записывает в Params.AssociatedPin2 значение InputPin
128 Записывает в Params.WireColor значение MaterialGraphSchema->ActivePinColor
130 Если (Substrate::IsSubstrateEnabled() && (FSubstrateWidget::HasOutputSubstrateType(OutputPin) || FSubstrateWidget::HasInputSubstrateType(InputPin) || FSubstrateWidget::HasInputSubstrateType(OutputPin)))
132   Записывает в Params.WireColor значение FSubstrateWidget::GetConnectionColor()
135 Объявляет — bool bInactivePin = false;
136 Объявляет — bool bExecPin = false;
139 Если (OutputPin)
141   Если (!MaterialGraph->IsInputActive(OutputPin))
143     Записывает в bInactivePin значение true
146   Если (OutputPin->PinType.PinCategory == UMaterialGraphSchema::PC_Exec)
148     Записывает в bExecPin значение true
151   Объявляет — UEdGraphNode* OutputNode = OutputPin->GetOwningNode();
152   Если (UMaterialGraphNode_Knot* OutputKnotNode = Cast<UMaterialGraphNode_Knot>(OutputNode))
154     Если (ShouldChangeTangentForKnot(OutputKnotNode))
156       Записывает в Params.StartDirection значение EGPD_Input
159   Иначе
159     Если (!OutputNode->IsNodeEnabled() || OutputNode->IsDisplayAsDisabledForced() || OutputNode->IsNodeUnrelated())
161       Записывает в bInactivePin значение true
164 Если (InputPin)
166   Если (!MaterialGraph->IsInputActive(InputPin))
168     Записывает в bInactivePin значение true
171   Если (InputPin->PinType.PinCategory == UMaterialGraphSchema::PC_Exec)
173     Записывает в bExecPin значение true
176   Объявляет — UEdGraphNode* InputNode = InputPin->GetOwningNode();
177   Если (UMaterialGraphNode_Knot* InputKnotNode = Cast<UMaterialGraphNode_Knot>(InputNode))
179     Если (ShouldChangeTangentForKnot(InputKnotNode))
181       Записывает в Params.EndDirection значение EGPD_Output
184   Иначе
184     Если (!InputNode->IsNodeEnabled() || InputNode->IsDisplayAsDisabledForced() || InputNode->IsNodeUnrelated())
186       Записывает в bInactivePin значение true
190 Если (bInactivePin)
192   Записывает в Params.WireColor значение MaterialGraphSchema->InactivePinColor
194 Иначе
194   Если (bExecPin)
196     Записывает в Params.WireColor значение Settings->ExecutionPinTypeColor
197     Записывает в Params.WireThickness значение Settings->DefaultExecutionWireThickness
199   Иначе
199     Если (InputPin)
201       Если (const UMaterialShaderValueTypeObject* ValueTypeObj = Cast<UMaterialShaderValueTypeObject>(InputPin->PinType.PinSubCategoryObject.Get()))
203         Записывает в Params.WireColor значение UMaterialGraphSchema::GetColorForConnectionType(ValueTypeObj->ValueType)
207 Объявляет — const bool bDeemphasizeUnhoveredPins = HoveredPins.Num() > 0;
208 Если (bDeemphasizeUnhoveredPins)
210   Вызывает ApplyHoverDeemphasis(OutputPin, InputPin, /*inout*/ Params.WireThickness, /*inout*/ Params.WireColor)
```

<a id="sym-1058426"></a>

## FMaterialGraphConnectionDrawingPolicy::GetConnectionToolTip

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 214 · function

```
TSharedPtr<IToolTip> FMaterialGraphConnectionDrawingPolicy::GetConnectionToolTip(const SGraphPanel & GraphPanel,const FGraphSplineOverlapResult & OverlapData) const
```

AST · строки 214–252

```
216 Объявляет — TSharedPtr<SGraphPin> Pin1Widget;
217 Объявляет — TSharedPtr<SGraphPin> Pin2Widget;
218 Вызывает OverlapData.GetPinWidgets(GraphPanel, Pin1Widget, Pin2Widget)
220 Если (!Pin1Widget || !Pin2Widget)
222   Возвращает FConnectionDrawingPolicy::GetConnectionToolTip(GraphPanel, OverlapData)
225 Объявляет — const FText LeftText = FText::Format(NSLOCTEXT("Unreal", "PinConnectionTooltipLeft", "<< {0}"), GetNodePinInfo(Pin1Widget));
226 Объявляет — const FText RightText = FText::Format(NSLOCTEXT("Unreal", "PinConnectionTooltipRight", "{0} >>"), GetNodePinInfo(Pin2Widget));
228 Возвращает SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Margin(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .Justification(ETextJustify::Left) .Text(LeftText) ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Margin(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .Justification(ETextJustify::Right) .Text(RightText) ] ]
```

<a id="sym-1058427"></a>

## FMaterialGraphConnectionDrawingPolicy::GetNodePinInfo

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 254 · function

```
FText FMaterialGraphConnectionDrawingPolicy::GetNodePinInfo(const TSharedPtr<SGraphPin> & PinWidget) const
```

AST · строки 254–270

```
256 Объявляет — const UEdGraphPin* PinObj = PinWidget->GetPinObj();
257 Объявляет — const UEdGraphNode* EdNode = PinObj->GetOwningNode();
259 Объявляет — FString NodeTitle = EdNode->GetNodeTitle(ENodeTitleType::ListView).ToString();
260 Вызывает NodeTitle.RemoveFromStart(TEXT("Material Expression "))
262 Если (EdNode->GetCanRenameNode())
264   Объявляет — FText NodeEditableName = EdNode->GetNodeTitle(ENodeTitleType::EditableTitle);
265   Записывает в NodeTitle значение NodeTitle + TEXT(" (") + NodeEditableName.ToString() + TEXT(")")
267 Объявляет — const FText PinName = PinObj->GetDisplayName().IsEmptyOrWhitespace() ? FText::FromName(PinObj->PinName) : PinObj->GetDisplayName();
269 Возвращает FText::Format(NSLOCTEXT("Unreal", "PinConnectionTooltipPartial", "{0}\r\n{1}"), FText::FromString(NodeTitle), /*NodeType,*/ PinName)
```

<a id="sym-1058428"></a>

## FMaterialEditorGraphPinConnectionFactory::CreateConnectionPolicy

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.cpp, строка 272 · function

```
FConnectionDrawingPolicy * FMaterialEditorGraphPinConnectionFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

AST · строки 272–279

```
274 Если (Schema->IsA(UMaterialGraphSchema::StaticClass()))
276   Возвращает new FMaterialGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
278 Возвращает nullptr
```

<a id="sym-1058429"></a>

## FMaterialGraphConnectionDrawingPolicy::ShouldChangeTangentForKnot

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 32 · prototype

```
bool FMaterialGraphConnectionDrawingPolicy::ShouldChangeTangentForKnot(class UMaterialGraphNode_Knot * Knot)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058424)

<a id="sym-1058430"></a>

## FMaterialGraphConnectionDrawingPolicy::GetAverageConnectedPosition

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 33 · prototype

```
bool FMaterialGraphConnectionDrawingPolicy::GetAverageConnectedPosition(class UMaterialGraphNode_Knot * Knot,EEdGraphPinDirection Direction,FVector2f & OutPos) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058423)

<a id="sym-1058431"></a>

## FMaterialGraphConnectionDrawingPolicy::FindPinCenter

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 34 · prototype

```
bool FMaterialGraphConnectionDrawingPolicy::FindPinCenter(UEdGraphPin * Pin,FVector2f & OutCenter) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058422)

<a id="sym-1058432"></a>

## FMaterialGraphConnectionDrawingPolicy::FMaterialGraphConnectionDrawingPolicy

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 37 · prototype

```
FMaterialGraphConnectionDrawingPolicy::FMaterialGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058421)

<a id="sym-1058433"></a>

## FMaterialGraphConnectionDrawingPolicy::GetConnectionToolTip

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 39 · prototype

```
TSharedPtr<IToolTip> FMaterialGraphConnectionDrawingPolicy::GetConnectionToolTip(const SGraphPanel & GraphPanel,const FGraphSplineOverlapResult & OverlapData) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058426)

<a id="sym-1058434"></a>

## FMaterialGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 42 · prototype

```
void FMaterialGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058425)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-1058435"></a>

## FMaterialGraphConnectionDrawingPolicy::GetNodePinInfo

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 46 · prototype

```
FText FMaterialGraphConnectionDrawingPolicy::GetNodePinInfo(const TSharedPtr<SGraphPin> & PinWidget) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058427)

<a id="sym-1058436"></a>

## FMaterialEditorGraphPinConnectionFactory::CreateConnectionPolicy

Source/Editor/MaterialEditor/Private/MaterialGraphConnectionDrawingPolicy.h, строка 52 · prototype

```
class:FConnectionDrawingPolicy * FMaterialEditorGraphPinConnectionFactory::CreateConnectionPolicy(const class UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const class FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058428)

<a id="sym-1058437"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 81 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMaterialInstanceEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1058438"></a>

## SMaterialTreeWidgetItem::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 95 · function

```
SMaterialTreeWidgetItem::SLATE_BEGIN_ARGS(SMaterialTreeWidgetItem)
```

AST · строки 95–98

```
96 Инициализирует — : _ParentIndex( -1 ) , _WidgetInfoToVisualize()
98 Пустое тело функции.
```

<a id="sym-1058439"></a>

## SMaterialTreeWidgetItem::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 99 · function

```
SMaterialTreeWidgetItem::SLATE_ARGUMENT(int32,ParentIndex)
```

Границы Ctags · строки 99–114

```
110 Записывает в this->WidgetInfo значение InArgs._WidgetInfoToVisualize
111 Записывает в this->ParentIndex значение InArgs._ParentIndex
113 Вызывает SMultiColumnTableRow< TWeakObjectPtr<UMaterialInterface> >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-1058440"></a>

## SMaterialTreeWidgetItem::GenerateWidgetForColumn

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 117 · function

```
TSharedRef<SWidget> SMaterialTreeWidgetItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 117–158

```
119 Объявляет — FText Entry;
120 Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", 9);
121 Если ( ColumnName == "Parent" )
123   Если ( ParentIndex == 0 )
125     Записывает в Entry значение NSLOCTEXT("UnrealEd", "Material", "Material")
127   Иначе
127     Если ( ParentIndex != -1 )
129       Объявляет — FFormatNamedArguments Args;
130       Вызывает Args.Add( TEXT("Index"), ParentIndex )
131       Записывает в Entry значение FText::Format( FText::FromString("Parent {Index}"), Args )
133     Иначе
135       Записывает в Entry значение NSLOCTEXT("UnrealEd", "Current", "Current")
136       Записывает в FontInfo значение FCoreStyle::GetDefaultFontStyle("Bold", 9)
139 Иначе
141   Записывает в Entry значение FText::FromString( WidgetInfo.Get()->GetName() )
142   Если ( ParentIndex == -1 )
144     Записывает в FontInfo значение FCoreStyle::GetDefaultFontStyle("Bold", 9)
148 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew( STextBlock ) .Text( Entry ) .Font( FontInfo ) ]
```

<a id="sym-1058441"></a>

## SFunctionTreeWidgetItem::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 173 · function

```
SFunctionTreeWidgetItem::SLATE_BEGIN_ARGS(SFunctionTreeWidgetItem)
```

AST · строки 173–176

```
174 Инициализирует — : _ParentIndex( -1 ) , _WidgetInfoToVisualize()
176 Пустое тело функции.
```

<a id="sym-1058442"></a>

## SFunctionTreeWidgetItem::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 177 · function

```
SFunctionTreeWidgetItem::SLATE_ARGUMENT(int32,ParentIndex)
```

Границы Ctags · строки 177–192

```
188 Записывает в this->WidgetInfo значение InArgs._WidgetInfoToVisualize
189 Записывает в this->ParentIndex значение InArgs._ParentIndex
191 Вызывает SMultiColumnTableRow< TWeakObjectPtr<UMaterialFunctionInterface> >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-1058443"></a>

## SFunctionTreeWidgetItem::GenerateWidgetForColumn

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 195 · function

```
TSharedRef<SWidget> SFunctionTreeWidgetItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 195–236

```
197 Объявляет — FText Entry;
198 Объявляет — FSlateFontInfo FontInfo = FSlateFontInfo(FCoreStyle::GetDefaultFont(), 9, "Regular");
199 Если ( ColumnName == "Parent" )
201   Если ( ParentIndex == 0 )
203     Записывает в Entry значение NSLOCTEXT("UnrealEd", "Function", "Function")
205   Иначе
205     Если ( ParentIndex != -1 )
207       Объявляет — FFormatNamedArguments Args;
208       Вызывает Args.Add( TEXT("Index"), ParentIndex )
209       Записывает в Entry значение FText::Format( FText::FromString("Parent {Index}"), Args )
211     Иначе
213       Записывает в Entry значение NSLOCTEXT("UnrealEd", "Current", "Current")
214       Записывает в FontInfo значение FSlateFontInfo(FCoreStyle::GetDefaultFont(), 9, "Bold")
217 Иначе
219   Записывает в Entry значение FText::FromString( WidgetInfo.Get()->GetName() )
220   Если ( ParentIndex == -1 )
222     Записывает в FontInfo значение FSlateFontInfo(FCoreStyle::GetDefaultFont(), 9, "Bold")
226 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew( STextBlock ) .Text( Entry ) .Font( FontInfo ) ]
```

<a id="sym-1058444"></a>

## FMaterialInstanceEditor::RegisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 251 · function

```
void FMaterialInstanceEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 251–284

```
253 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MaterialInstanceEditor", "Material Instance Editor"))
254 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
256 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
258 Вызывает InTabManager->RegisterTabSpawner( FMaterialInstanceEditorTabs::PreviewTabId, FOnSpawnTab::CreateSP( this, &FMaterialInstanceEditor::SpawnTab_Preview ) ) .SetDisplayName( LOCTEXT( "ViewportTab", "Viewport" ) ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon( FSlateIcon( FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports" ) )
263 Вызывает InTabManager->RegisterTabSpawner( FMaterialInstanceEditorTabs::PropertiesTabId, FOnSpawnTab::CreateSP( this, &FMaterialInstanceEditor::SpawnTab_Properties ) ) .SetDisplayName( LOCTEXT( "PropertiesTab", "Details" ) ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon( FSlateIcon( FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details" ) )
268 Если (!bIsFunctionPreviewMaterial)
270   Вызывает InTabManager->RegisterTabSpawner(FMaterialInstanceEditorTabs::LayerPropertiesTabId, FOnSpawnTab::CreateSP(this, &FMaterialInstanceEditor::SpawnTab_LayerProperties)) .SetDisplayName(LOCTEXT("LayerPropertiesTab", "Layer Parameters")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Layers"))
276 Вызывает InTabManager->RegisterTabSpawner(FMaterialInstanceEditorTabs::PreviewSettingsTabId, FOnSpawnTab::CreateSP(this, &FMaterialInstanceEditor::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
281 Вызывает MaterialStatsManager->RegisterTabs()
283 Вызывает OnRegisterTabSpawners().Broadcast(InTabManager)
```

<a id="sym-1058445"></a>

## FMaterialInstanceEditor::UnregisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 286 · function

```
void FMaterialInstanceEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 286–301

```
288 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
290 Вызывает InTabManager->UnregisterTabSpawner( FMaterialInstanceEditorTabs::PreviewTabId )
291 Вызывает InTabManager->UnregisterTabSpawner(FMaterialInstanceEditorTabs:: PropertiesTabId )
292 Если (!bIsFunctionPreviewMaterial)
294   Вызывает InTabManager->UnregisterTabSpawner(FMaterialInstanceEditorTabs::LayerPropertiesTabId)
296 Вызывает InTabManager->UnregisterTabSpawner( FMaterialInstanceEditorTabs::PreviewSettingsTabId )
298 Вызывает MaterialStatsManager->UnregisterTabs()
300 Вызывает OnUnregisterTabSpawners().Broadcast(InTabManager)
```

<a id="sym-1058446"></a>

## FMaterialInstanceEditor::InitEditorForMaterial

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 303 · function

```
void FMaterialInstanceEditor::InitEditorForMaterial(UMaterialInstance * InMaterial)
```

AST · строки 303–310

```
305 Вызывает check(InMaterial)
306 Записывает в MaterialFunctionOriginal значение nullptr
307 Записывает в MaterialFunctionInstance значение nullptr
308 Записывает в FunctionMaterialProxy значение nullptr
309 Записывает в FunctionInstanceProxy значение nullptr
```

<a id="sym-1058447"></a>

## FMaterialInstanceEditor::InitEditorForMaterialFunction

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 312 · function

```
void FMaterialInstanceEditor::InitEditorForMaterialFunction(UMaterialFunctionInstance * InMaterialFunction)
```

AST · строки 312–416

```
314 Вызывает check(InMaterialFunction)
315 Записывает в MaterialFunctionOriginal значение InMaterialFunction
318 Записывает в MaterialFunctionInstance значение (UMaterialFunctionInstance*)StaticDuplicateObject(InMaterialFunction, GetTransientPackage(), NAME_None, ~RF_Standalone, UMaterialFunctionInstance::StaticClass())
319 Записывает в MaterialFunctionInstance->Parent значение InMaterialFunction
322 Записывает в FunctionMaterialProxy значение NewObject<UMaterial>()
324 Объявляет — FArchiveUObject DummyArchive;
325 Вызывает FunctionMaterialProxy->Serialize(DummyArchive)
328 Вызывает FunctionMaterialProxy->SetShadingModel(MSM_Unlit)
329 Вызывает FunctionMaterialProxy->SetFlags(RF_Transactional)
330 Записывает в FunctionMaterialProxy->bIsFunctionPreviewMaterial значение true
332 Объявляет — UMaterialFunctionInterface* BaseFunctionInterface = MaterialFunctionInstance;
333 Цикл с условием — while (UMaterialFunctionInstance* Instance = Cast<UMaterialFunctionInstance>(BaseFunctionInterface))
335   Записывает в BaseFunctionInterface значение Instance->GetBaseFunction()
337 Если (UMaterialFunction* BaseFunction = Cast<UMaterialFunction>(BaseFunctionInterface))
339   Вызывает FunctionMaterialProxy->AssignExpressionCollection(BaseFunction->GetExpressionCollection())
343 Объявляет — bool bSetPreviewExpression = false;
344 Объявляет — UMaterialExpressionFunctionOutput* FirstOutput = NULL;
345 Цикл — for (int32 ExpressionIndex = FunctionMaterialProxy->GetExpressions().Num() - 1; ExpressionIndex >= 0; --ExpressionIndex)
347   Объявляет — UMaterialExpression* Expression = FunctionMaterialProxy->GetExpressions()[ExpressionIndex];
348   Вызывает check(Expression)
350   Записывает в Expression->Function значение NULL
351   Записывает в Expression->Material значение FunctionMaterialProxy
353   Если (UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression))
355     Записывает в FirstOutput значение FunctionOutput
356     Если (FunctionOutput->bLastPreviewed)
358       Записывает в bSetPreviewExpression значение true
359       Вызывает FunctionOutput->ConnectToPreviewMaterial(FunctionMaterialProxy, 0)
364 Если (!bSetPreviewExpression && FirstOutput)
366   Вызывает FirstOutput->ConnectToPreviewMaterial(FunctionMaterialProxy, 0)
370 Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::SyncWithRenderingThread);
371 Вызывает UpdateContext.AddMaterial(FunctionMaterialProxy)
372 Вызывает FunctionMaterialProxy->PreEditChange(NULL)
373 Вызывает FunctionMaterialProxy->PostEditChange()
376 Объявляет — UMaterialFunctionInstance* ParentFunctionInstance = Cast<UMaterialFunctionInstance>(InMaterialFunction->Parent);
377 Объявляет — UMaterialInterface* FunctionInstanceParent = FunctionMaterialProxy;
378 Если (ParentFunctionInstance)
386   Объявляет — UMaterialInstanceConstant* FunctionMaterialInstanceProxy = NewObject<UMaterialInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional);
387   Вызывает FunctionMaterialInstanceProxy->SetParentEditorOnly(FunctionMaterialProxy)
389   Объявляет — FMaterialInstanceParameterUpdateContext UpdateContext(FunctionMaterialInstanceProxy);
390   Объявляет — TArray<FMaterialParameterInfo> ParameterInfos;
391   Объявляет — TArray<FGuid> ParameterIds;
392   Цикл — for (int32 ParameterTypeIndex = 0; ParameterTypeIndex < NumMaterialParameterTypes; ++ParameterTypeIndex)
394     Объявляет — const EMaterialParameterType ParameterType = (EMaterialParameterType)ParameterTypeIndex;
395     Вызывает FunctionMaterialProxy->GetAllParameterInfoOfType(ParameterType, ParameterInfos, ParameterIds)
396     Перебор — for (const FMaterialParameterInfo& ParameterInfo : ParameterInfos)
398       Объявляет — FMaterialParameterMetadata ParameterMeta;
399       Если (ParentFunctionInstance->GetParameterOverrideValue(ParameterType, ParameterInfo.Name, ParameterMeta))
401         Вызывает UpdateContext.SetParameterValueEditorOnly(ParameterInfo, ParameterMeta, EMaterialSetParameterValueFlags::SetCurveAtlas)
406   Записывает в FunctionInstanceParent значение FunctionMaterialInstanceProxy
410 Записывает в FunctionInstanceProxy значение NewObject<UMaterialInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional)
411 Вызывает FunctionInstanceProxy->SetParentEditorOnly(FunctionInstanceParent)
413 Вызывает MaterialFunctionInstance->OverrideMaterialInstanceParameterValues(FunctionInstanceProxy)
414 Вызывает FunctionInstanceProxy->PreEditChange(NULL)
415 Вызывает FunctionInstanceProxy->PostEditChange()
```

<a id="sym-1058448"></a>

## FMaterialInstanceEditor::InitMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 418 · function

```
void FMaterialInstanceEditor::InitMaterialInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 418–545

```
420 Вызывает GEditor->RegisterForUndo( this )
422 Вызывает check( ObjectToEdit )
423 Записывает в bIsFunctionPreviewMaterial значение !!(MaterialFunctionInstance)
424 Объявляет — UMaterialInstanceConstant* InstanceConstant = bIsFunctionPreviewMaterial ? FunctionInstanceProxy : Cast<UMaterialInstanceConstant>(ObjectToEdit);
426 Записывает в bShowAllMaterialParameters значение false
429 Записывает в MaterialEditorInstance значение NewObject<UMaterialEditorInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional)
431 Объявляет — bool bTempUseOldStyleMICEditorGroups = true;
432 Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.EditorEngine"), TEXT("UseOldStyleMICEditorGroups"), bTempUseOldStyleMICEditorGroups, GEngineIni)
433 Записывает в MaterialEditorInstance->bUseOldStyleMICEditorGroups значение bTempUseOldStyleMICEditorGroups
434 Вызывает MaterialEditorInstance->SetSourceInstance(InstanceConstant)
435 Вызывает MaterialEditorInstance->SetSourceFunction(MaterialFunctionOriginal)
437 Записывает в MaterialStatsManager значение FMaterialStatsUtils::CreateMaterialStats(this, false, GetDefault<UMaterialEditorSettings>()->bAllowIgnoringCompilationErrors)
438 Вызывает MaterialStatsManager->SetMaterialsDisplayNames({MaterialEditorInstance->SourceInstance->GetName()})
441 Вызывает FMaterialEditorCommands::Register()
443 Вызывает CreateInternalWidgets()
445 Вызывает BindCommands()
446 Вызывает RegisterToolBar()
448 Вызывает UpdatePreviewViewportsVisibility()
449 Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>("MaterialEditor");
451 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_MaterialInstanceEditor_Layout_v8") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack()->SetSizeCoefficient(0.70f)->SetHideTabWell(true) ->AddTab(FMaterialInstanceEditorTabs::PreviewTabId, ETabState::OpenedTab) ->AddTab(FMaterialInstanceEditorTabs::PreviewSettingsTabId, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack()->SetSizeCoefficient(0.30f) ->AddTab(FMaterialInstanceEditorTabs::PropertiesTabId, ETabState::OpenedTab) ) ) );
472 Если (!bIsFunctionPreviewMaterial)
474   Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout("Standalone_MaterialInstanceEditor_Layout_v8") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack()->SetSizeCoefficient(0.70f)->SetHideTabWell(true) ->AddTab(FMaterialInstanceEditorTabs::PreviewTabId, ETabState::OpenedTab) ->AddTab(FMaterialInstanceEditorTabs::PreviewSettingsTabId, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack()->SetSizeCoefficient(0.30f) ->AddTab(FMaterialInstanceEditorTabs::PropertiesTabId, ETabState::OpenedTab) ->AddTab(FMaterialInstanceEditorTabs::LayerPropertiesTabId, ETabState::OpenedTab) ->SetForegroundTab(FMaterialInstanceEditorTabs::PropertiesTabId) ) ) )
498 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
499 Объявляет — const bool bCreateDefaultToolbar = true;
500 Объявляет — TArray<UObject*> ObjectsToEdit;
501 Вызывает ObjectsToEdit.Add(ObjectToEdit)
502 Вызывает ObjectsToEdit.Add(MaterialEditorInstance)
503 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, MaterialInstanceEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit )
505 Вызывает AddMenuExtender(MaterialEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
507 Вызывает ExtendToolbar()
508 Вызывает RegenerateMenusAndToolbars()
519 Вызывает LoadSettings()
523 Если ( !SetPreviewAssetByName( *InstanceConstant->PreviewMesh.ToString() ) )
528   Если ( InstanceConstant->Parent == nullptr || !SetPreviewAssetByName( *InstanceConstant->Parent->PreviewMesh.ToString() ) )
531     Если (const UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get())
533       Вызывает SetPreviewAsset(MaterialEditorOptions->GetPreviewMesh())
538 Вызывает PreviewVC->RefreshViewport()
539 Вызывает RebuildInheritanceList()
540 Вызывает MaterialInstanceDetails->SetObject(MaterialEditorInstance, true)
541 Вызывает RefreshOnScreenTextureWarnings()
544 Вызывает NotifyUserSceneTextureLoadOrUnload()
```

<a id="sym-1058449"></a>

## FMaterialInstanceEditor::ReInitMaterialFunctionProxies

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 547 · function

```
void FMaterialInstanceEditor::ReInitMaterialFunctionProxies()
```

AST · строки 547–704

```
549 Если (bIsFunctionPreviewMaterial)
552   Объявляет — TArray<FScalarParameterValue> ScalarParameterValues = FunctionInstanceProxy->ScalarParameterValues;
553   Объявляет — TArray<FVectorParameterValue> VectorParameterValues = FunctionInstanceProxy->VectorParameterValues;
554   Объявляет — TArray<FDoubleVectorParameterValue> DoubleVectorParameterValues = FunctionInstanceProxy->DoubleVectorParameterValues;
555   Объявляет — TArray<FTextureParameterValue> TextureParameterValues = FunctionInstanceProxy->TextureParameterValues;
556   Объявляет — TArray<FTextureCollectionParameterValue> TextureCollectionParameterValues = FunctionInstanceProxy->TextureCollectionParameterValues;
557   Объявляет — TArray<FRuntimeVirtualTextureParameterValue> RuntimeVirtualTextureParameterValues = FunctionInstanceProxy->RuntimeVirtualTextureParameterValues;
558   Объявляет — TArray<FSparseVolumeTextureParameterValue> SparseVolumeTextureParameterValues = FunctionInstanceProxy->SparseVolumeTextureParameterValues;
559   Объявляет — TArray<FFontParameterValue> FontParameterValues = FunctionInstanceProxy->FontParameterValues;
561   Объявляет — const FStaticParameterSet& OldStaticParameters = FunctionInstanceProxy->GetStaticParameters();
562   Объявляет — TArray<FStaticSwitchParameter> StaticSwitchParameters = OldStaticParameters.StaticSwitchParameters;
563   Объявляет — TArray<FStaticComponentMaskParameter> StaticComponentMaskParameters = OldStaticParameters.EditorOnly.StaticComponentMaskParameters;
566   Вызывает InitEditorForMaterialFunction(MaterialFunctionOriginal)
567   Вызывает MaterialEditorInstance->SetSourceInstance(FunctionInstanceProxy)
568   Вызывает MaterialEditorInstance->SetSourceFunction(MaterialFunctionOriginal)
571   Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
572   Объявляет — TArray<FGuid> Guids;
574   Вызывает FunctionInstanceProxy->GetAllScalarParameterInfo(OutParameterInfo, Guids)
575   Вызывает FunctionInstanceProxy->ScalarParameterValues.Empty()
576   Перебор — for (FScalarParameterValue& ScalarParameter : ScalarParameterValues)
578     Объявляет — int32 Index = Guids.Find(ScalarParameter.ExpressionGUID);
579     Если (Index != INDEX_NONE)
581       Вызывает FunctionInstanceProxy->ScalarParameterValues.Add(ScalarParameter)
582       Записывает в FunctionInstanceProxy->ScalarParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
586   Вызывает FunctionInstanceProxy->GetAllVectorParameterInfo(OutParameterInfo, Guids)
587   Вызывает FunctionInstanceProxy->VectorParameterValues.Empty()
588   Перебор — for (FVectorParameterValue& VectorParameter : VectorParameterValues)
590     Объявляет — int32 Index = Guids.Find(VectorParameter.ExpressionGUID);
591     Если (Index != INDEX_NONE)
593       Вызывает FunctionInstanceProxy->VectorParameterValues.Add(VectorParameter)
594       Записывает в FunctionInstanceProxy->VectorParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
598   Вызывает FunctionInstanceProxy->GetAllDoubleVectorParameterInfo(OutParameterInfo, Guids)
599   Вызывает FunctionInstanceProxy->DoubleVectorParameterValues.Empty()
600   Перебор — for (FDoubleVectorParameterValue& DoubleVectorParameter : DoubleVectorParameterValues)
602     Объявляет — int32 Index = Guids.Find(DoubleVectorParameter.ExpressionGUID);
603     Если (Index != INDEX_NONE)
605       Вызывает FunctionInstanceProxy->DoubleVectorParameterValues.Add(DoubleVectorParameter)
606       Записывает в FunctionInstanceProxy->DoubleVectorParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
610   Вызывает FunctionInstanceProxy->GetAllTextureParameterInfo(OutParameterInfo, Guids)
611   Вызывает FunctionInstanceProxy->TextureParameterValues.Empty()
612   Перебор — for (FTextureParameterValue& TextureParameter : TextureParameterValues)
614     Объявляет — int32 Index = Guids.Find(TextureParameter.ExpressionGUID);
615     Если (Index != INDEX_NONE)
617       Вызывает FunctionInstanceProxy->TextureParameterValues.Add(TextureParameter)
618       Записывает в FunctionInstanceProxy->TextureParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
622   Вызывает FunctionInstanceProxy->GetAllTextureCollectionParameterInfo(OutParameterInfo, Guids)
623   Вызывает FunctionInstanceProxy->TextureCollectionParameterValues.Empty()
624   Перебор — for (FTextureCollectionParameterValue& TextureCollectionParameter : TextureCollectionParameterValues)
626     Объявляет — int32 Index = Guids.Find(TextureCollectionParameter.ExpressionGUID);
627     Если (Index != INDEX_NONE)
629       Вызывает FunctionInstanceProxy->TextureCollectionParameterValues.Add(TextureCollectionParameter)
630       Записывает в FunctionInstanceProxy->TextureCollectionParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
634   Вызывает FunctionInstanceProxy->GetAllRuntimeVirtualTextureParameterInfo(OutParameterInfo, Guids)
635   Вызывает FunctionInstanceProxy->RuntimeVirtualTextureParameterValues.Empty()
636   Перебор — for (FRuntimeVirtualTextureParameterValue& RuntimeVirtualTextureParameter : RuntimeVirtualTextureParameterValues)
638     Объявляет — int32 Index = Guids.Find(RuntimeVirtualTextureParameter.ExpressionGUID);
639     Если (Index != INDEX_NONE)
641       Вызывает FunctionInstanceProxy->RuntimeVirtualTextureParameterValues.Add(RuntimeVirtualTextureParameter)
642       Записывает в FunctionInstanceProxy->RuntimeVirtualTextureParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
646   Вызывает FunctionInstanceProxy->GetAllSparseVolumeTextureParameterInfo(OutParameterInfo, Guids)
647   Вызывает FunctionInstanceProxy->SparseVolumeTextureParameterValues.Empty()
648   Перебор — for (FSparseVolumeTextureParameterValue& SparseVolumeTextureParameter : SparseVolumeTextureParameterValues)
650     Объявляет — int32 Index = Guids.Find(SparseVolumeTextureParameter.ExpressionGUID);
651     Если (Index != INDEX_NONE)
653       Вызывает FunctionInstanceProxy->SparseVolumeTextureParameterValues.Add(SparseVolumeTextureParameter)
654       Записывает в FunctionInstanceProxy->SparseVolumeTextureParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
658   Вызывает FunctionInstanceProxy->GetAllFontParameterInfo(OutParameterInfo, Guids)
659   Вызывает FunctionInstanceProxy->FontParameterValues.Empty()
660   Перебор — for (FFontParameterValue& FontParameter : FontParameterValues)
662     Объявляет — int32 Index = Guids.Find(FontParameter.ExpressionGUID);
663     Если (Index != INDEX_NONE)
665       Вызывает FunctionInstanceProxy->FontParameterValues.Add(FontParameter)
666       Записывает в FunctionInstanceProxy->FontParameterValues.Last().ParameterInfo значение OutParameterInfo[Index]
671   Объявляет — FStaticParameterSet StaticParametersOverride = FunctionInstanceProxy->GetStaticParameters();
673   Вызывает FunctionInstanceProxy->GetAllStaticSwitchParameterInfo(OutParameterInfo, Guids)
674   Вызывает StaticParametersOverride.StaticSwitchParameters.Empty()
675   Перебор — for (FStaticSwitchParameter& StaticSwitchParameter : StaticSwitchParameters)
677     Объявляет — int32 Index = Guids.Find(StaticSwitchParameter.ExpressionGUID);
678     Если (Index != INDEX_NONE)
680       Вызывает StaticParametersOverride.StaticSwitchParameters.Add(StaticSwitchParameter)
681       Записывает в StaticParametersOverride.StaticSwitchParameters.Last().ParameterInfo значение OutParameterInfo[Index]
685   Вызывает FunctionInstanceProxy->GetAllStaticComponentMaskParameterInfo(OutParameterInfo, Guids)
686   Вызывает StaticParametersOverride.EditorOnly.StaticComponentMaskParameters.Empty()
687   Перебор — for (FStaticComponentMaskParameter& StaticComponentMaskParameter : StaticComponentMaskParameters)
689     Объявляет — int32 Index = Guids.Find(StaticComponentMaskParameter.ExpressionGUID);
690     Если (Index != INDEX_NONE)
692       Вызывает StaticParametersOverride.EditorOnly.StaticComponentMaskParameters.Add(StaticComponentMaskParameter)
693       Записывает в StaticParametersOverride.EditorOnly.StaticComponentMaskParameters.Last().ParameterInfo значение OutParameterInfo[Index]
697   Вызывает FunctionInstanceProxy->UpdateStaticPermutation(StaticParametersOverride)
700   Вызывает FunctionInstanceProxy->PreEditChange(NULL)
701   Вызывает FunctionInstanceProxy->PostEditChange()
702   Вызывает SetPreviewMaterial(FunctionInstanceProxy)
```

<a id="sym-1058450"></a>

## FMaterialInstanceEditor::FMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 706 · function

```
FMaterialInstanceEditor::FMaterialInstanceEditor()
```

AST · строки 706–717

```
707 Инициализирует — : MaterialEditorInstance(nullptr) , bIsFunctionPreviewMaterial(false) , MenuExtensibilityManager(new FExtensibilityManager) , ToolBarExtensibilityManager(new FExtensibilityManager) , MaterialFunctionOriginal(nullptr) , MaterialFunctionInstance(nullptr) , FunctionMaterialProxy(nullptr) , FunctionInstanceProxy(nullptr)
716 Вызывает UPackage::PreSavePackageWithContextEvent.AddRaw(this, &FMaterialInstanceEditor::PreSavePackage)
```

<a id="sym-1058451"></a>

## FMaterialInstanceEditor::~FMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 719 · function

```
FMaterialInstanceEditor::~FMaterialInstanceEditor()
```

AST · строки 719–759

```
721 Записывает в bDestructing значение true
724 Вызывает NotifyUserSceneTextureLoadOrUnload()
727 Вызывает OnMaterialEditorClosed().Broadcast()
729 Вызывает GEditor->UnregisterForUndo( this )
731 Вызывает UPackage::PreSavePackageWithContextEvent.RemoveAll(this)
734 Если (MaterialEditorInstance && MaterialEditorInstance->SourceInstance && !MaterialEditorInstance->SourceInstance->HasTextureStreamingData())
736   Вызывает MaterialEditorInstance->SourceInstance->SetMarkTextureAsEditorStreamingPool(false)
738   Объявляет — UPackage* Package = MaterialEditorInstance->SourceInstance->GetOutermost();
739   Если (Package && Package->IsDirty() && Package != GetTransientPackage())
741     Вызывает FMaterialEditorUtilities::BuildTextureStreamingData(MaterialEditorInstance->SourceInstance)
745 Если (MaterialEditorInstance)
747   Записывает в MaterialEditorInstance->SourceInstance значение nullptr
748   Записывает в MaterialEditorInstance->SourceFunction значение nullptr
749   Вызывает MaterialEditorInstance->MarkAsGarbage()
750   Записывает в MaterialEditorInstance значение nullptr
753 Вызывает MaterialParentList.Empty()
754 Вызывает FunctionParentList.Empty()
756 Вызывает SaveSettings()
758 Вызывает MaterialInstanceDetails.Reset()
```

<a id="sym-1058452"></a>

## FMaterialInstanceEditor::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 761 · function

```
void FMaterialInstanceEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами MaterialEditorInstance. Сам вызов записан как отдельная инструкция.

AST · строки 761–765

```
764 Вызывает Collector.AddReferencedObject(MaterialEditorInstance)
```

<a id="sym-1058453"></a>

## FMaterialInstanceEditor::BindCommands

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 767 · function

```
void FMaterialInstanceEditor::BindCommands()
```

AST · строки 767–789

```
769 Объявляет — const FMaterialEditorCommands& Commands = FMaterialEditorCommands::Get();
771 Вызывает ToolkitCommands->MapAction( Commands.Apply, FExecuteAction::CreateSP( this, &FMaterialInstanceEditor::OnApply ), FCanExecuteAction::CreateSP( this, &FMaterialInstanceEditor::OnApplyEnabled ), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &FMaterialInstanceEditor::OnApplyVisible))
778 Вызывает ToolkitCommands->MapAction( Commands.ShowAllMaterialParameters, FExecuteAction::CreateSP( this, &FMaterialInstanceEditor::ToggleShowAllMaterialParameters ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &FMaterialInstanceEditor::IsShowAllMaterialParametersChecked ) )
784 Вызывает ToolkitCommands->MapAction( FEditorViewportCommands::Get().ToggleRealTime, FExecuteAction::CreateSP( PreviewVC.ToSharedRef(), &SMaterialEditor3DPreviewViewport::OnToggleRealtime ), FCanExecuteAction(), FIsActionChecked::CreateSP( PreviewVC.ToSharedRef(), &SMaterialEditor3DPreviewViewport::IsRealtime ) )
```

<a id="sym-1058454"></a>

## FMaterialInstanceEditor::OnApply

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 791 · function

```
void FMaterialInstanceEditor::OnApply()
```

AST · строки 791–799

```
793 Если (bIsFunctionPreviewMaterial && MaterialEditorInstance)
795   Вызывает UE_LOGF(LogMaterialInstanceEditor, Log, "Applying instance %ls", *GetEditingObjects()[0]->GetName())
796   Записывает в MaterialEditorInstance->bIsFunctionInstanceDirty значение true
797   Вызывает MaterialEditorInstance->ApplySourceFunctionChanges()
```

<a id="sym-1058455"></a>

## FMaterialInstanceEditor::OnApplyEnabled

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 801 · function

```
bool FMaterialInstanceEditor::OnApplyEnabled() const
```

AST · строки 801–804

```
803 Возвращает MaterialEditorInstance && MaterialEditorInstance->bIsFunctionInstanceDirty == true
```

<a id="sym-1058456"></a>

## FMaterialInstanceEditor::OnApplyVisible

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 806 · function

```
bool FMaterialInstanceEditor::OnApplyVisible() const
```

AST · строки 806–809

```
808 Возвращает MaterialEditorInstance && MaterialEditorInstance->bIsFunctionPreviewMaterial == true
```

<a id="sym-1058457"></a>

## FMaterialInstanceEditor::OnRequestClose

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 811 · function

```
bool FMaterialInstanceEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 811–839

```
813 Если (MaterialEditorInstance->bIsFunctionInstanceDirty && InCloseReason != EAssetEditorCloseReason::AssetForceDeleted)
816   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_MaterialInstanceEditorClose", "Would you like to apply changes to this instance to the original asset?\n{0}\n(No will lose all changes!)"), FText::FromString(MaterialFunctionOriginal->GetPathName())));
821   Выбор ветви — switch (YesNoCancelReply)
823     Ветка EAppReturnType::Yes
825       Вызывает MaterialEditorInstance->ApplySourceFunctionChanges()
826       Выходит из ближайшего цикла или switch — break;
828     Ветка EAppReturnType::No
830       Выходит из ближайшего цикла или switch — break;
832     Ветка EAppReturnType::Cancel
834       Возвращает false
838 Возвращает true
```

<a id="sym-1058458"></a>

## FMaterialInstanceEditor::ToggleShowAllMaterialParameters

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 841 · function

```
void FMaterialInstanceEditor::ToggleShowAllMaterialParameters()
```

AST · строки 841–845

```
843 Записывает в bShowAllMaterialParameters значение !bShowAllMaterialParameters
844 Вызывает UpdatePropertyWindow()
```

<a id="sym-1058459"></a>

## FMaterialInstanceEditor::IsShowAllMaterialParametersChecked

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 847 · function

```
bool FMaterialInstanceEditor::IsShowAllMaterialParametersChecked() const
```

AST · строки 847–850

```
849 Возвращает bShowAllMaterialParameters
```

<a id="sym-1058460"></a>

## FMaterialInstanceEditor::CreateInternalWidgets

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 852 · function

```
void FMaterialInstanceEditor::CreateInternalWidgets()
```

AST · строки 852–890

```
854 Записывает в PreviewVC значение SNew(SMaterialEditor3DPreviewViewport) .MaterialEditor(SharedThis(this))
857 Записывает в PreviewUIViewport значение SNew(SMaterialEditorUIPreviewViewport, GetMaterialInterface())
859 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
860 Объявляет — FDetailsViewArgs DetailsViewArgs;
861 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
862 Записывает в DetailsViewArgs.bHideSelectionTip значение true
863 Записывает в DetailsViewArgs.NotifyHook значение this
864 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
865 Записывает в DetailsViewArgs.bShowCustomFilterOption значение true
866 Записывает в MaterialInstanceDetails значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
871 Объявляет — auto ValidationLambda = ([](const FRootPropertyNodeList& PropertyNodeList) { return true; });
872 Вызывает MaterialInstanceDetails->SetCustomValidatePropertyNodesFunction(FOnValidateDetailsViewPropertyNodes::CreateLambda(MoveTemp(ValidationLambda)))
873 Если (!bIsFunctionPreviewMaterial)
875   Записывает в MaterialLayersFunctionsInstance значение SNew(SMaterialLayersFunctionsInstanceWrapper) .InMaterialEditorInstance(MaterialEditorInstance) .InShowHiddenDelegate(FGetShowHiddenParameters::CreateSP(this, &FMaterialInstanceEditor::GetShowHiddenParameters)) .InNotifyHook(this)
879   Вызывает MaterialLayersFunctionsInstance->OnLayerPropertyChanged.BindSP(this, &FMaterialInstanceEditor::Refresh)
882 Объявляет — FOnGetDetailCustomizationInstance LayoutMICDetails = FOnGetDetailCustomizationInstance::CreateStatic( &FMaterialInstanceParameterDetails::MakeInstance, MaterialEditorInstance.Get(), MaterialLayersFunctionsInstance.Get(), FGetShowHiddenParameters::CreateSP(this, &FMaterialInstanceEditor::GetShowHiddenParameters) );
884 Вызывает MaterialInstanceDetails->RegisterInstancedCustomPropertyLayout( UMaterialEditorInstanceConstant::StaticClass(), LayoutMICDetails )
885 Вызывает MaterialInstanceDetails->SetCustomFilterLabel(LOCTEXT("ShowOverriddenOnly", "Show Only Overridden Parameters"))
886 Вызывает MaterialInstanceDetails->SetCustomFilterDelegate(FSimpleDelegate::CreateSP(this, &FMaterialInstanceEditor::FilterOverriddenProperties))
887 Записывает в MaterialEditorInstance->DetailsView значение MaterialInstanceDetails
889 Записывает в SubstrateWidget значение SNew(SMaterialEditorSubstrateWidget, SharedThis(this))
```

<a id="sym-1058461"></a>

## FMaterialInstanceEditor::CreateInternalWidgets::__anon7a7ddf060102

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 871 · function

```
FMaterialInstanceEditor::CreateInternalWidgets::__anon7a7ddf060102(const FRootPropertyNodeList& PropertyNodeList)
```

Лямбда AST · строки 871–871

```
871 Захват лямбды — []
871 Возвращает true
```

<a id="sym-1058462"></a>

## FMaterialInstanceEditor::FilterOverriddenProperties

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 892 · function

```
void FMaterialInstanceEditor::FilterOverriddenProperties()
```

AST · строки 892–896

```
894 Записывает в MaterialEditorInstance->bShowOnlyOverrides значение !MaterialEditorInstance->bShowOnlyOverrides
895 Вызывает MaterialInstanceDetails->ForceRefresh()
```

<a id="sym-1058463"></a>

## FMaterialInstanceEditor::UpdatePreviewViewportsVisibility

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 898 · function

```
void FMaterialInstanceEditor::UpdatePreviewViewportsVisibility()
```

AST · строки 898–911

```
900 Объявляет — UMaterial* PreviewMaterial = GetMaterialInterface()->GetBaseMaterial();
901 Если ( PreviewMaterial->IsUIMaterial() )
903   Вызывает PreviewVC->SetVisibility(EVisibility::Collapsed)
904   Вызывает PreviewUIViewport->SetVisibility(EVisibility::Visible)
906 Иначе
908   Вызывает PreviewVC->SetVisibility(EVisibility::Visible)
909   Вызывает PreviewUIViewport->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1058464"></a>

## FMaterialInstanceEditor::RegisterToolBar

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 913 · function

```
void FMaterialInstanceEditor::RegisterToolBar()
```

AST · строки 913–949

```
915 Объявляет — FName MenuName = FAssetEditorToolkit::GetToolMenuToolbarName();
916 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
918   Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(MenuName, "AssetEditor.DefaultToolBar", EMultiBoxType::ToolBar);
920   Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
922   Объявляет — FToolMenuSection& MaterialInstanceSection = ToolBar->AddSection("MaterialInstanceTools", TAttribute<FText>(), InsertAfterAssetSection);
924   Вызывает MaterialInstanceSection.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().Apply))
925   Вызывает MaterialInstanceSection.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().ShowAllMaterialParameters))
926   Вызывает MaterialInstanceSection.AddEntry(FToolMenuEntry::InitComboButton( "Hierarchy", FToolUIActionChoice(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>(); if (SubMenuContext && SubMenuContext->MaterialEditor.IsValid()) { SubMenuContext->MaterialEditor.Pin()->GenerateInheritanceMenu(InSubMenu); } }), LOCTEXT("Hierarchy", "Hierarchy"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MaterialEditor.Hierarchy"), false ))
944   Объявляет — FToolMenuSection& UISection = ToolBar->AddSection("Stats", TAttribute<FText>(), InsertAfterAssetSection);
945   Вызывает UISection.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().TogglePlatformStats))
947   Вызывает SMaterialRevisionMenu::MakeDiffMenu(ToolBar)
```

<a id="sym-1058465"></a>

## FMaterialInstanceEditor::RegisterToolBar::__anon7a7ddf060202

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 930 · function

```
FMaterialInstanceEditor::RegisterToolBar::__anon7a7ddf060202(UToolMenu* InSubMenu)
```

Лямбда AST · строки 930–936

```
929 Захват лямбды — []
931 Объявляет — UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>();
932 Если (SubMenuContext && SubMenuContext->MaterialEditor.IsValid())
934   Вызывает SubMenuContext->MaterialEditor.Pin()->GenerateInheritanceMenu(InSubMenu)
```

<a id="sym-1058466"></a>

## FMaterialInstanceEditor::InitToolMenuContext

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 951 · function

```
void FMaterialInstanceEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 951–958

```
953 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
955 Объявляет — UMaterialEditorMenuContext* Context = NewObject<UMaterialEditorMenuContext>();
956 Записывает в Context->MaterialEditor значение SharedThis(this)
957 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-1058467"></a>

## FMaterialInstanceEditor::ExtendToolbar

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 960 · function

```
void FMaterialInstanceEditor::ExtendToolbar()
```

AST · строки 960–966

```
962 Вызывает AddToolbarExtender(GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
964 Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
965 Вызывает AddToolbarExtender(MaterialEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1058468"></a>

## FMaterialInstanceEditor::MakeAssetReferenceFilter

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 968 · function

```
TSharedPtr<IAssetReferenceFilter> FMaterialInstanceEditor::MakeAssetReferenceFilter() const
```

AST · строки 968–978

```
970 Если (GEditor)
972   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
973   Вызывает AssetReferenceFilterContext.AddReferencingAssets(GetEditingObjects())
974   Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
977 Возвращает {}
```

<a id="sym-1058469"></a>

## FMaterialInstanceEditor::GenerateInheritanceMenu

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 980 · function

```
void FMaterialInstanceEditor::GenerateInheritanceMenu(UToolMenu * Menu)
```

AST · строки 980–1026

```
982 Вызывает RebuildInheritanceList()
983 Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
984 Вызывает Menu->SetMaxHeight(500)
987 Объявляет — FToolMenuSection& Section = Menu->AddSection("ParentChain", LOCTEXT("ParentChain", "Parent Chain"));
988 Если (bIsFunctionPreviewMaterial)
990   Если (FunctionParentList.Num() == 0)
992     Объявляет — const FText NoParentText = LOCTEXT("NoParentFound", "No Parent Found");
993     Объявляет — TSharedRef<SWidget> NoParentWidget = SNew(STextBlock) .Text(NoParentText);
995     Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("NoParentEntry", NoParentWidget, FText::GetEmpty()))
997   Перебор — for (FAssetData FunctionParent : FunctionParentList)
999     Вызывает FMaterialEditor::AddInheritanceMenuEntry(Section, FunctionParent, bIsFunctionPreviewMaterial)
1002 Иначе
1004   Если (MaterialParentList.Num() == 0)
1006     Объявляет — const FText NoParentText = LOCTEXT("NoParentFound", "No Parent Found");
1007     Объявляет — TSharedRef<SWidget> NoParentWidget = SNew(STextBlock) .Text(NoParentText);
1009     Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("NoParentEntry", NoParentWidget, FText::GetEmpty()))
1011   Перебор — for (FAssetData MaterialParent : MaterialParentList)
1013     Вызывает FMaterialEditor::AddInheritanceMenuEntry(Section, MaterialParent, bIsFunctionPreviewMaterial)
1018 Если (!bIsFunctionPreviewMaterial)
1020   Объявляет — FToolMenuSection& Section = Menu->AddSection("MaterialInstances", LOCTEXT("MaterialInstances", "Material Instances"));
1021   Перебор — for (const FAssetData& MaterialChild : MaterialChildList)
1023     Вызывает FMaterialEditor::AddInheritanceMenuEntry(Section, MaterialChild, bIsFunctionPreviewMaterial)
```

<a id="sym-1058470"></a>

## FMaterialInstanceEditor::RefreshPreviewViewport

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1028 · function

```
void FMaterialInstanceEditor::RefreshPreviewViewport()
```

AST · строки 1028–1034

```
1030 Если (PreviewVC.IsValid())
1032   Вызывает PreviewVC->RefreshViewport()
```

<a id="sym-1058471"></a>

## FMaterialInstanceEditor::SpawnTab_Preview

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1036 · function

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

AST · строки 1036–1075

```
1038 Вызывает check( Args.GetTabId().TabType == FMaterialInstanceEditorTabs::PreviewTabId )
1040 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("ViewportTabTitle", "Viewport")) [ SNew( SOverlay ) + SOverlay::Slot() [ PreviewVC.ToSharedRef() ] + SOverlay::Slot() [ PreviewUIViewport.ToSharedRef() ] + SOverlay::Slot() .Padding(8) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SNotificationBackground) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6.f) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(NumShadersPillText, STextBlock) ] ] ] ];
1071 Вызывает PreviewVC->OnAddedToTab( SpawnedTab )
1073 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
1074 Возвращает SpawnedTab
```

<a id="sym-1058472"></a>

## FMaterialInstanceEditor::SpawnTab_Properties

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1078 · function

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 1078–1094

```
1080 Вызывает check( Args.GetTabId().TabType == FMaterialInstanceEditorTabs::PropertiesTabId )
1082 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("MaterialPropertiesTitle", "Details")) [ SNew(SBorder) .Padding(4) [ MaterialInstanceDetails.ToSharedRef() ] ];
1092 Вызывает AddToSpawnedToolPanels( Args.GetTabId().TabType, SpawnedTab )
1093 Возвращает SpawnedTab
```

<a id="sym-1058473"></a>

## FMaterialInstanceEditor::SpawnTab_LayerProperties

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1096 · function

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_LayerProperties(const FSpawnTabArgs & Args)
```

AST · строки 1096–1112

```
1098 Вызывает check(Args.GetTabId().TabType == FMaterialInstanceEditorTabs::LayerPropertiesTabId)
1100 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("MaterialLayerPropertiesTitle", "Layer Parameters")) [ SNew(SBorder) .Padding(4) [ MaterialLayersFunctionsInstance.ToSharedRef() ] ];
1110 Вызывает AddToSpawnedToolPanels(Args.GetTabId().TabType, SpawnedTab)
1111 Возвращает SpawnedTab
```

<a id="sym-1058474"></a>

## FMaterialInstanceEditor::SpawnTab_PreviewSettings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1114 · function

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 1114–1135

```
1116 Вызывает check(Args.GetTabId() == FMaterialInstanceEditorTabs::PreviewSettingsTabId)
1118 Объявляет — TSharedRef<SWidget> InWidget = SNullWidget::NullWidget;
1119 Если (PreviewVC.IsValid())
1121   Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
1122   Записывает в InWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewVC->GetPreviewScene())
1125 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ SNew(SBox) [ InWidget ] ];
1134 Возвращает SpawnedTab
```

<a id="sym-1058475"></a>

## FMaterialInstanceEditor::AddToSpawnedToolPanels

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1137 · function

```
void FMaterialInstanceEditor::AddToSpawnedToolPanels(const FName & TabIdentifier,const TSharedRef<SDockTab> & SpawnedTab)
```

AST · строки 1137–1149

```
1139 Объявляет — TWeakPtr<SDockTab>* TabSpot = SpawnedToolPanels.Find(TabIdentifier);
1140 Если (!TabSpot)
1142   Вызывает SpawnedToolPanels.Add(TabIdentifier, SpawnedTab)
1144 Иначе
1146   Вызывает check(!TabSpot->IsValid())
1147   Записывает в *TabSpot значение SpawnedTab
```

<a id="sym-1058476"></a>

## FMaterialInstanceEditor::GetToolkitFName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1151 · function

```
FName FMaterialInstanceEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MaterialInstanceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1151–1154

```
1153 Возвращает FName("MaterialInstanceEditor")
```

<a id="sym-1058477"></a>

## FMaterialInstanceEditor::GetBaseToolkitName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1156 · function

```
FText FMaterialInstanceEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Material Instance Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1159

```
1158 Возвращает LOCTEXT("AppLabel", "Material Instance Editor")
```

<a id="sym-1058478"></a>

## FMaterialInstanceEditor::GetToolkitName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1161 · function

```
FText FMaterialInstanceEditor::GetToolkitName() const
```

AST · строки 1161–1167

```
1163 Объявляет — const UObject* EditingObject = GetEditingObjects()[0];
1164 Вызывает check(EditingObject)
1166 Возвращает GetLabelForObject(EditingObject)
```

<a id="sym-1058479"></a>

## FMaterialInstanceEditor::GetToolkitToolTipText

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1169 · function

```
FText FMaterialInstanceEditor::GetToolkitToolTipText() const
```

AST · строки 1169–1175

```
1171 Объявляет — const UObject* EditingObject = GetEditingObjects()[0];
1174 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(EditingObject)
```

<a id="sym-1058480"></a>

## FMaterialInstanceEditor::GetWorldCentricTabPrefix

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1177 · function

```
FString FMaterialInstanceEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1177–1180

```
1179 Возвращает LOCTEXT("WorldCentricTabPrefix", "Material Instance ").ToString()
```

<a id="sym-1058481"></a>

## FMaterialInstanceEditor::GetWorldCentricTabColorScale

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1182 · function

```
FLinearColor FMaterialInstanceEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.3f, 0.2f, 0.5f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает FLinearColor( 0.3f, 0.2f, 0.5f, 0.5f )
```

<a id="sym-1058482"></a>

## FMaterialInstanceEditor::GetMaterialInterface

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1187 · function

```
UMaterialInterface * FMaterialInstanceEditor::GetMaterialInterface() const
```

Выбирает возвращаемое выражение по условию MaterialEditorInstance->PreviewInstance. При истинном условии вычисляется MaterialEditorInstance->PreviewInstance, при ложном — MaterialEditorInstance->SourceInstance.

AST · строки 1187–1190

```
1189 Возвращает MaterialEditorInstance->PreviewInstance ? MaterialEditorInstance->PreviewInstance : MaterialEditorInstance->SourceInstance
```

<a id="sym-1058483"></a>

## FMaterialInstanceEditor::NotifyPreChange

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1192 · function

```
void FMaterialInstanceEditor::NotifyPreChange(FProperty * PropertyThatChanged)
```

AST · строки 1192–1194

```
1193 Пустое тело функции.
```

<a id="sym-1058484"></a>

## FMaterialInstanceEditor::NotifyPostChange

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1196 · function

```
void FMaterialInstanceEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 1196–1271

```
1199 Если (PropertyThatChanged->GetName()==TEXT("Parent"))
1201   Объявляет — bool bSetEmptyParent = false;
1204   Если (MaterialEditorInstance->Parent==MaterialEditorInstance->SourceInstance)
1206     Записывает в bSetEmptyParent значение true
1209   Если (bSetEmptyParent)
1211     Объявляет — FMaterialUpdateContext UpdateContext;
1212     Записывает в MaterialEditorInstance->Parent значение NULL
1214     Если (MaterialEditorInstance->SourceInstance)
1216       Вызывает MaterialEditorInstance->SourceInstance->SetParentEditorOnly(NULL)
1217       Вызывает MaterialEditorInstance->SourceInstance->PostEditChange()
1219     Вызывает UpdateContext.AddMaterialInstance(MaterialEditorInstance->SourceInstance)
1222   Вызывает RebuildInheritanceList()
1224   Вызывает UpdatePropertyWindow()
1227   Вызывает MaterialStatsManager->SetMaterial(MaterialEditorInstance->SourceInstance)
1228   Вызывает MaterialStatsManager->Update()
1230 Иначе
1230   Если (PropertyThatChanged->GetName() == TEXT("PreviewMesh"))
1232     Вызывает RefreshPreviewAsset()
1237 Объявляет — UObject* PropertyClass = PropertyThatChanged->GetOwner<UObject>();
1238 Если (PropertyClass && (PropertyClass == UDEditorStaticSwitchParameterValue::StaticClass() || PropertyClass == FEditorParameterGroup::StaticStruct() || PropertyClass == FMaterialInstanceBasePropertyOverrides::StaticStruct()) && MaterialEditorInstance->Parent && MaterialEditorInstance->SourceInstance )
1244   Вызывает MaterialEditorInstance->VisibleExpressions.Empty()
1245   Вызывает FMaterialEditorUtilities::GetVisibleMaterialParameters(MaterialEditorInstance->Parent->GetMaterial(), MaterialEditorInstance->SourceInstance, MaterialEditorInstance->VisibleExpressions)
1247   Вызывает UpdatePropertyWindow()
1250 Если (PropertyClass && (PropertyClass == UDEditorTextureParameterValue::StaticClass() || PropertyClass == UDEditorRuntimeVirtualTextureParameterValue::StaticClass()|| PropertyClass == UDEditorSparseVolumeTextureParameterValue::StaticClass()))
1255   Вызывает RefreshOnScreenTextureWarnings()
1258 Объявляет — const bool bRefreshStats = PropertyClass && ( PropertyClass == UDEditorStaticSwitchParameterValue::StaticClass() || PropertyClass == FMaterialInstanceBasePropertyOverrides::StaticStruct() );
1263 Если (bRefreshStats)
1266   Вызывает MaterialStatsManager->SignalMaterialChanged()
1270 Вызывает PreviewVC->RefreshViewport()
```

<a id="sym-1058485"></a>

## FMaterialInstanceEditor::RefreshPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1273 · function

```
void FMaterialInstanceEditor::RefreshPreviewAsset()
```

AST · строки 1273–1301

```
1275 Объявляет — UObject* PreviewAsset = MaterialEditorInstance->SourceInstance->PreviewMesh.TryLoad();
1276 Если (!PreviewAsset)
1280   Объявляет — UMaterialInterface* ParentMaterial = MaterialEditorInstance->SourceInstance->Parent;
1282   Записывает в PreviewAsset значение ParentMaterial != nullptr ? ParentMaterial->PreviewMesh.TryLoad() : nullptr
1284   Если (!PreviewAsset)
1287     Если (const UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get())
1289       Записывает в PreviewAsset значение MaterialEditorOptions->GetPreviewMesh()
1293   Объявляет — USceneThumbnailInfoWithPrimitive* ThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(MaterialEditorInstance->SourceInstance->ThumbnailInfo);
1294   Если (ThumbnailInfo)
1296     Вызывает ThumbnailInfo->PreviewMesh.Reset()
1300 Вызывает PreviewVC->SetPreviewAsset(PreviewAsset)
```

<a id="sym-1058486"></a>

## FMaterialInstanceEditor::PreSavePackage

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1303 · function

```
void FMaterialInstanceEditor::PreSavePackage(UPackage * Package,FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1303–1313

```
1306 Если (MaterialEditorInstance && MaterialEditorInstance->SourceInstance && MaterialEditorInstance->SourceInstance->GetOutermost() == Package && !MaterialEditorInstance->SourceInstance->HasTextureStreamingData())
1311   Вызывает FMaterialEditorUtilities::BuildTextureStreamingData(MaterialEditorInstance->SourceInstance)
```

<a id="sym-1058487"></a>

## FMaterialInstanceEditor::RebuildInheritanceList

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1315 · function

```
void FMaterialInstanceEditor::RebuildInheritanceList()
```

AST · строки 1315–1364

```
1317 Если (bIsFunctionPreviewMaterial)
1319   Вызывает FunctionParentList.Empty()
1322   Объявляет — UMaterialFunctionInstance* Current = MaterialFunctionOriginal;
1323   Объявляет — UMaterialFunctionInterface* Parent = Current->Parent;
1324   Цикл с условием — while (Parent)
1326     Вызывает FunctionParentList.Insert(Parent, 0)
1328     Записывает в Current значение Cast<UMaterialFunctionInstance>(Parent)
1329     Записывает в Parent значение Current ? ToRawPtr(Current->Parent) : nullptr
1332 Иначе
1334   Вызывает MaterialChildList.Empty()
1335   Вызывает MaterialParentList.Empty()
1338   Объявляет — UMaterialInstance* InstanceConstant = MaterialEditorInstance->SourceInstance;
1340   Если (InstanceConstant)
1342     Вызывает UMaterialEditingLibrary::GetChildInstances(InstanceConstant, MaterialChildList)
1345     Объявляет — UMaterialInterface* Parent = InstanceConstant->Parent;
1346     Цикл с условием — while(Parent && Parent != InstanceConstant)
1348       Вызывает MaterialParentList.Insert(Parent,0)
1351       Записывает в InstanceConstant значение Cast<UMaterialInstance>(Parent)
1353       Если (InstanceConstant)
1355         Записывает в Parent значение InstanceConstant->Parent
1357       Иначе
1359         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1058488"></a>

## FMaterialInstanceEditor::RebuildMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1366 · function

```
void FMaterialInstanceEditor::RebuildMaterialInstanceEditor()
```

AST с фрагментами · строки 1366–1378

```
1368 Если ( MaterialEditorInstance )
1370   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialEditingLibrary::RebuildMaterialInstanceEditors)
1372   Вызывает ReInitMaterialFunctionProxies()
1373   Вызывает MaterialEditorInstance->CopyBasePropertiesFromParent()
1374   Вызывает MaterialEditorInstance->RegenerateArrays()
1375   Вызывает RebuildInheritanceList()
1376   Вызывает UpdatePropertyWindow()
```

<a id="sym-1058489"></a>

## FMaterialInstanceEditor::DrawMessages

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1380 · function

```
void FMaterialInstanceEditor::DrawMessages(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 1380–1407

```
1382 Вызывает Canvas->PushAbsoluteTransform(FMatrix::Identity)
1383 Если ( MaterialEditorInstance->Parent && MaterialEditorInstance->SourceInstance && GAreScreenMessagesEnabled )
1385   Объявляет — const FMaterialResource* MaterialResource = MaterialEditorInstance->SourceInstance->GetMaterialResource(GMaxRHIShaderPlatform);
1386   Объявляет — UMaterial* BaseMaterial = MaterialEditorInstance->SourceInstance->GetMaterial();
1387   Объявляет — int32 DrawPositionY = 50;
1388   Если ( BaseMaterial && MaterialResource )
1390     Объявляет — constexpr int32 DrawPositionX = 5;
1392     Объявляет — ERHIFeatureLevel::Type FeatureLevel = MaterialResource->GetFeatureLevel();
1393     Объявляет — FString FeatureLevelName;
1394     Вызывает GetFeatureLevelName(FeatureLevel,FeatureLevelName)
1396     Объявляет — const TArray<FString>& CompileErrors = MaterialResource->GetCompileErrors();
1397     Цикл — for(int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
1399       Вызывает Canvas->DrawShadowedString(DrawPositionX, DrawPositionY, *FString::Printf(TEXT("[%s] %s"), *FeatureLevelName, *CompileErrors[ErrorIndex]), GEngine->GetTinyFont(), FLinearColor(1, 0, 0))
1400       Обновляет DrawPositionY операцией += с SpacingBetweenLines
1404   Вызывает DrawOnScreenMessages( Canvas, DrawPositionY )
1406 Вызывает Canvas->PopTransform()
```

<a id="sym-1058490"></a>

## FMaterialInstanceEditor::RefreshOnScreenTextureWarnings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1409 · function

```
void FMaterialInstanceEditor::RefreshOnScreenTextureWarnings()
```

AST с фрагментами · строки 1409–1565

```
1411 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialInstanceEditor::RefreshOnScreenTextureWarnings)
1413 Вызывает OnScreenMessages.Reset()
1415 Объявляет — const bool bValidateMaterials = CVarEnableTextureValidationInMaterialInstanceEditor.GetValueOnAnyThread();
1417 Если (bValidateMaterials && MaterialEditorInstance->SourceInstance)
1419   Объявляет — UMaterial* BaseMaterial = MaterialEditorInstance->SourceInstance->GetMaterial();
1420   Если (BaseMaterial)
1422     Объявляет — UEnum* SamplerTypeEnum = StaticEnum<EMaterialSamplerType>();
1423     Вызывает check(SamplerTypeEnum)
1424     Объявляет — UEnum* MaterialTypeEnum = StaticEnum<ERuntimeVirtualTextureMaterialType>();
1425     Вызывает check(MaterialTypeEnum)
1427     Объявляет — TMap<FGuid, TObjectPtr<UMaterialExpression>> MaterialGuids;
1428     Вызывает BaseMaterial->BuildExpressionParametersGuidsMap(MaterialGuids)
1430     Объявляет — const int32 GroupCount = MaterialEditorInstance->ParameterGroups.Num();
1431     Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupCount; ++GroupIndex)
1433       Объявляет — const FEditorParameterGroup& Group = MaterialEditorInstance->ParameterGroups[GroupIndex];
1434       Объявляет — const int32 ParameterCount = Group.Parameters.Num();
1435       Цикл — for (int32 ParameterIndex = 0; ParameterIndex < ParameterCount; ++ParameterIndex)
1437         Объявляет — UDEditorTextureParameterValue* TextureParameterValue = Cast<UDEditorTextureParameterValue>(Group.Parameters[ParameterIndex]);
1438         Если (TextureParameterValue && TextureParameterValue->ExpressionId.IsValid())
1440           Объявляет — UTexture* Texture = NULL;
1441           Вызывает MaterialEditorInstance->SourceInstance->GetTextureParameterValue(TextureParameterValue->ParameterInfo, Texture)
1442           Если (Texture)
1444             Объявляет — EMaterialSamplerType SamplerType = MaterialExpressionUtils::GetSamplerTypeForTexture(Texture);
1445             Объявляет — UMaterialExpressionTextureSampleParameter* Expression = nullptr;
1447             Объявляет — TObjectPtr<UMaterialExpression>* MapExpressions = MaterialGuids.Find(TextureParameterValue->ExpressionId);
1448             Если (MapExpressions)
1450               Записывает в Expression значение Cast<UMaterialExpressionTextureSampleParameter>(*MapExpressions)
1453             Объявляет — FString ErrorMessage;
1454             Если (Expression && !Expression->TextureIsValid(Texture, ErrorMessage))
1456               Вызывает OnScreenMessages.Emplace(FLinearColor(1, 0, 0), FString::Printf(TEXT("Error: %s has invalid texture %s: %s."), *TextureParameterValue->ParameterInfo.Name.ToString(), *Texture->GetPathName(), *ErrorMessage))
1462             Иначе
1464               Если (Expression && Expression->SamplerType != SamplerType)
1466                 Объявляет — FString SamplerTypeDisplayName = SamplerTypeEnum->GetDisplayNameTextByValue(Expression->SamplerType).ToString();
1467                 Вызывает OnScreenMessages.Emplace(FLinearColor(1, 1, 0), FString::Printf(TEXT("Warning: %s samples %s as %s."), *TextureParameterValue->ParameterInfo.Name.ToString(), *Texture->GetPathName(), *SamplerTypeDisplayName))
1473               Если (Expression && ((Expression->SamplerType == (EMaterialSamplerType)TC_Normalmap || Expression->SamplerType == (EMaterialSamplerType)TC_Masks) && Texture->SRGB))
1475                 Объявляет — FString SamplerTypeDisplayName = SamplerTypeEnum->GetDisplayNameTextByValue(Expression->SamplerType).ToString();
1476                 Вызывает OnScreenMessages.Emplace(FLinearColor(1, 1, 0), FString::Printf(TEXT("Warning: %s samples texture as '%s'. SRGB should be disabled for '%s'."), *TextureParameterValue->ParameterInfo.Name.ToString(), *SamplerTypeDisplayName, *Texture->GetPathName()))
1486         Объявляет — UDEditorRuntimeVirtualTextureParameterValue* RuntimeVirtualTextureParameterValue = Cast<UDEditorRuntimeVirtualTextureParameterValue>(Group.Parameters[ParameterIndex]);
1487         Если (RuntimeVirtualTextureParameterValue && RuntimeVirtualTextureParameterValue->ExpressionId.IsValid())
1489           Объявляет — URuntimeVirtualTexture* RuntimeVirtualTexture = NULL;
1490           Вызывает MaterialEditorInstance->SourceInstance->GetRuntimeVirtualTextureParameterValue(RuntimeVirtualTextureParameterValue->ParameterInfo, RuntimeVirtualTexture)
1491           Если (RuntimeVirtualTexture)
1493             Объявляет — UMaterialExpressionRuntimeVirtualTextureSampleParameter* Expression = nullptr;
1495             Объявляет — TObjectPtr<UMaterialExpression>* MapExpression = MaterialGuids.Find(RuntimeVirtualTextureParameterValue->ExpressionId);
1496             Если (MapExpression)
1498               Записывает в Expression значение Cast<UMaterialExpressionRuntimeVirtualTextureSampleParameter>(*MapExpression)
1501             Если (!Expression)
1503               Объявляет — const FText ExpressionNameText = FText::Format(LOCTEXT("MissingRVTExpression", "Warning: Runtime Virtual Texture Expression {0} not found."), FText::FromName(RuntimeVirtualTextureParameterValue->ParameterInfo.Name));
1504               Вызывает OnScreenMessages.Emplace(FLinearColor(1, 1, 0), ExpressionNameText.ToString())
1506             Если (Expression && Expression->MaterialType != RuntimeVirtualTexture->GetMaterialType())
1508               Объявляет — FString BaseMaterialTypeDisplayName = MaterialTypeEnum->GetDisplayNameTextByValue((int64)(Expression->MaterialType)).ToString();
1509               Объявляет — FString OverrideMaterialTypeDisplayName = MaterialTypeEnum->GetDisplayNameTextByValue((int64)(RuntimeVirtualTexture->GetMaterialType())).ToString();
1511               Вызывает OnScreenMessages.Emplace(FLinearColor(1, 1, 0), FText::Format(LOCTEXT("MismatchedRVTType", "Warning: '{0}' interprets the virtual texture as '{1}' not '{2}', {3}"), FText::FromName(RuntimeVirtualTextureParameterValue->ParameterInfo.Name), FText::FromString(BaseMaterialTypeDisplayName), FText::FromString(OverrideMaterialTypeDisplayName), FText::FromString(RuntimeVirtualTexture->GetPathName())).ToString())
1518             Если (Expression && Expression->bSinglePhysicalSpace != RuntimeVirtualTexture->GetSinglePhysicalSpace())
1520               Вызывает OnScreenMessages.Emplace(FLinearColor(1, 1, 0), FText::Format(LOCTEXT("VirtualTexturePagePackingWarning", "Warning: '{0}' interprets the virtual texture page table packing as {1} not {2}, {3}"), FText::FromName(RuntimeVirtualTextureParameterValue->ParameterInfo.Name), FText::FromString(RuntimeVirtualTexture->GetSinglePhysicalSpace() ? TEXT("true") : TEXT("false")), FText::FromString(Expression->bSinglePhysicalSpace ? TEXT("true") : TEXT("false")), FText::FromString(RuntimeVirtualTexture->GetPathName())).ToString())
1527             Если (Expression && Expression->bAdaptive != RuntimeVirtualTexture->GetAdaptivePageTable())
1529               Вызывает OnScreenMessages.Emplace(FLinearColor(1, 1, 0), FText::Format(LOCTEXT("VirtualTextureAdaptiveWarning", "Warning: '{0}' interprets the adaptive page table setting as {1} not {2}, {3}"), FText::FromName(RuntimeVirtualTextureParameterValue->ParameterInfo.Name), FText::FromString(RuntimeVirtualTexture->GetAdaptivePageTable() ? TEXT("true") : TEXT("false")), FText::FromString(Expression->bAdaptive ? TEXT("true") : TEXT("false")), FText::FromString(RuntimeVirtualTexture->GetPathName())).ToString())
1539         Объявляет — UDEditorSparseVolumeTextureParameterValue * SparseVolumeTextureParameterValue = Cast<UDEditorSparseVolumeTextureParameterValue>(Group.Parameters[ParameterIndex]);
1540         Если (SparseVolumeTextureParameterValue && SparseVolumeTextureParameterValue->ExpressionId.IsValid())
1542           Объявляет — USparseVolumeTexture* SparseVolumeTexture = NULL;
1543           Вызывает MaterialEditorInstance->SourceInstance->GetSparseVolumeTextureParameterValue(SparseVolumeTextureParameterValue->ParameterInfo, SparseVolumeTexture)
1544           Если (SparseVolumeTexture)
1546             Объявляет — UMaterialExpressionSparseVolumeTextureSampleParameter* Expression = nullptr;
1548             Объявляет — TObjectPtr<UMaterialExpression>* MapExpression = MaterialGuids.Find(SparseVolumeTextureParameterValue->ExpressionId);
1549             Если (MapExpression)
1551               Записывает в Expression значение Cast<UMaterialExpressionSparseVolumeTextureSampleParameter>(*MapExpression)
1554             Если (!Expression)
1556               Объявляет — const FText ExpressionNameText = FText::Format(LOCTEXT("MissingSVTExpression", "Warning: Sparse Volume Texture Expression {0} not found."), FText::FromName(SparseVolumeTextureParameterValue->ParameterInfo.Name));
1557               Вызывает OnScreenMessages.Emplace(FLinearColor(1, 1, 0), ExpressionNameText.ToString())
```

<a id="sym-1058491"></a>

## FMaterialInstanceEditor::DrawOnScreenMessages

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1572 · function

```
void FMaterialInstanceEditor::DrawOnScreenMessages(FCanvas * Canvas,int32 & DrawPositionY)
```

AST · строки 1572–1585

```
1574 Объявляет — UFont* FontToUse = GEngine->GetTinyFont();
1575 Перебор — for (const FOnScreenMessage& Message : OnScreenMessages)
1577   Вызывает Canvas->DrawShadowedString( 5, DrawPositionY, *Message.Message, FontToUse, Message.Color)
1583   Обновляет DrawPositionY операцией += с SpacingBetweenLines
```

<a id="sym-1058492"></a>

## FMaterialInstanceEditor::SetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1587 · function

```
bool FMaterialInstanceEditor::SetPreviewAsset(UObject * InAsset)
```

AST · строки 1587–1594

```
1589 Если (PreviewVC.IsValid())
1591   Возвращает PreviewVC->SetPreviewAsset(InAsset)
1593 Возвращает false
```

<a id="sym-1058493"></a>

## FMaterialInstanceEditor::SetPreviewAssetByName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1596 · function

```
bool FMaterialInstanceEditor::SetPreviewAssetByName(const TCHAR * InAssetName)
```

AST · строки 1596–1603

```
1598 Если (PreviewVC.IsValid())
1600   Возвращает PreviewVC->SetPreviewAssetByName(InAssetName)
1602 Возвращает false
```

<a id="sym-1058494"></a>

## FMaterialInstanceEditor::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1605 · function

```
void FMaterialInstanceEditor::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

AST · строки 1605–1611

```
1607 Если (PreviewVC.IsValid())
1609   Вызывает PreviewVC->SetPreviewMaterial(InMaterialInterface)
```

<a id="sym-1058495"></a>

## FMaterialInstanceEditor::GetShowHiddenParameters

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1613 · function

```
void FMaterialInstanceEditor::GetShowHiddenParameters(bool & bShowHiddenParameters)
```

Выполняет присваивание bShowHiddenParameters из bShowAllMaterialParameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1613–1616

```
1615 Записывает в bShowHiddenParameters значение bShowAllMaterialParameters
```

<a id="sym-1058496"></a>

## FMaterialInstanceEditor::Tick

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1618 · function

```
void FMaterialInstanceEditor::Tick(float DeltaTime)
```

AST · строки 1618–1640

```
1620 Вызывает MaterialStatsManager->SetMaterial(MaterialEditorInstance->SourceInstance)
1621 Вызывает MaterialStatsManager->Update()
1623 Если (NumShadersPillText.IsValid())
1626   Если (MaterialEditorInstance->SourceInstance->bHasStaticPermutationResource)
1628     Объявляет — EShaderPlatform Platform = GEditor->GetActiveShaderPlatform();
1629     Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(Platform))
1631       Записывает в Platform значение FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(Platform)
1633     Вызывает NumShadersPillText->SetText(MaterialStatsManager->GetShaderCountText(Platform, GetCachedScalabilityCVars().MaterialQualityLevel, 0))
1635   Иначе
1637     Вызывает NumShadersPillText->SetText(NSLOCTEXT("MaterialInstanceEditor", "NumShadersText", "Shaders: 0"))
```

<a id="sym-1058497"></a>

## FMaterialInstanceEditor::GetStatId

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1642 · function

```
TStatId FMaterialInstanceEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMaterialInstanceEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1642–1645

```
1644 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMaterialInstanceEditor, STATGROUP_Tickables)
```

<a id="sym-1058498"></a>

## FMaterialInstanceEditor::SaveAsset_Execute

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1647 · function

```
void FMaterialInstanceEditor::SaveAsset_Execute()
```

AST · строки 1647–1656

```
1649 Если (bIsFunctionPreviewMaterial && MaterialEditorInstance)
1651   Вызывает UE_LOGF(LogMaterialInstanceEditor, Log, "Saving and applying instance %ls", *GetEditingObjects()[0]->GetName())
1652   Вызывает MaterialEditorInstance->ApplySourceFunctionChanges()
1655 Вызывает IMaterialEditor::SaveAsset_Execute()
```

<a id="sym-1058499"></a>

## FMaterialInstanceEditor::SaveAssetAs_Execute

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1658 · function

```
void FMaterialInstanceEditor::SaveAssetAs_Execute()
```

AST · строки 1658–1667

```
1660 Если (bIsFunctionPreviewMaterial && MaterialEditorInstance)
1662   Вызывает UE_LOGF(LogMaterialInstanceEditor, Log, "Saving and applying instance %ls", *GetEditingObjects()[0]->GetName())
1663   Вызывает MaterialEditorInstance->ApplySourceFunctionChanges()
1666 Вызывает IMaterialEditor::SaveAssetAs_Execute()
```

<a id="sym-1058500"></a>

## FMaterialInstanceEditor::SaveSettings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1669 · function

```
void FMaterialInstanceEditor::SaveSettings()
```

AST · строки 1669–1677

```
1671 Вызывает GConfig->SetBool(TEXT("MaterialInstanceEditor"), TEXT("bDrawGrid"), PreviewVC->IsRealtime(), GEditorPerProjectIni)
1673 Если (UMaterialEditorOptions* MaterialEditorOptions = UMaterialEditorOptions::Get())
1675   Вызывает MaterialEditorOptions->SaveConfig()
```

<a id="sym-1058501"></a>

## FMaterialInstanceEditor::LoadSettings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1679 · function

```
void FMaterialInstanceEditor::LoadSettings()
```

AST · строки 1679–1691

```
1681 Объявляет — bool bRealtime=false;
1682 Вызывает GConfig->GetBool(TEXT("MaterialInstanceEditor"), TEXT("bDrawGrid"), bRealtime, GEditorPerProjectIni)
1684 Если (PreviewVC.IsValid())
1686   Если ( bRealtime )
1688     Вызывает PreviewVC->OnToggleRealtime()
```

<a id="sym-1058502"></a>

## FMaterialInstanceEditor::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1693 · function

```
void FMaterialInstanceEditor::OpenSelectedParentEditor(UMaterialInterface * InMaterialInterface)
```

AST · строки 1693–1713

```
1695 Вызывает ensure(InMaterialInterface)
1698 Если (InMaterialInterface && MaterialEditorInstance->SourceInstance!=InMaterialInterface)
1700   Если (InMaterialInterface->IsA(UMaterial::StaticClass()))
1703     Объявляет — UMaterial* Material = Cast<UMaterial>(InMaterialInterface);
1704     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Material)
1706   Иначе
1706     Если (InMaterialInterface->IsA(UMaterialInstance::StaticClass()))
1709       Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InMaterialInterface);
1710       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(MaterialInstance)
```

<a id="sym-1058503"></a>

## FMaterialInstanceEditor::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1715 · function

```
void FMaterialInstanceEditor::OpenSelectedParentEditor(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 1715–1734

```
1717 Вызывает ensure(InMaterialFunction)
1720 Если (InMaterialFunction && MaterialFunctionOriginal != InMaterialFunction)
1722   Если (InMaterialFunction->IsA(UMaterialFunctionInstance::StaticClass()))
1725     Объявляет — UMaterialFunctionInstance* FunctionInstance = Cast<UMaterialFunctionInstance>(InMaterialFunction);
1726     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(FunctionInstance)
1728   Иначе
1731     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InMaterialFunction)
```

<a id="sym-1058504"></a>

## FMaterialInstanceEditor::UpdatePropertyWindow

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1736 · function

```
void FMaterialInstanceEditor::UpdatePropertyWindow()
```

AST · строки 1736–1745

```
1738 Объявляет — TArray<UObject*> SelectedObjects;
1739 Вызывает SelectedObjects.Add( MaterialEditorInstance )
1740 Вызывает MaterialInstanceDetails->SetObjects( SelectedObjects, true )
1741 Если (MaterialLayersFunctionsInstance.IsValid())
1743   Вызывает MaterialLayersFunctionsInstance->SetEditorInstance(MaterialEditorInstance)
```

<a id="sym-1058505"></a>

## FMaterialInstanceEditor::GetSyncObject

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1747 · function

```
UObject * FMaterialInstanceEditor::GetSyncObject()
```

AST · строки 1747–1754

```
1749 Если (MaterialEditorInstance)
1751   Возвращает MaterialEditorInstance->SourceInstance
1753 Возвращает NULL
```

<a id="sym-1058506"></a>

## FMaterialInstanceEditor::ApproveSetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1756 · function

```
bool FMaterialInstanceEditor::ApproveSetPreviewAsset(UObject * InAsset)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1756–1760

```
1759 Возвращает true
```

<a id="sym-1058507"></a>

## FMaterialInstanceEditor::Refresh

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1762 · function

```
void FMaterialInstanceEditor::Refresh()
```

AST · строки 1762–1777

```
1764 Объявляет — int32 TempIndex;
1765 Объявляет — const bool bParentChanged = !MaterialParentList.Find( ToRawPtr(MaterialEditorInstance->Parent), TempIndex );
1767 Вызывает PreviewVC->RefreshViewport()
1769 Если ( bParentChanged )
1771   Вызывает RebuildInheritanceList()
1774 Вызывает UpdatePropertyWindow()
1776 Вызывает RefreshOnScreenTextureWarnings()
```

<a id="sym-1058508"></a>

## FMaterialInstanceEditor::PostUndo

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1779 · function

```
void FMaterialInstanceEditor::PostUndo(bool bSuccess)
```

AST · строки 1779–1784

```
1781 Вызывает MaterialEditorInstance->CopyToSourceInstance()
1782 Вызывает RefreshPreviewAsset()
1783 Вызывает Refresh()
```

<a id="sym-1058509"></a>

## FMaterialInstanceEditor::PostRedo

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1786 · function

```
void FMaterialInstanceEditor::PostRedo(bool bSuccess)
```

AST · строки 1786–1791

```
1788 Вызывает MaterialEditorInstance->CopyToSourceInstance()
1789 Вызывает RefreshPreviewAsset()
1790 Вызывает Refresh()
```

<a id="sym-1058510"></a>

## FMaterialInstanceEditor::NotifyExternalMaterialChange

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1793 · function

```
void FMaterialInstanceEditor::NotifyExternalMaterialChange()
```

AST · строки 1793–1797

```
1795 Вызывает MaterialStatsManager->SignalMaterialChanged()
1796 Вызывает Refresh()
```

<a id="sym-1058511"></a>

## FMaterialInstanceEditor::NotifyUserSceneTextureLoadOrUnload

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.cpp, строка 1799 · function

```
void FMaterialInstanceEditor::NotifyUserSceneTextureLoadOrUnload()
```

AST · строки 1799–1819

```
1801 Если (PreviewVC.IsValid() && PreviewVC->PreviewMaterial)
1803   Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(PreviewVC->PreviewMaterial);
1804   Если (MaterialInstance)
1806     Объявляет — UMaterial* BaseMaterial = MaterialInstance->GetMaterial();
1807     Если (BaseMaterial && BaseMaterial->IsPostProcessMaterial())
1809       Объявляет — FName Output = MaterialInstance->GetUserSceneTextureOutput(BaseMaterial);
1812       Если (!Output.IsNone() && Output != FName("SceneColor"))
1814         Вызывает FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials(MaterialInstance)
```

<a id="sym-1058512"></a>

## FMaterialInstanceEditor::RegisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 35 · prototype

```
void FMaterialInstanceEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058444)

<a id="sym-1058513"></a>

## FMaterialInstanceEditor::UnregisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 36 · prototype

```
void FMaterialInstanceEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058445)

<a id="sym-1058514"></a>

## FMaterialInstanceEditor::InitEditorForMaterial

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 39 · prototype

```
void FMaterialInstanceEditor::InitEditorForMaterial(UMaterialInstance * InMaterial)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058446)

Комментарий исходника

```
Initializes the editor to use a material. Should be the first thing called.
```

<a id="sym-1058515"></a>

## FMaterialInstanceEditor::InitEditorForMaterialFunction

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 42 · prototype

```
void FMaterialInstanceEditor::InitEditorForMaterialFunction(UMaterialFunctionInstance * InMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058447)

Комментарий исходника

```
Initializes the editor to use a material function. Should be the first thing called.
```

<a id="sym-1058516"></a>

## FMaterialInstanceEditor::InitMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 51 · prototype

```
void FMaterialInstanceEditor::InitMaterialInstanceEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058448)

Комментарий исходника

```
Edits the specified material instance object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit			The material instance to edit
```

<a id="sym-1058517"></a>

## FMaterialInstanceEditor::FMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 53 · prototype

```
FMaterialInstanceEditor::FMaterialInstanceEditor()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058450)

<a id="sym-1058518"></a>

## FMaterialInstanceEditor::~FMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 55 · prototype

```
FMaterialInstanceEditor::~FMaterialInstanceEditor()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058451)

<a id="sym-1058519"></a>

## FMaterialInstanceEditor::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 58 · prototype

```
void FMaterialInstanceEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058452)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1058520"></a>

## FMaterialInstanceEditor::GetReferencerName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 59 · function

```
FString FMaterialInstanceEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMaterialInstanceEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("FMaterialInstanceEditor")
```

<a id="sym-1058521"></a>

## FMaterialInstanceEditor::GetToolkitFName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 65 · prototype

```
FName FMaterialInstanceEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058476)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1058522"></a>

## FMaterialInstanceEditor::GetBaseToolkitName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 66 · prototype

```
FText FMaterialInstanceEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058477)

<a id="sym-1058523"></a>

## FMaterialInstanceEditor::GetToolkitName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 67 · prototype

```
FText FMaterialInstanceEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058478)

<a id="sym-1058524"></a>

## FMaterialInstanceEditor::GetToolkitToolTipText

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 68 · prototype

```
FText FMaterialInstanceEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058479)

<a id="sym-1058525"></a>

## FMaterialInstanceEditor::GetWorldCentricTabPrefix

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 69 · prototype

```
FString FMaterialInstanceEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058480)

<a id="sym-1058526"></a>

## FMaterialInstanceEditor::InitToolMenuContext

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 70 · prototype

```
void FMaterialInstanceEditor::InitToolMenuContext(struct FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058466)

<a id="sym-1058527"></a>

## FMaterialInstanceEditor::GetWorldCentricTabColorScale

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 73 · prototype

```
FLinearColor FMaterialInstanceEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058481)

Комментарий исходника

```
@return Returns the color and opacity to use for the color that appears behind the tab text for this toolkit's tab in world-centric mode.
```

<a id="sym-1058528"></a>

## FMaterialInstanceEditor::GetMaterialInterface

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 76 · prototype

```
UMaterialInterface * FMaterialInstanceEditor::GetMaterialInterface() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058482)

Комментарий исходника

```
The material instance applied to the preview mesh.
```

<a id="sym-1058529"></a>

## FMaterialInstanceEditor::NotifyPreChange

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 79 · prototype

```
void FMaterialInstanceEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058483)

Комментарий исходника

```
Pre edit change notify for properties.
```

<a id="sym-1058530"></a>

## FMaterialInstanceEditor::NotifyPostChange

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 82 · prototype

```
void FMaterialInstanceEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058484)

Комментарий исходника

```
Post edit change notify for properties.
```

<a id="sym-1058531"></a>

## FMaterialInstanceEditor::PreSavePackage

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 84 · prototype

```
void FMaterialInstanceEditor::PreSavePackage(UPackage * Obj,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058486)

<a id="sym-1058532"></a>

## FMaterialInstanceEditor::RebuildInheritanceList

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 87 · prototype

```
void FMaterialInstanceEditor::RebuildInheritanceList()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058487)

Комментарий исходника

```
Rebuilds the inheritance list for this material instance.
```

<a id="sym-1058533"></a>

## FMaterialInstanceEditor::RebuildMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 90 · prototype

```
void FMaterialInstanceEditor::RebuildMaterialInstanceEditor()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058488)

Комментарий исходника

```
Rebuilds the editor when the original material changes
```

<a id="sym-1058534"></a>

## FMaterialInstanceEditor::DrawMessages

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 95 · prototype

```
void FMaterialInstanceEditor::DrawMessages(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058489)

Комментарий исходника

```
Draws messages on the specified viewport and canvas.
```

<a id="sym-1058535"></a>

## FMaterialInstanceEditor::DrawOnScreenMessages

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 102 · prototype

```
void FMaterialInstanceEditor::DrawOnScreenMessages(FCanvas * Canvas,int32 & DrawPositionY)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058491)

Комментарий исходника

```
Draws generic on screen messages.
@param Canvas - The canvas on which to draw.
@param DrawPositionY - The Y position at which to draw. Upon return contains the Y value following the last line of text drawn.
```

<a id="sym-1058536"></a>

## FMaterialInstanceEditor::SetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 105 · prototype

```
bool FMaterialInstanceEditor::SetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058492)

Комментарий исходника

```
Passes instructions to the preview viewport
```

<a id="sym-1058537"></a>

## FMaterialInstanceEditor::SetPreviewAssetByName

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 106 · prototype

```
bool FMaterialInstanceEditor::SetPreviewAssetByName(const TCHAR * InMeshName)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058493)

<a id="sym-1058538"></a>

## FMaterialInstanceEditor::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 107 · prototype

```
void FMaterialInstanceEditor::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058494)

<a id="sym-1058539"></a>

## FMaterialInstanceEditor::GetShowHiddenParameters

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 110 · prototype

```
void FMaterialInstanceEditor::GetShowHiddenParameters(bool & bShowHiddenParameters)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058495)

Комментарий исходника

```
Returns true if hidden parameters should be shown
```

<a id="sym-1058540"></a>

## FMaterialInstanceEditor::GetMenuExtensibilityManager

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 113 · function

```
TSharedPtr<FExtensibilityManager> FMaterialInstanceEditor::GetMenuExtensibilityManager()
```

AST · строки 113–113

```
113 Возвращает MenuExtensibilityManager
```

<a id="sym-1058541"></a>

## FMaterialInstanceEditor::GetToolBarExtensibilityManager

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 114 · function

```
TSharedPtr<FExtensibilityManager> FMaterialInstanceEditor::GetToolBarExtensibilityManager()
```

AST · строки 114–114

```
114 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1058542"></a>

## FMaterialInstanceEditor::Tick

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 116 · prototype

```
void FMaterialInstanceEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058496)

<a id="sym-1058543"></a>

## FMaterialInstanceEditor::GetStatId

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 117 · prototype

```
TStatId FMaterialInstanceEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058497)

<a id="sym-1058544"></a>

## FMaterialInstanceEditor::NotifyExternalMaterialChange

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 120 · prototype

```
void FMaterialInstanceEditor::NotifyExternalMaterialChange()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058510)

Комментарий исходника

```
call this to notify the editor that the edited material changed from outside
```

<a id="sym-1058545"></a>

## FMaterialInstanceEditor::MakeAssetReferenceFilter

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 123 · prototype

```
TSharedPtr<IAssetReferenceFilter> FMaterialInstanceEditor::MakeAssetReferenceFilter() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058468)

Комментарий исходника

```
IMaterial Editor Interface
```

<a id="sym-1058546"></a>

## FMaterialInstanceEditor::GenerateInheritanceMenu

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 124 · prototype

```
void FMaterialInstanceEditor::GenerateInheritanceMenu(class UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058469)

<a id="sym-1058547"></a>

## FMaterialInstanceEditor::RefreshPreviewViewport

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 126 · prototype

```
void FMaterialInstanceEditor::RefreshPreviewViewport()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058470)

<a id="sym-1058548"></a>

## FMaterialInstanceEditor::Refresh

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 129 · prototype

```
void FMaterialInstanceEditor::Refresh()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058507)

Комментарий исходника

```
Refresh the viewport and property window
```

<a id="sym-1058549"></a>

## FMaterialInstanceEditor::IsDestructing

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 131 · function

```
bool FMaterialInstanceEditor::IsDestructing() const
```

AST · строки 131–131

```
131 Возвращает bDestructing
```

<a id="sym-1058550"></a>

## FMaterialInstanceEditor::SaveAsset_Execute

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 135 · prototype

```
void FMaterialInstanceEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058498)

Комментарий исходника

```
~ FAssetEditorToolkit interface
```

<a id="sym-1058551"></a>

## FMaterialInstanceEditor::SaveAssetAs_Execute

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 136 · prototype

```
void FMaterialInstanceEditor::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058499)

<a id="sym-1058552"></a>

## FMaterialInstanceEditor::OnRequestClose

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 137 · prototype

```
bool FMaterialInstanceEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058457)

<a id="sym-1058553"></a>

## FMaterialInstanceEditor::SaveSettings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 140 · prototype

```
void FMaterialInstanceEditor::SaveSettings()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058500)

Комментарий исходника

```
Saves editor settings.
```

<a id="sym-1058554"></a>

## FMaterialInstanceEditor::LoadSettings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 143 · prototype

```
void FMaterialInstanceEditor::LoadSettings()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058501)

Комментарий исходника

```
Loads editor settings.
```

<a id="sym-1058555"></a>

## FMaterialInstanceEditor::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 146 · prototype

```
void FMaterialInstanceEditor::OpenSelectedParentEditor(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058502)

Комментарий исходника

```
Opens the editor for the selected parent.
```

<a id="sym-1058556"></a>

## FMaterialInstanceEditor::OpenSelectedParentEditor

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 147 · prototype

```
void FMaterialInstanceEditor::OpenSelectedParentEditor(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058503)

<a id="sym-1058557"></a>

## FMaterialInstanceEditor::UpdatePropertyWindow

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 150 · prototype

```
void FMaterialInstanceEditor::UpdatePropertyWindow()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058504)

Комментарий исходника

```
Updated the properties pane
```

<a id="sym-1058558"></a>

## FMaterialInstanceEditor::GetSyncObject

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 152 · prototype

```
UObject * FMaterialInstanceEditor::GetSyncObject()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058505)

<a id="sym-1058559"></a>

## FMaterialInstanceEditor::BindCommands

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 156 · prototype

```
void FMaterialInstanceEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058453)

Комментарий исходника

```
Binds our UI commands to delegates
```

<a id="sym-1058560"></a>

## FMaterialInstanceEditor::OnApply

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 159 · prototype

```
void FMaterialInstanceEditor::OnApply()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058454)

Комментарий исходника

```
Command for the apply button
```

<a id="sym-1058561"></a>

## FMaterialInstanceEditor::OnApplyEnabled

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 160 · prototype

```
bool FMaterialInstanceEditor::OnApplyEnabled() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058455)

<a id="sym-1058562"></a>

## FMaterialInstanceEditor::OnApplyVisible

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 161 · prototype

```
bool FMaterialInstanceEditor::OnApplyVisible() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058456)

<a id="sym-1058563"></a>

## FMaterialInstanceEditor::ToggleShowAllMaterialParameters

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 165 · prototype

```
void FMaterialInstanceEditor::ToggleShowAllMaterialParameters()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058458)

Комментарий исходника

```
Commands for the ShowAllMaterialParametersEnabled button
```

<a id="sym-1058564"></a>

## FMaterialInstanceEditor::IsShowAllMaterialParametersChecked

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 166 · prototype

```
bool FMaterialInstanceEditor::IsShowAllMaterialParametersChecked() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058459)

<a id="sym-1058565"></a>

## FMaterialInstanceEditor::CreateInternalWidgets

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 169 · prototype

```
void FMaterialInstanceEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058460)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1058566"></a>

## FMaterialInstanceEditor::FilterOverriddenProperties

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 172 · prototype

```
void FMaterialInstanceEditor::FilterOverriddenProperties()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058462)

Комментарий исходника

```
Delegate for overriding Show Modified to Show Overridden instead
```

<a id="sym-1058567"></a>

## FMaterialInstanceEditor::UpdatePreviewViewportsVisibility

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 175 · prototype

```
void FMaterialInstanceEditor::UpdatePreviewViewportsVisibility()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058463)

Комментарий исходника

```
Updates the 3D and UI preview viewport visibility based on material domain
```

<a id="sym-1058568"></a>

## FMaterialInstanceEditor::RegisterToolBar

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 177 · prototype

```
void FMaterialInstanceEditor::RegisterToolBar()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058464)

<a id="sym-1058569"></a>

## FMaterialInstanceEditor::ExtendToolbar

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 179 · prototype

```
void FMaterialInstanceEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058467)

Комментарий исходника

```
Builds the toolbar widget for the material editor
```

<a id="sym-1058570"></a>

## FMaterialInstanceEditor::ReInitMaterialFunctionProxies

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 182 · prototype

```
void FMaterialInstanceEditor::ReInitMaterialFunctionProxies()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058449)

Комментарий исходника

```
If re-initializing for a material function instance re-generate the proxy materials
```

<a id="sym-1058571"></a>

## FMaterialInstanceEditor::ApproveSetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 185 · prototype

```
bool FMaterialInstanceEditor::ApproveSetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058506)

Комментарий исходника

```
~ Begin IMaterialEditor Interface
```

<a id="sym-1058572"></a>

## FMaterialInstanceEditor::SpawnTab_Preview

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 188 · prototype

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058471)

Комментарий исходника

```
Spawns the preview tab
```

<a id="sym-1058573"></a>

## FMaterialInstanceEditor::SpawnTab_Properties

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 191 · prototype

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058472)

Комментарий исходника

```
Spawns the properties tab
```

<a id="sym-1058574"></a>

## FMaterialInstanceEditor::SpawnTab_LayerProperties

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 194 · prototype

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_LayerProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058473)

Комментарий исходника

```
Spawns the properties tab
```

<a id="sym-1058575"></a>

## FMaterialInstanceEditor::SpawnTab_PreviewSettings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 197 · prototype

```
TSharedRef<SDockTab> FMaterialInstanceEditor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058474)

Комментарий исходника

```
Spawns the advanced preview settings tab
```

<a id="sym-1058576"></a>

## FMaterialInstanceEditor::AddToSpawnedToolPanels

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 200 · prototype

```
void FMaterialInstanceEditor::AddToSpawnedToolPanels(const FName & TabIdentifier,const TSharedRef<SDockTab> & SpawnedTab)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058475)

Комментарий исходника

```
Caches the specified tab for later retrieval
```

<a id="sym-1058577"></a>

## FMaterialInstanceEditor::RefreshPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 203 · prototype

```
void FMaterialInstanceEditor::RefreshPreviewAsset()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058485)

Комментарий исходника

```
Refreshes the preview asset
```

<a id="sym-1058578"></a>

## FMaterialInstanceEditor::RefreshOnScreenTextureWarnings

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 205 · prototype

```
void FMaterialInstanceEditor::RefreshOnScreenTextureWarnings()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058490)

<a id="sym-1058579"></a>

## FMaterialInstanceEditor::PostUndo

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 208 · prototype

```
void FMaterialInstanceEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058508)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1058580"></a>

## FMaterialInstanceEditor::PostRedo

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 209 · prototype

```
void FMaterialInstanceEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058509)

<a id="sym-1058581"></a>

## FMaterialInstanceEditor::NotifyUserSceneTextureLoadOrUnload

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 213 · prototype

```
void FMaterialInstanceEditor::NotifyUserSceneTextureLoadOrUnload()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058511)

Комментарий исходника

```
Called to notify other material editors when a post process material with a UserSceneTexture output is loaded or unloaded, as the material may be used in their preview
```

<a id="sym-1058582"></a>

## FMaterialInstanceEditor::FOnScreenMessage::FOnScreenMessage

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 218 · prototype

```
FMaterialInstanceEditor::FOnScreenMessage::FOnScreenMessage()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1058583"></a>

## FMaterialInstanceEditor::FOnScreenMessage::FOnScreenMessage

Source/Editor/MaterialEditor/Private/MaterialInstanceEditor.h, строка 219 · function

```
FMaterialInstanceEditor::FOnScreenMessage::FOnScreenMessage(const FLinearColor & InColor,const FString & InMessage)
```

AST · строки 219–219

```
219 Инициализирует — : Message(InMessage), Color(InColor)
219 Пустое тело функции.
```

<a id="sym-1058584"></a>

## FMaterialLayersFunctionsCustomization::FMaterialLayersFunctionsCustomization

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 37 · function

```
FMaterialLayersFunctionsCustomization::FMaterialLayersFunctionsCustomization(const TSharedPtr<class IPropertyHandle> & StructPropertyHandle,const class IDetailLayoutBuilder * InDetailLayout)
```

AST · строки 37–78

```
40 Записывает в SavedStructPropertyHandle значение ConstCastSharedPtr<IPropertyHandle>(StructPropertyHandle)
41 Записывает в SavedLayoutBuilder значение const_cast<IDetailLayoutBuilder*>(InDetailLayout)
42 Записывает в PropertyUtilities значение SavedLayoutBuilder->GetPropertyUtilities()
43 Объявляет — TArray<void*> StructPtrs;
44 Вызывает SavedStructPropertyHandle->AccessRawData(StructPtrs)
45 Объявляет — auto It = StructPtrs.CreateConstIterator();
46 Записывает в MaterialLayersFunctions значение reinterpret_cast<FMaterialLayersFunctions*>(*It)
48 Объявляет — FSimpleDelegate RebuildChildrenDelegate = FSimpleDelegate::CreateRaw(this, &FMaterialLayersFunctionsCustomization::RebuildChildren);
49 Записывает в LayerHandle значение SavedStructPropertyHandle->GetChildHandle("Layers").ToSharedRef()
50 Записывает в BlendHandle значение SavedStructPropertyHandle->GetChildHandle("Blends").ToSharedRef()
53 Вызывает LayerHandle->AsArray()->SetOnNumElementsChanged(RebuildChildrenDelegate)
54 Вызывает BlendHandle->AsArray()->SetOnNumElementsChanged(RebuildChildrenDelegate)
56 Ветка препроцессора — #if WITH_EDITOR
58   Если (MaterialLayersFunctions)
60     Если (MaterialLayersFunctions->Layers.Num() != MaterialLayersFunctions->EditorOnly.RestrictToLayerRelatives.Num())
62       Объявляет — int32 OriginalSize = MaterialLayersFunctions->EditorOnly.RestrictToLayerRelatives.Num();
63       Цикл — for (int32 LayerIt = 0; LayerIt < MaterialLayersFunctions->Layers.Num() - OriginalSize; LayerIt++)
65         Вызывает MaterialLayersFunctions->EditorOnly.RestrictToLayerRelatives.Add(false)
68     Если (MaterialLayersFunctions->Blends.Num() != MaterialLayersFunctions->EditorOnly.RestrictToBlendRelatives.Num())
70       Объявляет — int32 OriginalSize = MaterialLayersFunctions->EditorOnly.RestrictToBlendRelatives.Num();
71       Цикл — for (int32 BlendIt = 0; BlendIt < MaterialLayersFunctions->Blends.Num() - OriginalSize; BlendIt++)
73         Вызывает MaterialLayersFunctions->EditorOnly.RestrictToBlendRelatives.Add(false)
```

<a id="sym-1058585"></a>

## FMaterialLayersFunctionsCustomization::ResetToDefault

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 80 · function

```
void FMaterialLayersFunctionsCustomization::ResetToDefault()
```

AST · строки 80–89

```
82 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetMaterialLayersFunctions", "Reset all Layers and Blends"));
83 Вызывает SavedStructPropertyHandle->NotifyPreChange()
84 Записывает в *MaterialLayersFunctions значение FMaterialLayersFunctions()
85 Вызывает SavedStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
88 Вызывает SavedLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-1058586"></a>

## FMaterialLayersFunctionsCustomization::IsResetToDefaultVisible

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 91 · function

```
bool FMaterialLayersFunctionsCustomization::IsResetToDefaultVisible() const
```

AST · строки 91–103

```
93 Объявляет — FString DisplayString = TEXT("None");
94 Если (MaterialLayersFunctions->Layers[0] != nullptr)
96   Вызывает MaterialLayersFunctions->Layers[0]->GetName(DisplayString)
101 Возвращает (MaterialLayersFunctions->Layers.Num() != 1) || (MaterialLayersFunctions->Layers.Num() == 1 && DisplayString != TEXT("None"))
```

<a id="sym-1058587"></a>

## FMaterialLayersFunctionsCustomization::RebuildChildren

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 105 · function

```
void FMaterialLayersFunctionsCustomization::RebuildChildren()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-1058588"></a>

## FMaterialLayersFunctionsCustomization::GenerateHeaderRowContent

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 110 · function

```
void FMaterialLayersFunctionsCustomization::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 110–144

```
112 Объявляет — TAttribute<bool>::FGetter IsResetButtonEnabledDelegate = TAttribute<bool>::FGetter::CreateSP(this, &FMaterialLayersFunctionsCustomization::IsResetToDefaultVisible);
113 Объявляет — TAttribute<bool> IsEnabledAttribute = TAttribute<bool>::Create(IsResetButtonEnabledDelegate);
115 Операция — NodeRow .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3.0f)) [ SavedStructPropertyHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakeResetButton(FSimpleDelegate::CreateSP(this, &FMaterialLayersFunctionsCustomization::ResetToDefault), FText(), IsEnabledAttribute) ] ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Top) [ PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSP(this, &FMaterialLayersFunctionsCustomization::AddLayer)) ] ]
```

<a id="sym-1058589"></a>

## FMaterialLayersFunctionsCustomization::GenerateChildContent

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 146 · function

```
void FMaterialLayersFunctionsCustomization::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 146–239

```
148 Объявляет — uint32 LayerChildren;
149 Вызывает LayerHandle->GetNumChildren(LayerChildren)
150 Объявляет — uint32 BlendChildren;
151 Вызывает BlendHandle->GetNumChildren(BlendChildren)
152 Объявляет — TSharedRef<SWidget> RemoveWidget = SNullWidget::NullWidget;
153 Объявляет — FText GroupName = MaterialLayersFunctions->GetLayerName(LayerChildren - 1);
154 Объявляет — FName GroupFName = FName(*(GroupName.ToString()));
156 Объявляет — IDetailGroup& Group = ChildrenBuilder.AddGroup(GroupFName, GroupName);
160 Вызывает DetailGroups.Add(&Group)
161 Объявляет — FDetailWidgetRow& NewLayerRow = Group.AddWidgetRow();
162 Объявляет — TSharedRef<class FMaterialLayerFunctionElement> LayerLayout = MakeShareable(new FMaterialLayerFunctionElement(this, LayerHandle->AsArray()->GetElement(LayerChildren - 1), EMaterialLayerRowType::Layer));
163 Вызывает LayerLayout->GenerateHeaderRowContent(NewLayerRow)
164 Если (BlendChildren > 0)
166   Записывает в RemoveWidget значение PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(this, &FMaterialLayersFunctionsCustomization::RemoveLayer, (int32)LayerChildren - 1))
167   Операция — Group.HeaderRow() .NameContent() [ SNew(SInlineEditableTextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FMaterialLayersFunctionsCustomization::GetLayerName, (int32)LayerChildren - 1))) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FMaterialLayersFunctionsCustomization::OnNameChanged, (int32)LayerChildren-1)) .Font(FAppStyle::GetFontStyle(TEXT("MaterialEditor.Layers.EditableFont"))) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() [ RemoveWidget ] ]
192 Если (BlendChildren > 0 && LayerChildren > BlendChildren)
194   Цикл — for (int32 Counter = BlendChildren - 1; Counter >= 0; Counter--)
196     Объявляет — FDetailWidgetRow& NewBlendRow = DetailGroups.Last()->AddWidgetRow();
197     Объявляет — TSharedRef<class FMaterialLayerFunctionElement> BlendLayout = MakeShareable(new FMaterialLayerFunctionElement(this, BlendHandle->AsArray()->GetElement(Counter), EMaterialLayerRowType::Blend));
198     Вызывает BlendLayout->GenerateHeaderRowContent(NewBlendRow)
199     Записывает в GroupName значение MaterialLayersFunctions->GetLayerName(Counter)
200     Записывает в GroupFName значение FName(*(GroupName.ToString()))
201     Объявляет — IDetailGroup& NewGroup = ChildrenBuilder.AddGroup(GroupFName, GroupName);
202     Вызывает DetailGroups.Add(&NewGroup)
204     Если (Counter > 0)
206       Записывает в RemoveWidget значение PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate::CreateSP(this, &FMaterialLayersFunctionsCustomization::RemoveLayer, Counter))
208       Операция — NewGroup.HeaderRow() .NameContent() [ SNew(SInlineEditableTextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FMaterialLayersFunctionsCustomization::GetLayerName, Counter))) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &FMaterialLayersFunctionsCustomization::OnNameChanged, Counter)) .Font(FAppStyle::GetFontStyle(TEXT("MaterialEditor.Layers.EditableFont"))) ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() [ RemoveWidget ] ]
233     Объявляет — FDetailWidgetRow& NextLayerRow = DetailGroups.Last()->AddWidgetRow();
234     Записывает в LayerLayout значение MakeShareable(new FMaterialLayerFunctionElement(this, LayerHandle->AsArray()->GetElement(Counter), EMaterialLayerRowType::Layer))
235     Вызывает LayerLayout->GenerateHeaderRowContent(NextLayerRow)
```

<a id="sym-1058590"></a>

## FMaterialLayersFunctionsCustomization::GetLayerName

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 244 · function

```
FText FMaterialLayersFunctionsCustomization::GetLayerName(int32 Counter) const
```

Возвращает результат MaterialLayersFunctions->GetLayerName с аргументами Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает MaterialLayersFunctions->GetLayerName(Counter)
```

<a id="sym-1058591"></a>

## FMaterialLayersFunctionsCustomization::OnNameChanged

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 249 · function

```
void FMaterialLayersFunctionsCustomization::OnNameChanged(const FText & InText,ETextCommit::Type CommitInfo,int32 Counter)
```

AST · строки 249–255

```
251 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenamedSection", "Renamed layer and blend section"));
252 Вызывает SavedStructPropertyHandle->NotifyPreChange()
253 Записывает в MaterialLayersFunctions->EditorOnly.LayerNames[Counter] значение InText
254 Вызывает SavedStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1058592"></a>

## FMaterialLayersFunctionsCustomization::GetLayerAssetPath

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 258 · function

```
FString FMaterialLayersFunctionsCustomization::GetLayerAssetPath(FMaterialParameterInfo InInfo) const
```

AST · строки 258–270

```
260 Объявляет — FString AssetPath;
261 Если (InInfo.Association == EMaterialParameterAssociation::BlendParameter && MaterialLayersFunctions->Blends.IsValidIndex(InInfo.Index))
263   Записывает в AssetPath значение MaterialLayersFunctions->Blends[InInfo.Index]->GetPathName()
265 Иначе
265   Если (InInfo.Association == EMaterialParameterAssociation::LayerParameter && MaterialLayersFunctions->Layers.IsValidIndex(InInfo.Index))
267     Записывает в AssetPath значение MaterialLayersFunctions->Layers[InInfo.Index]->GetPathName()
269 Возвращает AssetPath
```

<a id="sym-1058593"></a>

## FMaterialLayersFunctionsCustomization::AddLayer

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 272 · function

```
void FMaterialLayersFunctionsCustomization::AddLayer()
```

AST · строки 272–278

```
274 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddLayerAndBlend", "Add a new Layer and a Blend into it"));
275 Вызывает SavedStructPropertyHandle->NotifyPreChange()
276 Вызывает MaterialLayersFunctions->AppendBlendedLayer()
277 Вызывает SavedStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-1058594"></a>

## FMaterialLayersFunctionsCustomization::RemoveLayer

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 280 · function

```
void FMaterialLayersFunctionsCustomization::RemoveLayer(int32 Index)
```

AST · строки 280–286

```
282 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveLayerAndBlend", "Remove a Layer and the attached Blend"));
283 Вызывает SavedStructPropertyHandle->NotifyPreChange()
284 Вызывает MaterialLayersFunctions->RemoveBlendedLayerAt(Index)
285 Вызывает SavedStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayRemove)
```

<a id="sym-1058595"></a>

## FMaterialLayersFunctionsCustomization::RefreshOnAssetChange

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 289 · function

```
void FMaterialLayersFunctionsCustomization::RefreshOnAssetChange(const struct FAssetData & InAssetData,int32 Index,EMaterialParameterAssociation MaterialType)
```

AST · строки 289–299

```
291 Вызывает FMaterialPropertyHelpers::OnMaterialLayerAssetChanged(InAssetData, Index, MaterialType, SavedStructPropertyHandle, MaterialLayersFunctions)
293 Если (Index == 0 && MaterialType == EMaterialParameterAssociation::LayerParameter)
296   Вызывает SavedLayoutBuilder->ForceRefreshDetails()
298 Вызывает RebuildChildren()
```

<a id="sym-1058596"></a>

## FMaterialLayerFunctionElement::FMaterialLayerFunctionElement

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 301 · function

```
FMaterialLayerFunctionElement::FMaterialLayerFunctionElement(FMaterialLayersFunctionsCustomization * InCustomization,TWeakPtr<IPropertyHandle> InPropertyHandle,EMaterialLayerRowType InRowType)
```

AST · строки 301–310

```
303 Записывает в ParentCustomization значение InCustomization
304 Записывает в RowPropertyHandle значение InPropertyHandle.Pin()
305 Записывает в RowType значение InRowType
306 Если (InRowType == EMaterialLayerRowType::Layer)
308   Вызывает RowPropertyHandle->GetProperty()->SetMetaData(FName(TEXT("DisplayThumbnail")), TEXT("true"))
```

<a id="sym-1058597"></a>

## FMaterialLayerFunctionElement::ResetLayerAssetToDefault

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 313 · function

```
void FMaterialLayerFunctionElement::ResetLayerAssetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,TSharedPtr<IPropertyHandle> InPropertyHandle,FMaterialLayersFunctionsCustomization * InCustomization,int32 InIndex,EMaterialLayerRowType MaterialType)
```

AST · строки 313–334

```
315 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetLayerOrBlend", "Reset Layer/Blend Value"));
316 Вызывает InPropertyHandle->NotifyPreChange()
318 Выбор ветви — switch (MaterialType)
320   Ветка EMaterialLayerRowType::Layer
322     Записывает в InCustomization->GetMaterialLayersFunctions()->Layers[InIndex] значение nullptr
323     Выходит из ближайшего цикла или switch — break;
325   Ветка EMaterialLayerRowType::Blend
327     Записывает в InCustomization->GetMaterialLayersFunctions()->Blends[InIndex] значение nullptr
328     Выходит из ближайшего цикла или switch — break;
332 Вызывает InPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
333 Вызывает InCustomization->RebuildChildren()
```

<a id="sym-1058598"></a>

## FMaterialLayerFunctionElement::CanResetLayerAssetToDefault

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 336 · function

```
bool FMaterialLayerFunctionElement::CanResetLayerAssetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,TSharedPtr<IPropertyHandle> InPropertyHandle,FMaterialLayersFunctionsCustomization * InCustomization,int32 InIndex,EMaterialLayerRowType MaterialType)
```

AST · строки 336–359

```
338 Объявляет — UObject* StoredObject = nullptr;
339 Выбор ветви — switch (MaterialType)
341   Ветка EMaterialLayerRowType::Layer
343     Если (InCustomization->GetMaterialLayersFunctions()->Layers.IsValidIndex(InIndex))
345       Записывает в StoredObject значение InCustomization->GetMaterialLayersFunctions()->Layers[InIndex]
347     Выходит из ближайшего цикла или switch — break;
349   Ветка EMaterialLayerRowType::Blend
351     Если (InCustomization->GetMaterialLayersFunctions()->Blends.IsValidIndex(InIndex))
353       Записывает в StoredObject значение InCustomization->GetMaterialLayersFunctions()->Blends[InIndex]
355     Выходит из ближайшего цикла или switch — break;
358 Возвращает StoredObject != nullptr
```

<a id="sym-1058599"></a>

## FMaterialLayerFunctionElement::GenerateHeaderRowContent

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.cpp, строка 361 · function

```
void FMaterialLayerFunctionElement::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 361–455

```
363 Записывает в Index значение 0
364 Объявляет — FText DisplayText = FText();
365 Если (RowPropertyHandle.IsValid())
367   Записывает в Index значение FCString::Atoi(*(RowPropertyHandle.Get()->GetPropertyDisplayName().ToString()))
369 Выбор ветви — switch (RowType)
371   Ветка EMaterialLayerRowType::Layer
373     Записывает в DisplayText значение FText(LOCTEXT("LayerAsset", "Layer Asset"))
375     Выходит из ближайшего цикла или switch — break;
376   Ветка EMaterialLayerRowType::Blend
378     Записывает в DisplayText значение FText(LOCTEXT("BlendAsset", "Blend Asset"))
380     Выходит из ближайшего цикла или switch — break;
381   Ветка default
382     Выходит из ближайшего цикла или switch — break;
385 Объявляет — EMaterialParameterAssociation InAssociation = EMaterialParameterAssociation::GlobalParameter;
386 Если (RowType == EMaterialLayerRowType::Blend)
388   Записывает в InAssociation значение EMaterialParameterAssociation::BlendParameter
390 Если (RowType == EMaterialLayerRowType::Layer)
392   Записывает в InAssociation значение EMaterialParameterAssociation::LayerParameter
395 Объявляет — TSharedRef<SWidget> PlaceholderIcon = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10.0f);
399 Объявляет — uint32 LayerChildren;
400 Вызывает RowPropertyHandle->GetParentHandle().ToSharedRef().Get().GetNumChildren(LayerChildren)
402 Объявляет — FMargin AssetPadding = FMargin(0.0f);
404 Объявляет — FIsResetToDefaultVisible IsAssetResetVisible = FIsResetToDefaultVisible::CreateStatic(&FMaterialLayerFunctionElement::CanResetLayerAssetToDefault, RowPropertyHandle, ParentCustomization, Index, RowType);
405 Объявляет — FResetToDefaultHandler ResetAssetHandler = FResetToDefaultHandler::CreateStatic(&FMaterialLayerFunctionElement::ResetLayerAssetToDefault, RowPropertyHandle, ParentCustomization, Index, RowType);
406 Объявляет — FResetToDefaultOverride ResetAssetOverride = FResetToDefaultOverride::Create(IsAssetResetVisible, ResetAssetHandler);
408 Объявляет — FOnShouldFilterAsset AssetFilter = FOnShouldFilterAsset::CreateStatic(&FMaterialPropertyHelpers::FilterLayerAssets, ParentCustomization->GetMaterialLayersFunctions(), InAssociation, Index);
410 Объявляет — FIntPoint ThumbnailOverride;
411 Если (RowType == EMaterialLayerRowType::Layer)
413   Записывает в ThumbnailOverride значение FIntPoint(64, 64)
415 Иначе
415   Если (RowType == EMaterialLayerRowType::Blend)
417     Записывает в ThumbnailOverride значение FIntPoint(32, 32)
419 Объявляет — FOnSetObject AssetChanged = FOnSetObject::CreateSP(ParentCustomization, &FMaterialLayersFunctionsCustomization::RefreshOnAssetChange, Index, InAssociation);
421 Объявляет — FMaterialParameterInfo FunctionInfo;
422 Записывает в FunctionInfo.Index значение Index
423 Записывает в FunctionInfo.Association значение InAssociation
425 Операция — NodeRow .OverrideResetToDefault(ResetAssetOverride) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ RowPropertyHandle->CreatePropertyNameWidget(DisplayText) ] ] .ValueContent() .MinDesiredWidth(400.0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SObjectPropertyEntryBox) .AllowedClass(UMaterialFunctionInterface::StaticClass()) .ObjectPath(ParentCustomization, &FMaterialLayersFunctionsCustomization::GetLayerAssetPath, FunctionInfo) .OnObjectChanged(AssetChanged) .OnShouldFilterAsset(AssetFilter) .ThumbnailPool(ParentCustomization->GetPropertyUtilities()->GetThumbnailPool()) .DisplayCompactSize(true) .ThumbnailSizeOverride(ThumbnailOverride) .NewAssetFactories(FMaterialPropertyHelpers::GetAssetFactories(InAssociation)) ] ]
```

<a id="sym-1058600"></a>

## FMaterialLayersFunctionsCustomization::FMaterialLayersFunctionsCustomization

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 22 · prototype

```
FMaterialLayersFunctionsCustomization::FMaterialLayersFunctionsCustomization(const TSharedPtr<class IPropertyHandle> & StructPropertyHandle,const class IDetailLayoutBuilder * InDetailLayout)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058584)

<a id="sym-1058601"></a>

## FMaterialLayersFunctionsCustomization::AddLayer

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 24 · prototype

```
void FMaterialLayersFunctionsCustomization::AddLayer()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058593)

Комментарий исходника

```
Adds a layer and the corresponding blend to the FMaterialLayerFunctions
```

<a id="sym-1058602"></a>

## FMaterialLayersFunctionsCustomization::RemoveLayer

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 26 · prototype

```
void FMaterialLayersFunctionsCustomization::RemoveLayer(int32 Index)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058594)

Комментарий исходника

```
Removes a layer and any corresponding blend from the FMaterialLayerFunctions
```

<a id="sym-1058603"></a>

## FMaterialLayersFunctionsCustomization::RefreshOnAssetChange

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 28 · prototype

```
void FMaterialLayersFunctionsCustomization::RefreshOnAssetChange(const struct FAssetData & InAssetData,int32 Index,EMaterialParameterAssociation MaterialType)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058595)

<a id="sym-1058604"></a>

## FMaterialLayersFunctionsCustomization::GetMaterialLayersFunctions

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 30 · function

```
FMaterialLayersFunctions * FMaterialLayersFunctionsCustomization::GetMaterialLayersFunctions() const
```

AST · строки 30–33

```
32 Возвращает MaterialLayersFunctions
```

<a id="sym-1058605"></a>

## FMaterialLayersFunctionsCustomization::GetPropertyUtilities

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 34 · function

```
TSharedPtr<IPropertyUtilities> FMaterialLayersFunctionsCustomization::GetPropertyUtilities() const
```

Возвращает результат PropertyUtilities.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает PropertyUtilities.Pin()
```

<a id="sym-1058606"></a>

## FMaterialLayersFunctionsCustomization::RebuildChildren

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 38 · prototype

```
void FMaterialLayersFunctionsCustomization::RebuildChildren()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058587)

<a id="sym-1058607"></a>

## FMaterialLayersFunctionsCustomization::OnObjectChanged

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 40 · function

```
void FMaterialLayersFunctionsCustomization::OnObjectChanged(const FAssetData &)
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1058608"></a>

## FMaterialLayersFunctionsCustomization::ResetToDefault

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 41 · prototype

```
void FMaterialLayersFunctionsCustomization::ResetToDefault()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058585)

<a id="sym-1058609"></a>

## FMaterialLayersFunctionsCustomization::IsResetToDefaultVisible

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 42 · prototype

```
bool FMaterialLayersFunctionsCustomization::IsResetToDefaultVisible() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058586)

<a id="sym-1058610"></a>

## FMaterialLayersFunctionsCustomization::RequiresTick

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 46 · function

```
bool FMaterialLayersFunctionsCustomization::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1058611"></a>

## FMaterialLayersFunctionsCustomization::Tick

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 47 · function

```
void FMaterialLayersFunctionsCustomization::Tick(float DeltaTime)
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1058612"></a>

## FMaterialLayersFunctionsCustomization::GenerateHeaderRowContent

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 48 · prototype

```
void FMaterialLayersFunctionsCustomization::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058588)

<a id="sym-1058613"></a>

## FMaterialLayersFunctionsCustomization::GenerateChildContent

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 49 · prototype

```
void FMaterialLayersFunctionsCustomization::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058589)

<a id="sym-1058614"></a>

## FMaterialLayersFunctionsCustomization::GetName

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 50 · function

```
FName FMaterialLayersFunctionsCustomization::GetName() const
```

Возвращает результат TEXT с аргументами "MaterialLayerFunction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("MaterialLayerFunction")
```

<a id="sym-1058615"></a>

## FMaterialLayersFunctionsCustomization::InitiallyCollapsed

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 51 · function

```
bool FMaterialLayersFunctionsCustomization::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1058616"></a>

## FMaterialLayersFunctionsCustomization::SetOnRebuildChildren

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 52 · function

```
void FMaterialLayersFunctionsCustomization::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-1058617"></a>

## FMaterialLayersFunctionsCustomization::OnDetailGroupReset

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 58 · function

```
void FMaterialLayersFunctionsCustomization::OnDetailGroupReset()
```

Границы Ctags · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1058618"></a>

## FMaterialLayersFunctionsCustomization::GetLayerName

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 62 · prototype

```
FText FMaterialLayersFunctionsCustomization::GetLayerName(int32 Counter) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058590)

Комментарий исходника

```
Returns the user-editable name of a layer within the Material Layers Function
```

<a id="sym-1058619"></a>

## FMaterialLayersFunctionsCustomization::OnNameChanged

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 65 · prototype

```
void FMaterialLayersFunctionsCustomization::OnNameChanged(const FText & InText,ETextCommit::Type CommitInfo,int32 Counter)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058591)

Комментарий исходника

```
Called when a layer is renamed by the user
```

<a id="sym-1058620"></a>

## FMaterialLayersFunctionsCustomization::GetLayerAssetPath

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 86 · prototype

```
FString FMaterialLayersFunctionsCustomization::GetLayerAssetPath(FMaterialParameterInfo InInfo) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058592)

<a id="sym-1058621"></a>

## FMaterialLayerFunctionElement::FMaterialLayerFunctionElement

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 93 · prototype

```
FMaterialLayerFunctionElement::FMaterialLayerFunctionElement(FMaterialLayersFunctionsCustomization * InCustomization,TWeakPtr<IPropertyHandle> InPropertyHandle,EMaterialLayerRowType InRowType)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058596)

<a id="sym-1058622"></a>

## FMaterialLayerFunctionElement::ResetLayerAssetToDefault

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 95 · prototype

```
void FMaterialLayerFunctionElement::ResetLayerAssetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,TSharedPtr<IPropertyHandle> InPropertyHandle,FMaterialLayersFunctionsCustomization * InCustomization,int32 InIndex,EMaterialLayerRowType MaterialType)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058597)

Комментарий исходника

```
Callback when user click the reset button of the material row property
```

<a id="sym-1058623"></a>

## FMaterialLayerFunctionElement::CanResetLayerAssetToDefault

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 97 · prototype

```
bool FMaterialLayerFunctionElement::CanResetLayerAssetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle,TSharedPtr<IPropertyHandle> InPropertyHandle,FMaterialLayersFunctionsCustomization * InCustomization,int32 InIndex,EMaterialLayerRowType MaterialType)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058598)

<a id="sym-1058624"></a>

## FMaterialLayerFunctionElement::GetIndex

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 101 · function

```
uint32 FMaterialLayerFunctionElement::GetIndex() const
```

AST · строки 101–101

```
101 Возвращает Index
```

<a id="sym-1058625"></a>

## FMaterialLayerFunctionElement::GenerateHeaderRowContent

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 102 · prototype

```
void FMaterialLayerFunctionElement::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058599)

<a id="sym-1058626"></a>

## FMaterialLayerFunctionElement::RequiresTick

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 108 · function

```
bool FMaterialLayerFunctionElement::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-1058627"></a>

## FMaterialLayerFunctionElement::Tick

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 109 · function

```
void FMaterialLayerFunctionElement::Tick(float DeltaTime)
```

Границы Ctags · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1058628"></a>

## FMaterialLayerFunctionElement::GenerateChildContent

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 110 · function

```
void FMaterialLayerFunctionElement::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Границы Ctags · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1058629"></a>

## FMaterialLayerFunctionElement::GetName

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 111 · function

```
FName FMaterialLayerFunctionElement::GetName() const
```

AST · строки 111–111

```
111 Возвращает NAME_None
```

<a id="sym-1058630"></a>

## FMaterialLayerFunctionElement::InitiallyCollapsed

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 112 · function

```
bool FMaterialLayerFunctionElement::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-1058631"></a>

## FMaterialLayerFunctionElement::SetOnRebuildChildren

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 113 · function

```
void FMaterialLayerFunctionElement::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Границы Ctags · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1058632"></a>

## FMaterialLayerFunctionElement::OnDetailGroupReset

Source/Editor/MaterialEditor/Private/MaterialLayersFunctionsCustomization.h, строка 114 · function

```
void FMaterialLayerFunctionElement::OnDetailGroupReset()
```

Границы Ctags · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1058633"></a>

## FSlateMaterialPreviewRenderTarget::GetSizeXY

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 90 · function

```
FIntPoint FSlateMaterialPreviewRenderTarget::GetSizeXY() const
```

Возвращает результат ClippingRect.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает ClippingRect.Size()
```

<a id="sym-1058634"></a>

## FSlateMaterialPreviewRenderTarget::SetRenderTargetTexture

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 96 · function

```
void FSlateMaterialPreviewRenderTarget::SetRenderTargetTexture(FRDGTexture * Texture)
```

Выполняет присваивание RDGTexture из Texture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в RDGTexture значение Texture
```

<a id="sym-1058635"></a>

## FSlateMaterialPreviewRenderTarget::ClearRenderTargetTexture

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 102 · function

```
void FSlateMaterialPreviewRenderTarget::ClearRenderTargetTexture()
```

Выполняет присваивание RDGTexture из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в RDGTexture значение nullptr
```

<a id="sym-1058636"></a>

## FSlateMaterialPreviewRenderTarget::GetRenderTargetTexture

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 107 · function

```
FRDGTextureRef FSlateMaterialPreviewRenderTarget::GetRenderTargetTexture(FRDGBuilder &) const
```

AST · строки 107–110

```
109 Возвращает RDGTexture
```

<a id="sym-1058637"></a>

## FSlateMaterialPreviewRenderTarget::SetViewRect

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 113 · function

```
void FSlateMaterialPreviewRenderTarget::SetViewRect(const FIntRect & InViewRect)
```

Выполняет присваивание ViewRect из InViewRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в ViewRect значение InViewRect
```

<a id="sym-1058638"></a>

## FSlateMaterialPreviewRenderTarget::GetViewRect

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 119 · function

```
const FIntRect & FSlateMaterialPreviewRenderTarget::GetViewRect() const
```

Границы Ctags · строки 119–122

```
121 Возвращает ViewRect
```

<a id="sym-1058639"></a>

## FSlateMaterialPreviewRenderTarget::SetClippingRect

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 125 · function

```
void FSlateMaterialPreviewRenderTarget::SetClippingRect(const FIntRect & InClippingRect)
```

Выполняет присваивание ClippingRect из InClippingRect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в ClippingRect значение InClippingRect
```

<a id="sym-1058640"></a>

## FSlateMaterialPreviewRenderTarget::GetClippingRect

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 131 · function

```
const FIntRect & FSlateMaterialPreviewRenderTarget::GetClippingRect() const
```

Границы Ctags · строки 131–134

```
133 Возвращает ClippingRect
```

<a id="sym-1058641"></a>

## FPreviewViewport::FPreviewViewport

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 146 · function

```
FPreviewViewport::FPreviewViewport(class UMaterialGraphNode * InNode)
```

AST · строки 146–154

```
147 Инициализирует — : MaterialNode(InNode) , PreviewElement( new FPreviewElement )
150 Если (MaterialNode)
152   Вызывает MaterialNode->InvalidatePreviewMaterialDelegate.BindRaw(this, &FPreviewViewport::UpdatePreviewNodeRenderProxy)
```

<a id="sym-1058642"></a>

## FPreviewViewport::~FPreviewViewport

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 156 · function

```
FPreviewViewport::~FPreviewViewport()
```

AST · строки 156–169

```
158 Если (MaterialNode)
160   Вызывает MaterialNode->InvalidatePreviewMaterialDelegate.Unbind()
163 Вызывает ENQUEUE_RENDER_COMMAND(SafeDeletePreviewElement)( [PreviewElement = PreviewElement](FRHICommandListImmediate& RHICmdList) mutable { PreviewElement.Reset(); } )
```

<a id="sym-1058643"></a>

## FPreviewViewport::~FPreviewViewport::__anonb84644070102

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 165 · function

```
FPreviewViewport::~FPreviewViewport::__anonb84644070102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [PreviewElement = PreviewElement]
166 Вызывает PreviewElement.Reset()
```

<a id="sym-1058644"></a>

## FPreviewViewport::Paint

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 171 · function

```
TUniquePtr<UE::Slate::FPaintScope> FPreviewViewport::Paint(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle,const bool bParentEnabled)
```

AST · строки 171–198

```
173 Объявляет — FSlateRect SlateCanvasRect = AllottedGeometry.GetLayoutBoundingRect();
174 Объявляет — FSlateRect ClippedCanvasRect = SlateCanvasRect.IntersectionWith(MyCullingRect);
176 Объявляет — FIntRect CanvasRect( FMath::TruncToInt( FMath::Max(0.0f, SlateCanvasRect.Left) ), FMath::TruncToInt( FMath::Max(0.0f, SlateCanvasRect.Top) ), FMath::TruncToInt( FMath::Max(0.0f, SlateCanvasRect.Right) ), FMath::TruncToInt( FMath::Max(0.0f, SlateCanvasRect.Bottom) ) );
182 Объявляет — FIntRect ClippingRect( FMath::TruncToInt( FMath::Max(0.0f, ClippedCanvasRect.Left) ), FMath::TruncToInt( FMath::Max(0.0f, ClippedCanvasRect.Top) ), FMath::TruncToInt( FMath::Max(0.0f, ClippedCanvasRect.Right) ), FMath::TruncToInt( FMath::Max(0.0f, ClippedCanvasRect.Bottom) ) );
188 Объявляет — bool bIsRealtime = MaterialNode->RealtimeDelegate.IsBound() ? MaterialNode->RealtimeDelegate.Execute() : false;
190 Если (PreviewElement->BeginRenderingCanvas(CanvasRect, ClippingRect, MaterialNode, bIsRealtime, HoveredUV.IsSet()))
193   Объявляет — uint32 PreviewLayer = LayerId+1;
194   Вызывает FSlateDrawElement::MakeCustom( OutDrawElements, PreviewLayer, PreviewElement )
197 Возвращает nullptr
```

<a id="sym-1058645"></a>

## FPreviewViewport::GetSize

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 200 · function

```
FIntPoint FPreviewViewport::GetSize() const
```

Возвращает результат FIntPoint с аргументами 96,96. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает FIntPoint(96,96)
```

<a id="sym-1058646"></a>

## FPreviewViewport::OnMouseMove

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 205 · function

```
FReply FPreviewViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 205–211

```
207 Объявляет — const FVector2D LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
208 Объявляет — const FVector2D Size = MyGeometry.GetLocalSize();
209 Записывает в HoveredUV значение FVector2D(LocalPos.X / Size.X, LocalPos.Y / Size.Y)
210 Возвращает FReply::Unhandled()
```

<a id="sym-1058647"></a>

## FPreviewViewport::OnMouseEnter

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 213 · function

```
void FPreviewViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 213–218

```
215 Объявляет — const FVector2D LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
216 Объявляет — const FVector2D Size = MyGeometry.GetLocalSize();
217 Записывает в HoveredUV значение FVector2D(LocalPos.X / Size.X, LocalPos.Y / Size.Y)
```

<a id="sym-1058648"></a>

## FPreviewViewport::OnMouseLeave

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 220 · function

```
void FPreviewViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 220–227

```
222 Вызывает HoveredUV.Reset()
223 Если (PreviewElement)
225   Вызывает PreviewElement->ClearReadback()
```

<a id="sym-1058649"></a>

## FPreviewViewport::UpdatePreviewNodeRenderProxy

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 229 · function

```
void FPreviewViewport::UpdatePreviewNodeRenderProxy()
```

AST · строки 229–235

```
231 Если (PreviewElement.IsValid())
233   Вызывает PreviewElement->UpdateExpressionPreview(MaterialNode)
```

<a id="sym-1058650"></a>

## FPreviewElement::FPreviewElement

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 240 · function

```
FPreviewElement::FPreviewElement()
```

AST · строки 240–244

```
241 Инициализирует — : RenderTarget(new FSlateMaterialPreviewRenderTarget) , ReadbackRenderTarget(new FSlateMaterialPreviewRenderTarget)
243 Пустое тело функции.
```

<a id="sym-1058651"></a>

## FPreviewElement::~FPreviewElement

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 246 · function

```
FPreviewElement::~FPreviewElement()
```

AST · строки 246–258

```
248 Если (GPUTextureReadback)
250   Вызывает ENQUEUE_RENDER_COMMAND(SafeDeletePreviewElementReadback)( [Readback = MoveTemp(GPUTextureReadback)](FRHICommandListImmediate& RHICmdList) mutable { FRDGBuilder::WaitForAsyncExecuteTask(); Readback.Reset(); } )
```

<a id="sym-1058652"></a>

## FPreviewElement::~FPreviewElement::__anonb84644070202

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 252 · function

```
FPreviewElement::~FPreviewElement::__anonb84644070202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 252–255

```
251 Захват лямбды — [Readback = MoveTemp(GPUTextureReadback)]
253 Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
254 Вызывает Readback.Reset()
```

<a id="sym-1058653"></a>

## FPreviewElement::BeginRenderingCanvas

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 260 · function

```
bool FPreviewElement::BeginRenderingCanvas(const FIntRect & InCanvasRect,const FIntRect & InClippingRect,UMaterialGraphNode * InGraphNode,bool bInIsRealtime,bool bInShouldReadback)
```

AST · строки 260–302

```
262 Если (InCanvasRect.Size().X > 0 && InCanvasRect.Size().Y > 0 && InClippingRect.Size().X > 0 && InClippingRect.Size().Y > 0 && InGraphNode != NULL)
267   Операция — struct FPreviewRenderInfo { /** Size of the Canvas tile */ FIntRect CanvasRect; /** How to clip the canvas tile */ FIntRect ClippingRect; /** Render proxy for the expression preview */ FMaterialRenderProxy* RenderProxy; /** Whether preview is using realtime values */ bool bIsRealtime; bool bShouldReadback; }
280   Объявляет — FPreviewRenderInfo RenderInfo;
281   Записывает в RenderInfo.CanvasRect значение InCanvasRect
282   Записывает в RenderInfo.ClippingRect значение InClippingRect
283   Записывает в RenderInfo.RenderProxy значение InGraphNode->GetExpressionPreview()
284   Записывает в RenderInfo.bIsRealtime значение bInIsRealtime
285   Записывает в RenderInfo.bShouldReadback значение bInShouldReadback
287   Объявляет — FPreviewElement* PreviewElement = this;
288   Вызывает ENQUEUE_RENDER_COMMAND(BeginRenderingPreviewCanvas)( [PreviewElement, RenderInfo](FRHICommandListImmediate& RHICmdList) { PreviewElement->RenderTarget->SetViewRect(RenderInfo.CanvasRect); PreviewElement->RenderTarget->SetClippingRect(RenderInfo.ClippingRect); PreviewElement->ExpressionPreview = RenderInfo.RenderProxy; PreviewElement->bIsRealtime = RenderInfo.bIsRealtime; PreviewElement->bShouldReadback = RenderInfo.bShouldReadback; } )
298   Возвращает true
301 Возвращает false
```

<a id="sym-1058654"></a>

## FPreviewElement::BeginRenderingCanvas::__anonb84644070302

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 290 · function

```
FPreviewElement::BeginRenderingCanvas::__anonb84644070302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 290–296

```
289 Захват лямбды — [PreviewElement, RenderInfo]
291 Вызывает PreviewElement->RenderTarget->SetViewRect(RenderInfo.CanvasRect)
292 Вызывает PreviewElement->RenderTarget->SetClippingRect(RenderInfo.ClippingRect)
293 Записывает в PreviewElement->ExpressionPreview значение RenderInfo.RenderProxy
294 Записывает в PreviewElement->bIsRealtime значение RenderInfo.bIsRealtime
295 Записывает в PreviewElement->bShouldReadback значение RenderInfo.bShouldReadback
```

<a id="sym-1058655"></a>

## FPreviewElement::UpdateExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 304 · function

```
void FPreviewElement::UpdateExpressionPreview(UMaterialGraphNode * MaterialNode)
```

AST · строки 304–314

```
306 Объявляет — FPreviewElement* PreviewElement = this;
307 Объявляет — FMaterialRenderProxy* InRenderProxy = MaterialNode ? MaterialNode->GetExpressionPreview() : nullptr;
308 Вызывает ENQUEUE_RENDER_COMMAND(UpdatePreviewNodeRenderProxy)( [PreviewElement, InRenderProxy](FRHICommandListImmediate& RHICmdList) { PreviewElement->ExpressionPreview = InRenderProxy; } )
```

<a id="sym-1058656"></a>

## FPreviewElement::UpdateExpressionPreview::__anonb84644070402

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 310 · function

```
FPreviewElement::UpdateExpressionPreview::__anonb84644070402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [PreviewElement, InRenderProxy]
311 Записывает в PreviewElement->ExpressionPreview значение InRenderProxy
```

<a id="sym-1058657"></a>

## FPreviewElement::GetReadbackValue

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 316 · function

```
TOptional<FLinearColor> FPreviewElement::GetReadbackValue(const FVector2D & UV) const
```

AST · строки 316–335

```
318 Объявляет — UE::TScopeLock ReadLock(ReadbackDataGuard);
319 Если (ReadbackData.IsEmpty())
321   Возвращает {}
324 Объявляет — const int32 X = FMath::Clamp(FMath::CeilToInt(UV.X * ReadbackDimension), 0, ReadbackDimension - 1);
325 Объявляет — const int32 Y = FMath::Clamp(FMath::CeilToInt(UV.Y * ReadbackDimension), 0, ReadbackDimension - 1);
327 Объявляет — FLinearColor Value = ReadbackData[(Y * ReadbackDimension) + X].GetFloats();
330 Объявляет — const float Gamma = 2.2f;
331 Записывает в Value.R значение FMath::Pow(Value.R, Gamma)
332 Записывает в Value.G значение FMath::Pow(Value.G, Gamma)
333 Записывает в Value.B значение FMath::Pow(Value.B, Gamma)
334 Возвращает Value
```

<a id="sym-1058658"></a>

## FPreviewElement::ClearReadback

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 337 · function

```
void FPreviewElement::ClearReadback()
```

AST · строки 337–353

```
339 Вызывает ENQUEUE_RENDER_COMMAND(ClearReadbackPreviewElement)( [this](FRHICommandListImmediate& RHICmdList) { if (GPUTextureReadback) { FRDGBuilder::WaitForAsyncExecuteTask(); GPUTextureReadback.Reset(); } bReadbackPending = false; UE::TScopeLock ReadLock(ReadbackDataGuard); ReadbackData.Empty(); } )
```

<a id="sym-1058659"></a>

## FPreviewElement::ClearReadback::__anonb84644070502

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 341 · function

```
FPreviewElement::ClearReadback::__anonb84644070502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 341–351

```
340 Захват лямбды — [this]
342 Если (GPUTextureReadback)
344   Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
345   Вызывает GPUTextureReadback.Reset()
347 Записывает в bReadbackPending значение false
349 Объявляет — UE::TScopeLock ReadLock(ReadbackDataGuard);
350 Вызывает ReadbackData.Empty()
```

<a id="sym-1058660"></a>

## FPreviewElement::Draw_RenderThread

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 355 · function

```
void FPreviewElement::Draw_RenderThread(FRDGBuilder & GraphBuilder,const FDrawPassInputs & Inputs)
```

AST · строки 355–386

```
357 Если (!ExpressionPreview)
359   Завершает вызов без значения
362 Вызывает RenderTarget->SetRenderTargetTexture(Inputs.OutputTexture)
365 Объявляет — double CurrentTime = bIsRealtime ? (FApp::GetCurrentTime() - GStartTime) : 0.0;
366 Объявляет — float DeltaTime = bIsRealtime ? static_cast<float>(FApp::GetDeltaTime()) : 0.0f;
368 Объявляет — FCanvas* Canvas = GraphBuilder.AllocObject<FCanvas>(RenderTarget.Get(), nullptr, FGameTime::CreateUndilated(CurrentTime, DeltaTime), GMaxRHIFeatureLevel);
370 Вызывает Canvas->SetAllowedModes(0)
371 Вызывает Canvas->SetRenderTargetRect(RenderTarget->GetViewRect())
372 Вызывает Canvas->SetRenderTargetScissorRect(RenderTarget->GetClippingRect())
374 Объявляет — FCanvasTileItem TileItem(FVector2D::ZeroVector, ExpressionPreview, RenderTarget->GetSizeXY());
375 Вызывает Canvas->DrawItem(TileItem)
376 Вызывает Canvas->Flush_RenderThread(GraphBuilder, true)
379 Вызывает RenderTarget->ClearRenderTargetTexture()
381 Если (bShouldReadback)
383   Вызывает Readback_RenderThread(GraphBuilder)
384   Завершает вызов без значения
```

<a id="sym-1058661"></a>

## FPreviewElement::Readback_RenderThread

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 388 · function

```
void FPreviewElement::Readback_RenderThread(FRDGBuilder & GraphBuilder)
```

AST · строки 388–443

```
391 Если (bReadbackPending)
393   Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
395   Если (!GPUTextureReadback->IsReady())
397     Завершает вызов без значения
400   Объявляет — int32 RowPitchInPixels = 0;
401   Объявляет — const FFloat16Color* SrcData = static_cast<const FFloat16Color*>(GPUTextureReadback->Lock(RowPitchInPixels));
403   Объявляет — UE::TScopeLock WriteLock(ReadbackDataGuard);
404   Вызывает ReadbackData.SetNumUninitialized(ReadbackDimension * ReadbackDimension)
405   Цикл — for (int32 Y=0; Y < ReadbackDimension; ++Y)
407     Вызывает FMemory::Memcpy(ReadbackData.GetData() + (Y * ReadbackDimension), SrcData + (Y * RowPitchInPixels), sizeof(FFloat16Color) * ReadbackDimension)
410   Вызывает GPUTextureReadback->Unlock()
414 Объявляет — const FIntPoint ReadbackSize(ReadbackDimension, ReadbackDimension);
416 Объявляет — const FRDGTextureDesc ReadbackTextureDesc = FRDGTextureDesc::Create2D(ReadbackSize, PF_FloatRGBA, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource);
417 Объявляет — FRDGTextureRef ReadbackTexture = GraphBuilder.CreateTexture(ReadbackTextureDesc, TEXT("MaterialNodeReadbackRT"));
419 Вызывает ReadbackRenderTarget->SetViewRect(FIntRect(FIntPoint::ZeroValue, ReadbackSize))
420 Вызывает ReadbackRenderTarget->SetClippingRect(FIntRect(FIntPoint::ZeroValue, ReadbackSize))
421 Вызывает ReadbackRenderTarget->SetRenderTargetTexture(ReadbackTexture)
424 Объявляет — const double CurrentTime = bIsRealtime ? (FApp::GetCurrentTime() - GStartTime) : 0.0;
425 Объявляет — const float DeltaTime = bIsRealtime ? static_cast<float>(FApp::GetDeltaTime()) : 0.0f;
427 Объявляет — FCanvas* ReadbackCanvas = GraphBuilder.AllocObject<FCanvas>(ReadbackRenderTarget.Get(), nullptr, FGameTime::CreateUndilated(CurrentTime, DeltaTime), GMaxRHIFeatureLevel);
428 Вызывает ReadbackCanvas->SetAllowedModes(0)
429 Вызывает ReadbackCanvas->SetRenderTargetRect(ReadbackRenderTarget->GetViewRect())
430 Вызывает ReadbackCanvas->SetRenderTargetScissorRect(ReadbackRenderTarget->GetClippingRect())
431 Объявляет — FCanvasTileItem TileItem(FVector2D::ZeroVector, ExpressionPreview, FVector2D(ReadbackSize));
432 Вызывает ReadbackCanvas->DrawItem(TileItem)
433 Вызывает ReadbackCanvas->Flush_RenderThread(GraphBuilder, true)
435 Вызывает ReadbackRenderTarget->ClearRenderTargetTexture()
437 Если (!GPUTextureReadback)
439   Записывает в GPUTextureReadback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("MaterialNodeReadback"))
441 Вызывает AddEnqueueCopyPass(GraphBuilder, GPUTextureReadback.Get(), ReadbackTexture)
442 Записывает в bReadbackPending значение true
```

<a id="sym-1058662"></a>

## SGraphNodeMaterialBase::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 448 · function

```
void SGraphNodeMaterialBase::Construct(const FArguments & InArgs,UMaterialGraphNode * InNode)
```

AST · строки 448–457

```
450 Записывает в this->TitleBorderMargin значение FMargin(10.f, 5.f, 10.f, 3.f)
451 Записывает в this->GraphNode значение InNode
452 Записывает в this->MaterialNode значение InNode
454 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
456 Вызывает this->UpdateGraphNode()
```

<a id="sym-1058663"></a>

## SGraphNodeMaterialBase::CreatePinWidgets

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 459 · function

```
void SGraphNodeMaterialBase::CreatePinWidgets()
```

AST · строки 459–516

```
462 Цикл — for( int32 PinIndex=0; PinIndex < GraphNode->Pins.Num(); ++PinIndex )
464   Объявляет — UEdGraphPin* CurPin = GraphNode->Pins[PinIndex];
466   Объявляет — bool bHideNoConnectionPins = false;
468   Если (OwnerGraphPanelPtr.IsValid())
470     Записывает в bHideNoConnectionPins значение OwnerGraphPanelPtr.Pin()->GetPinVisibility() == SGraphEditor::Pin_HideNoConnection
473   Объявляет — const bool bPinHasConections = CurPin->LinkedTo.Num() > 0;
475   Объявляет — bool bPinDesiresToBeHidden = CurPin->bHidden || (bHideNoConnectionPins && !bPinHasConections);
477   Объявляет — UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(GraphNode->GetGraph());
478   Если (MaterialNode && MaterialNode->MaterialExpression && MaterialGraph->MaterialFunction == nullptr && !MaterialGraph->MaterialInputs.IsEmpty())
480     Объявляет — bool bIsAMakeAttrNode = MaterialNode->MaterialExpression->IsA(UMaterialExpressionMakeMaterialAttributes::StaticClass());
481     Объявляет — bool bIsABreakAttrNode = MaterialNode->MaterialExpression->IsA(UMaterialExpressionBreakMaterialAttributes::StaticClass());
483     Если ((bIsABreakAttrNode && CurPin->Direction == EGPD_Output) || (bIsAMakeAttrNode && CurPin->Direction == EGPD_Input))
485       Если (CurPin->PinType.PinCategory != UMaterialGraphSchema::PC_Exec)
487         Обновляет bPinDesiresToBeHidden операцией |= с !MaterialGraph->MaterialInputs[CurPin->SourceIndex].IsVisiblePin(MaterialGraph->Material, true)
492   Если (!bPinDesiresToBeHidden)
494     Объявляет — TSharedPtr<SGraphPin> NewPin = CreatePinWidget(CurPin);
495     Вызывает check(NewPin.IsValid())
498     Если (CurPin->bNotConnectable)
500       Если (!CacheImg_Pin_NotConnectable)
502         Записывает в CacheImg_Pin_NotConnectable значение FAppStyle::Get().GetBrush(NAME_Pin_NotConnectable)
504       Вызывает NewPin->SetCustomPinIcon(CacheImg_Pin_NotConnectable, CacheImg_Pin_NotConnectable)
508     Если (Substrate::IsSubstrateEnabled())
510       Вызывает FSubstrateWidget::GetPinColor(NewPin, MaterialNode)
513     Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1058664"></a>

## SGraphNodeMaterialBase::MoveTo

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 518 · function

```
void SGraphNodeMaterialBase::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 518–526

```
520 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
522 Записывает в MaterialNode->MaterialExpression->MaterialExpressionEditorX значение MaterialNode->NodePosX
523 Записывает в MaterialNode->MaterialExpression->MaterialExpressionEditorY значение MaterialNode->NodePosY
524 Вызывает MaterialNode->MaterialExpression->MarkPackageDirty()
525 Вызывает MaterialNode->MaterialDirtyDelegate.ExecuteIfBound()
```

<a id="sym-1058665"></a>

## SGraphNodeMaterialBase::AddPin

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 528 · function

```
void SGraphNodeMaterialBase::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 528–572

```
530 Вызывает PinToAdd->SetOwner( SharedThis(this) )
533 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
534 Объявляет — const bool bAdvancedParameter = (PinObj != nullptr) && PinObj->bAdvancedView;
535 Если (bAdvancedParameter)
537   Вызывает PinToAdd->SetVisibility(TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced))
540 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
542   Объявляет — FMargin Padding = Settings->GetInputPinPadding();
543   Обновляет Padding.Left операцией *= с 0.5f
544   Записывает в Padding.Right значение 0.0f
546   Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Padding) [ PinToAdd ]
554   Вызывает InputPins.Add(PinToAdd)
556 Иначе
558   Объявляет — FMargin Padding = Settings->GetOutputPinPadding();
559   Записывает в Padding.Left значение 0.0f
560   Обновляет Padding.Right операцией *= с 0.5f
562   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(Padding) [ PinToAdd ]
570   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-1058666"></a>

## SGraphNodeMaterialBase::CreateBelowPinControls

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 574 · function

```
void SGraphNodeMaterialBase::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 574–694

```
576 Если (GraphNode && MainBox.IsValid())
579   Объявляет — int32 LeftPinCount = 0;
580   Если (GraphNode->AdvancedPinDisplay == ENodeAdvancedPins::Hidden)
583     Цикл — for (int32 i = 0; i < InputPins.Num(); ++i)
585       Объявляет — const UEdGraphPin* PinObj = InputPins[i]->GetPinObj();
586       Если (!PinObj->bAdvancedView)
588         Операция — LeftPinCount++
592   Иначе
594     Записывает в LeftPinCount значение InputPins.Num()
597   Объявляет — int32 RightPinCount = OutputPins.Num();
599   Объявляет — const float NegativeHPad = FMath::Max<float>(-Settings->PaddingTowardsNodeEdge, 0.0f);
600   Объявляет — const float ExtraPad = 0.0f;
603   Если ((LeftPinCount < RightPinCount) || (RightPinCount == 0))
605     Операция — LeftNodeBox->AddSlot() .Padding(FMargin(NegativeHPad + ExtraPad, 0.0f, 0.0f, 0.0f)) .AutoHeight() .HAlign(HAlign_Left) [ CreatePreviewWidget() ]
613   Иначе
613     Если (LeftPinCount > RightPinCount)
615       Операция — RightNodeBox->AddSlot() .Padding(FMargin(NegativeHPad + ExtraPad, 0.0f, 0.0f, 0.0f)) .AutoHeight() .HAlign(HAlign_Right) [ CreatePreviewWidget() ]
623     Иначе
625       Операция — MainBox->AddSlot() .Padding(Settings->GetNonPinNodeBodyPadding()) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ CreatePreviewWidget() ] ]
640 Если (Substrate::IsSubstrateEnabled() && MaterialNode)
642   Объявляет — TArray<FGuid> Guids;
643   Если (MaterialNode->MaterialExpression->IsA(UMaterialExpressionSubstrateBSDF::StaticClass()))
645     Объявляет — const UMaterialExpression* SubstrateExpression = (const UMaterialExpression*)MaterialNode->MaterialExpression;
646     Вызывает Guids.Add(SubstrateExpression->MaterialExpressionGuid)
648   Иначе
648     Если (MaterialNode->MaterialExpression->IsA(UMaterialExpressionMaterialFunctionCall::StaticClass()))
650       Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = (UMaterialExpressionMaterialFunctionCall*)MaterialNode->MaterialExpression;
651       Объявляет — const uint32 OutputCount = FunctionCall->FunctionOutputs.Num();
652       Цикл — for (uint32 OutputIndex = 0; OutputIndex < OutputCount; ++OutputIndex)
654         Если (FunctionCall->IsResultSubstrateMaterial(OutputIndex))
656           Объявляет — FSubstrateMaterialInfo SubstrateMaterialInfo(true/*bGatherGuids*/);
657           Вызывает FunctionCall->GatherSubstrateMaterialInfo(SubstrateMaterialInfo, OutputIndex)
658           Записывает в Guids значение SubstrateMaterialInfo.GetGuids()
659           Выходит из ближайшего цикла или switch — break;
664   Если (Guids.Num() > 0)
666     Если (const UMaterialExpression* SubstrateExpression = (const UMaterialExpression*)MaterialNode->MaterialExpression)
668       Если (UMaterial* MaterialForStats = SubstrateExpression->Material)
670         Если (const FMaterialResource* MaterialResource = MaterialForStats->GetMaterialResource(GMaxRHIShaderPlatform))
672           Если (FMaterialShaderMap* ShaderMap = MaterialResource->GetGameThreadShaderMap())
674             Объявляет — const FSubstrateMaterialCompilationOutput& CompilationOutput = ShaderMap->GetSubstrateMaterialCompilationOutput();
675             Операция — MainBox->AddSlot() .Padding(Settings->GetNonPinNodeBodyPadding()) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ FSubstrateWidget::ProcessOperator(CompilationOutput, Guids) ] ]
```

<a id="sym-1058667"></a>

## SGraphNodeMaterialBase::CreateTitleRightWidget

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 696 · function

```
TSharedRef<SWidget> SGraphNodeMaterialBase::CreateTitleRightWidget()
```

AST · строки 696–742

```
698 Если (MaterialNode->MaterialExpression->bHidePreviewWindow)
700   Возвращает SNullWidget::NullWidget
703 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SGraphNodeMaterialBase::OnTogglePreviewClicked) .Cursor(EMouseCursor::Default) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("Icons.Preview"))) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged( this, &SGraphNodeMaterialBase::OnExpressionPreviewChanged ) .IsChecked( IsExpressionPreviewChecked() ) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(GetExpressionPreviewArrow()) ] ] ]
```

<a id="sym-1058668"></a>

## SGraphNodeMaterialBase::CreateNodeContentArea

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 744 · function

```
TSharedRef<SWidget> SGraphNodeMaterialBase::CreateNodeContentArea()
```

AST · строки 744–768

```
747 Возвращает SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
```

<a id="sym-1058669"></a>

## SGraphNodeMaterialBase::OnAdvancedViewChanged

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 770 · function

```
void SGraphNodeMaterialBase::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 770–776

```
772 Вызывает SGraphNode::OnAdvancedViewChanged(NewCheckedState)
775 Вызывает UpdateGraphNode()
```

<a id="sym-1058670"></a>

## SGraphNodeMaterialBase::CreatePreviewWidget

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 778 · function

```
TSharedRef<SWidget> SGraphNodeMaterialBase::CreatePreviewWidget()
```

AST · строки 778–841

```
780 Вызывает PreviewViewport.Reset()
782 Если (MaterialNode->MaterialExpression->ShouldShowPreview())
784   Объявляет — const float ExpressionPreviewSize = 106.0f;
785   Объявляет — const float CentralPadding = 5.0f;
787   Объявляет — TSharedPtr<SViewport> ViewportWidget = SNew( SViewport ) .RenderDirectlyToWindow(true) .EnableGammaCorrection(false);
792   Записывает в PreviewViewport значение MakeShareable(new FPreviewViewport(MaterialNode))
795   Вызывает ViewportWidget->SetViewportInterface( PreviewViewport.ToSharedRef() )
797   Возвращает SNew(SBox) .WidthOverride(ExpressionPreviewSize) .HeightOverride(ExpressionPreviewSize) .MaxAspectRatio(1.0f) .MaxDesiredHeight(ExpressionPreviewSize) .Visibility(ExpressionPreviewVisibility()) .ToolTip( SNew(SToolTip) [ SNew(STextBlock) .Text(this, &SGraphNodeMaterialBase::ExpressionPreviewValueText) ] ) .Cursor(EMouseCursor::Crosshairs) [ SNew(SBorder) .Padding(CentralPadding) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ SNew(SOverlay) + SOverlay::Slot() [ ViewportWidget.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.0f,0.0f,8.0f,0.0f) [ SNew(SBox) .Cursor(EMouseCursor::Crosshairs) .Visibility(EVisibility::HitTestInvisible) [ SNew(STextBlock) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D(1.0f, 1.0f)) .Text(this, &SGraphNodeMaterialBase::ExpressionPreviewOverlayText) ] ] ] ]
840 Возвращает SNullWidget::NullWidget
```

<a id="sym-1058671"></a>

## SGraphNodeMaterialBase::ExpressionPreviewOverlayText

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 843 · function

```
FText SGraphNodeMaterialBase::ExpressionPreviewOverlayText() const
```

AST · строки 843–847

```
845 Объявляет — UMaterialExpression* MaterialExpression = MaterialNode->MaterialExpression;
846 Возвращает MaterialExpression->GetPreviewOverlayText()
```

<a id="sym-1058672"></a>

## SGraphNodeMaterialBase::ExpressionPreviewValueText

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 849 · function

```
FText SGraphNodeMaterialBase::ExpressionPreviewValueText() const
```

AST · строки 849–886

```
851 Объявляет — FText ValueText;
852 Если (PreviewViewport->HoveredUV.IsSet())
854   Объявляет — TOptional<FLinearColor> Value = PreviewViewport->PreviewElement->GetReadbackValue(PreviewViewport->HoveredUV.GetValue());
855   Если (Value.IsSet())
857     Объявляет — int32 NumChannels = 0;
858     Если (FMaterialRenderProxy* Proxy = MaterialNode->GetExpressionPreview())
861       Если (const FMatExpressionPreview* ExprPreview = static_cast<const FMatExpressionPreview*>(Proxy))
863         Записывает в NumChannels значение ExprPreview->GetCompiledPreviewNumChannels()
867     Выбор ветви — switch (NumChannels)
869       Ветка 1
870         Записывает в ValueText значение FText::FromString(FString::Printf(TEXT("%.2g"), Value->R))
871         Выходит из ближайшего цикла или switch — break;
872       Ветка 2
873         Записывает в ValueText значение FText::FromString(FString::Printf(TEXT("%.2g, %.2g"), Value->R, Value->G))
874         Выходит из ближайшего цикла или switch — break;
875       Ветка 3
876         Записывает в ValueText значение FText::FromString(FString::Printf(TEXT("%.2g, %.2g, %.2g"), Value->R, Value->G, Value->B))
877         Выходит из ближайшего цикла или switch — break;
878       Ветка default
879         Записывает в ValueText значение FText::FromString(FString::Printf(TEXT("%.2g, %.2g, %.2g, %.2g"), Value->R, Value->G, Value->B, Value->A))
880         Выходит из ближайшего цикла или switch — break;
885 Возвращает ValueText
```

<a id="sym-1058673"></a>

## SGraphNodeMaterialBase::ExpressionPreviewVisibility

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 888 · function

```
EVisibility SGraphNodeMaterialBase::ExpressionPreviewVisibility() const
```

AST · строки 888–891

```
890 Возвращает MaterialNode->MaterialExpression->ShouldShowPreview() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058674"></a>

## SGraphNodeMaterialBase::OnTogglePreviewClicked

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 893 · function

```
FReply SGraphNodeMaterialBase::OnTogglePreviewClicked()
```

AST · строки 893–897

```
895 Вызывает MaterialNode->ToggleNodePreview()
896 Возвращает FReply::Handled()
```

<a id="sym-1058675"></a>

## SGraphNodeMaterialBase::OnExpressionPreviewChanged

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 899 · function

```
void SGraphNodeMaterialBase::OnExpressionPreviewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 899–911

```
901 Объявляет — UMaterialExpression* MaterialExpression = MaterialNode->MaterialExpression;
902 Объявляет — const bool bCollapsed = (NewCheckedState != ECheckBoxState::Checked);
903 Если (MaterialExpression->bCollapsed != bCollapsed)
905   Объявляет — UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(MaterialNode->GetGraph());
906   Вызывает MaterialGraph->ToggleCollapsedDelegate.ExecuteIfBound(MaterialExpression)
909   Вызывает UpdateGraphNode()
```

<a id="sym-1058676"></a>

## SGraphNodeMaterialBase::IsExpressionPreviewChecked

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 913 · function

```
ECheckBoxState SGraphNodeMaterialBase::IsExpressionPreviewChecked() const
```

Выбирает возвращаемое выражение по условию MaterialNode->MaterialExpression->bCollapsed. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 913–916

```
915 Возвращает MaterialNode->MaterialExpression->bCollapsed ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-1058677"></a>

## SGraphNodeMaterialBase::GetExpressionPreviewArrow

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 918 · function

```
const FSlateBrush * SGraphNodeMaterialBase::GetExpressionPreviewArrow() const
```

AST · строки 918–921

```
920 Возвращает FAppStyle::GetBrush(MaterialNode->MaterialExpression->bCollapsed ? TEXT("Icons.ChevronDown") : TEXT("Icons.ChevronUp"))
```

<a id="sym-1058678"></a>

## SGraphNodeMaterialBase::PopulateMetaTag

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialBase.cpp, строка 923 · function

```
void SGraphNodeMaterialBase::PopulateMetaTag(FGraphNodeMetaData * TagMeta) const
```

AST · строки 923–936

```
925 Если (GraphNode != nullptr)
927   Объявляет — UMaterialGraph* OuterGraph = MaterialNode->GetTypedOuter<UMaterialGraph>();
928   Если ((OuterGraph != nullptr) && (MaterialNode->MaterialExpression != nullptr) )
930     Записывает в TagMeta->OuterName значение OuterGraph->OriginalMaterialFullName
931     Записывает в TagMeta->GUID значение MaterialNode->MaterialExpression->MaterialExpressionGuid
932     Записывает в TagMeta->Tag значение FName(*FString::Printf(TEXT("MaterialExprNode_%s_%s"), *TagMeta->OuterName, *TagMeta->GUID.ToString()))
934   Записывает в TagMeta->FriendlyName значение FString::Printf(TEXT("%s expression node in %s"), *GraphNode->GetNodeTitle(ENodeTitleType::FullTitle).ToString(), *TagMeta->OuterName)
```

<a id="sym-1058679"></a>

## SGraphNodeMaterialComment::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComment.cpp, строка 10 · function

```
void SGraphNodeMaterialComment::Construct(const FArguments & InArgs,class UMaterialGraphNode_Comment * InNode)
```

AST · строки 10–15

```
12 Вызывает SGraphNodeComment::Construct(SGraphNodeComment::FArguments(), InNode)
14 Записывает в this->CommentNode значение InNode
```

<a id="sym-1058680"></a>

## SGraphNodeMaterialComment::MoveTo

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComment.cpp, строка 17 · function

```
void SGraphNodeMaterialComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 17–30

```
19 Если ( !NodeFilter.Find( SharedThis( this ) ))
21   Вызывает SGraphNodeComment::MoveTo(NewPosition, NodeFilter, bMarkDirty)
22   Если (CommentNode && CommentNode->MaterialExpressionComment)
24     Записывает в CommentNode->MaterialExpressionComment->MaterialExpressionEditorX значение CommentNode->NodePosX
25     Записывает в CommentNode->MaterialExpressionComment->MaterialExpressionEditorY значение CommentNode->NodePosY
26     Вызывает CommentNode->MaterialExpressionComment->MarkPackageDirty()
27     Вызывает CommentNode->MaterialDirtyDelegate.ExecuteIfBound()
```

<a id="sym-1058681"></a>

## SGraphNodeMaterialComposite::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 45 · function

```
void SGraphNodeMaterialComposite::Construct(const FArguments & InArgs,class UMaterialGraphNode_Composite * InNode)
```

AST · строки 45–56

```
47 Записывает в this->GraphNode значение InNode
48 Записывает в this->CompositeNode значение InNode
53 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
55 Вызывает this->UpdateGraphNode()
```

<a id="sym-1058682"></a>

## SGraphNodeMaterialComposite::MoveTo

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 58 · function

```
void SGraphNodeMaterialComposite::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 58–66

```
60 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
62 Записывает в CompositeNode->MaterialExpression->MaterialExpressionEditorX значение CompositeNode->NodePosX
63 Записывает в CompositeNode->MaterialExpression->MaterialExpressionEditorY значение CompositeNode->NodePosY
64 Вызывает CompositeNode->MaterialExpression->MarkPackageDirty()
65 Вызывает CompositeNode->MaterialDirtyDelegate.ExecuteIfBound()
```

<a id="sym-1058683"></a>

## SGraphNodeMaterialComposite::UpdateGraphNode

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 68 · function

```
void SGraphNodeMaterialComposite::UpdateGraphNode()
```

AST · строки 68–192

```
70 Вызывает InputPins.Empty()
71 Вызывает OutputPins.Empty()
74 Вызывает RightNodeBox.Reset()
75 Вызывает LeftNodeBox.Reset()
77 Вызывает SetupErrorReporting()
78 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
91 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.CollapsedNode.Body" ) ) .Padding(0) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.CollapsedNode.BodyColorSpill") ) .ColorAndOpacity( this, &SGraphNode::GetNodeTitleColor ) ] +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Padding( FMargin(10,5,30,3) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( FAppStyle::Get(), "Graph.Node.NodeTitleInlineEditableText" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .OnVerifyTextChanged(this, &SGraphNodeMaterialComposite::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNodeMaterialComposite::OnNameTextCommited) .IsReadOnly( this, &SGraphNodeMaterialComposite::IsNameReadOnly ) .IsSelected(this, &SGraphNodeMaterialComposite::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(1.0f) [ ErrorReporting->AsWidget() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ CreateNodeBody() ] ] ] ]
168 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
169 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
171 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered( this, &SGraphNode::IsHovered )
182 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
191 Вызывает CreatePinWidgets()
```

<a id="sym-1058684"></a>

## SGraphNodeMaterialComposite::GetInnerGraph

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 194 · function

```
UEdGraph * SGraphNodeMaterialComposite::GetInnerGraph() const
```

AST · строки 194–197

```
196 Возвращает CompositeNode->BoundGraph
```

<a id="sym-1058685"></a>

## SGraphNodeMaterialComposite::GetComplexTooltip

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 199 · function

```
TSharedPtr<SToolTip> SGraphNodeMaterialComposite::GetComplexTooltip()
```

AST · строки 199–267

```
201 Если (UEdGraph* BoundGraph = GetInnerGraph())
203   Операция — struct LocalUtils { static bool IsInteractive() { const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); return ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() ); } }
212   Объявляет — TSharedPtr<SToolTip> FinalToolTip = nullptr;
213   Объявляет — TSharedPtr<SVerticalBox> Container = nullptr;
214   Операция — SAssignNew(FinalToolTip, SToolTip) .IsInteractive_Static(&LocalUtils::IsInteractive) [ SAssignNew(Container, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(this, &SGraphNodeMaterialComposite::GetTooltipTextForNode) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] +SVerticalBox::Slot() .AutoHeight() [ // Create preview for the tooltip, make sure to disable state overlays to prevent // PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, BoundGraph) .CornerOverlayText(this, &SGraphNodeMaterialComposite::GetPreviewCornerText) .ShowGraphStateOverlay(false) ] ]
238   Объявляет — TSharedRef<IDocumentationPage> DocPage = IDocumentation::Get()->GetPage(GraphNode->GetDocumentationLink(), nullptr);
239   Если (DocPage->HasExcerpt(GraphNode->GetDocumentationExcerptName()))
241     Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin( 0.0f, 5.0f )) [ IDocumentation::Get()->CreateToolTip(FText::FromString("Documentation"), nullptr, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName()) ]
249   Возвращает FinalToolTip
251 Иначе
253   Возвращает SNew(SToolTip) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(NSLOCTEXT("CompositeNode", "CompositeNodeInvalidGraphMessage", "ERROR: Invalid Graph")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] ]
```

<a id="sym-1058686"></a>

## SGraphNodeMaterialComposite::GetComplexTooltip::LocalUtils::IsInteractive

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 205 · function

```
bool SGraphNodeMaterialComposite::GetComplexTooltip::LocalUtils::IsInteractive()
```

AST · строки 205–209

```
207 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
208 Возвращает ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() )
```

<a id="sym-1058687"></a>

## SGraphNodeMaterialComposite::GetPreviewCornerText

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 269 · function

```
FText SGraphNodeMaterialComposite::GetPreviewCornerText() const
```

AST · строки 269–273

```
271 Объявляет — UEdGraph* BoundGraph = GetInnerGraph();
272 Возвращает FText::FromString(BoundGraph->GetName())
```

<a id="sym-1058688"></a>

## SGraphNodeMaterialComposite::GetTooltipTextForNode

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 275 · function

```
FText SGraphNodeMaterialComposite::GetTooltipTextForNode() const
```

Возвращает результат GraphNode->GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает GraphNode->GetTooltipText()
```

<a id="sym-1058689"></a>

## SGraphNodeMaterialComposite::CreateNodeBody

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialComposite.cpp, строка 280 · function

```
TSharedRef<SWidget> SGraphNodeMaterialComposite::CreateNodeBody()
```

AST · строки 280–314

```
282 Если ( GraphNode && GraphNode->Pins.Num() > 0 )
285   Возвращает SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding( FMargin(0,3) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
308 Иначе
311   Возвращает SNew(SSpacer) .Size(FVector2D(100.f, 50.f))
```

<a id="sym-1058690"></a>

## FConvertDragDropOp::FConvertDragDropOp

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 24 · function

```
FConvertDragDropOp::FConvertDragDropOp(TSharedPtr<SConvertInnerPin> InSourcePin)
```

AST · строки 24–28

```
25 Инициализирует — : SourcePin(InSourcePin)
27 Вызывает Construct()
```

<a id="sym-1058691"></a>

## FConvertDragDropOp::OnDrop

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 30 · function

```
void FConvertDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 30–38

```
32 Вызывает FDragDropOperation::OnDrop(bDropWasHandled, MouseEvent)
34 Если (SourcePin)
36   Вызывает SourcePin->CancelDragDrop()
```

<a id="sym-1058692"></a>

## FConvertDragDropOp::OnDragged

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 40 · function

```
void FConvertDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 40–45

```
42 Вызывает FDragDropOperation::OnDragged(DragDropEvent)
44 Записывает в ScreenPosition значение DragDropEvent.GetScreenSpacePosition()
```

<a id="sym-1058693"></a>

## FConvertDragDropOp::GetSourcePin

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 47 · function

```
TSharedPtr<SConvertInnerPin> FConvertDragDropOp::GetSourcePin() const
```

AST · строки 47–50

```
49 Возвращает SourcePin
```

<a id="sym-1058694"></a>

## FConvertDragDropOp::GetScreenPosition

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 52 · function

```
UE::Slate::FDeprecateVector2DResult FConvertDragDropOp::GetScreenPosition() const
```

AST · строки 52–55

```
54 Возвращает ScreenPosition
```

<a id="sym-1058695"></a>

## SMaterialExpressionConvertGraphPin::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 61 · function

```
void SMaterialExpressionConvertGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 61–67

```
63 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
66 Вызывает this->SetHover(TAttribute<bool>::CreateSP(this, &SMaterialExpressionConvertGraphPin::IsHoveredOverPrimaryPin))
```

<a id="sym-1058696"></a>

## SMaterialExpressionConvertGraphPin::CreateInnerPins

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 69 · function

```
void SMaterialExpressionConvertGraphPin::CreateInnerPins(TSharedRef<SGraphNodeMaterialConvert> InOwningGraphNodeWidget)
```

AST · строки 69–127

```
71 Объявляет — UMaterialGraphNode* MaterialNode = InOwningGraphNodeWidget->GetMaterialGraphNode();
72 Если (!MaterialNode)
74   Завершает вызов без значения
77 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
78 Если (!ConvertExpression)
80   Завершает вызов без значения
83 Объявляет — UEdGraphPin* EdGraphPin = GetPinObj();
84 Если (!EdGraphPin)
86   Завершает вызов без значения
89 Если (TSharedPtr<SHorizontalBox> PinnedRowWidget = GetFullPinHorizontalRowWidget().Pin())
91   Объявляет — const bool bIsInputPin = EdGraphPin->Direction == EGPD_Input;
92   Объявляет — const int32 PinIndex = EdGraphPin->SourceIndex;
94   Объявляет — const EMaterialExpressionConvertType ConvertType = bIsInputPin ? ConvertExpression->ConvertInputs[PinIndex].Type : ConvertExpression->ConvertOutputs[PinIndex].Type;
97   Объявляет — const int32 PinComponentCount = MaterialExpressionConvertType::GetComponentCount(ConvertType);
99   Вызывает InnerPins.Reset(PinComponentCount)
100   Объявляет — TSharedPtr<SVerticalBox> InnerPinsVerticalBox = SNew(SVerticalBox);
101   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < PinComponentCount; ++ComponentIndex)
103     Объявляет — TSharedRef<SConvertInnerPin> NewInnerPin = SNew(SConvertInnerPin, InOwningGraphNodeWidget, SharedThis(this), bIsInputPin, PinIndex, ComponentIndex );
110     Операция — InnerPinsVerticalBox->AddSlot() .HAlign(bIsInputPin ? HAlign_Right : HAlign_Left) [ NewInnerPin ]
115     Вызывает InnerPins.Add(NewInnerPin)
119   Операция — PinnedRowWidget->InsertSlot(bIsInputPin ? INDEX_NONE : 0) .HAlign(bIsInputPin ? HAlign_Right : HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ InnerPinsVerticalBox.ToSharedRef() ]
```

<a id="sym-1058697"></a>

## SMaterialExpressionConvertGraphPin::IsHoveredOverPrimaryPin

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 129 · function

```
bool SMaterialExpressionConvertGraphPin::IsHoveredOverPrimaryPin() const
```

AST · строки 129–133

```
131 Объявляет — TSharedPtr<SWidget> PinImageWidget = this->GetPinImageWidget();
132 Возвращает PinImageWidget ? PinImageWidget->IsHovered() : false
```

<a id="sym-1058698"></a>

## SConvertInnerPin::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 139 · function

```
void SConvertInnerPin::Construct(const FArguments & InArgs,TSharedPtr<SGraphNodeMaterialConvert> InOwningNode,TSharedPtr<SMaterialExpressionConvertGraphPin> InOwningPin,bool bInIsInputPin,int32 InPinIndex,int32 InComponentIndex)
```

AST · строки 139–214

```
148 Записывает в WeakOwningNode значение InOwningNode
149 Записывает в WeakOwningPin значение InOwningPin
150 Записывает в bIsInputPin значение bInIsInputPin
151 Записывает в PinIndex значение InPinIndex
152 Записывает в ComponentIndex значение InComponentIndex
155 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.5f, 0.0f) [ SAssignNew(PinImage, SImage) .Image(this, &SConvertInnerPin::GetPinBrush) ];
168 Операция — HorizontalBox->InsertSlot(bIsInputPin ? 0 : INDEX_NONE) .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.5f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "MonospacedText") .Visibility(this, &SConvertInnerPin::GetPinNameVisibility) .Text(this, &SConvertInnerPin::GetPinName) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.5f, 0.0f) [ SNew(SNumericEntryBox<float>) .EditableTextBoxStyle(FAppStyle::Get(), "Graph.EditableTextBox") .BorderForegroundColor(FSlateColor::UseForeground()) .Visibility(this, &SConvertInnerPin::GetDefaultValueVisibility) .Value(this, &SConvertInnerPin::GetDefaultValue) .OnValueCommitted(this, &SConvertInnerPin::SetDefaultValue) ] ]
201 Операция — HorizontalBox->InsertSlot(bIsInputPin ? INDEX_NONE : 0) .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(30, 0)) ]
210 Операция — ChildSlot [ HorizontalBox.ToSharedRef() ]
```

<a id="sym-1058699"></a>

## SConvertInnerPin::OnPaint

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 216 · function

```
int32 SConvertInnerPin::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 216–243

```
226 Записывает в LayerId значение SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled )
237 Если (PinImage.IsValid())
239   Записывает в CenterAbsolute значение FGeometryHelper::CenterOf(PinImage->GetPaintSpaceGeometry())
242 Возвращает LayerId
```

<a id="sym-1058700"></a>

## SConvertInnerPin::OnMouseButtonDown

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 245 · function

```
FReply SConvertInnerPin::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 245–262

```
247 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
249   Если (MouseEvent.IsAltDown())
251     Вызывает BreakConnections()
252     Возвращает FReply::Handled()
255   Возвращает FReply::Handled() .DetectDrag(SharedThis(this), MouseEvent.GetEffectingButton()) .CaptureMouse(SharedThis(this))
261 Возвращает FReply::Handled()
```

<a id="sym-1058701"></a>

## SConvertInnerPin::OnMouseButtonUp

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 264 · function

```
FReply SConvertInnerPin::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 264–298

```
266 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
269   Если (PinImage && PinImage->GetCachedGeometry().IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
271     Объявляет — FMenuBuilder ContextMenuBuilder(true, NULL);
273     Объявляет — const FText BreakConnectionText = WeakConnectedPins.Num() == 1 ? LOCTEXT("ContextMenu.BreakInnerConnection", "Break Connection") : LOCTEXT("ContextMenu.BreakInnerConnections", "Break Connections");
278     Вызывает ContextMenuBuilder.AddMenuEntry( BreakConnectionText, FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SConvertInnerPin::BreakConnections)) )
285     Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), ContextMenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
293     Возвращает FReply::Handled()
297 Возвращает FReply::Unhandled()
```

<a id="sym-1058702"></a>

## SConvertInnerPin::OnDragDetected

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 300 · function

```
FReply SConvertInnerPin::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 300–310

```
302 Если (TSharedPtr<SGraphNodeMaterialConvert> OwningNode = WeakOwningNode.Pin())
304   Объявляет — TSharedRef<FConvertDragDropOp> DragDropOp = MakeShareable(new FConvertDragDropOp(SharedThis(this)));
305   Вызывает OwningNode->SetCurrentDragDropOp(DragDropOp)
306   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
309 Возвращает FReply::Unhandled()
```

<a id="sym-1058703"></a>

## SConvertInnerPin::OnDrop

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 312 · function

```
FReply SConvertInnerPin::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 312–335

```
314 Если (TSharedPtr<FConvertDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FConvertDragDropOp>())
316   Если (TSharedPtr<SConvertInnerPin> SourcePin = DragDropOp->GetSourcePin())
319     Если (SourcePin.Get() != this && SourcePin->WeakOwningNode == this->WeakOwningNode && SourcePin->bIsInputPin != this->bIsInputPin)
321       Если (TSharedPtr<SGraphNodeMaterialConvert> OwningNode = WeakOwningNode.Pin())
324         Вызывает OwningNode->FormConnection(SourcePin, SharedThis(this))
327         Вызывает OwningNode->SetCurrentDragDropOp(nullptr)
328         Возвращает FReply::Handled()
334 Возвращает FReply::Unhandled()
```

<a id="sym-1058704"></a>

## SConvertInnerPin::GetPinBrush

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 337 · function

```
const FSlateBrush * SConvertInnerPin::GetPinBrush() const
```

AST · строки 337–343

```
339 Объявляет — const bool bHasConnections = WeakConnectedPins.Num() > 0;
340 Объявляет — const FSlateBrush* ConnectedBrush = FAppStyle::GetBrush("Graph.Pin.Connected");
341 Объявляет — const FSlateBrush* DisconnectedBrush = FAppStyle::GetBrush("Graph.Pin.Disconnected");
342 Возвращает bHasConnections ? ConnectedBrush : DisconnectedBrush
```

<a id="sym-1058705"></a>

## SConvertInnerPin::CancelDragDrop

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 345 · function

```
void SConvertInnerPin::CancelDragDrop()
```

AST · строки 345–351

```
347 Если (TSharedPtr<SGraphNodeMaterialConvert> OwningNode = WeakOwningNode.Pin())
349   Вызывает OwningNode->SetCurrentDragDropOp(nullptr)
```

<a id="sym-1058706"></a>

## SConvertInnerPin::GetPinCenterAbsolute

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 353 · function

```
UE::Slate::FDeprecateVector2DResult SConvertInnerPin::GetPinCenterAbsolute() const
```

AST · строки 353–356

```
355 Возвращает CenterAbsolute
```

<a id="sym-1058707"></a>

## SConvertInnerPin::AddConnection

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 358 · function

```
void SConvertInnerPin::AddConnection(TSharedPtr<SConvertInnerPin> InOtherPin)
```

Передаёт управление WeakConnectedPins.Add с аргументами InOtherPin. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает WeakConnectedPins.Add(InOtherPin)
```

<a id="sym-1058708"></a>

## SConvertInnerPin::RemoveConnection

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 363 · function

```
void SConvertInnerPin::RemoveConnection(TSharedPtr<SConvertInnerPin> InOtherPin)
```

Передаёт управление WeakConnectedPins.Remove с аргументами InOtherPin. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает WeakConnectedPins.Remove(InOtherPin)
```

<a id="sym-1058709"></a>

## SConvertInnerPin::RemoveAllConnections

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 368 · function

```
void SConvertInnerPin::RemoveAllConnections()
```

AST · строки 368–379

```
370 Перебор — for (TWeakPtr<SConvertInnerPin> WeakConnectedPin : WeakConnectedPins)
372   Если (TSharedPtr<SConvertInnerPin> ConnectedPin = WeakConnectedPin.Pin())
374     Вызывает ConnectedPin->RemoveConnection(SharedThis(this))
378 Вызывает WeakConnectedPins.Reset()
```

<a id="sym-1058710"></a>

## SConvertInnerPin::BreakConnections

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 381 · function

```
void SConvertInnerPin::BreakConnections()
```

AST · строки 381–387

```
383 Если (TSharedPtr<SGraphNodeMaterialConvert> OwningNode = WeakOwningNode.Pin())
385   Вызывает OwningNode->BreakConnections(SharedThis(this))
```

<a id="sym-1058711"></a>

## SConvertInnerPin::GetDefaultValueVisibility

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 389 · function

```
EVisibility SConvertInnerPin::GetDefaultValueVisibility() const
```

AST · строки 389–408

```
391 Объявляет — bool bIsVisible = false;
393 Если (bIsInputPin)
395   Если (TSharedPtr<SMaterialExpressionConvertGraphPin> OwningPin = WeakOwningPin.Pin())
398     Записывает в bIsVisible значение !OwningPin->IsConnected()
401 Иначе
404   Записывает в bIsVisible значение WeakConnectedPins.IsEmpty()
407 Возвращает bIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058712"></a>

## SConvertInnerPin::GetDefaultValue

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 410 · function

```
TOptional<float> SConvertInnerPin::GetDefaultValue() const
```

AST · строки 410–418

```
412 Объявляет — TSharedPtr<SGraphNodeMaterialConvert> OwningNode = WeakOwningNode.Pin();
413 Если (!OwningNode)
415   Возвращает TOptional<float>()
417 Возвращает OwningNode->GetDefaultValue(SharedThis(this))
```

<a id="sym-1058713"></a>

## SConvertInnerPin::SetDefaultValue

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 420 · function

```
void SConvertInnerPin::SetDefaultValue(float InDefaultValue,ETextCommit::Type CommitType)
```

AST · строки 420–429

```
422 Если (TSharedPtr<SGraphNodeMaterialConvert> OwningNode = WeakOwningNode.Pin())
424   Вызывает OwningNode->SetDefaultValue( SharedThis(this), InDefaultValue )
```

<a id="sym-1058714"></a>

## SConvertInnerPin::GetPinNameVisibility

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 431 · function

```
EVisibility SConvertInnerPin::GetPinNameVisibility() const
```

AST · строки 431–440

```
433 Объявляет — TSharedPtr<SMaterialExpressionConvertGraphPin> OwningPin = WeakOwningPin.Pin();
434 Если (OwningPin && OwningPin->GetInnerPins().Num() == 1)
436   Возвращает EVisibility::Collapsed
439 Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-1058715"></a>

## SConvertInnerPin::GetPinName

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 442 · function

```
FText SConvertInnerPin::GetPinName() const
```

AST · строки 442–458

```
444 Объявляет — TSharedPtr<SMaterialExpressionConvertGraphPin> OwningPin = WeakOwningPin.Pin();
445 Если (OwningPin && OwningPin->GetInnerPins().Num() == 1)
447   Возвращает INVTEXT("")
450 Выбор ветви — switch (ComponentIndex)
452   Ветка 0
452     Возвращает INVTEXT("R")
453   Ветка 1
453     Возвращает INVTEXT("G")
454   Ветка 2
454     Возвращает INVTEXT("B")
455   Ветка 3
455     Возвращает INVTEXT("A")
456   Ветка default
456     Возвращает INVTEXT("_")
```

<a id="sym-1058716"></a>

## SGraphNodeMaterialConvert::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 464 · function

```
void SGraphNodeMaterialConvert::Construct(const FArguments & InArgs,class UMaterialGraphNode * InNode)
```

AST · строки 464–469

```
466 Записывает в this->GraphNode значение InNode
467 Записывает в this->MaterialNode значение InNode
468 Вызывает this->UpdateGraphNode()
```

<a id="sym-1058717"></a>

## SGraphNodeMaterialConvert::CreatePinWidgets

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 471 · function

```
void SGraphNodeMaterialConvert::CreatePinWidgets()
```

AST · строки 471–497

```
473 Вызывает SGraphNodeMaterialBase::CreatePinWidgets()
475 Если (!MaterialNode)
477   Завершает вызов без значения
480 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
481 Если (!ConvertExpression)
483   Завершает вызов без значения
487 Перебор — for (const FMaterialExpressionConvertMapping& ConvertMapping : ConvertExpression->ConvertMappings)
489   Объявляет — TSharedPtr<SConvertInnerPin> InputInnerPin = GetInnerPin(true, ConvertMapping.InputIndex, ConvertMapping.InputComponentIndex);
490   Объявляет — TSharedPtr<SConvertInnerPin> OutputInnerPin = GetInnerPin(false, ConvertMapping.OutputIndex, ConvertMapping.OutputComponentIndex);
491   Если (InputInnerPin && OutputInnerPin)
493     Вызывает InputInnerPin->AddConnection(OutputInnerPin)
494     Вызывает OutputInnerPin->AddConnection(InputInnerPin)
```

<a id="sym-1058718"></a>

## SGraphNodeMaterialConvert::CreatePinWidget

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 499 · function

```
TSharedPtr<SGraphPin> SGraphNodeMaterialConvert::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат SNew с аргументами SMaterialExpressionConvertGraphPin, Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает SNew(SMaterialExpressionConvertGraphPin, Pin)
```

<a id="sym-1058719"></a>

## SGraphNodeMaterialConvert::AddPin

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 504 · function

```
void SGraphNodeMaterialConvert::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 504–511

```
506 Вызывает SGraphNodeMaterialBase::AddPin(PinToAdd)
509 Объявляет — TSharedRef<SMaterialExpressionConvertGraphPin> ConvertOuterPin = StaticCastSharedRef<SMaterialExpressionConvertGraphPin>(PinToAdd);
510 Вызывает ConvertOuterPin->CreateInnerPins(SharedThis(this))
```

<a id="sym-1058720"></a>

## SGraphNodeMaterialConvert::CreateInputSideAddButton

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 513 · function

```
void SGraphNodeMaterialConvert::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 513–531

```
515 Объявляет — TSharedRef<SButton> AddPinButton = StaticCastSharedRef<SButton>(AddPinButtonContent( LOCTEXT("GraphNodeMaterialConvert_AddInputPin", "Add Input"), LOCTEXT("GraphNodeMaterialConvert_AddInputPin_Tooltip", "Add an input to this convert node."), false /* bRightSide */ ));
521 Вызывает AddPinButton->SetOnClicked(FOnClicked::CreateSP(this, &SGraphNodeMaterialConvert::OnAddInputPinClicked))
523 Операция — InputBox->AddSlot() .FillHeight(1.f) .Padding(5.f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ AddPinButton ]
```

<a id="sym-1058721"></a>

## SGraphNodeMaterialConvert::CreateOutputSideAddButton

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 533 · function

```
void SGraphNodeMaterialConvert::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 533–551

```
535 Объявляет — TSharedRef<SButton> AddPinButton = StaticCastSharedRef<SButton>(AddPinButtonContent( LOCTEXT("GraphNodeMaterialConvert_AddOutputPin", "Add Output"), LOCTEXT("GraphNodeMaterialConvert_AddOutputPin_Tooltip", "Add an output to this convert node."), true /* bRightSide */ ));
541 Вызывает AddPinButton->SetOnClicked(FOnClicked::CreateSP(this, &SGraphNodeMaterialConvert::OnAddOutputPinClicked))
543 Операция — OutputBox->AddSlot() .FillHeight(1.f) .Padding(5.f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ AddPinButton ]
```

<a id="sym-1058722"></a>

## SGraphNodeMaterialConvert::IsAddPinButtonVisible

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 553 · function

```
EVisibility SGraphNodeMaterialConvert::IsAddPinButtonVisible() const
```

AST · строки 553–556

```
555 Возвращает EVisibility::Visible
```

<a id="sym-1058723"></a>

## SGraphNodeMaterialConvert::OnAddInputPinClicked

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 558 · function

```
FReply SGraphNodeMaterialConvert::OnAddInputPinClicked()
```

AST · строки 558–569

```
560 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), CreateAddPinContextMenu(/* bInputPin = */ true), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
568 Возвращает FReply::Handled()
```

<a id="sym-1058724"></a>

## SGraphNodeMaterialConvert::OnAddOutputPinClicked

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 571 · function

```
FReply SGraphNodeMaterialConvert::OnAddOutputPinClicked()
```

AST · строки 571–582

```
573 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), CreateAddPinContextMenu(/* bInputPin = */ false), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
581 Возвращает FReply::Handled()
```

<a id="sym-1058725"></a>

## SGraphNodeMaterialConvert::CreateAddPinContextMenu

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 584 · function

```
TSharedRef<SWidget> SGraphNodeMaterialConvert::CreateAddPinContextMenu(bool bInputPin)
```

AST · строки 584–610

```
586 Объявляет — FMenuBuilder ContextMenuBuilder(true, NULL);
588 Объявляет — static const EMaterialExpressionConvertType ConvertTypes[] = { EMaterialExpressionConvertType::Scalar, EMaterialExpressionConvertType::Vector2, EMaterialExpressionConvertType::Vector3, EMaterialExpressionConvertType::Vector4 };
596 Перебор — for (const EMaterialExpressionConvertType ConvertType : ConvertTypes)
598   Вызывает ContextMenuBuilder.AddMenuEntry( MaterialExpressionConvertType::ToText(ConvertType), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP( this, &SGraphNodeMaterialConvert::AddNewPin, bInputPin, ConvertType )) )
609 Возвращает ContextMenuBuilder.MakeWidget()
```

<a id="sym-1058726"></a>

## SGraphNodeMaterialConvert::AddNewPin

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 612 · function

```
void SGraphNodeMaterialConvert::AddNewPin(bool bInputPin,EMaterialExpressionConvertType ConvertType)
```

AST · строки 612–637

```
614 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
615 Если (!ConvertExpression)
617   Завершает вызов без значения
620 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddPin", "Add Pin"));
621 Вызывает ConvertExpression->Modify()
623 Если (bInputPin)
625   Объявляет — FMaterialExpressionConvertInput NewInput;
626   Записывает в NewInput.Type значение ConvertType
627   Вызывает ConvertExpression->ConvertInputs.Add(NewInput)
629 Иначе
631   Объявляет — FMaterialExpressionConvertOutput NewOutput;
632   Записывает в NewOutput.Type значение ConvertType
633   Вызывает ConvertExpression->ConvertOutputs.Add(NewOutput)
636 Вызывает MaterialNode->ReconstructNode()
```

<a id="sym-1058727"></a>

## SGraphNodeMaterialConvert::OnPaint

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 639 · function

```
int32 SGraphNodeMaterialConvert::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 639–700

```
649 Записывает в LayerId значение SGraphNodeMaterialBase::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled )
660 Если (GetCurrentLOD() <= EGraphRenderingLOD::LowDetail)
662   Возвращает LayerId
665 Если (!MaterialNode)
667   Возвращает LayerId
670 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
671 Если (!ConvertExpression)
673   Возвращает LayerId
676 Перебор — for (const FMaterialExpressionConvertMapping& ConvertMapping : ConvertExpression->ConvertMappings)
678   Объявляет — TSharedPtr<SConvertInnerPin> InputInnerPin = GetInnerPin(true, ConvertMapping.InputIndex, ConvertMapping.InputComponentIndex);
679   Объявляет — TSharedPtr<SConvertInnerPin> OutputInnerPin = GetInnerPin(false, ConvertMapping.OutputIndex, ConvertMapping.OutputComponentIndex);
680   Если (InputInnerPin && OutputInnerPin)
682     Объявляет — const FVector2f CurveStart = InputInnerPin->GetPinCenterAbsolute();
683     Объявляет — const FVector2f CurveEnd = OutputInnerPin->GetPinCenterAbsolute();
684     Вызывает MakeConnectionCurve(AllottedGeometry, OutDrawElements, LayerId, CurveStart, CurveEnd)
688 Если (CurrentDragDropOp.IsValid())
690   Если (TSharedPtr<SConvertInnerPin> SourcePin = CurrentDragDropOp->GetSourcePin())
692     Объявляет — const FVector2f CurveStart = SourcePin->GetPinCenterAbsolute();
693     Объявляет — const FVector2f CurveEnd = CurrentDragDropOp->GetScreenPosition() + Inverse(Args.GetWindowToDesktopTransform());
694     Вызывает MakeConnectionCurve(AllottedGeometry, OutDrawElements, LayerId, CurveStart, CurveEnd)
699 Возвращает LayerId
```

<a id="sym-1058728"></a>

## SGraphNodeMaterialConvert::FormConnection

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 702 · function

```
void SGraphNodeMaterialConvert::FormConnection(TSharedPtr<SConvertInnerPin> InnerPinA,TSharedPtr<SConvertInnerPin> InnerPinB)
```

AST · строки 702–749

```
704 Вызывает check(InnerPinA->IsInputPin() != InnerPinB->IsInputPin())
706 Если (!MaterialNode)
708   Завершает вызов без значения
711 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
712 Если (!ConvertExpression)
714   Завершает вызов без значения
717 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddConnection", "Convert Node: Add Connection"));
718 Вызывает ConvertExpression->Modify()
721 Объявляет — TSharedPtr<SConvertInnerPin> InputPin = InnerPinA->IsInputPin() ? InnerPinA : InnerPinB;
722 Объявляет — TSharedPtr<SConvertInnerPin> OutputPin = InnerPinA->IsInputPin() ? InnerPinB : InnerPinA;
724 Объявляет — FMaterialExpressionConvertMapping NewConvertMapping;
725 Записывает в NewConvertMapping.InputIndex значение InputPin->GetPinIndex()
726 Записывает в NewConvertMapping.InputComponentIndex значение InputPin->GetComponentIndex()
727 Записывает в NewConvertMapping.OutputIndex значение OutputPin->GetPinIndex()
728 Записывает в NewConvertMapping.OutputComponentIndex значение OutputPin->GetComponentIndex()
731 Вызывает ConvertExpression->ConvertMappings.RemoveAll( [&NewConvertMapping](const FMaterialExpressionConvertMapping& ExistingConvertMapping) { return ExistingConvertMapping.OutputIndex == NewConvertMapping.OutputIndex && ExistingConvertMapping.OutputComponentIndex == NewConvertMapping.OutputComponentIndex; } )
740 Вызывает ConvertExpression->ConvertMappings.Add(NewConvertMapping)
741 Вызывает ConvertExpression->RefreshNode()
744 Вызывает InputPin->AddConnection(OutputPin)
747 Вызывает OutputPin->RemoveAllConnections()
748 Вызывает OutputPin->AddConnection(InputPin)
```

<a id="sym-1058729"></a>

## SGraphNodeMaterialConvert::FormConnection::__anon149b818d0102

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 733 · function

```
SGraphNodeMaterialConvert::FormConnection::__anon149b818d0102(const FMaterialExpressionConvertMapping& ExistingConvertMapping)
```

Лямбда AST · строки 733–736

```
732 Захват лямбды — [&NewConvertMapping]
734 Возвращает ExistingConvertMapping.OutputIndex == NewConvertMapping.OutputIndex && ExistingConvertMapping.OutputComponentIndex == NewConvertMapping.OutputComponentIndex
```

<a id="sym-1058730"></a>

## SGraphNodeMaterialConvert::BreakConnections

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 751 · function

```
void SGraphNodeMaterialConvert::BreakConnections(TSharedPtr<SConvertInnerPin> InnerPin)
```

AST · строки 751–790

```
753 Вызывает check(InnerPin)
755 Если (!MaterialNode)
757   Завершает вызов без значения
760 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
761 Если (!ConvertExpression)
763   Завершает вызов без значения
766 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakConnections", "Convert Node: Break Connections"));
767 Вызывает ConvertExpression->Modify()
769 Объявляет — const bool bIsInputPin = InnerPin->IsInputPin();
770 Объявляет — const int32 PinIndex = InnerPin->GetPinIndex();
771 Объявляет — const int32 ComponentIndex = InnerPin->GetComponentIndex();
773 Вызывает ConvertExpression->ConvertMappings.RemoveAll( [bIsInputPin, PinIndex, ComponentIndex](const FMaterialExpressionConvertMapping& ExistingConvertMapping) { if (bIsInputPin) { return ExistingConvertMapping.InputIndex == PinIndex && ExistingConvertMapping.InputComponentIndex == ComponentIndex; } else { return ExistingConvertMapping.OutputIndex == PinIndex && ExistingConvertMapping.OutputComponentIndex == ComponentIndex; } } )
787 Вызывает ConvertExpression->RefreshNode()
789 Вызывает InnerPin->RemoveAllConnections()
```

<a id="sym-1058731"></a>

## SGraphNodeMaterialConvert::BreakConnections::__anon149b818d0202

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 775 · function

```
SGraphNodeMaterialConvert::BreakConnections::__anon149b818d0202(const FMaterialExpressionConvertMapping& ExistingConvertMapping)
```

Лямбда AST · строки 775–784

```
774 Захват лямбды — [bIsInputPin, PinIndex, ComponentIndex]
776 Если (bIsInputPin)
778   Возвращает ExistingConvertMapping.InputIndex == PinIndex && ExistingConvertMapping.InputComponentIndex == ComponentIndex
780 Иначе
782   Возвращает ExistingConvertMapping.OutputIndex == PinIndex && ExistingConvertMapping.OutputComponentIndex == ComponentIndex
```

<a id="sym-1058732"></a>

## SGraphNodeMaterialConvert::GetDefaultValue

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 792 · function

```
TOptional<float> SGraphNodeMaterialConvert::GetDefaultValue(TSharedPtr<const SConvertInnerPin> InnerPin) const
```

AST · строки 792–811

```
794 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
795 Если (!ConvertExpression)
797   Возвращает TOptional<float>()
800 Объявляет — const int32 PinIndex = InnerPin->GetPinIndex();
801 Объявляет — const int32 ComponentIndex = InnerPin->GetComponentIndex();
803 Если (InnerPin->IsInputPin())
805   Возвращает ConvertExpression->ConvertInputs[PinIndex].DefaultValue.Component(ComponentIndex)
807 Иначе
809   Возвращает ConvertExpression->ConvertOutputs[PinIndex].DefaultValue.Component(ComponentIndex)
```

<a id="sym-1058733"></a>

## SGraphNodeMaterialConvert::SetDefaultValue

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 813 · function

```
void SGraphNodeMaterialConvert::SetDefaultValue(TSharedPtr<SConvertInnerPin> InnerPin,const float InDefaultValue)
```

AST · строки 813–837

```
815 Объявляет — UMaterialExpressionConvert* ConvertExpression = Cast<UMaterialExpressionConvert>(MaterialNode->MaterialExpression);
816 Если (!ConvertExpression)
818   Завершает вызов без значения
821 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "SetPinDefaultValue", "Set Pin Default Value" ) );
822 Вызывает ConvertExpression->Modify()
824 Объявляет — const int32 PinIndex = InnerPin->GetPinIndex();
825 Объявляет — const int32 ComponentIndex = InnerPin->GetComponentIndex();
827 Если (InnerPin->IsInputPin())
829   Записывает в ConvertExpression->ConvertInputs[PinIndex].DefaultValue.Component(ComponentIndex) значение InDefaultValue
831 Иначе
833   Записывает в ConvertExpression->ConvertOutputs[PinIndex].DefaultValue.Component(ComponentIndex) значение InDefaultValue
836 Вызывает ConvertExpression->RefreshNode()
```

<a id="sym-1058734"></a>

## SGraphNodeMaterialConvert::GetInnerPin

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 839 · function

```
TSharedPtr<SConvertInnerPin> SGraphNodeMaterialConvert::GetInnerPin(bool bInputPin,const int32 InPinIndex,const int32 InComponentIndex) const
```

AST · строки 839–866

```
842 Объявляет — TSharedPtr<SMaterialExpressionConvertGraphPin> GraphPin = nullptr;
843 Если (bInputPin)
845   Если (InputPins.IsValidIndex(InPinIndex))
847     Записывает в GraphPin значение StaticCastSharedRef<SMaterialExpressionConvertGraphPin>(InputPins[InPinIndex])
850 Иначе
852   Если (OutputPins.IsValidIndex(InPinIndex))
854     Записывает в GraphPin значение StaticCastSharedRef<SMaterialExpressionConvertGraphPin>(OutputPins[InPinIndex])
859 Если (GraphPin.IsValid() && GraphPin->GetInnerPins().IsValidIndex(InComponentIndex))
861   Возвращает GraphPin->GetInnerPins()[InComponentIndex]
865 Возвращает nullptr
```

<a id="sym-1058735"></a>

## SGraphNodeMaterialConvert::MakeConnectionCurve

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialConvert.cpp, строка 868 · function

```
void SGraphNodeMaterialConvert::MakeConnectionCurve(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & InOutLayerId,const FVector2f & InCurveStart,const FVector2f & InCurveEnd) const
```

AST · строки 868–908

```
876 Объявляет — FVector2f LocalStart = InAllottedGeometry.AbsoluteToLocal(InCurveStart);
877 Объявляет — FVector2f LocalEnd = InAllottedGeometry.AbsoluteToLocal(InCurveEnd);
880 Если (LocalStart.X > LocalEnd.X)
882   Вызывает std::swap(LocalStart, LocalEnd)
885 Объявляет — const bool bAllValuesValid = (LocalStart.X != -FLT_MAX) && (LocalStart.Y != -FLT_MAX) && (LocalEnd.X != -FLT_MAX) && (LocalEnd.Y != -FLT_MAX);
891 Если (bAllValuesValid)
895   Объявляет — static const FVector2f Direction = FVector2f(100.0f, 0.0f);
897   Вызывает FSlateDrawElement::MakeSpline( OutDrawElements, ++InOutLayerId, InAllottedGeometry.ToPaintGeometry(), LocalStart, Direction, LocalEnd, Direction, 2 )
```

<a id="sym-1058736"></a>

## SGraphNodeMaterialCustom::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 15 · function

```
void SGraphNodeMaterialCustom::Construct(const FArguments & InArgs,class UMaterialGraphNode * InNode)
```

AST · строки 15–36

```
17 Записывает в this->GraphNode значение InNode
18 Записывает в this->MaterialNode значение InNode
21 Объявляет — FHLSLSyntaxHighlighterMarshaller::FSyntaxTextStyle CodeStyle( FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Normal"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Operator"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Keyword"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.String"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Number"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Comment"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.PreProcessorKeyword"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Error"));
31 Записывает в SyntaxHighlighter значение FHLSLSyntaxHighlighterMarshaller::Create(CodeStyle)
33 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
35 Вызывает this->UpdateGraphNode()
```

<a id="sym-1058737"></a>

## SGraphNodeMaterialCustom::CreateBelowPinControls

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 38 · function

```
void SGraphNodeMaterialCustom::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 38–90

```
40 Объявляет — UMaterialGraphNode_Custom* CustomNode = CastChecked<UMaterialGraphNode_Custom>(GraphNode);
41 Записывает в WeakCustomExpression значение Cast<UMaterialExpressionCustom>(MaterialNode->MaterialExpression)
43 Объявляет — TAttribute<FText> GetText;
44 Вызывает GetText.BindUObject(CustomNode, &UMaterialGraphNode_Custom::GetHlslText)
46 Объявляет — FOnTextCommitted TextCommit;
47 Вызывает TextCommit.BindUObject(CustomNode, &UMaterialGraphNode_Custom::OnCustomHlslTextCommitted)
49 Вызывает SAssignNew(ShaderTextBox, SMultiLineEditableTextBox) .AutoWrapText(false) .Margin(FMargin(5, 5, 5, 5)) .Text(GetText) .Visibility(this, &SGraphNodeMaterialCustom::CodeVisibility) .OnTextCommitted(TextCommit) .Marshaller(SyntaxHighlighter)
57 Объявляет — TSharedPtr<SVerticalBox> PreviewBox;
58 Вызывает SAssignNew(PreviewBox, SVerticalBox)
60 Вызывает SGraphNodeMaterialBase::CreateBelowPinControls(PreviewBox)
62 Операция — MainBox->AddSlot() .Padding(Settings->GetNonPinNodeBodyPadding()) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(10.f, 5.f, 10.f, 10.f)) [ ShaderTextBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ PreviewBox.ToSharedRef() ] ]
80 Операция — MainBox->AddSlot() .AutoHeight() .Padding(FMargin(10.f, 0.f, 10.f, 5.f)) [ SNew(STextBlock) .Text(NSLOCTEXT("MaterialEditor", "CustomNodePixelDiscard", "The code contains clip() or discard instructions.")) .ToolTipText(NSLOCTEXT("MaterialEditor", "CustomNodePixelDiscardWarning_Tooltip", "Use Blend Mode Masked to create supporting shaders.\nUse ContainsClipInstruction=No to override if this is a false positive.")) .Visibility(this, &SGraphNodeMaterialCustom::PixelDiscardVisibility) .AutoWrapText(true) ]
```

<a id="sym-1058738"></a>

## SGraphNodeMaterialCustom::CodeVisibility

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 92 · function

```
EVisibility SGraphNodeMaterialCustom::CodeVisibility() const
```

AST · строки 92–103

```
94 Объявляет — UMaterialGraphNode_Custom* CastedNode = CastChecked<UMaterialGraphNode_Custom>(GraphNode);
95 Если (!CastedNode)
97   Возвращает EVisibility::Collapsed
100 Объявляет — ECheckBoxState State = CastedNode->IsCodeViewChecked();
102 Возвращает (State == ECheckBoxState::Checked) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058739"></a>

## SGraphNodeMaterialCustom::PixelDiscardVisibility

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 105 · function

```
EVisibility SGraphNodeMaterialCustom::PixelDiscardVisibility() const
```

AST · строки 105–113

```
107 Объявляет — UMaterialExpressionCustom const* CustomExpression = WeakCustomExpression.Get();
108 Если (CustomExpression == nullptr)
110   Возвращает EVisibility::Collapsed
112 Возвращает CustomExpression->HasPixelDiscard() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058740"></a>

## SGraphNodeMaterialCustom::CreateAdvancedViewArrow

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 115 · function

```
void SGraphNodeMaterialCustom::CreateAdvancedViewArrow(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 115–147

```
117 Объявляет — UMaterialGraphNode_Custom* CustomNode = CastChecked<UMaterialGraphNode_Custom>(GraphNode);
119 Если (!CustomNode)
121   Завершает вызов без значения
124 Операция — MainBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(3, 0, 3, 3) [ SNew(SCheckBox) .Visibility(this, &SGraphNodeMaterialCustom::AdvancedViewArrowVisibility) .OnCheckStateChanged( this, &SGraphNodeMaterialCustom::OnAdvancedViewChanged ) .IsChecked( this, &SGraphNodeMaterialCustom::IsAdvancedViewChecked ) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) . Image(this, &SGraphNodeMaterialCustom::GetAdvancedViewArrow) ] ] ]
```

<a id="sym-1058741"></a>

## SGraphNodeMaterialCustom::AdvancedViewArrowVisibility

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 149 · function

```
EVisibility SGraphNodeMaterialCustom::AdvancedViewArrowVisibility() const
```

Выбирает возвращаемое выражение по условию GraphNode. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 149–153

```
152 Возвращает GraphNode ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1058742"></a>

## SGraphNodeMaterialCustom::OnAdvancedViewChanged

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 155 · function

```
void SGraphNodeMaterialCustom::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 155–161

```
157 Если (UMaterialGraphNode_Custom* CastedNode = Cast<UMaterialGraphNode_Custom>(GraphNode))
159   Вызывает CastedNode->OnCodeViewChanged(NewCheckedState)
```

<a id="sym-1058743"></a>

## SGraphNodeMaterialCustom::IsAdvancedViewChecked

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 163 · function

```
ECheckBoxState SGraphNodeMaterialCustom::IsAdvancedViewChecked() const
```

AST · строки 163–171

```
165 Если (UMaterialGraphNode_Custom* CastedNode = Cast<UMaterialGraphNode_Custom>(GraphNode))
167   Возвращает CastedNode->IsCodeViewChecked()
170 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1058744"></a>

## SGraphNodeMaterialCustom::GetAdvancedViewArrow

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialCustom.cpp, строка 176 · function

```
const FSlateBrush * SGraphNodeMaterialCustom::GetAdvancedViewArrow() const
```

AST · строки 176–187

```
178 Объявляет — UMaterialGraphNode_Custom* CastedNode = Cast<UMaterialGraphNode_Custom>(GraphNode);
179 Если (!CastedNode)
181   Возвращает FAppStyle::GetBrush(CHEVRON_UP)
184 Объявляет — ECheckBoxState State = CastedNode->IsCodeViewChecked();
186 Возвращает FAppStyle::GetBrush((State == ECheckBoxState::Checked) ? CHEVRON_UP : CHEVRON_DOWN)
```

<a id="sym-1058745"></a>

## SMaterialExpressionOperatorGraphPin::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 22 · function

```
void SMaterialExpressionOperatorGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 22–27

```
24 Записывает в ArrayIndex значение InArgs._ArrayIndex
25 Записывает в OperatorExpression значение InArgs._OperatorExpression
26 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1058746"></a>

## SMaterialExpressionOperatorGraphPin::GetDefaultValueWidget

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 30 · function

```
TSharedRef<SWidget> SMaterialExpressionOperatorGraphPin::GetDefaultValueWidget()
```

AST · строки 30–44

```
32 Возвращает SNew(SBox) .MinDesiredWidth(18.0f) .MaxDesiredWidth(400.0f) [ SNew(SNumericEntryBox<NumericType>) .EditableTextBoxStyle(FAppStyle::Get(), "Graph.EditableTextBox") .BorderForegroundColor(FSlateColor::UseForeground()) .Visibility(this, &SMaterialExpressionOperatorGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SMaterialExpressionOperatorGraphPin::GetDefaultValueIsEditable) .Value(this, &SMaterialExpressionOperatorGraphPin::GetNumericValue) .OnValueCommitted(this, &SMaterialExpressionOperatorGraphPin::SetNumericValue) ]
```

<a id="sym-1058747"></a>

## SMaterialExpressionOperatorGraphPin::GetNumericValue

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 47 · function

```
TOptional<NumericType> SMaterialExpressionOperatorGraphPin::GetNumericValue() const
```

AST · строки 47–54

```
49 Если (OperatorExpression && OperatorExpression->DynamicInputs.IsValidIndex(ArrayIndex))
51   Возвращает OperatorExpression->DynamicInputs[ArrayIndex].ConstValue
53 Возвращает {}
```

<a id="sym-1058748"></a>

## SMaterialExpressionOperatorGraphPin::SetNumericValue

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 57 · function

```
void SMaterialExpressionOperatorGraphPin::SetNumericValue(NumericType NewValue,ETextCommit::Type)
```

AST · строки 57–70

```
59 Если (OperatorExpression && OperatorExpression->DynamicInputs.IsValidIndex(ArrayIndex))
61   Объявляет — const FScopedTransaction Transaction(LOCTEXT("EditNodeConstValue", "Edit Const Value"));
62   Вызывает OperatorExpression->Modify()
63   Записывает в OperatorExpression->DynamicInputs[ArrayIndex].ConstValue значение NewValue
64   Вызывает OperatorExpression->RefreshNode()
65   Если (UEdGraph* Graph = GraphPinObj->GetOwningNode()->GetGraph())
67     Вызывает Graph->NotifyGraphChanged()
```

<a id="sym-1058749"></a>

## SGraphNodeMaterialOperator::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 76 · function

```
void SGraphNodeMaterialOperator::Construct(const FArguments & InArgs,class UMaterialGraphNode * InNode)
```

AST · строки 76–81

```
78 Записывает в this->GraphNode значение InNode
79 Записывает в this->MaterialNode значение InNode
80 Вызывает this->UpdateGraphNode()
```

<a id="sym-1058750"></a>

## SGraphNodeMaterialOperator::GetMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 83 · function

```
UMaterialExpressionOperator * SGraphNodeMaterialOperator::GetMaterialExpression() const
```

AST · строки 83–90

```
85 Если (auto GraphOp = Cast<UMaterialGraphNode_Operator>(GraphNode))
87   Возвращает Cast<UMaterialExpressionOperator>(GraphOp->MaterialExpression)
89 Возвращает nullptr
```

<a id="sym-1058751"></a>

## SGraphNodeMaterialOperator::CreateBelowPinControls

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 95 · function

```
void SGraphNodeMaterialOperator::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 95–117

```
97 Объявляет — UMaterialExpressionOperator* MaterialExpOperator = GetMaterialExpression();
98 Если (MaterialExpOperator && MaterialExpOperator->bAllowAddPin)
100   Объявляет — TSharedRef<SButton> AddPinButton = StaticCastSharedRef<SButton>(AddPinButtonContent( LOCTEXT("GraphNodeMaterial_Operator", "Add Input"), LOCTEXT("GraphNodeMaterial_Operator_Tooltip", "Add an input to this convert node."), false // bRightSide ));
106   Вызывает AddPinButton->SetOnClicked(FOnClicked::CreateSP(this, &SGraphNodeMaterialOperator::OnAddPinClicked))
108   Операция — MainBox->AddSlot() .FillHeight(1.f) .Padding(5.f) .VAlign(VAlign_Bottom) .HAlign(HAlign_Left) [ AddPinButton ]
```

<a id="sym-1058752"></a>

## SGraphNodeMaterialOperator::CreatePinWidget

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 122 · function

```
TSharedPtr<SGraphPin> SGraphNodeMaterialOperator::CreatePinWidget(UEdGraphPin * InPin) const
```

AST · строки 122–145

```
124 Объявляет — TArray<UEdGraphPin*> NewInputPins;
125 Перебор — for (UEdGraphPin* Pin : GraphNode->Pins)
127   Если (Pin->Direction == EGPD_Input)
129     Вызывает NewInputPins.Add(Pin)
133 Объявляет — const int32 Index = NewInputPins.IndexOfByKey(InPin);
134 Объявляет — UMaterialExpressionOperator* MaterialExpOperator = GetMaterialExpression();
136 Если (Index != INDEX_NONE && MaterialExpOperator)
138   Объявляет — FName PinName = MaterialExpOperator->GetInputName(Index);
139   Записывает в InPin->PinFriendlyName значение FText::FromName(PinName)
142 Возвращает SNew(SMaterialExpressionOperatorGraphPin<float>, InPin) .ArrayIndex(Index) .OperatorExpression(MaterialExpOperator)
```

<a id="sym-1058753"></a>

## SGraphNodeMaterialOperator::SetDefaultTitleAreaWidget

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 150 · function

```
void SGraphNodeMaterialOperator::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 150–167

```
152 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(FMargin(5, 5, 40, 5)) [ SAssignNew(OperatorButton, SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SGraphNodeMaterialOperator::OnOperatorMenuClicked) .ContentPadding(FMargin(4, 2)) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Dropdown"))) ] ]
166 Вызывает SGraphNodeMaterialBase::SetDefaultTitleAreaWidget(DefaultTitleAreaWidget)
```

<a id="sym-1058754"></a>

## SGraphNodeMaterialOperator::OnAddPinClicked

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 169 · function

```
FReply SGraphNodeMaterialOperator::OnAddPinClicked()
```

AST · строки 169–183

```
171 Объявляет — UMaterialExpressionOperator* MaterialExpOperator = GetMaterialExpression();
172 Если (MaterialExpOperator)
174   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddPinOperatorNode", "Add Pin on Operator Node"));
175   Вызывает MaterialExpOperator->Modify()
176   Вызывает MaterialExpOperator->AddInputPin()
177   Вызывает MaterialExpOperator->PostEditChange()
178   Вызывает MaterialExpOperator->RefreshNode()
179   Вызывает this->UpdateGraphNode()
180   Вызывает MaterialNode->ReconstructNode()
182 Возвращает FReply::Handled()
```

<a id="sym-1058755"></a>

## SGraphNodeMaterialOperator::BuildOperatorMenu

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 185 · function

```
TSharedRef<SWidget> SGraphNodeMaterialOperator::BuildOperatorMenu()
```

AST · строки 185–202

```
187 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
188 Объявляет — static const UEnum* EnumPtr = StaticEnum<EMaterialExpressionOperatorKind>();
189 Вызывает check(EnumPtr)
190 Цикл — for (int32 Idx = 0; Idx < EnumPtr->NumEnums() - 1; ++Idx)
192   Объявляет — const EMaterialExpressionOperatorKind Kind = static_cast<EMaterialExpressionOperatorKind>(EnumPtr->GetValueByIndex(Idx));
193   Объявляет — const FText Display = EnumPtr->GetDisplayNameTextByIndex(Idx);
194   Вызывает MenuBuilder.AddMenuEntry( Display, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SGraphNodeMaterialOperator::OnOperatorMenuSelected, Kind)) )
201 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1058756"></a>

## SGraphNodeMaterialOperator::OnOperatorMenuClicked

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 204 · function

```
FReply SGraphNodeMaterialOperator::OnOperatorMenuClicked()
```

AST · строки 204–222

```
206 Если (auto Button = OperatorButton.Pin())
208   Объявляет — TSharedRef<SWidget> MenuContent = BuildOperatorMenu();
209   Объявляет — FWidgetPath ButtonPath;
210   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(Button.ToSharedRef(), ButtonPath)
211   Вызывает FSlateApplication::Get().PushMenu( Button.ToSharedRef(), ButtonPath, MenuContent, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
219   Возвращает FReply::Handled()
221 Возвращает FReply::Unhandled()
```

<a id="sym-1058757"></a>

## SGraphNodeMaterialOperator::OnOperatorMenuSelected

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 224 · function

```
void SGraphNodeMaterialOperator::OnOperatorMenuSelected(EMaterialExpressionOperatorKind NewKind)
```

AST · строки 224–244

```
226 Если (UMaterialExpressionOperator* Expr = GetMaterialExpression())
228   Если (Expr->Operator != NewKind)
230     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeOperatorKind", "Change Operator Kind"));
231     Вызывает Expr->Modify()
232     Записывает в Expr->Operator значение NewKind
234     Объявляет — static const FName OperatorPropName = GET_MEMBER_NAME_CHECKED(UMaterialExpressionOperator, Operator);
235     Объявляет — FProperty* ChangedProp = FindFProperty<FProperty>(UMaterialExpressionOperator::StaticClass(), *OperatorPropName.ToString());
236     Объявляет — FPropertyChangedEvent PropEvent(ChangedProp);
237     Вызывает Expr->PostEditChangeProperty(PropEvent)
239     Вызывает Expr->RefreshNode()
240     Вызывает this->UpdateGraphNode()
241     Вызывает MaterialNode->ReconstructNode()
```

<a id="sym-1058758"></a>

## SGraphNodeMaterialOperator::GetOperatorDisplayName

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialOperator.cpp, строка 246 · function

```
FText SGraphNodeMaterialOperator::GetOperatorDisplayName() const
```

AST · строки 246–257

```
248 Если (UMaterialExpressionOperator* Expr = GetMaterialExpression())
250   Объявляет — static const UEnum* EnumPtr = StaticEnum<EMaterialExpressionOperatorKind>();
251   Если (EnumPtr)
253     Возвращает EnumPtr->GetDisplayNameTextByValue((int64)Expr->Operator)
256 Возвращает LOCTEXT("SelectOperator", "Select…")
```

<a id="sym-1058759"></a>

## SGraphNodeMaterialResult::Construct

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialResult.cpp, строка 37 · function

```
void SGraphNodeMaterialResult::Construct(const FArguments & InArgs,UMaterialGraphNode_Root * InNode)
```

AST · строки 37–45

```
39 Записывает в this->GraphNode значение InNode
40 Записывает в this->RootNode значение InNode
42 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
44 Вызывает this->UpdateGraphNode()
```

<a id="sym-1058760"></a>

## SGraphNodeMaterialResult::CreatePinWidgets

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialResult.cpp, строка 47 · function

```
void SGraphNodeMaterialResult::CreatePinWidgets()
```

AST · строки 47–86

```
50 Объявляет — UMaterialGraphNode_Base* MaterialGraphNode = Cast<UMaterialGraphNode_Base>(GraphNode);
51 Объявляет — UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(GraphNode->GetGraph());
53 Объявляет — bool bHideNoConnectionPins = false;
54 Если (OwnerGraphPanelPtr.IsValid())
56   Записывает в bHideNoConnectionPins значение OwnerGraphPanelPtr.Pin()->GetPinVisibility() == SGraphEditor::Pin_HideNoConnection
59 Перебор — for (UEdGraphPin* CurPin : MaterialGraphNode->Pins)
61   Объявляет — const bool bPinHasConections = CurPin->LinkedTo.Num() > 0;
63   Объявляет — bool bPinDesiresToBeHidden = bHideNoConnectionPins && !bPinHasConections;
64   Если (CurPin->PinType.PinCategory != UMaterialGraphSchema::PC_Exec)
66     Если (!MaterialGraph->MaterialInputs[CurPin->SourceIndex].IsVisiblePin(MaterialGraph->Material))
68       Записывает в bPinDesiresToBeHidden значение true
72   Если (!bPinDesiresToBeHidden)
74     Объявляет — TSharedPtr<SGraphPin> NewPin = CreatePinWidget(CurPin);
75     Вызывает check(NewPin.IsValid())
77     Если (CurPin->PinType.PinCategory != UMaterialGraphSchema::PC_Exec)
79       Объявляет — TSharedPtr<SToolTip> ToolTipWidget = IDocumentation::Get()->CreateToolTip(MaterialGraph->MaterialInputs[CurPin->SourceIndex].GetToolTip(), nullptr, FString(TEXT("")), FString(TEXT("")));
80       Вызывает NewPin->SetToolTip(ToolTipWidget.ToSharedRef())
83     Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1058761"></a>

## SGraphNodeMaterialResult::MoveTo

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialResult.cpp, строка 88 · function

```
void SGraphNodeMaterialResult::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 88–96

```
90 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
92 Записывает в RootNode->Material->EditorX значение RootNode->NodePosX
93 Записывает в RootNode->Material->EditorY значение RootNode->NodePosY
94 Вызывает RootNode->Material->MarkPackageDirty()
95 Вызывает RootNode->Material->MaterialGraph->MaterialDirtyDelegate.ExecuteIfBound()
```

<a id="sym-1058762"></a>

## SGraphNodeMaterialResult::PopulateMetaTag

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphNodeMaterialResult.cpp, строка 99 · function

```
void SGraphNodeMaterialResult::PopulateMetaTag(FGraphNodeMetaData * TagMeta) const
```

AST · строки 99–113

```
101 Если ( (GraphNode != nullptr) && (RootNode != nullptr) )
103   Объявляет — UMaterialGraph* OuterGraph = RootNode->GetTypedOuter<UMaterialGraph>();
104   Если (OuterGraph != nullptr)
106     Записывает в TagMeta->OuterName значение OuterGraph->OriginalMaterialFullName
108     Записывает в TagMeta->Tag значение FName(*FString::Printf(TEXT("MaterialResNode_%s"), *TagMeta->OuterName))
109     Вызывает TagMeta->GUID.Invalidate()
110     Записывает в TagMeta->FriendlyName значение FString::Printf(TEXT("Material Result node in %s"), *TagMeta->OuterName)
```

<a id="sym-1058763"></a>

## GetSubstrateWidgetColor0

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 29 · function

```
EStyleColor GetSubstrateWidgetColor0()
```

AST · строки 29–29

```
29 Возвращает EStyleColor::AccentBlue
```

<a id="sym-1058764"></a>

## GetSubstrateWidgetColor1

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 30 · function

```
EStyleColor GetSubstrateWidgetColor1()
```

AST · строки 30–30

```
30 Возвращает EStyleColor::AccentGreen
```

<a id="sym-1058765"></a>

## FSubstrateWidget::GetConnectionColor

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 31 · function

```
FLinearColor FSubstrateWidget::GetConnectionColor()
```

AST · строки 31–31

```
31 Возвращает FLinearColor(0.16f, 0.015f, 0.24f) * 4.f
```

<a id="sym-1058766"></a>

## FSubstrateWidget::HasInputSubstrateType

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 33 · function

```
bool FSubstrateWidget::HasInputSubstrateType(const UEdGraphPin * InPin)
```

AST · строки 33–65

```
35 Если (InPin == nullptr)
35   Возвращает false
37 Если (UMaterialGraphNode_Root* RootPinNode = Cast<UMaterialGraphNode_Root>(InPin->GetOwningNode()))
39   Если (RootPinNode->GetPinMaterialValueType(InPin) == MCT_Substrate)
41     Возвращает true
44 Если (UMaterialGraphNode* PinNode = Cast<UMaterialGraphNode>(InPin->GetOwningNode()))
46   Объявляет — FName TargetPinName = PinNode->GetShortenPinName(InPin->PinName);
48   Цикл — for (FExpressionInputIterator It{ PinNode->MaterialExpression }; It; ++It)
50     Объявляет — FName InputName = PinNode->MaterialExpression->GetInputName(It.Index);
51     Записывает в InputName значение PinNode->GetShortenPinName(InputName)
53     Если (InputName == TargetPinName)
55       Выбор ветви — switch (PinNode->MaterialExpression->GetInputValueType(It.Index))
57         Ветка MCT_Substrate
58           Возвращает true
60       Выходит из ближайшего цикла или switch — break;
64 Возвращает false
```

<a id="sym-1058767"></a>

## FSubstrateWidget::HasOutputSubstrateType

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 67 · function

```
bool FSubstrateWidget::HasOutputSubstrateType(const UEdGraphPin * InPin)
```

AST · строки 67–80

```
69 Если (InPin == nullptr || InPin->Direction != EGPD_Output)
69   Возвращает false
71 Если (UMaterialGraphNode* PinNode = Cast<UMaterialGraphNode>(InPin->GetOwningNode()))
73   Объявляет — const TArray<FExpressionOutput>& ExpressionOutputs = PinNode->MaterialExpression->GetOutputs();
74   Если (InPin->SourceIndex < ExpressionOutputs.Num() && PinNode->MaterialExpression->GetOutputValueType(InPin->SourceIndex) == MCT_Substrate)
76     Возвращает true
79 Возвращает false
```

<a id="sym-1058768"></a>

## InternalProcessOperator

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 82 · function

```
const TSharedRef<SWidget> InternalProcessOperator(const FSubstrateMaterialCompilationOutput & CompilationOutput,const FSubstrateOperator & Op,ESubstrateWidgetOutputType OutputType,const TArray<FGuid> & InGuid,EStyleColor OverrideColor,TSharedPtr<SWidget> & OutFeatureWidget)
```

AST · строки 82–335

```
90 Объявляет — const bool bIsCurrent = OutputType == ESubstrateWidgetOutputType::Node ? InGuid.Find(Op.MaterialExpressionGuid) != INDEX_NONE : false;
91 Объявляет — const EStyleColor Color0 = bIsCurrent ? GetSubstrateWidgetColor0() : OverrideColor;
92 Объявляет — const EStyleColor Color1 = bIsCurrent ? GetSubstrateWidgetColor1() : OverrideColor;
93 Выбор ветви — switch (Op.OperatorType)
95   Ветка SUBSTRATE_OPERATOR_WEIGHT
97     Объявляет — const EStyleColor Color = bIsCurrent ? EStyleColor::AccentGreen : OverrideColor;
98     Возвращает InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], OutputType, InGuid, Color, OutFeatureWidget)
100   Ветка SUBSTRATE_OPERATOR_VERTICAL
102     Объявляет — auto VerticalOperator = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], OutputType, InGuid, Color0, OutFeatureWidget) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[Op.RightIndex], OutputType, InGuid, Color1, OutFeatureWidget) ];
119     Возвращает VerticalOperator->AsShared()
121   Ветка SUBSTRATE_OPERATOR_HORIZONTAL
122   Ветка SUBSTRATE_OPERATOR_SELECT
124     Объявляет — auto HorizontalOperator = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], OutputType, InGuid, Color0, OutFeatureWidget) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[Op.RightIndex], OutputType, InGuid, Color1, OutFeatureWidget) ];
141     Возвращает HorizontalOperator->AsShared()
143   Ветка SUBSTRATE_OPERATOR_ADD
145     Объявляет — auto HorizontalOperator = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[Op.LeftIndex], OutputType, InGuid, Color0, OutFeatureWidget) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[Op.RightIndex], OutputType, InGuid, Color1, OutFeatureWidget) ];
162     Возвращает HorizontalOperator->AsShared()
164   Ветка SUBSTRATE_OPERATOR_BSDF_LEGACY
165   Ветка SUBSTRATE_OPERATOR_BSDF
167     Объявляет — auto GetEyeDesc = [&Op]() { FString EyeDesc = TEXT("Eye"); const bool bIrisN = Op.Has(ESubstrateBsdfFeature::EyeIrisNormalPluggedIn); const bool bIrisT = Op.Has(ESubstrateBsdfFeature::EyeIrisTangentPluggedIn); if (bIrisN || bIrisT) { EyeDesc += TEXT("Iris"); } if (bIrisN) { EyeDesc += TEXT("N"); } if (bIrisT) { EyeDesc += TEXT("T"); } EyeDesc += TEXT(" "); return EyeDesc; };
188     Объявляет — FString BSDFDesc = OutputType == ESubstrateWidgetOutputType::Node ? FString(TEXT("BSDF")) : FString::Printf(TEXT("BSDF (%s%s%s%s%s%s%s%s%s%s%s)") , Op.Has(ESubstrateBsdfFeature::EdgeColor) ? TEXT("F90 ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::SSS) ? TEXT("SSS ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::MFPPluggedIn) ? TEXT("MFP ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::Anisotropy) ? TEXT("Ani ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat) ? TEXT("2Ro ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::Fuzz) ? TEXT("Fuz ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::Glint) ? TEXT("Gli ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::SpecularProfile) ? TEXT("Spc ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::Eye) ? *GetEyeDesc() : TEXT("") , Op.Has(ESubstrateBsdfFeature::Hair) ? TEXT("Hai ") : TEXT("") , Op.Has(ESubstrateBsdfFeature::Toon) ? TEXT("Toon ") : TEXT("") );
204     Объявляет — static FString ToolTip;
205     Если (OutputType == ESubstrateWidgetOutputType::DetailPanel && ToolTip.IsEmpty())
207       Обновляет ToolTip операцией += с TEXT("SSS means the BSDF features subsurface profile or subsurface setup using MFP.\n")
208       Обновляет ToolTip операцией += с TEXT("MFP means the BSDF MFP is specified by the user.\n")
209       Обновляет ToolTip операцией += с TEXT("F90 means the BSDF edge specular color representing reflectivity at grazing angle is used.\n")
210       Обновляет ToolTip операцией += с TEXT("Fuz means the BSDF fuzz layer is enabled.\n")
211       Обновляет ToolTip операцией += с TEXT("2Ro means the BSDF either uses a second specular lob with a second roughness, or the legacy simple clear coat.\n")
212       Обновляет ToolTip операцией += с TEXT("Ani means the BSDF anisotropic specular lighting is used.\n")
213       Обновляет ToolTip операцией += с TEXT("Gli means the BSDF features glints.\n")
214       Обновляет ToolTip операцией += с TEXT("Spc means the BSDF features specular profile.\n")
215       Обновляет ToolTip операцией += с TEXT("Eye means the BSDF features eye is used.\n")
216       Обновляет ToolTip операцией += с TEXT("Hai means the BSDF features hair is used.\n")
220     Если (bIsCurrent && OutputType == ESubstrateWidgetOutputType::Node)
222       Объявляет — EMaterialSubSurfaceType SubSurfaceType = EMaterialSubSurfaceType(Op.SubSurfaceType);
223       Если (!Op.bIsBottom)
225         Записывает в SubSurfaceType значение EMaterialSubSurfaceType::MSS_SimpleVolume
227       Иначе
227         Если (!Op.Has(ESubstrateBsdfFeature::SSS))
229           Записывает в SubSurfaceType значение EMaterialSubSurfaceType::MSS_None
232       Объявляет — const ESubstrateBsdfFeature DisplayedFeatureMask = ESubstrateBsdfFeature::EdgeColor | ESubstrateBsdfFeature::Fuzz | ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat | ESubstrateBsdfFeature::Anisotropy | ESubstrateBsdfFeature::Glint | ESubstrateBsdfFeature::SpecularProfile;
240       Объявляет — const bool bHasFeatures = EnumHasAnyFlags(Op.BSDFFeatures, DisplayedFeatureMask);
242       Если (bHasFeatures || SubSurfaceType != EMaterialSubSurfaceType::MSS_None)
244         Объявляет — auto Features = SNew(SVerticalBox);
246         Если (SubSurfaceType != EMaterialSubSurfaceType::MSS_None)
248           Объявляет — const FString BehaviorHint = SubSurfaceType != EMaterialSubSurfaceType::MSS_SimpleVolume ? TEXT("Opaque") : TEXT("Translucent");
249           Объявляет — const FText SSSTypeName =StaticEnum<EMaterialSubSurfaceType>()->GetDisplayNameTextByValue(int64(SubSurfaceType));
250           Объявляет — const FText Message = FText::Format(FTextFormat::FromString(TEXT("SSS {0} ({1})")), SSSTypeName, FText::FromString(BehaviorHint));
252           Операция — Features->AddSlot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ SNew(SErrorText) .ErrorText(Message) .BackgroundColor(FSlateColor(FLinearColor(0.65f,0.25f,0.05f))) ]
264         Если (bHasFeatures)
266           Объявляет — auto HorizontalOperator = SNew(SHorizontalBox);
267           Объявляет — auto AddFeatureSlot = [&HorizontalOperator](FText Message) { HorizontalOperator->AddSlot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ SNew(SErrorText) .ErrorText(Message) .BackgroundColor(FSlateColor(FLinearColor(0.16f, 0.015f, 0.24f))) ]; };
281           Если (Op.Has(ESubstrateBsdfFeature::EdgeColor))
283             Вызывает AddFeatureSlot(FText::FromString(TEXT("F90")))
285           Если (Op.Has(ESubstrateBsdfFeature::Fuzz))
287             Вызывает AddFeatureSlot(FText::FromString(TEXT("Fuzz")))
289           Если (Op.Has(ESubstrateBsdfFeature::SecondRoughnessOrSimpleClearCoat))
291             Вызывает AddFeatureSlot(FText::FromString(TEXT("Dual Spec.")))
293           Если (Op.Has(ESubstrateBsdfFeature::Anisotropy))
295             Вызывает AddFeatureSlot(FText::FromString(TEXT("Aniso")))
297           Если (Op.Has(ESubstrateBsdfFeature::Glint))
299             Вызывает AddFeatureSlot(FText::FromString(TEXT("Glints")))
301           Если (Op.Has(ESubstrateBsdfFeature::SpecularProfile))
303             Вызывает AddFeatureSlot(FText::FromString(TEXT("Spec. Profile")))
306           Операция — Features->AddSlot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ HorizontalOperator ]
316         Записывает в OutFeatureWidget значение Features.ToSharedPtr()
320     Объявляет — const EStyleColor Color = OverrideColor != EStyleColor::MAX ? OverrideColor : (bIsCurrent ? EStyleColor::AccentGreen : EStyleColor::AccentGray);
321     Объявляет — const FSlateColor SlateColor = OutputType == ESubstrateWidgetOutputType::Node ? FSlateColor(Color) : FSlateColor(FLinearColor(0.16f, 0.015f, 0.24f));
322     Объявляет — auto BSDF = SNew(SErrorText) .ErrorText(FText::FromString(BSDFDesc)) .BackgroundColor(SlateColor) .ToolTipText(FText::FromString(ToolTip));
326     Возвращает BSDF->AsShared()
330 Объявляет — static FString NoVisualization = OutputType == ESubstrateWidgetOutputType::DetailPanel ? FString(TEXT("Tree Operator Error")) : FString();
331 Объявляет — auto TreeOperatorError = SNew(SErrorText) .ErrorText(FText::FromString(NoVisualization)) .BackgroundColor(FSlateColor(EStyleColor::AccentRed));
334 Возвращает TreeOperatorError->AsShared()
```

<a id="sym-1058769"></a>

## InternalProcessOperator::__anona05a11630102

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 168 · function

```
InternalProcessOperator::__anona05a11630102()
```

Лямбда AST · строки 168–186

```
167 Захват лямбды — [&Op]
169 Объявляет — FString EyeDesc = TEXT("Eye");
170 Объявляет — const bool bIrisN = Op.Has(ESubstrateBsdfFeature::EyeIrisNormalPluggedIn);
171 Объявляет — const bool bIrisT = Op.Has(ESubstrateBsdfFeature::EyeIrisTangentPluggedIn);
172 Если (bIrisN || bIrisT)
174   Обновляет EyeDesc операцией += с TEXT("Iris")
176 Если (bIrisN)
178   Обновляет EyeDesc операцией += с TEXT("N")
180 Если (bIrisT)
182   Обновляет EyeDesc операцией += с TEXT("T")
184 Обновляет EyeDesc операцией += с TEXT(" ")
185 Возвращает EyeDesc
```

<a id="sym-1058770"></a>

## InternalProcessOperator::__anona05a11630202

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 268 · function

```
InternalProcessOperator::__anona05a11630202(FText Message)
```

Лямбда AST · строки 268–279

```
267 Захват лямбды — [&HorizontalOperator]
269 Операция — HorizontalOperator->AddSlot() .AutoWidth() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ SNew(SErrorText) .ErrorText(Message) .BackgroundColor(FSlateColor(FLinearColor(0.16f, 0.015f, 0.24f))) ]
```

<a id="sym-1058771"></a>

## InternalProcessOperator

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 337 · function

```
const TSharedRef<SWidget> InternalProcessOperator(const FSubstrateMaterialCompilationOutput & CompilationOutput,const FSubstrateOperator & Op,ESubstrateWidgetOutputType OutputType,const TArray<FGuid> & InGuid,EStyleColor OverrideColor)
```

AST · строки 337–377

```
344 Объявляет — TSharedPtr<SWidget> FeatureWidget;
345 Объявляет — TSharedRef<SWidget> Topology = InternalProcessOperator(CompilationOutput, Op, OutputType, InGuid, OverrideColor, FeatureWidget);
346 Если (FeatureWidget)
348   Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ FeatureWidget.ToSharedRef() ] +SVerticalBox::Slot() .MinHeight(15) .FillHeight(1.f) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ SNullWidget::NullWidget ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(0.0f, 0.0f, 1.0f, 1.0f) [ Topology ]
373 Иначе
375   Возвращает Topology
```

<a id="sym-1058772"></a>

## FSubstrateWidget::ProcessOperator

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 378 · function

```
const TSharedRef<SWidget> FSubstrateWidget::ProcessOperator(const FSubstrateMaterialCompilationOutput & CompilationOutput)
```

AST · строки 378–381

```
380 Возвращает InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[CompilationOutput.RootOperatorIndex], ESubstrateWidgetOutputType::DetailPanel, TArray<FGuid>(), EStyleColor::MAX)
```

<a id="sym-1058773"></a>

## FSubstrateWidget::ProcessOperator

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 383 · function

```
const TSharedRef<SWidget> FSubstrateWidget::ProcessOperator(const FSubstrateMaterialCompilationOutput & CompilationOutput,const TArray<FGuid> & InGuid)
```

Возвращает результат InternalProcessOperator с аргументами CompilationOutput, CompilationOutput.Operators[CompilationOutput.RootOperatorIndex], ESubstrateWidgetOutputType::Node, InGuid, EStyleColor::MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает InternalProcessOperator(CompilationOutput, CompilationOutput.Operators[CompilationOutput.RootOperatorIndex], ESubstrateWidgetOutputType::Node, InGuid, EStyleColor::MAX)
```

<a id="sym-1058774"></a>

## FSubstrateWidget::GetPinColor

Source/Editor/MaterialEditor/Private/MaterialNodes/SGraphSubstrateMaterial.cpp, строка 388 · function

```
void FSubstrateWidget::GetPinColor(TSharedPtr<SGraphPin> & Out,const UMaterialGraphNode * InNode)
```

AST · строки 388–485

```
390 Если (!InNode || !InNode->MaterialExpression)
392   Завершает вызов без значения
395 Объявляет — const FLinearColor Color0 = USlateThemeManager::Get().GetColor(GetSubstrateWidgetColor0());
396 Объявляет — const FLinearColor Color1 = USlateThemeManager::Get().GetColor(GetSubstrateWidgetColor1());
398 Объявляет — FLinearColor ColorModifier = FLinearColor::Black;
399 Объявляет — bool bHasColorModifier = false;
401 Объявляет — const UEdGraphPin* Pin = Out->SGraphPin::GetPinObj();
402 Объявляет — const FName PinName = Pin->PinName;
403 Если (InNode->MaterialExpression->IsA(UMaterialExpressionSubstrateVerticalLayering::StaticClass()))
405   Если (PinName == InNode->MaterialExpression->GetInputName(0))
407     Записывает в bHasColorModifier значение true
408     Записывает в ColorModifier значение Color0
410   Иначе
410     Если (PinName == InNode->MaterialExpression->GetInputName(1))
412       Записывает в bHasColorModifier значение true
413       Записывает в ColorModifier значение Color1
416 Иначе
416   Если (InNode->MaterialExpression->IsA(UMaterialExpressionSubstrateHorizontalMixing::StaticClass()))
418     Если (PinName == InNode->MaterialExpression->GetInputName(1))
420       Записывает в bHasColorModifier значение true
421       Записывает в ColorModifier значение Color1
423     Иначе
423       Если (PinName == InNode->MaterialExpression->GetInputName(0))
425         Записывает в bHasColorModifier значение true
426         Записывает в ColorModifier значение Color0
429   Иначе
429     Если (InNode->MaterialExpression->IsA(UMaterialExpressionSubstrateSelect::StaticClass()))
431       Если (PinName == InNode->MaterialExpression->GetInputName(1))
433         Записывает в bHasColorModifier значение true
434         Записывает в ColorModifier значение Color1
436       Иначе
436         Если (PinName == InNode->MaterialExpression->GetInputName(0))
438           Записывает в bHasColorModifier значение true
439           Записывает в ColorModifier значение Color0
442     Иначе
442       Если (InNode->MaterialExpression->IsA(UMaterialExpressionSubstrateAdd::StaticClass()))
444         Если (PinName == InNode->MaterialExpression->GetInputName(0))
446           Записывает в bHasColorModifier значение true
447           Записывает в ColorModifier значение Color0
449         Иначе
449           Если (PinName == InNode->MaterialExpression->GetInputName(1))
451             Записывает в bHasColorModifier значение true
452             Записывает в ColorModifier значение Color1
455       Иначе
455         Если (InNode->MaterialExpression->IsA(UMaterialExpressionMaterialFunctionCall::StaticClass()) || InNode->MaterialExpression->IsA(UMaterialExpressionFunctionInput::StaticClass()) || InNode->MaterialExpression->IsA(UMaterialExpressionFunctionOutput::StaticClass()))
459           Объявляет — const EMaterialValueType PinType = UMaterialGraphSchema::GetMaterialIOValueType(Pin);
460           Если ((Out->GetDirection() == EGPD_Input || Out->GetDirection() == EGPD_Output) && (PinType & MCT_Substrate) != 0)
462             Записывает в bHasColorModifier значение true
463             Записывает в ColorModifier значение FSubstrateWidget::GetConnectionColor()
467 Если (InNode->MaterialExpression->IsA(UMaterialExpressionSubstrateBSDF::StaticClass()) && Out->GetDirection() == EGPD_Output && UMaterialGraphSchema::GetMaterialIOValueType(Pin) == MCT_Substrate)
469   Записывает в bHasColorModifier значение true
470   Записывает в ColorModifier значение FSubstrateWidget::GetConnectionColor()
472 Иначе
472   Если (Pin && UMaterialGraphSchema::GetMaterialIOValueType(Pin) == MCT_Substrate)
474     Если (!Out->IsConnected())
476       Записывает в bHasColorModifier значение true
477       Записывает в ColorModifier значение FSubstrateWidget::GetConnectionColor()
481 Если (bHasColorModifier)
483   Вызывает Out->SetPinColorModifier(ColorModifier)
```

<a id="sym-1058775"></a>

## SGraphPinMaterialInput::Construct

Source/Editor/MaterialEditor/Private/MaterialPins/SGraphPinMaterialInput.cpp, строка 16 · function

```
void SGraphPinMaterialInput::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 16–27

```
18 Объявляет — bool bUsePinColor = true;
19 Если (Substrate::IsSubstrateEnabled())
21   Если (UMaterialGraphSchema::GetMaterialIOValueType(InGraphPinObj) == MCT_Substrate)
23     Записывает в bUsePinColor значение false
26 Вызывает SGraphPin::Construct(SGraphPin::FArguments().UsePinColorForText(bUsePinColor), InGraphPinObj)
```

<a id="sym-1058776"></a>

## SGraphPinMaterialInput::GetPinColor

Source/Editor/MaterialEditor/Private/MaterialPins/SGraphPinMaterialInput.cpp, строка 29 · function

```
FSlateColor SGraphPinMaterialInput::GetPinColor() const
```

AST · строки 29–54

```
31 Вызывает check(GraphPinObj)
32 Объявляет — UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(GraphPinObj->GetOwningNode()->GetGraph());
33 Объявляет — const UMaterialGraphSchema* Schema = CastChecked<UMaterialGraphSchema>(MaterialGraph->GetSchema());
35 Если (MaterialGraph->IsInputActive(GraphPinObj))
37   Если (Substrate::IsSubstrateEnabled())
39     Если (UMaterialGraphSchema::GetMaterialIOValueType(GraphPinObj) == MCT_Substrate)
41       Возвращает FSlateColor(FSubstrateWidget::GetConnectionColor())
44   Если (const UMaterialShaderValueTypeObject* ValueTypeObj = Cast<UMaterialShaderValueTypeObject>(GraphPinObj->PinType.PinSubCategoryObject.Get()))
46     Возвращает FSlateColor(UMaterialGraphSchema::GetColorForConnectionType(ValueTypeObj->ValueType))
48   Возвращает Schema->ActivePinColor
50 Иначе
52   Возвращает Schema->InactivePinColor
```

<a id="sym-1058777"></a>

## SLayerHandle::Construct

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 72 · function

```
void SLayerHandle::Construct(const FArguments & InArgs)
```

AST · строки 72–80

```
74 Записывает в OwningStack значение InArgs._OwningStack
76 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1058778"></a>

## SLayerHandle::OnDragDetected

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 82 · function

```
FReply SLayerHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 82–98

```
84 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
87   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = CreateDragDropOperation(OwningStack.Pin());
88   Если (DragDropOp.IsValid())
90     Вызывает OwningStack.Pin()->OnLayerDragDetected()
91     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
96 Возвращает FReply::Unhandled()
```

<a id="sym-1058779"></a>

## SLayerHandle::CreateDragDropOperation

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 100 · function

```
TSharedPtr<FLayerDragDropOp> SLayerHandle::CreateDragDropOperation(TSharedPtr<IDraggableItem> InOwningStack)
```

AST · строки 100–105

```
102 Объявляет — TSharedPtr<FLayerDragDropOp> Operation = MakeShareable(new FLayerDragDropOp(InOwningStack));
104 Возвращает Operation
```

<a id="sym-1058780"></a>

## FMaterialPropertyHelpers::ShouldShowExpression

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 107 · function

```
EVisibility FMaterialPropertyHelpers::ShouldShowExpression(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance,FGetShowHiddenParameters ShowHiddenDelegate)
```

AST · строки 107–130

```
109 Объявляет — bool bShowHidden = true;
111 Вызывает ShowHiddenDelegate.ExecuteIfBound(bShowHidden)
113 Объявляет — bool bIsCooked = false;
114 Если (MaterialEditorInstance->SourceInstance)
116   Если (UMaterial* Material = MaterialEditorInstance->SourceInstance->GetMaterial())
118     Записывает в bIsCooked значение Material->GetPackage()->bIsCookedForEditor
122 Объявляет — const bool bShouldShowExpression = bShowHidden || MaterialEditorInstance->VisibleExpressions.Contains(Parameter->ParameterInfo) || bIsCooked;
124 Если (MaterialEditorInstance->bShowOnlyOverrides)
126   Возвращает (IsOverriddenExpression(Parameter) && bShouldShowExpression) ? EVisibility::Visible : EVisibility::Collapsed
129 Возвращает bShouldShowExpression ? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-1058781"></a>

## FMaterialPropertyHelpers::OnMaterialLayerAssetChanged

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 132 · function

```
void FMaterialPropertyHelpers::OnMaterialLayerAssetChanged(const struct FAssetData & InAssetData,int32 Index,EMaterialParameterAssociation MaterialType,TSharedPtr<class IPropertyHandle> InHandle,FMaterialLayersFunctions * InMaterialFunction)
```

AST · строки 132–161

```
134 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetLayerorBlendAsset", "Set Layer or Blend Asset"));
135 Вызывает InHandle->NotifyPreChange()
136 Объявляет — const FName FilterTag = FName(TEXT("MaterialFunctionUsage"));
137 Если (InAssetData.TagsAndValues.Contains(FilterTag) || InAssetData.AssetName == NAME_None)
139   Объявляет — UMaterialFunctionInterface* LayerFunction = Cast<UMaterialFunctionInterface>(InAssetData.GetAsset());
140   Выбор ветви — switch (MaterialType)
142     Ветка EMaterialParameterAssociation::LayerParameter
143       Если (InMaterialFunction->Layers[Index] != LayerFunction)
145         Записывает в InMaterialFunction->Layers[Index] значение LayerFunction
146         Вызывает InMaterialFunction->UnlinkLayerFromParent(Index)
148       Выходит из ближайшего цикла или switch — break;
149     Ветка EMaterialParameterAssociation::BlendParameter
150       Если (InMaterialFunction->Blends[Index] != LayerFunction)
152         Записывает в InMaterialFunction->Blends[Index] значение LayerFunction
153         Вызывает InMaterialFunction->UnlinkLayerFromParent(Index + 1)
155       Выходит из ближайшего цикла или switch — break;
156     Ветка default
157       Выходит из ближайшего цикла или switch — break;
160 Вызывает InHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1058782"></a>

## FMaterialPropertyHelpers::FilterLayerAssets

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 163 · function

```
bool FMaterialPropertyHelpers::FilterLayerAssets(const struct FAssetData & InAssetData,FMaterialLayersFunctions * LayerFunction,EMaterialParameterAssociation MaterialType,int32 Index)
```

AST · строки 163–259

```
165 Объявляет — bool bShouldAssetBeFilteredOut = true;
167 Объявляет — const FName FilterTag = FName(TEXT("MaterialFunctionUsage"));
168 Объявляет — FAssetDataTagMapSharedView::FFindTagResult MaterialFunctionUsage = InAssetData.TagsAndValues.FindTag(FilterTag);
169 Если (MaterialFunctionUsage.IsSet())
171   Объявляет — static const UEnum* FunctionUsageEnum = StaticEnum<EMaterialFunctionUsage>();
172   Если (!FunctionUsageEnum)
174     Возвращает bShouldAssetBeFilteredOut
177   Объявляет — const FName BaseTag = FName(TEXT("Base"));
178   Объявляет — FAssetDataTagMapSharedView::FFindTagResult Base = InAssetData.TagsAndValues.FindTag(BaseTag);
179   Объявляет — FSoftObjectPath AssetPath = LayerFunction->LayerStackCache != nullptr && Base.IsSet() ? FSoftObjectPath(Base.GetValue()) : InAssetData.ToSoftObjectPath();
181   Объявляет — FString RightPath;
182   Объявляет — bool bLegacyShouldRestrict = false;
183   Выбор ветви — switch (MaterialType)
185     Ветка EMaterialParameterAssociation::LayerParameter
187       Если (MaterialFunctionUsage.GetValue() == FunctionUsageEnum->GetNameStringByValue((int64)EMaterialFunctionUsage::Default) || MaterialFunctionUsage.GetValue() == FunctionUsageEnum->GetNameStringByValue((int64)EMaterialFunctionUsage::MaterialLayer))
191         Если (LayerFunction->LayerStackCache)
193           Записывает в bShouldAssetBeFilteredOut значение !LayerFunction->LayerStackCache->AvailableLayerPaths.Contains(AssetPath)
195         Иначе
197           Записывает в bShouldAssetBeFilteredOut значение false
198           Записывает в bLegacyShouldRestrict значение LayerFunction->EditorOnly.RestrictToLayerRelatives[Index]
199           Если (bLegacyShouldRestrict && LayerFunction->Layers[Index] != nullptr)
201             Записывает в RightPath значение LayerFunction->Layers[Index]->GetBaseFunction()->GetFName().ToString()
202             Если (RightPath.IsEmpty())
204               Записывает в RightPath значение LayerFunction->Layers[Index]->GetFName().ToString()
209       Выходит из ближайшего цикла или switch — break;
211     Ветка EMaterialParameterAssociation::BlendParameter
213       Если (MaterialFunctionUsage.GetValue() == FunctionUsageEnum->GetNameStringByValue((int64)EMaterialFunctionUsage::MaterialLayerBlend))
215         Если (LayerFunction->LayerStackCache)
217           Записывает в bShouldAssetBeFilteredOut значение !LayerFunction->LayerStackCache->AvailableBlendPaths.Contains(AssetPath)
219         Иначе
221           Записывает в bShouldAssetBeFilteredOut значение false
222           Записывает в bLegacyShouldRestrict значение LayerFunction->EditorOnly.RestrictToBlendRelatives[Index]
223           Если (bLegacyShouldRestrict && LayerFunction->Blends[Index] != nullptr)
225             Записывает в RightPath значение LayerFunction->Blends[Index]->GetBaseFunction()->GetFName().ToString()
226             Если (RightPath.IsEmpty())
228               Записывает в RightPath значение LayerFunction->Blends[Index]->GetFName().ToString()
233       Выходит из ближайшего цикла или switch — break;
235     Ветка default
236       Выходит из ближайшего цикла или switch — break;
239   Если (bLegacyShouldRestrict)
241     Объявляет — FString BaseString;
242     Объявляет — FString DiscardString;
243     Объявляет — FString CleanString;
244     Если (Base.IsSet())
246       Записывает в BaseString значение Base.GetValue()
247       Вызывает BaseString.Split(".", &DiscardString, &CleanString)
248       Вызывает CleanString.Split("'", &CleanString, &DiscardString)
250     Иначе
252       Записывает в CleanString значение InAssetData.AssetName.ToString()
255     Записывает в bShouldAssetBeFilteredOut значение CleanString != RightPath
258 Возвращает bShouldAssetBeFilteredOut
```

<a id="sym-1058783"></a>

## FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 261 · function

```
FReply FMaterialPropertyHelpers::OnClickedSaveNewMaterialInstance(UMaterialInterface * Parent,UObject * EditorObject)
```

AST · строки 261–297

```
263 Объявляет — const FString DefaultSuffix = TEXT("_Inst");
264 Объявляет — TArray<FEditorParameterGroup> ParameterGroups;
265 Объявляет — UMaterialEditorInstanceConstant* MaterialInstanceEditor = Cast<UMaterialEditorInstanceConstant>(EditorObject);
266 Если (MaterialInstanceEditor)
268   Записывает в ParameterGroups значение MaterialInstanceEditor->ParameterGroups
270 Объявляет — UMaterialEditorPreviewParameters* MaterialEditor = Cast<UMaterialEditorPreviewParameters>(EditorObject);
271 Если (MaterialEditor)
273   Записывает в ParameterGroups значение MaterialEditor->ParameterGroups
275 Если (!MaterialEditor && !MaterialInstanceEditor)
277   Возвращает FReply::Unhandled()
280 Если (Parent)
283   Объявляет — FString Name;
284   Объявляет — FString PackageName;
285   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
286   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Parent->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
288   Объявляет — UMaterialInstanceConstantFactoryNew* Factory = NewObject<UMaterialInstanceConstantFactoryNew>();
289   Записывает в Factory->InitialParent значение Parent
291   Объявляет — UObject* Child = AssetToolsModule.Get().CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialInstanceConstant::StaticClass(), Factory);
292   Объявляет — UMaterialInstanceConstant* ChildInstance = Cast<UMaterialInstanceConstant>(Child);
293   Вызывает CopyMaterialToInstance(ChildInstance, ParameterGroups)
296 Возвращает FReply::Handled()
```

<a id="sym-1058784"></a>

## FMaterialPropertyHelpers::CopyMaterialToInstance

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 299 · function

```
void FMaterialPropertyHelpers::CopyMaterialToInstance(UMaterialInstanceConstant * ChildInstance,TArray<FEditorParameterGroup> & ParameterGroups)
```

AST · строки 299–331

```
301 Если (ChildInstance)
303   Если (ChildInstance->IsTemplate(RF_ClassDefaultObject) == false)
305     Вызывает ChildInstance->MarkPackageDirty()
306     Вызывает ChildInstance->ClearParameterValuesEditorOnly()
308     Объявляет — FMaterialInstanceParameterUpdateContext UpdateContext(ChildInstance);
311     Цикл — for (int32 GroupIdx = 0; GroupIdx < ParameterGroups.Num(); GroupIdx++)
313       Объявляет — FEditorParameterGroup& Group = ParameterGroups[GroupIdx];
314       Цикл — for (int32 ParameterIdx = 0; ParameterIdx < Group.Parameters.Num(); ParameterIdx++)
316         Объявляет — UDEditorParameterValue* Parameter = Group.Parameters[ParameterIdx];
317         Если (Parameter && Parameter->bOverride)
319           Объявляет — FMaterialParameterMetadata ParameterResult;
320           Если (Parameter->GetValue(ParameterResult))
322             Вызывает UpdateContext.SetParameterValueEditorOnly(Parameter->ParameterInfo, ParameterResult)
```

<a id="sym-1058785"></a>

## FMaterialPropertyHelpers::TransitionAndCopyParameters

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 334 · function

```
void FMaterialPropertyHelpers::TransitionAndCopyParameters(UMaterialInstanceConstant * ChildInstance,TArray<FEditorParameterGroup> & ParameterGroups,bool bForceCopy)
```

AST · строки 334–365

```
336 Если (ChildInstance)
338   Если (ChildInstance->IsTemplate(RF_ClassDefaultObject) == false)
340     Вызывает ChildInstance->MarkPackageDirty()
341     Вызывает ChildInstance->ClearParameterValuesEditorOnly()
344     Объявляет — FMaterialInstanceParameterUpdateContext UpdateContext(ChildInstance);
345     Цикл — for (int32 GroupIdx = 0; GroupIdx < ParameterGroups.Num(); GroupIdx++)
347       Объявляет — FEditorParameterGroup& Group = ParameterGroups[GroupIdx];
348       Цикл — for (int32 ParameterIdx = 0; ParameterIdx < Group.Parameters.Num(); ParameterIdx++)
350         Объявляет — UDEditorParameterValue* Parameter = Group.Parameters[ParameterIdx];
351         Если (Parameter && (Parameter->bOverride || bForceCopy))
353           Объявляет — FMaterialParameterMetadata EditorValue;
354           Если (Parameter->GetValue(EditorValue))
356             Объявляет — FMaterialParameterInfo TransitionedScalarInfo = FMaterialParameterInfo();
357             Записывает в TransitionedScalarInfo.Name значение Parameter->ParameterInfo.Name
358             Вызывает UpdateContext.SetParameterValueEditorOnly(TransitionedScalarInfo, EditorValue)
```

<a id="sym-1058786"></a>

## FMaterialPropertyHelpers::OnClickedSaveNewFunctionInstance

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 367 · function

```
FReply FMaterialPropertyHelpers::OnClickedSaveNewFunctionInstance(class UMaterialFunctionInterface * Object,class UMaterialInterface * PreviewMaterial,UObject * EditorObject)
```

AST · строки 367–456

```
369 Объявляет — const FString DefaultSuffix = TEXT("_Inst");
370 Объявляет — TArray<FEditorParameterGroup> ParameterGroups;
371 Объявляет — UMaterialEditorInstanceConstant* MaterialInstanceEditor = Cast<UMaterialEditorInstanceConstant>(EditorObject);
372 Объявляет — UMaterialInterface* FunctionPreviewMaterial = nullptr;
373 Если (MaterialInstanceEditor)
375   Записывает в ParameterGroups значение MaterialInstanceEditor->ParameterGroups
376   Записывает в FunctionPreviewMaterial значение MaterialInstanceEditor->SourceInstance
378 Объявляет — UMaterialEditorPreviewParameters* MaterialEditor = Cast<UMaterialEditorPreviewParameters>(EditorObject);
379 Если (MaterialEditor)
381   Записывает в ParameterGroups значение MaterialEditor->ParameterGroups
382   Записывает в FunctionPreviewMaterial значение PreviewMaterial
384 Если (!MaterialEditor && !MaterialInstanceEditor)
386   Возвращает FReply::Unhandled()
389 Если (Object)
391   Объявляет — UMaterial* EditedMaterial = Cast<UMaterial>(FunctionPreviewMaterial);
392   Если (EditedMaterial)
395     Объявляет — UMaterialInstanceConstant* ProxyMaterial = NewObject<UMaterialInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional);
396     Вызывает ProxyMaterial->SetParentEditorOnly(EditedMaterial)
397     Вызывает ProxyMaterial->PreEditChange(NULL)
398     Вызывает ProxyMaterial->PostEditChange()
399     Вызывает CopyMaterialToInstance(ProxyMaterial, ParameterGroups)
400     Записывает в FunctionPreviewMaterial значение ProxyMaterial
403   Объявляет — FString Name;
404   Объявляет — FString PackageName;
405   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
406   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
409   Объявляет — UObject* Child;
410   Если (Object->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayer)
412     Объявляет — UMaterialFunctionMaterialLayerInstanceFactory* LayerFactory = NewObject<UMaterialFunctionMaterialLayerInstanceFactory>();
413     Записывает в LayerFactory->InitialParent значение Object
414     Записывает в Child значение AssetToolsModule.Get().CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialFunctionMaterialLayerInstance::StaticClass(), LayerFactory)
416   Иначе
416     Если (Object->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayerBlend)
418       Объявляет — UMaterialFunctionMaterialLayerBlendInstanceFactory* BlendFactory = NewObject<UMaterialFunctionMaterialLayerBlendInstanceFactory>();
419       Записывает в BlendFactory->InitialParent значение Object
420       Записывает в Child значение AssetToolsModule.Get().CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialFunctionMaterialLayerBlendInstance::StaticClass(), BlendFactory)
422     Иначе
424       Объявляет — UMaterialFunctionInstanceFactory* Factory = NewObject<UMaterialFunctionInstanceFactory>();
425       Записывает в Factory->InitialParent значение Object
426       Записывает в Child значение AssetToolsModule.Get().CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialFunctionInstance::StaticClass(), Factory)
429   Объявляет — UMaterialFunctionInstance* ChildInstance = Cast<UMaterialFunctionInstance>(Child);
430   Если (ChildInstance)
432     Если (ChildInstance->IsTemplate(RF_ClassDefaultObject) == false)
434       Вызывает ChildInstance->MarkPackageDirty()
435       Вызывает ChildInstance->SetParent(Object)
436       Объявляет — UMaterialInstance* EditedInstance = Cast<UMaterialInstance>(FunctionPreviewMaterial);
437       Если (EditedInstance)
439         Записывает в ChildInstance->ScalarParameterValues значение EditedInstance->ScalarParameterValues
440         Записывает в ChildInstance->VectorParameterValues значение EditedInstance->VectorParameterValues
441         Записывает в ChildInstance->DoubleVectorParameterValues значение EditedInstance->DoubleVectorParameterValues
442         Записывает в ChildInstance->TextureParameterValues значение EditedInstance->TextureParameterValues
443         Записывает в ChildInstance->TextureCollectionParameterValues значение EditedInstance->TextureCollectionParameterValues
444         Записывает в ChildInstance->RuntimeVirtualTextureParameterValues значение EditedInstance->RuntimeVirtualTextureParameterValues
445         Записывает в ChildInstance->SparseVolumeTextureParameterValues значение EditedInstance->SparseVolumeTextureParameterValues
446         Записывает в ChildInstance->FontParameterValues значение EditedInstance->FontParameterValues
448         Объявляет — const FStaticParameterSet& StaticParameters = EditedInstance->GetStaticParameters();
449         Записывает в ChildInstance->StaticSwitchParameterValues значение StaticParameters.StaticSwitchParameters
450         Записывает в ChildInstance->StaticComponentMaskParameterValues значение StaticParameters.EditorOnly.StaticComponentMaskParameters
455 Возвращает FReply::Handled()
```

<a id="sym-1058787"></a>

## FMaterialPropertyHelpers::OnClickedSaveNewLayerInstance

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 459 · function

```
FReply FMaterialPropertyHelpers::OnClickedSaveNewLayerInstance(class UMaterialFunctionInterface * Object,TSharedPtr<FSortedParamData> InSortedData)
```

AST · строки 459–550

```
461 Объявляет — const FString DefaultSuffix = TEXT("_Inst");
462 Объявляет — TArray<FEditorParameterGroup> ParameterGroups;
463 Объявляет — UMaterialInterface* FunctionPreviewMaterial = nullptr;
464 Если (Object)
466   Записывает в FunctionPreviewMaterial значение Object->GetPreviewMaterial()
468 Перебор — for (TSharedPtr<FSortedParamData> Group : InSortedData->Children)
470   Объявляет — FEditorParameterGroup DuplicatedGroup = FEditorParameterGroup();
471   Записывает в DuplicatedGroup.GroupAssociation значение Group->Group.GroupAssociation
472   Записывает в DuplicatedGroup.GroupName значение Group->Group.GroupName
473   Записывает в DuplicatedGroup.GroupSortPriority значение Group->Group.GroupSortPriority
474   Перебор — for (UDEditorParameterValue* Parameter : Group->Group.Parameters)
476     Если (Parameter->ParameterInfo.Index == InSortedData->ParameterInfo.Index)
478       Вызывает DuplicatedGroup.Parameters.Add(Parameter)
481   Вызывает ParameterGroups.Add(DuplicatedGroup)
484 Если (Object)
486   Объявляет — UMaterialInterface* EditedMaterial = FunctionPreviewMaterial;
487   Если (EditedMaterial)
489     Объявляет — UMaterialInstanceConstant* ProxyMaterial = NewObject<UMaterialInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional);
490     Вызывает ProxyMaterial->SetParentEditorOnly(EditedMaterial)
491     Вызывает ProxyMaterial->PreEditChange(NULL)
492     Вызывает ProxyMaterial->PostEditChange()
493     Вызывает TransitionAndCopyParameters(ProxyMaterial, ParameterGroups)
494     Записывает в FunctionPreviewMaterial значение ProxyMaterial
497   Объявляет — FString Name;
498   Объявляет — FString PackageName;
499   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
500   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
503   Объявляет — UObject* Child;
504   Если (Object->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayer)
506     Объявляет — UMaterialFunctionMaterialLayerInstanceFactory* LayerFactory = NewObject<UMaterialFunctionMaterialLayerInstanceFactory>();
507     Записывает в LayerFactory->InitialParent значение Object
508     Записывает в Child значение AssetToolsModule.Get().CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialFunctionMaterialLayerInstance::StaticClass(), LayerFactory)
510   Иначе
510     Если (Object->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayerBlend)
512       Объявляет — UMaterialFunctionMaterialLayerBlendInstanceFactory* BlendFactory = NewObject<UMaterialFunctionMaterialLayerBlendInstanceFactory>();
513       Записывает в BlendFactory->InitialParent значение Object
514       Записывает в Child значение AssetToolsModule.Get().CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialFunctionMaterialLayerBlendInstance::StaticClass(), BlendFactory)
516     Иначе
518       Объявляет — UMaterialFunctionInstanceFactory* Factory = NewObject<UMaterialFunctionInstanceFactory>();
519       Записывает в Factory->InitialParent значение Object
520       Записывает в Child значение AssetToolsModule.Get().CreateAssetWithDialog(Name, FPackageName::GetLongPackagePath(PackageName), UMaterialFunctionInstance::StaticClass(), Factory)
523   Объявляет — UMaterialFunctionInstance* ChildInstance = Cast<UMaterialFunctionInstance>(Child);
524   Если (ChildInstance)
526     Если (ChildInstance->IsTemplate(RF_ClassDefaultObject) == false)
528       Вызывает ChildInstance->MarkPackageDirty()
529       Вызывает ChildInstance->SetParent(Object)
530       Объявляет — UMaterialInstance* EditedInstance = Cast<UMaterialInstance>(FunctionPreviewMaterial);
531       Если (EditedInstance)
533         Записывает в ChildInstance->ScalarParameterValues значение EditedInstance->ScalarParameterValues
534         Записывает в ChildInstance->VectorParameterValues значение EditedInstance->VectorParameterValues
535         Записывает в ChildInstance->DoubleVectorParameterValues значение EditedInstance->DoubleVectorParameterValues
536         Записывает в ChildInstance->TextureParameterValues значение EditedInstance->TextureParameterValues
537         Записывает в ChildInstance->TextureCollectionParameterValues значение EditedInstance->TextureCollectionParameterValues
538         Записывает в ChildInstance->RuntimeVirtualTextureParameterValues значение EditedInstance->RuntimeVirtualTextureParameterValues
539         Записывает в ChildInstance->SparseVolumeTextureParameterValues значение EditedInstance->SparseVolumeTextureParameterValues
540         Записывает в ChildInstance->FontParameterValues значение EditedInstance->FontParameterValues
542         Объявляет — const FStaticParameterSet& StaticParameters = EditedInstance->GetStaticParameters();
543         Записывает в ChildInstance->StaticSwitchParameterValues значение StaticParameters.StaticSwitchParameters
544         Записывает в ChildInstance->StaticComponentMaskParameterValues значение StaticParameters.EditorOnly.StaticComponentMaskParameters
549 Возвращает FReply::Handled()
```

<a id="sym-1058788"></a>

## FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 552 · function

```
bool FMaterialPropertyHelpers::ShouldCreatePropertyRowForParameter(UDEditorParameterValue * Parameter)
```

AST · строки 552–571

```
554 Если (UDEditorMaterialLayersParameterValue* LayersParam = Cast<UDEditorMaterialLayersParameterValue>(Parameter))
557   Возвращает false
559 Иначе
559   Если (UDEditorParameterCollectionParameterValue* ParamCollectionParam = Cast<UDEditorParameterCollectionParameterValue>(Parameter))
562     Возвращает false
564   Иначе
564     Если (FMaterialPropertyHelpers::UsesCustomPrimitiveData(Parameter))
567       Возвращает false
570 Возвращает true
```

<a id="sym-1058789"></a>

## FMaterialPropertyHelpers::ShouldCreateChildPropertiesForParameter

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 573 · function

```
bool FMaterialPropertyHelpers::ShouldCreateChildPropertiesForParameter(UDEditorParameterValue * Parameter)
```

AST · строки 573–582

```
575 Если (UDEditorStaticComponentMaskParameterValue* CompMaskParam = Cast<UDEditorStaticComponentMaskParameterValue>(Parameter))
578   Возвращает false
581 Возвращает true
```

<a id="sym-1058790"></a>

## FMaterialPropertyHelpers::ConfigurePropertyRowForParameter

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 584 · function

```
void FMaterialPropertyHelpers::ConfigurePropertyRowForParameter(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorInstanceConstant * MaterialEditorInstance,const FMaterialParameterPropertyRowOverrides & RowOverrides)
```

AST · строки 584–620

```
587 Вызывает PropertyRow .DisplayName(FText::FromName(Parameter->ParameterInfo.Name)) .ToolTip(FMaterialPropertyHelpers::GetParameterTooltip(Parameter, MaterialEditorInstance)) .OverrideResetToDefault(FMaterialPropertyHelpers::CreateResetToDefaultOverride(Parameter, MaterialEditorInstance, ParameterValueProperty))
593 Если (RowOverrides.Visibility.IsSet())
595   Вызывает PropertyRow.Visibility(RowOverrides.Visibility)
597 Иначе
599   Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FMaterialPropertyHelpers::ShouldShowExpression, Parameter, MaterialEditorInstance, RowOverrides.ShowHiddenDelegate)))
603 Объявляет — TAttribute<bool> EditConditionValue = RowOverrides.EditConditionValue;
604 Если (!EditConditionValue.IsSet())
606   Записывает в EditConditionValue значение TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateStatic(&FMaterialPropertyHelpers::IsOverriddenExpression, Parameter))
609 Объявляет — FOnBooleanValueChanged OnEditConditionValueChanged;
610 Если (RowOverrides.OnEditConditionValueChanged.IsSet())
612   Записывает в OnEditConditionValueChanged значение RowOverrides.OnEditConditionValueChanged.GetValue()
614 Иначе
616   Записывает в OnEditConditionValueChanged значение FOnBooleanValueChanged::CreateStatic(&FMaterialPropertyHelpers::OnOverrideParameter, Parameter, MaterialEditorInstance)
619 Вызывает PropertyRow.EditCondition(EditConditionValue, OnEditConditionValueChanged)
```

<a id="sym-1058791"></a>

## FMaterialPropertyHelpers::SetPropertyRowParameterWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 622 · function

```
void FMaterialPropertyHelpers::SetPropertyRowParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

AST · строки 622–760

```
624 Объявляет — bool bUseDefaultWidget = false;
627 Если (UDEditorStaticComponentMaskParameterValue* CompMaskParam = Cast<UDEditorStaticComponentMaskParameterValue>(Parameter))
630   Вызывает SetPropertyRowMaskParameterWidget(PropertyRow, Parameter, ParameterValueProperty)
632 Иначе
632   Если (UDEditorTextureParameterValue* TextureParam = Cast<UDEditorTextureParameterValue>(Parameter))
635     Вызывает SetPropertyRowTextureParameterWidget(PropertyRow, Parameter, ParameterValueProperty, MaterialEditorParameters)
637   Иначе
637     Если (UDEditorVectorParameterValue* VectorParam = Cast<UDEditorVectorParameterValue>(Parameter))
641       Если (VectorParam->bUseCustomPrimitiveData)
643         Завершает вызов без значения
647       Объявляет — static const FName Red("R");
648       Объявляет — static const FName Green("G");
649       Объявляет — static const FName Blue("B");
650       Объявляет — static const FName Alpha("A");
651       Если (!VectorParam->ChannelNames.R.IsEmpty())
653         Вызывает ParameterValueProperty->GetChildHandle(Red)->SetPropertyDisplayName(VectorParam->ChannelNames.R)
655       Если (!VectorParam->ChannelNames.G.IsEmpty())
657         Вызывает ParameterValueProperty->GetChildHandle(Green)->SetPropertyDisplayName(VectorParam->ChannelNames.G)
659       Если (!VectorParam->ChannelNames.B.IsEmpty())
661         Вызывает ParameterValueProperty->GetChildHandle(Blue)->SetPropertyDisplayName(VectorParam->ChannelNames.B)
663       Если (!VectorParam->ChannelNames.A.IsEmpty())
665         Вызывает ParameterValueProperty->GetChildHandle(Alpha)->SetPropertyDisplayName(VectorParam->ChannelNames.A)
669       Если (VectorParam->bIsUsedAsChannelMask)
671         Вызывает SetPropertyRowVectorChannelMaskParameterWidget(PropertyRow, Parameter, ParameterValueProperty, MaterialEditorParameters)
673       Иначе
675         Записывает в bUseDefaultWidget значение true
678     Иначе
678       Если (UDEditorScalarParameterValue* ScalarParam = Cast<UDEditorScalarParameterValue>(Parameter))
682         Если (ScalarParam->bUseCustomPrimitiveData)
684           Завершает вызов без значения
688         Если (ScalarParam->AtlasData.bIsUsedAsAtlasPosition)
690           Вызывает SetPropertyRowScalarAtlasPositionParameterWidget(PropertyRow, Parameter, ParameterValueProperty, MaterialEditorParameters)
692         Иначе
695           Если (ScalarParam->SliderMax > ScalarParam->SliderMin)
697             Вызывает ParameterValueProperty->SetInstanceMetaData("UIMin", FString::Printf(TEXT("%f"), ScalarParam->SliderMin))
698             Вызывает ParameterValueProperty->SetInstanceMetaData("UIMax", FString::Printf(TEXT("%f"), ScalarParam->SliderMax))
702           Объявляет — TSoftObjectPtr<UObject> Enumeration;
703           Если (!ScalarParam->Enumeration.IsNull())
705             Записывает в Enumeration значение ScalarParam->Enumeration
707           Иначе
707             Если (ScalarParam->EnumerationIndex >= 0)
709               Если (UMaterialEditorInstanceConstant* MaterialEditorInstance = Cast<UMaterialEditorInstanceConstant>(MaterialEditorParameters))
711                 Записывает в Enumeration значение MaterialEditorInstance->GetEnumerationObject(ScalarParam->EnumerationIndex)
715           Если (!Enumeration.IsNull())
717             Вызывает SetPropertyRowScalarEnumerationParameterWidget(PropertyRow, Parameter, ParameterValueProperty, Enumeration)
719           Иначе
721             Записывает в bUseDefaultWidget значение true
725       Иначе
727         Записывает в bUseDefaultWidget значение true
731 Если (bUseDefaultWidget)
733   Если (FDetailWidgetDecl* NameWidgetPtr = PropertyRow.CustomNameWidget())
736     Операция — (*NameWidgetPtr) [ ParameterValueProperty->CreatePropertyNameWidget() ]
741   Иначе
744     Объявляет — TSharedPtr<SWidget> NameWidget;
745     Объявляет — TSharedPtr<SWidget> ValueWidget;
746     Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget)
748     Объявляет — const bool bShowChildren = true;
749     Операция — PropertyRow.CustomWidget(bShowChildren) .NameContent() [ ParameterValueProperty->CreatePropertyNameWidget() ] .ValueContent() [ ValueWidget.ToSharedRef() ]
```

<a id="sym-1058792"></a>

## FMaterialPropertyHelpers::SetPropertyRowMaskParameterWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 762 · function

```
void FMaterialPropertyHelpers::SetPropertyRowMaskParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

AST · строки 762–814

```
764 Объявляет — TSharedPtr<SHorizontalBox> ValueHorizontalBox;
767 Операция — PropertyRow.CustomWidget() .NameContent() [ ParameterValueProperty->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(ValueHorizontalBox, SHorizontalBox) ] ]
784 Объявляет — auto AddChannelWidgets = [&ValueHorizontalBox](TSharedPtr<IPropertyHandle> MaskProperty) { FMargin NameWidgetPadding = FMargin(10.0f, 0.0f, 2.0f, 0.0f); if (ValueHorizontalBox->NumSlots() == 0) { // No left padding on the first widget NameWidgetPadding.Left = 0.0f; } ValueHorizontalBox->AddSlot() .HAlign(HAlign_Left) .Padding(NameWidgetPadding) .AutoWidth() [ MaskProperty->CreatePropertyNameWidget() ]; ValueHorizontalBox->AddSlot() .HAlign(HAlign_Left) .AutoWidth() [ MaskProperty->CreatePropertyValueWidget() ]; };
810 Вызывает AddChannelWidgets(ParameterValueProperty->GetChildHandle("R"))
811 Вызывает AddChannelWidgets(ParameterValueProperty->GetChildHandle("G"))
812 Вызывает AddChannelWidgets(ParameterValueProperty->GetChildHandle("B"))
813 Вызывает AddChannelWidgets(ParameterValueProperty->GetChildHandle("A"))
```

<a id="sym-1058793"></a>

## FMaterialPropertyHelpers::SetPropertyRowMaskParameterWidget::__anonb24c23e20102

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 786 · function

```
FMaterialPropertyHelpers::SetPropertyRowMaskParameterWidget::__anonb24c23e20102(TSharedPtr<IPropertyHandle> MaskProperty)
```

Лямбда AST · строки 786–808

```
785 Захват лямбды — [&ValueHorizontalBox]
787 Объявляет — FMargin NameWidgetPadding = FMargin(10.0f, 0.0f, 2.0f, 0.0f);
788 Если (ValueHorizontalBox->NumSlots() == 0)
791   Записывает в NameWidgetPadding.Left значение 0.0f
794 Операция — ValueHorizontalBox->AddSlot() .HAlign(HAlign_Left) .Padding(NameWidgetPadding) .AutoWidth() [ MaskProperty->CreatePropertyNameWidget() ]
802 Операция — ValueHorizontalBox->AddSlot() .HAlign(HAlign_Left) .AutoWidth() [ MaskProperty->CreatePropertyValueWidget() ]
```

<a id="sym-1058794"></a>

## FMaterialPropertyHelpers::SetPropertyRowVectorChannelMaskParameterWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 816 · function

```
void FMaterialPropertyHelpers::SetPropertyRowVectorChannelMaskParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

AST · строки 816–846

```
819 Объявляет — FOnGetPropertyComboBoxStrings GetMaskStrings = FOnGetPropertyComboBoxStrings::CreateStatic(&FMaterialPropertyHelpers::GetVectorChannelMaskComboBoxStrings);
820 Объявляет — FOnGetPropertyComboBoxValue GetMaskValue = FOnGetPropertyComboBoxValue::CreateStatic(&FMaterialPropertyHelpers::GetVectorChannelMaskValue, Parameter);
821 Объявляет — FOnPropertyComboBoxValueSelected SetMaskValue = FOnPropertyComboBoxValueSelected::CreateStatic(&FMaterialPropertyHelpers::SetVectorChannelMaskValue, ParameterValueProperty, Parameter, (UObject*)MaterialEditorParameters);
824 Объявляет — const bool bShowChildren = true;
825 Операция — PropertyRow.CustomWidget(bShowChildren) .NameContent() [ ParameterValueProperty->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(200.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ PropertyCustomizationHelpers::MakePropertyComboBox(ParameterValueProperty, GetMaskStrings, GetMaskValue, SetMaskValue) ] ] ]
```

<a id="sym-1058795"></a>

## FMaterialPropertyHelpers::SetPropertyRowScalarAtlasPositionParameterWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 848 · function

```
void FMaterialPropertyHelpers::SetPropertyRowScalarAtlasPositionParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

AST · строки 848–880

```
850 Объявляет — const FText ParameterName = FText::FromName(Parameter->ParameterInfo.Name);
851 Объявляет — UDEditorScalarParameterValue* AtlasParameter = Cast<UDEditorScalarParameterValue>(Parameter);
854 Объявляет — TSharedRef<SObjectPropertyEntryBox> ObjectPropertyEntryBox = SNew(SObjectPropertyEntryBox) .ObjectPath_UObject(AtlasParameter, &UDEditorScalarParameterValue::GetAtlasCurvePath) .AllowedClass(UCurveLinearColor::StaticClass()) .NewAssetFactories(TArray<UFactory*>()) .DisplayThumbnail(true) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateStatic(&FMaterialPropertyHelpers::OnShouldFilterCurveAsset, AtlasParameter->AtlasData.Atlas)) .OnShouldSetAsset(FOnShouldSetAsset::CreateStatic(&FMaterialPropertyHelpers::OnShouldSetCurveAsset, AtlasParameter->AtlasData.Atlas)) .OnObjectChanged(FOnSetObject::CreateStatic(&FMaterialPropertyHelpers::SetPositionFromCurveAsset, AtlasParameter->AtlasData.Atlas, AtlasParameter, ParameterValueProperty, (UObject*)MaterialEditorParameters)) .DisplayCompactSize(true);
865 Объявляет — float MinDesiredWidth, MaxDesiredWidth;
866 Вызывает ObjectPropertyEntryBox->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
869 Операция — PropertyRow.CustomWidget() .NameContent() [ ParameterValueProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ ObjectPropertyEntryBox ]
```

<a id="sym-1058796"></a>

## FMaterialPropertyHelpers::SetPropertyRowScalarEnumerationParameterWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 882 · function

```
void FMaterialPropertyHelpers::SetPropertyRowScalarEnumerationParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,const TSoftObjectPtr<UObject> & SoftEnumeration)
```

AST · строки 882–899

```
884 Если (SoftEnumeration.IsNull())
886   Завершает вызов без значения
890 Операция — PropertyRow.CustomWidget() .NameContent() [ ParameterValueProperty->CreatePropertyNameWidget() ] .ValueContent() [ FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget(SoftEnumeration, ParameterValueProperty) ]
```

<a id="sym-1058797"></a>

## FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 901 · function

```
void FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,UMaterialEditorParameters * MaterialEditorParameters)
```

AST · строки 901–1004

```
903 Объявляет — TWeakObjectPtr<UMaterialExpressionTextureSampleParameter> SamplerExpression;
906 Объявляет — UDEditorTextureParameterValue* TextureParam = Cast<UDEditorTextureParameterValue>(Parameter);
907 Если (TextureParam)
909   Объявляет — UMaterial* Material = Cast<UMaterial>(MaterialEditorParameters->GetMaterialInterface());
910   Если (Material != nullptr)
912     Объявляет — UMaterialExpressionTextureSampleParameter* Expression = Material->FindExpressionByGUID<UMaterialExpressionTextureSampleParameter>(TextureParam->ExpressionId);
913     Если (Expression != nullptr)
915       Записывает в SamplerExpression значение Expression
921 Объявляет — TSharedRef<SObjectPropertyEntryBox> ObjectPropertyEntryBox = SNew(SObjectPropertyEntryBox) .PropertyHandle(ParameterValueProperty) .AllowedClass(UTexture::StaticClass()) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .OnShouldFilterAsset_Lambda([SamplerExpression](const FAssetData& AssetData) { if (SamplerExpression.Get()) { bool VirtualTextured = false; AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured); bool ExpressionIsVirtualTextured = IsVirtualSamplerType(SamplerExpression->SamplerType); return VirtualTextured != ExpressionIsVirtualTextured; } else { return false; } });
942 Объявляет — float MinDesiredWidth, MaxDesiredWidth;
943 Вызывает ObjectPropertyEntryBox->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
945 Объявляет — TSharedPtr<SVerticalBox> NameVerticalBox;
948 Операция — PropertyRow.CustomWidget() .NameContent() [ SAssignNew(NameVerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ParameterValueProperty->CreatePropertyNameWidget() ] ] .ValueContent() .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ ObjectPropertyEntryBox ]
966 Объявляет — auto AddChannelNameWidgets = [&NameVerticalBox](const FText& ChannelName, FName ChannelKey) { if (ChannelName.IsEmpty()) { return; } NameVerticalBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0, 2.0, 4.0, 2.0) [ SNew(STextBlock) .Text(FText::FromName(ChannelKey)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(4.0, 2.0) [ SNew(STextBlock) .Text(ChannelName) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]; };
996 Объявляет — static const FName Red("R");
997 Объявляет — static const FName Green("G");
998 Объявляет — static const FName Blue("B");
999 Объявляет — static const FName Alpha("A");
1000 Вызывает AddChannelNameWidgets(TextureParam->ChannelNames.R, Red)
1001 Вызывает AddChannelNameWidgets(TextureParam->ChannelNames.G, Green)
1002 Вызывает AddChannelNameWidgets(TextureParam->ChannelNames.B, Blue)
1003 Вызывает AddChannelNameWidgets(TextureParam->ChannelNames.A, Alpha)
```

<a id="sym-1058798"></a>

## FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget::__anonb24c23e20202

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 926 · function

```
FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget::__anonb24c23e20202(const FAssetData& AssetData)
```

Лямбда AST · строки 926–940

```
925 Захват лямбды — [SamplerExpression]
927 Если (SamplerExpression.Get())
929   Объявляет — bool VirtualTextured = false;
930   Вызывает AssetData.GetTagValue<bool>("VirtualTextureStreaming", VirtualTextured)
932   Объявляет — bool ExpressionIsVirtualTextured = IsVirtualSamplerType(SamplerExpression->SamplerType);
934   Возвращает VirtualTextured != ExpressionIsVirtualTextured
936 Иначе
938   Возвращает false
```

<a id="sym-1058799"></a>

## FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget::__anonb24c23e20302

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 968 · function

```
FMaterialPropertyHelpers::SetPropertyRowTextureParameterWidget::__anonb24c23e20302(const FText& ChannelName, FName ChannelKey)
```

Лямбда AST · строки 968–994

```
967 Захват лямбды — [&NameVerticalBox]
969 Если (ChannelName.IsEmpty())
971   Завершает вызов без значения
974 Операция — NameVerticalBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0, 2.0, 4.0, 2.0) [ SNew(STextBlock) .Text(FText::FromName(ChannelKey)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(4.0, 2.0) [ SNew(STextBlock) .Text(ChannelName) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-1058800"></a>

## FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1006 · function

```
void FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget(IDetailPropertyRow & PropertyRow,UDEditorParameterValue * Parameter,TSharedPtr<IPropertyHandle> ParameterValueProperty,class UMaterialParameterCollection * BaseParameterCollection,TArray<TSharedRef<IPropertyHandle>> && AllPropertyHandles)
```

AST · строки 1006–1106

```
1009 Вызывает ParameterValueProperty->SetPropertyDisplayName(FText::FromName(BaseParameterCollection->GetFName()))
1012 Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnPropertyValueChangedDelegate = TDelegate<void(const FPropertyChangedEvent&)>::CreateWeakLambda(BaseParameterCollection, [BaseParameterCollection, PropertyHandles = MoveTemp(AllPropertyHandles)](const FPropertyChangedEvent& PropertyChangedEvent) { // Determine if this is the final setting of the property value. if (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet) { return; } if (PropertyHandles.IsEmpty()) { return; } // Get the new value from the first property handle. UObject* Value = nullptr; if (PropertyHandles[0]->GetValue(Value) != FPropertyAccess::Success) { return; } // Verify that the new value is valid. if (auto* Collection = Cast<UMaterialParameterCollection>(Value)) { if (Collection->IsInstanceOf(BaseParameterCollection->StateId)) { // Set the same value on all of the collection's referencing parameters. for (int32 PropertyHandleIndex = 1; PropertyHandleIndex < PropertyHandles.Num(); ++PropertyHandleIndex) { PropertyHandles[PropertyHandleIndex]->SetValue(Value); } return; } } // Reset the value to the default parameter collection. Value = BaseParameterCollection; PropertyHandles[0]->SetValue(Value); });
1054 Вызывает ParameterValueProperty->SetOnPropertyValueChangedWithData(OnPropertyValueChangedDelegate)
1055 Вызывает ParameterValueProperty->SetOnChildPropertyValueChangedWithData(OnPropertyValueChangedDelegate)
1057 Объявляет — FSoftObjectPath BaseParameterCollectionPath = BaseParameterCollection;
1060 Объявляет — TSharedRef<SObjectPropertyEntryBox> ObjectPropertyEntryBox = SNew(SObjectPropertyEntryBox) .PropertyHandle(ParameterValueProperty) .AllowedClass(UMaterialParameterCollection::StaticClass()) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .OnShouldFilterAsset_Lambda([BaseParameterCollectionPath](const FAssetData& AssetData) { // Allow the base MPC itself if (AssetData.GetSoftObjectPath() == BaseParameterCollectionPath) { return false; } IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked(); // Traverse up the hierarchy of UMaterialParameterCollection::Base until we find the base material's MPC FSoftObjectPath ParentAssetPath = FSoftObjectPath(AssetData.GetTagValueRef<FString>(UMaterialParameterCollection::GetBaseParameterCollectionMemberName())); while (!ParentAssetPath.IsNull()) { if (ParentAssetPath == BaseParameterCollectionPath) { return false; } FAssetData ParentAssetData = AssetRegistry.GetAssetByObjectPath(ParentAssetPath); ParentAssetPath = FSoftObjectPath(ParentAssetData.GetTagValueRef<FString>(UMaterialParameterCollection::GetBaseParameterCollectionMemberName())); } // No matching MPC in hierarchy, filter this MPC out return true; });
1091 Объявляет — float MinDesiredWidth, MaxDesiredWidth;
1092 Вызывает ObjectPropertyEntryBox->GetDesiredWidth(MinDesiredWidth, MaxDesiredWidth)
1095 Операция — PropertyRow.CustomWidget() .NameContent() [ ParameterValueProperty->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) [ ObjectPropertyEntryBox ]
```

<a id="sym-1058801"></a>

## FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget::__anonb24c23e20402

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1014 · function

```
FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget::__anonb24c23e20402(const FPropertyChangedEvent& PropertyChangedEvent)
```

Лямбда AST · строки 1014–1051

```
1013 Захват лямбды — [BaseParameterCollection, PropertyHandles = MoveTemp(AllPropertyHandles)]
1016 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::ValueSet)
1018   Завершает вызов без значения
1021 Если (PropertyHandles.IsEmpty())
1023   Завершает вызов без значения
1027 Объявляет — UObject* Value = nullptr;
1028 Если (PropertyHandles[0]->GetValue(Value) != FPropertyAccess::Success)
1030   Завершает вызов без значения
1034 Если (auto* Collection = Cast<UMaterialParameterCollection>(Value))
1036   Если (Collection->IsInstanceOf(BaseParameterCollection->StateId))
1039     Цикл — for (int32 PropertyHandleIndex = 1; PropertyHandleIndex < PropertyHandles.Num(); ++PropertyHandleIndex)
1041       Вызывает PropertyHandles[PropertyHandleIndex]->SetValue(Value)
1044     Завершает вызов без значения
1049 Записывает в Value значение BaseParameterCollection
1050 Вызывает PropertyHandles[0]->SetValue(Value)
```

<a id="sym-1058802"></a>

## FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget::__anonb24c23e20502

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1065 · function

```
FMaterialPropertyHelpers::SetPropertyRowParameterCollectionParameterWidget::__anonb24c23e20502(const FAssetData& AssetData)
```

Лямбда AST · строки 1065–1089

```
1064 Захват лямбды — [BaseParameterCollectionPath]
1067 Если (AssetData.GetSoftObjectPath() == BaseParameterCollectionPath)
1069   Возвращает false
1072 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1075 Объявляет — FSoftObjectPath ParentAssetPath = FSoftObjectPath(AssetData.GetTagValueRef<FString>(UMaterialParameterCollection::GetBaseParameterCollectionMemberName()));
1076 Цикл с условием — while (!ParentAssetPath.IsNull())
1078   Если (ParentAssetPath == BaseParameterCollectionPath)
1080     Возвращает false
1083   Объявляет — FAssetData ParentAssetData = AssetRegistry.GetAssetByObjectPath(ParentAssetPath);
1084   Записывает в ParentAssetPath значение FSoftObjectPath(ParentAssetData.GetTagValueRef<FString>(UMaterialParameterCollection::GetBaseParameterCollectionMemberName()))
1088 Возвращает true
```

<a id="sym-1058803"></a>

## FMaterialPropertyHelpers::IsOverriddenExpression

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1108 · function

```
bool FMaterialPropertyHelpers::IsOverriddenExpression(UDEditorParameterValue * Parameter)
```

AST · строки 1108–1111

```
1110 Возвращает Parameter && Parameter->bOverride != 0
```

<a id="sym-1058804"></a>

## FMaterialPropertyHelpers::IsOverriddenExpressionCheckbox

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1113 · function

```
ECheckBoxState FMaterialPropertyHelpers::IsOverriddenExpressionCheckbox(UDEditorParameterValue * Parameter)
```

AST · строки 1113–1116

```
1115 Возвращает IsOverriddenExpression(Parameter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1058805"></a>

## FMaterialPropertyHelpers::UsesCustomPrimitiveData

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1118 · function

```
bool FMaterialPropertyHelpers::UsesCustomPrimitiveData(UDEditorParameterValue * Parameter)
```

AST · строки 1118–1130

```
1120 Если (UDEditorScalarParameterValue* ScalarParameter = Cast<UDEditorScalarParameterValue>(Parameter))
1122   Возвращает ScalarParameter->bUseCustomPrimitiveData
1124 Иначе
1124   Если (UDEditorVectorParameterValue* VectorParameter = Cast<UDEditorVectorParameterValue>(Parameter))
1126     Возвращает VectorParameter->bUseCustomPrimitiveData
1129 Возвращает false
```

<a id="sym-1058806"></a>

## FMaterialPropertyHelpers::OnOverrideParameter

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1132 · function

```
void FMaterialPropertyHelpers::OnOverrideParameter(bool NewValue,class UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

AST · строки 1132–1149

```
1135 Если (NewValue && Parameter->IsStaticParameter() && MaterialEditorInstance->SourceInstance->bDisallowStaticParameterPermutations)
1137   Завершает вызов без значения
1140 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "OverrideParameter", "Override Parameter" ) );
1141 Вызывает Parameter->Modify()
1142 Записывает в Parameter->bOverride значение NewValue
1145 Объявляет — FPropertyChangedEvent OverrideEvent(NULL);
1146 Вызывает MaterialEditorInstance->PostEditChangeProperty( OverrideEvent )
1147 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
1148 Вызывает FEditorSupportDelegates::UpdateUI.Broadcast()
```

<a id="sym-1058807"></a>

## FMaterialPropertyHelpers::GetParameterExpressionDescription

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1151 · function

```
FText FMaterialPropertyHelpers::GetParameterExpressionDescription(UDEditorParameterValue * Parameter,UObject * MaterialEditorInstance)
```

Возвращает результат FText::FromString с аргументами Parameter->Description. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1151–1154

```
1153 Возвращает FText::FromString(Parameter->Description)
```

<a id="sym-1058808"></a>

## FMaterialPropertyHelpers::GetParameterTooltip

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1156 · function

```
FText FMaterialPropertyHelpers::GetParameterTooltip(UDEditorParameterValue * Parameter,UObject * MaterialEditorInstance)
```

AST · строки 1156–1159

```
1158 Возвращает GetParameterTooltip(Parameter, static_cast<UMaterialEditorInstanceConstant*>(MaterialEditorInstance))
```

<a id="sym-1058809"></a>

## FMaterialPropertyHelpers::GetParameterTooltip

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1161 · function

```
FText FMaterialPropertyHelpers::GetParameterTooltip(UDEditorParameterValue * Parameter,UMaterial * Material)
```

AST · строки 1161–1189

```
1163 Объявляет — const FMaterialCachedExpressionData* CachedExpressionData = Material ? &Material->GetCachedExpressionData() : nullptr;
1165 Объявляет — FText AssetPath;
1166 Если (CachedExpressionData)
1168   Объявляет — const TSharedPtr<FMaterialCachedExpressionEditorOnlyData>& EditorOnlyData = CachedExpressionData->EditorOnlyData;
1169   Если (EditorOnlyData)
1171     Если (const FParameterAssetPathsEntry* Entry = EditorOnlyData->AssetPathsMap.Find(Parameter->ParameterInfo.Name))
1173       Записывает в AssetPath значение FText::FromString(Entry->ToString())
1178 Объявляет — FText TooltipText;
1179 Если (!Parameter->Description.IsEmpty())
1181   Записывает в TooltipText значение FText::Format(LOCTEXT("ParameterInfoDescAndLocation", "{0} \nFound in: {1}"), FText::FromString(Parameter->Description), AssetPath)
1183 Иначе
1185   Записывает в TooltipText значение FText::Format(LOCTEXT("ParameterInfoLocationOnly", "Found in: {0}"), AssetPath)
1188 Возвращает TooltipText
```

<a id="sym-1058810"></a>

## FMaterialPropertyHelpers::GetParameterTooltip

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1191 · function

```
FText FMaterialPropertyHelpers::GetParameterTooltip(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

AST · строки 1191–1201

```
1194 Если (Parameter->IsStaticParameter() && MaterialEditorInstance->SourceInstance && MaterialEditorInstance->SourceInstance->bDisallowStaticParameterPermutations)
1196   Возвращает FText::FromString(TEXT("This material instance parent restricts the creation of new shader permutations. Overriding this parameter would result in the generation of additional shader permutations."))
1200 Возвращает GetParameterTooltip(Parameter, MaterialEditorInstance->Parent ? MaterialEditorInstance->Parent->GetMaterial() : nullptr)
```

<a id="sym-1058811"></a>

## FMaterialPropertyHelpers::CreateResetToDefaultOverride

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1203 · function

```
FResetToDefaultOverride FMaterialPropertyHelpers::CreateResetToDefaultOverride(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

AST · строки 1203–1216

```
1205 Объявляет — UDEditorScalarParameterValue* ScalarParam = Cast<UDEditorScalarParameterValue>(Parameter);
1206 Если (ScalarParam && ScalarParam->AtlasData.bIsUsedAsAtlasPosition)
1208   Объявляет — TAttribute<bool> IsResetVisible = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateStatic(&FMaterialPropertyHelpers::ShouldShowResetToDefault, Parameter, MaterialEditorInstance));
1209   Объявляет — FSimpleDelegate ResetHandler = FSimpleDelegate::CreateStatic(&FMaterialPropertyHelpers::ResetCurveToDefault, Parameter, MaterialEditorInstance);
1210   Возвращает FResetToDefaultOverride::Create(IsResetVisible, ResetHandler)
1213 Объявляет — TAttribute<bool> IsResetVisible = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateStatic(&FMaterialPropertyHelpers::ShouldShowResetToDefault, Parameter, MaterialEditorInstance));
1214 Объявляет — FSimpleDelegate ResetHandler = FSimpleDelegate::CreateStatic(&FMaterialPropertyHelpers::ResetToDefault, Parameter, MaterialEditorInstance, ParameterValueProperty);
1215 Возвращает FResetToDefaultOverride::Create(IsResetVisible, ResetHandler)
```

<a id="sym-1058812"></a>

## FMaterialPropertyHelpers::ResetToDefault

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1218 · function

```
void FMaterialPropertyHelpers::ResetToDefault(class UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

AST · строки 1218–1236

```
1220 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ResetToDefault", "Reset To Default" ) );
1221 Вызывает Parameter->Modify()
1223 Объявляет — FMaterialParameterMetadata EditorValue;
1224 Если (Parameter->GetValue(EditorValue))
1226   Объявляет — FMaterialParameterMetadata DefaultValue;
1227   Если (MaterialEditorInstance->SourceInstance->GetParameterDefaultValue(EditorValue.Value.Type, Parameter->ParameterInfo, DefaultValue))
1229     Вызывает ParameterValueProperty->NotifyPreChange()
1230     Вызывает Parameter->SetValue(DefaultValue.Value)
1231     Вызывает ParameterValueProperty->NotifyPostChange(EPropertyChangeType::ValueSet|EPropertyChangeType::ResetToDefault)
1233     Вызывает MaterialEditorInstance->CopyToSourceInstance()
```

<a id="sym-1058813"></a>

## FMaterialPropertyHelpers::ResetLayerAssetToDefault

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1238 · function

```
void FMaterialPropertyHelpers::ResetLayerAssetToDefault(UDEditorParameterValue * InParameter,TEnumAsByte<EMaterialParameterAssociation> InAssociation,int32 Index,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

AST · строки 1238–1284

```
1240 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetToDefault", "Reset To Default"));
1241 Вызывает InParameter->Modify()
1243 Объявляет — UDEditorMaterialLayersParameterValue* LayersParam = Cast<UDEditorMaterialLayersParameterValue>(InParameter);
1244 Если (LayersParam)
1246   Объявляет — FMaterialLayersFunctions LayersValue;
1247   Если (MaterialEditorInstance->Parent->GetMaterialLayers(LayersValue))
1249     Объявляет — FMaterialLayersFunctions StoredValue = LayersParam->ParameterValue;
1251     Если (InAssociation == EMaterialParameterAssociation::BlendParameter)
1253       Если (Index < LayersValue.Blends.Num())
1255         Записывает в StoredValue.Blends[Index] значение LayersValue.Blends[Index]
1257       Иначе
1259         Записывает в StoredValue.Blends[Index] значение nullptr
1260         Записывает в MaterialEditorInstance->StoredBlendPreviews[Index] значение nullptr
1263     Иначе
1263       Если (InAssociation == EMaterialParameterAssociation::LayerParameter)
1265         Если (Index < LayersValue.Layers.Num())
1267           Записывает в StoredValue.Layers[Index] значение LayersValue.Layers[Index]
1269         Иначе
1271           Записывает в StoredValue.Layers[Index] значение nullptr
1272           Записывает в MaterialEditorInstance->StoredLayerPreviews[Index] значение nullptr
1275     Записывает в LayersParam->ParameterValue значение StoredValue
1279 Объявляет — FPropertyChangedEvent OverrideEvent(NULL);
1280 Вызывает MaterialEditorInstance->PostEditChangeProperty(OverrideEvent)
1281 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
1282 Вызывает FEditorSupportDelegates::UpdateUI.Broadcast()
```

<a id="sym-1058814"></a>

## FMaterialPropertyHelpers::ShouldLayerAssetShowResetToDefault

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1286 · function

```
bool FMaterialPropertyHelpers::ShouldLayerAssetShowResetToDefault(TSharedPtr<FSortedParamData> InParameterData,UMaterialInstanceConstant * InMaterialInstance)
```

AST · строки 1286–1338

```
1288 Если (!InParameterData->Parameter)
1290   Возвращает false
1293 Объявляет — TArray<class UMaterialFunctionInterface*> StoredAssets;
1294 Объявляет — TArray<class UMaterialFunctionInterface*> ParentAssets;
1296 Объявляет — int32 Index = InParameterData->ParameterInfo.Index;
1297 Объявляет — UDEditorMaterialLayersParameterValue* LayersParam = Cast<UDEditorMaterialLayersParameterValue>(InParameterData->Parameter);
1298 Если (LayersParam)
1300   Объявляет — FMaterialLayersFunctions LayersValue;
1301   Объявляет — UMaterialInterface* Parent = InMaterialInstance->Parent;
1302   Если (Parent && Parent->GetMaterialLayers(LayersValue))
1304     Объявляет — FMaterialLayersFunctions StoredValue = LayersParam->ParameterValue;
1306     Если (InParameterData->ParameterInfo.Association == EMaterialParameterAssociation::BlendParameter)
1308       Записывает в StoredAssets значение StoredValue.Blends
1309       Записывает в ParentAssets значение LayersValue.Blends
1312     Иначе
1312       Если (InParameterData->ParameterInfo.Association == EMaterialParameterAssociation::LayerParameter)
1314         Записывает в StoredAssets значение StoredValue.Layers
1315         Записывает в ParentAssets значение LayersValue.Layers
1319     Если (Index < ParentAssets.Num())
1321       Если (StoredAssets[Index] == ParentAssets[Index])
1323         Возвращает false
1325       Иначе
1327         Возвращает true
1330     Иначе
1330       Если (StoredAssets[Index] != nullptr)
1332         Возвращает true
1337 Возвращает false
```

<a id="sym-1058815"></a>

## FMaterialPropertyHelpers::ShouldShowResetToDefault

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1340 · function

```
bool FMaterialPropertyHelpers::ShouldShowResetToDefault(UDEditorParameterValue * InParameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

AST · строки 1340–1356

```
1344 Объявляет — FMaterialParameterMetadata EditorValue;
1345 Если (InParameter->GetValue(EditorValue))
1347   Объявляет — FMaterialParameterMetadata SourceValue;
1348   Вызывает MaterialEditorInstance->SourceInstance->GetParameterDefaultValue(EditorValue.Value.Type, InParameter->ParameterInfo, SourceValue)
1349   Если (EditorValue.Value != SourceValue.Value)
1351     Возвращает true
1355 Возвращает false
```

<a id="sym-1058816"></a>

## FMaterialPropertyHelpers::GetParameterGroup

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1358 · function

```
FEditorParameterGroup & FMaterialPropertyHelpers::GetParameterGroup(UMaterial * InMaterial,FName & ParameterGroup,TArray<struct FEditorParameterGroup> & ParameterGroups)
```

Границы Ctags · строки 1358–1388

```
1360 Если (ParameterGroup == TEXT(""))
1362   Записывает в ParameterGroup значение TEXT("None")
1364 Цикл — for (int32 i = 0; i < ParameterGroups.Num(); i++)
1366   Объявляет — FEditorParameterGroup& Group = ParameterGroups[i];
1367   Если (Group.GroupName == ParameterGroup)
1369     Возвращает Group
1372 Объявляет — int32 ind = ParameterGroups.AddZeroed(1);
1373 Объявляет — FEditorParameterGroup& Group = ParameterGroups[ind];
1374 Записывает в Group.GroupName значение ParameterGroup
1375 Объявляет — UMaterial* ParentMaterial = InMaterial;
1376 Объявляет — int32 NewSortPriority;
1377 Если (ParentMaterial->GetGroupSortPriority(ParameterGroup.ToString(), NewSortPriority))
1379   Записывает в Group.GroupSortPriority значение NewSortPriority
1381 Иначе
1383   Записывает в Group.GroupSortPriority значение 0
1385 Записывает в Group.GroupAssociation значение EMaterialParameterAssociation::GlobalParameter
1387 Возвращает Group
```

<a id="sym-1058817"></a>

## FMaterialPropertyHelpers::GetVectorChannelMaskComboBoxStrings

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1390 · function

```
void FMaterialPropertyHelpers::GetVectorChannelMaskComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

AST · строки 1390–1405

```
1392 Объявляет — const UEnum* ChannelEnum = StaticEnum<EChannelMaskParameterColor::Type>();
1393 Вызывает check(ChannelEnum)
1396 Объявляет — const int32 NumEnums = ChannelEnum->NumEnums() - 1;
1397 Цикл — for (int32 Entry = 0; Entry < NumEnums; ++Entry)
1399   Объявляет — FText EnumName = ChannelEnum->GetDisplayNameTextByIndex(Entry);
1401   Вызывает OutComboBoxStrings.Add(MakeShared<FString>(EnumName.ToString()))
1402   Вызывает OutToolTips.Add(SNew(SToolTip).Text(EnumName))
1403   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-1058818"></a>

## FMaterialPropertyHelpers::GetVectorChannelMaskValue

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1407 · function

```
FString FMaterialPropertyHelpers::GetVectorChannelMaskValue(UDEditorParameterValue * InParameter)
```

AST · строки 1407–1436

```
1409 Объявляет — UDEditorVectorParameterValue* VectorParam = Cast<UDEditorVectorParameterValue>(InParameter);
1410 Вызывает check(VectorParam && VectorParam->bIsUsedAsChannelMask)
1412 Объявляет — const UEnum* ChannelEnum = StaticEnum<EChannelMaskParameterColor::Type>();
1413 Вызывает check(ChannelEnum)
1416 Объявляет — int64 ChannelType = 0;
1418 Если (VectorParam->ParameterValue.R > 0.0f)
1420   Записывает в ChannelType значение EChannelMaskParameterColor::Red
1422 Иначе
1422   Если (VectorParam->ParameterValue.G > 0.0f)
1424     Записывает в ChannelType значение EChannelMaskParameterColor::Green
1426   Иначе
1426     Если (VectorParam->ParameterValue.B > 0.0f)
1428       Записывает в ChannelType значение EChannelMaskParameterColor::Blue
1430     Иначе
1432       Записывает в ChannelType значение EChannelMaskParameterColor::Alpha
1435 Возвращает ChannelEnum->GetDisplayNameTextByValue(ChannelType).ToString()
```

<a id="sym-1058819"></a>

## FMaterialPropertyHelpers::SetVectorChannelMaskValue

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1438 · function

```
void FMaterialPropertyHelpers::SetVectorChannelMaskValue(const FString & StringValue,TSharedPtr<IPropertyHandle> PropertyHandle,UDEditorParameterValue * InParameter,UObject * MaterialEditorInstance)
```

AST · строки 1438–1479

```
1440 Объявляет — UDEditorVectorParameterValue* VectorParam = Cast<UDEditorVectorParameterValue>(InParameter);
1441 Вызывает check(VectorParam && VectorParam->bIsUsedAsChannelMask)
1443 Объявляет — const UEnum* ChannelEnum = StaticEnum<EChannelMaskParameterColor::Type>();
1444 Вызывает check(ChannelEnum)
1447 Объявляет — int64 ChannelValue = ChannelEnum->GetValueByNameString(StringValue);
1448 Объявляет — FLinearColor NewValue;
1450 Выбор ветви — switch (ChannelValue)
1452   Ветка EChannelMaskParameterColor::Red
1453     Записывает в NewValue значение FLinearColor(1.0f, 0.0f, 0.0f, 0.0f)
1453     Выходит из ближайшего цикла или switch — break;
1454   Ветка EChannelMaskParameterColor::Green
1455     Записывает в NewValue значение FLinearColor(0.0f, 1.0f, 0.0f, 0.0f)
1455     Выходит из ближайшего цикла или switch — break;
1456   Ветка EChannelMaskParameterColor::Blue
1457     Записывает в NewValue значение FLinearColor(0.0f, 0.0f, 1.0f, 0.0f)
1457     Выходит из ближайшего цикла или switch — break;
1458   Ветка default
1459     Записывает в NewValue значение FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
1463 Если (VectorParam->ParameterValue != NewValue)
1465   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetVectorChannelMaskValue", "Set Vector Channel Mask Value"));
1466   Вызывает VectorParam->Modify()
1468   Вызывает PropertyHandle->NotifyPreChange()
1469   Записывает в VectorParam->ParameterValue значение NewValue
1471   Объявляет — UMaterialEditorInstanceConstant* MaterialInstanceEditor = Cast<UMaterialEditorInstanceConstant>(MaterialEditorInstance);
1472   Если (MaterialInstanceEditor)
1474     Вызывает MaterialInstanceEditor->CopyToSourceInstance()
1477   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1058820"></a>

## FMaterialPropertyHelpers::GetAssetFactories

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1481 · function

```
TArray<UFactory * > FMaterialPropertyHelpers::GetAssetFactories(EMaterialParameterAssociation AssetType)
```

AST · строки 1481–1503

```
1483 Объявляет — TArray<UFactory*> NewAssetFactories;
1484 Выбор ветви — switch (AssetType)
1486   Ветка LayerParameter
1489     Выходит из ближайшего цикла или switch — break;
1491   Ветка BlendParameter
1494     Выходит из ближайшего цикла или switch — break;
1496   Ветка GlobalParameter
1497     Выходит из ближайшего цикла или switch — break;
1498   Ветка default
1499     Выходит из ближайшего цикла или switch — break;
1502 Возвращает NewAssetFactories
```

<a id="sym-1058821"></a>

## FMaterialPropertyHelpers::MakeStackReorderHandle

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1506 · function

```
TSharedRef<SWidget> FMaterialPropertyHelpers::MakeStackReorderHandle(TSharedPtr<IDraggableItem> InOwningStack)
```

AST · строки 1506–1521

```
1508 Объявляет — TSharedRef<SLayerHandle> Handle = SNew(SLayerHandle) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] .OwningStack(InOwningStack);
1520 Возвращает Handle
```

<a id="sym-1058822"></a>

## FMaterialPropertyHelpers::OnShouldSetCurveAsset

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1523 · function

```
bool FMaterialPropertyHelpers::OnShouldSetCurveAsset(const FAssetData & AssetData,TSoftObjectPtr<class UCurveLinearColorAtlas> InAtlas)
```

AST · строки 1523–1545

```
1525 Объявляет — UCurveLinearColorAtlas* Atlas = Cast<UCurveLinearColorAtlas>(InAtlas.Get());
1526 Если (!Atlas)
1528   Возвращает false
1531 Перебор — for (UCurveLinearColor* GradientCurve : Atlas->GradientCurves)
1533   Если (!GradientCurve || !GradientCurve->GetOutermost())
1535     Переходит к следующей итерации — continue;
1538   Если (GradientCurve->GetOutermost()->GetPathName() == AssetData.PackageName.ToString())
1540     Возвращает true
1544 Возвращает false
```

<a id="sym-1058823"></a>

## FMaterialPropertyHelpers::OnShouldFilterCurveAsset

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1547 · function

```
bool FMaterialPropertyHelpers::OnShouldFilterCurveAsset(const FAssetData & AssetData,TSoftObjectPtr<class UCurveLinearColorAtlas> InAtlas)
```

AST · строки 1547–1550

```
1549 Возвращает !OnShouldSetCurveAsset(AssetData, InAtlas)
```

<a id="sym-1058824"></a>

## FMaterialPropertyHelpers::SetPositionFromCurveAsset

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1552 · function

```
void FMaterialPropertyHelpers::SetPositionFromCurveAsset(const FAssetData & AssetData,TSoftObjectPtr<class UCurveLinearColorAtlas> InAtlas,UDEditorScalarParameterValue * InParameter,TSharedPtr<IPropertyHandle> PropertyHandle,UObject * MaterialEditorInstance)
```

AST · строки 1552–1582

```
1554 Объявляет — UCurveLinearColorAtlas* Atlas = Cast<UCurveLinearColorAtlas>(InAtlas.Get());
1555 Объявляет — UCurveLinearColor* Curve = Cast<UCurveLinearColor>(AssetData.GetAsset());
1556 Если (!Atlas || !Curve)
1558   Завершает вызов без значения
1560 Объявляет — int32 Index = Atlas->GradientCurves.Find(Curve);
1561 Если (Index == INDEX_NONE)
1563   Завершает вызов без значения
1566 Объявляет — float NewValue = (float)Index;
1569 Если (InParameter->ParameterValue != NewValue)
1571   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetScalarAtlasPositionValue", "Set Scalar Atlas Position Value"));
1572   Вызывает InParameter->Modify()
1574   Записывает в InParameter->AtlasData.Curve значение TSoftObjectPtr<UCurveLinearColor>(FSoftObjectPath(Curve->GetPathName()))
1575   Записывает в InParameter->ParameterValue значение NewValue
1576   Объявляет — UMaterialEditorInstanceConstant* MaterialInstanceEditor = Cast<UMaterialEditorInstanceConstant>(MaterialEditorInstance);
1577   Если (MaterialInstanceEditor)
1579     Вызывает MaterialInstanceEditor->CopyToSourceInstance()
```

<a id="sym-1058825"></a>

## FMaterialPropertyHelpers::ResetCurveToDefault

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1584 · function

```
void FMaterialPropertyHelpers::ResetCurveToDefault(UDEditorParameterValue * Parameter,UMaterialEditorInstanceConstant * MaterialEditorInstance)
```

AST · строки 1584–1608

```
1586 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetToDefault", "Reset To Default"));
1587 Вызывает Parameter->Modify()
1588 Объявляет — const FMaterialParameterInfo& ParameterInfo = Parameter->ParameterInfo;
1590 Объявляет — UDEditorScalarParameterValue* ScalarParam = Cast<UDEditorScalarParameterValue>(Parameter);
1592 Если (ScalarParam)
1594   Объявляет — float OutValue;
1595   Если (MaterialEditorInstance->SourceInstance->GetScalarParameterDefaultValue(ParameterInfo, OutValue))
1597     Записывает в ScalarParam->ParameterValue значение OutValue
1600     Вызывает MaterialEditorInstance->SourceInstance->ClearParameterValuesEditorOnly()
1603     Объявляет — bool TempBool;
1604     Вызывает MaterialEditorInstance->SourceInstance->IsScalarParameterUsedAsAtlasPosition(ParameterInfo, TempBool, ScalarParam->AtlasData.Curve, ScalarParam->AtlasData.Atlas)
1605     Вызывает MaterialEditorInstance->CopyToSourceInstance()
```

<a id="sym-1058826"></a>

## FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1610 · function

```
TSharedRef<SWidget> FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget(TSoftObjectPtr<UObject> const & SoftEnumeration,TSharedPtr<IPropertyHandle> ParameterValueProperty)
```

AST · строки 1610–1692

```
1614 Объявляет — UObject* Enumeration = SoftEnumeration.LoadSynchronous();
1615 Объявляет — TWeakObjectPtr<UObject> WeakEnumeration(Enumeration);
1617 Объявляет — FOnGetPropertyComboBoxStrings GetStrings = FOnGetPropertyComboBoxStrings::CreateLambda([WeakEnumeration](TArray<TSharedPtr<FString>>& OutStrings, TArray<TSharedPtr<SToolTip>>&, TArray<bool>&) { UObject* Enumeration = WeakEnumeration.Get(); if (UEnum* Enum = Cast<UEnum>(Enumeration)) { // UUserDefinedEnum always add a _MAX entry to the enum. We want to ignore that for populating the combo box. // C++ UEnum usually use UMETA(Hidden) to hide any _MAX entry (and other entries too). const bool bUserDefinedEnum = Enum->IsA<UUserDefinedEnum>(); const int32 NumEnums = bUserDefinedEnum ? Enum->NumEnums() - 1 : Enum->NumEnums(); for (int32 EnumIndex = 0; EnumIndex < NumEnums; ++EnumIndex) { if (!Enum->HasMetaData(TEXT("Hidden"), EnumIndex)) { OutStrings.Emplace(MakeShared<FString>(Enum->GetDisplayNameTextByIndex(EnumIndex).ToString())); } } } else if (IMaterialEnumerationProvider* EnumProvider = Cast<IMaterialEnumerationProvider>(Enumeration)) { EnumProvider->ForEachEntry([&OutStrings](FName InEntryName, int32 InEntryValue) { OutStrings.Emplace(MakeShared<FString>(InEntryName.ToString())); }); } });
1643 Объявляет — FOnGetPropertyComboBoxValue GetValue = FOnGetPropertyComboBoxValue::CreateLambda([WeakEnumeration, ParameterValueProperty]() { FString EntryName = TEXT("None"); float Value = 0.f; ParameterValueProperty->GetValue(Value); UObject* Enumeration = WeakEnumeration.Get(); if (UEnum* Enum = Cast<UEnum>(Enumeration)) { EntryName = Enum->GetDisplayNameTextByValue((int64)Value).ToString(); } else if (IMaterialEnumerationProvider* EnumProvider = Cast<IMaterialEnumerationProvider>(Enumeration)) { EnumProvider->ForEachEntry([Value, &EntryName](FName InEntryName, int32 InEntryValue) { if (InEntryValue == (int32)Value) { EntryName = InEntryName.ToString(); } }); } return EntryName; });
1669 Объявляет — FOnPropertyComboBoxValueSelected SetValue = FOnPropertyComboBoxValueSelected::CreateLambda([WeakEnumeration, ParameterValueProperty](const FString& StringValue) { UObject* Enumeration = WeakEnumeration.Get(); if (UEnum* Enum = Cast<UEnum>(Enumeration)) { for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums(); ++EnumIndex) { if (Enum->GetDisplayNameTextByIndex(EnumIndex).ToString() == StringValue) { const float Value = Enum->GetValueByIndex(EnumIndex); ParameterValueProperty->SetValue(Value); break; } } } else if (IMaterialEnumerationProvider* EnumProvider = Cast<IMaterialEnumerationProvider>(Enumeration)) { const float Value = EnumProvider->GetValueOrDefault(*StringValue); ParameterValueProperty->SetValue(Value); } });
1691 Возвращает PropertyCustomizationHelpers::MakePropertyComboBox(ParameterValueProperty, GetStrings, GetValue, SetValue)
```

<a id="sym-1058827"></a>

## FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20602

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1618 · function

```
FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20602(TArray<TSharedPtr<FString>>& OutStrings, TArray<TSharedPtr<SToolTip>>&, TArray<bool>&)
```

Лямбда AST · строки 1618–1641

```
1617 Захват лямбды — [WeakEnumeration]
1619 Объявляет — UObject* Enumeration = WeakEnumeration.Get();
1620 Если (UEnum* Enum = Cast<UEnum>(Enumeration))
1624   Объявляет — const bool bUserDefinedEnum = Enum->IsA<UUserDefinedEnum>();
1625   Объявляет — const int32 NumEnums = bUserDefinedEnum ? Enum->NumEnums() - 1 : Enum->NumEnums();
1626   Цикл — for (int32 EnumIndex = 0; EnumIndex < NumEnums; ++EnumIndex)
1628     Если (!Enum->HasMetaData(TEXT("Hidden"), EnumIndex))
1630       Вызывает OutStrings.Emplace(MakeShared<FString>(Enum->GetDisplayNameTextByIndex(EnumIndex).ToString()))
1634 Иначе
1634   Если (IMaterialEnumerationProvider* EnumProvider = Cast<IMaterialEnumerationProvider>(Enumeration))
1636     Вызывает EnumProvider->ForEachEntry([&OutStrings](FName InEntryName, int32 InEntryValue) { OutStrings.Emplace(MakeShared<FString>(InEntryName.ToString())); })
```

<a id="sym-1058828"></a>

## FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20602::__anonb24c23e20702

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1637 · function

```
FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20602::__anonb24c23e20702(FName InEntryName, int32 InEntryValue)
```

Лямбда AST · строки 1637–1639

```
1636 Захват лямбды — [&OutStrings]
1638 Вызывает OutStrings.Emplace(MakeShared<FString>(InEntryName.ToString()))
```

<a id="sym-1058829"></a>

## FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20802

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1644 · function

```
FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20802()
```

Лямбда AST · строки 1644–1667

```
1643 Захват лямбды — [WeakEnumeration, ParameterValueProperty]
1645 Объявляет — FString EntryName = TEXT("None");
1647 Объявляет — float Value = 0.f;
1648 Вызывает ParameterValueProperty->GetValue(Value)
1650 Объявляет — UObject* Enumeration = WeakEnumeration.Get();
1651 Если (UEnum* Enum = Cast<UEnum>(Enumeration))
1653   Записывает в EntryName значение Enum->GetDisplayNameTextByValue((int64)Value).ToString()
1655 Иначе
1655   Если (IMaterialEnumerationProvider* EnumProvider = Cast<IMaterialEnumerationProvider>(Enumeration))
1657     Вызывает EnumProvider->ForEachEntry([Value, &EntryName](FName InEntryName, int32 InEntryValue) { if (InEntryValue == (int32)Value) { EntryName = InEntryName.ToString(); } })
1666 Возвращает EntryName
```

<a id="sym-1058830"></a>

## FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20802::__anonb24c23e20902

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1658 · function

```
FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20802::__anonb24c23e20902(FName InEntryName, int32 InEntryValue)
```

Лямбда AST · строки 1658–1663

```
1657 Захват лямбды — [Value, &EntryName]
1659 Если (InEntryValue == (int32)Value)
1661   Записывает в EntryName значение InEntryName.ToString()
```

<a id="sym-1058831"></a>

## FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20a02

Source/Editor/MaterialEditor/Private/MaterialPropertyHelpers.cpp, строка 1670 · function

```
FMaterialPropertyHelpers::CreateScalarEnumerationParameterValueWidget::__anonb24c23e20a02(const FString& StringValue)
```

Лямбда AST · строки 1670–1689

```
1669 Захват лямбды — [WeakEnumeration, ParameterValueProperty]
1671 Объявляет — UObject* Enumeration = WeakEnumeration.Get();
1672 Если (UEnum* Enum = Cast<UEnum>(Enumeration))
1674   Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums(); ++EnumIndex)
1676     Если (Enum->GetDisplayNameTextByIndex(EnumIndex).ToString() == StringValue)
1678       Объявляет — const float Value = Enum->GetValueByIndex(EnumIndex);
1679       Вызывает ParameterValueProperty->SetValue(Value)
1680       Выходит из ближайшего цикла или switch — break;
1684 Иначе
1684   Если (IMaterialEnumerationProvider* EnumProvider = Cast<IMaterialEnumerationProvider>(Enumeration))
1686     Объявляет — const float Value = EnumProvider->GetValueOrDefault(*StringValue);
1687     Вызывает ParameterValueProperty->SetValue(Value)
```

<a id="sym-1058832"></a>

## FShaderPlatformSettings::FShaderPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 36 · function

```
FShaderPlatformSettings::FShaderPlatformSettings(const EPlatformCategoryType _PlatformType,const EShaderPlatform _ShaderPlatformID,const FName _Name,const bool _bAllowPresenceInGrid,const bool _bAllowCodeView,const FString & _Description,const bool bAlwaysOn)
```

AST · строки 36–54

```
45 Инициализирует — : PlatformType(_PlatformType) , PlatformShaderID(_ShaderPlatformID) , PlatformName(_Name) , PlatformDescription(_Description) , bAlwaysOn(bAlwaysOn) , bAllowCodeView(_bAllowCodeView) , bAllowPresenceInGrid(_bAllowPresenceInGrid)
53 Записывает в PlatformNameID значение *FMaterialStatsUtils::ShaderPlatformTypeName(PlatformShaderID)
```

<a id="sym-1058833"></a>

## FShaderPlatformSettings::ClearResources

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 56 · function

```
void FShaderPlatformSettings::ClearResources()
```

AST · строки 56–86

```
58 Объявляет — TArray<TRefCountPtr<FMaterial>> MaterialsToDeleteOnRenderThread;
61 Цикл — for (int32 i = 0; i < EMaterialQualityLevel::Num; ++i)
63   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PlatformData[i].Instances.Num(); ++InstanceIndex)
65     Объявляет — auto& Instance = PlatformData[i].Instances[InstanceIndex];
66     Объявляет — FMaterialResourceStats* Resource = Instance.MaterialResourcesStats;
67     Если (Resource != nullptr)
69       Если (Resource->PrepareDestroy_GameThread())
71         Вызывает MaterialsToDeleteOnRenderThread.Add(Resource)
73       Иначе
75         Операция — delete Resource
79     Вызывает Instance.ArrShaderEntries.Empty()
82   Вызывает PlatformData[i].Instances.Empty()
85 Вызывает FMaterial::DeleteMaterialsOnRenderThread(MaterialsToDeleteOnRenderThread)
```

<a id="sym-1058834"></a>

## FShaderPlatformSettings::GetSelectedShaderViewComboText

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 88 · function

```
FText FShaderPlatformSettings::GetSelectedShaderViewComboText(EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex) const
```

AST · строки 88–97

```
90 Объявляет — const auto& Instance = PlatformData[QualityLevel].Instances[InstanceIndex];
91 Если (Instance.ArrShaderEntries.Num() == 0)
93   Возвращает FText::FromString(TEXT("-Compiling-Shaders-"))
96 Возвращает FText::FromString(Instance.ComboBoxSelectedEntry.ShaderName)
```

<a id="sym-1058835"></a>

## FShaderPlatformSettings::OnShaderViewComboSelectionChanged

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 99 · function

```
void FShaderPlatformSettings::OnShaderViewComboSelectionChanged(TSharedPtr<FMaterialShaderEntry> Item,EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

AST · строки 99–107

```
101 Если (Item.IsValid())
103   Объявляет — auto& Instance = PlatformData[QualityType].Instances[InstanceIndex];
104   Записывает в Instance.ComboBoxSelectedEntry значение *Item.Get()
105   Записывает в Instance.bUpdateShaderCode значение true
```

<a id="sym-1058836"></a>

## FShaderPlatformSettings::GetShaderCodeText

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 109 · function

```
FText FShaderPlatformSettings::GetShaderCodeText(const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

AST · строки 109–153

```
111 Если (PlatformData[QualityType].Instances.IsEmpty())
113   Возвращает FText::GetEmpty()
116 Вызывает check(InstanceIndex >= 0 && InstanceIndex < PlatformData[QualityType].Instances.Num())
117 Объявляет — auto& Instance = PlatformData[QualityType].Instances[InstanceIndex];
119 Если (!Instance.bUpdateShaderCode)
121   Возвращает Instance.ShaderCode
124 Записывает в Instance.ShaderCode значение LOCTEXT("ShaderCodeMsg", "Shader code compiling or not available!")
126 Объявляет — FMaterialResource *Resource = Instance.MaterialResourcesStats;
127 Объявляет — const FMaterialShaderMap* MaterialShaderMap = Resource->GetGameThreadShaderMap();
129 Объявляет — const bool bCompilationFinished = Resource->IsCompilationFinished() && (MaterialShaderMap != nullptr);
132 Если (bCompilationFinished)
134   Объявляет — TMap<FShaderId, TShaderRef<FShader>> ShaderMap;
135   Вызывает MaterialShaderMap->GetShaderList(ShaderMap)
137   Объявляет — const FShaderId& ShaderId = Instance.ComboBoxSelectedEntry.ShaderId;
139   Объявляет — const auto Entry = ShaderMap.Find(ShaderId);
140   Если (Entry != nullptr)
142     Объявляет — const TShaderRef<FShader>& Shader = *Entry;
143     Объявляет — const FMemoryImageString* ShaderSource = MaterialShaderMap->GetShaderSource(Shader.GetVertexFactoryType(), Shader.GetType(), ShaderId.PermutationId);
144     Если (ShaderSource != nullptr)
146       Записывает в Instance.bUpdateShaderCode значение false
147       Записывает в Instance.ShaderCode значение FText::FromString(*ShaderSource)
152 Возвращает Instance.ShaderCode
```

<a id="sym-1058837"></a>

## FShaderPlatformSettings::GetShaderCountText

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 155 · function

```
FText FShaderPlatformSettings::GetShaderCountText(const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

AST · строки 155–206

```
158 Объявляет — const UMaterialInterface* CurrentMaterial = MaterialInstance ? static_cast<UMaterialInterface*>(MaterialInstance) : static_cast<UMaterialInterface*>(Material);
160 Если (!CurrentMaterial)
162   Возвращает FText::GetEmpty()
165 Объявляет — const FMaterialResource* CurrentMatResource = CurrentMaterial->GetMaterialResource(PlatformShaderID, QualityType);
167 Если (!CurrentMatResource)
169   Возвращает FText::GetEmpty()
172 Объявляет — const FMaterialShaderMap* ShaderMap = CurrentMatResource->GetGameThreadShaderMap();
174 Если (!ShaderMap)
176   Возвращает FText::GetEmpty()
179 Объявляет — FPlatformTypeLayoutParameters LayoutParams;
180 Вызывает LayoutParams.InitializeForPlatform(nullptr)
184 Объявляет — FMaterialResource MatResShaderCount;
185 Вызывает MatResShaderCount.SetMaterial(nullptr, nullptr, CurrentMatResource->GetShaderPlatform(), CurrentMatResource->GetQualityLevel())
187 Объявляет — TArray<FDebugShaderTypeInfo> ShaderInfos;
188 Объявляет — const FCompilationShaderParameters MaterialParameters(CurrentMatResource, ShaderMap->GetCompilationOutput());
189 Вызывает MatResShaderCount.GetShaderTypes(LayoutParams, ShaderInfos, MaterialParameters)
191 Объявляет — int TotalShadersForMaterial = 0;
192 Перебор — for (const FDebugShaderTypeInfo& ShaderInfo : ShaderInfos)
194   Обновляет TotalShadersForMaterial операцией += с ShaderInfo.ShaderTypes.Num()
196   Перебор — for (const FDebugShaderPipelineInfo& PipelineInfo : ShaderInfo.Pipelines)
198     Обновляет TotalShadersForMaterial операцией += с PipelineInfo.ShaderTypes.Num()
202 Возвращает FText::Format( NSLOCTEXT("MaterialEditor", "NumShadersText", "Shaders: {0}"), TotalShadersForMaterial )
```

<a id="sym-1058838"></a>

## FShaderPlatformSettings::GetShadersStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 209 · function

```
FString FShaderPlatformSettings::GetShadersStats() const
```

AST · строки 209–234

```
211 Объявляет — static FString ExtraLine("---------------------------------------------\n");
212 Объявляет — FString ShadersStats;
213 Перебор — for (const FPlatformData& LevelData : PlatformData)
215   Цикл — for (int32 ShaderType = 0; ShaderType < (int32)ERepresentativeShader::Num; ++ShaderType)
217     Перебор — for (const FInstanceData& InstanceData : LevelData.Instances)
219       Если (InstanceData.ShaderStatsInfo.ShaderInstructionCount.IsEmpty())
221         Переходит к следующей итерации — continue;
224       Если (auto* Count = InstanceData.ShaderStatsInfo.ShaderInstructionCount.Find((ERepresentativeShader)ShaderType))
226         Обновляет ShadersStats операцией += с FString("\n") + ExtraLine + FMaterialStatsUtils::RepresentativeShaderTypeToString((ERepresentativeShader)ShaderType)
227         Обновляет ShadersStats операцией += с Count->StrDescriptionLong
233 Возвращает ShadersStats
```

<a id="sym-1058839"></a>

## FShaderPlatformSettings::AllocateMaterialResources

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 236 · function

```
void FShaderPlatformSettings::AllocateMaterialResources()
```

AST · строки 236–268

```
238 Вызывает ClearResources()
240 Объявляет — const ERHIFeatureLevel::Type TargetFeatureLevel = GetMaxSupportedFeatureLevel(PlatformShaderID);
242 Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex < EMaterialQualityLevel::Num; QualityLevelIndex++)
244   Объявляет — auto& Data = PlatformData[QualityLevelIndex].Instances.AddDefaulted_GetRef();
246   Записывает в Data.MaterialResourcesStats значение new FMaterialResourceStats()
247   Вызывает Data.MaterialResourcesStats->SetMaterial(Material, MaterialInstance, PlatformShaderID, (EMaterialQualityLevel::Type)QualityLevelIndex)
249   Вызывает Data.ShaderStatsInfo.Reset()
251   Записывает в Data.bNeedShaderRecompilation значение true
253   Цикл — for (int32 i = 0; i < DerivedMaterialInstances.Num(); ++i)
255     Объявляет — auto& Data2 = PlatformData[QualityLevelIndex].Instances.AddDefaulted_GetRef();
257     Записывает в Data2.MaterialResourcesStats значение new FMaterialResourceStats()
258     Вызывает Data2.MaterialResourcesStats->SetMaterial(DerivedMaterialInstances[i]->GetBaseMaterial(), DerivedMaterialInstances[i], PlatformShaderID, (EMaterialQualityLevel::Type)QualityLevelIndex)
260     Вызывает Data2.ShaderStatsInfo.Reset()
262     Записывает в Data2.bNeedShaderRecompilation значение true
266   Записывает в PlatformData[QualityLevelIndex].LastTimeCompilationRequested значение 0.0
```

<a id="sym-1058840"></a>

## FShaderPlatformSettings::SetMaterial

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 270 · function

```
void FShaderPlatformSettings::SetMaterial(UMaterial * InBaseMaterial,UMaterialInstance * InBaseMaterialInstance,const TArray<TObjectPtr<UMaterialInstance>> & InDerivedMaterialInstances)
```

AST · строки 270–301

```
272 Объявляет — bool bReallocate = false;
274 Если (InBaseMaterial != nullptr && InBaseMaterialInstance == nullptr && Material != InBaseMaterial)
276   Записывает в Material значение InBaseMaterial
277   Записывает в MaterialInstance значение nullptr
278   Записывает в bReallocate значение true
281 Если (InBaseMaterial == nullptr && InBaseMaterialInstance != nullptr && (MaterialInstance != InBaseMaterialInstance || Material != InBaseMaterialInstance->GetMaterial()))
285   Записывает в Material значение InBaseMaterialInstance->GetMaterial()
286   Записывает в MaterialInstance значение InBaseMaterialInstance
287   Записывает в bReallocate значение true
290 Если (DerivedMaterialInstances != InDerivedMaterialInstances)
293   Записывает в DerivedMaterialInstances значение InDerivedMaterialInstances
294   Записывает в bReallocate значение true
297 Если (bReallocate)
299   Вызывает AllocateMaterialResources()
```

<a id="sym-1058841"></a>

## FShaderPlatformSettings::CheckShaders

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 303 · function

```
bool FShaderPlatformSettings::CheckShaders(bool bIgnoreCooldown)
```

AST · строки 303–367

```
305 Если (Material == nullptr)
307   Возвращает false
310 Объявляет — bool bRefreshStatUI = false;
313 Объявляет — const double kMinimumTimeBetweenCompilationsSeconds = 1.5;
315 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
318 Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex < EMaterialQualityLevel::Num; QualityLevelIndex++)
320   Объявляет — auto &Data = PlatformData[QualityLevelIndex];
322   Объявляет — const bool bNeedsShaders = (bPresentInGrid && Data.bExtractStats) || Data.bExtractCode;
323   Объявляет — const bool bCooledDown = bIgnoreCooldown || (CurrentTime - Data.LastTimeCompilationRequested) > kMinimumTimeBetweenCompilationsSeconds;
325   Объявляет — bool bTriggeredCompilation = false;
327   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Data.Instances.Num(); ++InstanceIndex)
329     Объявляет — auto& Instance = Data.Instances[InstanceIndex];
331     Если (Instance.bNeedShaderRecompilation && bNeedsShaders)
333       Записывает в bRefreshStatUI значение true
336       Вызывает Instance.ShaderStatsInfo.Reset()
338       Если (bCooledDown)
340         Вызывает Instance.MaterialResourcesStats->CancelCompilation()
342         Вызывает Material->UpdateCachedExpressionData()
344         Если (MaterialInstance != nullptr)
346           Вызывает MaterialInstance->UpdateCachedData()
350         Вызывает Instance.MaterialResourcesStats->CacheShaders()
351         Записывает в Instance.bCompilingShaders значение true
352         Записывает в Instance.bUpdateShaderCode значение true
353         Записывает в Instance.bNeedShaderRecompilation значение false
355         Записывает в bTriggeredCompilation значение true
360   Если (bTriggeredCompilation)
362     Записывает в Data.LastTimeCompilationRequested значение CurrentTime
366 Возвращает bRefreshStatUI
```

<a id="sym-1058842"></a>

## FShaderPlatformSettings::Update

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 369 · function

```
bool FShaderPlatformSettings::Update()
```

AST · строки 369–448

```
371 Объявляет — bool bRetValue = CheckShaders(false);
374 Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex < EMaterialQualityLevel::Num; ++QualityLevelIndex)
376   Объявляет — auto& Data = PlatformData[QualityLevelIndex];
378   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Data.Instances.Num(); ++InstanceIndex)
380     Объявляет — auto& Instance = Data.Instances[InstanceIndex];
382     Если (!Instance.bCompilingShaders)
384       Переходит к следующей итерации — continue;
387     Объявляет — FMaterialResource* Resource = Instance.MaterialResourcesStats;
390     Объявляет — const bool bCompilationFinished = Resource->IsCompilationFinished();
391     Если (!bCompilationFinished)
393       Переходит к следующей итерации — continue;
396     Записывает в Instance.bCompilingShaders значение false
397     Записывает в Instance.bUpdateShaderCode значение true
399     Если (const FMaterialShaderMap * MaterialShaderMap = Resource->GetGameThreadShaderMap())
401       Объявляет — TMap<FShaderId, TShaderRef<FShader>> ShaderMap;
402       Вызывает MaterialShaderMap->GetShaderList(ShaderMap)
404       Вызывает Instance.ArrShaderEntries.Empty()
405       Перебор — for (const auto& Entry : ShaderMap)
407         Объявляет — FShaderType* EntryShader = Entry.Value.GetType();
408         Объявляет — FVertexFactoryType* VertexFactory = Entry.Value.GetVertexFactoryType();
410         Объявляет — FString ShaderName = FString::Printf(TEXT("%s/%s"), VertexFactory ? VertexFactory->GetName() : TEXT("NullVF"), EntryShader->GetName());
411         Объявляет — FString ShaderFullName = ShaderName;
413         Если (FString PermutationName = EntryShader->GetPermutationIdString(Entry.Key.PermutationId, /*bFullNames = */false); !PermutationName.IsEmpty())
416           Обновляет ShaderName операцией += с FString::Printf(TEXT("[%s]"), *PermutationName)
418         Если (FString PermutationFullName = EntryShader->GetPermutationIdString(Entry.Key.PermutationId, /*bFullNames = */true); !PermutationFullName.IsEmpty())
421           Обновляет ShaderFullName операцией += с FString::Printf(TEXT("\n%s"), *PermutationFullName)
424         Вызывает Instance.ArrShaderEntries.Add(MakeShareable(new FMaterialShaderEntry{ .ShaderId = Entry.Key, .ShaderName = ShaderName, .ShaderFullName = ShaderFullName }))
427       Если (Instance.ArrShaderEntries.Num() > 0)
429         Вызывает Instance.ArrShaderEntries.Sort([](const TSharedPtr<FMaterialShaderEntry>& First, const TSharedPtr<FMaterialShaderEntry>& Second) { return First->ShaderName < Second->ShaderName; })
434         Записывает в Instance.ComboBoxSelectedEntry значение *Instance.ArrShaderEntries[0]
437       Вызывает FMaterialStatsUtils::ExtractMatertialStatsInfo(PlatformShaderID, Instance.ShaderStatsInfo, Resource)
439       Записывает в Instance.bNeedToWarnAboutCompilationErrors значение Resource->GetCompileErrors().Num() > 0
441       Записывает в bRetValue значение true
447 Возвращает bRetValue
```

<a id="sym-1058843"></a>

## FShaderPlatformSettings::Update::__anon15d994f90102

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 430 · function

```
FShaderPlatformSettings::Update::__anon15d994f90102(const TSharedPtr<FMaterialShaderEntry>& First, const TSharedPtr<FMaterialShaderEntry>& Second)
```

Лямбда AST · строки 430–432

```
429 Захват лямбды — []
431 Возвращает First->ShaderName < Second->ShaderName
```

<a id="sym-1058844"></a>

## FShaderPlatformSettings::CachePendingShaders

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 450 · function

```
bool FShaderPlatformSettings::CachePendingShaders()
```

AST · строки 450–477

```
452 Объявляет — const bool bNeedsGridRefresh = CheckShaders(true);
454 Объявляет — FString MaterialName;
455 Объявляет — TArray<FMaterial*> MaterialsToCompile;
456 Цикл — for (int32 QualityLevelIndex = 0; QualityLevelIndex < EMaterialQualityLevel::Num; QualityLevelIndex++)
458   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PlatformData[QualityLevelIndex].Instances.Num(); ++InstanceIndex)
460     Объявляет — auto& Instance = PlatformData[QualityLevelIndex].Instances[InstanceIndex];
462     Если (Instance.bCompilingShaders)
464       Если (MaterialName.IsEmpty())
466         Записывает в MaterialName значение Instance.MaterialResourcesStats->GetFriendlyName()
469       Вызывает MaterialsToCompile.Add(Instance.MaterialResourcesStats)
474 Вызывает FMaterial::FinishCompilation(*MaterialName, MaterialsToCompile)
476 Возвращает bNeedsGridRefresh
```

<a id="sym-1058845"></a>

## FMaterialStats::~FMaterialStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 485 · function

```
FMaterialStats::~FMaterialStats()
```

Передаёт управление SaveSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает SaveSettings()
```

<a id="sym-1058846"></a>

## FMaterialStats::Initialize

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 490 · function

```
void FMaterialStats::Initialize(IMaterialEditor * InMaterialEditor,const bool bShowMaterialInstancesMenu,const bool bAllowIgnoringCompilationErrors)
```

AST · строки 490–531

```
492 Записывает в MaterialEditor значение InMaterialEditor
494 Записывает в StatsGrid значение MakeShareable(new FMaterialStatsGrid(AsShared()))
496 Вызывает BuildShaderPlatformDB(bAllowIgnoringCompilationErrors)
498 Вызывает LoadSettings(bAllowIgnoringCompilationErrors)
500 Вызывает StatsGrid->BuildGrid()
502 Записывает в GridStatsWidget значение SNew(SMaterialEditorStatsWidget) .MaterialStatsWPtr(SharedThis(this)) .ShowMaterialInstancesMenu(bShowMaterialInstancesMenu) .AllowIgnoringCompilationErrors(bAllowIgnoringCompilationErrors)
507 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
508 Объявляет — FMessageLogInitializationOptions LogOptions;
510 Записывает в LogOptions.bShowPages значение false
511 Записывает в LogOptions.bShowFilters значение false
512 Записывает в LogOptions.bAllowClear значение false
513 Записывает в LogOptions.MaxPageCount значение 1
514 Записывает в OldStatsListing значение MessageLogModule.CreateLogListing("MaterialEditorStats", LogOptions)
515 Записывает в OldStatsWidget значение MessageLogModule.CreateLogListingWidget(OldStatsListing.ToSharedRef())
517 Объявляет — auto ToolkitCommands = MaterialEditor->GetToolkitCommands();
518 Объявляет — const FMaterialEditorCommands& Commands = FMaterialEditorCommands::Get();
520 Вызывает ToolkitCommands->MapAction( Commands.TogglePlatformStats, FExecuteAction::CreateSP(this, &FMaterialStats::ToggleStats), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialStats::IsShowingStats))
526 Вызывает ToolkitCommands->MapAction( Commands.ToggleMaterialStats, FExecuteAction::CreateSP(this, &FMaterialStats::ToggleOldStats), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialStats::IsShowingOldStats))
```

<a id="sym-1058847"></a>

## FMaterialStats::LoadSettings

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 533 · function

```
void FMaterialStats::LoadSettings(const bool bAllowIgnoringCompilationErrors)
```

AST · строки 533–568

```
535 Записывает в Options значение NewObject<UMaterialStatsOptions>()
537 Перебор — for (const auto& PlatformEntry : ShaderPlatformStatsDB)
539   Объявляет — const EShaderPlatform PlatformID = PlatformEntry.Key;
540   Объявляет — const bool bPresentInGrid = !!Options->bPlatformUsed[PlatformID];
542   Объявляет — auto Platform = PlatformEntry.Value;
543   Вызывает Platform->SetPresentInGrid(bPresentInGrid)
546 Цикл — for (int32 i = 0; i < EMaterialQualityLevel::Num; ++i)
548   Объявляет — const bool bUsed = !!Options->bMaterialQualityUsed[i];
549   Записывает в bArrStatsQualitySelector[(EMaterialQualityLevel::Type)i] значение bUsed || bArrStatsQualitySelectorAlwaysOn[(EMaterialQualityLevel::Type)i]
551   Перебор — for (const auto& PlatformEntry : ShaderPlatformStatsDB)
553     Объявляет — TSharedPtr<FShaderPlatformSettings> SomePlatform = PlatformEntry.Value;
554     Если (SomePlatform.IsValid())
556       Вызывает SomePlatform->SetExtractStatsFlag((EMaterialQualityLevel::Type)i, bUsed)
561 Записывает в MaterialStatsDerivedMIOption значение Options->MaterialStatsDerivedMIOption
564 Если (!bAllowIgnoringCompilationErrors && (MaterialStatsDerivedMIOption == EMaterialStatsDerivedMIOption::Ignore || MaterialStatsDerivedMIOption == EMaterialStatsDerivedMIOption::InvalidOrMax))
566   Записывает в MaterialStatsDerivedMIOption значение EMaterialStatsDerivedMIOption::CompileOnly
```

<a id="sym-1058848"></a>

## FMaterialStats::SaveSettings

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 570 · function

```
void FMaterialStats::SaveSettings()
```

AST · строки 570–591

```
572 Перебор — for (const auto& PlatformEntry : ShaderPlatformStatsDB)
574   Объявляет — const EShaderPlatform PlatformID = PlatformEntry.Key;
575   Объявляет — const auto Platform = PlatformEntry.Value;
577   Объявляет — const bool bPresentInGrid = Platform->IsPresentInGrid();
578   Записывает в Options->bPlatformUsed[PlatformID] значение bPresentInGrid ? 1 : 0
581 Цикл — for (int32 i = 0; i < EMaterialQualityLevel::Num; ++i)
583   Объявляет — const bool bQualityPresent = GetStatsQualityFlag((EMaterialQualityLevel::Type)i);
585   Записывает в Options->bMaterialQualityUsed[i] значение bQualityPresent ? 1 : 0
588 Записывает в Options->MaterialStatsDerivedMIOption значение MaterialStatsDerivedMIOption
590 Вызывает Options->SaveConfig()
```

<a id="sym-1058849"></a>

## FMaterialStats::SetShowStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 593 · function

```
void FMaterialStats::SetShowStats(const bool bValue)
```

AST · строки 593–601

```
595 Записывает в bShowStats значение bValue
598 Вызывает DisplayStatsGrid(bShowStats)
600 Вызывает GetGridStatsWidget()->RequestRefresh()
```

<a id="sym-1058850"></a>

## FMaterialStats::SetShowOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 603 · function

```
void FMaterialStats::SetShowOldStats(const bool bValue)
```

AST · строки 603–609

```
605 Записывает в bShowOldStats значение bValue
608 Вызывает DisplayOldStats(bShowOldStats)
```

<a id="sym-1058851"></a>

## FMaterialStats::ToggleStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 611 · function

```
void FMaterialStats::ToggleStats()
```

Передаёт управление SetShowStats с аргументами !bShowStats. Сам вызов записан как отдельная инструкция.

AST · строки 611–615

```
614 Вызывает SetShowStats(!bShowStats)
```

<a id="sym-1058852"></a>

## FMaterialStats::ToggleOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 617 · function

```
void FMaterialStats::ToggleOldStats()
```

Передаёт управление SetShowOldStats с аргументами !bShowOldStats. Сам вызов записан как отдельная инструкция.

AST · строки 617–621

```
620 Вызывает SetShowOldStats(!bShowOldStats)
```

<a id="sym-1058853"></a>

## FMaterialStats::DisplayOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 623 · function

```
void FMaterialStats::DisplayOldStats(const bool bShow)
```

AST · строки 623–633

```
625 Если (bShow)
627   Вызывает MaterialEditor->GetTabManager()->TryInvokeTab(OldStatsTabId)
629 Иначе
629   Если (!bShowOldStats && OldStatsTab.IsValid())
631     Вызывает OldStatsTab.Pin()->RequestCloseTab()
```

<a id="sym-1058854"></a>

## FMaterialStats::DisplayStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 635 · function

```
void FMaterialStats::DisplayStatsGrid(const bool bShow)
```

AST · строки 635–645

```
637 Если (bShow)
639   Вызывает MaterialEditor->GetTabManager()->TryInvokeTab(StatsTabId)
641 Иначе
641   Если (!bShowStats && StatsTab.IsValid())
643     Вызывает StatsTab.Pin()->RequestCloseTab()
```

<a id="sym-1058855"></a>

## FMaterialStats::RefreshStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 647 · function

```
void FMaterialStats::RefreshStatsGrid()
```

AST · строки 647–650

```
649 Вызывает GetGridStatsWidget()->RequestRefresh()
```

<a id="sym-1058856"></a>

## FMaterialStats::BuildShaderPlatformDB

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 652 · function

```
void FMaterialStats::BuildShaderPlatformDB(const bool bAllowIgnoringCompilationErrors)
```

AST · строки 652–710

```
656 Если (!bAllowIgnoringCompilationErrors)
658   Записывает в bArrStatsQualitySelectorAlwaysOn[EMaterialQualityLevel::High] значение true
659   Записывает в bArrStatsQualitySelector[EMaterialQualityLevel::High] значение true
662 Ветка препроцессора — #if PLATFORM_WINDOWS
664   Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_PCD3D_SM5, TEXT("DirectX SM5"), true, TEXT("Desktop, DirectX, Shader Model 5"))
665   Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_PCD3D_SM6, TEXT("DirectX SM6"), true, TEXT("Desktop, DirectX, Shader Model 6"), !bAllowIgnoringCompilationErrors)
666   Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_PCD3D_ES3_1, TEXT("DirectX  Mobile"), true, TEXT("Desktop, DirectX, Mobile"), !bAllowIgnoringCompilationErrors)
670 Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_VULKAN_SM5, TEXT("Vulkan SM5"), true, TEXT("Desktop, Vulkan, Shader Model 5"))
671 Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_VULKAN_SM6, TEXT("Vulkan SM6"), true, TEXT("Desktop, Vulkan, Shader Model 6"))
672 Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_VULKAN_PCES3_1, TEXT("Vulkan Mobile"), true, TEXT("Desktop, Vulkan, Mobile"))
675 Вызывает AddShaderPlatform(EPlatformCategoryType::Android, SP_OPENGL_ES3_1_ANDROID, TEXT("Android GLES Mobile"), true, TEXT("Android, OpenGLES Mobile"))
676 Вызывает AddShaderPlatform(EPlatformCategoryType::Android, SP_VULKAN_ES3_1_ANDROID, TEXT("Android Vulkan Mobile"), true, TEXT("Android, Vulkan Mobile"))
677 Вызывает AddShaderPlatform(EPlatformCategoryType::Android, SP_VULKAN_SM5_ANDROID, TEXT("Android Vulkan SM5"), true, TEXT("Android, Vulkan SM5"))
679 Ветка препроцессора — #if PLATFORM_MAC
681   Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_METAL_SM5, TEXT("Metal SM5"), true, TEXT("macOS, Metal, Shader Model 5"))
682   Вызывает AddShaderPlatform(EPlatformCategoryType::Desktop, SP_METAL_SM6, TEXT("Metal SM6"), true, TEXT("macOS, Metal, Shader Model 6"), !bAllowIgnoringCompilationErrors)
686 Вызывает AddShaderPlatform(EPlatformCategoryType::IOS, SP_METAL_ES3_1_IOS, TEXT("IOS Metal ES3_1"), true, TEXT("iOS, Metal, Mobile"))
687 Вызывает AddShaderPlatform(EPlatformCategoryType::IOS, SP_METAL_SM5_IOS, TEXT("IOS Metal SM5"), true, TEXT("iOS, Metal, Shader Model 5"))
688 Вызывает AddShaderPlatform(EPlatformCategoryType::IOS, SP_METAL_SM6_IOS, TEXT("IOS Metal SM6"), true, TEXT("iOS, Metal, Shader Model 6"))
689 Вызывает AddShaderPlatform(EPlatformCategoryType::IOS, SP_METAL_SIM, TEXT("Metal Simulator"), true, TEXT("iOS, Metal, Mobile"))
691 Объявляет — ITargetPlatformManagerModule& TPM = GetTargetPlatformManagerRef();
694 Цикл — for (int32 StaticPlatform = SP_StaticPlatform_First; StaticPlatform <= SP_StaticPlatform_Last; ++StaticPlatform)
696   Объявляет — EShaderPlatform ShaderPlatform = (EShaderPlatform)StaticPlatform;
697   Если (FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform))
699     Объявляет — bool bIsConsole = FDataDrivenShaderPlatformInfo::GetIsConsole(ShaderPlatform);
701     Объявляет — const FName ShaderFormat = LegacyShaderPlatformToShaderFormat(ShaderPlatform);
702     Если (TPM.FindShaderFormat(ShaderFormat) != nullptr)
704       Объявляет — const FName PlatformName = ShaderPlatformToPlatformName(ShaderPlatform);
705       Вызывает AddShaderPlatform(bIsConsole ? EPlatformCategoryType::Console : EPlatformCategoryType::Desktop, ShaderPlatform, PlatformName, true, PlatformName.ToString())
```

<a id="sym-1058857"></a>

## FMaterialStats::AddShaderPlatform

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 712 · function

```
TSharedPtr<FShaderPlatformSettings> FMaterialStats::AddShaderPlatform(const EPlatformCategoryType PlatformType,const EShaderPlatform PlatformID,const FName PlatformName,const bool bAllowCodeView,const FString & Description,const bool bAlwaysOn)
```

AST · строки 712–735

```
714 Если (!FDataDrivenShaderPlatformInfo::IsValid(PlatformID))
716   Возвращает TSharedPtr<FShaderPlatformSettings>()
719 Объявляет — ITargetPlatformManagerModule& TPM = GetTargetPlatformManagerRef();
720 Объявляет — const IShaderFormat* ShaderFormat = TPM.FindShaderFormat(LegacyShaderPlatformToShaderFormat(PlatformID));
721 Объявляет — const bool bAllowPresenceInGrid = ShaderFormat ? ShaderFormat->CanCompileBinaryShaders() : false;
723 Объявляет — TSharedPtr<FShaderPlatformSettings> PlatformPtr = MakeShareable(new FShaderPlatformSettings(PlatformType, PlatformID, PlatformName, bAllowPresenceInGrid, bAllowCodeView, Description, bAlwaysOn));
724 Вызывает ShaderPlatformStatsDB.Add(PlatformID, PlatformPtr)
726 Объявляет — auto& ArrayPlatforms = PlatformTypeDB.FindOrAdd(PlatformType);
727 Вызывает ArrayPlatforms.Add(PlatformPtr)
729 Цикл — for (int32 i = 0; i < EMaterialQualityLevel::Num; ++i)
731   Вызывает PlatformPtr->SetExtractStatsFlag((EMaterialQualityLevel::Type)i, bAlwaysOn && bArrStatsQualitySelectorAlwaysOn[i])
734 Возвращает PlatformPtr
```

<a id="sym-1058858"></a>

## FMaterialStats::SignalMaterialChanged

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 737 · function

```
void FMaterialStats::SignalMaterialChanged()
```

AST · строки 737–746

```
739 Вызывает ExtractHLSLCode()
741 Перебор — for (auto Entry : ShaderPlatformStatsDB)
743   Цикл — for (int32 i = 0; i < EMaterialQualityLevel::Num; ++i)
744     Вызывает Entry.Value->SetNeedShaderCompilation((EMaterialQualityLevel::Type)i, true, MaterialStatsDerivedMIOption == EMaterialStatsDerivedMIOption::CompileOnly)
```

<a id="sym-1058859"></a>

## FMaterialStats::SwitchShaderPlatformUseStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 748 · function

```
bool FMaterialStats::SwitchShaderPlatformUseStats(const EShaderPlatform PlatformID)
```

AST · строки 748–762

```
750 Объявляет — bool bRetValue = false;
752 Объявляет — auto* Item = ShaderPlatformStatsDB.Find(PlatformID);
753 Если (Item != nullptr)
755   Записывает в bRetValue значение (*Item)->FlipPresentInGrid()
757   Вызывает GetStatsGrid()->OnAddOrRemovePlatform(*Item)
758   Вызывает SaveSettings()
761 Возвращает bRetValue
```

<a id="sym-1058860"></a>

## FMaterialStats::SetStatusQualityFlag

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 764 · function

```
void FMaterialStats::SetStatusQualityFlag(const EMaterialQualityLevel::Type QualityLevel,const bool bValue)
```

AST · строки 764–780

```
766 Вызывает check(QualityLevel < EMaterialQualityLevel::Num)
768 Записывает в bArrStatsQualitySelector[QualityLevel] значение bValue || bArrStatsQualitySelectorAlwaysOn[QualityLevel]
770 Перебор — for (const auto& PlatformEntry : ShaderPlatformStatsDB)
772   Объявляет — TSharedPtr<FShaderPlatformSettings> SomePlatform = PlatformEntry.Value;
773   Если (SomePlatform.IsValid())
775     Вызывает SomePlatform->SetExtractStatsFlag(QualityLevel, bValue)
779 Вызывает SaveSettings()
```

<a id="sym-1058861"></a>

## FMaterialStats::SwitchStatsQualityFlag

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 782 · function

```
bool FMaterialStats::SwitchStatsQualityFlag(EMaterialQualityLevel::Type Quality)
```

AST · строки 782–790

```
784 Вызывает check(Quality < EMaterialQualityLevel::Num)
786 Объявляет — const bool bValue = !bArrStatsQualitySelector[Quality];
787 Вызывает SetStatusQualityFlag(Quality, bValue)
789 Возвращает bValue
```

<a id="sym-1058862"></a>

## FMaterialStats::SetMaterialStatsDerivedMIOption

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 792 · function

```
void FMaterialStats::SetMaterialStatsDerivedMIOption(const EMaterialStatsDerivedMIOption value)
```

AST · строки 792–802

```
794 Записывает в MaterialStatsDerivedMIOption значение value
796 Если (MaterialEditor != nullptr)
798   Вызывает MaterialEditor->RefreshStatsMaterials()
801 Вызывает SaveSettings()
```

<a id="sym-1058863"></a>

## FMaterialStats::SetShaderPlatformUseCodeView

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 804 · function

```
void FMaterialStats::SetShaderPlatformUseCodeView(const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type Quality,const bool bValue)
```

AST · строки 804–811

```
806 Объявляет — auto* Item = ShaderPlatformStatsDB.Find(PlatformID);
807 Если (Item != nullptr)
809   Вызывает (*Item)->SetCodeViewNeeded(Quality, bValue)
```

<a id="sym-1058864"></a>

## FMaterialStats::GetPlatformName

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 813 · function

```
FName FMaterialStats::GetPlatformName(const EShaderPlatform InEnumValue) const
```

AST · строки 813–824

```
815 Объявляет — FName PlatformName = NAME_None;
817 Объявляет — auto* Entry = ShaderPlatformStatsDB.Find(InEnumValue);
818 Если (Entry != nullptr && Entry->IsValid())
820   Записывает в PlatformName значение (*Entry)->GetPlatformName()
823 Возвращает PlatformName
```

<a id="sym-1058865"></a>

## FMaterialStats::GetShaderPlatformID

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 826 · function

```
EShaderPlatform FMaterialStats::GetShaderPlatformID(const FName InName) const
```

AST · строки 826–837

```
828 Перебор — for (auto Entry : ShaderPlatformStatsDB)
830   Если (Entry.Value.Get()->GetPlatformName() == InName)
832     Возвращает Entry.Key
836 Возвращает SP_NumPlatforms
```

<a id="sym-1058866"></a>

## FMaterialStats::GetPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 839 · function

```
TSharedPtr<FShaderPlatformSettings> FMaterialStats::GetPlatformSettings(const EShaderPlatform PlatformID)
```

AST · строки 839–848

```
841 Объявляет — auto* Entry = ShaderPlatformStatsDB.Find(PlatformID);
842 Если (Entry == nullptr)
844   Возвращает TSharedPtr<FShaderPlatformSettings>(nullptr)
847 Возвращает *Entry
```

<a id="sym-1058867"></a>

## FMaterialStats::GetPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 850 · function

```
TSharedPtr<FShaderPlatformSettings> FMaterialStats::GetPlatformSettings(const FName PlatformName)
```

AST · строки 850–855

```
852 Объявляет — const EShaderPlatform PlatformID = GetShaderPlatformID(PlatformName);
854 Возвращает GetPlatformSettings(PlatformID)
```

<a id="sym-1058868"></a>

## FMaterialStats::GetShaderCodeText

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 857 · function

```
FText FMaterialStats::GetShaderCodeText(const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

AST · строки 857–866

```
859 Объявляет — auto* Entry = ShaderPlatformStatsDB.Find(PlatformID);
860 Если (Entry == nullptr)
862   Возвращает NSLOCTEXT("MaterialStats", "ShaderStatsNotAvailableMsg", "Shader code compiling or not available!")
865 Возвращает (*Entry)->GetShaderCodeText(QualityType, InstanceIndex)
```

<a id="sym-1058869"></a>

## FMaterialStats::GetShaderCountText

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 868 · function

```
FText FMaterialStats::GetShaderCountText(const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

AST · строки 868–877

```
870 Объявляет — auto* Entry = ShaderPlatformStatsDB.Find(PlatformID);
871 Если (Entry == nullptr)
873   Возвращает NSLOCTEXT("MaterialStats", "ShaderCountNotAvailableMsg", "Shader count not available!")
876 Возвращает (*Entry)->GetShaderCountText(QualityType, InstanceIndex)
```

<a id="sym-1058870"></a>

## FMaterialStats::GetShadersStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 879 · function

```
FString FMaterialStats::GetShadersStats() const
```

AST · строки 879–897

```
881 Объявляет — static FString ExtraLine("=============================================\n");
882 Объявляет — FString ShadersStats;
883 Объявляет — int Index = 0;
884 Перебор — for (const auto& MapEntry : ShaderPlatformStatsDB)
886   Объявляет — TSharedPtr<FShaderPlatformSettings> PlatformPtr = MapEntry.Value;
887   Объявляет — FString PlatformShadersStats = PlatformPtr->GetShadersStats();
888   Если (PlatformShadersStats.Len())
890     Обновляет ShadersStats операцией += с (Index ? FString("\n\n") : FString("")) + ExtraLine + ExtraLine + PlatformPtr->GetPlatformName().GetPlainNameString()
891     Обновляет ShadersStats операцией += с PlatformShadersStats
892     Операция — ++Index
896 Возвращает ShadersStats
```

<a id="sym-1058871"></a>

## FMaterialStats::Update

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 899 · function

```
void FMaterialStats::Update()
```

AST · строки 899–945

```
901 Объявляет — const bool bNeedsUpdate = IsShowingStats() || IsCodeViewWindowActive();
905 Если (!bNeedsUpdate && !GetProvideDerivedMIFlag())
907   Завершает вызов без значения
911 Перебор — for (const auto& Entry : ShaderPlatformStatsDB)
913   Объявляет — auto PlatformStats = Entry.Value;
914   Обновляет bNeedsGridRefresh операцией |= с PlatformStats->Update()
917 Если (!bNeedsUpdate)
919   Завершает вызов без значения
922 Если (bNeedsGridRefresh)
925   Если (GetMaterialStatsDerivedMIOption() == EMaterialStatsDerivedMIOption::CompileOnly)
927     Объявляет — auto GridPtr = GetGridStatsWidget();
928     Если (GridPtr.IsValid())
930       Вызывает GridPtr->OnColumnNumChanged()
933   Иначе
935     Вызывает GetStatsGrid()->OnShaderChanged()
939   Вызывает RefreshDependentTabs.Broadcast()
941   Записывает в bNeedsGridRefresh значение false
944 Вызывает ComputeGridWarnings()
```

<a id="sym-1058872"></a>

## FMaterialStats::CacheAndCompilePendingShaders

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 947 · function

```
void FMaterialStats::CacheAndCompilePendingShaders()
```

AST · строки 947–954

```
949 Перебор — for (const auto& Entry : ShaderPlatformStatsDB)
951   Объявляет — auto PlatformStats = Entry.Value;
952   Обновляет bNeedsGridRefresh операцией |= с PlatformStats->CachePendingShaders()
```

<a id="sym-1058873"></a>

## FMaterialStats::SetMaterial

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 956 · function

```
void FMaterialStats::SetMaterial(UMaterial * InMaterial,const TArray<TObjectPtr<UMaterialInstance>> & InDerivedMaterialInstances)
```

AST · строки 956–978

```
958 Если (MaterialInterface != InMaterial || DerivedMaterialInstances != InDerivedMaterialInstances)
960   Записывает в MaterialInterface значение InMaterial
961   Записывает в DerivedMaterialInstances значение InDerivedMaterialInstances
963   Перебор — for (const auto& Entry : ShaderPlatformStatsDB)
965     Объявляет — auto& Platform = Entry.Value;
966     Если (Platform.IsValid())
968       Вызывает Platform->SetMaterial(InMaterial, nullptr, DerivedMaterialInstances)
972   Объявляет — auto GridPtr = GetGridStatsWidget();
973   Если (GridPtr.IsValid())
975     Вызывает GridPtr->OnColumnNumChanged()
```

<a id="sym-1058874"></a>

## FMaterialStats::SetMaterial

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 980 · function

```
void FMaterialStats::SetMaterial(UMaterialInstance * InMaterialInstance)
```

AST · строки 980–999

```
982 Записывает в MaterialInterface значение InMaterialInstance
983 Вызывает DerivedMaterialInstances.Empty()
985 Перебор — for (const auto& Entry : ShaderPlatformStatsDB)
987   Объявляет — auto& Platform = Entry.Value;
988   Если (Platform.IsValid())
990     Вызывает Platform->SetMaterial(nullptr, InMaterialInstance, DerivedMaterialInstances)
994 Объявляет — auto GridPtr = GetGridStatsWidget();
995 Если (GridPtr.IsValid())
997   Вызывает GridPtr->OnColumnNumChanged()
```

<a id="sym-1058875"></a>

## FMaterialStats::AnyNewCompilationErrors

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1001 · function

```
bool FMaterialStats::AnyNewCompilationErrors(const int32 StartingFromInstanceIndex)
```

AST · строки 1001–1023

```
1003 Объявляет — bool bNewCompilationErrors = false;
1005 Перебор — for (const auto& Entry : ShaderPlatformStatsDB)
1007   Объявляет — auto& Platform = Entry.Value;
1008   Если (Platform.IsValid())
1010     Цикл — for (int32 QualityLevel = 0; QualityLevel < EMaterialQualityLevel::Num; ++QualityLevel)
1012       Цикл — for (int32 InstanceIndex = StartingFromInstanceIndex; InstanceIndex < Platform->GetPlatformData(static_cast<EMaterialQualityLevel::Type>(QualityLevel)).Instances.Num(); ++InstanceIndex)
1014         Объявляет — auto &Data = Platform->GetInstanceData(static_cast<EMaterialQualityLevel::Type>(QualityLevel), InstanceIndex);
1015         Обновляет bNewCompilationErrors операцией |= с Data.bNeedToWarnAboutCompilationErrors
1016         Записывает в Data.bNeedToWarnAboutCompilationErrors значение false
1022 Возвращает bNewCompilationErrors
```

<a id="sym-1058876"></a>

## GenerateLineNoTextForCodeView

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1026 · function

```
FText GenerateLineNoTextForCodeView(const FString & InSourceCode)
```

AST · строки 1026–1041

```
1028 Объявляет — FString LineNumberStr;
1029 Объявляет — int32 LineNo = 1;
1031 Перебор — for (TCHAR Chr : InSourceCode)
1033   Если (Chr == TEXT('\n'))
1035     Обновляет LineNumberStr операцией += с FString::Printf(TEXT("% 6d\n"), LineNo)
1036     Операция — ++LineNo
1040 Возвращает FText::FromString(MoveTemp(LineNumberStr))
```

<a id="sym-1058877"></a>

## FMaterialStats::BuildShaderCodeWidget

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1043 · function

```
TSharedRef<SWidget> FMaterialStats::BuildShaderCodeWidget(FText TextLabel,TFunction<FText (void)> && InShaderCodeCallback,TFunction<FReply (void)> && InCopyCodeCallback,TAttribute<EVisibility> InVisibilityAttribute)
```

AST · строки 1043–1118

```
1045 Объявляет — TSharedRef<SVerticalBox> Box = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) // Copy Button + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("CopyHLSLButton", "Copy")) .ToolTipText(LOCTEXT("CopyHLSLButtonToolTip", "Copies all HLSL code to the clipboard.")) .ContentPadding(3) .OnClicked_Lambda(InCopyCodeCallback) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(TextLabel) ] ] // Separator + SVerticalBox::Slot() .FillHeight(1) [ SNew(SSeparator) ] ] + SVerticalBox::Slot() .FillHeight(1) [ SNew(SScrollBox) + SScrollBox::Slot().Padding(5) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) + SSplitter::Slot() .Resizable(false) .SizeRule(SSplitter::SizeToContent) [ SNew(STextBlock) .Text_Lambda([InShaderCodeCallback]() { return GenerateLineNoTextForCodeView(InShaderCodeCallback().ToString()); }) .TextStyle(FAppStyle::Get(), "MessageLog") .ColorAndOpacity(FLinearColor::Gray) ] + SSplitter::Slot() [ SNew(SMultiLineEditableText) .Text_Lambda([InShaderCodeCallback]() { return InShaderCodeCallback(); }) .TextStyle(FAppStyle::Get(), "MessageLog") .IsReadOnly(true) .Marshaller(SyntaxHighlighter) ] ] ];
1115 Вызывает Box->SetVisibility(InVisibilityAttribute)
1117 Возвращает Box
```

<a id="sym-1058878"></a>

## FMaterialStats::BuildShaderCodeWidget::__anon15d994f90202

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1098 · function

```
FMaterialStats::BuildShaderCodeWidget::__anon15d994f90202()
```

Лямбда AST · строки 1098–1100

```
1097 Захват лямбды — [InShaderCodeCallback]
1099 Возвращает GenerateLineNoTextForCodeView(InShaderCodeCallback().ToString())
```

<a id="sym-1058879"></a>

## FMaterialStats::BuildShaderCodeWidget::__anon15d994f90302

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1107 · function

```
FMaterialStats::BuildShaderCodeWidget::__anon15d994f90302()
```

Лямбда AST · строки 1107–1107

```
1107 Захват лямбды — [InShaderCodeCallback]
1107 Возвращает InShaderCodeCallback()
```

<a id="sym-1058880"></a>

## FMaterialStats::SpawnTab_HLSLCode

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1120 · function

```
TSharedRef<class SDockTab> FMaterialStats::SpawnTab_HLSLCode(const class FSpawnTabArgs & Args)
```

AST · строки 1120–1177

```
1122 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("HLSLCodeTitle", "HLSL Code")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() [ BuildShaderCodeWidget(LOCTEXT("CurrentTranslatorLabel", "New Translator HLSL Code"), [Code = &HLSLCode]() { return FText::FromString(*Code); }, [Code = &HLSLCode]() { FPlatformApplicationMisc::ClipboardCopy(**Code); return FReply::Handled(); }, MakeAttributeLambda([Code = &HLSLCode]() { return (*Code).Len() == 0 ? EVisibility::Collapsed : EVisibility::Visible; }) ) ] +SSplitter::Slot() [ BuildShaderCodeWidget(LOCTEXT("PreviousTranslatorLabel", "HLSL Code"), [Code = &PreviousTranslatorHLSLCode]() { return FText::FromString(*Code); }, [Code = &PreviousTranslatorHLSLCode]() { FPlatformApplicationMisc::ClipboardCopy(**Code); return FReply::Handled(); }, MakeAttributeLambda([Code = &PreviousTranslatorHLSLCode]() { return (*Code).Len() == 0 ? EVisibility::Collapsed : EVisibility::Visible; }) ) ] ] +SSplitter::Slot() [ BuildShaderCodeWidget(LOCTEXT("MaterialIRLabel", "Intermediate Representation"), [Code = &MaterialIR]() { return FText::FromString(*Code); }, [Code = &MaterialIR]() { FPlatformApplicationMisc::ClipboardCopy(**Code); return FReply::Handled(); }, MakeAttributeLambda([Code = &MaterialIR]() { return (*Code).Len() == 0 ? EVisibility::Collapsed : EVisibility::Visible; }) ) ] ] ];
1172 Записывает в HLSLTab значение SpawnedTab
1174 Вызывает ExtractHLSLCode()
1176 Возвращает SpawnedTab
```

<a id="sym-1058881"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90402

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1138 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90402()
```

Лямбда AST · строки 1138–1138

```
1138 Захват лямбды — [Code = &HLSLCode]
1138 Возвращает FText::FromString(*Code)
```

<a id="sym-1058882"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90502

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1139 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90502()
```

Лямбда AST · строки 1139–1142

```
1139 Захват лямбды — [Code = &HLSLCode]
1140 Вызывает FPlatformApplicationMisc::ClipboardCopy(**Code)
1141 Возвращает FReply::Handled()
```

<a id="sym-1058883"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90602

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1143 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90602()
```

Лямбда AST · строки 1143–1143

```
1143 Захват лямбды — [Code = &HLSLCode]
1143 Возвращает (*Code).Len() == 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1058884"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90702

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1149 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90702()
```

Лямбда AST · строки 1149–1149

```
1149 Захват лямбды — [Code = &PreviousTranslatorHLSLCode]
1149 Возвращает FText::FromString(*Code)
```

<a id="sym-1058885"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90802

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1150 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90802()
```

Лямбда AST · строки 1150–1153

```
1150 Захват лямбды — [Code = &PreviousTranslatorHLSLCode]
1151 Вызывает FPlatformApplicationMisc::ClipboardCopy(**Code)
1152 Возвращает FReply::Handled()
```

<a id="sym-1058886"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90902

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1154 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90902()
```

Лямбда AST · строки 1154–1154

```
1154 Захват лямбды — [Code = &PreviousTranslatorHLSLCode]
1154 Возвращает (*Code).Len() == 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1058887"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90a02

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1161 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90a02()
```

Лямбда AST · строки 1161–1161

```
1161 Захват лямбды — [Code = &MaterialIR]
1161 Возвращает FText::FromString(*Code)
```

<a id="sym-1058888"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90b02

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1162 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90b02()
```

Лямбда AST · строки 1162–1165

```
1162 Захват лямбды — [Code = &MaterialIR]
1163 Вызывает FPlatformApplicationMisc::ClipboardCopy(**Code)
1164 Возвращает FReply::Handled()
```

<a id="sym-1058889"></a>

## FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90c02

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1166 · function

```
FMaterialStats::SpawnTab_HLSLCode::__anon15d994f90c02()
```

Лямбда AST · строки 1166–1166

```
1166 Захват лямбды — [Code = &MaterialIR]
1166 Возвращает (*Code).Len() == 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1058890"></a>

## FMaterialStats::SpawnTab_ShaderCode

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1179 · function

```
TSharedRef<SDockTab> FMaterialStats::SpawnTab_ShaderCode(const FSpawnTabArgs & Args,const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 1179–1293

```
1181 Вызывает SetShaderPlatformUseCodeView(PlatformID, QualityLevel, true)
1183 Объявляет — const FString PlatformName = GetPlatformName(PlatformID).ToString();
1184 Объявляет — const FString FullPlatformName = PlatformName + TEXT(" -- ") + FMaterialStatsUtils::MaterialQualityToString(QualityLevel);
1186 Объявляет — TSharedPtr<FShaderPlatformSettings> PlatformPtr = GetPlatformSettings(PlatformID);
1187 Вызывает check(PlatformPtr.IsValid())
1189 Объявляет — const TArray<TSharedPtr<FMaterialShaderEntry>> *ShaderEntriesPtr = PlatformPtr->GetShaderEntries(QualityLevel, InstanceIndex);
1191 Если (ShaderEntriesPtr == nullptr)
1194   Объявляет — static TArray<TSharedPtr<FMaterialShaderEntry>> EmptyShaderEntriesArray = {};
1195   Записывает в ShaderEntriesPtr значение &EmptyShaderEntriesArray
1199 Объявляет — TSharedRef<SScrollBar> ExternalScrollbar = SNew(SScrollBar).Orientation(EOrientation::Orient_Vertical);
1201 Вызывает ensure(ShaderEntriesPtr != nullptr)
1202 Объявляет — TSharedRef<SListView<TSharedPtr<FMaterialShaderEntry>>> ShaderListView = SNew(SListView<TSharedPtr<FMaterialShaderEntry>>) .ListItemsSource(ShaderEntriesPtr) .SelectionMode(ESelectionMode::Single) .ExternalScrollbar(ExternalScrollbar) .OnGenerateRow_Lambda([](TSharedPtr<FMaterialShaderEntry> Value, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(STableRow<TSharedPtr<FMaterialShaderEntry>>, OwnerTable) [ SNew(STextBlock) .AutoWrapText(false) .Text(FText::FromString(Value->ShaderName)) .ToolTipText(FText::FromString(Value->ShaderFullName)) ]; }) .OnSelectionChanged_Lambda([PlatformPtr, QualityLevel, InstanceIndex](TSharedPtr<FMaterialShaderEntry> Item, ESelectInfo::Type SelectInfo) { PlatformPtr->OnShaderViewComboSelectionChanged(Item, QualityLevel, InstanceIndex); });
1218 Объявляет — FDelegateHandle ShaderListUpdater = RefreshDependentTabs.AddLambda([PlatformPtrWeakPtr = PlatformPtr.ToWeakPtr(), ShaderListWeakPtr = ShaderListView.ToWeakPtr(), QualityLevel, InstanceIndex]() { TSharedPtr<FShaderPlatformSettings> PlatformPtr = PlatformPtrWeakPtr.Pin(); TSharedPtr<SListView<TSharedPtr<FMaterialShaderEntry>>> ShaderListView = ShaderListWeakPtr.Pin(); if (PlatformPtr.IsValid() && ShaderListView.IsValid()) { ShaderListView->SetItemsSource(PlatformPtr->GetShaderEntries(QualityLevel, InstanceIndex)); ShaderListView->RequestListRefresh(); } });
1229 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .OnTabClosed_Lambda([MaterialStatsWeakPtr = this->AsWeak(), ShaderListUpdater](TSharedRef<SDockTab> Tab) { TSharedPtr<FMaterialStats> MaterialStats = MaterialStatsWeakPtr.Pin(); if (MaterialStats.IsValid() && ShaderListUpdater.IsValid()) { MaterialStats->RefreshDependentTabs.Remove(ShaderListUpdater); } }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(FullPlatformName)) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) + SSplitter::Slot() .Value(0.3f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ConsumeMouseWheel(EConsumeMouseWheel::Never) + SScrollBox::Slot() [ ShaderListView ] ] + SHorizontalBox::Slot() .AutoWidth() [ ExternalScrollbar ] ] + SSplitter::Slot() .Value(0.7f) [ PlatformPtr->GetShaderViewerScrollBox(QualityLevel).ToSharedRef() ] ] ];
1288 Вызывает PlatformPtr->SetCodeViewerTab(QualityLevel, SpawnedTab)
1290 Вызывает SpawnedTab->SetLabel(FText::FromString(PlatformName))
1292 Возвращает SpawnedTab
```

<a id="sym-1058891"></a>

## FMaterialStats::SpawnTab_ShaderCode::__anon15d994f90d02

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1206 · function

```
FMaterialStats::SpawnTab_ShaderCode::__anon15d994f90d02(TSharedPtr<FMaterialShaderEntry> Value, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1206–1214

```
1206 Захват лямбды — []
1207 Возвращает SNew(STableRow<TSharedPtr<FMaterialShaderEntry>>, OwnerTable) [ SNew(STextBlock) .AutoWrapText(false) .Text(FText::FromString(Value->ShaderName)) .ToolTipText(FText::FromString(Value->ShaderFullName)) ]
```

<a id="sym-1058892"></a>

## FMaterialStats::SpawnTab_ShaderCode::__anon15d994f90e02

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1215 · function

```
FMaterialStats::SpawnTab_ShaderCode::__anon15d994f90e02(TSharedPtr<FMaterialShaderEntry> Item, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 1215–1215

```
1215 Захват лямбды — [PlatformPtr, QualityLevel, InstanceIndex]
1215 Вызывает PlatformPtr->OnShaderViewComboSelectionChanged(Item, QualityLevel, InstanceIndex)
```

<a id="sym-1058893"></a>

## FMaterialStats::SpawnTab_ShaderCode::__anon15d994f90f02

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1219 · function

```
FMaterialStats::SpawnTab_ShaderCode::__anon15d994f90f02()
```

Лямбда AST · строки 1219–1227

```
1218 Захват лямбды — [PlatformPtrWeakPtr = PlatformPtr.ToWeakPtr(), ShaderListWeakPtr = ShaderListView.ToWeakPtr(), QualityLevel, InstanceIndex]
1220 Объявляет — TSharedPtr<FShaderPlatformSettings> PlatformPtr = PlatformPtrWeakPtr.Pin();
1221 Объявляет — TSharedPtr<SListView<TSharedPtr<FMaterialShaderEntry>>> ShaderListView = ShaderListWeakPtr.Pin();
1222 Если (PlatformPtr.IsValid() && ShaderListView.IsValid())
1224   Вызывает ShaderListView->SetItemsSource(PlatformPtr->GetShaderEntries(QualityLevel, InstanceIndex))
1225   Вызывает ShaderListView->RequestListRefresh()
```

<a id="sym-1058894"></a>

## FMaterialStats::SpawnTab_ShaderCode::__anon15d994f91002

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1231 · function

```
FMaterialStats::SpawnTab_ShaderCode::__anon15d994f91002(TSharedRef<SDockTab> Tab)
```

Лямбда AST · строки 1231–1237

```
1230 Захват лямбды — [MaterialStatsWeakPtr = this->AsWeak(), ShaderListUpdater]
1232 Объявляет — TSharedPtr<FMaterialStats> MaterialStats = MaterialStatsWeakPtr.Pin();
1233 Если (MaterialStats.IsValid() && ShaderListUpdater.IsValid())
1235   Вызывает MaterialStats->RefreshDependentTabs.Remove(ShaderListUpdater)
```

<a id="sym-1058895"></a>

## FMaterialStats::MakeTabName

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1295 · function

```
FName FMaterialStats::MakeTabName(const EPlatformCategoryType PlatformType,const EShaderPlatform ShaderPlatformType,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

AST · строки 1295–1300

```
1297 Объявляет — const FString TabName = FMaterialStatsUtils::GetPlatformTypeName(PlatformType) + FMaterialStatsUtils::ShaderPlatformTypeName(ShaderPlatformType) + FMaterialStatsUtils::MaterialQualityToString(QualityLevel) + FString::FromInt(InstanceIndex);
1299 Возвращает FName(*TabName)
```

<a id="sym-1058896"></a>

## FMaterialStats::BuildViewShaderCodeMenus

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1302 · function

```
void FMaterialStats::BuildViewShaderCodeMenus()
```

AST · строки 1302–1401

```
1304 Объявляет — auto TabManager = MaterialEditor->GetTabManager();
1305 Объявляет — auto ParentCategoryRef = MaterialEditor->GetWorkspaceMenuCategory();
1307 Объявляет — TSharedPtr<FWorkspaceItem> PlatformGroupMenuItem = ParentCategoryRef->AddGroup(LOCTEXT("ViewShaderCodePlatformsGroupMenu", "Shader Code"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.Tabs.HLSLCode"));
1311 Объявляет — FHLSLSyntaxHighlighterMarshaller::FSyntaxTextStyle CodeStyle( FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Normal"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Operator"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Keyword"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.String"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Number"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Comment"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.PreProcessorKeyword"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Error"));
1321 Записывает в SyntaxHighlighter значение FHLSLSyntaxHighlighterMarshaller::Create(CodeStyle)
1324 Вызывает TabManager->RegisterTabSpawner( HLSLCodeTabId, FOnSpawnTab::CreateSP(this, &FMaterialStats::SpawnTab_HLSLCode)) .SetDisplayName( LOCTEXT("HLSLCodeTab", "HLSL Code") ) .SetGroup( PlatformGroupMenuItem.ToSharedRef() ) .SetIcon( FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.Tabs.HLSLCode") )
1329 Объявляет — const int32 InstanceIndex = 0;
1331 Перебор — for (auto MapEntry : PlatformTypeDB)
1333   Объявляет — const EPlatformCategoryType PlatformType = MapEntry.Key;
1335   Объявляет — const FString PlatformName = FMaterialStatsUtils::GetPlatformTypeName(PlatformType);
1336   Объявляет — TSharedPtr<FWorkspaceItem> PlatformMenuItem = PlatformGroupMenuItem->AddGroup(FText::FromString(PlatformName), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.Tabs.HLSLCode"));
1338   Объявляет — const auto& ArrShaderPlatforms = MapEntry.Value;
1340   Цикл — for (int32 i = 0; i < ArrShaderPlatforms.Num(); ++i)
1342     Объявляет — const auto& PlatformPtr = ArrShaderPlatforms[i];
1344     Если (!PlatformPtr.IsValid())
1346       Переходит к следующей итерации — continue;
1349     Объявляет — const EShaderPlatform PlatformID = PlatformPtr->GetPlatformShaderType();
1351     Если (PlatformID == SP_NumPlatforms || !PlatformPtr->IsCodeViewAllowed())
1353       Переходит к следующей итерации — continue;
1356     Объявляет — const FString ShaderPlatformName = PlatformPtr->GetPlatformName().ToString();
1357     Объявляет — TSharedPtr<FWorkspaceItem> ShaderPlatformMenuItem = PlatformMenuItem->AddGroup(FText::FromString(ShaderPlatformName), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.Tabs.HLSLCode"));
1359     Цикл — for (int32 q = 0; q < EMaterialQualityLevel::Num; ++q)
1361       Объявляет — const EMaterialQualityLevel::Type QualityLevel = (EMaterialQualityLevel::Type)q;
1363       Объявляет — const FString MaterialQualityName = FMaterialStatsUtils::MaterialQualityToString(QualityLevel);
1364       Объявляет — const FName TabName = MakeTabName(PlatformType, PlatformID, QualityLevel, InstanceIndex);
1366       Вызывает TabManager->RegisterTabSpawner(TabName, FOnSpawnTab::CreateSP(this, &FMaterialStats::SpawnTab_ShaderCode, PlatformID, QualityLevel, InstanceIndex)) .SetGroup(ShaderPlatformMenuItem.ToSharedRef()) .SetDisplayName(FText::FromString(MaterialQualityName))
1370       Объявляет — TSharedRef<SScrollBox> CodeScrollBox = SNew(SScrollBox) + SScrollBox::Slot().Padding(5) [ BuildShaderCodeWidget(LOCTEXT("ShaderCodeLabel", "Shader Code"), [MaterialStats = TWeakPtr<FMaterialStats>(SharedThis(this)), PlatformID, QualityLevel]() { auto StatsPtr = MaterialStats.Pin(); if (StatsPtr.IsValid()) { return StatsPtr->GetShaderCodeText(PlatformID, QualityLevel, InstanceIndex); } return FText::FromString(TEXT("Error reading shader code!")); }, [MaterialStats = TWeakPtr<FMaterialStats>(SharedThis(this)), PlatformID, QualityLevel]() { auto StatsPtr = MaterialStats.Pin(); if (StatsPtr.IsValid()) { FText ShaderCode = StatsPtr->GetShaderCodeText(PlatformID, QualityLevel, InstanceIndex); FPlatformApplicationMisc::ClipboardCopy(*ShaderCode.ToString()); return FReply::Handled(); } return FReply::Unhandled(); }, MakeAttributeLambda([]() { return EVisibility::Visible; })) ];
1397       Записывает в PlatformPtr->GetPlatformData(QualityLevel).CodeScrollBox значение CodeScrollBox
```

<a id="sym-1058897"></a>

## FMaterialStats::BuildViewShaderCodeMenus::__anon15d994f91102

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1375 · function

```
FMaterialStats::BuildViewShaderCodeMenus::__anon15d994f91102()
```

Лямбда AST · строки 1375–1382

```
1374 Захват лямбды — [MaterialStats = TWeakPtr<FMaterialStats>(SharedThis(this)), PlatformID, QualityLevel]
1376 Объявляет — auto StatsPtr = MaterialStats.Pin();
1377 Если (StatsPtr.IsValid())
1379   Возвращает StatsPtr->GetShaderCodeText(PlatformID, QualityLevel, InstanceIndex)
1381 Возвращает FText::FromString(TEXT("Error reading shader code!"))
```

<a id="sym-1058898"></a>

## FMaterialStats::BuildViewShaderCodeMenus::__anon15d994f91202

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1383 · function

```
FMaterialStats::BuildViewShaderCodeMenus::__anon15d994f91202()
```

Лямбда AST · строки 1383–1393

```
1383 Захват лямбды — [MaterialStats = TWeakPtr<FMaterialStats>(SharedThis(this)), PlatformID, QualityLevel]
1384 Объявляет — auto StatsPtr = MaterialStats.Pin();
1385 Если (StatsPtr.IsValid())
1387   Объявляет — FText ShaderCode = StatsPtr->GetShaderCodeText(PlatformID, QualityLevel, InstanceIndex);
1388   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ShaderCode.ToString())
1389   Возвращает FReply::Handled()
1392 Возвращает FReply::Unhandled()
```

<a id="sym-1058899"></a>

## FMaterialStats::BuildViewShaderCodeMenus::__anon15d994f91302

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1394 · function

```
FMaterialStats::BuildViewShaderCodeMenus::__anon15d994f91302()
```

Лямбда AST · строки 1394–1394

```
1394 Захват лямбды — []
1394 Возвращает EVisibility::Visible
```

<a id="sym-1058900"></a>

## FMaterialStats::IsCodeViewWindowActive

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1403 · function

```
bool FMaterialStats::IsCodeViewWindowActive() const
```

AST · строки 1403–1419

```
1405 Перебор — for (const auto& MapEntry : ShaderPlatformStatsDB)
1407   Объявляет — TSharedPtr<FShaderPlatformSettings> PlatformPtr = MapEntry.Value;
1409   Цикл — for (int q = 0; q < EMaterialQualityLevel::Num; ++q)
1411     Если (PlatformPtr->GetCodeViewerTab((EMaterialQualityLevel::Type)q).IsValid())
1413       Возвращает true
1418 Возвращает false
```

<a id="sym-1058901"></a>

## FMaterialStats::SpawnTab_Stats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1421 · function

```
TSharedRef<SDockTab> FMaterialStats::SpawnTab_Stats(const FSpawnTabArgs & Args)
```

AST · строки 1421–1442

```
1423 Вызывает check(Args.GetTabId() == StatsTabId)
1425 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("Platform Stats", "Platform Stats")) .OnTabClosed_Lambda([&bShowStats = bShowStats](TSharedRef<SDockTab>) { bShowStats = false; }) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("MaterialStats"))) [ GetGridStatsWidget().ToSharedRef() ] ];
1436 Записывает в StatsTab значение SpawnedTab
1439 Записывает в bShowStats значение true
1441 Возвращает SpawnedTab
```

<a id="sym-1058902"></a>

## FMaterialStats::SpawnTab_Stats::__anon15d994f91402

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1427 · function

```
FMaterialStats::SpawnTab_Stats::__anon15d994f91402(TSharedRef<SDockTab>)
```

Лямбда AST · строки 1427–1427

```
1427 Захват лямбды — [&bShowStats = bShowStats]
1427 Записывает в bShowStats значение false
```

<a id="sym-1058903"></a>

## FMaterialStats::SpawnTab_OldStats

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1444 · function

```
TSharedRef<SDockTab> FMaterialStats::SpawnTab_OldStats(const FSpawnTabArgs & Args)
```

AST · строки 1444–1465

```
1446 Вызывает check(Args.GetTabId() == OldStatsTabId)
1448 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("Stats", "Stats")) .OnTabClosed_Lambda([&bShowStats = bShowOldStats](TSharedRef<SDockTab>) { bShowStats = false; }) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("MaterialStats"))) [ OldStatsWidget.ToSharedRef() ] ];
1459 Записывает в OldStatsTab значение SpawnedTab
1462 Записывает в bShowOldStats значение true
1464 Возвращает SpawnedTab
```

<a id="sym-1058904"></a>

## FMaterialStats::SpawnTab_OldStats::__anon15d994f91502

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1450 · function

```
FMaterialStats::SpawnTab_OldStats::__anon15d994f91502(TSharedRef<SDockTab>)
```

Лямбда AST · строки 1450–1450

```
1450 Захват лямбды — [&bShowStats = bShowOldStats]
1450 Записывает в bShowStats значение false
```

<a id="sym-1058905"></a>

## FMaterialStats::BuildStatsTab

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1467 · function

```
void FMaterialStats::BuildStatsTab()
```

AST · строки 1467–1476

```
1469 Объявляет — const auto ParentCategoryRef = MaterialEditor->GetWorkspaceMenuCategory();
1470 Объявляет — auto TabManager = MaterialEditor->GetTabManager();
1472 Вызывает TabManager->RegisterTabSpawner(StatsTabId, FOnSpawnTab::CreateSP(this, &FMaterialStats::SpawnTab_Stats)) .SetDisplayName(LOCTEXT("StatsTab", "Platform Stats")) .SetGroup(ParentCategoryRef) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(),"MaterialEditor.TogglePlatformStats.Tab"))
```

<a id="sym-1058906"></a>

## FMaterialStats::BuildOldStatsTab

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1478 · function

```
void FMaterialStats::BuildOldStatsTab()
```

AST · строки 1478–1487

```
1480 Объявляет — const auto ParentCategoryRef = MaterialEditor->GetWorkspaceMenuCategory();
1481 Объявляет — auto TabManager = MaterialEditor->GetTabManager();
1483 Вызывает TabManager->RegisterTabSpawner(OldStatsTabId, FOnSpawnTab::CreateSP(this, &FMaterialStats::SpawnTab_OldStats)) .SetDisplayName(LOCTEXT("OldStatsTab", "Stats")) .SetGroup(ParentCategoryRef) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MaterialEditor.ToggleMaterialStats.Tab"))
```

<a id="sym-1058907"></a>

## FMaterialStats::RegisterTabs

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1489 · function

```
void FMaterialStats::RegisterTabs()
```

AST · строки 1489–1494

```
1491 Вызывает BuildStatsTab()
1492 Вызывает BuildOldStatsTab()
1493 Вызывает BuildViewShaderCodeMenus()
```

<a id="sym-1058908"></a>

## FMaterialStats::UnregisterTabs

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1496 · function

```
void FMaterialStats::UnregisterTabs()
```

AST · строки 1496–1530

```
1498 Объявляет — auto TabManager = MaterialEditor->GetTabManager();
1500 Объявляет — const int32 InstanceIndex = 0;
1502 Перебор — for (auto MapEntry : PlatformTypeDB)
1504   Объявляет — const EPlatformCategoryType PlatformType = MapEntry.Key;
1505   Объявляет — TArray<TSharedPtr<FShaderPlatformSettings>>& ArrShaderPlatforms = MapEntry.Value;
1507   Цикл — for (int32 i = 0; i < ArrShaderPlatforms.Num(); ++i)
1509     Объявляет — TSharedPtr<FShaderPlatformSettings> PlatformPtr = ArrShaderPlatforms[i];
1511     Если (!PlatformPtr.IsValid())
1513       Переходит к следующей итерации — continue;
1516     Объявляет — const EShaderPlatform ShaderPlatformID = PlatformPtr->GetPlatformShaderType();
1518     Цикл — for (int32 q = 0; q < EMaterialQualityLevel::Num; ++q)
1520       Объявляет — const FName TabName = MakeTabName(PlatformType, ShaderPlatformID, (EMaterialQualityLevel::Type)q, InstanceIndex);
1522       Вызывает TabManager->UnregisterTabSpawner(TabName)
1527 Вызывает TabManager->UnregisterTabSpawner(StatsTabId)
1528 Вызывает TabManager->UnregisterTabSpawner(OldStatsTabId)
1529 Вызывает TabManager->UnregisterTabSpawner(HLSLCodeTabId)
```

<a id="sym-1058909"></a>

## FMaterialStats::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1532 · function

```
void FMaterialStats::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Options. Сам вызов записан как отдельная инструкция.

AST · строки 1532–1535

```
1534 Вызывает Collector.AddReferencedObject(Options)
```

<a id="sym-1058910"></a>

## FMaterialStats::ComputeGridWarnings

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1537 · function

```
void FMaterialStats::ComputeGridWarnings()
```

AST · строки 1537–1645

```
1539 Объявляет — auto GridPtr = GetGridStatsWidget();
1540 Если (!GridPtr.IsValid())
1542   Завершает вызов без значения
1546 Объявляет — const double kMinimumTimeBetweenWarningsRefreshSeconds = 0.1;
1547 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1548 Объявляет — const bool bCooledDown = (CurrentTime - LastGridMessagesUpdate) > kMinimumTimeBetweenWarningsRefreshSeconds;
1550 Если (!bCooledDown)
1552   Завершает вызов без значения
1555 Записывает в LastGridMessagesUpdate значение CurrentTime
1557 Объявляет — TArray<FString> Messages;
1558 Объявляет — TArray<bool> IsErrorMessage;
1560 Объявляет — bool bAnyQualityPresent = false;
1561 Цикл — for (int32 q = 0; q < EMaterialQualityLevel::Num; ++q)
1563   Объявляет — auto Quality = static_cast<EMaterialQualityLevel::Type>(q);
1564   Обновляет bAnyQualityPresent операцией |= с GetStatsQualityFlag(Quality)
1567 Если (!bAnyQualityPresent)
1569   Вызывает Messages.Emplace("No material quality selected. Please use the 'Settings' button and choose the desired quality level to be analyzed.")
1570   Вызывает IsErrorMessage.Add(false)
1573 Перебор — for (const auto& Entry : ShaderPlatformStatsDB)
1575   Объявляет — auto& Platform = Entry.Value;
1576   Если (Platform.IsValid())
1578     Цикл — for (int32 QualityLevel = 0; QualityLevel < EMaterialQualityLevel::Num; ++QualityLevel)
1580       Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Platform->GetPlatformData(static_cast<EMaterialQualityLevel::Type>(QualityLevel)).Instances.Num(); ++InstanceIndex)
1582         Объявляет — auto& Data = Platform->GetInstanceData(static_cast<EMaterialQualityLevel::Type>(QualityLevel), InstanceIndex);
1583         Объявляет — auto& Errors = Data.MaterialResourcesStats->GetCompileErrors();
1584         Цикл — for (int32 ErrorIndex = 0; ErrorIndex < Errors.Num(); ++ErrorIndex)
1586           Объявляет — const auto& PlatformName = Platform->GetPlatformName().ToString();
1587           Объявляет — const auto& AssetName = GetMaterialName(InstanceIndex);
1588           Объявляет — const FString QualityName = FMaterialStatsUtils::MaterialQualityToShortString((EMaterialQualityLevel::Type)QualityLevel);
1590           Объявляет — FString Message = FString::Printf(TEXT("[%s/%s:%s] %s"), *AssetName, *PlatformName, *QualityName, *Errors[ErrorIndex]);
1591           Вызывает Messages.Add(Message)
1592           Вызывает IsErrorMessage.Add(true)
1599 Объявляет — bool bAnyPlatformPresent = false;
1600 Объявляет — bool bPlatformsNeedOfflineCompiler = false;
1602 Объявляет — const auto& PlatformList = GetPlatformsDB();
1603 Перебор — for (auto Pair : PlatformList)
1605   Объявляет — auto& PlatformPtr = Pair.Value;
1607   Если (PlatformPtr->IsPresentInGrid())
1609     Записывает в bAnyPlatformPresent значение true
1611     Объявляет — auto ShaderPlatformType = PlatformPtr->GetPlatformShaderType();
1612     Объявляет — bool bNeedsOfflineCompiler = FMaterialStatsUtils::PlatformNeedsOfflineCompiler(ShaderPlatformType);
1613     Если (bNeedsOfflineCompiler)
1615       Объявляет — bool bCompilerAvailable = FMaterialStatsUtils::IsPlatformOfflineCompilerAvailable(ShaderPlatformType);
1617       Если (!bCompilerAvailable)
1619         Объявляет — auto WarningString = FString::Printf(TEXT("Platform %s needs an offline shader compiler to extract instruction count. Please check 'Editor Preferences' -> 'Content Editors' -> 'Material Editor' for additional settings."), *PlatformPtr->GetPlatformName().ToString());
1620         Вызывает Messages.Add(MoveTemp(WarningString))
1621         Вызывает IsErrorMessage.Add(false)
1627 Если (!bAnyPlatformPresent)
1629   Вызывает Messages.Emplace("No platform selected. Please use the 'Settings' button and choose desired platform to be analyzed.")
1630   Вызывает IsErrorMessage.Add(false)
1633 Если (Messages != LastGridMessages)
1635   Записывает в LastGridMessages значение Messages
1637   Вызывает GridPtr->ClearMessages()
1639   Вызывает check(Messages.Num() == IsErrorMessage.Num())
1640   Цикл — for (int32 i = 0; i < Messages.Num(); ++i)
1642     Вызывает GridPtr->AddMessage(Messages[i], IsErrorMessage[i])
```

<a id="sym-1058911"></a>

## FMaterialStats::ExtractHLSLCode

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1647 · function

```
void FMaterialStats::ExtractHLSLCode()
```

AST · строки 1647–1699

```
1649 Записывает в HLSLCode значение TEXT("")
1650 Записывает в PreviousTranslatorHLSLCode значение TEXT("")
1651 Записывает в MaterialIR значение TEXT("")
1653 Если (!HLSLTab.IsValid())
1655   Завершает вызов без значения
1658 Объявляет — FString FullSource;
1659 Если (MaterialInterface != nullptr && MaterialInterface->GetMaterialResource(GMaxRHIShaderPlatform)->GetMaterialExpressionSource(FullSource))
1661   Если (const FMaterialInsights* Insights = MaterialInterface->MaterialInsight.Get())
1663     Записывает в MaterialIR значение Insights->IRString
1665     Объявляет — TMap<FString, FString> SortedLegacy_ShaderString = Insights->Legacy_ShaderStringParameters;
1666     Вызывает SortedLegacy_ShaderString.KeySort([](const FString& A, const FString& B) { return A < B; })
1668     Объявляет — TMap<FString, FString> SortedNew_ShaderString = Insights->New_ShaderStringParameters;
1669     Вызывает SortedNew_ShaderString.KeySort([](const FString& A, const FString& B) { return A < B; })
1671     Перебор — for (const TPair<FString, FString>& Pair : SortedLegacy_ShaderString)
1673       Объявляет — const FString& Key = Pair.Key;
1674       Объявляет — const FString& Value = Pair.Value;
1675       Обновляет PreviousTranslatorHLSLCode операцией += с FString::Printf(TEXT("// %s\n"), *Key)
1676       Обновляет PreviousTranslatorHLSLCode операцией += с FString::Printf(TEXT("%s\n"), *Value)
1679     Перебор — for (const TPair<FString, FString>& Pair : SortedNew_ShaderString)
1681       Объявляет — const FString& Key = Pair.Key;
1682       Объявляет — const FString& Value = Pair.Value;
1683       Обновляет HLSLCode операцией += с FString::Printf(TEXT("// %s\n"), *Key)
1684       Обновляет HLSLCode операцией += с FString::Printf(TEXT("%s\n"), *Value)
1687     Если (MaterialInterface->IsUsingNewHLSLGenerator())
1689       Обновляет HLSLCode операцией += с TEXT("// FULL SOURCE BELOW\n")
1690       Обновляет HLSLCode операцией += с FullSource
1692     Иначе
1694       Обновляет PreviousTranslatorHLSLCode операцией += с TEXT("// FULL SOURCE BELOW\n")
1695       Обновляет PreviousTranslatorHLSLCode операцией += с FullSource
```

<a id="sym-1058912"></a>

## FMaterialStats::ExtractHLSLCode::__anon15d994f91602

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1666 · function

```
FMaterialStats::ExtractHLSLCode::__anon15d994f91602(const FString& A, const FString& B)
```

Лямбда AST · строки 1666–1666

```
1666 Захват лямбды — []
1666 Возвращает A < B
```

<a id="sym-1058913"></a>

## FMaterialStats::ExtractHLSLCode::__anon15d994f91702

Source/Editor/MaterialEditor/Private/MaterialStats.cpp, строка 1669 · function

```
FMaterialStats::ExtractHLSLCode::__anon15d994f91702(const FString& A, const FString& B)
```

Лямбда AST · строки 1669–1669

```
1669 Захват лямбды — []
1669 Возвращает A < B
```

<a id="sym-1058914"></a>

## FShaderStatsInfo::Reset

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 35 · function

```
void FShaderStatsInfo::Reset()
```

AST · строки 35–65

```
37 Вызывает ShaderInstructionCount.Empty()
38 Вызывает GenericShaderStatistics.Empty()
40 Записывает в SamplersCount.StrDescription значение TEXT("Compiling...")
41 Записывает в SamplersCount.StrDescriptionLong значение TEXT("Compiling...")
43 Записывает в InterpolatorsCount.StrDescription значение TEXT("Compiling...")
44 Записывает в InterpolatorsCount.StrDescriptionLong значение TEXT("Compiling...")
46 Записывает в TextureSampleCount.StrDescription значение TEXT("Compiling...")
47 Записывает в TextureSampleCount.StrDescriptionLong значение TEXT("Compiling...")
49 Записывает в VirtualTextureLookupCount.StrDescription значение TEXT("Compiling...")
50 Записывает в VirtualTextureLookupCount.StrDescriptionLong значение TEXT("Compiling...")
52 Записывает в VirtualTextureStackCount.StrDescription значение TEXT("Compiling...")
53 Записывает в VirtualTextureStackCount.StrDescriptionLong значение TEXT("Compiling...")
55 Записывает в ShaderCount.StrDescription значение TEXT("Compiling...")
56 Записывает в ShaderCount.StrDescriptionLong значение TEXT("Compiling...")
58 Записывает в PreShaderCount.StrDescription значение TEXT("Compiling...")
59 Записывает в PreShaderCount.StrDescriptionLong значение TEXT("Compiling...")
61 Записывает в LWCUsage.StrDescription значение TEXT("Compiling...")
62 Записывает в LWCUsage.StrDescriptionLong значение TEXT("Compiling...")
64 Вызывает StrShaderErrors.Empty()
```

<a id="sym-1058915"></a>

## FShaderStatsInfo::Empty

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 67 · function

```
void FShaderStatsInfo::Empty()
```

AST · строки 67–94

```
69 Вызывает ShaderInstructionCount.Empty()
70 Вызывает GenericShaderStatistics.Empty()
72 Вызывает SamplersCount.StrDescription.Empty()
73 Вызывает SamplersCount.StrDescriptionLong.Empty()
75 Вызывает InterpolatorsCount.StrDescription.Empty()
76 Вызывает InterpolatorsCount.StrDescriptionLong.Empty()
78 Вызывает TextureSampleCount.StrDescription.Empty()
79 Вызывает TextureSampleCount.StrDescriptionLong.Empty()
81 Вызывает VirtualTextureLookupCount.StrDescription.Empty()
82 Вызывает VirtualTextureLookupCount.StrDescriptionLong.Empty()
84 Вызывает VirtualTextureStackCount.StrDescription.Empty()
85 Вызывает VirtualTextureStackCount.StrDescriptionLong.Empty()
87 Вызывает ShaderCount.StrDescription.Empty()
88 Вызывает ShaderCount.StrDescriptionLong.Empty()
90 Вызывает PreShaderCount.StrDescription.Empty()
91 Вызывает PreShaderCount.StrDescriptionLong.Empty()
93 Вызывает StrShaderErrors.Empty()
```

<a id="sym-1058916"></a>

## FShaderStatsInfo::HasErrors

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 96 · function

```
bool FShaderStatsInfo::HasErrors()
```

AST · строки 96–99

```
98 Возвращает !StrShaderErrors.IsEmpty()
```

<a id="sym-1058917"></a>

## FShaderPlatformSettings::CheckShaders

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 203 · prototype

```
bool FShaderPlatformSettings::CheckShaders(bool bIgnoreCooldown)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058841)

Комментарий исходника

```
returns true if shaders are being recompiled, false otherwise
```

<a id="sym-1058918"></a>

## FShaderPlatformSettings::AllocateMaterialResources

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 206 · prototype

```
void FShaderPlatformSettings::AllocateMaterialResources()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058839)

Комментарий исходника

```
builds material resources needed to compile shaders
```

<a id="sym-1058919"></a>

## FShaderPlatformSettings::ClearResources

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 209 · prototype

```
void FShaderPlatformSettings::ClearResources()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058833)

Комментарий исходника

```
frees the material resources allocated by AllocateMaterialResources()
```

<a id="sym-1058920"></a>

## FShaderPlatformSettings::FShaderPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 212 · prototype

```
FShaderPlatformSettings::FShaderPlatformSettings(const EPlatformCategoryType _PlatformType,const EShaderPlatform _ShaderPlatformID,const FName _Name,const bool _bAllowPresenceInGrid,const bool _bAllowCodeView,const FString & _Description,const bool bAlwaysOn)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058832)

<a id="sym-1058921"></a>

## FShaderPlatformSettings::~FShaderPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 220 · prototype

```
FShaderPlatformSettings::~FShaderPlatformSettings()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059028)

<a id="sym-1058922"></a>

## FShaderPlatformSettings::GetPlatformName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 223 · prototype

```
FName FShaderPlatformSettings::GetPlatformName() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059029)

Комментарий исходника

```
returns the name of this platform given in the constructor
```

<a id="sym-1058923"></a>

## FShaderPlatformSettings::GetPlatformID

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 226 · prototype

```
FName FShaderPlatformSettings::GetPlatformID() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059030)

Комментарий исходника

```
retuns the id of this platform as a FName computed by FMaterialStatsUtils::ShaderPlatformTypeName()
```

<a id="sym-1058924"></a>

## FShaderPlatformSettings::GetCategoryType

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 229 · prototype

```
EPlatformCategoryType FShaderPlatformSettings::GetCategoryType() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059031)

Комментарий исходника

```
returns the type of this platform (desktop, android, ios...)
```

<a id="sym-1058925"></a>

## FShaderPlatformSettings::GetPlatformDescription

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 231 · prototype

```
FString FShaderPlatformSettings::GetPlatformDescription() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059032)

<a id="sym-1058926"></a>

## FShaderPlatformSettings::GetShaderViewerScrollBox

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 234 · prototype

```
TSharedPtr<class SScrollBox> FShaderPlatformSettings::GetShaderViewerScrollBox(const EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059033)

Комментарий исходника

```
returns the assigned scrollbox used to view shaders for a specific material quality level
```

<a id="sym-1058927"></a>

## FShaderPlatformSettings::SetCodeViewerTab

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 238 · prototype

```
void FShaderPlatformSettings::SetCodeViewerTab(const EMaterialQualityLevel::Type QualityLevel,TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059034)

Комментарий исходника

```
we need this to keep track of opened tabs
```

<a id="sym-1058928"></a>

## FShaderPlatformSettings::GetCodeViewerTab

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 241 · prototype

```
TWeakPtr<class SDockTab> FShaderPlatformSettings::GetCodeViewerTab(const EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059035)

Комментарий исходника

```
retrives the pointer to the spawned window tab that contains the shader code
```

<a id="sym-1058929"></a>

## FShaderPlatformSettings::GetShaderEntries

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 244 · prototype

```
const TArray<TSharedPtr<FMaterialShaderEntry>> * FShaderPlatformSettings::GetShaderEntries(const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059036)

Комментарий исходника

```
returns an array with the names of all the compiled shaders for this material with specified quality level, can return nullptr if no instance index is not available
```

<a id="sym-1058930"></a>

## FShaderPlatformSettings::SetExtractStatsFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 247 · prototype

```
void FShaderPlatformSettings::SetExtractStatsFlag(const EMaterialQualityLevel::Type QualityType,const bool bValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059037)

Комментарий исходника

```
when set this flag will indicate the presence of this material with a particular quality level inside the stats widget
```

<a id="sym-1058931"></a>

## FShaderPlatformSettings::IsCodeViewAllowed

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 250 · prototype

```
bool FShaderPlatformSettings::IsCodeViewAllowed() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059038)

Комментарий исходника

```
returns whether or not this material is allowed to display its shader code; set in the contructor
```

<a id="sym-1058932"></a>

## FShaderPlatformSettings::IsStatsGridPresenceAllowed

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 252 · prototype

```
bool FShaderPlatformSettings::IsStatsGridPresenceAllowed() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059039)

<a id="sym-1058933"></a>

## FShaderPlatformSettings::SetCodeViewNeeded

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 255 · prototype

```
void FShaderPlatformSettings::SetCodeViewNeeded(const EMaterialQualityLevel::Type Quality,const bool bValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059040)

Комментарий исходника

```
flag the need to extract and display the shaders generated by this material with a certain quality level
```

<a id="sym-1058934"></a>

## FShaderPlatformSettings::IsPresentInGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 258 · prototype

```
bool FShaderPlatformSettings::IsPresentInGrid() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059041)

Комментарий исходника

```
returns whether or not this material was chosen to be displayed in the stats grid widget with any material quality level
```

<a id="sym-1058935"></a>

## FShaderPlatformSettings::IsAlwaysOn

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 261 · prototype

```
bool FShaderPlatformSettings::IsAlwaysOn() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059042)

Комментарий исходника

```
returns whether or not this material is always presnet in the stats grid widget
```

<a id="sym-1058936"></a>

## FShaderPlatformSettings::FlipPresentInGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 264 · prototype

```
bool FShaderPlatformSettings::FlipPresentInGrid()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059043)

Комментарий исходника

```
used by the grid widget to enable or disable the presence of this material
```

<a id="sym-1058937"></a>

## FShaderPlatformSettings::SetPresentInGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 267 · prototype

```
void FShaderPlatformSettings::SetPresentInGrid(const bool bValue)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059044)

Комментарий исходника

```
used  to enable or disable the presence of this material in the stats grid widget
```

<a id="sym-1058938"></a>

## FShaderPlatformSettings::SetNeedShaderCompilation

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 270 · prototype

```
void FShaderPlatformSettings::SetNeedShaderCompilation(const EMaterialQualityLevel::Type QualityLevel,const bool bValue,const bool bOnlyCompileDerivedMI)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059045)

Комментарий исходника

```
flags shader compilation for a specific quality level
```

<a id="sym-1058939"></a>

## FShaderPlatformSettings::GetPlatformShaderType

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 273 · prototype

```
EShaderPlatform FShaderPlatformSettings::GetPlatformShaderType() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059046)

Комментарий исходника

```
returns the shader type used by this platform as set at construction time
```

<a id="sym-1058940"></a>

## FShaderPlatformSettings::GetPlatformData

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 276 · prototype

```
FPlatformData & FShaderPlatformSettings::GetPlatformData(const EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059047)

Комментарий исходника

```
returns a reference to the platform settings used for a specified material quality level; see the definition of FPlatformData inner structure
```

<a id="sym-1058941"></a>

## FShaderPlatformSettings::GetInstanceData

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 279 · prototype

```
FInstanceData & FShaderPlatformSettings::GetInstanceData(const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059048)

Комментарий исходника

```
returns a reference to the platform instance data used for a specified material quality level and instance index; see the definition of FInstanceData inner structure
```

<a id="sym-1058942"></a>

## FShaderPlatformSettings::GetSelectedShaderViewComboText

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 282 · prototype

```
FText FShaderPlatformSettings::GetSelectedShaderViewComboText(EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058834)

Комментарий исходника

```
returns the shader name chosen in the shader viewer combo-box
```

<a id="sym-1058943"></a>

## FShaderPlatformSettings::OnShaderViewComboSelectionChanged

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 285 · prototype

```
void FShaderPlatformSettings::OnShaderViewComboSelectionChanged(TSharedPtr<FMaterialShaderEntry> Item,EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058835)

Комментарий исходника

```
callback function called when we change the content of the shader viewer combo-box, used to select a different shader to be displayed
```

<a id="sym-1058944"></a>

## FShaderPlatformSettings::GetShaderCodeText

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 288 · prototype

```
FText FShaderPlatformSettings::GetShaderCodeText(const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058836)

Комментарий исходника

```
returns the actual shader source selected by the shaders viewer's combo-box
```

<a id="sym-1058945"></a>

## FShaderPlatformSettings::GetShaderCountText

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 291 · prototype

```
FText FShaderPlatformSettings::GetShaderCountText(const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058837)

Комментарий исходника

```
returns the number of shaders in this material w/o compiling shaders
```

<a id="sym-1058946"></a>

## FShaderPlatformSettings::GetShadersStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 294 · prototype

```
FString FShaderPlatformSettings::GetShadersStats() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058838)

Комментарий исходника

```
returns all shaders' stats concatenated together
```

<a id="sym-1058947"></a>

## FShaderPlatformSettings::SetMaterial

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 297 · prototype

```
void FShaderPlatformSettings::SetMaterial(UMaterial * InBaseMaterial,UMaterialInstance * InBaseMaterialInstance,const TArray<TObjectPtr<UMaterialInstance>> & InDerivedMaterialInstances)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058840)

Комментарий исходника

```
call this whenever the analyzed material or material instance is changed
```

<a id="sym-1058948"></a>

## FShaderPlatformSettings::Update

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 301 · prototype

```
bool FShaderPlatformSettings::Update()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058842)

Комментарий исходника

```
returns true if something changed for this the update call, false otherwise
```

<a id="sym-1058949"></a>

## FShaderPlatformSettings::CachePendingShaders

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 303 · prototype

```
bool FShaderPlatformSettings::CachePendingShaders()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058844)

<a id="sym-1058950"></a>

## FMaterialStats::AddShaderPlatform

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 385 · prototype

```
TSharedPtr<FShaderPlatformSettings> FMaterialStats::AddShaderPlatform(const EPlatformCategoryType PlatformType,const EShaderPlatform PlatformID,const FName PlatformName,const bool bAllowCodeView,const FString & Description,const bool bAlwaysOn=false)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058857)

Комментарий исходника

```
adds a specified platform in the grid widget for analysis; usually called from BuildShaderPlatformDB()
```

<a id="sym-1058951"></a>

## FMaterialStats::BuildShaderPlatformDB

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 388 · prototype

```
void FMaterialStats::BuildShaderPlatformDB(const bool bAllowIgnoringCompilationErrors)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058856)

Комментарий исходника

```
build a collection of available shader platform for which we can extract various statistics
```

<a id="sym-1058952"></a>

## FMaterialStats::SpawnTab_ShaderCode

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 391 · prototype

```
TSharedRef<class SDockTab> FMaterialStats::SpawnTab_ShaderCode(const class FSpawnTabArgs & Args,const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058890)

Комментарий исходника

```
this will spawn the window that will display the a specific set of shaders from the analyzed material
```

<a id="sym-1058953"></a>

## FMaterialStats::SpawnTab_HLSLCode

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 392 · prototype

```
TSharedRef<class SDockTab> FMaterialStats::SpawnTab_HLSLCode(const class FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058880)

<a id="sym-1058954"></a>

## FMaterialStats::BuildShaderCodeWidget

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 394 · prototype

```
TSharedRef<SWidget> FMaterialStats::BuildShaderCodeWidget(FText TextLabel,TFunction<FText (void)> && InShaderCodeCallback,TFunction<FReply (void)> && InCopyCodeCallback,TAttribute<EVisibility> InVisibilityAttribute)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058877)

<a id="sym-1058955"></a>

## FMaterialStats::MakeTabName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 397 · prototype

```
FName FMaterialStats::MakeTabName(const EPlatformCategoryType PlatformType,const EShaderPlatform ShaderPlatformType,const EMaterialQualityLevel::Type QualityLevel,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058895)

Комментарий исходника

```
utility function used to build names for the shader viewing tabs
```

<a id="sym-1058956"></a>

## FMaterialStats::BuildStatsTab

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 400 · prototype

```
void FMaterialStats::BuildStatsTab()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058905)

Комментарий исходника

```
functions responsible for construction and spawning of the window that will display the stats grid widget
```

<a id="sym-1058957"></a>

## FMaterialStats::SpawnTab_Stats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 401 · prototype

```
TSharedRef<SDockTab> FMaterialStats::SpawnTab_Stats(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058901)

<a id="sym-1058958"></a>

## FMaterialStats::BuildOldStatsTab

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 403 · prototype

```
void FMaterialStats::BuildOldStatsTab()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058906)

<a id="sym-1058959"></a>

## FMaterialStats::SpawnTab_OldStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 404 · prototype

```
TSharedRef<SDockTab> FMaterialStats::SpawnTab_OldStats(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058903)

<a id="sym-1058960"></a>

## FMaterialStats::BuildViewShaderCodeMenus

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 407 · prototype

```
void FMaterialStats::BuildViewShaderCodeMenus()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058896)

Комментарий исходника

```
adds shader view menus for the given IMaterialEditor
```

<a id="sym-1058961"></a>

## FMaterialStats::ToggleStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 410 · prototype

```
void FMaterialStats::ToggleStats()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058851)

Комментарий исходника

```
displays or hides the window that displays the stats grid widget
```

<a id="sym-1058962"></a>

## FMaterialStats::ToggleOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 411 · prototype

```
void FMaterialStats::ToggleOldStats()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058852)

<a id="sym-1058963"></a>

## FMaterialStats::SetShowStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 412 · prototype

```
void FMaterialStats::SetShowStats(const bool bValue)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058849)

<a id="sym-1058964"></a>

## FMaterialStats::SetShowOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 413 · prototype

```
void FMaterialStats::SetShowOldStats(const bool bValue)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058850)

<a id="sym-1058965"></a>

## FMaterialStats::SetShaderPlatformUseCodeView

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 416 · prototype

```
void FMaterialStats::SetShaderPlatformUseCodeView(const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type Quality,const bool bValue)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058863)

Комментарий исходника

```
wrapper function that calls SetCodeViewNeeded on the specified platform to signal the need (or not) to extract compile its shaders and extract the source code
```

<a id="sym-1058966"></a>

## FMaterialStats::IsCodeViewWindowActive

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 419 · prototype

```
bool FMaterialStats::IsCodeViewWindowActive() const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058900)

Комментарий исходника

```
checks if there are any opened windows that display shader code
```

<a id="sym-1058967"></a>

## FMaterialStats::IsShowingStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 422 · prototype

```
bool FMaterialStats::IsShowingStats() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059017)

Комментарий исходника

```
true when we are displaying any content in the stats grid widget
```

<a id="sym-1058968"></a>

## FMaterialStats::IsShowingOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 423 · prototype

```
bool FMaterialStats::IsShowingOldStats() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059018)

<a id="sym-1058969"></a>

## FMaterialStats::RefreshStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 426 · prototype

```
void FMaterialStats::RefreshStatsGrid()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058855)

Комментарий исходника

```
triggers and refresh call for the stats grid widget
```

<a id="sym-1058970"></a>

## FMaterialStats::DisplayStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 428 · prototype

```
void FMaterialStats::DisplayStatsGrid(const bool bShow)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058854)

Комментарий исходника

```
this will display/hide the stats grid widget
```

<a id="sym-1058971"></a>

## FMaterialStats::DisplayOldStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 429 · prototype

```
void FMaterialStats::DisplayOldStats(const bool bShow)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058853)

<a id="sym-1058972"></a>

## FMaterialStats::LoadSettings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 431 · prototype

```
void FMaterialStats::LoadSettings(const bool bAllowIgnoringCompilationErrors)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058847)

<a id="sym-1058973"></a>

## FMaterialStats::SaveSettings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 432 · prototype

```
void FMaterialStats::SaveSettings()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058848)

<a id="sym-1058974"></a>

## FMaterialStats::ComputeGridWarnings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 436 · prototype

```
void FMaterialStats::ComputeGridWarnings()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058910)

Комментарий исходника

```
the actual display is handled by the SMaterialEditorStatsWidget class
```

<a id="sym-1058975"></a>

## FMaterialStats::ExtractHLSLCode

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 439 · prototype

```
void FMaterialStats::ExtractHLSLCode()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058911)

Комментарий исходника

```
extracts the HLSL code for analyzed material
```

<a id="sym-1058976"></a>

## FMaterialStats::FMaterialStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 442 · function

```
FMaterialStats::FMaterialStats()
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-1058977"></a>

## FMaterialStats::~FMaterialStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 444 · prototype

```
FMaterialStats::~FMaterialStats()
```

[Разбор связанной реализации](symbols-1059.md#sym-1058845)

<a id="sym-1058978"></a>

## FMaterialStats::GetGridStatsTabName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 449 · prototype

```
FName FMaterialStats::GetGridStatsTabName()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059021)

Комментарий исходника

```
return the name of the window that displays the grid stats widget
```

<a id="sym-1058979"></a>

## FMaterialStats::GetGridOldStatsTabName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 450 · prototype

```
FName FMaterialStats::GetGridOldStatsTabName()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059022)

<a id="sym-1058980"></a>

## FMaterialStats::GetMaterialName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 453 · prototype

```
FString FMaterialStats::GetMaterialName(const int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059020)

Комментарий исходника

```
returns the material name we're analyzing
```

<a id="sym-1058981"></a>

## FMaterialStats::GetGridStatsWidget

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 456 · prototype

```
TSharedPtr<class SMaterialEditorStatsWidget> FMaterialStats::GetGridStatsWidget()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059027)

Комментарий исходника

```
returns a pointer to the material stats grid widget
```

<a id="sym-1058982"></a>

## FMaterialStats::GetPlatformsDB

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 459 · prototype

```
const TMapPlatformTypeSettings & FMaterialStats::GetPlatformsDB() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059013)

Комментарий исходника

```
functions that return references to the collection of stored platforms that analyze the current material
```

<a id="sym-1058983"></a>

## FMaterialStats::GetPlatformsTypeDB

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 460 · prototype

```
const TMapPlatformSettings & FMaterialStats::GetPlatformsTypeDB() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059014)

<a id="sym-1058984"></a>

## FMaterialStats::GetStatsGrid

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 462 · prototype

```
TSharedPtr<FMaterialStatsGrid> FMaterialStats::GetStatsGrid()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059015)

<a id="sym-1058985"></a>

## FMaterialStats::GetOldStatsListing

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 464 · prototype

```
TSharedPtr<class IMessageLogListing> FMaterialStats::GetOldStatsListing()
```

[Разбор связанной реализации](symbols-1060.md#sym-1059016)

<a id="sym-1058986"></a>

## FMaterialStats::SwitchStatsQualityFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 467 · prototype

```
bool FMaterialStats::SwitchStatsQualityFlag(const EMaterialQualityLevel::Type Quality)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058861)

Комментарий исходника

```
functions used to query or set a material quality level that is to be analyzed in the material stats grid widget
```

<a id="sym-1058987"></a>

## FMaterialStats::SetStatusQualityFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 468 · prototype

```
void FMaterialStats::SetStatusQualityFlag(const EMaterialQualityLevel::Type Quality,const bool bValue)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058860)

<a id="sym-1058988"></a>

## FMaterialStats::GetStatsQualityFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 469 · prototype

```
bool FMaterialStats::GetStatsQualityFlag(const EMaterialQualityLevel::Type Quality)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059023)

<a id="sym-1058989"></a>

## FMaterialStats::GetStatsQualityFlagAlwaysOn

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 470 · prototype

```
bool FMaterialStats::GetStatsQualityFlagAlwaysOn(const EMaterialQualityLevel::Type Quality)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059024)

<a id="sym-1058990"></a>

## FMaterialStats::SetMaterialStatsDerivedMIOption

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 472 · prototype

```
void FMaterialStats::SetMaterialStatsDerivedMIOption(const EMaterialStatsDerivedMIOption value)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058862)

<a id="sym-1058991"></a>

## FMaterialStats::GetMaterialStatsDerivedMIOption

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 473 · prototype

```
EMaterialStatsDerivedMIOption FMaterialStats::GetMaterialStatsDerivedMIOption() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059025)

<a id="sym-1058992"></a>

## FMaterialStats::GetProvideDerivedMIFlag

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 474 · prototype

```
bool FMaterialStats::GetProvideDerivedMIFlag() const
```

[Разбор связанной реализации](symbols-1060.md#sym-1059026)

<a id="sym-1058993"></a>

## FMaterialStats::SwitchShaderPlatformUseStats

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 477 · prototype

```
bool FMaterialStats::SwitchShaderPlatformUseStats(const EShaderPlatform PlatformID)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058859)

Комментарий исходника

```
switches on or off the presence of a specified shader platform inside the stats grid widget for this material
```

<a id="sym-1058994"></a>

## FMaterialStats::SetMaterialsDisplayNames

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 480 · prototype

```
void FMaterialStats::SetMaterialsDisplayNames(const TArray<FString> & Names)
```

[Разбор связанной реализации](symbols-1060.md#sym-1059019)

Комментарий исходника

```
Sets the name of the material that will be displayed in the stats grid widget
```

<a id="sym-1058995"></a>

## FMaterialStats::GetPlatformName

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 483 · prototype

```
FName FMaterialStats::GetPlatformName(const EShaderPlatform InEnumValue) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058864)

Комментарий исходника

```
returns a platform name given at its construction time
```

<a id="sym-1058996"></a>

## FMaterialStats::GetShaderPlatformID

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 486 · prototype

```
EShaderPlatform FMaterialStats::GetShaderPlatformID(const FName InName) const
```

[Разбор связанной реализации](symbols-1059.md#sym-1058865)

Комментарий исходника

```
returns the shader type used by a platform with the specified name
```

<a id="sym-1058997"></a>

## FMaterialStats::GetPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 489 · prototype

```
TSharedPtr<FShaderPlatformSettings> FMaterialStats::GetPlatformSettings(const EShaderPlatform PlatformID)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058866)

Комментарий исходника

```
utility functions that return pointers to the requested platforms
```

<a id="sym-1058998"></a>

## FMaterialStats::GetPlatformSettings

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 490 · prototype

```
TSharedPtr<FShaderPlatformSettings> FMaterialStats::GetPlatformSettings(const FName PlatformName)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058867)

<a id="sym-1058999"></a>

## FMaterialStats::GetShaderCodeText

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 493 · prototype

```
FText FMaterialStats::GetShaderCodeText(const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058868)

Комментарий исходника

```
returns the shader code computed by the specified platform with some quality level
```

<a id="sym-1059000"></a>

## FMaterialStats::GetShaderCountText

Source/Editor/MaterialEditor/Private/MaterialStats.h, строка 496 · prototype

```
FText FMaterialStats::GetShaderCountText(const EShaderPlatform PlatformID,const EMaterialQualityLevel::Type QualityType,const int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1059.md#sym-1058869)

Комментарий исходника

```
returns the number of shaders in the material with the specified platform with some quality level.  Does this without compiling shaders.
```

