# Записи 1005001–1006000

[По модулям](README.md) · [Предыдущий том](symbols-1005.md) · [Следующий том](symbols-1007.md)

<a id="sym-1005001"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::CanAddPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 47 · prototype

```
bool UBehaviorTreeDecoratorGraphNode_Logic::CanAddPins() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005427)

<a id="sym-1005002"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::AddInputPin

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 49 · prototype

```
UEdGraphPin * UBehaviorTreeDecoratorGraphNode_Logic::AddInputPin()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005429)

<a id="sym-1005003"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::RemoveInputPin

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 50 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Logic::RemoveInputPin(class UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005430)

<a id="sym-1005004"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetLogicMode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 52 · prototype

```
EDecoratorLogicMode::Type UBehaviorTreeDecoratorGraphNode_Logic::GetLogicMode(EBTDecoratorLogic::Type Op) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005432)

<a id="sym-1005005"></a>

## FAbortDrawHelper::FAbortDrawHelper

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeEditorTypes.h, строка 27 · function

```
FAbortDrawHelper::FAbortDrawHelper()
```

AST · строки 27–27

```
27 Инициализирует — : AbortStart(MAX_uint16), AbortEnd(MAX_uint16), SearchStart(MAX_uint16), SearchEnd(MAX_uint16)
27 Пустое тело функции.
```

<a id="sym-1005006"></a>

## FCompareNodeXLocation::operator ()

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeEditorTypes.h, строка 32 · function

```
bool FCompareNodeXLocation::operator ()(const UEdGraphPin & A,const UEdGraphPin & B) const
```

AST · строки 32–43

```
34 Объявляет — const UEdGraphNode* NodeA = A.GetOwningNode();
35 Объявляет — const UEdGraphNode* NodeB = B.GetOwningNode();
37 Если (NodeA->NodePosX == NodeB->NodePosX)
39   Возвращает NodeA->NodePosY < NodeB->NodePosY
42 Возвращает NodeA->NodePosX < NodeB->NodePosX
```

<a id="sym-1005007"></a>

## FNodeBounds::FNodeBounds

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeEditorTypes.h, строка 59 · function

```
FNodeBounds::FNodeBounds(UE::Slate::FDeprecateVector2DParameter InPos,UE::Slate::FDeprecateVector2DParameter InSize)
```

AST · строки 59–63

```
60 Инициализирует — : Position(InPos) , Size(InSize)
62 Пустое тело функции.
```

<a id="sym-1005008"></a>

## UBehaviorTreeFactory::FactoryCreateNew

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeFactory.h, строка 25 · prototype

```
UE_API UObject * UBehaviorTreeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005651)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1005009"></a>

## UBehaviorTreeFactory::CanCreateNew

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeFactory.h, строка 26 · prototype

```
UE_API bool UBehaviorTreeFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005650)

<a id="sym-1005010"></a>

## UBehaviorTreeGraph::OnCreated

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 42 · prototype

```
UE_API void UBehaviorTreeGraph::OnCreated()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005655)

<a id="sym-1005011"></a>

## UBehaviorTreeGraph::OnLoaded

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 43 · prototype

```
UE_API void UBehaviorTreeGraph::OnLoaded()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005656)

<a id="sym-1005012"></a>

## UBehaviorTreeGraph::Initialize

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 44 · prototype

```
UE_API void UBehaviorTreeGraph::Initialize()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005657)

<a id="sym-1005013"></a>

## UBehaviorTreeGraph::OnSave

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 45 · prototype

```
UE_API void UBehaviorTreeGraph::OnSave()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005658)

<a id="sym-1005014"></a>

## UBehaviorTreeGraph::UpdateVersion

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 47 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateVersion()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005688)

<a id="sym-1005015"></a>

## UBehaviorTreeGraph::MarkVersion

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 48 · prototype

```
UE_API void UBehaviorTreeGraph::MarkVersion()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005689)

<a id="sym-1005016"></a>

## UBehaviorTreeGraph::UpdateAsset

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 49 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateAsset(int32 UpdateFlags=0)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005654)

<a id="sym-1005017"></a>

## UBehaviorTreeGraph::OnSubNodeDropped

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 50 · prototype

```
UE_API void UBehaviorTreeGraph::OnSubNodeDropped()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005687)

<a id="sym-1005018"></a>

## UBehaviorTreeGraph::DoesSupportServices

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 52 · function

```
bool UBehaviorTreeGraph::DoesSupportServices() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1005019"></a>

## UBehaviorTreeGraph::UpdateBlackboardChange

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 54 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateBlackboardChange()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005653)

<a id="sym-1005020"></a>

## UBehaviorTreeGraph::UpdateAbortHighlight

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 55 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateAbortHighlight(struct FAbortDrawHelper & Mode0,struct FAbortDrawHelper & Mode1)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005678)

<a id="sym-1005021"></a>

## UBehaviorTreeGraph::CreateBTFromGraph

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 56 · prototype

```
UE_API void UBehaviorTreeGraph::CreateBTFromGraph(class UBehaviorTreeGraphNode * RootEdNode)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005674)

<a id="sym-1005022"></a>

## UBehaviorTreeGraph::SpawnMissingNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 57 · prototype

```
UE_API void UBehaviorTreeGraph::SpawnMissingNodes()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005676)

<a id="sym-1005023"></a>

## UBehaviorTreeGraph::UpdatePinConnectionTypes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 58 · prototype

```
UE_API void UBehaviorTreeGraph::UpdatePinConnectionTypes()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005659)

<a id="sym-1005024"></a>

## UBehaviorTreeGraph::UpdateInjectedNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 59 · prototype

```
UE_API bool UBehaviorTreeGraph::UpdateInjectedNodes()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005679)

<a id="sym-1005025"></a>

## UBehaviorTreeGraph::UpdateBrokenComposites

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 60 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateBrokenComposites()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005663)

<a id="sym-1005026"></a>

## UBehaviorTreeGraph::FindInjectedNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 61 · prototype

```
UE_API class UEdGraphNode * UBehaviorTreeGraph::FindInjectedNode(int32 Index)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005680)

<a id="sym-1005027"></a>

## UBehaviorTreeGraph::ReplaceNodeConnections

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 62 · prototype

```
UE_API void UBehaviorTreeGraph::ReplaceNodeConnections(UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005660)

<a id="sym-1005028"></a>

## UBehaviorTreeGraph::RebuildExecutionOrder

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 63 · prototype

```
UE_API void UBehaviorTreeGraph::RebuildExecutionOrder()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005681)

<a id="sym-1005029"></a>

## UBehaviorTreeGraph::RebuildChildOrder

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 64 · prototype

```
UE_API void UBehaviorTreeGraph::RebuildChildOrder(UEdGraphNode * ParentNode)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005682)

<a id="sym-1005030"></a>

## UBehaviorTreeGraph::SpawnMissingNodesForParallel

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 65 · prototype

```
UE_API void UBehaviorTreeGraph::SpawnMissingNodesForParallel()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005677)

<a id="sym-1005031"></a>

## UBehaviorTreeGraph::RemoveUnknownSubNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 66 · prototype

```
UE_API void UBehaviorTreeGraph::RemoveUnknownSubNodes()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005662)

<a id="sym-1005032"></a>

## UBehaviorTreeGraph::AutoArrange

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 68 · prototype

```
UE_API void UBehaviorTreeGraph::AutoArrange()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005686)

<a id="sym-1005033"></a>

## UBehaviorTreeGraph::CollectAllNodeInstances

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 72 · prototype

```
UE_API void UBehaviorTreeGraph::CollectAllNodeInstances(TSet<UObject * > & NodeInstances)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005675)

<a id="sym-1005034"></a>

## UBehaviorTreeGraph::PostEditUndo

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 75 · prototype

```
UE_API void UBehaviorTreeGraph::PostEditUndo()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005683)

<a id="sym-1005035"></a>

## UBehaviorTreeGraph::UpdateVersion_UnifiedSubNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 78 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateVersion_UnifiedSubNodes()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005690)

<a id="sym-1005036"></a>

## UBehaviorTreeGraph::UpdateVersion_InnerGraphWhitespace

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 79 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateVersion_InnerGraphWhitespace()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005691)

<a id="sym-1005037"></a>

## UBehaviorTreeGraph::UpdateVersion_RunBehaviorInSeparateGraph

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraph.h, строка 80 · prototype

```
UE_API void UBehaviorTreeGraph::UpdateVersion_RunBehaviorInSeparateGraph()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005661)

<a id="sym-1005038"></a>

## UBehaviorTreeGraphNode::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 40 · prototype

```
UE_API void UBehaviorTreeGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005693)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-1005039"></a>

## UBehaviorTreeGraphNode::GetTooltipText

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 41 · prototype

```
UE_API FText UBehaviorTreeGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005696)

<a id="sym-1005040"></a>

## UBehaviorTreeGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 42 · prototype

```
UE_API bool UBehaviorTreeGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005699)

<a id="sym-1005041"></a>

## UBehaviorTreeGraphNode::FindDiffs

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 43 · prototype

```
UE_API void UBehaviorTreeGraphNode::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005700)

<a id="sym-1005042"></a>

## UBehaviorTreeGraphNode::GetNodeContextMenuActions

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 44 · prototype

```
UE_API void UBehaviorTreeGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005714)

<a id="sym-1005043"></a>

## UBehaviorTreeGraphNode::PostEditUndo

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 48 · prototype

```
UE_API void UBehaviorTreeGraphNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005702)

<a id="sym-1005044"></a>

## UBehaviorTreeGraphNode::GetDescription

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 51 · prototype

```
UE_API FText UBehaviorTreeGraphNode::GetDescription() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005695)

<a id="sym-1005045"></a>

## UBehaviorTreeGraphNode::HasErrors

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 52 · prototype

```
UE_API bool UBehaviorTreeGraphNode::HasErrors() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005720)

<a id="sym-1005046"></a>

## UBehaviorTreeGraphNode::InitializeInstance

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 53 · prototype

```
UE_API void UBehaviorTreeGraphNode::InitializeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005694)

<a id="sym-1005047"></a>

## UBehaviorTreeGraphNode::OnSubNodeAdded

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 54 · prototype

```
UE_API void UBehaviorTreeGraphNode::OnSubNodeAdded(UAIGraphNode * SubNode)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005703)

<a id="sym-1005048"></a>

## UBehaviorTreeGraphNode::OnSubNodeRemoved

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 55 · prototype

```
UE_API void UBehaviorTreeGraphNode::OnSubNodeRemoved(UAIGraphNode * SubNode)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005704)

<a id="sym-1005049"></a>

## UBehaviorTreeGraphNode::RemoveAllSubNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 56 · prototype

```
UE_API void UBehaviorTreeGraphNode::RemoveAllSubNodes()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005705)

<a id="sym-1005050"></a>

## UBehaviorTreeGraphNode::FindSubNodeDropIndex

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 57 · prototype

```
UE_API int32 UBehaviorTreeGraphNode::FindSubNodeDropIndex(UAIGraphNode * SubNode) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005706)

<a id="sym-1005051"></a>

## UBehaviorTreeGraphNode::InsertSubNodeAt

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 58 · prototype

```
UE_API void UBehaviorTreeGraphNode::InsertSubNodeAt(UAIGraphNode * SubNode,int32 DropIndex)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005707)

<a id="sym-1005052"></a>

## UBehaviorTreeGraphNode::UpdateErrorMessage

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 59 · prototype

```
UE_API void UBehaviorTreeGraphNode::UpdateErrorMessage()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005708)

<a id="sym-1005053"></a>

## UBehaviorTreeGraphNode::GetBehaviorTreeGraph

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 62 · prototype

```
UE_API UBehaviorTreeGraph * UBehaviorTreeGraphNode::GetBehaviorTreeGraph()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005697)

<a id="sym-1005054"></a>

## UBehaviorTreeGraphNode::GetOwnerBehaviorTreeGraph

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 63 · prototype

```
UE_API UBehaviorTreeGraph * UBehaviorTreeGraphNode::GetOwnerBehaviorTreeGraph() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005698)

<a id="sym-1005055"></a>

## UBehaviorTreeGraphNode::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 65 · prototype

```
UE_API FLinearColor UBehaviorTreeGraphNode::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005709)

<a id="sym-1005056"></a>

## UBehaviorTreeGraphNode::CanPlaceBreakpoints

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 68 · function

```
bool UBehaviorTreeGraphNode::CanPlaceBreakpoints() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1005057"></a>

## UBehaviorTreeGraphNode::ClearDebuggerState

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 70 · prototype

```
UE_API void UBehaviorTreeGraphNode::ClearDebuggerState()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005717)

<a id="sym-1005058"></a>

## UBehaviorTreeGraphNode::GetNameIconStyleSet

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 73 · prototype

```
UE_API const ISlateStyle & UBehaviorTreeGraphNode::GetNameIconStyleSet() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005718)

Комментарий исходника

```
gets the style set from which GetNameIcon is queried
```

<a id="sym-1005059"></a>

## UBehaviorTreeGraphNode::GetNameIcon

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 76 · prototype

```
UE_API FName UBehaviorTreeGraphNode::GetNameIcon() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005719)

Комментарий исходника

```
gets icon resource name for title bar
```

<a id="sym-1005060"></a>

## UBehaviorTreeGraphNode::CreateAddDecoratorSubMenu

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 154 · prototype

```
UE_API void UBehaviorTreeGraphNode::CreateAddDecoratorSubMenu(class UToolMenu * Menu,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005710)

Комментарий исходника

```
creates add decorator... submenu
```

<a id="sym-1005061"></a>

## UBehaviorTreeGraphNode::CreateAddServiceSubMenu

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 157 · prototype

```
UE_API void UBehaviorTreeGraphNode::CreateAddServiceSubMenu(class UToolMenu * Menu,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005711)

Комментарий исходника

```
creates add service... submenu
```

<a id="sym-1005062"></a>

## UBehaviorTreeGraphNode::AddContextMenuActionsDecorators

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 160 · prototype

```
UE_API void UBehaviorTreeGraphNode::AddContextMenuActionsDecorators(class UToolMenu * Menu,const FName SectionName,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005712)

Комментарий исходника

```
add right click menu to create subnodes: Decorators
```

<a id="sym-1005063"></a>

## UBehaviorTreeGraphNode::AddContextMenuActionsServices

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode.h, строка 163 · prototype

```
UE_API void UBehaviorTreeGraphNode::AddContextMenuActionsServices(class UToolMenu * Menu,const FName SectionName,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005713)

Комментарий исходника

```
add right click menu to create subnodes: Services
```

<a id="sym-1005064"></a>

## UBehaviorTreeGraphNode_Composite::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 23 · prototype

```
UE_API FText UBehaviorTreeGraphNode_Composite::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005722)

<a id="sym-1005065"></a>

## UBehaviorTreeGraphNode_Composite::GetDescription

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 24 · prototype

```
UE_API FText UBehaviorTreeGraphNode_Composite::GetDescription() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005723)

<a id="sym-1005066"></a>

## UBehaviorTreeGraphNode_Composite::GetTooltipText

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 25 · prototype

```
UE_API FText UBehaviorTreeGraphNode_Composite::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005724)

<a id="sym-1005067"></a>

## UBehaviorTreeGraphNode_Composite::RefreshNodeClass

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 26 · function

```
bool UBehaviorTreeGraphNode_Composite::RefreshNodeClass()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1005068"></a>

## UBehaviorTreeGraphNode_Composite::GetNodeContextMenuActions

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 29 · prototype

```
UE_API void UBehaviorTreeGraphNode_Composite::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005727)

Комментарий исходника

```
Gets a list of actions that can be done to this particular node
```

<a id="sym-1005069"></a>

## UBehaviorTreeGraphNode_Composite::CanPlaceBreakpoints

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 32 · function

```
bool UBehaviorTreeGraphNode_Composite::CanPlaceBreakpoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1005070"></a>

## UBehaviorTreeGraphNode_Composite::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 34 · prototype

```
UE_API FLinearColor UBehaviorTreeGraphNode_Composite::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005725)

<a id="sym-1005071"></a>

## UBehaviorTreeGraphNode_Composite::PostPasteNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Composite.h, строка 38 · prototype

```
UE_API void UBehaviorTreeGraphNode_Composite::PostPasteNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005726)

<a id="sym-1005072"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTypeDescription

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 49 · prototype

```
UE_API FString UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTypeDescription() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005731)

<a id="sym-1005073"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 50 · prototype

```
UE_API FText UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005732)

<a id="sym-1005074"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 51 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005730)

<a id="sym-1005075"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetDescription

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 52 · prototype

```
UE_API FText UBehaviorTreeGraphNode_CompositeDecorator::GetDescription() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005733)

<a id="sym-1005076"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetTooltipText

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 53 · prototype

```
UE_API FText UBehaviorTreeGraphNode_CompositeDecorator::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005734)

<a id="sym-1005077"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostPlacedNewNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 54 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005735)

<a id="sym-1005078"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostLoad

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 55 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::PostLoad()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005736)

<a id="sym-1005079"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetBoundGraph

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 56 · function

```
UEdGraph * UBehaviorTreeGraphNode_CompositeDecorator::GetBoundGraph() const
```

AST · строки 56–56

```
56 Возвращает BoundGraph
```

<a id="sym-1005080"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::IsSubNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 57 · prototype

```
UE_API bool UBehaviorTreeGraphNode_CompositeDecorator::IsSubNode() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005746)

<a id="sym-1005081"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::HasErrors

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 58 · prototype

```
UE_API bool UBehaviorTreeGraphNode_CompositeDecorator::HasErrors() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005744)

<a id="sym-1005082"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::RefreshNodeClass

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 59 · prototype

```
UE_API bool UBehaviorTreeGraphNode_CompositeDecorator::RefreshNodeClass()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005741)

<a id="sym-1005083"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::UpdateNodeClassData

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 60 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::UpdateNodeClassData()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005742)

<a id="sym-1005084"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PrepareForCopying

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 62 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005737)

<a id="sym-1005085"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostCopyNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 63 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::PostCopyNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005738)

<a id="sym-1005086"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostPasteNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 64 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::PostPasteNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005739)

<a id="sym-1005087"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::SpawnMissingNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 66 · prototype

```
UE_API int32 UBehaviorTreeGraphNode_CompositeDecorator::SpawnMissingNodes(const TArray<class UBTDecorator * > & NodeInstances,const TArray<struct FBTDecoratorLogic> & Operations,int32 StartIndex)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005752)

<a id="sym-1005088"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::CollectDecoratorData

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 67 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::CollectDecoratorData(TArray<class UBTDecorator * > & NodeInstances,TArray<struct FBTDecoratorLogic> & Operations) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005747)

<a id="sym-1005089"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::SetDecoratorData

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 68 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::SetDecoratorData(class UBTCompositeNode * InParentNode,uint8 InChildIndex)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005748)

<a id="sym-1005090"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::InitializeDecorator

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 69 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::InitializeDecorator(class UBTDecorator * InnerDecorator)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005749)

<a id="sym-1005091"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::OnBlackboardUpdate

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 70 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::OnBlackboardUpdate()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005750)

<a id="sym-1005092"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::OnInnerGraphChanged

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 71 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::OnInnerGraphChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005751)

<a id="sym-1005093"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::BuildDescription

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 72 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::BuildDescription()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005756)

<a id="sym-1005094"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::UpdateBrokenInstances

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 73 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::UpdateBrokenInstances()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005743)

<a id="sym-1005095"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostEditChangeProperty

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 75 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005753)

<a id="sym-1005096"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 77 · prototype

```
UE_API FLinearColor UBehaviorTreeGraphNode_CompositeDecorator::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005754)

<a id="sym-1005097"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::ResetExecutionRange

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 79 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::ResetExecutionRange()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005729)

<a id="sym-1005098"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::CreateBoundGraph

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 86 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::CreateBoundGraph()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005745)

<a id="sym-1005099"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::ResetNodeOwner

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_CompositeDecorator.h, строка 87 · prototype

```
UE_API void UBehaviorTreeGraphNode_CompositeDecorator::ResetNodeOwner()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005740)

<a id="sym-1005100"></a>

## UBehaviorTreeGraphNode_Decorator::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Decorator.h, строка 22 · prototype

```
FText UBehaviorTreeGraphNode_Decorator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005760)

<a id="sym-1005101"></a>

## UBehaviorTreeGraphNode_Decorator::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Decorator.h, строка 23 · prototype

```
void UBehaviorTreeGraphNode_Decorator::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005758)

<a id="sym-1005102"></a>

## UBehaviorTreeGraphNode_Decorator::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Decorator.h, строка 24 · prototype

```
FLinearColor UBehaviorTreeGraphNode_Decorator::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005759)

<a id="sym-1005103"></a>

## UBehaviorTreeGraphNode_Decorator::CollectDecoratorData

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Decorator.h, строка 25 · prototype

```
void UBehaviorTreeGraphNode_Decorator::CollectDecoratorData(TArray<class UBTDecorator * > & NodeInstances,TArray<struct FBTDecoratorLogic> & Operations) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005761)

<a id="sym-1005104"></a>

## UBehaviorTreeGraphNode_Root::PostPlacedNewNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 29 · prototype

```
UE_API void UBehaviorTreeGraphNode_Root::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005763)

<a id="sym-1005105"></a>

## UBehaviorTreeGraphNode_Root::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 30 · prototype

```
UE_API void UBehaviorTreeGraphNode_Root::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005764)

<a id="sym-1005106"></a>

## UBehaviorTreeGraphNode_Root::CanDuplicateNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 31 · function

```
bool UBehaviorTreeGraphNode_Root::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1005107"></a>

## UBehaviorTreeGraphNode_Root::CanUserDeleteNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 32 · function

```
bool UBehaviorTreeGraphNode_Root::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1005108"></a>

## UBehaviorTreeGraphNode_Root::HasErrors

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 33 · function

```
bool UBehaviorTreeGraphNode_Root::HasErrors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-1005109"></a>

## UBehaviorTreeGraphNode_Root::RefreshNodeClass

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 34 · function

```
bool UBehaviorTreeGraphNode_Root::RefreshNodeClass()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1005110"></a>

## UBehaviorTreeGraphNode_Root::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 35 · prototype

```
UE_API FText UBehaviorTreeGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005765)

<a id="sym-1005111"></a>

## UBehaviorTreeGraphNode_Root::GetNameIcon

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 37 · prototype

```
UE_API FName UBehaviorTreeGraphNode_Root::GetNameIcon() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005766)

Комментарий исходника

```
gets icon resource name for title bar
```

<a id="sym-1005112"></a>

## UBehaviorTreeGraphNode_Root::GetTooltipText

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 38 · prototype

```
UE_API FText UBehaviorTreeGraphNode_Root::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005767)

<a id="sym-1005113"></a>

## UBehaviorTreeGraphNode_Root::PostEditChangeProperty

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 40 · prototype

```
UE_API void UBehaviorTreeGraphNode_Root::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005768)

<a id="sym-1005114"></a>

## UBehaviorTreeGraphNode_Root::PostEditUndo

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 41 · prototype

```
UE_API void UBehaviorTreeGraphNode_Root::PostEditUndo()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005769)

<a id="sym-1005115"></a>

## UBehaviorTreeGraphNode_Root::GetDescription

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 42 · prototype

```
UE_API FText UBehaviorTreeGraphNode_Root::GetDescription() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005770)

<a id="sym-1005116"></a>

## UBehaviorTreeGraphNode_Root::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 44 · prototype

```
UE_API FLinearColor UBehaviorTreeGraphNode_Root::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005771)

<a id="sym-1005117"></a>

## UBehaviorTreeGraphNode_Root::UpdateBlackboard

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Root.h, строка 47 · prototype

```
UE_API void UBehaviorTreeGraphNode_Root::UpdateBlackboard()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005772)

Комментарий исходника

```
notify behavior tree about blackboard change
```

<a id="sym-1005118"></a>

## UBehaviorTreeGraphNode_Service::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Service.h, строка 21 · prototype

```
FText UBehaviorTreeGraphNode_Service::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005776)

<a id="sym-1005119"></a>

## UBehaviorTreeGraphNode_Service::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Service.h, строка 22 · prototype

```
void UBehaviorTreeGraphNode_Service::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005774)

<a id="sym-1005120"></a>

## UBehaviorTreeGraphNode_Service::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Service.h, строка 23 · prototype

```
FLinearColor UBehaviorTreeGraphNode_Service::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005775)

<a id="sym-1005121"></a>

## UBehaviorTreeGraphNode_SimpleParallel::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_SimpleParallel.h, строка 21 · prototype

```
void UBehaviorTreeGraphNode_SimpleParallel::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005778)

<a id="sym-1005122"></a>

## UBehaviorTreeGraphNode_SimpleParallel::GetPinHoverText

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_SimpleParallel.h, строка 22 · prototype

```
void UBehaviorTreeGraphNode_SimpleParallel::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005779)

<a id="sym-1005123"></a>

## UBehaviorTreeGraphNode_SubtreeTask::UpdateInjectedNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_SubtreeTask.h, строка 28 · prototype

```
bool UBehaviorTreeGraphNode_SubtreeTask::UpdateInjectedNodes()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005781)

Комментарий исходника

```
updates nodes injected from subtree's root
```

<a id="sym-1005124"></a>

## UBehaviorTreeGraphNode_SubtreeTask::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_SubtreeTask.h, строка 30 · prototype

```
FLinearColor UBehaviorTreeGraphNode_SubtreeTask::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005782)

<a id="sym-1005125"></a>

## UBehaviorTreeGraphNode_Task::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Task.h, строка 21 · prototype

```
void UBehaviorTreeGraphNode_Task::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005784)

<a id="sym-1005126"></a>

## UBehaviorTreeGraphNode_Task::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Task.h, строка 22 · prototype

```
FText UBehaviorTreeGraphNode_Task::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005785)

<a id="sym-1005127"></a>

## UBehaviorTreeGraphNode_Task::GetNodeContextMenuActions

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Task.h, строка 24 · prototype

```
void UBehaviorTreeGraphNode_Task::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005786)

Комментарий исходника

```
Gets a list of actions that can be done to this particular node
```

<a id="sym-1005128"></a>

## UBehaviorTreeGraphNode_Task::CanPlaceBreakpoints

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Task.h, строка 26 · function

```
bool UBehaviorTreeGraphNode_Task::CanPlaceBreakpoints() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1005129"></a>

## UBehaviorTreeGraphNode_Task::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeGraphNode_Task.h, строка 27 · prototype

```
FLinearColor UBehaviorTreeGraphNode_Task::GetBackgroundColor(bool bIsActiveForDebugger) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005787)

<a id="sym-1005130"></a>

## UBlackboardDataFactory::FactoryCreateNew

Source/Editor/BehaviorTreeEditor/Classes/BlackboardDataFactory.h, строка 23 · prototype

```
UObject * UBlackboardDataFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005790)

Комментарий исходника

```
UFactory interface
```

<a id="sym-1005131"></a>

## UBlackboardDataFactory::CanCreateNew

Source/Editor/BehaviorTreeEditor/Classes/BlackboardDataFactory.h, строка 24 · prototype

```
bool UBlackboardDataFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005789)

<a id="sym-1005132"></a>

## FBehaviorTreeSchemaAction_AutoArrange::GENERATED_USTRUCT_BODY

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 40 · prototype

```
FBehaviorTreeSchemaAction_AutoArrange::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1005133"></a>

## FBehaviorTreeSchemaAction_AutoArrange::FBehaviorTreeSchemaAction_AutoArrange

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 42 · function

```
FBehaviorTreeSchemaAction_AutoArrange::FBehaviorTreeSchemaAction_AutoArrange()
```

AST · строки 42–43

```
43 Инициализирует — : FEdGraphSchemaAction()
43 Пустое тело функции.
```

<a id="sym-1005134"></a>

## FBehaviorTreeSchemaAction_AutoArrange::FBehaviorTreeSchemaAction_AutoArrange

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 45 · function

```
FBehaviorTreeSchemaAction_AutoArrange::FBehaviorTreeSchemaAction_AutoArrange(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 45–47

```
46 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
47 Пустое тело функции.
```

<a id="sym-1005135"></a>

## FBehaviorTreeSchemaAction_AutoArrange::PerformAction

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 50 · prototype

```
UEdGraphNode * FBehaviorTreeSchemaAction_AutoArrange::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005963)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction Interface
```

<a id="sym-1005136"></a>

## UEdGraphSchema_BehaviorTree::CreateDefaultNodesForGraph

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 60 · prototype

```
UE_API void UEdGraphSchema_BehaviorTree::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005965)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-1005137"></a>

## UEdGraphSchema_BehaviorTree::GetGraphContextActions

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 61 · prototype

```
UE_API void UEdGraphSchema_BehaviorTree::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005970)

<a id="sym-1005138"></a>

## UEdGraphSchema_BehaviorTree::GetContextMenuActions

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 62 · prototype

```
UE_API void UEdGraphSchema_BehaviorTree::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005971)

<a id="sym-1005139"></a>

## UEdGraphSchema_BehaviorTree::CanCreateConnection

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 63 · prototype

```
UE_API const FPinConnectionResponse UEdGraphSchema_BehaviorTree::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005972)

<a id="sym-1005140"></a>

## UEdGraphSchema_BehaviorTree::CanMergeNodes

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 64 · prototype

```
UE_API const FPinConnectionResponse UEdGraphSchema_BehaviorTree::CanMergeNodes(const UEdGraphNode * A,const UEdGraphNode * B) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005975)

<a id="sym-1005141"></a>

## UEdGraphSchema_BehaviorTree::GetPinTypeColor

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 65 · prototype

```
UE_API FLinearColor UEdGraphSchema_BehaviorTree::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005976)

<a id="sym-1005142"></a>

## UEdGraphSchema_BehaviorTree::CreateConnectionDrawingPolicy

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 66 · prototype

```
UE_API class FConnectionDrawingPolicy * UEdGraphSchema_BehaviorTree::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005977)

<a id="sym-1005143"></a>

## UEdGraphSchema_BehaviorTree::IsCacheVisualizationOutOfDate

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 67 · prototype

```
UE_API bool UEdGraphSchema_BehaviorTree::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005978)

<a id="sym-1005144"></a>

## UEdGraphSchema_BehaviorTree::GetCurrentVisualizationCacheID

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 68 · prototype

```
UE_API int32 UEdGraphSchema_BehaviorTree::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005979)

<a id="sym-1005145"></a>

## UEdGraphSchema_BehaviorTree::ForceVisualizationCacheClear

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 69 · prototype

```
UE_API void UEdGraphSchema_BehaviorTree::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005980)

<a id="sym-1005146"></a>

## UEdGraphSchema_BehaviorTree::GetGraphNodeContextActions

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 72 · prototype

```
UE_API void UEdGraphSchema_BehaviorTree::GetGraphNodeContextActions(FGraphContextMenuBuilder & ContextMenuBuilder,int32 SubNodeFlags) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005966)

<a id="sym-1005147"></a>

## UEdGraphSchema_BehaviorTree::GetSubNodeClasses

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 73 · prototype

```
UE_API void UEdGraphSchema_BehaviorTree::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005967)

<a id="sym-1005148"></a>

## UEdGraphSchema_BehaviorTree::GetClassCache

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 81 · prototype

```
UE_API FGraphNodeClassHelper & UEdGraphSchema_BehaviorTree::GetClassCache() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005968)

<a id="sym-1005149"></a>

## UEdGraphSchema_BehaviorTree::IsNodeSubtreeTask

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTree.h, строка 82 · prototype

```
UE_API bool UEdGraphSchema_BehaviorTree::IsNodeSubtreeTask(const FGraphNodeClassData & NodeClass) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005969)

<a id="sym-1005150"></a>

## FDecoratorSchemaAction_NewNode::GENERATED_USTRUCT_BODY

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 36 · prototype

```
FDecoratorSchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1005151"></a>

## FDecoratorSchemaAction_NewNode::FDecoratorSchemaAction_NewNode

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 42 · function

```
FDecoratorSchemaAction_NewNode::FDecoratorSchemaAction_NewNode()
```

AST · строки 42–45

```
43 Инициализирует — : FEdGraphSchemaAction() , NodeTemplate(nullptr)
45 Пустое тело функции.
```

<a id="sym-1005152"></a>

## FDecoratorSchemaAction_NewNode::FDecoratorSchemaAction_NewNode

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 47 · function

```
FDecoratorSchemaAction_NewNode::FDecoratorSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 47–50

```
48 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping) , NodeTemplate(nullptr)
50 Пустое тело функции.
```

<a id="sym-1005153"></a>

## FDecoratorSchemaAction_NewNode::PerformAction

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 53 · prototype

```
UEdGraphNode * FDecoratorSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005981)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction Interface
```

<a id="sym-1005154"></a>

## FDecoratorSchemaAction_NewNode::PerformAction

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 54 · prototype

```
UEdGraphNode * FDecoratorSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005982)

<a id="sym-1005155"></a>

## FDecoratorSchemaAction_NewNode::AddReferencedObjects

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 55 · prototype

```
void FDecoratorSchemaAction_NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005983)

<a id="sym-1005156"></a>

## FDecoratorSchemaAction_NewNode::SpawnNodeFromTemplate

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 59 · function

```
NodeType * FDecoratorSchemaAction_NewNode::SpawnNodeFromTemplate(class UEdGraph * ParentGraph,NodeType * InTemplateNode,const FVector2f & Location)
```

AST · строки 59–65

```
61 Объявляет — FDecoratorSchemaAction_NewNode Action;
62 Записывает в Action.NodeTemplate значение InTemplateNode
64 Возвращает Cast<NodeType>(Action.PerformAction(ParentGraph, NULL, Location))
```

<a id="sym-1005157"></a>

## UEdGraphSchema_BehaviorTreeDecorator::AddPin

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 76 · prototype

```
UE_API void UEdGraphSchema_BehaviorTreeDecorator::AddPin(class UEdGraphNode * InGraphNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1005158"></a>

## UEdGraphSchema_BehaviorTreeDecorator::RemovePin

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 77 · prototype

```
UE_API void UEdGraphSchema_BehaviorTreeDecorator::RemovePin(class UEdGraphPin * InGraphPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1005159"></a>

## UEdGraphSchema_BehaviorTreeDecorator::CreateDefaultNodesForGraph

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 80 · prototype

```
UE_API void UEdGraphSchema_BehaviorTreeDecorator::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005986)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-1005160"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetGraphContextActions

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 81 · prototype

```
UE_API void UEdGraphSchema_BehaviorTreeDecorator::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005988)

<a id="sym-1005161"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetContextMenuActions

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 82 · prototype

```
UE_API void UEdGraphSchema_BehaviorTreeDecorator::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005989)

<a id="sym-1005162"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetParentContextMenuName

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 83 · function

```
FName UEdGraphSchema_BehaviorTreeDecorator::GetParentContextMenuName() const
```

AST · строки 83–83

```
83 Возвращает NAME_None
```

<a id="sym-1005163"></a>

## UEdGraphSchema_BehaviorTreeDecorator::CanCreateConnection

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 84 · prototype

```
UE_API const FPinConnectionResponse UEdGraphSchema_BehaviorTreeDecorator::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005990)

<a id="sym-1005164"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetPinTypeColor

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 85 · prototype

```
UE_API FLinearColor UEdGraphSchema_BehaviorTreeDecorator::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005991)

<a id="sym-1005165"></a>

## UEdGraphSchema_BehaviorTreeDecorator::ShouldHidePinDefaultValue

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 86 · prototype

```
UE_API bool UEdGraphSchema_BehaviorTreeDecorator::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005992)

<a id="sym-1005166"></a>

## UEdGraphSchema_BehaviorTreeDecorator::IsCacheVisualizationOutOfDate

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 87 · prototype

```
UE_API bool UEdGraphSchema_BehaviorTreeDecorator::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005993)

<a id="sym-1005167"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetCurrentVisualizationCacheID

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 88 · prototype

```
UE_API int32 UEdGraphSchema_BehaviorTreeDecorator::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005994)

<a id="sym-1005168"></a>

## UEdGraphSchema_BehaviorTreeDecorator::ForceVisualizationCacheClear

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 89 · prototype

```
UE_API void UEdGraphSchema_BehaviorTreeDecorator::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005995)

<a id="sym-1005169"></a>

## UEdGraphSchema_BehaviorTreeDecorator::AddNewDecoratorAction

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 92 · prototype

```
UE_API TSharedPtr<FDecoratorSchemaAction_NewNode> UEdGraphSchema_BehaviorTreeDecorator::AddNewDecoratorAction(FGraphContextMenuBuilder & ContextMenuBuilder,const FText & Category,const FText & MenuDesc,const FText & Tooltip)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005985)

<a id="sym-1005170"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetClassCache

Source/Editor/BehaviorTreeEditor/Classes/EdGraphSchema_BehaviorTreeDecorator.h, строка 95 · prototype

```
UE_API FGraphNodeClassHelper & UEdGraphSchema_BehaviorTreeDecorator::GetClassCache() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005987)

<a id="sym-1005171"></a>

## FValueOrBBKeyDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 29 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005918)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005172"></a>

## FValueOrBBKeyDetails::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 31 · prototype

```
UE_API void FValueOrBBKeyDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 149](symbols-1006.md#sym-1005928) · [строка 202](symbols-1006.md#sym-1005931) · [строка 239](symbols-1006.md#sym-1005934) · [строка 280](symbols-1006.md#sym-1005937)

<a id="sym-1005173"></a>

## FValueOrBBKeyDetails::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 32 · prototype

```
UE_API void FValueOrBBKeyDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005925)

<a id="sym-1005174"></a>

## FValueOrBBKeyDetails::CanEditDefaultValue

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 34 · prototype

```
UE_API bool FValueOrBBKeyDetails::CanEditDefaultValue() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005926)

<a id="sym-1005175"></a>

## FValueOrBBKeyDetails::ValidateData

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 43 · prototype

```
UE_API void FValueOrBBKeyDetails::ValidateData()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005942)

<a id="sym-1005176"></a>

## FValueOrBBKeyDetails::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 44 · prototype

```
UE_API TSharedRef<SWidget> FValueOrBBKeyDetails::CreateDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005927)

<a id="sym-1005177"></a>

## FValueOrBBKeyDetails::GetMatchingKeys

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 46 · prototype

```
UE_API void FValueOrBBKeyDetails::GetMatchingKeys(TArray<FName> & OutNames)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005941)

<a id="sym-1005178"></a>

## FValueOrBBKeyDetails::HasAccessToBlackboard

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 47 · prototype

```
UE_API bool FValueOrBBKeyDetails::HasAccessToBlackboard() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1005179"></a>

## FValueOrBBKeyDetails::OnGetKeyNames

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 48 · prototype

```
UE_API TSharedRef<SWidget> FValueOrBBKeyDetails::OnGetKeyNames()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005947)

<a id="sym-1005180"></a>

## FValueOrBBKeyDetails::OnKeyChanged

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 49 · prototype

```
UE_API void FValueOrBBKeyDetails::OnKeyChanged(int32 Index)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005948)

<a id="sym-1005181"></a>

## FValueOrBBKeyDetails::GetKeyDesc

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 50 · prototype

```
UE_API FText FValueOrBBKeyDetails::GetKeyDesc() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005949)

<a id="sym-1005182"></a>

## FValueOrBBKeyDetails::GetDataPtr

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 51 · prototype

```
UE_API const FValueOrBlackboardKeyBase * FValueOrBBKeyDetails::GetDataPtr() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005950)

<a id="sym-1005183"></a>

## FValueOrBBKeyDetails_Class::MakeInstance

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 58 · prototype

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Class::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005919)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005184"></a>

## FValueOrBBKeyDetails_Class::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 60 · prototype

```
void FValueOrBBKeyDetails_Class::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005928)

<a id="sym-1005185"></a>

## FValueOrBBKeyDetails_Class::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 61 · prototype

```
void FValueOrBBKeyDetails_Class::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005929)

<a id="sym-1005186"></a>

## FValueOrBBKeyDetails_Class::ValidateData

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 66 · prototype

```
void FValueOrBBKeyDetails_Class::ValidateData()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005943)

<a id="sym-1005187"></a>

## FValueOrBBKeyDetails_Class::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 67 · prototype

```
TSharedRef<SWidget> FValueOrBBKeyDetails_Class::CreateDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005930)

<a id="sym-1005188"></a>

## FValueOrBBKeyDetails_Class::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 69 · prototype

```
void FValueOrBBKeyDetails_Class::OnBaseClassChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005951)

<a id="sym-1005189"></a>

## FValueOrBBKeyDetails_Class::OnSetClass

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 70 · prototype

```
void FValueOrBBKeyDetails_Class::OnSetClass(const UClass * NewClass)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005952)

<a id="sym-1005190"></a>

## FValueOrBBKeyDetails_Class::OnGetSelectedClass

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 71 · prototype

```
const UClass * FValueOrBBKeyDetails_Class::OnGetSelectedClass() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005953)

<a id="sym-1005191"></a>

## FValueOrBBKeyDetails_Class::BrowseToClass

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 72 · prototype

```
void FValueOrBBKeyDetails_Class::BrowseToClass() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005954)

<a id="sym-1005192"></a>

## FValueOrBBKeyDetails_Enum::MakeInstance

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 79 · prototype

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Enum::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005920)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005193"></a>

## FValueOrBBKeyDetails_Enum::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 81 · prototype

```
void FValueOrBBKeyDetails_Enum::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005931)

<a id="sym-1005194"></a>

## FValueOrBBKeyDetails_Enum::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 82 · prototype

```
void FValueOrBBKeyDetails_Enum::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005932)

<a id="sym-1005195"></a>

## FValueOrBBKeyDetails_Enum::ValidateData

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 88 · prototype

```
void FValueOrBBKeyDetails_Enum::ValidateData()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005944)

<a id="sym-1005196"></a>

## FValueOrBBKeyDetails_Enum::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 89 · prototype

```
TSharedRef<SWidget> FValueOrBBKeyDetails_Enum::CreateDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005933)

<a id="sym-1005197"></a>

## FValueOrBBKeyDetails_Enum::OnEnumSelectionChanged

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 91 · prototype

```
void FValueOrBBKeyDetails_Enum::OnEnumSelectionChanged(int32 NewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005956)

<a id="sym-1005198"></a>

## FValueOrBBKeyDetails_Enum::OnEnumTypeChanged

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 92 · prototype

```
void FValueOrBBKeyDetails_Enum::OnEnumTypeChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005955)

<a id="sym-1005199"></a>

## FValueOrBBKeyDetails_Enum::OnNativeEnumTypeNameChanged

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 93 · prototype

```
void FValueOrBBKeyDetails_Enum::OnNativeEnumTypeNameChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005957)

<a id="sym-1005200"></a>

## FValueOrBBKeyDetails_Enum::GetEnumValue

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 94 · prototype

```
int32 FValueOrBBKeyDetails_Enum::GetEnumValue() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005958)

<a id="sym-1005201"></a>

## FValueOrBBKeyDetails_Enum::CanEditEnumType

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 95 · prototype

```
bool FValueOrBBKeyDetails_Enum::CanEditEnumType() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005959)

<a id="sym-1005202"></a>

## FValueOrBBKeyDetails_Object::MakeInstance

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 102 · prototype

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Object::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005921)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005203"></a>

## FValueOrBBKeyDetails_Object::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 104 · prototype

```
void FValueOrBBKeyDetails_Object::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005934)

<a id="sym-1005204"></a>

## FValueOrBBKeyDetails_Object::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 105 · prototype

```
void FValueOrBBKeyDetails_Object::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005935)

<a id="sym-1005205"></a>

## FValueOrBBKeyDetails_Object::ValidateData

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 110 · prototype

```
void FValueOrBBKeyDetails_Object::ValidateData()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005945)

<a id="sym-1005206"></a>

## FValueOrBBKeyDetails_Object::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 111 · prototype

```
TSharedRef<SWidget> FValueOrBBKeyDetails_Object::CreateDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005936)

<a id="sym-1005207"></a>

## FValueOrBBKeyDetails_Object::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 113 · prototype

```
void FValueOrBBKeyDetails_Object::OnBaseClassChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005946)

<a id="sym-1005208"></a>

## FValueOrBBKeyDetails_Object::OnObjectChanged

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 114 · prototype

```
void FValueOrBBKeyDetails_Object::OnObjectChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005960)

<a id="sym-1005209"></a>

## FValueOrBBKeyDetails_Object::OnGetObjectPath

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 115 · prototype

```
FString FValueOrBBKeyDetails_Object::OnGetObjectPath() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005961)

<a id="sym-1005210"></a>

## FValueOrBBKeyDetails_Object::BrowseToObject

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 116 · prototype

```
void FValueOrBBKeyDetails_Object::BrowseToObject() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005962)

<a id="sym-1005211"></a>

## FValueOrBBKeyDetails_Struct::MakeInstance

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 123 · prototype

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Struct::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005922)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005212"></a>

## FValueOrBBKeyDetails_Struct::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 125 · prototype

```
void FValueOrBBKeyDetails_Struct::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005937)

<a id="sym-1005213"></a>

## FValueOrBBKeyDetails_Struct::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 126 · prototype

```
void FValueOrBBKeyDetails_Struct::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005938)

<a id="sym-1005214"></a>

## FValueOrBBKeyDetails_WithChild::MakeInstance

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 136 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_WithChild::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005923)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005215"></a>

## FValueOrBBKeyDetails_WithChild::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Classes/ValueOrBBKeyDetails.h, строка 137 · prototype

```
UE_API void FValueOrBBKeyDetails_WithChild::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005939)

<a id="sym-1005216"></a>

## UAssetDefinition_BehaviorTree::GetAssetDisplayName

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_BehaviorTree.cpp, строка 15 · function

```
FText UAssetDefinition_BehaviorTree::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_BehaviorTree", "Behavior Tree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("AssetTypeActions_BehaviorTree", "Behavior Tree")
```

<a id="sym-1005217"></a>

## UAssetDefinition_BehaviorTree::GetAssetColor

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_BehaviorTree.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_BehaviorTree::GetAssetColor() const
```

Возвращает результат FColor с аргументами 149,70,255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FColor(149,70,255)
```

<a id="sym-1005218"></a>

## UAssetDefinition_BehaviorTree::GetAssetClass

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_BehaviorTree.cpp, строка 25 · function

```
TSoftClassPtr<> UAssetDefinition_BehaviorTree::GetAssetClass() const
```

Возвращает результат UBehaviorTree::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UBehaviorTree::StaticClass()
```

<a id="sym-1005219"></a>

## UAssetDefinition_BehaviorTree::GetAssetCategories

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_BehaviorTree.cpp, строка 30 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_BehaviorTree::GetAssetCategories() const
```

AST · строки 30–34

```
32 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::AI, LOCTEXT("AssetDefinition_BehaviorTreeSubMenu", "NPC"), ECategoryMenuType::Section) };
33 Возвращает Categories
```

<a id="sym-1005220"></a>

## UAssetDefinition_BehaviorTree::OpenAssets

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_BehaviorTree.cpp, строка 36 · function

```
EAssetCommandResult UAssetDefinition_BehaviorTree::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 36–62

```
38 Объявляет — const EToolkitMode::Type Mode = OpenArgs.GetToolkitMode();
40 Перебор — for (UBehaviorTree* BehaviorTree : OpenArgs.LoadObjects<UBehaviorTree>())
43   Объявляет — bool bFoundExisting = false;
44   Если (BehaviorTree->BlackboardAsset != nullptr)
46     Объявляет — constexpr bool bFocusIfOpen = false;
47     Объявляет — FBehaviorTreeEditor* ExistingInstance = static_cast<FBehaviorTreeEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(BehaviorTree->BlackboardAsset, bFocusIfOpen));
48     Если (ExistingInstance != nullptr && ExistingInstance->GetBehaviorTree() == nullptr)
50       Вызывает ExistingInstance->InitBehaviorTreeEditor(Mode, OpenArgs.ToolkitHost, BehaviorTree)
51       Записывает в bFoundExisting значение true
55   Если (!bFoundExisting)
57     Объявляет — FBehaviorTreeEditorModule& BehaviorTreeEditorModule = FModuleManager::GetModuleChecked<FBehaviorTreeEditorModule>("BehaviorTreeEditor");
58     Вызывает BehaviorTreeEditorModule.CreateBehaviorTreeEditor(Mode, OpenArgs.ToolkitHost, BehaviorTree)
61 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1005221"></a>

## UAssetDefinition_BehaviorTree::PerformAssetDiff

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_BehaviorTree.cpp, строка 64 · function

```
EAssetCommandResult UAssetDefinition_BehaviorTree::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 64–115

```
66 Объявляет — UBehaviorTree* OldBehaviorTree = Cast<UBehaviorTree>(DiffArgs.OldAsset);
67 Объявляет — UBehaviorTree* NewBehaviorTree = Cast<UBehaviorTree>(DiffArgs.NewAsset);
68 Вызывает check(NewBehaviorTree != nullptr || OldBehaviorTree != nullptr)
72 Объявляет — const bool bIsSingleAsset = !NewBehaviorTree || !OldBehaviorTree || (NewBehaviorTree->GetName() == OldBehaviorTree->GetName());
74 Объявляет — FText WindowTitle = LOCTEXT("NamelessBehaviorTreeDiff", "Behavior Tree Diff");
76 Если (bIsSingleAsset)
79   Объявляет — FString TreeName;
80   Если (NewBehaviorTree)
82     Записывает в TreeName значение NewBehaviorTree->GetName()
84   Иначе
84     Если (OldBehaviorTree)
86       Записывает в TreeName значение OldBehaviorTree->GetName()
88   Записывает в WindowTitle значение FText::Format(LOCTEXT("Behavior Tree Diff", "{0} - Behavior Tree Diff"), FText::FromString(TreeName))
91 Объявляет — const TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2f(1000.f,800.f));
95 Вызывает Window->SetContent (SNew(SBehaviorTreeDiff) .BehaviorTreeOld(OldBehaviorTree) .BehaviorTreeNew(NewBehaviorTree) .OldRevision(DiffArgs.OldRevision) .NewRevision(DiffArgs.NewRevision) .ShowAssetNames(!bIsSingleAsset) .OpenInDefaults_UObject(this, &UAssetDefinition_BehaviorTree::OpenInDefaults))
105 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveModalWindow();
106 Если (ActiveModal.IsValid())
108   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
110 Иначе
112   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
114 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1005222"></a>

## UAssetDefinition_BehaviorTree::OpenInDefaults

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_BehaviorTree.cpp, строка 117 · function

```
void UAssetDefinition_BehaviorTree::OpenInDefaults(class UBehaviorTree * OldBehaviorTree,class UBehaviorTree * NewBehaviorTree) const
```

AST · строки 117–123

```
119 Объявляет — FAssetDiffArgs DiffArgs;
120 Записывает в DiffArgs.OldAsset значение OldBehaviorTree
121 Записывает в DiffArgs.NewAsset значение NewBehaviorTree
122 Вызывает Super::PerformAssetDiff(DiffArgs)
```

<a id="sym-1005223"></a>

## UAssetDefinition_Blackboard::GetAssetDisplayName

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.cpp, строка 12 · function

```
FText UAssetDefinition_Blackboard::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_Blackboard", "Blackboard". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("AssetTypeActions_Blackboard", "Blackboard")
```

<a id="sym-1005224"></a>

## UAssetDefinition_Blackboard::GetAssetColor

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.cpp, строка 17 · function

```
FLinearColor UAssetDefinition_Blackboard::GetAssetColor() const
```

Возвращает результат FColor с аргументами 201, 29, 85. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FColor(201, 29, 85)
```

<a id="sym-1005225"></a>

## UAssetDefinition_Blackboard::GetAssetClass

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.cpp, строка 22 · function

```
TSoftClassPtr<> UAssetDefinition_Blackboard::GetAssetClass() const
```

Возвращает результат UBlackboardData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает UBlackboardData::StaticClass()
```

<a id="sym-1005226"></a>

## UAssetDefinition_Blackboard::GetAssetCategories

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.cpp, строка 27 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Blackboard::GetAssetCategories() const
```

AST · строки 27–31

```
29 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::AI, LOCTEXT("AssetDefinition_BlackboardSubMenu", "NPC"), ECategoryMenuType::Section) };
30 Возвращает Categories
```

<a id="sym-1005227"></a>

## UAssetDefinition_Blackboard::OpenAssets

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_Blackboard::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 33–41

```
35 Объявляет — FBehaviorTreeEditorModule& BehaviorTreeEditorModule = FModuleManager::LoadModuleChecked<FBehaviorTreeEditorModule>("BehaviorTreeEditor");
36 Перебор — for (UBlackboardData* BlackboardData : OpenArgs.LoadObjects<UBlackboardData>())
38   Вызывает BehaviorTreeEditorModule.CreateBehaviorTreeEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, BlackboardData)
40 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1005228"></a>

## UAssetDefinition_Blackboard::GetAssetDisplayName

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.h, строка 15 · prototype

```
FText UAssetDefinition_Blackboard::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005223)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1005229"></a>

## UAssetDefinition_Blackboard::GetAssetColor

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_Blackboard::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005224)

<a id="sym-1005230"></a>

## UAssetDefinition_Blackboard::GetAssetClass

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_Blackboard::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1005231"></a>

## UAssetDefinition_Blackboard::GetAssetCategories

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_Blackboard::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005226)

<a id="sym-1005232"></a>

## UAssetDefinition_Blackboard::OpenAssets

Source/Editor/BehaviorTreeEditor/Private/AssetDefinition_Blackboard.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_Blackboard::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005227)

<a id="sym-1005233"></a>

## FBehaviorTreeConnectionDrawingPolicy::FBehaviorTreeConnectionDrawingPolicy

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeConnectionDrawingPolicy.cpp, строка 19 · function

```
FBehaviorTreeConnectionDrawingPolicy::FBehaviorTreeConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 19–22

```
20 Инициализирует — : FAIGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
21 Пустое тело функции.
```

<a id="sym-1005234"></a>

## FBehaviorTreeConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeConnectionDrawingPolicy.cpp, строка 24 · function

```
void FBehaviorTreeConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 24–77

```
26 Записывает в Params.AssociatedPin1 значение OutputPin
27 Записывает в Params.AssociatedPin2 значение InputPin
28 Записывает в Params.WireThickness значение 1.5f
30 Записывает в Params.WireColor значение BehaviorTreeColors::Connection::Default
32 Объявляет — const bool bDeemphasizeUnhoveredPins = HoveredPins.Num() > 0;
33 Если (bDeemphasizeUnhoveredPins)
35   Вызывает ApplyHoverDeemphasis(OutputPin, InputPin, /*inout*/ Params.WireThickness, /*inout*/ Params.WireColor)
38 Объявляет — UBehaviorTreeGraphNode* FromNode = OutputPin ? Cast<UBehaviorTreeGraphNode>(OutputPin->GetOwningNode()) : NULL;
39 Объявляет — UBehaviorTreeGraphNode* ToNode = InputPin ? Cast<UBehaviorTreeGraphNode>(InputPin->GetOwningNode()) : NULL;
40 Если (ToNode && FromNode)
42   Если ((ToNode->bDebuggerMarkCurrentlyActive && FromNode->bDebuggerMarkCurrentlyActive) || (ToNode->bDebuggerMarkPreviouslyActive && FromNode->bDebuggerMarkPreviouslyActive))
45     Записывает в Params.WireThickness значение 10.0f
46     Записывает в Params.bDrawBubbles значение true
48   Иначе
48     Если (FBehaviorTreeDebugger::IsPlaySessionPaused())
50       Объявляет — UBehaviorTreeGraphNode* FirstToNode = ToNode;
51       Объявляет — int32 FirstPathIdx = ToNode->DebuggerSearchPathIndex;
52       Цикл — for (int32 i = 0; i < ToNode->Decorators.Num(); i++)
54         Объявляет — UBehaviorTreeGraphNode* TestNode = ToNode->Decorators[i];
55         Если (TestNode->DebuggerSearchPathIndex != INDEX_NONE && (TestNode->bDebuggerMarkSearchSucceeded || TestNode->bDebuggerMarkSearchFailed))
58           Если (TestNode->DebuggerSearchPathIndex < FirstPathIdx || FirstPathIdx == INDEX_NONE)
60             Записывает в FirstPathIdx значение TestNode->DebuggerSearchPathIndex
61             Записывает в FirstToNode значение TestNode
66       Если (FirstToNode->bDebuggerMarkSearchSucceeded || FirstToNode->bDebuggerMarkSearchFailed)
68         Записывает в Params.WireThickness значение 5.0f
69         Записывает в Params.WireColor значение FirstToNode->bDebuggerMarkSearchSucceeded ? BehaviorTreeColors::Debugger::SearchSucceeded : BehaviorTreeColors::Debugger::SearchFailed
73         Записывает в Params.bUserFlag1 значение true
```

<a id="sym-1005235"></a>

## FBehaviorTreeConnectionDrawingPolicy::FBehaviorTreeConnectionDrawingPolicy

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeConnectionDrawingPolicy.h, строка 21 · prototype

```
UE_API FBehaviorTreeConnectionDrawingPolicy::FBehaviorTreeConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005233)

<a id="sym-1005236"></a>

## FBehaviorTreeConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeConnectionDrawingPolicy.h, строка 24 · prototype

```
UE_API void FBehaviorTreeConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005234)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-1005237"></a>

## FBehaviorTreeDebugger::FBehaviorTreeDebugger

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 30 · function

```
FBehaviorTreeDebugger::FBehaviorTreeDebugger()
```

AST · строки 30–52

```
32 Записывает в TreeAsset значение NULL
33 Записывает в bIsPIEActive значение false
34 Записывает в bIsCurrentSubtree значение false
35 Записывает в StoppedOnBreakpointExecutionIndex значение INDEX_NONE
36 Записывает в StepForwardIntoIdx значение INDEX_NONE
37 Записывает в StepForwardOverIdx значение INDEX_NONE
38 Записывает в StepBackIntoIdx значение INDEX_NONE
39 Записывает в StepBackOverIdx значение INDEX_NONE
40 Записывает в StepOutIdx значение INDEX_NONE
41 Записывает в SavedTimestamp значение 0.
42 Записывает в CurrentTimestamp значение 0.
43 Записывает в RewindDebuggerTimestamp значение 0.
45 Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FBehaviorTreeDebugger::OnBeginPIE)
46 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FBehaviorTreeDebugger::OnEndPIE)
47 Вызывает FEditorDelegates::PausePIE.AddRaw(this, &FBehaviorTreeDebugger::OnPausePIE)
49 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
50   Операция — UBehaviorTreeComponent::ActiveDebuggerCounter++
```

<a id="sym-1005238"></a>

## FBehaviorTreeDebugger::~FBehaviorTreeDebugger

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 54 · function

```
FBehaviorTreeDebugger::~FBehaviorTreeDebugger()
```

AST · строки 54–67

```
56 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
57 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
58 Вызывает FEditorDelegates::PausePIE.RemoveAll(this)
59 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
60 Вызывает FBehaviorTreeDelegates::OnTreeStarted.RemoveAll(this)
61 Вызывает FBehaviorTreeDelegates::OnDebugLocked.RemoveAll(this)
62 Вызывает FBehaviorTreeDelegates::OnDebugSelected.RemoveAll(this)
64 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
65   Операция — UBehaviorTreeComponent::ActiveDebuggerCounter--
```

<a id="sym-1005239"></a>

## FBehaviorTreeDebugger::CacheRootNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 69 · function

```
void FBehaviorTreeDebugger::CacheRootNode()
```

AST · строки 69–84

```
71 Если (RootNode.IsValid() || TreeAsset == nullptr || TreeAsset->BTGraph == nullptr)
73   Завершает вызов без значения
76 Перебор — for (const auto& Node : TreeAsset->BTGraph->Nodes)
78   Записывает в RootNode значение Cast<UBehaviorTreeGraphNode_Root>(Node)
79   Если (RootNode.IsValid())
81     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005240"></a>

## FBehaviorTreeDebugger::Setup

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 86 · function

```
void FBehaviorTreeDebugger::Setup(UBehaviorTree * InTreeAsset,TSharedRef<FBehaviorTreeEditor> InEditorOwner)
```

AST · строки 86–106

```
88 Записывает в EditorOwner значение InEditorOwner
89 Записывает в TreeAsset значение InTreeAsset
90 Записывает в DebuggerInstanceIndex значение INDEX_NONE
91 Записывает в ActiveStepIndex значение 0
92 Записывает в LastValidExecutionStepId значение FBehaviorTreeExecutionStep::InvalidExecutionId
93 Вызывает ActiveBreakpoints.Reset()
94 Вызывает KnownInstances.Reset()
96 Вызывает CacheRootNode()
98 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
99   Если (IsPIESimulating())
101     Вызывает OnBeginPIE(GEditor->bIsSimulatingInEditor)
103     Вызывает Refresh()
```

<a id="sym-1005241"></a>

## FBehaviorTreeDebugger::Refresh

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 108 · function

```
void FBehaviorTreeDebugger::Refresh()
```

AST · строки 108–137

```
110 Вызывает CacheRootNode()
112 Если (IsPIESimulating() && IsDebuggerReady())
115   Если (IsPlaySessionPaused() && TreeInstance.IsValid())
117     Вызывает FindLockedDebugActor(GEditor->PlayWorld)
119     Вызывает UpdateDebuggerInstance()
120     Вызывает UpdateAvailableActions()
122     Если (DebuggerInstanceIndex != INDEX_NONE)
124       Вызывает UpdateDebuggerViewOnStepChange()
125       Вызывает UpdateDebuggerViewOnTick()
127       Объявляет — FBehaviorTreeExecutionStep& ExecutionStep = TreeInstance->DebuggerSteps[ActiveStepIndex];
128       Объявляет — const FBehaviorTreeDebuggerInstance& ShowInstance = ExecutionStep.InstanceStack[DebuggerInstanceIndex];
129       Вызывает OnActiveNodeChanged(ShowInstance.ActivePath, HasContinuousPrevStep() ? TreeInstance->DebuggerSteps[ActiveStepIndex - 1].InstanceStack[DebuggerInstanceIndex].ActivePath : TArray<uint16>())
133       Вызывает UpdateAssetFlags(ShowInstance, RootNode.Get(), ExecutionStep.ExecutionStepId)
```

<a id="sym-1005242"></a>

## FBehaviorTreeDebugger::Tick

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 139 · function

```
void FBehaviorTreeDebugger::Tick(float DeltaTime)
```

AST · строки 139–289

```
141 Если (TreeAsset == NULL)
143   Завершает вызов без значения
146 Если ((!TreeInstance.IsValid() || !RootNode.IsValid()) && !IsPlaySessionPaused())
150   Если (DebuggerInstanceIndex != INDEX_NONE)
152     Вызывает ClearDebuggerState()
155   Завершает вызов без значения
158 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
159   Если (IsPlaySessionPaused())
161     Если (const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
163       Если (RewindDebugger->IsRecording() && TreeInstance.IsValid())
165         Объявляет — const double WorldTime = TreeInstance->GetWorld()->GetTimeSeconds();
166         Объявляет — const double RewindDebuggerWorldTime = WorldTime - RewindDebugger->GetRecordingDuration() + RewindDebugger->GetScrubTime();
167         Если (RewindDebuggerWorldTime != RewindDebuggerTimestamp)
169           Записывает в RewindDebuggerTimestamp значение RewindDebuggerWorldTime
170           Объявляет — const int32 DebugStep = FindDebuggerStepForTimeStamp(RewindDebuggerTimestamp);
171           Если (DebugStep != INDEX_NONE && DebugStep != ActiveStepIndex)
173             Объявляет — const int32 PreviousStep = ActiveStepIndex != INDEX_NONE ? ActiveStepIndex : FMath::Max(DebugStep - 1, 0);
174             Вызывает UpdateCurrentStep(PreviousStep, DebugStep, false)
179     Завершает вызов без значения
182   Объявляет — TArray<uint16> EmptyPath;
184   Объявляет — int32 TestStepIndex = 0;
186   Если (LastValidExecutionStepId != FBehaviorTreeExecutionStep::InvalidExecutionId)
188     Цикл — for (int32 Idx = TreeInstance->DebuggerSteps.Num() - 1; Idx >= 0; Idx--)
190       Объявляет — const FBehaviorTreeExecutionStep& Step = TreeInstance->DebuggerSteps[Idx];
191       Если (Step.ExecutionStepId == LastValidExecutionStepId)
193         Записывает в TestStepIndex значение Idx
194         Выходит из ближайшего цикла или switch — break;
202   Объявляет — bool bDebuggerInstanceUpdateRequired = true;
205   Цикл — for (int32 i = TestStepIndex; i < TreeInstance->DebuggerSteps.Num(); i++)
207     Объявляет — const FBehaviorTreeExecutionStep& Step = TreeInstance->DebuggerSteps[i];
209     Если (Step.ExecutionStepId > DisplayedExecutionStepId)
217       Если (ActiveStepIndex == INDEX_NONE)
219         Объявляет — const bool bAppearsInStep = Step.InstanceStack.ContainsByPredicate([this]( const FBehaviorTreeDebuggerInstance& Instance) { return Instance.TreeAsset == TreeAsset; });
225         Если (!bAppearsInStep)
227           Переходит к следующей итерации — continue;
231       Записывает в ActiveStepIndex значение i
232       Записывает в LastValidExecutionStepId значение Step.ExecutionStepId
234       Вызывает UpdateDebuggerInstance()
235       Вызывает UpdateAvailableActions()
237       Записывает в bDebuggerInstanceUpdateRequired значение false
239       Если (DebuggerInstanceIndex != INDEX_NONE)
241         Вызывает UpdateDebuggerViewOnStepChange()
243         Объявляет — const FBehaviorTreeDebuggerInstance& ShowInstance = TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex];
244         Вызывает OnActiveNodeChanged(ShowInstance.ActivePath, HasContinuousPrevStep() ? TreeInstance->DebuggerSteps[ActiveStepIndex - 1].InstanceStack[DebuggerInstanceIndex].ActivePath : EmptyPath)
251     Если (IsPlaySessionPaused())
253       Выходит из ближайшего цикла или switch — break;
257   Если (bDebuggerInstanceUpdateRequired)
259     Вызывает UpdateDebuggerInstance()
262   Если (DebuggerInstanceIndex != INDEX_NONE)
264     Объявляет — FBehaviorTreeExecutionStep& ExecutionStep = TreeInstance->DebuggerSteps[ActiveStepIndex];
265     Объявляет — const FBehaviorTreeDebuggerInstance& ShowInstance = ExecutionStep.InstanceStack[DebuggerInstanceIndex];
267     Если (UBTNode* InstanceRootNode = ShowInstance.RootNode.Get(); IsValidChecked(InstanceRootNode))
269       Если (DisplayedExecutionStepId != ExecutionStep.ExecutionStepId)
271         Вызывает UpdateAssetFlags(ShowInstance, RootNode.Get(), ExecutionStep.ExecutionStepId)
276       Объявляет — int32 LatestStepIndex = TreeInstance->DebuggerSteps.Num() - 1;
277       Если (ActiveStepIndex == LatestStepIndex)
279         Объявляет — TArray<FString> RuntimeDescriptions;
280         Вызывает TreeInstance->StoreDebuggerRuntimeValues(RuntimeDescriptions, InstanceRootNode, IntCastChecked<uint16>(DebuggerInstanceIndex))
282         Вызывает UpdateAssetRuntimeDescription(RuntimeDescriptions, RootNode.Get())
287   Вызывает UpdateDebuggerViewOnTick()
```

<a id="sym-1005243"></a>

## FBehaviorTreeDebugger::Tick::__anon06d0b8310102

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 221 · function

```
FBehaviorTreeDebugger::Tick::__anon06d0b8310102( const FBehaviorTreeDebuggerInstance& Instance)
```

Лямбда AST · строки 221–223

```
219 Захват лямбды — [this]
222 Возвращает Instance.TreeAsset == TreeAsset
```

<a id="sym-1005244"></a>

## FBehaviorTreeDebugger::IsTickable

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 291 · function

```
bool FBehaviorTreeDebugger::IsTickable() const
```

Возвращает результат IsDebuggerReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает IsDebuggerReady()
```

<a id="sym-1005245"></a>

## FBehaviorTreeDebugger::OnBeginPIE

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 296 · function

```
void FBehaviorTreeDebugger::OnBeginPIE(const bool bIsSimulating)
```

AST · строки 296–318

```
298 Записывает в bIsPIEActive значение true
299 Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
301   Вызывает Owner->RegenerateMenusAndToolbars()
302   Вызывает Owner->DebuggerUpdateGraph()
305 Вызывает ActiveBreakpoints.Reset()
306 Вызывает CollectBreakpointsFromAsset(RootNode.Get())
308 Вызывает FindMatchingTreeInstance()
311 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
312 Вызывает FBehaviorTreeDelegates::OnTreeStarted.RemoveAll(this)
313 Вызывает FBehaviorTreeDelegates::OnDebugSelected.RemoveAll(this)
315 Вызывает USelection::SelectObjectEvent.AddRaw(this, &FBehaviorTreeDebugger::OnObjectSelected)
316 Вызывает FBehaviorTreeDelegates::OnTreeStarted.AddRaw(this, &FBehaviorTreeDebugger::OnTreeStarted)
317 Вызывает FBehaviorTreeDelegates::OnDebugSelected.AddRaw(this, &FBehaviorTreeDebugger::OnAIDebugSelected)
```

<a id="sym-1005246"></a>

## FBehaviorTreeDebugger::OnEndPIE

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 320 · function

```
void FBehaviorTreeDebugger::OnEndPIE(const bool bIsSimulating)
```

AST · строки 320–338

```
322 Записывает в bIsPIEActive значение false
323 Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
325   Вызывает Owner->RegenerateMenusAndToolbars()
328 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
329 Вызывает FBehaviorTreeDelegates::OnTreeStarted.RemoveAll(this)
330 Вызывает FBehaviorTreeDelegates::OnDebugSelected.RemoveAll(this)
332 Вызывает ClearDebuggerState()
333 Вызывает ActiveBreakpoints.Reset()
335 Объявляет — FBehaviorTreeDebuggerInstance EmptyData;
336 Вызывает UpdateAssetFlags(EmptyData, RootNode.Get(), FBehaviorTreeExecutionStep::InvalidExecutionId)
337 Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-1005247"></a>

## FBehaviorTreeDebugger::OnPausePIE

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 340 · function

```
void FBehaviorTreeDebugger::OnPausePIE(const bool bIsSimulating)
```

AST · строки 340–355

```
342 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
344   Объявляет — TSharedPtr<FBehaviorTreeEditor> EditorOwnerPin = EditorOwner.Pin();
345   Если (EditorOwnerPin.IsValid() && TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
347     Объявляет — const FBehaviorTreeExecutionStep& StepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
348     Объявляет — const int32 LastInstanceIndex = StepInfo.InstanceStack.Num() - 1;
349     Если (StepInfo.InstanceStack.IsValidIndex(LastInstanceIndex) && StepInfo.InstanceStack[LastInstanceIndex].TreeAsset != TreeAsset)
351       Вызывает EditorOwnerPin->DebuggerSwitchAsset(StepInfo.InstanceStack[LastInstanceIndex].TreeAsset)
```

<a id="sym-1005248"></a>

## FBehaviorTreeDebugger::OnObjectSelected

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 357 · function

```
void FBehaviorTreeDebugger::OnObjectSelected(UObject * Object)
```

AST · строки 357–370

```
359 Если (Object && Object->IsSelected())
361   Объявляет — UBehaviorTreeComponent* InstanceComp = FindInstanceInActor(Cast<AActor>(Object));
362   Если (InstanceComp)
364     Вызывает ClearDebuggerState()
365     Записывает в TreeInstance значение InstanceComp
367     Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-1005249"></a>

## FBehaviorTreeDebugger::OnAIDebugSelected

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 372 · function

```
void FBehaviorTreeDebugger::OnAIDebugSelected(const APawn * Pawn)
```

AST · строки 372–382

```
374 Объявляет — UBehaviorTreeComponent* TestComp = FindInstanceInActor((APawn*)Pawn);
375 Если (TestComp)
377   Вызывает ClearDebuggerState()
378   Записывает в TreeInstance значение TestComp
380   Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-1005250"></a>

## FBehaviorTreeDebugger::OnTreeStarted

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 384 · function

```
void FBehaviorTreeDebugger::OnTreeStarted(const UBehaviorTreeComponent & OwnerComp,const UBehaviorTree & InTreeAsset)
```

AST · строки 384–398

```
387 Если (!TreeInstance.IsValid() && TreeAsset && TreeAsset == &InTreeAsset)
389   Вызывает ClearDebuggerState()
390   Записывает в TreeInstance значение MakeWeakObjectPtr(const_cast<UBehaviorTreeComponent*>(&OwnerComp))
392   Вызывает UpdateDebuggerViewOnInstanceChange()
396 Объявляет — TWeakObjectPtr<UBehaviorTreeComponent> KnownComp = const_cast<UBehaviorTreeComponent*>(&OwnerComp);
397 Вызывает KnownInstances.AddUnique(KnownComp)
```

<a id="sym-1005251"></a>

## FBehaviorTreeDebugger::ClearDebuggerState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 400 · function

```
void FBehaviorTreeDebugger::ClearDebuggerState(bool bKeepSubtree)
```

AST · строки 400–413

```
402 Записывает в LastValidExecutionStepId значение bKeepSubtree ? LastValidExecutionStepId : FBehaviorTreeExecutionStep::InvalidExecutionId
403 Записывает в DisplayedExecutionStepId значение FBehaviorTreeExecutionStep::InvalidExecutionId
405 Записывает в DebuggerInstanceIndex значение INDEX_NONE
406 Записывает в ActiveStepIndex значение INDEX_NONE
408 Если (TreeAsset && RootNode.IsValid())
410   Объявляет — FBehaviorTreeDebuggerInstance EmptyData;
411   Вызывает UpdateAssetFlags(EmptyData, RootNode.Get(), FBehaviorTreeExecutionStep::InvalidExecutionId)
```

<a id="sym-1005252"></a>

## FBehaviorTreeDebugger::UpdateDebuggerInstance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 415 · function

```
void FBehaviorTreeDebugger::UpdateDebuggerInstance()
```

AST · строки 415–443

```
417 Объявляет — int32 PrevStackIndex = DebuggerInstanceIndex;
418 Записывает в DebuggerInstanceIndex значение INDEX_NONE
420 Если (TreeInstance.IsValid())
422   Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
423     Если (TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
425       Объявляет — const FBehaviorTreeExecutionStep& StepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
426       Цикл — for (int32 i = 0; i < StepInfo.InstanceStack.Num(); i++)
428         Если (StepInfo.InstanceStack[i].TreeAsset == TreeAsset)
430           Записывает в DebuggerInstanceIndex значение i
431           Выходит из ближайшего цикла или switch — break;
436   Вызывает UpdateCurrentSubtree()
439 Если (DebuggerInstanceIndex != PrevStackIndex)
441   Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-1005253"></a>

## FBehaviorTreeDebugger::SetNodeFlags

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 445 · function

```
void FBehaviorTreeDebugger::SetNodeFlags(const struct FBehaviorTreeDebuggerInstance & Data,class UBehaviorTreeGraphNode * Node,class UBTNode * NodeInstance)
```

AST · строки 445–499

```
447 Объявляет — const bool bIsNodeActivePath = Data.ActivePath.Contains(NodeInstance->GetExecutionIndex());
448 Объявляет — const bool bIsNodeActiveAdditional = Data.AdditionalActiveNodes.Contains(NodeInstance->GetExecutionIndex());
449 Объявляет — const bool bIsNodeActive = bIsNodeActivePath || bIsNodeActiveAdditional;
450 Объявляет — const bool bIsShowingCurrentState = IsShowingCurrentState();
452 Записывает в Node->DebuggerUpdateCounter значение DisplayedExecutionStepId
453 Записывает в Node->bDebuggerMarkCurrentlyActive значение bIsNodeActive && bIsShowingCurrentState
454 Записывает в Node->bDebuggerMarkPreviouslyActive значение bIsNodeActive && !bIsShowingCurrentState
456 Объявляет — const bool bIsTaskNode = NodeInstance->IsA(UBTTaskNode::StaticClass());
457 Записывает в Node->bDebuggerMarkFlashActive значение bIsNodeActivePath && bIsTaskNode && IsPlaySessionRunning()
458 Записывает в Node->bDebuggerMarkSearchTrigger значение false
459 Записывает в Node->bDebuggerMarkSearchFailedTrigger значение false
461 Записывает в Node->bDebuggerMarkBreakpointTrigger значение NodeInstance->GetExecutionIndex() == StoppedOnBreakpointExecutionIndex
462 Если (Node->bDebuggerMarkBreakpointTrigger)
464   Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
466     Вызывает Owner->JumpToNode(Node)
470 Объявляет — int32 SearchPathIdx = INDEX_NONE;
471 Объявляет — int32 NumTriggers = 0;
472 Объявляет — bool bTriggerOnly = false;
474 Цикл — for (int32 i = 0; i < Data.PathFromPrevious.Num(); i++)
476   Объявляет — const FBehaviorTreeDebuggerInstance::FNodeFlowData& SearchStep = Data.PathFromPrevious[i];
477   Объявляет — const bool bMatchesNodeIndex = (SearchStep.ExecutionIndex == NodeInstance->GetExecutionIndex());
478   Если (SearchStep.bTrigger || SearchStep.bDiscardedTrigger)
480     Операция — NumTriggers++
481     Если (bMatchesNodeIndex)
483       Записывает в Node->bDebuggerMarkSearchTrigger значение SearchStep.bTrigger
484       Записывает в Node->bDebuggerMarkSearchFailedTrigger значение SearchStep.bDiscardedTrigger
485       Записывает в bTriggerOnly значение true
488   Иначе
488     Если (bMatchesNodeIndex)
490       Записывает в SearchPathIdx значение i
491       Записывает в bTriggerOnly значение false
495 Записывает в Node->bDebuggerMarkSearchSucceeded значение (SearchPathIdx != INDEX_NONE) && Data.PathFromPrevious[SearchPathIdx].bPassed
496 Записывает в Node->bDebuggerMarkSearchFailed значение (SearchPathIdx != INDEX_NONE) && !Data.PathFromPrevious[SearchPathIdx].bPassed
497 Записывает в Node->DebuggerSearchPathIndex значение bTriggerOnly ? 0 : FMath::Max(-1, SearchPathIdx - NumTriggers)
498 Записывает в Node->DebuggerSearchPathSize значение Data.PathFromPrevious.Num() - NumTriggers
```

<a id="sym-1005254"></a>

## FBehaviorTreeDebugger::SetCompositeDecoratorFlags

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 501 · function

```
void FBehaviorTreeDebugger::SetCompositeDecoratorFlags(const struct FBehaviorTreeDebuggerInstance & Data,class UBehaviorTreeGraphNode_CompositeDecorator * Node)
```

AST · строки 501–550

```
503 Объявляет — const bool bIsShowingCurrentState = IsShowingCurrentState();
504 Объявляет — bool bIsNodeActive = false;
505 Цикл — for (int32 i = 0; i < Data.AdditionalActiveNodes.Num(); i++)
507   Если (Node->FirstExecutionIndex <= Data.AdditionalActiveNodes[i] && Node->LastExecutionIndex >= Data.AdditionalActiveNodes[i])
509     Записывает в bIsNodeActive значение true
510     Выходит из ближайшего цикла или switch — break;
514 Записывает в Node->DebuggerUpdateCounter значение DisplayedExecutionStepId
515 Записывает в Node->bDebuggerMarkCurrentlyActive значение bIsNodeActive && bIsShowingCurrentState
516 Записывает в Node->bDebuggerMarkPreviouslyActive значение bIsNodeActive && !bIsShowingCurrentState
518 Записывает в Node->bDebuggerMarkFlashActive значение false
519 Записывает в Node->bDebuggerMarkSearchTrigger значение false
520 Записывает в Node->bDebuggerMarkSearchFailedTrigger значение false
522 Объявляет — int32 SearchPathIdx = INDEX_NONE;
523 Объявляет — int32 NumTriggers = 0;
524 Объявляет — bool bTriggerOnly = false;
525 Цикл — for (int32 i = 0; i < Data.PathFromPrevious.Num(); i++)
527   Объявляет — const FBehaviorTreeDebuggerInstance::FNodeFlowData& SearchStep = Data.PathFromPrevious[i];
528   Объявляет — const bool bMatchesNodeIndex = (Node->FirstExecutionIndex <= SearchStep.ExecutionIndex && Node->LastExecutionIndex >= SearchStep.ExecutionIndex);
529   Если (SearchStep.bTrigger || SearchStep.bDiscardedTrigger)
531     Операция — NumTriggers++
532     Если (bMatchesNodeIndex)
534       Записывает в Node->bDebuggerMarkSearchTrigger значение SearchStep.bTrigger
535       Записывает в Node->bDebuggerMarkSearchFailedTrigger значение SearchStep.bDiscardedTrigger
536       Записывает в bTriggerOnly значение true
539   Иначе
539     Если (bMatchesNodeIndex)
541       Записывает в SearchPathIdx значение i
542       Записывает в bTriggerOnly значение false
546 Записывает в Node->bDebuggerMarkSearchSucceeded значение (SearchPathIdx != INDEX_NONE) && Data.PathFromPrevious[SearchPathIdx].bPassed
547 Записывает в Node->bDebuggerMarkSearchFailed значение (SearchPathIdx != INDEX_NONE) && !Data.PathFromPrevious[SearchPathIdx].bPassed
548 Записывает в Node->DebuggerSearchPathIndex значение bTriggerOnly ? 0 : FMath::Max(-1, SearchPathIdx - NumTriggers)
549 Записывает в Node->DebuggerSearchPathSize значение Data.PathFromPrevious.Num() - NumTriggers
```

<a id="sym-1005255"></a>

## FBehaviorTreeDebugger::UpdateAssetFlags

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 552 · function

```
void FBehaviorTreeDebugger::UpdateAssetFlags(const struct FBehaviorTreeDebuggerInstance & Data,class UBehaviorTreeGraphNode * Node,int32 ExecutionStepId)
```

AST · строки 552–631

```
554 Если (Node == NULL)
556   Завершает вызов без значения
560 Если (Node == RootNode.Get())
562   Объявляет — const bool bIsNodeActive = (Data.ActivePath.Num() == 0) && (ExecutionStepId != FBehaviorTreeExecutionStep::InvalidExecutionId);
563   Объявляет — const bool bIsShowingCurrentState = IsShowingCurrentState();
565   Записывает в Node->bDebuggerMarkCurrentlyActive значение bIsNodeActive && bIsShowingCurrentState
566   Записывает в Node->bDebuggerMarkPreviouslyActive значение bIsNodeActive && !bIsShowingCurrentState
567   Записывает в DisplayedExecutionStepId значение ExecutionStepId
570 Цикл — for (int32 PinIdx = 0; PinIdx < Node->Pins.Num(); PinIdx++)
572   Объявляет — UEdGraphPin* Pin = Node->Pins[PinIdx];
573   Если (Pin->Direction != EGPD_Output)
575     Переходит к следующей итерации — continue;
578   Цикл — for (int32 i = 0; i < Pin->LinkedTo.Num(); i++)
580     Объявляет — UBehaviorTreeGraphNode* LinkedNode = Cast<UBehaviorTreeGraphNode>(Pin->LinkedTo[i]->GetOwningNode());
581     Если (LinkedNode)
583       Объявляет — UBTNode* BTNode = Cast<UBTNode>(LinkedNode->NodeInstance);
584       Если (BTNode)
586         Вызывает SetNodeFlags(Data, LinkedNode, BTNode)
587         Вызывает SetNodeRuntimeDescription(Data.RuntimeDesc, LinkedNode, BTNode)
590       Цикл — for (int32 iAux = 0; iAux < LinkedNode->Decorators.Num(); iAux++)
592         Объявляет — UBehaviorTreeGraphNode_Decorator* DecoratorNode = Cast<UBehaviorTreeGraphNode_Decorator>(LinkedNode->Decorators[iAux]);
593         Объявляет — UBTAuxiliaryNode* AuxNode = DecoratorNode ? Cast<UBTAuxiliaryNode>(DecoratorNode->NodeInstance) : NULL;
594         Если (AuxNode)
596           Вызывает SetNodeFlags(Data, DecoratorNode, AuxNode)
597           Вызывает SetNodeRuntimeDescription(Data.RuntimeDesc, DecoratorNode, AuxNode)
600           Обновляет LinkedNode->bDebuggerMarkSearchTrigger операцией |= с DecoratorNode->bDebuggerMarkSearchTrigger
601           Обновляет LinkedNode->bDebuggerMarkSearchFailedTrigger операцией |= с DecoratorNode->bDebuggerMarkSearchFailedTrigger
604         Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompDecoratorNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(LinkedNode->Decorators[iAux]);
605         Если (CompDecoratorNode)
607           Вызывает SetCompositeDecoratorFlags(Data, CompDecoratorNode)
608           Вызывает SetCompositeDecoratorRuntimeDescription(Data.RuntimeDesc, CompDecoratorNode)
611           Обновляет LinkedNode->bDebuggerMarkSearchTrigger операцией |= с CompDecoratorNode->bDebuggerMarkSearchTrigger
612           Обновляет LinkedNode->bDebuggerMarkSearchFailedTrigger операцией |= с CompDecoratorNode->bDebuggerMarkSearchFailedTrigger
616       Цикл — for (int32 iAux = 0; iAux < LinkedNode->Services.Num(); iAux++)
618         Объявляет — UBehaviorTreeGraphNode_Service* ServiceNode = Cast<UBehaviorTreeGraphNode_Service>(LinkedNode->Services[iAux]);
619         Объявляет — UBTAuxiliaryNode* AuxNode = ServiceNode ? Cast<UBTAuxiliaryNode>(ServiceNode->NodeInstance) : NULL;
620         Если (AuxNode)
622           Вызывает SetNodeFlags(Data, ServiceNode, AuxNode)
623           Вызывает SetNodeRuntimeDescription(Data.RuntimeDesc, ServiceNode, AuxNode)
627       Вызывает UpdateAssetFlags(Data, LinkedNode, ExecutionStepId)
```

<a id="sym-1005256"></a>

## FBehaviorTreeDebugger::UpdateAssetRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 633 · function

```
void FBehaviorTreeDebugger::UpdateAssetRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UBehaviorTreeGraphNode * Node)
```

AST · строки 633–689

```
635 Если (Node == NULL)
637   Завершает вызов без значения
640 Цикл — for (int32 PinIdx = 0; PinIdx < Node->Pins.Num(); PinIdx++)
642   Объявляет — UEdGraphPin* Pin = Node->Pins[PinIdx];
643   Если (Pin->Direction != EGPD_Output)
645     Переходит к следующей итерации — continue;
648   Цикл — for (int32 i = 0; i < Pin->LinkedTo.Num(); i++)
650     Объявляет — UBehaviorTreeGraphNode* LinkedNode = Cast<UBehaviorTreeGraphNode>(Pin->LinkedTo[i]->GetOwningNode());
651     Если (LinkedNode)
653       Объявляет — UBTNode* BTNode = Cast<UBTNode>(LinkedNode->NodeInstance);
654       Если (BTNode)
656         Вызывает SetNodeRuntimeDescription(RuntimeDescriptions, LinkedNode, BTNode)
659       Цикл — for (int32 iAux = 0; iAux < LinkedNode->Decorators.Num(); iAux++)
661         Объявляет — UBehaviorTreeGraphNode_Decorator* DecoratorNode = Cast<UBehaviorTreeGraphNode_Decorator>(LinkedNode->Decorators[iAux]);
662         Объявляет — UBTAuxiliaryNode* AuxNode = DecoratorNode ? Cast<UBTAuxiliaryNode>(DecoratorNode->NodeInstance) : NULL;
663         Если (AuxNode)
665           Вызывает SetNodeRuntimeDescription(RuntimeDescriptions, DecoratorNode, AuxNode)
668         Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompDecoratorNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(LinkedNode->Decorators[iAux]);
669         Если (CompDecoratorNode)
671           Вызывает SetCompositeDecoratorRuntimeDescription(RuntimeDescriptions, CompDecoratorNode)
675       Цикл — for (int32 iAux = 0; iAux < LinkedNode->Services.Num(); iAux++)
677         Объявляет — UBehaviorTreeGraphNode_Service* ServiceNode = Cast<UBehaviorTreeGraphNode_Service>(LinkedNode->Services[iAux]);
678         Объявляет — UBTAuxiliaryNode* AuxNode = ServiceNode ? Cast<UBTAuxiliaryNode>(ServiceNode->NodeInstance) : NULL;
679         Если (AuxNode)
681           Вызывает SetNodeRuntimeDescription(RuntimeDescriptions, ServiceNode, AuxNode)
685       Вызывает UpdateAssetRuntimeDescription(RuntimeDescriptions, LinkedNode)
```

<a id="sym-1005257"></a>

## FBehaviorTreeDebugger::SetNodeRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 691 · function

```
void FBehaviorTreeDebugger::SetNodeRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UBehaviorTreeGraphNode * Node,class UBTNode * NodeInstance)
```

AST · строки 691–695

```
693 Записывает в Node->DebuggerRuntimeDescription значение RuntimeDescriptions.IsValidIndex(NodeInstance->GetExecutionIndex()) ? RuntimeDescriptions[NodeInstance->GetExecutionIndex()] : FString()
```

<a id="sym-1005258"></a>

## FBehaviorTreeDebugger::SetCompositeDecoratorRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 697 · function

```
void FBehaviorTreeDebugger::SetCompositeDecoratorRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UBehaviorTreeGraphNode_CompositeDecorator * Node)
```

AST · строки 697–712

```
699 Вызывает Node->DebuggerRuntimeDescription.Empty()
700 Цикл — for (int32 i = Node->FirstExecutionIndex; i <= Node->LastExecutionIndex; i++)
702   Если (RuntimeDescriptions.IsValidIndex(i) && RuntimeDescriptions[i].Len())
704     Если (Node->DebuggerRuntimeDescription.Len())
706       Вызывает Node->DebuggerRuntimeDescription.AppendChar(TEXT('\n'))
709     Обновляет Node->DebuggerRuntimeDescription операцией += с FString::Printf(TEXT("[%d] %s"), i, *RuntimeDescriptions[i].Replace(TEXT("\n"), TEXT(", ")))
```

<a id="sym-1005259"></a>

## FBehaviorTreeDebugger::CollectBreakpointsFromAsset

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 714 · function

```
void FBehaviorTreeDebugger::CollectBreakpointsFromAsset(class UBehaviorTreeGraphNode * Node)
```

AST · строки 714–744

```
716 Если (Node == NULL)
718   Завершает вызов без значения
721 Цикл — for (int32 PinIdx = 0; PinIdx < Node->Pins.Num(); PinIdx++)
723   Объявляет — UEdGraphPin* Pin = Node->Pins[PinIdx];
724   Если (Pin->Direction != EGPD_Output)
726     Переходит к следующей итерации — continue;
729   Цикл — for (int32 i = 0; i < Pin->LinkedTo.Num(); i++)
731     Объявляет — UBehaviorTreeGraphNode* LinkedNode = Cast<UBehaviorTreeGraphNode>(Pin->LinkedTo[i]->GetOwningNode());
732     Если (LinkedNode)
734       Объявляет — UBTNode* BTNode = Cast<UBTNode>(LinkedNode->NodeInstance);
735       Если (BTNode && LinkedNode->bHasBreakpoint && LinkedNode->bIsBreakpointEnabled)
737         Вызывает ActiveBreakpoints.Add(BTNode->GetExecutionIndex())
740       Вызывает CollectBreakpointsFromAsset(LinkedNode)
```

<a id="sym-1005260"></a>

## FBehaviorTreeDebugger::FindMatchingDebuggerStack

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 746 · function

```
int32 FBehaviorTreeDebugger::FindMatchingDebuggerStack(UBehaviorTreeComponent & TestInstance) const
```

AST · строки 746–763

```
748 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
749   Если (TestInstance.DebuggerSteps.Num())
751     Объявляет — const FBehaviorTreeExecutionStep& StepInfo = TestInstance.DebuggerSteps.Last();
752     Цикл — for (int32 i = 0; i < StepInfo.InstanceStack.Num(); i++)
754       Если (StepInfo.InstanceStack[i].TreeAsset == TreeAsset)
756         Возвращает i
762 Возвращает INDEX_NONE
```

<a id="sym-1005261"></a>

## FBehaviorTreeDebugger::FindDebuggerStepForTimeStamp

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 765 · function

```
int32 FBehaviorTreeDebugger::FindDebuggerStepForTimeStamp(double Timestamp) const
```

AST · строки 765–780

```
767 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
768   Если (TreeInstance.IsValid())
770     Цикл — for(int32 Idx = TreeInstance->DebuggerSteps.Num() - 1; Idx > 0; --Idx)
772       Если (TreeInstance->DebuggerSteps[Idx].TimeStamp < Timestamp)
774         Возвращает Idx
779 Возвращает INDEX_NONE
```

<a id="sym-1005262"></a>

## FBehaviorTreeDebugger::FindInstanceInActor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 782 · function

```
UBehaviorTreeComponent * FBehaviorTreeDebugger::FindInstanceInActor(AActor * TestActor)
```

AST · строки 782–800

```
784 Объявляет — UBehaviorTreeComponent* FoundInstance = NULL;
785 Если (TestActor)
787   Объявляет — APawn* TestPawn = Cast<APawn>(TestActor);
788   Если (TestPawn && TestPawn->GetController())
790     Записывает в FoundInstance значение TestPawn->GetController()->FindComponentByClass<UBehaviorTreeComponent>()
793   Если (FoundInstance == NULL)
795     Записывает в FoundInstance значение TestActor->FindComponentByClass<UBehaviorTreeComponent>()
799 Возвращает FoundInstance
```

<a id="sym-1005263"></a>

## FBehaviorTreeDebugger::FindLockedDebugActor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 802 · function

```
void FBehaviorTreeDebugger::FindLockedDebugActor(UWorld * World)
```

AST · строки 802–829

```
804 Объявляет — APlayerController* LocalPC = GEngine->GetFirstLocalPlayerController(World);
805 Если (LocalPC && LocalPC->GetHUD() && LocalPC->GetPawnOrSpectator())
807   Объявляет — APawn* SelectedPawn = NULL;
808   Ветка препроцессора — #if WITH_ENGINE
809     Объявляет — const UEditorEngine* EEngine = Cast<UEditorEngine>(GEngine);
810     Цикл — for (FSelectionIterator It = EEngine->GetSelectedActorIterator(); It; ++It)
812       Записывает в SelectedPawn значение Cast<APawn>(*It)
813       Если (SelectedPawn)
815         Выходит из ближайшего цикла или switch — break;
820   Объявляет — UBehaviorTreeComponent* TestInstance = FindInstanceInActor((APawn*)SelectedPawn);
821   Если (TestInstance)
823     Записывает в TreeInstance значение TestInstance
824     Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
825       Записывает в ActiveStepIndex значение TestInstance->DebuggerSteps.Num() - 1
```

<a id="sym-1005264"></a>

## FBehaviorTreeDebugger::FindMatchingTreeInstance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 831 · function

```
void FBehaviorTreeDebugger::FindMatchingTreeInstance()
```

AST · строки 831–892

```
833 Вызывает KnownInstances.Reset()
836 Объявляет — UWorld* PlayWorld = nullptr;
837 Перебор — for (const FWorldContext& PieContext : GEditor->GetWorldContexts())
839   Если (PieContext.WorldType == EWorldType::PIE && PieContext.World() != nullptr)
841     Если (PieContext.RunAsDedicated)
843       Записывает в PlayWorld значение PieContext.World()
844       Выходит из ближайшего цикла или switch — break;
846     Иначе
846       Если (!PlayWorld)
848         Записывает в PlayWorld значение PieContext.World()
854 Если (PlayWorld == NULL)
856   Завершает вызов без значения
859 Объявляет — UBehaviorTreeManager* BTManager = UBehaviorTreeManager::GetCurrent(PlayWorld);
860 Если (!BTManager)
862   Завершает вызов без значения
865 Объявляет — UBehaviorTreeComponent* MatchingComp = NULL;
866 Перебор — for (UBehaviorTreeComponent* ActiveBTComp : BTManager->GetActiveComponents())
868   Объявляет — AActor* TestActor = ActiveBTComp ? ActiveBTComp->GetOwner() : nullptr;
869   Если (ActiveBTComp && TestActor)
871     Вызывает KnownInstances.Add(ActiveBTComp)
873     Объявляет — const int32 MatchingIdx = FindMatchingDebuggerStack(*ActiveBTComp);
874     Если (MatchingIdx != INDEX_NONE)
876       Записывает в MatchingComp значение ActiveBTComp
878       Если (TestActor->IsSelected())
880         Записывает в TreeInstance значение ActiveBTComp
881         Завершает вызов без значения
887 Если (MatchingComp != TreeInstance)
889   Записывает в TreeInstance значение MatchingComp
890   Вызывает UpdateDebuggerViewOnInstanceChange()
```

<a id="sym-1005265"></a>

## FBehaviorTreeDebugger::IsDebuggerReady

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 894 · function

```
bool FBehaviorTreeDebugger::IsDebuggerReady() const
```

AST · строки 894–897

```
896 Возвращает bIsPIEActive
```

<a id="sym-1005266"></a>

## FBehaviorTreeDebugger::IsDebuggerRunning

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 899 · function

```
bool FBehaviorTreeDebugger::IsDebuggerRunning() const
```

AST · строки 899–902

```
901 Возвращает TreeInstance.IsValid() && (ActiveStepIndex != INDEX_NONE)
```

<a id="sym-1005267"></a>

## FBehaviorTreeDebugger::IsShowingCurrentState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 904 · function

```
bool FBehaviorTreeDebugger::IsShowingCurrentState() const
```

AST · строки 904–914

```
906 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
907   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.Num())
909     Возвращает (TreeInstance->DebuggerSteps.Num() - 1) == ActiveStepIndex
913 Возвращает false
```

<a id="sym-1005268"></a>

## FBehaviorTreeDebugger::GetShownStateIndex

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 916 · function

```
int32 FBehaviorTreeDebugger::GetShownStateIndex() const
```

AST · строки 916–926

```
918 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
919   Если (TreeInstance.IsValid())
921     Возвращает (TreeInstance->DebuggerSteps.Num() - 1) - ActiveStepIndex
925 Возвращает 0
```

<a id="sym-1005269"></a>

## FBehaviorTreeDebugger::IsBehaviorExecutionPaused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 928 · function

```
bool FBehaviorTreeDebugger::IsBehaviorExecutionPaused() const
```

AST · строки 928–937

```
930 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
931   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
933     Возвращает TreeInstance->DebuggerSteps[ActiveStepIndex].bIsExecutionPaused
936 Возвращает false
```

<a id="sym-1005270"></a>

## FBehaviorTreeDebugger::StepForwardInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 939 · function

```
void FBehaviorTreeDebugger::StepForwardInto()
```

AST · строки 939–944

```
941 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
942   Вызывает UpdateCurrentStep(ActiveStepIndex, StepForwardIntoIdx)
```

<a id="sym-1005271"></a>

## ForEachGameWorld

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 946 · function

```
void ForEachGameWorld(const TFunction<void (UWorld *)> & Func)
```

AST · строки 946–956

```
948 Перебор — for (const FWorldContext& PieContext : GUnrealEd->GetWorldContexts())
950   Объявляет — UWorld* PlayWorld = PieContext.World();
951   Если (PlayWorld && PlayWorld->IsGameWorld())
953     Вызывает Func(PlayWorld)
```

<a id="sym-1005272"></a>

## AreAllGameWorldPaused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 958 · function

```
bool AreAllGameWorldPaused()
```

AST · строки 958–966

```
960 Объявляет — bool bPaused = true;
961 Вызывает ForEachGameWorld([&](UWorld* World) { bPaused = bPaused && World->bDebugPauseExecution; })
965 Возвращает bPaused
```

<a id="sym-1005273"></a>

## AreAllGameWorldPaused::__anon06d0b8310202

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 962 · function

```
AreAllGameWorldPaused::__anon06d0b8310202(UWorld* World)
```

Лямбда AST · строки 962–964

```
961 Захват лямбды — [&]
963 Записывает в bPaused значение bPaused && World->bDebugPauseExecution
```

<a id="sym-1005274"></a>

## FBehaviorTreeDebugger::CanStepForwardInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 968 · function

```
bool FBehaviorTreeDebugger::CanStepForwardInto() const
```

AST · строки 968–971

```
970 Возвращает AreAllGameWorldPaused() && (StepForwardIntoIdx != INDEX_NONE)
```

<a id="sym-1005275"></a>

## FBehaviorTreeDebugger::StepForwardOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 973 · function

```
void FBehaviorTreeDebugger::StepForwardOver()
```

AST · строки 973–978

```
975 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
976   Вызывает UpdateCurrentStep(ActiveStepIndex, StepForwardOverIdx)
```

<a id="sym-1005276"></a>

## FBehaviorTreeDebugger::CanStepForwardOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 980 · function

```
bool FBehaviorTreeDebugger::CanStepForwardOver() const
```

AST · строки 980–983

```
982 Возвращает AreAllGameWorldPaused() && (StepForwardOverIdx != INDEX_NONE)
```

<a id="sym-1005277"></a>

## FBehaviorTreeDebugger::StepOut

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 985 · function

```
void FBehaviorTreeDebugger::StepOut()
```

AST · строки 985–990

```
987 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
988   Вызывает UpdateCurrentStep(ActiveStepIndex, StepOutIdx)
```

<a id="sym-1005278"></a>

## FBehaviorTreeDebugger::OpenParentTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 992 · function

```
void FBehaviorTreeDebugger::OpenParentTree()
```

AST · строки 992–1006

```
994 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
995   Если (ActiveStepIndex != INDEX_NONE)
997     Если (TreeInstance.IsValid())
999       Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
1001         Вызывает Owner->DebuggerSwitchAsset(TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex - 1].TreeAsset)
```

<a id="sym-1005279"></a>

## FBehaviorTreeDebugger::OpenSubtree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1008 · function

```
void FBehaviorTreeDebugger::OpenSubtree()
```

AST · строки 1008–1022

```
1010 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1011   Если (ActiveStepIndex != INDEX_NONE)
1013     Если (TreeInstance.IsValid())
1015       Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
1017         Вызывает Owner->DebuggerSwitchAsset(TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex + 1].TreeAsset)
```

<a id="sym-1005280"></a>

## FBehaviorTreeDebugger::CanStepOut

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1024 · function

```
bool FBehaviorTreeDebugger::CanStepOut() const
```

AST · строки 1024–1027

```
1026 Возвращает AreAllGameWorldPaused() && (StepOutIdx != INDEX_NONE)
```

<a id="sym-1005281"></a>

## FBehaviorTreeDebugger::CanOpenParentTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1029 · function

```
bool FBehaviorTreeDebugger::CanOpenParentTree() const
```

AST · строки 1029–1041

```
1031 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1032   Если (ActiveStepIndex != INDEX_NONE)
1034     Если (TreeInstance.IsValid())
1036       Возвращает TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack.IsValidIndex(DebuggerInstanceIndex - 1)
1040 Возвращает false
```

<a id="sym-1005282"></a>

## FBehaviorTreeDebugger::CanOpenSubtree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1043 · function

```
bool FBehaviorTreeDebugger::CanOpenSubtree() const
```

AST · строки 1043–1055

```
1045 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1046   Если (ActiveStepIndex != INDEX_NONE)
1048     Если (TreeInstance.IsValid())
1050       Возвращает TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack.IsValidIndex(DebuggerInstanceIndex + 1)
1054 Возвращает false
```

<a id="sym-1005283"></a>

## FBehaviorTreeDebugger::StepBackInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1057 · function

```
void FBehaviorTreeDebugger::StepBackInto()
```

AST · строки 1057–1062

```
1059 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1060   Вызывает UpdateCurrentStep(ActiveStepIndex, StepBackIntoIdx)
```

<a id="sym-1005284"></a>

## FBehaviorTreeDebugger::CanStepBackInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1064 · function

```
bool FBehaviorTreeDebugger::CanStepBackInto() const
```

AST · строки 1064–1067

```
1066 Возвращает AreAllGameWorldPaused() && (StepBackIntoIdx != INDEX_NONE)
```

<a id="sym-1005285"></a>

## FBehaviorTreeDebugger::StepBackOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1069 · function

```
void FBehaviorTreeDebugger::StepBackOver()
```

AST · строки 1069–1074

```
1071 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1072   Вызывает UpdateCurrentStep(ActiveStepIndex, StepBackOverIdx)
```

<a id="sym-1005286"></a>

## FBehaviorTreeDebugger::CanStepBackOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1076 · function

```
bool FBehaviorTreeDebugger::CanStepBackOver() const
```

AST · строки 1076–1079

```
1078 Возвращает AreAllGameWorldPaused() && (StepBackOverIdx != INDEX_NONE)
```

<a id="sym-1005287"></a>

## FBehaviorTreeDebugger::UpdateCurrentStep

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1081 · function

```
void FBehaviorTreeDebugger::UpdateCurrentStep(int32 PrevStepIdx,int32 NewStepIdx,bool bSwitchAsset)
```

AST · строки 1081–1127

```
1083 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1084   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(NewStepIdx))
1086     Объявляет — const int32 CurInstaceIdx = FindActiveInstanceIdx(PrevStepIdx);
1087     Объявляет — const int32 NewInstanceIdx = FindActiveInstanceIdx(NewStepIdx);
1089     Объявляет — const FBehaviorTreeExecutionStep& CurStepInfo = TreeInstance->DebuggerSteps[PrevStepIdx];
1090     Объявляет — const FBehaviorTreeExecutionStep& NewStepInfo = TreeInstance->DebuggerSteps[NewStepIdx];
1092     Записывает в ActiveStepIndex значение NewStepIdx
1094     Если (NewInstanceIdx != INDEX_NONE && NewStepInfo.InstanceStack[NewInstanceIdx].TreeAsset != TreeAsset)
1096       Если (CurInstaceIdx != NewInstanceIdx || CurStepInfo.InstanceStack[CurInstaceIdx].TreeAsset != NewStepInfo.InstanceStack[NewInstanceIdx].TreeAsset)
1099         Если (bSwitchAsset)
1101           Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
1103             Вызывает Owner->DebuggerSwitchAsset(NewStepInfo.InstanceStack[NewInstanceIdx].TreeAsset)
1106         Вызывает UpdateCurrentSubtree()
1110     Если (NewStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex))
1112       Объявляет — const FBehaviorTreeDebuggerInstance& ShowInstance = NewStepInfo.InstanceStack[DebuggerInstanceIndex];
1113       Вызывает UpdateAssetFlags(ShowInstance, RootNode.Get(), NewStepInfo.ExecutionStepId)
1115     Иначе
1117       Записывает в ActiveStepIndex значение INDEX_NONE
1119       Объявляет — FBehaviorTreeDebuggerInstance EmptyData;
1120       Вызывает UpdateAssetFlags(EmptyData, RootNode.Get(), FBehaviorTreeExecutionStep::InvalidExecutionId)
1123     Вызывает UpdateDebuggerViewOnStepChange()
1124     Вызывает UpdateAvailableActions()
```

<a id="sym-1005288"></a>

## FBehaviorTreeDebugger::HasContinuousNextStep

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1129 · function

```
bool FBehaviorTreeDebugger::HasContinuousNextStep() const
```

AST · строки 1129–1146

```
1131 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1132   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex + 1))
1134     Объявляет — const FBehaviorTreeExecutionStep& NextStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex + 1];
1135     Объявляет — const FBehaviorTreeExecutionStep& CurStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
1137     Если (CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && CurStepInfo.InstanceStack.Num() == NextStepInfo.InstanceStack.Num() && CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset == NextStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1141       Возвращает true
1145 Возвращает false
```

<a id="sym-1005289"></a>

## FBehaviorTreeDebugger::HasContinuousPrevStep

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1148 · function

```
bool FBehaviorTreeDebugger::HasContinuousPrevStep() const
```

AST · строки 1148–1165

```
1150 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1151   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex - 1))
1153     Объявляет — const FBehaviorTreeExecutionStep& PrevStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex - 1];
1154     Объявляет — const FBehaviorTreeExecutionStep& CurStepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
1156     Если (CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && CurStepInfo.InstanceStack.Num() == PrevStepInfo.InstanceStack.Num() && CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset == PrevStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1160       Возвращает true
1164 Возвращает false
```

<a id="sym-1005290"></a>

## FBehaviorTreeDebugger::OnActiveNodeChanged

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1167 · function

```
void FBehaviorTreeDebugger::OnActiveNodeChanged(const TArray<uint16> & ActivePath,const TArray<uint16> & PrevStepPath)
```

AST · строки 1167–1204

```
1169 Записывает в StoppedOnBreakpointExecutionIndex значение INDEX_NONE
1170 Если (ActiveBreakpoints.Num() == 0)
1172   Завершает вызов без значения
1175 Объявляет — bool bShouldPause = false;
1181 Цикл — for (int32 i = 0; i < ActivePath.Num(); i++)
1183   Объявляет — const uint16 TestExecutionIndex = ActivePath[i];
1184   Если (!PrevStepPath.Contains(TestExecutionIndex))
1186     Если (ActiveBreakpoints.Contains(TestExecutionIndex))
1188       Записывает в bShouldPause значение true
1189       Записывает в StoppedOnBreakpointExecutionIndex значение TestExecutionIndex
1190       Выходит из ближайшего цикла или switch — break;
1195 Если (bShouldPause)
1197   Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
1199     Вызывает Owner->FocusWindow(TreeAsset)
1202   Вызывает PausePlaySession()
```

<a id="sym-1005291"></a>

## FBehaviorTreeDebugger::StopPlaySession

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1206 · function

```
void FBehaviorTreeDebugger::StopPlaySession()
```

AST · строки 1206–1219

```
1208 Если (GUnrealEd->PlayWorld)
1210   Вызывает GEditor->RequestEndPlayMap()
1214   Если (FSlateApplication::Get().InKismetDebuggingMode())
1216     Вызывает FSlateApplication::Get().LeaveDebuggingMode()
```

<a id="sym-1005292"></a>

## FBehaviorTreeDebugger::PausePlaySession

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1221 · function

```
void FBehaviorTreeDebugger::PausePlaySession()
```

AST · строки 1221–1227

```
1223 Если (GUnrealEd->SetPIEWorldsPaused(true))
1225   Вызывает GUnrealEd->PlaySessionPaused()
```

<a id="sym-1005293"></a>

## FBehaviorTreeDebugger::ResumePlaySession

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1229 · function

```
void FBehaviorTreeDebugger::ResumePlaySession()
```

AST · строки 1229–1242

```
1231 Если (GUnrealEd->SetPIEWorldsPaused(false))
1235   Если (FSlateApplication::Get().InKismetDebuggingMode())
1237     Вызывает FSlateApplication::Get().LeaveDebuggingMode()
1240   Вызывает GUnrealEd->PlaySessionResumed()
```

<a id="sym-1005294"></a>

## FBehaviorTreeDebugger::IsPlaySessionPaused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1244 · function

```
bool FBehaviorTreeDebugger::IsPlaySessionPaused()
```

Возвращает результат AreAllGameWorldPaused без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1244–1247

```
1246 Возвращает AreAllGameWorldPaused()
```

<a id="sym-1005295"></a>

## FBehaviorTreeDebugger::IsPlaySessionRunning

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1249 · function

```
bool FBehaviorTreeDebugger::IsPlaySessionRunning()
```

AST · строки 1249–1252

```
1251 Возвращает !AreAllGameWorldPaused()
```

<a id="sym-1005296"></a>

## FBehaviorTreeDebugger::IsPIESimulating

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1254 · function

```
bool FBehaviorTreeDebugger::IsPIESimulating()
```

AST · строки 1254–1257

```
1256 Возвращает GEditor->bIsSimulatingInEditor || GEditor->PlayWorld
```

<a id="sym-1005297"></a>

## FBehaviorTreeDebugger::IsPIENotSimulating

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1259 · function

```
bool FBehaviorTreeDebugger::IsPIENotSimulating()
```

AST · строки 1259–1262

```
1261 Возвращает !GEditor->bIsSimulatingInEditor && (GEditor->PlayWorld == NULL)
```

<a id="sym-1005298"></a>

## FBehaviorTreeDebugger::OnBreakpointAdded

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1264 · function

```
void FBehaviorTreeDebugger::OnBreakpointAdded(class UBehaviorTreeGraphNode * Node)
```

AST · строки 1264–1274

```
1266 Если (IsDebuggerReady())
1268   Объявляет — UBTNode* BTNode = Cast<UBTNode>(Node->NodeInstance);
1269   Если (BTNode)
1271     Вызывает ActiveBreakpoints.AddUnique(BTNode->GetExecutionIndex())
```

<a id="sym-1005299"></a>

## FBehaviorTreeDebugger::OnBreakpointRemoved

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1276 · function

```
void FBehaviorTreeDebugger::OnBreakpointRemoved(class UBehaviorTreeGraphNode * Node)
```

AST · строки 1276–1286

```
1278 Если (IsDebuggerReady())
1280   Объявляет — UBTNode* BTNode = Cast<UBTNode>(Node->NodeInstance);
1281   Если (BTNode)
1283     Вызывает ActiveBreakpoints.RemoveSingleSwap(BTNode->GetExecutionIndex())
```

<a id="sym-1005300"></a>

## FBehaviorTreeDebugger::UpdateDebuggerViewOnInstanceChange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1288 · function

```
void FBehaviorTreeDebugger::UpdateDebuggerViewOnInstanceChange()
```

AST · строки 1288–1319

```
1290 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1291   Объявляет — UBlackboardData* BBAsset = nullptr;
1292   Если (TSharedPtr<FBehaviorTreeEditor> Owner = EditorOwner.Pin())
1294     Записывает в BBAsset значение Owner->GetBlackboardData()
1297   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex) && TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack.IsValidIndex(DebuggerInstanceIndex))
1301     Объявляет — const FBehaviorTreeDebuggerInstance& ShowInstance = TreeInstance->DebuggerSteps[ActiveStepIndex].InstanceStack[DebuggerInstanceIndex];
1302     Если (ShowInstance.TreeAsset)
1304       Записывает в BBAsset значение ShowInstance.TreeAsset->BlackboardAsset
1308   Вызывает OnDebuggedBlackboardChangedEvent.Broadcast(BBAsset)
1310   Если (DebuggerInstanceIndex != INDEX_NONE)
1312     Вызывает Refresh()
1314   Иначе
1316     Вызывает ClearDebuggerState(/*bKeepSubtreeData=*/true)
```

<a id="sym-1005301"></a>

## FBehaviorTreeDebugger::UpdateDebuggerViewOnStepChange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1321 · function

```
void FBehaviorTreeDebugger::UpdateDebuggerViewOnStepChange()
```

AST · строки 1321–1334

```
1323 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1324   Если (IsDebuggerRunning() && TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1328     Объявляет — const FBehaviorTreeExecutionStep& ShowStep = TreeInstance->DebuggerSteps[ActiveStepIndex];
1330     Записывает в SavedTimestamp значение ShowStep.TimeStamp
1331     Записывает в SavedValues значение ShowStep.BlackboardValues
```

<a id="sym-1005302"></a>

## FBehaviorTreeDebugger::UpdateDebuggerViewOnTick

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1336 · function

```
void FBehaviorTreeDebugger::UpdateDebuggerViewOnTick()
```

AST · строки 1336–1347

```
1338 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1339   Если (IsDebuggerRunning() && TreeInstance.IsValid())
1341     Объявляет — const double GameTime = GEditor && GEditor->PlayWorld ? GEditor->PlayWorld->GetTimeSeconds() : 0.;
1342     Записывает в CurrentTimestamp значение GameTime
1344     Вызывает TreeInstance->StoreDebuggerBlackboard(CurrentValues)
```

<a id="sym-1005303"></a>

## FBehaviorTreeDebugger::GetDebugContextForNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1349 · function

```
TOptional<FBehaviorTreeNodeDebugContext> FBehaviorTreeDebugger::GetDebugContextForNode(const UBTNode * Node) const
```

AST · строки 1349–1368

```
1351 Если (UBehaviorTreeComponent* TreeComp = TreeInstance.Get())
1353   Если (TreeComp->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1355     Объявляет — const FBehaviorTreeExecutionStep& ActiveStep = TreeComp->DebuggerSteps[ActiveStepIndex];
1356     Если (ActiveStep.InstanceStack.IsValidIndex(DebuggerInstanceIndex))
1358       Объявляет — const FBehaviorTreeDebuggerInstance& DebugInstance = ActiveStep.InstanceStack[DebuggerInstanceIndex];
1359       Если (DebugInstance.RuntimeDesc.IsValidIndex(Node->GetExecutionIndex()))
1361         Возвращает FBehaviorTreeNodeDebugContext{ *TreeComp, DebugInstance.RuntimeDesc[Node->GetExecutionIndex()]}
1365   Возвращает FBehaviorTreeNodeDebugContext{ *TreeComp, FString() }
1367 Возвращает {}
```

<a id="sym-1005304"></a>

## FBehaviorTreeDebugger::FindValueForKey

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1370 · function

```
FText FBehaviorTreeDebugger::FindValueForKey(const FName & InKeyName,bool bUseCurrentState) const
```

AST · строки 1370–1398

```
1372 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1373   Если (IsDebuggerRunning() && TreeInstance.IsValid())
1376     Объявляет — const TMap<FName, FString>* MapToQuery = nullptr;
1377     Если (bUseCurrentState)
1379       Записывает в MapToQuery значение &CurrentValues
1381     Иначе
1381       Если (TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1383         Записывает в MapToQuery значение &TreeInstance->DebuggerSteps[ActiveStepIndex].BlackboardValues
1386     Если (MapToQuery != nullptr)
1388       Объявляет — const FString* FindValue = MapToQuery->Find(InKeyName);
1389       Если (FindValue != nullptr)
1391         Возвращает FText::FromString(*FindValue)
1396   Возвращает FText()
```

<a id="sym-1005305"></a>

## FBehaviorTreeDebugger::GetTimeStamp

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1400 · function

```
double FBehaviorTreeDebugger::GetTimeStamp(bool bUseCurrentState) const
```

Выбирает возвращаемое выражение по условию bUseCurrentState. При истинном условии вычисляется CurrentTimestamp, при ложном — SavedTimestamp.

AST · строки 1400–1403

```
1402 Возвращает bUseCurrentState ? CurrentTimestamp : SavedTimestamp
```

<a id="sym-1005306"></a>

## FBehaviorTreeDebugger::GetDebuggedInstanceDesc

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1405 · function

```
FString FBehaviorTreeDebugger::GetDebuggedInstanceDesc() const
```

AST · строки 1405–1409

```
1407 Объявляет — UBehaviorTreeComponent* BTComponent = TreeInstance.Get();
1408 Возвращает BTComponent ? DescribeInstance(*BTComponent) : NSLOCTEXT("BlueprintEditor", "DebugActorNothingSelected", "No debug object selected").ToString()
```

<a id="sym-1005307"></a>

## FBehaviorTreeDebugger::DescribeInstance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1411 · function

```
FString FBehaviorTreeDebugger::DescribeInstance(UBehaviorTreeComponent & InstanceToDescribe) const
```

AST · строки 1411–1423

```
1413 Объявляет — FString ActorDesc;
1414 Если (InstanceToDescribe.GetOwner())
1416   Объявляет — AController* TestController = Cast<AController>(InstanceToDescribe.GetOwner());
1417   Записывает в ActorDesc значение TestController ? TestController->GetName() : InstanceToDescribe.GetOwner()->GetActorLabel()
1422 Возвращает ActorDesc
```

<a id="sym-1005308"></a>

## FBehaviorTreeDebugger::OnInstanceSelectedInDropdown

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1425 · function

```
void FBehaviorTreeDebugger::OnInstanceSelectedInDropdown(UBehaviorTreeComponent * SelectedInstance)
```

AST · строки 1425–1453

```
1427 Если (SelectedInstance)
1429   Вызывает ClearDebuggerState()
1431   Объявляет — AController* OldController = TreeInstance.IsValid() ? Cast<AController>(TreeInstance->GetOwner()) : NULL;
1432   Объявляет — APawn* OldPawn = OldController != NULL ? OldController->GetPawn().Get() : NULL;
1433   Объявляет — USelection* SelectedActors = GEditor ? GEditor->GetSelectedActors() : NULL;
1434   Если (SelectedActors)
1436     Вызывает SelectedActors->DeselectAll()
1439   Записывает в TreeInstance значение SelectedInstance
1441   Если (SelectedActors && SelectedInstance && SelectedInstance->GetOwner())
1443     Объявляет — AController* TestController = Cast<AController>(SelectedInstance->GetOwner());
1444     Объявляет — APawn* Pawn = TestController != NULL ? TestController->GetPawn().Get() : NULL;
1445     Если (Pawn)
1447       Вызывает SelectedActors->Select(Pawn)
1451   Вызывает Refresh()
```

<a id="sym-1005309"></a>

## FBehaviorTreeDebugger::GetMatchingInstances

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1455 · function

```
void FBehaviorTreeDebugger::GetMatchingInstances(TArray<UBehaviorTreeComponent * > & MatchingInstances)
```

AST · строки 1455–1472

```
1457 Цикл — for (int32 i = KnownInstances.Num() - 1; i >= 0; i--)
1459   Объявляет — UBehaviorTreeComponent* TestInstance = KnownInstances[i].Get();
1460   Если (TestInstance == NULL)
1462     Вызывает KnownInstances.RemoveAt(i)
1463     Переходит к следующей итерации — continue;
1466   Объявляет — const int32 StackIdx = FindMatchingDebuggerStack(*TestInstance);
1467   Если (StackIdx != INDEX_NONE)
1469     Вызывает MatchingInstances.Add(TestInstance)
```

<a id="sym-1005310"></a>

## FBehaviorTreeDebugger::InitializeFromParent

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1474 · function

```
void FBehaviorTreeDebugger::InitializeFromParent(class FBehaviorTreeDebugger * ParentDebugger)
```

AST · строки 1474–1496

```
1476 Вызывает ClearDebuggerState()
1478 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1479   Записывает в TreeInstance значение ParentDebugger->TreeInstance
1480   Записывает в ActiveStepIndex значение ParentDebugger->ActiveStepIndex
1482   Вызывает UpdateDebuggerInstance()
1483   Вызывает UpdateAvailableActions()
1485   Если (TreeInstance.IsValid() && TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1488     Объявляет — FBehaviorTreeExecutionStep& ExecutionStep = TreeInstance->DebuggerSteps[ActiveStepIndex];
1489     Если (ExecutionStep.InstanceStack.IsValidIndex(DebuggerInstanceIndex))
1491       Объявляет — const FBehaviorTreeDebuggerInstance& ShowInstance = ExecutionStep.InstanceStack[DebuggerInstanceIndex];
1492       Вызывает UpdateAssetFlags(ShowInstance, RootNode.Get(), ExecutionStep.ExecutionStepId)
```

<a id="sym-1005311"></a>

## FBehaviorTreeDebugger::FindActiveInstanceIdx

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1498 · function

```
int32 FBehaviorTreeDebugger::FindActiveInstanceIdx(int32 StepIdx) const
```

AST · строки 1498–1512

```
1500 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1501   Объявляет — const FBehaviorTreeExecutionStep& StepInfo = TreeInstance->DebuggerSteps[StepIdx];
1502   Цикл — for (int32 i = StepInfo.InstanceStack.Num() - 1; i >= 0; i--)
1504     Если (StepInfo.InstanceStack[i].IsValid())
1506       Возвращает i
1511 Возвращает INDEX_NONE
```

<a id="sym-1005312"></a>

## FBehaviorTreeDebugger::UpdateCurrentSubtree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1514 · function

```
void FBehaviorTreeDebugger::UpdateCurrentSubtree()
```

AST · строки 1514–1529

```
1516 Записывает в bIsCurrentSubtree значение false
1518 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1519   Если (TreeInstance->DebuggerSteps.IsValidIndex(ActiveStepIndex))
1521     Объявляет — const FBehaviorTreeExecutionStep& StepInfo = TreeInstance->DebuggerSteps[ActiveStepIndex];
1525     Записывает в bIsCurrentSubtree значение ((DebuggerInstanceIndex == 0) || (StepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && StepInfo.InstanceStack[DebuggerInstanceIndex].IsValid())) && (!StepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex + 1) || !StepInfo.InstanceStack[DebuggerInstanceIndex + 1].IsValid())
```

<a id="sym-1005313"></a>

## GetNumActiveInstances

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1531 · function

```
int32 GetNumActiveInstances(const FBehaviorTreeExecutionStep & StepInfo,class UBehaviorTree * & ActiveSubtree)
```

AST · строки 1531–1535

```
1533 Записывает в ActiveSubtree значение !StepInfo.InstanceStack.IsEmpty() ? StepInfo.InstanceStack.Last().TreeAsset : nullptr
1534 Возвращает StepInfo.InstanceStack.Num()
```

<a id="sym-1005314"></a>

## FBehaviorTreeDebugger::UpdateAvailableActions

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.cpp, строка 1537 · function

```
void FBehaviorTreeDebugger::UpdateAvailableActions()
```

AST · строки 1537–1616

```
1539 Записывает в StepForwardIntoIdx значение INDEX_NONE
1540 Записывает в StepForwardOverIdx значение INDEX_NONE
1541 Записывает в StepBackIntoIdx значение INDEX_NONE
1542 Записывает в StepBackOverIdx значение INDEX_NONE
1543 Записывает в StepOutIdx значение INDEX_NONE
1545 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
1546   Объявляет — UBehaviorTreeComponent* TreeInstancePtr = TreeInstance.Get();
1547   Если (TreeInstancePtr && TreeInstancePtr->DebuggerSteps.IsValidIndex(ActiveStepIndex) && DebuggerInstanceIndex >= 0)
1549     Объявляет — const FBehaviorTreeExecutionStep& CurStepInfo = TreeInstancePtr->DebuggerSteps[ActiveStepIndex];
1551     Если (TreeInstancePtr->DebuggerSteps.IsValidIndex(ActiveStepIndex - 1))
1553       Записывает в StepBackIntoIdx значение ActiveStepIndex - 1
1556     Если (TreeInstancePtr->DebuggerSteps.IsValidIndex(ActiveStepIndex + 1))
1558       Записывает в StepForwardIntoIdx значение ActiveStepIndex + 1
1561     Объявляет — UBehaviorTree* CurTree = CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) ? CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset : NULL;
1563     Объявляет — const int32 CurStepInstances = DebuggerInstanceIndex + 1;
1565     Цикл — for (int32 TestStepIndex = ActiveStepIndex - 1; TestStepIndex >= 0; TestStepIndex--)
1567       Объявляет — const FBehaviorTreeExecutionStep& TestStepInfo = TreeInstancePtr->DebuggerSteps[TestStepIndex];
1568       Объявляет — UBehaviorTree* TestTree = NULL;
1569       Объявляет — const int32 TestStepInstances = GetNumActiveInstances(TestStepInfo, TestTree);
1571       Записывает в StepBackOverIdx значение TestStepIndex
1574       Если (TestStepInstances <= CurStepInstances || TestStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset != CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1577         Выходит из ближайшего цикла или switch — break;
1581     Цикл — for (int32 TestStepIndex = ActiveStepIndex + 1; TestStepIndex < TreeInstancePtr->DebuggerSteps.Num(); TestStepIndex++)
1583       Объявляет — const FBehaviorTreeExecutionStep& TestStepInfo = TreeInstancePtr->DebuggerSteps[TestStepIndex];
1584       Объявляет — UBehaviorTree* TestTree = NULL;
1585       Объявляет — int32 TestStepInstances = GetNumActiveInstances(TestStepInfo, TestTree);
1587       Записывает в StepForwardOverIdx значение TestStepIndex
1590       Если (TestStepInstances <= CurStepInstances || TestStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset != CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1593         Выходит из ближайшего цикла или switch — break;
1597     Если (CurStepInfo.InstanceStack.IsValidIndex(DebuggerInstanceIndex) && CurStepInfo.InstanceStack[DebuggerInstanceIndex].ActivePath.Num())
1599       Цикл — for (int32 TestStepIndex = ActiveStepIndex + 1; TestStepIndex < TreeInstancePtr->DebuggerSteps.Num(); TestStepIndex++)
1601         Объявляет — const FBehaviorTreeExecutionStep& TestStepInfo = TreeInstancePtr->DebuggerSteps[TestStepIndex];
1602         Объявляет — UBehaviorTree* TestTree = NULL;
1603         Объявляет — int32 TestStepInstances = GetNumActiveInstances(TestStepInfo, TestTree);
1605         Если (TestStepInstances < CurStepInstances || TestStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset != CurStepInfo.InstanceStack[DebuggerInstanceIndex].TreeAsset)
1609           Записывает в StepOutIdx значение TestStepIndex
1610           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005315"></a>

## FBehaviorTreeDebugger::FBehaviorTreeDebugger

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 31 · prototype

```
FBehaviorTreeDebugger::FBehaviorTreeDebugger()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005237)

<a id="sym-1005316"></a>

## FBehaviorTreeDebugger::~FBehaviorTreeDebugger

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 32 · prototype

```
FBehaviorTreeDebugger::~FBehaviorTreeDebugger()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005238)

<a id="sym-1005317"></a>

## FBehaviorTreeDebugger::Tick

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 34 · prototype

```
void FBehaviorTreeDebugger::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005242)

<a id="sym-1005318"></a>

## FBehaviorTreeDebugger::IsTickable

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 35 · prototype

```
bool FBehaviorTreeDebugger::IsTickable() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005244)

<a id="sym-1005319"></a>

## FBehaviorTreeDebugger::IsTickableWhenPaused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 36 · function

```
bool FBehaviorTreeDebugger::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1005320"></a>

## FBehaviorTreeDebugger::IsTickableInEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 37 · function

```
bool FBehaviorTreeDebugger::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1005321"></a>

## FBehaviorTreeDebugger::GetStatId

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 38 · function

```
TStatId FBehaviorTreeDebugger::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBehaviorTreeEditorTickHelper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBehaviorTreeEditorTickHelper, STATGROUP_Tickables)
```

<a id="sym-1005322"></a>

## FBehaviorTreeDebugger::Refresh

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 41 · prototype

```
void FBehaviorTreeDebugger::Refresh()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005241)

Комментарий исходника

```
Refresh the debugging information we are displaying (only when paused, as Tick() updates when running)
```

<a id="sym-1005323"></a>

## FBehaviorTreeDebugger::Setup

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 43 · prototype

```
void FBehaviorTreeDebugger::Setup(UBehaviorTree * InTreeAsset,TSharedRef<class FBehaviorTreeEditor> InEditorOwner)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005240)

<a id="sym-1005324"></a>

## FBehaviorTreeDebugger::CacheRootNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 46 · prototype

```
void FBehaviorTreeDebugger::CacheRootNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005239)

Комментарий исходника

```
Store the root node for easy access if we have not already
```

<a id="sym-1005325"></a>

## FBehaviorTreeDebugger::IsDebuggerReady

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 48 · prototype

```
bool FBehaviorTreeDebugger::IsDebuggerReady() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005265)

<a id="sym-1005326"></a>

## FBehaviorTreeDebugger::IsDebuggerRunning

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 49 · prototype

```
bool FBehaviorTreeDebugger::IsDebuggerRunning() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005266)

<a id="sym-1005327"></a>

## FBehaviorTreeDebugger::IsShowingCurrentState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 50 · prototype

```
bool FBehaviorTreeDebugger::IsShowingCurrentState() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005267)

<a id="sym-1005328"></a>

## FBehaviorTreeDebugger::GetShownStateIndex

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 51 · prototype

```
int32 FBehaviorTreeDebugger::GetShownStateIndex() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005268)

<a id="sym-1005329"></a>

## FBehaviorTreeDebugger::IsBehaviorExecutionPaused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 52 · prototype

```
bool FBehaviorTreeDebugger::IsBehaviorExecutionPaused() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005269)

<a id="sym-1005330"></a>

## FBehaviorTreeDebugger::OnObjectSelected

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 54 · prototype

```
void FBehaviorTreeDebugger::OnObjectSelected(UObject * Object)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005248)

<a id="sym-1005331"></a>

## FBehaviorTreeDebugger::OnAIDebugSelected

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 55 · prototype

```
void FBehaviorTreeDebugger::OnAIDebugSelected(const APawn * Pawn)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005249)

<a id="sym-1005332"></a>

## FBehaviorTreeDebugger::OnTreeStarted

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 56 · prototype

```
void FBehaviorTreeDebugger::OnTreeStarted(const UBehaviorTreeComponent & OwnerComp,const UBehaviorTree & InTreeAsset)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005250)

<a id="sym-1005333"></a>

## FBehaviorTreeDebugger::OnBeginPIE

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 57 · prototype

```
void FBehaviorTreeDebugger::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005245)

<a id="sym-1005334"></a>

## FBehaviorTreeDebugger::OnEndPIE

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 58 · prototype

```
void FBehaviorTreeDebugger::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005246)

<a id="sym-1005335"></a>

## FBehaviorTreeDebugger::OnPausePIE

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 59 · prototype

```
void FBehaviorTreeDebugger::OnPausePIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005247)

<a id="sym-1005336"></a>

## FBehaviorTreeDebugger::OnBreakpointAdded

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 61 · prototype

```
void FBehaviorTreeDebugger::OnBreakpointAdded(UBehaviorTreeGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005298)

<a id="sym-1005337"></a>

## FBehaviorTreeDebugger::OnBreakpointRemoved

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 62 · prototype

```
void FBehaviorTreeDebugger::OnBreakpointRemoved(UBehaviorTreeGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005299)

<a id="sym-1005338"></a>

## FBehaviorTreeDebugger::StepBackInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 64 · prototype

```
void FBehaviorTreeDebugger::StepBackInto()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005283)

<a id="sym-1005339"></a>

## FBehaviorTreeDebugger::StepBackOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 65 · prototype

```
void FBehaviorTreeDebugger::StepBackOver()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005285)

<a id="sym-1005340"></a>

## FBehaviorTreeDebugger::StepForwardInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 66 · prototype

```
void FBehaviorTreeDebugger::StepForwardInto()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005270)

<a id="sym-1005341"></a>

## FBehaviorTreeDebugger::StepForwardOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 67 · prototype

```
void FBehaviorTreeDebugger::StepForwardOver()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005275)

<a id="sym-1005342"></a>

## FBehaviorTreeDebugger::StepOut

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 68 · prototype

```
void FBehaviorTreeDebugger::StepOut()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005277)

<a id="sym-1005343"></a>

## FBehaviorTreeDebugger::OpenParentTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 69 · prototype

```
void FBehaviorTreeDebugger::OpenParentTree()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005278)

<a id="sym-1005344"></a>

## FBehaviorTreeDebugger::OpenSubtree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 70 · prototype

```
void FBehaviorTreeDebugger::OpenSubtree()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005279)

<a id="sym-1005345"></a>

## FBehaviorTreeDebugger::CanStepBackInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 71 · prototype

```
bool FBehaviorTreeDebugger::CanStepBackInto() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005284)

<a id="sym-1005346"></a>

## FBehaviorTreeDebugger::CanStepBackOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 72 · prototype

```
bool FBehaviorTreeDebugger::CanStepBackOver() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005286)

<a id="sym-1005347"></a>

## FBehaviorTreeDebugger::CanStepForwardInto

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 73 · prototype

```
bool FBehaviorTreeDebugger::CanStepForwardInto() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005274)

<a id="sym-1005348"></a>

## FBehaviorTreeDebugger::CanStepForwardOver

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 74 · prototype

```
bool FBehaviorTreeDebugger::CanStepForwardOver() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005276)

<a id="sym-1005349"></a>

## FBehaviorTreeDebugger::CanStepOut

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 75 · prototype

```
bool FBehaviorTreeDebugger::CanStepOut() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005280)

<a id="sym-1005350"></a>

## FBehaviorTreeDebugger::CanOpenParentTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 76 · prototype

```
bool FBehaviorTreeDebugger::CanOpenParentTree() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005281)

<a id="sym-1005351"></a>

## FBehaviorTreeDebugger::CanOpenSubtree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 77 · prototype

```
bool FBehaviorTreeDebugger::CanOpenSubtree() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005282)

<a id="sym-1005352"></a>

## FBehaviorTreeDebugger::StopPlaySession

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 79 · prototype

```
void FBehaviorTreeDebugger::StopPlaySession()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005291)

<a id="sym-1005353"></a>

## FBehaviorTreeDebugger::PausePlaySession

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 80 · prototype

```
void FBehaviorTreeDebugger::PausePlaySession()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005292)

<a id="sym-1005354"></a>

## FBehaviorTreeDebugger::ResumePlaySession

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 81 · prototype

```
void FBehaviorTreeDebugger::ResumePlaySession()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005293)

<a id="sym-1005355"></a>

## FBehaviorTreeDebugger::IsPlaySessionPaused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 82 · prototype

```
bool FBehaviorTreeDebugger::IsPlaySessionPaused()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005294)

<a id="sym-1005356"></a>

## FBehaviorTreeDebugger::IsPlaySessionRunning

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 83 · prototype

```
bool FBehaviorTreeDebugger::IsPlaySessionRunning()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005295)

<a id="sym-1005357"></a>

## FBehaviorTreeDebugger::IsPIESimulating

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 84 · prototype

```
bool FBehaviorTreeDebugger::IsPIESimulating()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005296)

<a id="sym-1005358"></a>

## FBehaviorTreeDebugger::IsPIENotSimulating

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 85 · prototype

```
bool FBehaviorTreeDebugger::IsPIENotSimulating()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005297)

<a id="sym-1005359"></a>

## FBehaviorTreeDebugger::GetDebuggedInstanceDesc

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 87 · prototype

```
FString FBehaviorTreeDebugger::GetDebuggedInstanceDesc() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005306)

<a id="sym-1005360"></a>

## FBehaviorTreeDebugger::DescribeInstance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 88 · prototype

```
FString FBehaviorTreeDebugger::DescribeInstance(UBehaviorTreeComponent & InstanceToDescribe) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005307)

<a id="sym-1005361"></a>

## FBehaviorTreeDebugger::OnInstanceSelectedInDropdown

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 89 · prototype

```
void FBehaviorTreeDebugger::OnInstanceSelectedInDropdown(UBehaviorTreeComponent * SelectedInstance)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005308)

<a id="sym-1005362"></a>

## FBehaviorTreeDebugger::GetMatchingInstances

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 90 · prototype

```
void FBehaviorTreeDebugger::GetMatchingInstances(TArray<UBehaviorTreeComponent * > & MatchingInstances)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005309)

<a id="sym-1005363"></a>

## FBehaviorTreeDebugger::InitializeFromParent

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 92 · prototype

```
void FBehaviorTreeDebugger::InitializeFromParent(class FBehaviorTreeDebugger * ParentDebugger)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005310)

<a id="sym-1005364"></a>

## FBehaviorTreeDebugger::HasContinuousNextStep

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 93 · prototype

```
bool FBehaviorTreeDebugger::HasContinuousNextStep() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005288)

<a id="sym-1005365"></a>

## FBehaviorTreeDebugger::HasContinuousPrevStep

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 94 · prototype

```
bool FBehaviorTreeDebugger::HasContinuousPrevStep() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005289)

<a id="sym-1005366"></a>

## FBehaviorTreeDebugger::GetDebugContextForNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 96 · prototype

```
TOptional<FBehaviorTreeNodeDebugContext> FBehaviorTreeDebugger::GetDebugContextForNode(const UBTNode * Node) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005303)

<a id="sym-1005367"></a>

## FBehaviorTreeDebugger::FindValueForKey

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 104 · prototype

```
FText FBehaviorTreeDebugger::FindValueForKey(const FName & InKeyName,bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005304)

Комментарий исходника

```
Find a (display) value for a given key.
@param	InKeyName			Key to find a value for
@param	bUseCurrentState	Whether to use the current (present) state or the state at the active step index
@return the value to display to the user.
```

<a id="sym-1005368"></a>

## FBehaviorTreeDebugger::GetTimeStamp

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 107 · prototype

```
double FBehaviorTreeDebugger::GetTimeStamp(bool bUseCurrentState) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005305)

Комментарий исходника

```
Gets the timestamp to be displayed, either current or saved
```

<a id="sym-1005369"></a>

## FBehaviorTreeDebugger::DECLARE_EVENT_OneParam

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 110 · prototype

```
FBehaviorTreeDebugger::DECLARE_EVENT_OneParam(FBehaviorTreeDebugger,FOnDebuggedBlackboardChanged,UBlackboardData *)
```

Явное объявление · строки 110–110

```
Объявляет событие. Аргументы объявления — (FBehaviorTreeDebugger,FOnDebuggedBlackboardChanged,UBlackboardData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1005370"></a>

## FBehaviorTreeDebugger::OnDebuggedBlackboardChanged

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 111 · function

```
FOnDebuggedBlackboardChanged & FBehaviorTreeDebugger::OnDebuggedBlackboardChanged()
```

Границы Ctags · строки 111–111

```
111 Возвращает OnDebuggedBlackboardChangedEvent
```

<a id="sym-1005371"></a>

## FBehaviorTreeDebugger::UpdateDebuggerInstance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 171 · prototype

```
void FBehaviorTreeDebugger::UpdateDebuggerInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005252)

Комментарий исходника

```
set value of DebuggerInstanceIndex variable
```

<a id="sym-1005372"></a>

## FBehaviorTreeDebugger::ClearDebuggerState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 174 · prototype

```
void FBehaviorTreeDebugger::ClearDebuggerState(bool bKeepSubtree=false)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005251)

Комментарий исходника

```
clear all runtime variables
```

<a id="sym-1005373"></a>

## FBehaviorTreeDebugger::OnActiveNodeChanged

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 177 · prototype

```
void FBehaviorTreeDebugger::OnActiveNodeChanged(const TArray<uint16> & ActivePath,const TArray<uint16> & PrevStepPath)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005290)

Комментарий исходника

```
try using breakpoints on node change
```

<a id="sym-1005374"></a>

## FBehaviorTreeDebugger::FindMatchingTreeInstance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 181 · prototype

```
void FBehaviorTreeDebugger::FindMatchingTreeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005264)

Комментарий исходника

```
scan all actors and try to find matching BT component
used only when user starts PIE before opening editor
```

<a id="sym-1005375"></a>

## FBehaviorTreeDebugger::FindMatchingDebuggerStack

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 184 · prototype

```
int32 FBehaviorTreeDebugger::FindMatchingDebuggerStack(UBehaviorTreeComponent & TestInstance) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005260)

Комментарий исходника

```
find index on execution instance stack of matching tree asset
```

<a id="sym-1005376"></a>

## FBehaviorTreeDebugger::FindDebuggerStepForTimeStamp

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 187 · prototype

```
int32 FBehaviorTreeDebugger::FindDebuggerStepForTimeStamp(double Timestamp) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005261)

Комментарий исходника

```
Return StepId of the step at that TimeStamp.
```

<a id="sym-1005377"></a>

## FBehaviorTreeDebugger::FindInstanceInActor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 190 · prototype

```
UBehaviorTreeComponent * FBehaviorTreeDebugger::FindInstanceInActor(AActor * TestActor)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005262)

Комментарий исходника

```
find BT component in given actor
```

<a id="sym-1005378"></a>

## FBehaviorTreeDebugger::FindLockedDebugActor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 193 · prototype

```
void FBehaviorTreeDebugger::FindLockedDebugActor(class UWorld * World)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005263)

Комментарий исходника

```
try to find pawn currently locked by ai debug tool
```

<a id="sym-1005379"></a>

## FBehaviorTreeDebugger::CollectBreakpointsFromAsset

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 196 · prototype

```
void FBehaviorTreeDebugger::CollectBreakpointsFromAsset(class UBehaviorTreeGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005259)

Комментарий исходника

```
recursively collect all breakpoint indices from child nodes
```

<a id="sym-1005380"></a>

## FBehaviorTreeDebugger::UpdateAssetFlags

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 199 · prototype

```
void FBehaviorTreeDebugger::UpdateAssetFlags(const struct FBehaviorTreeDebuggerInstance & Data,class UBehaviorTreeGraphNode * Node,int32 StepIdx)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005255)

Комментарий исходника

```
recursively update node flags on all child nodes
```

<a id="sym-1005381"></a>

## FBehaviorTreeDebugger::SetNodeFlags

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 202 · prototype

```
void FBehaviorTreeDebugger::SetNodeFlags(const struct FBehaviorTreeDebuggerInstance & Data,class UBehaviorTreeGraphNode * Node,class UBTNode * NodeInstance)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005253)

Комментарий исходника

```
set debugger flags on GraphNode
```

<a id="sym-1005382"></a>

## FBehaviorTreeDebugger::SetCompositeDecoratorFlags

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 205 · prototype

```
void FBehaviorTreeDebugger::SetCompositeDecoratorFlags(const struct FBehaviorTreeDebuggerInstance & Data,class UBehaviorTreeGraphNode_CompositeDecorator * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005254)

Комментарий исходника

```
set debugger flags on GraphNode for composite decorator
```

<a id="sym-1005383"></a>

## FBehaviorTreeDebugger::UpdateAssetRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 208 · prototype

```
void FBehaviorTreeDebugger::UpdateAssetRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UBehaviorTreeGraphNode * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005256)

Комментарий исходника

```
recursively update node flags on all child nodes
```

<a id="sym-1005384"></a>

## FBehaviorTreeDebugger::SetNodeRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 211 · prototype

```
void FBehaviorTreeDebugger::SetNodeRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UBehaviorTreeGraphNode * Node,class UBTNode * NodeInstance)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005257)

Комментарий исходника

```
set debugger flags on GraphNode
```

<a id="sym-1005385"></a>

## FBehaviorTreeDebugger::SetCompositeDecoratorRuntimeDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 214 · prototype

```
void FBehaviorTreeDebugger::SetCompositeDecoratorRuntimeDescription(const TArray<FString> & RuntimeDescriptions,class UBehaviorTreeGraphNode_CompositeDecorator * Node)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005258)

Комментарий исходника

```
set debugger flags on GraphNode for composite decorator
```

<a id="sym-1005386"></a>

## FBehaviorTreeDebugger::UpdateDebuggerViewOnInstanceChange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 217 · prototype

```
void FBehaviorTreeDebugger::UpdateDebuggerViewOnInstanceChange()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005300)

Комментарий исходника

```
updates variables in debugger details view
```

<a id="sym-1005387"></a>

## FBehaviorTreeDebugger::UpdateDebuggerViewOnStepChange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 218 · prototype

```
void FBehaviorTreeDebugger::UpdateDebuggerViewOnStepChange()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005301)

<a id="sym-1005388"></a>

## FBehaviorTreeDebugger::UpdateDebuggerViewOnTick

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 219 · prototype

```
void FBehaviorTreeDebugger::UpdateDebuggerViewOnTick()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005302)

<a id="sym-1005389"></a>

## FBehaviorTreeDebugger::FindActiveInstanceIdx

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 222 · prototype

```
int32 FBehaviorTreeDebugger::FindActiveInstanceIdx(int32 StepIdx) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005311)

Комментарий исходника

```
find valid instance for given debugger step
```

<a id="sym-1005390"></a>

## FBehaviorTreeDebugger::UpdateCurrentSubtree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 225 · prototype

```
void FBehaviorTreeDebugger::UpdateCurrentSubtree()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005312)

Комментарий исходника

```
check if currently debugged instance is active subtree
```

<a id="sym-1005391"></a>

## FBehaviorTreeDebugger::UpdateCurrentStep

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 228 · prototype

```
void FBehaviorTreeDebugger::UpdateCurrentStep(int32 PrevStepIdx,int32 NewStepIdx,bool bSwitchAsset=true)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005287)

Комментарий исходника

```
updates currently displayed execution step
```

<a id="sym-1005392"></a>

## FBehaviorTreeDebugger::UpdateAvailableActions

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDebugger.h, строка 231 · prototype

```
void FBehaviorTreeDebugger::UpdateAvailableActions()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005314)

Комментарий исходника

```
updates button states
```

<a id="sym-1005393"></a>

## UBehaviorTreeDecoratorGraph::UBehaviorTreeDecoratorGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraph.cpp, строка 22 · function

```
UBehaviorTreeDecoratorGraph::UBehaviorTreeDecoratorGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–25

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в Schema значение UEdGraphSchema_BehaviorTreeDecorator::StaticClass()
```

<a id="sym-1005394"></a>

## UBehaviorTreeDecoratorGraph::CollectDecoratorData

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraph.cpp, строка 27 · function

```
void UBehaviorTreeDecoratorGraph::CollectDecoratorData(TArray<UBTDecorator * > & DecoratorInstances,TArray<FBTDecoratorLogic> & DecoratorOperations) const
```

AST · строки 27–31

```
29 Объявляет — const UBehaviorTreeDecoratorGraphNode* RootNode = FindRootNode();
30 Вызывает CollectDecoratorDataWorker(RootNode, DecoratorInstances, DecoratorOperations)
```

<a id="sym-1005395"></a>

## UBehaviorTreeDecoratorGraph::FindRootNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraph.cpp, строка 33 · function

```
const UBehaviorTreeDecoratorGraphNode * UBehaviorTreeDecoratorGraph::FindRootNode() const
```

AST · строки 33–45

```
35 Цикл — for (int32 i = 0; i < Nodes.Num(); i++)
37   Объявляет — const UBehaviorTreeDecoratorGraphNode_Logic* TestNode = Cast<const UBehaviorTreeDecoratorGraphNode_Logic>(Nodes[i]);
38   Если (TestNode && TestNode->LogicMode == EDecoratorLogicMode::Sink)
40     Возвращает TestNode
44 Возвращает NULL
```

<a id="sym-1005396"></a>

## UBehaviorTreeDecoratorGraph::CollectDecoratorDataWorker

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraph.cpp, строка 47 · function

```
void UBehaviorTreeDecoratorGraph::CollectDecoratorDataWorker(const UBehaviorTreeDecoratorGraphNode * Node,TArray<UBTDecorator * > & DecoratorInstances,TArray<FBTDecoratorLogic> & DecoratorOperations) const
```

AST · строки 47–97

```
50 Если (Node == NULL)
52   Завершает вызов без значения
55 Объявляет — TArray<const UBehaviorTreeDecoratorGraphNode*> LinkedNodes;
56 Цикл — for (int32 i = 0; i < Node->Pins.Num(); i++)
58   Если (Node->Pins[i]->Direction == EGPD_Input && Node->Pins[i]->LinkedTo.Num() > 0)
61     Объявляет — const UBehaviorTreeDecoratorGraphNode* LinkedNode = Cast<const UBehaviorTreeDecoratorGraphNode>(Node->Pins[i]->LinkedTo[0]->GetOwningNode());
62     Если (LinkedNode)
64       Вызывает LinkedNodes.Add(LinkedNode)
69 Объявляет — FBTDecoratorLogic LogicOp(IntCastChecked<uint8>((int32)Node->GetOperationType()), IntCastChecked<uint16>(LinkedNodes.Num()));
72 Если (LogicOp.Operation == EBTDecoratorLogic::Invalid)
77 Иначе
77   Если (LogicOp.Operation == EBTDecoratorLogic::Test)
80     Объявляет — const UBehaviorTreeDecoratorGraphNode_Decorator* DecoratorNode = Cast<const UBehaviorTreeDecoratorGraphNode_Decorator>(Node);
81     Объявляет — UBTDecorator* DecoratorInstance = DecoratorNode ? (UBTDecorator*)DecoratorNode->NodeInstance : NULL;
82     Если (DecoratorInstance)
84       Записывает в LogicOp.Number значение IntCastChecked<uint16>(DecoratorInstances.Add(DecoratorInstance))
85       Вызывает DecoratorOperations.Add(LogicOp)
88   Иначе
90     Вызывает DecoratorOperations.Add(LogicOp)
93 Цикл — for (int32 i = 0; i < LinkedNodes.Num(); i++)
95   Вызывает CollectDecoratorDataWorker(LinkedNodes[i], DecoratorInstances, DecoratorOperations)
```

<a id="sym-1005397"></a>

## UBehaviorTreeDecoratorGraph::FindFreePin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraph.cpp, строка 99 · function

```
UEdGraphPin * UBehaviorTreeDecoratorGraph::FindFreePin(UEdGraphNode * Node,EEdGraphPinDirection Direction)
```

AST · строки 99–110

```
101 Цикл — for (int32 Idx = 0; Idx < Node->Pins.Num(); Idx++)
103   Если (Node->Pins[Idx] && Node->Pins[Idx]->Direction == Direction && Node->Pins[Idx]->LinkedTo.Num() == 0)
105     Возвращает Node->Pins[Idx]
109 Возвращает nullptr
```

<a id="sym-1005398"></a>

## UBehaviorTreeDecoratorGraph::SpawnMissingNodeWorker

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraph.cpp, строка 112 · function

```
UBehaviorTreeDecoratorGraphNode * UBehaviorTreeDecoratorGraph::SpawnMissingNodeWorker(const TArray<class UBTDecorator * > & NodeInstances,const TArray<struct FBTDecoratorLogic> & Operations,int32 & Index,UEdGraphNode * ParentGraphNode,int32 ChildIdx)
```

AST · строки 112–166

```
114 Объявляет — int32 NumSteps = 0;
115 Объявляет — UBehaviorTreeDecoratorGraphNode* GraphNode = nullptr;
116 Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* LogicNode = nullptr;
118 Объявляет — const FBTDecoratorLogic& Op = Operations[Index];
119 Операция — Index++
121 Если (Op.Operation == EBTDecoratorLogic::Test)
123   Объявляет — FGraphNodeCreator<UBehaviorTreeDecoratorGraphNode_Decorator> NodeBuilder(*this);
124   Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* CastedGraphNode = NodeBuilder.CreateNode();
125   Вызывает NodeBuilder.Finalize()
127   Записывает в GraphNode значение CastedGraphNode
128   Записывает в CastedGraphNode->NodeInstance значение NodeInstances[Op.Number]
130 Иначе
132   Объявляет — FGraphNodeCreator<UBehaviorTreeDecoratorGraphNode_Logic> NodeBuilder(*this);
133   Записывает в LogicNode значение NodeBuilder.CreateNode()
134   Записывает в LogicNode->LogicMode значение LogicNode->GetLogicMode(Op.Operation)
135   Вызывает NodeBuilder.Finalize()
137   Записывает в GraphNode значение LogicNode
138   Записывает в NumSteps значение Op.Number
141 Если (GraphNode)
143   Записывает в GraphNode->NodePosX значение ParentGraphNode->NodePosX - 300
144   Записывает в GraphNode->NodePosY значение ParentGraphNode->NodePosY + ChildIdx * 100
147 Цикл — for (int32 Idx = 0; Idx < NumSteps; Idx++)
149   Объявляет — UBehaviorTreeDecoratorGraphNode* ChildNode = SpawnMissingNodeWorker(NodeInstances, Operations, Index, GraphNode, Idx);
151   Объявляет — UEdGraphPin* ChildOut = FindFreePin(ChildNode, EGPD_Output);
152   Объявляет — UEdGraphPin* NodeIn = FindFreePin(GraphNode, EGPD_Input);
154   Если (NodeIn == nullptr && LogicNode)
156     Записывает в NodeIn значение LogicNode->AddInputPin()
159   Если (NodeIn && ChildOut)
161     Вызывает NodeIn->MakeLinkTo(ChildOut)
165 Возвращает GraphNode
```

<a id="sym-1005399"></a>

## UBehaviorTreeDecoratorGraph::SpawnMissingNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraph.cpp, строка 168 · function

```
int32 UBehaviorTreeDecoratorGraph::SpawnMissingNodes(const TArray<class UBTDecorator * > & NodeInstances,const TArray<struct FBTDecoratorLogic> & Operations,int32 StartIndex)
```

AST · строки 168–199

```
170 Объявляет — UBehaviorTreeDecoratorGraphNode* RootNode = nullptr;
171 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
173   Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* TestNode = Cast<UBehaviorTreeDecoratorGraphNode_Logic>(Nodes[Idx]);
174   Если (TestNode && TestNode->LogicMode == EDecoratorLogicMode::Sink)
176     Записывает в RootNode значение TestNode
177     Выходит из ближайшего цикла или switch — break;
181 Объявляет — int32 NextIndex = StartIndex;
182 Если (RootNode)
184   Объявляет — UBehaviorTreeDecoratorGraphNode* OperationRoot = SpawnMissingNodeWorker(NodeInstances, Operations, NextIndex, RootNode, 0);
185   Если (OperationRoot)
187     Объявляет — UEdGraphPin* RootIn = FindFreePin(RootNode, EGPD_Input);
188     Объявляет — UEdGraphPin* OpOut = FindFreePin(OperationRoot, EGPD_Output);
190     Вызывает RootIn->MakeLinkTo(OpOut)
193 Иначе
195   Операция — NextIndex++
198 Возвращает NextIndex
```

<a id="sym-1005400"></a>

## UBehaviorTreeDecoratorGraphNode::UBehaviorTreeDecoratorGraphNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 19 · function

```
UBehaviorTreeDecoratorGraphNode::UBehaviorTreeDecoratorGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bAllowModifingInputs значение true
```

<a id="sym-1005401"></a>

## UBehaviorTreeDecoratorGraphNode::GetInputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 24 · function

```
UEdGraphPin * UBehaviorTreeDecoratorGraphNode::GetInputPin(int32 InputIndex) const
```

AST · строки 24–44

```
26 Вызывает check(InputIndex >= 0)
28 Цикл — for (int32 PinIndex = 0, FoundInputs = 0; PinIndex < Pins.Num(); PinIndex++)
30   Если (Pins[PinIndex]->Direction == EGPD_Input)
32     Если (InputIndex == FoundInputs)
34       Возвращает Pins[PinIndex]
36     Иначе
38       Операция — FoundInputs++
43 Возвращает NULL
```

<a id="sym-1005402"></a>

## UBehaviorTreeDecoratorGraphNode::GetOutputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 46 · function

```
UEdGraphPin * UBehaviorTreeDecoratorGraphNode::GetOutputPin(int32 InputIndex) const
```

AST · строки 46–66

```
48 Вызывает check(InputIndex >= 0)
50 Цикл — for (int32 PinIndex = 0, FoundInputs = 0; PinIndex < Pins.Num(); PinIndex++)
52   Если (Pins[PinIndex]->Direction == EGPD_Output)
54     Если (InputIndex == FoundInputs)
56       Возвращает Pins[PinIndex]
58     Иначе
60       Операция — FoundInputs++
65 Возвращает NULL
```

<a id="sym-1005403"></a>

## UBehaviorTreeDecoratorGraphNode::GetDecoratorGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 68 · function

```
UBehaviorTreeDecoratorGraph * UBehaviorTreeDecoratorGraphNode::GetDecoratorGraph()
```

AST · строки 68–71

```
70 Возвращает CastChecked<UBehaviorTreeDecoratorGraph>(GetGraph())
```

<a id="sym-1005404"></a>

## UBehaviorTreeDecoratorGraphNode::GetOperationType

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 73 · function

```
EBTDecoratorLogic::Type UBehaviorTreeDecoratorGraphNode::GetOperationType() const
```

AST · строки 73–76

```
75 Возвращает EBTDecoratorLogic::Invalid
```

<a id="sym-1005405"></a>

## UBehaviorTreeDecoratorGraphNode::CanUserDeleteNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 78 · function

```
bool UBehaviorTreeDecoratorGraphNode::CanUserDeleteNode() const
```

AST · строки 78–82

```
80 Объявляет — const UBehaviorTreeDecoratorGraph* MyGraph = Cast<const UBehaviorTreeDecoratorGraph>(GetGraph());
81 Возвращает MyGraph == NULL || MyGraph->bEditable
```

<a id="sym-1005406"></a>

## UBehaviorTreeDecoratorGraphNode::AutowireNewNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 84 · function

```
void UBehaviorTreeDecoratorGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 84–95

```
86 Вызывает Super::AutowireNewNode(FromPin)
88 Если (FromPin != NULL)
90   Если (GetSchema()->TryCreateConnection(FromPin, FromPin->Direction == EGPD_Input ? GetOutputPin() : GetInputPin()))
92     Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
```

<a id="sym-1005407"></a>

## UBehaviorTreeDecoratorGraphNode::NodeConnectionListChanged

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 97 · function

```
void UBehaviorTreeDecoratorGraphNode::NodeConnectionListChanged()
```

AST · строки 97–105

```
99 Вызывает Super::NodeConnectionListChanged()
101 Объявляет — const UBehaviorTreeDecoratorGraph* MyGraph = CastChecked<UBehaviorTreeDecoratorGraph>(GetGraph());
103 Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompositeDecorator = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(MyGraph->GetOuter());
104 Вызывает CompositeDecorator->OnInnerGraphChanged()
```

<a id="sym-1005408"></a>

## UBehaviorTreeDecoratorGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode.cpp, строка 107 · function

```
bool UBehaviorTreeDecoratorGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

AST · строки 107–110

```
109 Возвращает DesiredSchema->GetClass()->IsChildOf(UEdGraphSchema_BehaviorTreeDecorator::StaticClass())
```

<a id="sym-1005409"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::UBehaviorTreeDecoratorGraphNode_Decorator

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 25 · function

```
UBehaviorTreeDecoratorGraphNode_Decorator::UBehaviorTreeDecoratorGraphNode_Decorator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в NodeInstance значение NULL
```

<a id="sym-1005410"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 30 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::AllocateDefaultPins()
```

AST · строки 30–33

```
32 Вызывает CreatePin(EGPD_Output, TEXT("Transition"), TEXT("Out"))
```

<a id="sym-1005411"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostPlacedNewNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 35 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostPlacedNewNode()
```

AST · строки 35–66

```
37 Объявляет — UClass* NodeClass = ClassData.GetClass(true);
38 Если (NodeClass != NULL)
40   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* OwningNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GetDecoratorGraph()->GetOuter());
42   Если (!NodeClass->IsChildOf(UBTDecorator::StaticClass()))
44     Вызывает UE_LOGF(LogAIGraph, Error, "Unexpected instance class:%ls in composite decorator[%d]: [%ls][%ls]", *GetNameSafe(NodeClass), OwningNode ? OwningNode->FirstExecutionIndex : -1, OwningNode ? *OwningNode->GetNodeTitle(ENodeTitleType::FullTitle).ToString() : TEXT("??"), OwningNode ? *OwningNode->GetDescription().ToString() : TEXT("??"))
50     Завершает вызов без значения
53   Если (OwningNode)
55     Объявляет — UBehaviorTree* BT = Cast<UBehaviorTree>(OwningNode->GetOuter()->GetOuter());
56     Если (BT)
58       Объявляет — UBTDecorator* MyDecorator = NewObject<UBTDecorator>(BT, NodeClass);
59       Вызывает MyDecorator->InitializeFromAsset(*BT)
60       Вызывает OwningNode->InitializeDecorator(MyDecorator)
62       Записывает в NodeInstance значение MyDecorator
```

<a id="sym-1005412"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 68 · function

```
FText UBehaviorTreeDecoratorGraphNode_Decorator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 68–77

```
70 Объявляет — const UBTNode* MyNode = Cast<UBTNode>(NodeInstance);
71 Если (MyNode != NULL)
73   Возвращает FText::FromString(MyNode->GetStaticDescription())
76 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1005413"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::GetOperationType

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 79 · function

```
EBTDecoratorLogic::Type UBehaviorTreeDecoratorGraphNode_Decorator::GetOperationType() const
```

AST · строки 79–82

```
81 Возвращает EBTDecoratorLogic::Test
```

<a id="sym-1005414"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PrepareForCopying

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 84 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PrepareForCopying()
```

AST · строки 84–91

```
86 Если (NodeInstance)
89   Вызывает NodeInstance->Rename(NULL, this, REN_DontCreateRedirectors | REN_DoNotDirty )
```

<a id="sym-1005415"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostEditImport

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 93 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostEditImport()
```

AST · строки 93–113

```
95 Вызывает ResetNodeOwner()
97 Если (NodeInstance)
99   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* OwningNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GetDecoratorGraph()->GetOuter());
100   Если (OwningNode)
102     Объявляет — UBehaviorTree* BT = Cast<UBehaviorTree>(OwningNode->GetOuter()->GetOuter());
103     Если (BT)
105       Объявляет — UBTDecorator* MyDecorator = (UBTDecorator*)NodeInstance;
106       Вызывает MyDecorator->InitializeFromAsset(*BT)
107       Вызывает MyDecorator->InitializeNode(NULL, MAX_uint16, 0, 0)
109       Вызывает OwningNode->InitializeDecorator(MyDecorator)
```

<a id="sym-1005416"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostEditUndo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 115 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostEditUndo()
```

AST · строки 115–119

```
117 Вызывает Super::PostEditUndo()
118 Вызывает ResetNodeOwner()
```

<a id="sym-1005417"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostCopyNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 121 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostCopyNode()
```

Передаёт управление ResetNodeOwner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает ResetNodeOwner()
```

<a id="sym-1005418"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::ResetNodeOwner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 126 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::ResetNodeOwner()
```

AST · строки 126–136

```
128 Если (NodeInstance)
130   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* OwningNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(GetDecoratorGraph()->GetOuter());
131   Объявляет — UBehaviorTree* BT = OwningNode ? Cast<UBehaviorTree>(OwningNode->GetOuter()->GetOuter()) : NULL;
133   Вызывает NodeInstance->Rename(NULL, BT, REN_DontCreateRedirectors | REN_DoNotDirty)
134   Вызывает NodeInstance->ClearFlags(RF_Transient)
```

<a id="sym-1005419"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::RefreshNodeClass

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 138 · function

```
bool UBehaviorTreeDecoratorGraphNode_Decorator::RefreshNodeClass()
```

AST · строки 138–155

```
140 Объявляет — bool bUpdated = false;
141 Если (NodeInstance == NULL)
143   Если (FGraphNodeClassHelper::IsClassKnown(ClassData))
145     Вызывает PostPlacedNewNode()
146     Записывает в bUpdated значение (NodeInstance != NULL)
148   Иначе
150     Вызывает FGraphNodeClassHelper::AddUnknownClass(ClassData)
154 Возвращает bUpdated
```

<a id="sym-1005420"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::UpdateNodeClassData

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Decorator.cpp, строка 157 · function

```
void UBehaviorTreeDecoratorGraphNode_Decorator::UpdateNodeClassData()
```

AST · строки 157–163

```
159 Если (NodeInstance)
161   Вызывает UAIGraphNode::UpdateNodeClassDataFrom(NodeInstance->GetClass(), ClassData)
```

<a id="sym-1005421"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::UBehaviorTreeDecoratorGraphNode_Logic

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 18 · function

```
UBehaviorTreeDecoratorGraphNode_Logic::UBehaviorTreeDecoratorGraphNode_Logic(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1005422"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::CanUserDeleteNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 22 · function

```
bool UBehaviorTreeDecoratorGraphNode_Logic::CanUserDeleteNode() const
```

Результат определяет оператор != для левого операнда LogicMode и правого операнда EDecoratorLogicMode::Sink.

AST · строки 22–25

```
24 Возвращает LogicMode != EDecoratorLogicMode::Sink
```

<a id="sym-1005423"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 27 · function

```
void UBehaviorTreeDecoratorGraphNode_Logic::AllocateDefaultPins()
```

AST · строки 27–39

```
29 Вызывает AddInputPin()
30 Если (LogicMode == EDecoratorLogicMode::And || LogicMode == EDecoratorLogicMode::Or)
32   Вызывает AddInputPin()
35 Если (LogicMode != EDecoratorLogicMode::Sink)
37   Вызывает CreatePin(EGPD_Output, TEXT("Transition"), TEXT("Out"))
```

<a id="sym-1005424"></a>

## DescribeLogicModeHelper

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 41 · function

```
FString DescribeLogicModeHelper(const EDecoratorLogicMode::Type & Mode)
```

AST · строки 41–45

```
43 Объявляет — FString Desc[] = { TEXT("Result"), TEXT("AND"), TEXT("OR"), TEXT("NOT") };
44 Возвращает Desc[Mode]
```

<a id="sym-1005425"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 47 · function

```
FText UBehaviorTreeDecoratorGraphNode_Logic::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 47–50

```
49 Возвращает FText::FromString(DescribeLogicModeHelper(LogicMode))
```

<a id="sym-1005426"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetMenuEntries

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 52 · function

```
void UBehaviorTreeDecoratorGraphNode_Logic::GetMenuEntries(struct FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 52–64

```
54 Объявляет — EDecoratorLogicMode::Type Modes[] = { EDecoratorLogicMode::And, EDecoratorLogicMode::Or, EDecoratorLogicMode::Not };
55 Объявляет — const int32 NumModes = sizeof(Modes) / sizeof(Modes[0]);
56 Цикл — for (int32 i = 0; i < NumModes; i++)
58   Объявляет — TSharedPtr<FDecoratorSchemaAction_NewNode> AddOpAction = UEdGraphSchema_BehaviorTreeDecorator::AddNewDecoratorAction(ContextMenuBuilder, NSLOCTEXT("BehaviorTreeGraphNode_Logic", "Logic", "Logic"), FText::FromString(DescribeLogicModeHelper(Modes[i])), FText::GetEmpty());
60   Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* OpNode = NewObject<UBehaviorTreeDecoratorGraphNode_Logic>(ContextMenuBuilder.OwnerOfTemporaries);
61   Записывает в OpNode->LogicMode значение Modes[i]
62   Записывает в AddOpAction->NodeTemplate значение OpNode
```

<a id="sym-1005427"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::CanAddPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 66 · function

```
bool UBehaviorTreeDecoratorGraphNode_Logic::CanAddPins() const
```

AST · строки 66–69

```
68 Возвращает (LogicMode == EDecoratorLogicMode::And || LogicMode == EDecoratorLogicMode::Or)
```

<a id="sym-1005428"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::CanRemovePins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 71 · function

```
bool UBehaviorTreeDecoratorGraphNode_Logic::CanRemovePins() const
```

AST · строки 71–83

```
73 Объявляет — int32 NumInputLinks = 0;
74 Цикл — for (int32 i = 0; i < Pins.Num(); i++)
76   Если (Pins[i]->Direction == EGPD_Input)
78     Операция — NumInputLinks++
82 Возвращает (NumInputLinks > 2) && CanAddPins()
```

<a id="sym-1005429"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::AddInputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 85 · function

```
UEdGraphPin * UBehaviorTreeDecoratorGraphNode_Logic::AddInputPin()
```

AST · строки 85–88

```
87 Возвращает CreatePin(EGPD_Input, TEXT("Transition"), TEXT("In"))
```

<a id="sym-1005430"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::RemoveInputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 90 · function

```
void UBehaviorTreeDecoratorGraphNode_Logic::RemoveInputPin(class UEdGraphPin * Pin)
```

AST · строки 90–94

```
92 Вызывает Pin->MarkAsGarbage()
93 Вызывает Pins.Remove(Pin)
```

<a id="sym-1005431"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetOperationType

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 96 · function

```
EBTDecoratorLogic::Type UBehaviorTreeDecoratorGraphNode_Logic::GetOperationType() const
```

AST · строки 96–100

```
98 Объявляет — EBTDecoratorLogic::Type LogicTypes[] = { EBTDecoratorLogic::Invalid, EBTDecoratorLogic::And, EBTDecoratorLogic::Or, EBTDecoratorLogic::Not };
99 Возвращает LogicTypes[LogicMode]
```

<a id="sym-1005432"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetLogicMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeDecoratorGraphNode_Logic.cpp, строка 102 · function

```
EDecoratorLogicMode::Type UBehaviorTreeDecoratorGraphNode_Logic::GetLogicMode(EBTDecoratorLogic::Type Op) const
```

AST · строки 102–106

```
104 Объявляет — EDecoratorLogicMode::Type LogicTypes[] = { EDecoratorLogicMode::Sink, EDecoratorLogicMode::Sink, EDecoratorLogicMode::And, EDecoratorLogicMode::Or, EDecoratorLogicMode::Not };
105 Возвращает LogicTypes[Op]
```

<a id="sym-1005433"></a>

## FBehaviorTreeEditor::FBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 127 · function

```
FBehaviorTreeEditor::FBehaviorTreeEditor()
```

AST · строки 127–152

```
128 Инициализирует — : IBehaviorTreeEditor()
131 Записывает в OnPackageSavedDelegateHandle значение UPackage::PackageSavedWithContextEvent.AddRaw(this, &FBehaviorTreeEditor::OnPackageSaved)
133 Записывает в bShowDecoratorRangeLower значение false
134 Записывает в bShowDecoratorRangeSelf значение false
135 Записывает в bSelectedNodeIsInjected значение false
136 Записывает в bSelectedNodeIsRootLevel значение false
138 Записывает в bHasMultipleTaskBP значение false
139 Записывает в bHasMultipleDecoratorBP значение false
140 Записывает в bHasMultipleServiceBP значение false
142 Записывает в BehaviorTree значение nullptr
143 Записывает в BlackboardData значение nullptr
145 Записывает в bCheckDirtyOnAssetSave значение true
147 Записывает в GraphClass значение UBehaviorTreeGraph::StaticClass()
148 Записывает в GraphName значение "Behavior Tree"
149 Записывает в CornerText значение LOCTEXT("AppearanceCornerText", "BEHAVIOR TREE")
150 Записывает в TitleText значение LOCTEXT("BehaviorTreeGraphLabel", "Behavior Tree")
151 Записывает в RootNodeNoteText значение LOCTEXT("RootLevelNode", "Root-level decorators are only valid and will be executed if this BT is be used\nas static a sub-tree (via \"Run Behavior\"). These decorators will be ignored if\ndynamically injected with \"Run Dynamic Behavior\".")
```

<a id="sym-1005434"></a>

## FBehaviorTreeEditor::~FBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 154 · function

```
FBehaviorTreeEditor::~FBehaviorTreeEditor()
```

AST · строки 154–159

```
156 Вызывает UPackage::PackageSavedWithContextEvent.Remove(OnPackageSavedDelegateHandle)
158 Вызывает Debugger.Reset()
```

<a id="sym-1005435"></a>

## FBehaviorTreeEditor::RefreshBlackboardViewsAssociatedObject

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 161 · function

```
void FBehaviorTreeEditor::RefreshBlackboardViewsAssociatedObject()
```

AST · строки 161–172

```
163 Если (BlackboardView.IsValid())
165   Вызывает BlackboardView->SetObject(GetBlackboardData())
168 Если (BlackboardEditor.IsValid())
170   Вызывает BlackboardEditor->SetObject(GetBlackboardData())
```

<a id="sym-1005436"></a>

## FBehaviorTreeEditor::PostUndo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 174 · function

```
void FBehaviorTreeEditor::PostUndo(bool bSuccess)
```

AST · строки 174–182

```
176 Если (bSuccess)
178   Вызывает RefreshBlackboardViewsAssociatedObject()
181 Вызывает FAIGraphEditor::PostUndo(bSuccess)
```

<a id="sym-1005437"></a>

## FBehaviorTreeEditor::PostRedo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 184 · function

```
void FBehaviorTreeEditor::PostRedo(bool bSuccess)
```

AST · строки 184–192

```
186 Если (bSuccess)
188   Вызывает RefreshBlackboardViewsAssociatedObject()
191 Вызывает FAIGraphEditor::PostRedo(bSuccess)
```

<a id="sym-1005438"></a>

## FBehaviorTreeEditor::NotifyPostChange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 194 · function

```
void FBehaviorTreeEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 194–205

```
196 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
198   Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetFName() == TEXT("BlackboardAsset"))
200     Записывает в BlackboardData значение BehaviorTree->BlackboardAsset
203   Вызывает RefreshBlackboardViewsAssociatedObject()
```

<a id="sym-1005439"></a>

## FBehaviorTreeEditor::RegisterTabSpawners

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 207 · function

```
void FBehaviorTreeEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 207–212

```
209 Вызывает DocumentManager->SetTabManager(InTabManager)
211 Вызывает FWorkflowCentricApplication::RegisterTabSpawners(InTabManager)
```

<a id="sym-1005440"></a>

## FBehaviorTreeEditor::RegisterToolbarTab

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 214 · function

```
void FBehaviorTreeEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-1005441"></a>

## FBehaviorTreeEditor::InitBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 219 · function

```
void FBehaviorTreeEditor::InitBehaviorTreeEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * InObject)
```

AST · строки 219–340

```
221 Объявляет — UBehaviorTree* BehaviorTreeToEdit = Cast<UBehaviorTree>(InObject);
222 Объявляет — UBlackboardData* BlackboardDataToEdit = Cast<UBlackboardData>(InObject);
224 Если (BehaviorTreeToEdit != nullptr)
226   Записывает в BehaviorTree значение BehaviorTreeToEdit
227   Если (BehaviorTree->BlackboardAsset != nullptr)
229     Записывает в BlackboardData значение BehaviorTree->BlackboardAsset
232 Иначе
232   Если (BlackboardDataToEdit != nullptr)
234     Записывает в BlackboardData значение BlackboardDataToEdit
237 Объявляет — TSharedPtr<FBehaviorTreeEditor> ThisPtr(SharedThis(this));
238 Если (!DocumentManager.IsValid())
240   Записывает в DocumentManager значение MakeShareable(new FDocumentTracker)
241   Вызывает DocumentManager->Initialize(ThisPtr)
245   Объявляет — TSharedRef<FDocumentTabFactory> GraphEditorFactory = MakeShareable(new FBTGraphEditorSummoner(ThisPtr, FBTGraphEditorSummoner::FOnCreateGraphEditorWidget::CreateSP(this, &FBehaviorTreeEditor::CreateGraphEditorWidget) ));
250   Записывает в GraphEditorTabFactoryPtr значение GraphEditorFactory
251   Вызывает DocumentManager->RegisterDocumentFactory(GraphEditorFactory)
255 Объявляет — TArray<UObject*> ObjectsToEdit;
256 Если (BehaviorTree != nullptr)
258   Вызывает ObjectsToEdit.Add(BehaviorTree)
260 Если (BlackboardData != nullptr)
262   Вызывает ObjectsToEdit.Add(BlackboardData)
265 Если (!ToolbarBuilder.IsValid())
267   Записывает в ToolbarBuilder значение MakeShareable(new FBehaviorTreeEditorToolbar(SharedThis(this)))
272 Объявляет — const TArray<UObject*>* EditedObjects = GetObjectsCurrentlyBeingEdited();
273 Если (EditedObjects == nullptr || EditedObjects->Num() == 0)
275   Вызывает FGraphEditorCommands::Register()
276   Вызывает FBTCommonCommands::Register()
277   Вызывает FBTDebuggerCommands::Register()
278   Вызывает FBTBlackboardCommands::Register()
280   Объявляет — const bool bCreateDefaultStandaloneMenu = true;
281   Объявляет — const bool bCreateDefaultToolbar = true;
282   Вызывает InitAssetEditor( Mode, InitToolkitHost, FBehaviorTreeEditorModule::BehaviorTreeEditorAppIdentifier, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit )
284   Вызывает BindCommonCommands()
285   Вызывает ExtendMenu()
286   Вызывает CreateInternalWidgets()
288   Записывает в Debugger значение MakeShareable(new FBehaviorTreeDebugger)
289   Вызывает Debugger->Setup(BehaviorTree, SharedThis(this))
290   Вызывает BindDebuggerToolbarCommands()
292   Объявляет — FBehaviorTreeEditorModule& BehaviorTreeEditorModule = FModuleManager::LoadModuleChecked<FBehaviorTreeEditorModule>( "BehaviorTreeEditor" );
293   Вызывает AddMenuExtender(BehaviorTreeEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
294   Вызывает AddToolbarExtender(BehaviorTreeEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
296   Вызывает AddApplicationMode(BehaviorTreeMode, MakeShareable(new FBehaviorTreeEditorApplicationMode(SharedThis(this))))
297   Вызывает AddApplicationMode(BlackboardMode, MakeShareable(new FBlackboardEditorApplicationMode(SharedThis(this))))
299   Записывает в BlackboardView значение SNew(SBehaviorTreeBlackboardView, GetToolkitCommands(), GetBlackboardData()) .OnGetDebugKeyValue(this, &FBehaviorTreeEditor::HandleGetDebugKeyValue) .OnIsDebuggerReady(this, &FBehaviorTreeEditor::IsDebuggerReady) .OnIsDebuggerPaused(this, &FBehaviorTreeEditor::IsDebuggerPaused) .OnGetDebugTimeStamp(this, &FBehaviorTreeEditor::HandleGetDebugTimeStamp) .OnGetDisplayCurrentState(this, &FBehaviorTreeEditor::HandleGetDisplayCurrentState)
306   Записывает в BlackboardEditor значение SNew(SBehaviorTreeBlackboardEditor, GetToolkitCommands(), GetBlackboardData()) .OnEntrySelected(this, &FBehaviorTreeEditor::HandleBlackboardEntrySelected) .OnGetDebugKeyValue(this, &FBehaviorTreeEditor::HandleGetDebugKeyValue) .OnIsDebuggerReady(this, &FBehaviorTreeEditor::IsDebuggerReady) .OnIsDebuggerPaused(this, &FBehaviorTreeEditor::IsDebuggerPaused) .OnGetDebugTimeStamp(this, &FBehaviorTreeEditor::HandleGetDebugTimeStamp) .OnGetDisplayCurrentState(this, &FBehaviorTreeEditor::HandleGetDisplayCurrentState) .OnIsBlackboardModeActive(this, &FBehaviorTreeEditor::HandleIsBlackboardModeActive)
315 Иначе
317   Вызывает check(Debugger.IsValid())
318   Вызывает Debugger->Setup(BehaviorTree, SharedThis(this))
320   Перебор — for (UObject* ObjectToEdit : ObjectsToEdit)
322     Если (!EditedObjects->Contains(ObjectToEdit))
324       Вызывает AddEditingObject(ObjectToEdit)
329 Если (BehaviorTreeToEdit != nullptr)
331   Вызывает SetCurrentMode(BehaviorTreeMode)
333 Иначе
333   Если (BlackboardDataToEdit != nullptr)
335     Вызывает SetCurrentMode(BlackboardMode)
338 Вызывает OnClassListUpdated()
339 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-1005442"></a>

## FBehaviorTreeEditor::RestoreBehaviorTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 342 · function

```
void FBehaviorTreeEditor::RestoreBehaviorTree()
```

AST · строки 342–394

```
345 Объявляет — UBehaviorTreeGraph* MyGraph = Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph);
346 Объявляет — const bool bNewGraph = MyGraph == NULL;
347 Если (MyGraph == NULL)
349   Объявляет — const TSubclassOf<UEdGraphSchema> SchemaClass = GetDefault<UBehaviorTreeGraph>(GraphClass)->Schema;
350   Вызывает check(SchemaClass)
351   Записывает в BehaviorTree->BTGraph значение FBlueprintEditorUtils::CreateNewGraph(BehaviorTree, GraphName, GraphClass, SchemaClass)
352   Записывает в MyGraph значение Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph)
355   Объявляет — const UEdGraphSchema* Schema = MyGraph->GetSchema();
356   Вызывает Schema->CreateDefaultNodesForGraph(*MyGraph)
358   Вызывает MyGraph->OnCreated()
360 Иначе
362   Вызывает MyGraph->OnLoaded()
365 Вызывает MyGraph->Initialize()
367 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(MyGraph);
368 Объявляет — TSharedPtr<SDockTab> DocumentTab = DocumentManager->OpenDocument(Payload, bNewGraph ? FDocumentTracker::OpenNewDocument : FDocumentTracker::RestorePreviousDocument);
370 Если (BehaviorTree->LastEditedDocuments.Num() > 0)
372   Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(DocumentTab->GetContent());
373   Вызывает GraphEditor->SetViewLocation(BehaviorTree->LastEditedDocuments[0].SavedViewOffset, BehaviorTree->LastEditedDocuments[0].SavedZoomAmount)
376 Объявляет — const bool bIncreaseVersionNum = false;
377 Если (bNewGraph)
379   Вызывает MyGraph->UpdateAsset(UBehaviorTreeGraph::ClearDebuggerFlags | UBehaviorTreeGraph::KeepRebuildCounter)
380   Вызывает RefreshBlackboardViewsAssociatedObject()
382 Иначе
384   Вызывает MyGraph->UpdateAsset(UBehaviorTreeGraph::KeepRebuildCounter)
385   Вызывает RefreshDebugger()
388 Объявляет — FAbortDrawHelper EmptyMode;
389 Записывает в bShowDecoratorRangeLower значение false
390 Записывает в bShowDecoratorRangeSelf значение false
391 Записывает в bSelectedNodeIsInjected значение false
392 Записывает в bSelectedNodeIsRootLevel значение false
393 Вызывает MyGraph->UpdateAbortHighlight(EmptyMode, EmptyMode)
```

<a id="sym-1005443"></a>

## FBehaviorTreeEditor::SaveEditedObjectState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 396 · function

```
void FBehaviorTreeEditor::SaveEditedObjectState()
```

AST · строки 396–403

```
399 Вызывает BehaviorTree->LastEditedDocuments.Empty()
402 Вызывает DocumentManager->SaveAllState()
```

<a id="sym-1005444"></a>

## FBehaviorTreeEditor::HandleBlackboardEntrySelected

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 405 · function

```
void FBehaviorTreeEditor::HandleBlackboardEntrySelected(const FBlackboardEntry * BlackboardEntry,bool bIsInherited)
```

AST · строки 405–415

```
408 Объявляет — const bool bForceRefresh = true;
410 Если (ensure(BlackboardDetailsView.IsValid()))
413   Вызывает BlackboardDetailsView->SetObject(GetBlackboardData(), bForceRefresh)
```

<a id="sym-1005445"></a>

## FBehaviorTreeEditor::HandleGetSelectedBlackboardItemIndex

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 417 · function

```
int32 FBehaviorTreeEditor::HandleGetSelectedBlackboardItemIndex(bool & bIsInherited)
```

AST · строки 417–425

```
419 Если (BlackboardEditor.IsValid())
421   Возвращает BlackboardEditor->GetSelectedEntryIndex(bIsInherited)
424 Возвращает INDEX_NONE
```

<a id="sym-1005446"></a>

## FBehaviorTreeEditor::HandleGetDebugKeyValue

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 427 · function

```
FText FBehaviorTreeEditor::HandleGetDebugKeyValue(const FName & InKeyName,bool bUseCurrentState) const
```

AST · строки 427–435

```
429 Если (IsDebuggerReady())
431   Возвращает Debugger->FindValueForKey(InKeyName, bUseCurrentState)
434 Возвращает FText()
```

<a id="sym-1005447"></a>

## FBehaviorTreeEditor::HandleGetDebugTimeStamp

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 437 · function

```
double FBehaviorTreeEditor::HandleGetDebugTimeStamp(bool bUseCurrentState) const
```

AST · строки 437–445

```
439 Если (IsDebuggerReady())
441   Возвращает Debugger->GetTimeStamp(bUseCurrentState)
444 Возвращает 0.0f
```

<a id="sym-1005448"></a>

## FBehaviorTreeEditor::HandleDebuggedBlackboardChanged

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 447 · function

```
void FBehaviorTreeEditor::HandleDebuggedBlackboardChanged(UBlackboardData * InBlackboardData)
```

Передаёт управление RefreshBlackboardViewsAssociatedObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает RefreshBlackboardViewsAssociatedObject()
```

<a id="sym-1005449"></a>

## FBehaviorTreeEditor::HandleGetDisplayCurrentState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 452 · function

```
bool FBehaviorTreeEditor::HandleGetDisplayCurrentState() const
```

AST · строки 452–460

```
454 Если (IsDebuggerReady())
456   Возвращает Debugger->IsShowingCurrentState()
459 Возвращает false
```

<a id="sym-1005450"></a>

## FBehaviorTreeEditor::HandleIsBlackboardModeActive

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 462 · function

```
bool FBehaviorTreeEditor::HandleIsBlackboardModeActive() const
```

AST · строки 462–465

```
464 Возвращает GetCurrentMode() == BlackboardMode
```

<a id="sym-1005451"></a>

## FBehaviorTreeEditor::GetBlackboardSelectionInfo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 467 · function

```
void FBehaviorTreeEditor::GetBlackboardSelectionInfo(int32 & OutSelectionIndex,bool & bOutIsInherited) const
```

AST · строки 467–471

```
469 Записывает в OutSelectionIndex значение CurrentBlackboardEntryIndex
470 Записывает в bOutIsInherited значение bIsCurrentBlackboardEntryInherited
```

<a id="sym-1005452"></a>

## FBehaviorTreeEditor::IsDebuggerReady

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 473 · function

```
bool FBehaviorTreeEditor::IsDebuggerReady() const
```

AST · строки 473–476

```
475 Возвращает Debugger.IsValid() && Debugger->IsDebuggerReady()
```

<a id="sym-1005453"></a>

## FBehaviorTreeEditor::IsDebuggerPaused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 478 · function

```
bool FBehaviorTreeEditor::IsDebuggerPaused() const
```

AST · строки 478–481

```
480 Возвращает IsDebuggerReady() && GUnrealEd->PlayWorld && GUnrealEd->PlayWorld->bDebugPauseExecution
```

<a id="sym-1005454"></a>

## FBehaviorTreeEditor::CanEditWithDebuggerActive

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 483 · function

```
bool FBehaviorTreeEditor::CanEditWithDebuggerActive() const
```

AST · строки 483–491

```
485 Если (Debugger.IsValid())
487   Возвращает !Debugger->IsDebuggerReady()
490 Возвращает true
```

<a id="sym-1005455"></a>

## FBehaviorTreeEditor::GetDebuggerDetailsVisibility

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 493 · function

```
EVisibility FBehaviorTreeEditor::GetDebuggerDetailsVisibility() const
```

AST · строки 493–496

```
495 Возвращает Debugger.IsValid() && Debugger->IsDebuggerRunning() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005456"></a>

## FBehaviorTreeEditor::GetRangeLowerVisibility

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 498 · function

```
EVisibility FBehaviorTreeEditor::GetRangeLowerVisibility() const
```

AST · строки 498–501

```
500 Возвращает FBehaviorTreeDebugger::IsPIENotSimulating() && bShowDecoratorRangeLower ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005457"></a>

## FBehaviorTreeEditor::GetRangeSelfVisibility

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 503 · function

```
EVisibility FBehaviorTreeEditor::GetRangeSelfVisibility() const
```

AST · строки 503–506

```
505 Возвращает FBehaviorTreeDebugger::IsPIENotSimulating() && bShowDecoratorRangeSelf ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005458"></a>

## FBehaviorTreeEditor::GetInjectedNodeVisibility

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 508 · function

```
EVisibility FBehaviorTreeEditor::GetInjectedNodeVisibility() const
```

AST · строки 508–511

```
510 Возвращает FBehaviorTreeDebugger::IsPIENotSimulating() && bSelectedNodeIsInjected ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005459"></a>

## FBehaviorTreeEditor::GetRootLevelNodeVisibility

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 513 · function

```
EVisibility FBehaviorTreeEditor::GetRootLevelNodeVisibility() const
```

AST · строки 513–516

```
515 Возвращает FBehaviorTreeDebugger::IsPIENotSimulating() && bSelectedNodeIsRootLevel ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005460"></a>

## FBehaviorTreeEditor::GetGraphAppearance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 518 · function

```
FGraphAppearanceInfo FBehaviorTreeEditor::GetGraphAppearance() const
```

AST · строки 518–543

```
520 Объявляет — FGraphAppearanceInfo AppearanceInfo;
521 Записывает в AppearanceInfo.CornerText значение CornerText
523 Объявляет — const int32 StepIdx = Debugger.IsValid() ? Debugger->GetShownStateIndex() : 0;
524 Если (Debugger.IsValid() && !Debugger->IsDebuggerRunning())
526   Записывает в AppearanceInfo.PIENotifyText значение LOCTEXT("InactiveLabel", "INACTIVE")
528 Иначе
528   Если (StepIdx)
530     Записывает в AppearanceInfo.PIENotifyText значение FText::Format(LOCTEXT("StepsBackLabelFmt", "STEPS BACK: {0}"), FText::AsNumber(StepIdx))
532   Иначе
532     Если (FBehaviorTreeDebugger::IsPlaySessionPaused())
534       Записывает в AppearanceInfo.PIENotifyText значение LOCTEXT("PausedLabel", "PAUSED")
537 Если (Debugger.IsValid() && Debugger->IsBehaviorExecutionPaused())
539   Записывает в AppearanceInfo.WarningText значение LOCTEXT("BehaviorExecutionPausedLabel", "BEHAVIOR EXECUTION PAUSED")
542 Возвращает AppearanceInfo
```

<a id="sym-1005461"></a>

## FBehaviorTreeEditor::GetToolkitFName

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 545 · function

```
FName FBehaviorTreeEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "Behavior Tree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–548

```
547 Возвращает FName("Behavior Tree")
```

<a id="sym-1005462"></a>

## FBehaviorTreeEditor::GetBaseToolkitName

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 550 · function

```
FText FBehaviorTreeEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "BehaviorTree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает LOCTEXT("AppLabel", "BehaviorTree")
```

<a id="sym-1005463"></a>

## FBehaviorTreeEditor::GetWorldCentricTabPrefix

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 555 · function

```
FString FBehaviorTreeEditor::GetWorldCentricTabPrefix() const
```

AST · строки 555–558

```
557 Возвращает LOCTEXT("WorldCentricTabPrefix", "BehaviorTree ").ToString()
```

<a id="sym-1005464"></a>

## FBehaviorTreeEditor::GetWorldCentricTabColorScale

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 561 · function

```
FLinearColor FBehaviorTreeEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-1005465"></a>

## FBehaviorTreeEditor::CreateGraphEditorWidget

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 568 · function

```
TSharedRef<SGraphEditor> FBehaviorTreeEditor::CreateGraphEditorWidget(UEdGraph * InGraph)
```

AST · строки 568–655

```
570 Вызывает check(InGraph != NULL)
572 Если (!GraphEditorCommands.IsValid())
574   Вызывает CreateCommandList()
576   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().RemoveExecutionPin, FExecuteAction::CreateSP( this, &FBehaviorTreeEditor::OnRemoveInputPin ), FCanExecuteAction::CreateSP( this, &FBehaviorTreeEditor::CanRemoveInputPin ) )
581   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AddExecutionPin, FExecuteAction::CreateSP( this, &FBehaviorTreeEditor::OnAddInputPin ), FCanExecuteAction::CreateSP( this, &FBehaviorTreeEditor::CanAddInputPin ) )
587   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().AddBreakpoint, FExecuteAction::CreateSP( this, &FBehaviorTreeEditor::OnAddBreakpoint ), FCanExecuteAction::CreateSP( this, &FBehaviorTreeEditor::CanAddBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBehaviorTreeEditor::CanAddBreakpoint ) )
594   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().RemoveBreakpoint, FExecuteAction::CreateSP( this, &FBehaviorTreeEditor::OnRemoveBreakpoint ), FCanExecuteAction::CreateSP( this, &FBehaviorTreeEditor::CanRemoveBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBehaviorTreeEditor::CanRemoveBreakpoint ) )
601   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().EnableBreakpoint, FExecuteAction::CreateSP( this, &FBehaviorTreeEditor::OnEnableBreakpoint ), FCanExecuteAction::CreateSP( this, &FBehaviorTreeEditor::CanEnableBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBehaviorTreeEditor::CanEnableBreakpoint ) )
608   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().DisableBreakpoint, FExecuteAction::CreateSP( this, &FBehaviorTreeEditor::OnDisableBreakpoint ), FCanExecuteAction::CreateSP( this, &FBehaviorTreeEditor::CanDisableBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBehaviorTreeEditor::CanDisableBreakpoint ) )
615   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().ToggleBreakpoint, FExecuteAction::CreateSP( this, &FBehaviorTreeEditor::OnToggleBreakpoint ), FCanExecuteAction::CreateSP( this, &FBehaviorTreeEditor::CanToggleBreakpoint ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FBehaviorTreeEditor::CanToggleBreakpoint ) )
623 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
624 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FBehaviorTreeEditor::OnSelectedNodesChanged)
625 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FBehaviorTreeEditor::OnNodeDoubleClicked)
626 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FBehaviorTreeEditor::OnNodeTitleCommitted)
629 Объявляет — TSharedRef<SWidget> TitleBarWidget = SNew(SBorder) .BorderImage( FAppStyle::GetBrush( TEXT("Graph.TitleBackground") ) ) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Text(TitleText) .TextStyle( FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText") ) ] ];
646 Объявляет — const bool bGraphIsEditable = InGraph->bEditable;
647 Возвращает SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(this, &FBehaviorTreeEditor::InEditingMode, bGraphIsEditable) .Appearance(this, &FBehaviorTreeEditor::GetGraphAppearance) .TitleBar(TitleBarWidget) .GraphToEdit(InGraph) .GraphEvents(InEvents) .AutoExpandActionMenu(true)
```

<a id="sym-1005466"></a>

## FBehaviorTreeEditor::InEditingMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 657 · function

```
bool FBehaviorTreeEditor::InEditingMode(bool bGraphIsEditable) const
```

AST · строки 657–660

```
659 Возвращает bGraphIsEditable && FBehaviorTreeDebugger::IsPIENotSimulating()
```

<a id="sym-1005467"></a>

## FBehaviorTreeEditor::SpawnSearch

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 662 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::SpawnSearch()
```

AST · строки 662–666

```
664 Записывает в FindResults значение SNew(SFindInBT, SharedThis(this))
665 Возвращает FindResults.ToSharedRef()
```

<a id="sym-1005468"></a>

## FBehaviorTreeEditor::SpawnProperties

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 668 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::SpawnProperties()
```

AST · строки 668–741

```
670 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Fill) [ DetailsView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 5.0f) [ SNew(SBorder) .BorderBackgroundColor(BehaviorTreeColors::NodeBody::InjectedSubNode) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .Visibility(this, &FBehaviorTreeEditor::GetInjectedNodeVisibility) .Padding(FMargin(5.0f)) [ SNew(STextBlock) .Text(LOCTEXT("InjectedNode", "Node is injected by subtree and can't be edited")) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 5.0f) [ SNew(SBorder) .BorderBackgroundColor(BehaviorTreeColors::NodeBody::InjectedSubNode) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .Visibility(this, &FBehaviorTreeEditor::GetRootLevelNodeVisibility) .Padding(FMargin(5.0f)) [ SNew(STextBlock) .Text(RootNodeNoteText) ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 5.0f) [ SNew(SBorder) .BorderBackgroundColor(BehaviorTreeColors::NodeBorder::HighlightAbortRange0) .BorderImage( FAppStyle::GetBrush( "Graph.StateNode.Body" ) ) .Visibility(this, &FBehaviorTreeEditor::GetRangeLowerVisibility) .Padding(FMargin(5.0f)) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AbortModeHighlight", "Nodes aborted by mode: {0}"), LOCTEXT("AbortPriorityLower", "Lower Priority"))) ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .Padding(0.0f, 5.0f) [ SNew(SBorder) .BorderBackgroundColor(BehaviorTreeColors::NodeBorder::HighlightAbortRange1) .BorderImage( FAppStyle::GetBrush( "Graph.StateNode.Body" ) ) .Visibility(this, &FBehaviorTreeEditor::GetRangeSelfVisibility) .Padding(FMargin(5.0f)) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AbortModeHighlight", "Nodes aborted by mode: {0}"), LOCTEXT("AbortPrioritySelf", "Self"))) ] ] ]
```

<a id="sym-1005469"></a>

## FBehaviorTreeEditor::SpawnBlackboardView

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 743 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::SpawnBlackboardView()
```

Возвращает результат BlackboardView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает BlackboardView.ToSharedRef()
```

<a id="sym-1005470"></a>

## FBehaviorTreeEditor::SpawnBlackboardEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 748 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::SpawnBlackboardEditor()
```

Возвращает результат BlackboardEditor.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает BlackboardEditor.ToSharedRef()
```

<a id="sym-1005471"></a>

## FBehaviorTreeEditor::SpawnBlackboardDetails

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 753 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::SpawnBlackboardDetails()
```

AST · строки 753–776

```
755 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
756 Объявляет — FDetailsViewArgs DetailsViewArgs;
757 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
758 Записывает в DetailsViewArgs.bHideSelectionTip значение true
759 Записывает в DetailsViewArgs.NotifyHook значение this
760 Записывает в BlackboardDetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
762 Объявляет — UBlackboardData* BBData = GetBlackboardData();
763 Объявляет — FOnGetSelectedBlackboardItemIndex OnGetSelectedBlackboardItemIndex = FOnGetSelectedBlackboardItemIndex::CreateSP(this, &FBehaviorTreeEditor::HandleGetSelectedBlackboardItemIndex);
764 Объявляет — FOnGetDetailCustomizationInstance LayoutVariableDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FBlackboardDataDetails::MakeInstance, OnGetSelectedBlackboardItemIndex, BBData);
765 Вызывает BlackboardDetailsView->RegisterInstancedCustomPropertyLayout(UBlackboardData::StaticClass(), LayoutVariableDetails)
767 Если (BBData)
769   Вызывает BBData->UpdateDeprecatedKeys()
772 Вызывает BlackboardDetailsView->SetObject(BBData)
773 Вызывает BlackboardDetailsView->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FBehaviorTreeEditor::CanEditWithDebuggerActive)))
775 Возвращает BlackboardDetailsView.ToSharedRef()
```

<a id="sym-1005472"></a>

## FBehaviorTreeEditor::OnSelectedNodesChanged

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 778 · function

```
void FBehaviorTreeEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 778–831

```
780 Объявляет — BehaviorTreeEditorUtils::FPropertySelectionInfo SelectionInfo;
781 Объявляет — TArray<UObject*> Selection = BehaviorTreeEditorUtils::GetSelectionForPropertyEditor(NewSelection, SelectionInfo);
783 Объявляет — UBehaviorTreeGraph* MyGraph = Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph);
784 Объявляет — FAbortDrawHelper Mode0, Mode1;
785 Записывает в bShowDecoratorRangeLower значение false
786 Записывает в bShowDecoratorRangeSelf значение false
787 Записывает в bForceDisablePropertyEdit значение SelectionInfo.bInjectedNode
788 Записывает в bSelectedNodeIsInjected значение SelectionInfo.bInjectedNode
789 Записывает в bSelectedNodeIsRootLevel значение SelectionInfo.bRootLevelNode
791 Если (Selection.Num() == 1)
793   Если (DetailsView.IsValid())
795     Вызывает DetailsView->SetObjects(Selection)
798   Если (SelectionInfo.FoundDecorator)
800     Вызывает GetAbortModePreview(SelectionInfo.FoundDecorator, Mode0, Mode1)
802   Иначе
802     Если (SelectionInfo.FoundGraphNode_CompDecorator)
804       Вызывает GetAbortModePreview(SelectionInfo.FoundGraphNode_CompDecorator, Mode0, Mode1)
807 Иначе
807   Если (DetailsView.IsValid())
809     Если (Selection.Num() == 0)
812       Объявляет — UBehaviorTreeGraphNode* RootNode = nullptr;
813       Перебор — for (const auto& Node : MyGraph->Nodes)
815         Записывает в RootNode значение Cast<UBehaviorTreeGraphNode_Root>(Node)
816         Если (RootNode != nullptr)
818           Выходит из ближайшего цикла или switch — break;
822       Вызывает DetailsView->SetObject(RootNode)
824     Иначе
826       Вызывает DetailsView->SetObject(nullptr)
830 Вызывает MyGraph->UpdateAbortHighlight(Mode0, Mode1)
```

<a id="sym-1005473"></a>

## GetMaxAllowedRange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 833 · function

```
uint16 GetMaxAllowedRange(const class UBTDecorator * DecoratorOb)
```

AST · строки 833–850

```
835 Объявляет — uint16 MaxRange = MAX_uint16;
837 Объявляет — UBTCompositeNode* TestParent = DecoratorOb->GetParentNode();
838 Цикл с условием — while (TestParent)
840   Если (TestParent->IsApplyingDecoratorScope())
842     Записывает в MaxRange значение TestParent->GetLastExecutionIndex()
843     Выходит из ближайшего цикла или switch — break;
846   Записывает в TestParent значение TestParent->GetParentNode()
849 Возвращает MaxRange
```

<a id="sym-1005474"></a>

## FillAbortPreview_LowerPriority

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 852 · function

```
void FillAbortPreview_LowerPriority(const class UBTDecorator * DecoratorOb,const UBTCompositeNode * DecoratorParent,FAbortDrawHelper & Mode)
```

AST · строки 852–860

```
854 Объявляет — const uint16 MaxRange = GetMaxAllowedRange(DecoratorOb);
856 Записывает в Mode.AbortStart значение DecoratorParent->GetChildExecutionIndex(DecoratorOb->GetChildIndex() + 1)
857 Записывает в Mode.AbortEnd значение MaxRange
858 Записывает в Mode.SearchStart значение DecoratorParent->GetExecutionIndex()
859 Записывает в Mode.SearchEnd значение MaxRange
```

<a id="sym-1005475"></a>

## FillAbortPreview_Self

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 862 · function

```
void FillAbortPreview_Self(const class UBTDecorator * DecoratorOb,const UBTCompositeNode * DecoratorParent,FAbortDrawHelper & Mode)
```

AST · строки 862–870

```
864 Объявляет — const uint16 MaxRange = GetMaxAllowedRange(DecoratorOb);
866 Записывает в Mode.AbortStart значение DecoratorOb->GetExecutionIndex()
867 Записывает в Mode.AbortEnd значение DecoratorParent->GetChildExecutionIndex(DecoratorOb->GetChildIndex() + 1) - 1
868 Записывает в Mode.SearchStart значение DecoratorParent->GetChildExecutionIndex(DecoratorOb->GetChildIndex() + 1)
869 Записывает в Mode.SearchEnd значение MaxRange
```

<a id="sym-1005476"></a>

## FBehaviorTreeEditor::GetAbortModePreview

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 872 · function

```
void FBehaviorTreeEditor::GetAbortModePreview(const class UBehaviorTreeGraphNode_CompositeDecorator * Node,struct FAbortDrawHelper & Mode0,struct FAbortDrawHelper & Mode1)
```

AST · строки 872–912

```
874 Записывает в Mode0.SearchStart значение MAX_uint16
875 Записывает в Mode0.AbortStart значение MAX_uint16
876 Записывает в Mode1.SearchStart значение MAX_uint16
877 Записывает в Mode1.AbortStart значение MAX_uint16
879 Объявляет — TArray<UBTDecorator*> Decorators;
880 Объявляет — TArray<FBTDecoratorLogic> Operations;
881 Вызывает Node->CollectDecoratorData(Decorators, Operations)
883 Объявляет — int32 LowerPriIdx = INDEX_NONE;
884 Объявляет — int32 SelfIdx = INDEX_NONE;
886 Цикл — for (int32 i = 0; i < Decorators.Num(); i++)
888   Объявляет — EBTFlowAbortMode::Type FlowAbort = Decorators[i]->GetParentNode() ? Decorators[i]->GetFlowAbortMode() : EBTFlowAbortMode::None;
890   Если (FlowAbort == EBTFlowAbortMode::LowerPriority || FlowAbort == EBTFlowAbortMode::Both)
892     Записывает в LowerPriIdx значение i
895   Если (FlowAbort == EBTFlowAbortMode::Self || FlowAbort == EBTFlowAbortMode::Both)
897     Записывает в SelfIdx значение i
901 Если (Decorators.IsValidIndex(LowerPriIdx))
903   Вызывает FillAbortPreview_LowerPriority(Decorators[LowerPriIdx], Decorators[LowerPriIdx]->GetParentNode(), Mode0)
904   Записывает в bShowDecoratorRangeLower значение true
907 Если (Decorators.IsValidIndex(SelfIdx))
909   Вызывает FillAbortPreview_Self(Decorators[SelfIdx], Decorators[SelfIdx]->GetParentNode(), Mode1)
910   Записывает в bShowDecoratorRangeSelf значение true
```

<a id="sym-1005477"></a>

## FBehaviorTreeEditor::GetAbortModePreview

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 914 · function

```
void FBehaviorTreeEditor::GetAbortModePreview(const class UBTDecorator * DecoratorOb,FAbortDrawHelper & Mode0,FAbortDrawHelper & Mode1)
```

AST · строки 914–946

```
916 Объявляет — const UBTCompositeNode* DecoratorParent = DecoratorOb ? DecoratorOb->GetParentNode() : NULL;
917 Объявляет — EBTFlowAbortMode::Type FlowAbort = DecoratorParent ? DecoratorOb->GetFlowAbortMode() : EBTFlowAbortMode::None;
919 Записывает в Mode0.SearchStart значение MAX_uint16
920 Записывает в Mode0.AbortStart значение MAX_uint16
921 Записывает в Mode1.SearchStart значение MAX_uint16
922 Записывает в Mode1.AbortStart значение MAX_uint16
924 Выбор ветви — switch (FlowAbort)
926   Ветка EBTFlowAbortMode::LowerPriority
927     Вызывает FillAbortPreview_LowerPriority(DecoratorOb, DecoratorParent, Mode0)
928     Записывает в bShowDecoratorRangeLower значение true
929     Выходит из ближайшего цикла или switch — break;
931   Ветка EBTFlowAbortMode::Self
932     Вызывает FillAbortPreview_Self(DecoratorOb, DecoratorParent, Mode1)
933     Записывает в bShowDecoratorRangeSelf значение true
934     Выходит из ближайшего цикла или switch — break;
936   Ветка EBTFlowAbortMode::Both
937     Вызывает FillAbortPreview_LowerPriority(DecoratorOb, DecoratorParent, Mode0)
938     Вызывает FillAbortPreview_Self(DecoratorOb, DecoratorParent, Mode1)
939     Записывает в bShowDecoratorRangeLower значение true
940     Записывает в bShowDecoratorRangeSelf значение true
941     Выходит из ближайшего цикла или switch — break;
943   Ветка default
944     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005478"></a>

## FBehaviorTreeEditor::CreateInternalWidgets

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 948 · function

```
void FBehaviorTreeEditor::CreateInternalWidgets()
```

AST · строки 948–959

```
950 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
951 Объявляет — FDetailsViewArgs DetailsViewArgs;
952 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
953 Записывает в DetailsViewArgs.NotifyHook значение this
954 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
955 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
956 Вызывает DetailsView->SetObject( NULL )
957 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &FBehaviorTreeEditor::IsPropertyEditable))
958 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FBehaviorTreeEditor::OnFinishedChangingProperties)
```

<a id="sym-1005479"></a>

## FBehaviorTreeEditor::ExtendMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 961 · function

```
void FBehaviorTreeEditor::ExtendMenu()
```

AST · строки 961–985

```
963 Операция — struct Local { static void FillEditMenu(FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("EditSearch", LOCTEXT("EditMenu_SearchHeading", "Search")); { MenuBuilder.AddMenuEntry(FBTCommonCommands::Get().SearchBT); } MenuBuilder.EndSection(); } }
975 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShareable(new FExtender);
978 Вызывает MenuExtender->AddMenuExtension( "EditHistory", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic(&Local::FillEditMenu))
984 Вызывает AddMenuExtender(MenuExtender)
```

<a id="sym-1005480"></a>

## FBehaviorTreeEditor::ExtendMenu::Local::FillEditMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 965 · function

```
void FBehaviorTreeEditor::ExtendMenu::Local::FillEditMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 965–972

```
967 Вызывает MenuBuilder.BeginSection("EditSearch", LOCTEXT("EditMenu_SearchHeading", "Search"))
969 Вызывает MenuBuilder.AddMenuEntry(FBTCommonCommands::Get().SearchBT)
971 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1005481"></a>

## FBehaviorTreeEditor::BindCommonCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 987 · function

```
void FBehaviorTreeEditor::BindCommonCommands()
```

AST · строки 987–998

```
989 Вызывает ToolkitCommands->MapAction(FBTCommonCommands::Get().SearchBT, FExecuteAction::CreateSP(this, &FBehaviorTreeEditor::SearchTree), FCanExecuteAction::CreateSP(this, &FBehaviorTreeEditor::CanSearchTree) )
994 Вызывает ToolkitCommands->MapAction(FBTCommonCommands::Get().NewBlackboard, FExecuteAction::CreateSP(this, &FBehaviorTreeEditor::CreateNewBlackboard), FCanExecuteAction::CreateSP(this, &FBehaviorTreeEditor::CanCreateNewBlackboard) )
```

<a id="sym-1005482"></a>

## FBehaviorTreeEditor::SearchTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1000 · function

```
void FBehaviorTreeEditor::SearchTree()
```

AST · строки 1000–1004

```
1002 Вызывает TabManager->TryInvokeTab(FBehaviorTreeEditorTabs::SearchID)
1003 Вызывает FindResults->FocusForUse()
```

<a id="sym-1005483"></a>

## FBehaviorTreeEditor::CanSearchTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1006 · function

```
bool FBehaviorTreeEditor::CanSearchTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1006–1009

```
1008 Возвращает true
```

<a id="sym-1005484"></a>

## FBehaviorTreeEditor::OnGetDebuggerActorsMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1011 · function

```
TSharedRef<class SWidget> FBehaviorTreeEditor::OnGetDebuggerActorsMenu()
```

AST · строки 1011–1045

```
1013 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
1015 Если (Debugger.IsValid())
1017   Объявляет — TArray<UBehaviorTreeComponent*> MatchingInstances;
1018   Вызывает Debugger->GetMatchingInstances(MatchingInstances)
1021   Цикл — for (int32 i = 0; i < MatchingInstances.Num(); i++)
1023     Если (MatchingInstances[i])
1025       Объявляет — const FText ActorDesc = FText::FromString(Debugger->DescribeInstance(*MatchingInstances[i]));
1026       Объявляет — TWeakObjectPtr<UBehaviorTreeComponent> InstancePtr = MatchingInstances[i];
1028       Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FBehaviorTreeEditor::OnDebuggerActorSelected, InstancePtr));
1029       Вызывает MenuBuilder.AddMenuEntry(ActorDesc, TAttribute<FText>(), FSlateIcon(), ItemAction)
1034   Если (MatchingInstances.Num() == 0)
1036     Объявляет — const FText ActorDesc = LOCTEXT("NoMatchForDebug","Can't find matching actors");
1037     Объявляет — TWeakObjectPtr<UBehaviorTreeComponent> InstancePtr;
1039     Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FBehaviorTreeEditor::OnDebuggerActorSelected, InstancePtr));
1040     Вызывает MenuBuilder.AddMenuEntry(ActorDesc, TAttribute<FText>(), FSlateIcon(), ItemAction)
1044 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1005485"></a>

## FBehaviorTreeEditor::OnDebuggerActorSelected

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1047 · function

```
void FBehaviorTreeEditor::OnDebuggerActorSelected(TWeakObjectPtr<UBehaviorTreeComponent> InstanceToDebug)
```

AST · строки 1047–1053

```
1049 Если (Debugger.IsValid())
1051   Вызывает Debugger->OnInstanceSelectedInDropdown(InstanceToDebug.Get())
```

<a id="sym-1005486"></a>

## FBehaviorTreeEditor::GetDebuggerActorDesc

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1055 · function

```
FText FBehaviorTreeEditor::GetDebuggerActorDesc() const
```

AST · строки 1055–1058

```
1057 Возвращает Debugger.IsValid() ? FText::FromString(Debugger->GetDebuggedInstanceDesc()) : FText::GetEmpty()
```

<a id="sym-1005487"></a>

## FBehaviorTreeEditor::BindDebuggerToolbarCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1060 · function

```
void FBehaviorTreeEditor::BindDebuggerToolbarCommands()
```

AST · строки 1060–1117

```
1062 Объявляет — const FBTDebuggerCommands& Commands = FBTDebuggerCommands::Get();
1063 Объявляет — TSharedRef<FBehaviorTreeDebugger> DebuggerOb = Debugger.ToSharedRef();
1065 Вызывает ToolkitCommands->MapAction( Commands.BackOver, FExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::StepBackOver), FCanExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::CanStepBackOver))
1070 Вызывает ToolkitCommands->MapAction( Commands.BackInto, FExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::StepBackInto), FCanExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::CanStepBackInto))
1075 Вызывает ToolkitCommands->MapAction( Commands.ForwardInto, FExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::StepForwardInto), FCanExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::CanStepForwardInto))
1080 Вызывает ToolkitCommands->MapAction( Commands.ForwardOver, FExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::StepForwardOver), FCanExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::CanStepForwardOver))
1085 Вызывает ToolkitCommands->MapAction( Commands.StepOut, FExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::StepOut), FCanExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::CanStepOut))
1090 Вызывает ToolkitCommands->MapAction( Commands.OpenParentTree, FExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::OpenParentTree), FCanExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::CanOpenParentTree))
1095 Вызывает ToolkitCommands->MapAction( Commands.OpenSubtree, FExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::OpenSubtree), FCanExecuteAction::CreateSP(DebuggerOb, &FBehaviorTreeDebugger::CanOpenSubtree))
1100 Вызывает ToolkitCommands->MapAction( Commands.PausePlaySession, FExecuteAction::CreateStatic(&FBehaviorTreeDebugger::PausePlaySession), FCanExecuteAction::CreateStatic(&FBehaviorTreeDebugger::IsPlaySessionRunning), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FBehaviorTreeDebugger::IsPlaySessionRunning))
1107 Вызывает ToolkitCommands->MapAction( Commands.ResumePlaySession, FExecuteAction::CreateStatic(&FBehaviorTreeDebugger::ResumePlaySession), FCanExecuteAction::CreateStatic(&FBehaviorTreeDebugger::IsPlaySessionPaused), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FBehaviorTreeDebugger::IsPlaySessionPaused))
1114 Вызывает ToolkitCommands->MapAction( Commands.StopPlaySession, FExecuteAction::CreateStatic(&FBehaviorTreeDebugger::StopPlaySession))
```

<a id="sym-1005488"></a>

## FBehaviorTreeEditor::IsPropertyEditable

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1119 · function

```
bool FBehaviorTreeEditor::IsPropertyEditable() const
```

AST · строки 1119–1128

```
1121 Если (FBehaviorTreeDebugger::IsPIESimulating() || bForceDisablePropertyEdit)
1123   Возвращает false
1126 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = UpdateGraphEdPtr.Pin();
1127 Возвращает FocusedGraphEd.IsValid() && FocusedGraphEd->GetCurrentGraph() && FocusedGraphEd->GetCurrentGraph()->bEditable
```

<a id="sym-1005489"></a>

## FBehaviorTreeEditor::OnFinishedChangingProperties

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1130 · function

```
void FBehaviorTreeEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1130–1183

```
1132 Если (FocusedGraphOwner.IsValid())
1134   Вызывает FocusedGraphOwner->OnInnerGraphChanged()
1138 Если (PropertyChangedEvent.Property)
1140   Если (PropertyChangedEvent.Property->GetFName() == TEXT("FlowAbortMode"))
1142     Записывает в bShowDecoratorRangeLower значение false
1143     Записывает в bShowDecoratorRangeSelf значение false
1145     Объявляет — FGraphPanelSelectionSet CurrentSelection = GetSelectedNodes();
1146     Если (CurrentSelection.Num() == 1)
1148       Цикл — for (FGraphPanelSelectionSet::TConstIterator It(CurrentSelection); It; ++It)
1150         Объявляет — UBehaviorTreeGraphNode_Decorator* DecoratorNode = Cast<UBehaviorTreeGraphNode_Decorator>(*It);
1151         Если (DecoratorNode)
1153           Объявляет — FAbortDrawHelper Mode0, Mode1;
1154           Вызывает GetAbortModePreview(Cast<UBTDecorator>(DecoratorNode->NodeInstance), Mode0, Mode1)
1156           Объявляет — UBehaviorTreeGraph* MyGraph = Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph);
1157           Вызывает MyGraph->UpdateAbortHighlight(Mode0, Mode1)
1162   Иначе
1162     Если (PropertyChangedEvent.Property->GetFName() == TEXT("BlackboardAsset"))
1164       Если (BlackboardView.IsValid())
1166         Вызывает BlackboardView->SetObject(GetBlackboardData())
1171 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == TEXT("BehaviorAsset"))
1173   Объявляет — UBehaviorTreeGraph* MyGraph = Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph);
1174   Вызывает MyGraph->UpdateInjectedNodes()
1175   Вызывает MyGraph->UpdateAsset(UBehaviorTreeGraph::ClearDebuggerFlags)
1178 Объявляет — const TSharedPtr<SGraphEditor> FocusedGraphEd = UpdateGraphEdPtr.Pin();
1179 Если (FocusedGraphEd.IsValid() && FocusedGraphEd->GetCurrentGraph())
1181   Вызывает FocusedGraphEd->GetCurrentGraph()->GetSchema()->ForceVisualizationCacheClear()
```

<a id="sym-1005490"></a>

## FBehaviorTreeEditor::OnPackageSaved

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1185 · function

```
void FBehaviorTreeEditor::OnPackageSaved(const FString & PackageFileName,UPackage * Package,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 1185–1196

```
1187 Объявляет — UBehaviorTreeGraph* MyGraph = BehaviorTree ? Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph) : NULL;
1188 Если (MyGraph)
1190   Объявляет — const bool bUpdated = MyGraph->UpdateInjectedNodes();
1191   Если (bUpdated)
1193     Вызывает MyGraph->UpdateAsset(UBehaviorTreeGraph::ClearDebuggerFlags)
```

<a id="sym-1005491"></a>

## FBehaviorTreeEditor::OnClassListUpdated

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1198 · function

```
void FBehaviorTreeEditor::OnClassListUpdated()
```

AST · строки 1198–1209

```
1200 Вызывает FAIGraphEditor::OnClassListUpdated()
1202 Объявляет — const int32 NumTaskBP = FGraphNodeClassHelper::GetObservedBlueprintClassCount(UBTTask_BlueprintBase::StaticClass());
1203 Объявляет — const int32 NumDecoratorBP = FGraphNodeClassHelper::GetObservedBlueprintClassCount(UBTDecorator_BlueprintBase::StaticClass());
1204 Объявляет — const int32 NumServiceBP = FGraphNodeClassHelper::GetObservedBlueprintClassCount(UBTService_BlueprintBase::StaticClass());
1206 Записывает в bHasMultipleTaskBP значение NumTaskBP > 1
1207 Записывает в bHasMultipleDecoratorBP значение NumDecoratorBP > 1
1208 Записывает в bHasMultipleServiceBP значение NumServiceBP > 1
```

<a id="sym-1005492"></a>

## FBehaviorTreeEditor::OnNodeDoubleClicked

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1211 · function

```
void FBehaviorTreeEditor::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

AST · строки 1211–1286

```
1213 Объявляет — UBehaviorTreeGraphNode* MyNode = Cast<UBehaviorTreeGraphNode>(Node);
1214 Если (MyNode && MyNode->bInjectedNode)
1216   Объявляет — UBTTask_RunBehavior* SubtreeTask = MyNode->ParentNode ? Cast<UBTTask_RunBehavior>(MyNode->ParentNode->NodeInstance) : NULL;
1217   Если (SubtreeTask && SubtreeTask->GetSubtreeAsset())
1219     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SubtreeTask->GetSubtreeAsset())
1221     Объявляет — IBehaviorTreeEditor* ChildNodeEditor = static_cast<IBehaviorTreeEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(SubtreeTask->GetSubtreeAsset(), true));
1222     Если (ChildNodeEditor)
1224       Вызывает ChildNodeEditor->InitializeDebuggerState(Debugger.Get())
1226       Объявляет — int32 FirstInjectedIdx = INDEX_NONE;
1227       Объявляет — UBehaviorTreeGraphNode* MyParentNode = Cast<UBehaviorTreeGraphNode>(MyNode->ParentNode);
1228       Цикл — for (int32 Idx = 0; Idx < MyParentNode->Decorators.Num(); Idx++)
1230         Если (MyParentNode->Decorators[Idx]->bInjectedNode)
1232           Записывает в FirstInjectedIdx значение Idx
1233           Выходит из ближайшего цикла или switch — break;
1237       Если (FirstInjectedIdx != INDEX_NONE)
1239         Объявляет — const int32 NodeIdx = MyParentNode->Decorators.IndexOfByKey(MyNode) - FirstInjectedIdx;
1240         Объявляет — UEdGraphNode* OtherNode = ChildNodeEditor->FindInjectedNode(NodeIdx);
1241         Если (OtherNode)
1243           Вызывает ChildNodeEditor->DoubleClickNode(OtherNode)
1249 Иначе
1249   Если (UBehaviorTreeGraphNode_CompositeDecorator* Decorator = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(Node))
1251     Если (Decorator->GetBoundGraph())
1253       Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(const_cast<UEdGraph*>(Decorator->GetBoundGraph()));
1255       Объявляет — TArray< TSharedPtr<SDockTab> > MatchingTabs;
1256       Вызывает DocumentManager->FindMatchingTabs(Payload, MatchingTabs)
1257       Если (MatchingTabs.Num())
1259         Вызывает DocumentManager->CloseTab(Payload)
1260         Вызывает DocumentManager->OpenDocument(Payload, FDocumentTracker::RestorePreviousDocument)
1262       Иначе
1264         Вызывает DocumentManager->OpenDocument(Payload, FDocumentTracker::OpenNewDocument)
1268   Иначе
1268     Если (MyNode)
1270       Если (const UBTNode* NodeInstance = Cast<UBTNode>(MyNode->NodeInstance))
1272         Объявляет — const TOptional<FBehaviorTreeNodeDebugContext> DebugContext = Debugger ? Debugger->GetDebugContextForNode(NodeInstance) : TOptional<FBehaviorTreeNodeDebugContext>{};
1273         Если (const UObject* AssetToOpen = NodeInstance->GetAssociatedAsset(DebugContext))
1275           Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetToOpen)
1276           Если (const UBehaviorTree* OpenedBehaviorTree = Cast<UBehaviorTree>(AssetToOpen))
1278             Если (IBehaviorTreeEditor* ChildNodeEditor = static_cast<IBehaviorTreeEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(const_cast<UBehaviorTree*>(OpenedBehaviorTree), true)))
1280               Вызывает ChildNodeEditor->InitializeDebuggerState(Debugger.Get())
```

<a id="sym-1005493"></a>

## FBehaviorTreeEditor::OnAddInputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1288 · function

```
void FBehaviorTreeEditor::OnAddInputPin()
```

AST · строки 1288–1318

```
1290 Объявляет — FGraphPanelSelectionSet CurrentSelection;
1291 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = UpdateGraphEdPtr.Pin();
1292 Если (FocusedGraphEd.IsValid())
1294   Записывает в CurrentSelection значение FocusedGraphEd->GetSelectedNodes()
1298 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(CurrentSelection); It; ++It)
1300   Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* LogicNode = Cast<UBehaviorTreeDecoratorGraphNode_Logic>(*It);
1301   Если (LogicNode)
1303     Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddInputPin", "Add Input Pin") );
1305     Вызывает LogicNode->Modify()
1306     Вызывает LogicNode->AddInputPin()
1308     Объявляет — const UEdGraphSchema* Schema = LogicNode->GetSchema();
1309     Вызывает Schema->ReconstructNode(*LogicNode)
1314 Если (FocusedGraphEd.IsValid())
1316   Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1005494"></a>

## FBehaviorTreeEditor::CanAddInputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1320 · function

```
bool FBehaviorTreeEditor::CanAddInputPin() const
```

AST · строки 1320–1337

```
1322 Объявляет — FGraphPanelSelectionSet CurrentSelection = GetSelectedNodes();
1323 Объявляет — bool bReturnValue = false;
1326 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(CurrentSelection); It; ++It)
1328   Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* LogicNode = Cast<UBehaviorTreeDecoratorGraphNode_Logic>(*It);
1329   Если (LogicNode)
1331     Записывает в bReturnValue значение LogicNode->CanAddPins()
1332     Выходит из ближайшего цикла или switch — break;
1336 Возвращает bReturnValue
```

<a id="sym-1005495"></a>

## FBehaviorTreeEditor::OnRemoveInputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1339 · function

```
void FBehaviorTreeEditor::OnRemoveInputPin()
```

AST · строки 1339–1360

```
1341 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = UpdateGraphEdPtr.Pin();
1342 Если (FocusedGraphEd.IsValid())
1344   Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveInputPin", "Remove Input Pin") );
1346   Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu();
1347   Объявляет — UEdGraphNode* OwningNode = SelectedPin->GetOwningNode();
1349   Вызывает OwningNode->Modify()
1350   Вызывает SelectedPin->Modify()
1352   Если (UBehaviorTreeDecoratorGraphNode_Logic* LogicNode = Cast<UBehaviorTreeDecoratorGraphNode_Logic>(OwningNode))
1354     Вызывает LogicNode->RemoveInputPin(SelectedPin)
1358   Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1005496"></a>

## FBehaviorTreeEditor::CanRemoveInputPin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1362 · function

```
bool FBehaviorTreeEditor::CanRemoveInputPin() const
```

AST · строки 1362–1379

```
1364 Объявляет — FGraphPanelSelectionSet CurrentSelection = GetSelectedNodes();
1365 Объявляет — bool bReturnValue = false;
1368 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(CurrentSelection); It; ++It)
1370   Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* LogicNode = Cast<UBehaviorTreeDecoratorGraphNode_Logic>(*It);
1371   Если (LogicNode)
1373     Записывает в bReturnValue значение LogicNode->CanRemovePins()
1374     Выходит из ближайшего цикла или switch — break;
1378 Возвращает bReturnValue
```

<a id="sym-1005497"></a>

## FBehaviorTreeEditor::OnGraphEditorFocused

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1381 · function

```
void FBehaviorTreeEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

AST · строки 1381–1389

```
1383 Записывает в UpdateGraphEdPtr значение InGraphEditor
1384 Записывает в FocusedGraphOwner значение Cast<UBehaviorTreeGraphNode_CompositeDecorator>(InGraphEditor->GetCurrentGraph()->GetOuter())
1386 Объявляет — FGraphPanelSelectionSet CurrentSelection;
1387 Записывает в CurrentSelection значение InGraphEditor->GetSelectedNodes()
1388 Вызывает OnSelectedNodesChanged(CurrentSelection)
```

<a id="sym-1005498"></a>

## FBehaviorTreeEditor::SaveAsset_Execute

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1391 · function

```
void FBehaviorTreeEditor::SaveAsset_Execute()
```

AST · строки 1391–1403

```
1393 Если (BehaviorTree)
1395   Объявляет — UBehaviorTreeGraph* BTGraph = Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph);
1396   Если (BTGraph)
1398     Вызывает BTGraph->OnSave()
1402 Вызывает IBehaviorTreeEditor::SaveAsset_Execute()
```

<a id="sym-1005499"></a>

## FBehaviorTreeEditor::SetToolbarCreateActionsEnabled

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1405 · function

```
void FBehaviorTreeEditor::SetToolbarCreateActionsEnabled(const bool bActionsEnabled)
```

Передаёт управление ToolbarBuilder->SetCreateActionsEnabled с аргументами bActionsEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1405–1408

```
1407 Вызывает ToolbarBuilder->SetCreateActionsEnabled(bActionsEnabled)
```

<a id="sym-1005500"></a>

## FBehaviorTreeEditor::OnEnableBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1410 · function

```
void FBehaviorTreeEditor::OnEnableBreakpoint()
```

AST · строки 1410–1422

```
1412 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1413 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1415   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1416   Если (SelectedNode && SelectedNode->bHasBreakpoint && !SelectedNode->bIsBreakpointEnabled)
1418     Записывает в SelectedNode->bIsBreakpointEnabled значение true
1419     Вызывает Debugger->OnBreakpointAdded(SelectedNode)
```

<a id="sym-1005501"></a>

## FBehaviorTreeEditor::CanEnableBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1424 · function

```
bool FBehaviorTreeEditor::CanEnableBreakpoint() const
```

AST · строки 1424–1437

```
1426 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1427 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1429   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1430   Если (SelectedNode && SelectedNode->bHasBreakpoint && !SelectedNode->bIsBreakpointEnabled)
1432     Возвращает true
1436 Возвращает false
```

<a id="sym-1005502"></a>

## FBehaviorTreeEditor::OnDisableBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1439 · function

```
void FBehaviorTreeEditor::OnDisableBreakpoint()
```

AST · строки 1439–1451

```
1441 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1442 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1444   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1445   Если (SelectedNode && SelectedNode->bHasBreakpoint && SelectedNode->bIsBreakpointEnabled)
1447     Записывает в SelectedNode->bIsBreakpointEnabled значение false
1448     Вызывает Debugger->OnBreakpointRemoved(SelectedNode)
```

<a id="sym-1005503"></a>

## FBehaviorTreeEditor::CanDisableBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1453 · function

```
bool FBehaviorTreeEditor::CanDisableBreakpoint() const
```

AST · строки 1453–1466

```
1455 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1456 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1458   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1459   Если (SelectedNode && SelectedNode->bHasBreakpoint && SelectedNode->bIsBreakpointEnabled)
1461     Возвращает true
1465 Возвращает false
```

<a id="sym-1005504"></a>

## FBehaviorTreeEditor::OnAddBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1468 · function

```
void FBehaviorTreeEditor::OnAddBreakpoint()
```

AST · строки 1468–1481

```
1470 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1471 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1473   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1474   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && !SelectedNode->bHasBreakpoint)
1476     Записывает в SelectedNode->bHasBreakpoint значение true
1477     Записывает в SelectedNode->bIsBreakpointEnabled значение true
1478     Вызывает Debugger->OnBreakpointAdded(SelectedNode)
```

<a id="sym-1005505"></a>

## FBehaviorTreeEditor::CanAddBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1483 · function

```
bool FBehaviorTreeEditor::CanAddBreakpoint() const
```

AST · строки 1483–1496

```
1485 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1486 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1488   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1489   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && !SelectedNode->bHasBreakpoint)
1491     Возвращает true
1495 Возвращает false
```

<a id="sym-1005506"></a>

## FBehaviorTreeEditor::OnRemoveBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1498 · function

```
void FBehaviorTreeEditor::OnRemoveBreakpoint()
```

AST · строки 1498–1511

```
1500 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1501 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1503   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1504   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && SelectedNode->bHasBreakpoint)
1506     Записывает в SelectedNode->bHasBreakpoint значение false
1507     Записывает в SelectedNode->bIsBreakpointEnabled значение false
1508     Вызывает Debugger->OnBreakpointRemoved(SelectedNode)
```

<a id="sym-1005507"></a>

## FBehaviorTreeEditor::CanRemoveBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1513 · function

```
bool FBehaviorTreeEditor::CanRemoveBreakpoint() const
```

AST · строки 1513–1526

```
1515 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1516 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1518   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1519   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints() && SelectedNode->bHasBreakpoint)
1521     Возвращает true
1525 Возвращает false
```

<a id="sym-1005508"></a>

## FBehaviorTreeEditor::OnToggleBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1528 · function

```
void FBehaviorTreeEditor::OnToggleBreakpoint()
```

AST · строки 1528–1550

```
1530 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1531 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1533   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1534   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints())
1536     Если (SelectedNode->bHasBreakpoint)
1538       Записывает в SelectedNode->bHasBreakpoint значение false
1539       Записывает в SelectedNode->bIsBreakpointEnabled значение false
1540       Вызывает Debugger->OnBreakpointRemoved(SelectedNode)
1542     Иначе
1544       Записывает в SelectedNode->bHasBreakpoint значение true
1545       Записывает в SelectedNode->bIsBreakpointEnabled значение true
1546       Вызывает Debugger->OnBreakpointAdded(SelectedNode)
```

<a id="sym-1005509"></a>

## FBehaviorTreeEditor::CanToggleBreakpoint

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1552 · function

```
bool FBehaviorTreeEditor::CanToggleBreakpoint() const
```

AST · строки 1552–1565

```
1554 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1555 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1557   Объявляет — UBehaviorTreeGraphNode* SelectedNode = Cast<UBehaviorTreeGraphNode>(*NodeIt);
1558   Если (SelectedNode && SelectedNode->CanPlaceBreakpoints())
1560     Возвращает true
1564 Возвращает false
```

<a id="sym-1005510"></a>

## FBehaviorTreeEditor::JumpToNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1567 · function

```
void FBehaviorTreeEditor::JumpToNode(const UEdGraphNode * Node)
```

AST · строки 1567–1578

```
1569 Объявляет — TSharedPtr<SDockTab> ActiveTab = DocumentManager->GetActiveTab();
1570 Если (ActiveTab.IsValid())
1572   Объявляет — TSharedPtr<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(ActiveTab->GetContent());
1573   Если (GraphEditor.IsValid())
1575     Вызывает GraphEditor->JumpToNode(Node, false)
```

<a id="sym-1005511"></a>

## FBehaviorTreeEditor::GetFocusedGraphPtr

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1580 · function

```
TWeakPtr<SGraphEditor> FBehaviorTreeEditor::GetFocusedGraphPtr() const
```

AST · строки 1580–1583

```
1582 Возвращает UpdateGraphEdPtr
```

<a id="sym-1005512"></a>

## FBehaviorTreeEditor::CanAccessBlackboardMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1585 · function

```
bool FBehaviorTreeEditor::CanAccessBlackboardMode() const
```

AST · строки 1585–1588

```
1587 Возвращает GetBlackboardData() != nullptr
```

<a id="sym-1005513"></a>

## FBehaviorTreeEditor::CanAccessBehaviorTreeMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1590 · function

```
bool FBehaviorTreeEditor::CanAccessBehaviorTreeMode() const
```

Результат определяет оператор != для левого операнда BehaviorTree и правого операнда nullptr.

AST · строки 1590–1593

```
1592 Возвращает BehaviorTree != nullptr
```

<a id="sym-1005514"></a>

## FBehaviorTreeEditor::GetLocalizedMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1595 · function

```
FText FBehaviorTreeEditor::GetLocalizedMode(FName InMode)
```

AST · строки 1595–1609

```
1597 Объявляет — static TMap< FName, FText > LocModes;
1599 Если (LocModes.Num() == 0)
1601   Вызывает LocModes.Add( BehaviorTreeMode, BehaviorTreeModeText )
1602   Вызывает LocModes.Add( BlackboardMode, BlackboardModeText )
1605 Вызывает check( InMode != NAME_None )
1606 Объявляет — const FText* OutDesc = LocModes.Find( InMode );
1607 Вызывает check( OutDesc )
1608 Возвращает *OutDesc
```

<a id="sym-1005515"></a>

## FBehaviorTreeEditor::FindInjectedNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1611 · function

```
UEdGraphNode * FBehaviorTreeEditor::FindInjectedNode(int32 Index) const
```

AST · строки 1611–1615

```
1613 Объявляет — UBehaviorTreeGraph* BTGraph = Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph);
1614 Возвращает BTGraph ? BTGraph->FindInjectedNode(Index) : NULL
```

<a id="sym-1005516"></a>

## FBehaviorTreeEditor::DoubleClickNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1617 · function

```
void FBehaviorTreeEditor::DoubleClickNode(UEdGraphNode * Node)
```

AST · строки 1617–1621

```
1619 Вызывает FocusAttentionOnNode(Node)
1620 Вызывает OnNodeDoubleClicked(Node)
```

<a id="sym-1005517"></a>

## FBehaviorTreeEditor::FocusAttentionOnNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1623 · function

```
void FBehaviorTreeEditor::FocusAttentionOnNode(UEdGraphNode * Node)
```

AST · строки 1623–1632

```
1625 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
1626 Если (CurrentGraphEditor.IsValid())
1628   Вызывает CurrentGraphEditor->ClearSelectionSet()
1629   Вызывает CurrentGraphEditor->SetNodeSelection(Node, true)
1631 Вызывает JumpToNode(Node)
```

<a id="sym-1005518"></a>

## FBehaviorTreeEditor::FocusWindow

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1634 · function

```
void FBehaviorTreeEditor::FocusWindow(UObject * ObjectToFocusOn)
```

AST · строки 1634–1646

```
1636 Если (ObjectToFocusOn == BehaviorTree)
1638   Вызывает SetCurrentMode(BehaviorTreeMode)
1640 Иначе
1640   Если (ObjectToFocusOn == GetBlackboardData())
1642     Вызывает SetCurrentMode(BlackboardMode)
1645 Вызывает FWorkflowCentricApplication::FocusWindow(ObjectToFocusOn)
```

<a id="sym-1005519"></a>

## FBehaviorTreeEditor::IncludeAssetInRestoreOpenAssetsPrompt

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1648 · function

```
bool FBehaviorTreeEditor::IncludeAssetInRestoreOpenAssetsPrompt(UObject * Asset) const
```

AST · строки 1648–1652

```
1651 Возвращает Asset && (!Asset->IsA(UBlackboardData::StaticClass()) || !BehaviorTree)
```

<a id="sym-1005520"></a>

## FBehaviorTreeEditor::OnNodeTitleCommitted

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1654 · function

```
void FBehaviorTreeEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 1654–1663

```
1656 Если (NodeBeingChanged)
1658   Объявляет — static const FText TranscationTitle = FText::FromString(FString(TEXT("Rename Node")));
1659   Объявляет — const FScopedTransaction Transaction(TranscationTitle);
1660   Вызывает NodeBeingChanged->Modify()
1661   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-1005521"></a>

## FBehaviorTreeEditor::InitializeDebuggerState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1665 · function

```
void FBehaviorTreeEditor::InitializeDebuggerState(class FBehaviorTreeDebugger * ParentDebugger) const
```

AST · строки 1665–1671

```
1667 Если (Debugger.IsValid())
1669   Вызывает Debugger->InitializeFromParent(ParentDebugger)
```

<a id="sym-1005522"></a>

## FBehaviorTreeEditor::DebuggerSwitchAsset

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1673 · function

```
void FBehaviorTreeEditor::DebuggerSwitchAsset(UBehaviorTree * NewAsset)
```

AST · строки 1673–1685

```
1675 Если (NewAsset)
1677   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAsset)
1679   Объявляет — IBehaviorTreeEditor* ChildNodeEditor = static_cast<IBehaviorTreeEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(NewAsset, true));
1680   Если (ChildNodeEditor)
1682     Вызывает ChildNodeEditor->InitializeDebuggerState(Debugger.Get())
```

<a id="sym-1005523"></a>

## FBehaviorTreeEditor::DebuggerUpdateGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1687 · function

```
void FBehaviorTreeEditor::DebuggerUpdateGraph()
```

AST · строки 1687–1694

```
1689 Объявляет — UBehaviorTreeGraph* BTGraph = BehaviorTree ? Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph) : NULL;
1690 Если (BTGraph)
1692   Вызывает BTGraph->RebuildExecutionOrder()
```

<a id="sym-1005524"></a>

## FBehaviorTreeEditor::GetToolkitName

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1696 · function

```
FText FBehaviorTreeEditor::GetToolkitName() const
```

AST · строки 1696–1705

```
1698 Объявляет — const UObject* EditingObject = GetCurrentMode() == BehaviorTreeMode ? (UObject*)BehaviorTree : (UObject*)GetBlackboardData();
1699 Если (EditingObject != nullptr)
1701   Возвращает FAssetEditorToolkit::GetLabelForObject(EditingObject)
1704 Возвращает FText()
```

<a id="sym-1005525"></a>

## FBehaviorTreeEditor::GetToolkitToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1707 · function

```
FText FBehaviorTreeEditor::GetToolkitToolTipText() const
```

AST · строки 1707–1716

```
1709 Объявляет — const UObject* EditingObject = GetCurrentMode() == BehaviorTreeMode ? (UObject*)BehaviorTree : (UObject*)GetBlackboardData();
1710 Если (EditingObject != nullptr)
1712   Возвращает FAssetEditorToolkit::GetToolTipTextForObject(EditingObject)
1715 Возвращает FText()
```

<a id="sym-1005526"></a>

## FBehaviorTreeEditor::GetBehaviorTree

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1718 · function

```
UBehaviorTree * FBehaviorTreeEditor::GetBehaviorTree() const
```

AST · строки 1718–1721

```
1720 Возвращает BehaviorTree
```

<a id="sym-1005527"></a>

## FBehaviorTreeEditor::GetBlackboardData

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1723 · function

```
UBlackboardData * FBehaviorTreeEditor::GetBlackboardData() const
```

AST · строки 1723–1726

```
1725 Возвращает BehaviorTree == nullptr ? BlackboardData : ToRawPtr(BehaviorTree->BlackboardAsset)
```

<a id="sym-1005528"></a>

## FBehaviorTreeEditor::RefreshDebugger

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1728 · function

```
void FBehaviorTreeEditor::RefreshDebugger()
```

Передаёт управление Debugger->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1728–1731

```
1730 Вызывает Debugger->Refresh()
```

<a id="sym-1005529"></a>

## FBehaviorTreeEditor::CanCreateNewTask

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1733 · function

```
bool FBehaviorTreeEditor::CanCreateNewTask() const
```

AST · строки 1733–1736

```
1735 Возвращает !IsDebuggerReady()
```

<a id="sym-1005530"></a>

## FBehaviorTreeEditor::CanCreateNewDecorator

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1738 · function

```
bool FBehaviorTreeEditor::CanCreateNewDecorator() const
```

AST · строки 1738–1741

```
1740 Возвращает !IsDebuggerReady()
```

<a id="sym-1005531"></a>

## FBehaviorTreeEditor::CanCreateNewService

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1743 · function

```
bool FBehaviorTreeEditor::CanCreateNewService() const
```

AST · строки 1743–1746

```
1745 Возвращает !IsDebuggerReady()
```

<a id="sym-1005532"></a>

## FBehaviorTreeEditorUtils::FNewNodeClassFilter::IsClassAllowed

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1753 · function

```
bool FBehaviorTreeEditorUtils::FNewNodeClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 1753–1760

```
1755 Если (InClass != nullptr)
1757   Возвращает InClass->IsChildOf(Type::StaticClass())
1759 Возвращает false
```

<a id="sym-1005533"></a>

## FBehaviorTreeEditorUtils::FNewNodeClassFilter::IsUnloadedClassAllowed

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1762 · function

```
bool FBehaviorTreeEditorUtils::FNewNodeClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 1762–1765

```
1764 Возвращает InUnloadedClassData->IsChildOf(Type::StaticClass())
```

<a id="sym-1005534"></a>

## FBehaviorTreeEditor::HandleCreateNewTaskMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1770 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::HandleCreateNewTaskMenu() const
```

AST · строки 1770–1779

```
1772 Объявляет — FClassViewerInitializationOptions Options;
1773 Записывает в Options.bShowUnloadedBlueprints значение true
1774 Вызывает Options.ClassFilters.Add(MakeShareable( new FBehaviorTreeEditorUtils::FNewNodeClassFilter<UBTTask_BlueprintBase> ))
1776 Объявляет — FOnClassPicked OnPicked( FOnClassPicked::CreateSP( this, &FBehaviorTreeEditor::HandleNewNodeClassPicked ) );
1778 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-1005535"></a>

## FBehaviorTreeEditor::HandleCreateNewDecoratorMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1781 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::HandleCreateNewDecoratorMenu() const
```

AST · строки 1781–1790

```
1783 Объявляет — FClassViewerInitializationOptions Options;
1784 Записывает в Options.bShowUnloadedBlueprints значение true
1785 Вызывает Options.ClassFilters.Add(MakeShareable( new FBehaviorTreeEditorUtils::FNewNodeClassFilter<UBTDecorator_BlueprintBase> ))
1787 Объявляет — FOnClassPicked OnPicked( FOnClassPicked::CreateSP( this, &FBehaviorTreeEditor::HandleNewNodeClassPicked ) );
1789 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-1005536"></a>

## FBehaviorTreeEditor::HandleCreateNewServiceMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1792 · function

```
TSharedRef<SWidget> FBehaviorTreeEditor::HandleCreateNewServiceMenu() const
```

AST · строки 1792–1801

```
1794 Объявляет — FClassViewerInitializationOptions Options;
1795 Записывает в Options.bShowUnloadedBlueprints значение true
1796 Вызывает Options.ClassFilters.Add(MakeShareable( new FBehaviorTreeEditorUtils::FNewNodeClassFilter<UBTService_BlueprintBase> ))
1798 Объявляет — FOnClassPicked OnPicked( FOnClassPicked::CreateSP( this, &FBehaviorTreeEditor::HandleNewNodeClassPicked ) );
1800 Возвращает FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, OnPicked)
```

<a id="sym-1005537"></a>

## FBehaviorTreeEditor::HandleNewNodeClassPicked

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1802 · function

```
void FBehaviorTreeEditor::HandleNewNodeClassPicked(UClass * InClass) const
```

AST · строки 1802–1849

```
1804 Вызывает UE_CLOGF(InClass == nullptr, LogBehaviorTreeEditor, Error, "Trying to handle new node of NULL class for Behavior Treee %ls " , *GetNameSafe(BehaviorTree))
1807 Если (BehaviorTree != nullptr && InClass != nullptr && BehaviorTree->GetOutermost())
1809   Объявляет — const FString ClassName = FBlueprintEditorUtils::GetClassNameWithoutSuffix(InClass);
1811   Объявляет — FString PathName = BehaviorTree->GetOutermost()->GetPathName();
1812   Записывает в PathName значение FPaths::GetPath(PathName)
1816   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
1817   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
1818   Записывает в SaveAssetDialogConfig.DefaultPath значение PathName
1819   Записывает в SaveAssetDialogConfig.DefaultAssetName значение ClassName + TEXT("_New")
1820   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
1822   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1823   Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
1824   Если (!SaveObjectPath.IsEmpty())
1826     Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
1827     Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
1828     Объявляет — const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
1830     Объявляет — UPackage* Package = CreatePackage(*SavePackageName);
1831     Если (ensure(Package))
1834       Если (UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint(InClass, Package, FName(*SaveAssetName), BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass()))
1836         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewBP)
1839         Вызывает FAssetRegistryModule::AssetCreated(NewBP)
1842         Вызывает Package->MarkPackageDirty()
1848 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1005538"></a>

## FBehaviorTreeEditor::CreateNewTask

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1851 · function

```
void FBehaviorTreeEditor::CreateNewTask() const
```

AST · строки 1851–1854

```
1853 Вызывает HandleNewNodeClassPicked(UBTTask_BlueprintBase::StaticClass())
```

<a id="sym-1005539"></a>

## FBehaviorTreeEditor::IsNewTaskButtonVisible

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1856 · function

```
bool FBehaviorTreeEditor::IsNewTaskButtonVisible() const
```

Возвращает результат применения оператора ! к bHasMultipleTaskBP.

AST · строки 1856–1859

```
1858 Возвращает !bHasMultipleTaskBP
```

<a id="sym-1005540"></a>

## FBehaviorTreeEditor::IsNewTaskComboVisible

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1861 · function

```
bool FBehaviorTreeEditor::IsNewTaskComboVisible() const
```

AST · строки 1861–1864

```
1863 Возвращает bHasMultipleTaskBP
```

<a id="sym-1005541"></a>

## FBehaviorTreeEditor::CreateNewDecorator

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1866 · function

```
void FBehaviorTreeEditor::CreateNewDecorator() const
```

AST · строки 1866–1869

```
1868 Вызывает HandleNewNodeClassPicked(UBTDecorator_BlueprintBase::StaticClass())
```

<a id="sym-1005542"></a>

## FBehaviorTreeEditor::IsNewDecoratorButtonVisible

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1871 · function

```
bool FBehaviorTreeEditor::IsNewDecoratorButtonVisible() const
```

Возвращает результат применения оператора ! к bHasMultipleDecoratorBP.

AST · строки 1871–1874

```
1873 Возвращает !bHasMultipleDecoratorBP
```

<a id="sym-1005543"></a>

## FBehaviorTreeEditor::IsNewDecoratorComboVisible

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1876 · function

```
bool FBehaviorTreeEditor::IsNewDecoratorComboVisible() const
```

AST · строки 1876–1879

```
1878 Возвращает bHasMultipleDecoratorBP
```

<a id="sym-1005544"></a>

## FBehaviorTreeEditor::CreateNewService

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1881 · function

```
void FBehaviorTreeEditor::CreateNewService() const
```

AST · строки 1881–1884

```
1883 Вызывает HandleNewNodeClassPicked(UBTService_BlueprintBase::StaticClass())
```

<a id="sym-1005545"></a>

## FBehaviorTreeEditor::IsNewServiceButtonVisible

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1886 · function

```
bool FBehaviorTreeEditor::IsNewServiceButtonVisible() const
```

Возвращает результат применения оператора ! к bHasMultipleServiceBP.

AST · строки 1886–1889

```
1888 Возвращает !bHasMultipleServiceBP
```

<a id="sym-1005546"></a>

## FBehaviorTreeEditor::IsNewServiceComboVisible

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1891 · function

```
bool FBehaviorTreeEditor::IsNewServiceComboVisible() const
```

AST · строки 1891–1894

```
1893 Возвращает bHasMultipleServiceBP
```

<a id="sym-1005547"></a>

## FBehaviorTreeEditor::CreateNewBlackboard

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1896 · function

```
void FBehaviorTreeEditor::CreateNewBlackboard()
```

AST · строки 1896–1936

```
1898 Объявляет — FString PathName = BehaviorTree->GetOutermost()->GetPathName();
1899 Записывает в PathName значение FPaths::GetPath(PathName)
1900 Объявляет — const FString PathNameWithFilename = PathName / LOCTEXT("NewBlackboardName", "NewBlackboardData").ToString();
1902 Объявляет — FString Name;
1903 Объявляет — FString PackageName;
1904 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
1905 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PathNameWithFilename, TEXT(""), PackageName, Name)
1907 Объявляет — UBlackboardDataFactory* Factory = NewObject<UBlackboardDataFactory>();
1908 Объявляет — UBlackboardData* NewAsset = Cast<UBlackboardData>(AssetToolsModule.Get().CreateAssetWithDialog(Name, PathName, UBlackboardData::StaticClass(), Factory));
1910 Если (NewAsset != nullptr)
1912   Объявляет — UBehaviorTreeGraph* BTGraph = Cast<UBehaviorTreeGraph>(BehaviorTree->BTGraph);
1913   Если (BTGraph)
1916     Объявляет — UBehaviorTreeGraphNode_Root* RootNode = nullptr;
1917     Перебор — for (const auto& Node : BTGraph->Nodes)
1919       Записывает в RootNode значение Cast<UBehaviorTreeGraphNode_Root>(Node)
1920       Если (RootNode != nullptr)
1922         Записывает в RootNode->BlackboardAsset значение NewAsset
1923         Выходит из ближайшего цикла или switch — break;
1927     Вызывает BTGraph->UpdateBlackboardChange()
1930   Вызывает UE_CLOGF(BehaviorTree->BlackboardAsset != nullptr, LogBehaviorTreeEditor, Log, "Blackboard data asset %ls has been replaced by %ls", *GetNameSafe(BlackboardData), *GetNameSafe(NewAsset))
1931   Записывает в BehaviorTree->BlackboardAsset значение NewAsset
1932   Записывает в BlackboardData значение NewAsset
1934   Вызывает RefreshBlackboardViewsAssociatedObject()
```

<a id="sym-1005548"></a>

## FBehaviorTreeEditor::CanCreateNewBlackboard

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditor.cpp, строка 1938 · function

```
bool FBehaviorTreeEditor::CanCreateNewBlackboard() const
```

AST · строки 1938–1941

```
1940 Возвращает !IsDebuggerReady()
```

<a id="sym-1005549"></a>

## FBTCommonCommands::FBTCommonCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.cpp, строка 16 · function

```
FBTCommonCommands::FBTCommonCommands()
```

AST · строки 16–19

```
17 Инициализирует — : TCommands<FBTCommonCommands>("BTEditor.Common", LOCTEXT("BehaviorTreeCommandLabel", "Behavior Tree"), NAME_None, FAppStyle::GetAppStyleSetName())
18 Пустое тело функции.
```

<a id="sym-1005550"></a>

## FBTCommonCommands::RegisterCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.cpp, строка 21 · function

```
void FBTCommonCommands::RegisterCommands()
```

AST · строки 21–25

```
23 Вызывает UI_COMMAND(SearchBT, "Search", "Search this Behavior Tree.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
24 Вызывает UI_COMMAND(NewBlackboard, "New Blackboard", "Create a new Blackboard Data Asset", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1005551"></a>

## FBTDebuggerCommands::FBTDebuggerCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.cpp, строка 27 · function

```
FBTDebuggerCommands::FBTDebuggerCommands()
```

AST · строки 27–30

```
28 Инициализирует — : TCommands<FBTDebuggerCommands>("BTEditor.Debugger", LOCTEXT("Debugger", "Debugger"), NAME_None, FAppStyle::GetAppStyleSetName())
29 Пустое тело функции.
```

<a id="sym-1005552"></a>

## FBTDebuggerCommands::RegisterCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.cpp, строка 32 · function

```
void FBTDebuggerCommands::RegisterCommands()
```

AST · строки 32–48

```
34 Вызывает UI_COMMAND(BackInto, "Back: Into", "Show state from previous step, can go into subtrees", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(BackOver, "Back: Over", "Show state from previous step, don't go into subtrees", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(ForwardInto, "Forward: Into", "Show state from next step, can go into subtrees", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(ForwardOver, "Forward: Over", "Show state from next step, don't go into subtrees", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(StepOut, "Step Out", "Show state from next step, leave current subtree", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(OpenParentTree, "Open Parent Tree", "Open the parent tree of this subtree", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(OpenSubtree, "Open Subtree", "Open the currently running subtree", EUserInterfaceActionType::Button, FInputChord())
42 Вызывает UI_COMMAND(PausePlaySession, "Pause", "Pause simulation", EUserInterfaceActionType::Button, FInputChord())
43 Вызывает UI_COMMAND(ResumePlaySession, "Resume", "Resume simulation", EUserInterfaceActionType::Button, FInputChord() )
44 Вызывает UI_COMMAND(StopPlaySession, "Stop", "Stop simulation", EUserInterfaceActionType::Button, FInputChord())
46 Вызывает UI_COMMAND(CurrentValues, "Current", "View current values", EUserInterfaceActionType::RadioButton, FInputChord())
47 Вызывает UI_COMMAND(SavedValues, "Saved", "View saved values", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-1005553"></a>

## FBTBlackboardCommands::FBTBlackboardCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.cpp, строка 50 · function

```
FBTBlackboardCommands::FBTBlackboardCommands()
```

AST · строки 50–53

```
51 Инициализирует — : TCommands<FBTBlackboardCommands>("BTEditor.Blackboard", LOCTEXT("Blackboard", "Blackboard"), NAME_None, FAppStyle::GetAppStyleSetName())
52 Пустое тело функции.
```

<a id="sym-1005554"></a>

## FBTBlackboardCommands::RegisterCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.cpp, строка 55 · function

```
void FBTBlackboardCommands::RegisterCommands()
```

AST · строки 55–58

```
57 Вызывает UI_COMMAND(DeleteEntry, "Delete", "Delete this blackboard entry", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
```

<a id="sym-1005555"></a>

## FBTCommonCommands::FBTCommonCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.h, строка 13 · prototype

```
FBTCommonCommands::FBTCommonCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005549)

<a id="sym-1005556"></a>

## FBTCommonCommands::RegisterCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.h, строка 19 · prototype

```
void FBTCommonCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005550)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1005557"></a>

## FBTDebuggerCommands::FBTDebuggerCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.h, строка 25 · prototype

```
FBTDebuggerCommands::FBTDebuggerCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005551)

<a id="sym-1005558"></a>

## FBTDebuggerCommands::RegisterCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.h, строка 43 · prototype

```
void FBTDebuggerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005552)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1005559"></a>

## FBTBlackboardCommands::FBTBlackboardCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.h, строка 49 · prototype

```
FBTBlackboardCommands::FBTBlackboardCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005553)

<a id="sym-1005560"></a>

## FBTBlackboardCommands::RegisterCommands

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorCommands.h, строка 54 · prototype

```
void FBTBlackboardCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005554)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1005561"></a>

## UE::BehaviorTreeEditor::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorDelegates.h, строка 13 · prototype

```
UE::BehaviorTreeEditor::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnBlackboardKeyChanged,const UBlackboardData &,FBlackboardEntry * const)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBlackboardKeyChanged,const UBlackboardData &,FBlackboardEntry * const). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1005562"></a>

## FBehaviorTreeEditorApplicationMode::FBehaviorTreeEditorApplicationMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.cpp, строка 18 · function

```
FBehaviorTreeEditorApplicationMode::FBehaviorTreeEditorApplicationMode(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditor)
```

AST · строки 18–64

```
19 Инициализирует — : FApplicationMode(FBehaviorTreeEditor::BehaviorTreeMode, FBehaviorTreeEditor::GetLocalizedMode)
21 Записывает в BehaviorTreeEditor значение InBehaviorTreeEditor
23 Вызывает BehaviorTreeEditorTabFactories.RegisterFactory(MakeShareable(new FBehaviorTreeDetailsSummoner(InBehaviorTreeEditor)))
24 Вызывает BehaviorTreeEditorTabFactories.RegisterFactory(MakeShareable(new FBehaviorTreeSearchSummoner(InBehaviorTreeEditor)))
25 Вызывает BehaviorTreeEditorTabFactories.RegisterFactory(MakeShareable(new FBlackboardSummoner(InBehaviorTreeEditor)))
27 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_BehaviorTree_Layout_v2" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(FBehaviorTreeEditorTabs::GraphEditorID, ETabState::ClosedTab) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FBehaviorTreeEditorTabs::GraphDetailsID, ETabState::OpenedTab) ->AddTab(FBehaviorTreeEditorTabs::SearchID, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(FBehaviorTreeEditorTabs::BlackboardID, ETabState::OpenedTab) ) ) ) )
61 Вызывает InBehaviorTreeEditor->GetToolbarBuilder()->AddModesToolbar(ToolbarExtender)
62 Вызывает InBehaviorTreeEditor->GetToolbarBuilder()->AddDebuggerToolbar(ToolbarExtender)
63 Вызывает InBehaviorTreeEditor->GetToolbarBuilder()->AddBehaviorTreeToolbar(ToolbarExtender)
```

<a id="sym-1005563"></a>

## FBehaviorTreeEditorApplicationMode::RegisterTabFactories

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.cpp, строка 66 · function

```
void FBehaviorTreeEditorApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 66–75

```
68 Вызывает check(BehaviorTreeEditor.IsValid())
69 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
71 Вызывает BehaviorTreeEditorPtr->RegisterToolbarTab(InTabManager.ToSharedRef())
74 Вызывает BehaviorTreeEditorPtr->PushTabFactories(BehaviorTreeEditorTabFactories)
```

<a id="sym-1005564"></a>

## FBehaviorTreeEditorApplicationMode::PreDeactivateMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.cpp, строка 77 · function

```
void FBehaviorTreeEditorApplicationMode::PreDeactivateMode()
```

AST · строки 77–85

```
79 Вызывает FApplicationMode::PreDeactivateMode()
81 Вызывает check(BehaviorTreeEditor.IsValid())
82 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
84 Вызывает BehaviorTreeEditorPtr->SaveEditedObjectState()
```

<a id="sym-1005565"></a>

## FBehaviorTreeEditorApplicationMode::PostActivateMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.cpp, строка 87 · function

```
void FBehaviorTreeEditorApplicationMode::PostActivateMode()
```

AST · строки 87–95

```
90 Вызывает check(BehaviorTreeEditor.IsValid())
91 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
92 Вызывает BehaviorTreeEditorPtr->RestoreBehaviorTree()
94 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1005566"></a>

## FBlackboardEditorApplicationMode::FBlackboardEditorApplicationMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.cpp, строка 104 · function

```
FBlackboardEditorApplicationMode::FBlackboardEditorApplicationMode(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditor)
```

AST · строки 104–133

```
105 Инициализирует — : FApplicationMode(FBehaviorTreeEditor::BlackboardMode, FBehaviorTreeEditor::GetLocalizedMode)
107 Записывает в BehaviorTreeEditor значение InBehaviorTreeEditor
109 Вызывает BlackboardTabFactories.RegisterFactory(MakeShareable(new FBlackboardEditorSummoner(InBehaviorTreeEditor)))
110 Вызывает BlackboardTabFactories.RegisterFactory(MakeShareable(new FBlackboardDetailsSummoner(InBehaviorTreeEditor)))
112 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_BlackboardEditor_Layout_v2" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(FBehaviorTreeEditorTabs::BlackboardEditorID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(FBehaviorTreeEditorTabs::BlackboardDetailsID, ETabState::OpenedTab) ) ) )
132 Вызывает InBehaviorTreeEditor->GetToolbarBuilder()->AddModesToolbar(ToolbarExtender)
```

<a id="sym-1005567"></a>

## FBlackboardEditorApplicationMode::RegisterTabFactories

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.cpp, строка 135 · function

```
void FBlackboardEditorApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 135–144

```
137 Вызывает check(BehaviorTreeEditor.IsValid())
138 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
140 Вызывает BehaviorTreeEditorPtr->RegisterToolbarTab(InTabManager.ToSharedRef())
143 Вызывает BehaviorTreeEditorPtr->PushTabFactories(BlackboardTabFactories)
```

<a id="sym-1005568"></a>

## FBlackboardEditorApplicationMode::PostActivateMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.cpp, строка 146 · function

```
void FBlackboardEditorApplicationMode::PostActivateMode()
```

AST · строки 146–154

```
149 Вызывает check(BehaviorTreeEditor.IsValid())
150 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
153 Вызывает FApplicationMode::PostActivateMode()
```

<a id="sym-1005569"></a>

## FBehaviorTreeEditorApplicationMode::FBehaviorTreeEditorApplicationMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.h, строка 13 · prototype

```
FBehaviorTreeEditorApplicationMode::FBehaviorTreeEditorApplicationMode(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditor)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005562)

<a id="sym-1005570"></a>

## FBehaviorTreeEditorApplicationMode::RegisterTabFactories

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.h, строка 15 · prototype

```
void FBehaviorTreeEditorApplicationMode::RegisterTabFactories(TSharedPtr<class FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005563)

<a id="sym-1005571"></a>

## FBehaviorTreeEditorApplicationMode::PreDeactivateMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.h, строка 16 · prototype

```
void FBehaviorTreeEditorApplicationMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005564)

<a id="sym-1005572"></a>

## FBehaviorTreeEditorApplicationMode::PostActivateMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.h, строка 17 · prototype

```
void FBehaviorTreeEditorApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005565)

<a id="sym-1005573"></a>

## FBlackboardEditorApplicationMode::FBlackboardEditorApplicationMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.h, строка 30 · prototype

```
FBlackboardEditorApplicationMode::FBlackboardEditorApplicationMode(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditor)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005566)

<a id="sym-1005574"></a>

## FBlackboardEditorApplicationMode::RegisterTabFactories

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.h, строка 32 · prototype

```
void FBlackboardEditorApplicationMode::RegisterTabFactories(TSharedPtr<class FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005567)

<a id="sym-1005575"></a>

## FBlackboardEditorApplicationMode::PostActivateMode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModes.h, строка 33 · prototype

```
void FBlackboardEditorApplicationMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005568)

<a id="sym-1005576"></a>

## IMPLEMENT_MODULE

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FBehaviorTreeEditorModule,BehaviorTreeEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1005577"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogBehaviorTreeEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1005578"></a>

## FGraphPanelNodeFactory_BehaviorTree::CreateNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModule.cpp, строка 29 · function

```
TSharedPtr<class SGraphNode> FGraphPanelNodeFactory_BehaviorTree::CreateNode(UEdGraphNode * Node) const
```

AST · строки 29–42

```
31 Если (UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(Node))
33   Возвращает SNew(SGraphNode_BehaviorTree, BTNode)
36 Если (UBehaviorTreeDecoratorGraphNode_Decorator* InnerNode = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(Node))
38   Возвращает SNew(SGraphNode_Decorator, InnerNode)
41 Возвращает nullptr
```

<a id="sym-1005579"></a>

## FBehaviorTreeEditorModule::StartupModule

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModule.cpp, строка 47 · function

```
void FBehaviorTreeEditorModule::StartupModule()
```

AST · строки 47–75

```
49 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
50 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
52 Записывает в GraphPanelNodeFactory_BehaviorTree значение MakeShareable(new FGraphPanelNodeFactory_BehaviorTree())
53 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(GraphPanelNodeFactory_BehaviorTree)
56 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
57 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("BlackboardKeySelector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBlackboardSelectorDetails::MakeInstance))
58 Вызывает PropertyModule.RegisterCustomClassLayout("BTDecorator_Blackboard", FOnGetDetailCustomizationInstance::CreateStatic(&FBlackboardDecoratorDetails::MakeInstance))
59 Вызывает PropertyModule.RegisterCustomClassLayout("BTDecorator", FOnGetDetailCustomizationInstance::CreateStatic(&FBehaviorDecoratorDetails::MakeInstance))
60 Вызывает PropertyModule.RegisterCustomClassLayout("BlackboardKeyType_Class", FOnGetDetailCustomizationInstance::CreateStatic(&FBlackboardKeyDetails_Class::MakeInstance))
61 Вызывает PropertyModule.RegisterCustomClassLayout("BlackboardKeyType_Enum", FOnGetDetailCustomizationInstance::CreateStatic(&FBlackboardKeyDetails_Enum::MakeInstance))
62 Вызывает PropertyModule.RegisterCustomClassLayout("BlackboardKeyType_Object", FOnGetDetailCustomizationInstance::CreateStatic(&FBlackboardKeyDetails_Object::MakeInstance))
63 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Bool", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails::MakeInstance))
64 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Class", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails_Class::MakeInstance))
65 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Enum", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails_Enum::MakeInstance))
66 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Float", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails::MakeInstance))
67 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Int32", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails::MakeInstance))
68 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Name", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails::MakeInstance))
69 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_String", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails::MakeInstance))
70 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Object", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails_Object::MakeInstance))
71 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Rotator", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails_WithChild::MakeInstance))
72 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Vector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails_WithChild::MakeInstance))
73 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_Struct", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails_Struct::MakeInstance))
74 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-1005580"></a>

## FBehaviorTreeEditorModule::ShutdownModule

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModule.cpp, строка 77 · function

```
void FBehaviorTreeEditorModule::ShutdownModule()
```

AST · строки 77–117

```
79 Если (!UObjectInitialized())
81   Завершает вызов без значения
84 Вызывает MenuExtensibilityManager.Reset()
85 Вызывает ToolBarExtensibilityManager.Reset()
86 Вызывает ClassCache.Reset()
88 Если (GraphPanelNodeFactory_BehaviorTree.IsValid())
90   Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(GraphPanelNodeFactory_BehaviorTree)
91   Вызывает GraphPanelNodeFactory_BehaviorTree.Reset()
95 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
97   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
98   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("BlackboardKeySelector")
99   Вызывает PropertyModule.UnregisterCustomClassLayout("BTDecorator_Blackboard")
100   Вызывает PropertyModule.UnregisterCustomClassLayout("BTDecorator")
101   Вызывает PropertyModule.UnregisterCustomClassLayout("BlackboardKeyType_Class")
102   Вызывает PropertyModule.UnregisterCustomClassLayout("BlackboardKeyType_Enum")
103   Вызывает PropertyModule.UnregisterCustomClassLayout("BlackboardKeyType_Object")
104   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Bool")
105   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Class")
106   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Enum")
107   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Float")
108   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Int32")
109   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Name")
110   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_String")
111   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Object")
112   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Rotator")
113   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Vector")
114   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_Struct")
115   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-1005581"></a>

## FBehaviorTreeEditorModule::CreateBehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorModule.cpp, строка 119 · function

```
TSharedRef<IBehaviorTreeEditor> FBehaviorTreeEditorModule::CreateBehaviorTreeEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * Object)
```

AST · строки 119–133

```
121 Если (!ClassCache.IsValid())
123   Записывает в ClassCache значение MakeShareable(new FGraphNodeClassHelper(UBTNode::StaticClass()))
124   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UBTTask_BlueprintBase::StaticClass())
125   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UBTDecorator_BlueprintBase::StaticClass())
126   Вызывает FGraphNodeClassHelper::AddObservedBlueprintClasses(UBTService_BlueprintBase::StaticClass())
127   Вызывает ClassCache->UpdateAvailableBlueprintClasses()
130 Объявляет — TSharedRef<FBehaviorTreeEditor> NewBehaviorTreeEditor(new FBehaviorTreeEditor());
131 Вызывает NewBehaviorTreeEditor->InitBehaviorTreeEditor(Mode, InitToolkitHost, Object)
132 Возвращает NewBehaviorTreeEditor
```

<a id="sym-1005582"></a>

## FBlackboardSummoner::FBlackboardSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 25 · function

```
FBlackboardSummoner::FBlackboardSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

AST · строки 25–36

```
26 Инициализирует — : FWorkflowTabFactory(FBehaviorTreeEditorTabs::BlackboardID, InBehaviorTreeEditorPtr) , BehaviorTreeEditorPtr(InBehaviorTreeEditorPtr)
29 Записывает в TabLabel значение LOCTEXT("BlackboardLabel", "Blackboard")
30 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Blackboard")
32 Записывает в bIsSingleton значение true
34 Записывает в ViewMenuDescription значение LOCTEXT("BlackboardView", "Blackboard")
35 Записывает в ViewMenuTooltip значение LOCTEXT("BlackboardView_ToolTip", "Show the blackboard view")
```

<a id="sym-1005583"></a>

## FBlackboardSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 38 · function

```
TSharedRef<SWidget> FBlackboardSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 38–41

```
40 Возвращает BehaviorTreeEditorPtr.Pin()->SpawnBlackboardView()
```

<a id="sym-1005584"></a>

## FBlackboardSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 43 · function

```
FText FBlackboardSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "BlackboardTabTooltip", "The Blackboard view is for viewing and debugging blackboard key/value pairs.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("BlackboardTabTooltip", "The Blackboard view is for viewing and debugging blackboard key/value pairs.")
```

<a id="sym-1005585"></a>

## FBlackboardEditorSummoner::FBlackboardEditorSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 48 · function

```
FBlackboardEditorSummoner::FBlackboardEditorSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

AST · строки 48–59

```
49 Инициализирует — : FWorkflowTabFactory(FBehaviorTreeEditorTabs::BlackboardEditorID, InBehaviorTreeEditorPtr) , BehaviorTreeEditorPtr(InBehaviorTreeEditorPtr)
52 Записывает в TabLabel значение LOCTEXT("BlackboardLabel", "Blackboard")
53 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Blackboard")
55 Записывает в bIsSingleton значение true
57 Записывает в ViewMenuDescription значение LOCTEXT("BlackboardEditor", "Blackboard")
58 Записывает в ViewMenuTooltip значение LOCTEXT("BlackboardEditor_ToolTip", "Show the blackboard editor")
```

<a id="sym-1005586"></a>

## FBlackboardEditorSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 61 · function

```
TSharedRef<SWidget> FBlackboardEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 61–64

```
63 Возвращает BehaviorTreeEditorPtr.Pin()->SpawnBlackboardEditor()
```

<a id="sym-1005587"></a>

## FBlackboardEditorSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 66 · function

```
FText FBlackboardEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "BlackboardEditorTabTooltip", "The Blackboard editor is for editing and debugging blackboard key/value pairs.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает LOCTEXT("BlackboardEditorTabTooltip", "The Blackboard editor is for editing and debugging blackboard key/value pairs.")
```

<a id="sym-1005588"></a>

## FBlackboardDetailsSummoner::FBlackboardDetailsSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 71 · function

```
FBlackboardDetailsSummoner::FBlackboardDetailsSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

AST · строки 71–82

```
72 Инициализирует — : FWorkflowTabFactory(FBehaviorTreeEditorTabs::BlackboardDetailsID, InBehaviorTreeEditorPtr) , BehaviorTreeEditorPtr(InBehaviorTreeEditorPtr)
75 Записывает в TabLabel значение LOCTEXT("BlackboardDetailsLabel", "Blackboard Details")
76 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
78 Записывает в bIsSingleton значение true
80 Записывает в ViewMenuDescription значение LOCTEXT("BlackboardDetailsView", "Details")
81 Записывает в ViewMenuTooltip значение LOCTEXT("BlackboardDetailsView_ToolTip", "Show the details view")
```

<a id="sym-1005589"></a>

## FBlackboardDetailsSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 84 · function

```
TSharedRef<SWidget> FBlackboardDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 84–88

```
86 Вызывает check(BehaviorTreeEditorPtr.IsValid())
87 Возвращает BehaviorTreeEditorPtr.Pin()->SpawnBlackboardDetails()
```

<a id="sym-1005590"></a>

## FBlackboardDetailsSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 90 · function

```
FText FBlackboardDetailsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "BlackboardDetailsTabTooltip", "The details tab is for editing blackboard entries.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает LOCTEXT("BlackboardDetailsTabTooltip", "The details tab is for editing blackboard entries.")
```

<a id="sym-1005591"></a>

## FBehaviorTreeDetailsSummoner::FBehaviorTreeDetailsSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 95 · function

```
FBehaviorTreeDetailsSummoner::FBehaviorTreeDetailsSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

AST · строки 95–106

```
96 Инициализирует — : FWorkflowTabFactory(FBehaviorTreeEditorTabs::GraphDetailsID, InBehaviorTreeEditorPtr) , BehaviorTreeEditorPtr(InBehaviorTreeEditorPtr)
99 Записывает в TabLabel значение LOCTEXT("BehaviorTreeDetailsLabel", "Details")
100 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
102 Записывает в bIsSingleton значение true
104 Записывает в ViewMenuDescription значение LOCTEXT("BehaviorTreeDetailsView", "Details")
105 Записывает в ViewMenuTooltip значение LOCTEXT("BehaviorTreeDetailsView_ToolTip", "Show the details view")
```

<a id="sym-1005592"></a>

## FBehaviorTreeDetailsSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 108 · function

```
TSharedRef<SWidget> FBehaviorTreeDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 108–112

```
110 Вызывает check(BehaviorTreeEditorPtr.IsValid())
111 Возвращает BehaviorTreeEditorPtr.Pin()->SpawnProperties()
```

<a id="sym-1005593"></a>

## FBehaviorTreeDetailsSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 114 · function

```
FText FBehaviorTreeDetailsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "BehaviorTreeDetailsTabTooltip", "The behavior tree details tab allows editing of the properties of behavior tree nodes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает LOCTEXT("BehaviorTreeDetailsTabTooltip", "The behavior tree details tab allows editing of the properties of behavior tree nodes")
```

<a id="sym-1005594"></a>

## FBehaviorTreeSearchSummoner::FBehaviorTreeSearchSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 119 · function

```
FBehaviorTreeSearchSummoner::FBehaviorTreeSearchSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

AST · строки 119–130

```
120 Инициализирует — : FWorkflowTabFactory(FBehaviorTreeEditorTabs::SearchID, InBehaviorTreeEditorPtr) , BehaviorTreeEditorPtr(InBehaviorTreeEditorPtr)
123 Записывает в TabLabel значение LOCTEXT("BehaviorTreeSearchLabel", "Search")
124 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults")
126 Записывает в bIsSingleton значение true
128 Записывает в ViewMenuDescription значение LOCTEXT("BehaviorTreeSearchView", "Search")
129 Записывает в ViewMenuTooltip значение LOCTEXT("BehaviorTreeSearchView_ToolTip", "Show the behavior tree search tab")
```

<a id="sym-1005595"></a>

## FBehaviorTreeSearchSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 132 · function

```
TSharedRef<SWidget> FBehaviorTreeSearchSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 132–135

```
134 Возвращает BehaviorTreeEditorPtr.Pin()->SpawnSearch()
```

<a id="sym-1005596"></a>

## FBehaviorTreeSearchSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 137 · function

```
FText FBehaviorTreeSearchSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "BehaviorTreeSearchTabTooltip", "The behavior tree search tab allows searching within behavior tree nodes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает LOCTEXT("BehaviorTreeSearchTabTooltip", "The behavior tree search tab allows searching within behavior tree nodes")
```

<a id="sym-1005597"></a>

## FBTGraphEditorSummoner::FBTGraphEditorSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 142 · function

```
FBTGraphEditorSummoner::FBTGraphEditorSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

AST · строки 142–147

```
143 Инициализирует — : FDocumentTabFactoryForObjects<UEdGraph>(FBehaviorTreeEditorTabs::GraphEditorID, InBehaviorTreeEditorPtr) , BehaviorTreeEditorPtr(InBehaviorTreeEditorPtr) , OnCreateGraphEditorWidget(CreateGraphEditorWidgetCallback)
146 Пустое тело функции.
```

<a id="sym-1005598"></a>

## FBTGraphEditorSummoner::OnTabActivated

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 149 · function

```
void FBTGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 149–154

```
151 Вызывает check(BehaviorTreeEditorPtr.IsValid())
152 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
153 Вызывает BehaviorTreeEditorPtr.Pin()->OnGraphEditorFocused(GraphEditor)
```

<a id="sym-1005599"></a>

## FBTGraphEditorSummoner::OnTabRefreshed

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 156 · function

```
void FBTGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 156–160

```
158 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
159 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-1005600"></a>

## FBTGraphEditorSummoner::ConstructTabNameForObject

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 162 · function

```
TAttribute<FText> FBTGraphEditorSummoner::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

AST · строки 162–165

```
164 Возвращает TAttribute<FText>( FText::FromString( DocumentID->GetName() ) )
```

<a id="sym-1005601"></a>

## FBTGraphEditorSummoner::CreateTabBodyForObject

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 167 · function

```
TSharedRef<SWidget> FBTGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

Возвращает результат OnCreateGraphEditorWidget.Execute с аргументами DocumentID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает OnCreateGraphEditorWidget.Execute(DocumentID)
```

<a id="sym-1005602"></a>

## FBTGraphEditorSummoner::GetTabIconForObject

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 172 · function

```
const FSlateBrush * FBTGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

AST · строки 172–175

```
174 Возвращает FAppStyle::Get().GetBrush("BTEditor.BehaviorTree")
```

<a id="sym-1005603"></a>

## FBTGraphEditorSummoner::SaveState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.cpp, строка 177 · function

```
void FBTGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 177–190

```
179 Вызывает check(BehaviorTreeEditorPtr.IsValid())
180 Вызывает check(BehaviorTreeEditorPtr.Pin()->GetBehaviorTree())
182 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
184 Объявляет — FVector2f ViewLocation;
185 Объявляет — float ZoomAmount;
186 Вызывает GraphEditor->GetViewLocation(ViewLocation, ZoomAmount)
188 Объявляет — UEdGraph* Graph = FTabPayload_UObject::CastChecked<UEdGraph>(Payload);
189 Вызывает BehaviorTreeEditorPtr.Pin()->GetBehaviorTree()->LastEditedDocuments.Add(FEditedDocumentInfo(Graph, ViewLocation, ZoomAmount))
```

<a id="sym-1005604"></a>

## FBlackboardSummoner::FBlackboardSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 21 · prototype

```
FBlackboardSummoner::FBlackboardSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005582)

<a id="sym-1005605"></a>

## FBlackboardSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 23 · prototype

```
TSharedRef<SWidget> FBlackboardSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005583)

<a id="sym-1005606"></a>

## FBlackboardSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 24 · prototype

```
FText FBlackboardSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005584)

<a id="sym-1005607"></a>

## FBlackboardEditorSummoner::FBlackboardEditorSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 33 · prototype

```
FBlackboardEditorSummoner::FBlackboardEditorSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005585)

<a id="sym-1005608"></a>

## FBlackboardEditorSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 35 · prototype

```
TSharedRef<SWidget> FBlackboardEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005586)

<a id="sym-1005609"></a>

## FBlackboardEditorSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 36 · prototype

```
FText FBlackboardEditorSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005587)

<a id="sym-1005610"></a>

## FBlackboardDetailsSummoner::FBlackboardDetailsSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 45 · prototype

```
FBlackboardDetailsSummoner::FBlackboardDetailsSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005588)

<a id="sym-1005611"></a>

## FBlackboardDetailsSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 47 · prototype

```
TSharedRef<SWidget> FBlackboardDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005589)

<a id="sym-1005612"></a>

## FBlackboardDetailsSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 48 · prototype

```
FText FBlackboardDetailsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005590)

<a id="sym-1005613"></a>

## FBehaviorTreeDetailsSummoner::FBehaviorTreeDetailsSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 57 · prototype

```
FBehaviorTreeDetailsSummoner::FBehaviorTreeDetailsSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005591)

<a id="sym-1005614"></a>

## FBehaviorTreeDetailsSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 59 · prototype

```
TSharedRef<SWidget> FBehaviorTreeDetailsSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005592)

<a id="sym-1005615"></a>

## FBehaviorTreeDetailsSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 60 · prototype

```
FText FBehaviorTreeDetailsSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005593)

<a id="sym-1005616"></a>

## FBehaviorTreeSearchSummoner::FBehaviorTreeSearchSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 69 · prototype

```
FBehaviorTreeSearchSummoner::FBehaviorTreeSearchSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005594)

<a id="sym-1005617"></a>

## FBehaviorTreeSearchSummoner::CreateTabBody

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 71 · prototype

```
TSharedRef<SWidget> FBehaviorTreeSearchSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005595)

<a id="sym-1005618"></a>

## FBehaviorTreeSearchSummoner::GetTabToolTipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 72 · prototype

```
FText FBehaviorTreeSearchSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005596)

<a id="sym-1005619"></a>

## FBTGraphEditorSummoner::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 81 · prototype

```
FBTGraphEditorSummoner::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,UEdGraph *)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1005620"></a>

## FBTGraphEditorSummoner::FBTGraphEditorSummoner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 83 · prototype

```
FBTGraphEditorSummoner::FBTGraphEditorSummoner(TSharedPtr<class FBehaviorTreeEditor> InBehaviorTreeEditorPtr,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005597)

<a id="sym-1005621"></a>

## FBTGraphEditorSummoner::OnTabActivated

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 85 · prototype

```
void FBTGraphEditorSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005598)

<a id="sym-1005622"></a>

## FBTGraphEditorSummoner::OnTabRefreshed

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 86 · prototype

```
void FBTGraphEditorSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005599)

<a id="sym-1005623"></a>

## FBTGraphEditorSummoner::ConstructTabNameForObject

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 89 · prototype

```
TAttribute<FText> FBTGraphEditorSummoner::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005600)

<a id="sym-1005624"></a>

## FBTGraphEditorSummoner::CreateTabBodyForObject

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 90 · prototype

```
TSharedRef<SWidget> FBTGraphEditorSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005601)

<a id="sym-1005625"></a>

## FBTGraphEditorSummoner::GetTabIconForObject

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 91 · prototype

```
const FSlateBrush * FBTGraphEditorSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005602)

<a id="sym-1005626"></a>

## FBTGraphEditorSummoner::SaveState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTabFactories.h, строка 92 · prototype

```
void FBTGraphEditorSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005603)

<a id="sym-1005627"></a>

## SBehaviorTreeModeSeparator::SLATE_BEGIN_ARGS

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 36 · function

```
SBehaviorTreeModeSeparator::SLATE_BEGIN_ARGS(SBehaviorTreeModeSeparator)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1005628"></a>

## SBehaviorTreeModeSeparator::SLATE_END_ARGS

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 37 · function

```
SBehaviorTreeModeSeparator::SLATE_END_ARGS()
```

Границы Ctags · строки 37–46

```
41 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("BlueprintEditor.PipelineSeparator")) .Padding(0.0f) )
```

<a id="sym-1005629"></a>

## SBehaviorTreeModeSeparator::ComputeDesiredSize

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 49 · function

```
FVector2D SBehaviorTreeModeSeparator::ComputeDesiredSize(float) const
```

AST · строки 49–54

```
51 Объявляет — const float Height = 20.0f;
52 Объявляет — const float Thickness = 16.0f;
53 Возвращает FVector2D(Thickness, Height)
```

<a id="sym-1005630"></a>

## FBehaviorTreeEditorToolbar::AddModesToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 58 · function

```
void FBehaviorTreeEditorToolbar::AddModesToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 58–68

```
60 Вызывает check(BehaviorTreeEditor.IsValid())
61 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
63 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, BehaviorTreeEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP( this, &FBehaviorTreeEditorToolbar::FillModesToolbar ) )
```

<a id="sym-1005631"></a>

## FBehaviorTreeEditorToolbar::AddDebuggerToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 70 · function

```
void FBehaviorTreeEditorToolbar::AddDebuggerToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 70–120

```
73 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, TWeakPtr<FBehaviorTreeEditor> BehaviorTreeEditor) { TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin(); const bool bCanShowDebugger = BehaviorTreeEditorPtr->IsDebuggerReady(); if (bCanShowDebugger) { TSharedRef<SWidget> SelectionBox = SNew(SComboButton) .OnGetMenuContent( BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::OnGetDebuggerActorsMenu ) .ButtonContent() [ SNew(STextBlock) .ToolTipText( LOCTEXT("SelectDebugActor", "Pick actor to debug") ) .Text(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::GetDebuggerActorDesc ) ]; ToolbarBuilder.BeginSection("CachedState"); { ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().BackOver); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().BackInto); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().ForwardInto); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().ForwardOver); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().StepOut); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().OpenParentTree); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().OpenSubtree); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("World"); { ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().PausePlaySession); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().ResumePlaySession); ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().StopPlaySession); ToolbarBuilder.AddSeparator(); ToolbarBuilder.AddWidget(SelectionBox); } ToolbarBuilder.EndSection(); } } }
115 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
117 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
118 Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, BehaviorTreeEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic( &Local::FillToolbar, BehaviorTreeEditor ))
119 Вызывает BehaviorTreeEditorPtr->AddToolbarExtender(ToolbarExtender)
```

<a id="sym-1005632"></a>

## FBehaviorTreeEditorToolbar::AddDebuggerToolbar::Local::FillToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 75 · function

```
void FBehaviorTreeEditorToolbar::AddDebuggerToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,TWeakPtr<FBehaviorTreeEditor> BehaviorTreeEditor)
```

AST · строки 75–112

```
77 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
79 Объявляет — const bool bCanShowDebugger = BehaviorTreeEditorPtr->IsDebuggerReady();
80 Если (bCanShowDebugger)
82   Объявляет — TSharedRef<SWidget> SelectionBox = SNew(SComboButton) .OnGetMenuContent( BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::OnGetDebuggerActorsMenu ) .ButtonContent() [ SNew(STextBlock) .ToolTipText( LOCTEXT("SelectDebugActor", "Pick actor to debug") ) .Text(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::GetDebuggerActorDesc ) ];
91   Вызывает ToolbarBuilder.BeginSection("CachedState")
93   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().BackOver)
94   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().BackInto)
95   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().ForwardInto)
96   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().ForwardOver)
97   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().StepOut)
98   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().OpenParentTree)
99   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().OpenSubtree)
101   Вызывает ToolbarBuilder.EndSection()
102   Вызывает ToolbarBuilder.BeginSection("World")
104   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().PausePlaySession)
105   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().ResumePlaySession)
106   Вызывает ToolbarBuilder.AddToolBarButton(FBTDebuggerCommands::Get().StopPlaySession)
107   Вызывает ToolbarBuilder.AddSeparator()
108   Вызывает ToolbarBuilder.AddWidget(SelectionBox)
110   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1005633"></a>

## FBehaviorTreeEditorToolbar::AddBehaviorTreeToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 123 · function

```
void FBehaviorTreeEditorToolbar::AddBehaviorTreeToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 123–131

```
125 Вызывает check(BehaviorTreeEditor.IsValid())
126 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
128 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
129 Вызывает ToolbarExtender->AddToolBarExtension("Asset", EExtensionHook::After, BehaviorTreeEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP( this, &FBehaviorTreeEditorToolbar::FillBehaviorTreeToolbar ))
130 Вызывает BehaviorTreeEditorPtr->AddToolbarExtender(ToolbarExtender)
```

<a id="sym-1005634"></a>

## FBehaviorTreeEditorToolbar::SetCreateActionsEnabled

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 133 · function

```
void FBehaviorTreeEditorToolbar::SetCreateActionsEnabled(const bool bActionsEnabled)
```

Выполняет присваивание bCreateActionsEnabled из bActionsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в bCreateActionsEnabled значение bActionsEnabled
```

<a id="sym-1005635"></a>

## FBehaviorTreeEditorToolbar::FillModesToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 138 · function

```
void FBehaviorTreeEditorToolbar::FillModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 138–171

```
140 Вызывает check(BehaviorTreeEditor.IsValid())
141 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
143 Объявляет — TAttribute<FName> GetActiveMode(BehaviorTreeEditorPtr.ToSharedRef(), &FBehaviorTreeEditor::GetCurrentMode);
144 Объявляет — FOnModeChangeRequested SetActiveMode = FOnModeChangeRequested::CreateSP(BehaviorTreeEditorPtr.ToSharedRef(), &FBehaviorTreeEditor::SetCurrentMode);
147 Вызывает BehaviorTreeEditorPtr->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(4.0f, 1.0f)))
149 Вызывает BehaviorTreeEditorPtr->AddToolbarWidget( SNew(SModeWidget, FBehaviorTreeEditor::GetLocalizedMode( FBehaviorTreeEditor::BehaviorTreeMode ), FBehaviorTreeEditor::BehaviorTreeMode) .OnGetActiveMode(GetActiveMode) .OnSetActiveMode(SetActiveMode) .CanBeSelected(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanAccessBehaviorTreeMode) .ToolTipText(LOCTEXT("BehaviorTreeModeButtonTooltip", "Switch to Behavior Tree Mode")) .IconImage(FAppStyle::GetBrush("BTEditor.SwitchToBehaviorTreeMode")) )
158 Вызывает BehaviorTreeEditorPtr->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(10.0f, 1.0f)))
160 Вызывает BehaviorTreeEditorPtr->AddToolbarWidget( SNew(SModeWidget, FBehaviorTreeEditor::GetLocalizedMode( FBehaviorTreeEditor::BlackboardMode ), FBehaviorTreeEditor::BlackboardMode) .OnGetActiveMode(GetActiveMode) .OnSetActiveMode(SetActiveMode) .CanBeSelected(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanAccessBlackboardMode) .ToolTipText(LOCTEXT("BlackboardModeButtonTooltip", "Switch to Blackboard Mode")) .IconImage(FAppStyle::GetBrush("BTEditor.SwitchToBlackboardMode")) )
170 Вызывает BehaviorTreeEditorPtr->AddToolbarWidget(SNew(SSpacer).Size(FVector2D(10.0f, 1.0f)))
```

<a id="sym-1005636"></a>

## FBehaviorTreeEditorToolbar::FillBehaviorTreeToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.cpp, строка 173 · function

```
void FBehaviorTreeEditorToolbar::FillBehaviorTreeToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 173–285

```
175 Если (!bCreateActionsEnabled)
177   Завершает вызов без значения
180 Вызывает check(BehaviorTreeEditor.IsValid())
181 Объявляет — TSharedPtr<FBehaviorTreeEditor> BehaviorTreeEditorPtr = BehaviorTreeEditor.Pin();
183 Если (!BehaviorTreeEditorPtr->IsDebuggerReady() && BehaviorTreeEditorPtr->GetCurrentMode() == FBehaviorTreeEditor::BehaviorTreeMode)
185   Вызывает ToolbarBuilder.BeginSection("Blackboard")
187   Вызывает ToolbarBuilder.AddToolBarButton(FBTCommonCommands::Get().NewBlackboard)
189   Вызывает ToolbarBuilder.EndSection()
191   Вызывает ToolbarBuilder.BeginSection("BehaviorTree")
193   Объявляет — const FText NewTaskLabel = LOCTEXT( "NewTask_Label", "New Task" );
194   Объявляет — const FText NewTaskTooltip = LOCTEXT( "NewTask_ToolTip", "Create a new task node Blueprint from a base class" );
195   Объявляет — const FSlateIcon NewTaskIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Graph.NewTask");
197   Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CreateNewTask), FCanExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanCreateNewTask), FIsActionChecked(), FIsActionButtonVisible::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::IsNewTaskButtonVisible) ), NAME_None, NewTaskLabel, NewTaskTooltip, NewTaskIcon )
210   Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanCreateNewTask), FIsActionChecked(), FIsActionButtonVisible::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::IsNewTaskComboVisible) ), FOnGetContent::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::HandleCreateNewTaskMenu), NewTaskLabel, NewTaskTooltip, NewTaskIcon )
223   Объявляет — const FText NewDecoratorLabel = LOCTEXT( "NewDecorator_Label", "New Decorator" );
224   Объявляет — const FText NewDecoratorTooltip = LOCTEXT( "NewDecorator_ToolTip", "Create a new decorator node Blueprint from a base class" );
225   Объявляет — const FSlateIcon NewDecoratorIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Graph.NewDecorator");
227   Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CreateNewDecorator), FCanExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanCreateNewDecorator), FIsActionChecked(), FIsActionButtonVisible::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::IsNewDecoratorButtonVisible) ), NAME_None, NewDecoratorLabel, NewDecoratorTooltip, NewDecoratorIcon )
240   Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanCreateNewDecorator), FIsActionChecked(), FIsActionButtonVisible::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::IsNewDecoratorComboVisible) ), FOnGetContent::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::HandleCreateNewDecoratorMenu), NewDecoratorLabel, NewDecoratorTooltip, NewDecoratorIcon )
253   Объявляет — const FText NewServiceLabel = LOCTEXT( "NewService_Label", "New Service" );
254   Объявляет — const FText NewServiceTooltip = LOCTEXT( "NewService_ToolTip", "Create a new service node Blueprint from a base class" );
255   Объявляет — const FSlateIcon NewServiceIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "BTEditor.Graph.NewService");
257   Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CreateNewService), FCanExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanCreateNewService), FIsActionChecked(), FIsActionButtonVisible::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::IsNewServiceButtonVisible) ), NAME_None, NewServiceLabel, NewServiceTooltip, NewServiceIcon )
270   Вызывает ToolbarBuilder.AddComboButton( FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::CanCreateNewService), FIsActionChecked(), FIsActionButtonVisible::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::IsNewServiceComboVisible) ), FOnGetContent::CreateSP(BehaviorTreeEditorPtr.Get(), &FBehaviorTreeEditor::HandleCreateNewServiceMenu), NewServiceLabel, NewServiceTooltip, NewServiceIcon )
283   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1005637"></a>

## FBehaviorTreeEditorToolbar::FBehaviorTreeEditorToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 14 · function

```
FBehaviorTreeEditorToolbar::FBehaviorTreeEditorToolbar(TSharedPtr<FBehaviorTreeEditor> InBehaviorTreeEditor)
```

AST · строки 14–15

```
15 Инициализирует — : BehaviorTreeEditor(InBehaviorTreeEditor)
15 Пустое тело функции.
```

<a id="sym-1005638"></a>

## FBehaviorTreeEditorToolbar::AddModesToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 17 · prototype

```
void FBehaviorTreeEditorToolbar::AddModesToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005630)

<a id="sym-1005639"></a>

## FBehaviorTreeEditorToolbar::AddDebuggerToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 18 · prototype

```
void FBehaviorTreeEditorToolbar::AddDebuggerToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005631)

<a id="sym-1005640"></a>

## FBehaviorTreeEditorToolbar::AddBehaviorTreeToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 19 · prototype

```
void FBehaviorTreeEditorToolbar::AddBehaviorTreeToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005633)

<a id="sym-1005641"></a>

## FBehaviorTreeEditorToolbar::SetCreateActionsEnabled

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 21 · prototype

```
void FBehaviorTreeEditorToolbar::SetCreateActionsEnabled(bool bActionsEnabled)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005634)

<a id="sym-1005642"></a>

## FBehaviorTreeEditorToolbar::FillModesToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 24 · prototype

```
void FBehaviorTreeEditorToolbar::FillModesToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005635)

<a id="sym-1005643"></a>

## FBehaviorTreeEditorToolbar::FillDebuggerToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 25 · prototype

```
void FBehaviorTreeEditorToolbar::FillDebuggerToolbar(FToolBarBuilder & ToolbarBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1005644"></a>

## FBehaviorTreeEditorToolbar::FillBehaviorTreeToolbar

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorToolbar.h, строка 26 · prototype

```
void FBehaviorTreeEditorToolbar::FillBehaviorTreeToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005636)

<a id="sym-1005645"></a>

## UBehaviorTreeEditorTypes::UBehaviorTreeEditorTypes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorTypes.cpp, строка 14 · function

```
UBehaviorTreeEditorTypes::UBehaviorTreeEditorTypes(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1005646"></a>

## BehaviorTreeEditorUtils::GetSelectionForPropertyEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorUtils.cpp, строка 18 · function

```
TArray<UObject * > BehaviorTreeEditorUtils::GetSelectionForPropertyEditor(const TSet<UObject * > & InSelection,FPropertySelectionInfo & OutSelectionInfo)
```

AST · строки 18–75

```
20 Объявляет — TArray<UObject*> Selection;
22 Перебор — for (UObject* SelectionEntry : InSelection)
24   Объявляет — UBehaviorTreeGraphNode_Composite* GraphNode_Composite = Cast<UBehaviorTreeGraphNode_Composite>(SelectionEntry);
25   Если (GraphNode_Composite)
27     Вызывает Selection.Add(GraphNode_Composite->NodeInstance)
28     Переходит к следующей итерации — continue;
31   Объявляет — UBehaviorTreeGraphNode_Task* GraphNode_Task = Cast<UBehaviorTreeGraphNode_Task>(SelectionEntry);
32   Если (GraphNode_Task)
34     Вызывает Selection.Add(GraphNode_Task->NodeInstance)
35     Переходит к следующей итерации — continue;
38   Объявляет — UBehaviorTreeGraphNode_Decorator* GraphNode_Decorator1 = Cast<UBehaviorTreeGraphNode_Decorator>(SelectionEntry);
39   Если (GraphNode_Decorator1)
41     Вызывает Selection.Add(GraphNode_Decorator1->NodeInstance)
42     Записывает в OutSelectionInfo.FoundDecorator значение Cast<UBTDecorator>(GraphNode_Decorator1->NodeInstance)
43     Записывает в OutSelectionInfo.bInjectedNode значение OutSelectionInfo.bInjectedNode || GraphNode_Decorator1->bInjectedNode
44     Записывает в OutSelectionInfo.bRootLevelNode значение GraphNode_Decorator1->bRootLevel
45     Переходит к следующей итерации — continue;
48   Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* GraphNode_Decorator2 = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(SelectionEntry);
49   Если (GraphNode_Decorator2)
51     Вызывает Selection.Add(GraphNode_Decorator2->NodeInstance)
52     Записывает в OutSelectionInfo.bInjectedNode значение OutSelectionInfo.bInjectedNode || !GraphNode_Decorator2->GetGraph()->bEditable
53     Переходит к следующей итерации — continue;
56   Объявляет — UBehaviorTreeGraphNode_Service* GraphNode_Service = Cast<UBehaviorTreeGraphNode_Service>(SelectionEntry);
57   Если (GraphNode_Service)
59     Вызывает Selection.Add(GraphNode_Service->NodeInstance)
60     Переходит к следующей итерации — continue;
63   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* GraphNode_CompDecorator = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(SelectionEntry);
64   Если (GraphNode_CompDecorator)
66     Записывает в OutSelectionInfo.FoundGraphNode_CompDecorator значение GraphNode_CompDecorator
67     Записывает в OutSelectionInfo.bInjectedNode значение OutSelectionInfo.bInjectedNode || GraphNode_CompDecorator->bInjectedNode
68     Записывает в OutSelectionInfo.bRootLevelNode значение OutSelectionInfo.bRootLevelNode || GraphNode_CompDecorator->bRootLevel
71   Вызывает Selection.Add(SelectionEntry)
74 Возвращает Selection
```

<a id="sym-1005647"></a>

## BehaviorTreeEditorUtils::FPropertySelectionInfo::FPropertySelectionInfo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorUtils.h, строка 16 · function

```
BehaviorTreeEditorUtils::FPropertySelectionInfo::FPropertySelectionInfo()
```

AST · строки 16–22

```
17 Инициализирует — : FoundGraphNode_CompDecorator(nullptr) , FoundDecorator(nullptr) , bInjectedNode(false) , bRootLevelNode(false)
21 Пустое тело функции.
```

<a id="sym-1005648"></a>

## BehaviorTreeEditorUtils::GetSelectionForPropertyEditor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeEditorUtils.h, строка 31 · prototype

```
TArray<UObject * > BehaviorTreeEditorUtils::GetSelectionForPropertyEditor(const TSet<UObject * > & InSelection,FPropertySelectionInfo & OutSelectionInfo)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005646)

Комментарий исходника

```
Given a selection of nodes, return the instances that should be selected be selected for editing in the property panel
```

<a id="sym-1005649"></a>

## UBehaviorTreeFactory::UBehaviorTreeFactory

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeFactory.cpp, строка 17 · function

```
UBehaviorTreeFactory::UBehaviorTreeFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в SupportedClass значение UBehaviorTree::StaticClass()
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
```

<a id="sym-1005650"></a>

## UBehaviorTreeFactory::CanCreateNew

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeFactory.cpp, строка 25 · function

```
bool UBehaviorTreeFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-1005651"></a>

## UBehaviorTreeFactory::FactoryCreateNew

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeFactory.cpp, строка 30 · function

```
UObject * UBehaviorTreeFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–34

```
32 Вызывает check(Class->IsChildOf(UBehaviorTree::StaticClass()))
33 Возвращает NewObject<UBehaviorTree>(InParent, Class, Name, Flags)
33 Операция — ;
```

<a id="sym-1005652"></a>

## UBehaviorTreeGraph::UBehaviorTreeGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 44 · function

```
UBehaviorTreeGraph::UBehaviorTreeGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–48

```
44 Инициализирует — : Super(ObjectInitializer)
46 Записывает в Schema значение UEdGraphSchema_BehaviorTree::StaticClass()
47 Записывает в RootNodeClass значение UBehaviorTreeGraphNode_Root::StaticClass()
```

<a id="sym-1005653"></a>

## UBehaviorTreeGraph::UpdateBlackboardChange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 50 · function

```
void UBehaviorTreeGraph::UpdateBlackboardChange()
```

AST · строки 50–100

```
52 Объявляет — UBehaviorTree* BTAsset = Cast<UBehaviorTree>(GetOuter());
53 Если (BTAsset == nullptr)
55   Завершает вызов без значения
58 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
60   Объявляет — UBehaviorTreeGraphNode* MyNode = Cast<UBehaviorTreeGraphNode>(Nodes[Index]);
62   Если (MyNode)
64     Объявляет — UBTNode* MyNodeInstance = Cast<UBTNode>(MyNode->NodeInstance);
65     Если (MyNodeInstance)
67       Объявляет — FScopedBTLoggingContext LogContext(MyNodeInstance);
68       Вызывает MyNodeInstance->InitializeFromAsset(*BTAsset)
71     Цикл — for (int32 iDecorator = 0; iDecorator < MyNode->Decorators.Num(); iDecorator++)
73       Объявляет — UBTNode* DecoratorNodeInstance = MyNode->Decorators[iDecorator] ? Cast<UBTNode>(MyNode->Decorators[iDecorator]->NodeInstance) : NULL;
74       Если (DecoratorNodeInstance)
76         Объявляет — FScopedBTLoggingContext LogContext(DecoratorNodeInstance);
77         Вызывает DecoratorNodeInstance->InitializeFromAsset(*BTAsset)
80       Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompDecoratorNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(MyNode->Decorators[iDecorator]);
81       Если (CompDecoratorNode)
83         Вызывает CompDecoratorNode->OnBlackboardUpdate()
87     Цикл — for (int32 iService = 0; iService < MyNode->Services.Num(); iService++)
89       Объявляет — UBTNode* ServiceNodeInstance = MyNode->Services[iService] ? Cast<UBTNode>(MyNode->Services[iService]->NodeInstance) : NULL;
90       Если (ServiceNodeInstance)
92         Объявляет — FScopedBTLoggingContext LogContext(ServiceNodeInstance);
93         Вызывает ServiceNodeInstance->InitializeFromAsset(*BTAsset)
99 Вызывает UpdateErrorMessages()
```

<a id="sym-1005654"></a>

## UBehaviorTreeGraph::UpdateAsset

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 102 · function

```
void UBehaviorTreeGraph::UpdateAsset(int32 UpdateFlags)
```

AST · строки 102–187

```
104 Если (bLockUpdates)
106   Завершает вызов без значения
110 Объявляет — UBehaviorTreeGraphNode_Root* RootNode = NULL;
111 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
113   Объявляет — UBehaviorTreeGraphNode* Node = Cast<UBehaviorTreeGraphNode>(Nodes[Index]);
115   Если (Node == nullptr)
118     Переходит к следующей итерации — continue;
122   Если (UpdateFlags & ClearDebuggerFlags)
124     Вызывает Node->ClearDebuggerState()
126     Цикл — for (int32 iAux = 0; iAux < Node->Services.Num(); iAux++)
128       Вызывает Node->Services[iAux]->ClearDebuggerState()
131     Цикл — for (int32 iAux = 0; iAux < Node->Decorators.Num(); iAux++)
133       Вызывает Node->Decorators[iAux]->ClearDebuggerState()
138   Записывает в Node->ParentNode значение NULL
139   Цикл — for (int32 iAux = 0; iAux < Node->Services.Num(); iAux++)
141     Записывает в Node->Services[iAux]->ParentNode значение Node
144   Цикл — for (int32 iAux = 0; iAux < Node->Decorators.Num(); iAux++)
146     Записывает в Node->Decorators[iAux]->ParentNode значение Node
150   Объявляет — UBTNode* NodeInstance = Cast<UBTNode>(Node->NodeInstance);
151   Если (NodeInstance)
154     Вызывает NodeInstance->InitializeNode(NULL, MAX_uint16, 0, 0)
158   Если (RootNode == NULL)
160     Записывает в RootNode значение Cast<UBehaviorTreeGraphNode_Root>(Nodes[Index])
163   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompositeDecorator = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(Nodes[Index]);
164   Если (CompositeDecorator)
166     Вызывает CompositeDecorator->ResetExecutionRange()
171 Вызывает UEdGraphPin::ResolveAllPinReferences()
173 Объявляет — UBehaviorTreeGraphNode* Node = nullptr;
174 Если (RootNode && RootNode->Pins.Num() > 0 && RootNode->Pins[0]->LinkedTo.Num() > 0)
176   Записывает в Node значение Cast<UBehaviorTreeGraphNode>(RootNode->Pins[0]->LinkedTo[0]->GetOwningNode())
179 Вызывает CreateBTFromGraph(Node)
181 Если ((UpdateFlags & KeepRebuildCounter) == 0)
183   Операция — ModCounter++
186 Вызывает UpdateBlackboardChange()
```

<a id="sym-1005655"></a>

## UBehaviorTreeGraph::OnCreated

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 189 · function

```
void UBehaviorTreeGraph::OnCreated()
```

AST · строки 189–193

```
191 Вызывает Super::OnCreated()
192 Вызывает SpawnMissingNodes()
```

<a id="sym-1005656"></a>

## UBehaviorTreeGraph::OnLoaded

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 195 · function

```
void UBehaviorTreeGraph::OnLoaded()
```

AST · строки 195–200

```
197 Вызывает Super::OnLoaded()
198 Вызывает UpdatePinConnectionTypes()
199 Вызывает RemoveUnknownSubNodes()
```

<a id="sym-1005657"></a>

## UBehaviorTreeGraph::Initialize

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 202 · function

```
void UBehaviorTreeGraph::Initialize()
```

AST · строки 202–206

```
204 Вызывает Super::Initialize()
205 Вызывает UpdateInjectedNodes()
```

<a id="sym-1005658"></a>

## UBehaviorTreeGraph::OnSave

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 208 · function

```
void UBehaviorTreeGraph::OnSave()
```

AST · строки 208–212

```
210 Вызывает SpawnMissingNodesForParallel()
211 Вызывает UpdateAsset()
```

<a id="sym-1005659"></a>

## UBehaviorTreeGraph::UpdatePinConnectionTypes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 214 · function

```
void UBehaviorTreeGraph::UpdatePinConnectionTypes()
```

AST · строки 214–234

```
216 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
218   Объявляет — UEdGraphNode* Node = Nodes[Index];
219   Вызывает check(Node)
221   Объявляет — const bool bIsCompositeNode = Node->IsA(UBehaviorTreeGraphNode_Composite::StaticClass());
223   Цикл — for (int32 iPin = 0; iPin < Node->Pins.Num(); iPin++)
225     Объявляет — FName& PinCategory = Node->Pins[iPin]->PinType.PinCategory;
226     Если (PinCategory == TEXT("Transition"))
228       Записывает в PinCategory значение bIsCompositeNode ? UBehaviorTreeEditorTypes::PinCategory_MultipleNodes : UBehaviorTreeEditorTypes::PinCategory_SingleComposite
```

<a id="sym-1005660"></a>

## UBehaviorTreeGraph::ReplaceNodeConnections

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 236 · function

```
void UBehaviorTreeGraph::ReplaceNodeConnections(UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

AST · строки 236–262

```
238 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
240   Объявляет — UEdGraphNode* Node = Nodes[Index];
241   Вызывает check(Node)
242   Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); PinIndex++)
244     Объявляет — UEdGraphPin* Pin = Node->Pins[PinIndex];
245     Цикл — for (int32 LinkedIndex = 0; LinkedIndex < Pin->LinkedTo.Num(); LinkedIndex++)
247       Объявляет — UEdGraphPin* LinkedPin = Pin->LinkedTo[LinkedIndex];
248       Объявляет — const UEdGraphNode* LinkedNode = LinkedPin ? LinkedPin->GetOwningNode() : NULL;
250       Если (LinkedNode == OldNode)
252         Вызывает check(OldNode)
253         Вызывает check(LinkedPin)
255         Объявляет — const int32 LinkedPinIndex = OldNode->Pins.IndexOfByKey(LinkedPin);
256         Записывает в Pin->LinkedTo[LinkedIndex] значение NewNode->Pins[LinkedPinIndex]
257         Вызывает LinkedPin->LinkedTo.Remove(Pin)
```

<a id="sym-1005661"></a>

## UBehaviorTreeGraph::UpdateVersion_RunBehaviorInSeparateGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 264 · function

```
void UBehaviorTreeGraph::UpdateVersion_RunBehaviorInSeparateGraph()
```

AST · строки 264–286

```
266 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
268   Объявляет — UBehaviorTreeGraphNode* Node = Cast<UBehaviorTreeGraphNode>(Nodes[Index]);
269   Если (Node)
272     Если (Node->NodeInstance && Node->NodeInstance->IsA(UBTTask_RunBehavior::StaticClass()))
274       Объявляет — UBehaviorTreeGraphNode* NewNode = Cast<UBehaviorTreeGraphNode>(StaticDuplicateObject(Node, this, NAME_None, RF_AllFlags, UBehaviorTreeGraphNode_SubtreeTask::StaticClass()));
275       Вызывает check(NewNode)
277       Вызывает ReplaceNodeConnections(Node, NewNode)
278       Записывает в Nodes[Index] значение NewNode
280       Вызывает Node->Rename(nullptr, GetTransientPackage())
281       Вызывает Node->SetFlags(RF_Transient)
282       Вызывает Node->MarkAsGarbage()
```

<a id="sym-1005662"></a>

## UBehaviorTreeGraph::RemoveUnknownSubNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 288 · function

```
void UBehaviorTreeGraph::RemoveUnknownSubNodes()
```

AST · строки 288–307

```
290 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
292   Объявляет — UBehaviorTreeGraphNode* Node = Cast<UBehaviorTreeGraphNode>(Nodes[Index]);
293   Если (Node)
295     Цикл — for (int32 SubIdx = Node->SubNodes.Num() - 1; SubIdx >= 0; SubIdx--)
297       Объявляет — const bool bIsDecorator = Node->Decorators.Contains(Node->SubNodes[SubIdx]);
298       Объявляет — const bool bIsService = Node->Services.Contains(Node->SubNodes[SubIdx]);
300       Если (!bIsDecorator && !bIsService)
302         Вызывает Node->SubNodes.RemoveAt(SubIdx)
```

<a id="sym-1005663"></a>

## UBehaviorTreeGraph::UpdateBrokenComposites

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 309 · function

```
void UBehaviorTreeGraph::UpdateBrokenComposites()
```

AST · строки 309–319

```
311 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
313   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* Node = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(Nodes[Index]);
314   Если (Node)
316     Вызывает Node->UpdateBrokenInstances()
```

<a id="sym-1005664"></a>

## BTGraphHelpers::CollectDecorators

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 329 · function

```
void BTGraphHelpers::CollectDecorators(UBehaviorTree * BTAsset,UBehaviorTreeGraphNode * GraphNode,TArray<UBTDecorator * > & DecoratorInstances,TArray<FBTDecoratorLogic> & DecoratorOperations,bool bInitializeNodes,UBTCompositeNode * RootNode,uint16 * ExecutionIndex,uint8 TreeDepth,int32 ChildIdx)
```

AST · строки 329–415

```
333 Объявляет — TMap<UBehaviorTreeGraphNode_CompositeDecorator*, FIntIntPair> CompositeMap;
334 Объявляет — int32 NumNodes = 0;
336 Цикл — for (int32 i = 0; i < GraphNode->Decorators.Num(); i++)
338   Объявляет — UBehaviorTreeGraphNode* MyNode = GraphNode->Decorators[i];
339   Если (MyNode == NULL || MyNode->bInjectedNode)
341     Переходит к следующей итерации — continue;
344   Объявляет — UBehaviorTreeGraphNode_Decorator* MyDecoratorNode = Cast<UBehaviorTreeGraphNode_Decorator>(MyNode);
345   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* MyCompositeNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(MyNode);
347   Если (MyDecoratorNode)
349     Вызывает MyDecoratorNode->CollectDecoratorData(DecoratorInstances, DecoratorOperations)
350     Операция — NumNodes++
352   Иначе
352     Если (MyCompositeNode)
354       Вызывает MyCompositeNode->SetDecoratorData(RootNode, IntCastChecked<uint8>(ChildIdx))
356       Объявляет — FIntIntPair RangeData;
357       Записывает в RangeData.FirstIdx значение DecoratorInstances.Num()
359       Вызывает MyCompositeNode->CollectDecoratorData(DecoratorInstances, DecoratorOperations)
360       Операция — NumNodes++
362       Записывает в RangeData.LastIdx значение DecoratorInstances.Num() - 1
363       Вызывает CompositeMap.Add(MyCompositeNode, RangeData)
367 Цикл — for (int32 i = 0; i < DecoratorInstances.Num(); i++)
369   Если (DecoratorInstances[i] && BTAsset && Cast<UBehaviorTree>(DecoratorInstances[i]->GetOuter()) == NULL)
371     Вызывает DecoratorInstances[i]->Rename(NULL, BTAsset)
374   Вызывает DecoratorInstances[i]->InitializeNode(RootNode, *ExecutionIndex, 0, TreeDepth)
375   Если (bInitializeNodes)
377     Вызывает DecoratorInstances[i]->InitializeParentLink(IntCastChecked<uint8>(ChildIdx))
378     Обновляет *ExecutionIndex операцией += с 1
381     Вызывает DecoratorInstances[i]->UpdateFlowAbortMode()
385 Если (bInitializeNodes)
388   Цикл — for (TMap<UBehaviorTreeGraphNode_CompositeDecorator*, FIntIntPair>::TIterator It(CompositeMap); It; ++It)
390     Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* Node = It.Key();
391     Объявляет — const FIntIntPair& PairInfo = It.Value();
393     Если (DecoratorInstances.IsValidIndex(PairInfo.FirstIdx) && DecoratorInstances.IsValidIndex(PairInfo.LastIdx))
396       Записывает в Node->FirstExecutionIndex значение DecoratorInstances[PairInfo.FirstIdx]->GetExecutionIndex()
397       Записывает в Node->LastExecutionIndex значение DecoratorInstances[PairInfo.LastIdx]->GetExecutionIndex()
403 Если (CompositeMap.Num())
405   Если (NumNodes > 1)
407     Объявляет — FBTDecoratorLogic LogicOp(EBTDecoratorLogic::And, IntCastChecked<uint16>(NumNodes));
408     Вызывает DecoratorOperations.Insert(LogicOp, 0)
411 Иначе
413   Вызывает DecoratorOperations.Reset()
```

<a id="sym-1005665"></a>

## BTGraphHelpers::InitializeInjectedNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 417 · function

```
void BTGraphHelpers::InitializeInjectedNodes(UBehaviorTreeGraphNode * GraphNode,UBTCompositeNode * RootNode,uint16 ExecutionIndex,uint8 TreeDepth,int32 ChildIdx)
```

AST · строки 417–472

```
419 Объявляет — TMap<UBehaviorTreeGraphNode_CompositeDecorator*, FIntIntPair> CompositeMap;
420 Объявляет — TArray<UBTDecorator*> DecoratorInstances;
421 Объявляет — TArray<FBTDecoratorLogic> DecoratorOperations;
423 Цикл — for (int32 i = 0; i < GraphNode->Decorators.Num(); i++)
425   Объявляет — UBehaviorTreeGraphNode* MyNode = GraphNode->Decorators[i];
426   Если (MyNode == NULL || !MyNode->bInjectedNode)
428     Переходит к следующей итерации — continue;
431   Объявляет — UBehaviorTreeGraphNode_Decorator* MyDecoratorNode = Cast<UBehaviorTreeGraphNode_Decorator>(MyNode);
432   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* MyCompositeNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(MyNode);
434   Если (MyDecoratorNode)
436     Вызывает MyDecoratorNode->CollectDecoratorData(DecoratorInstances, DecoratorOperations)
438   Иначе
438     Если (MyCompositeNode)
440       Вызывает MyCompositeNode->SetDecoratorData(RootNode, IntCastChecked<uint8>(ChildIdx))
442       Объявляет — FIntIntPair RangeData;
443       Записывает в RangeData.FirstIdx значение DecoratorInstances.Num()
445       Вызывает MyCompositeNode->CollectDecoratorData(DecoratorInstances, DecoratorOperations)
447       Записывает в RangeData.LastIdx значение DecoratorInstances.Num() - 1
448       Вызывает CompositeMap.Add(MyCompositeNode, RangeData)
452 Цикл — for (int32 i = 0; i < DecoratorInstances.Num(); i++)
454   Вызывает DecoratorInstances[i]->InitializeNode(RootNode, ExecutionIndex, 0, TreeDepth)
455   Вызывает DecoratorInstances[i]->InitializeParentLink(IntCastChecked<uint8>(ChildIdx))
456   Операция — ExecutionIndex++
460 Цикл — for (TMap<UBehaviorTreeGraphNode_CompositeDecorator*, FIntIntPair>::TIterator It(CompositeMap); It; ++It)
462   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* Node = It.Key();
463   Объявляет — const FIntIntPair& PairInfo = It.Value();
465   Если (DecoratorInstances.IsValidIndex(PairInfo.FirstIdx) && DecoratorInstances.IsValidIndex(PairInfo.LastIdx))
468     Записывает в Node->FirstExecutionIndex значение DecoratorInstances[PairInfo.FirstIdx]->GetExecutionIndex()
469     Записывает в Node->LastExecutionIndex значение DecoratorInstances[PairInfo.LastIdx]->GetExecutionIndex()
```

<a id="sym-1005666"></a>

## BTGraphHelpers::VerifyDecorators

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 474 · function

```
void BTGraphHelpers::VerifyDecorators(UBehaviorTreeGraphNode * GraphNode)
```

AST · строки 474–508

```
476 Объявляет — TArray<UBTDecorator*> DecoratorInstances;
477 Объявляет — TArray<FBTDecoratorLogic> DecoratorOperations;
479 Цикл — for (int32 i = 0; i < GraphNode->Decorators.Num(); i++)
481   Объявляет — UBehaviorTreeGraphNode* MyNode = GraphNode->Decorators[i];
482   Если (MyNode == NULL)
484     Переходит к следующей итерации — continue;
487   Вызывает DecoratorInstances.Reset()
488   Вызывает DecoratorOperations.Reset()
490   Объявляет — UBehaviorTreeGraphNode_Decorator* MyDecoratorNode = Cast<UBehaviorTreeGraphNode_Decorator>(MyNode);
491   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* MyCompositeNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(MyNode);
493   Если (MyDecoratorNode)
495     Вызывает MyDecoratorNode->CollectDecoratorData(DecoratorInstances, DecoratorOperations)
497   Иначе
497     Если (MyCompositeNode)
499       Вызывает MyCompositeNode->CollectDecoratorData(DecoratorInstances, DecoratorOperations)
502   Записывает в MyNode->bHasObserverError значение false
503   Цикл — for (int32 SubIdx = 0; SubIdx < DecoratorInstances.Num(); SubIdx++)
505     Записывает в MyNode->bHasObserverError значение MyNode->bHasObserverError || !DecoratorInstances[SubIdx]->IsFlowAbortModeValid()
```

<a id="sym-1005667"></a>

## BTGraphHelpers::CreateChildren

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 510 · function

```
void BTGraphHelpers::CreateChildren(UBehaviorTree * BTAsset,UBTCompositeNode * RootNode,const UBehaviorTreeGraphNode * RootEdNode,uint16 * ExecutionIndex,uint8 TreeDepth)
```

AST · строки 510–644

```
512 Если (RootEdNode == NULL)
514   Завершает вызов без значения
517 Вызывает RootNode->Children.Reset()
518 Вызывает RootNode->Services.Reset()
521 Если (RootEdNode->Services.Num())
523   Цикл — for (int32 ServiceIdx = 0; ServiceIdx < RootEdNode->Services.Num(); ServiceIdx++)
525     Объявляет — UBTService* ServiceInstance = RootEdNode->Services[ServiceIdx] ? Cast<UBTService>(RootEdNode->Services[ServiceIdx]->NodeInstance) : NULL;
526     Если (ServiceInstance)
528       Если (Cast<UBehaviorTree>(ServiceInstance->GetOuter()) == NULL)
530         Вызывает ServiceInstance->Rename(NULL, BTAsset)
532       Вызывает ServiceInstance->InitializeNode(RootNode, *ExecutionIndex, 0, TreeDepth)
533       Обновляет *ExecutionIndex операцией += с 1
535       Вызывает RootNode->Services.Add(ServiceInstance)
541 Объявляет — int32 ChildIdx = 0;
542 Цикл — for (int32 PinIdx = 0; PinIdx < RootEdNode->Pins.Num(); PinIdx++)
544   Объявляет — UEdGraphPin* Pin = RootEdNode->Pins[PinIdx];
545   Если (Pin->Direction != EGPD_Output)
547     Переходит к следующей итерации — continue;
551   Вызывает Pin->LinkedTo.Sort(FCompareNodeXLocation())
553   Цикл — for (int32 Index = 0; Index < Pin->LinkedTo.Num(); ++Index)
555     Объявляет — UBehaviorTreeGraphNode* GraphNode = Cast<UBehaviorTreeGraphNode>(Pin->LinkedTo[Index]->GetOwningNode());
556     Если (GraphNode == NULL)
558       Переходит к следующей итерации — continue;
561     Объявляет — UBTTaskNode* TaskInstance = Cast<UBTTaskNode>(GraphNode->NodeInstance);
562     Если (TaskInstance && Cast<UBehaviorTree>(TaskInstance->GetOuter()) == NULL)
564       Вызывает TaskInstance->Rename(NULL, BTAsset)
567     Объявляет — UBTCompositeNode* CompositeInstance = Cast<UBTCompositeNode>(GraphNode->NodeInstance);
568     Если (CompositeInstance && Cast<UBehaviorTree>(CompositeInstance->GetOuter()) == NULL)
570       Вызывает CompositeInstance->Rename(NULL, BTAsset)
573     Если (TaskInstance == NULL && CompositeInstance == NULL)
575       Переходит к следующей итерации — continue;
579     Объявляет — TArray<UBTDecorator*> DecoratorInstances;
580     Объявляет — TArray<FBTDecoratorLogic> DecoratorOperations;
581     Вызывает CollectDecorators(BTAsset, GraphNode, DecoratorInstances, DecoratorOperations, true, RootNode, ExecutionIndex, TreeDepth, ChildIdx)
584     Объявляет — FBTCompositeChild& ChildInfo = RootNode->Children.AddDefaulted_GetRef();
585     Записывает в ChildInfo.ChildComposite значение CompositeInstance
586     Записывает в ChildInfo.ChildTask значение TaskInstance
587     Записывает в ChildInfo.Decorators значение DecoratorInstances
588     Записывает в ChildInfo.DecoratorOps значение DecoratorOperations
590     Объявляет — UBTNode* ChildNode = CompositeInstance ? (UBTNode*)CompositeInstance : (UBTNode*)TaskInstance;
591     Если (ChildNode && Cast<UBehaviorTree>(ChildNode->GetOuter()) == NULL)
593       Вызывает ChildNode->Rename(NULL, BTAsset)
596     Вызывает InitializeInjectedNodes(GraphNode, RootNode, *ExecutionIndex, TreeDepth, ChildIdx)
599     Объявляет — UBTTask_RunBehavior* SubtreeTask = Cast<UBTTask_RunBehavior>(TaskInstance);
600     Если (SubtreeTask)
602       Обновляет *ExecutionIndex операцией += с IntCastChecked<uint16>(SubtreeTask->GetInjectedNodesCount())
606     Если (TaskInstance)
608       Вызывает TaskInstance->Services.Reset()
610       Цикл — for (int32 ServiceIdx = 0; ServiceIdx < GraphNode->Services.Num(); ServiceIdx++)
612         Объявляет — UBTService* ServiceInstance = GraphNode->Services[ServiceIdx] ? Cast<UBTService>(GraphNode->Services[ServiceIdx]->NodeInstance) : NULL;
613         Если (ServiceInstance)
615           Если (Cast<UBehaviorTree>(ServiceInstance->GetOuter()) == NULL)
617             Вызывает ServiceInstance->Rename(NULL, BTAsset)
620           Вызывает ServiceInstance->InitializeNode(RootNode, *ExecutionIndex, 0, TreeDepth)
621           Вызывает ServiceInstance->InitializeParentLink(IntCastChecked<uint8>(ChildIdx))
622           Обновляет *ExecutionIndex операцией += с 1
624           Вызывает TaskInstance->Services.Add(ServiceInstance)
630     Вызывает ChildNode->InitializeNode(RootNode, *ExecutionIndex, 0, TreeDepth)
631     Обновляет *ExecutionIndex операцией += с 1
632     Операция — ChildIdx++
634     Вызывает VerifyDecorators(GraphNode)
636     Если (CompositeInstance)
638       Вызывает CreateChildren(BTAsset, CompositeInstance, GraphNode, ExecutionIndex, TreeDepth + 1)
640       Вызывает CompositeInstance->InitializeComposite((*ExecutionIndex) - 1)
```

<a id="sym-1005668"></a>

## BTGraphHelpers::ClearRootLevelFlags

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 646 · function

```
void BTGraphHelpers::ClearRootLevelFlags(UBehaviorTreeGraph * Graph)
```

AST · строки 646–665

```
648 Цикл — for (int32 Index = 0; Index < Graph->Nodes.Num(); Index++)
650   Объявляет — UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(Graph->Nodes[Index]);
651   Если (BTNode)
653     Записывает в BTNode->bRootLevel значение false
655     Цикл — for (int32 SubIndex = 0; SubIndex < BTNode->Decorators.Num(); SubIndex++)
657       Объявляет — UBehaviorTreeGraphNode* SubNode = BTNode->Decorators[SubIndex];
658       Если (SubNode)
660         Записывает в SubNode->bRootLevel значение false
```

<a id="sym-1005669"></a>

## BTGraphHelpers::RebuildExecutionOrder

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 667 · function

```
void BTGraphHelpers::RebuildExecutionOrder(UBehaviorTreeGraphNode * RootEdNode,UBTCompositeNode * RootNode,uint16 * ExecutionIndex,uint8 TreeDepth)
```

AST · строки 667–758

```
669 Если (RootEdNode == NULL)
671   Завершает вызов без значения
675 Если (RootEdNode->Services.Num())
677   Цикл — for (int32 i = 0; i < RootEdNode->Services.Num(); i++)
679     Объявляет — UBTService* ServiceInstance = RootEdNode->Services[i] ? Cast<UBTService>(RootEdNode->Services[i]->NodeInstance) : NULL;
680     Если (ServiceInstance)
682       Вызывает ServiceInstance->InitializeNode(RootNode, *ExecutionIndex, 0, TreeDepth)
683       Обновляет *ExecutionIndex операцией += с 1
689 Объявляет — int32 ChildIdx = 0;
690 Цикл — for (int32 PinIdx = 0; PinIdx < RootEdNode->Pins.Num(); PinIdx++)
692   Объявляет — UEdGraphPin* Pin = RootEdNode->Pins[PinIdx];
693   Если (Pin->Direction != EGPD_Output)
695     Переходит к следующей итерации — continue;
699   Объявляет — TArray<UEdGraphPin*> SortedPins = Pin->LinkedTo;
700   Вызывает SortedPins.Sort(FCompareNodeXLocation())
702   Цикл — for (int32 Index = 0; Index < SortedPins.Num(); ++Index)
704     Объявляет — UBehaviorTreeGraphNode* GraphNode = Cast<UBehaviorTreeGraphNode>(SortedPins[Index]->GetOwningNode());
705     Если (GraphNode == NULL)
707       Переходит к следующей итерации — continue;
710     Объявляет — UBTTaskNode* TaskInstance = Cast<UBTTaskNode>(GraphNode->NodeInstance);
711     Объявляет — UBTCompositeNode* CompositeInstance = Cast<UBTCompositeNode>(GraphNode->NodeInstance);
712     Объявляет — UBTNode* ChildNode = CompositeInstance ? (UBTNode*)CompositeInstance : (UBTNode*)TaskInstance;
713     Если (ChildNode == NULL)
715       Переходит к следующей итерации — continue;
719     Объявляет — TArray<UBTDecorator*> DecoratorInstances;
720     Объявляет — TArray<FBTDecoratorLogic> DecoratorOperations;
721     Вызывает CollectDecorators(NULL, GraphNode, DecoratorInstances, DecoratorOperations, true, RootNode, ExecutionIndex, TreeDepth, ChildIdx)
724     Вызывает InitializeInjectedNodes(GraphNode, RootNode, *ExecutionIndex, TreeDepth, ChildIdx)
727     Объявляет — UBTTask_RunBehavior* SubtreeTask = Cast<UBTTask_RunBehavior>(TaskInstance);
728     Если (SubtreeTask)
730       Обновляет *ExecutionIndex операцией += с IntCastChecked<uint16>(SubtreeTask->GetInjectedNodesCount())
734     Если (TaskInstance && GraphNode->Services.Num())
736       Цикл — for (int32 ServiceIdx = 0; ServiceIdx < GraphNode->Services.Num(); ServiceIdx++)
738         Объявляет — UBTService* ServiceInstance = GraphNode->Services[ServiceIdx] ? Cast<UBTService>(GraphNode->Services[ServiceIdx]->NodeInstance) : NULL;
739         Если (ServiceInstance)
741           Вызывает ServiceInstance->InitializeNode(RootNode, *ExecutionIndex, 0, TreeDepth)
742           Обновляет *ExecutionIndex операцией += с 1
747     Вызывает ChildNode->InitializeNode(RootNode, *ExecutionIndex, 0, TreeDepth)
748     Обновляет *ExecutionIndex операцией += с 1
749     Операция — ChildIdx++
751     Если (CompositeInstance)
753       Вызывает RebuildExecutionOrder(GraphNode, CompositeInstance, ExecutionIndex, TreeDepth + 1)
754       Вызывает CompositeInstance->InitializeComposite((*ExecutionIndex) - 1)
```

<a id="sym-1005670"></a>

## BTGraphHelpers::FindGraphNodePin

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 760 · function

```
UEdGraphPin * BTGraphHelpers::FindGraphNodePin(UEdGraphNode * Node,EEdGraphPinDirection Dir)
```

AST · строки 760–773

```
762 Объявляет — UEdGraphPin* Pin = nullptr;
763 Цикл — for (int32 Idx = 0; Idx < Node->Pins.Num(); Idx++)
765   Если (Node->Pins[Idx]->Direction == Dir)
767     Записывает в Pin значение Node->Pins[Idx]
768     Выходит из ближайшего цикла или switch — break;
772 Возвращает Pin
```

<a id="sym-1005671"></a>

## BTGraphHelpers::SpawnMissingDecoratorNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 775 · function

```
void BTGraphHelpers::SpawnMissingDecoratorNodes(UBehaviorTreeGraphNode * GraphNode,const TArray<UBTDecorator * > & Decorators,const TArray<FBTDecoratorLogic> & DecoratorOps,UBehaviorTreeGraph * Graph)
```

AST · строки 775–811

```
777 Если (DecoratorOps.Num() == 0)
779   Цикл — for (int32 SubIdx = 0; SubIdx < Decorators.Num(); SubIdx++)
781     Объявляет — UBehaviorTreeGraphNode* DecoratorNode = NewObject<UBehaviorTreeGraphNode_Decorator>(Graph);
782     Вызывает GraphNode->AddSubNode(DecoratorNode, Graph)
783     Записывает в DecoratorNode->NodeInstance значение Decorators[SubIdx]
786 Иначе
788   Объявляет — int32 Idx = 0;
789   Цикл с условием — while (Idx < DecoratorOps.Num())
791     Если (DecoratorOps[Idx].Operation == EBTDecoratorLogic::Test)
793       Объявляет — UBehaviorTreeGraphNode* DecoratorNode = NewObject<UBehaviorTreeGraphNode_Decorator>(Graph);
794       Вызывает GraphNode->AddSubNode(DecoratorNode, Graph)
795       Записывает в DecoratorNode->NodeInstance значение Decorators[DecoratorOps[Idx].Number]
797       Операция — Idx++
799     Иначе
801       Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompositeNode = NewObject<UBehaviorTreeGraphNode_CompositeDecorator>(Graph);
802       Вызывает GraphNode->AddSubNode(CompositeNode, Graph)
804       Объявляет — const int32 NextIdx = CompositeNode->SpawnMissingNodes(Decorators, DecoratorOps, Idx);
805       Вызывает CompositeNode->BuildDescription()
807       Записывает в Idx значение NextIdx
```

<a id="sym-1005672"></a>

## BTGraphHelpers::SpawnMissingGraphNodesWorker

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 813 · function

```
UBehaviorTreeGraphNode * BTGraphHelpers::SpawnMissingGraphNodesWorker(UBTNode * Node,UBehaviorTreeGraphNode * ParentGraphNode,int32 ChildIdx,int32 ParentDecoratorCount,UBehaviorTreeGraph * Graph)
```

AST · строки 813–885

```
815 Если (Node == nullptr)
817   Возвращает nullptr
820 Объявляет — UBehaviorTreeGraphNode* GraphNode = nullptr;
822 Объявляет — UBTCompositeNode* CompositeNode = Cast<UBTCompositeNode>(Node);
823 Если (Node->IsA(UBTComposite_SimpleParallel::StaticClass()))
825   Объявляет — FGraphNodeCreator<UBehaviorTreeGraphNode_SimpleParallel> NodeBuilder(*Graph);
826   Записывает в GraphNode значение NodeBuilder.CreateNode()
827   Вызывает NodeBuilder.Finalize()
829 Иначе
829   Если (CompositeNode)
831     Объявляет — FGraphNodeCreator<UBehaviorTreeGraphNode_Composite> NodeBuilder(*Graph);
832     Записывает в GraphNode значение NodeBuilder.CreateNode()
833     Вызывает NodeBuilder.Finalize()
835   Иначе
835     Если (Node->IsA(UBTTask_RunBehavior::StaticClass()))
837       Объявляет — FGraphNodeCreator<UBehaviorTreeGraphNode_SubtreeTask> NodeBuilder(*Graph);
838       Записывает в GraphNode значение NodeBuilder.CreateNode()
839       Вызывает NodeBuilder.Finalize()
841     Иначе
843       Объявляет — FGraphNodeCreator<UBehaviorTreeGraphNode_Task> NodeBuilder(*Graph);
844       Записывает в GraphNode значение NodeBuilder.CreateNode()
845       Вызывает NodeBuilder.Finalize()
848 Если (GraphNode)
850   Объявляет — const int32 ParentSubNodes = ParentGraphNode->Services.Num() + ParentGraphNode->Decorators.Num();
851   Записывает в GraphNode->NodePosX значение ParentGraphNode->NodePosX + ChildIdx * 400
852   Записывает в GraphNode->NodePosY значение ParentGraphNode->NodePosY + (ParentDecoratorCount + ParentSubNodes + 1) * 75
853   Записывает в GraphNode->NodeInstance значение Node
856 Если (CompositeNode)
858   Цикл — for (int32 SubIdx = 0; SubIdx < CompositeNode->Services.Num(); SubIdx++)
860     Объявляет — UBehaviorTreeGraphNode* ServiceNode = NewObject<UBehaviorTreeGraphNode_Service>(Graph);
861     Записывает в ServiceNode->NodeInstance значение CompositeNode->Services[SubIdx]
862     Вызывает GraphNode->AddSubNode(ServiceNode, Graph)
865   Объявляет — UEdGraphPin* OutputPin = FindGraphNodePin(GraphNode, EGPD_Output);
867   Цикл — for (int32 Idx = 0; Idx < CompositeNode->Children.Num(); Idx++)
869     Объявляет — UBTNode* ChildNode = CompositeNode->GetChildNode(Idx);
870     Объявляет — UBehaviorTreeGraphNode* ChildGraphNode = SpawnMissingGraphNodesWorker(ChildNode, GraphNode, Idx, ParentDecoratorCount + CompositeNode->Children[Idx].Decorators.Num(), Graph);
873     Вызывает SpawnMissingDecoratorNodes(ChildGraphNode, CompositeNode->Children[Idx].Decorators, CompositeNode->Children[Idx].DecoratorOps, Graph)
878     Объявляет — UEdGraphPin* ChildInputPin = FindGraphNodePin(ChildGraphNode, EGPD_Input);
880     Вызывает OutputPin->MakeLinkTo(ChildInputPin)
884 Возвращает GraphNode
```

<a id="sym-1005673"></a>

## BTGraphHelpers::SpawnMissingGraphNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 887 · function

```
UBehaviorTreeGraphNode * BTGraphHelpers::SpawnMissingGraphNodes(UBehaviorTree * Asset,UBehaviorTreeGraphNode * ParentGraphNode,UBehaviorTreeGraph * Graph)
```

AST · строки 887–898

```
889 Если (ParentGraphNode == nullptr || Asset == nullptr)
891   Возвращает nullptr
894 Объявляет — UBehaviorTreeGraphNode* GraphNode = SpawnMissingGraphNodesWorker(Asset->RootNode, ParentGraphNode, 0, Asset->RootDecorators.Num(), Graph);
895 Вызывает SpawnMissingDecoratorNodes(GraphNode, Asset->RootDecorators, Asset->RootDecoratorOps, Graph)
897 Возвращает GraphNode
```

<a id="sym-1005674"></a>

## UBehaviorTreeGraph::CreateBTFromGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 902 · function

```
void UBehaviorTreeGraph::CreateBTFromGraph(UBehaviorTreeGraphNode * RootEdNode)
```

AST · строки 902–959

```
904 Объявляет — UBehaviorTree* BTAsset = Cast<UBehaviorTree>(GetOuter());
907 Записывает в BTAsset->RootNode значение nullptr
908 Вызывает BTAsset->RootDecorators.Empty()
909 Вызывает BTAsset->RootDecoratorOps.Empty()
911 Если (RootEdNode != nullptr)
914   Объявляет — uint16 ExecutionIndex = 0;
916   Записывает в BTAsset->RootNode значение Cast<UBTCompositeNode>(RootEdNode->NodeInstance)
917   Если (BTAsset->RootNode)
919     Вызывает BTAsset->RootNode->InitializeNode(/*ParentNode*/nullptr, ExecutionIndex, /*MemoryOffset*/0 , /*TreeDepth*/0)
920     Операция — ExecutionIndex++
924   Объявляет — uint16 DummyExecutionIndex = MAX_uint16;
925   Вызывает BTGraphHelpers::CollectDecorators(BTAsset , RootEdNode , MutableView(BTAsset->RootDecorators) , BTAsset->RootDecoratorOps , /*bInitializeNodes*/false , /*RootNode*/nullptr , &DummyExecutionIndex , /*TreeDepth*/0 , /*ChildIdx*/0)
936   Вызывает BTGraphHelpers::CreateChildren(BTAsset, BTAsset->RootNode, RootEdNode, &ExecutionIndex, /*TreeDepth*/1)
939   Вызывает BTGraphHelpers::ClearRootLevelFlags(this)
941   Записывает в RootEdNode->bRootLevel значение true
942   Цикл — for (int32 Index = 0; Index < RootEdNode->Decorators.Num(); Index++)
944     Объявляет — UBehaviorTreeGraphNode* Node = RootEdNode->Decorators[Index];
945     Если (Node)
947       Записывает в Node->bRootLevel значение true
951   Если (BTAsset->RootNode)
953     Вызывает BTAsset->RootNode->InitializeComposite(ExecutionIndex - 1)
958 Вызывает RemoveOrphanedNodes()
```

<a id="sym-1005675"></a>

## UBehaviorTreeGraph::CollectAllNodeInstances

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 961 · function

```
void UBehaviorTreeGraph::CollectAllNodeInstances(TSet<UObject * > & NodeInstances)
```

AST · строки 961–987

```
963 Вызывает Super::CollectAllNodeInstances(NodeInstances)
965 Перебор — for (UEdGraphNode* EdGraphNode : Nodes)
967   Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(EdGraphNode);
968   Если (BTGraphNode != nullptr)
970     Перебор — for (UBehaviorTreeGraphNode* BTDecoratorGraphNode : BTGraphNode->Decorators)
972       Объявляет — UEdGraph* EdSubGraph = BTDecoratorGraphNode->GetBoundGraph();
973       Если (EdSubGraph != nullptr)
975         Перебор — for (UEdGraphNode* SubGraphNode : EdSubGraph->Nodes)
977           Объявляет — const UBehaviorTreeDecoratorGraphNode_Decorator* DecoratorNode = Cast<const UBehaviorTreeDecoratorGraphNode_Decorator>(SubGraphNode);
978           Если (DecoratorNode && DecoratorNode->NodeInstance)
980             Вызывает NodeInstances.Add(DecoratorNode->NodeInstance)
```

<a id="sym-1005676"></a>

## UBehaviorTreeGraph::SpawnMissingNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 989 · function

```
void UBehaviorTreeGraph::SpawnMissingNodes()
```

AST · строки 989–1013

```
991 Объявляет — UBehaviorTree* BTAsset = Cast<UBehaviorTree>(GetOuter());
992 Если (BTAsset)
994   Объявляет — UBehaviorTreeGraphNode* RootNode = nullptr;
995   Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
997     Записывает в RootNode значение Cast<UBehaviorTreeGraphNode_Root>(Nodes[Idx])
998     Если (RootNode)
1000       Выходит из ближайшего цикла или switch — break;
1004   Объявляет — UBehaviorTreeGraphNode* SpawnedRootNode = BTGraphHelpers::SpawnMissingGraphNodes(BTAsset, RootNode, this);
1005   Если (RootNode && SpawnedRootNode)
1007     Объявляет — UEdGraphPin* RootOutPin = FindGraphNodePin(RootNode, EGPD_Output);
1008     Объявляет — UEdGraphPin* SpawnedInPin = FindGraphNodePin(SpawnedRootNode, EGPD_Input);
1010     Вызывает RootOutPin->MakeLinkTo(SpawnedInPin)
```

<a id="sym-1005677"></a>

## UBehaviorTreeGraph::SpawnMissingNodesForParallel

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1015 · function

```
void UBehaviorTreeGraph::SpawnMissingNodesForParallel()
```

AST · строки 1015–1074

```
1017 Объявляет — UBehaviorTree* BTAsset = Cast<UBehaviorTree>(GetOuter());
1018 Если (BTAsset)
1020   Объявляет — TArray<UBehaviorTreeGraphNode_SimpleParallel*> FixNodes;
1021   Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
1023     Объявляет — UBehaviorTreeGraphNode_SimpleParallel* ParallelNode = Cast<UBehaviorTreeGraphNode_SimpleParallel>(Nodes[Idx]);
1024     Если (ParallelNode)
1026       Объявляет — UEdGraphPin* BackgroundPin = ParallelNode->GetOutputPin(1);
1027       Если (BackgroundPin && BackgroundPin->LinkedTo.Num() == 0)
1029         Вызывает FixNodes.Add(ParallelNode)
1034   Цикл — for (int32 Idx = 0; Idx < FixNodes.Num(); Idx++)
1036     Объявляет — UBehaviorTreeGraphNode_SimpleParallel* ParallelNode = FixNodes[Idx];
1037     Объявляет — UBTComposite_SimpleParallel* ParallelInstance = Cast<UBTComposite_SimpleParallel>(ParallelNode->NodeInstance);
1038     Если (ParallelInstance)
1040       Объявляет — int32 XOffset = 200;
1042       Объявляет — UEdGraphPin* MainTaskPin = ParallelNode->GetOutputPin(0);
1043       Если (MainTaskPin && MainTaskPin->LinkedTo.Num())
1045         Объявляет — UBehaviorTreeGraphNode* MainTaskNode = Cast<UBehaviorTreeGraphNode>(MainTaskPin->LinkedTo[0]->GetOwningNode());
1046         Если (MainTaskNode)
1048           Объявляет — const int32 Width = MainTaskNode->DEPRECATED_NodeWidget.IsValid() ? static_cast<int32>(MainTaskNode->DEPRECATED_NodeWidget.Pin()->GetDesiredSize().X) : 200;
1049           Записывает в XOffset значение MainTaskNode->NodePosX - ParallelNode->NodePosX + Width + 20
1053       Объявляет — FGraphNodeCreator<UBehaviorTreeGraphNode_Task> NodeBuilder(*this);
1054       Объявляет — UBehaviorTreeGraphNode_Task* WaitTaskNode = NodeBuilder.CreateNode();
1055       Записывает в WaitTaskNode->ClassData значение FGraphNodeClassData(UBTTask_Wait::StaticClass(), "")
1056       Вызывает NodeBuilder.Finalize()
1058       Объявляет — const int32 ParentHeight = ParallelNode->DEPRECATED_NodeWidget.IsValid() ? static_cast<int32>(ParallelNode->DEPRECATED_NodeWidget.Pin()->GetDesiredSize().Y) : 200;
1059       Записывает в WaitTaskNode->NodePosX значение ParallelNode->NodePosX + XOffset
1060       Записывает в WaitTaskNode->NodePosY значение ParallelNode->NodePosY + ParentHeight + 20
1062       Объявляет — UBTTask_Wait* WaitTaskInstance = Cast<UBTTask_Wait>(WaitTaskNode->NodeInstance);
1063       Если (WaitTaskInstance)
1065         Записывает в WaitTaskInstance->WaitTime значение (ParallelInstance->FinishMode == EBTParallelMode::WaitForBackground) ? 0.5f : 60.0f
1068       Объявляет — UEdGraphPin* BackgroundPin = ParallelNode->GetOutputPin(1);
1069       Объявляет — UEdGraphPin* InputPin = WaitTaskNode->GetInputPin();
1070       Вызывает BackgroundPin->MakeLinkTo(InputPin)
```

<a id="sym-1005678"></a>

## UBehaviorTreeGraph::UpdateAbortHighlight

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1076 · function

```
void UBehaviorTreeGraph::UpdateAbortHighlight(struct FAbortDrawHelper & Mode0,struct FAbortDrawHelper & Mode1)
```

AST · строки 1076–1093

```
1078 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
1080   Объявляет — UBehaviorTreeGraphNode* Node = Cast<UBehaviorTreeGraphNode>(Nodes[Index]);
1081   Объявляет — UBTNode* NodeInstance = Node ? Cast<UBTNode>(Node->NodeInstance) : NULL;
1082   Если (NodeInstance)
1084     Объявляет — const uint16 ExecIndex = NodeInstance->GetExecutionIndex();
1086     Записывает в Node->bHighlightInAbortRange0 значение (ExecIndex != MAX_uint16) && (ExecIndex >= Mode0.AbortStart) && (ExecIndex <= Mode0.AbortEnd)
1087     Записывает в Node->bHighlightInAbortRange1 значение (ExecIndex != MAX_uint16) && (ExecIndex >= Mode1.AbortStart) && (ExecIndex <= Mode1.AbortEnd)
1088     Записывает в Node->bHighlightInSearchRange0 значение (ExecIndex != MAX_uint16) && (ExecIndex >= Mode0.SearchStart) && (ExecIndex <= Mode0.SearchEnd)
1089     Записывает в Node->bHighlightInSearchRange1 значение (ExecIndex != MAX_uint16) && (ExecIndex >= Mode1.SearchStart) && (ExecIndex <= Mode1.SearchEnd)
1090     Записывает в Node->bHighlightInSearchTree значение false
```

<a id="sym-1005679"></a>

## UBehaviorTreeGraph::UpdateInjectedNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1095 · function

```
bool UBehaviorTreeGraph::UpdateInjectedNodes()
```

AST · строки 1095–1109

```
1097 Объявляет — bool bHasUpdated = false;
1098 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
1100   Объявляет — UBehaviorTreeGraphNode_SubtreeTask* Node = Cast<UBehaviorTreeGraphNode_SubtreeTask>(Nodes[Index]);
1101   Если (Node)
1103     Объявляет — const bool bUpdatedSubTree = Node->UpdateInjectedNodes();
1104     Записывает в bHasUpdated значение bHasUpdated || bUpdatedSubTree
1108 Возвращает bHasUpdated
```

<a id="sym-1005680"></a>

## UBehaviorTreeGraph::FindInjectedNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1111 · function

```
UEdGraphNode * UBehaviorTreeGraph::FindInjectedNode(int32 Index)
```

AST · строки 1111–1123

```
1113 Цикл — for (int32 NodeIdx = 0; NodeIdx < Nodes.Num(); NodeIdx++)
1115   Объявляет — UBehaviorTreeGraphNode* MyNode = Cast<UBehaviorTreeGraphNode>(Nodes[NodeIdx]);
1116   Если (MyNode && MyNode->bRootLevel)
1118     Возвращает MyNode->Decorators.IsValidIndex(Index) ? MyNode->Decorators[Index] : NULL
1122 Возвращает NULL
```

<a id="sym-1005681"></a>

## UBehaviorTreeGraph::RebuildExecutionOrder

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1125 · function

```
void UBehaviorTreeGraph::RebuildExecutionOrder()
```

AST · строки 1125–1176

```
1128 Объявляет — UBehaviorTreeGraphNode_Root* RootNode = NULL;
1129 Цикл — for (int32 Index = 0; Index < Nodes.Num(); ++Index)
1131   Объявляет — UBehaviorTreeGraphNode* Node = Cast<UBehaviorTreeGraphNode>(Nodes[Index]);
1132   Если (Node == nullptr)
1134     Переходит к следующей итерации — continue;
1134     Операция — ;
1138   Объявляет — UBTNode* NodeInstance = Cast<UBTNode>(Node->NodeInstance);
1139   Если (NodeInstance)
1142     Вызывает NodeInstance->InitializeNode(NULL, MAX_uint16, 0, 0)
1146   Если (RootNode == NULL)
1148     Записывает в RootNode значение Cast<UBehaviorTreeGraphNode_Root>(Nodes[Index])
1151   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompositeDecorator = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(Nodes[Index]);
1152   Если (CompositeDecorator)
1154     Вызывает CompositeDecorator->ResetExecutionRange()
1158 Если (RootNode && RootNode->Pins.Num() > 0 && RootNode->Pins[0]->LinkedTo.Num() > 0)
1160   Объявляет — UBehaviorTreeGraphNode* Node = Cast<UBehaviorTreeGraphNode>(RootNode->Pins[0]->LinkedTo[0]->GetOwningNode());
1161   Если (Node)
1163     Объявляет — UBTCompositeNode* BTNode = Cast<UBTCompositeNode>(Node->NodeInstance);
1164     Если (BTNode)
1166       Объявляет — uint16 ExecutionIndex = 0;
1167       Объявляет — uint8 TreeDepth = 0;
1169       Вызывает BTNode->InitializeNode(NULL, ExecutionIndex, 0, TreeDepth)
1170       Операция — ExecutionIndex++
1172       Вызывает BTGraphHelpers::RebuildExecutionOrder(Node, BTNode, &ExecutionIndex, TreeDepth)
```

<a id="sym-1005682"></a>

## UBehaviorTreeGraph::RebuildChildOrder

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1178 · function

```
void UBehaviorTreeGraph::RebuildChildOrder(UEdGraphNode * ParentNode)
```

AST · строки 1178–1201

```
1180 Объявляет — bool bUpdateExecutionOrder = false;
1181 Если (ParentNode)
1183   Цикл — for (int32 PinIdx = 0; PinIdx < ParentNode->Pins.Num(); PinIdx++)
1185     Объявляет — UEdGraphPin* Pin = ParentNode->Pins[PinIdx];
1186     Если (Pin->Direction == EGPD_Output)
1188       Объявляет — TArray<UEdGraphPin*> PrevOrder(Pin->LinkedTo);
1189       Вызывает Pin->LinkedTo.Sort(FCompareNodeXLocation())
1191       Записывает в bUpdateExecutionOrder значение bUpdateExecutionOrder || (PrevOrder != Pin->LinkedTo)
1196 Если (bUpdateExecutionOrder)
1198   Вызывает UpdateAsset(KeepRebuildCounter)
1199   Вызывает Modify()
```

<a id="sym-1005683"></a>

## UBehaviorTreeGraph::PostEditUndo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1204 · function

```
void UBehaviorTreeGraph::PostEditUndo()
```

AST · строки 1204–1211

```
1206 Вызывает Super::PostEditUndo()
1209 Вызывает UpdateAsset(KeepRebuildCounter)
1210 Вызывает Modify()
```

<a id="sym-1005684"></a>

## BTAutoArrangeHelpers::AutoArrangeNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1222 · function

```
void BTAutoArrangeHelpers::AutoArrangeNodes(UBehaviorTreeGraphNode * ParentNode,FNodeBoundsInfo & BBoxTree,float PosX,float PosY)
```

AST · строки 1222–1243

```
1224 Объявляет — int32 BBoxIndex = 0;
1226 Объявляет — UEdGraphPin* Pin = BTGraphHelpers::FindGraphNodePin(ParentNode, EGPD_Output);
1227 Если (Pin)
1229   Объявляет — SGraphNode::FNodeSet NodeFilter;
1230   Объявляет — TArray<UEdGraphPin*> TempLinkedTo = Pin->LinkedTo;
1231   Цикл — for (int32 Idx = 0; Idx < TempLinkedTo.Num(); Idx++)
1233     Объявляет — UBehaviorTreeGraphNode* GraphNode = Cast<UBehaviorTreeGraphNode>(TempLinkedTo[Idx]->GetOwningNode());
1234     Если (GraphNode && BBoxTree.Children.Num() > 0)
1236       Вызывает AutoArrangeNodes(GraphNode, BBoxTree.Children[BBoxIndex], PosX, PosY + GraphNode->DEPRECATED_NodeWidget.Pin()->GetDesiredSize().Y * 2.5f)
1237       Вызывает GraphNode->DEPRECATED_NodeWidget.Pin()->MoveTo(FDeprecateSlateVector2D(BBoxTree.Children[BBoxIndex].SubGraphBBox.X / 2.f - GraphNode->DEPRECATED_NodeWidget.Pin()->GetDesiredSize().X / 2.f + PosX, PosY), NodeFilter)
1238       Обновляет PosX операцией += с BBoxTree.Children[BBoxIndex].SubGraphBBox.X + 20.f
1239       Операция — BBoxIndex++
```

<a id="sym-1005685"></a>

## BTAutoArrangeHelpers::GetNodeSizeInfo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1245 · function

```
void BTAutoArrangeHelpers::GetNodeSizeInfo(UBehaviorTreeGraphNode * ParentNode,FNodeBoundsInfo & BBoxTree)
```

AST · строки 1245–1280

```
1247 Записывает в BBoxTree.SubGraphBBox значение ParentNode->DEPRECATED_NodeWidget.Pin()->GetDesiredSize()
1248 Объявляет — float LevelWidth = 0;
1249 Объявляет — float LevelHeight = 0;
1251 Объявляет — UEdGraphPin* Pin = BTGraphHelpers::FindGraphNodePin(ParentNode, EGPD_Output);
1252 Если (Pin)
1254   Вызывает Pin->LinkedTo.Sort(FCompareNodeXLocation())
1255   Цикл — for (int32 Idx = 0; Idx < Pin->LinkedTo.Num(); Idx++)
1257     Объявляет — UBehaviorTreeGraphNode* GraphNode = Cast<UBehaviorTreeGraphNode>(Pin->LinkedTo[Idx]->GetOwningNode());
1258     Если (GraphNode)
1260       Объявляет — const int32 ChildIdx = BBoxTree.Children.Add(FNodeBoundsInfo());
1261       Объявляет — FNodeBoundsInfo& ChildBounds = BBoxTree.Children[ChildIdx];
1263       Вызывает GetNodeSizeInfo(GraphNode, ChildBounds)
1265       Обновляет LevelWidth операцией += с ChildBounds.SubGraphBBox.X + 20.f
1266       Если (ChildBounds.SubGraphBBox.Y > LevelHeight)
1268         Записывает в LevelHeight значение ChildBounds.SubGraphBBox.Y
1273   Если (LevelWidth > BBoxTree.SubGraphBBox.X)
1275     Записывает в BBoxTree.SubGraphBBox.X значение LevelWidth
1278   Обновляет BBoxTree.SubGraphBBox.Y операцией += с LevelHeight
```

<a id="sym-1005686"></a>

## UBehaviorTreeGraph::AutoArrange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1283 · function

```
void UBehaviorTreeGraph::AutoArrange()
```

AST · строки 1283–1308

```
1285 Объявляет — UBehaviorTreeGraphNode* RootNode = nullptr;
1286 Цикл — for (int32 Idx = 0; Idx < Nodes.Num(); Idx++)
1288   Записывает в RootNode значение Cast<UBehaviorTreeGraphNode_Root>(Nodes[Idx])
1289   Если (RootNode)
1291     Выходит из ближайшего цикла или switch — break;
1295 Если (!RootNode)
1297   Завершает вызов без значения
1300 Объявляет — BTAutoArrangeHelpers::FNodeBoundsInfo BBoxTree;
1301 Вызывает BTAutoArrangeHelpers::GetNodeSizeInfo(RootNode, BBoxTree)
1302 Вызывает BTAutoArrangeHelpers::AutoArrangeNodes(RootNode, BBoxTree, 0, RootNode->DEPRECATED_NodeWidget.Pin()->GetDesiredSize().Y * 2.5f)
1304 Записывает в RootNode->NodePosX значение static_cast<int32>(BBoxTree.SubGraphBBox.X / 2.f - RootNode->DEPRECATED_NodeWidget.Pin()->GetDesiredSize().X / 2.f)
1305 Записывает в RootNode->NodePosY значение 0
1307 Вызывает RootNode->DEPRECATED_NodeWidget.Pin()->GetOwnerPanel()->ZoomToFit(/*bOnlySelection=*/ false)
```

<a id="sym-1005687"></a>

## UBehaviorTreeGraph::OnSubNodeDropped

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1310 · function

```
void UBehaviorTreeGraph::OnSubNodeDropped()
```

AST · строки 1310–1317

```
1312 Вызывает Super::OnSubNodeDropped()
1314 Объявляет — FAbortDrawHelper EmptyMode;
1315 Вызывает UpdateAsset(UBehaviorTreeGraph::ClearDebuggerFlags)
1316 Вызывает UpdateAbortHighlight(EmptyMode, EmptyMode)
```

<a id="sym-1005688"></a>

## UBehaviorTreeGraph::UpdateVersion

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1319 · function

```
void UBehaviorTreeGraph::UpdateVersion()
```

AST · строки 1319–1350

```
1321 Если (!bIsUsingModCounter)
1323   Записывает в bIsUsingModCounter значение true
1324   Записывает в GraphVersion значение BTGraphVersion::Initial
1327 Если (GraphVersion == BTGraphVersion::Latest)
1329   Завершает вызов без значения
1333 Если (GraphVersion < BTGraphVersion::UnifiedSubNodes)
1335   Вызывает UpdateVersion_UnifiedSubNodes()
1338 Если (GraphVersion < BTGraphVersion::InnerGraphWhitespace)
1340   Вызывает UpdateVersion_InnerGraphWhitespace()
1343 Если (GraphVersion < BTGraphVersion::RunBehaviorInSeparateGraph)
1345   Вызывает UpdateVersion_RunBehaviorInSeparateGraph()
1348 Записывает в GraphVersion значение BTGraphVersion::Latest
1349 Вызывает Modify()
```

<a id="sym-1005689"></a>

## UBehaviorTreeGraph::MarkVersion

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1352 · function

```
void UBehaviorTreeGraph::MarkVersion()
```

AST · строки 1352–1356

```
1354 Записывает в GraphVersion значение BTGraphVersion::Latest
1355 Записывает в bIsUsingModCounter значение true
```

<a id="sym-1005690"></a>

## UBehaviorTreeGraph::UpdateVersion_UnifiedSubNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1358 · function

```
void UBehaviorTreeGraph::UpdateVersion_UnifiedSubNodes()
```

AST · строки 1358–1380

```
1360 Цикл — for (int32 NodeIdx = 0; NodeIdx < Nodes.Num(); NodeIdx++)
1362   Объявляет — UBehaviorTreeGraphNode* MyNode = Cast<UBehaviorTreeGraphNode>(Nodes[NodeIdx]);
1363   Если (MyNode == nullptr)
1365     Переходит к следующей итерации — continue;
1368   Вызывает MyNode->SubNodes.Reset(MyNode->Decorators.Num() + MyNode->Services.Num())
1370   Цикл — for (int32 SubIdx = 0; SubIdx < MyNode->Decorators.Num(); SubIdx++)
1372     Вызывает MyNode->SubNodes.Add(MyNode->Decorators[SubIdx])
1375   Цикл — for (int32 SubIdx = 0; SubIdx < MyNode->Services.Num(); SubIdx++)
1377     Вызывает MyNode->SubNodes.Add(MyNode->Services[SubIdx])
```

<a id="sym-1005691"></a>

## UBehaviorTreeGraph::UpdateVersion_InnerGraphWhitespace

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraph.cpp, строка 1382 · function

```
void UBehaviorTreeGraph::UpdateVersion_InnerGraphWhitespace()
```

AST · строки 1382–1402

```
1384 Цикл — for (int32 NodeIdx = 0; NodeIdx < Nodes.Num(); NodeIdx++)
1386   Объявляет — UBehaviorTreeGraphNode* MyNode = Cast<UBehaviorTreeGraphNode>(Nodes[NodeIdx]);
1387   Если (MyNode)
1389     Цикл — for (int32 SubIdx = 0; SubIdx < MyNode->SubNodes.Num(); SubIdx++)
1391       Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* InnerGraphNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(MyNode->SubNodes[SubIdx]);
1392       Объявляет — int32 DummyIdx = INDEX_NONE;
1394       Если (InnerGraphNode && InnerGraphNode->BoundGraph && InnerGraphNode->BoundGraph->GetName().FindChar(TEXT(' '), DummyIdx))
1397         Вызывает InnerGraphNode->BoundGraph->Rename(TEXT("CompositeDecorator"), InnerGraphNode)
```

<a id="sym-1005692"></a>

## UBehaviorTreeGraphNode::UBehaviorTreeGraphNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 27 · function

```
UBehaviorTreeGraphNode::UBehaviorTreeGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–50

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в bHighlightInAbortRange0 значение false
30 Записывает в bHighlightInAbortRange1 значение false
31 Записывает в bHighlightInSearchRange0 значение false
32 Записывает в bHighlightInSearchRange1 значение false
33 Записывает в bHighlightInSearchTree значение false
34 Записывает в bHighlightChildNodeIndices значение false
35 Записывает в bRootLevel значение false
36 Записывает в bInjectedNode значение false
37 Записывает в bHasObserverError значение false
38 Записывает в bHasBreakpoint значение false
39 Записывает в bIsBreakpointEnabled значение false
40 Записывает в bDebuggerMarkCurrentlyActive значение false
41 Записывает в bDebuggerMarkPreviouslyActive значение false
42 Записывает в bDebuggerMarkFlashActive значение false
43 Записывает в bDebuggerMarkSearchSucceeded значение false
44 Записывает в bDebuggerMarkSearchFailed значение false
45 Записывает в bDebuggerMarkSearchTrigger значение false
46 Записывает в bDebuggerMarkSearchFailedTrigger значение false
47 Записывает в DebuggerSearchPathIndex значение -1
48 Записывает в DebuggerSearchPathSize значение 0
49 Записывает в DebuggerUpdateCounter значение -1
```

<a id="sym-1005693"></a>

## UBehaviorTreeGraphNode::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 52 · function

```
void UBehaviorTreeGraphNode::AllocateDefaultPins()
```

AST · строки 52–56

```
54 Вызывает CreatePin(EGPD_Input, UBehaviorTreeEditorTypes::PinCategory_MultipleNodes, TEXT("In"))
55 Вызывает CreatePin(EGPD_Output, UBehaviorTreeEditorTypes::PinCategory_MultipleNodes, TEXT("Out"))
```

<a id="sym-1005694"></a>

## UBehaviorTreeGraphNode::InitializeInstance

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 58 · function

```
void UBehaviorTreeGraphNode::InitializeInstance()
```

AST · строки 58–68

```
60 Объявляет — UBTNode* BTNode = Cast<UBTNode>(NodeInstance);
61 Объявляет — UBehaviorTree* BTAsset = BTNode ? Cast<UBehaviorTree>(BTNode->GetOuter()) : nullptr;
62 Если (BTNode && BTAsset)
64   Вызывает BTNode->InitializeFromAsset(*BTAsset)
65   Вызывает BTNode->InitializeNode(NULL, MAX_uint16, 0, 0)
66   Вызывает BTNode->OnNodeCreated()
```

<a id="sym-1005695"></a>

## UBehaviorTreeGraphNode::GetDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 70 · function

```
FText UBehaviorTreeGraphNode::GetDescription() const
```

AST · строки 70–79

```
72 Объявляет — const UBTNode* BTNode = Cast<const UBTNode>(NodeInstance);
73 Если (BTNode)
75   Возвращает FText::FromString(BTNode->GetStaticDescription())
78 Возвращает Super::GetDescription()
```

<a id="sym-1005696"></a>

## UBehaviorTreeGraphNode::GetTooltipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 81 · function

```
FText UBehaviorTreeGraphNode::GetTooltipText() const
```

AST · строки 81–108

```
83 Объявляет — FText TooltipDesc;
85 Если (NodeInstance)
87   Если (bHasObserverError)
89     Записывает в TooltipDesc значение LOCTEXT("ObserverError", "Observer has invalid abort setting!")
93 Если (TooltipDesc.IsEmpty())
95   Записывает в TooltipDesc значение Super::GetTooltipText()
98 Если (bInjectedNode)
100   Объявляет — FText const InjectedDesc = !TooltipDesc.IsEmpty() ? TooltipDesc : GetDescription();
104   Записывает в TooltipDesc значение FText::Format(LOCTEXT("InjectedTooltip", "Injected: {0}"), InjectedDesc)
107 Возвращает TooltipDesc
```

<a id="sym-1005697"></a>

## UBehaviorTreeGraphNode::GetBehaviorTreeGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 110 · function

```
UBehaviorTreeGraph * UBehaviorTreeGraphNode::GetBehaviorTreeGraph()
```

Возвращает результат GetOwnerBehaviorTreeGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает GetOwnerBehaviorTreeGraph()
```

<a id="sym-1005698"></a>

## UBehaviorTreeGraphNode::GetOwnerBehaviorTreeGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 115 · function

```
UBehaviorTreeGraph * UBehaviorTreeGraphNode::GetOwnerBehaviorTreeGraph() const
```

AST · строки 115–118

```
117 Возвращает CastChecked<UBehaviorTreeGraph>(GetGraph())
```

<a id="sym-1005699"></a>

## UBehaviorTreeGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 120 · function

```
bool UBehaviorTreeGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

AST · строки 120–123

```
122 Возвращает DesiredSchema->GetClass()->IsChildOf(UEdGraphSchema_BehaviorTree::StaticClass())
```

<a id="sym-1005700"></a>

## UBehaviorTreeGraphNode::FindDiffs

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 125 · function

```
void UBehaviorTreeGraphNode::FindDiffs(UEdGraphNode * OtherNode,FDiffResults & Results)
```

AST · строки 125–203

```
127 Вызывает Super::FindDiffs(OtherNode, Results)
129 Объявляет — UBehaviorTreeGraphNode* OtherBTGraphNode = Cast<UBehaviorTreeGraphNode>(OtherNode);
130 Если (OtherBTGraphNode)
132   Объявляет — auto DiffSubNodes = [&Results](const FText& NodeTypeDisplayName, const TArray<UBehaviorTreeGraphNode*>& LhsSubNodes, const TArray<UBehaviorTreeGraphNode*>& RhsSubNodes) { TArray<FGraphDiffControl::FNodeMatch> NodeMatches; TSet<const UEdGraphNode*> MatchedRhsNodes; FGraphDiffControl::FNodeDiffContext AdditiveDiffContext; AdditiveDiffContext.NodeTypeDisplayName = NodeTypeDisplayName; AdditiveDiffContext.bIsRootNode = false; // march through the all the nodes in the rhs and look for matches for (UEdGraphNode* RhsSubNode : RhsSubNodes) { FGraphDiffControl::FNodeMatch NodeMatch; NodeMatch.NewNode = RhsSubNode; // Do two passes, exact and soft for (UEdGraphNode* LhsSubNode : LhsSubNodes) { if (FGraphDiffControl::IsNodeMatch(LhsSubNode, RhsSubNode, true, &NodeMatches)) { NodeMatch.OldNode = LhsSubNode; break; } } if (NodeMatch.NewNode == nullptr) { for (UEdGraphNode* LhsSubNode : LhsSubNodes) { if (FGraphDiffControl::IsNodeMatch(LhsSubNode, RhsSubNode, false, &NodeMatches)) { NodeMatch.OldNode = LhsSubNode; break; } } } // if we found a corresponding node in the lhs graph, track it (so we can prevent future matches with the same nodes) if (NodeMatch.IsValid()) { NodeMatches.Add(NodeMatch); MatchedRhsNodes.Add(NodeMatch.OldNode); } NodeMatch.Diff(AdditiveDiffContext, Results); } FGraphDiffControl::FNodeDiffContext SubtractiveDiffContext = AdditiveDiffContext; SubtractiveDiffContext.DiffMode = FGraphDiffControl::EDiffMode::Subtractive; SubtractiveDiffContext.DiffFlags = FGraphDiffControl::EDiffFlags::NodeExistance; // go through the lhs nodes to catch ones that may have been missing from the rhs graph for (UEdGraphNode* LhsSubNode : LhsSubNodes) { // if this node has already been matched, move on if (!LhsSubNode || MatchedRhsNodes.Find(LhsSubNode)) { continue; } // There can't be a matching node in RhsGraph because it would have been found above FGraphDiffControl::FNodeMatch NodeMatch; NodeMatch.NewNode = LhsSubNode; NodeMatch.Diff(SubtractiveDiffContext, Results); } };
200   Вызывает DiffSubNodes(LOCTEXT("DecoratorDiffDisplayName", "Decorator"), Decorators, OtherBTGraphNode->Decorators)
201   Вызывает DiffSubNodes(LOCTEXT("ServiceDiffDisplayName", "Service"), Services, OtherBTGraphNode->Services)
```

<a id="sym-1005701"></a>

## UBehaviorTreeGraphNode::FindDiffs::__anonf8c1d8640102

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 133 · function

```
UBehaviorTreeGraphNode::FindDiffs::__anonf8c1d8640102(const FText& NodeTypeDisplayName, const TArray<UBehaviorTreeGraphNode*>& LhsSubNodes, const TArray<UBehaviorTreeGraphNode*>& RhsSubNodes)
```

Лямбда AST · строки 133–198

```
132 Захват лямбды — [&Results]
134 Объявляет — TArray<FGraphDiffControl::FNodeMatch> NodeMatches;
135 Объявляет — TSet<const UEdGraphNode*> MatchedRhsNodes;
137 Объявляет — FGraphDiffControl::FNodeDiffContext AdditiveDiffContext;
138 Записывает в AdditiveDiffContext.NodeTypeDisplayName значение NodeTypeDisplayName
139 Записывает в AdditiveDiffContext.bIsRootNode значение false
142 Перебор — for (UEdGraphNode* RhsSubNode : RhsSubNodes)
144   Объявляет — FGraphDiffControl::FNodeMatch NodeMatch;
145   Записывает в NodeMatch.NewNode значение RhsSubNode
148   Перебор — for (UEdGraphNode* LhsSubNode : LhsSubNodes)
150     Если (FGraphDiffControl::IsNodeMatch(LhsSubNode, RhsSubNode, true, &NodeMatches))
152       Записывает в NodeMatch.OldNode значение LhsSubNode
153       Выходит из ближайшего цикла или switch — break;
157   Если (NodeMatch.NewNode == nullptr)
159     Перебор — for (UEdGraphNode* LhsSubNode : LhsSubNodes)
161       Если (FGraphDiffControl::IsNodeMatch(LhsSubNode, RhsSubNode, false, &NodeMatches))
163         Записывает в NodeMatch.OldNode значение LhsSubNode
164         Выходит из ближайшего цикла или switch — break;
170   Если (NodeMatch.IsValid())
172     Вызывает NodeMatches.Add(NodeMatch)
173     Вызывает MatchedRhsNodes.Add(NodeMatch.OldNode)
176   Вызывает NodeMatch.Diff(AdditiveDiffContext, Results)
179 Объявляет — FGraphDiffControl::FNodeDiffContext SubtractiveDiffContext = AdditiveDiffContext;
180 Записывает в SubtractiveDiffContext.DiffMode значение FGraphDiffControl::EDiffMode::Subtractive
181 Записывает в SubtractiveDiffContext.DiffFlags значение FGraphDiffControl::EDiffFlags::NodeExistance
184 Перебор — for (UEdGraphNode* LhsSubNode : LhsSubNodes)
187   Если (!LhsSubNode || MatchedRhsNodes.Find(LhsSubNode))
189     Переходит к следующей итерации — continue;
193   Объявляет — FGraphDiffControl::FNodeMatch NodeMatch;
194   Записывает в NodeMatch.NewNode значение LhsSubNode
196   Вызывает NodeMatch.Diff(SubtractiveDiffContext, Results)
```

<a id="sym-1005702"></a>

## UBehaviorTreeGraphNode::PostEditUndo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 206 · function

```
void UBehaviorTreeGraphNode::PostEditUndo()
```

AST · строки 206–225

```
208 Вызывает Super::PostEditUndo()
210 Объявляет — UBehaviorTreeGraphNode* MyParentNode = Cast<UBehaviorTreeGraphNode>(ParentNode);
211 Если (MyParentNode)
213   Объявляет — const bool bIsDecorator = (Cast<UBTDecorator>(NodeInstance) != nullptr) || IsA(UBehaviorTreeGraphNode_CompositeDecorator::StaticClass());
214   Объявляет — const bool bIsService = Cast<UBTService>(NodeInstance) != nullptr;
216   Если (bIsDecorator)
218     Вызывает MyParentNode->Decorators.AddUnique(this)
220   Иначе
220     Если (bIsService)
222       Вызывает MyParentNode->Services.AddUnique(this)
```

<a id="sym-1005703"></a>

## UBehaviorTreeGraphNode::OnSubNodeAdded

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 228 · function

```
void UBehaviorTreeGraphNode::OnSubNodeAdded(UAIGraphNode * NodeTemplate)
```

AST · строки 228–254

```
230 Объявляет — UBehaviorTreeGraphNode* BTGraphNode = Cast<UBehaviorTreeGraphNode>(NodeTemplate);
232 Если (Cast<UBehaviorTreeGraphNode_CompositeDecorator>(NodeTemplate) || Cast<UBehaviorTreeGraphNode_Decorator>(NodeTemplate))
234   Объявляет — bool bAppend = true;
235   Цикл — for (int32 Idx = 0; Idx < Decorators.Num(); Idx++)
237     Если (Decorators[Idx]->bInjectedNode)
239       Вызывает Decorators.Insert(BTGraphNode, Idx)
240       Записывает в bAppend значение false
241       Выходит из ближайшего цикла или switch — break;
245   Если (bAppend)
247     Вызывает Decorators.Add(BTGraphNode)
250 Иначе
252   Вызывает Services.Add(BTGraphNode)
```

<a id="sym-1005704"></a>

## UBehaviorTreeGraphNode::OnSubNodeRemoved

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 256 · function

```
void UBehaviorTreeGraphNode::OnSubNodeRemoved(UAIGraphNode * SubNode)
```

AST · строки 256–270

```
258 Объявляет — const int32 DecoratorIdx = Decorators.IndexOfByKey(SubNode);
259 Объявляет — const int32 ServiceIdx = Services.IndexOfByKey(SubNode);
261 Если (DecoratorIdx >= 0)
263   Вызывает Decorators.RemoveAt(DecoratorIdx)
266 Если (ServiceIdx >= 0)
268   Вызывает Services.RemoveAt(ServiceIdx)
```

<a id="sym-1005705"></a>

## UBehaviorTreeGraphNode::RemoveAllSubNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 272 · function

```
void UBehaviorTreeGraphNode::RemoveAllSubNodes()
```

AST · строки 272–278

```
274 Вызывает Super::RemoveAllSubNodes()
276 Вызывает Decorators.Reset()
277 Вызывает Services.Reset()
```

<a id="sym-1005706"></a>

## UBehaviorTreeGraphNode::FindSubNodeDropIndex

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 280 · function

```
int32 UBehaviorTreeGraphNode::FindSubNodeDropIndex(UAIGraphNode * SubNode) const
```

AST · строки 280–288

```
282 Объявляет — const int32 SubIdx = SubNodes.IndexOfByKey(SubNode) + 1;
283 Объявляет — const int32 DecoratorIdx = Decorators.IndexOfByKey(SubNode) + 1;
284 Объявляет — const int32 ServiceIdx = Services.IndexOfByKey(SubNode) + 1;
286 Объявляет — const int32 CombinedIdx = (SubIdx & 0xff) | ((DecoratorIdx & 0xff) << 8) | ((ServiceIdx & 0xff) << 16);
287 Возвращает CombinedIdx
```

<a id="sym-1005707"></a>

## UBehaviorTreeGraphNode::InsertSubNodeAt

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 290 · function

```
void UBehaviorTreeGraphNode::InsertSubNodeAt(UAIGraphNode * SubNode,int32 DropIndex)
```

AST · строки 290–336

```
292 Объявляет — const int32 SubIdx = (DropIndex & 0xff) - 1;
293 Объявляет — const int32 DecoratorIdx = ((DropIndex >> 8) & 0xff) - 1;
294 Объявляет — const int32 ServiceIdx = ((DropIndex >> 16) & 0xff) - 1;
296 Если (SubIdx >= 0)
298   Вызывает SubNodes.Insert(SubNode, SubIdx)
300 Иначе
302   Вызывает SubNodes.Add(SubNode)
305 Объявляет — UBehaviorTreeGraphNode* TypedNode = Cast<UBehaviorTreeGraphNode>(SubNode);
306 Объявляет — const bool bIsDecorator = (Cast<UBTDecorator>(SubNode->NodeInstance) != nullptr) || (Cast<UBehaviorTreeGraphNode_CompositeDecorator>(SubNode) != nullptr);
307 Объявляет — const bool bIsService = Cast<UBTService>(SubNode->NodeInstance) != nullptr;
309 Если (TypedNode)
311   Если (bIsDecorator)
313     Если (DecoratorIdx >= 0)
315       Вызывает Decorators.Insert(TypedNode, DecoratorIdx)
317     Иначе
319       Вызывает Decorators.Add(TypedNode)
324   Если (bIsService)
326     Если (ServiceIdx >= 0)
328       Вызывает Services.Insert(TypedNode, ServiceIdx)
330     Иначе
332       Вызывает Services.Add(TypedNode)
```

<a id="sym-1005708"></a>

## UBehaviorTreeGraphNode::UpdateErrorMessage

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 338 · function

```
void UBehaviorTreeGraphNode::UpdateErrorMessage()
```

AST · строки 338–349

```
340 Вызывает Super::UpdateErrorMessage()
342 Если (ErrorMessage.IsEmpty())
344   Если (const UBTNode* BTNodeInstance = Cast<UBTNode>(NodeInstance))
346     Записывает в ErrorMessage значение BTNodeInstance->GetErrorMessage()
```

<a id="sym-1005709"></a>

## UBehaviorTreeGraphNode::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 351 · function

```
FLinearColor UBehaviorTreeGraphNode::GetBackgroundColor(bool bIsActiveForDebugger) const
```

AST · строки 351–354

```
353 Возвращает BehaviorTreeColors::NodeBody::Default
```

<a id="sym-1005710"></a>

## UBehaviorTreeGraphNode::CreateAddDecoratorSubMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 356 · function

```
void UBehaviorTreeGraphNode::CreateAddDecoratorSubMenu(UToolMenu * Menu,UEdGraph * Graph) const
```

AST · строки 356–367

```
358 Объявляет — TSharedRef<SGraphEditorActionMenuAI> Widget = SNew(SGraphEditorActionMenuAI) .GraphObj( Graph ) .GraphNode((UBehaviorTreeGraphNode*)this) .SubNodeFlags(ESubNode::Decorator) .AutoExpandActionMenu(true);
365 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Section");
366 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("DecoratorWidget", Widget, FText(), true))
```

<a id="sym-1005711"></a>

## UBehaviorTreeGraphNode::CreateAddServiceSubMenu

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 369 · function

```
void UBehaviorTreeGraphNode::CreateAddServiceSubMenu(UToolMenu * Menu,UEdGraph * Graph) const
```

AST · строки 369–380

```
371 Объявляет — TSharedRef<SGraphEditorActionMenuAI> Widget = SNew(SGraphEditorActionMenuAI) .GraphObj( Graph ) .GraphNode((UBehaviorTreeGraphNode*)this) .SubNodeFlags(ESubNode::Service) .AutoExpandActionMenu(true);
378 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Section");
379 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("ServiceWidget", Widget, FText(), true))
```

<a id="sym-1005712"></a>

## UBehaviorTreeGraphNode::AddContextMenuActionsDecorators

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 382 · function

```
void UBehaviorTreeGraphNode::AddContextMenuActionsDecorators(UToolMenu * Menu,const FName SectionName,UGraphNodeContextMenuContext * Context) const
```

AST · строки 382–390

```
384 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(SectionName);
385 Вызывает Section.AddSubMenu( "AddDecorator", LOCTEXT("AddDecorator", "Add Decorator..." ), LOCTEXT("AddDecoratorTooltip", "Adds new decorator as a subnode" ), FNewToolMenuDelegate::CreateUObject(this, &UBehaviorTreeGraphNode::CreateAddDecoratorSubMenu, (UEdGraph*)Context->Graph))
```

<a id="sym-1005713"></a>

## UBehaviorTreeGraphNode::AddContextMenuActionsServices

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 392 · function

```
void UBehaviorTreeGraphNode::AddContextMenuActionsServices(UToolMenu * Menu,const FName SectionName,UGraphNodeContextMenuContext * Context) const
```

AST · строки 392–400

```
394 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(SectionName);
395 Вызывает Section.AddSubMenu( "AddService", LOCTEXT("AddService", "Add Service..." ), LOCTEXT("AddServiceTooltip", "Adds new service as a subnode" ), FNewToolMenuDelegate::CreateUObject(this, &UBehaviorTreeGraphNode::CreateAddServiceSubMenu, (UEdGraph*)Context->Graph))
```

<a id="sym-1005714"></a>

## UBehaviorTreeGraphNode::GetNodeContextMenuActions

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 402 · function

```
void UBehaviorTreeGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 402–445

```
404 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
406 Объявляет — const UBTNode* BTNode = Cast<UBTNode>(NodeInstance);
407 Если (BTNode == nullptr)
409   Завершает вызов без значения
412 Объявляет — const UClass* NodeClass = BTNode->GetClass();
413 Если (NodeClass && !NodeClass->ClassGeneratedBy && FSourceCodeNavigation::CanNavigateToClass(NodeClass))
415   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("BehaviorTreeGraphNode_SourceCode");
416   Вызывает Section.AddMenuEntry( "OpenSourceCode", FText::Format( LOCTEXT("OpenSourceCodeFor", "Open Source Code for {0}"), FText::FromString(NodeClass->GetAuthoredName())), LOCTEXT("OpenSourceCodeTooltip", "Open the C++ source file for this node"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.C++"), FUIAction(FExecuteAction::CreateLambda([NodeClass]() { FSourceCodeNavigation::NavigateToClass(NodeClass); })) )
427 Иначе
427   Если (NodeClass && NodeClass->ClassGeneratedBy)
429     Объявляет — UObject* BlueprintAsset = NodeClass->ClassGeneratedBy;
430     Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("BehaviorTreeGraphNode_Blueprint");
431     Вызывает Section.AddMenuEntry( "OpenBlueprint", FText::Format(LOCTEXT("OpenBlueprintFor", "Open Blueprint for {0}"), FText::FromString(NodeClass->GetAuthoredName())), LOCTEXT("OpenBlueprintTooltip", "Open the Blueprint asset for this node"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Blueprint"), FUIAction(FExecuteAction::CreateLambda([BlueprintAsset]() { if (BlueprintAsset) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BlueprintAsset); } })) )
```

<a id="sym-1005715"></a>

## UBehaviorTreeGraphNode::GetNodeContextMenuActions::__anonf8c1d8640202

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 422 · function

```
UBehaviorTreeGraphNode::GetNodeContextMenuActions::__anonf8c1d8640202()
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — [NodeClass]
423 Вызывает FSourceCodeNavigation::NavigateToClass(NodeClass)
```

<a id="sym-1005716"></a>

## UBehaviorTreeGraphNode::GetNodeContextMenuActions::__anonf8c1d8640302

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 437 · function

```
UBehaviorTreeGraphNode::GetNodeContextMenuActions::__anonf8c1d8640302()
```

Лямбда AST · строки 437–442

```
436 Захват лямбды — [BlueprintAsset]
438 Если (BlueprintAsset)
440   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(BlueprintAsset)
```

<a id="sym-1005717"></a>

## UBehaviorTreeGraphNode::ClearDebuggerState

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 447 · function

```
void UBehaviorTreeGraphNode::ClearDebuggerState()
```

AST · строки 447–462

```
449 Записывает в bHasBreakpoint значение false
450 Записывает в bIsBreakpointEnabled значение false
451 Записывает в bDebuggerMarkCurrentlyActive значение false
452 Записывает в bDebuggerMarkPreviouslyActive значение false
453 Записывает в bDebuggerMarkFlashActive значение false
454 Записывает в bDebuggerMarkSearchSucceeded значение false
455 Записывает в bDebuggerMarkSearchFailed значение false
456 Записывает в bDebuggerMarkSearchTrigger значение false
457 Записывает в bDebuggerMarkSearchFailedTrigger значение false
458 Записывает в DebuggerSearchPathIndex значение -1
459 Записывает в DebuggerSearchPathSize значение 0
460 Записывает в DebuggerUpdateCounter значение -1
461 Вызывает DebuggerRuntimeDescription.Empty()
```

<a id="sym-1005718"></a>

## UBehaviorTreeGraphNode::GetNameIconStyleSet

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 464 · function

```
const ISlateStyle & UBehaviorTreeGraphNode::GetNameIconStyleSet() const
```

Границы Ctags · строки 464–468

```
466 Объявляет — const UBTNode* BTNodeInstance = Cast<UBTNode>(NodeInstance);
467 Возвращает BTNodeInstance != nullptr ? BTNodeInstance->GetNodeIconStyleSet() : FAppStyle::Get()
```

<a id="sym-1005719"></a>

## UBehaviorTreeGraphNode::GetNameIcon

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 470 · function

```
FName UBehaviorTreeGraphNode::GetNameIcon() const
```

AST · строки 470–474

```
472 Объявляет — UBTNode* BTNodeInstance = Cast<UBTNode>(NodeInstance);
473 Возвращает BTNodeInstance != nullptr ? BTNodeInstance->GetNodeIconName() : FName("BTEditor.Graph.BTNode.Icon")
```

<a id="sym-1005720"></a>

## UBehaviorTreeGraphNode::HasErrors

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode.cpp, строка 476 · function

```
bool UBehaviorTreeGraphNode::HasErrors() const
```

AST · строки 476–479

```
478 Возвращает bHasObserverError || Super::HasErrors()
```

<a id="sym-1005721"></a>

## UBehaviorTreeGraphNode_Composite::UBehaviorTreeGraphNode_Composite

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Composite.cpp, строка 17 · function

```
UBehaviorTreeGraphNode_Composite::UBehaviorTreeGraphNode_Composite(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1005722"></a>

## UBehaviorTreeGraphNode_Composite::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Composite.cpp, строка 22 · function

```
FText UBehaviorTreeGraphNode_Composite::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 22–30

```
24 Объявляет — const UBTNode* MyNode = Cast<UBTNode>(NodeInstance);
25 Если (MyNode != NULL)
27   Возвращает FText::FromString(MyNode->GetNodeName())
29 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1005723"></a>

## UBehaviorTreeGraphNode_Composite::GetDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Composite.cpp, строка 32 · function

```
FText UBehaviorTreeGraphNode_Composite::GetDescription() const
```

AST · строки 32–43

```
34 Объявляет — const UBTCompositeNode* CompositeNode = Cast<UBTCompositeNode>(NodeInstance);
35 Если (CompositeNode && CompositeNode->IsApplyingDecoratorScope())
37   Возвращает FText::Format(FText::FromString(TEXT("{0}\n{1}")), Super::GetDescription(), NSLOCTEXT("BehaviorTreeEditor", "CompositeNodeScopeDesc", "Local scope for observers"))
42 Возвращает Super::GetDescription()
```

<a id="sym-1005724"></a>

## UBehaviorTreeGraphNode_Composite::GetTooltipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Composite.cpp, строка 45 · function

```
FText UBehaviorTreeGraphNode_Composite::GetTooltipText() const
```

AST · строки 45–56

```
47 Объявляет — const UBTCompositeNode* CompositeNode = Cast<UBTCompositeNode>(NodeInstance);
48 Если (CompositeNode && CompositeNode->IsApplyingDecoratorScope())
50   Возвращает FText::Format(FText::FromString(TEXT("{0}\n\n{1}")), Super::GetDescription(), NSLOCTEXT("BehaviorTreeEditor", "CompositeNodeScopeTooltip", "This node is a local scope for decorators.\nAll observing decorators (Lower Priority or Both) will be removed when execution flow leaves this branch."))
55 Возвращает Super::GetTooltipText()
```

<a id="sym-1005725"></a>

## UBehaviorTreeGraphNode_Composite::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Composite.cpp, строка 58 · function

```
FLinearColor UBehaviorTreeGraphNode_Composite::GetBackgroundColor(bool bIsActiveForDebugger) const
```

AST · строки 58–63

```
60 Объявляет — UBTCompositeNode* CompositeNodeInstance = Cast<UBTCompositeNode>(NodeInstance);
61 Объявляет — const bool bIsScoped = CompositeNodeInstance && CompositeNodeInstance->IsApplyingDecoratorScope();
62 Возвращает bIsScoped ? BehaviorTreeColors::NodeBody::CompositeScoped : BehaviorTreeColors::NodeBody::Composite
```

<a id="sym-1005726"></a>

## UBehaviorTreeGraphNode_Composite::PostPasteNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Composite.cpp, строка 65 · function

```
void UBehaviorTreeGraphNode_Composite::PostPasteNode()
```

AST · строки 65–76

```
67 Вызывает Super::PostPasteNode()
70 Объявляет — UBTCompositeNode* CompositeNode = Cast<UBTCompositeNode>(NodeInstance);
71 Если (CompositeNode)
73   Вызывает CompositeNode->Children.Reset()
74   Вызывает CompositeNode->Services.Reset()
```

<a id="sym-1005727"></a>

## UBehaviorTreeGraphNode_Composite::GetNodeContextMenuActions

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Composite.cpp, строка 78 · function

```
void UBehaviorTreeGraphNode_Composite::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 78–88

```
80 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
82 Вызывает AddContextMenuActionsDecorators(Menu, "BehaviorTreeGraphNode", Context)
84 Если (GetOwnerBehaviorTreeGraph()->DoesSupportServices())
86   Вызывает AddContextMenuActionsServices(Menu, "BehaviorTreeGraphNode", Context)
```

<a id="sym-1005728"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::UBehaviorTreeGraphNode_CompositeDecorator

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 31 · function

```
UBehaviorTreeGraphNode_CompositeDecorator::UBehaviorTreeGraphNode_CompositeDecorator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–41

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в bShowOperations значение true
34 Записывает в bCanAbortFlow значение false
35 Записывает в bHasBrokenInstances значение false
37 Записывает в FirstExecutionIndex значение INDEX_NONE
38 Записывает в LastExecutionIndex значение INDEX_NONE
40 Записывает в GraphClass значение UBehaviorTreeDecoratorGraph::StaticClass()
```

<a id="sym-1005729"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::ResetExecutionRange

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 43 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::ResetExecutionRange()
```

AST · строки 43–47

```
45 Записывает в FirstExecutionIndex значение INDEX_NONE
46 Записывает в LastExecutionIndex значение INDEX_NONE
```

<a id="sym-1005730"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 49 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::AllocateDefaultPins()
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1005731"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTypeDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 54 · function

```
FString UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTypeDescription() const
```

AST · строки 54–57

```
56 Возвращает LOCTEXT("Composite","Composite").ToString()
```

<a id="sym-1005732"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 59 · function

```
FText UBehaviorTreeGraphNode_CompositeDecorator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 59–62

```
61 Возвращает FText::FromString(CompositeName.Len() ? CompositeName : GetNodeTypeDescription())
```

<a id="sym-1005733"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 64 · function

```
FText UBehaviorTreeGraphNode_CompositeDecorator::GetDescription() const
```

Возвращает результат FText::FromString с аргументами CachedDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FText::FromString(CachedDescription)
```

<a id="sym-1005734"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetTooltipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 69 · function

```
FText UBehaviorTreeGraphNode_CompositeDecorator::GetTooltipText() const
```

AST · строки 69–77

```
71 Если (ErrorMessage.IsEmpty() == false)
73   Возвращает FText::FromString(ErrorMessage)
76 Возвращает LOCTEXT("CompositeTooltip", "This node enables you to set up more advanced conditions using logic gates.")
```

<a id="sym-1005735"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostPlacedNewNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 79 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::PostPlacedNewNode()
```

AST · строки 79–87

```
81 Если (BoundGraph == nullptr)
83   Вызывает CreateBoundGraph()
86 Вызывает Super::PostPlacedNewNode()
```

<a id="sym-1005736"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostLoad

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 89 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::PostLoad()
```

AST · строки 89–97

```
91 Вызывает Super::PostLoad()
93 Если (BoundGraph == nullptr)
95   Вызывает CreateBoundGraph()
```

<a id="sym-1005737"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PrepareForCopying

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 99 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::PrepareForCopying()
```

AST · строки 99–111

```
101 Вызывает Super::PrepareForCopying()
103 Если (BoundGraph)
105   Цикл — for (int32 i = 0; i < BoundGraph->Nodes.Num(); i++)
107     Объявляет — UEdGraphNode* Node = BoundGraph->Nodes[i];
108     Вызывает Node->PrepareForCopying()
```

<a id="sym-1005738"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostCopyNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 113 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::PostCopyNode()
```

AST · строки 113–128

```
115 Вызывает Super::PostCopyNode()
117 Если (BoundGraph)
119   Цикл — for (int32 i = 0; i < BoundGraph->Nodes.Num(); i++)
121     Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* Node = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(BoundGraph->Nodes[i]);
122     Если (Node)
124       Вызывает Node->PostCopyNode()
```

<a id="sym-1005739"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostPasteNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 130 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::PostPasteNode()
```

AST · строки 130–136

```
132 Вызывает Super::PostPasteNode()
135 Записывает в ParentNodeInstance значение nullptr
```

<a id="sym-1005740"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::ResetNodeOwner

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 138 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::ResetNodeOwner()
```

AST · строки 138–153

```
140 Вызывает Super::ResetNodeOwner()
142 Если (BoundGraph)
144   Цикл — for (int32 i = 0; i < BoundGraph->Nodes.Num(); i++)
146     Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* Node = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(BoundGraph->Nodes[i]);
147     Если (Node)
149       Вызывает Node->ResetNodeOwner()
```

<a id="sym-1005741"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::RefreshNodeClass

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 155 · function

```
bool UBehaviorTreeGraphNode_CompositeDecorator::RefreshNodeClass()
```

AST · строки 155–173

```
157 Объявляет — bool bUpdated = false;
159 Если (BoundGraph)
161   Цикл — for (int32 i = 0; i < BoundGraph->Nodes.Num(); i++)
163     Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* Node = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(BoundGraph->Nodes[i]);
164     Если (Node)
166       Объявляет — const bool bNodeUpdated = Node->RefreshNodeClass();
167       Записывает в bUpdated значение bUpdated || bNodeUpdated
172 Возвращает bUpdated
```

<a id="sym-1005742"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::UpdateNodeClassData

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 175 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::UpdateNodeClassData()
```

AST · строки 175–188

```
177 Если (BoundGraph)
179   Цикл — for (int32 i = 0; i < BoundGraph->Nodes.Num(); i++)
181     Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* Node = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(BoundGraph->Nodes[i]);
182     Если (Node)
184       Вызывает Node->UpdateNodeClassData()
```

<a id="sym-1005743"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::UpdateBrokenInstances

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 190 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::UpdateBrokenInstances()
```

AST · строки 190–205

```
192 Записывает в bHasBrokenInstances значение false
193 Если (BoundGraph)
195   Цикл — for (int32 i = 0; i < BoundGraph->Nodes.Num(); i++)
197     Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* Node = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(BoundGraph->Nodes[i]);
198     Если (Node && Node->NodeInstance == nullptr)
200       Записывает в bHasBrokenInstances значение true
201       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005744"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::HasErrors

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 207 · function

```
bool UBehaviorTreeGraphNode_CompositeDecorator::HasErrors() const
```

AST · строки 207–210

```
209 Возвращает bHasObserverError || bHasBrokenInstances
```

<a id="sym-1005745"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::CreateBoundGraph

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 212 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::CreateBoundGraph()
```

AST · строки 212–230

```
215 Вызывает check(BoundGraph == NULL)
217 Объявляет — const TSubclassOf<UEdGraphSchema> SchemaClass = GetDefault<UBehaviorTreeDecoratorGraph>(GraphClass)->Schema;
218 Вызывает check(SchemaClass)
221 Записывает в BoundGraph значение FBlueprintEditorUtils::CreateNewGraph(this, TEXT("CompositeDecorator"), GraphClass, SchemaClass)
222 Вызывает check(BoundGraph)
225 Объявляет — const UEdGraphSchema* Schema = BoundGraph->GetSchema();
226 Вызывает Schema->CreateDefaultNodesForGraph(*BoundGraph)
229 Вызывает GetGraph()->SubGraphs.Add(BoundGraph)
```

<a id="sym-1005746"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::IsSubNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 232 · function

```
bool UBehaviorTreeGraphNode_CompositeDecorator::IsSubNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–235

```
234 Возвращает true
```

<a id="sym-1005747"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::CollectDecoratorData

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 237 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::CollectDecoratorData(TArray<UBTDecorator * > & NodeInstances,TArray<FBTDecoratorLogic> & Operations) const
```

AST · строки 237–244

```
239 Объявляет — const UBehaviorTreeDecoratorGraph* MyGraph = Cast<const UBehaviorTreeDecoratorGraph>(BoundGraph);
240 Если (MyGraph)
242   Вызывает MyGraph->CollectDecoratorData(NodeInstances, Operations)
```

<a id="sym-1005748"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::SetDecoratorData

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 246 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::SetDecoratorData(class UBTCompositeNode * InParentNode,uint8 InChildIndex)
```

AST · строки 246–250

```
248 Записывает в ParentNodeInstance значение InParentNode
249 Записывает в ChildIndex значение InChildIndex
```

<a id="sym-1005749"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::InitializeDecorator

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 252 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::InitializeDecorator(class UBTDecorator * InnerDecorator)
```

AST · строки 252–256

```
254 Вызывает InnerDecorator->InitializeNode(ParentNodeInstance, 0, 0, 0)
255 Вызывает InnerDecorator->InitializeParentLink(ChildIndex)
```

<a id="sym-1005750"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::OnBlackboardUpdate

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 258 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::OnBlackboardUpdate()
```

AST · строки 258–274

```
260 Объявляет — UBehaviorTreeDecoratorGraph* MyGraph = Cast<UBehaviorTreeDecoratorGraph>(BoundGraph);
261 Объявляет — UBehaviorTree* BTAsset = Cast<UBehaviorTree>(GetOuter()->GetOuter());
262 Если (MyGraph && BTAsset)
264   Цикл — for (int32 i = 0; i < MyGraph->Nodes.Num(); i++)
266     Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* MyNode = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(MyGraph->Nodes[i]);
267     Объявляет — UBTNode* MyNodeInstance = MyNode ? Cast<UBTNode>(MyNode->NodeInstance) : NULL;
268     Если (MyNodeInstance)
270       Вызывает MyNodeInstance->InitializeFromAsset(*BTAsset)
```

<a id="sym-1005751"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::OnInnerGraphChanged

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 276 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::OnInnerGraphChanged()
```

AST · строки 276–296

```
278 Вызывает BuildDescription()
280 Записывает в bCanAbortFlow значение false
282 Объявляет — UBehaviorTreeDecoratorGraph* MyGraph = Cast<UBehaviorTreeDecoratorGraph>(BoundGraph);
283 Если (MyGraph)
285   Цикл — for (int32 i = 0; i < MyGraph->Nodes.Num(); i++)
287     Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* MyNode = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(MyGraph->Nodes[i]);
288     Объявляет — UBTDecorator* MyNodeInstance = MyNode ? Cast<UBTDecorator>(MyNode->NodeInstance) : NULL;
289     Если (MyNodeInstance && MyNodeInstance->GetFlowAbortMode() != EBTFlowAbortMode::None)
291       Записывает в bCanAbortFlow значение true
292       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005752"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::SpawnMissingNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 298 · function

```
int32 UBehaviorTreeGraphNode_CompositeDecorator::SpawnMissingNodes(const TArray<class UBTDecorator * > & NodeInstances,const TArray<struct FBTDecoratorLogic> & Operations,int32 StartIndex)
```

AST · строки 298–309

```
300 Объявляет — int32 FirstIdxOutside = StartIndex + 1;
302 Объявляет — UBehaviorTreeDecoratorGraph* MyGraph = Cast<UBehaviorTreeDecoratorGraph>(BoundGraph);
303 Если (MyGraph)
305   Записывает в FirstIdxOutside значение MyGraph->SpawnMissingNodes(NodeInstances, Operations, StartIndex)
308 Возвращает FirstIdxOutside
```

<a id="sym-1005753"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::PostEditChangeProperty

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 311 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 311–320

```
313 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
315 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UBehaviorTreeGraphNode_CompositeDecorator, bShowOperations))
318   Вызывает BuildDescription()
```

<a id="sym-1005754"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 322 · function

```
FLinearColor UBehaviorTreeGraphNode_CompositeDecorator::GetBackgroundColor(bool bIsActiveForDebugger) const
```

AST · строки 322–329

```
324 Возвращает bIsActiveForDebugger ? BehaviorTreeColors::Debugger::ActiveDecorator : (bInjectedNode || bRootLevel) ? BehaviorTreeColors::NodeBody::InjectedSubNode : BehaviorTreeColors::NodeBody::Decorator
```

<a id="sym-1005755"></a>

## UpdateLogicOpStack

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 337 · function

```
void UpdateLogicOpStack(TArray<FLogicDesc> & OpStack,FString & Description,FString & Indent)
```

AST · строки 337–357

```
339 Если (OpStack.Num())
341   Объявляет — const int32 LastIdx = OpStack.Num() - 1;
342   Записывает в OpStack[LastIdx].NumLeft значение OpStack[LastIdx].NumLeft - 1
344   Если (OpStack[LastIdx].NumLeft <= 0)
346     Вызывает OpStack.RemoveAt(LastIdx)
347     Вызывает Indent.LeftChopInline(2, EAllowShrinking::No)
349     Вызывает UpdateLogicOpStack(OpStack, Description, Indent)
351   Иначе
353     Обновляет Description операцией += с Indent
354     Обновляет Description операцией += с OpStack[LastIdx].OperationDesc
```

<a id="sym-1005756"></a>

## UBehaviorTreeGraphNode_CompositeDecorator::BuildDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_CompositeDecorator.cpp, строка 359 · function

```
void UBehaviorTreeGraphNode_CompositeDecorator::BuildDescription()
```

AST · строки 359–430

```
361 Объявляет — FString BaseDesc("Composite Decorator");
362 Если (!bShowOperations)
364   Записывает в CachedDescription значение BaseDesc
365   Завершает вызов без значения
368 Объявляет — TArray<UBTDecorator*> NodeInstances;
369 Объявляет — TArray<FBTDecoratorLogic> Operations;
370 Вызывает CollectDecoratorData(NodeInstances, Operations)
372 Объявляет — TArray<FLogicDesc> OpStack;
373 Объявляет — FString Description = BaseDesc + TEXT(":");
374 Объявляет — FString Indent("\n");
375 Объявляет — bool bPendingNotOp = false;
377 Цикл — for (int32 i = 0; i < Operations.Num(); i++)
379   Объявляет — const FBTDecoratorLogic& TestOp = Operations[i];
380   Если (TestOp.Operation == EBTDecoratorLogic::And || TestOp.Operation == EBTDecoratorLogic::Or)
383     Обновляет Indent операцией += с TEXT("- ")
385     Объявляет — FLogicDesc NewOpDesc;
386     Записывает в NewOpDesc.NumLeft значение TestOp.Number
387     Записывает в NewOpDesc.OperationDesc значение (TestOp.Operation == EBTDecoratorLogic::And) ? TEXT("AND") : TEXT("OR")
389     Вызывает OpStack.Add(NewOpDesc)
391   Иначе
391     Если (TestOp.Operation == EBTDecoratorLogic::Not)
394       Если (Operations.IsValidIndex(i + 1) && Operations[i + 1].Operation == EBTDecoratorLogic::Test)
396         Записывает в bPendingNotOp значение true
398       Иначе
400         Обновляет Indent операцией += с TEXT("- ")
401         Обновляет Description операцией += с Indent
402         Обновляет Description операцией += с TEXT("NOT:")
404         Объявляет — FLogicDesc NewOpDesc;
405         Записывает в NewOpDesc.NumLeft значение 0
407         Вызывает OpStack.Add(NewOpDesc)
410     Иначе
410       Если (TestOp.Operation == EBTDecoratorLogic::Test)
412         Обновляет Description операцией += с Indent
413         Если (bPendingNotOp)
415           Обновляет Description операцией += с TEXT("NOT: ")
416           Записывает в bPendingNotOp значение false
420         Если (UBTDecorator_Blackboard* Decorator = Cast<UBTDecorator_Blackboard>(NodeInstances[TestOp.Number]))
422           Вызывает Decorator->BuildDescription()
424         Обновляет Description операцией += с NodeInstances[TestOp.Number]->GetStaticDescription()
425         Вызывает UpdateLogicOpStack(OpStack, Description, Indent)
429 Записывает в CachedDescription значение Description
```

<a id="sym-1005757"></a>

## UBehaviorTreeGraphNode_Decorator::UBehaviorTreeGraphNode_Decorator

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Decorator.cpp, строка 18 · function

```
UBehaviorTreeGraphNode_Decorator::UBehaviorTreeGraphNode_Decorator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bIsSubNode значение true
```

<a id="sym-1005758"></a>

## UBehaviorTreeGraphNode_Decorator::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Decorator.cpp, строка 24 · function

```
void UBehaviorTreeGraphNode_Decorator::AllocateDefaultPins()
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-1005759"></a>

## UBehaviorTreeGraphNode_Decorator::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Decorator.cpp, строка 29 · function

```
FLinearColor UBehaviorTreeGraphNode_Decorator::GetBackgroundColor(bool bIsActiveForDebugger) const
```

AST · строки 29–36

```
31 Возвращает bIsActiveForDebugger ? BehaviorTreeColors::Debugger::ActiveDecorator : (bInjectedNode || bRootLevel) ? BehaviorTreeColors::NodeBody::InjectedSubNode : BehaviorTreeColors::NodeBody::Decorator
```

<a id="sym-1005760"></a>

## UBehaviorTreeGraphNode_Decorator::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Decorator.cpp, строка 38 · function

```
FText UBehaviorTreeGraphNode_Decorator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 38–54

```
40 Объявляет — const UBTDecorator* Decorator = Cast<UBTDecorator>(NodeInstance);
41 Если (Decorator != NULL)
43   Возвращает FText::FromString(Decorator->GetNodeName())
45 Иначе
45   Если (!ClassData.GetClassName().IsEmpty())
47     Объявляет — FString StoredClassName = ClassData.GetClassName();
48     Вызывает StoredClassName.RemoveFromEnd(TEXT("_C"))
50     Возвращает FText::Format(NSLOCTEXT("AIGraph", "NodeClassError", "Class {0} not found, make sure it's saved!"), FText::FromString(StoredClassName))
53 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1005761"></a>

## UBehaviorTreeGraphNode_Decorator::CollectDecoratorData

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Decorator.cpp, строка 56 · function

```
void UBehaviorTreeGraphNode_Decorator::CollectDecoratorData(TArray<UBTDecorator * > & NodeInstances,TArray<FBTDecoratorLogic> & Operations) const
```

AST · строки 56–64

```
58 Если (NodeInstance)
60   Объявляет — UBTDecorator* DecoratorNode = (UBTDecorator*)NodeInstance;
61   Объявляет — const int32 InstanceIdx = NodeInstances.Add(DecoratorNode);
62   Вызывает Operations.Add(FBTDecoratorLogic(EBTDecoratorLogic::Test, IntCastChecked<uint16>(InstanceIdx)))
```

<a id="sym-1005762"></a>

## UBehaviorTreeGraphNode_Root::UBehaviorTreeGraphNode_Root

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 21 · function

```
UBehaviorTreeGraphNode_Root::UBehaviorTreeGraphNode_Root(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в bIsReadOnly значение true
```

<a id="sym-1005763"></a>

## UBehaviorTreeGraphNode_Root::PostPlacedNewNode

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 26 · function

```
void UBehaviorTreeGraphNode_Root::PostPlacedNewNode()
```

AST · строки 26–52

```
28 Вызывает Super::PostPlacedNewNode()
30 Объявляет — const TSoftObjectPtr<UBlackboardData>& DefaultBlackboard = GET_AI_CONFIG_VAR(DefaultBlackboard);
31 Если (DefaultBlackboard.IsValid())
33   Если (UBlackboardData* Blackboard = DefaultBlackboard.LoadSynchronous())
35     Записывает в BlackboardAsset значение Blackboard
36     Вызывает UpdateBlackboard()
37     Завершает вызов без значения
42 Цикл — for (FThreadSafeObjectIterator It(UBlackboardData::StaticClass()); It; ++It)
44   Объявляет — UBlackboardData* TestOb = (UBlackboardData*)*It;
45   Если (!TestOb->HasAnyFlags(RF_ClassDefaultObject))
47     Записывает в BlackboardAsset значение TestOb
48     Вызывает UpdateBlackboard()
49     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005764"></a>

## UBehaviorTreeGraphNode_Root::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 54 · function

```
void UBehaviorTreeGraphNode_Root::AllocateDefaultPins()
```

AST · строки 54–57

```
56 Вызывает CreatePin(EGPD_Output, UBehaviorTreeEditorTypes::PinCategory_SingleComposite, TEXT("In"))
```

<a id="sym-1005765"></a>

## UBehaviorTreeGraphNode_Root::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 59 · function

```
FText UBehaviorTreeGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "BehaviorTreeEditor", "Root", "ROOT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает NSLOCTEXT("BehaviorTreeEditor", "Root", "ROOT")
```

<a id="sym-1005766"></a>

## UBehaviorTreeGraphNode_Root::GetNameIcon

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 64 · function

```
FName UBehaviorTreeGraphNode_Root::GetNameIcon() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Root.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FName("BTEditor.Graph.BTNode.Root.Icon")
```

<a id="sym-1005767"></a>

## UBehaviorTreeGraphNode_Root::GetTooltipText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 69 · function

```
FText UBehaviorTreeGraphNode_Root::GetTooltipText() const
```

Возвращает результат UEdGraphNode::GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает UEdGraphNode::GetTooltipText()
```

<a id="sym-1005768"></a>

## UBehaviorTreeGraphNode_Root::PostEditChangeProperty

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 74 · function

```
void UBehaviorTreeGraphNode_Root::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 74–83

```
76 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
78 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UBehaviorTreeGraphNode_Root, BlackboardAsset))
81   Вызывает UpdateBlackboard()
```

<a id="sym-1005769"></a>

## UBehaviorTreeGraphNode_Root::PostEditUndo

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 85 · function

```
void UBehaviorTreeGraphNode_Root::PostEditUndo()
```

AST · строки 85–89

```
87 Вызывает Super::PostEditUndo()
88 Вызывает UpdateBlackboard()
```

<a id="sym-1005770"></a>

## UBehaviorTreeGraphNode_Root::GetDescription

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 91 · function

```
FText UBehaviorTreeGraphNode_Root::GetDescription() const
```

AST · строки 91–94

```
93 Возвращает FText::FromString(GetNameSafe(BlackboardAsset))
```

<a id="sym-1005771"></a>

## UBehaviorTreeGraphNode_Root::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 96 · function

```
FLinearColor UBehaviorTreeGraphNode_Root::GetBackgroundColor(bool bIsActiveForDebugger) const
```

AST · строки 96–104

```
98 Если (Pins.IsValidIndex(0) && Pins[0]->LinkedTo.Num() > 0)
100   Возвращает BehaviorTreeColors::NodeBody::Root
103 Возвращает Super::GetBackgroundColor(bIsActiveForDebugger)
```

<a id="sym-1005772"></a>

## UBehaviorTreeGraphNode_Root::UpdateBlackboard

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Root.cpp, строка 106 · function

```
void UBehaviorTreeGraphNode_Root::UpdateBlackboard()
```

AST · строки 106–115

```
108 Объявляет — UBehaviorTreeGraph* MyGraph = GetOwnerBehaviorTreeGraph();
109 Объявляет — UBehaviorTree* BTAsset = Cast<UBehaviorTree>(MyGraph->GetOuter());
110 Если (BTAsset && BTAsset->BlackboardAsset != BlackboardAsset)
112   Записывает в BTAsset->BlackboardAsset значение BlackboardAsset
113   Вызывает MyGraph->UpdateBlackboardChange()
```

<a id="sym-1005773"></a>

## UBehaviorTreeGraphNode_Service::UBehaviorTreeGraphNode_Service

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Service.cpp, строка 15 · function

```
UBehaviorTreeGraphNode_Service::UBehaviorTreeGraphNode_Service(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bIsSubNode значение true
```

<a id="sym-1005774"></a>

## UBehaviorTreeGraphNode_Service::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Service.cpp, строка 21 · function

```
void UBehaviorTreeGraphNode_Service::AllocateDefaultPins()
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-1005775"></a>

## UBehaviorTreeGraphNode_Service::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Service.cpp, строка 26 · function

```
FLinearColor UBehaviorTreeGraphNode_Service::GetBackgroundColor(bool bIsActiveForDebugger) const
```

Выбирает возвращаемое выражение по условию bIsActiveForDebugger. При истинном условии вычисляется BehaviorTreeColors::Debugger::ActiveService, при ложном — BehaviorTreeColors::NodeBody::Service.

AST · строки 26–29

```
28 Возвращает bIsActiveForDebugger ? BehaviorTreeColors::Debugger::ActiveService : BehaviorTreeColors::NodeBody::Service
```

<a id="sym-1005776"></a>

## UBehaviorTreeGraphNode_Service::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Service.cpp, строка 32 · function

```
FText UBehaviorTreeGraphNode_Service::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 32–48

```
34 Объявляет — const UBTService* Service = Cast<UBTService>(NodeInstance);
35 Если (Service != NULL)
37   Возвращает FText::FromString(Service->GetNodeName())
39 Иначе
39   Если (!ClassData.GetClassName().IsEmpty())
41     Объявляет — FString StoredClassName = ClassData.GetClassName();
42     Вызывает StoredClassName.RemoveFromEnd(TEXT("_C"))
44     Возвращает FText::Format(NSLOCTEXT("AIGraph", "NodeClassError", "Class {0} not found, make sure it's saved!"), FText::FromString(StoredClassName))
47 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1005777"></a>

## UBehaviorTreeGraphNode_SimpleParallel::UBehaviorTreeGraphNode_SimpleParallel

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_SimpleParallel.cpp, строка 20 · function

```
UBehaviorTreeGraphNode_SimpleParallel::UBehaviorTreeGraphNode_SimpleParallel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-1005778"></a>

## UBehaviorTreeGraphNode_SimpleParallel::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_SimpleParallel.cpp, строка 24 · function

```
void UBehaviorTreeGraphNode_SimpleParallel::AllocateDefaultPins()
```

AST · строки 24–30

```
26 Вызывает CreatePin(EGPD_Input, UBehaviorTreeEditorTypes::PinCategory_MultipleNodes, TEXT("In"))
28 Вызывает CreatePin(EGPD_Output, UBehaviorTreeEditorTypes::PinCategory_SingleTask, TEXT("Task"))
29 Вызывает CreatePin(EGPD_Output, UBehaviorTreeEditorTypes::PinCategory_SingleNode, TEXT("Out"))
```

<a id="sym-1005779"></a>

## UBehaviorTreeGraphNode_SimpleParallel::GetPinHoverText

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_SimpleParallel.cpp, строка 32 · function

```
void UBehaviorTreeGraphNode_SimpleParallel::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 32–46

```
34 Вызывает ensure(Pin.GetOwningNode() == this)
35 Если (Pin.Direction == EGPD_Output)
37   Если (Pin.PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleTask)
39     Записывает в HoverTextOut значение LOCTEXT("PinHoverParallelMain","Main task of parrallel node").ToString()
41   Иначе
43     Записывает в HoverTextOut значение LOCTEXT("PinHoverParallelBackground","Nodes running in the background, while main task is active").ToString()
```

<a id="sym-1005780"></a>

## UBehaviorTreeGraphNode_SubtreeTask::UBehaviorTreeGraphNode_SubtreeTask

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_SubtreeTask.cpp, строка 24 · function

```
UBehaviorTreeGraphNode_SubtreeTask::UBehaviorTreeGraphNode_SubtreeTask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
24 Инициализирует — : Super(ObjectInitializer)
26 Записывает в SubtreeVersion значение 0
```

<a id="sym-1005781"></a>

## UBehaviorTreeGraphNode_SubtreeTask::UpdateInjectedNodes

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_SubtreeTask.cpp, строка 29 · function

```
bool UBehaviorTreeGraphNode_SubtreeTask::UpdateInjectedNodes()
```

AST · строки 29–144

```
31 Объявляет — bool bUpdated = false;
34 Объявляет — UBTTask_RunBehavior* MyNode = Cast<UBTTask_RunBehavior>(NodeInstance);
35 Если (MyNode == NULL)
37   Возвращает bUpdated
40 Объявляет — UBehaviorTreeGraph* MyGraph = MyNode->GetSubtreeAsset() ? Cast<UBehaviorTreeGraph>(MyNode->GetSubtreeAsset()->BTGraph) : NULL;
41 Объявляет — int32 MyVersion = MyGraph ? MyGraph->ModCounter : 0;
42 Объявляет — FString MyPath = MyNode->GetSubtreeAsset() ? MyNode->GetSubtreeAsset()->GetName() : FString();
44 Если (MyPath == SubtreePath && MyVersion == SubtreeVersion)
46   Возвращает bUpdated
49 Записывает в SubtreePath значение MyPath
50 Записывает в SubtreeVersion значение MyVersion
51 Записывает в bUpdated значение true
54 Цикл — for (int32 Index = Decorators.Num() - 1; Index >= 0; Index--)
56   Если (Decorators[Index] && Decorators[Index]->bInjectedNode)
58     Вызывает SubNodes.RemoveSingle(Decorators[Index])
59     Вызывает Decorators.RemoveAt(Index, EAllowShrinking::No)
64 Объявляет — UBehaviorTreeGraphNode* SubRoot = NULL;
65 Если (MyGraph && MyNode->GetSubtreeAsset()->RootDecorators.Num())
67   Цикл — for (int32 Index = 0; Index < MyGraph->Nodes.Num(); Index++)
69     Объявляет — UBehaviorTreeGraphNode_Root* BTNode = Cast<UBehaviorTreeGraphNode_Root>(MyGraph->Nodes[Index]);
70     Если (BTNode && BTNode->Pins.IsValidIndex(0) && BTNode->Pins[0]->LinkedTo.IsValidIndex(0))
72       Записывает в SubRoot значение Cast<UBehaviorTreeGraphNode>(BTNode->Pins[0]->LinkedTo[0]->GetOwningNode())
73       Выходит из ближайшего цикла или switch — break;
79 Если (SubRoot)
81   Объявляет — UBehaviorTree* BTAsset = Cast<UBehaviorTree>(GetOwnerBehaviorTreeGraph()->GetOuter());
83   Если (BTAsset)
85     Цикл — for (int32 Index = 0; Index < SubRoot->Decorators.Num(); Index++)
87       Объявляет — UBehaviorTreeGraphNode* SubNode = SubRoot->Decorators[Index];
88       Если (SubNode)
90         Вызывает SubNode->PrepareForCopying()
92         Объявляет — UBehaviorTreeGraphNode* InjectedNode = Cast<UBehaviorTreeGraphNode>(StaticDuplicateObject(SubNode, GetOuter()));
94         Вызывает SubNode->PostCopyNode()
95         Вызывает InjectedNode->PostCopyNode()
97         Записывает в InjectedNode->ParentNode значение this
98         Записывает в InjectedNode->bInjectedNode значение true
99         Записывает в InjectedNode->bIsReadOnly значение true
101         Объявляет — UBTDecorator* InjectedInstance = Cast<UBTDecorator>(InjectedNode->NodeInstance);
102         Если (InjectedInstance)
104           Вызывает InjectedInstance->InitializeFromAsset(*BTAsset)
107         Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* CompNode = Cast<UBehaviorTreeGraphNode_CompositeDecorator>(InjectedNode);
108         Если (CompNode)
110           Объявляет — UEdGraph* SubGraph = CompNode->GetBoundGraph();
111           Если (SubGraph)
113             Записывает в SubGraph->bEditable значение false
115             Цикл — for (int32 SubIndex = 0; SubIndex < SubGraph->Nodes.Num(); SubIndex++)
117               Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* InjectedDecorator = Cast<UBehaviorTreeDecoratorGraphNode_Decorator>(SubGraph->Nodes[SubIndex]);
118               Если (InjectedDecorator)
120                 Записывает в InjectedInstance значение Cast<UBTDecorator>(InjectedDecorator->NodeInstance)
121                 Если (InjectedInstance)
123                   Вызывает InjectedInstance->InitializeFromAsset(*BTAsset)
130         Вызывает SubNodes.Add(InjectedNode)
131         Вызывает Decorators.Add(InjectedNode)
137 Объявляет — UEdGraph* ParentGraph = GetGraph();
138 Если (ParentGraph && bUpdated)
140   Вызывает ParentGraph->NotifyGraphChanged()
143 Возвращает bUpdated
```

<a id="sym-1005782"></a>

## UBehaviorTreeGraphNode_SubtreeTask::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_SubtreeTask.cpp, строка 146 · function

```
FLinearColor UBehaviorTreeGraphNode_SubtreeTask::GetBackgroundColor(bool bIsActiveForDebugger) const
```

AST · строки 146–149

```
148 Возвращает BehaviorTreeColors::NodeBody::TaskSpecial
```

<a id="sym-1005783"></a>

## UBehaviorTreeGraphNode_Task::UBehaviorTreeGraphNode_Task

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Task.cpp, строка 19 · function

```
UBehaviorTreeGraphNode_Task::UBehaviorTreeGraphNode_Task(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1005784"></a>

## UBehaviorTreeGraphNode_Task::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Task.cpp, строка 23 · function

```
void UBehaviorTreeGraphNode_Task::AllocateDefaultPins()
```

AST · строки 23–26

```
25 Вызывает CreatePin(EGPD_Input, UBehaviorTreeEditorTypes::PinCategory_SingleComposite, TEXT("In"))
```

<a id="sym-1005785"></a>

## UBehaviorTreeGraphNode_Task::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Task.cpp, строка 28 · function

```
FText UBehaviorTreeGraphNode_Task::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 28–44

```
30 Объявляет — const UBTNode* MyNode = Cast<UBTNode>(NodeInstance);
31 Если (MyNode != NULL)
33   Возвращает FText::FromString(MyNode->GetNodeName())
35 Иначе
35   Если (!ClassData.GetClassName().IsEmpty())
37     Объявляет — FString StoredClassName = ClassData.GetClassName();
38     Вызывает StoredClassName.RemoveFromEnd(TEXT("_C"))
40     Возвращает FText::Format(NSLOCTEXT("AIGraph", "NodeClassError", "Class {0} not found, make sure it's saved!"), FText::FromString(StoredClassName))
43 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1005786"></a>

## UBehaviorTreeGraphNode_Task::GetNodeContextMenuActions

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Task.cpp, строка 46 · function

```
void UBehaviorTreeGraphNode_Task::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 46–56

```
48 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
50 Вызывает AddContextMenuActionsDecorators(Menu, "BehaviorTreeGraphNode", Context)
52 Если (GetOwnerBehaviorTreeGraph()->DoesSupportServices())
54   Вызывает AddContextMenuActionsServices(Menu, "BehaviorTreeGraphNode", Context)
```

<a id="sym-1005787"></a>

## UBehaviorTreeGraphNode_Task::GetBackgroundColor

Source/Editor/BehaviorTreeEditor/Private/BehaviorTreeGraphNode_Task.cpp, строка 58 · function

```
FLinearColor UBehaviorTreeGraphNode_Task::GetBackgroundColor(bool bIsActiveForDebugger) const
```

AST · строки 58–61

```
60 Возвращает BehaviorTreeColors::NodeBody::Task
```

<a id="sym-1005788"></a>

## UBlackboardDataFactory::UBlackboardDataFactory

Source/Editor/BehaviorTreeEditor/Private/BlackboardDataFactory.cpp, строка 17 · function

```
UBlackboardDataFactory::UBlackboardDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в SupportedClass значение UBlackboardData::StaticClass()
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
```

<a id="sym-1005789"></a>

## UBlackboardDataFactory::CanCreateNew

Source/Editor/BehaviorTreeEditor/Private/BlackboardDataFactory.cpp, строка 25 · function

```
bool UBlackboardDataFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-1005790"></a>

## UBlackboardDataFactory::FactoryCreateNew

Source/Editor/BehaviorTreeEditor/Private/BlackboardDataFactory.cpp, строка 30 · function

```
UObject * UBlackboardDataFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–34

```
32 Вызывает check(Class->IsChildOf(UBlackboardData::StaticClass()))
33 Возвращает NewObject<UBlackboardData>(InParent, Class, Name, Flags)
```

<a id="sym-1005791"></a>

## FBehaviorDecoratorDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 35 · function

```
TSharedRef<IDetailCustomization> FBehaviorDecoratorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FBehaviorDecoratorDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MakeShareable( new FBehaviorDecoratorDetails )
```

<a id="sym-1005792"></a>

## FBehaviorDecoratorDetails::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 41 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBehaviorDecoratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 41–86

```
43 Объявляет — FText AbortModeDesc = LOCTEXT("ObserverTitle","Observer aborts");
44 Записывает в PropUtils значение &(DetailLayout.GetPropertyUtilities().Get())
46 Объявляет — TArray<TWeakObjectPtr<UObject> > EditedObjects;
47 Вызывает DetailLayout.GetObjectsBeingCustomized(EditedObjects)
49 Цикл — for (int32 i = 0; i < EditedObjects.Num(); i++)
51   Объявляет — UBTDecorator* MyDecorator = Cast<UBTDecorator>(EditedObjects[i].Get());
52   Если (MyDecorator)
54     Записывает в MyNode значение MyDecorator
55     Выходит из ближайшего цикла или switch — break;
59 Вызывает UpdateAllowedAbortModes()
60 Записывает в ModeProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator, FlowAbortMode))
63 Объявляет — IDetailCategoryBuilder& FlowCategory = DetailLayout.EditCategory( "FlowControl" );
64 Объявляет — IDetailPropertyRow& AbortModeRow = FlowCategory.AddProperty(ModeProperty);
65 Вызывает AbortModeRow.IsEnabled(TAttribute<bool>(this, &FBehaviorDecoratorDetails::GetAbortModeEnabled))
66 Вызывает AbortModeRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBehaviorDecoratorDetails::GetModeVisibility)))
67 Операция — AbortModeRow.CustomWidget() .NameContent() [ ModeProperty->CreatePropertyNameWidget(AbortModeDesc) ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FBehaviorDecoratorDetails::OnGetAbortModeContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBehaviorDecoratorDetails::GetCurrentAbortModeDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
84 Вызывает InitPropertyValues()
```

<a id="sym-1005793"></a>

## FBehaviorDecoratorDetails::UpdateAllowedAbortModes

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 89 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBehaviorDecoratorDetails::UpdateAllowedAbortModes()
```

AST · строки 89–115

```
91 Вызывает ModeValues.Reset()
93 Объявляет — UBTDecorator* MyDecorator = Cast<UBTDecorator>(MyNode);
94 Объявляет — UBTCompositeNode* MyParentNode = MyDecorator ? MyDecorator->GetParentNode() : NULL;
96 Объявляет — const bool bAllowAbortNone = MyDecorator == NULL || MyDecorator->bAllowAbortNone;
97 Объявляет — const bool bAllowAbortSelf = (MyDecorator == NULL || MyDecorator->bAllowAbortChildNodes) && (MyParentNode == NULL || MyParentNode->CanAbortSelf());
98 Объявляет — const bool bAllowAbortLowerPriority = (MyDecorator == NULL || MyDecorator->bAllowAbortLowerPri) && (MyParentNode == NULL || MyParentNode->CanAbortLowerPriority());
100 Объявляет — const bool AbortCondition[] = { bAllowAbortNone, bAllowAbortSelf, bAllowAbortLowerPriority, bAllowAbortSelf && bAllowAbortLowerPriority };
101 Объявляет — EBTFlowAbortMode::Type AbortValues[] = { EBTFlowAbortMode::None, EBTFlowAbortMode::Self, EBTFlowAbortMode::LowerPriority, EBTFlowAbortMode::Both };
102 Цикл — for (int32 i = 0; i < 4; i++)
104   Если (AbortCondition[i])
106     Объявляет — FStringIntPair ModeDesc;
107     Записывает в ModeDesc.Int значение AbortValues[i]
108     Записывает в ModeDesc.Str значение UBehaviorTreeTypes::DescribeFlowAbortMode(AbortValues[i])
109     Вызывает ModeValues.Add(ModeDesc)
113 Записывает в bIsModeEnabled значение MyDecorator && ModeValues.Num()
114 Записывает в bShowMode значение ModeValues.Num() > 0
```

<a id="sym-1005794"></a>

## FBehaviorDecoratorDetails::IsEditingEnabled

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 117 · function

```
bool FBehaviorDecoratorDetails::IsEditingEnabled() const
```

AST · строки 117–120

```
119 Возвращает FBehaviorTreeDebugger::IsPIENotSimulating() && PropUtils->IsPropertyEditingEnabled()
```

<a id="sym-1005795"></a>

## FBehaviorDecoratorDetails::GetAbortModeEnabled

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 122 · function

```
bool FBehaviorDecoratorDetails::GetAbortModeEnabled() const
```

AST · строки 122–125

```
124 Возвращает bIsModeEnabled && IsEditingEnabled()
```

<a id="sym-1005796"></a>

## FBehaviorDecoratorDetails::InitPropertyValues

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 127 · function

```
void FBehaviorDecoratorDetails::InitPropertyValues()
```

AST · строки 127–132

```
129 Объявляет — uint8 ByteValue;
130 Вызывает ModeProperty->GetValue(ByteValue)
131 Вызывает OnAbortModeChange(ByteValue)
```

<a id="sym-1005797"></a>

## FBehaviorDecoratorDetails::GetModeVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 134 · function

```
EVisibility FBehaviorDecoratorDetails::GetModeVisibility() const
```

Выбирает возвращаемое выражение по условию bShowMode. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 134–137

```
136 Возвращает bShowMode ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005798"></a>

## FBehaviorDecoratorDetails::OnAbortModeChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 139 · function

```
void FBehaviorDecoratorDetails::OnAbortModeChange(int32 Index)
```

AST · строки 139–143

```
141 Объявляет — uint8 ByteValue = (uint8)Index;
142 Вызывает ModeProperty->SetValue(ByteValue)
```

<a id="sym-1005799"></a>

## FBehaviorDecoratorDetails::OnGetAbortModeContent

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 145 · function

```
TSharedRef<SWidget> FBehaviorDecoratorDetails::OnGetAbortModeContent() const
```

AST · строки 145–156

```
147 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
149 Цикл — for (int32 i = 0; i < ModeValues.Num(); i++)
151   Объявляет — FUIAction ItemAction( FExecuteAction::CreateSP( const_cast<FBehaviorDecoratorDetails*>(this), &FBehaviorDecoratorDetails::OnAbortModeChange, ModeValues[i].Int ) );
152   Вызывает MenuBuilder.AddMenuEntry(FText::FromString( ModeValues[i].Str ), TAttribute<FText>(), FSlateIcon(), ItemAction)
155 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1005800"></a>

## FBehaviorDecoratorDetails::GetCurrentAbortModeDesc

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.cpp, строка 158 · function

```
FText FBehaviorDecoratorDetails::GetCurrentAbortModeDesc() const
```

AST · строки 158–172

```
160 Объявляет — uint8 ByteValue;
161 Вызывает ModeProperty->GetValue(ByteValue)
163 Цикл — for (int32 i = 0; i < ModeValues.Num(); i++)
165   Если (ModeValues[i].Int == ByteValue)
167     Возвращает FText::FromString(ModeValues[i].Str)
171 Возвращает FText::GetEmpty()
```

<a id="sym-1005801"></a>

## FBehaviorDecoratorDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FBehaviorDecoratorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005791)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005802"></a>

## FBehaviorDecoratorDetails::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 24 · prototype

```
void FBehaviorDecoratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1005803"></a>

## FBehaviorDecoratorDetails::IsEditingEnabled

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 26 · prototype

```
bool FBehaviorDecoratorDetails::IsEditingEnabled() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005794)

<a id="sym-1005804"></a>

## FBehaviorDecoratorDetails::UpdateAllowedAbortModes

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 30 · prototype

```
void FBehaviorDecoratorDetails::UpdateAllowedAbortModes()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 59](symbols-1006.md#sym-1005792)

<a id="sym-1005805"></a>

## FBehaviorDecoratorDetails::InitPropertyValues

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 31 · prototype

```
void FBehaviorDecoratorDetails::InitPropertyValues()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005796)

<a id="sym-1005806"></a>

## FBehaviorDecoratorDetails::GetModeVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 33 · prototype

```
EVisibility FBehaviorDecoratorDetails::GetModeVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005797)

<a id="sym-1005807"></a>

## FBehaviorDecoratorDetails::GetAbortModeEnabled

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 34 · prototype

```
bool FBehaviorDecoratorDetails::GetAbortModeEnabled() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005795)

<a id="sym-1005808"></a>

## FBehaviorDecoratorDetails::OnAbortModeChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 36 · prototype

```
void FBehaviorDecoratorDetails::OnAbortModeChange(int32 Index)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005798)

<a id="sym-1005809"></a>

## FBehaviorDecoratorDetails::OnGetAbortModeContent

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 37 · prototype

```
TSharedRef<SWidget> FBehaviorDecoratorDetails::OnGetAbortModeContent() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005799)

<a id="sym-1005810"></a>

## FBehaviorDecoratorDetails::GetCurrentAbortModeDesc

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BehaviorDecoratorDetails.h, строка 38 · prototype

```
FText FBehaviorDecoratorDetails::GetCurrentAbortModeDesc() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005800)

<a id="sym-1005811"></a>

## FBlackboardDataDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.cpp, строка 35 · function

```
TSharedRef<IDetailCustomization> FBlackboardDataDetails::MakeInstance(FOnGetSelectedBlackboardItemIndex InOnGetSelectedBlackboardItemIndex,UBlackboardData * InBlackboardData)
```

AST · строки 35–38

```
37 Возвращает MakeShareable(new FBlackboardDataDetails(InOnGetSelectedBlackboardItemIndex, InBlackboardData))
```

<a id="sym-1005812"></a>

## FBlackboardDataDetails::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.cpp, строка 40 · function

```
void FBlackboardDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 40–140

```
43 Вызывает DetailLayout.HideProperty(TEXT("Keys"))
44 Вызывает DetailLayout.HideProperty(TEXT("ParentKeys"))
47 Объявляет — bool bIsInherited = false;
48 Объявляет — int32 CurrentSelection = INDEX_NONE;
49 Если (OnGetSelectedBlackboardItemIndex.IsBound())
51   Записывает в CurrentSelection значение OnGetSelectedBlackboardItemIndex.Execute(bIsInherited)
54 Если (CurrentSelection >= 0)
56   Объявляет — TSharedPtr<IPropertyHandle> KeysHandle = bIsInherited ? DetailLayout.GetProperty(TEXT("ParentKeys")) : DetailLayout.GetProperty(TEXT("Keys"));
57   Вызывает check(KeysHandle.IsValid())
58   Объявляет — uint32 NumChildKeys = 0;
59   Вызывает KeysHandle->GetNumChildren(NumChildKeys)
60   Если ((uint32)CurrentSelection < NumChildKeys)
62     Записывает в KeyHandle значение KeysHandle->GetChildHandle((uint32)CurrentSelection)
64     Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailLayout.EditCategory("Key");
65     Объявляет — TSharedPtr<IPropertyHandle> EntryNameProperty = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, EntryName));
66     Операция — DetailCategoryBuilder.AddCustomRow(LOCTEXT("EntryNameLabel", "Entry Name")) .NameContent() [ EntryNameProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(true) +SHorizontalBox::Slot() [ EntryNameProperty->CreatePropertyValueWidget() ] ]
81     Вызывает PopulateKeyCategories()
83     Объявляет — const FText CategoryTooltip = LOCTEXT("BlackboardDataDetails_EditCategoryName_Tooltip", "The category of the variable; editing this will place the variable into another category or create a new one.");
84     Объявляет — TSharedPtr<IPropertyHandle> EntryCategoryProperty = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, EntryCategory));
86     Операция — DetailCategoryBuilder.AddCustomRow(LOCTEXT("BlackboardDataDetails_EntryCategoryLabel", "Entry Category")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BlackboardDataDetails_EntryCategoryLabel", "Entry Category")) .ToolTipText(CategoryTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(KeyCategoryComboButton, SComboButton) .IsEnabled(EntryCategoryProperty.IsValid() && !EntryCategoryProperty->IsEditConst()) .ContentPadding(FMargin(0, 0, 5, 0)) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &FBlackboardDataDetails::OnGetKeyCategoryText) .OnTextCommitted(this, &FBlackboardDataDetails::OnKeyCategoryTextCommitted) .ToolTipText(CategoryTooltip) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(KeyCategoryListView, SListView<TSharedPtr<FText>>) .ListItemsSource(&KeyCategorySource) .OnGenerateRow(this, &FBlackboardDataDetails::MakeKeyCategoryViewWidget) .OnSelectionChanged(this, &FBlackboardDataDetails::OnKeyCategorySelectionChanged) ] ] ]
129     Объявляет — TSharedPtr<IPropertyHandle> EntryDescriptionHandle = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, EntryDescription));
130     Вызывает DetailCategoryBuilder.AddProperty(EntryDescriptionHandle)
132     Объявляет — TSharedPtr<IPropertyHandle> KeyTypeProperty = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, KeyType));
133     Вызывает DetailCategoryBuilder.AddProperty(KeyTypeProperty) .EditCondition(!bIsInherited, nullptr)
136     Объявляет — TSharedPtr<IPropertyHandle> bInstanceSyncedProperty = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, bInstanceSynced));
137     Вызывает DetailCategoryBuilder.AddProperty(bInstanceSyncedProperty)
```

<a id="sym-1005813"></a>

## FBlackboardDataDetails::OnGetKeyCategoryText

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.cpp, строка 142 · function

```
FText FBlackboardDataDetails::OnGetKeyCategoryText() const
```

AST с фрагментами · строки 142–153

```
144 Объявляет — FName PropertyCategoryText;
146 Вызывает check(KeyHandle.IsValid())
147 Объявляет — TSharedPtr<IPropertyHandle> EntryCategoryProperty = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, EntryCategory));
148 Если (EntryCategoryProperty.IsValid())
150   Вызывает EntryCategoryProperty->GetValue(PropertyCategoryText)
152 Возвращает FText::FromName(PropertyCategoryText)
```

<a id="sym-1005814"></a>

## FBlackboardDataDetails::OnKeyCategoryTextCommitted

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.cpp, строка 155 · function

```
void FBlackboardDataDetails::OnKeyCategoryTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST с фрагментами · строки 155–167

```
157 Вызывает check(KeyHandle.IsValid())
158 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
160   Объявляет — TSharedPtr<IPropertyHandle> EntryCategoryProperty = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, EntryCategory));
161   Если (EntryCategoryProperty.IsValid())
163     Вызывает EntryCategoryProperty->SetValue(FName(*InNewText.ToString()))
165   Вызывает PopulateKeyCategories()
```

<a id="sym-1005815"></a>

## FBlackboardDataDetails::MakeKeyCategoryViewWidget

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.cpp, строка 169 · function

```
TSharedRef<ITableRow> FBlackboardDataDetails::MakeKeyCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 169–176

```
171 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(*Item.Get()) ]
```

<a id="sym-1005816"></a>

## FBlackboardDataDetails::OnKeyCategorySelectionChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.cpp, строка 178 · function

```
void FBlackboardDataDetails::OnKeyCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

AST · строки 178–194

```
180 Вызывает check(KeyHandle.IsValid())
181 Если (ProposedSelection.IsValid())
183   Объявляет — FText NewCategory = *ProposedSelection.Get();
184   Объявляет — TSharedPtr<IPropertyHandle> EntryCategoryProperty = KeyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBlackboardEntry, EntryCategory));
185   Если (EntryCategoryProperty.IsValid())
187     Вызывает EntryCategoryProperty->SetValue(FName(*NewCategory.ToString()))
189   Вызывает check(KeyCategoryListView.IsValid())
190   Вызывает check(KeyCategoryComboButton.IsValid())
191   Вызывает KeyCategoryListView->ClearSelection()
192   Вызывает KeyCategoryComboButton->SetIsOpen(false)
```

<a id="sym-1005817"></a>

## FBlackboardDataDetails::PopulateKeyCategories

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.cpp, строка 196 · function

```
void FBlackboardDataDetails::PopulateKeyCategories()
```

AST · строки 196–223

```
198 Вызывает KeyCategorySource.Reset()
199 Вызывает KeyCategorySource.Add(MakeShareable(new FText(LOCTEXT("None", "None"))))
200 Если (!BlackboardData.IsValid())
202   Вызывает UE_LOGF(LogBlackboardEditor, Error, "Unable to populate variable categories without a valid blackboard asset.")
203   Завершает вызов без значения
206 Объявляет — TArray<FBlackboardEntry> AllKeys;
207 Вызывает AllKeys.Append(BlackboardData->ParentKeys)
208 Вызывает AllKeys.Append(BlackboardData->Keys)
210 Объявляет — TArray<FName> UniqueCategories;
211 Перебор — for (const FBlackboardEntry& Entry : AllKeys)
213   Если (!Entry.EntryCategory.IsNone())
215     Вызывает UniqueCategories.AddUnique(Entry.EntryCategory)
219 Перебор — for (const FName& Category : UniqueCategories)
221   Вызывает KeyCategorySource.Add(MakeShareable(new FText(FText::FromName(Category))))
```

<a id="sym-1005818"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FOnGetSelectedBlackboardItemIndex,bool &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnGetSelectedBlackboardItemIndex,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1005819"></a>

## FBlackboardDataDetails::FBlackboardDataDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 35 · function

```
FBlackboardDataDetails::FBlackboardDataDetails(FOnGetSelectedBlackboardItemIndex InOnGetSelectedBlackboardItemIndex,UBlackboardData * InBlackboardData)
```

AST · строки 35–38

```
36 Инициализирует — : OnGetSelectedBlackboardItemIndex(InOnGetSelectedBlackboardItemIndex) , BlackboardData(InBlackboardData)
38 Пустое тело функции.
```

<a id="sym-1005820"></a>

## FBlackboardDataDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 41 · prototype

```
TSharedRef<IDetailCustomization> FBlackboardDataDetails::MakeInstance(FOnGetSelectedBlackboardItemIndex InOnGetSelectedBlackboardItemIndex,UBlackboardData * InBlackboardData)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005811)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005821"></a>

## FBlackboardDataDetails::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 44 · prototype

```
void FBlackboardDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005812)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1005822"></a>

## FBlackboardDataDetails::OnGetKeyCategoryText

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 47 · prototype

```
FText FBlackboardDataDetails::OnGetKeyCategoryText() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005813)

<a id="sym-1005823"></a>

## FBlackboardDataDetails::OnKeyCategoryTextCommitted

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 48 · prototype

```
void FBlackboardDataDetails::OnKeyCategoryTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005814)

<a id="sym-1005824"></a>

## FBlackboardDataDetails::OnKeyCategorySelectionChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 49 · prototype

```
void FBlackboardDataDetails::OnKeyCategorySelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005816)

<a id="sym-1005825"></a>

## FBlackboardDataDetails::MakeKeyCategoryViewWidget

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 50 · prototype

```
TSharedRef<ITableRow> FBlackboardDataDetails::MakeKeyCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005815)

<a id="sym-1005826"></a>

## FBlackboardDataDetails::PopulateKeyCategories

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDataDetails.h, строка 51 · prototype

```
void FBlackboardDataDetails::PopulateKeyCategories()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005817)

<a id="sym-1005827"></a>

## FBlackboardDecoratorDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 29 · function

```
TSharedRef<IDetailCustomization> FBlackboardDecoratorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FBlackboardDecoratorDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable( new FBlackboardDecoratorDetails )
```

<a id="sym-1005828"></a>

## FBlackboardDecoratorDetails::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 35 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlackboardDecoratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 35–109

```
37 Вызывает FBehaviorDecoratorDetails::CustomizeDetails(DetailLayout)
39 Вызывает CacheBlackboardData(DetailLayout)
40 Объявляет — const bool bIsEnabled = CachedBlackboardAsset.IsValid();
41 Объявляет — TAttribute<bool> PropertyEditCheck = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FBehaviorDecoratorDetails::IsEditingEnabled));
43 Объявляет — IDetailCategoryBuilder& FlowCategory = DetailLayout.EditCategory("FlowControl");
44 Записывает в NotifyObserverProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, NotifyObserver))
45 Объявляет — IDetailPropertyRow& AbortRow = FlowCategory.AddProperty(NotifyObserverProperty);
46 Вызывает AbortRow.IsEnabled(PropertyEditCheck)
48 Объявляет — IDetailCategoryBuilder& BBCategory = DetailLayout.EditCategory( "Blackboard" );
49 Объявляет — IDetailPropertyRow& KeySelectorRow = BBCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, BlackboardKey)));
50 Вызывает KeySelectorRow.IsEnabled(bIsEnabled)
52 Записывает в KeyIDProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, BlackboardKey.SelectedKeyID), UBTDecorator_BlackboardBase::StaticClass())
53 Если (KeyIDProperty.IsValid())
55   Объявляет — FSimpleDelegate OnKeyChangedDelegate = FSimpleDelegate::CreateSP( this, &FBlackboardDecoratorDetails::OnKeyIDChanged );
56   Вызывает KeyIDProperty->SetOnPropertyValueChanged(OnKeyChangedDelegate)
57   Вызывает OnKeyIDChanged()
60 Ветка препроцессора — #if WITH_EDITORONLY_DATA
62   Объявляет — IDetailPropertyRow& BasicOpRow = BBCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, BasicOperation)));
63   Вызывает BasicOpRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBlackboardDecoratorDetails::GetBasicOpVisibility)))
64   Вызывает BasicOpRow.IsEnabled(PropertyEditCheck)
66   Объявляет — IDetailPropertyRow& ArithmeticOpRow = BBCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, ArithmeticOperation)));
67   Вызывает ArithmeticOpRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBlackboardDecoratorDetails::GetArithmeticOpVisibility)))
68   Вызывает ArithmeticOpRow.IsEnabled(PropertyEditCheck)
70   Объявляет — IDetailPropertyRow& TextOpRow = BBCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, TextOperation)));
71   Вызывает TextOpRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBlackboardDecoratorDetails::GetTextOpVisibility)))
72   Вызывает TextOpRow.IsEnabled(PropertyEditCheck)
76 Объявляет — IDetailPropertyRow& IntValueRow = BBCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, IntValue)));
77 Вызывает IntValueRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBlackboardDecoratorDetails::GetIntValueVisibility)))
78 Вызывает IntValueRow.IsEnabled(PropertyEditCheck)
80 Объявляет — IDetailPropertyRow& FloatValueRow = BBCategory.AddProperty(DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, FloatValue)));
81 Вызывает FloatValueRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBlackboardDecoratorDetails::GetFloatValueVisibility)))
82 Вызывает FloatValueRow.IsEnabled(PropertyEditCheck)
84 Записывает в StringValueProperty значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UBTDecorator_Blackboard, StringValue))
85 Объявляет — IDetailPropertyRow& StringValueRow = BBCategory.AddProperty(StringValueProperty);
86 Вызывает StringValueRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBlackboardDecoratorDetails::GetStringValueVisibility)))
87 Вызывает StringValueRow.IsEnabled(PropertyEditCheck)
89 Объявляет — IDetailPropertyRow& EnumValueRow = BBCategory.AddProperty(StringValueProperty);
90 Вызывает EnumValueRow.Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FBlackboardDecoratorDetails::GetEnumValueVisibility)))
91 Вызывает EnumValueRow.IsEnabled(PropertyEditCheck)
92 Операция — EnumValueRow.CustomWidget() .NameContent() [ StringValueProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FBlackboardDecoratorDetails::OnGetEnumValueContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBlackboardDecoratorDetails::GetCurrentEnumValueDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1005829"></a>

## FBlackboardDecoratorDetails::CacheBlackboardData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 112 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlackboardDecoratorDetails::CacheBlackboardData(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 112–127

```
114 Объявляет — TArray<TWeakObjectPtr<UObject> > MyOuters;
115 Вызывает DetailLayout.GetObjectsBeingCustomized(MyOuters)
117 Вызывает CachedBlackboardAsset.Reset()
118 Цикл — for (int32 i = 0; i < MyOuters.Num(); i++)
120   Объявляет — UBTNode* NodeOb = Cast<UBTNode>(MyOuters[i].Get());
121   Если (NodeOb)
123     Записывает в CachedBlackboardAsset значение NodeOb->GetBlackboardAsset()
124     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005830"></a>

## FBlackboardDecoratorDetails::OnKeyIDChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 129 · function

```
void FBlackboardDecoratorDetails::OnKeyIDChanged()
```

AST · строки 129–171

```
131 Записывает в CachedOperationType значение EBlackboardKeyOperation::Basic
132 Записывает в CachedCustomObjectType значение nullptr
133 Записывает в CachedKeyType значение nullptr
135 Объявляет — UBlackboardData* Blackboard = CachedBlackboardAsset.Get();
136 Если (Blackboard == nullptr)
138   Завершает вызов без значения
141 Объявляет — int32 KeyID;
142 Объявляет — FPropertyAccess::Result Result = KeyIDProperty->GetValue(KeyID);
143 Если (Result == FPropertyAccess::Success)
145   Объявляет — const FBlackboardEntry* KeyEntry = Blackboard->GetKey(KeyID);
146   Если (KeyEntry && KeyEntry->KeyType)
148     Записывает в CachedKeyType значение KeyEntry->KeyType->GetClass()
149     Записывает в CachedOperationType значение IntCastChecked<uint8>((int32)KeyEntry->KeyType->GetTestOperation())
154 Объявляет — UEnum* SelectedEnumType = NULL;
155 Если (CachedKeyType == UBlackboardKeyType_Enum::StaticClass())
157   Объявляет — const FBlackboardEntry* EntryInfo = Blackboard->GetKey(KeyID);
158   Записывает в SelectedEnumType значение ((UBlackboardKeyType_Enum*)(EntryInfo->KeyType))->EnumType
160 Иначе
160   Если (CachedKeyType == UBlackboardKeyType_NativeEnum::StaticClass())
162     Объявляет — const FBlackboardEntry* EntryInfo = Blackboard->GetKey(KeyID);
163     Записывает в SelectedEnumType значение ((UBlackboardKeyType_NativeEnum*)(EntryInfo->KeyType))->EnumType
166 Если (SelectedEnumType)
168   Записывает в CachedCustomObjectType значение SelectedEnumType
169   Вызывает RefreshEnumPropertyValues()
```

<a id="sym-1005831"></a>

## FBlackboardDecoratorDetails::RefreshEnumPropertyValues

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 173 · function

```
void FBlackboardDecoratorDetails::RefreshEnumPropertyValues()
```

AST · строки 173–185

```
175 Вызывает EnumPropValues.Reset()
177 Если (CachedCustomObjectType)
179   Цикл — for (int32 i = 0; i < CachedCustomObjectType->NumEnums() - 1; i++)
181     Объявляет — FString DisplayedName = CachedCustomObjectType->GetDisplayNameTextByIndex(i).ToString();
182     Вызывает EnumPropValues.Add(DisplayedName)
```

<a id="sym-1005832"></a>

## FBlackboardDecoratorDetails::PreChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 187 · function

```
void FBlackboardDecoratorDetails::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 187–190

```
188 Пустое тело функции.
```

<a id="sym-1005833"></a>

## FBlackboardDecoratorDetails::PostChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 192 · function

```
void FBlackboardDecoratorDetails::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 192–198

```
194 Если (Changed != nullptr && CachedCustomObjectType == Changed)
196   Вызывает RefreshEnumPropertyValues()
```

<a id="sym-1005834"></a>

## FBlackboardDecoratorDetails::OnGetEnumValueContent

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 200 · function

```
TSharedRef<SWidget> FBlackboardDecoratorDetails::OnGetEnumValueContent() const
```

AST · строки 200–211

```
202 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
204 Цикл — for (int32 i = 0; i < EnumPropValues.Num(); i++)
206   Объявляет — FUIAction ItemAction( FExecuteAction::CreateSP( const_cast<FBlackboardDecoratorDetails*>(this), &FBlackboardDecoratorDetails::OnEnumValueComboChange, i ) );
207   Вызывает MenuBuilder.AddMenuEntry( FText::FromString( EnumPropValues[i] ), TAttribute<FText>(), FSlateIcon(), ItemAction)
210 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1005835"></a>

## FBlackboardDecoratorDetails::GetCurrentEnumValueDesc

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 213 · function

```
FText FBlackboardDecoratorDetails::GetCurrentEnumValueDesc() const
```

AST · строки 213–230

```
215 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
216 Объявляет — int32 EnumIndex = INDEX_NONE;
218 Если (CachedCustomObjectType)
222   Объявляет — FString CurrentStringValue;
223   Записывает в Result значение StringValueProperty->GetValue(CurrentStringValue)
224   Записывает в EnumIndex значение CachedCustomObjectType->GetIndexByNameString(CurrentStringValue)
227 Возвращает (Result == FPropertyAccess::Success && EnumPropValues.IsValidIndex(EnumIndex)) ? FText::FromString(EnumPropValues[EnumIndex]) : FText::GetEmpty()
```

<a id="sym-1005836"></a>

## FBlackboardDecoratorDetails::OnEnumValueComboChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 232 · function

```
void FBlackboardDecoratorDetails::OnEnumValueComboChange(int32 Index)
```

AST · строки 232–239

```
234 Если (CachedCustomObjectType)
236   Объявляет — const FString NewStringValue = CachedCustomObjectType->GetNameStringByIndex(Index);
237   Вызывает StringValueProperty->SetValue(NewStringValue)
```

<a id="sym-1005837"></a>

## FBlackboardDecoratorDetails::GetIntValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 241 · function

```
EVisibility FBlackboardDecoratorDetails::GetIntValueVisibility() const
```

AST · строки 241–244

```
243 Возвращает (CachedKeyType == UBlackboardKeyType_Int::StaticClass()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005838"></a>

## FBlackboardDecoratorDetails::GetFloatValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 246 · function

```
EVisibility FBlackboardDecoratorDetails::GetFloatValueVisibility() const
```

AST · строки 246–249

```
248 Возвращает (CachedKeyType == UBlackboardKeyType_Float::StaticClass()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005839"></a>

## FBlackboardDecoratorDetails::GetStringValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 251 · function

```
EVisibility FBlackboardDecoratorDetails::GetStringValueVisibility() const
```

AST · строки 251–254

```
253 Возвращает (CachedOperationType == EBlackboardKeyOperation::Text) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005840"></a>

## FBlackboardDecoratorDetails::GetEnumValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 256 · function

```
EVisibility FBlackboardDecoratorDetails::GetEnumValueVisibility() const
```

AST · строки 256–265

```
258 Если (CachedKeyType == UBlackboardKeyType_Enum::StaticClass() || CachedKeyType == UBlackboardKeyType_NativeEnum::StaticClass())
261   Возвращает EVisibility::Visible
264 Возвращает EVisibility::Collapsed
```

<a id="sym-1005841"></a>

## FBlackboardDecoratorDetails::GetBasicOpVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 267 · function

```
EVisibility FBlackboardDecoratorDetails::GetBasicOpVisibility() const
```

AST · строки 267–270

```
269 Возвращает (CachedOperationType == EBlackboardKeyOperation::Basic) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005842"></a>

## FBlackboardDecoratorDetails::GetArithmeticOpVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 272 · function

```
EVisibility FBlackboardDecoratorDetails::GetArithmeticOpVisibility() const
```

AST · строки 272–275

```
274 Возвращает (CachedOperationType == EBlackboardKeyOperation::Arithmetic) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005843"></a>

## FBlackboardDecoratorDetails::GetTextOpVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.cpp, строка 277 · function

```
EVisibility FBlackboardDecoratorDetails::GetTextOpVisibility() const
```

AST · строки 277–280

```
279 Возвращает (CachedOperationType == EBlackboardKeyOperation::Text) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1005844"></a>

## FBlackboardDecoratorDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 29 · prototype

```
TSharedRef<IDetailCustomization> FBlackboardDecoratorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005827)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005845"></a>

## FBlackboardDecoratorDetails::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 33 · prototype

```
void FBlackboardDecoratorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1005846"></a>

## FBlackboardDecoratorDetails::PreChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 36 · prototype

```
void FBlackboardDecoratorDetails::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005832)

Комментарий исходника

```
INotifyOnEnumChanged interface
```

<a id="sym-1005847"></a>

## FBlackboardDecoratorDetails::PostChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 37 · prototype

```
void FBlackboardDecoratorDetails::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005833)

<a id="sym-1005848"></a>

## FBlackboardDecoratorDetails::CacheBlackboardData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 41 · prototype

```
void FBlackboardDecoratorDetails::CacheBlackboardData(IDetailLayoutBuilder & DetailLayout)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 39](symbols-1006.md#sym-1005828)

<a id="sym-1005849"></a>

## FBlackboardDecoratorDetails::RefreshEnumPropertyValues

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 42 · prototype

```
void FBlackboardDecoratorDetails::RefreshEnumPropertyValues()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005831)

<a id="sym-1005850"></a>

## FBlackboardDecoratorDetails::GetIntValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 44 · prototype

```
EVisibility FBlackboardDecoratorDetails::GetIntValueVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005837)

<a id="sym-1005851"></a>

## FBlackboardDecoratorDetails::GetFloatValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 45 · prototype

```
EVisibility FBlackboardDecoratorDetails::GetFloatValueVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005838)

<a id="sym-1005852"></a>

## FBlackboardDecoratorDetails::GetStringValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 46 · prototype

```
EVisibility FBlackboardDecoratorDetails::GetStringValueVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005839)

<a id="sym-1005853"></a>

## FBlackboardDecoratorDetails::GetEnumValueVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 47 · prototype

```
EVisibility FBlackboardDecoratorDetails::GetEnumValueVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005840)

<a id="sym-1005854"></a>

## FBlackboardDecoratorDetails::GetBasicOpVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 48 · prototype

```
EVisibility FBlackboardDecoratorDetails::GetBasicOpVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005841)

<a id="sym-1005855"></a>

## FBlackboardDecoratorDetails::GetArithmeticOpVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 49 · prototype

```
EVisibility FBlackboardDecoratorDetails::GetArithmeticOpVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005842)

<a id="sym-1005856"></a>

## FBlackboardDecoratorDetails::GetTextOpVisibility

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 50 · prototype

```
EVisibility FBlackboardDecoratorDetails::GetTextOpVisibility() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005843)

<a id="sym-1005857"></a>

## FBlackboardDecoratorDetails::OnKeyIDChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 52 · prototype

```
void FBlackboardDecoratorDetails::OnKeyIDChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005830)

<a id="sym-1005858"></a>

## FBlackboardDecoratorDetails::OnEnumValueComboChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 54 · prototype

```
void FBlackboardDecoratorDetails::OnEnumValueComboChange(int32 Index)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005836)

<a id="sym-1005859"></a>

## FBlackboardDecoratorDetails::OnGetEnumValueContent

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 55 · prototype

```
TSharedRef<SWidget> FBlackboardDecoratorDetails::OnGetEnumValueContent() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005834)

<a id="sym-1005860"></a>

## FBlackboardDecoratorDetails::GetCurrentEnumValueDesc

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardDecoratorDetails.h, строка 56 · prototype

```
FText FBlackboardDecoratorDetails::GetCurrentEnumValueDesc() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005835)

<a id="sym-1005861"></a>

## FBlackboardKeyDetails_Class::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 37 · function

```
TSharedRef<IDetailCustomization> FBlackboardKeyDetails_Class::MakeInstance()
```

AST · строки 37–40

```
39 Возвращает MakeShareable(new FBlackboardKeyDetails_Class())
```

<a id="sym-1005862"></a>

## FBlackboardKeyDetails_Class::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 42 · function

```
void FBlackboardKeyDetails_Class::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 42–69

```
44 Записывает в CachedUtils значение DetailBuilder.GetPropertyUtilities()
45 Записывает в BaseClassProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlackboardKeyType_Class, BaseClass))
46 Вызывает BaseClassProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FBlackboardKeyDetails_Class::OnBaseClassChanged))
48 Объявляет — UObject* BaseClassObject = nullptr;
49 Вызывает BaseClassProperty->GetValue(BaseClassObject)
50 Объявляет — UClass* BaseClass = Cast<UClass>(BaseClassObject);
52 Записывает в DefaultValueProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlackboardKeyType_Class, DefaultValue))
53 Вызывает DefaultValueProperty->MarkHiddenByCustomization()
55 Операция — DetailBuilder.AddCustomRowToCategory(DefaultValueProperty, LOCTEXT("DefaultValue", "DefaultValue")) .NameContent() [ DefaultValueProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SClassPropertyEntryBox) .MetaClass(BaseClass) .AllowNone(true) .AllowAbstract(true) .OnSetClass(this, &FBlackboardKeyDetails_Class::OnSetClass) .SelectedClass(this, &FBlackboardKeyDetails_Class::OnGetSelectedClass) ]
```

<a id="sym-1005863"></a>

## FBlackboardKeyDetails_Class::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 71 · function

```
void FBlackboardKeyDetails_Class::OnBaseClassChanged()
```

AST · строки 71–86

```
73 Объявляет — UObject* BaseClassObject = nullptr;
74 Вызывает BaseClassProperty->GetValue(BaseClassObject)
75 Объявляет — const UClass* BaseClass = Cast<UClass>(BaseClassObject);
76 Объявляет — const UClass* SelectedClass = OnGetSelectedClass();
77 Если (SelectedClass && SelectedClass != BaseClass && !SelectedClass->IsChildOf(BaseClass))
79   Вызывает OnSetClass(nullptr)
82 Если (CachedUtils)
84   Вызывает CachedUtils->ForceRefresh()
```

<a id="sym-1005864"></a>

## FBlackboardKeyDetails_Class::OnSetClass

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 88 · function

```
void FBlackboardKeyDetails_Class::OnSetClass(const UClass * NewClass)
```

Передаёт управление DefaultValueProperty->SetValue с аргументами NewClass. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает DefaultValueProperty->SetValue(NewClass)
```

<a id="sym-1005865"></a>

## FBlackboardKeyDetails_Class::OnGetSelectedClass

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 93 · function

```
const UClass * FBlackboardKeyDetails_Class::OnGetSelectedClass() const
```

AST · строки 93–98

```
95 Объявляет — UObject* DefaultValue = nullptr;
96 Вызывает DefaultValueProperty->GetValue(DefaultValue)
97 Возвращает Cast<UClass>(DefaultValue)
```

<a id="sym-1005866"></a>

## FBlackboardKeyDetails_Object::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 100 · function

```
TSharedRef<IDetailCustomization> FBlackboardKeyDetails_Object::MakeInstance()
```

AST · строки 100–103

```
102 Возвращает MakeShareable(new FBlackboardKeyDetails_Object())
```

<a id="sym-1005867"></a>

## FBlackboardKeyDetails_Object::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 105 · function

```
void FBlackboardKeyDetails_Object::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 105–131

```
107 Записывает в CachedUtils значение DetailBuilder.GetPropertyUtilities()
108 Записывает в BaseClassProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlackboardKeyType_Object, BaseClass))
109 Вызывает BaseClassProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FBlackboardKeyDetails_Object::OnBaseClassChanged))
111 Объявляет — UObject* BaseClassObject = nullptr;
112 Вызывает BaseClassProperty->GetValue(BaseClassObject)
113 Объявляет — UClass* BaseClass = Cast<UClass>(BaseClassObject);
115 Записывает в DefaultValueProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlackboardKeyType_Object, DefaultValue))
116 Вызывает DefaultValueProperty->MarkHiddenByCustomization()
118 Операция — DetailBuilder.AddCustomRowToCategory(DefaultValueProperty, LOCTEXT("DefaultValue", "DefaultValue")) .NameContent() [ DefaultValueProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .AllowedClass(BaseClass) .AllowClear(true) .OnObjectChanged(this, &FBlackboardKeyDetails_Object::OnObjectChanged) .ObjectPath(this, &FBlackboardKeyDetails_Object::OnGetObjectPath) ]
```

<a id="sym-1005868"></a>

## FBlackboardKeyDetails_Object::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 133 · function

```
void FBlackboardKeyDetails_Object::OnBaseClassChanged()
```

AST · строки 133–148

```
135 Объявляет — UObject* BaseClassObject = nullptr;
136 Вызывает BaseClassProperty->GetValue(BaseClassObject)
137 Объявляет — const UClass* BaseClass = Cast<UClass>(BaseClassObject);
138 Объявляет — const UObject* SelectedObject = OnGetSelectedObject();
139 Если (SelectedObject && SelectedObject->GetClass() != BaseClass && !SelectedObject->GetClass()->IsChildOf(BaseClass))
141   Вызывает DefaultValueProperty->SetValue(static_cast<UObject*>(nullptr))
144 Если (CachedUtils)
146   Вызывает CachedUtils->ForceRefresh()
```

<a id="sym-1005869"></a>

## FBlackboardKeyDetails_Object::OnGetSelectedObject

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 150 · function

```
const UObject * FBlackboardKeyDetails_Object::OnGetSelectedObject() const
```

AST · строки 150–155

```
152 Объявляет — UObject* DefaultValue = nullptr;
153 Вызывает DefaultValueProperty->GetValue(DefaultValue)
154 Возвращает DefaultValue
```

<a id="sym-1005870"></a>

## FBlackboardKeyDetails_Object::OnObjectChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 157 · function

```
void FBlackboardKeyDetails_Object::OnObjectChanged(const FAssetData & AssetData)
```

AST · строки 157–160

```
159 Вызывает DefaultValueProperty->SetValue(AssetData.GetAsset())
```

<a id="sym-1005871"></a>

## FBlackboardKeyDetails_Object::OnGetObjectPath

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 162 · function

```
FString FBlackboardKeyDetails_Object::OnGetObjectPath() const
```

AST · строки 162–166

```
164 Объявляет — const UObject* DefaultValue = OnGetSelectedObject();
165 Возвращает DefaultValue ? DefaultValue->GetPathName() : FString()
```

<a id="sym-1005872"></a>

## FBlackboardKeyDetails_Enum::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 168 · function

```
TSharedRef<IDetailCustomization> FBlackboardKeyDetails_Enum::MakeInstance()
```

AST · строки 168–171

```
170 Возвращает MakeShareable(new FBlackboardKeyDetails_Enum())
```

<a id="sym-1005873"></a>

## FBlackboardKeyDetails_Enum::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 173 · function

```
void FBlackboardKeyDetails_Enum::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 173–200

```
175 Записывает в CachedUtils значение DetailBuilder.GetPropertyUtilities()
176 Записывает в EnumTypeProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlackboardKeyType_Enum, EnumType))
177 Вызывает EnumTypeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FBlackboardKeyDetails_Enum::OnEnumTypeChanged))
179 Объявляет — UObject* EnumTypeObject = nullptr;
180 Вызывает EnumTypeProperty->GetValue(EnumTypeObject)
181 Объявляет — UEnum* EnumType = Cast<UEnum>(EnumTypeObject);
183 Записывает в DefaultValueProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UBlackboardKeyType_Enum, DefaultValue))
184 Вызывает DefaultValueProperty->MarkHiddenByCustomization()
186 Если (EnumType)
188   Операция — DetailBuilder.AddCustomRowToCategory(DefaultValueProperty, LOCTEXT("DefaultValue", "DefaultValue")) .NameContent() [ DefaultValueProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEnumComboBox, EnumType) .CurrentValue_Raw(this, &FBlackboardKeyDetails_Enum::GetEnumValue) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &FBlackboardKeyDetails_Enum::OnEnumSelectionChanged)) ]
```

<a id="sym-1005874"></a>

## FBlackboardKeyDetails_Enum::OnEnumSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 202 · function

```
void FBlackboardKeyDetails_Enum::OnEnumSelectionChanged(int32 NewValue,ESelectInfo::Type)
```

AST · строки 202–205

```
204 Вызывает DefaultValueProperty->SetValue(static_cast<uint8>(NewValue))
```

<a id="sym-1005875"></a>

## FBlackboardKeyDetails_Enum::OnEnumTypeChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 207 · function

```
void FBlackboardKeyDetails_Enum::OnEnumTypeChanged()
```

AST · строки 207–214

```
209 Вызывает DefaultValueProperty->SetValue(static_cast<uint8>(0))
210 Если (CachedUtils)
212   Вызывает CachedUtils->ForceRefresh()
```

<a id="sym-1005876"></a>

## FBlackboardKeyDetails_Enum::GetEnumValue

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.cpp, строка 216 · function

```
int32 FBlackboardKeyDetails_Enum::GetEnumValue() const
```

AST · строки 216–221

```
218 Объявляет — uint8 EnumValue = 0;
219 Вызывает DefaultValueProperty->GetValue(EnumValue)
220 Возвращает EnumValue
```

<a id="sym-1005877"></a>

## FBlackboardKeyDetails_Class::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FBlackboardKeyDetails_Class::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005861)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005878"></a>

## FBlackboardKeyDetails_Class::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 26 · prototype

```
void FBlackboardKeyDetails_Class::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005862)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1005879"></a>

## FBlackboardKeyDetails_Class::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 33 · prototype

```
void FBlackboardKeyDetails_Class::OnBaseClassChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005863)

<a id="sym-1005880"></a>

## FBlackboardKeyDetails_Class::OnSetClass

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 34 · prototype

```
void FBlackboardKeyDetails_Class::OnSetClass(const UClass * NewClass)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005864)

<a id="sym-1005881"></a>

## FBlackboardKeyDetails_Class::OnGetSelectedClass

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 35 · prototype

```
const UClass * FBlackboardKeyDetails_Class::OnGetSelectedClass() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005865)

<a id="sym-1005882"></a>

## FBlackboardKeyDetails_Object::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 42 · prototype

```
TSharedRef<IDetailCustomization> FBlackboardKeyDetails_Object::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005866)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005883"></a>

## FBlackboardKeyDetails_Object::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 45 · prototype

```
void FBlackboardKeyDetails_Object::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005867)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1005884"></a>

## FBlackboardKeyDetails_Object::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 52 · prototype

```
void FBlackboardKeyDetails_Object::OnBaseClassChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005868)

<a id="sym-1005885"></a>

## FBlackboardKeyDetails_Object::OnGetSelectedObject

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 53 · prototype

```
const UObject * FBlackboardKeyDetails_Object::OnGetSelectedObject() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005869)

<a id="sym-1005886"></a>

## FBlackboardKeyDetails_Object::OnObjectChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 54 · prototype

```
void FBlackboardKeyDetails_Object::OnObjectChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005870)

<a id="sym-1005887"></a>

## FBlackboardKeyDetails_Object::OnGetObjectPath

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 55 · prototype

```
FString FBlackboardKeyDetails_Object::OnGetObjectPath() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005871)

<a id="sym-1005888"></a>

## FBlackboardKeyDetails_Enum::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 62 · prototype

```
TSharedRef<IDetailCustomization> FBlackboardKeyDetails_Enum::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005872)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005889"></a>

## FBlackboardKeyDetails_Enum::CustomizeDetails

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 65 · prototype

```
void FBlackboardKeyDetails_Enum::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005873)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1005890"></a>

## FBlackboardKeyDetails_Enum::OnEnumSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 72 · prototype

```
void FBlackboardKeyDetails_Enum::OnEnumSelectionChanged(int32 NewValue,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005874)

<a id="sym-1005891"></a>

## FBlackboardKeyDetails_Enum::OnEnumTypeChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 73 · prototype

```
void FBlackboardKeyDetails_Enum::OnEnumTypeChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005875)

<a id="sym-1005892"></a>

## FBlackboardKeyDetails_Enum::GetEnumValue

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardKeysDetails.h, строка 74 · prototype

```
int32 FBlackboardKeyDetails_Enum::GetEnumValue() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005876)

<a id="sym-1005893"></a>

## FBlackboardSelectorDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 40 · function

```
TSharedRef<IPropertyTypeCustomization> FBlackboardSelectorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FBlackboardSelectorDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeShareable( new FBlackboardSelectorDetails )
```

<a id="sym-1005894"></a>

## FBlackboardSelectorDetails::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 45 · function

```
void FBlackboardSelectorDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 45–72

```
47 Записывает в MyStructProperty значение StructPropertyHandle
48 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
50 Вызывает CacheBlackboardData()
52 Операция — HeaderRow.IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FBlackboardSelectorDetails::IsEditingEnabled))) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FBlackboardSelectorDetails::OnGetKeyContent) .ContentPadding(FMargin( 2.0f, 2.0f )) .IsEnabled(this, &FBlackboardSelectorDetails::IsEditingEnabled) .ButtonContent() [ SNew(STextBlock) .Text(this, &FBlackboardSelectorDetails::GetCurrentKeyDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
71 Вызывает InitKeyFromProperty()
```

<a id="sym-1005895"></a>

## FBlackboardSelectorDetails::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 74 · function

```
void FBlackboardSelectorDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1005896"></a>

## FBlackboardSelectorDetails::FindBlackboardAsset

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 78 · function

```
void FBlackboardSelectorDetails::FindBlackboardAsset(const UObject * InObj,const UObject * & OutBlackboardOwner,UBlackboardData * & OutBlackboardAsset) const
```

AST · строки 78–97

```
80 Записывает в OutBlackboardOwner значение nullptr
81 Записывает в OutBlackboardAsset значение nullptr
87 Цикл — for (const UObject* TestOb = InObj; TestOb; TestOb = TestOb->GetOuter())
89   Объявляет — const IBlackboardAssetProvider* Provider = Cast<IBlackboardAssetProvider>(TestOb);
90   Если (Provider)
92     Записывает в OutBlackboardOwner значение TestOb
93     Записывает в OutBlackboardAsset значение Provider->GetBlackboardAsset()
94     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1005897"></a>

## FBlackboardSelectorDetails::CacheBlackboardData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 99 · function

```
void FBlackboardSelectorDetails::CacheBlackboardData()
```

AST · строки 99–201

```
101 Объявляет — TSharedPtr<IPropertyHandleArray> MyFilterProperty = MyStructProperty->GetChildHandle(TEXT("AllowedTypes"))->AsArray();
102 Записывает в MyKeyNameProperty значение MyStructProperty->GetChildHandle(TEXT("SelectedKeyName"))
103 Записывает в MyKeyIDProperty значение MyStructProperty->GetChildHandle(TEXT("SelectedKeyID"))
104 Записывает в MyKeyClassProperty значение MyStructProperty->GetChildHandle(TEXT("SelectedKeyType"))
106 Объявляет — TSharedPtr<IPropertyHandle> NonesAllowed = MyStructProperty->GetChildHandle(TEXT("bNoneIsAllowedValue"));
107 Вызывает NonesAllowed->GetValue(bNoneIsAllowedValue)
109 Вызывает KeyValues.Reset()
111 Если (bNoneIsAllowedValue)
113   Вызывает KeyValues.AddUnique(TEXT("None"))
116 Объявляет — TArray<UBlackboardKeyType*> FilterObjects;
118 Объявляет — uint32 NumElements = 0;
119 Объявляет — FPropertyAccess::Result Result = MyFilterProperty->GetNumElements(NumElements);
120 Если (Result == FPropertyAccess::Success)
122   Цикл — for (uint32 Idx = 0; Idx < NumElements; Idx++)
124     Объявляет — UObject* FilterOb;
125     Записывает в Result значение MyFilterProperty->GetElement(Idx)->GetValue(FilterOb)
126     Если (Result == FPropertyAccess::Success)
128       Объявляет — UBlackboardKeyType* KeyFilterOb = Cast<UBlackboardKeyType>(FilterOb);
129       Если (KeyFilterOb)
131         Вызывает FilterObjects.Add(KeyFilterOb)
137 Объявляет — TArray<UObject*> MyObjects;
138 Вызывает MyStructProperty->GetOuterObjects(MyObjects)
139 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < MyObjects.Num(); ObjectIdx++)
141   Объявляет — const UObject* BlackboardOwner = nullptr;
142   Объявляет — UBlackboardData* BlackboardAsset = nullptr;
143   Вызывает FindBlackboardAsset(MyObjects[ObjectIdx], BlackboardOwner, BlackboardAsset)
145   Если (BlackboardAsset)
147     Записывает в CachedBlackboardAssetOwner значение BlackboardOwner
148     Записывает в CachedBlackboardAsset значение BlackboardAsset
150     Объявляет — TArray<FName> ProcessedNames;
151     Цикл — for (UBlackboardData* It = BlackboardAsset; It; It = It->Parent)
153       Цикл — for (int32 KeyIdx = 0; KeyIdx < It->Keys.Num(); KeyIdx++)
155         Объявляет — const FBlackboardEntry& EntryInfo = It->Keys[KeyIdx];
156         Объявляет — bool bIsKeyOverridden = ProcessedNames.Contains(EntryInfo.EntryName);
157         Объявляет — bool bIsEntryAllowed = !bIsKeyOverridden && (EntryInfo.KeyType != NULL);
159         Вызывает ProcessedNames.Add(EntryInfo.EntryName)
161         Если (bIsEntryAllowed && FilterObjects.Num())
163           Объявляет — bool bFilterPassed = false;
164           Цикл — for (int32 FilterIdx = 0; FilterIdx < FilterObjects.Num(); FilterIdx++)
166             Если (EntryInfo.KeyType->IsAllowedByFilter(FilterObjects[FilterIdx]))
168               Записывает в bFilterPassed значение true
169               Выходит из ближайшего цикла или switch — break;
173           Записывает в bIsEntryAllowed значение bFilterPassed
176         Если (bIsEntryAllowed)
178           Вызывает KeyValues.AddUnique(EntryInfo.EntryName)
183     Выходит из ближайшего цикла или switch — break;
187 Если (GetDefault<UEditorPerProjectUserSettings>()->bDisplayBlackboardKeysInAlphabeticalOrder)
189   Вызывает KeyValues.Sort([](const FName& a, const FName& b) { return a.LexicalLess(b); })
192 Если (!OnBlackboardDataChangedHandle.IsValid())
194   Записывает в OnBlackboardDataChangedHandle значение UBlackboardData::OnBlackboardDataChanged.AddSP(this, &FBlackboardSelectorDetails::OnBlackboardDataChanged)
196 Если (!OnBlackboardOwnerChangedHandle.IsValid())
198   Записывает в OnBlackboardOwnerChangedHandle значение IBlackboardAssetProvider::OnBlackboardOwnerChanged.AddSP(this, &FBlackboardSelectorDetails::OnBlackboardOwnerChanged)
```

<a id="sym-1005898"></a>

## FBlackboardSelectorDetails::CacheBlackboardData::__anon3ebce2260102

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 189 · function

```
FBlackboardSelectorDetails::CacheBlackboardData::__anon3ebce2260102(const FName& a, const FName& b)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — []
189 Возвращает a.LexicalLess(b)
```

<a id="sym-1005899"></a>

## FBlackboardSelectorDetails::OnBlackboardDataChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 203 · function

```
void FBlackboardSelectorDetails::OnBlackboardDataChanged(UBlackboardData * Asset)
```

AST · строки 203–211

```
205 Объявляет — UBlackboardData* CachedAsset = CachedBlackboardAsset.Get();
206 Если (CachedAsset == nullptr || CachedAsset == Asset)
208   Вызывает CacheBlackboardData()
209   Вызывает InitKeyFromProperty()
```

<a id="sym-1005900"></a>

## FBlackboardSelectorDetails::OnBlackboardOwnerChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 213 · function

```
void FBlackboardSelectorDetails::OnBlackboardOwnerChanged(UObject * Owner,UBlackboardData * Asset)
```

AST · строки 213–221

```
215 Объявляет — const UObject* CachedAssetOwner = CachedBlackboardAssetOwner.Get();
216 Если (CachedAssetOwner == nullptr || CachedAssetOwner == Owner)
218   Вызывает CacheBlackboardData()
219   Вызывает InitKeyFromProperty()
```

<a id="sym-1005901"></a>

## FBlackboardSelectorDetails::InitKeyFromProperty

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 223 · function

```
void FBlackboardSelectorDetails::InitKeyFromProperty()
```

AST · строки 223–248

```
225 Объявляет — FName KeyNameValue;
226 Объявляет — FPropertyAccess::Result Result = MyKeyNameProperty->GetValue(KeyNameValue);
227 Если (Result == FPropertyAccess::Success)
229   Объявляет — const int32 KeyIdx = KeyValues.IndexOfByKey(KeyNameValue);
230   Если (KeyIdx == INDEX_NONE)
232     Если (bNoneIsAllowedValue == false)
234       Объявляет — const FName PropName = MyStructProperty->GetProperty() ? MyStructProperty->GetProperty()->GetFName() : NAME_None;
235       Объявляет — const int32 KeyNameIdx = KeyValues.IndexOfByKey(PropName);
237       Вызывает OnKeyComboChange(KeyNameIdx != INDEX_NONE ? KeyNameIdx : 0)
239     Иначе
242       Вызывает MyKeyIDProperty->SetValue((int32)FBlackboard::InvalidKey)
243       Вызывает MyKeyClassProperty->SetValue((UObject*)nullptr)
244       Вызывает MyKeyNameProperty->SetValue(TEXT("None"))
```

<a id="sym-1005902"></a>

## FBlackboardSelectorDetails::OnGetKeyContent

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 250 · function

```
TSharedRef<SWidget> FBlackboardSelectorDetails::OnGetKeyContent() const
```

AST · строки 250–261

```
252 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
254 Цикл — for (int32 Idx = 0; Idx < KeyValues.Num(); Idx++)
256   Объявляет — FUIAction ItemAction( FExecuteAction::CreateSP( const_cast<FBlackboardSelectorDetails*>(this), &FBlackboardSelectorDetails::OnKeyComboChange, Idx) );
257   Вызывает MenuBuilder.AddMenuEntry( FText::FromName( KeyValues[Idx] ), TAttribute<FText>(), FSlateIcon(), ItemAction)
260 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1005903"></a>

## FBlackboardSelectorDetails::GetCurrentKeyDesc

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 263 · function

```
FText FBlackboardSelectorDetails::GetCurrentKeyDesc() const
```

AST · строки 263–270

```
265 Объявляет — FName NameValue;
266 Вызывает MyKeyNameProperty->GetValue(NameValue)
268 Объявляет — const int32 KeyIdx = KeyValues.IndexOfByKey(NameValue);
269 Возвращает KeyValues.IsValidIndex(KeyIdx) ? FText::FromName(KeyValues[KeyIdx]) : FText::FromName(NameValue)
```

<a id="sym-1005904"></a>

## FBlackboardSelectorDetails::OnKeyComboChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 272 · function

```
void FBlackboardSelectorDetails::OnKeyComboChange(int32 Index)
```

AST · строки 272–288

```
274 Если (KeyValues.IsValidIndex(Index))
276   Объявляет — UBlackboardData* BlackboardAsset = CachedBlackboardAsset.Get();
277   Если (BlackboardAsset)
279     Объявляет — const FBlackboard::FKey KeyID = BlackboardAsset->GetKeyID(KeyValues[Index]);
280     Объявляет — const UObject* KeyClass = BlackboardAsset->GetKeyType(KeyID);
282     Вызывает MyKeyClassProperty->SetValue(KeyClass)
283     Вызывает MyKeyIDProperty->SetValue((int32)KeyID)
285     Вызывает MyKeyNameProperty->SetValue(KeyValues[Index])
```

<a id="sym-1005905"></a>

## FBlackboardSelectorDetails::IsEditingEnabled

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.cpp, строка 290 · function

```
bool FBlackboardSelectorDetails::IsEditingEnabled() const
```

AST · строки 290–293

```
292 Возвращает FBehaviorTreeDebugger::IsPIENotSimulating() && PropUtils->IsPropertyEditingEnabled()
```

<a id="sym-1005906"></a>

## FBlackboardSelectorDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 24 · prototype

```
TSharedRef<IPropertyTypeCustomization> FBlackboardSelectorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005893)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1005907"></a>

## FBlackboardSelectorDetails::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 27 · prototype

```
void FBlackboardSelectorDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005894)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1005908"></a>

## FBlackboardSelectorDetails::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 28 · prototype

```
void FBlackboardSelectorDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005895)

<a id="sym-1005909"></a>

## FBlackboardSelectorDetails::CacheBlackboardData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 32 · prototype

```
void FBlackboardSelectorDetails::CacheBlackboardData()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005897)

<a id="sym-1005910"></a>

## FBlackboardSelectorDetails::FindBlackboardAsset

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 33 · prototype

```
void FBlackboardSelectorDetails::FindBlackboardAsset(const UObject * InObj,const UObject * & OutBlackboardOwner,UBlackboardData * & OutBlackboardAsset) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005896)

<a id="sym-1005911"></a>

## FBlackboardSelectorDetails::OnBlackboardDataChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 35 · prototype

```
void FBlackboardSelectorDetails::OnBlackboardDataChanged(UBlackboardData * Asset)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005899)

<a id="sym-1005912"></a>

## FBlackboardSelectorDetails::OnBlackboardOwnerChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 36 · prototype

```
void FBlackboardSelectorDetails::OnBlackboardOwnerChanged(UObject * Owner,UBlackboardData * Asset)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005900)

<a id="sym-1005913"></a>

## FBlackboardSelectorDetails::InitKeyFromProperty

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 38 · prototype

```
void FBlackboardSelectorDetails::InitKeyFromProperty()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005901)

<a id="sym-1005914"></a>

## FBlackboardSelectorDetails::OnKeyComboChange

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 39 · prototype

```
void FBlackboardSelectorDetails::OnKeyComboChange(int32 Index)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005904)

<a id="sym-1005915"></a>

## FBlackboardSelectorDetails::OnGetKeyContent

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 40 · prototype

```
TSharedRef<SWidget> FBlackboardSelectorDetails::OnGetKeyContent() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005902)

<a id="sym-1005916"></a>

## FBlackboardSelectorDetails::GetCurrentKeyDesc

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 41 · prototype

```
FText FBlackboardSelectorDetails::GetCurrentKeyDesc() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005903)

<a id="sym-1005917"></a>

## FBlackboardSelectorDetails::IsEditingEnabled

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/BlackboardSelectorDetails.h, строка 42 · prototype

```
bool FBlackboardSelectorDetails::IsEditingEnabled() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005905)

<a id="sym-1005918"></a>

## FValueOrBBKeyDetails::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 43 · function

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FValueOrBBKeyDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeShareable(new FValueOrBBKeyDetails)
```

<a id="sym-1005919"></a>

## FValueOrBBKeyDetails_Class::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 48 · function

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Class::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FValueOrBBKeyDetails_Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MakeShareable(new FValueOrBBKeyDetails_Class)
```

<a id="sym-1005920"></a>

## FValueOrBBKeyDetails_Enum::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 53 · function

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Enum::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FValueOrBBKeyDetails_Enum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает MakeShareable(new FValueOrBBKeyDetails_Enum)
```

<a id="sym-1005921"></a>

## FValueOrBBKeyDetails_Object::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 58 · function

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Object::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FValueOrBBKeyDetails_Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает MakeShareable(new FValueOrBBKeyDetails_Object)
```

<a id="sym-1005922"></a>

## FValueOrBBKeyDetails_Struct::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 63 · function

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_Struct::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FValueOrBBKeyDetails_Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MakeShareable(new FValueOrBBKeyDetails_Struct)
```

<a id="sym-1005923"></a>

## FValueOrBBKeyDetails_WithChild::MakeInstance

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 68 · function

```
TSharedRef<IPropertyTypeCustomization> FValueOrBBKeyDetails_WithChild::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FValueOrBBKeyDetails_WithChild. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает MakeShareable(new FValueOrBBKeyDetails_WithChild)
```

<a id="sym-1005924"></a>

## FValueOrBBKeyDetails::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 74 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FValueOrBBKeyDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 74–125

```
76 Записывает в StructProperty значение StructPropertyHandle
77 Записывает в KeyProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FValueOrBlackboardKeyBase, Key))
78 Записывает в DefaultValueProperty значение StructPropertyHandle->GetChildHandle(TEXT("DefaultValue"))
79 Записывает в CachedUtils значение StructCustomizationUtils.GetPropertyUtilities()
81 Если (const FProperty* MetaDataProperty = StructPropertyHandle->GetMetaDataProperty())
83   Если (const TMap<FName, FString>* MetaDataMap = MetaDataProperty->GetMetaDataMap())
85     Перебор — for(const TPair<FName, FString>& MetaData : *MetaDataMap)
87       Вызывает DefaultValueProperty->SetInstanceMetaData(MetaData.Key, MetaData.Value)
92 Вызывает ValidateData()
94 Объявляет — TSharedRef<SWidget> DefaultValueWidget = CreateDefaultValueWidget();
95 Вызывает DefaultValueWidget->SetEnabled(TAttribute<bool>(this, &FValueOrBBKeyDetails::CanEditDefaultValue))
97 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ DefaultValueWidget ] + SHorizontalBox::Slot() [ HasAccessToBlackboard() ? SNew(SComboButton) .OnGetMenuContent(this, &FValueOrBBKeyDetails::OnGetKeyNames) .ButtonContent() [ SNew(STextBlock) .Text(this, &FValueOrBBKeyDetails::GetKeyDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] : KeyProperty->CreatePropertyValueWidget() ] .Padding(FMargin(6.0f, 2.0f)) ]
```

<a id="sym-1005925"></a>

## FValueOrBBKeyDetails::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 127 · function

```
void FValueOrBBKeyDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-1005926"></a>

## FValueOrBBKeyDetails::CanEditDefaultValue

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 131 · function

```
bool FValueOrBBKeyDetails::CanEditDefaultValue() const
```

AST · строки 131–136

```
133 Объявляет — FName KeyValue;
134 Вызывает KeyProperty->GetValue(KeyValue)
135 Возвращает KeyValue == FName() || !HasAccessToBlackboard()
```

<a id="sym-1005927"></a>

## FValueOrBBKeyDetails::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 138 · function

```
TSharedRef<SWidget> FValueOrBBKeyDetails::CreateDefaultValueWidget()
```

Возвращает результат DefaultValueProperty->CreatePropertyValueWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает DefaultValueProperty->CreatePropertyValueWidget()
```

<a id="sym-1005928"></a>

## FValueOrBBKeyDetails_Class::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 143 · function

```
void FValueOrBBKeyDetails_Class::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 143–150

```
145 Если ((BaseClassProperty = StructPropertyHandle->GetChildHandle(TEXT("BaseClass"))))
147   Вызывает BaseClassProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FValueOrBBKeyDetails_Class::OnBaseClassChanged))
149 Вызывает FValueOrBBKeyDetails::CustomizeHeader(StructPropertyHandle, HeaderRow, StructCustomizationUtils)
```

<a id="sym-1005929"></a>

## FValueOrBBKeyDetails_Class::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 152 · function

```
void FValueOrBBKeyDetails_Class::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 152–158

```
154 Если (BaseClassProperty && BaseClassProperty->IsEditable())
156   Вызывает StructBuilder.AddProperty(BaseClassProperty.ToSharedRef())
```

<a id="sym-1005930"></a>

## FValueOrBBKeyDetails_Class::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 160 · function

```
TSharedRef<SWidget> FValueOrBBKeyDetails_Class::CreateDefaultValueWidget()
```

AST · строки 160–188

```
162 Если (const FValueOrBlackboardKeyBase* DataPtr = GetDataPtr())
164   Если (const UClass* BaseClass = static_cast<const FValueOrBBKey_Class*>(DataPtr)->BaseClass)
166     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SClassPropertyEntryBox) .MetaClass(BaseClass) .AllowNone(true) .AllowAbstract(true) .OnSetClass(this, &FValueOrBBKeyDetails_Class::OnSetClass) .SelectedClass(this, &FValueOrBBKeyDetails_Class::OnGetSelectedClass) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FValueOrBBKeyDetails_Class::BrowseToClass)) ]
187 Возвращает FValueOrBBKeyDetails::CreateDefaultValueWidget()
```

<a id="sym-1005931"></a>

## FValueOrBBKeyDetails_Enum::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 190 · function

```
void FValueOrBBKeyDetails_Enum::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 190–203

```
192 Если ((EnumTypeProperty = StructPropertyHandle->GetChildHandle(TEXT("EnumType"))))
194   Вызывает EnumTypeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FValueOrBBKeyDetails_Enum::OnEnumTypeChanged))
197 Если ((NativeEnumTypeNameProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FValueOrBBKey_Enum, NativeEnumTypeName))))
199   Вызывает NativeEnumTypeNameProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FValueOrBBKeyDetails_Enum::OnNativeEnumTypeNameChanged))
202 Вызывает FValueOrBBKeyDetails::CustomizeHeader(StructPropertyHandle, HeaderRow, StructCustomizationUtils)
```

<a id="sym-1005932"></a>

## FValueOrBBKeyDetails_Enum::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 205 · function

```
void FValueOrBBKeyDetails_Enum::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 205–216

```
207 Если (EnumTypeProperty && EnumTypeProperty->IsEditable())
209   Вызывает StructBuilder.AddProperty(EnumTypeProperty.ToSharedRef())
212 Если (NativeEnumTypeNameProperty && NativeEnumTypeNameProperty->IsEditable())
214   Вызывает StructBuilder.AddProperty(NativeEnumTypeNameProperty.ToSharedRef())
```

<a id="sym-1005933"></a>

## FValueOrBBKeyDetails_Enum::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 218 · function

```
TSharedRef<SWidget> FValueOrBBKeyDetails_Enum::CreateDefaultValueWidget()
```

AST · строки 218–230

```
220 Если (const FValueOrBlackboardKeyBase* DataPtr = GetDataPtr())
222   Если (UEnum* EnumType = static_cast<const FValueOrBBKey_Enum*>(DataPtr)->EnumType)
224     Возвращает SNew(SEnumComboBox, EnumType) .CurrentValue_Raw(this, &FValueOrBBKeyDetails_Enum::GetEnumValue) .OnEnumSelectionChanged(SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &FValueOrBBKeyDetails_Enum::OnEnumSelectionChanged))
229 Возвращает FValueOrBBKeyDetails::CreateDefaultValueWidget()
```

<a id="sym-1005934"></a>

## FValueOrBBKeyDetails_Object::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 232 · function

```
void FValueOrBBKeyDetails_Object::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 232–240

```
234 Если ((BaseClassProperty = StructPropertyHandle->GetChildHandle(TEXT("BaseClass"))))
236   Вызывает BaseClassProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FValueOrBBKeyDetails_Object::OnBaseClassChanged))
239 Вызывает FValueOrBBKeyDetails::CustomizeHeader(StructPropertyHandle, HeaderRow, StructCustomizationUtils)
```

<a id="sym-1005935"></a>

## FValueOrBBKeyDetails_Object::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 242 · function

```
void FValueOrBBKeyDetails_Object::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 242–248

```
244 Если (BaseClassProperty && BaseClassProperty->IsEditable())
246   Вызывает StructBuilder.AddProperty(BaseClassProperty.ToSharedRef())
```

<a id="sym-1005936"></a>

## FValueOrBBKeyDetails_Object::CreateDefaultValueWidget

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 250 · function

```
TSharedRef<SWidget> FValueOrBBKeyDetails_Object::CreateDefaultValueWidget()
```

AST · строки 250–276

```
252 Если (const FValueOrBlackboardKeyBase* DataPtr = GetDataPtr())
254   Если (UClass* BaseClass = static_cast<const FValueOrBBKey_Object*>(DataPtr)->BaseClass)
256     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SObjectPropertyEntryBox) .AllowedClass(BaseClass) .AllowClear(true) .OnObjectChanged(this, &FValueOrBBKeyDetails_Object::OnObjectChanged) .ObjectPath(this, &FValueOrBBKeyDetails_Object::OnGetObjectPath) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f, 1.0f) [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FValueOrBBKeyDetails_Object::BrowseToObject)) ]
275 Возвращает FValueOrBBKeyDetails::CreateDefaultValueWidget()
```

<a id="sym-1005937"></a>

## FValueOrBBKeyDetails_Struct::CustomizeHeader

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 278 · function

```
void FValueOrBBKeyDetails_Struct::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 278–289

```
280 Вызывает FValueOrBBKeyDetails::CustomizeHeader(StructPropertyHandle, HeaderRow, StructCustomizationUtils)
281 Вызывает HeaderRow.ShouldAutoExpand(true)
283 Записывает в EditDefaultsOnlyProperty значение StructPropertyHandle->GetChildHandle(TEXT("bCanEditDefaultValueType"))
285 Если (!EditDefaultsOnlyProperty.IsValid() || !EditDefaultsOnlyProperty->IsEditable())
287   Вызывает DefaultValueProperty->SetInstanceMetaData(TEXT("StructTypeConst"), TEXT(""))
```

<a id="sym-1005938"></a>

## FValueOrBBKeyDetails_Struct::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 291 · function

```
void FValueOrBBKeyDetails_Struct::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 291–296

```
293 Вызывает FValueOrBBKeyDetails::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
294 Вызывает StructBuilder.AddProperty(DefaultValueProperty.ToSharedRef()) .IsEnabled(TAttribute<bool>(this, &FValueOrBBKeyDetails::CanEditDefaultValue))
```

<a id="sym-1005939"></a>

## FValueOrBBKeyDetails_WithChild::CustomizeChildren

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 298 · function

```
void FValueOrBBKeyDetails_WithChild::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 298–303

```
300 Вызывает FValueOrBBKeyDetails::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
301 Вызывает StructBuilder.AddProperty(DefaultValueProperty.ToSharedRef()) .IsEnabled(TAttribute<bool>(this, &FValueOrBBKeyDetails::CanEditDefaultValue))
```

<a id="sym-1005940"></a>

## FValueOrBBKeyDetails::HasAccessToBlackboard

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 307 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool FValueOrBBKeyDetails::HasAccessToBlackboard() const
```

AST · строки 307–322

```
309 Объявляет — TArray<UObject*> OuterObjects;
310 Вызывает KeyProperty->GetOuterObjects(OuterObjects)
311 Если (OuterObjects.Num() > 0)
313   Если (const UBTNode* OwnerNode = Cast<UBTNode>(OuterObjects[0]))
315     Если (const UBehaviorTree* Tree = Cast<UBehaviorTree>(OwnerNode->GetTreeAsset()))
317       Возвращает Tree->BlackboardAsset != nullptr
321 Возвращает false
```

<a id="sym-1005941"></a>

## FValueOrBBKeyDetails::GetMatchingKeys

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 324 · function

```
void FValueOrBBKeyDetails::GetMatchingKeys(TArray<FName> & OutNames)
```

AST · строки 324–353

```
326 Вызывает OutNames.Add(FName())
327 Объявляет — TArray<UObject*> OuterObjects;
328 Вызывает KeyProperty->GetOuterObjects(OuterObjects)
329 Если (OuterObjects.Num())
331   Если (const FValueOrBlackboardKeyBase* DataPtr = GetDataPtr())
333     Если (const UBTNode* OwnerNode = Cast<UBTNode>(OuterObjects[0]))
335       Если (const UBehaviorTree* Tree = Cast<UBehaviorTree>(OwnerNode->GetTreeAsset()))
337         Объявляет — const UBlackboardData* Blackboard = Tree->GetBlackboardAsset();
338         Цикл с условием — while (Blackboard)
340           Перебор — for (const FBlackboardEntry& BlackboardEntry : Blackboard->Keys)
342             Если (DataPtr->IsCompatibleType(BlackboardEntry.KeyType))
344               Вызывает OutNames.Add(BlackboardEntry.EntryName)
347           Записывает в Blackboard значение Blackboard->Parent
```

<a id="sym-1005942"></a>

## FValueOrBBKeyDetails::ValidateData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 355 · function

```
void FValueOrBBKeyDetails::ValidateData()
```

AST · строки 355–368

```
357 Если (HasAccessToBlackboard())
359   Объявляет — TArray<FName> Keys;
360   Вызывает GetMatchingKeys(Keys)
361   Объявляет — FName NameValue;
362   Вызывает KeyProperty->GetValue(NameValue)
363   Если (!Keys.Contains(NameValue))
365     Вызывает KeyProperty->SetValue(FName())
```

<a id="sym-1005943"></a>

## FValueOrBBKeyDetails_Class::ValidateData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 370 · function

```
void FValueOrBBKeyDetails_Class::ValidateData()
```

AST · строки 370–386

```
372 Вызывает FValueOrBBKeyDetails::ValidateData()
373 Объявляет — UObject* Object = nullptr;
374 Вызывает DefaultValueProperty->GetValue(Object)
375 Если (UClass* SelectedClass = Cast<UClass>(Object))
377   Если (const FValueOrBlackboardKeyBase* DataPtr = GetDataPtr())
379     Объявляет — const UClass* BaseClass = static_cast<const FValueOrBBKey_Class*>(DataPtr)->BaseClass;
380     Если (!BaseClass || !SelectedClass->IsChildOf(BaseClass))
382       Вызывает DefaultValueProperty->SetValue(static_cast<UObject*>(nullptr))
```

<a id="sym-1005944"></a>

## FValueOrBBKeyDetails_Enum::ValidateData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 388 · function

```
void FValueOrBBKeyDetails_Enum::ValidateData()
```

AST · строки 388–411

```
390 Вызывает FValueOrBBKeyDetails::ValidateData()
391 Объявляет — uint8 Value = 0;
392 Если (DefaultValueProperty->GetValue(Value) == FPropertyAccess::Success)
394   Если (const FValueOrBlackboardKeyBase* DataPtr = GetDataPtr())
396     Объявляет — const UEnum* EnumType = static_cast<const FValueOrBBKey_Enum*>(DataPtr)->EnumType;
397     Если (EnumType)
399       Если (!EnumType->IsValidEnumValue(Value) && EnumType->NumEnums())
401         Вызывает DefaultValueProperty->SetValue(uint8(EnumType->GetValueByIndex(0)))
404     Иначе
406       Вызывает DefaultValueProperty->SetValue(uint8(0))
```

<a id="sym-1005945"></a>

## FValueOrBBKeyDetails_Object::ValidateData

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 412 · function

```
void FValueOrBBKeyDetails_Object::ValidateData()
```

AST · строки 412–428

```
414 Вызывает FValueOrBBKeyDetails::ValidateData()
415 Объявляет — UObject* Object = nullptr;
416 Вызывает DefaultValueProperty->GetValue(Object)
417 Если (Object)
419   Если (const FValueOrBlackboardKeyBase* DataPtr = GetDataPtr())
421     Объявляет — const UClass* BaseClass = static_cast<const FValueOrBBKey_Object*>(DataPtr)->BaseClass;
422     Если (!BaseClass || !Object->IsA(BaseClass))
424       Вызывает DefaultValueProperty->SetValue(static_cast<UObject*>(nullptr))
```

<a id="sym-1005946"></a>

## FValueOrBBKeyDetails_Object::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 430 · function

```
void FValueOrBBKeyDetails_Object::OnBaseClassChanged()
```

AST · строки 430–437

```
432 Вызывает ValidateData()
433 Если (CachedUtils)
435   Вызывает CachedUtils->ForceRefresh()
```

<a id="sym-1005947"></a>

## FValueOrBBKeyDetails::OnGetKeyNames

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 439 · function

```
TSharedRef<SWidget> FValueOrBBKeyDetails::OnGetKeyNames()
```

AST · строки 439–452

```
441 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
442 Вызывает MatchingKeys.Empty()
443 Вызывает GetMatchingKeys(MatchingKeys)
445 Цикл — for (int32 i = 0; i < MatchingKeys.Num(); i++)
447   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FValueOrBBKeyDetails::OnKeyChanged, i));
448   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(MatchingKeys[i]), TAttribute<FText>(), FSlateIcon(), ItemAction)
451 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1005948"></a>

## FValueOrBBKeyDetails::OnKeyChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 454 · function

```
void FValueOrBBKeyDetails::OnKeyChanged(int32 Index)
```

AST · строки 454–458

```
456 Объявляет — FName KeyValue = MatchingKeys[Index];
457 Вызывает KeyProperty->SetValue(KeyValue)
```

<a id="sym-1005949"></a>

## FValueOrBBKeyDetails::GetKeyDesc

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 460 · function

```
FText FValueOrBBKeyDetails::GetKeyDesc() const
```

AST · строки 460–466

```
462 Объявляет — FName KeyValue;
463 Вызывает KeyProperty->GetValue(KeyValue)
465 Возвращает FText::FromString(KeyValue.ToString())
```

<a id="sym-1005950"></a>

## FValueOrBBKeyDetails::GetDataPtr

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 468 · function

```
const FValueOrBlackboardKeyBase * FValueOrBBKeyDetails::GetDataPtr() const
```

AST · строки 468–473

```
470 Объявляет — TArray<void*> StructPtrs;
471 Вызывает StructProperty->AccessRawData(StructPtrs)
472 Возвращает (StructPtrs.Num() == 1) ? reinterpret_cast<FValueOrBlackboardKeyBase*>(StructPtrs[0]) : nullptr
```

<a id="sym-1005951"></a>

## FValueOrBBKeyDetails_Class::OnBaseClassChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 475 · function

```
void FValueOrBBKeyDetails_Class::OnBaseClassChanged()
```

AST · строки 475–482

```
477 Вызывает ValidateData()
478 Если (CachedUtils)
480   Вызывает CachedUtils->ForceRefresh()
```

<a id="sym-1005952"></a>

## FValueOrBBKeyDetails_Class::OnSetClass

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 484 · function

```
void FValueOrBBKeyDetails_Class::OnSetClass(const UClass * NewClass)
```

Передаёт управление DefaultValueProperty->SetValue с аргументами NewClass. Сам вызов записан как отдельная инструкция.

AST · строки 484–487

```
486 Вызывает DefaultValueProperty->SetValue(NewClass)
```

<a id="sym-1005953"></a>

## FValueOrBBKeyDetails_Class::OnGetSelectedClass

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 489 · function

```
const UClass * FValueOrBBKeyDetails_Class::OnGetSelectedClass() const
```

AST · строки 489–494

```
491 Объявляет — UObject* DefaultValue = nullptr;
492 Вызывает DefaultValueProperty->GetValue(DefaultValue)
493 Возвращает Cast<UClass>(DefaultValue)
```

<a id="sym-1005954"></a>

## FValueOrBBKeyDetails_Class::BrowseToClass

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 496 · function

```
void FValueOrBBKeyDetails_Class::BrowseToClass() const
```

AST · строки 496–504

```
498 Объявляет — UObject* DefaultValue = nullptr;
499 Вызывает DefaultValueProperty->GetValue(DefaultValue)
500 Если (DefaultValue)
502   Вызывает GEditor->SyncBrowserToObject(DefaultValue)
```

<a id="sym-1005955"></a>

## FValueOrBBKeyDetails_Enum::OnEnumTypeChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 506 · function

```
void FValueOrBBKeyDetails_Enum::OnEnumTypeChanged()
```

AST · строки 506–513

```
508 Вызывает ValidateData()
509 Если (CachedUtils)
511   Вызывает CachedUtils->ForceRefresh()
```

<a id="sym-1005956"></a>

## FValueOrBBKeyDetails_Enum::OnEnumSelectionChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 515 · function

```
void FValueOrBBKeyDetails_Enum::OnEnumSelectionChanged(int32 NewValue,ESelectInfo::Type)
```

AST · строки 515–518

```
517 Вызывает DefaultValueProperty->SetValue(static_cast<uint8>(NewValue))
```

<a id="sym-1005957"></a>

## FValueOrBBKeyDetails_Enum::OnNativeEnumTypeNameChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 520 · function

```
void FValueOrBBKeyDetails_Enum::OnNativeEnumTypeNameChanged()
```

AST · строки 520–538

```
522 Вызывает EnumTypeProperty->SetValue(static_cast<UEnum*>(nullptr))
524 Объявляет — FString NativeEnumTypeName;
525 Если (NativeEnumTypeNameProperty->GetValue(NativeEnumTypeName) == FPropertyAccess::Success)
527   Если (const UEnum* const NativeEnumType = UClass::TryFindTypeSlow<UEnum>(NativeEnumTypeName, EFindFirstObjectOptions::ExactClass))
529     Вызывает EnumTypeProperty->SetValue(NativeEnumType)
533 Вызывает ValidateData()
534 Если (CachedUtils)
536   Вызывает CachedUtils->ForceRefresh()
```

<a id="sym-1005958"></a>

## FValueOrBBKeyDetails_Enum::GetEnumValue

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 540 · function

```
int32 FValueOrBBKeyDetails_Enum::GetEnumValue() const
```

AST · строки 540–545

```
542 Объявляет — uint8 EnumValue = 0;
543 Вызывает DefaultValueProperty->GetValue(EnumValue)
544 Возвращает EnumValue
```

<a id="sym-1005959"></a>

## FValueOrBBKeyDetails_Enum::CanEditEnumType

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 547 · function

```
bool FValueOrBBKeyDetails_Enum::CanEditEnumType() const
```

AST · строки 547–552

```
549 Объявляет — FString NativeEnumTypeName;
550 Объявляет — const FPropertyAccess::Result NativeEnumTypeNamePropertyAccessResult = NativeEnumTypeNameProperty->GetValue(NativeEnumTypeName);
551 Возвращает (NativeEnumTypeNamePropertyAccessResult != FPropertyAccess::Success) || NativeEnumTypeName.IsEmpty()
```

<a id="sym-1005960"></a>

## FValueOrBBKeyDetails_Object::OnObjectChanged

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 554 · function

```
void FValueOrBBKeyDetails_Object::OnObjectChanged(const FAssetData & AssetData)
```

AST · строки 554–557

```
556 Вызывает DefaultValueProperty->SetValue(AssetData.GetAsset())
```

<a id="sym-1005961"></a>

## FValueOrBBKeyDetails_Object::OnGetObjectPath

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 559 · function

```
FString FValueOrBBKeyDetails_Object::OnGetObjectPath() const
```

AST · строки 559–564

```
561 Объявляет — UObject* DefaultValue = nullptr;
562 Вызывает DefaultValueProperty->GetValue(DefaultValue)
563 Возвращает DefaultValue ? DefaultValue->GetPathName() : FString()
```

<a id="sym-1005962"></a>

## FValueOrBBKeyDetails_Object::BrowseToObject

Source/Editor/BehaviorTreeEditor/Private/DetailCustomizations/ValueOrBBKeyDetails.cpp, строка 566 · function

```
void FValueOrBBKeyDetails_Object::BrowseToObject() const
```

AST · строки 566–574

```
568 Объявляет — UObject* DefaultValue = nullptr;
569 Вызывает DefaultValueProperty->GetValue(DefaultValue)
570 Если (DefaultValue)
572   Вызывает GEditor->SyncBrowserToObject(DefaultValue)
```

<a id="sym-1005963"></a>

## FBehaviorTreeSchemaAction_AutoArrange::PerformAction

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 54 · function

```
UEdGraphNode * FBehaviorTreeSchemaAction_AutoArrange::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 54–63

```
56 Объявляет — UBehaviorTreeGraph* Graph = Cast<UBehaviorTreeGraph>(ParentGraph);
57 Если (Graph)
59   Вызывает Graph->AutoArrange()
62 Возвращает NULL
```

<a id="sym-1005964"></a>

## UEdGraphSchema_BehaviorTree::UEdGraphSchema_BehaviorTree

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 69 · function

```
UEdGraphSchema_BehaviorTree::UEdGraphSchema_BehaviorTree(const FObjectInitializer & ObjectInitializer)
```

AST · строки 69–75

```
69 Инициализирует — : Super(ObjectInitializer)
71 Записывает в CompositeDecoratorClass значение UBehaviorTreeGraphNode_CompositeDecorator::StaticClass()
72 Записывает в DecoratorClass значение UBehaviorTreeGraphNode_Decorator::StaticClass()
73 Записывает в TaskClass значение UBehaviorTreeGraphNode_Task::StaticClass()
74 Записывает в ServiceClass значение UBehaviorTreeGraphNode_Service::StaticClass()
```

<a id="sym-1005965"></a>

## UEdGraphSchema_BehaviorTree::CreateDefaultNodesForGraph

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 77 · function

```
void UEdGraphSchema_BehaviorTree::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 77–83

```
79 Объявляет — FGraphNodeCreator<UBehaviorTreeGraphNode_Root> NodeCreator(Graph);
80 Объявляет — UBehaviorTreeGraphNode_Root* MyNode = NodeCreator.CreateNode(true, Cast<UBehaviorTreeGraph>(&Graph)->RootNodeClass);
81 Вызывает NodeCreator.Finalize()
82 Вызывает SetNodeMetaData(MyNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-1005966"></a>

## UEdGraphSchema_BehaviorTree::GetGraphNodeContextActions

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 85 · function

```
void UEdGraphSchema_BehaviorTree::GetGraphNodeContextActions(FGraphContextMenuBuilder & ContextMenuBuilder,int32 SubNodeFlags) const
```

AST · строки 85–98

```
87 Вызывает Super::GetGraphNodeContextActions(ContextMenuBuilder, SubNodeFlags)
89 Если (SubNodeFlags == ESubNode::Decorator)
91   Объявляет — const FText Category = FObjectEditorUtils::GetCategoryText(CompositeDecoratorClass);
92   Объявляет — UEdGraph* Graph = (UEdGraph*)ContextMenuBuilder.CurrentGraph;
93   Объявляет — UBehaviorTreeGraphNode_CompositeDecorator* OpNode = NewObject<UBehaviorTreeGraphNode_CompositeDecorator>(Graph, CompositeDecoratorClass);
94   Объявляет — TSharedPtr<FAISchemaAction_NewSubNode> AddOpAction = UAIGraphSchema::AddNewSubNodeAction(ContextMenuBuilder, Category, FText::FromString(OpNode->GetNodeTypeDescription()), OpNode->GetTooltipText());
95   Записывает в AddOpAction->ParentNode значение Cast<UBehaviorTreeGraphNode>(ContextMenuBuilder.SelectedObjects[0])
96   Записывает в AddOpAction->NodeTemplate значение OpNode
```

<a id="sym-1005967"></a>

## UEdGraphSchema_BehaviorTree::GetSubNodeClasses

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 100 · function

```
void UEdGraphSchema_BehaviorTree::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

AST · строки 100–114

```
102 Объявляет — FGraphNodeClassHelper& ClassCache = GetClassCache();
104 Если (SubNodeFlags == ESubNode::Decorator)
106   Вызывает ClassCache.GatherClasses(UBTDecorator::StaticClass(), ClassData)
107   Записывает в GraphNodeClass значение DecoratorClass
109 Иначе
111   Вызывает ClassCache.GatherClasses(UBTService::StaticClass(), ClassData)
112   Записывает в GraphNodeClass значение ServiceClass
```

<a id="sym-1005968"></a>

## UEdGraphSchema_BehaviorTree::GetClassCache

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 116 · function

```
FGraphNodeClassHelper & UEdGraphSchema_BehaviorTree::GetClassCache() const
```

Границы Ctags · строки 116–122

```
118 Объявляет — const FBehaviorTreeEditorModule& EditorModule = FModuleManager::GetModuleChecked<FBehaviorTreeEditorModule>(TEXT("BehaviorTreeEditor"));
119 Объявляет — FGraphNodeClassHelper* ClassHelper = EditorModule.GetClassCache().Get();
120 Вызывает check(ClassHelper)
121 Возвращает *ClassHelper
```

<a id="sym-1005969"></a>

## UEdGraphSchema_BehaviorTree::IsNodeSubtreeTask

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 124 · function

```
bool UEdGraphSchema_BehaviorTree::IsNodeSubtreeTask(const FGraphNodeClassData & NodeClass) const
```

AST · строки 124–127

```
126 Возвращает NodeClass.GetClassName() == UBTTask_RunBehavior::StaticClass()->GetName()
```

<a id="sym-1005970"></a>

## UEdGraphSchema_BehaviorTree::GetGraphContextActions

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 129 · function

```
void UEdGraphSchema_BehaviorTree::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 129–215

```
131 Объявляет — const FName PinCategory = ContextMenuBuilder.FromPin ? ContextMenuBuilder.FromPin->PinType.PinCategory : UBehaviorTreeEditorTypes::PinCategory_MultipleNodes;
135 Объявляет — const bool bNoParent = (ContextMenuBuilder.FromPin == NULL);
136 Объявляет — const bool bOnlyTasks = (PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleTask);
137 Объявляет — const bool bOnlyComposites = (PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleComposite);
138 Объявляет — const bool bAllowComposites = bNoParent || !bOnlyTasks || bOnlyComposites;
139 Объявляет — const bool bAllowTasks = bNoParent || !bOnlyComposites || bOnlyTasks;
141 Объявляет — FGraphNodeClassHelper& ClassCache = GetClassCache();
143 Если (bAllowComposites)
145   Объявляет — FCategorizedGraphActionListBuilder CompositesBuilder(TEXT("Composites"));
147   Объявляет — TArray<FGraphNodeClassData> NodeClasses;
148   Вызывает ClassCache.GatherClasses(UBTCompositeNode::StaticClass(), NodeClasses)
150   Объявляет — const FString ParallelClassName = UBTComposite_SimpleParallel::StaticClass()->GetName();
151   Перебор — for (const auto& NodeClass : NodeClasses)
153     Объявляет — const FText NodeTypeName = FText::FromString(FName::NameToDisplayString(NodeClass.ToString(), false));
155     Объявляет — TSharedPtr<FAISchemaAction_NewNode> AddOpAction = UAIGraphSchema::AddNewNodeAction(CompositesBuilder, NodeClass.GetCategory(), NodeTypeName, NodeClass.GetTooltip());
157     Объявляет — UClass* GraphNodeClass = UBehaviorTreeGraphNode_Composite::StaticClass();
158     Если (NodeClass.GetClassName() == ParallelClassName)
160       Записывает в GraphNodeClass значение UBehaviorTreeGraphNode_SimpleParallel::StaticClass()
163     Объявляет — UBehaviorTreeGraphNode* OpNode = NewObject<UBehaviorTreeGraphNode>(ContextMenuBuilder.OwnerOfTemporaries, GraphNodeClass);
164     Записывает в OpNode->ClassData значение NodeClass
165     Записывает в AddOpAction->NodeTemplate значение OpNode
168   Вызывает ContextMenuBuilder.Append(CompositesBuilder)
171 Если (bAllowTasks)
173   Объявляет — FCategorizedGraphActionListBuilder TasksBuilder(TEXT("Tasks"));
175   Объявляет — TArray<FGraphNodeClassData> NodeClasses;
176   Вызывает ClassCache.GatherClasses(UBTTaskNode::StaticClass(), NodeClasses)
178   Перебор — for (const auto& NodeClass : NodeClasses)
180     Объявляет — const FText NodeTypeName = FText::FromString(FName::NameToDisplayString(NodeClass.ToString(), false));
182     Объявляет — TSharedPtr<FAISchemaAction_NewNode> AddOpAction = UAIGraphSchema::AddNewNodeAction(TasksBuilder, NodeClass.GetCategory(), NodeTypeName, NodeClass.GetTooltip());
184     Объявляет — UClass* GraphNodeClass = TaskClass;
185     Если (IsNodeSubtreeTask(NodeClass))
187       Записывает в GraphNodeClass значение UBehaviorTreeGraphNode_SubtreeTask::StaticClass()
190     Объявляет — UBehaviorTreeGraphNode* OpNode = NewObject<UBehaviorTreeGraphNode>(ContextMenuBuilder.OwnerOfTemporaries, GraphNodeClass);
191     Записывает в OpNode->ClassData значение NodeClass
192     Записывает в AddOpAction->NodeTemplate значение OpNode
195   Вызывает ContextMenuBuilder.Append(TasksBuilder)
198 Если (bNoParent)
200   Объявляет — TSharedPtr<FBehaviorTreeSchemaAction_AutoArrange> Action = TSharedPtr<FBehaviorTreeSchemaAction_AutoArrange>( new FBehaviorTreeSchemaAction_AutoArrange(FText::GetEmpty(), LOCTEXT("AutoArrange", "Auto Arrange"), FText::GetEmpty(), 0) );
204   Вызывает ContextMenuBuilder.AddAction(Action)
209 Объявляет — TSharedPtr<FAISchemaAction_AddComment> Action = TSharedPtr<FAISchemaAction_AddComment>( new FAISchemaAction_AddComment(LOCTEXT("AddComment", "Add Comment"), LOCTEXT("AddComment_Tooltip", "Adds a comment node to the graph.")) );
213 Вызывает ContextMenuBuilder.AddAction(Action)
```

<a id="sym-1005971"></a>

## UEdGraphSchema_BehaviorTree::GetContextMenuActions

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 217 · function

```
void UEdGraphSchema_BehaviorTree::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 217–236

```
219 Если (Context->Node && !Context->Pin)
221   Объявляет — const UBehaviorTreeGraphNode* BTGraphNode = Cast<const UBehaviorTreeGraphNode>(Context->Node);
222   Если (BTGraphNode && BTGraphNode->CanPlaceBreakpoints())
224     Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaBreakpoints", LOCTEXT("BreakpointsHeader", "Breakpoints"));
226     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().ToggleBreakpoint)
227     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().AddBreakpoint)
228     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().RemoveBreakpoint)
229     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().EnableBreakpoint)
230     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().DisableBreakpoint)
235 Вызывает Super::GetContextMenuActions(Menu, Context)
```

<a id="sym-1005972"></a>

## UEdGraphSchema_BehaviorTree::CanCreateConnection

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 238 · function

```
const FPinConnectionResponse UEdGraphSchema_BehaviorTree::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 238–375

```
241 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
243   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorSameNode","Both are on the same node"))
246 Объявляет — const bool bPinAIsSingleComposite = (PinA->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleComposite);
247 Объявляет — const bool bPinAIsSingleTask = (PinA->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleTask);
248 Объявляет — const bool bPinAIsSingleNode = (PinA->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleNode);
250 Объявляет — const bool bPinBIsSingleComposite = (PinB->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleComposite);
251 Объявляет — const bool bPinBIsSingleTask = (PinB->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleTask);
252 Объявляет — const bool bPinBIsSingleNode = (PinB->PinType.PinCategory == UBehaviorTreeEditorTypes::PinCategory_SingleNode);
254 Объявляет — const bool bPinAIsTask = PinA->GetOwningNode()->IsA(UBehaviorTreeGraphNode_Task::StaticClass());
255 Объявляет — const bool bPinAIsComposite = PinA->GetOwningNode()->IsA(UBehaviorTreeGraphNode_Composite::StaticClass());
257 Объявляет — const bool bPinBIsTask = PinB->GetOwningNode()->IsA(UBehaviorTreeGraphNode_Task::StaticClass());
258 Объявляет — const bool bPinBIsComposite = PinB->GetOwningNode()->IsA(UBehaviorTreeGraphNode_Composite::StaticClass());
260 Если ((bPinAIsSingleComposite && !bPinBIsComposite) || (bPinBIsSingleComposite && !bPinAIsComposite))
262   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorOnlyComposite","Only composite nodes are allowed"))
265 Если ((bPinAIsSingleTask && !bPinBIsTask) || (bPinBIsSingleTask && !bPinAIsTask))
267   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorOnlyTask","Only task nodes are allowed"))
271 Если ((PinA->Direction == EGPD_Input) && (PinB->Direction == EGPD_Input))
273   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorInput", "Can't connect input node to input node"))
275 Иначе
275   Если ((PinB->Direction == EGPD_Output) && (PinA->Direction == EGPD_Output))
277     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorOutput", "Can't connect output node to output node"))
280 Операция — class FNodeVisitorCycleChecker { public: /** Check whether a loop in the graph would be caused by linking the passed-in nodes */ bool CheckForLoop(UEdGraphNode* StartNode, UEdGraphNode* EndNode) { VisitedNodes.Add(EndNode); return TraverseInputNodesToRoot(StartNode); } private: /** * Helper function for CheckForLoop() * @param Node The node to start traversal at * @return true if we reached a root node (i.e. a node with no input pins), false if we encounter a node we have already seen */ bool TraverseInputNodesToRoot(UEdGraphNode* Node) { VisitedNodes.Add(Node); // Follow every input pin until we cant any more ('root') or we reach a node we have seen (cycle) for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex) { UEdGraphPin* MyPin = Node->Pins[PinIndex]; if (MyPin->Direction == EGPD_Input) { for (int32 LinkedPinIndex = 0; LinkedPinIndex < MyPin->LinkedTo.Num(); ++LinkedPinIndex) { UEdGraphPin* OtherPin = MyPin->LinkedTo[LinkedPinIndex]; if( OtherPin ) { UEdGraphNode* OtherNode = OtherPin->GetOwningNode(); if (VisitedNodes.Contains(OtherNode)) { return false; } else { return TraverseInputNodesToRoot(OtherNode); } } } } } return true; } TSet<UEdGraphNode*> VisitedNodes; }
333 Объявляет — FNodeVisitorCycleChecker CycleChecker;
334 Если (!CycleChecker.CheckForLoop(PinA->GetOwningNode(), PinB->GetOwningNode()))
336   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("PinErrorcycle", "Can't create a graph cycle"))
339 Объявляет — const bool bPinASingleLink = bPinAIsSingleComposite || bPinAIsSingleTask || bPinAIsSingleNode;
340 Объявляет — const bool bPinBSingleLink = bPinBIsSingleComposite || bPinBIsSingleTask || bPinBIsSingleNode;
342 Если (PinB->Direction == EGPD_Input && PinB->LinkedTo.Num() > 0)
344   Если (bPinASingleLink)
346     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_AB, LOCTEXT("PinConnectReplace", "Replace connection"))
348   Иначе
350     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_B, LOCTEXT("PinConnectReplace", "Replace connection"))
353 Иначе
353   Если (PinA->Direction == EGPD_Input && PinA->LinkedTo.Num() > 0)
355     Если (bPinBSingleLink)
357       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_AB, LOCTEXT("PinConnectReplace", "Replace connection"))
359     Иначе
361       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, LOCTEXT("PinConnectReplace", "Replace connection"))
365 Если (bPinASingleLink && PinA->LinkedTo.Num() > 0)
367   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, LOCTEXT("PinConnectReplace", "Replace connection"))
369 Иначе
369   Если (bPinBSingleLink && PinB->LinkedTo.Num() > 0)
371     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_B, LOCTEXT("PinConnectReplace", "Replace connection"))
374 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, LOCTEXT("PinConnect", "Connect nodes"))
```

<a id="sym-1005973"></a>

## UEdGraphSchema_BehaviorTree::CanCreateConnection::FNodeVisitorCycleChecker::CheckForLoop

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 284 · function

```
bool UEdGraphSchema_BehaviorTree::CanCreateConnection::FNodeVisitorCycleChecker::CheckForLoop(UEdGraphNode * StartNode,UEdGraphNode * EndNode)
```

AST · строки 284–288

```
286 Вызывает VisitedNodes.Add(EndNode)
287 Возвращает TraverseInputNodesToRoot(StartNode)
```

<a id="sym-1005974"></a>

## UEdGraphSchema_BehaviorTree::CanCreateConnection::FNodeVisitorCycleChecker::TraverseInputNodesToRoot

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 296 · function

```
bool UEdGraphSchema_BehaviorTree::CanCreateConnection::FNodeVisitorCycleChecker::TraverseInputNodesToRoot(UEdGraphNode * Node)
```

AST · строки 296–327

```
298 Вызывает VisitedNodes.Add(Node)
301 Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
303   Объявляет — UEdGraphPin* MyPin = Node->Pins[PinIndex];
305   Если (MyPin->Direction == EGPD_Input)
307     Цикл — for (int32 LinkedPinIndex = 0; LinkedPinIndex < MyPin->LinkedTo.Num(); ++LinkedPinIndex)
309       Объявляет — UEdGraphPin* OtherPin = MyPin->LinkedTo[LinkedPinIndex];
310       Если ( OtherPin )
312         Объявляет — UEdGraphNode* OtherNode = OtherPin->GetOwningNode();
313         Если (VisitedNodes.Contains(OtherNode))
315           Возвращает false
317         Иначе
319           Возвращает TraverseInputNodesToRoot(OtherNode)
326 Возвращает true
```

<a id="sym-1005975"></a>

## UEdGraphSchema_BehaviorTree::CanMergeNodes

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 377 · function

```
const FPinConnectionResponse UEdGraphSchema_BehaviorTree::CanMergeNodes(const UEdGraphNode * NodeA,const UEdGraphNode * NodeB) const
```

AST · строки 377–445

```
380 Если (NodeA == NodeB)
382   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Both are the same node"))
385 Объявляет — const bool bNodeAIsDecorator = NodeA->IsA(UBehaviorTreeGraphNode_Decorator::StaticClass()) || NodeA->IsA(UBehaviorTreeGraphNode_CompositeDecorator::StaticClass());
386 Объявляет — const bool bNodeAIsService = NodeA->IsA(UBehaviorTreeGraphNode_Service::StaticClass());
387 Объявляет — const bool bNodeBIsComposite = NodeB->IsA(UBehaviorTreeGraphNode_Composite::StaticClass());
388 Объявляет — const bool bNodeBIsTask = NodeB->IsA(UBehaviorTreeGraphNode_Task::StaticClass());
389 Объявляет — const bool bNodeBIsDecorator = NodeB->IsA(UBehaviorTreeGraphNode_Decorator::StaticClass()) || NodeB->IsA(UBehaviorTreeGraphNode_CompositeDecorator::StaticClass());
390 Объявляет — const bool bNodeBIsService = NodeB->IsA(UBehaviorTreeGraphNode_Service::StaticClass());
392 Если (FBehaviorTreeDebugger::IsPIENotSimulating())
394   Если (bNodeAIsDecorator)
396     Объявляет — const UBehaviorTreeGraphNode* BTNodeA = Cast<const UBehaviorTreeGraphNode>(NodeA);
397     Объявляет — const UBehaviorTreeGraphNode* BTNodeB = Cast<const UBehaviorTreeGraphNode>(NodeB);
399     Если (BTNodeA && BTNodeA->bInjectedNode)
401       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("MergeInjectedNodeNoMove", "Can't move injected nodes!"))
404     Если (BTNodeB && BTNodeB->bInjectedNode)
406       Объявляет — const UBehaviorTreeGraphNode* ParentNodeB = Cast<const UBehaviorTreeGraphNode>(BTNodeB->ParentNode);
408       Объявляет — int32 FirstInjectedIdx = INDEX_NONE;
409       Цикл — for (int32 Idx = 0; Idx < ParentNodeB->Decorators.Num(); Idx++)
411         Если (ParentNodeB->Decorators[Idx]->bInjectedNode)
413           Записывает в FirstInjectedIdx значение Idx
414           Выходит из ближайшего цикла или switch — break;
418       Объявляет — int32 NodeIdx = ParentNodeB->Decorators.IndexOfByKey(BTNodeB);
419       Если (NodeIdx != FirstInjectedIdx)
421         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("MergeInjectedNodeAtEnd", "Decorators must be placed above injected nodes!"))
425     Если (BTNodeB && BTNodeB->Decorators.Num())
427       Цикл — for (int32 Idx = 0; Idx < BTNodeB->Decorators.Num(); Idx++)
429         Если (BTNodeB->Decorators[Idx]->bInjectedNode)
431           Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("MergeInjectedNodeAtEnd", "Decorators must be placed above injected nodes!"))
437   Если ((bNodeAIsDecorator && (bNodeBIsComposite || bNodeBIsTask || bNodeBIsDecorator)) || (bNodeAIsService && (bNodeBIsComposite || bNodeBIsTask || bNodeBIsService)))
440     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
444 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
```

<a id="sym-1005976"></a>

## UEdGraphSchema_BehaviorTree::GetPinTypeColor

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 447 · function

```
FLinearColor UEdGraphSchema_BehaviorTree::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 447–450

```
449 Возвращает FColor::White
```

<a id="sym-1005977"></a>

## UEdGraphSchema_BehaviorTree::CreateConnectionDrawingPolicy

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 452 · function

```
class:FConnectionDrawingPolicy * UEdGraphSchema_BehaviorTree::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 452–455

```
454 Возвращает new FBehaviorTreeConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-1005978"></a>

## UEdGraphSchema_BehaviorTree::IsCacheVisualizationOutOfDate

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 457 · function

```
bool UEdGraphSchema_BehaviorTree::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

Результат определяет оператор != для левого операнда CurrentCacheRefreshID и правого операнда InVisualizationCacheID.

AST · строки 457–460

```
459 Возвращает CurrentCacheRefreshID != InVisualizationCacheID
```

<a id="sym-1005979"></a>

## UEdGraphSchema_BehaviorTree::GetCurrentVisualizationCacheID

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 462 · function

```
int32 UEdGraphSchema_BehaviorTree::GetCurrentVisualizationCacheID() const
```

AST · строки 462–465

```
464 Возвращает CurrentCacheRefreshID
```

<a id="sym-1005980"></a>

## UEdGraphSchema_BehaviorTree::ForceVisualizationCacheClear

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTree.cpp, строка 467 · function

```
void UEdGraphSchema_BehaviorTree::ForceVisualizationCacheClear() const
```

AST · строки 467–470

```
469 Операция — ++CurrentCacheRefreshID
```

<a id="sym-1005981"></a>

## FDecoratorSchemaAction_NewNode::PerformAction

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 31 · function

```
UEdGraphNode * FDecoratorSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 31–81

```
33 Объявляет — UEdGraphNode* ResultNode = NULL;
36 Если (NodeTemplate != NULL)
38   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
39   Вызывает ParentGraph->Modify()
40   Если (FromPin)
42     Вызывает FromPin->Modify()
45   Вызывает NodeTemplate->SetFlags(RF_Transactional)
48   Вызывает NodeTemplate->Rename(NULL, ParentGraph, REN_NonTransactional)
50   Вызывает ParentGraph->AddNode(NodeTemplate, true)
52   Вызывает NodeTemplate->CreateNewGuid()
53   Вызывает NodeTemplate->PostPlacedNewNode()
54   Вызывает NodeTemplate->AllocateDefaultPins()
55   Вызывает NodeTemplate->AutowireNewNode(FromPin)
59   Объявляет — int32 XLocation = Location.X;
60   Если (FromPin && FromPin->Direction == EGPD_Input)
62     Объявляет — UEdGraphNode* PinNode = FromPin->GetOwningNode();
63     Объявляет — const float XDelta = FMath::Abs(PinNode->NodePosX - Location.X);
65     Если (XDelta < DecoratorSchema::NodeDistance)
69       Записывает в XLocation значение PinNode->NodePosX - DecoratorSchema::NodeDistance
73   Записывает в NodeTemplate->NodePosX значение XLocation
74   Записывает в NodeTemplate->NodePosY значение Location.Y
75   Вызывает NodeTemplate->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
77   Записывает в ResultNode значение NodeTemplate
80 Возвращает ResultNode
```

<a id="sym-1005982"></a>

## FDecoratorSchemaAction_NewNode::PerformAction

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 83 · function

```
UEdGraphNode * FDecoratorSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 83–102

```
85 Объявляет — UEdGraphNode* ResultNode = NULL;
86 Если (FromPins.Num() > 0)
88   Записывает в ResultNode значение PerformAction(ParentGraph, FromPins[0], Location)
91   Цикл — for (int32 Index = 1; Index < FromPins.Num(); ++Index)
93     Вызывает ResultNode->AutowireNewNode(FromPins[Index])
96 Иначе
98   Записывает в ResultNode значение PerformAction(ParentGraph, NULL, Location, bSelectNewNode)
101 Возвращает ResultNode
```

<a id="sym-1005983"></a>

## FDecoratorSchemaAction_NewNode::AddReferencedObjects

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 104 · function

```
void FDecoratorSchemaAction_NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 104–110

```
106 Вызывает FEdGraphSchemaAction::AddReferencedObjects( Collector )
109 Вызывает Collector.AddReferencedObject( NodeTemplate )
```

<a id="sym-1005984"></a>

## UEdGraphSchema_BehaviorTreeDecorator::UEdGraphSchema_BehaviorTreeDecorator

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 114 · function

```
UEdGraphSchema_BehaviorTreeDecorator::UEdGraphSchema_BehaviorTreeDecorator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 114–117

```
114 Инициализирует — : Super(ObjectInitializer)
116 Записывает в PC_Boolean значение TEXT("bool")
```

<a id="sym-1005985"></a>

## UEdGraphSchema_BehaviorTreeDecorator::AddNewDecoratorAction

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 119 · function

```
TSharedPtr<FDecoratorSchemaAction_NewNode> UEdGraphSchema_BehaviorTreeDecorator::AddNewDecoratorAction(FGraphContextMenuBuilder & ContextMenuBuilder,const FText & Category,const FText & MenuDesc,const FText & Tooltip)
```

AST · строки 119–126

```
121 Объявляет — TSharedPtr<FDecoratorSchemaAction_NewNode> NewAction = TSharedPtr<FDecoratorSchemaAction_NewNode>(new FDecoratorSchemaAction_NewNode(Category, MenuDesc, Tooltip, 0));
123 Вызывает ContextMenuBuilder.AddAction( NewAction )
125 Возвращает NewAction
```

<a id="sym-1005986"></a>

## UEdGraphSchema_BehaviorTreeDecorator::CreateDefaultNodesForGraph

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 128 · function

```
void UEdGraphSchema_BehaviorTreeDecorator::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 128–135

```
130 Объявляет — FGraphNodeCreator<UBehaviorTreeDecoratorGraphNode_Logic> NodeCreator(Graph);
131 Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* MyNode = NodeCreator.CreateNode();
132 Записывает в MyNode->LogicMode значение EDecoratorLogicMode::Sink
133 Вызывает SetNodeMetaData(MyNode, FNodeMetadata::DefaultGraphNode)
134 Вызывает NodeCreator.Finalize()
```

<a id="sym-1005987"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetClassCache

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 137 · function

```
FGraphNodeClassHelper & UEdGraphSchema_BehaviorTreeDecorator::GetClassCache() const
```

Границы Ctags · строки 137–143

```
139 Объявляет — const FBehaviorTreeEditorModule& EditorModule = FModuleManager::GetModuleChecked<FBehaviorTreeEditorModule>(TEXT("BehaviorTreeEditor"));
140 Объявляет — FGraphNodeClassHelper* ClassHelper = EditorModule.GetClassCache().Get();
141 Вызывает check(ClassHelper)
142 Возвращает *ClassHelper
```

<a id="sym-1005988"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetGraphContextActions

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 145 · function

```
void UEdGraphSchema_BehaviorTreeDecorator::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 145–169

```
147 Объявляет — const UBehaviorTreeDecoratorGraphNode* ParentGraphNode = ContextMenuBuilder.FromPin ? Cast<UBehaviorTreeDecoratorGraphNode>(ContextMenuBuilder.FromPin->GetOuter()) : NULL;
150 Объявляет — FGraphNodeClassHelper& ClassCache = GetClassCache();
152 Объявляет — TArray<FGraphNodeClassData> NodeClasses;
153 Вызывает ClassCache.GatherClasses(UBTDecorator::StaticClass(), NodeClasses)
155 Перебор — for (const auto& NodeClass : NodeClasses)
157   Объявляет — const FText NodeTypeName = FText::FromString(NodeClass.ToString());
158   Объявляет — TSharedPtr<FDecoratorSchemaAction_NewNode> AddOpAction = AddNewDecoratorAction(ContextMenuBuilder, NodeClass.GetCategory(), NodeTypeName, FText::GetEmpty());
160   Объявляет — UBehaviorTreeDecoratorGraphNode_Decorator* OpNode = NewObject<UBehaviorTreeDecoratorGraphNode_Decorator>(ContextMenuBuilder.OwnerOfTemporaries);
161   Записывает в OpNode->ClassData значение NodeClass
162   Записывает в AddOpAction->NodeTemplate значение OpNode
165 Ветка препроцессора — #if WITH_EDITOR
166   Объявляет — UBehaviorTreeDecoratorGraphNode_Logic* LogicCDO = UBehaviorTreeDecoratorGraphNode_Logic::StaticClass()->GetDefaultObject<UBehaviorTreeDecoratorGraphNode_Logic>();
167   Вызывает LogicCDO->GetMenuEntries(ContextMenuBuilder)
```

<a id="sym-1005989"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetContextMenuActions

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 171 · function

```
void UEdGraphSchema_BehaviorTreeDecorator::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 171–188

```
173 Объявляет — const UBehaviorTreeDecoratorGraphNode_Logic* LogicNode = Cast<const UBehaviorTreeDecoratorGraphNode_Logic>(Context->Node);
174 Если (Context->Graph && !Context->Graph->bEditable)
176   Завершает вызов без значения
179 Если (Context->Node)
182   Объявляет — FToolMenuSection& Section = Menu->AddSection("DecoratorGraphSchemaNodeActions", LOCTEXT("ClassActionsMenuHeader", "Node Actions"));
183   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().AddExecutionPin)
184   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
185   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
```

<a id="sym-1005990"></a>

## UEdGraphSchema_BehaviorTreeDecorator::CanCreateConnection

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 190 · function

```
const FPinConnectionResponse UEdGraphSchema_BehaviorTreeDecorator::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 190–216

```
192 Если (PinA == NULL || PinB == NULL)
194   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("One of the Pins is NULL"))
198 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
200   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Both are on the same node"))
204 Если (PinA->LinkedTo.Num() > 0 || PinB->LinkedTo.Num() > 0)
206   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
210 Если (PinA->Direction == PinB->Direction)
212   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
215 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-1005991"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetPinTypeColor

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 218 · function

```
FLinearColor UEdGraphSchema_BehaviorTreeDecorator::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 218–221

```
220 Возвращает GetDefault<UGraphEditorSettings>()->BooleanPinTypeColor
```

<a id="sym-1005992"></a>

## UEdGraphSchema_BehaviorTreeDecorator::ShouldHidePinDefaultValue

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 223 · function

```
bool UEdGraphSchema_BehaviorTreeDecorator::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 223–226

```
225 Возвращает true
```

<a id="sym-1005993"></a>

## UEdGraphSchema_BehaviorTreeDecorator::IsCacheVisualizationOutOfDate

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 228 · function

```
bool UEdGraphSchema_BehaviorTreeDecorator::IsCacheVisualizationOutOfDate(const int32 InVisualizationCacheID) const
```

Результат определяет оператор != для левого операнда CurrentCacheRefreshID и правого операнда InVisualizationCacheID.

AST · строки 228–231

```
230 Возвращает CurrentCacheRefreshID != InVisualizationCacheID
```

<a id="sym-1005994"></a>

## UEdGraphSchema_BehaviorTreeDecorator::GetCurrentVisualizationCacheID

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 233 · function

```
int32 UEdGraphSchema_BehaviorTreeDecorator::GetCurrentVisualizationCacheID() const
```

AST · строки 233–236

```
235 Возвращает CurrentCacheRefreshID
```

<a id="sym-1005995"></a>

## UEdGraphSchema_BehaviorTreeDecorator::ForceVisualizationCacheClear

Source/Editor/BehaviorTreeEditor/Private/EdGraphSchema_BehaviorTreeDecorator.cpp, строка 238 · function

```
void UEdGraphSchema_BehaviorTreeDecorator::ForceVisualizationCacheClear() const
```

AST · строки 238–241

```
240 Операция — ++CurrentCacheRefreshID
```

<a id="sym-1005996"></a>

## FFindInBTResult::FFindInBTResult

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 47 · function

```
FFindInBTResult::FFindInBTResult(const FString & InValue)
```

AST · строки 47–50

```
48 Инициализирует — : Value(InValue), GraphNode(NULL)
49 Пустое тело функции.
```

<a id="sym-1005997"></a>

## FFindInBTResult::FFindInBTResult

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 52 · function

```
FFindInBTResult::FFindInBTResult(const FString & InValue,TSharedPtr<FFindInBTResult> & InParent,UEdGraphNode * InNode)
```

AST · строки 52–55

```
53 Инициализирует — : Value(InValue), GraphNode(InNode), Parent(InParent)
54 Пустое тело функции.
```

<a id="sym-1005998"></a>

## FFindInBTResult::SetNodeHighlight

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 57 · function

```
void FFindInBTResult::SetNodeHighlight(bool bHighlight)
```

AST · строки 57–67

```
59 Если (GraphNode.IsValid())
61   Объявляет — UBehaviorTreeGraphNode* BTNode = Cast<UBehaviorTreeGraphNode>(GraphNode.Get());
62   Если (BTNode)
64     Записывает в BTNode->bHighlightInSearchTree значение bHighlight
```

<a id="sym-1005999"></a>

## FFindInBTResult::CreateIcon

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 69 · function

```
TSharedRef<SWidget> FFindInBTResult::CreateIcon() const
```

AST · строки 69–93

```
71 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
72 Объявляет — const FSlateBrush* Brush = NULL;
74 Если (GraphNode.IsValid())
76   Если (Cast<UBehaviorTreeGraphNode_Service>(GraphNode.Get()))
78     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.PinIcon"))
80   Иначе
80     Если (Cast<UBehaviorTreeGraphNode_Decorator>(GraphNode.Get()))
82       Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.RefPinIcon"))
84     Иначе
86       Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.FIB_Event"))
90 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor)
```

<a id="sym-1006000"></a>

## FFindInBTResult::OnClick

Source/Editor/BehaviorTreeEditor/Private/FindInBT.cpp, строка 95 · function

```
FReply FFindInBTResult::OnClick(TWeakPtr<FBehaviorTreeEditor> BehaviorTreeEditor,TSharedPtr<FFindInBTResult> Root)
```

AST · строки 95–116

```
97 Объявляет — const TSharedPtr<FBehaviorTreeEditor> BTEditorAsShared = BehaviorTreeEditor.Pin();
98 Объявляет — FBehaviorTreeEditor* BTEditorPtr = BTEditorAsShared.Get();
100 Объявляет — const TSharedPtr<FFindInBTResult> ParentAsShared = Parent.Pin();
101 Объявляет — const FFindInBTResult* ParentPtr = ParentAsShared.Get();
103 Если (BTEditorPtr != nullptr && ParentPtr != nullptr)
105   Если (ParentAsShared == Root)
107     Вызывает BTEditorPtr->JumpToNode(GraphNode.Get())
109   Иначе
111     Вызывает BTEditorPtr->JumpToNode(ParentPtr->GraphNode.Get())
115 Возвращает FReply::Handled()
```

