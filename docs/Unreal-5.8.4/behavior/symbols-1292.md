# Записи 1291001–1292000

[По модулям](README.md) · [Предыдущий том](symbols-1291.md) · [Следующий том](symbols-1293.md)

<a id="sym-1291001"></a>

## UEdGraphNode::ShowPaletteIconOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 813 · function

```
bool UEdGraphNode::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 813–813

```
813 Возвращает false
```

<a id="sym-1291002"></a>

## UEdGraphNode::AutowireNewNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 820 · function

```
void UEdGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 820–820

```
820 Пустое тело функции.
```

<a id="sym-1291003"></a>

## UEdGraphNode::PostPlacedNewNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 824 · function

```
void UEdGraphNode::PostPlacedNewNode()
```

AST · строки 824–824

```
824 Пустое тело функции.
```

<a id="sym-1291004"></a>

## UEdGraphNode::PinDefaultValueChanged

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 827 · function

```
void UEdGraphNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 827–827

```
827 Пустое тело функции.
```

<a id="sym-1291005"></a>

## UEdGraphNode::PinConnectionListChanged

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 830 · function

```
void UEdGraphNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 830–830

```
830 Пустое тело функции.
```

<a id="sym-1291006"></a>

## UEdGraphNode::PinTypeChanged

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 833 · function

```
void UEdGraphNode::PinTypeChanged(UEdGraphPin * Pin)
```

AST · строки 833–833

```
833 Пустое тело функции.
```

<a id="sym-1291007"></a>

## UEdGraphNode::NodeConnectionListChanged

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 841 · function

```
void UEdGraphNode::NodeConnectionListChanged()
```

AST · строки 841–841

```
841 Пустое тело функции.
```

<a id="sym-1291008"></a>

## UEdGraphNode::GetSchema

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 844 · prototype

```
const UEdGraphSchema * UEdGraphNode::GetSchema() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326009)

Комментарий исходника

```
Shorthand way to access the schema of the graph that owns this node
```

<a id="sym-1291009"></a>

## UEdGraphNode::CanDuplicateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 847 · prototype

```
bool UEdGraphNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326034)

Комментарий исходника

```
Whether or not this node can be safely duplicated (via copy/paste, etc...) in the graph
```

<a id="sym-1291010"></a>

## UEdGraphNode::CanUserDeleteNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 850 · prototype

```
bool UEdGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326035)

Комментарий исходника

```
Whether or not this node can be deleted by user action
```

<a id="sym-1291011"></a>

## UEdGraphNode::CanUserEditPinAdvancedViewFlag

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 853 · function

```
bool UEdGraphNode::CanUserEditPinAdvancedViewFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 853–853

```
853 Возвращает false
```

<a id="sym-1291012"></a>

## UEdGraphNode::GetDescriptiveCompiledName

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 856 · prototype

```
FString UEdGraphNode::GetDescriptiveCompiledName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326018)

Комментарий исходника

```
Tries to come up with a descriptive name for the compiled output
```

<a id="sym-1291013"></a>

## UEdGraphNode::ResizeNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 860 · function

```
void UEdGraphNode::ResizeNode(const FVector2D & NewSize)
```

Границы Ctags · строки 860–860

```
860 Пустое тело функции.
```

<a id="sym-1291014"></a>

## UEdGraphNode::ResizeNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 861 · prototype

```
void UEdGraphNode::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326019)

<a id="sym-1291015"></a>

## UEdGraphNode::HasExternalDependencies

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 867 · function

```
bool UEdGraphNode::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 867–867

```
867 Возвращает false
```

<a id="sym-1291016"></a>

## UEdGraphNode::IsDeprecated

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 870 · prototype

```
bool UEdGraphNode::IsDeprecated() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326020)

Комментарий исходника

```
Returns true if this node is deprecated
```

<a id="sym-1291017"></a>

## UEdGraphNode::HasDeprecatedReference

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 873 · function

```
bool UEdGraphNode::HasDeprecatedReference() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 873–873

```
873 Возвращает false
```

<a id="sym-1291018"></a>

## UEdGraphNode::GetDeprecationResponse

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 876 · prototype

```
FEdGraphNodeDeprecationResponse UEdGraphNode::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326021)

Комментарий исходника

```
Returns the response to use when reporting a deprecation
```

<a id="sym-1291019"></a>

## UEdGraphNode::GetJumpTargetForDoubleClick

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 880 · prototype

```
UObject * UEdGraphNode::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326039)

Комментарий исходника

```
Returns the object that should be focused when double-clicking on this node
(the object can be an actor, which selects it in the world, or a node/graph/pin)
```

<a id="sym-1291020"></a>

## UEdGraphNode::CanJumpToDefinition

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 883 · prototype

```
bool UEdGraphNode::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326040)

Комментарий исходника

```
Returns true if it is possible to jump to the definition of this node (e.g., if it's a variable get or a function call)
```

<a id="sym-1291021"></a>

## UEdGraphNode::JumpToDefinition

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 886 · prototype

```
void UEdGraphNode::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326041)

Комментарий исходника

```
Jump to the definition of this node (should only be called if CanJumpToDefinition() return true)
```

<a id="sym-1291022"></a>

## UEdGraphNode::CreateNewGuid

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 889 · prototype

```
void UEdGraphNode::CreateNewGuid()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326030)

Комментарий исходника

```
Create a new unique Guid for this node
```

<a id="sym-1291023"></a>

## UEdGraphNode::CreateDeterministicGuid

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 892 · prototype

```
void UEdGraphNode::CreateDeterministicGuid()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326031)

Комментарий исходника

```
Create a new unique Guid for this node deterministically, provided the node's pathname is deterministic
```

<a id="sym-1291024"></a>

## UEdGraphNode::GetNodeContextMenuActions

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 896 · function

```
void UEdGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 896–896

```
896 Пустое тело функции.
```

<a id="sym-1291025"></a>

## UEdGraphNode::IncludeParentNodeContextMenu

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 899 · function

```
bool UEdGraphNode::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 899–899

```
899 Возвращает false
```

<a id="sym-1291026"></a>

## UEdGraphNode::ValidateNodeDuringCompilation

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 902 · function

```
void UEdGraphNode::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 902–902

```
902 Пустое тело функции.
```

<a id="sym-1291027"></a>

## UEdGraphNode::FindDiffs

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 905 · prototype

```
void UEdGraphNode::FindDiffs(class UEdGraphNode * OtherNode,FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326032)

Комментарий исходника

```
Gives the node the option to customize how diffs are discovered within it.
```

<a id="sym-1291028"></a>

## UEdGraphNode::GetMenuEntries

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 908 · function

```
void UEdGraphNode::GetMenuEntries(struct FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 908–908

```
908 Пустое тело функции.
```

<a id="sym-1291029"></a>

## UEdGraphNode::MakeNameValidator

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 911 · function

```
TSharedPtr<class INameValidatorInterface> UEdGraphNode::MakeNameValidator() const
```

AST · строки 911–911

```
911 Возвращает NULL
```

<a id="sym-1291030"></a>

## UEdGraphNode::OnRenameNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 914 · function

```
void UEdGraphNode::OnRenameNode(const FString & NewName)
```

AST · строки 914–914

```
914 Пустое тело функции.
```

<a id="sym-1291031"></a>

## UEdGraphNode::OnUpdateCommentText

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 917 · prototype

```
void UEdGraphNode::OnUpdateCommentText(const FString & NewComment)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326049)

Комментарий исходника

```
called to replace this nodes comment text
```

<a id="sym-1291032"></a>

## UEdGraphNode::SupportsCommentBubble

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 920 · function

```
bool UEdGraphNode::SupportsCommentBubble() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 920–920

```
920 Возвращает true
```

<a id="sym-1291033"></a>

## UEdGraphNode::OnCommentBubbleToggled

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 923 · function

```
void UEdGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

AST · строки 923–923

```
923 Пустое тело функции.
```

<a id="sym-1291034"></a>

## UEdGraphNode::OnPinRemoved

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 926 · function

```
void UEdGraphNode::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

AST · строки 926–926

```
926 Пустое тело функции.
```

<a id="sym-1291035"></a>

## UEdGraphNode::ShouldDrawNodeAsControlPointOnly

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 934 · prototype

```
bool UEdGraphNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326044)

Комментарий исходника

```
Returns whether to draw this node as a control point only (knot/reroute node). Note that this means that the node should only have on input and output pin.
@param OutInputPinIndex The index in the pins array associated with the control point input pin.
@param OutOutputPinIndex The index in the pins array associated with the control point output pin.
@return Whether or not to draw this node as a control point.
```

<a id="sym-1291036"></a>

## UEdGraphNode::AddSearchMetaDataInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 941 · prototype

```
void UEdGraphNode::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326047)

Комментарий исходника

```
Add's node data to the search metadata, override to collect more data that may be desirable to search for

@param OutTaggedMetaData		Built array of tagged meta data for the node
```

<a id="sym-1291037"></a>

## UEdGraphNode::AddPinSearchMetaDataInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 949 · prototype

```
void UEdGraphNode::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326048)

Комментарий исходника

```
Adds node pin data to the search metadata, override to collect more data that may be desirable to search for

@param Pin					The pin for which to gather search meta data
@param OutTaggedMetaData		Built array of tagged meta data for the given pin
```

<a id="sym-1291038"></a>

## UEdGraphNode::GetPinMetaData

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 952 · function

```
FString UEdGraphNode::GetPinMetaData(FName InPinName,FName InKey)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–952

```
952 Возвращает FString()
```

<a id="sym-1291039"></a>

## UEdGraphNode::IsCompilerRelevant

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 955 · function

```
bool UEdGraphNode::IsCompilerRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 955–955

```
955 Возвращает true
```

<a id="sym-1291040"></a>

## UEdGraphNode::GetPassThroughPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 958 · function

```
UEdGraphPin * UEdGraphNode::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 958–958

```
958 Возвращает nullptr
```

<a id="sym-1291041"></a>

## UEdGraphNode::ShouldMergeChildGraphs

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 961 · function

```
bool UEdGraphNode::ShouldMergeChildGraphs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 961–961

```
961 Возвращает true
```

<a id="sym-1291042"></a>

## UEdGraphNode::CreateVisualWidget

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 964 · function

```
TSharedPtr<SGraphNode> UEdGraphNode::CreateVisualWidget()
```

AST · строки 964–964

```
964 Возвращает TSharedPtr<SGraphNode>()
```

<a id="sym-1291043"></a>

## UEdGraphNode::CreateNodeImage

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 967 · function

```
TSharedPtr<SWidget> UEdGraphNode::CreateNodeImage() const
```

AST · строки 967–967

```
967 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1291044"></a>

## UEdGraphNode::AddNodeUpgradeNote

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 970 · prototype

```
void UEdGraphNode::AddNodeUpgradeNote(FText InUpgradeNote)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326051)

Комментарий исходника

```
Adds an upgrade note to this node
```

<a id="sym-1291045"></a>

## UEdGraphNode::ShouldMakeCommentBubbleVisible

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 973 · prototype

```
bool UEdGraphNode::ShouldMakeCommentBubbleVisible() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326052)

Комментарий исходника

```
If the comment bubble needs to be made visible immediately
```

<a id="sym-1291046"></a>

## UEdGraphNode::SetMakeCommentBubbleVisible

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 976 · prototype

```
void UEdGraphNode::SetMakeCommentBubbleVisible(bool MakeVisible)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326053)

Комментарий исходника

```
Sets a flag if the comment bubble needs to be made visible immediately
```

<a id="sym-1291047"></a>

## UEdGraphNode::ForEachNodeDirectlyConnected

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 979 · prototype

```
void UEdGraphNode::ForEachNodeDirectlyConnected(TFunctionRef<void (UEdGraphNode *)> Func)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326054)

Комментарий исходника

```
Execute a provided function once for each node that is directly connected to this node, will not include the node itself
```

<a id="sym-1291048"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedIf

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 986 · prototype

```
void UEdGraphNode::ForEachNodeDirectlyConnectedIf(TFunctionRef<bool (const UEdGraphPin * Pin)> Filter,TFunctionRef<void (UEdGraphNode *)> Func)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326055)

Комментарий исходника

```
Often we are only interested in a subset of our connections (e.g. only output pins, or only output pins except our exec pin)
This function provides the ability to execute a provided function once for each node that is directly connected to this node, 
but first filters out which of this node's pins to consider:
```

<a id="sym-1291049"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedToInputs

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 992 · prototype

```
void UEdGraphNode::ForEachNodeDirectlyConnectedToInputs(TFunctionRef<void (UEdGraphNode *)> Func)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326056)

Комментарий исходника

```
Execute a provided function once for each node that is directly connected to this node's input pins, will not include the node itself
Implementation provides an example usage of ForEachNodeDirectlyConnectedIf.
```

<a id="sym-1291050"></a>

## UEdGraphNode::ForEachNodeDirectlyConnectedToOutputs

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 998 · prototype

```
void UEdGraphNode::ForEachNodeDirectlyConnectedToOutputs(TFunctionRef<void (UEdGraphNode *)> Func)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326058)

Комментарий исходника

```
Execute a provided function once for each node that is directly connected to this node's output pins, will not include the node itself
Implementation provides an example usage of ForEachNodeDirectlyConnectedIf.
```

<a id="sym-1291051"></a>

## UEdGraphNode::IsSnappedToAny

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 1001 · prototype

```
bool UEdGraphNode::IsSnappedToAny(const TSet<TObjectPtr<UObject>> & NodeSet) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326060)

Комментарий исходника

```
snapping
```

<a id="sym-1291052"></a>

## UEdGraphNode::GetRootSnappedParent

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 1002 · prototype

```
UEdGraphNode * UEdGraphNode::GetRootSnappedParent(const TSet<TObjectPtr<UObject>> & NodeSet) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326061)

<a id="sym-1291053"></a>

## UEdGraphNode::GatherForLocalization

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 1008 · prototype

```
void UEdGraphNode::GatherForLocalization(FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325984)

<a id="sym-1291054"></a>

## UEdGraphNode::DiffProperties

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 1021 · prototype

```
void UEdGraphNode::DiffProperties(UClass * StructA,UClass * StructB,UObject * DataA,UObject * DataB,FDiffResults & Results,FDiffSingleResult & Diff) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325990)

Комментарий исходника

```
Finds the difference in properties of node instance, for subobjects

@param StructA The struct of the class we are looking at LHS
@param StructB The struct of the class we are looking at RHS
@param DataA The raw data for the UObject we are comparing LHS
@param DataB The raw data for the UObject we are comparing RHS
@param Results The Results where differences are stored
@param Diff The single result with default parameters setup
```

<a id="sym-1291055"></a>

## UEdGraphNode::DiffProperties

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 1033 · prototype

```
void UEdGraphNode::DiffProperties(UStruct * StructA,UStruct * StructB,uint8 * DataA,uint8 * DataB,FDiffResults & Results,FDiffSingleResult & Diff) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325991)

Комментарий исходника

```
Finds the difference in properties of node instance, for arbitrary UStructs

@param StructA The struct we are looking at LHS
@param StructB The struct we are looking at RHS
@param DataA The raw data we are comparing LHS
@param DataB The raw data we are comparing RHS
@param Results The Results where differences are stored
@param Diff The single result with default parameters setup
```

<a id="sym-1291056"></a>

## UEdGraphNode::GetPropertyNameAndValueForDiff

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 1036 · prototype

```
FString UEdGraphNode::GetPropertyNameAndValueForDiff(const FProperty * Prop,const uint8 * PropertyAddr) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325989)

Комментарий исходника

```
Returns a human-friendly description of the property in the form "PropertyName: Value"
```

<a id="sym-1291057"></a>

## FSetAsIntermediateNode::FSetAsIntermediateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode.h, строка 1048 · function

```
FSetAsIntermediateNode::FSetAsIntermediateNode(UEdGraphNode * GraphNode)
```

Выполняет присваивание GraphNode->bIsIntermediateNode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1048–1051

```
1050 Записывает в GraphNode->bIsIntermediateNode значение true
```

<a id="sym-1291058"></a>

## UEdGraphNode_Documentation::AllocateDefaultPins

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 32 · function

```
void UEdGraphNode_Documentation::AllocateDefaultPins()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1291059"></a>

## UEdGraphNode_Documentation::ShouldOverridePinNames

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 33 · function

```
bool UEdGraphNode_Documentation::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1291060"></a>

## UEdGraphNode_Documentation::GetNodeTitleColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 34 · function

```
FLinearColor UEdGraphNode_Documentation::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами  0.2f, 1.f, 0.2f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FLinearColor( 0.2f, 1.f, 0.2f )
```

<a id="sym-1291061"></a>

## UEdGraphNode_Documentation::GetTooltipText

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 35 · prototype

```
FText UEdGraphNode_Documentation::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326067)

<a id="sym-1291062"></a>

## UEdGraphNode_Documentation::GetNodeTitle

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 36 · prototype

```
FText UEdGraphNode_Documentation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326068)

<a id="sym-1291063"></a>

## UEdGraphNode_Documentation::GetPinNameOverride

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 37 · prototype

```
FText UEdGraphNode_Documentation::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326070)

<a id="sym-1291064"></a>

## UEdGraphNode_Documentation::ResizeNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 38 · prototype

```
void UEdGraphNode_Documentation::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326071)

<a id="sym-1291065"></a>

## UEdGraphNode_Documentation::PostPlacedNewNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 39 · prototype

```
void UEdGraphNode_Documentation::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326066)

<a id="sym-1291066"></a>

## UEdGraphNode_Documentation::OnRenameNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 40 · prototype

```
void UEdGraphNode_Documentation::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326073)

<a id="sym-1291067"></a>

## UEdGraphNode_Documentation::MakeNameValidator

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 41 · prototype

```
TSharedPtr<class INameValidatorInterface> UEdGraphNode_Documentation::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326074)

<a id="sym-1291068"></a>

## UEdGraphNode_Documentation::GetDocumentationLink

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 42 · function

```
FString UEdGraphNode_Documentation::GetDocumentationLink() const
```

AST · строки 42–42

```
42 Возвращает Link
```

<a id="sym-1291069"></a>

## UEdGraphNode_Documentation::GetDocumentationExcerptName

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 43 · function

```
FString UEdGraphNode_Documentation::GetDocumentationExcerptName() const
```

AST · строки 43–43

```
43 Возвращает Excerpt
```

<a id="sym-1291070"></a>

## UEdGraphNode_Documentation::GetIconAndTint

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 44 · prototype

```
FSlateIcon UEdGraphNode_Documentation::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326069)

<a id="sym-1291071"></a>

## UEdGraphNode_Documentation::SetBounds

Source/Runtime/Engine/Classes/EdGraph/EdGraphNode_Documentation.h, строка 48 · prototype

```
void UEdGraphNode_Documentation::SetBounds(const class FSlateRect & Rect)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326072)

Комментарий исходника

```
Set the Bounds for the comment node
```

<a id="sym-1291072"></a>

## FSimpleMemberReference::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 28 · prototype

```
FSimpleMemberReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291073"></a>

## FSimpleMemberReference::FSimpleMemberReference

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 45 · function

```
FSimpleMemberReference::FSimpleMemberReference()
```

AST · строки 45–45

```
45 Инициализирует — : MemberParent(nullptr)
45 Пустое тело функции.
```

<a id="sym-1291074"></a>

## FSimpleMemberReference::Reset

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 47 · function

```
void FSimpleMemberReference::Reset()
```

AST с фрагментами · строки 47–50

```
49 Фрагмент с неоднозначным синтаксисом — operator=(FSimpleMemberReference())
49 Операция — ;
```

<a id="sym-1291075"></a>

## FSimpleMemberReference::operator ==

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 52 · function

```
bool FSimpleMemberReference::operator ==(const FSimpleMemberReference & Other) const
```

AST · строки 52–57

```
54 Возвращает (MemberParent == Other.MemberParent) && (MemberName == Other.MemberName) && (MemberGuid == Other.MemberGuid)
```

<a id="sym-1291076"></a>

## FSimpleMemberReference::GetMemberParentClass

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 60 · function

```
UClass * FSimpleMemberReference::GetMemberParentClass() const
```

AST · строки 60–63

```
62 Возвращает Cast<UClass>(MemberParent)
```

<a id="sym-1291077"></a>

## operator <<

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 66 · function

```
FArchive & operator <<(FArchive & Ar,FSimpleMemberReference & Data)
```

Границы Ctags · строки 66–72

```
68 Операция — Ar << Data.MemberParent
69 Операция — Ar << Data.MemberName
70 Операция — Ar << Data.MemberGuid
71 Возвращает Ar
```

<a id="sym-1291078"></a>

## FEdGraphPinType::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 78 · prototype

```
FEdGraphPinType::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291079"></a>

## FEdGraphPinType::IsContainer

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 129 · function

```
bool FEdGraphPinType::IsContainer() const
```

AST · строки 129–129

```
129 Возвращает (ContainerType != EPinContainerType::None)
```

<a id="sym-1291080"></a>

## FEdGraphPinType::IsArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 130 · function

```
bool FEdGraphPinType::IsArray() const
```

AST · строки 130–130

```
130 Возвращает (ContainerType == EPinContainerType::Array)
```

<a id="sym-1291081"></a>

## FEdGraphPinType::IsSet

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 131 · function

```
bool FEdGraphPinType::IsSet() const
```

AST · строки 131–131

```
131 Возвращает (ContainerType == EPinContainerType::Set)
```

<a id="sym-1291082"></a>

## FEdGraphPinType::IsMap

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 132 · function

```
bool FEdGraphPinType::IsMap() const
```

AST · строки 132–132

```
132 Возвращает (ContainerType == EPinContainerType::Map)
```

<a id="sym-1291083"></a>

## FEdGraphPinType::FEdGraphPinType

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 135 · function

```
FEdGraphPinType::FEdGraphPinType()
```

AST · строки 135–145

```
136 Инициализирует — : PinSubCategoryObject(nullptr) , ContainerType(EPinContainerType::None) , bIsArray_DEPRECATED(false) , bIsReference(false) , bIsConst(false) , bIsWeakPointer(false) , bIsUObjectWrapper(false) , bSerializeAsSinglePrecisionFloat(false)
144 Пустое тело функции.
```

<a id="sym-1291084"></a>

## FEdGraphPinType::FEdGraphPinType

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 147 · function

```
FEdGraphPinType::FEdGraphPinType(FName InPinCategory,FName InPinSubCategory,UObject * InPinSubCategoryObject,EPinContainerType InPinContainerType,bool bInIsReference,const FEdGraphTerminalType & InValueTerminalType)
```

AST · строки 147–160

```
148 Инициализирует — : PinCategory(InPinCategory) , PinSubCategory(InPinSubCategory) , PinSubCategoryObject(InPinSubCategoryObject) , PinValueType(InValueTerminalType) , ContainerType(InPinContainerType) , bIsArray_DEPRECATED(false) , bIsReference(bInIsReference) , bIsConst(false) , bIsWeakPointer(false) , bIsUObjectWrapper(false) , bSerializeAsSinglePrecisionFloat(false)
159 Пустое тело функции.
```

<a id="sym-1291085"></a>

## FEdGraphPinType::operator ==

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 162 · function

```
bool FEdGraphPinType::operator ==(const FEdGraphPinType & Other) const
```

AST · строки 162–173

```
164 Возвращает (PinCategory == Other.PinCategory) && (PinSubCategory == Other.PinSubCategory) && (PinSubCategoryObject == Other.PinSubCategoryObject) && (PinValueType == Other.PinValueType) && (ContainerType == Other.ContainerType) && (bIsReference == Other.bIsReference) && (bIsWeakPointer == Other.bIsWeakPointer) && (PinSubCategoryMemberReference == Other.PinSubCategoryMemberReference) && (bIsConst == Other.bIsConst)
```

<a id="sym-1291086"></a>

## FEdGraphPinType::operator !=

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 174 · function

```
bool FEdGraphPinType::operator !=(const FEdGraphPinType & Other) const
```

AST · строки 174–177

```
176 Возвращает !(*this == Other)
```

<a id="sym-1291087"></a>

## FEdGraphPinType::ResetToDefaults

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 179 · function

```
void FEdGraphPinType::ResetToDefaults()
```

AST · строки 179–192

```
181 Записывает в PinCategory значение NAME_None
182 Записывает в PinSubCategory значение NAME_None
183 Записывает в PinSubCategoryObject значение nullptr
184 Записывает в PinValueType значение FEdGraphTerminalType()
185 Вызывает PinSubCategoryMemberReference.Reset()
186 Записывает в ContainerType значение EPinContainerType::None
187 Записывает в bIsReference значение false
188 Записывает в bIsWeakPointer значение false
189 Записывает в bIsUObjectWrapper значение false
190 Записывает в bSerializeAsSinglePrecisionFloat значение false
191 Записывает в bIsConst значение false
```

<a id="sym-1291088"></a>

## FEdGraphPinType::Serialize

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 194 · prototype

```
bool FEdGraphPinType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326087)

<a id="sym-1291089"></a>

## FEdGraphPinType::PostSerialize

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 195 · prototype

```
void FEdGraphPinType::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326086)

<a id="sym-1291090"></a>

## FEdGraphPinType::DeclareCustomVersions

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 197 · prototype

```
void FEdGraphPinType::DeclareCustomVersions(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326088)

<a id="sym-1291091"></a>

## FEdGraphPinType::GetPinTypeForTerminalType

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 200 · prototype

```
FEdGraphPinType FEdGraphPinType::GetPinTypeForTerminalType(const FEdGraphTerminalType & TerminalType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326089)

<a id="sym-1291092"></a>

## FEdGraphPinType::GetTerminalTypeForContainer

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 201 · prototype

```
FEdGraphPinType FEdGraphPinType::GetTerminalTypeForContainer(const FEdGraphPinType & ContainerType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326090)

<a id="sym-1291093"></a>

## FEdGraphPinType::ToPinContainerType

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 203 · function

```
EPinContainerType FEdGraphPinType::ToPinContainerType(const bool bInIsArray,const bool bInIsSet,const bool bInIsMap)
```

AST · строки 203–223

```
205 Объявляет — EPinContainerType ContainerType = EPinContainerType::None;
207 Если (bInIsArray)
209   Вызывает check(!bInIsSet && !bInIsMap)
210   Записывает в ContainerType значение EPinContainerType::Array
212 Иначе
212   Если (bInIsSet)
214     Вызывает check(!bInIsMap)
215     Записывает в ContainerType значение EPinContainerType::Set
217   Иначе
217     Если (bInIsMap)
219       Записывает в ContainerType значение EPinContainerType::Map
222 Возвращает ContainerType
```

<a id="sym-1291094"></a>

## FEdGraphPinReference::FEdGraphPinReference

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 251 · function

```
GENERATED_USTRUCT_BODY () FEdGraphPinReference::FEdGraphPinReference()
```

AST · строки 251–251

```
251 Инициализирует — : OwningNode(nullptr)
251 Пустое тело функции.
```

<a id="sym-1291095"></a>

## FEdGraphPinReference::FEdGraphPinReference

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 252 · function

```
FEdGraphPinReference::FEdGraphPinReference(UEdGraphPin * InPin)
```

AST · строки 252–252

```
252 Инициализирует — : OwningNode(nullptr)
252 Вызывает SetPin(InPin)
```

<a id="sym-1291096"></a>

## FEdGraphPinReference::FEdGraphPinReference

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 253 · function

```
FEdGraphPinReference::FEdGraphPinReference(const UEdGraphPin * InPin)
```

AST · строки 253–253

```
253 Инициализирует — : OwningNode(nullptr)
253 Вызывает SetPin(InPin)
```

<a id="sym-1291097"></a>

## FEdGraphPinReference::SetPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 256 · prototype

```
void FEdGraphPinReference::SetPin(const UEdGraphPin * NewPin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326091)

Комментарий исходника

```
Sets the pin referred to by this struct
```

<a id="sym-1291098"></a>

## FEdGraphPinReference::Get

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 259 · prototype

```
UEdGraphPin * FEdGraphPinReference::Get() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326092)

Комментарий исходника

```
Gets the pin referred to by this struct
```

<a id="sym-1291099"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 261 · function

```
uint32 GetTypeHash(const FEdGraphPinReference & EdGraphPinReference)
```

Возвращает результат GetTypeHash с аргументами EdGraphPinReference.PinId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает GetTypeHash(EdGraphPinReference.PinId)
```

<a id="sym-1291100"></a>

## FEdGraphPinReference::operator ==

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 266 · function

```
bool FEdGraphPinReference::operator ==(const FEdGraphPinReference & Other) const
```

AST · строки 266–269

```
268 Возвращает PinId == Other.PinId && OwningNode == Other.OwningNode
```

<a id="sym-1291101"></a>

## UEdGraphPin::ShouldSavePinIfOrphaned

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 349 · function

```
bool UEdGraphPin::ShouldSavePinIfOrphaned() const
```

AST · строки 349–349

```
349 Возвращает bSavePinIfOrphaned
```

<a id="sym-1291102"></a>

## UEdGraphPin::SetSavePinIfOrphaned

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 350 · prototype

```
void UEdGraphPin::SetSavePinIfOrphaned(bool bShouldSave)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326165)

<a id="sym-1291103"></a>

## UEdGraphPin::CreatePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 417 · prototype

```
UEdGraphPin * UEdGraphPin::CreatePin(UEdGraphNode * InOwningNode)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326102)

Комментарий исходника

```
Creates a new pin. Should be called from the OwningNode so it can be immediately added to the Pins array.
```

<a id="sym-1291104"></a>

## UEdGraphPin::MakeLinkTo

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 420 · prototype

```
void UEdGraphPin::MakeLinkTo(UEdGraphPin * ToPin,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326103)

Комментарий исходника

```
Create a link. Note, this does not check that schema allows it, and will not break any existing connections
```

<a id="sym-1291105"></a>

## UEdGraphPin::SetSnappedChild

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 423 · prototype

```
void UEdGraphPin::SetSnappedChild(UEdGraphPin * SnappedChild)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326104)

<a id="sym-1291106"></a>

## UEdGraphPin::ClearSnappedChild

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 424 · prototype

```
void UEdGraphPin::ClearSnappedChild()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326105)

<a id="sym-1291107"></a>

## UEdGraphPin::IsSnapped

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 425 · prototype

```
bool UEdGraphPin::IsSnapped() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326106)

<a id="sym-1291108"></a>

## UEdGraphPin::IsSnappedParentOf

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 426 · prototype

```
bool UEdGraphPin::IsSnappedParentOf(const UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326107)

<a id="sym-1291109"></a>

## UEdGraphPin::GetSnapDescription

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 427 · prototype

```
FSnappedEdGraphPin UEdGraphPin::GetSnapDescription() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326108)

<a id="sym-1291110"></a>

## UEdGraphPin::GetSnappedChildNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 428 · prototype

```
UEdGraphNode * UEdGraphPin::GetSnappedChildNode() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326109)

<a id="sym-1291111"></a>

## UEdGraphPin::GetSnappedChildPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 429 · prototype

```
UEdGraphPin * UEdGraphPin::GetSnappedChildPin() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326110)

<a id="sym-1291112"></a>

## UEdGraphPin::GetSnappedParentPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 430 · prototype

```
UEdGraphPin * UEdGraphPin::GetSnappedParentPin() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326111)

<a id="sym-1291113"></a>

## UEdGraphPin::BreakLinkTo

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 434 · prototype

```
void UEdGraphPin::BreakLinkTo(UEdGraphPin * ToPin,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326112)

Комментарий исходника

```
Break a link to the specified pin (if present)
```

<a id="sym-1291114"></a>

## UEdGraphPin::BreakAllPinLinks

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 437 · prototype

```
void UEdGraphPin::BreakAllPinLinks(bool bNotifyNodes=false,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326113)

Комментарий исходника

```
Break all links from this pin
```

<a id="sym-1291115"></a>

## UEdGraphPin::TransferPersistentDataFromOldPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 447 · prototype

```
void UEdGraphPin::TransferPersistentDataFromOldPin(UEdGraphPin & DestPin,T & SourcePin,const ETransferPersistentDataMode TransferMode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 814](symbols-1327.md#sym-1326115) · [строка 821](symbols-1327.md#sym-1326116)

<a id="sym-1291116"></a>

## UEdGraphPin::MovePersistentDataFromOldPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 455 · prototype

```
void UEdGraphPin::MovePersistentDataFromOldPin(UEdGraphPin & SourcePin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326115)

Комментарий исходника

```
Moves the persistent data (across a node refresh) from the SourcePin.

@param	SourcePin	Source pin.
```

<a id="sym-1291117"></a>

## UEdGraphPin::CopyPersistentDataFromOldPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 462 · prototype

```
void UEdGraphPin::CopyPersistentDataFromOldPin(const UEdGraphPin & SourcePin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326116)

Комментарий исходника

```
Copies the persistent data (across a node refresh) from the SourcePin.

@param	SourcePin	Source pin.
```

<a id="sym-1291118"></a>

## UEdGraphPin::AssignByRefPassThroughConnection

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 465 · prototype

```
void UEdGraphPin::AssignByRefPassThroughConnection(UEdGraphPin * InTargetPin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326117)

Комментарий исходника

```
Connects the two pins as by-ref pass-through, allowing the input to auto-forward to the output pin
```

<a id="sym-1291119"></a>

## UEdGraphPin::GetOwningNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 468 · function

```
class:UEdGraphNode * UEdGraphPin::GetOwningNode() const
```

AST · строки 468–468

```
468 Вызывает check(OwningNode)
468 Возвращает OwningNode
```

<a id="sym-1291120"></a>

## UEdGraphPin::GetOwningNodeUnchecked

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 469 · function

```
class:UEdGraphNode * UEdGraphPin::GetOwningNodeUnchecked() const
```

AST · строки 469–469

```
469 Возвращает OwningNode
```

<a id="sym-1291121"></a>

## UEdGraphPin::GetSchema

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 472 · prototype

```
const class UEdGraphSchema * UEdGraphPin::GetSchema() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326118)

Комментарий исходника

```
Shorthand way to access the schema of the graph that owns the node that owns this pin
```

<a id="sym-1291122"></a>

## UEdGraphPin::HasAnyConnections

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 475 · prototype

```
bool UEdGraphPin::HasAnyConnections() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326119)

Комментарий исходника

```
Returns true if there are entries in the pin's LinkedTo array, or if it has SubPins, one of their SubPins arrays:
```

<a id="sym-1291123"></a>

## UEdGraphPin::GetComplementaryDirection

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 478 · function

```
EEdGraphPinDirection UEdGraphPin::GetComplementaryDirection(EEdGraphPinDirection InDirection)
```

AST · строки 478–481

```
480 Возвращает (InDirection == EGPD_Input) ? EGPD_Output : EGPD_Input
```

<a id="sym-1291124"></a>

## UEdGraphPin::SafeSetHidden

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 484 · function

```
void UEdGraphPin::SafeSetHidden(bool bIsHidden)
```

AST · строки 484–492

```
486 Ветка препроцессора — #if WITH_EDITORONLY_DATA
487   Если (SubPins.Num() == 0)
489     Записывает в bHidden значение bIsHidden
```

<a id="sym-1291125"></a>

## UEdGraphPin::GetDefaultAsString

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 498 · prototype

```
FString UEdGraphPin::GetDefaultAsString() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326120)

Комментарий исходника

```
Returns an internal string representation of the string/object/text default value, that is compatible with AutogeneratedDefaultValue and ImportText
@note Do not directly compare this value with another to test for a default value. Instead use DoesDefaultValueMatch or DoesDefaultValueMatchAutogenerated on the schema.
```

<a id="sym-1291126"></a>

## UEdGraphPin::IsDefaultAsStringEmpty

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 503 · prototype

```
bool UEdGraphPin::IsDefaultAsStringEmpty() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326121)

Комментарий исходника

```
Returns true if GetDefaultAsString will return an empty string.
```

<a id="sym-1291127"></a>

## UEdGraphPin::GetDefaultAsText

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 506 · prototype

```
FText UEdGraphPin::GetDefaultAsText() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326122)

Комментарий исходника

```
Returns a human readable FText representation of the string/object/text default value
```

<a id="sym-1291128"></a>

## UEdGraphPin::DoesDefaultValueMatchAutogenerated

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 509 · prototype

```
bool UEdGraphPin::DoesDefaultValueMatchAutogenerated() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326123)

Комментарий исходника

```
Returns true if the current default value matches the autogenerated default value
```

<a id="sym-1291129"></a>

## UEdGraphPin::GetDisplayName

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 513 · prototype

```
FText UEdGraphPin::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326124)

Комментарий исходника

```
Returns how the name of the pin should be displayed in the UI
```

<a id="sym-1291130"></a>

## UEdGraphPin::GetLinkInfoString

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 523 · prototype

```
const FString UEdGraphPin::GetLinkInfoString(const FString & InFunctionName,const FString & InInfoData,const UEdGraphPin * InToPin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326125)

Комментарий исходника

```
Generate a string detailing the link this pin has to another pin.

@Param	InFunctionName	String with function name requesting the info
@Param	InInfoData		String detailing the info (EG. Is Not linked to)
@Param	InToPin			The relevant pin
```

<a id="sym-1291131"></a>

## UEdGraphPin::ResetDefaultValue

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 526 · function

```
void UEdGraphPin::ResetDefaultValue()
```

AST · строки 526–531

```
528 Вызывает DefaultValue.Empty()
529 Записывает в DefaultObject значение nullptr
530 Записывает в DefaultTextValue значение FText::GetEmpty()
```

<a id="sym-1291132"></a>

## UEdGraphPin::ResetToDefaults

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 534 · function

```
void UEdGraphPin::ResetToDefaults()
```

AST · строки 534–559

```
536 Вызывает check(LinkedTo.Num() == 0)
538 Вызывает PinType.ResetToDefaults()
540 Записывает в PinName значение NAME_None
541 Записывает в SourceIndex значение INDEX_NONE
542 Ветка препроцессора — #if WITH_EDITORONLY_DATA
543   Записывает в PinFriendlyName значение FText::GetEmpty()
544   Вызывает DeprecationMessage.Reset()
546 Вызывает AutogeneratedDefaultValue.Reset()
547 Вызывает ResetDefaultValue()
549 Ветка препроцессора — #if WITH_EDITORONLY_DATA
550   Записывает в bHidden значение false
551   Записывает в bNotConnectable значение false
552   Записывает в bDefaultValueIsReadOnly значение false
553   Записывает в bDefaultValueIsIgnored значение false
554   Записывает в bDeprecated значение false
555   Записывает в bOrphanedPin значение false
556   Записывает в bSavePinIfOrphaned значение true
557   Записывает в bAllowFriendlyName значение true
```

<a id="sym-1291133"></a>

## UEdGraphPin::AddStructReferencedObjects

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 562 · prototype

```
void UEdGraphPin::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326126)

Комментарий исходника

```
Provides a reference collector with all object references this pin has. Should only be called by the owning node.
```

<a id="sym-1291134"></a>

## UEdGraphPin::SerializeAsOwningNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 565 · prototype

```
void UEdGraphPin::SerializeAsOwningNode(FArchive & Ar,TArray<UEdGraphPin * > & ArrayRef)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326127)

Комментарий исходника

```
Serializes an array of pins as the owner. Only the OwningNode should call this function.
```

<a id="sym-1291135"></a>

## UEdGraphPin::DeclarePinCustomVersions

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 567 · prototype

```
void UEdGraphPin::DeclarePinCustomVersions(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326149)

<a id="sym-1291136"></a>

## UEdGraphPin::Modify

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 571 · prototype

```
bool UEdGraphPin::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326128)

Комментарий исходника

```
Marks the owning node as modified.
```

<a id="sym-1291137"></a>

## UEdGraphPin::SetOwningNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 574 · prototype

```
void UEdGraphPin::SetOwningNode(UEdGraphNode * NewOwningNode)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326129)

Комментарий исходника

```
Changes the owning node. This will remove the pin from the old owning node's pin list and add itself to the new node's pin list.
```

<a id="sym-1291138"></a>

## UEdGraphPin::MarkAsGarbage

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 577 · prototype

```
void UEdGraphPin::MarkAsGarbage()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326138)

Комментарий исходника

```
Marks the pin as 'trashed'. *Does not* remove the pin from the Owning Node's Pins list
```

<a id="sym-1291139"></a>

## UEdGraphPin::WasTrashed

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 580 · function

```
bool UEdGraphPin::WasTrashed() const
```

AST · строки 580–580

```
580 Возвращает bWasTrashed
```

<a id="sym-1291140"></a>

## UEdGraphPin::CreatePinFromDeprecatedPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 583 · prototype

```
UEdGraphPin * UEdGraphPin::CreatePinFromDeprecatedPin(class UEdGraphPin_Deprecated * DeprecatedPin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326131)

Комментарий исходника

```
Transition support for UEdGraphPins
```

<a id="sym-1291141"></a>

## UEdGraphPin::FindPinCreatedFromDeprecatedPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 584 · prototype

```
UEdGraphPin * UEdGraphPin::FindPinCreatedFromDeprecatedPin(class UEdGraphPin_Deprecated * DeprecatedPin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326132)

<a id="sym-1291142"></a>

## UEdGraphPin::ExportTextItem

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 587 · prototype

```
bool UEdGraphPin::ExportTextItem(FString & ValueStr,int32 PortFlags) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326134)

Комментарий исходника

```
ExportText/ImportText
```

<a id="sym-1291143"></a>

## UEdGraphPin::ImportTextItem

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 588 · prototype

```
bool UEdGraphPin::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,class UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326136)

<a id="sym-1291144"></a>

## UEdGraphPin::GetName

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 590 · function

```
const FString UEdGraphPin::GetName() const
```

Возвращает результат PinName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–590

```
590 Возвращает PinName.ToString()
```

<a id="sym-1291145"></a>

## UEdGraphPin::GetFName

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 591 · function

```
const FName UEdGraphPin::GetFName() const
```

AST · строки 591–591

```
591 Возвращает PinName
```

<a id="sym-1291146"></a>

## UEdGraphPin::GetOuter

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 592 · function

```
UEdGraphNode * UEdGraphPin::GetOuter() const
```

Возвращает результат GetOwningNodeUnchecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает GetOwningNodeUnchecked()
```

<a id="sym-1291147"></a>

## UEdGraphPin::IsPendingKill

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 593 · function

```
bool UEdGraphPin::IsPendingKill() const
```

AST · строки 593–593

```
593 Возвращает bWasTrashed
```

<a id="sym-1291148"></a>

## UEdGraphPin::GetPrimaryTerminalType

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 594 · prototype

```
FEdGraphTerminalType UEdGraphPin::GetPrimaryTerminalType() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326137)

<a id="sym-1291149"></a>

## UEdGraphPin::ShutdownVerification

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 597 · prototype

```
void UEdGraphPin::ShutdownVerification()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326139)

Комментарий исходника

```
Verification that all pins have been destroyed after shutting down
```

<a id="sym-1291150"></a>

## UEdGraphPin::Purge

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 599 · prototype

```
void UEdGraphPin::Purge()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326140)

<a id="sym-1291151"></a>

## UEdGraphPin::~UEdGraphPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 602 · prototype

```
UEdGraphPin::~UEdGraphPin()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326142)

Комментарий исходника

```
Destructor
```

<a id="sym-1291152"></a>

## UEdGraphPin::ResolveAllPinReferences

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 605 · prototype

```
void UEdGraphPin::ResolveAllPinReferences()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326144)

Комментарий исходника

```
This needs to be called if you want to use pin data within PostEditUndo
```

<a id="sym-1291153"></a>

## UEdGraphPin::AreOrphanPinsEnabled

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 607 · prototype

```
bool UEdGraphPin::AreOrphanPinsEnabled()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326163)

<a id="sym-1291154"></a>

## UEdGraphPin::SanitizePinsPostUndoRedo

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 609 · prototype

```
void UEdGraphPin::SanitizePinsPostUndoRedo()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326164)

<a id="sym-1291155"></a>

## UEdGraphPin::UEdGraphPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 612 · prototype

```
UEdGraphPin::UEdGraphPin(UEdGraphNode * InOwningNode,const FGuid & PinGuid)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326141)

Комментарий исходника

```
Private Constructor. Create pins using CreatePin since all pin instances are managed by TSharedPtr.
```

<a id="sym-1291156"></a>

## UEdGraphPin::InitFromDeprecatedPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 615 · prototype

```
void UEdGraphPin::InitFromDeprecatedPin(class UEdGraphPin_Deprecated * DeprecatedPin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326146)

Комментарий исходника

```
Backward compatibility code to populate this pin with data from the supplied deprecated UEdGraphPin.
```

<a id="sym-1291157"></a>

## UEdGraphPin::DestroyImpl

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 618 · prototype

```
void UEdGraphPin::DestroyImpl(bool bClearLinks)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326147)

Комментарий исходника

```
Helper function for common destruction logic
```

<a id="sym-1291158"></a>

## UEdGraphPin::Serialize

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 620 · prototype

```
bool UEdGraphPin::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326148)

<a id="sym-1291159"></a>

## UEdGraphPin::ConvertConnectedGhostNodesToRealNodes

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 623 · prototype

```
void UEdGraphPin::ConvertConnectedGhostNodesToRealNodes(UEdGraphNode * InNode,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326150)

Комментарий исходника

```
Helper functions
```

<a id="sym-1291160"></a>

## UEdGraphPin::ResolveReferencesToPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 624 · prototype

```
void UEdGraphPin::ResolveReferencesToPin(UEdGraphPin * Pin,bool bStrictValidation=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326151)

<a id="sym-1291161"></a>

## UEdGraphPin::SerializePinArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 625 · prototype

```
void UEdGraphPin::SerializePinArray(FArchive & Ar,TArray<UEdGraphPin * > & ArrayRef,UEdGraphPin * RequestingPin,EPinResolveType ResolveType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326153)

<a id="sym-1291162"></a>

## UEdGraphPin::SerializePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 626 · prototype

```
bool UEdGraphPin::SerializePin(FArchive & Ar,UEdGraphPin * & PinRef,int32 ArrayIdx,UEdGraphPin * RequestingPin,EPinResolveType ResolveType,TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326154)

<a id="sym-1291163"></a>

## UEdGraphPin::ExportText_PinReference

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 627 · prototype

```
FString UEdGraphPin::ExportText_PinReference(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326158)

<a id="sym-1291164"></a>

## UEdGraphPin::ExportText_PinArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 628 · prototype

```
FString UEdGraphPin::ExportText_PinArray(const TArray<UEdGraphPin * > & PinArray)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326159)

<a id="sym-1291165"></a>

## UEdGraphPin::ImportText_PinArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 629 · prototype

```
bool UEdGraphPin::ImportText_PinArray(const TCHAR * & Buffer,TArray<UEdGraphPin * > & ArrayRef,UEdGraphPin * RequestingPin,EPinResolveType ResolveType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326162)

<a id="sym-1291166"></a>

## UEdGraphPin_Deprecated::IsSafeForRootSet

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 728 · function

```
bool UEdGraphPin_Deprecated::IsSafeForRootSet() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 728–728

```
728 Возвращает false
```

<a id="sym-1291167"></a>

## UEdGraphPin_Deprecated::FixupDefaultValue

Source/Runtime/Engine/Classes/EdGraph/EdGraphPin.h, строка 732 · prototype

```
void UEdGraphPin_Deprecated::FixupDefaultValue()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326167)

Комментарий исходника

```
Legacy fix up for a bug in older EdGraphPins
```

<a id="sym-1291168"></a>

## FEdGraphSchemaActionDefiningObject::FEdGraphSchemaActionDefiningObject

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 63 · function

```
FEdGraphSchemaActionDefiningObject::FEdGraphSchemaActionDefiningObject(UObject * InObject,void * AdditionalPointer=nullptr,FName AdditionalName=NAME_None)
```

AST · строки 63–69

```
64 Инициализирует — : DefiningObject(InObject) , DefiningPointer(AdditionalPointer) , DefiningName(AdditionalName) , bIsEditable((InObject != nullptr) ? !InObject->IsNative() : false)
68 Пустое тело функции.
```

<a id="sym-1291169"></a>

## operator ==

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 71 · function

```
bool operator ==(const FEdGraphSchemaActionDefiningObject & A,const FEdGraphSchemaActionDefiningObject & B)
```

AST · строки 71–74

```
73 Возвращает (A.DefiningObject == B.DefiningObject) && (A.DefiningPointer == B.DefiningPointer) && (A.DefiningName == B.DefiningName) && (A.bIsEditable == B.bIsEditable)
```

<a id="sym-1291170"></a>

## operator !=

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 76 · function

```
bool operator !=(const FEdGraphSchemaActionDefiningObject & A,const FEdGraphSchemaActionDefiningObject & B)
```

AST · строки 76–79

```
78 Возвращает !(A == B)
```

<a id="sym-1291171"></a>

## FEdGraphSchemaActionDefiningObject::IsPotentiallyEditable

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 81 · function

```
bool FEdGraphSchemaActionDefiningObject::IsPotentiallyEditable() const
```

AST · строки 81–84

```
83 Возвращает bIsEditable
```

<a id="sym-1291172"></a>

## FEdGraphSchemaAction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 96 · function

```
FEdGraphSchemaAction::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 96–99

```
99 Объявляет — static FName Type("FEdGraphSchemaAction");
99 Возвращает Type
```

<a id="sym-1291173"></a>

## FEdGraphSchemaAction::GetTypeId

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 100 · function

```
FName FEdGraphSchemaAction::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает StaticGetTypeId()
```

<a id="sym-1291174"></a>

## FEdGraphSchemaAction::FEdGraphSchemaAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 159 · function

```
FEdGraphSchemaAction::FEdGraphSchemaAction()
```

AST · строки 159–162

```
160 Инициализирует — : Grouping(0) , SectionID(0)
162 Пустое тело функции.
```

<a id="sym-1291175"></a>

## FEdGraphSchemaAction::~FEdGraphSchemaAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 164 · prototype

```
FEdGraphSchemaAction::~FEdGraphSchemaAction()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1291176"></a>

## FEdGraphSchemaAction::FEdGraphSchemaAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 166 · function

```
FEdGraphSchemaAction::FEdGraphSchemaAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords=FText (),int32 InSectionID=0)
```

AST · строки 166–171

```
167 Инициализирует — : Grouping(InGrouping) , SectionID(InSectionID)
170 Вызывает UpdateSearchData(MoveTemp(InMenuDesc), MoveTemp(InToolTip), MoveTemp(InNodeCategory), MoveTemp(InKeywords))
```

<a id="sym-1291177"></a>

## FEdGraphSchemaAction::IsParentable

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 174 · function

```
bool FEdGraphSchemaAction::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–174

```
174 Возвращает false
```

<a id="sym-1291178"></a>

## FEdGraphSchemaAction::PerformAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 178 · function

```
UEdGraphNode * FEdGraphSchemaAction::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2D Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 178–181

```
180 Возвращает nullptr
```

<a id="sym-1291179"></a>

## FEdGraphSchemaAction::PerformAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 182 · function

```
UEdGraphNode * FEdGraphSchemaAction::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

AST с фрагментами · строки 182–187

```
184 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PerformAction(ParentGraph, FromPin, FVector2D(Location), bSelectNewNode);
186 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291180"></a>

## FEdGraphSchemaAction::PerformAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 191 · function

```
UEdGraphNode * FEdGraphSchemaAction::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2D Location,bool bSelectNewNode=true)
```

AST · строки 191–204

```
193 Объявляет — UEdGraphNode* NewNode = nullptr;
194 Если (FromPins.Num() > 0)
196   Записывает в NewNode значение PerformAction(ParentGraph, FromPins[0], UE::Slate::CastToVector2f(Location), bSelectNewNode)
198 Иначе
200   Записывает в NewNode значение PerformAction(ParentGraph, nullptr, UE::Slate::CastToVector2f(Location), bSelectNewNode)
203 Возвращает NewNode
```

<a id="sym-1291181"></a>

## FEdGraphSchemaAction::PerformAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 205 · function

```
UEdGraphNode * FEdGraphSchemaAction::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

AST с фрагментами · строки 205–210

```
207 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return PerformAction(ParentGraph, FromPins, FVector2D(Location), bSelectNewNode);
209 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291182"></a>

## FEdGraphSchemaAction::OnDoubleClick

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 213 · prototype

```
FReply FEdGraphSchemaAction::OnDoubleClick(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326169)

Комментарий исходника

```
Performs a double click on the action
```

<a id="sym-1291183"></a>

## FEdGraphSchemaAction::CosmeticUpdateCategory

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 217 · prototype

```
void FEdGraphSchemaAction::CosmeticUpdateCategory(FText NewCategory)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326170)

Комментарий исходника

```
Updates the category of the *action* and refreshes the search text; does not change the persistent backing item
(e.g., it will not actually move a user added variable or function to a new category)
```

<a id="sym-1291184"></a>

## FEdGraphSchemaAction::CosmeticUpdateRootCategory

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 221 · prototype

```
void FEdGraphSchemaAction::CosmeticUpdateRootCategory(FText NewRootCategory)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326171)

Комментарий исходника

```
Updates the root category of the action, making any existing categories a subcategory e.g. NewRootCategory|OldRootCategory
```

<a id="sym-1291185"></a>

## FEdGraphSchemaAction::UpdateSearchData

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 224 · prototype

```
void FEdGraphSchemaAction::UpdateSearchData(FText NewMenuDescription,FText NewToolTipDescription,FText NewCategory,FText NewKeywords)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326175)

<a id="sym-1291186"></a>

## FEdGraphSchemaAction::GetSectionID

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 226 · function

```
int32 FEdGraphSchemaAction::GetSectionID() const
```

AST · строки 226–229

```
228 Возвращает SectionID
```

<a id="sym-1291187"></a>

## FEdGraphSchemaAction::GetGrouping

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 231 · function

```
int32 FEdGraphSchemaAction::GetGrouping() const
```

AST · строки 231–234

```
233 Возвращает Grouping
```

<a id="sym-1291188"></a>

## FEdGraphSchemaAction::GetMenuDescription

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 236 · function

```
const FText & FEdGraphSchemaAction::GetMenuDescription() const
```

Границы Ctags · строки 236–239

```
238 Возвращает MenuDescription
```

<a id="sym-1291189"></a>

## FEdGraphSchemaAction::GetTooltipDescription

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 241 · function

```
const FText & FEdGraphSchemaAction::GetTooltipDescription() const
```

Границы Ctags · строки 241–244

```
243 Возвращает TooltipDescription
```

<a id="sym-1291190"></a>

## FEdGraphSchemaAction::GetCategory

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 246 · function

```
const FText & FEdGraphSchemaAction::GetCategory() const
```

Границы Ctags · строки 246–249

```
248 Возвращает Category
```

<a id="sym-1291191"></a>

## FEdGraphSchemaAction::GetKeywords

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 251 · function

```
const FText & FEdGraphSchemaAction::GetKeywords() const
```

Границы Ctags · строки 251–254

```
253 Возвращает Keywords
```

<a id="sym-1291192"></a>

## FEdGraphSchemaAction::GetMenuDescriptionArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 256 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetMenuDescriptionArray() const
```

Границы Ctags · строки 256–259

```
258 Возвращает MenuDescriptionArray
```

<a id="sym-1291193"></a>

## FEdGraphSchemaAction::GetSearchTitleArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 262 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetSearchTitleArray() const
```

Границы Ctags · строки 262–265

```
264 Возвращает FullSearchTitlesArray
```

<a id="sym-1291194"></a>

## FEdGraphSchemaAction::GetSearchKeywordsArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 268 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetSearchKeywordsArray() const
```

Границы Ctags · строки 268–271

```
270 Возвращает FullSearchKeywordsArray
```

<a id="sym-1291195"></a>

## FEdGraphSchemaAction::GetSearchCategoryArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 274 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetSearchCategoryArray() const
```

Границы Ctags · строки 274–277

```
276 Возвращает FullSearchCategoryArray
```

<a id="sym-1291196"></a>

## FEdGraphSchemaAction::GetLocalizedMenuDescriptionArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 279 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetLocalizedMenuDescriptionArray() const
```

Границы Ctags · строки 279–282

```
281 Возвращает LocalizedMenuDescriptionArray
```

<a id="sym-1291197"></a>

## FEdGraphSchemaAction::GetLocalizedSearchTitleArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 285 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetLocalizedSearchTitleArray() const
```

Границы Ctags · строки 285–288

```
287 Возвращает LocalizedFullSearchTitlesArray
```

<a id="sym-1291198"></a>

## FEdGraphSchemaAction::GetLocalizedSearchKeywordsArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 291 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetLocalizedSearchKeywordsArray() const
```

Границы Ctags · строки 291–294

```
293 Возвращает LocalizedFullSearchKeywordsArray
```

<a id="sym-1291199"></a>

## FEdGraphSchemaAction::GetLocalizedSearchCategoryArray

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 297 · function

```
const TArray<FString> & FEdGraphSchemaAction::GetLocalizedSearchCategoryArray() const
```

Границы Ctags · строки 297–300

```
299 Возвращает LocalizedFullSearchCategoryArray
```

<a id="sym-1291200"></a>

## FEdGraphSchemaAction::GetFullSearchText

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 302 · function

```
const FString & FEdGraphSchemaAction::GetFullSearchText() const
```

Границы Ctags · строки 302–305

```
304 Возвращает SearchText
```

<a id="sym-1291201"></a>

## FEdGraphSchemaAction::AddReferencedObjects

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 308 · function

```
void FEdGraphSchemaAction::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-1291202"></a>

## FEdGraphSchemaAction::MovePersistentItemToCategory

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 311 · function

```
void FEdGraphSchemaAction::MovePersistentItemToCategory(const FText & NewCategoryName)
```

AST · строки 311–311

```
311 Пустое тело функции.
```

<a id="sym-1291203"></a>

## FEdGraphSchemaAction::GetReorderIndexInContainer

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 314 · function

```
int32 FEdGraphSchemaAction::GetReorderIndexInContainer() const
```

AST · строки 314–314

```
314 Возвращает INDEX_NONE
```

<a id="sym-1291204"></a>

## FEdGraphSchemaAction::ReorderToBeforeAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 317 · function

```
bool FEdGraphSchemaAction::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 317–317

```
317 Возвращает false
```

<a id="sym-1291205"></a>

## FEdGraphSchemaAction::GetPersistentItemDefiningObject

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 321 · function

```
FEdGraphSchemaActionDefiningObject FEdGraphSchemaAction::GetPersistentItemDefiningObject() const
```

Возвращает результат FEdGraphSchemaActionDefiningObject с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает FEdGraphSchemaActionDefiningObject(nullptr)
```

<a id="sym-1291206"></a>

## FEdGraphSchemaAction::IsA

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 324 · function

```
bool FEdGraphSchemaAction::IsA(const FName & InType) const
```

AST · строки 324–327

```
326 Возвращает InType == GetTypeId()
```

<a id="sym-1291207"></a>

## FEdGraphSchemaAction::IsAVariable

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 330 · function

```
bool FEdGraphSchemaAction::IsAVariable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–330

```
330 Возвращает false
```

<a id="sym-1291208"></a>

## FEdGraphSchemaAction::CanBeRenamed

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 333 · function

```
bool FEdGraphSchemaAction::CanBeRenamed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–333

```
333 Возвращает true
```

<a id="sym-1291209"></a>

## FEdGraphSchemaAction::CanBeDeleted

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 336 · function

```
bool FEdGraphSchemaAction::CanBeDeleted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 336–336

```
336 Возвращает false
```

<a id="sym-1291210"></a>

## FEdGraphSchemaAction::GetPaletteIcon

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 339 · function

```
FSlateBrush const * FEdGraphSchemaAction::GetPaletteIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 339–339

```
339 Возвращает nullptr
```

<a id="sym-1291211"></a>

## FEdGraphSchemaAction::GetPaletteToolTip

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 342 · function

```
FText FEdGraphSchemaAction::GetPaletteToolTip() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает FText()
```

<a id="sym-1291212"></a>

## FEdGraphSchemaAction::GetCategoryChain

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 346 · prototype

```
const TArray<FString> & FEdGraphSchemaAction::GetCategoryChain() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326172)

Комментарий исходника

```
returns the full list of categories, after any pipe (|) separators have been parsed
```

<a id="sym-1291213"></a>

## FEdGraphSchemaAction::UpdateSearchText

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 349 · prototype

```
void FEdGraphSchemaAction::UpdateSearchText()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326173)

<a id="sym-1291214"></a>

## FEdGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 356 · function

```
FEdGraphSchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 356–359

```
359 Объявляет — static FName Type("FEdGraphSchemaAction_NewNode");
359 Возвращает Type
```

<a id="sym-1291215"></a>

## FEdGraphSchemaAction_NewNode::GetTypeId

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 360 · function

```
FName FEdGraphSchemaAction_NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает StaticGetTypeId()
```

<a id="sym-1291216"></a>

## FEdGraphSchemaAction_NewNode::FEdGraphSchemaAction_NewNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 367 · function

```
FEdGraphSchemaAction_NewNode::FEdGraphSchemaAction_NewNode()
```

AST · строки 367–370

```
368 Инициализирует — : FEdGraphSchemaAction() , NodeTemplate(nullptr)
370 Пустое тело функции.
```

<a id="sym-1291217"></a>

## FEdGraphSchemaAction_NewNode::FEdGraphSchemaAction_NewNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 372 · function

```
FEdGraphSchemaAction_NewNode::FEdGraphSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 372–375

```
373 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , NodeTemplate(nullptr)
375 Пустое тело функции.
```

<a id="sym-1291218"></a>

## FEdGraphSchemaAction_NewNode::PerformAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 378 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326205)

Комментарий исходника

```
FEdGraphSchemaAction interface
```

<a id="sym-1291219"></a>

## FEdGraphSchemaAction_NewNode::PerformAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 379 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326206)

<a id="sym-1291220"></a>

## FEdGraphSchemaAction_NewNode::AddReferencedObjects

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 380 · prototype

```
void FEdGraphSchemaAction_NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326207)

<a id="sym-1291221"></a>

## FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 384 · function

```
NodeType * FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate(class UEdGraph * ParentGraph,NodeType * InTemplateNode,const UE::Slate::FDeprecateVector2DParameter & Location,bool bSelectNewNode=true)
```

AST · строки 384–390

```
386 Объявляет — FEdGraphSchemaAction_NewNode Action;
387 Записывает в Action.NodeTemplate значение InTemplateNode
389 Возвращает Cast<NodeType>(Action.PerformAction(ParentGraph, nullptr, Location, bSelectNewNode))
```

<a id="sym-1291222"></a>

## FEdGraphSchemaAction_NewNode::CreateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 392 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_NewNode::CreateNode(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & Location,class UEdGraphNode * InNodeTemplate)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326204)

<a id="sym-1291223"></a>

## FEdGraphSchemaAction_Dummy::StaticGetTypeId

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 398 · function

```
FName FEdGraphSchemaAction_Dummy::StaticGetTypeId()
```

AST · строки 398–398

```
398 Объявляет — static FName Type("FEdGraphSchemaAction_Dummy");
398 Возвращает Type
```

<a id="sym-1291224"></a>

## FEdGraphSchemaAction_Dummy::GetTypeId

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 399 · function

```
FName FEdGraphSchemaAction_Dummy::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает StaticGetTypeId()
```

<a id="sym-1291225"></a>

## FEdGraphSchemaAction_Dummy::FEdGraphSchemaAction_Dummy

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 401 · function

```
FEdGraphSchemaAction_Dummy::FEdGraphSchemaAction_Dummy()
```

AST · строки 401–403

```
402 Инициализирует — : FEdGraphSchemaAction()
403 Пустое тело функции.
```

<a id="sym-1291226"></a>

## FEdGraphSchemaAction_Dummy::FEdGraphSchemaAction_Dummy

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 405 · function

```
FEdGraphSchemaAction_Dummy::FEdGraphSchemaAction_Dummy(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords=FText (),int32 InSectionID=0)
```

AST · строки 405–407

```
406 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, InKeywords, InSectionID)
407 Пустое тело функции.
```

<a id="sym-1291227"></a>

## FEdGraphSchemaAction_Dummy::CanBeRenamed

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 409 · function

```
bool FEdGraphSchemaAction_Dummy::CanBeRenamed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 409–412

```
411 Возвращает false
```

<a id="sym-1291228"></a>

## FPinConnectionResponse::FPinConnectionResponse

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 424 · function

```
FPinConnectionResponse::FPinConnectionResponse()
```

AST · строки 424–429

```
425 Инициализирует — : Message(FText::GetEmpty()) , Response(CONNECT_RESPONSE_MAKE) , bIsFatal(false)
428 Пустое тело функции.
```

<a id="sym-1291229"></a>

## FPinConnectionResponse::FPinConnectionResponse

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 431 · function

```
FPinConnectionResponse::FPinConnectionResponse(const ECanCreateConnectionResponse InResponse,FString InMessage)
```

AST · строки 431–436

```
432 Инициализирует — : Message(FText::FromString(MoveTemp(InMessage))) , Response(InResponse) , bIsFatal(false)
435 Пустое тело функции.
```

<a id="sym-1291230"></a>

## FPinConnectionResponse::FPinConnectionResponse

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 438 · function

```
FPinConnectionResponse::FPinConnectionResponse(const ECanCreateConnectionResponse InResponse,const ANSICHAR * InMessage)
```

AST · строки 438–443

```
439 Инициализирует — : Message(FText::FromString(InMessage)) , Response(InResponse) , bIsFatal(false)
442 Пустое тело функции.
```

<a id="sym-1291231"></a>

## FPinConnectionResponse::FPinConnectionResponse

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 445 · function

```
FPinConnectionResponse::FPinConnectionResponse(const ECanCreateConnectionResponse InResponse,const WIDECHAR * InMessage)
```

AST · строки 445–450

```
446 Инициализирует — : Message(FText::FromString(InMessage)) , Response(InResponse) , bIsFatal(false)
449 Пустое тело функции.
```

<a id="sym-1291232"></a>

## FPinConnectionResponse::FPinConnectionResponse

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 452 · function

```
FPinConnectionResponse::FPinConnectionResponse(const ECanCreateConnectionResponse InResponse,FText InMessage)
```

AST · строки 452–457

```
453 Инициализирует — : Message(MoveTemp(InMessage)) , Response(InResponse) , bIsFatal(false)
456 Пустое тело функции.
```

<a id="sym-1291233"></a>

## operator ==

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 459 · function

```
bool operator ==(const FPinConnectionResponse & A,const FPinConnectionResponse & B)
```

AST · строки 459–462

```
461 Возвращает (A.Message.ToString() == B.Message.ToString()) && (A.Response == B.Response) && (A.bIsFatal == B.bIsFatal)
```

<a id="sym-1291234"></a>

## FPinConnectionResponse::CanSafeConnect

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 465 · function

```
bool FPinConnectionResponse::CanSafeConnect() const
```

AST · строки 465–468

```
467 Возвращает (Response == CONNECT_RESPONSE_MAKE || Response == CONNECT_RESPONSE_MAKE_WITH_PROMOTION)
```

<a id="sym-1291235"></a>

## FPinConnectionResponse::IsFatal

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 470 · function

```
bool FPinConnectionResponse::IsFatal() const
```

AST · строки 470–473

```
472 Возвращает (Response == CONNECT_RESPONSE_DISALLOW) && bIsFatal
```

<a id="sym-1291236"></a>

## FPinConnectionResponse::SetFatal

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 475 · function

```
void FPinConnectionResponse::SetFatal()
```

AST · строки 475–479

```
477 Записывает в Response значение CONNECT_RESPONSE_DISALLOW
478 Записывает в bIsFatal значение true
```

<a id="sym-1291237"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 496 · prototype

```
FGraphActionListBuilderBase::ActionGroup::ActionGroup(TSharedPtr<FEdGraphSchemaAction> InAction,FString RootCategory=FString ())
```

[Разбор связанной реализации](symbols-1327.md#sym-1326184)

Комментарий исходника

```
Constructor accepting a single action
```

<a id="sym-1291238"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 499 · prototype

```
FGraphActionListBuilderBase::ActionGroup::ActionGroup(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,FString RootCategory=FString ())
```

[Разбор связанной реализации](symbols-1327.md#sym-1326185)

Комментарий исходника

```
Constructor accepting multiple actions
```

<a id="sym-1291239"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 502 · prototype

```
FGraphActionListBuilderBase::ActionGroup::ActionGroup(ActionGroup && Other)
```

Комментарий исходника

```
Move constructor and move assignment operator
```

<a id="sym-1291240"></a>

## FGraphActionListBuilderBase::ActionGroup::operator =

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 503 · prototype

```
ActionGroup & FGraphActionListBuilderBase::ActionGroup::operator =(ActionGroup && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1291241"></a>

## FGraphActionListBuilderBase::ActionGroup::ActionGroup

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 506 · prototype

```
FGraphActionListBuilderBase::ActionGroup::ActionGroup(const ActionGroup &)
```

Комментарий исходника

```
Copy constructor and assignment operator
```

<a id="sym-1291242"></a>

## FGraphActionListBuilderBase::ActionGroup::operator =

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 507 · prototype

```
ActionGroup & FGraphActionListBuilderBase::ActionGroup::operator =(const ActionGroup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1291243"></a>

## FGraphActionListBuilderBase::ActionGroup::~ActionGroup

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 509 · prototype

```
FGraphActionListBuilderBase::ActionGroup::~ActionGroup()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326190)

<a id="sym-1291244"></a>

## FGraphActionListBuilderBase::ActionGroup::GetCategoryChain

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 513 · prototype

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetCategoryChain() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326191)

Комментарий исходника

```
@return  A reference to the array of strings that represent the category chain
```

<a id="sym-1291245"></a>

## FGraphActionListBuilderBase::ActionGroup::PerformAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 521 · prototype

```
void FGraphActionListBuilderBase::ActionGroup::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const UE::Slate::FDeprecateVector2DParameter & Location)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326192)

Комментарий исходника

```
Goes through all actions and calls PerformAction on them individually
@param ParentGraph The graph we are operating in the context of.
@param FromPins Optional pins that the action was dragged from.
@param Location The position on the graph to place new nodes.
```

<a id="sym-1291246"></a>

## FGraphActionListBuilderBase::ActionGroup::GetSearchTextForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 526 · function

```
const FString & FGraphActionListBuilderBase::ActionGroup::GetSearchTextForFirstAction() const
```

Границы Ctags · строки 526–526

```
526 Возвращает Actions[0]->GetFullSearchText()
```

<a id="sym-1291247"></a>

## FGraphActionListBuilderBase::ActionGroup::GetSearchKeywordsArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 529 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetSearchKeywordsArrayForFirstAction() const
```

Границы Ctags · строки 529–529

```
529 Возвращает Actions[0]->GetSearchKeywordsArray()
```

<a id="sym-1291248"></a>

## FGraphActionListBuilderBase::ActionGroup::GetMenuDescriptionArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 531 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetMenuDescriptionArrayForFirstAction() const
```

Границы Ctags · строки 531–531

```
531 Возвращает Actions[0]->GetMenuDescriptionArray()
```

<a id="sym-1291249"></a>

## FGraphActionListBuilderBase::ActionGroup::GetSearchTitleArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 533 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetSearchTitleArrayForFirstAction() const
```

Границы Ctags · строки 533–533

```
533 Возвращает Actions[0]->GetSearchTitleArray()
```

<a id="sym-1291250"></a>

## FGraphActionListBuilderBase::ActionGroup::GetSearchCategoryArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 535 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetSearchCategoryArrayForFirstAction() const
```

Границы Ctags · строки 535–535

```
535 Возвращает Actions[0]->GetSearchCategoryArray()
```

<a id="sym-1291251"></a>

## FGraphActionListBuilderBase::ActionGroup::GetLocalizedSearchKeywordsArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 538 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetLocalizedSearchKeywordsArrayForFirstAction() const
```

Границы Ctags · строки 538–538

```
538 Возвращает Actions[0]->GetLocalizedSearchKeywordsArray()
```

<a id="sym-1291252"></a>

## FGraphActionListBuilderBase::ActionGroup::GetLocalizedMenuDescriptionArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 540 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetLocalizedMenuDescriptionArrayForFirstAction() const
```

Границы Ctags · строки 540–540

```
540 Возвращает Actions[0]->GetLocalizedMenuDescriptionArray()
```

<a id="sym-1291253"></a>

## FGraphActionListBuilderBase::ActionGroup::GetLocalizedSearchTitleArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 542 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetLocalizedSearchTitleArrayForFirstAction() const
```

Границы Ctags · строки 542–542

```
542 Возвращает Actions[0]->GetLocalizedSearchTitleArray()
```

<a id="sym-1291254"></a>

## FGraphActionListBuilderBase::ActionGroup::GetLocalizedSearchCategoryArrayForFirstAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 544 · function

```
const TArray<FString> & FGraphActionListBuilderBase::ActionGroup::GetLocalizedSearchCategoryArrayForFirstAction() const
```

Границы Ctags · строки 544–544

```
544 Возвращает Actions[0]->GetLocalizedSearchCategoryArray()
```

<a id="sym-1291255"></a>

## FGraphActionListBuilderBase::ActionGroup::Move

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 550 · prototype

```
void FGraphActionListBuilderBase::ActionGroup::Move(ActionGroup & Other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 220](symbols-1327.md#sym-1326186) · [строка 227](symbols-1327.md#sym-1326187)

<a id="sym-1291256"></a>

## FGraphActionListBuilderBase::ActionGroup::Copy

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 551 · prototype

```
void FGraphActionListBuilderBase::ActionGroup::Copy(const ActionGroup & Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326194)

<a id="sym-1291257"></a>

## FGraphActionListBuilderBase::ActionGroup::InitCategoryChain

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 558 · prototype

```
void FGraphActionListBuilderBase::ActionGroup::InitCategoryChain()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326195)

Комментарий исходника

```
Concatenates RootCategory with the first action's category (RootCategory
coming first, as a prefix, and the splits the category hierarchy apart
into separate entries.
```

<a id="sym-1291258"></a>

## FGraphActionListBuilderBase::ActionGroup::InitSearchText

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 563 · prototype

```
void FGraphActionListBuilderBase::ActionGroup::InitSearchText()
```

Комментарий исходника

```
Initializes the search text.
```

<a id="sym-1291259"></a>

## FGraphActionListBuilderBase::~FGraphActionListBuilderBase

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 578 · prototype

```
FGraphActionListBuilderBase::~FGraphActionListBuilderBase()
```

Явное объявление · строки 578–578

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1291260"></a>

## FGraphActionListBuilderBase::AddAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 581 · prototype

```
void FGraphActionListBuilderBase::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326176)

Комментарий исходника

```
Adds an action entry containing a single action
```

<a id="sym-1291261"></a>

## FGraphActionListBuilderBase::AddAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 583 · prototype

```
void FGraphActionListBuilderBase::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction,FString const & Category)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326177)

<a id="sym-1291262"></a>

## FGraphActionListBuilderBase::AddActionList

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 587 · prototype

```
void FGraphActionListBuilderBase::AddActionList(const TArray<TSharedPtr<FEdGraphSchemaAction>> & NewActions,FString const & Category=FString ())
```

[Разбор связанной реализации](symbols-1327.md#sym-1326178)

Комментарий исходника

```
Adds an action entry containing multiple actions
```

<a id="sym-1291263"></a>

## FGraphActionListBuilderBase::Append

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 590 · prototype

```
void FGraphActionListBuilderBase::Append(FGraphActionListBuilderBase & Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326179)

Комментарий исходника

```
Appends all the action entries from a different graph action builder
```

<a id="sym-1291264"></a>

## FGraphActionListBuilderBase::GetNumActions

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 593 · prototype

```
int32 FGraphActionListBuilderBase::GetNumActions() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326180)

Комментарий исходника

```
Returns the current number of entries
```

<a id="sym-1291265"></a>

## FGraphActionListBuilderBase::GetSchemaAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 596 · prototype

```
TSharedPtr<FEdGraphSchemaAction> & FGraphActionListBuilderBase::GetSchemaAction(int32 Index)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326181)

Комментарий исходника

```
Returns the specified entry
```

<a id="sym-1291266"></a>

## FGraphActionListBuilderBase::GetAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 600 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ActionGroup FGraphActionListBuilderBase::GetAction(int32 Index)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326182)

<a id="sym-1291267"></a>

## FGraphActionListBuilderBase::Empty

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 604 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FGraphActionListBuilderBase::Empty()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326183)

Комментарий исходника

```
Clears the action entries
```

<a id="sym-1291268"></a>

## FGraphActionListBuilderBase::CreateTemplateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 611 · function

```
NodeType * FGraphActionListBuilderBase::CreateTemplateNode(UClass * Class=NodeType::StaticClass ())
```

AST · строки 611–614

```
613 Возвращает NewObject<NodeType>(OwnerOfTemporaries, Class)
```

<a id="sym-1291269"></a>

## FGraphActionListBuilderBase::FGraphActionListBuilderBase

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 616 · function

```
FGraphActionListBuilderBase::FGraphActionListBuilderBase()
```

AST · строки 616–619

```
617 Инициализирует — : OwnerOfTemporaries(nullptr)
618 Пустое тело функции.
```

<a id="sym-1291270"></a>

## FCategorizedGraphActionListBuilder::FCategorizedGraphActionListBuilder

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 626 · prototype

```
FCategorizedGraphActionListBuilder::FCategorizedGraphActionListBuilder(FString Category=FString ())
```

[Разбор связанной реализации](symbols-1327.md#sym-1326199)

<a id="sym-1291271"></a>

## FCategorizedGraphActionListBuilder::AddAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 629 · prototype

```
void FCategorizedGraphActionListBuilder::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326200)

Комментарий исходника

```
FGraphActionListBuilderBase Interface
```

<a id="sym-1291272"></a>

## FCategorizedGraphActionListBuilder::AddAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 631 · prototype

```
void FCategorizedGraphActionListBuilder::AddAction(const TSharedPtr<FEdGraphSchemaAction> & NewAction,FString const & Category)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326201)

<a id="sym-1291273"></a>

## FCategorizedGraphActionListBuilder::AddActionList

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 633 · prototype

```
void FCategorizedGraphActionListBuilder::AddActionList(const TArray<TSharedPtr<FEdGraphSchemaAction>> & NewActions,FString const & Category=FString ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1291274"></a>

## FGraphActionMenuBuilder::FGraphActionMenuBuilder

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 647 · function

```
FGraphActionMenuBuilder::FGraphActionMenuBuilder()
```

AST · строки 647–647

```
647 Инициализирует — : FromPin(nullptr)
647 Пустое тело функции.
```

<a id="sym-1291275"></a>

## FGraphContextMenuBuilder::FGraphContextMenuBuilder

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 660 · prototype

```
FGraphContextMenuBuilder::FGraphContextMenuBuilder(const UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326203)

<a id="sym-1291276"></a>

## FGraphDisplayInfo::FGraphDisplayInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 680 · function

```
FGraphDisplayInfo::FGraphDisplayInfo()
```

AST · строки 680–681

```
681 Пустое тело функции.
```

<a id="sym-1291277"></a>

## FGraphDisplayInfo::GetNotesAsString

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 683 · prototype

```
FString FGraphDisplayInfo::GetNotesAsString() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326168)

<a id="sym-1291278"></a>

## FGraphSchemaSearchTextWeightInfo::FGraphSchemaSearchTextWeightInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 703 · function

```
FGraphSchemaSearchTextWeightInfo::FGraphSchemaSearchTextWeightInfo(const TArray<FString> * InArray,float InWeightModifier,float * OutDebugWeight)
```

AST · строки 703–705

```
704 Инициализирует — : Array(InArray), WeightModifier(InWeightModifier), DebugWeight(OutDebugWeight)
705 Пустое тело функции.
```

<a id="sym-1291279"></a>

## FGraphSchemaSearchTextDebugInfo::~FGraphSchemaSearchTextDebugInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 715 · prototype

```
FGraphSchemaSearchTextDebugInfo::~FGraphSchemaSearchTextDebugInfo()
```

Явное объявление · строки 715–715

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1291280"></a>

## FGraphSchemaSearchTextDebugInfo::Print

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 729 · prototype

```
void FGraphSchemaSearchTextDebugInfo::Print(const TArray<FString> & SearchForKeywords,const FEdGraphSchemaAction & Action) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326235)

Комментарий исходника

```
Print out the debug info about this weight info to the console
```

<a id="sym-1291281"></a>

## FGraphSchemaSearchTextDebugInfo::Print

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 732 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FGraphSchemaSearchTextDebugInfo::Print(const TArray<FString> & SearchForKeywords,const FGraphActionListBuilderBase::ActionGroup & Action) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326237)

<a id="sym-1291282"></a>

## UEdGraphSchema::GetGraphContextActions

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 748 · prototype

```
void UEdGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326239)

Комментарий исходника

```
Get all actions that can be performed when right clicking on a graph or drag-releasing on a graph from a pin

@param [in,out]	ContextMenuBuilder	The context (graph, dragged pin, etc...) and output menu builder.
```

<a id="sym-1291283"></a>

## UEdGraphSchema::GetContextMenuName

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 751 · prototype

```
FName UEdGraphSchema::GetContextMenuName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326249)

Комментарий исходника

```
Returns context menu name
```

<a id="sym-1291284"></a>

## UEdGraphSchema::GetParentContextMenuName

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 754 · prototype

```
FName UEdGraphSchema::GetParentContextMenuName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326250)

Комментарий исходника

```
Returns parent context menu name
```

<a id="sym-1291285"></a>

## UEdGraphSchema::GetContextMenuName

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 757 · prototype

```
FName UEdGraphSchema::GetContextMenuName(UClass * InClass)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326251)

Комментарий исходника

```
Returns context menu name for a given class
```

<a id="sym-1291286"></a>

## UEdGraphSchema::GetContextMenuActions

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 765 · prototype

```
void UEdGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326248)

Комментарий исходника

```
Gets actions that should be added to the right-click context menu for a node or pin

@param	Menu				The menu to append actions to.
@param	Context				The menu's context.
```

<a id="sym-1291287"></a>

## UEdGraphSchema::CanCreateConnection

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 775 · function

```
const FPinConnectionResponse UEdGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 775–778

```
777 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Not implemented by this schema"))
```

<a id="sym-1291288"></a>

## UEdGraphSchema::CanMergeNodes

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 788 · function

```
const FPinConnectionResponse UEdGraphSchema::CanMergeNodes(const UEdGraphNode * A,const UEdGraphNode * B) const
```

AST · строки 788–791

```
790 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Not implemented by this schema"))
```

<a id="sym-1291289"></a>

## UEdGraphSchema::CategorizePinsByDirection

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 796 · function

```
bool UEdGraphSchema::CategorizePinsByDirection(PinType * PinA,PinType * PinB,PinType * & InputPin,PinType * & OutputPin)
```

AST · строки 796–818

```
798 Записывает в InputPin значение nullptr
799 Записывает в OutputPin значение nullptr
801 Объявляет — bool bResult = false;
802 Если (ensure(PinA && PinB))
804   Если ((PinA->Direction == EGPD_Input) && (PinB->Direction == EGPD_Output))
806     Записывает в InputPin значение PinA
807     Записывает в OutputPin значение PinB
808     Записывает в bResult значение true
810   Иначе
810     Если ((PinB->Direction == EGPD_Input) && (PinA->Direction == EGPD_Output))
812       Записывает в InputPin значение PinB
813       Записывает в OutputPin значение PinA
814       Записывает в bResult значение true
817 Возвращает bResult
```

<a id="sym-1291290"></a>

## UEdGraphSchema::TryCreateConnection

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 828 · prototype

```
bool UEdGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326209)

Комментарий исходника

```
Try to make a connection between two pins.

@param	A	The first pin.
@param	B	The second pin.

@return	True if a connection was made/broken (graph was modified); false if the connection failed and had no side effects.
```

<a id="sym-1291291"></a>

## UEdGraphSchema::IsConnectionRelinkingAllowed

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 831 · prototype

```
bool UEdGraphSchema::IsConnectionRelinkingAllowed(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326210)

Комментарий исходника

```
Is this schema supporting connection relinking for the given pin?
```

<a id="sym-1291292"></a>

## UEdGraphSchema::CanRelinkConnectionToPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 839 · prototype

```
const FPinConnectionResponse UEdGraphSchema::CanRelinkConnectionToPin(const UEdGraphPin * OldSourcePin,const UEdGraphPin * TargetPinCandidate) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326211)

Комментарий исходника

```
Determine if a connection can be relinked to the given pin.
@param[in] OldSourcePin The current source pin of the connection.
@param[in] TargetPinCandidate The target pin of the relink.
@return A message describing if the operation can succeed or why the relink operation would fail.
```

<a id="sym-1291293"></a>

## UEdGraphSchema::TryRelinkConnectionTarget

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 842 · prototype

```
bool UEdGraphSchema::TryRelinkConnectionTarget(UEdGraphPin * SourcePin,UEdGraphPin * OldTargetPin,UEdGraphPin * NewTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326212)

Комментарий исходника

```
Try relinking the connection starting at the old source and target pins and relink it to the new target pin.
```

<a id="sym-1291294"></a>

## UEdGraphSchema::CreateAutomaticConversionNodeAndConnections

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 855 · prototype

```
bool UEdGraphSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326213)

Комментарий исходника

```
Try to create an automatic cast or other conversion node node to facilitate a connection between two pins.
It makes the cast node, a connection between A and the cast node, and a connection from the cast node to B.two 
This method is called when a connection is made where CanCreateConnection returned bCanAutoConvert.


@param	A	The first pin.
@param	B	The second pin.

@return	True if a cast node and connection were made; false if the connection failed and had no side effects.
```

<a id="sym-1291295"></a>

## UEdGraphSchema::CreatePromotedConnection

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 865 · prototype

```
bool UEdGraphSchema::CreatePromotedConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326214)

Комментарий исходника

```
Try to create a promotion from one type to another in order to make a connection between two pins.

@param	A	The first pin.
@param	B	The second pin.

@return	True if the promotion and connection were successful; False if the connection failed.
```

<a id="sym-1291296"></a>

## UEdGraphSchema::ShouldShowPanelContextMenuForIncompatibleConnections

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 874 · prototype

```
bool UEdGraphSchema::ShouldShowPanelContextMenuForIncompatibleConnections() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326215)

Комментарий исходника

```
@return	True if the schema would like for failed connections to show the node panel menu so the user can pick an appropriate node

Implementaion notes: Consider returning true if your node context menu handles muliple context pins for node indexing and creation.
When the user attempts to connect two incompatible pins this will allow them to find a node which fullfills the requirements.
```

<a id="sym-1291297"></a>

## UEdGraphSchema::IsPinDefaultValid

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 884 · function

```
FString UEdGraphSchema::IsPinDefaultValid(const UEdGraphPin * Pin,const FString & NewDefaultValue,TObjectPtr<UObject> NewDefaultObject,const FText & InNewDefaultText) const
```

Возвращает результат TEXT с аргументами "Not implemented by this schema". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–884

```
884 Возвращает TEXT("Not implemented by this schema")
```

<a id="sym-1291298"></a>

## UEdGraphSchema::IsCurrentPinDefaultValid

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 890 · prototype

```
FString UEdGraphSchema::IsCurrentPinDefaultValid(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326252)

Комментарий исходника

```
Determine whether the current pin default values are valid
@see IsPinDefaultValid
```

<a id="sym-1291299"></a>

## UEdGraphSchema::DoesSupportPinWatching

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 897 · function

```
bool UEdGraphSchema::DoesSupportPinWatching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 897–897

```
897 Возвращает false
```

<a id="sym-1291300"></a>

## UEdGraphSchema::IsPinBeingWatched

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 905 · function

```
bool UEdGraphSchema::IsPinBeingWatched(UEdGraphPin const * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 905–905

```
905 Возвращает false
```

<a id="sym-1291301"></a>

## UEdGraphSchema::ClearPinWatch

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 913 · function

```
void UEdGraphSchema::ClearPinWatch(UEdGraphPin const * Pin) const
```

AST · строки 913–913

```
913 Пустое тело функции.
```

<a id="sym-1291302"></a>

## UEdGraphSchema::CanShowDataTooltipForPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 921 · function

```
bool UEdGraphSchema::CanShowDataTooltipForPin(const UEdGraphPin & Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 921–921

```
921 Возвращает false
```

<a id="sym-1291303"></a>

## UEdGraphSchema::TrySetDefaultValue

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 930 · prototype

```
void UEdGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326216)

Комментарий исходника

```
Sets the string to the specified pin; even if it is invalid it is still set.

@param	Pin			   	The pin on which to set the default value.
@param	NewDefaultValue	The new default value.
@param   bMarkAsModified Marks the container of the value as modified
```

<a id="sym-1291304"></a>

## UEdGraphSchema::TrySetDefaultObject

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 933 · prototype

```
void UEdGraphSchema::TrySetDefaultObject(UEdGraphPin & Pin,UObject * NewDefaultObject,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326217)

Комментарий исходника

```
Sets the object to the specified pin
```

<a id="sym-1291305"></a>

## UEdGraphSchema::TrySetDefaultText

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 936 · prototype

```
void UEdGraphSchema::TrySetDefaultText(UEdGraphPin & InPin,const FText & InNewDefaultText,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326218)

Комментарий исходника

```
Sets the text to the specified pin
```

<a id="sym-1291306"></a>

## UEdGraphSchema::DoesDefaultValueMatch

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 939 · prototype

```
bool UEdGraphSchema::DoesDefaultValueMatch(const UEdGraphPin & InPin,const FString & InValue) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326219)

Комментарий исходника

```
Returns if the pin's value matches the given value
```

<a id="sym-1291307"></a>

## UEdGraphSchema::DoesDefaultValueMatchAutogenerated

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 942 · prototype

```
bool UEdGraphSchema::DoesDefaultValueMatchAutogenerated(const UEdGraphPin & InPin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326220)

Комментарий исходника

```
Returns if the pin's value matches what the true (autogenerated) default value for that pin would be
```

<a id="sym-1291308"></a>

## UEdGraphSchema::ResetPinToAutogeneratedDefaultValue

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 945 · function

```
void UEdGraphSchema::ResetPinToAutogeneratedDefaultValue(UEdGraphPin * Pin,bool bCallModifyCallbacks=true) const
```

AST · строки 945–945

```
945 Пустое тело функции.
```

<a id="sym-1291309"></a>

## UEdGraphSchema::ShouldHidePinDefaultValue

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 948 · function

```
bool UEdGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 948–948

```
948 Возвращает false
```

<a id="sym-1291310"></a>

## UEdGraphSchema::ShouldShowAssetPickerForPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 951 · function

```
bool UEdGraphSchema::ShouldShowAssetPickerForPin(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 951–951

```
951 Возвращает true
```

<a id="sym-1291311"></a>

## UEdGraphSchema::SupportsPinType

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 954 · function

```
bool UEdGraphSchema::SupportsPinType(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 954–954

```
954 Возвращает true
```

<a id="sym-1291312"></a>

## UEdGraphSchema::SupportsPinTypeContainer

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 957 · function

```
bool UEdGraphSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 957–957

```
957 Возвращает true
```

<a id="sym-1291313"></a>

## UEdGraphSchema::GetPinTypeColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 966 · function

```
FLinearColor UEdGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 966–966

```
966 Возвращает FLinearColor::Black
```

<a id="sym-1291314"></a>

## UEdGraphSchema::GetPinColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 976 · function

```
FLinearColor UEdGraphSchema::GetPinColor(const UEdGraphPin * InPin) const
```

AST · строки 976–976

```
976 Возвращает InPin ? GetPinTypeColor(InPin->PinType) : FLinearColor::Black
```

<a id="sym-1291315"></a>

## UEdGraphSchema::GetSecondaryPinTypeColor

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 978 · function

```
FLinearColor UEdGraphSchema::GetSecondaryPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 978–978

```
978 Возвращает FLinearColor::White
```

<a id="sym-1291316"></a>

## UEdGraphSchema::GetPinDisplayName

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 982 · prototype

```
FText UEdGraphSchema::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326227)

Комментарий исходника

```
Get the name to show in the editor
```

<a id="sym-1291317"></a>

## UEdGraphSchema::AllowsFuzzyActionFiltering

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 989 · function

```
bool UEdGraphSchema::AllowsFuzzyActionFiltering(const FEdGraphSchemaAction & InCurrentAction) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 989–989

```
989 Возвращает false
```

<a id="sym-1291318"></a>

## UEdGraphSchema::GetActionFilteredWeight

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 999 · prototype

```
float UEdGraphSchema::GetActionFilteredWeight(const FEdGraphSchemaAction & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326228)

Комментарий исходника

```
Calculate the weight priority of a given action for the context menu. 

@param InCurrentAction				The current graph action to calculate the weight of. Higher weight = higher preference
@param InFilterTerms					Filter terms that the user has entered into the search box
@param InSanitizedFilterTerms		Sanitized search filters in all caps with no symbols or spaces
@param DraggedFromPins				Any pins that this action was dragged off of
```

<a id="sym-1291319"></a>

## UEdGraphSchema::GetActionFilteredWeight

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1002 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float UEdGraphSchema::GetActionFilteredWeight(const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326229)

<a id="sym-1291320"></a>

## UEdGraphSchema::GetSearchWeightModifiers

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1006 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FGraphSchemaSearchWeightModifiers UEdGraphSchema::GetSearchWeightModifiers() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326232)

Комментарий исходника

```
Get the weight modifiers from the console variable settings
```

<a id="sym-1291321"></a>

## UEdGraphSchema::ConstructBasicPinTooltip

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1018 · prototype

```
void UEdGraphSchema::ConstructBasicPinTooltip(UEdGraphPin const & Pin,FText const & PinDescription,FString & TooltipOut) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326238)

Комментарий исходника

```
Takes the PinDescription and tacks on any other data important to the 
schema (things like the pin's type, etc.). The base one here just spits 
back the PinDescription.

@param   Pin				The pin you want a tool-tip generated for
@param   PinDescription	A detailed description, describing the pin's purpose
@param   TooltipOut		The constructed tool-tip (out)
```

<a id="sym-1291322"></a>

## UEdGraphSchema::GetGraphType

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1022 · function

```
EGraphType UEdGraphSchema::GetGraphType(const UEdGraph * TestEdGraph) const
```

AST · строки 1022–1022

```
1022 Возвращает GT_Function
```

<a id="sym-1291323"></a>

## UEdGraphSchema::IsTitleBarPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1031 · function

```
bool UEdGraphSchema::IsTitleBarPin(const UEdGraphPin & Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1031–1031

```
1031 Возвращает false
```

<a id="sym-1291324"></a>

## UEdGraphSchema::BreakNodeLinks

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1038 · prototype

```
void UEdGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326221)

Комментарий исходника

```
Breaks all links from/to a single node

@param	TargetNode	The node to break links on
```

<a id="sym-1291325"></a>

## UEdGraphSchema::SetNodeMetaData

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1041 · prototype

```
bool UEdGraphSchema::SetNodeMetaData(UEdGraphNode * Node,FName const & KeyValue)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326222)

<a id="sym-1291326"></a>

## UEdGraphSchema::BreakPinLinks

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1049 · prototype

```
void UEdGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326223)

Комментарий исходника

```
Breaks all links from/to a single pin

@param	TargetPin	The pin to break links on
@param	bSendsNodeNotifcation	whether to send a notification to the node post pin connection change
```

<a id="sym-1291327"></a>

## UEdGraphSchema::BreakSinglePinLink

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1057 · prototype

```
void UEdGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326224)

Комментарий исходника

```
Breaks the link between two nodes.

@param	SourcePin	The pin where the link begins.
@param	TargetLink	The pin where the link ends.
```

<a id="sym-1291328"></a>

## UEdGraphSchema::SplitPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1060 · function

```
void UEdGraphSchema::SplitPin(UEdGraphPin * Pin,bool bNotify=true) const
```

Границы Ctags · строки 1060–1060

```
1060 Пустое тело функции.
```

<a id="sym-1291329"></a>

## UEdGraphSchema::RecombinePin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1063 · function

```
void UEdGraphSchema::RecombinePin(UEdGraphPin * Pin) const
```

Границы Ctags · строки 1063–1063

```
1063 Пустое тело функции.
```

<a id="sym-1291330"></a>

## UEdGraphSchema::OnPinConnectionDoubleCicked

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1067 · function

```
void UEdGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2D & GraphPosition) const
```

AST · строки 1067–1067

```
1067 Пустое тело функции.
```

<a id="sym-1291331"></a>

## UEdGraphSchema::OnPinConnectionDoubleCicked

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1068 · function

```
void UEdGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

AST с фрагментами · строки 1068–1073

```
1070 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return OnPinConnectionDoubleCicked(PinA, PinB, FVector2D(GraphPosition));
1072 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291332"></a>

## UEdGraphSchema::MovePinLinks

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1083 · prototype

```
FPinConnectionResponse UEdGraphSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove=false,bool bNotifyLinkedNodes=false) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326225)

Комментарий исходника

```
Break links on this pin and create links instead on MoveToPin

@param	MoveFromPin			Pin we are breaking links from
@param	MoveToPin			Pin we are copying links to
@param	bIsIntermediateMove	Allows linking to transient pins, should only be true when called from utility functions
@param	bNotifyLinkedNodes	If true, it will notify linked nodes if it fails to move connection, this allows type fixup
```

<a id="sym-1291333"></a>

## UEdGraphSchema::CopyPinLinks

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1086 · prototype

```
FPinConnectionResponse UEdGraphSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy=false) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326226)

Комментарий исходника

```
Copies pin links from one pin to another without breaking the original links
```

<a id="sym-1291334"></a>

## UEdGraphSchema::IsSelfPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1089 · function

```
bool UEdGraphSchema::IsSelfPin(const UEdGraphPin & Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1089–1089

```
1089 Возвращает false
```

<a id="sym-1291335"></a>

## UEdGraphSchema::IsDelegateCategory

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1092 · function

```
bool UEdGraphSchema::IsDelegateCategory(const FName Category) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1092–1092

```
1092 Возвращает false
```

<a id="sym-1291336"></a>

## UEdGraphSchema::CreateDefaultNodesForGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1100 · function

```
void UEdGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 1100–1100

```
1100 Пустое тело функции.
```

<a id="sym-1291337"></a>

## UEdGraphSchema::ReconstructNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1108 · prototype

```
void UEdGraphSchema::ReconstructNode(UEdGraphNode & TargetNode,bool bIsBatchRequest=false) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326240)

Комментарий исходника

```
Reconstructs a node

@param	TargetNode	The node to reconstruct
@param	bIsBatchRequest	If true, this reconstruct node is part of a batch.  Allows subclasses to defer marking classes as dirty until they are all done
```

<a id="sym-1291338"></a>

## UEdGraphSchema::CreateSubstituteNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1119 · function

```
UEdGraphNode * UEdGraphSchema::CreateSubstituteNode(UEdGraphNode * Node,const UEdGraph * Graph,FObjectInstancingGraph * InstanceGraph,TSet<FName> & InOutExtraNames) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1119–1119

```
1119 Возвращает nullptr
```

<a id="sym-1291339"></a>

## UEdGraphSchema::SetNodePosition

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1128 · prototype

```
void UEdGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2D & Position) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326241)

Комментарий исходника

```
Sets a node's position.

@param	Node			The node to set
@param	Position		The target position
```

<a id="sym-1291340"></a>

## UEdGraphSchema::SetNodePosition

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1129 · prototype

```
void UEdGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2f & Position) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326242)

<a id="sym-1291341"></a>

## UEdGraphSchema::GetNodeSelectionCount

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1136 · function

```
int32 UEdGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

AST · строки 1136–1136

```
1136 Возвращает 0
```

<a id="sym-1291342"></a>

## UEdGraphSchema::GetCreateCommentAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1139 · function

```
TSharedPtr<FEdGraphSchemaAction> UEdGraphSchema::GetCreateCommentAction() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1139–1139

```
1139 Возвращает nullptr
```

<a id="sym-1291343"></a>

## UEdGraphSchema::HandleGraphBeingDeleted

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1144 · function

```
void UEdGraphSchema::HandleGraphBeingDeleted(UEdGraph & GraphBeingRemoved) const
```

AST · строки 1144–1144

```
1144 Пустое тело функции.
```

<a id="sym-1291344"></a>

## UEdGraphSchema::TryDeleteGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1149 · function

```
bool UEdGraphSchema::TryDeleteGraph(UEdGraph * GraphToDelete) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1149–1149

```
1149 Возвращает false
```

<a id="sym-1291345"></a>

## UEdGraphSchema::TryRenameGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1154 · function

```
bool UEdGraphSchema::TryRenameGraph(UEdGraph * GraphToRename,const FName & InNewName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1154–1154

```
1154 Возвращает false
```

<a id="sym-1291346"></a>

## UEdGraphSchema::TryToGetChildEvents

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1159 · function

```
bool UEdGraphSchema::TryToGetChildEvents(const UEdGraph * Graph,const int32 SectionId,TArray<TSharedPtr<FEdGraphSchemaAction>> & Actions,const FText & ParentCategory) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1159–1159

```
1159 Возвращает false
```

<a id="sym-1291347"></a>

## UEdGraphSchema::CanEncapuslateNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1164 · function

```
bool UEdGraphSchema::CanEncapuslateNode(UEdGraphNode const & TestNode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1164–1164

```
1164 Возвращает true
```

<a id="sym-1291348"></a>

## UEdGraphSchema::CanGraphBeDropped

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1169 · function

```
bool UEdGraphSchema::CanGraphBeDropped(TSharedPtr<FEdGraphSchemaAction> InAction) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1169–1169

```
1169 Возвращает false
```

<a id="sym-1291349"></a>

## UEdGraphSchema::GetFindReferenceSearchTerm

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1174 · function

```
FString UEdGraphSchema::GetFindReferenceSearchTerm(const FEdGraphSchemaAction * InGraphAction) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1174–1174

```
1174 Возвращает FString()
```

<a id="sym-1291350"></a>

## UEdGraphSchema::BeginGraphDragAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1180 · prototype

```
FReply UEdGraphSchema::BeginGraphDragAction(TSharedPtr<FEdGraphSchemaAction> InAction) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326243)

Комментарий исходника

```
Begins a drag and drop action to drag a graph action into another graph
```

<a id="sym-1291351"></a>

## UEdGraphSchema::BeginGraphDragAction

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1185 · prototype

```
FReply UEdGraphSchema::BeginGraphDragAction(TSharedPtr<FEdGraphSchemaAction> InAction,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326244)

Комментарий исходника

```
Begins a drag and drop action to drag a graph action into another graph
```

<a id="sym-1291352"></a>

## UEdGraphSchema::GetGraphDisplayInformation

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1193 · prototype

```
void UEdGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326245)

Комментарий исходника

```
Gets display information for a graph

@param	Graph				Graph to get information on
@param	[out] DisplayInfo	Appropriate display info for Graph
```

<a id="sym-1291353"></a>

## UEdGraphSchema::GetGraphCategory

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1200 · function

```
FText UEdGraphSchema::GetGraphCategory(const UEdGraph * InGraph) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1200–1200

```
1200 Возвращает FText()
```

<a id="sym-1291354"></a>

## UEdGraphSchema::TrySetGraphCategory

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1208 · prototype

```
FReply UEdGraphSchema::TrySetGraphCategory(const UEdGraph * InGraph,const FText & InCategory) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326246)

Комментарий исходника

```
Tentatively sets the category for a given graph

@param	InGraph				Graph to set the category for
@param	InCategory			Pipe "|" separated category for the graph.
```

<a id="sym-1291355"></a>

## UEdGraphSchema::DroppedAssetsOnGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1212 · function

```
void UEdGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2D & GraphPosition,UEdGraph * Graph) const
```

AST · строки 1212–1212

```
1212 Пустое тело функции.
```

<a id="sym-1291356"></a>

## UEdGraphSchema::DroppedAssetsOnGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1213 · function

```
void UEdGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST с фрагментами · строки 1213–1218

```
1215 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DroppedAssetsOnGraph(Assets, FVector2D(GraphPosition), Graph);
1217 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291357"></a>

## UEdGraphSchema::DroppedAssetsOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1222 · function

```
void UEdGraphSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2D & GraphPosition,UEdGraphNode * Node) const
```

AST · строки 1222–1222

```
1222 Пустое тело функции.
```

<a id="sym-1291358"></a>

## UEdGraphSchema::DroppedAssetsOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1223 · function

```
void UEdGraphSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

AST с фрагментами · строки 1223–1228

```
1225 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DroppedAssetsOnNode(Assets, FVector2D(GraphPosition), Node);
1227 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291359"></a>

## UEdGraphSchema::DroppedAssetsOnPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1232 · function

```
void UEdGraphSchema::DroppedAssetsOnPin(const TArray<struct FAssetData> & Assets,const FVector2D & GraphPosition,UEdGraphPin * Pin) const
```

AST · строки 1232–1232

```
1232 Пустое тело функции.
```

<a id="sym-1291360"></a>

## UEdGraphSchema::DroppedAssetsOnPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1233 · function

```
void UEdGraphSchema::DroppedAssetsOnPin(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphPin * Pin) const
```

AST с фрагментами · строки 1233–1238

```
1235 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DroppedAssetsOnPin(Assets, FVector2D(GraphPosition), Pin);
1237 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291361"></a>

## UEdGraphSchema::GetAssetsNodeHoverMessage

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1241 · function

```
void UEdGraphSchema::GetAssetsNodeHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 1241–1245

```
1243 Записывает в OutTooltipText значение FString()
1244 Записывает в OutOkIcon значение false
```

<a id="sym-1291362"></a>

## UEdGraphSchema::GetAssetsPinHoverMessage

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1248 · function

```
void UEdGraphSchema::GetAssetsPinHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphPin * HoverPin,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 1248–1252

```
1250 Записывает в OutTooltipText значение FString()
1251 Записывает в OutOkIcon значение false
```

<a id="sym-1291363"></a>

## UEdGraphSchema::GetAssetsGraphHoverMessage

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1255 · function

```
void UEdGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 1255–1259

```
1257 Записывает в OutTooltipText значение FString()
1258 Записывает в OutOkIcon значение false
```

<a id="sym-1291364"></a>

## UEdGraphSchema::CanDuplicateGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1262 · function

```
bool UEdGraphSchema::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1262–1262

```
1262 Возвращает true
```

<a id="sym-1291365"></a>

## UEdGraphSchema::DuplicateGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1265 · function

```
UEdGraph * UEdGraphSchema::DuplicateGraph(UEdGraph * GraphToDuplicate) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1265–1265

```
1265 Возвращает nullptr
```

<a id="sym-1291366"></a>

## UEdGraphSchema::AllowsFunctionVariants

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1268 · function

```
bool UEdGraphSchema::AllowsFunctionVariants() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1268–1268

```
1268 Возвращает false
```

<a id="sym-1291367"></a>

## UEdGraphSchema::CreateConnectionDrawingPolicy

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1271 · function

```
class:FConnectionDrawingPolicy * UEdGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1271–1271

```
1271 Возвращает nullptr
```

<a id="sym-1291368"></a>

## UEdGraphSchema::FadeNodeWhenDraggingOffPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1274 · function

```
bool UEdGraphSchema::FadeNodeWhenDraggingOffPin(const UEdGraphNode * Node,const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1274–1274

```
1274 Возвращает false
```

<a id="sym-1291369"></a>

## UEdGraphSchema::BackwardCompatibilityNodeConversion

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1276 · function

```
void UEdGraphSchema::BackwardCompatibilityNodeConversion(UEdGraph * Graph,bool bOnlySafeChanges) const
```

AST · строки 1276–1276

```
1276 Пустое тело функции.
```

<a id="sym-1291370"></a>

## UEdGraphSchema::ShouldAlwaysPurgeOnModification

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1279 · function

```
bool UEdGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1279–1279

```
1279 Возвращает true
```

<a id="sym-1291371"></a>

## UEdGraphSchema::SafeDeleteNodeFromGraph

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1287 · function

```
bool UEdGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1287–1287

```
1287 Возвращает false
```

<a id="sym-1291372"></a>

## UEdGraphSchema::DropPinOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1298 · function

```
UEdGraphPin * UEdGraphSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1298–1298

```
1298 Возвращает nullptr
```

<a id="sym-1291373"></a>

## UEdGraphSchema::SupportsDropPinOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1309 · function

```
bool UEdGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1309–1309

```
1309 Возвращает false
```

<a id="sym-1291374"></a>

## UEdGraphSchema::SetPinBeingDroppedOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1316 · function

```
void UEdGraphSchema::SetPinBeingDroppedOnNode(UEdGraphPin * InSourcePin) const
```

AST · строки 1316–1316

```
1316 Пустое тело функции.
```

<a id="sym-1291375"></a>

## UEdGraphSchema::IsCacheVisualizationOutOfDate

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1324 · function

```
bool UEdGraphSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1324–1324

```
1324 Возвращает false
```

<a id="sym-1291376"></a>

## UEdGraphSchema::GetCurrentVisualizationCacheID

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1327 · function

```
int32 UEdGraphSchema::GetCurrentVisualizationCacheID() const
```

AST · строки 1327–1327

```
1327 Возвращает 0
```

<a id="sym-1291377"></a>

## UEdGraphSchema::ForceVisualizationCacheClear

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1330 · function

```
void UEdGraphSchema::ForceVisualizationCacheClear() const
```

Границы Ctags · строки 1330–1330

```
1330 Пустое тело функции.
```

<a id="sym-1291378"></a>

## UEdGraphSchema::CanCreateNewNodes

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1337 · function

```
FPinConnectionResponse UEdGraphSchema::CanCreateNewNodes(UEdGraphPin * InSourcePin) const
```

Возвращает результат FPinConnectionResponse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1337

```
1337 Возвращает FPinConnectionResponse()
```

<a id="sym-1291379"></a>

## UEdGraphSchema::CanVariableBeDropped

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1345 · function

```
bool UEdGraphSchema::CanVariableBeDropped(UEdGraph * InGraph,FProperty * InVariableToDrop) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1345–1345

```
1345 Возвращает false
```

<a id="sym-1291380"></a>

## UEdGraphSchema::RequestVariableDropOnPanel

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1356 · function

```
bool UEdGraphSchema::RequestVariableDropOnPanel(UEdGraph * InGraph,FProperty * InVariableToDrop,const FVector2D & InDropPosition,const FVector2D & InScreenPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1356–1359

```
1358 Возвращает false
```

<a id="sym-1291381"></a>

## UEdGraphSchema::RequestVariableDropOnPanel

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1360 · function

```
bool UEdGraphSchema::RequestVariableDropOnPanel(UEdGraph * InGraph,FProperty * InVariableToDrop,const FVector2f & InDropPosition,const FVector2f & InScreenPosition) const
```

AST с фрагментами · строки 1360–1365

```
1362 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RequestVariableDropOnPanel(InGraph, InVariableToDrop, FVector2D(InDropPosition), FVector2D(InScreenPosition));
1364 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291382"></a>

## UEdGraphSchema::RequestVariableDropOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1377 · function

```
bool UEdGraphSchema::RequestVariableDropOnNode(UEdGraph * InGraph,FProperty * InVariableToDrop,UEdGraphNode * InNode,const FVector2D & InDropPosition,const FVector2D & InScreenPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1377–1380

```
1379 Возвращает false
```

<a id="sym-1291383"></a>

## UEdGraphSchema::RequestVariableDropOnNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1381 · function

```
bool UEdGraphSchema::RequestVariableDropOnNode(UEdGraph * InGraph,FProperty * InVariableToDrop,UEdGraphNode * InNode,const FVector2f & InDropPosition,const FVector2f & InScreenPosition) const
```

AST с фрагментами · строки 1381–1386

```
1383 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RequestVariableDropOnNode(InGraph, InVariableToDrop, InNode, FVector2D(InDropPosition), FVector2D(InScreenPosition));
1385 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291384"></a>

## UEdGraphSchema::RequestVariableDropOnPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1398 · function

```
bool UEdGraphSchema::RequestVariableDropOnPin(UEdGraph * InGraph,FProperty * InVariableToDrop,UEdGraphPin * InPin,const FVector2D & InDropPosition,const FVector2D & InScreenPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1398–1401

```
1400 Возвращает false
```

<a id="sym-1291385"></a>

## UEdGraphSchema::RequestVariableDropOnPin

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1402 · function

```
bool UEdGraphSchema::RequestVariableDropOnPin(UEdGraph * InGraph,FProperty * InVariableToDrop,UEdGraphPin * InPin,const FVector2f & InDropPosition,const FVector2f & InScreenPosition) const
```

AST с фрагментами · строки 1402–1407

```
1404 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RequestVariableDropOnPin(InGraph, InVariableToDrop, InPin, FVector2D(InDropPosition), FVector2D(InScreenPosition));
1406 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291386"></a>

## UEdGraphSchema::ArePinsCompatible

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1420 · function

```
bool UEdGraphSchema::ArePinsCompatible(const UEdGraphPin * PinA,const UEdGraphPin * PinB,const UClass * CallingContext=nullptr,bool bIgnoreArray=false) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1420–1420

```
1420 Возвращает true
```

<a id="sym-1291387"></a>

## UEdGraphSchema::ArePinTypesEquivalent

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1430 · function

```
bool UEdGraphSchema::ArePinTypesEquivalent(const FEdGraphPinType & PinA,const FEdGraphPinType & PinB) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1430–1430

```
1430 Возвращает true
```

<a id="sym-1291388"></a>

## UEdGraphSchema::MarkBlueprintDirtyFromNewNode

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1440 · function

```
bool UEdGraphSchema::MarkBlueprintDirtyFromNewNode(UBlueprint * InBlueprint,UEdGraphNode * InEdGraphNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1440–1440

```
1440 Возвращает false
```

<a id="sym-1291389"></a>

## UEdGraphSchema::GetLocalVariables

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1450 · function

```
bool UEdGraphSchema::GetLocalVariables(const UEdGraph * InGraph,TArray<FBPVariableDescription> & OutLocalVariables) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1450–1450

```
1450 Возвращает false
```

<a id="sym-1291390"></a>

## UEdGraphSchema::MakeActionFromVariableDescription

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1460 · function

```
TSharedPtr<FEdGraphSchemaAction> UEdGraphSchema::MakeActionFromVariableDescription(const UEdGraph * InEdGraph,const FBPVariableDescription & VariableDescription) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1460–1460

```
1460 Возвращает nullptr
```

<a id="sym-1291391"></a>

## UEdGraphSchema::InsertAdditionalActions

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1469 · function

```
void UEdGraphSchema::InsertAdditionalActions(TArray<UBlueprint * > InBlueprints,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins,FGraphActionListBuilderBase & OutAllActions) const
```

AST · строки 1469–1469

```
1469 Пустое тело функции.
```

<a id="sym-1291392"></a>

## UEdGraphSchema::GetNameValidator

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1480 · prototype

```
TSharedPtr<INameValidatorInterface> UEdGraphSchema::GetNameValidator(const UBlueprint * InBlueprintObj,const FName & InOriginalName,const UStruct * InValidationScope,const FName & InActionTypeId) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326247)

Комментарий исходника

```
Returns a name validator appropiate for the schema and object that is being named
@param InBlueprintObj The blueprint where the object being named lives.
@param InOriginalName The original name of the object.
@param InValidationScope The scope where the named object lives.
@param InActionTypeId The type of object that is being named.
@param NameValidator The name validator to use when naming this object.
```

<a id="sym-1291393"></a>

## UEdGraphSchema::ShouldShowPanelContextMenuForIncompatibleConnectionsImpl

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1485 · function

```
bool UEdGraphSchema::ShouldShowPanelContextMenuForIncompatibleConnectionsImpl() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1485–1485

```
1485 Возвращает false
```

<a id="sym-1291394"></a>

## UEdGraphSchema::CollectSearchTextWeightInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1488 · prototype

```
int32 UEdGraphSchema::CollectSearchTextWeightInfo(const FEdGraphSchemaAction & InCurrentAction,const FGraphSchemaSearchWeightModifiers & InWeightModifiers,TArray<FGraphSchemaSearchTextWeightInfo> & OutWeightedArrayList,FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326230)

Комментарий исходника

```
Build an array containing all search types, return the index of the first non-localized entry.
```

<a id="sym-1291395"></a>

## UEdGraphSchema::CollectSearchTextWeightInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1492 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 UEdGraphSchema::CollectSearchTextWeightInfo(const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const FGraphSchemaSearchWeightModifiers & InWeightModifiers,TArray<FGraphSchemaSearchTextWeightInfo> & OutWeightedArrayList,FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326231)

<a id="sym-1291396"></a>

## UEdGraphSchema::PrintSearchTextDebugInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1496 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEdGraphSchema::PrintSearchTextDebugInfo(const TArray<FString> & InFilterTerms,const FEdGraphSchemaAction & InCurrentAction,const FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326234)

<a id="sym-1291397"></a>

## UEdGraphSchema::PrintSearchTextDebugInfo

Source/Runtime/Engine/Classes/EdGraph/EdGraphSchema.h, строка 1499 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEdGraphSchema::PrintSearchTextDebugInfo(const TArray<FString> & InFilterTerms,const FGraphActionListBuilderBase::ActionGroup & InCurrentAction,const FGraphSchemaSearchTextDebugInfo * InDebugInfo) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326233)

<a id="sym-1291398"></a>

## FAssetImportInfo::FAssetImportInfo

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 20 · function

```
FAssetImportInfo::FAssetImportInfo()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1291399"></a>

## FAssetImportInfo::FAssetImportInfo

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 22 · function

```
FAssetImportInfo::FAssetImportInfo(const FAssetImportInfo & In)
```

AST · строки 22–22

```
22 Инициализирует — : SourceFiles(In.SourceFiles)
22 Пустое тело функции.
```

<a id="sym-1291400"></a>

## FAssetImportInfo::operator =

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 23 · function

```
FAssetImportInfo & FAssetImportInfo::operator =(const FAssetImportInfo & In)
```

Границы Ctags · строки 23–23

```
23 Записывает в SourceFiles значение In.SourceFiles
23 Возвращает *this
```

<a id="sym-1291401"></a>

## FAssetImportInfo::FAssetImportInfo

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 25 · function

```
FAssetImportInfo::FAssetImportInfo(FAssetImportInfo && In)
```

AST · строки 25–25

```
25 Инициализирует — : SourceFiles(MoveTemp(In.SourceFiles))
25 Пустое тело функции.
```

<a id="sym-1291402"></a>

## FAssetImportInfo::operator =

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 26 · function

```
FAssetImportInfo & FAssetImportInfo::operator =(FAssetImportInfo && In)
```

Границы Ctags · строки 26–26

```
26 Записывает в SourceFiles значение MoveTemp(In.SourceFiles)
26 Возвращает *this
```

<a id="sym-1291403"></a>

## FAssetImportInfo::FSourceFile::FSourceFile

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 30 · prototype

```
FAssetImportInfo::FSourceFile::FSourceFile()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1291404"></a>

## FAssetImportInfo::FSourceFile::FSourceFile

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 32 · function

```
FAssetImportInfo::FSourceFile::FSourceFile(FString InRelativeFilename,const FDateTime & InTimestamp=0,const FMD5Hash & InFileHash=FMD5Hash (),const FString & InDisplayLabelName=FString ())
```

AST · строки 32–37

```
33 Инициализирует — : RelativeFilename(MoveTemp(InRelativeFilename)) , Timestamp(InTimestamp) , FileHash(InFileHash) , DisplayLabelName(InDisplayLabelName)
37 Пустое тело функции.
```

<a id="sym-1291405"></a>

## FAssetImportInfo::ToJson

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 53 · prototype

```
FString FAssetImportInfo::ToJson() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326255)

Комментарий исходника

```
Convert this import information to JSON
```

<a id="sym-1291406"></a>

## FAssetImportInfo::FromJson

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 56 · prototype

```
TOptional<FAssetImportInfo> FAssetImportInfo::FromJson(FString InJsonString)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326256)

Комментарий исходника

```
Attempt to parse an asset import structure from the specified json string.
```

<a id="sym-1291407"></a>

## FAssetImportInfo::Insert

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 59 · function

```
void FAssetImportInfo::Insert(const FSourceFile & InSourceFile)
```

Передаёт управление SourceFiles.Add с аргументами InSourceFile. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает SourceFiles.Add(InSourceFile)
```

<a id="sym-1291408"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnImportDataChanged,const FAssetImportInfo &,const class UAssetImportData *)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnImportDataChanged,const FAssetImportInfo &,const class UAssetImportData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1291409"></a>

## UAssetImportData::IsEditorOnly

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 77 · function

```
bool UAssetImportData::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1291410"></a>

## UAssetImportData::ScriptedAddFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 89 · prototype

```
void UAssetImportData::ScriptedAddFilename(const FString & InPath,int32 Index,FString SourceFileLabel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326254)

Комментарий исходника

```
Add or update a filename at the specified index. If the index is greater then the number of source file,
it will add empty filenames to fill up to the specified index. The timespan and MD5 will be computed.

@Param InPath: The filename we want to set at the specified index.
@Param Index: This specify the source file index in case you have many source file for an imported asset
@Param SourceFileLabel: Optional, can be empty string, the label we want to see in the UI when displaying the source file. (useful for multi source)
```

<a id="sym-1291411"></a>

## UAssetImportData::Update

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 113 · prototype

```
void UAssetImportData::Update(const FString & AbsoluteFilename,FMD5Hash * Md5Hash=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326261)

Комментарий исходника

```
Update this import data using the specified file. Called when an asset has been imported from a file.
```

<a id="sym-1291412"></a>

## UAssetImportData::Update

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 117 · prototype

```
void UAssetImportData::Update(const FString & AbsoluteFileName,const FMD5Hash PreComputedHash)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326262)

Комментарий исходника

```
Update this import data using the specified filename and Precomputed Hash.
```

<a id="sym-1291413"></a>

## UAssetImportData::UpdateFilenameOnly

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 121 · prototype

```
void UAssetImportData::UpdateFilenameOnly(const FString & InPath)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326257)

Комментарий исходника

```
Update this import data using the specified filename. Will not update the imported timestamp or MD5 (so we can update files when they move).
```

<a id="sym-1291414"></a>

## UAssetImportData::UpdateFilenameOnly

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 124 · prototype

```
void UAssetImportData::UpdateFilenameOnly(const FString & InPath,int32 Index)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326258)

Комментарий исходника

```
Update the filename at the specific specified index. Will not update the imported timestamp or MD5 (so we can update files when they move).
```

<a id="sym-1291415"></a>

## UAssetImportData::AddFileName

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 127 · prototype

```
void UAssetImportData::AddFileName(const FString & InPath,int32 Index,FString SourceFileLabel=FString ())
```

[Разбор связанной реализации](symbols-1327.md#sym-1326259)

Комментарий исходника

```
Add a filename at the specific index. Will update the imported timespan and MD5. It will also add in between with empty filenames
```

<a id="sym-1291416"></a>

## UAssetImportData::SetSourceFiles

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 130 · prototype

```
void UAssetImportData::SetSourceFiles(TArray<FAssetImportInfo::FSourceFile> && SourceFiles)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326260)

Комментарий исходника

```
Replace the source files with the one provided. The MD5 hashes will be computed if they aren't set
```

<a id="sym-1291417"></a>

## UAssetImportData::AppendAssetRegistryTags

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 134 · function

```
void UAssetImportData::AppendAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1291418"></a>

## UAssetImportData::AppendAssetRegistryTags

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 136 · function

```
void UAssetImportData::AppendAssetRegistryTags(FAssetRegistryTagsContext Context)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1291419"></a>

## UAssetImportData::K2_GetFirstFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 140 · prototype

```
FString UAssetImportData::K2_GetFirstFilename() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326263)

Комментарий исходника

```
Helper function to return the first filename stored in this data. The resulting filename will be absolute (ie, not relative to the asset).
```

<a id="sym-1291420"></a>

## UAssetImportData::GetFirstFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 142 · prototype

```
FString UAssetImportData::GetFirstFilename() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326264)

<a id="sym-1291421"></a>

## UAssetImportData::GetSourceData

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 145 · function

```
const FAssetImportInfo & UAssetImportData::GetSourceData() const
```

Границы Ctags · строки 145–145

```
145 Возвращает SourceData
```

<a id="sym-1291422"></a>

## UAssetImportData::K2_ExtractFilenames

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 150 · prototype

```
TArray<FString> UAssetImportData::K2_ExtractFilenames() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326265)

<a id="sym-1291423"></a>

## UAssetImportData::ExtractFilenames

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 152 · prototype

```
TArray<FString> UAssetImportData::ExtractFilenames() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326267)

<a id="sym-1291424"></a>

## UAssetImportData::ExtractFilenames

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 153 · prototype

```
void UAssetImportData::ExtractFilenames(TArray<FString> & AbsoluteFilenames) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326266)

<a id="sym-1291425"></a>

## UAssetImportData::ExtractDisplayLabels

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 155 · prototype

```
void UAssetImportData::ExtractDisplayLabels(TArray<FString> & FileDisplayLabels) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326268)

<a id="sym-1291426"></a>

## UAssetImportData::GetSourceFileCount

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 157 · function

```
int32 UAssetImportData::GetSourceFileCount() const
```

Возвращает результат SourceData.SourceFiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает SourceData.SourceFiles.Num()
```

<a id="sym-1291427"></a>

## UAssetImportData::ResolveImportFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 160 · prototype

```
FString UAssetImportData::ResolveImportFilename(const FString & InRelativePath,const UPackage * Outermost)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326272)

Комментарий исходника

```
Resolve a filename that is relative to either the specified package, BaseDir() or absolute
```

<a id="sym-1291428"></a>

## UAssetImportData::ResolveImportFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 161 · prototype

```
FString UAssetImportData::ResolveImportFilename(FStringView InRelativePath,FStringView OutermostPath)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326273)

<a id="sym-1291429"></a>

## UAssetImportData::SanitizeImportFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 164 · prototype

```
FString UAssetImportData::SanitizeImportFilename(const FString & InPath,const UPackage * Outermost)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326270)

Комментарий исходника

```
Convert an absolute import path so that it's relative to either this object's package, BaseDir() or leave it absolute
```

<a id="sym-1291430"></a>

## UAssetImportData::SanitizeImportFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 165 · prototype

```
FString UAssetImportData::SanitizeImportFilename(const FString & InPath,const FString & PackagePath)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326271)

<a id="sym-1291431"></a>

## UAssetImportData::ConvertAssetImportDataToNewOwner

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 173 · function

```
bool UAssetImportData::ConvertAssetImportDataToNewOwner(UObject * Owner)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–176

```
175 Возвращает false
```

<a id="sym-1291432"></a>

## UAssetImportData::PostLoad

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 179 · prototype

```
void UAssetImportData::PostLoad()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326276)

<a id="sym-1291433"></a>

## UAssetImportData::SanitizeImportFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 182 · prototype

```
FString UAssetImportData::SanitizeImportFilename(const FString & InPath) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326269)

Комментарий исходника

```
Convert an absolute import path so that it's relative to either this object's package, BaseDir() or leave it absolute
```

<a id="sym-1291434"></a>

## UAssetImportData::ResolveImportFilename

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 187 · prototype

```
FString UAssetImportData::ResolveImportFilename(const FString & InRelativePath) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326274)

Комментарий исходника

```
Resolve a filename that is relative to either this object's package, BaseDir() or absolute
```

<a id="sym-1291435"></a>

## UAssetImportData::Serialize

Source/Runtime/Engine/Classes/EditorFramework/AssetImportData.h, строка 190 · prototype

```
void UAssetImportData::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326275)

Комментарий исходника

```
Overridden serialize function to write out the underlying data as json
```

<a id="sym-1291436"></a>

## UThumbnailInfo::IsEditorOnly

Source/Runtime/Engine/Classes/EditorFramework/ThumbnailInfo.h, строка 19 · function

```
bool UThumbnailInfo::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1291437"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(ESetChannelActorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1291438"></a>

## UActorChannel::GetSkipRoleSwap

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 127 · function

```
bool UActorChannel::GetSkipRoleSwap() const
```

AST · строки 127–127

```
127 Возвращает !!bSkipRoleSwap
```

<a id="sym-1291439"></a>

## UActorChannel::SetSkipRoleSwap

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 128 · function

```
void UActorChannel::SetSkipRoleSwap(const bool bShouldSkip)
```

Выполняет присваивание bSkipRoleSwap из bShouldSkip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в bSkipRoleSwap значение bShouldSkip
```

<a id="sym-1291440"></a>

## UActorChannel::GetCreatedSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 144 · function

```
const TArray<TObjectPtr<UObject>> & UActorChannel::GetCreatedSubObjects() const
```

Границы Ctags с фрагментами · строки 144–149

```
146 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateSubObjects;
148 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291441"></a>

## UActorChannel::UActorChannel

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 160 · prototype

```
UActorChannel::UActorChannel(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1325.md#sym-1324446)

Комментарий исходника

```
Default constructor
```

<a id="sym-1291442"></a>

## UActorChannel::~UActorChannel

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 162 · prototype

```
UActorChannel::~UActorChannel()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324447)

<a id="sym-1291443"></a>

## UActorChannel::Init

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 168 · prototype

```
void UActorChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324501)

<a id="sym-1291444"></a>

## UActorChannel::SetClosingFlag

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 169 · prototype

```
void UActorChannel::SetClosingFlag()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324502)

<a id="sym-1291445"></a>

## UActorChannel::ReceivedBunch

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 170 · prototype

```
void UActorChannel::ReceivedBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324517)

<a id="sym-1291446"></a>

## UActorChannel::Tick

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 171 · prototype

```
void UActorChannel::Tick()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324513)

<a id="sym-1291447"></a>

## UActorChannel::CanStopTicking

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 172 · prototype

```
bool UActorChannel::CanStopTicking() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324514)

<a id="sym-1291448"></a>

## UActorChannel::ProcessBunch

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 174 · prototype

```
void UActorChannel::ProcessBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324519)

<a id="sym-1291449"></a>

## UActorChannel::ProcessQueuedBunches

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 175 · prototype

```
bool UActorChannel::ProcessQueuedBunches()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324516)

<a id="sym-1291450"></a>

## UActorChannel::ReceivedNak

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 177 · prototype

```
void UActorChannel::ReceivedNak(int32 NakPacketId)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324510)

<a id="sym-1291451"></a>

## UActorChannel::Close

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 178 · prototype

```
int64 UActorChannel::Close(EChannelCloseReason Reason)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324505)

<a id="sym-1291452"></a>

## UActorChannel::Describe

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 179 · prototype

```
FString UActorChannel::Describe()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324539)

<a id="sym-1291453"></a>

## UActorChannel::BreakAndReleaseReferences

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 182 · prototype

```
void UActorChannel::BreakAndReleaseReferences()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324504)

Комментарий исходника

```
Release any references this channel is holding to UObjects and object replicators and mark it as broken.
```

<a id="sym-1291454"></a>

## UActorChannel::ReleaseReferences

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 184 · prototype

```
void UActorChannel::ReleaseReferences(bool bKeepReplicators)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324503)

<a id="sym-1291455"></a>

## UActorChannel::GetActor

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 187 · function

```
AActor * UActorChannel::GetActor() const
```

AST · строки 187–187

```
187 Возвращает Actor
```

<a id="sym-1291456"></a>

## UActorChannel::ReplicateActor

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 190 · prototype

```
int64 UActorChannel::ReplicateActor()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324523)

Комментарий исходника

```
Replicate this channel's actor differences. Returns how many bits were replicated (does not include non-bunch packet overhead)
```

<a id="sym-1291457"></a>

## UActorChannel::IsActorReadyForReplication

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 193 · prototype

```
bool UActorChannel::IsActorReadyForReplication() const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324543)

Комментарий исходника

```
Tells if the actor is ready to be replicated since he is BeginPlay or inside BeginPlay
```

<a id="sym-1291458"></a>

## UActorChannel::SetChannelActor

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 200 · prototype

```
void UActorChannel::SetChannelActor(AActor * InActor,ESetChannelActorFlags Flags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324511)

Комментарий исходника

```
Set this channel's actor to the given actor.
It's expected that InActor is either null (releasing the channel's reference) or
a valid actor that is not PendingKill or PendingKillPending.
```

<a id="sym-1291459"></a>

## UActorChannel::NotifyActorChannelOpen

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 202 · prototype

```
void UActorChannel::NotifyActorChannelOpen(AActor * InActor,FInBunch & InBunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324512)

<a id="sym-1291460"></a>

## UActorChannel::AppendExportBunches

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 206 · prototype

```
void UActorChannel::AppendExportBunches(TArray<FOutBunch * > & OutExportBunches)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324448)

Комментарий исходника

```
Append any export bunches
```

<a id="sym-1291461"></a>

## UActorChannel::GetAdditionalRequiredBunches

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 209 · prototype

```
TArray<FOutBunch * > UActorChannel::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324449)

Комментарий исходника

```
Returns any additional bunches (such as exports) needed by the passed-in OutgoingBunch
```

<a id="sym-1291462"></a>

## UActorChannel::AppendMustBeMappedGuids

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 212 · prototype

```
void UActorChannel::AppendMustBeMappedGuids(FOutBunch * Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324450)

Комментарий исходника

```
Append any "must be mapped" guids to front of bunch. These are guids that the client will wait on before processing this bunch.
```

<a id="sym-1291463"></a>

## UActorChannel::Serialize

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 214 · prototype

```
void UActorChannel::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324541)

<a id="sym-1291464"></a>

## UActorChannel::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 216 · prototype

```
void UActorChannel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324540)

<a id="sym-1291465"></a>

## UActorChannel::QueueRemoteFunctionBunch

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 219 · prototype

```
void UActorChannel::QueueRemoteFunctionBunch(UObject * CallTarget,UFunction * Func,FOutBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324544)

Комментарий исходника

```
Queue a function bunch for this channel to be sent on the next property update.
```

<a id="sym-1291466"></a>

## UActorChannel::PrepareForRemoteFunction

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 222 · prototype

```
void UActorChannel::PrepareForRemoteFunction(UObject * TargetObj)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324542)

Комментарий исходника

```
If not queueing the RPC, prepare the channel for replicating the call.
```

<a id="sym-1291467"></a>

## UActorChannel::ReadyForDormancy

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 225 · prototype

```
bool UActorChannel::ReadyForDormancy(bool debug=false)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324546)

Комментарий исходника

```
Returns true if channel is ready to go dormant (e.g., all outstanding property updates have been ACK'd)
```

<a id="sym-1291468"></a>

## UActorChannel::StartBecomingDormant

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 228 · prototype

```
void UActorChannel::StartBecomingDormant()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324547)

Комментарий исходника

```
Puts the channel in a state to start becoming dormant. It will not become dormant until ReadyForDormancy returns true in Tick
```

<a id="sym-1291469"></a>

## UActorChannel::CleanupReplicators

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 231 · prototype

```
void UActorChannel::CleanupReplicators(const bool bKeepReplicators=false)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324506)

Комментарий исходника

```
Cleans up replicators and clears references to the actor class this channel was associated with.
```

<a id="sym-1291470"></a>

## UActorChannel::WriteContentBlockHeader

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 234 · prototype

```
void UActorChannel::WriteContentBlockHeader(UObject * Obj,FNetBitWriter & Bunch,const bool bHasRepLayout)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324548)

Комментарий исходника

```
Writes the header for a content block of properties / RPCs for the given object (either the actor a subobject of the actor)
```

<a id="sym-1291471"></a>

## UActorChannel::WriteContentBlockForSubObjectDelete

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 238 · prototype

```
void UActorChannel::WriteContentBlockForSubObjectDelete(FOutBunch & Bunch,FNetworkGUID & GuidToDelete)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324549)

Комментарий исходника

```
Writes the header for a content block specifically for deleting sub-objects
```

<a id="sym-1291472"></a>

## UActorChannel::WriteContentBlockPayload

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 241 · prototype

```
int32 UActorChannel::WriteContentBlockPayload(UObject * Obj,FNetBitWriter & Bunch,const bool bHasRepLayout,FNetBitWriter & Payload)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324551)

Комментарий исходника

```
Writes header and payload of content block
```

<a id="sym-1291473"></a>

## UActorChannel::ReadContentBlockHeader

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 244 · prototype

```
UObject * UActorChannel::ReadContentBlockHeader(FInBunch & Bunch,bool & bObjectDeleted,bool & bOutHasRepLayout)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324552)

Комментарий исходника

```
Reads the header of the content block and instantiates the subobject if necessary
```

<a id="sym-1291474"></a>

## UActorChannel::ReadContentBlockPayload

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 247 · prototype

```
UObject * UActorChannel::ReadContentBlockPayload(FInBunch & Bunch,FNetBitReader & OutPayload,bool & bOutHasRepLayout)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324553)

Комментарий исходника

```
Reads content block header and payload
```

<a id="sym-1291475"></a>

## UActorChannel::WriteFieldHeaderAndPayload

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 250 · prototype

```
int32 UActorChannel::WriteFieldHeaderAndPayload(FNetBitWriter & Bunch,const FClassNetCache * ClassCache,const FFieldNetCache * FieldCache,FNetFieldExportGroup * NetFieldExportGroup,FNetBitWriter & Payload,bool bIgnoreInternalAck=false)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324554)

Комментарий исходника

```
Writes property/function header and data blob to network stream
```

<a id="sym-1291476"></a>

## UActorChannel::ReadFieldHeaderAndPayload

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 253 · prototype

```
bool UActorChannel::ReadFieldHeaderAndPayload(UObject * Object,const FClassNetCache * ClassCache,FNetFieldExportGroup * NetFieldExportGroup,FNetBitReader & Bunch,const FFieldNetCache ** OutField,FNetBitReader & OutPayload) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324555)

Комментарий исходника

```
Reads property/function header and data blob from network stream
```

<a id="sym-1291477"></a>

## UActorChannel::GetNetFieldExportGroupForClassNetCache

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 256 · prototype

```
FNetFieldExportGroup * UActorChannel::GetNetFieldExportGroupForClassNetCache(UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324557)

Комментарий исходника

```
Finds the net field export group for a class net cache, if not found, creates one
```

<a id="sym-1291478"></a>

## UActorChannel::GetOrCreateNetFieldExportGroupForClassNetCache

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 259 · prototype

```
FNetFieldExportGroup * UActorChannel::GetOrCreateNetFieldExportGroupForClassNetCache(const UObject * Object)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324556)

Комментарий исходника

```
Finds (or creates) the net field export group for a class net cache, if not found, creates one
```

<a id="sym-1291479"></a>

## UActorChannel::GetActorReplicationData

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 262 · prototype

```
FObjectReplicator & UActorChannel::GetActorReplicationData()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324558)

Комментарий исходника

```
Returns the replicator for the actor associated with this channel. Guaranteed to exist.
```

<a id="sym-1291480"></a>

## UActorChannel::SetCurrentSubObjectOwner

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 314 · prototype

```
void UActorChannel::SetCurrentSubObjectOwner(AActor * SubObjectOwner)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324529)

Комментарий исходника

```
Sets the owner of the next replicated subobjects that will be passed to ReplicateSubObject.
The ActorComponent version will choose not to replicate the future subobjects if the component opted to use the registered list.
```

<a id="sym-1291481"></a>

## UActorChannel::SetCurrentSubObjectOwner

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 315 · prototype

```
void UActorChannel::SetCurrentSubObjectOwner(UActorComponent * SubObjectOwner)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324530)

<a id="sym-1291482"></a>

## UActorChannel::CanIgnoreDeprecatedReplicateSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 319 · prototype

```
bool UActorChannel::CanIgnoreDeprecatedReplicateSubObjects()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324531)

Комментарий исходника

```
Only returns true when calling ReplicateSubobjects() while we are trying to detect bad usage of the legacy function.
```

<a id="sym-1291483"></a>

## UActorChannel::ReplicateSubobject

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 323 · prototype

```
bool UActorChannel::ReplicateSubobject(UObject * Obj,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324532)

Комментарий исходника

```
Replicates given subobject on this actor channel
```

<a id="sym-1291484"></a>

## UActorChannel::ReplicateSubobject

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 326 · prototype

```
bool UActorChannel::ReplicateSubobject(UActorComponent * ActorChannel,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324535)

Комментарий исходника

```
Replicates an ActorComponent subobject. Used to catch ActorChannels who are using the registration list while their Owner is not flagged to use it
```

<a id="sym-1291485"></a>

## UActorChannel::ReplicateSubobjectCustom

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 329 · function

```
bool UActorChannel::ReplicateSubobjectCustom(UObject * Obj,FOutBunch & Bunch,const FReplicationFlags & RepFlags)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 329–329

```
329 Возвращает true
```

<a id="sym-1291486"></a>

## UActorChannel::ReplicateSubobjectList

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 334 · function

```
bool UActorChannel::ReplicateSubobjectList(TArray<Type * > & ObjectList,FOutBunch & Bunch,const FReplicationFlags & RepFlags)
```

AST · строки 334–344

```
336 Объявляет — bool WroteSomething = false;
337 Цикл — for (auto It = ObjectList.CreateIterator(); It; ++It)
339   Объявляет — Type* Obj = *It;
340   Обновляет WroteSomething операцией |= с ReplicateSubobject(Obj, Bunch, RepFlags)
343 Возвращает WroteSomething
```

<a id="sym-1291487"></a>

## UActorChannel::SetForcedSerializeFromRPC

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 346 · function

```
void UActorChannel::SetForcedSerializeFromRPC(bool bInFromRPC)
```

Выполняет присваивание bIsForcedSerializeFromRPC из bInFromRPC. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–346

```
346 Записывает в bIsForcedSerializeFromRPC значение bInFromRPC
```

<a id="sym-1291488"></a>

## UActorChannel::FPacketRepKeyInfo::FPacketRepKeyInfo

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 354 · function

```
UActorChannel::FPacketRepKeyInfo::FPacketRepKeyInfo()
```

AST · строки 354–354

```
354 Инициализирует — : PacketID(INDEX_NONE)
354 Пустое тело функции.
```

<a id="sym-1291489"></a>

## UActorChannel::KeyNeedsToReplicate

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 371 · prototype

```
bool UActorChannel::KeyNeedsToReplicate(int32 ObjID,int32 RepKey)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324565)

Комментарий исходника

```
Returns true if the given ObjID is not up to date with RepKey
this implicitly 'writes' the RepKey to the current out bunch.
```

<a id="sym-1291490"></a>

## UActorChannel::AddedToChannelPool

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 376 · prototype

```
void UActorChannel::AddedToChannelPool()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324566)

<a id="sym-1291491"></a>

## UActorChannel::CanSubObjectReplicateToClient

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 378 · prototype

```
bool UActorChannel::CanSubObjectReplicateToClient(const APlayerController * PlayerController,ELifetimeCondition NetCondition,FObjectKey SubObjectKey,const TStaticBitArray<COND_Max> & ConditionMap,const UE::Net::FNetConditionGroupManager & ConditionGroupManager)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324527)

<a id="sym-1291492"></a>

## UActorChannel::FindReplicator

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 388 · prototype

```
TSharedRef<FObjectReplicator> * UActorChannel::FindReplicator(UObject * Obj)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324559)

Комментарий исходника

```
Attempts to find a valid, non-dormant replicator for the given object.
```

<a id="sym-1291493"></a>

## UActorChannel::FindReplicator

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 399 · prototype

```
TSharedRef<FObjectReplicator> * UActorChannel::FindReplicator(UObject * Obj,bool * bOutFoundInvalid)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324560)

Комментарий исходника

```
Attempts to find a valid, non-dormant replicator for the given object.

@param Obj				The object whose replicator to find.
@param bOutFoundInvalid	Indicates we found a replicator, but it was invalid.

@return A replicator, if one was found.
```

<a id="sym-1291494"></a>

## UActorChannel::CreateReplicator

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 404 · prototype

```
TSharedRef<FObjectReplicator> & UActorChannel::CreateReplicator(UObject * Obj)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324561)

Комментарий исходника

```
Creates a new object replicator or reuses a replicator if it was stored for dormancy in the Connection.
```

<a id="sym-1291495"></a>

## UActorChannel::CreateReplicator

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 420 · prototype

```
TSharedRef<FObjectReplicator> & UActorChannel::CreateReplicator(UObject * Obj,bool bCheckDormantReplicators)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324562)

Комментарий исходника

```
Creates a new object replicator.

This will replace any existing entries in the ReplicatorMap, so this should
always be preceeded by a call to FindReplicator.

@param Obj						The object to create a replicator for.
@param bCheckDormantReplicators	When true, we will search the DormantReplicator map before actually
									creating a new replicator. Even in this case, we will treat the
									replicator as newly created.

@return The newly created replicator.
```

<a id="sym-1291496"></a>

## UActorChannel::FindOrCreateReplicator

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 430 · prototype

```
TSharedRef<FObjectReplicator> & UActorChannel::FindOrCreateReplicator(UObject * Obj,bool * bOutCreated=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324563)

Комментарий исходника

```
Convenience method for finding a replicator, and creating one if necessary, all at once.

@param Obj			The object to find / create a replicator for.
@param bOutCreated	Whether or not the replicator was found or created.

@return The found or created replicator.
```

<a id="sym-1291497"></a>

## UActorChannel::ObjectHasReplicator

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 432 · prototype

```
bool UActorChannel::ObjectHasReplicator(const TWeakObjectPtr<UObject> & Obj) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324564)

<a id="sym-1291498"></a>

## UActorChannel::MoveMappedObjectToUnmapped

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 435 · prototype

```
void UActorChannel::MoveMappedObjectToUnmapped(const UObject * Object)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324507)

Комментарий исходника

```
Unmap all references to this object, so that if later we receive this object again, we can remap the original references
```

<a id="sym-1291499"></a>

## UActorChannel::DestroyActorAndComponents

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 437 · prototype

```
void UActorChannel::DestroyActorAndComponents(EChannelCloseReason Reason=EChannelCloseReason::Destroyed)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324508)

<a id="sym-1291500"></a>

## UActorChannel::CleanUp

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 439 · prototype

```
bool UActorChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324509)

<a id="sym-1291501"></a>

## UActorChannel::BecomeDormant

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 442 · prototype

```
void UActorChannel::BecomeDormant()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324545)

Комментарий исходника

```
Closes the actor channel but with a 'dormant' flag set so it can be reopened
```

<a id="sym-1291502"></a>

## UActorChannel::DoSubObjectReplication

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 445 · prototype

```
bool UActorChannel::DoSubObjectReplication(FOutBunch & Bunch,FReplicationFlags & OutRepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324524)

Комментарий исходника

```
Handle the replication of subobjects for this actor. Returns true if data was written into the Bunch.
```

<a id="sym-1291503"></a>

## UActorChannel::WriteContentBlockForSubObjectDelete

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 455 · prototype

```
void UActorChannel::WriteContentBlockForSubObjectDelete(FOutBunch & Bunch,FNetworkGUID & GuidToDelete,ESubObjectDeleteFlag DeleteFlag)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324550)

Комментарий исходника

```
Writes the header for a content block specifically for deleting sub-objects
```

<a id="sym-1291504"></a>

## UActorChannel::ToString

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 457 · prototype

```
const TCHAR * UActorChannel::ToString(UActorChannel::ESubObjectDeleteFlag DeleteFlag)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324568)

<a id="sym-1291505"></a>

## UActorChannel::ReplicateRegisteredSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 462 · prototype

```
bool UActorChannel::ReplicateRegisteredSubObjects(FOutBunch & Bunch,FReplicationFlags RepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324528)

Комментарий исходника

```
Replicate Subobjects using the actor's registered list and its replicated actor component list
```

<a id="sym-1291506"></a>

## UActorChannel::WriteSubObjectInBunch

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 465 · prototype

```
bool UActorChannel::WriteSubObjectInBunch(UObject * Obj,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324567)

Комментарий исходника

```
Write the replicated bits into the bunch data
```

<a id="sym-1291507"></a>

## UActorChannel::WriteComponentSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 468 · prototype

```
bool UActorChannel::WriteComponentSubObjects(UActorComponent * Component,FOutBunch & Bunch,FReplicationFlags RepFlags,const TStaticBitArray<COND_Max> & ConditionMap)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324536)

Комментарий исходника

```
Find the replicated subobjects of the component and write them into the bunch
```

<a id="sym-1291508"></a>

## UActorChannel::WriteSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 471 · prototype

```
bool UActorChannel::WriteSubObjects(UObject * SubObjectOwner,const UE::Net::FSubObjectRegistry & SubObjectList,FOutBunch & Bunch,FReplicationFlags RepFlags,const TStaticBitArray<COND_Max> & ConditionMap)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324537)

Комментарий исходника

```
Replicate a list of subobjects
```

<a id="sym-1291509"></a>

## UActorChannel::ValidateReplicatedSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 473 · prototype

```
bool UActorChannel::ValidateReplicatedSubObjects()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324538)

<a id="sym-1291510"></a>

## UActorChannel::TestLegacyReplicateSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 475 · prototype

```
void UActorChannel::TestLegacyReplicateSubObjects(UActorComponent * ReplicatedComponent,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324534)

<a id="sym-1291511"></a>

## UActorChannel::TestLegacyReplicateSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 476 · prototype

```
void UActorChannel::TestLegacyReplicateSubObjects(FOutBunch & Bunch,FReplicationFlags RepFlags)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324533)

<a id="sym-1291512"></a>

## UActorChannel::UpdateDeletedSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 478 · prototype

```
bool UActorChannel::UpdateDeletedSubObjects(FOutBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324525)

<a id="sym-1291513"></a>

## UActorChannel::GetCreatedSubObjects

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 480 · function

```
TArray<TObjectPtr<UObject>> & UActorChannel::GetCreatedSubObjects()
```

Границы Ctags с фрагментами · строки 480–485

```
482 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateSubObjects;
484 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291514"></a>

## UActorChannel::ShouldProcessAllQueuedBunches

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 488 · prototype

```
bool UActorChannel::ShouldProcessAllQueuedBunches(float CurrentTimeSeconds)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324515)

Комментарий исходника

```
Used internally by ProcessQueuedBunches to check time limits
```

<a id="sym-1291515"></a>

## UActorChannel::ProcessBunchInternal

Source/Runtime/Engine/Classes/Engine/ActorChannel.h, строка 491 · prototype

```
void UActorChannel::ProcessBunchInternal(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324518)

Комментарий исходника

```
Handles the internal logic for processing bunches
```

<a id="sym-1291516"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 36 · prototype

```
FActorInstanceHandle::FActorInstanceHandle()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1291517"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 38 · prototype

```
FActorInstanceHandle::FActorInstanceHandle(AActor * InActor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326524)

<a id="sym-1291518"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 39 · prototype

```
FActorInstanceHandle::FActorInstanceHandle(const UPrimitiveComponent * RelevantComponent,int32 CollisionInstanceIndex)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326525)

<a id="sym-1291519"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 40 · prototype

```
FActorInstanceHandle::FActorInstanceHandle(AActor * InActor,const UPrimitiveComponent * RelevantComponent,int32 CollisionInstanceIndex)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326526)

<a id="sym-1291520"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 41 · prototype

```
FActorInstanceHandle::FActorInstanceHandle(FActorInstanceManagerInterface InManagerInterface,int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326527)

<a id="sym-1291521"></a>

## FActorInstanceHandle::FActorInstanceHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 42 · prototype

```
FActorInstanceHandle::FActorInstanceHandle(const FActorInstanceHandle & Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326528)

<a id="sym-1291522"></a>

## FActorInstanceHandle::MakeDehydratedActorHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 48 · prototype

```
FActorInstanceHandle FActorInstanceHandle::MakeDehydratedActorHandle(UObject & Manager,int32 InInstanceIndex)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326529)

Комментарий исходника

```
A path dedicated to creation of handles while converting actor to a dehydrated representation. This path ensures
an actor won't be spawned as a side effect of looking for the actor given Manager/Index represents
```

<a id="sym-1291523"></a>

## FActorInstanceHandle::MakeActorHandleToResolve

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 54 · prototype

```
FActorInstanceHandle FActorInstanceHandle::MakeActorHandleToResolve(const TWeakObjectPtr<UPrimitiveComponent> & WeakComponent,int32 CollisionInstanceIndex)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326530)

Комментарий исходника

```
A path dedicated to creation of handles from any threads.
This path marks the handle as need resolving once it gets accessed from the game thread.
```

<a id="sym-1291524"></a>

## FActorInstanceHandle::IsValid

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 56 · prototype

```
bool FActorInstanceHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326532)

<a id="sym-1291525"></a>

## FActorInstanceHandle::IsUnresolvedDehydratedActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 59 · prototype

```
bool FActorInstanceHandle::IsUnresolvedDehydratedActor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326533)

<a id="sym-1291526"></a>

## FActorInstanceHandle::DoesRepresentClass

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 61 · prototype

```
bool FActorInstanceHandle::DoesRepresentClass(const UClass * OtherClass) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326534)

<a id="sym-1291527"></a>

## FActorInstanceHandle::DoesRepresent

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 64 · prototype

```
bool FActorInstanceHandle::DoesRepresent() const
```

[Разбор связанной реализации](symbols-1292.md#sym-1291556)

<a id="sym-1291528"></a>

## FActorInstanceHandle::GetRepresentedClass

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 66 · prototype

```
UClass * FActorInstanceHandle::GetRepresentedClass() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326535)

<a id="sym-1291529"></a>

## FActorInstanceHandle::GetLevel

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 67 · prototype

```
ULevel * FActorInstanceHandle::GetLevel() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326536)

<a id="sym-1291530"></a>

## FActorInstanceHandle::GetLocation

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 68 · prototype

```
FVector FActorInstanceHandle::GetLocation() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326537)

<a id="sym-1291531"></a>

## FActorInstanceHandle::GetRotation

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 69 · prototype

```
FRotator FActorInstanceHandle::GetRotation() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326538)

<a id="sym-1291532"></a>

## FActorInstanceHandle::GetTransform

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 70 · prototype

```
FTransform FActorInstanceHandle::GetTransform() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326539)

<a id="sym-1291533"></a>

## FActorInstanceHandle::GetFName

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 72 · prototype

```
FName FActorInstanceHandle::GetFName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326540)

<a id="sym-1291534"></a>

## FActorInstanceHandle::GetName

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 73 · prototype

```
FString FActorInstanceHandle::GetName() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326541)

<a id="sym-1291535"></a>

## FActorInstanceHandle::GetManagingActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 76 · prototype

```
AActor * FActorInstanceHandle::GetManagingActor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326542)

Комментарий исходника

```
If this handle has a valid actor, return it; otherwise return the actor responsible for managing the instances.
```

<a id="sym-1291536"></a>

## FActorInstanceHandle::GetRootComponent

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 79 · prototype

```
USceneComponent * FActorInstanceHandle::GetRootComponent() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326543)

Комментарий исходника

```
Returns either the actor's root component or the root component for the manager associated with the handle
```

<a id="sym-1291537"></a>

## FActorInstanceHandle::FetchActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 82 · prototype

```
AActor * FActorInstanceHandle::FetchActor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326544)

Комментарий исходника

```
Returns the actor specified by this handle. This may require loading and creating the actor object.
```

<a id="sym-1291538"></a>

## FActorInstanceHandle::FetchActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 85 · prototype

```
T * FActorInstanceHandle::FetchActor() const
```

[Разбор связанной реализации](symbols-1292.md#sym-1291557)

<a id="sym-1291539"></a>

## FActorInstanceHandle::GetCachedActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 87 · prototype

```
AActor * FActorInstanceHandle::GetCachedActor() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326548)

<a id="sym-1291540"></a>

## FActorInstanceHandle::SetCachedActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 88 · prototype

```
void FActorInstanceHandle::SetCachedActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326549)

<a id="sym-1291541"></a>

## FActorInstanceHandle::GetInstanceIndex

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 91 · function

```
int32 FActorInstanceHandle::GetInstanceIndex() const
```

AST · строки 91–91

```
91 Возвращает InstanceIndex
```

<a id="sym-1291542"></a>

## FActorInstanceHandle::operator =

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 93 · prototype

```
FActorInstanceHandle & FActorInstanceHandle::operator =(const FActorInstanceHandle & Other)
```

Явное объявление · строки 93–93

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1291543"></a>

## FActorInstanceHandle::operator =

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 94 · prototype

```
FActorInstanceHandle & FActorInstanceHandle::operator =(FActorInstanceHandle && Other)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1291544"></a>

## FActorInstanceHandle::operator =

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 95 · prototype

```
FActorInstanceHandle & FActorInstanceHandle::operator =(AActor * OtherActor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326550)

<a id="sym-1291545"></a>

## FActorInstanceHandle::operator ==

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 97 · prototype

```
bool FActorInstanceHandle::operator ==(const FActorInstanceHandle & Other) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326551)

<a id="sym-1291546"></a>

## FActorInstanceHandle::operator !=

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 98 · prototype

```
bool FActorInstanceHandle::operator !=(const FActorInstanceHandle & Other) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326552)

<a id="sym-1291547"></a>

## FActorInstanceHandle::operator ==

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 100 · prototype

```
bool FActorInstanceHandle::operator ==(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326553)

<a id="sym-1291548"></a>

## FActorInstanceHandle::operator !=

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 101 · prototype

```
bool FActorInstanceHandle::operator !=(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326554)

<a id="sym-1291549"></a>

## FActorInstanceHandle::operator bool

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 103 · function

```
FActorInstanceHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–103

```
103 Возвращает IsValid()
```

<a id="sym-1291550"></a>

## FActorInstanceHandle::GetManagerInterface

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 109 · function

```
FActorInstanceManagerInterface FActorInstanceHandle::GetManagerInterface() const
```

AST · строки 109–109

```
109 Возвращает ManagerInterface
```

<a id="sym-1291551"></a>

## FActorInstanceHandle::GetManager

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 112 · function

```
T * FActorInstanceHandle::GetManager() const
```

AST · строки 112–115

```
114 Возвращает Cast<T>(ManagerInterface.GetObject())
```

<a id="sym-1291552"></a>

## FActorInstanceHandle::GetActorAsUObject

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 124 · prototype

```
UObject * FActorInstanceHandle::GetActorAsUObject()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326545)

Комментарий исходника

```
helper functions that let us treat the actor pointer as a UObject in templated functions
these do NOT fetch the actor so they will return nullptr if we don't have a full actor representation
```

<a id="sym-1291553"></a>

## FActorInstanceHandle::GetActorAsUObject

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 125 · prototype

```
const UObject * FActorInstanceHandle::GetActorAsUObject() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326546)

<a id="sym-1291554"></a>

## FActorInstanceHandle::IsActorValid

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 128 · prototype

```
bool FActorInstanceHandle::IsActorValid() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326547)

Комментарий исходника

```
Returns true if Actor is not null and not pending kill
```

<a id="sym-1291555"></a>

## FActorInstanceHandle::ResolveHandle

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 130 · prototype

```
void FActorInstanceHandle::ResolveHandle() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326531)

<a id="sym-1291556"></a>

## FActorInstanceHandle::DoesRepresent

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 163 · function

```
bool FActorInstanceHandle::DoesRepresent() const
```

AST · строки 163–177

```
165 Если (const UClass* RepresentedClass = GetRepresentedClass())
167   Если (TIsIInterface<T>::Value)
169     Возвращает RepresentedClass->ImplementsInterface(T::UClassType::StaticClass())
171   Иначе
173     Возвращает RepresentedClass->IsChildOf(T::StaticClass())
176 Возвращает false
```

<a id="sym-1291557"></a>

## FActorInstanceHandle::FetchActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceHandle.h, строка 180 · function

```
T * FActorInstanceHandle::FetchActor() const
```

AST · строки 180–187

```
182 Если (DoesRepresent<T>())
184   Возвращает CastChecked<T>(FetchActor(), ECastCheckedType::NullAllowed)
186 Возвращает nullptr
```

<a id="sym-1291558"></a>

## IActorInstanceManagerInterface::ConvertCollisionIndexToInstanceIndex

Source/Runtime/Engine/Classes/Engine/ActorInstanceManagerInterface.h, строка 29 · prototype

```
int32 IActorInstanceManagerInterface::ConvertCollisionIndexToInstanceIndex(int32 InIndex,const UPrimitiveComponent * RelevantComponent) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1291559"></a>

## IActorInstanceManagerInterface::FindActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceManagerInterface.h, строка 32 · prototype

```
AActor * IActorInstanceManagerInterface::FindActor(const FActorInstanceHandle & Handle)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1291560"></a>

## IActorInstanceManagerInterface::FindOrCreateActor

Source/Runtime/Engine/Classes/Engine/ActorInstanceManagerInterface.h, строка 35 · prototype

```
AActor * IActorInstanceManagerInterface::FindOrCreateActor(const FActorInstanceHandle & Handle)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1291561"></a>

## IActorInstanceManagerInterface::GetRepresentedClass

Source/Runtime/Engine/Classes/Engine/ActorInstanceManagerInterface.h, строка 38 · prototype

```
UClass * IActorInstanceManagerInterface::GetRepresentedClass(int32 InstanceIndex) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1291562"></a>

## IActorInstanceManagerInterface::GetLevelForInstance

Source/Runtime/Engine/Classes/Engine/ActorInstanceManagerInterface.h, строка 41 · prototype

```
ULevel * IActorInstanceManagerInterface::GetLevelForInstance(int32 InstanceIndex) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1291563"></a>

## IActorInstanceManagerInterface::GetTransform

Source/Runtime/Engine/Classes/Engine/ActorInstanceManagerInterface.h, строка 44 · prototype

```
FTransform IActorInstanceManagerInterface::GetTransform(const FActorInstanceHandle & Handle) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1291564"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAssetManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1291565"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 33 · prototype

```
DECLARE_DELEGATE_TwoParams(FAssetManagerAcquireResourceDelegateEx,bool,const TArray<int32> &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FAssetManagerAcquireResourceDelegateEx,bool,const TArray<int32> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1291566"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 36 · prototype

```
DECLARE_DELEGATE_OneParam(FAssetManagerAcquireResourceDelegate,bool)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FAssetManagerAcquireResourceDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1291567"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 39 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAddedAssetSearchRoot,const FString &)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddedAssetSearchRoot,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1291568"></a>

## FAssetManagerDownloadParams::operator ==

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 53 · prototype

```
bool FAssetManagerDownloadParams::operator ==(const FAssetManagerDownloadParams & Right) const
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1291569"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 76 · prototype

```
ENUM_CLASS_FLAGS(EUpdateManagementDatabaseFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1291570"></a>

## UAssetManager::UAssetManager

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 89 · prototype

```
UAssetManager::UAssetManager()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316710)

Комментарий исходника

```
Constructor
```

<a id="sym-1291571"></a>

## UAssetManager::IsValid

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 92 · prototype

```
bool UAssetManager::IsValid()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316715)

<a id="sym-1291572"></a>

## UAssetManager::IsInitialized

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 94 · prototype

```
bool UAssetManager::IsInitialized()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316716)

Комментарий исходника

```
Returns true if the global singleton AssetManager has been constructed.
```

<a id="sym-1291573"></a>

## UAssetManager::Get

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 97 · prototype

```
UAssetManager & UAssetManager::Get()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316717)

Комментарий исходника

```
Returns the current AssetManager object
```

<a id="sym-1291574"></a>

## UAssetManager::GetIfValid

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 100 · prototype

```
UAssetManager * UAssetManager::GetIfValid()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316718)

<a id="sym-1291575"></a>

## UAssetManager::GetIfInitialized

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 102 · prototype

```
UAssetManager * UAssetManager::GetIfInitialized()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316719)

Комментарий исходника

```
Returns the current global singleton AssetManager if it has been constructed, null otherwise
```

<a id="sym-1291576"></a>

## UAssetManager::GetStreamableManager

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 105 · function

```
FStreamableManager & UAssetManager::GetStreamableManager()
```

Границы Ctags · строки 105–105

```
105 Возвращает Get().StreamableManager
```

<a id="sym-1291577"></a>

## UAssetManager::GetEncryptionKeyAssetTagName

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 129 · prototype

```
FName UAssetManager::GetEncryptionKeyAssetTagName()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316829)

Комментарий исходника

```
Get the asset registry tag name for encryption key data
```

<a id="sym-1291578"></a>

## UAssetManager::CreatePrimaryAssetIdFromChunkId

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 132 · prototype

```
FPrimaryAssetId UAssetManager::CreatePrimaryAssetIdFromChunkId(int32 ChunkId)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316720)

Комментарий исходника

```
Creates a PrimaryAssetId from a chunk id
```

<a id="sym-1291579"></a>

## UAssetManager::ExtractChunkIdFromPrimaryAssetId

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 135 · prototype

```
int32 UAssetManager::ExtractChunkIdFromPrimaryAssetId(const FPrimaryAssetId & PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316721)

Комментарий исходника

```
Extracts a chunk id from a primary asset id, returns INDEX_NONE if it is not PackageChunkType
```

<a id="sym-1291580"></a>

## UAssetManager::ScanPathsForPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 151 · prototype

```
int32 UAssetManager::ScanPathsForPrimaryAssets(FPrimaryAssetType PrimaryAssetType,const TArray<FString> & Paths,UClass * BaseClass,bool bHasBlueprintClasses,bool bIsEditorOnly=false,bool bForceSynchronousScan=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316732)

Комментарий исходника

```
Scans a list of paths and reads asset data for all primary assets of a specific type.
If done in the editor it will load the data off disk, in cooked games it will load out of the asset registry cache

@param PrimaryAssetType	Type of asset to look for. If the scanned asset matches GetPrimaryAssetType with this it will be added to directory
@param Paths				List of file system paths to scan
@param BaseClass			Base class of all loaded assets, if the scanned asset isn't a child of this class it will be skipped
@param bHasBlueprintClasses	If true, the assets are blueprints that subclass BaseClass. If false they are base UObject assets
@param bIsEditorOnly		If true, assets will only be scanned in editor builds, and will not be stored into the asset registry
@param bForceSynchronousScan If true will scan the disk synchronously, otherwise will wait for asset registry scan to complete
@return					Number of primary assets found
```

<a id="sym-1291581"></a>

## UAssetManager::ScanPathForPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 154 · prototype

```
int32 UAssetManager::ScanPathForPrimaryAssets(FPrimaryAssetType PrimaryAssetType,const FString & Path,UClass * BaseClass,bool bHasBlueprintClasses,bool bIsEditorOnly=false,bool bForceSynchronousScan=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316746)

Комментарий исходника

```
Single path wrapper
```

<a id="sym-1291582"></a>

## UAssetManager::PushBulkScanning

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 157 · prototype

```
void UAssetManager::PushBulkScanning()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316734)

Комментарий исходника

```
Call before many calls to ScanPaths to improve load performance. Match each call with PopBulkScanning().
```

<a id="sym-1291583"></a>

## UAssetManager::PopBulkScanning

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 158 · prototype

```
void UAssetManager::PopBulkScanning()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316735)

<a id="sym-1291584"></a>

## UAssetManager::RemoveScanPathsForPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 169 · prototype

```
void UAssetManager::RemoveScanPathsForPrimaryAssets(FPrimaryAssetType PrimaryAssetType,const TArray<FString> & Paths,UClass * BaseClass,bool bHasBlueprintClasses,bool bIsEditorOnly=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316736)

Комментарий исходника

```
Removes scan paths. 
Used by the GameFeaturePlugins system to reset the database to the previous state when plugin unregisters.
@param PrimaryAssetType Type of asset to look for
@param Paths				List of file system paths to remove
@param BaseClass			Base class of all loaded assets, must match the type that were previously added
@param bHasBlueprintClasses	Flag, must match what was previously added
@param bIsEditorOnly		Flag, must match what was previously added
```

<a id="sym-1291585"></a>

## UAssetManager::RemovePrimaryAssetType

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 176 · prototype

```
void UAssetManager::RemovePrimaryAssetType(FPrimaryAssetType PrimaryAssetType)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316738)

Комментарий исходника

```
Removes the whole primary asset type. 
Used by GameFeaturePlugins system to remove types, that are exclusive to the plugin itself.
@param PrimaryAssetType Type of asset to look for
```

<a id="sym-1291586"></a>

## UAssetManager::RemovePrimaryAssetsForTypeInMountPoint

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 184 · prototype

```
void UAssetManager::RemovePrimaryAssetsForTypeInMountPoint(FPrimaryAssetType PrimaryAssetType,FStringView RootPath)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316739)

Комментарий исходника

```
Removes tracking of primary assets from the management database.
Used by GameFeaturePlugins system to unregister plugin's primary assets.
@param PrimaryAssetType Type of asset to look for
@param RootPath Mount point path, containing leading and tail path separators "/".
```

<a id="sym-1291587"></a>

## UAssetManager::StartBulkScanning

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 188 · prototype

```
void UAssetManager::StartBulkScanning()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316740)

Комментарий исходника

```
Should only be called from PushBulkScanning() and override
```

<a id="sym-1291588"></a>

## UAssetManager::StopBulkScanning

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 190 · prototype

```
void UAssetManager::StopBulkScanning()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316741)

Комментарий исходника

```
Should only be called from PopBulkScanning() and override
```

<a id="sym-1291589"></a>

## UAssetManager::IsBulkScanning

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 191 · function

```
bool UAssetManager::IsBulkScanning() const
```

Результат определяет оператор > для левого операнда NumBulkScanRequests и правого операнда 0.

AST · строки 191–191

```
191 Возвращает NumBulkScanRequests > 0
```

<a id="sym-1291590"></a>

## UAssetManager::AddDynamicAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 202 · prototype

```
bool UAssetManager::AddDynamicAsset(const FPrimaryAssetId & PrimaryAssetId,const FSoftObjectPath & AssetPath,const FAssetBundleData & BundleData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316747)

Комментарий исходника

```
Adds or updates a Dynamic asset, which is a runtime-specified asset that has no on disk representation, so has no FAssetData. But it can have bundle state and a path.

@param FPrimaryAssetId	Type/Name of the asset. The type info will be created if it doesn't already exist
@param AssetPath			Path to the object representing this asset, this is optional for dynamic assets
@param BundleData		List of Name->asset paths that represent the possible bundle states for this asset
@return					True if added
```

<a id="sym-1291591"></a>

## UAssetManager::RecursivelyExpandBundleData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 205 · prototype

```
void UAssetManager::RecursivelyExpandBundleData(FAssetBundleData & BundleData) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316748)

Комментарий исходника

```
This will expand out references in the passed in AssetBundleData that are pointing to other primary assets with bundles. This is useful to preload entire webs of assets
```

<a id="sym-1291592"></a>

## UAssetManager::CallOrRegister_OnCompletedInitialScan

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 208 · prototype

```
void UAssetManager::CallOrRegister_OnCompletedInitialScan(FSimpleMulticastDelegate::FDelegate && Delegate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316835)

Комментарий исходника

```
Register a delegate to call when all types are scanned at startup, if this has already happened call immediately
```

<a id="sym-1291593"></a>

## UAssetManager::CallOrRegister_OnAssetManagerCreated

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 211 · prototype

```
void UAssetManager::CallOrRegister_OnAssetManagerCreated(FSimpleMulticastDelegate::FDelegate && Delegate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316836)

Комментарий исходника

```
Register a delegate to call when the asset manager singleton is spawned, if this has already happened call immediately
```

<a id="sym-1291594"></a>

## UAssetManager::HasInitialScanCompleted

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 214 · prototype

```
bool UAssetManager::HasInitialScanCompleted() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316837)

Комментарий исходника

```
Returns true if initial scan has completed, this can be pretty late in editor builds
```

<a id="sym-1291595"></a>

## UAssetManager::Register_OnAddedAssetSearchRoot

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 217 · prototype

```
FDelegateHandle UAssetManager::Register_OnAddedAssetSearchRoot(FOnAddedAssetSearchRoot::FDelegate && Delegate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316838)

Комментарий исходника

```
Call to register a callback executed when a new asset search root is added, can be used to scan for new assets
```

<a id="sym-1291596"></a>

## UAssetManager::Unregister_OnAddedAssetSearchRoot

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 220 · prototype

```
void UAssetManager::Unregister_OnAddedAssetSearchRoot(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316839)

Комментарий исходника

```
Unregister previously added callback
```

<a id="sym-1291597"></a>

## UAssetManager::ExpandVirtualPaths

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 223 · prototype

```
bool UAssetManager::ExpandVirtualPaths(TArray<FString> & InOutPaths) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316840)

Комментарий исходника

```
Expands a list of paths that potentially use virtual paths into real directory and package paths. Returns true if any changes were made
```

<a id="sym-1291598"></a>

## UAssetManager::AddAssetSearchRoot

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 226 · prototype

```
void UAssetManager::AddAssetSearchRoot(const FString & NewRootPath)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316841)

Комментарий исходника

```
Register a new asset search root of the form /AssetRoot, will notify other systems about change
```

<a id="sym-1291599"></a>

## UAssetManager::GetAssetSearchRoots

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 229 · prototype

```
const TArray<FString> & UAssetManager::GetAssetSearchRoots(bool bIncludeDefaultRoots=true) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316842)

Комментарий исходника

```
Returns all the game asset roots, includes /Game by default and any dynamic ones
```

<a id="sym-1291600"></a>

## UAssetManager::GetPrimaryAssetData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 235 · prototype

```
bool UAssetManager::GetPrimaryAssetData(const FPrimaryAssetId & PrimaryAssetId,FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316753)

Комментарий исходника

```
Gets the FAssetData for a primary asset with the specified type/name, will only work for once that have been scanned for already. Returns true if it found a valid data
```

<a id="sym-1291601"></a>

## UAssetManager::GetPrimaryAssetDataList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 238 · prototype

```
bool UAssetManager::GetPrimaryAssetDataList(FPrimaryAssetType PrimaryAssetType,TArray<FAssetData> & AssetDataList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316754)

Комментарий исходника

```
Gets list of all FAssetData for a primary asset type, returns true if any were found
```

<a id="sym-1291602"></a>

## UAssetManager::GetPrimaryAssetObject

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 241 · prototype

```
UObject * UAssetManager::GetPrimaryAssetObject(const FPrimaryAssetId & PrimaryAssetId) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316755)

Комментарий исходника

```
Gets the in-memory UObject for a primary asset id, returning nullptr if it's not in memory. Will return blueprint class for blueprint assets. This works even if the asset wasn't loaded explicitly
```

<a id="sym-1291603"></a>

## UAssetManager::GetPrimaryAssetObject

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 245 · function

```
AssetType * UAssetManager::GetPrimaryAssetObject(const FPrimaryAssetId & PrimaryAssetId) const
```

AST · строки 245–249

```
247 Объявляет — UObject* ObjectReturn = GetPrimaryAssetObject(PrimaryAssetId);
248 Возвращает Cast<AssetType>(ObjectReturn)
```

<a id="sym-1291604"></a>

## UAssetManager::GetPrimaryAssetObjectClass

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 252 · function

```
TSubclassOf<AssetType> UAssetManager::GetPrimaryAssetObjectClass(const FPrimaryAssetId & PrimaryAssetId) const
```

AST · строки 252–257

```
254 Объявляет — TSubclassOf<AssetType> ReturnClass;
255 Записывает в ReturnClass значение Cast<UClass>(GetPrimaryAssetObject(PrimaryAssetId))
256 Возвращает ReturnClass
```

<a id="sym-1291605"></a>

## UAssetManager::GetPrimaryAssetObjectList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 260 · prototype

```
bool UAssetManager::GetPrimaryAssetObjectList(FPrimaryAssetType PrimaryAssetType,TArray<UObject * > & ObjectList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316756)

Комментарий исходника

```
Gets list of all loaded objects for a primary asset type, returns true if any were found. Will return blueprint class for blueprint assets. This works even if the asset wasn't loaded explicitly
```

<a id="sym-1291606"></a>

## UAssetManager::GetPrimaryAssetPath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 263 · prototype

```
FSoftObjectPath UAssetManager::GetPrimaryAssetPath(const FPrimaryAssetId & PrimaryAssetId) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316757)

Комментарий исходника

```
Gets the FSoftObjectPath for a primary asset type and name, returns invalid if not found
```

<a id="sym-1291607"></a>

## UAssetManager::GetPrimaryAssetPathList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 266 · prototype

```
bool UAssetManager::GetPrimaryAssetPathList(FPrimaryAssetType PrimaryAssetType,TArray<FSoftObjectPath> & AssetPathList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316758)

Комментарий исходника

```
Gets the list of all FSoftObjectPaths for a given type, returns true if any found
```

<a id="sym-1291608"></a>

## UAssetManager::GetPrimaryAssetIdForObject

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 269 · prototype

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316759)

Комментарий исходника

```
Sees if the passed in object is a registered primary asset, if so return it. Returns invalid Identifier if not found
```

<a id="sym-1291609"></a>

## UAssetManager::GetPrimaryAssetIdForPath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 272 · prototype

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForPath(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316761)

Комментарий исходника

```
Sees if the passed in object path is a registered primary asset, if so return it. Returns invalid Identifier if not found
```

<a id="sym-1291610"></a>

## UAssetManager::GetPrimaryAssetIdForPackage

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 275 · prototype

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForPackage(FName PackagePath) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316762)

Комментарий исходника

```
Sees if the package has a primary asset, useful if only the package name is available
```

<a id="sym-1291611"></a>

## UAssetManager::GetPrimaryAssetIdForData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 278 · prototype

```
FPrimaryAssetId UAssetManager::GetPrimaryAssetIdForData(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316760)

Комментарий исходника

```
Returns the primary asset Id for the given FAssetData, only works if in directory
```

<a id="sym-1291612"></a>

## UAssetManager::GetPrimaryAssetIdList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 281 · prototype

```
bool UAssetManager::GetPrimaryAssetIdList(FPrimaryAssetType PrimaryAssetType,TArray<FPrimaryAssetId> & PrimaryAssetIdList,EAssetManagerFilter Filter=EAssetManagerFilter::Default) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316764)

Комментарий исходника

```
Gets list of all FPrimaryAssetId for a primary asset type, returns true if any were found
```

<a id="sym-1291613"></a>

## UAssetManager::GetPrimaryAssetTypeInfo

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 284 · prototype

```
bool UAssetManager::GetPrimaryAssetTypeInfo(FPrimaryAssetType PrimaryAssetType,FPrimaryAssetTypeInfo & AssetTypeInfo) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316765)

Комментарий исходника

```
Gets metadata for a specific asset type, returns false if not found
```

<a id="sym-1291614"></a>

## UAssetManager::GetPrimaryAssetTypeInfoList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 287 · prototype

```
void UAssetManager::GetPrimaryAssetTypeInfoList(TArray<FPrimaryAssetTypeInfo> & AssetTypeInfoList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316766)

Комментарий исходника

```
Gets list of all primary asset types infos
```

<a id="sym-1291615"></a>

## UAssetManager::GetPrimaryAssetsInPath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 290 · prototype

```
void UAssetManager::GetPrimaryAssetsInPath(FPrimaryAssetType PrimaryAssetType,FStringView Path,TArray<FPrimaryAssetId> & PrimaryAssetIdList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316767)

Комментарий исходника

```
Gets list of all FPrimaryAssetId for a primary asset type beginning with a specific path
```

<a id="sym-1291616"></a>

## UAssetManager::LoadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 308 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles=TArray<FName> (),FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291765)

Комментарий исходника

```
Loads a list of Primary Assets. This will start an async load of those assets, calling callback on completion.
These assets will stay in memory until explicitly unloaded.
You can wait on the returned streamable request or poll as needed.
If there is no work to do, returned handle will be null and delegate will get called.
Prefer the overloads with Param structs for new code.

@param AssetsToLoad		List of primary assets to load
@param LoadBundles		List of bundles to load for those assets
@param DelegateToCall	Delegate that will be called on completion
@param Priority			Async loading priority for this request
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that can be used to poll or wait. You do not need to keep this handle to stop the assets from being unloaded
```

<a id="sym-1291617"></a>

## UAssetManager::LoadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 326 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316775)

Комментарий исходника

```
Loads a list of Primary Assets. This will start an async load of those assets, calling callback on completion.
These assets will stay in memory until explicitly unloaded.
You can wait on the returned streamable request or poll as needed.
If there is no work to do, returned handle will be null and complete delegate will get called.

@param AssetsToLoad		List of primary assets to load
@param LoadBundles		List of bundles to load for those assets
@param LoadParams		Contains callbacks and async load priority
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that can be used to poll or wait. You do not need to keep this handle to stop the assets from being unloaded
```

<a id="sym-1291618"></a>

## UAssetManager::LoadPrimaryAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 333 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAsset(const FPrimaryAssetId & AssetToLoad,const TArray<FName> & LoadBundles=TArray<FName> (),FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291766)

Комментарий исходника

```
Single asset wrapper, see LoadPrimaryAssets
```

<a id="sym-1291619"></a>

## UAssetManager::LoadPrimaryAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 340 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAsset(const FPrimaryAssetId & AssetToLoad,const TArray<FName> & LoadBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316776)

Комментарий исходника

```
Single asset wrapper, see LoadPrimaryAssets
```

<a id="sym-1291620"></a>

## UAssetManager::LoadPrimaryAssetsWithType

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 347 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssetsWithType(FPrimaryAssetType PrimaryAssetType,const TArray<FName> & LoadBundles=TArray<FName> (),FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291767)

Комментарий исходника

```
Loads all assets of a given type, useful for cooking
```

<a id="sym-1291621"></a>

## UAssetManager::LoadPrimaryAssetsWithType

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 354 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssetsWithType(FPrimaryAssetType PrimaryAssetType,const TArray<FName> & LoadBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316777)

Комментарий исходника

```
Loads all assets of a given type, useful for cooking
```

<a id="sym-1291622"></a>

## UAssetManager::UnloadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 367 · prototype

```
int32 UAssetManager::UnloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToUnload)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316781)

Комментарий исходника

```
Unloads a list of Primary Assets that were previously Loaded.
If the only thing keeping these assets in memory was a prior Load call, they will be freed.

@param AssetsToUnload	List of primary assets to load
@return					Number of assets unloaded
```

<a id="sym-1291623"></a>

## UAssetManager::UnloadPrimaryAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 370 · prototype

```
int32 UAssetManager::UnloadPrimaryAsset(const FPrimaryAssetId & AssetToUnload)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316782)

Комментарий исходника

```
Single asset wrapper
```

<a id="sym-1291624"></a>

## UAssetManager::UnloadPrimaryAssetsWithType

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 373 · prototype

```
int32 UAssetManager::UnloadPrimaryAssetsWithType(FPrimaryAssetType PrimaryAssetType)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316783)

Комментарий исходника

```
Loads all assets of a given type, useful for cooking
```

<a id="sym-1291625"></a>

## UAssetManager::ChangeBundleStateForPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 390 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToChange,const TArray<FName> & AddBundles,const TArray<FName> & RemoveBundles,bool bRemoveAllBundles=false,FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291768)

Комментарий исходника

```
Changes the bundle state of a set of loaded primary assets.
You can wait on the returned streamable request or poll as needed.
If there is no work to do, returned handle will be null and delegate will get called.
Prefer the overloads with Param structs for new code.

@param AssetsToChange	List of primary assets to change state of
@param AddBundles		List of bundles to add
@param RemoveBundles		Explicit list of bundles to remove
@param RemoveAllBundles	[optional] If true, remove all existing bundles even if not in remove list
@param DelegateToCall	[optional] Delegate that will be called on completion
@param Priority			[optional] Async loading priority for this request
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that can be used to poll or wait. You do not need to keep this handle to stop the assets from being unloaded
```

<a id="sym-1291626"></a>

## UAssetManager::ChangeBundleStateForPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 411 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToChange,const TArray<FName> & AddBundles,const TArray<FName> & RemoveBundles,bool bRemoveAllBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316768)

Комментарий исходника

```
Changes the bundle state of a set of loaded primary assets.
You can wait on the returned streamable request or poll as needed.
If there is no work to do, returned handle will be null and delegate will get called.

@param AssetsToChange	List of primary assets to change state of
@param AddBundles		List of bundles to add
@param RemoveBundles		Explicit list of bundles to remove
@param RemoveAllBundles	If true, remove all existing bundles even if not in remove list
@param LoadParams		Contains callbacks and async load priority
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that can be used to poll or wait. You do not need to keep this handle to stop the assets from being unloaded
```

<a id="sym-1291627"></a>

## UAssetManager::ChangeBundleStateForMatchingPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 432 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForMatchingPrimaryAssets(const TArray<FName> & NewBundles,const TArray<FName> & OldBundles,FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291769)

Комментарий исходника

```
Changes the bundle state of all loaded primary assets. Only assets matching OldBundles will be modified
You can wait on the returned streamable request or poll as needed.
If there is no work to do, returned handle will be null and delegate will get called.
Prefer the overloads with Param structs for new code.

@param NewBundles		New bundle state for the assets that are changed
@param OldBundles		Old bundle state, it will remove these bundles and replace with NewBundles
@param DelegateToCall	[optional] Delegate that will be called on completion
@param Priority			[optional] Async loading priority for this request
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that can be used to poll or wait. You do not need to keep this handle to stop the assets from being unloaded
```

<a id="sym-1291628"></a>

## UAssetManager::ChangeBundleStateForMatchingPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 449 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForMatchingPrimaryAssets(const TArray<FName> & NewBundles,const TArray<FName> & OldBundles,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316769)

Комментарий исходника

```
Changes the bundle state of all loaded primary assets. Only assets matching OldBundles will be modified
You can wait on the returned streamable request or poll as needed.
If there is no work to do, returned handle will be null and delegate will get called.

@param NewBundles		New bundle state for the assets that are changed
@param OldBundles		Old bundle state, it will remove these bundles and replace with NewBundles
@param LoadParams		Contains callbacks and async load priority
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that can be used to poll or wait. You do not need to keep this handle to stop the assets from being unloaded
```

<a id="sym-1291629"></a>

## UAssetManager::GetPrimaryAssetHandle

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 463 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::GetPrimaryAssetHandle(const FPrimaryAssetId & PrimaryAssetId,bool bForceCurrent=false,TArray<FName> * Bundles=nullptr) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316778)

Комментарий исходника

```
Returns the loading handle associated with the primary asset, it can then be checked for progress or waited on

@param PrimaryAssetId	Asset to get handle for
@param bForceCurrent		If true, returns the current handle. If false, will return pending if active, or current if not
@param Bundles			If not null, will fill in with a list of the requested bundle state
@return					Streamable Handle that can be used to poll or wait
```

<a id="sym-1291630"></a>

## UAssetManager::GetPrimaryAssetsWithBundleState

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 475 · prototype

```
bool UAssetManager::GetPrimaryAssetsWithBundleState(TArray<FPrimaryAssetId> & PrimaryAssetList,const TArray<FPrimaryAssetType> & ValidTypes,const TArray<FName> & RequiredBundles,const TArray<FName> & ExcludedBundles=TArray<FName> (),bool bForceCurrent=false) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316779)

Комментарий исходника

```
Returns a list of primary assets that are in the given bundle state. Only assets that are loaded or being loaded are valid

@param PrimaryAssetList	Any valid assets are added to this list
@param ValidTypes		List of types that are allowed. If empty, all types allowed
@param RequiredBundles	Adds to list if the bundle state has all of these bundles. If empty will return all loaded
@param ExcludedBundles	Doesn't add if the bundle state has any of these bundles
@param bForceCurrent		If true, only use the current state. If false, use the current or pending
@return					True if any found
```

<a id="sym-1291631"></a>

## UAssetManager::GetPrimaryAssetBundleStateMap

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 478 · prototype

```
void UAssetManager::GetPrimaryAssetBundleStateMap(TMap<FPrimaryAssetId,TArray<FName>> & BundleStateMap,bool bForceCurrent=false) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316780)

Комментарий исходника

```
Fills in a TMap with the pending/active loading state of every asset
```

<a id="sym-1291632"></a>

## UAssetManager::GetPrimaryAssetLoadSet

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 490 · prototype

```
bool UAssetManager::GetPrimaryAssetLoadSet(TSet<FSoftObjectPath> & OutAssetLoadSet,const FPrimaryAssetId & PrimaryAssetId,const TArray<FName> & LoadBundles,bool bLoadRecursive) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316770)

Комментарий исходника

```
Fills in a set of object paths with the assets that need to be loaded, for a given Primary Asset and bundle list.
Prefer to use GetPrimaryAssetLoadList instead, because this overload creates additional allocation and is here just for backward compatibility.

@param OutAssetLoadSet	Set that will have asset paths added to it
@param PrimaryAssetId	Asset that would be loaded
@param LoadBundles		List of bundles to load for those assets
@param bLoadRecursive	If true, this will call RecursivelyExpandBundleData and recurse into sub bundles of other primary assets loaded by a bundle reference
@return					True if primary asset id was found
```

<a id="sym-1291633"></a>

## UAssetManager::GetPrimaryAssetLoadList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 502 · prototype

```
bool UAssetManager::GetPrimaryAssetLoadList(TArray<FSoftObjectPath> & OutAssetLoadList,const FPrimaryAssetId & PrimaryAssetId,const TArray<FName> & LoadBundles,bool bLoadRecursive,bool bEnsureUniqueness=true) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316771)

Комментарий исходника

```
Fills in a array of unique object paths with the assets that need to be loaded, for a given Primary Asset and bundle list

@param OutAssetLoadList	TArray that will have asset paths added to it
@param PrimaryAssetId	Asset that would be loaded
@param LoadBundles		List of bundles to load for those assets
@param bLoadRecursive	If true, this will call RecursivelyExpandBundleData and recurse into sub bundles of other primary assets loaded by a bundle reference
@param bEnsureUniqueness Only unique items will be inserted in OutAssetLoadList
@return					True if primary asset id was found
```

<a id="sym-1291634"></a>

## UAssetManager::PreloadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 517 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::PreloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,bool bLoadRecursive,FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291770)

Комментарий исходника

```
Preloads data for a set of assets in a specific bundle state, and returns a handle you must keep active.
These assets are not officially Loaded, so Unload/ChangeBundleState will not affect them and if you release the handle without otherwise loading the assets they will be freed.
Prefer the overloads with Param structs for new code.

@param AssetsToLoad		List of primary assets to load
@param LoadBundles		List of bundles to load for those assets
@param bLoadRecursive	If true, this will call RecursivelyExpandBundleData and recurse into sub bundles of other primary assets loaded by a bundle reference
@param DelegateToCall	[optional] Delegate that will be called on completion
@param Priority			[optional] Async loading priority for this request
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that must be stored to keep the preloaded assets from being freed
```

<a id="sym-1291635"></a>

## UAssetManager::PreloadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 535 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::PreloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,bool bLoadRecursive,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316772)

Комментарий исходника

```
Preloads data for a set of assets in a specific bundle state, and returns a handle you must keep active.
These assets are not officially Loaded, so Unload/ChangeBundleState will not affect them and if you release the handle without otherwise loading the assets they will be freed.

@param AssetsToLoad		List of primary assets to load
@param LoadBundles		List of bundles to load for those assets
@param bLoadRecursive	If true, this will call RecursivelyExpandBundleData and recurse into sub bundles of other primary assets loaded by a bundle reference
@param LoadParams		Contains callbacks and async load priority
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that must be stored to keep the preloaded assets from being freed
```

<a id="sym-1291636"></a>

## UAssetManager::PredownloadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 554 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::PredownloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,bool bLoadRecursive,FAssetManagerLoadParams && LoadParams,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316773)

Комментарий исходника

```
Downloads data for a set of assets in a specific bundle state, and returns a handle with a FStreamableDownloadCachePin.
The FStreamableDownloadCachePin must be kept active to hold the data in the download cache.
Does not load any assets.

@param AssetsToLoad		List of primary assets to load
@param LoadBundles		List of bundles to load for those assets
@param bLoadRecursive	If true, this will call RecursivelyExpandBundleData and recurse into sub bundles of other primary assets loaded by a bundle reference
@param LoadParams		Contains callbacks and download params. Download params are required.
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle
```

<a id="sym-1291637"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 573 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(const TArray<FSoftObjectPath> & AssetList,FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,FString && DebugName=FString ("LoadAssetList"),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291771)

Комментарий исходника

```
Load non primary assets with the primary streamable manager.
This will not auto release the handle, release it if needed.
Prefer the overloads with Param structs for new code.

@param AssetList			List of non primary assets to load
@param DelegateToCall	[optional] Delegate that will be called on completion
@param Priority			[optional] Async loading priority for this request
@param DebugName			[optional] Name of this handle, either FString or anything that can construct FString, will be reported in debug tools, will report Source Location if DebugName is not specified explicitly
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that must be stored to keep the preloaded assets from being freed
```

<a id="sym-1291638"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 580 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(TArray<FSoftObjectPath> && AssetList,FStreamableDelegate DelegateToCall=FStreamableDelegate (),TAsyncLoadPriority Priority=FStreamableManager::DefaultAsyncLoadPriority,FString && DebugName=FString ("LoadAssetList"),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291772)

Комментарий исходника

```
rvalue reference overload for Asset List
```

<a id="sym-1291639"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 597 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName=FString ("LoadAssetList"),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291773)

Комментарий исходника

```
lvalue reference overload to load non primary assets with the primary streamable manager.
This will not auto release the handle, release it if needed.
Prefer using rvalue reference version as it will not create an extra copy of your input array.

@param AssetList			List of non primary assets to load
@param LoadParams		Contains callbacks and async load priority
@param DebugName			[optional] Name of this handle, either FString or anything that can construct FString, will be reported in debug tools, will report Source Location if DebugName is not specified explicitly
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that must be stored to keep the preloaded assets from being freed
```

<a id="sym-1291640"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 614 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(TArray<FSoftObjectPath> && AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName=FString ("LoadAssetList"),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316785)

Комментарий исходника

```
Load non primary assets with the primary streamable manager.
This will not auto release the handle, release it if needed.
This is a entry point for the set of overloads. Overide it to have your custom behavior.

@param AssetList			List of non primary assets to load
@param LoadParams		Contains callbacks and async load priority
@param DebugName			[optional] Name of this handle, either FString or anything that can construct FString, will be reported in debug tools, will report Source Location if DebugName is not specified explicitly
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that must be stored to keep the preloaded assets from being freed
```

<a id="sym-1291641"></a>

## UAssetManager::DownloadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 631 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::DownloadAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName=FString ("DownloadAssetList"),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1292.md#sym-1291774)

Комментарий исходника

```
Download non primary assets with the primary streamable manager.
Does not load assets after downloading.
This will not auto release the handle, release it if needed.

@param AssetList			List of non primary assets to load
@param LoadParams		Contains callbacks and async load priority
@param DebugName			[optional] Name of this handle, either FString or anything that can construct FString, will be reported in debug tools, will report Source Location if DebugName is not specified explicitly
@param Location			[optional] Is not intended for direct use, the parameter catches call site source location and passes it down to the streaming manager. See FStreamingManager.
@return					Streamable Handle that must be stored to keep the preloaded assets from being freed
```

<a id="sym-1291642"></a>

## UAssetManager::DownloadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 637 · prototype

```
TSharedPtr<FStreamableHandle> UAssetManager::DownloadAssetList(TArray<FSoftObjectPath> && AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName=FString ("DownloadAssetList"),UE::FSourceLocation && Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1317.md#sym-1316786)

Комментарий исходника

```
rvalue reference overload for Asset List
```

<a id="sym-1291643"></a>

## UAssetManager::GetAssetBundleEntry

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 644 · prototype

```
FAssetBundleEntry UAssetManager::GetAssetBundleEntry(const FPrimaryAssetId & BundleScope,FName BundleName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316787)

Комментарий исходника

```
Returns a single AssetBundleInfo, matching Scope and Name
```

<a id="sym-1291644"></a>

## UAssetManager::GetAssetBundleEntries

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 647 · prototype

```
bool UAssetManager::GetAssetBundleEntries(const FPrimaryAssetId & BundleScope,TArray<FAssetBundleEntry> & OutEntries) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316788)

Комментарий исходника

```
Appends all AssetBundleInfos inside a given scope
```

<a id="sym-1291645"></a>

## UAssetManager::FindMissingChunkList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 656 · prototype

```
bool UAssetManager::FindMissingChunkList(const TArray<FSoftObjectPath> & AssetList,TArray<int32> & OutMissingChunkList,TArray<int32> & OutErrorChunkList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316789)

Комментарий исходника

```
Returns the list of Chunks that are not currently mounted, and are required to load the referenced assets. Returns true if any chunks are missing

@param AssetList				Asset Paths to check chunks for
@param OutMissingChunkList	Chunks that are known about but not yet installed
@param OutErrorChunkList		Chunks that do not exist at all and are not installable
```

<a id="sym-1291646"></a>

## UAssetManager::AcquireResourcesForAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 665 · prototype

```
void UAssetManager::AcquireResourcesForAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerAcquireResourceDelegateEx CompleteDelegate,EChunkPriority::Type Priority=EChunkPriority::Immediate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316793)

Комментарий исходника

```
Acquires a set of chunks using the platform chunk layer, then calls the passed in callback

@param AssetList				Asset Paths to get resources for
@param CompleteDelegate		Delegate called when chunks have been acquired or failed. If any chunks fail the entire operation is considered a failure
@param Priority				Priority to use when acquiring chunks
```

<a id="sym-1291647"></a>

## UAssetManager::AcquireResourcesForAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 666 · prototype

```
void UAssetManager::AcquireResourcesForAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerAcquireResourceDelegate CompleteDelegate,EChunkPriority::Type Priority=EChunkPriority::Immediate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316791)

<a id="sym-1291648"></a>

## UAssetManager::AcquireResourcesForPrimaryAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 675 · prototype

```
void UAssetManager::AcquireResourcesForPrimaryAssetList(const TArray<FPrimaryAssetId> & PrimaryAssetList,FAssetManagerAcquireResourceDelegate CompleteDelegate,EChunkPriority::Type Priority=EChunkPriority::Immediate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316797)

Комментарий исходника

```
Acquires a set of chunks using the platform chunk layer, then calls the passed in callback. This will download all bundles of a primary asset

@param PrimaryAssetList		Primary assets to get chunks for
@param CompleteDelegate		Delegate called when chunks have been acquired or failed. If any chunks fail the entire operation is considered a failure
@param Priority				Priority to use when acquiring chunks
```

<a id="sym-1291649"></a>

## UAssetManager::GetResourceAcquireProgress

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 678 · prototype

```
bool UAssetManager::GetResourceAcquireProgress(int32 & OutAcquiredCount,int32 & OutRequestedCount) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316798)

Комментарий исходника

```
Returns the chunk download/install progress. AcquiredCount is the number of chunks that were requested and have already been insatlled, Requested includes both installed and pending
```

<a id="sym-1291650"></a>

## UAssetManager::SetPrimaryAssetTypeRules

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 683 · prototype

```
void UAssetManager::SetPrimaryAssetTypeRules(FPrimaryAssetType PrimaryAssetType,const FPrimaryAssetRules & Rules)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316749)

Комментарий исходника

```
Changes the default management rules for a specified type
```

<a id="sym-1291651"></a>

## UAssetManager::SetPrimaryAssetRules

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 686 · prototype

```
void UAssetManager::SetPrimaryAssetRules(FPrimaryAssetId PrimaryAssetId,const FPrimaryAssetRules & Rules)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316750)

Комментарий исходника

```
Changes the management rules for a specific asset, this overrides the type rules. If passed in Rules is default, delete override
```

<a id="sym-1291652"></a>

## UAssetManager::SetPrimaryAssetRulesExplicitly

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 687 · prototype

```
void UAssetManager::SetPrimaryAssetRulesExplicitly(FPrimaryAssetId PrimaryAssetId,const FPrimaryAssetRulesExplicitOverride & ExplicitRules)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316751)

<a id="sym-1291653"></a>

## UAssetManager::GetPrimaryAssetRules

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 690 · prototype

```
FPrimaryAssetRules UAssetManager::GetPrimaryAssetRules(FPrimaryAssetId PrimaryAssetId) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316752)

Комментарий исходника

```
Gets the management rules for a specific asset, this will merge the type and individual values
```

<a id="sym-1291654"></a>

## UAssetManager::GetManagedPackageList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 693 · prototype

```
bool UAssetManager::GetManagedPackageList(FPrimaryAssetId PrimaryAssetId,TArray<FName> & AssetPackageList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316844)

Комментарий исходника

```
Returns list of asset packages managed by primary asset
```

<a id="sym-1291655"></a>

## UAssetManager::GetPackageCookRuleManagers

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 699 · prototype

```
bool UAssetManager::GetPackageCookRuleManagers(FName PackageName,bool bRecurseToParents,TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316845)

Комментарий исходника

```
Returns PrimaryAssetIds that manage whether a package is included in the cook, with property describing the
reference (direct or indirect).
```

<a id="sym-1291656"></a>

## UAssetManager::GetPackageManagers

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 708 · prototype

```
bool UAssetManager::GetPackageManagers(FName PackageName,bool bRecurseToParents,TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316847)

Комментарий исходника

```
Returns PrimaryAssetIds that manage a package in any way, either chunk assignment or inclusion in the cook.
Chunk assignments are a superset of inclusion in the cook assignments, so this is a supserset of
GetPackageCookRuleManagers.
Includes property describing the reference (direct or indirect, and cookrule or not).
```

<a id="sym-1291657"></a>

## UAssetManager::GetPackageManagers

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 712 · prototype

```
bool UAssetManager::GetPackageManagers(FName PackageName,bool bRecurseToParents,TSet<FPrimaryAssetId> & ManagerSet) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316846)

Комментарий исходника

```
Returns just the keys of the TMap returned from GetPackageManagers that takes a TMap&.
```

<a id="sym-1291658"></a>

## UAssetManager::GetPackageManagersInternal

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 715 · prototype

```
bool UAssetManager::GetPackageManagersInternal(FName PackageName,bool bUseCookRuleReferences,bool bRecurseToParents,TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316848)

<a id="sym-1291659"></a>

## UAssetManager::ExtractPrimaryAssetIdFromData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 723 · prototype

```
FPrimaryAssetId UAssetManager::ExtractPrimaryAssetIdFromData(const FAssetData & AssetData,FPrimaryAssetType SuggestedType=FPrimaryAssetType ()) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316763)

Комментарий исходника

```
Parses AssetData to extract the primary type/name from it. This works even if it isn't in the directory
```

<a id="sym-1291660"></a>

## UAssetManager::GetAssetDataForPath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 726 · prototype

```
bool UAssetManager::GetAssetDataForPath(const FSoftObjectPath & ObjectPath,FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316811)

Комментарий исходника

```
Gets the FAssetData at a specific path, handles redirectors and blueprint classes correctly. Returns true if it found a valid data
```

<a id="sym-1291661"></a>

## UAssetManager::IsAssetDataBlueprintOfClassSet

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 729 · prototype

```
bool UAssetManager::IsAssetDataBlueprintOfClassSet(const FAssetData & AssetData,const TSet<FTopLevelAssetPath> & ClassNameSet) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316726)

Комментарий исходника

```
Checks to see if the given asset data is a blueprint with a base class in the ClassNameSet. This checks the parent asset tag
```

<a id="sym-1291662"></a>

## UAssetManager::GetAssetPathForData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 732 · prototype

```
FSoftObjectPath UAssetManager::GetAssetPathForData(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316815)

Комментарий исходника

```
Turns an FAssetData into FSoftObjectPath, handles adding _C as necessary
```

<a id="sym-1291663"></a>

## UAssetManager::GetRedirectedPrimaryAssetId

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 735 · prototype

```
FPrimaryAssetId UAssetManager::GetRedirectedPrimaryAssetId(const FPrimaryAssetId & OldId) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316807)

Комментарий исходника

```
Tries to redirect a Primary Asset Id, using list in AssetManagerSettings
```

<a id="sym-1291664"></a>

## UAssetManager::GetPreviousPrimaryAssetIds

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 738 · prototype

```
void UAssetManager::GetPreviousPrimaryAssetIds(const FPrimaryAssetId & NewId,TArray<FPrimaryAssetId> & OutOldIds) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316808)

Комментарий исходника

```
Reads redirector list and gets a list of the redirected previous names for a Primary Asset Id
```

<a id="sym-1291665"></a>

## UAssetManager::DeterminePrimaryAssetIdForObject

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 741 · prototype

```
FPrimaryAssetId UAssetManager::DeterminePrimaryAssetIdForObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316725)

Комментарий исходника

```
If bShouldManagerDetermineTypeAndName is true in settings, this function is used to determine the primary asset id for any object that does not have it's own implementation. Games can override the behavior here or call it from other places
```

<a id="sym-1291666"></a>

## UAssetManager::GetRedirectedAssetPath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 744 · prototype

```
FSoftObjectPath UAssetManager::GetRedirectedAssetPath(const FSoftObjectPath & OldPath) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316809)

Комментарий исходника

```
Reads AssetManagerSettings for specifically redirected asset paths. This is useful if you need to convert older saved data
```

<a id="sym-1291667"></a>

## UAssetManager::ExtractSoftObjectPaths

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 747 · prototype

```
void UAssetManager::ExtractSoftObjectPaths(const UStruct * Struct,const void * StructValue,TArray<FSoftObjectPath> & FoundAssetReferences,const TArray<FName> & PropertiesToSkip=TArray<FName> ()) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316810)

Комментарий исходника

```
Extracts all FSoftObjectPaths from a Class/Struct
```

<a id="sym-1291668"></a>

## UAssetManager::SearchAssetRegistryPaths

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 750 · prototype

```
int32 UAssetManager::SearchAssetRegistryPaths(TArray<FAssetData> & OutAssetDataList,const FAssetManagerSearchRules & Rules) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316727)

Комментарий исходника

```
Helper function to search the asset registry for AssetData matching search rules
```

<a id="sym-1291669"></a>

## UAssetManager::DoesAssetMatchSearchRules

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 753 · prototype

```
bool UAssetManager::DoesAssetMatchSearchRules(const FAssetData & AssetData,const FAssetManagerSearchRules & Rules) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316729)

Комментарий исходника

```
Helper function to check if a single asset passes restrictions in SearchRules, this can be used when an asset is manually registered
```

<a id="sym-1291670"></a>

## UAssetManager::ShouldScanPrimaryAssetType

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 756 · prototype

```
bool UAssetManager::ShouldScanPrimaryAssetType(FPrimaryAssetTypeInfo & TypeInfo) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316830)

Комментарий исходника

```
Returns true if the specified TypeInfo should be scanned. Can be overridden by the game
```

<a id="sym-1291671"></a>

## UAssetManager::RegisterSpecificPrimaryAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 759 · prototype

```
bool UAssetManager::RegisterSpecificPrimaryAsset(const FPrimaryAssetId & PrimaryAssetId,const FAssetData & NewAssetData)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316742)

Комментарий исходника

```
Manually register a new or updated primary asset, returns true if it was successful
```

<a id="sym-1291672"></a>

## UAssetManager::ScanPathsSynchronous

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 762 · prototype

```
void UAssetManager::ScanPathsSynchronous(const TArray<FString> & PathsToScan) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316731)

Комментарий исходника

```
Helper function which requests the asset registery scan a list of directories/assets
```

<a id="sym-1291673"></a>

## UAssetManager::OnAssetRegistryAvailableAfterInitialization

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 770 · prototype

```
bool UAssetManager::OnAssetRegistryAvailableAfterInitialization(FName InName,FAssetRegistryState & OutNewState)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316800)

Комментарий исходника

```
Called when a new asset registry becomes available
@param InName Logical name for this asset registry. Must match the name returned by GetUniqueAssetRegistryName

@returns TRUE if new data was loaded and added into the master asset registry
```

<a id="sym-1291674"></a>

## UAssetManager::GetContentRootPathFromPackageName

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 773 · prototype

```
bool UAssetManager::GetContentRootPathFromPackageName(const FString & PackageName,FString & OutContentRootPath)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316854)

Комментарий исходника

```
Returns the root path for the package name or path (i.e. /Game/MyPackage would return /Game/ ). This works even if the root is not yet mounted
```

<a id="sym-1291675"></a>

## UAssetManager::NormalizePackagePath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 776 · prototype

```
void UAssetManager::NormalizePackagePath(FString & InOutPath,bool bIncludeFinalSlash)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316855)

Комментарий исходника

```
Normalize a package path for use in asset manager, will remove duplicate // and add or remove a final slash as desired
```

<a id="sym-1291676"></a>

## UAssetManager::GetNormalizedPackagePath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 777 · prototype

```
FString UAssetManager::GetNormalizedPackagePath(const FString & InPath,bool bIncludeFinalSlash)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316856)

<a id="sym-1291677"></a>

## UAssetManager::DumpAssetTypeSummary

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 780 · prototype

```
void UAssetManager::DumpAssetTypeSummary()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316819)

Комментарий исходника

```
Dumps out summary of managed types to log
```

<a id="sym-1291678"></a>

## UAssetManager::DumpLoadedAssetState

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 783 · prototype

```
void UAssetManager::DumpLoadedAssetState()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316821)

Комментарий исходника

```
Dumps out list of loaded asset bundles to log
```

<a id="sym-1291679"></a>

## UAssetManager::DumpBundlesForAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 786 · prototype

```
void UAssetManager::DumpBundlesForAsset(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316825)

Комментарий исходника

```
Shows a list of all bundles for the specified primary asset by primary asset id (i.e. Map:Entry)
```

<a id="sym-1291680"></a>

## UAssetManager::DumpAssetRegistryInfo

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 789 · prototype

```
void UAssetManager::DumpAssetRegistryInfo()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316826)

Комментарий исходника

```
Dumps information about the Asset Registry to log
```

<a id="sym-1291681"></a>

## UAssetManager::DumpReferencersForPackage

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 792 · prototype

```
void UAssetManager::DumpReferencersForPackage(const TArray<FString> & PackageNames)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316827)

Комментарий исходника

```
Dumps out list of primary asset -> managed assets to log
```

<a id="sym-1291682"></a>

## UAssetManager::GetAllReferencersForPackage

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 795 · prototype

```
void UAssetManager::GetAllReferencersForPackage(TSet<FAssetData> & OutFoundAssets,const TArray<FName> & InPackageNames,int32 MaxDepth)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316828)

Комментарий исходника

```
Finds all the referencers for a set of packages. Recursively will get all the referencers up to the max depth
```

<a id="sym-1291683"></a>

## UAssetManager::StartInitialLoading

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 798 · prototype

```
void UAssetManager::StartInitialLoading()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316850)

Комментарий исходника

```
Starts initial load, gets called from InitializeObjectReferences
```

<a id="sym-1291684"></a>

## UAssetManager::FinishInitialLoading

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 801 · prototype

```
void UAssetManager::FinishInitialLoading()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316851)

Комментарий исходника

```
Finishes initial loading, gets called from end of Engine::Init()
```

<a id="sym-1291685"></a>

## UAssetManager::GetAssetRegistry

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 804 · prototype

```
IAssetRegistry & UAssetManager::GetAssetRegistry() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316722)

Комментарий исходника

```
Accessor for asset registry
```

<a id="sym-1291686"></a>

## UAssetManager::GetSettings

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 807 · prototype

```
const UAssetManagerSettings & UAssetManager::GetSettings() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316723)

Комментарий исходника

```
Return settings object
```

<a id="sym-1291687"></a>

## UAssetManager::GetTimerManager

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 810 · prototype

```
FTimerManager * UAssetManager::GetTimerManager() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316724)

Комментарий исходника

```
Returns a timer manager that is safe to use for asset loading actions. This will either be the editor or game instance one, or null during very early startup
```

<a id="sym-1291688"></a>

## UAssetManager::BeginDestroy

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 813 · prototype

```
void UAssetManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316711)

Комментарий исходника

```
Overrides
```

<a id="sym-1291689"></a>

## UAssetManager::PostInitProperties

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 815 · prototype

```
void UAssetManager::PostInitProperties()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316712)

<a id="sym-1291690"></a>

## UAssetManager::GetCachedPrimaryAssetEncryptionKeyGuid

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 818 · prototype

```
void UAssetManager::GetCachedPrimaryAssetEncryptionKeyGuid(FPrimaryAssetId InPrimaryAssetId,FGuid & OutGuid)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316714)

Комментарий исходника

```
Get the encryption key guid attached to this primary asset. Can be invalid if the asset is not encrypted
```

<a id="sym-1291691"></a>

## UAssetManager::LoadRedirectorMaps

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 821 · prototype

```
void UAssetManager::LoadRedirectorMaps()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316806)

Комментарий исходника

```
Loads the redirector maps
```

<a id="sym-1291692"></a>

## UAssetManager::RefreshPrimaryAssetDirectory

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 824 · prototype

```
void UAssetManager::RefreshPrimaryAssetDirectory(bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316859)

Комментарий исходника

```
Refresh the entire set of asset data, can call from editor when things have changed dramatically. Will only refresh if force is true or it thinks something has changed
```

<a id="sym-1291693"></a>

## UAssetManager::InvalidatePrimaryAssetDirectory

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 827 · prototype

```
void UAssetManager::InvalidatePrimaryAssetDirectory()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316858)

Комментарий исходника

```
Invalidate cached asset data so it knows to rescan when needed
```

<a id="sym-1291694"></a>

## UAssetManager::WarnAboutInvalidPrimaryAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 830 · prototype

```
void UAssetManager::WarnAboutInvalidPrimaryAsset(const FPrimaryAssetId & PrimaryAssetId,const FString & Message) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316857)

Комментарий исходника

```
Warn about this primary asset id being missing, but only if this is the first time this session
```

<a id="sym-1291695"></a>

## UAssetManager::WriteCustomReport

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 833 · prototype

```
bool UAssetManager::WriteCustomReport(FString FileName,TArray<FString> & FileLines) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316818)

Комментарий исходника

```
Helper function to write out asset reports
```

<a id="sym-1291696"></a>

## UAssetManager::ApplyCustomPrimaryAssetRulesOverride

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 836 · prototype

```
void UAssetManager::ApplyCustomPrimaryAssetRulesOverride(const FPrimaryAssetRulesCustomOverride & CustomOverride)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316833)

Комментарий исходника

```
Apply a single custom primary asset rule, calls function below
```

<a id="sym-1291697"></a>

## UAssetManager::ModifyCook

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 842 · prototype

```
void UAssetManager::ModifyCook(TConstArrayView<const ITargetPlatform * > TargetPlatforms,TArray<FName> & PackagesToCook,TArray<FName> & PackagesToNeverCook)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316869)

Комментарий исходника

```
Gets package names to add to the cook, and packages to never cook even if in startup set memory or referenced
```

<a id="sym-1291698"></a>

## UAssetManager::ModifyDLCCook

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 846 · prototype

```
void UAssetManager::ModifyDLCCook(const FString & DLCName,TConstArrayView<const ITargetPlatform * > TargetPlatforms,TArray<FName> & PackagesToCook,TArray<FName> & PackagesToNeverCook)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316870)

Комментарий исходника

```
Gets package names to add to a DLC cook
```

<a id="sym-1291699"></a>

## UAssetManager::ModifyDLCBasePackages

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 854 · function

```
void UAssetManager::ModifyDLCBasePackages(const ITargetPlatform * TargetPlatform,TArray<FName> & PlatformBasedPackages,TSet<FName> & PackagesToClearResults) const
```

Границы Ctags · строки 854–854

```
854 Пустое тело функции.
```

<a id="sym-1291700"></a>

## UAssetManager::ModifyCookReferences

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 861 · prototype

```
void UAssetManager::ModifyCookReferences(FName PackageName,TArray<FName> & PackagesToCook)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316871)

Комментарий исходника

```
If the given package contains a primary asset, get the packages referenced by its AssetBundleEntries.
Used to inform the cook of should-be-cooked dependencies of PrimaryAssets for PrimaryAssets that
are recorded in the AssetManager but have cooktype Unknown and so are not returned from ModifyCook.
```

<a id="sym-1291701"></a>

## UAssetManager::ShouldCookForPlatform

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 864 · prototype

```
bool UAssetManager::ShouldCookForPlatform(const UPackage * Package,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316875)

Комментарий исходника

```
Returns whether or not a specific UPackage should be cooked for the provied TargetPlatform
```

<a id="sym-1291702"></a>

## UAssetManager::GetPackageCookRule

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 867 · prototype

```
EPrimaryAssetCookRule UAssetManager::GetPackageCookRule(FName PackageName) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316876)

Комментарий исходника

```
Returns cook rule for a package name using Management rules, games should override this to take into account their individual workflows
```

<a id="sym-1291703"></a>

## UAssetManager::CalculateCookRuleUnion

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 875 · prototype

```
EPrimaryAssetCookRule UAssetManager::CalculateCookRuleUnion(const TMap<FPrimaryAssetId,UE::AssetRegistry::EDependencyProperty> & Managers,TOptional<TPair<FPrimaryAssetId,FPrimaryAssetId>> * OutConflictIds) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316877)

Комментарий исходника

```
Helper function for GetPackageCookRule. Given the list of Managers that manage a package, calculate the unioned cookrule for the
package. @see FPrimaryAssetCookRuleUnion::UnionWith. If two managers are in conflict (e.g. one is CookAlways, the other is
ProductionNeverCook), the higher-priority will win. If they have the same priority, the NeverCook rule will win, and the managers
will be reported in the OutConflictIds field.
```

<a id="sym-1291704"></a>

## UAssetManager::VerifyCanCookPackage

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 879 · prototype

```
bool UAssetManager::VerifyCanCookPackage(UE::Cook::ICookInfo * CookInfo,FName PackageName,bool bLogError=true) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316883)

Комментарий исходника

```
Returns true if the specified asset package can be cooked, will error and return false if it is disallowed
```

<a id="sym-1291705"></a>

## UAssetManager::GetPackageChunkIds

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 889 · prototype

```
bool UAssetManager::GetPackageChunkIds(FName PackageName,const ITargetPlatform * TargetPlatform,TArrayView<const int32> ExistingChunkList,TArray<int32> & OutChunkList,TArray<int32> * OutOverrideChunkList=nullptr) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316884)

Комментарий исходника

```
For a given package and platform, return what Chunks it should be assigned to, games can override this as needed. Returns false if no information found 
@param PackageName Package to check chunks for
@param TargetPlatform Can be used to do platform-specific chunking, this is null when previewing in the editor
@param ExistingChunkList List of chunks that the asset was previously assigned to, may be empty
@param OutChunkList List of chunks to actually assign this to
@param OutOverrideChunkList List of chunks that were added due to override rules, not just normal primary asset rules. Tools use this for dependency checking
```

<a id="sym-1291706"></a>

## UAssetManager::GetChunkEncryptionKeyGuid

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 897 · function

```
FGuid UAssetManager::GetChunkEncryptionKeyGuid(int32 InChunkId) const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–897

```
897 Возвращает FGuid()
```

<a id="sym-1291707"></a>

## UAssetManager::GetEncryptedChunkIDsForPackage

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 900 · function

```
TSet<int32> UAssetManager::GetEncryptedChunkIDsForPackage(FName InPackageName) const
```

AST · строки 900–900

```
900 Возвращает TSet<int32>()
```

<a id="sym-1291708"></a>

## UAssetManager::GetUniqueAssetRegistryName

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 907 · function

```
FName UAssetManager::GetUniqueAssetRegistryName(int32 InChunkIndex) const
```

AST · строки 907–907

```
907 Возвращает NAME_None
```

<a id="sym-1291709"></a>

## UAssetManager::GetContentEncryptionGroupChunkID

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 912 · function

```
int32 UAssetManager::GetContentEncryptionGroupChunkID(FName InGroupName) const
```

AST · строки 912–912

```
912 Возвращает INDEX_NONE
```

<a id="sym-1291710"></a>

## UAssetManager::GetPrimaryAssetSetChunkIds

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 915 · prototype

```
bool UAssetManager::GetPrimaryAssetSetChunkIds(const TSet<FPrimaryAssetId> & PrimaryAssetSet,const ITargetPlatform * TargetPlatform,TArrayView<const int32> ExistingChunkList,TArray<int32> & OutChunkList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316886)

Комментарий исходника

```
Returns the list of chunks assigned to the list of primary assets, which is usually a manager list. This is called by GetPackageChunkIds
```

<a id="sym-1291711"></a>

## UAssetManager::GetPrimaryAssetSetChunkIds

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 917 · prototype

```
bool UAssetManager::GetPrimaryAssetSetChunkIds(TConstArrayView<FPrimaryAssetId> PrimaryAssets,const ITargetPlatform * TargetPlatform,TArrayView<const int32> ExistingChunkList,TArray<int32> & OutChunkList) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316887)

<a id="sym-1291712"></a>

## UAssetManager::ReinitializeFromConfig

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 921 · prototype

```
void UAssetManager::ReinitializeFromConfig()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316892)

Комментарий исходника

```
Resets all asset manager data, called in the editor to reinitialize the config
```

<a id="sym-1291713"></a>

## UAssetManager::UpdateManagementDatabase

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 925 · prototype

```
void UAssetManager::UpdateManagementDatabase(bool bForceRefresh)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316862)

Комментарий исходника

```
Updates the asset management database if needed
```

<a id="sym-1291714"></a>

## UAssetManager::UpdateManagementDatabase

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 926 · prototype

```
void UAssetManager::UpdateManagementDatabase(EUpdateManagementDatabaseFlags InFlags=EUpdateManagementDatabaseFlags::BuildChunkMap)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316863)

<a id="sym-1291715"></a>

## UAssetManager::GetChunkManagementMap

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 929 · prototype

```
const TMap<int32,FAssetManagerChunkInfo> & UAssetManager::GetChunkManagementMap() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316867)

Комментарий исходника

```
Returns the chunk information map computed during UpdateManagementDatabase
```

<a id="sym-1291716"></a>

## UAssetManager::UpdateCachedChunkMapAfterCook

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 937 · prototype

```
UE_INTERNAL void UAssetManager::UpdateCachedChunkMapAfterCook(const TSet<FName> & AllCookedPackages,const TSet<FName> & StartupPackages)
```

Комментарий исходника

```
Called post cook to build the chunk map only with the packages which have been cooked.
Provides the StartupPackages which will go into chunk 0.

It's expected this function will set the value of CachedChunkMap which can be used for package chunk assignment.
```

<a id="sym-1291717"></a>

## UAssetManager::ApplyPrimaryAssetLabels

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 940 · prototype

```
void UAssetManager::ApplyPrimaryAssetLabels()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316868)

Комментарий исходника

```
Handles applying Asset Labels and should be overridden to do any game-specific labelling
```

<a id="sym-1291718"></a>

## UAssetManager::RefreshAssetData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 943 · prototype

```
void UAssetManager::RefreshAssetData(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316899)

Комментарий исходника

```
Refreshes cache of asset data for in memory object
```

<a id="sym-1291719"></a>

## UAssetManager::InitializeAssetBundlesFromMetadata

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 957 · prototype

```
void UAssetManager::InitializeAssetBundlesFromMetadata(const UStruct * Struct,const void * StructValue,FAssetBundleData & AssetBundle,FName DebugName=NAME_None) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316900)

Комментарий исходника

```
Initializes asset bundle data from a passed in struct or class, this will read the AssetBundles metadata off the UProperties. As an example this property definition:

UPROPERTY(EditDefaultsOnly, Category=Data, meta = (AssetBundles = "Client,Server"))
TSoftObjectPtr<UCurveTable> CurveTableReference;

Would add the value of CurveTableReference to both the Client and Server asset bundles

@param Struct		UScriptStruct or UClass representing the property hierarchy
@param StructValue	Location in memory of Struct or Object
@param AssetBundle	Bundle that will be filled out
```

<a id="sym-1291720"></a>

## UAssetManager::InitializeAssetBundlesFromMetadata

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 960 · function

```
void UAssetManager::InitializeAssetBundlesFromMetadata(const UObject * Object,FAssetBundleData & AssetBundle) const
```

AST · строки 960–963

```
962 Вызывает InitializeAssetBundlesFromMetadata(Object->GetClass(), Object, AssetBundle, Object->GetFName())
```

<a id="sym-1291721"></a>

## UAssetManager::PreSaveAssetRegistry

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 968 · function

```
void UAssetManager::PreSaveAssetRegistry(const ITargetPlatform * TargetPlatform,const TSet<FName> & InCookedPackages)
```

AST · строки 968–968

```
968 Пустое тело функции.
```

<a id="sym-1291722"></a>

## UAssetManager::PostSaveAssetRegistry

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 973 · function

```
void UAssetManager::PostSaveAssetRegistry()
```

AST · строки 973–973

```
973 Пустое тело функции.
```

<a id="sym-1291723"></a>

## UAssetManager::GetContentEncryptionConfig

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 978 · function

```
void UAssetManager::GetContentEncryptionConfig(FContentEncryptionConfig & OutContentEncryptionConfig)
```

AST · строки 978–978

```
978 Пустое тело функции.
```

<a id="sym-1291724"></a>

## UAssetManager::HandleCookCommand

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 986 · function

```
bool UAssetManager::HandleCookCommand(FStringView Token)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 986–989

```
988 Возвращает false
```

<a id="sym-1291725"></a>

## UAssetManager::GetPakChunkIdToStringMapping

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1005 · function

```
void UAssetManager::GetPakChunkIdToStringMapping(TMap<int32,FString> & ChunkIdStringOverride)
```

AST · строки 1005–1005

```
1005 Пустое тело функции.
```

<a id="sym-1291726"></a>

## UAssetManager::GetPakChunkIdToStringMapping

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1006 · function

```
void UAssetManager::GetPakChunkIdToStringMapping(const FString & PlatformName,TMap<int32,FString> & ChunkIdStringOverride)
```

AST · строки 1006–1006

```
1006 Пустое тело функции.
```

<a id="sym-1291727"></a>

## UAssetManager::GetPakStringToChunkIdMapping

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1014 · prototype

```
void UAssetManager::GetPakStringToChunkIdMapping(TMap<FString,int32> & StringOverrideToChunkId)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316816)

Комментарий исходника

```
Helper to make it easy to get the ChunkId based on the string override for a pakchunk.
see "GetPakChunkIdToStringMapping" for more information

@param ChunkIdStringOverride - Out parameter for getting the chunkID based on the string override.
```

<a id="sym-1291728"></a>

## UAssetManager::GetAssetDataForPathInternal

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1020 · prototype

```
void UAssetManager::GetAssetDataForPathInternal(IAssetRegistry & AssetRegistry,const FString & AssetPath,OUT FAssetData & OutAssetData) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316817)

Комментарий исходника

```
Internal helper function that attempts to get asset data from the specified path; Accounts for possibility of blueprint classes ending in _C
```

<a id="sym-1291729"></a>

## UAssetManager::TryUpdateCachedAssetData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1023 · prototype

```
bool UAssetManager::TryUpdateCachedAssetData(const FPrimaryAssetId & PrimaryAssetId,const FAssetData & NewAssetData,bool bAllowDuplicates)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316744)

Комментарий исходника

```
Updates the asset data cached on the name data; returns false if the asset is not a valid primary asset.
```

<a id="sym-1291730"></a>

## UAssetManager::GetNameData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1026 · prototype

```
FPrimaryAssetData * UAssetManager::GetNameData(const FPrimaryAssetId & PrimaryAssetId,bool bCheckRedirector=true)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316801)

Комментарий исходника

```
Returns the NameData for a specific type/name pair
```

<a id="sym-1291731"></a>

## UAssetManager::GetNameData

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1027 · prototype

```
const FPrimaryAssetData * UAssetManager::GetNameData(const FPrimaryAssetId & PrimaryAssetId,bool bCheckRedirector=true) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316802)

<a id="sym-1291732"></a>

## UAssetManager::OnObjectReferenceListInvalidated

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1029 · prototype

```
void UAssetManager::OnObjectReferenceListInvalidated()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316803)

<a id="sym-1291733"></a>

## UAssetManager::CallPreGarbageCollect

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1031 · prototype

```
void UAssetManager::CallPreGarbageCollect()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316804)

<a id="sym-1291734"></a>

## UAssetManager::PreGarbageCollect

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1032 · prototype

```
void UAssetManager::PreGarbageCollect()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316805)

<a id="sym-1291735"></a>

## UAssetManager::OnAssetStateChangeCompleted

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1036 · function

```
void UAssetManager::OnAssetStateChangeCompleted(FPrimaryAssetId PrimaryAssetId,TSharedPtr<FStreamableHandle> BoundHandle,FStreamableDelegate WrappedDelegate)
```

AST · строки 1036–1036

```
1036 Вызывает checkf(false, TEXT("Deprecated"))
```

<a id="sym-1291736"></a>

## UAssetManager::NotifyOnAssetStateChangeCompleted

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1039 · function

```
void UAssetManager::NotifyOnAssetStateChangeCompleted(const FPrimaryAssetId & PrimaryAssetId)
```

AST · строки 1039–1039

```
1039 Пустое тело функции.
```

<a id="sym-1291737"></a>

## UAssetManager::OnAssetStateChangeCompleted

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1042 · prototype

```
void UAssetManager::OnAssetStateChangeCompleted(TSharedPtr<FStreamableHandle> BoundHandle,FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316774)

Комментарий исходника

```
Called when an internal load handle finishes, handles setting to pending state
```

<a id="sym-1291738"></a>

## UAssetManager::ScanPrimaryAssetTypesFromConfig

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1045 · prototype

```
void UAssetManager::ScanPrimaryAssetTypesFromConfig()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316831)

Комментарий исходника

```
Scans all asset types specified in DefaultGame
```

<a id="sym-1291739"></a>

## UAssetManager::ScanPrimaryAssetRulesFromConfig

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1048 · prototype

```
void UAssetManager::ScanPrimaryAssetRulesFromConfig()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316832)

Комментарий исходника

```
Called to apply the primary asset rule overrides from config
```

<a id="sym-1291740"></a>

## UAssetManager::DoesPrimaryAssetMatchCustomOverride

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1051 · prototype

```
bool UAssetManager::DoesPrimaryAssetMatchCustomOverride(FPrimaryAssetId PrimaryAssetId,const FPrimaryAssetRulesCustomOverride & CustomOverride) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316834)

Комментарий исходника

```
Sees if a specific primary asset passes the custom override filter, subclass this to handle FilterString
```

<a id="sym-1291741"></a>

## UAssetManager::PostInitialAssetScan

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1054 · prototype

```
void UAssetManager::PostInitialAssetScan()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316843)

Комментарий исходника

```
Called after scanning is complete, either from FinishInitialLoading or after the AssetRegistry finishes
```

<a id="sym-1291742"></a>

## UAssetManager::IsPathExcludedFromScan

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1057 · prototype

```
bool UAssetManager::IsPathExcludedFromScan(const FString & Path) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316852)

Комментарий исходника

```
Returns true if path should be excluded from primary asset scans, called from ShouldIncludeInAssetSearch and in the editor
```

<a id="sym-1291743"></a>

## UAssetManager::IsScanningFromInitialConfig

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1060 · prototype

```
bool UAssetManager::IsScanningFromInitialConfig() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316853)

Комментарий исходника

```
Returns true if we're in the middle of handling the initial config, false if this is being called from something else like a plugin
```

<a id="sym-1291744"></a>

## UAssetManager::ShouldIncludeInAssetSearch

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1063 · prototype

```
bool UAssetManager::ShouldIncludeInAssetSearch(const FAssetData & AssetData,const FAssetManagerSearchRules & SearchRules) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316730)

Комментарий исходника

```
Filter function that is called from SearchAssetRegistryPaths, returns true if asset data should be included in search results
```

<a id="sym-1291745"></a>

## UAssetManager::AcquireChunkList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1066 · prototype

```
void UAssetManager::AcquireChunkList(const TArray<int32> & ChunkList,FAssetManagerAcquireResourceDelegate CompleteDelegate,EChunkPriority::Type Priority,TSharedPtr<FStreamableHandle> StalledHandle)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316790)

Комментарий исходника

```
Call to start acquiring a list of chunks
```

<a id="sym-1291746"></a>

## UAssetManager::OnChunkDownloaded

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1069 · prototype

```
void UAssetManager::OnChunkDownloaded(uint32 ChunkId,bool bSuccess)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316799)

Комментарий исходника

```
Called when a new chunk has been downloaded
```

<a id="sym-1291747"></a>

## UAssetManager::LoadAssetListInternal

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1073 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetListInternal(TArray<FSoftObjectPath> && AssetList,FStreamableDelegateWithHandle && DelegateToCall,TAsyncLoadPriority Priority,FString && DebugName)
```

AST · строки 1073–1077

```
1075 Вызывает checkf(false, TEXT("Deprecated"))
1076 Возвращает nullptr
```

<a id="sym-1291748"></a>

## UAssetManager::ShouldSetManager

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1081 · prototype

```
EAssetSetManagerResult::Type UAssetManager::ShouldSetManager(UE::AssetRegistry::FShouldSetManagerContext & Context) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316860)

Комментарий исходника

```
Function used during creating Management references to decide when to recurse and set references
```

<a id="sym-1291749"></a>

## UAssetManager::ShouldSetManager

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1083 · function

```
EAssetSetManagerResult::Type UAssetManager::ShouldSetManager(const FAssetIdentifier & Manager,const FAssetIdentifier & Source,const FAssetIdentifier & Target,UE::AssetRegistry::EDependencyCategory Category,UE::AssetRegistry::EDependencyProperty Properties,EAssetSetManagerFlags::Type Flags) const
```

AST · строки 1083–1087

```
1086 Возвращает EAssetSetManagerResult::DoNotSet
```

<a id="sym-1291750"></a>

## UAssetManager::OnAssetRegistryFilesLoaded

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1090 · prototype

```
void UAssetManager::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316861)

Комментарий исходника

```
Called when asset registry is done loading off disk, will finish any deferred loads
```

<a id="sym-1291751"></a>

## UAssetManager::OnInMemoryAssetCreated

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1093 · prototype

```
void UAssetManager::OnInMemoryAssetCreated(UObject * Object)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316893)

Комментарий исходника

```
Handles updating manager when a new asset is created
```

<a id="sym-1291752"></a>

## UAssetManager::OnInMemoryAssetDeleted

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1096 · prototype

```
void UAssetManager::OnInMemoryAssetDeleted(UObject * Object)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316894)

Комментарий исходника

```
Handles updating manager if deleted object is relevant
```

<a id="sym-1291753"></a>

## UAssetManager::OnObjectPreSave

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1099 · prototype

```
void UAssetManager::OnObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316895)

Комментарий исходника

```
Called when object is saved
```

<a id="sym-1291754"></a>

## UAssetManager::OnAssetRenamed

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1102 · prototype

```
void UAssetManager::OnAssetRenamed(const FAssetData & NewData,const FString & OldPath)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316896)

Комментарий исходника

```
When asset is renamed
```

<a id="sym-1291755"></a>

## UAssetManager::OnAssetRemoved

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1105 · prototype

```
void UAssetManager::OnAssetRemoved(const FAssetData & Data)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316897)

Комментарий исходника

```
When an asset is removed
```

<a id="sym-1291756"></a>

## UAssetManager::RemovePrimaryAssetId

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1108 · prototype

```
void UAssetManager::RemovePrimaryAssetId(const FPrimaryAssetId & PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316898)

Комментарий исходника

```
Try to remove an old asset identifier when it has been deleted/renamed
```

<a id="sym-1291757"></a>

## UAssetManager::GatherPublicAssetsForPackage

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1111 · prototype

```
void UAssetManager::GatherPublicAssetsForPackage(FName PackagePath,TArray<FName> & PackagesToCook) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316874)

Комментарий исходника

```
Scans the respective PackagePath for public assets to include in PackagesToCook
```

<a id="sym-1291758"></a>

## UAssetManager::GatherPublicAssetsForPackage

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1114 · prototype

```
void UAssetManager::GatherPublicAssetsForPackage(FName PackagePath,TSet<FSoftObjectPath> & AssetsToCook) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316872)

Комментарий исходника

```
Scans the respective PackagePath for public assets to include in AssetsToCook
```

<a id="sym-1291759"></a>

## UAssetManager::PreBeginPIE

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1117 · prototype

```
void UAssetManager::PreBeginPIE(bool bStartSimulate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316888)

Комментарий исходника

```
Called right before PIE starts, will refresh asset directory and can be overriden to preload assets
```

<a id="sym-1291760"></a>

## UAssetManager::EndPIE

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1120 · prototype

```
void UAssetManager::EndPIE(bool bStartSimulate)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316889)

Комментарий исходника

```
Called after PIE ends, resets loading state
```

<a id="sym-1291761"></a>

## UAssetManager::BuildChunkMap

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1130 · prototype

```
TMap<int32,FAssetManagerChunkInfo> UAssetManager::BuildChunkMap(const TSet<FName> & PackagesToUpdateChunksFor) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316890)

Комментарий исходника

```
Used by UpdateManagementDatabase to build the CachedChunkMap.
Should return a new cachedChunkMap.

@param PackagesToUpdateChunksFor - the packages needing chunk assignment as part of the management database update.
@return a new CachedChunkMap to be used.
```

<a id="sym-1291762"></a>

## UAssetManager::BuildChunkMap

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1141 · prototype

```
TMap<int32,FAssetManagerChunkInfo> UAssetManager::BuildChunkMap(const TSet<FName> & PackagesToUpdateChunksFor,const TSet<FName> & StartupPackages,const TSet<FName> & PackageThatWereCooked) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316891)

Комментарий исходника

```
Used by UpdateManagementDatabase and at the end of the cook to build the CachedChunkMap.
Should return a new cachedChunkMap.

@param PackagesToUpdateChunksFor - the packages needing chunk assignment as part of the management database update.
@param StartupPackages - All the known startup packages. When called from UpdateManagementDatabase, this will be empty.
@param PackageThatWereCooked - All the known packages that were cooked. When called from UpdateManagementDatabase, this will be empty.
@return a new CachedChunkMap to be used.
```

<a id="sym-1291763"></a>

## UAssetManager::InternalAddAssetScanPath

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1286 · prototype

```
void UAssetManager::InternalAddAssetScanPath(FPrimaryAssetTypeData & TypeData,const FString & AssetScanPath)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316737)

<a id="sym-1291764"></a>

## UAssetManager::InitializeAssetBundlesFromMetadata_Recursive

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1290 · prototype

```
void UAssetManager::InitializeAssetBundlesFromMetadata_Recursive(const UStruct * Struct,const void * StructValue,FAssetBundleData & AssetBundle,FName DebugName,TSet<const void * > & AllVisitedStructValues) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316901)

Комментарий исходника

```
Recursive handler for InitializeAssetBundlesFromMetadata
```

<a id="sym-1291765"></a>

## UAssetManager::LoadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1310 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,UE::FSourceLocation Location)
```

AST · строки 1310–1317

```
1312 Объявляет — FAssetManagerLoadParams LoadParams;
1313 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(DelegateToCall)
1314 Записывает в LoadParams.Priority значение Priority
1316 Возвращает LoadPrimaryAssets(AssetsToLoad, LoadBundles, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1291766"></a>

## UAssetManager::LoadPrimaryAsset

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1319 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAsset(const FPrimaryAssetId & AssetToLoad,const TArray<FName> & LoadBundles,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,UE::FSourceLocation Location)
```

AST · строки 1319–1326

```
1321 Объявляет — FAssetManagerLoadParams LoadParams;
1322 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(DelegateToCall)
1323 Записывает в LoadParams.Priority значение Priority
1325 Возвращает LoadPrimaryAsset(AssetToLoad, LoadBundles, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1291767"></a>

## UAssetManager::LoadPrimaryAssetsWithType

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1328 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadPrimaryAssetsWithType(FPrimaryAssetType PrimaryAssetType,const TArray<FName> & LoadBundles,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,UE::FSourceLocation Location)
```

AST · строки 1328–1335

```
1330 Объявляет — FAssetManagerLoadParams LoadParams;
1331 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(DelegateToCall)
1332 Записывает в LoadParams.Priority значение Priority
1334 Возвращает LoadPrimaryAssetsWithType(PrimaryAssetType, LoadBundles, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1291768"></a>

## UAssetManager::ChangeBundleStateForPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1337 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToChange,const TArray<FName> & AddBundles,const TArray<FName> & RemoveBundles,bool bRemoveAllBundles,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,UE::FSourceLocation Location)
```

AST · строки 1337–1344

```
1339 Объявляет — FAssetManagerLoadParams LoadParams;
1340 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(MoveTemp(DelegateToCall))
1341 Записывает в LoadParams.Priority значение Priority
1343 Возвращает ChangeBundleStateForPrimaryAssets(AssetsToChange, AddBundles, RemoveBundles, bRemoveAllBundles, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1291769"></a>

## UAssetManager::ChangeBundleStateForMatchingPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1346 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::ChangeBundleStateForMatchingPrimaryAssets(const TArray<FName> & NewBundles,const TArray<FName> & OldBundles,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,UE::FSourceLocation Location)
```

AST · строки 1346–1353

```
1348 Объявляет — FAssetManagerLoadParams LoadParams;
1349 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(DelegateToCall)
1350 Записывает в LoadParams.Priority значение Priority
1352 Возвращает ChangeBundleStateForMatchingPrimaryAssets(NewBundles, OldBundles, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1291770"></a>

## UAssetManager::PreloadPrimaryAssets

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1355 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::PreloadPrimaryAssets(const TArray<FPrimaryAssetId> & AssetsToLoad,const TArray<FName> & LoadBundles,bool bLoadRecursive,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,UE::FSourceLocation Location)
```

AST · строки 1355–1362

```
1357 Объявляет — FAssetManagerLoadParams LoadParams;
1358 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(MoveTemp(DelegateToCall))
1359 Записывает в LoadParams.Priority значение Priority
1361 Возвращает PreloadPrimaryAssets(AssetsToLoad, LoadBundles, bLoadRecursive, MoveTemp(LoadParams), MoveTemp(Location))
```

<a id="sym-1291771"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1364 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(const TArray<FSoftObjectPath> & AssetList,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,FString && DebugName,UE::FSourceLocation && Location)
```

AST · строки 1364–1376

```
1371 Объявляет — FAssetManagerLoadParams LoadParams;
1372 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(MoveTemp(DelegateToCall))
1373 Записывает в LoadParams.Priority значение Priority
1375 Возвращает LoadAssetList(CopyTemp(AssetList), MoveTemp(LoadParams), MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-1291772"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1378 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(TArray<FSoftObjectPath> && AssetList,FStreamableDelegate DelegateToCall,TAsyncLoadPriority Priority,FString && DebugName,UE::FSourceLocation && Location)
```

AST · строки 1378–1390

```
1385 Объявляет — FAssetManagerLoadParams LoadParams;
1386 Записывает в LoadParams.OnComplete значение UE::StreamableManager::Private::WrapDelegate(MoveTemp(DelegateToCall))
1387 Записывает в LoadParams.Priority значение Priority
1389 Возвращает LoadAssetList(MoveTemp(AssetList), MoveTemp(LoadParams), MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-1291773"></a>

## UAssetManager::LoadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1392 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::LoadAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName,UE::FSourceLocation && Location)
```

AST · строки 1392–1399

```
1398 Возвращает LoadAssetList(CopyTemp(AssetList), MoveTemp(LoadParams), MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-1291774"></a>

## UAssetManager::DownloadAssetList

Source/Runtime/Engine/Classes/Engine/AssetManager.h, строка 1401 · function

```
TSharedPtr<FStreamableHandle> UAssetManager::DownloadAssetList(const TArray<FSoftObjectPath> & AssetList,FAssetManagerLoadParams && LoadParams,FString && DebugName,UE::FSourceLocation && Location)
```

AST · строки 1401–1408

```
1407 Возвращает DownloadAssetList(CopyTemp(AssetList), MoveTemp(LoadParams), MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-1291775"></a>

## operator ==

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 21 · function

```
bool operator ==(const FAssetManagerRedirect & A,const FAssetManagerRedirect & B)
```

AST · строки 21–24

```
23 Возвращает A.Old == B.Old && A.New == B.New
```

<a id="sym-1291776"></a>

## UAssetManagerSettings::UAssetManagerSettings

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 72 · function

```
UAssetManagerSettings::UAssetManagerSettings()
```

AST · строки 72–77

```
73 Инициализирует — : bOnlyCookProductionAssets(false) , bShouldGuessTypeAndNameInEditor(true) , bShouldAcquireMissingChunksOnLoad(false) , bShouldWarnAboutInvalidAssets(true)
77 Пустое тело функции.
```

<a id="sym-1291777"></a>

## UAssetManagerSettings::PostReloadConfig

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 137 · prototype

```
void UAssetManagerSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316913)

<a id="sym-1291778"></a>

## UAssetManagerSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 140 · prototype

```
void UAssetManagerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316915)

<a id="sym-1291779"></a>

## UAssetManagerSettings::PreEditChange

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 141 · prototype

```
void UAssetManagerSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316918)

<a id="sym-1291780"></a>

## UAssetManagerSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 142 · prototype

```
void UAssetManagerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316919)

<a id="sym-1291781"></a>

## UAssetManagerSettings::ApplyMetaDataTagsSettings

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 145 · prototype

```
void UAssetManagerSettings::ApplyMetaDataTagsSettings()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316916)

<a id="sym-1291782"></a>

## UAssetManagerSettings::ClearMetaDataTagsSettings

Source/Runtime/Engine/Classes/Engine/AssetManagerSettings.h, строка 146 · prototype

```
void UAssetManagerSettings::ClearMetaDataTagsSettings()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316917)

<a id="sym-1291783"></a>

## FPrimaryAssetRules::FPrimaryAssetRules

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 86 · function

```
FPrimaryAssetRules::FPrimaryAssetRules()
```

AST · строки 86–89

```
87 Инициализирует — : Priority(-1), ChunkId(-1), bApplyRecursively(true), CookRule(EPrimaryAssetCookRule::Unknown)
88 Пустое тело функции.
```

<a id="sym-1291784"></a>

## FPrimaryAssetRules::operator ==

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 91 · function

```
bool FPrimaryAssetRules::operator ==(const FPrimaryAssetRules & Other) const
```

AST · строки 91–97

```
93 Возвращает Priority == Other.Priority && bApplyRecursively == Other.bApplyRecursively && ChunkId == Other.ChunkId && CookRule == Other.CookRule
```

<a id="sym-1291785"></a>

## FPrimaryAssetRules::IsDefault

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 100 · prototype

```
bool FPrimaryAssetRules::IsDefault() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316908)

Комментарий исходника

```
Checks if all rules are the same as the default. If so this will be ignored.
```

<a id="sym-1291786"></a>

## FPrimaryAssetRules::OverrideRules

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 103 · prototype

```
void FPrimaryAssetRules::OverrideRules(const FPrimaryAssetRules & OverrideRules)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316909)

Комментарий исходника

```
Override non-default rules from an override struct.
```

<a id="sym-1291787"></a>

## FPrimaryAssetRules::PropagateCookRules

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 106 · prototype

```
void FPrimaryAssetRules::PropagateCookRules(const FPrimaryAssetRules & ParentRules)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316911)

Комментарий исходника

```
Propagate cook rules from parent to child, won't override non-default values.
```

<a id="sym-1291788"></a>

## FPrimaryAssetRulesExplicitOverride::FPrimaryAssetRulesExplicitOverride

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 118 · function

```
FPrimaryAssetRulesExplicitOverride::FPrimaryAssetRulesExplicitOverride()
```

AST · строки 118–121

```
119 Инициализирует — : bOverridePriority(false), bOverrideApplyRecursively(false), bOverrideChunkId(false), bOverrideCookRule(false)
120 Пустое тело функции.
```

<a id="sym-1291789"></a>

## FPrimaryAssetRulesExplicitOverride::HasAnyOverride

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 123 · function

```
bool FPrimaryAssetRulesExplicitOverride::HasAnyOverride() const
```

AST · строки 123–123

```
123 Возвращает bOverridePriority || bOverrideApplyRecursively || bOverrideChunkId || bOverrideCookRule
```

<a id="sym-1291790"></a>

## FPrimaryAssetRulesExplicitOverride::OverrideRulesExplicitly

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 126 · prototype

```
void FPrimaryAssetRulesExplicitOverride::OverrideRulesExplicitly(FPrimaryAssetRules & RulesToOverride) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316910)

Комментарий исходника

```
Override non-default rules from an override struct.
```

<a id="sym-1291791"></a>

## FPrimaryAssetTypeInfo::FPrimaryAssetTypeInfo

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 192 · function

```
FPrimaryAssetTypeInfo::FPrimaryAssetTypeInfo()
```

AST · строки 192–192

```
192 Инициализирует — : AssetBaseClass(UObject::StaticClass()), AssetBaseClassLoaded(UObject::StaticClass()), bHasBlueprintClasses(false), bIsEditorOnly(false), bIsDynamicAsset(false), NumberOfAssets(0)
192 Пустое тело функции.
```

<a id="sym-1291792"></a>

## FPrimaryAssetTypeInfo::FPrimaryAssetTypeInfo

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 195 · function

```
FPrimaryAssetTypeInfo::FPrimaryAssetTypeInfo(FName InPrimaryAssetType,UClass * InAssetBaseClass,bool bInHasBlueprintClasses,bool bInIsEditorOnly)
```

AST · строки 195–198

```
196 Инициализирует — : PrimaryAssetType(InPrimaryAssetType), AssetBaseClass(InAssetBaseClass), AssetBaseClassLoaded(InAssetBaseClass), bHasBlueprintClasses(bInHasBlueprintClasses), bIsEditorOnly(bInIsEditorOnly), bIsDynamicAsset(false), NumberOfAssets(0)
197 Пустое тело функции.
```

<a id="sym-1291793"></a>

## FPrimaryAssetTypeInfo::FPrimaryAssetTypeInfo

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 200 · function

```
FPrimaryAssetTypeInfo::FPrimaryAssetTypeInfo(FName InPrimaryAssetType,UClass * InAssetBaseClass,bool bInHasBlueprintClasses,bool bInIsEditorOnly,TArray<FDirectoryPath> && InDirectories,TArray<FSoftObjectPath> && InSpecificAssets)
```

AST · строки 200–211

```
201 Инициализирует — : PrimaryAssetType(InPrimaryAssetType) , AssetBaseClass(InAssetBaseClass) , AssetBaseClassLoaded(InAssetBaseClass) , bHasBlueprintClasses(bInHasBlueprintClasses) , bIsEditorOnly(bInIsEditorOnly) , Directories(MoveTemp(InDirectories)) , SpecificAssets(MoveTemp(InSpecificAssets)) , bIsDynamicAsset(false) , NumberOfAssets(0)
210 Пустое тело функции.
```

<a id="sym-1291794"></a>

## FPrimaryAssetTypeInfo::GetAssetBaseClass

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 214 · function

```
const TSoftClassPtr<UObject> & FPrimaryAssetTypeInfo::GetAssetBaseClass() const
```

Границы Ctags · строки 214–217

```
216 Возвращает AssetBaseClass
```

<a id="sym-1291795"></a>

## FPrimaryAssetTypeInfo::SetAssetBaseClass

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 220 · function

```
void FPrimaryAssetTypeInfo::SetAssetBaseClass(const TSoftClassPtr<UObject> & InAssetBaseClass)
```

AST · строки 220–226

```
222 Если (ensure(CanModifyConfigData()))
224   Записывает в AssetBaseClass значение InAssetBaseClass
```

<a id="sym-1291796"></a>

## FPrimaryAssetTypeInfo::GetDirectories

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 229 · function

```
const TArray<FDirectoryPath> & FPrimaryAssetTypeInfo::GetDirectories() const
```

Границы Ctags · строки 229–232

```
231 Возвращает Directories
```

<a id="sym-1291797"></a>

## FPrimaryAssetTypeInfo::GetDirectories

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 235 · function

```
TArray<FDirectoryPath> & FPrimaryAssetTypeInfo::GetDirectories()
```

Границы Ctags · строки 235–239

```
237 Вызывает ensure(CanModifyConfigData())
238 Возвращает Directories
```

<a id="sym-1291798"></a>

## FPrimaryAssetTypeInfo::GetSpecificAssets

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 242 · function

```
const TArray<FSoftObjectPath> & FPrimaryAssetTypeInfo::GetSpecificAssets() const
```

Границы Ctags · строки 242–245

```
244 Возвращает SpecificAssets
```

<a id="sym-1291799"></a>

## FPrimaryAssetTypeInfo::GetSpecificAssets

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 248 · function

```
TArray<FSoftObjectPath> & FPrimaryAssetTypeInfo::GetSpecificAssets()
```

Границы Ctags · строки 248–252

```
250 Вызывает ensure(CanModifyConfigData())
251 Возвращает SpecificAssets
```

<a id="sym-1291800"></a>

## FPrimaryAssetTypeInfo::HasValidConfigData

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 255 · prototype

```
bool FPrimaryAssetTypeInfo::HasValidConfigData() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316904)

Комментарий исходника

```
Returns true if this has valid config data that can be converted into runtime data as needed, this may be false for runtime only info
```

<a id="sym-1291801"></a>

## FPrimaryAssetTypeInfo::HasValidRuntimeData

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 258 · prototype

```
bool FPrimaryAssetTypeInfo::HasValidRuntimeData() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316906)

Комментарий исходника

```
Returns true if this has valid runtime data because FillRuntimeData was previously called
```

<a id="sym-1291802"></a>

## FPrimaryAssetTypeInfo::CanModifyConfigData

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 261 · prototype

```
bool FPrimaryAssetTypeInfo::CanModifyConfigData() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316905)

Комментарий исходника

```
Returns true if it is safe to modify config data as it has not been turned into runtime data yet
```

<a id="sym-1291803"></a>

## FPrimaryAssetTypeInfo::FillRuntimeData

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 264 · prototype

```
void FPrimaryAssetTypeInfo::FillRuntimeData(bool & bIsValid,bool & bBaseClassWasLoaded)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316907)

Комментарий исходника

```
Fills out transient variables based on parsed ones. Sets status bools saying rather data is valid, and rather it had to synchronously load the base class
```

<a id="sym-1291804"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 287 · prototype

```
ENUM_CLASS_FLAGS(EAssetManagerFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1291805"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 290 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FAssetManagerShouldIncludeDelegate,const struct FAssetData &,const struct FAssetManagerSearchRules &)
```

Явное объявление · строки 290–290

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAssetManagerShouldIncludeDelegate,const struct FAssetData &,const struct FAssetManagerSearchRules &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1291806"></a>

## FAssetManagerSearchRules::AreRulesSet

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 334 · prototype

```
bool FAssetManagerSearchRules::AreRulesSet() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316912)

Комментарий исходника

```
Returns true if there are any rules set that need to be verified
```

<a id="sym-1291807"></a>

## FPrimaryAssetCookRuleUnion::UnionWith

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 368 · prototype

```
void FPrimaryAssetCookRuleUnion::UnionWith(EPrimaryAssetCookRule CookRule,bool bDirectReference,const FPrimaryAssetId & Id,int32 Priority)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316878)

Комментарий исходника

```
Add the information from another manager to the Union.

@param CookRule The CookRule in the manager's FPrimaryAssetRules. CookRules that add references (AlwaysCook,
DevelopmentAlwaysCook) apply an inclusion for their production level (Production or Development) and all lower
levels. (e.g. AlwaysCooked applies an inclusion for both Production and Development). CookRules that add
exclusions (NeverCook, ProductionNeverCook, DevelopmentAlwaysProductionNeverCook) apply an exclusion for their
production level and all higher levels (e.g. NeverCooked applies an exclusion for both Production and
Development.) Inclusions for each level are unioned, and exclusions for each level are unioned.

@param bDirectReference Whether the manager's reference to the asset being managed is direct. Inclusions
(AlwaysCook, DevelopmentAlwaysCook) apply transitively - both direct and indirect references apply the
inclusion. Exclusions (NeverCook, ProductionNeverCook, DevelopmentAlwaysProductionNeverCook) apply only to
direct references. e.g. 
PrimaryAssetId A has DevelopmentAlwaysProductionNeverCook
A -> B
B -> C
B == DevelopmentAlwaysProductionNeverCook
C == DevelopmentAlwaysProductionUnknownCook

@param Id Record of the Manager that has the reference to the asset, used for error feedback if there is
a conflict.

@param Priority The Manager's Priority. In the case of a conflict between two managers (one excluding and one
including at the same level), if the priorities are different this is not an error, and the exclusion or
inclusion directive from the higher-priority mangager will be kept. If the priorities are equal, the exclusion
will be kept and a conflict result will be returned from GetRule.
```

<a id="sym-1291808"></a>

## FPrimaryAssetCookRuleUnion::GetRule

Source/Runtime/Engine/Classes/Engine/AssetManagerTypes.h, строка 374 · prototype

```
EPrimaryAssetCookRule FPrimaryAssetCookRuleUnion::GetRule(TOptional<TTuple<FPrimaryAssetId,FPrimaryAssetId>> * OutConflictIds)
```

[Разбор связанной реализации](symbols-1317.md#sym-1316881)

Комментарий исходника

```
Get the result of the unions up to this point. If OutConflictIds is non-null, it will be cleared if there
are no conflicts, and will be set to the Ids that have a conflict between inclusion and exclusion.
```

<a id="sym-1291809"></a>

## UAssetUserData::Draw

Source/Runtime/Engine/Classes/Engine/AssetUserData.h, строка 19 · function

```
void UAssetUserData::Draw(class FPrimitiveDrawInterface * PDI,const class FSceneView * View) const
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1291810"></a>

## UAssetUserData::DrawCanvas

Source/Runtime/Engine/Classes/Engine/AssetUserData.h, строка 22 · function

```
void UAssetUserData::DrawCanvas(class FCanvas & Canvas,class FSceneView & View) const
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1291811"></a>

## UAssetUserData::PostEditChangeOwner

Source/Runtime/Engine/Classes/Engine/AssetUserData.h, строка 27 · function

```
void UAssetUserData::PostEditChangeOwner()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1291812"></a>

## UAssetUserData::PostEditChangeOwner

Source/Runtime/Engine/Classes/Engine/AssetUserData.h, строка 29 · function

```
void UAssetUserData::PostEditChangeOwner(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 29–29

```
29 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PostEditChangeOwner();
29 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1291813"></a>

## UAssetUserData::Merge

Source/Runtime/Engine/Classes/Engine/AssetUserData.h, строка 34 · function

```
bool UAssetUserData::Merge(const TNotNull<UAssetUserData * > Other)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-1291814"></a>

## FBaseAttenuationSettings::~FBaseAttenuationSettings

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 60 · prototype

```
GENERATED_USTRUCT_BODY () FBaseAttenuationSettings::~FBaseAttenuationSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1291815"></a>

## FBaseAttenuationSettings::FBaseAttenuationSettings

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 109 · prototype

```
FBaseAttenuationSettings::FBaseAttenuationSettings()
```

[Разбор связанной реализации](symbols-1317.md#sym-1316980)

<a id="sym-1291816"></a>

## FBaseAttenuationSettings::CollectAttenuationShapesForVisualization

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 120 · prototype

```
void FBaseAttenuationSettings::CollectAttenuationShapesForVisualization(TMultiMap<EAttenuationShape::Type,AttenuationShapeDetails> & ShapeDetailsMap) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316989)

<a id="sym-1291817"></a>

## FBaseAttenuationSettings::GetMaxDimension

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 121 · prototype

```
float FBaseAttenuationSettings::GetMaxDimension() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316982)

<a id="sym-1291818"></a>

## FBaseAttenuationSettings::GetMaxFalloffDistance

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 123 · prototype

```
float FBaseAttenuationSettings::GetMaxFalloffDistance() const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316983)

<a id="sym-1291819"></a>

## FBaseAttenuationSettings::Evaluate

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 125 · prototype

```
float FBaseAttenuationSettings::Evaluate(const FTransform & Origin,FVector Location,float DistanceScale=1.f) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316984)

<a id="sym-1291820"></a>

## FBaseAttenuationSettings::AttenuationEval

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 127 · prototype

```
float FBaseAttenuationSettings::AttenuationEval(float Distance,float Falloff,float DistanceScale=1.f) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316985)

<a id="sym-1291821"></a>

## FBaseAttenuationSettings::AttenuationEvalBox

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 128 · prototype

```
float FBaseAttenuationSettings::AttenuationEvalBox(const FTransform & Origin,FVector Location,float DistanceScale=1.f) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316986)

<a id="sym-1291822"></a>

## FBaseAttenuationSettings::AttenuationEvalCapsule

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 129 · prototype

```
float FBaseAttenuationSettings::AttenuationEvalCapsule(const FTransform & Origin,FVector Location,float DistanceScale=1.f) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316987)

<a id="sym-1291823"></a>

## FBaseAttenuationSettings::AttenuationEvalCone

Source/Runtime/Engine/Classes/Engine/Attenuation.h, строка 130 · prototype

```
float FBaseAttenuationSettings::AttenuationEvalCone(const FTransform & Origin,FVector Location,float DistanceScale=1.f) const
```

[Разбор связанной реализации](symbols-1317.md#sym-1316988)

<a id="sym-1291824"></a>

## UAutoDestroySubsystem::RegisterActor

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 31 · prototype

```
bool UAutoDestroySubsystem::RegisterActor(AActor * ActorToRegister)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326560)

Комментарий исходника

```
Registers the given actor if it has the bAutoDestroyWhenFinished flag set

@return True if actor registered
```

<a id="sym-1291825"></a>

## UAutoDestroySubsystem::UnregisterActor

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 38 · prototype

```
bool UAutoDestroySubsystem::UnregisterActor(AActor * ActorToRemove)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326562)

Комментарий исходника

```
Remove this actor from the array of actors to poll with this subsystem

@return	True if this actor was removed
```

<a id="sym-1291826"></a>

## UAutoDestroySubsystem::GetTickableTickType

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 44 · prototype

```
ETickableTickType UAutoDestroySubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326565)

<a id="sym-1291827"></a>

## UAutoDestroySubsystem::Tick

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 50 · prototype

```
void UAutoDestroySubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326566)

Комментарий исходника

```
Update any Actors that have bAutoDestroyWhenFinished set to true. 
If the actor should be destroyed, then destroy it and it's components
```

<a id="sym-1291828"></a>

## UAutoDestroySubsystem::GetStatId

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 52 · function

```
TStatId UAutoDestroySubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAutoDestroySubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAutoDestroySubsystem, STATGROUP_Tickables)
```

<a id="sym-1291829"></a>

## UAutoDestroySubsystem::Deinitialize

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 58 · prototype

```
void UAutoDestroySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326559)

Комментарий исходника

```
~USubsystem interface
```

<a id="sym-1291830"></a>

## UAutoDestroySubsystem::OnActorEndPlay

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 65 · prototype

```
void UAutoDestroySubsystem::OnActorEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326561)

Комментарий исходника

```
Callback for a registered actor's End Play so we can remove it from our known actors
```

<a id="sym-1291831"></a>

## UAutoDestroySubsystem::CheckLatentActionsOnActor

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 70 · prototype

```
bool UAutoDestroySubsystem::CheckLatentActionsOnActor(FLatentActionManager & LatentActionManager,AActor * ActorToCheck,float WorldDeltaTime)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326563)

Комментарий исходника

```
Returns true if there are no latent actions on the given actor or the actor cannot have latent actions
```

<a id="sym-1291832"></a>

## UAutoDestroySubsystem::ActorComponentsAreReadyForDestroy

Source/Runtime/Engine/Classes/Engine/AutoDestroySubsystem.h, строка 75 · prototype

```
bool UAutoDestroySubsystem::ActorComponentsAreReadyForDestroy(AActor * const ActorToCheck)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326564)

Комментарий исходника

```
Check each component on the given actor and if they are all ready for auto destroy, return true
```

<a id="sym-1291833"></a>

## IBlendableInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 97 · prototype

```
IBlendableInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1291834"></a>

## FPostProcessMaterialNode::FPostProcessMaterialNode

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 106 · function

```
FPostProcessMaterialNode::FPostProcessMaterialNode()
```

AST · строки 106–110

```
107 Инициализирует — : MaterialInterface(0), bIsMID(false), Location(BL_MAX), Priority(0)
109 Вызывает check(!IsValid())
```

<a id="sym-1291835"></a>

## FPostProcessMaterialNode::FPostProcessMaterialNode

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 113 · function

```
FPostProcessMaterialNode::FPostProcessMaterialNode(UMaterialInterface * InMaterialInterface,EBlendableLocation InLocation,int32 InPriority,bool InbIsBlendable)
```

AST · строки 113–117

```
114 Инициализирует — : MaterialInterface(InMaterialInterface), bIsMID(false), Location(InLocation), Priority(InPriority), bIsBlendable(InbIsBlendable)
116 Вызывает check(IsValid())
```

<a id="sym-1291836"></a>

## FPostProcessMaterialNode::FPostProcessMaterialNode

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 120 · function

```
FPostProcessMaterialNode::FPostProcessMaterialNode(UMaterialInstanceDynamic * InMID,EBlendableLocation InLocation,int32 InPriority,bool InbIsBlendable)
```

AST · строки 120–124

```
121 Инициализирует — : MaterialInterface((UMaterialInterface*)InMID), bIsMID(true), Location(InLocation), Priority(InPriority), bIsBlendable(InbIsBlendable)
123 Вызывает check(IsValid())
```

<a id="sym-1291837"></a>

## FPostProcessMaterialNode::GetMaterialInterface

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 126 · function

```
UMaterialInterface * FPostProcessMaterialNode::GetMaterialInterface() const
```

AST · строки 126–126

```
126 Возвращает MaterialInterface
```

<a id="sym-1291838"></a>

## FPostProcessMaterialNode::GetMID

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 128 · function

```
UMaterialInstanceDynamic * FPostProcessMaterialNode::GetMID() const
```

AST · строки 128–128

```
128 Вызывает check(bIsMID)
128 Возвращает (UMaterialInstanceDynamic*)MaterialInterface
```

<a id="sym-1291839"></a>

## FPostProcessMaterialNode::GetFName

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 131 · function

```
const FName & FPostProcessMaterialNode::GetFName()
```

Границы Ctags · строки 131–136

```
133 Объявляет — static const FName Name = FName("FPostProcessMaterialNode");
135 Возвращает Name
```

<a id="sym-1291840"></a>

## FPostProcessMaterialNode::FCompare::operator ()

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 140 · function

```
bool FPostProcessMaterialNode::FCompare::operator ()(const FPostProcessMaterialNode & P1,const FPostProcessMaterialNode & P2) const
```

AST · строки 140–149

```
142 Если (P1.Location < P2.Location)
142   Возвращает true
143 Если (P1.Location > P2.Location)
143   Возвращает false
145 Если (P1.Priority < P2.Priority)
145   Возвращает true
146 Если (P1.Priority > P2.Priority)
146   Возвращает false
148 Возвращает false
```

<a id="sym-1291841"></a>

## FPostProcessMaterialNode::GetLocation

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 152 · function

```
EBlendableLocation FPostProcessMaterialNode::GetLocation() const
```

AST · строки 152–152

```
152 Возвращает Location
```

<a id="sym-1291842"></a>

## FPostProcessMaterialNode::GetPriority

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 153 · function

```
int32 FPostProcessMaterialNode::GetPriority() const
```

AST · строки 153–153

```
153 Возвращает Priority
```

<a id="sym-1291843"></a>

## FPostProcessMaterialNode::GetIsBlendable

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 154 · function

```
bool FPostProcessMaterialNode::GetIsBlendable() const
```

AST · строки 154–154

```
154 Возвращает bIsBlendable
```

<a id="sym-1291844"></a>

## FPostProcessMaterialNode::IsValid

Source/Runtime/Engine/Classes/Engine/BlendableInterface.h, строка 156 · function

```
bool FPostProcessMaterialNode::IsValid() const
```

Результат определяет оператор != для левого операнда MaterialInterface и правого операнда 0.

AST · строки 156–156

```
156 Возвращает MaterialInterface != 0
```

<a id="sym-1291845"></a>

## ABlockingVolume::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Engine/BlockingVolume.h, строка 22 · prototype

```
void ABlockingVolume::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318181)

<a id="sym-1291846"></a>

## ABlockingVolume::PostEditChangeChainProperty

Source/Runtime/Engine/Classes/Engine/BlockingVolume.h, строка 23 · prototype

```
void ABlockingVolume::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318182)

<a id="sym-1291847"></a>

## FBlueprintMacroCosmeticInfo::FBlueprintMacroCosmeticInfo

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 119 · function

```
FBlueprintMacroCosmeticInfo::FBlueprintMacroCosmeticInfo()
```

AST · строки 119–122

```
120 Инициализирует — : bContainsLatentNodes(false)
121 Пустое тело функции.
```

<a id="sym-1291848"></a>

## FKismetCompilerOptions::DoesRequireBytecodeGeneration

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 159 · function

```
bool FKismetCompilerOptions::DoesRequireBytecodeGeneration() const
```

AST · строки 159–163

```
161 Возвращает (CompileType == EKismetCompileType::Full) || (CompileType == EKismetCompileType::BytecodeOnly)
```

<a id="sym-1291849"></a>

## FKismetCompilerOptions::FKismetCompilerOptions

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 165 · function

```
FKismetCompilerOptions::FKismetCompilerOptions()
```

AST · строки 165–174

```
166 Инициализирует — : CompileType(EKismetCompileType::Full) , bSaveIntermediateProducts(false) , bRegenerateSkelton(true) , bIsDuplicationInstigated(false) , bReinstanceAndStubOnFailure(true) , bSkipDefaultObjectValidation(false) , bSkipFiBSearchMetaUpdate(false)
173 Пустое тело функции.
```

<a id="sym-1291850"></a>

## FBPVariableMetaDataEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 181 · prototype

```
FBPVariableMetaDataEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291851"></a>

## FBPVariableMetaDataEntry::FBPVariableMetaDataEntry

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 191 · function

```
FBPVariableMetaDataEntry::FBPVariableMetaDataEntry()
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1291852"></a>

## FBPVariableMetaDataEntry::FBPVariableMetaDataEntry

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 192 · function

```
FBPVariableMetaDataEntry::FBPVariableMetaDataEntry(const FName InKey,FString InValue)
```

AST · строки 192–195

```
193 Инициализирует — : DataKey(InKey) , DataValue(MoveTemp(InValue))
195 Пустое тело функции.
```

<a id="sym-1291853"></a>

## FBPVariableDescription::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 203 · prototype

```
FBPVariableDescription::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291854"></a>

## FBPVariableDescription::FBPVariableDescription

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 243 · prototype

```
FBPVariableDescription::FBPVariableDescription()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318185)

<a id="sym-1291855"></a>

## FBPVariableDescription::SetMetaData

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 246 · prototype

```
void FBPVariableDescription::SetMetaData(FName Key,FString Value)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318189)

Комментарий исходника

```
Set a metadata value on the variable
```

<a id="sym-1291856"></a>

## FBPVariableDescription::GetMetaData

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 248 · prototype

```
const FString & FBPVariableDescription::GetMetaData(FName Key) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318188)

Комментарий исходника

```
Gets a metadata value on the variable; asserts if the value isn't present.  Check for validiy using FindMetaDataEntryIndexForKey.
```

<a id="sym-1291857"></a>

## FBPVariableDescription::RemoveMetaData

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 250 · prototype

```
void FBPVariableDescription::RemoveMetaData(FName Key)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318190)

Комментарий исходника

```
Clear metadata value on the variable
```

<a id="sym-1291858"></a>

## FBPVariableDescription::FindMetaDataEntryIndexForKey

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 252 · prototype

```
int32 FBPVariableDescription::FindMetaDataEntryIndexForKey(FName Key) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318186)

Комментарий исходника

```
Find the index in the array of a metadata entry
```

<a id="sym-1291859"></a>

## FBPVariableDescription::HasMetaData

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 254 · prototype

```
bool FBPVariableDescription::HasMetaData(FName Key) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318187)

Комментарий исходника

```
Checks if there is metadata for a key
```

<a id="sym-1291860"></a>

## FBPInterfaceDescription::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 263 · prototype

```
FBPInterfaceDescription::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291861"></a>

## FBPInterfaceDescription::FBPInterfaceDescription

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 274 · function

```
FBPInterfaceDescription::FBPInterfaceDescription()
```

AST · строки 274–276

```
275 Инициализирует — : Interface(nullptr)
276 Пустое тело функции.
```

<a id="sym-1291862"></a>

## FEditedDocumentInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 283 · prototype

```
FEditedDocumentInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291863"></a>

## FEditedDocumentInfo::FEditedDocumentInfo

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 297 · function

```
FEditedDocumentInfo::FEditedDocumentInfo()
```

AST · строки 297–301

```
298 Инициализирует — : SavedViewOffset(0.0f, 0.0f) , SavedZoomAmount(-1.0f) , EditedObject_DEPRECATED(nullptr)
301 Пустое тело функции.
```

<a id="sym-1291864"></a>

## FEditedDocumentInfo::FEditedDocumentInfo

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 303 · function

```
FEditedDocumentInfo::FEditedDocumentInfo(UObject * InEditedObject)
```

AST · строки 303–308

```
304 Инициализирует — : EditedObjectPath(InEditedObject) , SavedViewOffset(0.0f, 0.0f) , SavedZoomAmount(-1.0f) , EditedObject_DEPRECATED(nullptr)
308 Пустое тело функции.
```

<a id="sym-1291865"></a>

## FEditedDocumentInfo::FEditedDocumentInfo

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 310 · function

```
FEditedDocumentInfo::FEditedDocumentInfo(UObject * InEditedObject,const UE::Slate::FDeprecateVector2DParameter & InSavedViewOffset,float InSavedZoomAmount)
```

AST · строки 310–315

```
311 Инициализирует — : EditedObjectPath(InEditedObject) , SavedViewOffset(InSavedViewOffset) , SavedZoomAmount(InSavedZoomAmount) , EditedObject_DEPRECATED(nullptr)
315 Пустое тело функции.
```

<a id="sym-1291866"></a>

## FEditedDocumentInfo::PostSerialize

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 317 · function

```
void FEditedDocumentInfo::PostSerialize(const FArchive & Ar)
```

AST · строки 317–325

```
319 Если (Ar.IsLoading() && EditedObject_DEPRECATED)
322   Записывает в EditedObjectPath значение EditedObject_DEPRECATED
323   Записывает в EditedObject_DEPRECATED значение nullptr
```

<a id="sym-1291867"></a>

## operator ==

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 327 · function

```
bool operator ==(const FEditedDocumentInfo & LHS,const FEditedDocumentInfo & RHS)
```

AST · строки 327–330

```
329 Возвращает LHS.EditedObjectPath == RHS.EditedObjectPath && LHS.SavedViewOffset == RHS.SavedViewOffset && LHS.SavedZoomAmount == RHS.SavedZoomAmount
```

<a id="sym-1291868"></a>

## FBPEditorBookmarkNode::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 351 · prototype

```
FBPEditorBookmarkNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291869"></a>

## operator ==

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 365 · function

```
bool operator ==(const FBPEditorBookmarkNode & LHS,const FBPEditorBookmarkNode & RHS)
```

Результат определяет оператор == для левого операнда LHS.NodeGuid и правого операнда RHS.NodeGuid.

AST · строки 365–368

```
367 Возвращает LHS.NodeGuid == RHS.NodeGuid
```

<a id="sym-1291870"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 392 · prototype

```
ENUM_CLASS_FLAGS(EGetObjectOrWorldBeingDebuggedFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1291871"></a>

## UBlueprint::ShouldCookPropertyGuids

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 499 · prototype

```
bool UBlueprint::ShouldCookPropertyGuids() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318245)

<a id="sym-1291872"></a>

## UBlueprint::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 587 · prototype

```
UBlueprint::DECLARE_MULTICAST_DELEGATE_OneParam(FOnExtensionAdded,UBlueprintExtension *)
```

Явное объявление · строки 587–587

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtensionAdded,UBlueprintExtension *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1291873"></a>

## UBlueprint::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 588 · prototype

```
UBlueprint::DECLARE_MULTICAST_DELEGATE_OneParam(FOnExtensionRemoved,UBlueprintExtension *)
```

Явное объявление · строки 588–588

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtensionRemoved,UBlueprintExtension *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1291874"></a>

## UBlueprint::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 658 · prototype

```
UBlueprint::DECLARE_EVENT_OneParam(UBlueprint,FChangedEvent,class UBlueprint *)
```

Явное объявление · строки 658–658

```
Объявляет событие. Аргументы объявления — (UBlueprint,FChangedEvent,class UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1291875"></a>

## UBlueprint::OnChanged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 659 · function

```
FChangedEvent & UBlueprint::OnChanged()
```

Границы Ctags · строки 659–659

```
659 Возвращает ChangedEvent
```

<a id="sym-1291876"></a>

## UBlueprint::BroadcastChanged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 662 · prototype

```
void UBlueprint::BroadcastChanged()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318275)

Комментарий исходника

```
This should NOT be public
```

<a id="sym-1291877"></a>

## UBlueprint::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 665 · prototype

```
UBlueprint::DECLARE_EVENT_OneParam(UBlueprint,FCompiledEvent,class UBlueprint *)
```

Явное объявление · строки 665–665

```
Объявляет событие. Аргументы объявления — (UBlueprint,FCompiledEvent,class UBlueprint *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1291878"></a>

## UBlueprint::OnCompiled

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 666 · function

```
FCompiledEvent & UBlueprint::OnCompiled()
```

Границы Ctags · строки 666–666

```
666 Возвращает CompiledEvent
```

<a id="sym-1291879"></a>

## UBlueprint::BroadcastCompiled

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 667 · function

```
void UBlueprint::BroadcastCompiled()
```

Передаёт управление CompiledEvent.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 667–667

```
667 Вызывает CompiledEvent.Broadcast(this)
```

<a id="sym-1291880"></a>

## UBlueprint::GetExtensions

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 670 · prototype

```
TArrayView<const TObjectPtr<UBlueprintExtension>> UBlueprint::GetExtensions() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318276)

Комментарий исходника

```
Gives const access to extensions.
```

<a id="sym-1291881"></a>

## UBlueprint::AddExtension

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 673 · prototype

```
int32 UBlueprint::AddExtension(const TObjectPtr<UBlueprintExtension> & InExtension)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318277)

Комментарий исходника

```
Adds given extension, broadcasting on add.
```

<a id="sym-1291882"></a>

## UBlueprint::RemoveExtension

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 676 · prototype

```
int32 UBlueprint::RemoveExtension(const TObjectPtr<UBlueprintExtension> & InExtension)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318278)

Комментарий исходника

```
Removes given extension, broadcasting on remove.
```

<a id="sym-1291883"></a>

## UBlueprint::RemoveAllExtension

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 681 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 UBlueprint::RemoveAllExtension(const PREDICATE_CLASS & Predicate)
```

AST · строки 681–696

```
683 Объявляет — auto BroadcastRemovePredicate = [&Predicate, this](UBlueprintExtension* InExtension) { bool NotMatch = !::Invoke(Predicate, InExtension); // use a ! to guarantee it can't be anything other than zero or one if (!NotMatch) { OnExtensionRemoved.Broadcast(InExtension); } return !NotMatch; };
695 Возвращает Extensions.RemoveAll(BroadcastRemovePredicate)
```

<a id="sym-1291884"></a>

## UBlueprint::RemoveAllExtension::__anon5d843c2a0202

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 684 · function

```
UBlueprint::RemoveAllExtension::__anon5d843c2a0202(UBlueprintExtension* InExtension)
```

Лямбда AST · строки 684–693

```
683 Захват лямбды — [&Predicate, this]
685 Объявляет — bool NotMatch = !::Invoke(Predicate, InExtension);
687 Если (!NotMatch)
689   Вызывает OnExtensionRemoved.Broadcast(InExtension)
692 Возвращает !NotMatch
```

<a id="sym-1291885"></a>

## UBlueprint::IsValidForBytecodeOnlyRecompile

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 702 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UBlueprint::IsValidForBytecodeOnlyRecompile() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 702–702

```
702 Возвращает true
```

<a id="sym-1291886"></a>

## UBlueprint::ShouldAutomaticallyRegisterInputOnConstruction

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 704 · function

```
bool UBlueprint::ShouldAutomaticallyRegisterInputOnConstruction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 704–704

```
704 Возвращает false
```

<a id="sym-1291887"></a>

## UBlueprint::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 708 · prototype

```
UBlueprint::DECLARE_EVENT_OneParam(UBlueprint,FOnSetObjectBeingDebugged,UObject *)
```

Явное объявление · строки 708–708

```
Объявляет событие. Аргументы объявления — (UBlueprint,FOnSetObjectBeingDebugged,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1291888"></a>

## UBlueprint::OnSetObjectBeingDebugged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 709 · function

```
FOnSetObjectBeingDebugged & UBlueprint::OnSetObjectBeingDebugged()
```

Границы Ctags · строки 709–709

```
709 Возвращает OnSetObjectBeingDebuggedDelegate
```

<a id="sym-1291889"></a>

## UBlueprint::IsUpToDate

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 786 · function

```
bool UBlueprint::IsUpToDate() const
```

AST · строки 786–789

```
788 Возвращает BS_UpToDate == Status || BS_UpToDateWithWarnings == Status
```

<a id="sym-1291890"></a>

## UBlueprint::IsPossiblyDirty

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 791 · function

```
bool UBlueprint::IsPossiblyDirty() const
```

AST · строки 791–794

```
793 Возвращает (BS_Dirty == Status) || (BS_Unknown == Status)
```

<a id="sym-1291891"></a>

## UBlueprint::RequiresForceLoadMembers

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 798 · function

```
bool UBlueprint::RequiresForceLoadMembers(UObject * InObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 798–798

```
798 Возвращает true
```

<a id="sym-1291892"></a>

## UBlueprint::ForceLoad

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 800 · prototype

```
bool UBlueprint::ForceLoad(UObject * Obj)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318235)

<a id="sym-1291893"></a>

## UBlueprint::ForceLoadMembers

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 802 · prototype

```
void UBlueprint::ForceLoadMembers(UObject * InObject)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318236)

<a id="sym-1291894"></a>

## UBlueprint::ForceLoadMembers

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 804 · prototype

```
void UBlueprint::ForceLoadMembers(UObject * InObject,const UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318237)

<a id="sym-1291895"></a>

## UBlueprint::ValidateGeneratedClass

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 806 · prototype

```
bool UBlueprint::ValidateGeneratedClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318238)

<a id="sym-1291896"></a>

## UBlueprint::FindTemplateByName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 809 · prototype

```
UActorComponent * UBlueprint::FindTemplateByName(const FName & TemplateName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318232)

Комментарий исходника

```
Find the object in the TemplateObjects array with the supplied name
```

<a id="sym-1291897"></a>

## UBlueprint::FindTimelineTemplateByVariableName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 812 · prototype

```
class:UTimelineTemplate * UBlueprint::FindTimelineTemplateByVariableName(const FName & TimelineName)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318234)

Комментарий исходника

```
Find a timeline by name
```

<a id="sym-1291898"></a>

## UBlueprint::FindTimelineTemplateByVariableName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 815 · prototype

```
const class UTimelineTemplate * UBlueprint::FindTimelineTemplateByVariableName(const FName & TimelineName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318233)

Комментарий исходника

```
Find a timeline by name
```

<a id="sym-1291899"></a>

## UBlueprint::GetBlueprintClassNames

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 817 · function

```
void UBlueprint::GetBlueprintClassNames(FName & GeneratedClassName,FName & SkeletonClassName,FName NameOverride=NAME_None) const
```

AST · строки 817–826

```
819 Объявляет — FName NameToUse = (NameOverride != NAME_None) ? NameOverride : GetFName();
821 Объявляет — const FString GeneratedClassNameString = FString::Printf(TEXT("%s_C"), *NameToUse.ToString());
822 Записывает в GeneratedClassName значение FName(*GeneratedClassNameString)
824 Объявляет — const FString SkeletonClassNameString = FString::Printf(TEXT("SKEL_%s_C"), *NameToUse.ToString());
825 Записывает в SkeletonClassName значение FName(*SkeletonClassNameString)
```

<a id="sym-1291900"></a>

## UBlueprint::GetBlueprintCDONames

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 828 · function

```
void UBlueprint::GetBlueprintCDONames(FName & GeneratedClassName,FName & SkeletonClassName,FName NameOverride=NAME_None) const
```

AST · строки 828–837

```
830 Объявляет — FName NameToUse = (NameOverride != NAME_None) ? NameOverride : GetFName();
832 Объявляет — const FString GeneratedClassNameString = FString::Printf(TEXT("Default__%s_C"), *NameToUse.ToString());
833 Записывает в GeneratedClassName значение FName(*GeneratedClassNameString)
835 Объявляет — const FString SkeletonClassNameString = FString::Printf(TEXT("Default__SKEL_%s_C"), *NameToUse.ToString());
836 Записывает в SkeletonClassName значение FName(*SkeletonClassNameString)
```

<a id="sym-1291901"></a>

## UBlueprint::GetBlueprintClass

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 840 · prototype

```
UClass * UBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318214)

Комментарий исходника

```
Gets the class generated when this blueprint is compiled.
```

<a id="sym-1291902"></a>

## UBlueprint::SupportedByDefaultBlueprintFactory

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 843 · function

```
bool UBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 843–846

```
845 Возвращает true
```

<a id="sym-1291903"></a>

## UBlueprint::GetDefaultCompileOptions

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 849 · prototype

```
EBlueprintCompileOptions UBlueprint::GetDefaultCompileOptions() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318215)

Комментарий исходника

```
Compile this prefab, overriding this methods give a chance to derived classes to specify extra default compilation flags
```

<a id="sym-1291904"></a>

## UBlueprint::SetObjectBeingDebugged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 852 · prototype

```
void UBlueprint::SetObjectBeingDebugged(UObject * NewObject)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318216)

Комментарий исходника

```
Sets the current object being debugged
```

<a id="sym-1291905"></a>

## UBlueprint::UnregisterObjectBeingDebugged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 855 · prototype

```
void UBlueprint::UnregisterObjectBeingDebugged()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318217)

Комментарий исходника

```
Clears the current object being debugged because it is gone, but do not reset the saved information
```

<a id="sym-1291906"></a>

## UBlueprint::SetWorldBeingDebugged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 857 · prototype

```
void UBlueprint::SetWorldBeingDebugged(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318218)

<a id="sym-1291907"></a>

## UBlueprint::GetReparentingRules

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 859 · prototype

```
void UBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318219)

<a id="sym-1291908"></a>

## UBlueprint::AlwaysCompileOnLoad

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 864 · function

```
bool UBlueprint::AlwaysCompileOnLoad() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 864–864

```
864 Возвращает false
```

<a id="sym-1291909"></a>

## UBlueprint::CanAlwaysRecompileWhilePlayingInEditor

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 872 · prototype

```
bool UBlueprint::CanAlwaysRecompileWhilePlayingInEditor() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318220)

Комментарий исходника

```
Some Blueprints (and classes) can recompile while we are debugging a live session (play in editor).
This function controls whether this can always occur.
There are also editor preferences and project settings that can be used to opt-in other classes even
when this returns false
```

<a id="sym-1291910"></a>

## UBlueprint::DebuggingWorldRegistrationHelper

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 877 · prototype

```
void UBlueprint::DebuggingWorldRegistrationHelper(UObject * ObjectProvidingWorld,UObject * ValueToRegister)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318211)

Комментарий исходника

```
Sets the current object being debugged
```

<a id="sym-1291911"></a>

## UBlueprint::ForceLoadGraph

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 879 · prototype

```
void UBlueprint::ForceLoadGraph(UObject * Object)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318212)

<a id="sym-1291912"></a>

## UBlueprint::GetObjectBeingDebugged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 883 · function

```
UObject * UBlueprint::GetObjectBeingDebugged(EGetObjectOrWorldBeingDebuggedFlags InFlags=EGetObjectOrWorldBeingDebuggedFlags::None) const
```

AST · строки 883–887

```
885 Объявляет — const bool bEvenIfPendingKill = EnumHasAnyFlags(InFlags, EGetObjectOrWorldBeingDebuggedFlags::IgnorePendingKill);
886 Возвращает CurrentObjectBeingDebugged.Get(bEvenIfPendingKill)
```

<a id="sym-1291913"></a>

## UBlueprint::GetObjectPathToDebug

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 890 · function

```
const FString & UBlueprint::GetObjectPathToDebug() const
```

Границы Ctags · строки 890–893

```
892 Возвращает ObjectPathToDebug
```

<a id="sym-1291914"></a>

## UBlueprint::GetWorldBeingDebugged

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 896 · function

```
class:UWorld * UBlueprint::GetWorldBeingDebugged(EGetObjectOrWorldBeingDebuggedFlags InFlags=EGetObjectOrWorldBeingDebuggedFlags::None) const
```

AST · строки 896–900

```
898 Объявляет — const bool bEvenIfPendingKill = EnumHasAnyFlags(InFlags, EGetObjectOrWorldBeingDebuggedFlags::IgnorePendingKill);
899 Возвращает CurrentWorldBeingDebugged.Get(bEvenIfPendingKill)
```

<a id="sym-1291915"></a>

## UBlueprint::RenameGeneratedClasses

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 903 · prototype

```
bool UBlueprint::RenameGeneratedClasses(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318200)

Комментарий исходника

```
Renames only the generated classes. Should only be used internally or when testing for rename.
```

<a id="sym-1291916"></a>

## UBlueprint::PostDuplicate

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 906 · prototype

```
void UBlueprint::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318203)

Комментарий исходника

```
~ Begin UObject Interface (WITH_EDITOR)
```

<a id="sym-1291917"></a>

## UBlueprint::Rename

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 907 · prototype

```
bool UBlueprint::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318202)

<a id="sym-1291918"></a>

## UBlueprint::RegenerateClass

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 908 · prototype

```
UClass * UBlueprint::RegenerateClass(UClass * ClassToRegenerate,UObject * PreviousCDO)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318204)

<a id="sym-1291919"></a>

## UBlueprint::PostLoad

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 909 · prototype

```
void UBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318207)

<a id="sym-1291920"></a>

## UBlueprint::DeclareConstructClasses

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 911 · prototype

```
void UBlueprint::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318210)

<a id="sym-1291921"></a>

## UBlueprint::Modify

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 913 · prototype

```
bool UBlueprint::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318264)

<a id="sym-1291922"></a>

## UBlueprint::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 914 · prototype

```
void UBlueprint::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318221)

<a id="sym-1291923"></a>

## UBlueprint::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 915 · prototype

```
void UBlueprint::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318222)

<a id="sym-1291924"></a>

## UBlueprint::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 917 · prototype

```
void UBlueprint::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318223)

<a id="sym-1291925"></a>

## UBlueprint::PostLoadBlueprintAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 920 · prototype

```
void UBlueprint::PostLoadBlueprintAssetRegistryTags(const FAssetData & InAssetData,TArray<FAssetRegistryTag> & OutTagsAndValuesToUpdate)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318224)

<a id="sym-1291926"></a>

## UBlueprint::PostLoadBlueprintAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 922 · prototype

```
void UBlueprint::PostLoadBlueprintAssetRegistryTags(FPostLoadAssetRegistryTagsContext & Context)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318225)

<a id="sym-1291927"></a>

## UBlueprint::GetPrimaryAssetId

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 923 · prototype

```
FPrimaryAssetId UBlueprint::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318227)

<a id="sym-1291928"></a>

## UBlueprint::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 924 · prototype

```
void UBlueprint::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318239)

<a id="sym-1291929"></a>

## UBlueprint::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 925 · prototype

```
bool UBlueprint::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318242)

<a id="sym-1291930"></a>

## UBlueprint::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 926 · prototype

```
void UBlueprint::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318243)

<a id="sym-1291931"></a>

## UBlueprint::BeginDestroy

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 927 · prototype

```
void UBlueprint::BeginDestroy()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318244)

<a id="sym-1291932"></a>

## UBlueprint::RemoveChildRedirectors

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 931 · prototype

```
void UBlueprint::RemoveChildRedirectors()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318205)

Комментарий исходника

```
Removes any child redirectors from the root set and marks them as transient
```

<a id="sym-1291933"></a>

## UBlueprint::RemoveGeneratedClasses

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 934 · prototype

```
void UBlueprint::RemoveGeneratedClasses()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318206)

Комментарий исходника

```
Consigns the GeneratedClass and the SkeletonGeneratedClass to oblivion, and nulls their references
```

<a id="sym-1291934"></a>

## UBlueprint::GetFriendlyName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 937 · prototype

```
FString UBlueprint::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318228)

Комментарий исходника

```
@return the user-friendly name of the blueprint
```

<a id="sym-1291935"></a>

## UBlueprint::AllowsDynamicBinding

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 940 · prototype

```
bool UBlueprint::AllowsDynamicBinding() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318229)

Комментарий исходника

```
@return true if the blueprint supports event binding for multicast delegates
```

<a id="sym-1291936"></a>

## UBlueprint::SupportsInputEvents

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 943 · prototype

```
bool UBlueprint::SupportsInputEvents() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318230)

Комментарий исходника

```
@return true if the blueprint supports event binding for input events
```

<a id="sym-1291937"></a>

## UBlueprint::ChangeOwnerOfTemplates

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 945 · prototype

```
bool UBlueprint::ChangeOwnerOfTemplates()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318261)

<a id="sym-1291938"></a>

## UBlueprint::GetInheritableComponentHandler

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 947 · prototype

```
UInheritableComponentHandler * UBlueprint::GetInheritableComponentHandler(bool bCreateIfNecessary)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318268)

<a id="sym-1291939"></a>

## UBlueprint::GatherDependencies

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 950 · prototype

```
void UBlueprint::GatherDependencies(TSet<TWeakObjectPtr<UBlueprint>> & InDependencies) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318265)

Комментарий исходника

```
Collect blueprints that depend on this blueprint.
```

<a id="sym-1291940"></a>

## UBlueprint::ReplaceDeprecatedNodes

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 953 · prototype

```
void UBlueprint::ReplaceDeprecatedNodes()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318266)

Комментарий исходника

```
Checks all nodes in all graphs to see if they should be replaced by other nodes
```

<a id="sym-1291941"></a>

## UBlueprint::ClearEditorReferences

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 956 · prototype

```
void UBlueprint::ClearEditorReferences()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318267)

Комментарий исходника

```
Clears out any editor data regarding a blueprint class, this can be called when you want to unload a blueprint
```

<a id="sym-1291942"></a>

## UBlueprint::IsDataValid

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 959 · prototype

```
EDataValidationResult UBlueprint::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318269)

Комментарий исходника

```
Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-1291943"></a>

## UBlueprint::FindDiffs

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 969 · prototype

```
bool UBlueprint::FindDiffs(const UBlueprint * OtherBlueprint,FDiffResults & Results) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318270)

Комментарий исходника

```
Fills in a list of differences between this blueprint and another blueprint.
Default blueprints are handled by SBlueprintDiff, this should be overridden for specific blueprint types.

@param OtherBlueprint	Other blueprint to compare this to, should be the same type
@param Results			List of diff results to fill in with type-specific differences
@return					True if these blueprints were checked for specific differences, false if they are not comparable
```

<a id="sym-1291944"></a>

## UBlueprint::ConformNativeComponents

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 971 · prototype

```
void UBlueprint::ConformNativeComponents()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318184)

<a id="sym-1291945"></a>

## UBlueprint::FindBlueprintPropertyNameFromGuid

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 975 · prototype

```
FName UBlueprint::FindBlueprintPropertyNameFromGuid(const FGuid & PropertyGuid) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318251)

Комментарий исходника

```
~ Begin IBlueprintPropertyGuidProvider interface
```

<a id="sym-1291946"></a>

## UBlueprint::FindBlueprintPropertyGuidFromName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 976 · prototype

```
FGuid UBlueprint::FindBlueprintPropertyGuidFromName(const FName PropertyName) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318252)

<a id="sym-1291947"></a>

## UBlueprint::PreSave

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 981 · prototype

```
void UBlueprint::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318197)

<a id="sym-1291948"></a>

## UBlueprint::GetPreloadDependencies

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 982 · prototype

```
void UBlueprint::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318198)

<a id="sym-1291949"></a>

## UBlueprint::OnCookEvent

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 985 · prototype

```
void UBlueprint::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318213)

<a id="sym-1291950"></a>

## UBlueprint::Serialize

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 987 · prototype

```
void UBlueprint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318199)

<a id="sym-1291951"></a>

## UBlueprint::GetDesc

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 988 · prototype

```
FString UBlueprint::GetDesc(void)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318254)

<a id="sym-1291952"></a>

## UBlueprint::TagSubobjects

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 989 · prototype

```
void UBlueprint::TagSubobjects(EObjectFlags NewFlags)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318259)

<a id="sym-1291953"></a>

## UBlueprint::NeedsLoadForClient

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 990 · prototype

```
bool UBlueprint::NeedsLoadForClient() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318255)

<a id="sym-1291954"></a>

## UBlueprint::NeedsLoadForServer

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 991 · prototype

```
bool UBlueprint::NeedsLoadForServer() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318256)

<a id="sym-1291955"></a>

## UBlueprint::NeedsLoadForEditorGame

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 992 · prototype

```
bool UBlueprint::NeedsLoadForEditorGame() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318257)

<a id="sym-1291956"></a>

## UBlueprint::HasNonEditorOnlyReferences

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 993 · prototype

```
bool UBlueprint::HasNonEditorOnlyReferences() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318258)

<a id="sym-1291957"></a>

## UBlueprint::GeneratedClassPreSaveRoot

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 997 · prototype

```
void UBlueprint::GeneratedClassPreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318279)

<a id="sym-1291958"></a>

## UBlueprint::GeneratedClassPostSaveRoot

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 998 · prototype

```
void UBlueprint::GeneratedClassPostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318280)

<a id="sym-1291959"></a>

## UBlueprint::GetBlueprintFromClass

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1001 · prototype

```
UBlueprint * UBlueprint::GetBlueprintFromClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318246)

Комментарий исходника

```
Get the Blueprint object that generated the supplied class
```

<a id="sym-1291960"></a>

## UBlueprint::GetBlueprintHierarchyFromClass

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1010 · prototype

```
bool UBlueprint::GetBlueprintHierarchyFromClass(const UClass * InClass,TArray<UBlueprint * > & OutBlueprintParents)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318247)

Комментарий исходника

```
Gets an array of all blueprints used to generate this class and its parents.  0th elements is the BP used to generate InClass

@param InClass				The class to get the blueprint lineage for
@param OutBlueprintParents	Array with the blueprints used to generate this class and its parents.  0th = this, Nth = least derived BP-based parent
@return						true if there were no status errors in any of the parent blueprints, otherwise false
```

<a id="sym-1291961"></a>

## UBlueprint::GetBlueprintHierarchyFromClass

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1020 · prototype

```
bool UBlueprint::GetBlueprintHierarchyFromClass(const UClass * InClass,TArray<UBlueprintGeneratedClass * > & OutBlueprintParents)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318248)

Комментарий исходника

```
Gets an array of all BPGCs used to generate this class and its parents.  0th elements is the BPGC used to generate InClass

@param InClass				The class to get the blueprint lineage for
@param OutBlueprintParents	Array of BPGCs used to generate this class and its parents.  0th = this, Nth = least derived BP-based parent
@return						true if there were no status errors in any of the parent blueprints, otherwise false
```

<a id="sym-1291962"></a>

## UBlueprint::GetBlueprintHierarchyFromClass

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1030 · prototype

```
bool UBlueprint::GetBlueprintHierarchyFromClass(const UClass * InClass,TArray<IBlueprintPropertyGuidProvider * > & OutBlueprintParents)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318249)

Комментарий исходника

```
Gets an array of all IBlueprintPropertyGuidProviders for this class and its parents.  0th elements is the IBlueprintPropertyGuidProvider for InClass

@param InClass				The class to get the blueprint lineage for
@param OutBlueprintParents	Array of IBlueprintPropertyGuidProviders for this class and its parents.  0th = this, Nth = least derived BP-based parent
@return						true if there were no status errors in any of the parent blueprints, otherwise false
```

<a id="sym-1291963"></a>

## UBlueprint::IsBlueprintHierarchyErrorFree

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1035 · prototype

```
bool UBlueprint::IsBlueprintHierarchyErrorFree(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318250)

Комментарий исходника

```
returns true if the class hierarchy is error free
```

<a id="sym-1291964"></a>

## UBlueprint::GetFieldNameFromClassByGuid

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1039 · function

```
FName UBlueprint::GetFieldNameFromClassByGuid(const UClass * InClass,const FGuid VarGuid)
```

AST · строки 1039–1056

```
1041 Объявляет — FProperty* AssertPropertyType = (TFieldType*)0;
1043 Объявляет — TArray<IBlueprintPropertyGuidProvider*> BlueprintPropertyGuidProviders;
1044 Вызывает UBlueprint::GetBlueprintHierarchyFromClass(InClass, BlueprintPropertyGuidProviders)
1046 Перебор — for (IBlueprintPropertyGuidProvider* BlueprintPropertyGuidProvider : BlueprintPropertyGuidProviders)
1048   Объявляет — const FName FoundPropertyName = BlueprintPropertyGuidProvider->FindBlueprintPropertyNameFromGuid(VarGuid);
1049   Если (FoundPropertyName != NAME_None)
1051     Возвращает FoundPropertyName
1055 Возвращает NAME_None
```

<a id="sym-1291965"></a>

## UBlueprint::GetGuidFromClassByFieldName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1059 · function

```
bool UBlueprint::GetGuidFromClassByFieldName(const UClass * InClass,const FName VarName,FGuid & VarGuid)
```

AST · строки 1059–1077

```
1061 Объявляет — FProperty* AssertPropertyType = (TFieldType*)0;
1063 Объявляет — TArray<IBlueprintPropertyGuidProvider*> BlueprintPropertyGuidProviders;
1064 Вызывает UBlueprint::GetBlueprintHierarchyFromClass(InClass, BlueprintPropertyGuidProviders)
1066 Перебор — for (IBlueprintPropertyGuidProvider* BlueprintPropertyGuidProvider : BlueprintPropertyGuidProviders)
1068   Объявляет — const FGuid FoundPropertyGuid = BlueprintPropertyGuidProvider->FindBlueprintPropertyGuidFromName(VarName);
1069   Если (FoundPropertyGuid.IsValid())
1071     Записывает в VarGuid значение FoundPropertyGuid
1072     Возвращает true
1076 Возвращает false
```

<a id="sym-1291966"></a>

## UBlueprint::GetFunctionNameFromClassByGuid

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1080 · prototype

```
FName UBlueprint::GetFunctionNameFromClassByGuid(const UClass * InClass,const FGuid FunctionGuid)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318271)

<a id="sym-1291967"></a>

## UBlueprint::GetFunctionGuidFromClassByFieldName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1081 · prototype

```
bool UBlueprint::GetFunctionGuidFromClassByFieldName(const UClass * InClass,const FName FunctionName,FGuid & FunctionGuid)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318272)

<a id="sym-1291968"></a>

## UBlueprint::GetLastEditedUberGraph

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1087 · prototype

```
UEdGraph * UBlueprint::GetLastEditedUberGraph() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318273)

Комментарий исходника

```
Gets the last edited uber graph.  If no graph was found in the last edited document set, the first
ubergraph is returned.  If there are no ubergraphs nullptr is returned.
```

<a id="sym-1291969"></a>

## UBlueprint::NotifyGraphRenamed

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1090 · function

```
void UBlueprint::NotifyGraphRenamed(class UEdGraph * Graph,FName OldName,FName NewName)
```

AST · строки 1090–1090

```
1090 Пустое тело функции.
```

<a id="sym-1291970"></a>

## UBlueprint::GetBlueprintParentClassFromAssetTags

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1094 · prototype

```
UClass * UBlueprint::GetBlueprintParentClassFromAssetTags(const FAssetData & BlueprintAsset)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318274)

<a id="sym-1291971"></a>

## UBlueprint::GetTimelineSignatureForFunctionByName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1098 · prototype

```
ETimelineSigType UBlueprint::GetTimelineSignatureForFunctionByName(const FName & FunctionName,const FName & ObjectPropertyName)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318253)

Комментарий исходника

```
Find a function given its name and optionally an object property name within this Blueprint
```

<a id="sym-1291972"></a>

## UBlueprint::GetCurrentBlueprintSystemVersion

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1101 · function

```
int32 UBlueprint::GetCurrentBlueprintSystemVersion()
```

AST · строки 1101–1104

```
1103 Возвращает 2
```

<a id="sym-1291973"></a>

## UBlueprint::GetAllGraphs

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1107 · prototype

```
void UBlueprint::GetAllGraphs(TArray<UEdGraph * > & Graphs) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318260)

Комментарий исходника

```
Get all graphs in this blueprint
```

<a id="sym-1291974"></a>

## UBlueprint::GetTypeActions

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1117 · function

```
void UBlueprint::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 1117–1117

```
1117 Пустое тело функции.
```

<a id="sym-1291975"></a>

## UBlueprint::GetInstanceActions

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1127 · function

```
void UBlueprint::GetInstanceActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 1127–1127

```
1127 Пустое тело функции.
```

<a id="sym-1291976"></a>

## UBlueprint::ShouldBeMarkedDirtyUponTransaction

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1132 · function

```
bool UBlueprint::ShouldBeMarkedDirtyUponTransaction() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1132–1132

```
1132 Возвращает true
```

<a id="sym-1291977"></a>

## UBlueprint::Message_Note

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1159 · prototype

```
void UBlueprint::Message_Note(const FString & MessageToLog,ArgTypes...Args)
```

Комментарий исходника

```
Sends a message to the CurrentMessageLog, if there is one available.  Otherwise, defaults to logging to the normal channels.
Should use this for node and blueprint actions that happen during compilation!
Note, needs to include BlueprintImpl.h in UnrealEd since code is using UnrealEd and this class is in Engine
```

<a id="sym-1291978"></a>

## UBlueprint::Message_Warn

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1162 · prototype

```
void UBlueprint::Message_Warn(const FString & MessageToLog,ArgTypes...Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1291979"></a>

## UBlueprint::Message_Error

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1165 · prototype

```
void UBlueprint::Message_Error(const FString & MessageToLog,ArgTypes...Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1291980"></a>

## UBlueprint::LoadModulesRequiredForCompilation

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1173 · prototype

```
void UBlueprint::LoadModulesRequiredForCompilation()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318281)

Комментарий исходника

```
Blueprint can choose to load specific modules for compilation. Children are expected to call base implementation.
```

<a id="sym-1291981"></a>

## UBlueprint::SupportsGlobalVariables

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1182 · function

```
bool UBlueprint::SupportsGlobalVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1182–1182

```
1182 Возвращает true
```

<a id="sym-1291982"></a>

## UBlueprint::SupportsLocalVariables

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1187 · function

```
bool UBlueprint::SupportsLocalVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1187–1187

```
1187 Возвращает true
```

<a id="sym-1291983"></a>

## UBlueprint::SupportsFunctions

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1192 · function

```
bool UBlueprint::SupportsFunctions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1192–1192

```
1192 Возвращает true
```

<a id="sym-1291984"></a>

## UBlueprint::AllowFunctionOverride

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1197 · function

```
bool UBlueprint::AllowFunctionOverride(const UFunction * const InFunction) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1197–1197

```
1197 Возвращает true
```

<a id="sym-1291985"></a>

## UBlueprint::SupportsMacros

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1202 · function

```
bool UBlueprint::SupportsMacros() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1202–1202

```
1202 Возвращает true
```

<a id="sym-1291986"></a>

## UBlueprint::SupportsDelegates

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1207 · function

```
bool UBlueprint::SupportsDelegates() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1207–1207

```
1207 Возвращает true
```

<a id="sym-1291987"></a>

## UBlueprint::SupportsEventGraphs

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1212 · function

```
bool UBlueprint::SupportsEventGraphs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1212–1212

```
1212 Возвращает true
```

<a id="sym-1291988"></a>

## UBlueprint::SupportsAnimLayers

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1217 · function

```
bool UBlueprint::SupportsAnimLayers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1217–1217

```
1217 Возвращает false
```

<a id="sym-1291989"></a>

## UBlueprint::ExportGraphToText

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1222 · function

```
bool UBlueprint::ExportGraphToText(UEdGraph * InEdGraph,FString & OutText)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1222–1222

```
1222 Возвращает false
```

<a id="sym-1291990"></a>

## UBlueprint::CanImportGraphFromText

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1228 · function

```
bool UBlueprint::CanImportGraphFromText(const FString & InClipboardText)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1228–1228

```
1228 Возвращает false
```

<a id="sym-1291991"></a>

## UBlueprint::TryImportGraphFromText

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1234 · function

```
bool UBlueprint::TryImportGraphFromText(const FString & InClipboardText,UEdGraph ** OutGraphPtr=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1234–1234

```
1234 Возвращает false
```

<a id="sym-1291992"></a>

## UBlueprint::GetFieldNameFromClassByGuid

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1241 · function

```
FName UBlueprint::GetFieldNameFromClassByGuid(const UClass * InClass,const FGuid FunctionGuid)
```

Границы Ctags · строки 1241–1248

```
1243 Ветка препроцессора — #if WITH_EDITOR
1244   Возвращает GetFunctionNameFromClassByGuid(InClass, FunctionGuid)
1245   Ветка препроцессора — #else // WITH_EDITOR
1246     Возвращает NAME_None
```

<a id="sym-1291993"></a>

## UBlueprint::GetGuidFromClassByFieldName

Source/Runtime/Engine/Classes/Engine/Blueprint.h, строка 1251 · function

```
bool UBlueprint::GetGuidFromClassByFieldName(const UClass * InClass,const FName FunctionName,FGuid & FunctionGuid)
```

Границы Ctags · строки 1251–1258

```
1253 Ветка препроцессора — #if WITH_EDITOR
1254   Возвращает GetFunctionGuidFromClassByFieldName(InClass, FunctionName, FunctionGuid)
1255   Ветка препроцессора — #else // WITH_EDITOR
1256     Возвращает false
```

<a id="sym-1291994"></a>

## UBlueprintCore::Serialize

Source/Runtime/Engine/Classes/Engine/BlueprintCore.h, строка 38 · prototype

```
void UBlueprintCore::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318194)

<a id="sym-1291995"></a>

## UBlueprintCore::GenerateNewGuid

Source/Runtime/Engine/Classes/Engine/BlueprintCore.h, строка 41 · function

```
void UBlueprintCore::GenerateNewGuid()
```

AST · строки 41–44

```
43 Записывает в BlueprintGuid значение FGuid::NewGuid()
```

<a id="sym-1291996"></a>

## UBlueprintCore::GetBlueprintGuid

Source/Runtime/Engine/Classes/Engine/BlueprintCore.h, строка 47 · function

```
const FGuid & UBlueprintCore::GetBlueprintGuid() const
```

Границы Ctags · строки 47–47

```
47 Возвращает BlueprintGuid
```

<a id="sym-1291997"></a>

## UBlueprintCore::GenerateDeterministicGuid

Source/Runtime/Engine/Classes/Engine/BlueprintCore.h, строка 52 · prototype

```
void UBlueprintCore::GenerateDeterministicGuid()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318195)

Комментарий исходника

```
Generates a new deterministic guid based on blueprint properties
```

<a id="sym-1291998"></a>

## FNodeToCodeAssociation::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 34 · prototype

```
FNodeToCodeAssociation::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1291999"></a>

## FNodeToCodeAssociation::FNodeToCodeAssociation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 41 · function

```
FNodeToCodeAssociation::FNodeToCodeAssociation()
```

AST · строки 41–46

```
42 Инициализирует — : Node(nullptr) , Scope(nullptr) , Offset(0)
45 Пустое тело функции.
```

<a id="sym-1292000"></a>

## FNodeToCodeAssociation::FNodeToCodeAssociation

Source/Runtime/Engine/Classes/Engine/BlueprintGeneratedClass.h, строка 48 · function

```
FNodeToCodeAssociation::FNodeToCodeAssociation(UEdGraphNode * InNode,UFunction * InFunction,int32 InOffset)
```

AST · строки 48–53

```
49 Инициализирует — : Node(InNode) , Scope(InFunction) , Offset(InOffset)
52 Пустое тело функции.
```

