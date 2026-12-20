# Записи 215001–216000

[По модулям](README.md) · [Предыдущий том](symbols-0215.md) · [Следующий том](symbols-0217.md)

<a id="sym-215001"></a>

## URigMapperDefinitionEditorGraphNode::SetDimensions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 63 · function

```
void URigMapperDefinitionEditorGraphNode::SetDimensions(const FVector2D & InDimensions)
```

Выполняет присваивание Dimensions из InDimensions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в Dimensions значение InDimensions
```

<a id="sym-215002"></a>

## URigMapperDefinitionEditorGraphNode::GetDimensions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 64 · function

```
const FVector2D & URigMapperDefinitionEditorGraphNode::GetDimensions() const
```

Границы Ctags · строки 64–64

```
64 Возвращает Dimensions
```

<a id="sym-215003"></a>

## URigMapperDefinitionEditorGraphNode::SetMargin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 66 · function

```
void URigMapperDefinitionEditorGraphNode::SetMargin(const FVector2D & InDMargin)
```

Выполняет присваивание Margin из InDMargin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в Margin значение InDMargin
```

<a id="sym-215004"></a>

## URigMapperDefinitionEditorGraphNode::GetMargin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 67 · function

```
const FVector2D & URigMapperDefinitionEditorGraphNode::GetMargin() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Margin
```

<a id="sym-215005"></a>

## URigMapperDefinitionEditorGraphNode::GetRect

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 69 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::GetRect(FVector2D & TopLeft,FVector2D & BottomRight) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214957)

<a id="sym-215006"></a>

## URigMapperDefinitionEditorGraphNode::RelinkFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 71 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::RelinkFeature(const FString & InNewInput,UEdGraphPin * InputPin)
```

[Разбор связанной реализации](symbols-0215.md#sym-214948)

<a id="sym-215007"></a>

## URigMapperDefinitionEditorGraphNode::AddNewInputLink

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 72 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::AddNewInputLink(const FString & InNewInput)
```

[Разбор связанной реализации](symbols-0215.md#sym-214949)

<a id="sym-215008"></a>

## URigMapperDefinitionEditorGraphNode::RemoveLinksToFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 73 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode::RemoveLinksToFeature(const FString & InFeatureName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214950)

<a id="sym-215009"></a>

## URigMapperDefinitionEditorGraphNode_Input::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 106 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode_Input::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.466f, 0.969f, 0.878f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FLinearColor(0.466f, 0.969f, 0.878f)
```

<a id="sym-215010"></a>

## URigMapperDefinitionEditorGraphNode_Input::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 108 · prototype

```
void URigMapperDefinitionEditorGraphNode_Input::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214958)

<a id="sym-215011"></a>

## FRigMapperWsInput::FRigMapperWsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 117 · function

```
FRigMapperWsInput::FRigMapperWsInput()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-215012"></a>

## FRigMapperWsInput::FRigMapperWsInput

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 119 · function

```
FRigMapperWsInput::FRigMapperWsInput(const FString & InName,const double InWeight)
```

AST · строки 119–119

```
119 Инициализирует — : Name(InName), Weight(InWeight)
119 Пустое тело функции.
```

<a id="sym-215013"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 141 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode_WeightedSum::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.65f, 0.466f, 0.969f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает FLinearColor(0.65f, 0.466f, 0.969f)
```

<a id="sym-215014"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::LoadFromFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 143 · prototype

```
void URigMapperDefinitionEditorGraphNode_WeightedSum::LoadFromFeature(const FRigMapperFeature * InFeature)
```

[Разбор связанной реализации](symbols-0215.md#sym-214959)

<a id="sym-215015"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 145 · prototype

```
void URigMapperDefinitionEditorGraphNode_WeightedSum::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214960)

<a id="sym-215016"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 147 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode_WeightedSum::UpdateNodeFields()
```

[Разбор связанной реализации](symbols-0215.md#sym-214961)

<a id="sym-215017"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::GetMinInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 149 · function

```
int32 URigMapperDefinitionEditorGraphNode_WeightedSum::GetMinInputPinCount() const
```

AST · строки 149–149

```
149 Возвращает 1
```

<a id="sym-215018"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::GetInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 151 · function

```
int32 URigMapperDefinitionEditorGraphNode_WeightedSum::GetInputPinCount() const
```

Возвращает результат WeightedInputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает WeightedInputs.Num()
```

<a id="sym-215019"></a>

## URigMapperDefinitionEditorGraphNode_WeightedSum::GetNodeNameFromInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 153 · prototype

```
FString URigMapperDefinitionEditorGraphNode_WeightedSum::GetNodeNameFromInputPin(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214962)

<a id="sym-215020"></a>

## URigMapperDefinitionEditorGraphNode_SDK::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 165 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode_SDK::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.969f, 0.717f, 0.466f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает FLinearColor(0.969f, 0.717f, 0.466f)
```

<a id="sym-215021"></a>

## URigMapperDefinitionEditorGraphNode_SDK::LoadFromFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 167 · prototype

```
void URigMapperDefinitionEditorGraphNode_SDK::LoadFromFeature(const FRigMapperFeature * InFeature)
```

[Разбор связанной реализации](symbols-0215.md#sym-214963)

<a id="sym-215022"></a>

## URigMapperDefinitionEditorGraphNode_SDK::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 169 · prototype

```
void URigMapperDefinitionEditorGraphNode_SDK::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214964)

<a id="sym-215023"></a>

## URigMapperDefinitionEditorGraphNode_SDK::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 171 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode_SDK::UpdateNodeFields()
```

[Разбор связанной реализации](symbols-0215.md#sym-214965)

<a id="sym-215024"></a>

## URigMapperDefinitionEditorGraphNode_Multiply::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 181 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode_Multiply::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.969f, 0.966f, 0.466f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает FLinearColor(0.969f, 0.966f, 0.466f)
```

<a id="sym-215025"></a>

## URigMapperDefinitionEditorGraphNode_Multiply::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 183 · prototype

```
void URigMapperDefinitionEditorGraphNode_Multiply::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214966)

<a id="sym-215026"></a>

## URigMapperDefinitionEditorGraphNode_Multiply::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 185 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode_Multiply::UpdateNodeFields()
```

[Разбор связанной реализации](symbols-0215.md#sym-214967)

<a id="sym-215027"></a>

## URigMapperDefinitionEditorGraphNode_Multiply::GetMinInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 187 · function

```
int32 URigMapperDefinitionEditorGraphNode_Multiply::GetMinInputPinCount() const
```

AST · строки 187–187

```
187 Возвращает 2
```

<a id="sym-215028"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::LoadFromFeature

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 202 · prototype

```
void URigMapperDefinitionEditorGraphNode_MathOp::LoadFromFeature(const FRigMapperFeature * InFeature)
```

[Разбор связанной реализации](symbols-0215.md#sym-214968)

<a id="sym-215029"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 204 · prototype

```
void URigMapperDefinitionEditorGraphNode_MathOp::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214969)

<a id="sym-215030"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::UpdateNodeFields

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 206 · prototype

```
UE_API void URigMapperDefinitionEditorGraphNode_MathOp::UpdateNodeFields()
```

[Разбор связанной реализации](symbols-0215.md#sym-214970)

<a id="sym-215031"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 208 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode_MathOp::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.969f, 0.466f, 0.65f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает FLinearColor(0.969f, 0.466f, 0.65f)
```

<a id="sym-215032"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::GetMinInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 210 · prototype

```
UE_API int32 URigMapperDefinitionEditorGraphNode_MathOp::GetMinInputPinCount() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214971)

<a id="sym-215033"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::GetInputPinCount

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 212 · function

```
int32 URigMapperDefinitionEditorGraphNode_MathOp::GetInputPinCount() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает Inputs.Num()
```

<a id="sym-215034"></a>

## URigMapperDefinitionEditorGraphNode_MathOp::GetNodeNameFromInputPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 214 · prototype

```
FString URigMapperDefinitionEditorGraphNode_MathOp::GetNodeNameFromInputPin(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214972)

<a id="sym-215035"></a>

## URigMapperDefinitionEditorGraphNode_Output::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 223 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode_Output::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.466f, 0.969f, 0.525f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает FLinearColor(0.466f, 0.969f, 0.525f)
```

<a id="sym-215036"></a>

## URigMapperDefinitionEditorGraphNode_Output::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 225 · prototype

```
void URigMapperDefinitionEditorGraphNode_Output::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214973)

<a id="sym-215037"></a>

## URigMapperDefinitionEditorGraphNode_NullOutput::GetNodeTitleColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 234 · function

```
FLinearColor URigMapperDefinitionEditorGraphNode_NullOutput::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.65f, 0.969f, 0.466f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает FLinearColor(0.65f, 0.969f, 0.466f)
```

<a id="sym-215038"></a>

## URigMapperDefinitionEditorGraphNode_NullOutput::ApplyToDefinition

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 236 · prototype

```
void URigMapperDefinitionEditorGraphNode_NullOutput::ApplyToDefinition(URigMapperDefinition * OutDefinition) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214974)

<a id="sym-215039"></a>

## URigMapperCommentNode::OnRenameNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphNode.h, строка 245 · prototype

```
void URigMapperCommentNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214975)

Комментарий исходника

```
This is needed because CachedCommentTitle is never updated after OnRenameNode like in Blueprint graphs where the Blueprint modification chain triggers automatically.
```

<a id="sym-215040"></a>

## FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 22 · function

```
FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode()
```

AST · строки 22–26

```
22 Инициализирует — : FEdGraphSchemaAction(), NodeType(ERigMapperFeatureType::NullOutput)
25 Пустое тело функции.
```

<a id="sym-215041"></a>

## FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 28 · function

```
FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode(ERigMapperFeatureType InNodeType,const FText & InCategory,const FText & InDescription,const FText & InTooltip,const int32 InGrouping)
```

AST · строки 28–32

```
28 Инициализирует — : FEdGraphSchemaAction(InCategory, InDescription, InTooltip, InGrouping), NodeType(InNodeType)
31 Пустое тело функции.
```

<a id="sym-215042"></a>

## FSchemaAction_SpawnRigMapperNode::PerformAction

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 34 · function

```
UEdGraphNode * FSchemaAction_SpawnRigMapperNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 34–47

```
36 Объявляет — URigMapperDefinitionEditorGraphNode* NewNode = nullptr;
37 Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(ParentGraph))
39   Объявляет — TSharedPtr<FScopedTransaction> Transaction = MakeShared<FScopedTransaction>(LOCTEXT("RigMapperDefinitionEditor_SpawnNewNode", "Spawn RigMapper definition node"));
40   Вызывает Graph->Modify()
42   Записывает в NewNode значение Graph->CreateGraphNode(NodeType, FromPin, Location, bSelectNewNode)
44   Вызывает Transaction.Reset()
46 Возвращает NewNode
```

<a id="sym-215043"></a>

## FSchemaAction_AddRigMapperComment::PerformAction

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 50 · function

```
UEdGraphNode * FSchemaAction_AddRigMapperComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 50–70

```
52 Объявляет — TArray<UEdGraphNode*> SelectedNodes;
55 Если (TSharedPtr<SGraphEditor> GraphEditor = SGraphEditor::FindGraphEditorForGraph(ParentGraph))
57   Объявляет — const FGraphPanelSelectionSet& Selection = GraphEditor->GetSelectedNodes();
58   Вызывает SelectedNodes.Reserve(Selection.Num())
59   Перебор — for (UObject* Obj : Selection)
61     Если (UEdGraphNode* Node = Cast<UEdGraphNode>(Obj))
63       Вызывает SelectedNodes.Add(Node)
68 Возвращает URigMapperDefinitionEditorGraphSchema::CreateCommentNode( ParentGraph, Location, SelectedNodes, bSelectNewNode)
```

<a id="sym-215044"></a>

## URigMapperDefinitionEditorGraphSchema::GetContextMenuActions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 73 · function

```
void URigMapperDefinitionEditorGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 73–101

```
75 Если (!Context->Pin && Context->Node && Context->Node->IsA<URigMapperDefinitionEditorGraphNode>())
78   Объявляет — FToolMenuSection& Section = Menu->AddSection("RigMapperDefinitionEditorNodeActions", LOCTEXT("RigMapperDefinitionEditor_NodeActionsMenuHeader", "Node Actions"));
79   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
80   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
82   Вызывает Section.AddMenuEntry( "FocusConnectedNodes", LOCTEXT("RigMapperDefinitionEditor_FocusConnectedNodes", "Focus Connected Nodes"), LOCTEXT("RigMapperDefinitionEditor_FocusConnectedNodesTooltip", "Show only this node and all connected nodes (F)"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakNode = TWeakObjectPtr<const UEdGraphNode>(Context->Node)]() { if (const URigMapperDefinitionEditorGraphNode* NodePtr = Cast<URigMapperDefinitionEditorGraphNode>(WeakNode.Get())) { if (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(NodePtr->GetGraph())) { Graph->OnFocusNodeRequested.ExecuteIfBound(const_cast<URigMapperDefinitionEditorGraphNode*>(NodePtr)); } } })) )
100 Вызывает Super::GetContextMenuActions(Menu, Context)
```

<a id="sym-215045"></a>

## URigMapperDefinitionEditorGraphSchema::GetContextMenuActions::__anondb5537b20102

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 88 · function

```
URigMapperDefinitionEditorGraphSchema::GetContextMenuActions::__anondb5537b20102()
```

Лямбда AST · строки 88–97

```
87 Захват лямбды — [WeakNode = TWeakObjectPtr<const UEdGraphNode>(Context->Node)]
89 Если (const URigMapperDefinitionEditorGraphNode* NodePtr = Cast<URigMapperDefinitionEditorGraphNode>(WeakNode.Get()))
91   Если (URigMapperDefinitionEditorGraph* Graph = Cast<URigMapperDefinitionEditorGraph>(NodePtr->GetGraph()))
94     Вызывает Graph->OnFocusNodeRequested.ExecuteIfBound(const_cast<URigMapperDefinitionEditorGraphNode*>(NodePtr))
```

<a id="sym-215046"></a>

## URigMapperDefinitionEditorGraphSchema::GetPinTypeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 103 · function

```
FLinearColor URigMapperDefinitionEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 103–106

```
105 Возвращает FLinearColor::White
```

<a id="sym-215047"></a>

## URigMapperDefinitionEditorGraphSchema::BreakPinLinks

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 108 · function

```
void URigMapperDefinitionEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

Передаёт управление Super::BreakPinLinks с аргументами TargetPin, bSendsNodeNotification. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotification)
```

<a id="sym-215048"></a>

## URigMapperDefinitionEditorGraphSchema::BreakSinglePinLink

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 113 · function

```
void URigMapperDefinitionEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

Передаёт управление Super::BreakSinglePinLink с аргументами SourcePin, TargetPin. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
```

<a id="sym-215049"></a>

## URigMapperDefinitionEditorGraphSchema::MovePinLinks

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 118 · function

```
FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove,bool bNotifyLinkedNodes) const
```

AST · строки 118–121

```
120 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-215050"></a>

## URigMapperDefinitionEditorGraphSchema::CopyPinLinks

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 123 · function

```
FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy) const
```

AST · строки 123–127

```
126 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT(""))
```

<a id="sym-215051"></a>

## URigMapperDefinitionEditorGraphSchema::CreateConnectionDrawingPolicy

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 129 · function

```
FConnectionDrawingPolicy * URigMapperDefinitionEditorGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 129–132

```
131 Возвращает new ConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
```

<a id="sym-215052"></a>

## URigMapperDefinitionEditorGraphSchema::CanCreateNewNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 134 · function

```
FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CanCreateNewNodes(UEdGraphPin * InSourcePin) const
```

AST · строки 134–137

```
136 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-215053"></a>

## URigMapperDefinitionEditorGraphSchema::SupportsDropPinOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 139 · function

```
bool URigMapperDefinitionEditorGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

AST · строки 139–159

```
141 Если (InSourcePinDirection == EGPD_Input)
143   Записывает в OutErrorMessage значение LOCTEXT("RigMapperDefinitionEditor_CannotCreateOutputConnection_DropPinOnNode", "It is not possible to create additional output connections on nodes.")
144   Возвращает false
147 Если (const URigMapperDefinitionEditorGraphNode* GraphNode = Cast<URigMapperDefinitionEditorGraphNode>(InTargetNode))
149   Если (GraphNode->GetNodeType() == ERigMapperFeatureType::Multiply || GraphNode->GetNodeType() == ERigMapperFeatureType::WeightedSum || GraphNode->GetNodeType() == ERigMapperFeatureType::MathOp)
153     Записывает в OutErrorMessage значение LOCTEXT("RigMapperDefinitionEditor_CreateNewConnection_DropPinOnNode", "Create new input pin and connect.")
154     Возвращает true
156   Записывает в OutErrorMessage значение LOCTEXT("RigMapperDefinitionEditor_CannotCreateConnection_DropPinOnNode", "It is not possible to create new input connections on this node.")
158 Возвращает false
```

<a id="sym-215054"></a>

## URigMapperDefinitionEditorGraphSchema::SetPinBeingDroppedOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 161 · function

```
void URigMapperDefinitionEditorGraphSchema::SetPinBeingDroppedOnNode(UEdGraphPin * InSourcePin) const
```

AST · строки 161–172

```
163 Записывает в PinBeingDroppedNodeName значение TEXT("")
164 Если (!InSourcePin)
166   Завершает вызов без значения
168 Если (URigMapperDefinitionEditorGraphNode* SourceNode = Cast<URigMapperDefinitionEditorGraphNode>(InSourcePin->GetOwningNode()))
170   Записывает в PinBeingDroppedNodeName значение SourceNode->NodeName
```

<a id="sym-215055"></a>

## URigMapperDefinitionEditorGraphSchema::DropPinOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 174 · function

```
UEdGraphPin * URigMapperDefinitionEditorGraphSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

AST · строки 174–192

```
176 Если (PinBeingDroppedNodeName.IsEmpty())
178   Возвращает nullptr
181 Объявляет — UEdGraphPin* NewPin = nullptr;
182 Если (InSourcePinDirection == EGPD_Output)
184   Если (URigMapperDefinitionEditorGraphNode* GraphNode = Cast<URigMapperDefinitionEditorGraphNode>(InTargetNode))
186     Записывает в NewPin значение GraphNode->CreateInputPin()
187     Вызывает GraphNode->AddNewInputLink(PinBeingDroppedNodeName)
190 Записывает в PinBeingDroppedNodeName значение TEXT("")
191 Возвращает NewPin
```

<a id="sym-215056"></a>

## URigMapperDefinitionEditorGraphSchema::GetGraphContextActions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 194 · function

```
void URigMapperDefinitionEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 194–246

```
196 Объявляет — static const FText Category = LOCTEXT("RigMapperDefinitionEditor_AddNewGraphMenu", "Add new node");
198 Объявляет — const UEdGraphPin* FromPin = ContextMenuBuilder.FromPin;
200 Если (!FromPin || FromPin->Direction == EGPD_Input)
202   Вызывает ContextMenuBuilder.AddAction(MakeShared<FSchemaAction_SpawnRigMapperNode>(ERigMapperFeatureType::Input, Category, LOCTEXT("RigMapperDefinitionEditor_AddInputNode", "Add Input Node"), LOCTEXT("RigMapperDefinitionEditor_AddInputTooltip", "Spawn Input node (at the end of the input connector, if available)"), /*Grouping=*/0))
208 Если (!FromPin || FromPin->Direction == EGPD_Output)
210   Вызывает ContextMenuBuilder.AddAction(MakeShared<FSchemaAction_SpawnRigMapperNode>(ERigMapperFeatureType::Output, Category, LOCTEXT("RigMapperDefinitionEditor_AddOutputNode", "Add Output Node"), LOCTEXT("RigMapperDefinitionEditor_AddOutputNodeTooltip", "Spawn Output node (at the end of the output connector, if available)"), /*Grouping=*/0))
216 Вызывает ContextMenuBuilder.AddAction(MakeShared<FSchemaAction_SpawnRigMapperNode>(ERigMapperFeatureType::Multiply, Category, LOCTEXT("RigMapperDefinitionEditor_AddMultiplyNode", "Add Multiply Node"), LOCTEXT("RigMapperDefinitionEditor_AddMultiplyNodeTooltip", "Spawn Multiply node (at the end of the connector, if available)"), /*Grouping=*/0))
221 Вызывает ContextMenuBuilder.AddAction(MakeShared<FSchemaAction_SpawnRigMapperNode>(ERigMapperFeatureType::SDK, Category, LOCTEXT("RigMapperDefinitionEditor_AddSDKNode", "Add SDK Node"), LOCTEXT("RigMapperDefinitionEditor_AddSDKNodeTooltip", "Spawn SDK node (at the end of the connector, if available)"), /*Grouping=*/0))
226 Вызывает ContextMenuBuilder.AddAction(MakeShared<FSchemaAction_SpawnRigMapperNode>(ERigMapperFeatureType::WeightedSum, Category, LOCTEXT("RigMapperDefinitionEditor_AddWeightedSumNode", "Add WeightedSum Node"), LOCTEXT("RigMapperDefinitionEditor_AddWeightedSumNodeTooltip", "Spawn WeightedSum node (at the end of the connector, if available)"), /*Grouping=*/0))
231 Вызывает ContextMenuBuilder.AddAction(MakeShared<FSchemaAction_SpawnRigMapperNode>(ERigMapperFeatureType::MathOp, Category, LOCTEXT("RigMapperDefinitionEditor_AddMathOpNode", "Add MathOp Node"), LOCTEXT("RigMapperDefinitionEditor_AddMathOpNodeTooltip", "Spawn Math Operation node"), /*Grouping=*/0))
236 Если (!FromPin)
238   Вызывает ContextMenuBuilder.AddAction(MakeShared<FSchemaAction_SpawnRigMapperNode>(ERigMapperFeatureType::NullOutput, Category, LOCTEXT("RigMapperDefinitionEditor_AddNullOutputNode", "Add Null Output Node"), LOCTEXT("RigMapperDefinitionEditor_AddNullOutputNodeTooltip", "Spawn null output node"), /*Grouping=*/0))
244   Вызывает ContextMenuBuilder.AddAction(GetCreateCommentAction())
```

<a id="sym-215057"></a>

## URigMapperDefinitionEditorGraphSchema::CanCreateConnection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 248 · function

```
const FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CanCreateConnection(const UEdGraphPin * InA,const UEdGraphPin * InB) const
```

AST · строки 248–292

```
251 Если (InA->GetOwningNode() == InB->GetOwningNode())
253   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("RigMapperDefinitionEditor_ConnectionSameNode", "Both are on the same node"))
257 Объявляет — const UEdGraphPin* InputPin = NULL;
258 Объявляет — const UEdGraphPin* OutputPin = NULL;
260 Если (!CategorizePinsByDirection(InA, InB, /*out*/ InputPin, /*out*/ OutputPin))
262   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("RigMapperDefinitionEditor_ConnectionIncompatible", "Directions are not compatible"))
266 Объявляет — FText ResponseMessage;
273 Если (InputPin->LinkedTo.Num() > 0)
275   Объявляет — ECanCreateConnectionResponse ReplyBreakOutputs;
276   Если (InputPin == InA)
278     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
280   Иначе
282     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
284   Если (ResponseMessage.IsEmpty())
286     Записывает в ResponseMessage значение LOCTEXT("RigMapperDefinitionEditor_ConnectionReplace", "Replace existing connections")
288   Возвращает FPinConnectionResponse(ReplyBreakOutputs, ResponseMessage)
291 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-215058"></a>

## URigMapperDefinitionEditorGraphSchema::TryCreateConnection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 294 · function

```
bool URigMapperDefinitionEditorGraphSchema::TryCreateConnection(UEdGraphPin * InA,UEdGraphPin * InB) const
```

AST · строки 294–355

```
296 Если (InA == InB)
298   Возвращает false
300 Если (InA->GetOwningNode() == InB->GetOwningNode())
302   Возвращает false
305 Объявляет — bool bModified = false;
306 Объявляет — FPinConnectionResponse ConnResponse = CanCreateConnection(InA, InB);
307 Если (ConnResponse.Response == CONNECT_RESPONSE_DISALLOW)
309   Возвращает false
314 Объявляет — UEdGraphPin* InputPin = nullptr;
315 Объявляет — const UEdGraphPin* OutputPin = nullptr;
316 Объявляет — FString NewInputName = TEXT("");
317 Если (ConnResponse.Response == CONNECT_RESPONSE_BREAK_OTHERS_A)
320   Записывает в InputPin значение InA
321   Записывает в OutputPin значение InB
323 Иначе
323   Если (ConnResponse.Response == CONNECT_RESPONSE_BREAK_OTHERS_B)
326     Записывает в InputPin значение InB
327     Записывает в OutputPin значение InA
329   Иначе
329     Если (InA->Direction == EGPD_Input)
331       Записывает в InputPin значение InA
332       Записывает в OutputPin значение InB
334     Иначе
336       Записывает в InputPin значение InB
337       Записывает в OutputPin значение InA
339 Если (OutputPin)
341   Если (URigMapperDefinitionEditorGraphNode* NewNode = Cast<URigMapperDefinitionEditorGraphNode>(OutputPin->GetOwningNode()))
343     Записывает в NewInputName значение NewNode->NodeName
346 Записывает в bModified значение Super::TryCreateConnection(InA, InB)
348 Если (bModified)
350   Объявляет — URigMapperDefinitionEditorGraphNode* InputNode = Cast<URigMapperDefinitionEditorGraphNode>(InputPin->GetOwningNode());
351   Вызывает InputNode->RelinkFeature(NewInputName, InputPin)
354 Возвращает bModified
```

<a id="sym-215059"></a>

## URigMapperDefinitionEditorGraphSchema::IsConnectionRelinkingAllowed

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 357 · function

```
bool URigMapperDefinitionEditorGraphSchema::IsConnectionRelinkingAllowed(UEdGraphPin * InPin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 357–360

```
359 Возвращает true
```

<a id="sym-215060"></a>

## URigMapperDefinitionEditorGraphSchema::CanRelinkConnectionToPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 362 · function

```
const FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CanRelinkConnectionToPin(const UEdGraphPin * OldSourcePin,const UEdGraphPin * TargetPinCandidate) const
```

AST · строки 362–365

```
364 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-215061"></a>

## URigMapperDefinitionEditorGraphSchema::CreatePromotedConnection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 367 · function

```
bool URigMapperDefinitionEditorGraphSchema::CreatePromotedConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

Возвращает результат Super::CreatePromotedConnection с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает Super::CreatePromotedConnection(A, B)
```

<a id="sym-215062"></a>

## URigMapperDefinitionEditorGraphSchema::TryRelinkConnectionTarget

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 372 · function

```
bool URigMapperDefinitionEditorGraphSchema::TryRelinkConnectionTarget(UEdGraphPin * SourcePin,UEdGraphPin * OldTargetPin,UEdGraphPin * NewTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes) const
```

Возвращает результат Super::TryRelinkConnectionTarget с аргументами SourcePin, OldTargetPin, NewTargetPin, InSelectedGraphNodes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает Super::TryRelinkConnectionTarget(SourcePin, OldTargetPin, NewTargetPin, InSelectedGraphNodes)
```

<a id="sym-215063"></a>

## URigMapperDefinitionEditorGraphSchema::SafeDeleteNodeFromGraph

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 377 · function

```
bool URigMapperDefinitionEditorGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

AST · строки 377–416

```
379 Если (!Graph)
381   Возвращает false
384 Если (!Node)
386   Возвращает false
389 Если (URigMapperDefinitionEditorGraphNode* RigMapperNode = Cast<URigMapperDefinitionEditorGraphNode>(Node))
391   Если (const UEdGraphPin* OutputPin = RigMapperNode->GetOutputPin())
393     Перебор — for (const UEdGraphPin* LinkedPin : OutputPin->LinkedTo)
395       Если (URigMapperDefinitionEditorGraphNode* LinkedNode = Cast<URigMapperDefinitionEditorGraphNode>(LinkedPin->GetOwningNode()))
397         Вызывает LinkedNode->RemoveLinksToFeature(RigMapperNode->NodeName)
402   Если (URigMapperDefinitionEditorGraph* RigMapperGraph = Cast<URigMapperDefinitionEditorGraph>(Graph))
404     Вызывает RigMapperGraph->RemoveNodeFromMap(RigMapperNode->NodeName, RigMapperNode->GetNodeType())
408   Возвращает true
410 Если (URigMapperCommentNode* CommentNode = Cast<URigMapperCommentNode>(Node))
413   Возвращает true
415 Возвращает false
```

<a id="sym-215064"></a>

## URigMapperDefinitionEditorGraphSchema::GetCreateCommentAction

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 418 · function

```
TSharedPtr<FEdGraphSchemaAction> URigMapperDefinitionEditorGraphSchema::GetCreateCommentAction() const
```

AST · строки 418–424

```
420 Возвращает MakeShared<FSchemaAction_AddRigMapperComment>( FText(), LOCTEXT("RigMapperDefinitionEditor_AddComment", "Add Comment"), LOCTEXT("RigMapperDefinitionEditor_AddCommentTooltip", "Add a comment box"))
```

<a id="sym-215065"></a>

## URigMapperDefinitionEditorGraphSchema::CreateCommentNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.cpp, строка 426 · function

```
URigMapperCommentNode * URigMapperDefinitionEditorGraphSchema::CreateCommentNode(UEdGraph * InParentGraph,const FVector2f & InLocation,const TArray<UEdGraphNode * > & InSelectedNodes,bool bInSelectNewNode)
```

AST · строки 426–506

```
428 Если (!InParentGraph)
430   Возвращает nullptr
433 Объявляет — FScopedTransaction Transaction(LOCTEXT("RigMapperDefinitionEditor_SpawnNewCommentNode", "Spawn comment node"));
434 Вызывает InParentGraph->Modify()
436 Объявляет — URigMapperCommentNode* CommentNode = NewObject<URigMapperCommentNode>(InParentGraph, NAME_None, RF_Transactional);
437 Вызывает InParentGraph->AddNode(CommentNode, /*bUserAction=*/true, bInSelectNewNode)
438 Вызывает CommentNode->CreateNewGuid()
439 Вызывает CommentNode->PostPlacedNewNode()
442 Объявляет — TArray<UEdGraphNode*> NodesToEnclose;
443 Вызывает NodesToEnclose.Reserve(InSelectedNodes.Num())
444 Перебор — for (UEdGraphNode* Node : InSelectedNodes)
446   Если (Node && !Node->IsA<URigMapperCommentNode>())
448     Вызывает NodesToEnclose.Add(Node)
452 Если (NodesToEnclose.IsEmpty())
454   Записывает в CommentNode->NodePosX значение static_cast<int32>(InLocation.X)
455   Записывает в CommentNode->NodePosY значение static_cast<int32>(InLocation.Y)
457 Иначе
460   Объявляет — SGraphPanel* GraphPanel = nullptr;
461   Если (TSharedPtr<SGraphEditor> GraphEditor = SGraphEditor::FindGraphEditorForGraph(InParentGraph))
463     Записывает в GraphPanel значение GraphEditor->GetGraphPanel()
466   Объявляет — FSlateRect Bounds(FLT_MAX, FLT_MAX, -FLT_MAX, -FLT_MAX);
467   Перебор — for (UEdGraphNode* Node : NodesToEnclose)
469     Объявляет — const float NodeX = static_cast<float>(Node->NodePosX);
470     Объявляет — const float NodeY = static_cast<float>(Node->NodePosY);
473     Объявляет — FVector2D NodeSize( FMath::Max(Node->NodeWidth, 100), FMath::Max(Node->NodeHeight, 50));
477     Если (GraphPanel)
479       Если (TSharedPtr<SGraphNode> NodeWidget = GraphPanel->GetNodeWidgetFromGuid(Node->NodeGuid))
481         Объявляет — const FVector2D DesiredSize = NodeWidget->GetDesiredSize();
482         Если (DesiredSize.X > 0.0f && DesiredSize.Y > 0.0f)
484           Записывает в NodeSize значение DesiredSize
489     Записывает в Bounds.Left значение FMath::Min(Bounds.Left, NodeX)
490     Записывает в Bounds.Top значение FMath::Min(Bounds.Top, NodeY)
491     Записывает в Bounds.Right значение FMath::Max(Bounds.Right, NodeX + static_cast<float>(NodeSize.X))
492     Записывает в Bounds.Bottom значение FMath::Max(Bounds.Bottom, NodeY + static_cast<float>(NodeSize.Y))
495   Объявляет — constexpr float HorizontalPadding = 30.0f;
496   Объявляет — constexpr float VerticalPadding = 30.0f;
497   Объявляет — constexpr float TitleBarHeight = 35.0f;
499   Записывает в CommentNode->NodePosX значение static_cast<int32>(Bounds.Left - HorizontalPadding)
500   Записывает в CommentNode->NodePosY значение static_cast<int32>(Bounds.Top - VerticalPadding - TitleBarHeight)
501   Записывает в CommentNode->NodeWidth значение static_cast<int32>((Bounds.Right - Bounds.Left) + HorizontalPadding * 2.0f)
502   Записывает в CommentNode->NodeHeight значение static_cast<int32>((Bounds.Bottom - Bounds.Top) + VerticalPadding * 2.0f + TitleBarHeight)
505 Возвращает CommentNode
```

<a id="sym-215066"></a>

## FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 22 · prototype

```
FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215040)

<a id="sym-215067"></a>

## FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 24 · prototype

```
FSchemaAction_SpawnRigMapperNode::FSchemaAction_SpawnRigMapperNode(ERigMapperFeatureType InNodeType,const FText & InCategory,const FText & InDescription,const FText & InTooltip,const int InGrouping)
```

Реализация для этой записи пока не установлена.

<a id="sym-215068"></a>

## FSchemaAction_SpawnRigMapperNode::PerformAction

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 27 · prototype

```
UEdGraphNode * FSchemaAction_SpawnRigMapperNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0216.md#sym-215042)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction Interface
```

<a id="sym-215069"></a>

## FSchemaAction_AddRigMapperComment::FSchemaAction_AddRigMapperComment

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 40 · function

```
FSchemaAction_AddRigMapperComment::FSchemaAction_AddRigMapperComment()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-215070"></a>

## FSchemaAction_AddRigMapperComment::FSchemaAction_AddRigMapperComment

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 41 · function

```
FSchemaAction_AddRigMapperComment::FSchemaAction_AddRigMapperComment(const FText & InCategory,const FText & InDescription,const FText & InTooltip)
```

AST · строки 41–42

```
42 Инициализирует — : FEdGraphSchemaAction(InCategory, InDescription, InTooltip, 0)
42 Пустое тело функции.
```

<a id="sym-215071"></a>

## FSchemaAction_AddRigMapperComment::PerformAction

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 44 · prototype

```
UEdGraphNode * FSchemaAction_AddRigMapperComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0216.md#sym-215043)

<a id="sym-215072"></a>

## URigMapperDefinitionEditorGraphSchema::ConnectionDrawingPolicy::ConnectionDrawingPolicy

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 59 · function

```
URigMapperDefinitionEditorGraphSchema::ConnectionDrawingPolicy::ConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 59–65

```
60 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
63 Записывает в ArrowImage значение nullptr
64 Записывает в ArrowRadius значение FVector2D(0.0f, 0.0f)
```

<a id="sym-215073"></a>

## URigMapperDefinitionEditorGraphSchema::ConnectionDrawingPolicy::ComputeSplineTangent

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 67 · function

```
FVector2f URigMapperDefinitionEditorGraphSchema::ConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 67–71

```
69 Объявляет — const int32 Tension = FMath::Abs<int32>(Start.X - End.X);
70 Возвращает Tension * FVector2f(1.0f, 0)
```

<a id="sym-215074"></a>

## URigMapperDefinitionEditorGraphSchema::GetContextMenuActions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 75 · prototype

```
UE_API void URigMapperDefinitionEditorGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215044)

Комментарий исходника

```
UEdGraphSchema interface
```

<a id="sym-215075"></a>

## URigMapperDefinitionEditorGraphSchema::GetParentContextMenuName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 76 · function

```
FName URigMapperDefinitionEditorGraphSchema::GetParentContextMenuName() const
```

AST · строки 76–76

```
76 Возвращает NAME_None
```

<a id="sym-215076"></a>

## URigMapperDefinitionEditorGraphSchema::GetPinTypeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 77 · prototype

```
UE_API FLinearColor URigMapperDefinitionEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215046)

<a id="sym-215077"></a>

## URigMapperDefinitionEditorGraphSchema::BreakPinLinks

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 78 · prototype

```
UE_API void URigMapperDefinitionEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215047)

<a id="sym-215078"></a>

## URigMapperDefinitionEditorGraphSchema::BreakSinglePinLink

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 79 · prototype

```
UE_API void URigMapperDefinitionEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215048)

<a id="sym-215079"></a>

## URigMapperDefinitionEditorGraphSchema::MovePinLinks

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 80 · prototype

```
UE_API FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove=false,bool bNotifyLinkedNodes=false) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215049)

<a id="sym-215080"></a>

## URigMapperDefinitionEditorGraphSchema::CopyPinLinks

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 81 · prototype

```
UE_API FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CopyPinLinks(UEdGraphPin & CopyFromPin,UEdGraphPin & CopyToPin,bool bIsIntermediateCopy=false) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215050)

<a id="sym-215081"></a>

## URigMapperDefinitionEditorGraphSchema::CreateConnectionDrawingPolicy

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 82 · prototype

```
UE_API class FConnectionDrawingPolicy * URigMapperDefinitionEditorGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215051)

<a id="sym-215082"></a>

## URigMapperDefinitionEditorGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 83 · function

```
bool URigMapperDefinitionEditorGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-215083"></a>

## URigMapperDefinitionEditorGraphSchema::CanCreateNewNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 84 · prototype

```
UE_API FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CanCreateNewNodes(UEdGraphPin * InSourcePin) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215052)

<a id="sym-215084"></a>

## URigMapperDefinitionEditorGraphSchema::SupportsDropPinOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 85 · prototype

```
UE_API bool URigMapperDefinitionEditorGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215053)

<a id="sym-215085"></a>

## URigMapperDefinitionEditorGraphSchema::GetGraphContextActions

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 86 · prototype

```
UE_API void URigMapperDefinitionEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215056)

<a id="sym-215086"></a>

## URigMapperDefinitionEditorGraphSchema::CanCreateConnection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 87 · prototype

```
UE_API const FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CanCreateConnection(const UEdGraphPin * InA,const UEdGraphPin * InB) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215057)

<a id="sym-215087"></a>

## URigMapperDefinitionEditorGraphSchema::TryCreateConnection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 88 · prototype

```
UE_API bool URigMapperDefinitionEditorGraphSchema::TryCreateConnection(UEdGraphPin * InA,UEdGraphPin * InB) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215058)

<a id="sym-215088"></a>

## URigMapperDefinitionEditorGraphSchema::IsConnectionRelinkingAllowed

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 89 · prototype

```
UE_API bool URigMapperDefinitionEditorGraphSchema::IsConnectionRelinkingAllowed(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215059)

<a id="sym-215089"></a>

## URigMapperDefinitionEditorGraphSchema::CanRelinkConnectionToPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 90 · prototype

```
UE_API const FPinConnectionResponse URigMapperDefinitionEditorGraphSchema::CanRelinkConnectionToPin(const UEdGraphPin * OldSourcePin,const UEdGraphPin * TargetPinCandidate) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215060)

<a id="sym-215090"></a>

## URigMapperDefinitionEditorGraphSchema::CreatePromotedConnection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 91 · prototype

```
UE_API bool URigMapperDefinitionEditorGraphSchema::CreatePromotedConnection(UEdGraphPin * InA,UEdGraphPin * InB) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215061)

<a id="sym-215091"></a>

## URigMapperDefinitionEditorGraphSchema::DropPinOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 92 · prototype

```
UEdGraphPin * URigMapperDefinitionEditorGraphSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215055)

<a id="sym-215092"></a>

## URigMapperDefinitionEditorGraphSchema::SetPinBeingDroppedOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 93 · prototype

```
void URigMapperDefinitionEditorGraphSchema::SetPinBeingDroppedOnNode(UEdGraphPin * InSourcePin) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215054)

<a id="sym-215093"></a>

## URigMapperDefinitionEditorGraphSchema::TryRelinkConnectionTarget

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 94 · prototype

```
UE_API bool URigMapperDefinitionEditorGraphSchema::TryRelinkConnectionTarget(UEdGraphPin * SourcePin,UEdGraphPin * OldTargetPin,UEdGraphPin * NewTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215062)

<a id="sym-215094"></a>

## URigMapperDefinitionEditorGraphSchema::SafeDeleteNodeFromGraph

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 95 · prototype

```
bool URigMapperDefinitionEditorGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215063)

<a id="sym-215095"></a>

## URigMapperDefinitionEditorGraphSchema::GetCreateCommentAction

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 96 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> URigMapperDefinitionEditorGraphSchema::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215064)

<a id="sym-215096"></a>

## URigMapperDefinitionEditorGraphSchema::CreateCommentNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperDefinitionEditorGraphSchema.h, строка 104 · prototype

```
UE_API URigMapperCommentNode * URigMapperDefinitionEditorGraphSchema::CreateCommentNode(UEdGraph * InParentGraph,const FVector2f & InLocation,const TArray<UEdGraphNode * > & InSelectedNodes,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0216.md#sym-215065)

Комментарий исходника

```
Creates a comment node on the graph. 
If SelectedNodes is not empty, sizes the comment to enclose them and ignores Location. 
Otherwise places at Location with default size.
```

<a id="sym-215097"></a>

## FRigMapperGraphCommands::RegisterCommands

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperGraphCommands.cpp, строка 7 · function

```
void FRigMapperGraphCommands::RegisterCommands()
```

AST · строки 7–16

```
9 Вызывает UI_COMMAND(FocusConnectedNodes, "Focus Connected Nodes", "Show only the selected node and all nodes connected to it", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
13 Вызывает UI_COMMAND(CreateComment, "Create Comment", "Create a comment node enclosing the selected nodes", EUserInterfaceActionType::Button, FInputChord(EKeys::C))
```

<a id="sym-215098"></a>

## FRigMapperGraphCommands::FRigMapperGraphCommands

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperGraphCommands.h, строка 12 · function

```
FRigMapperGraphCommands::FRigMapperGraphCommands()
```

AST · строки 12–18

```
13 Инициализирует — : TCommands<FRigMapperGraphCommands>( TEXT("RigMapperGraph"), NSLOCTEXT("RigMapperDefinitionGraphCommands", "RigMapperDefinitionGraphCommands", "Rig Mapper Graph commands"), NAME_None, FAppStyle::GetAppStyleSetName())
17 Пустое тело функции.
```

<a id="sym-215099"></a>

## FRigMapperGraphCommands::RegisterCommands

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/RigMapperGraphCommands.h, строка 23 · prototype

```
void FRigMapperGraphCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0216.md#sym-215097)

<a id="sym-215100"></a>

## SRigMapperDefinitionGraphEditor::~SRigMapperDefinitionGraphEditor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 27 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION SRigMapperDefinitionGraphEditor::~SRigMapperDefinitionGraphEditor()
```

AST · строки 27–36

```
29 Если (!GExitPurge)
31   Если (ensure(GraphObj))
33     Вызывает GraphObj->RemoveFromRoot()
```

<a id="sym-215101"></a>

## SRigMapperDefinitionGraphEditor::Construct

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 38 · function

```
void SRigMapperDefinitionGraphEditor::Construct(const FArguments & InArgs,URigMapperDefinition * InDefinition)
```

AST · строки 38–85

```
40 Вызывает check(InDefinition)
42 Объявляет — FGraphAppearanceInfo AppearanceInfo;
43 Записывает в AppearanceInfo.CornerText значение LOCTEXT("GraphEditorRigMapperDefinition", "Rig Mapper Definition")
45 Объявляет — SGraphEditor::FGraphEditorEvents GraphEvents;
47 Записывает в GraphEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SRigMapperDefinitionGraphEditor::HandleSelectionChanged)
48 Записывает в GraphEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateLambda( [](const FText& InText, ETextCommit::Type CommitInfo, UEdGraphNode* InNode) { if (InNode && CommitInfo != ETextCommit::OnCleared) { InNode->OnRenameNode(InText.ToString()); } })
58 Записывает в GraphObj значение Cast<URigMapperDefinitionEditorGraph>(InDefinition->EditorGraph)
59 Вызывает check(GraphObj)
60 Вызывает GraphObj->AddToRoot()
61 Вызывает GraphObj->OnFocusNodeRequested.BindSP(this, &SRigMapperDefinitionGraphEditor::SetFocusOnNode)
62 Вызывает BindCommands()
64 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SAssignNew(ValidationBanner, SRigMapperValidationBanner) ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(GraphEditor, SGraphEditor) .GraphToEdit(GraphObj) .GraphEvents(GraphEvents) .Appearance(AppearanceInfo) .ShowGraphStateOverlay(false) .IsEditable(true) .AutoExpandActionMenu(true) .AdditionalCommands(UICommandList) .DisplayAsReadOnly(false) ] ]
```

<a id="sym-215102"></a>

## SRigMapperDefinitionGraphEditor::Construct::__anonb84fe0b40102

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 50 · function

```
SRigMapperDefinitionGraphEditor::Construct::__anonb84fe0b40102(const FText& InText, ETextCommit::Type CommitInfo, UEdGraphNode* InNode)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — []
51 Если (InNode && CommitInfo != ETextCommit::OnCleared)
53   Вызывает InNode->OnRenameNode(InText.ToString())
```

<a id="sym-215103"></a>

## SRigMapperDefinitionGraphEditor::Tick

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 87 · function

```
void SRigMapperDefinitionGraphEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 87–110

```
89 Если (GraphObj->NeedsRefreshLayout())
91   Вызывает GraphObj->LayoutNodes()
93   Вызывает GraphObj->RequestRefreshLayout(false)
```

<a id="sym-215104"></a>

## SRigMapperDefinitionGraphEditor::SelectNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 112 · function

```
void SRigMapperDefinitionGraphEditor::SelectNodes(const TArray<FString> & Inputs,const TArray<FString> & Features,const TArray<FString> & Outputs,const TArray<FString> & NullOutputs)
```

AST · строки 112–130

```
114 Если (!bSelectingNodes)
116   Записывает в bSelectingNodes значение true
118   Вызывает GraphEditor->ClearSelectionSet()
120   Объявляет — const TArray<URigMapperDefinitionEditorGraphNode*>& SelectedNodes = GraphObj->GetNodesByName(Inputs, Features, Outputs, NullOutputs);
122   Перебор — for (URigMapperDefinitionEditorGraphNode* Node : SelectedNodes)
124     Вызывает GraphEditor->SetNodeSelection(Node, true)
126   Вызывает ZoomToFitNodes(SelectedNodes)
128   Записывает в bSelectingNodes значение false
```

<a id="sym-215105"></a>

## SRigMapperDefinitionGraphEditor::RebuildGraph

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 132 · function

```
void SRigMapperDefinitionGraphEditor::RebuildGraph()
```

Передаёт управление GraphObj->RebuildGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает GraphObj->RebuildGraph()
```

<a id="sym-215106"></a>

## SRigMapperDefinitionGraphEditor::RefreshGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 137 · function

```
void SRigMapperDefinitionGraphEditor::RefreshGraphNode(URigMapperDefinitionEditorGraphNode * InNode)
```

AST · строки 137–144

```
139 Если (InNode)
141   Вызывает InNode->Modify()
142   Вызывает GraphEditor->RefreshNode(*InNode)
```

<a id="sym-215107"></a>

## SRigMapperDefinitionGraphEditor::CaptureKeyboard

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 146 · function

```
void SRigMapperDefinitionGraphEditor::CaptureKeyboard()
```

AST · строки 146–170

```
148 Ветка препроцессора — #if WITH_EDITOR
149   Объявляет — FTimerHandle TimerHandle;
150   Вызывает GEditor->GetTimerManager()->SetTimer(TimerHandle, [WeakGraphEditor = GraphEditor.ToWeakPtr()]() { if (WeakGraphEditor.IsValid()) { SGraphPanel* GraphPanel = WeakGraphEditor.Pin()->GetGraphPanel(); if (GraphPanel) { FWidgetPath SlatePath; if (FSlateApplication::Get().GeneratePathToWidgetUnchecked(GraphPanel->AsShared(), SlatePath)) { FSlateApplication::Get().SetKeyboardFocus(SlatePath, EFocusCause::SetDirectly); } else { WeakGraphEditor.Pin()->CaptureKeyboard(); } } } }, 0.01f, false)
```

<a id="sym-215108"></a>

## SRigMapperDefinitionGraphEditor::CaptureKeyboard::__anonb84fe0b40202

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 151 · function

```
SRigMapperDefinitionGraphEditor::CaptureKeyboard::__anonb84fe0b40202()
```

Лямбда AST · строки 151–168

```
150 Захват лямбды — [WeakGraphEditor = GraphEditor.ToWeakPtr()]
152 Если (WeakGraphEditor.IsValid())
154   Объявляет — SGraphPanel* GraphPanel = WeakGraphEditor.Pin()->GetGraphPanel();
155   Если (GraphPanel)
157     Объявляет — FWidgetPath SlatePath;
158     Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(GraphPanel->AsShared(), SlatePath))
160       Вызывает FSlateApplication::Get().SetKeyboardFocus(SlatePath, EFocusCause::SetDirectly)
162     Иначе
164       Вызывает WeakGraphEditor.Pin()->CaptureKeyboard()
```

<a id="sym-215109"></a>

## SRigMapperDefinitionGraphEditor::ZoomToFitNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 172 · function

```
void SRigMapperDefinitionGraphEditor::ZoomToFitNodes(const TArray<URigMapperDefinitionEditorGraphNode * > & SelectedNodes) const
```

AST · строки 172–218

```
174 Если (GraphObj->NeedsRefreshLayout())
176   Завершает вызов без значения
178 Если (!bFocusLinkedNodes)
180   Вызывает GraphEditor->ZoomToFit(true)
182 Иначе
184   Если (!SelectedNodes.IsEmpty() && !GraphEditor->GetGraphPanel()->HasDeferredZoomDestination())
186     Объявляет — FVector2D MinCorner(MAX_FLT, MAX_FLT);
187     Объявляет — FVector2D MaxCorner(-MAX_FLT, -MAX_FLT);
189     Объявляет — const FVector2D MaxLinkedNodeOffset(600, 400);
191     Перебор — for (UObject* Obj : SelectedNodes)
193       Объявляет — URigMapperDefinitionEditorGraphNode* Node = Cast<URigMapperDefinitionEditorGraphNode>(Obj);
195       Объявляет — FVector2D NodeTopLeft;
196       Объявляет — FVector2D NodeBottomRight;
197       Вызывает Node->GetRect(NodeTopLeft, NodeBottomRight)
199       Объявляет — TArray<URigMapperDefinitionEditorGraphNode*> LinkedNodes = { Node };
200       Вызывает GetAllLinkedNodes(Node, LinkedNodes, true)
201       Вызывает GetAllLinkedNodes(Node, LinkedNodes, false)
203       Перебор — for (URigMapperDefinitionEditorGraphNode* LinkedNode : LinkedNodes)
205         Объявляет — FVector2D LinkedNodeTopLeft;
206         Объявляет — FVector2D LinkedNodeBottomRight;
207         Вызывает LinkedNode->GetRect(LinkedNodeTopLeft, LinkedNodeBottomRight)
209         Записывает в MinCorner.X значение FMath::Min(MinCorner.X, FMath::Max(LinkedNodeTopLeft.X, NodeTopLeft.X - MaxLinkedNodeOffset.X))
210         Записывает в MinCorner.Y значение FMath::Min(MinCorner.Y, FMath::Max(LinkedNodeTopLeft.Y, NodeTopLeft.Y - MaxLinkedNodeOffset.Y))
211         Записывает в MaxCorner.X значение FMath::Max(MaxCorner.X, FMath::Min(LinkedNodeBottomRight.X, NodeBottomRight.X + MaxLinkedNodeOffset.X))
212         Записывает в MaxCorner.Y значение FMath::Max(MaxCorner.Y, FMath::Min(LinkedNodeBottomRight.Y, NodeBottomRight.Y + MaxLinkedNodeOffset.Y))
215     Вызывает GraphEditor->GetGraphPanel()->JumpToRect(MinCorner, MaxCorner)
```

<a id="sym-215110"></a>

## SRigMapperDefinitionGraphEditor::GetAllLinkedNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 220 · function

```
void SRigMapperDefinitionGraphEditor::GetAllLinkedNodes(const URigMapperDefinitionEditorGraphNode * BaseNode,TArray<URigMapperDefinitionEditorGraphNode * > & LinkedNodes,bool bDescend)
```

AST · строки 220–252

```
223 Объявляет — TArray<UEdGraphPin*> Pins;
224 Если (bDescend)
226   Записывает в Pins значение BaseNode->GetInputPins()
228 Иначе
230   Записывает в Pins значение { BaseNode->GetOutputPin() }
233 Перебор — for (const UEdGraphPin* PinA : Pins)
235   Если (PinA)
237     Перебор — for (const UEdGraphPin* PinB : PinA->LinkedTo)
239       Если (PinB)
241         Объявляет — URigMapperDefinitionEditorGraphNode* LinkedNode = Cast<URigMapperDefinitionEditorGraphNode>(PinB->GetOwningNode());
243         Если (LinkedNode && !LinkedNodes.Contains(LinkedNode))
245           Вызывает LinkedNodes.Add(LinkedNode)
246           Вызывает GetAllLinkedNodes(LinkedNode, LinkedNodes, bDescend)
```

<a id="sym-215111"></a>

## SRigMapperDefinitionGraphEditor::HandleSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 254 · function

```
void SRigMapperDefinitionGraphEditor::HandleSelectionChanged(const TSet<UObject * > & Nodes)
```

AST · строки 254–267

```
256 Если (!bSelectingNodes)
258   Записывает в bSelectingNodes значение true
260   Если (OnSelectionChanged.IsBound())
262     Вызывает OnSelectionChanged.Execute(Nodes)
265   Записывает в bSelectingNodes значение false
```

<a id="sym-215112"></a>

## SRigMapperDefinitionGraphEditor::OnKeyDown

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 269 · function

```
FReply SRigMapperDefinitionGraphEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 269–272

```
271 Возвращает UICommandList->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-215113"></a>

## SRigMapperDefinitionGraphEditor::BindCommands

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 274 · function

```
void SRigMapperDefinitionGraphEditor::BindCommands()
```

AST · строки 274–298

```
277 Вызывает check(!UICommandList.IsValid())
279 Записывает в UICommandList значение MakeShareable(new FUICommandList)
281 Объявляет — FUICommandList& CommandList = *UICommandList;
284 Вызывает CommandList.MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SRigMapperDefinitionGraphEditor::OnDeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &SRigMapperDefinitionGraphEditor::CanDeleteNodes))
289 Вызывает CommandList.MapAction( FRigMapperGraphCommands::Get().FocusConnectedNodes, FExecuteAction::CreateSP(this, &SRigMapperDefinitionGraphEditor::OnToggleFocusMode), FCanExecuteAction())
294 Вызывает CommandList.MapAction( FRigMapperGraphCommands::Get().CreateComment, FExecuteAction::CreateSP(this, &SRigMapperDefinitionGraphEditor::OnCreateComment), FCanExecuteAction())
```

<a id="sym-215114"></a>

## SRigMapperDefinitionGraphEditor::OnDeleteSelectedNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 300 · function

```
void SRigMapperDefinitionGraphEditor::OnDeleteSelectedNodes()
```

AST · строки 300–339

```
302 Объявляет — UEdGraph* CurrentGraph = GraphEditor->GetCurrentGraph();
303 Если (!CurrentGraph)
305   Завершает вызов без значения
308 Объявляет — const UEdGraphSchema* Schema = CurrentGraph->GetSchema();
309 Объявляет — const FGraphPanelSelectionSet& Selection = GraphEditor->GetSelectedNodes();
310 Объявляет — TSharedPtr<FScopedTransaction> Transaction = MakeShared<FScopedTransaction>(FGenericCommands::Get().Delete->GetDescription());
312 Объявляет — TArray<UEdGraphNode*> NodesToDelete;
313 Вызывает NodesToDelete.Reserve(Selection.Num())
315 Перебор — for (UObject* Obj : Selection)
317   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(Obj))
319     Вызывает NodesToDelete.Add(Node)
323 Вызывает CurrentGraph->Modify()
324 Перебор — for (UEdGraphNode* Node : NodesToDelete)
326   Если (Schema)
328     Вызывает Schema->SafeDeleteNodeFromGraph(CurrentGraph, Node)
330   Вызывает Node->Modify()
331   Вызывает Node->DestroyNode()
333 Вызывает GraphEditor->ClearSelectionSet()
335 Если (URigMapperDefinitionEditorGraph* RigMapperGraph = Cast<URigMapperDefinitionEditorGraph>(CurrentGraph))
337   Вызывает RigMapperGraph->OnGraphStructureUpdated.Broadcast()
```

<a id="sym-215115"></a>

## SRigMapperDefinitionGraphEditor::CanDeleteNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 341 · function

```
bool SRigMapperDefinitionGraphEditor::CanDeleteNodes()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 341–344

```
343 Возвращает true
```

<a id="sym-215116"></a>

## SRigMapperDefinitionGraphEditor::SetFocusOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 346 · function

```
void SRigMapperDefinitionGraphEditor::SetFocusOnNode(URigMapperDefinitionEditorGraphNode * InNode)
```

AST · строки 346–384

```
348 Записывает в bFocusMode значение true
349 Вызывает FocusedNodes.Reset()
350 Вызывает GraphEditor->ClearSelectionSet()
353 Вызывает FocusedNodes.Add(InNode)
354 Объявляет — TArray<URigMapperDefinitionEditorGraphNode*> LinkedNodes = { InNode };
355 Вызывает GetAllLinkedNodes(InNode, LinkedNodes, true)
356 Вызывает GetAllLinkedNodes(InNode, LinkedNodes, false)
357 Перебор — for (URigMapperDefinitionEditorGraphNode* LinkedNode : LinkedNodes)
359   Вызывает FocusedNodes.Add(LinkedNode)
360   Вызывает GraphEditor->SetNodeSelection(LinkedNode, true)
364 Если (!LinkedNodes.IsEmpty() && !GraphEditor->GetGraphPanel()->HasDeferredZoomDestination())
366   Объявляет — FVector2D MinCorner(MAX_FLT, MAX_FLT);
367   Объявляет — FVector2D MaxCorner(-MAX_FLT, -MAX_FLT);
368   Объявляет — FVector2D NodeTopLeft;
369   Объявляет — FVector2D NodeBottomRight;
370   Перебор — for (URigMapperDefinitionEditorGraphNode* LinkedNode : LinkedNodes)
372     Вызывает LinkedNode->GetRect(NodeTopLeft, NodeBottomRight)
374     Записывает в MinCorner.X значение FMath::Min(MinCorner.X, NodeTopLeft.X)
375     Записывает в MinCorner.Y значение FMath::Min(MinCorner.Y, NodeTopLeft.Y)
376     Записывает в MaxCorner.X значение FMath::Max(MaxCorner.X, NodeBottomRight.X)
377     Записывает в MaxCorner.Y значение FMath::Max(MaxCorner.Y, NodeBottomRight.Y)
379   Вызывает GraphEditor->GetGraphPanel()->JumpToRect(MinCorner, MaxCorner)
383 Вызывает ApplyFocusOpacity()
```

<a id="sym-215117"></a>

## SRigMapperDefinitionGraphEditor::ClearFocusMode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 386 · function

```
void SRigMapperDefinitionGraphEditor::ClearFocusMode()
```

AST · строки 386–403

```
388 Если (!bFocusMode)
388   Завершает вызов без значения
390 Записывает в bFocusMode значение false
391 Вызывает FocusedNodes.Reset()
394 Объявляет — SGraphPanel* Panel = GraphEditor->GetGraphPanel();
395 Перебор — for (UEdGraphNode* Node : GraphObj->Nodes)
397   Объявляет — TSharedPtr<SGraphNode> Widget = Panel->GetNodeWidgetFromGuid(Node->NodeGuid);
398   Если (Widget.IsValid())
400     Вызывает Widget->SetRenderOpacity(1.0f)
```

<a id="sym-215118"></a>

## SRigMapperDefinitionGraphEditor::ApplyFocusOpacity

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 405 · function

```
void SRigMapperDefinitionGraphEditor::ApplyFocusOpacity()
```

AST · строки 405–419

```
407 Объявляет — SGraphPanel* Panel = GraphEditor->GetGraphPanel();
408 Перебор — for (UEdGraphNode* Node : GraphObj->Nodes)
410   Если (URigMapperDefinitionEditorGraphNode* RigMapperNode = Cast<URigMapperDefinitionEditorGraphNode>(Node))
412     Объявляет — TSharedPtr<SGraphNode> Widget = Panel->GetNodeWidgetFromGuid(RigMapperNode->NodeGuid);
413     Если (Widget.IsValid())
415       Вызывает Widget->SetRenderOpacity(FocusedNodes.Contains(RigMapperNode) ? 1.0f : 0.15f)
```

<a id="sym-215119"></a>

## SRigMapperDefinitionGraphEditor::OnToggleFocusMode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 421 · function

```
void SRigMapperDefinitionGraphEditor::OnToggleFocusMode()
```

AST · строки 421–440

```
423 Если (bFocusMode)
425   Вызывает ClearFocusMode()
426   Завершает вызов без значения
430 Объявляет — const FGraphPanelSelectionSet& Selection = GraphEditor->GetSelectedNodes();
431 Перебор — for (UObject* Obj : Selection)
433   Если (URigMapperDefinitionEditorGraphNode* Node = Cast<URigMapperDefinitionEditorGraphNode>(Obj))
436     Вызывает SetFocusOnNode(Node)
437     Завершает вызов без значения
```

<a id="sym-215120"></a>

## SRigMapperDefinitionGraphEditor::OnCreateComment

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.cpp, строка 442 · function

```
void SRigMapperDefinitionGraphEditor::OnCreateComment()
```

AST · строки 442–467

```
444 Объявляет — UEdGraph* CurrentGraph = GraphEditor->GetCurrentGraph();
445 Если (!CurrentGraph)
447   Завершает вызов без значения
450 Объявляет — const FGraphPanelSelectionSet& Selection = GraphEditor->GetSelectedNodes();
451 Объявляет — TArray<UEdGraphNode*> SelectedNodes;
452 Вызывает SelectedNodes.Reserve(Selection.Num())
453 Перебор — for (UObject* Obj : Selection)
455   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(Obj))
457     Вызывает SelectedNodes.Add(Node)
461 Объявляет — const FVector2D PasteLocation = GraphEditor->GetPasteLocation2f();
462 Вызывает URigMapperDefinitionEditorGraphSchema::CreateCommentNode( CurrentGraph, FVector2f(static_cast<float>(PasteLocation.X), static_cast<float>(PasteLocation.Y)), SelectedNodes, /*bSelectNewNode=*/true)
```

<a id="sym-215121"></a>

## SRigMapperDefinitionGraphEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 22 · function

```
SRigMapperDefinitionGraphEditor::SLATE_BEGIN_ARGS(SRigMapperDefinitionGraphEditor)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-215122"></a>

## SRigMapperDefinitionGraphEditor::SLATE_END_ARGS

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 26 · prototype

```
SRigMapperDefinitionGraphEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-215123"></a>

## SRigMapperDefinitionGraphEditor::Construct

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 31 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::Construct(const FArguments & InArgs,URigMapperDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0216.md#sym-215101)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-215124"></a>

## SRigMapperDefinitionGraphEditor::Tick

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 33 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0216.md#sym-215103)

<a id="sym-215125"></a>

## SRigMapperDefinitionGraphEditor::SelectNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 35 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::SelectNodes(const TArray<FString> & Inputs,const TArray<FString> & Features,const TArray<FString> & Outputs,const TArray<FString> & NullOutputs)
```

[Разбор связанной реализации](symbols-0216.md#sym-215104)

<a id="sym-215126"></a>

## SRigMapperDefinitionGraphEditor::RebuildGraph

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 36 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::RebuildGraph()
```

[Разбор связанной реализации](symbols-0216.md#sym-215105)

<a id="sym-215127"></a>

## SRigMapperDefinitionGraphEditor::RefreshGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 37 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::RefreshGraphNode(URigMapperDefinitionEditorGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215106)

<a id="sym-215128"></a>

## SRigMapperDefinitionGraphEditor::CaptureKeyboard

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 38 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::CaptureKeyboard()
```

[Разбор связанной реализации](symbols-0216.md#sym-215107)

<a id="sym-215129"></a>

## SRigMapperDefinitionGraphEditor::GetValidationBanner

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 40 · function

```
TSharedPtr<SRigMapperValidationBanner> SRigMapperDefinitionGraphEditor::GetValidationBanner() const
```

AST · строки 40–43

```
42 Возвращает ValidationBanner
```

<a id="sym-215130"></a>

## SRigMapperDefinitionGraphEditor::GetEditorGraphObject

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 45 · function

```
TObjectPtr<URigMapperDefinitionEditorGraph> SRigMapperDefinitionGraphEditor::GetEditorGraphObject() const
```

AST · строки 45–48

```
47 Возвращает GraphObj
```

<a id="sym-215131"></a>

## SRigMapperDefinitionGraphEditor::ZoomToFitNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 51 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::ZoomToFitNodes(const TArray<URigMapperDefinitionEditorGraphNode * > & SelectedNodes) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215109)

<a id="sym-215132"></a>

## SRigMapperDefinitionGraphEditor::GetAllLinkedNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 52 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::GetAllLinkedNodes(const URigMapperDefinitionEditorGraphNode * BaseNode,TArray<URigMapperDefinitionEditorGraphNode * > & LinkedNodes,bool bDescend)
```

[Разбор связанной реализации](symbols-0216.md#sym-215110)

<a id="sym-215133"></a>

## SRigMapperDefinitionGraphEditor::HandleSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 53 · prototype

```
UE_API void SRigMapperDefinitionGraphEditor::HandleSelectionChanged(const TSet<UObject * > & Nodes)
```

[Разбор связанной реализации](symbols-0216.md#sym-215111)

<a id="sym-215134"></a>

## SRigMapperDefinitionGraphEditor::OnKeyDown

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 54 · prototype

```
FReply SRigMapperDefinitionGraphEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215112)

<a id="sym-215135"></a>

## SRigMapperDefinitionGraphEditor::BindCommands

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 56 · prototype

```
void SRigMapperDefinitionGraphEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0216.md#sym-215113)

<a id="sym-215136"></a>

## SRigMapperDefinitionGraphEditor::OnDeleteSelectedNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 57 · prototype

```
void SRigMapperDefinitionGraphEditor::OnDeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215114)

<a id="sym-215137"></a>

## SRigMapperDefinitionGraphEditor::CanDeleteNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 58 · prototype

```
bool SRigMapperDefinitionGraphEditor::CanDeleteNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215115)

<a id="sym-215138"></a>

## SRigMapperDefinitionGraphEditor::SetFocusOnNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 60 · prototype

```
void SRigMapperDefinitionGraphEditor::SetFocusOnNode(URigMapperDefinitionEditorGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215116)

<a id="sym-215139"></a>

## SRigMapperDefinitionGraphEditor::ClearFocusMode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 61 · prototype

```
void SRigMapperDefinitionGraphEditor::ClearFocusMode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215117)

<a id="sym-215140"></a>

## SRigMapperDefinitionGraphEditor::ApplyFocusOpacity

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 62 · prototype

```
void SRigMapperDefinitionGraphEditor::ApplyFocusOpacity()
```

[Разбор связанной реализации](symbols-0216.md#sym-215118)

<a id="sym-215141"></a>

## SRigMapperDefinitionGraphEditor::OnToggleFocusMode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 63 · prototype

```
void SRigMapperDefinitionGraphEditor::OnToggleFocusMode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215119)

<a id="sym-215142"></a>

## SRigMapperDefinitionGraphEditor::OnCreateComment

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditor.h, строка 64 · prototype

```
void SRigMapperDefinitionGraphEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-0216.md#sym-215120)

<a id="sym-215143"></a>

## SRigMapperDefinitionGraphEditorNode::Construct

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 12 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRigMapperDefinitionGraphEditorNode::Construct(const FArguments & InArgs,URigMapperDefinitionEditorGraphNode * InNode)
```

AST · строки 12–17

```
14 Записывает в GraphNode значение InNode
15 Вызывает SetCursor(EMouseCursor::CardinalCross)
16 Вызывает UpdateGraphNode()
```

<a id="sym-215144"></a>

## SRigMapperDefinitionGraphEditorNode::CreatePinWidgets

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 19 · function

```
void SRigMapperDefinitionGraphEditorNode::CreatePinWidgets()
```

AST · строки 19–26

```
21 Перебор — for (UEdGraphPin* Pin : GraphNode->Pins)
23   Объявляет — TSharedPtr<SGraphPin> PinWidget = CreatePinWidget(Pin);
24   Вызывает AddPin(PinWidget.ToSharedRef())
```

<a id="sym-215145"></a>

## SRigMapperDefinitionGraphEditorNode::GetNodeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 28 · function

```
FSlateColor SRigMapperDefinitionGraphEditorNode::GetNodeColor() const
```

AST · строки 28–35

```
30 Если (GraphNode)
32   Возвращает FSlateColor(GraphNode->GetNodeTitleColor())
34 Возвращает FSlateColor(FLinearColor::Red)
```

<a id="sym-215146"></a>

## SRigMapperDefinitionGraphEditorNode::GetNodeTitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 37 · function

```
FText SRigMapperDefinitionGraphEditorNode::GetNodeTitle() const
```

AST · строки 37–44

```
39 Если (GraphNode)
41   Возвращает GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)
43 Возвращает FText::FromString("Invalid")
```

<a id="sym-215147"></a>

## SRigMapperDefinitionGraphEditorNode::GetNodeSubtitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 46 · function

```
FText SRigMapperDefinitionGraphEditorNode::GetNodeSubtitle() const
```

AST · строки 46–53

```
48 Если (const URigMapperDefinitionEditorGraphNode* Node = Cast<URigMapperDefinitionEditorGraphNode>(GraphNode))
50   Возвращает Node->GetSubtitle()
52 Возвращает FText::GetEmpty()
```

<a id="sym-215148"></a>

## SRigMapperDefinitionGraphEditorNode::UpdateGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 56 · function

```
void SRigMapperDefinitionGraphEditorNode::UpdateGraphNode()
```

AST · строки 56–123

```
58 Вызывает InputPins.Empty()
59 Вызывает OutputPins.Empty()
61 Вызывает RightNodeBox.Reset()
62 Вызывает LeftNodeBox.Reset()
64 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("PhysicsAssetEditor.Graph.NodeBody") ) .BorderBackgroundColor(this, &SRigMapperDefinitionGraphEditorNode::GetNodeColor) .Padding(0) [ SNew(SHorizontalBox) //.Visibility(EVisibility::HitTestInvisible) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(8, 0) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), "Graph.Node.NodeTitle" ) .ColorAndOpacity(FSlateColor(FLinearColor::Black)) .Text(this, &SRigMapperDefinitionGraphEditorNode::GetNodeTitle) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .ColorAndOpacity(FSlateColor(FLinearColor::Black)) .Text(this, &SRigMapperDefinitionGraphEditorNode::GetNodeSubtitle) .Visibility(this, &SRigMapperDefinitionGraphEditorNode::GetShowNodeSubtitle) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(RightNodeBox, SVerticalBox) ] ] ]
122 Вызывает CreatePinWidgets()
```

<a id="sym-215149"></a>

## SRigMapperDefinitionGraphEditorNode::CreatePinWidget

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 125 · function

```
TSharedPtr<SGraphPin> SRigMapperDefinitionGraphEditorNode::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат SNew с аргументами SGraphPin, Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–129

```
128 Возвращает SNew(SGraphPin, Pin)
```

<a id="sym-215150"></a>

## SRigMapperDefinitionGraphEditorNode::AddPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 131 · function

```
void SRigMapperDefinitionGraphEditorNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 131–177

```
133 Вызывает PinToAdd->SetOwner(SharedThis(this))
134 Вызывает PinToAdd->SetIsEditable(true)
136 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
137 Объявляет — const bool bAdvancedParameter = PinObj && PinObj->bAdvancedView;
138 Если (bAdvancedParameter)
140   Вызывает PinToAdd->SetVisibility(TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced))
143 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
145   Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() [ PinToAdd ] ]
158   Вызывает InputPins.Add(PinToAdd)
160 Иначе
162   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() [ PinToAdd ] ]
175   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-215151"></a>

## SRigMapperDefinitionGraphEditorNode::GetShadowBrush

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.cpp, строка 179 · function

```
const FSlateBrush * SRigMapperDefinitionGraphEditorNode::GetShadowBrush(bool bSelected) const
```

AST · строки 179–182

```
181 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("PhysicsAssetEditor.Graph.Node.ShadowSelected")) : FAppStyle::GetBrush(TEXT("PhysicsAssetEditor.Graph.Node.Shadow"))
```

<a id="sym-215152"></a>

## SRigMapperDefinitionGraphEditorNode::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 18 · function

```
SRigMapperDefinitionGraphEditorNode::SLATE_BEGIN_ARGS(SRigMapperDefinitionGraphEditorNode)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-215153"></a>

## SRigMapperDefinitionGraphEditorNode::SLATE_END_ARGS

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 22 · prototype

```
SRigMapperDefinitionGraphEditorNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-215154"></a>

## SRigMapperDefinitionGraphEditorNode::CreatePinWidgets

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 26 · prototype

```
UE_API void SRigMapperDefinitionGraphEditorNode::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-0216.md#sym-215144)

<a id="sym-215155"></a>

## SRigMapperDefinitionGraphEditorNode::GetNodeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 29 · prototype

```
UE_API FSlateColor SRigMapperDefinitionGraphEditorNode::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215145)

<a id="sym-215156"></a>

## SRigMapperDefinitionGraphEditorNode::GetNodeTitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 30 · prototype

```
UE_API FText SRigMapperDefinitionGraphEditorNode::GetNodeTitle() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215146)

<a id="sym-215157"></a>

## SRigMapperDefinitionGraphEditorNode::GetNodeSubtitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 31 · prototype

```
UE_API FText SRigMapperDefinitionGraphEditorNode::GetNodeSubtitle() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215147)

<a id="sym-215158"></a>

## SRigMapperDefinitionGraphEditorNode::GetShowNodeSubtitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 32 · function

```
EVisibility SRigMapperDefinitionGraphEditorNode::GetShowNodeSubtitle() const
```

AST · строки 32–32

```
32 Возвращает GetNodeSubtitle().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-215159"></a>

## SRigMapperDefinitionGraphEditorNode::UpdateGraphNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 35 · prototype

```
UE_API void SRigMapperDefinitionGraphEditorNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215148)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-215160"></a>

## SRigMapperDefinitionGraphEditorNode::GetShadowBrush

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 36 · prototype

```
UE_API const FSlateBrush * SRigMapperDefinitionGraphEditorNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215151)

<a id="sym-215161"></a>

## SRigMapperDefinitionGraphEditorNode::CreatePinWidget

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 37 · prototype

```
UE_API TSharedPtr<SGraphPin> SRigMapperDefinitionGraphEditorNode::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215149)

<a id="sym-215162"></a>

## SRigMapperDefinitionGraphEditorNode::AddPin

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionGraphEditorNode.h, строка 38 · prototype

```
UE_API void SRigMapperDefinitionGraphEditorNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0216.md#sym-215150)

<a id="sym-215163"></a>

## SRigMapperDefinitionStructureView::Construct

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 26 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SRigMapperDefinitionStructureView::Construct(const FArguments & InArgs,URigMapperDefinitionEditorGraph * InGraph)
```

AST · строки 26–64

```
28 Записывает в Graph значение InGraph
29 Вызывает GenerateParentNodes()
30 Вызывает GenerateChildrenNodes()
32 Записывает в TreeView значение SNew(STreeView<TSharedPtr<FString>>) .SelectionMode(ESelectionMode::Multi) .HighlightParentNodesForSelection(true) .ReturnFocusToSelection(false) .OnGenerateRow(this, &SRigMapperDefinitionStructureView::OnGenerateTreeRow) .OnGetChildren(this, &SRigMapperDefinitionStructureView::OnGetTreeNodeChildren) .OnSelectionChanged(this, &SRigMapperDefinitionStructureView::HandleTreeNodesSelectionChanged) .TreeItemsSource(&FilteredRootNodes)
41 Записывает в SearchBoxFilter значение MakeShared<TTextFilter<TSharedPtr<FString>>>(TTextFilter<TSharedPtr<FString>>::FItemToStringArray::CreateSP(this, &SRigMapperDefinitionStructureView::TransformElementToString))
43 Перебор — for (const TPair<TSharedPtr<FString>, TArray<TSharedPtr<FString>>>& NodeAndChildren : ParentsAndChildrenNodes)
45   Вызывает TreeView->SetItemExpansion(NodeAndChildren.Key, true)
48 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(7.0f, 6.0f) .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SRigMapperDefinitionStructureView::OnFilterTextChanged) ] + SVerticalBox::Slot() [ TreeView.ToSharedRef() ] ]
```

<a id="sym-215164"></a>

## SRigMapperDefinitionStructureView::GetParentAndChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 69 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<FString> SRigMapperDefinitionStructureView::GetParentAndChildrenNodes(ERigMapperFeatureType NodeType,TArray<TSharedPtr<FString>> & OutChildren)
```

AST · строки 69–80

```
71 Если (const TSharedPtr<FString>* ParentNode = ParentNodesMapping.Find(NodeType))
73   Если (const TArray<TSharedPtr<FString>>* ChildrenNodes = ParentsAndChildrenNodes.Find(*ParentNode))
75     Записывает в OutChildren значение *ChildrenNodes
76     Возвращает *ParentNode
79 Возвращает nullptr
```

<a id="sym-215165"></a>

## SRigMapperDefinitionStructureView::GetChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 82 · function

```
TArray<TSharedPtr<FString>> * SRigMapperDefinitionStructureView::GetChildrenNodes(ERigMapperFeatureType NodeType)
```

AST · строки 82–89

```
84 Если (const TSharedPtr<FString>* ParentNode = ParentNodesMapping.Find(NodeType))
86   Возвращает ParentsAndChildrenNodes.Find(*ParentNode)
88 Возвращает nullptr
```

<a id="sym-215166"></a>

## SRigMapperDefinitionStructureView::GetChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 91 · function

```
const TArray<TSharedPtr<FString>> * SRigMapperDefinitionStructureView::GetChildrenNodes(ERigMapperFeatureType NodeType) const
```

AST · строки 91–98

```
93 Если (const TSharedPtr<FString>* ParentNode = ParentNodesMapping.Find(NodeType))
95   Возвращает ParentsAndChildrenNodes.Find(*ParentNode)
97 Возвращает nullptr
```

<a id="sym-215167"></a>

## SRigMapperDefinitionStructureView::SelectNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 100 · function

```
bool SRigMapperDefinitionStructureView::SelectNode(const FString & NodeName,ERigMapperFeatureType NodeType,bool bSelected)
```

AST · строки 100–113

```
102 Если (const TArray<TSharedPtr<FString>>* ChildrenNodes = GetChildrenNodes(NodeType))
104   Если (const TSharedPtr<FString>* TreeNode = ChildrenNodes->FindByPredicate( [&NodeName](const TSharedPtr<FString>& Item) { return Item && *Item.Get() == NodeName; }))
107     Вызывает TreeView->SetItemSelection(*TreeNode, bSelected)
108     Вызывает TreeView->RequestNavigateToItem(*TreeNode)
109     Возвращает true
112 Возвращает false
```

<a id="sym-215168"></a>

## SRigMapperDefinitionStructureView::SelectNode::__anon5cd203a70102

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 105 · function

```
SRigMapperDefinitionStructureView::SelectNode::__anon5cd203a70102(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [&NodeName]
105 Возвращает Item && *Item.Get() == NodeName
```

<a id="sym-215169"></a>

## SRigMapperDefinitionStructureView::RebuildTree

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 115 · function

```
void SRigMapperDefinitionStructureView::RebuildTree()
```

AST · строки 115–124

```
117 Вызывает TreeView->ClearSelection()
118 Вызывает GenerateChildrenNodes()
120 Вызывает FilteredRootNodes.Reset()
121 Вызывает FilterNodes(RootNodes, FilteredRootNodes)
123 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-215170"></a>

## SRigMapperDefinitionStructureView::ClearSelection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 126 · function

```
void SRigMapperDefinitionStructureView::ClearSelection() const
```

Передаёт управление TreeView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает TreeView->ClearSelection()
```

<a id="sym-215171"></a>

## SRigMapperDefinitionStructureView::IsNodeOrChildSelected

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 131 · function

```
bool SRigMapperDefinitionStructureView::IsNodeOrChildSelected(ERigMapperFeatureType NodeType,int32 ArrayIndex) const
```

AST · строки 131–158

```
133 Если (NodeType == ERigMapperFeatureType::Invalid)
135   Возвращает IsNodeOrChildSelected(ERigMapperFeatureType::Multiply, ArrayIndex) || IsNodeOrChildSelected(ERigMapperFeatureType::MathOp, ArrayIndex) || IsNodeOrChildSelected(ERigMapperFeatureType::WeightedSum, ArrayIndex) || IsNodeOrChildSelected(ERigMapperFeatureType::SDK, ArrayIndex)
141 Объявляет — const TArray<TSharedPtr<FString>>& Selection = TreeView->GetSelectedItems();
143 Если (const TArray<TSharedPtr<FString>>* ChildrenNodes = GetChildrenNodes(NodeType))
145   Если (ArrayIndex == INDEX_NONE)
147     Перебор — for (const TSharedPtr<FString>& Node : Selection)
149       Если (ChildrenNodes->Contains(Node))
151         Возвращает true
155   Возвращает ChildrenNodes->IsValidIndex(ArrayIndex) && Selection.Contains((*ChildrenNodes)[ArrayIndex])
157 Возвращает false
```

<a id="sym-215172"></a>

## SRigMapperDefinitionStructureView::IsSelectionEmpty

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 160 · function

```
bool SRigMapperDefinitionStructureView::IsSelectionEmpty() const
```

AST · строки 160–163

```
162 Возвращает TreeView->GetNumItemsSelected() == 0
```

<a id="sym-215173"></a>

## SRigMapperDefinitionStructureView::GenerateParentNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 165 · function

```
void SRigMapperDefinitionStructureView::GenerateParentNodes()
```

AST · строки 165–197

```
167 Вызывает RootNodes.Reset(NumFeatureTypes)
168 Вызывает ParentNodesMapping.Empty(NumFeatureTypes + NumNodeTypes)
169 Вызывает ParentsAndChildrenNodes.Empty(NumFeatureTypes + NumNodeTypes)
171 Вызывает ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::Input, RootNodes.Add_GetRef(MakeShared<FString>(InputsNodeName))))
174 Объявляет — TArray<TSharedPtr<FString>>& FeatureEntries = ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::Invalid, RootNodes.Add_GetRef(MakeShared<FString>(FeaturesNodeName))));
176 Вызывает FeatureEntries.Reserve(NumNodeTypes)
178 Вызывает ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::Multiply, FeatureEntries.Add_GetRef(MakeShared<FString>(MultiplyNodeName))))
181 Вызывает ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::MathOp, FeatureEntries.Add_GetRef(MakeShared<FString>(MathNodeName))))
184 Вызывает ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::WeightedSum, FeatureEntries.Add_GetRef(MakeShared<FString>(WsNodeName))))
187 Вызывает ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::SDK, FeatureEntries.Add_GetRef(MakeShared<FString>(SdkNodeName))))
190 Вызывает ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::Output, RootNodes.Add_GetRef(MakeShared<FString>(OutputNodeName))))
193 Вызывает ParentsAndChildrenNodes.Add(ParentNodesMapping.Add( ERigMapperFeatureType::NullOutput, RootNodes.Add_GetRef(MakeShared<FString>(NullOutputNodeName))))
196 Записывает в FilteredRootNodes значение RootNodes
```

<a id="sym-215174"></a>

## SRigMapperDefinitionStructureView::GenerateChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 199 · function

```
void SRigMapperDefinitionStructureView::GenerateChildrenNodes()
```

AST · строки 199–259

```
201 Если (Graph.IsValid() && !ParentsAndChildrenNodes.IsEmpty() && !ParentNodesMapping.IsEmpty())
203   Объявляет — TArray<TSharedPtr<FString>>* InputEntries = GetChildrenNodes(ERigMapperFeatureType::Input);
204   Объявляет — const TArray<FString>& Inputs = Graph->GetNodesByType(ERigMapperFeatureType::Input);
205   Вызывает InputEntries->Reset(Inputs.Num())
206   Перебор — for (const FString& Input : Inputs)
208     Вызывает InputEntries->Add(MakeShared<FString>(Input))
211   Объявляет — TArray<TSharedPtr<FString>>* MultiplyEntries = GetChildrenNodes(ERigMapperFeatureType::Multiply);
212   Объявляет — const TArray<FString>& MultiplyFeatures = Graph->GetNodesByType(ERigMapperFeatureType::Multiply);
213   Вызывает MultiplyEntries->Reset(MultiplyFeatures.Num())
214   Перебор — for (const FString& Feature : MultiplyFeatures)
216     Вызывает MultiplyEntries->Add(MakeShared<FString>(Feature))
219   Объявляет — TArray<TSharedPtr<FString>>* MathEntries = GetChildrenNodes(ERigMapperFeatureType::MathOp);
220   Объявляет — const TArray<FString>& MathFeatures = Graph->GetNodesByType(ERigMapperFeatureType::MathOp);
221   Вызывает MathEntries->Reset(MathFeatures.Num())
222   Перебор — for (const FString& Feature : MathFeatures)
224     Вызывает MathEntries->Add(MakeShared<FString>(Feature))
227   Объявляет — TArray<TSharedPtr<FString>>* WsEntries = GetChildrenNodes(ERigMapperFeatureType::WeightedSum);
228   Объявляет — const TArray<FString>& WsFeatures = Graph->GetNodesByType(ERigMapperFeatureType::WeightedSum);
229   Вызывает WsEntries->Reset(WsFeatures.Num())
230   Перебор — for (const FString& Feature : WsFeatures)
232     Вызывает WsEntries->Add(MakeShared<FString>(Feature))
235   Объявляет — TArray<TSharedPtr<FString>>* SdkEntries = GetChildrenNodes(ERigMapperFeatureType::SDK);
236   Объявляет — const TArray<FString>& SdkFeatures = Graph->GetNodesByType(ERigMapperFeatureType::SDK);
237   Вызывает SdkEntries->Reset(SdkFeatures.Num())
238   Перебор — for (const FString& Feature : SdkFeatures)
240     Вызывает SdkEntries->Add(MakeShared<FString>(Feature))
243   Объявляет — TArray<TSharedPtr<FString>>* OutputEntries = GetChildrenNodes(ERigMapperFeatureType::Output);
244   Объявляет — const TArray<FString>& Outputs = Graph->GetNodesByType(ERigMapperFeatureType::Output);
245   Вызывает OutputEntries->Reset(Outputs.Num())
246   Перебор — for (const FString& Feature : Outputs)
248     Вызывает OutputEntries->Add(MakeShared<FString>(Feature))
251   Объявляет — TArray<TSharedPtr<FString>>* NullOutputEntries = GetChildrenNodes(ERigMapperFeatureType::NullOutput);
252   Объявляет — const TArray<FString>& NullOutputs = Graph->GetNodesByType(ERigMapperFeatureType::NullOutput);
253   Вызывает NullOutputEntries->Reset(NullOutputs.Num())
254   Перебор — for (const FString& Feature : NullOutputs)
256     Вызывает NullOutputEntries->Add(MakeShared<FString>(Feature))
```

<a id="sym-215175"></a>

## SRigMapperDefinitionStructureView::HandleTreeNodesSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 261 · function

```
void SRigMapperDefinitionStructureView::HandleTreeNodesSelectionChanged(TSharedPtr<FString> Node,ESelectInfo::Type SelectInfo)
```

AST · строки 261–301

```
263 Объявляет — TArray<FString> SelectedInputs;
264 Объявляет — TArray<FString> SelectedFeatures;
265 Объявляет — TArray<FString> SelectedOutputs;
266 Объявляет — TArray<FString> SelectedNullOutputs;
268 Если (SelectInfo != ESelectInfo::Direct)
270   Объявляет — const TArray<TSharedPtr<FString>>& SelectedItems = TreeView->GetSelectedItems();
272   Объявляет — auto GetSelectedNodeNames = [&SelectedItems](const TArray<TSharedPtr<FString>>* PtrArray) { TArray<FString> SelectedNames; for (const TSharedPtr<FString>& Item : SelectedItems) { if (PtrArray->Contains(Item)) { SelectedNames.Add(*Item.Get()); } } return SelectedNames; };
286   Записывает в SelectedInputs значение GetSelectedNodeNames(GetChildrenNodes(ERigMapperFeatureType::Input))
288   Записывает в SelectedFeatures значение GetSelectedNodeNames(GetChildrenNodes(ERigMapperFeatureType::Multiply))
289   Вызывает SelectedFeatures.Append(GetSelectedNodeNames(GetChildrenNodes(ERigMapperFeatureType::MathOp)))
290   Вызывает SelectedFeatures.Append(GetSelectedNodeNames(GetChildrenNodes(ERigMapperFeatureType::WeightedSum)))
291   Вызывает SelectedFeatures.Append(GetSelectedNodeNames(GetChildrenNodes(ERigMapperFeatureType::SDK)))
293   Записывает в SelectedOutputs значение GetSelectedNodeNames(GetChildrenNodes(ERigMapperFeatureType::Output))
294   Записывает в SelectedNullOutputs значение GetSelectedNodeNames(GetChildrenNodes(ERigMapperFeatureType::NullOutput))
297 Если (OnSelectionChanged.IsBound())
299   Вызывает OnSelectionChanged.Execute(SelectInfo, SelectedInputs, SelectedFeatures, SelectedOutputs, SelectedNullOutputs)
```

<a id="sym-215176"></a>

## SRigMapperDefinitionStructureView::HandleTreeNodesSelectionChanged::__anon5cd203a70202

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 273 · function

```
SRigMapperDefinitionStructureView::HandleTreeNodesSelectionChanged::__anon5cd203a70202(const TArray<TSharedPtr<FString>>* PtrArray)
```

Лямбда AST · строки 273–284

```
272 Захват лямбды — [&SelectedItems]
274 Объявляет — TArray<FString> SelectedNames;
276 Перебор — for (const TSharedPtr<FString>& Item : SelectedItems)
278   Если (PtrArray->Contains(Item))
280     Вызывает SelectedNames.Add(*Item.Get())
283 Возвращает SelectedNames
```

<a id="sym-215177"></a>

## SRigMapperDefinitionStructureView::TransformElementToString

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 304 · function

```
void SRigMapperDefinitionStructureView::TransformElementToString(TSharedPtr<FString> String,TArray<FString> & Strings)
```

AST · строки 304–310

```
306 Если (String.IsValid())
308   Записывает в Strings значение { *String.Get() }
```

<a id="sym-215178"></a>

## SRigMapperDefinitionStructureView::OnFilterTextChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 312 · function

```
void SRigMapperDefinitionStructureView::OnFilterTextChanged(const FText & Text)
```

AST · строки 312–319

```
314 Вызывает SearchBoxFilter->SetRawFilterText(Text)
316 Вызывает FilteredRootNodes.Reset()
317 Вызывает FilterNodes(RootNodes, FilteredRootNodes)
318 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-215179"></a>

## SRigMapperDefinitionStructureView::FilterNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 321 · function

```
void SRigMapperDefinitionStructureView::FilterNodes(const TArray<TSharedPtr<FString>> & ParentNodes,TArray<TSharedPtr<FString>> & FilteredNodes)
```

AST · строки 321–350

```
323 Перебор — for (TSharedPtr<FString> ParentNode : ParentNodes)
325   Объявляет — bool ChildPassedFilter = false;
327   Если (ParentNode.IsValid() && ParentsAndChildrenNodes.Contains(ParentNode))
329     Объявляет — const TArray<TSharedPtr<FString>>& Children = ParentsAndChildrenNodes[ParentNode];
331     Если (!SearchBoxFilter->GetRawFilterText().IsEmpty())
333       Записывает в ChildPassedFilter значение Children.ContainsByPredicate([this](const TSharedPtr<FString>& InItem) { return SearchBoxFilter->PassesFilter(InItem); })
339     Если (ChildPassedFilter)
341       Вызывает FilteredNodes.AddUnique(ParentNode)
342       Вызывает TreeView->SetItemExpansion(ParentNode, true)
345   Если (!ChildPassedFilter && SearchBoxFilter->PassesFilter(ParentNode))
347     Вызывает FilteredNodes.Add(ParentNode)
```

<a id="sym-215180"></a>

## SRigMapperDefinitionStructureView::FilterNodes::__anon5cd203a70302

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 334 · function

```
SRigMapperDefinitionStructureView::FilterNodes::__anon5cd203a70302(const TSharedPtr<FString>& InItem)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this]
335 Возвращает SearchBoxFilter->PassesFilter(InItem)
```

<a id="sym-215181"></a>

## SRigMapperDefinitionStructureView::OnGenerateTreeRow

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 352 · function

```
TSharedRef<ITableRow> SRigMapperDefinitionStructureView::OnGenerateTreeRow(TSharedPtr<FString> NodeName,const TSharedRef<STableViewBase> & TableViewBase)
```

AST · строки 352–361

```
354 Возвращает SNew(STableRow<TSharedPtr<FString>>, TableViewBase) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) .Padding(4) [ SNew(STextBlock) .Text(FText::FromString(*NodeName.Get())) ]
```

<a id="sym-215182"></a>

## SRigMapperDefinitionStructureView::OnGetTreeNodeChildren

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.cpp, строка 363 · function

```
void SRigMapperDefinitionStructureView::OnGetTreeNodeChildren(TSharedPtr<FString> NodeName,TArray<TSharedPtr<FString>> & Children)
```

AST · строки 363–372

```
365 Если (NodeName.IsValid() && ParentsAndChildrenNodes.Contains(NodeName))
367   Объявляет — const TArray<TSharedPtr<FString>>& UnfilteredChildren = ParentsAndChildrenNodes[NodeName];
369   Вызывает Children.Reset(UnfilteredChildren.Num())
370   Вызывает FilterNodes(UnfilteredChildren, Children)
```

<a id="sym-215183"></a>

## SRigMapperDefinitionStructureView::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 22 · function

```
SRigMapperDefinitionStructureView::SLATE_BEGIN_ARGS(SRigMapperDefinitionStructureView)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-215184"></a>

## SRigMapperDefinitionStructureView::DECLARE_DELEGATE_FiveParams

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 28 · prototype

```
SLATE_END_ARGS () SRigMapperDefinitionStructureView::DECLARE_DELEGATE_FiveParams(FOnSelectionChanged,ESelectInfo::Type,TArray<FString>,TArray<FString>,TArray<FString>,TArray<FString>)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,ESelectInfo::Type,TArray<FString>,TArray<FString>,TArray<FString>,TArray<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-215185"></a>

## SRigMapperDefinitionStructureView::Construct

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 31 · prototype

```
UE_API void SRigMapperDefinitionStructureView::Construct(const FArguments & InArgs,URigMapperDefinitionEditorGraph * InGraph)
```

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-215186"></a>

## SRigMapperDefinitionStructureView::SelectNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 33 · prototype

```
UE_API bool SRigMapperDefinitionStructureView::SelectNode(const FString & NodeName,ERigMapperFeatureType NodeType,bool bSelected)
```

[Разбор связанной реализации](symbols-0216.md#sym-215167)

<a id="sym-215187"></a>

## SRigMapperDefinitionStructureView::RebuildTree

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 34 · prototype

```
UE_API void SRigMapperDefinitionStructureView::RebuildTree()
```

[Разбор связанной реализации](symbols-0216.md#sym-215169)

<a id="sym-215188"></a>

## SRigMapperDefinitionStructureView::ClearSelection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 35 · prototype

```
UE_API void SRigMapperDefinitionStructureView::ClearSelection() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215170)

<a id="sym-215189"></a>

## SRigMapperDefinitionStructureView::IsNodeOrChildSelected

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 36 · prototype

```
UE_API bool SRigMapperDefinitionStructureView::IsNodeOrChildSelected(ERigMapperFeatureType NodeType,int32 ArrayIndex) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215171)

<a id="sym-215190"></a>

## SRigMapperDefinitionStructureView::IsSelectionEmpty

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 37 · prototype

```
UE_API bool SRigMapperDefinitionStructureView::IsSelectionEmpty() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215172)

<a id="sym-215191"></a>

## SRigMapperDefinitionStructureView::GenerateParentNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 43 · prototype

```
UE_API void SRigMapperDefinitionStructureView::GenerateParentNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215173)

<a id="sym-215192"></a>

## SRigMapperDefinitionStructureView::GenerateChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 44 · prototype

```
UE_API void SRigMapperDefinitionStructureView::GenerateChildrenNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215174)

<a id="sym-215193"></a>

## SRigMapperDefinitionStructureView::HandleTreeNodesSelectionChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 45 · prototype

```
UE_API void SRigMapperDefinitionStructureView::HandleTreeNodesSelectionChanged(TSharedPtr<FString> Node,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0216.md#sym-215175)

<a id="sym-215194"></a>

## SRigMapperDefinitionStructureView::TransformElementToString

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 46 · prototype

```
UE_API void SRigMapperDefinitionStructureView::TransformElementToString(TSharedPtr<FString> String,TArray<FString> & Strings)
```

[Разбор связанной реализации](symbols-0216.md#sym-215177)

<a id="sym-215195"></a>

## SRigMapperDefinitionStructureView::OnFilterTextChanged

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 47 · prototype

```
UE_API void SRigMapperDefinitionStructureView::OnFilterTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0216.md#sym-215178)

<a id="sym-215196"></a>

## SRigMapperDefinitionStructureView::FilterNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 48 · prototype

```
UE_API void SRigMapperDefinitionStructureView::FilterNodes(const TArray<TSharedPtr<FString>> & ParentNodes,TArray<TSharedPtr<FString>> & FilteredNodes)
```

[Разбор связанной реализации](symbols-0216.md#sym-215179)

<a id="sym-215197"></a>

## SRigMapperDefinitionStructureView::OnGenerateTreeRow

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 50 · prototype

```
UE_API TSharedRef<ITableRow> SRigMapperDefinitionStructureView::OnGenerateTreeRow(TSharedPtr<FString> NodeName,const TSharedRef<STableViewBase> & TableViewBase)
```

[Разбор связанной реализации](symbols-0216.md#sym-215181)

<a id="sym-215198"></a>

## SRigMapperDefinitionStructureView::OnGetTreeNodeChildren

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 51 · prototype

```
UE_API void SRigMapperDefinitionStructureView::OnGetTreeNodeChildren(TSharedPtr<FString> NodeName,TArray<TSharedPtr<FString>> & Children)
```

[Разбор связанной реализации](symbols-0216.md#sym-215182)

<a id="sym-215199"></a>

## SRigMapperDefinitionStructureView::GetParentAndChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 53 · prototype

```
UE_API TSharedPtr<FString> SRigMapperDefinitionStructureView::GetParentAndChildrenNodes(ERigMapperFeatureType NodeType,TArray<TSharedPtr<FString>> & OutChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-215200"></a>

## SRigMapperDefinitionStructureView::GetChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 54 · prototype

```
UE_API TArray<TSharedPtr<FString>> * SRigMapperDefinitionStructureView::GetChildrenNodes(ERigMapperFeatureType NodeType)
```

[Разбор связанной реализации](symbols-0216.md#sym-215165)

<a id="sym-215201"></a>

## SRigMapperDefinitionStructureView::GetChildrenNodes

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperDefinitionStructureView.h, строка 55 · prototype

```
UE_API const TArray<TSharedPtr<FString>> * SRigMapperDefinitionStructureView::GetChildrenNodes(ERigMapperFeatureType NodeType) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215166)

<a id="sym-215202"></a>

## SRigMapperValidationBanner::Construct

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 16 · function

```
void SRigMapperValidationBanner::Construct(const FArguments & InArgs)
```

AST · строки 16–139

```
18 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(this, &SRigMapperValidationBanner::GetBannerColor) .Padding(FMargin(10.f, 6.f)) .Visibility(this, &SRigMapperValidationBanner::GetBannerVisibility) [ SNew(SVerticalBox) // Summary row + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Status icon + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SImage) .Image(this, &SRigMapperValidationBanner::GetStatusIcon) ] // Summary text + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SRigMapperValidationBanner::GetSummaryText) .TextStyle(FAppStyle::Get(), "NormalText") .ColorAndOpacity(FSlateColor(FLinearColor::White)) ] // Expand/collapse details button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SRigMapperValidationBanner::OnToggleDetailClicked) .Visibility(this, &SRigMapperValidationBanner::GetShowLogVisibility) .ToolTipText(LOCTEXT("ToggleDetailsTooltip", "Show/hide details")) [ SNew(STextBlock) .Text(LOCTEXT("DetailsLabel", "Details")) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(FSlateColor(FLinearColor::White)) ] ] // Open Message Log button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SRigMapperValidationBanner::OnShowLogClicked) .Visibility(this, &SRigMapperValidationBanner::GetShowLogVisibility) .ToolTipText(LOCTEXT("ShowLogTooltip", "Open Message Log")) [ SNew(STextBlock) .Text(LOCTEXT("ShowLogLabel", "Show Log")) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(FSlateColor(FLinearColor::White)) ] ] // Dismiss button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SRigMapperValidationBanner::OnDismissClicked) .ToolTipText(LOCTEXT("DismissTooltip", "Dismiss")) [ SNew(STextBlock) .Text(FText::FromString(TEXT("\u00D7"))) .TextStyle(FAppStyle::Get(), "NormalText") .ColorAndOpacity(FSlateColor(FLinearColor::White)) ] ] ] // Detail list (expandable) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBox) .MaxDesiredHeight(150.f) .Visibility(this, &SRigMapperValidationBanner::GetDetailVisibility) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.DarkGroupBorder")) .Padding(FMargin(6.f, 4.f)) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(STextBlock) .Text(this, &SRigMapperValidationBanner::GetDetailText) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(FSlateColor(FLinearColor::White * 0.85f)) .AutoWrapText(true) ] ] ] ] ] ]
```

<a id="sym-215203"></a>

## SRigMapperValidationBanner::SetValidationResult

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 141 · function

```
void SRigMapperValidationBanner::SetValidationResult(const FRigMapperValidationContext & InContext)
```

AST · строки 141–158

```
143 Записывает в CachedContext значение InContext
144 Записывает в bDetailExpanded значение false
146 Если (InContext.HasErrors())
148   Записывает в State значение ERigMapperValidationBannerState::Error
150 Иначе
150   Если (InContext.HasWarnings())
152     Записывает в State значение ERigMapperValidationBannerState::Warning
154   Иначе
156     Записывает в State значение ERigMapperValidationBannerState::Success
```

<a id="sym-215204"></a>

## SRigMapperValidationBanner::Clear

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 160 · function

```
void SRigMapperValidationBanner::Clear()
```

AST · строки 160–165

```
162 Записывает в State значение ERigMapperValidationBannerState::Hidden
163 Записывает в CachedContext значение FRigMapperValidationContext()
164 Записывает в bDetailExpanded значение false
```

<a id="sym-215205"></a>

## SRigMapperValidationBanner::GetBannerVisibility

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 167 · function

```
EVisibility SRigMapperValidationBanner::GetBannerVisibility() const
```

AST · строки 167–170

```
169 Возвращает State == ERigMapperValidationBannerState::Hidden ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-215206"></a>

## SRigMapperValidationBanner::GetBannerColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 172 · function

```
FSlateColor SRigMapperValidationBanner::GetBannerColor() const
```

AST · строки 172–185

```
174 Выбор ветви — switch (State)
176   Ветка ERigMapperValidationBannerState::Success
177     Возвращает FSlateColor(FLinearColor(0.05f, 0.35f, 0.1f, 1.0f))
178   Ветка ERigMapperValidationBannerState::Warning
179     Возвращает FSlateColor(FLinearColor(0.55f, 0.42f, 0.0f, 1.0f))
180   Ветка ERigMapperValidationBannerState::Error
181     Возвращает FSlateColor(FLinearColor(0.55f, 0.1f, 0.1f, 1.0f))
182   Ветка default
183     Возвращает FSlateColor(FLinearColor::Transparent)
```

<a id="sym-215207"></a>

## SRigMapperValidationBanner::GetStatusIcon

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 187 · function

```
const FSlateBrush * SRigMapperValidationBanner::GetStatusIcon() const
```

AST · строки 187–200

```
189 Выбор ветви — switch (State)
191   Ветка ERigMapperValidationBannerState::Success
192     Возвращает FAppStyle::GetBrush("Icons.SuccessWithColor")
193   Ветка ERigMapperValidationBannerState::Warning
194     Возвращает FAppStyle::GetBrush("Icons.WarningWithColor")
195   Ветка ERigMapperValidationBannerState::Error
196     Возвращает FAppStyle::GetBrush("Icons.ErrorWithColor")
197   Ветка default
198     Возвращает nullptr
```

<a id="sym-215208"></a>

## SRigMapperValidationBanner::GetSummaryText

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 202 · function

```
FText SRigMapperValidationBanner::GetSummaryText() const
```

AST · строки 202–232

```
204 Объявляет — const int32 ErrorCount = CachedContext.GetErrorCount();
205 Объявляет — const int32 WarningCount = CachedContext.GetWarningCount();
207 Выбор ветви — switch (State)
209   Ветка ERigMapperValidationBannerState::Success
210     Возвращает LOCTEXT("ValidationSuccess", "Definition is valid")
212   Ветка ERigMapperValidationBannerState::Warning
213     Возвращает FText::Format( LOCTEXT("ValidationWarning", "Definition is valid with {0} warning(s)"), FText::AsNumber(WarningCount))
217   Ветка ERigMapperValidationBannerState::Error
218     Если (WarningCount > 0)
220       Возвращает FText::Format( LOCTEXT("ValidationErrorWithWarnings", "Validation failed \u2014 {0} error(s), {1} warning(s)"), FText::AsNumber(ErrorCount), FText::AsNumber(WarningCount))
225     Возвращает FText::Format( LOCTEXT("ValidationError", "Validation failed \u2014 {0} error(s)"), FText::AsNumber(ErrorCount))
229   Ветка default
230     Возвращает FText::GetEmpty()
```

<a id="sym-215209"></a>

## SRigMapperValidationBanner::GetDetailText

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 234 · function

```
FText SRigMapperValidationBanner::GetDetailText() const
```

AST · строки 234–254

```
236 Если (CachedContext.Messages.IsEmpty())
238   Возвращает FText::GetEmpty()
241 Объявляет — FString Combined;
242 Цикл — for (int32 Index = 0; Index < CachedContext.Messages.Num(); ++Index)
244   Объявляет — const FRigMapperValidationMessage& Msg = CachedContext.Messages[Index];
245   Объявляет — const TCHAR* Prefix = (Msg.Severity == ERigMapperValidationSeverity::Error) ? TEXT("[Error]") : TEXT("[Warning]");
247   Если (Index > 0)
249     Обновляет Combined операцией += с TEXT("\n")
251   Обновляет Combined операцией += с FString::Printf(TEXT("%s %s"), Prefix, *Msg.Message)
253 Возвращает FText::FromString(Combined)
```

<a id="sym-215210"></a>

## SRigMapperValidationBanner::GetDetailVisibility

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 256 · function

```
EVisibility SRigMapperValidationBanner::GetDetailVisibility() const
```

AST · строки 256–259

```
258 Возвращает bDetailExpanded && CachedContext.Messages.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-215211"></a>

## SRigMapperValidationBanner::GetShowLogVisibility

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 261 · function

```
EVisibility SRigMapperValidationBanner::GetShowLogVisibility() const
```

AST · строки 261–264

```
263 Возвращает CachedContext.Messages.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-215212"></a>

## SRigMapperValidationBanner::OnDismissClicked

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 266 · function

```
FReply SRigMapperValidationBanner::OnDismissClicked()
```

AST · строки 266–270

```
268 Вызывает Clear()
269 Возвращает FReply::Handled()
```

<a id="sym-215213"></a>

## SRigMapperValidationBanner::OnShowLogClicked

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 272 · function

```
FReply SRigMapperValidationBanner::OnShowLogClicked()
```

AST · строки 272–288

```
274 Объявляет — FMessageLog MessageLog("RigMapperEditor");
275 Перебор — for (const FRigMapperValidationMessage& Msg : CachedContext.Messages)
277   Если (Msg.Severity == ERigMapperValidationSeverity::Error)
279     Вызывает MessageLog.Error(FText::FromString(Msg.Message))
281   Иначе
283     Вызывает MessageLog.Warning(FText::FromString(Msg.Message))
286 Вызывает MessageLog.Open()
287 Возвращает FReply::Handled()
```

<a id="sym-215214"></a>

## SRigMapperValidationBanner::OnToggleDetailClicked

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.cpp, строка 290 · function

```
FReply SRigMapperValidationBanner::OnToggleDetailClicked()
```

AST · строки 290–294

```
292 Записывает в bDetailExpanded значение !bDetailExpanded
293 Возвращает FReply::Handled()
```

<a id="sym-215215"></a>

## SRigMapperValidationBanner::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 20 · function

```
SRigMapperValidationBanner::SLATE_BEGIN_ARGS(SRigMapperValidationBanner)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-215216"></a>

## SRigMapperValidationBanner::SLATE_END_ARGS

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 21 · prototype

```
SRigMapperValidationBanner::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-215217"></a>

## SRigMapperValidationBanner::SetValidationResult

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 25 · prototype

```
void SRigMapperValidationBanner::SetValidationResult(const FRigMapperValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0216.md#sym-215203)

<a id="sym-215218"></a>

## SRigMapperValidationBanner::Clear

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 26 · prototype

```
void SRigMapperValidationBanner::Clear()
```

[Разбор связанной реализации](symbols-0216.md#sym-215204)

<a id="sym-215219"></a>

## SRigMapperValidationBanner::GetBannerVisibility

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 29 · prototype

```
EVisibility SRigMapperValidationBanner::GetBannerVisibility() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215205)

<a id="sym-215220"></a>

## SRigMapperValidationBanner::GetBannerColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 30 · prototype

```
FSlateColor SRigMapperValidationBanner::GetBannerColor() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215206)

<a id="sym-215221"></a>

## SRigMapperValidationBanner::GetStatusIcon

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 31 · prototype

```
const FSlateBrush * SRigMapperValidationBanner::GetStatusIcon() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215207)

<a id="sym-215222"></a>

## SRigMapperValidationBanner::GetSummaryText

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 32 · prototype

```
FText SRigMapperValidationBanner::GetSummaryText() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215208)

<a id="sym-215223"></a>

## SRigMapperValidationBanner::GetDetailText

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 33 · prototype

```
FText SRigMapperValidationBanner::GetDetailText() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215209)

<a id="sym-215224"></a>

## SRigMapperValidationBanner::GetDetailVisibility

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 34 · prototype

```
EVisibility SRigMapperValidationBanner::GetDetailVisibility() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215210)

<a id="sym-215225"></a>

## SRigMapperValidationBanner::GetShowLogVisibility

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 35 · prototype

```
EVisibility SRigMapperValidationBanner::GetShowLogVisibility() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215211)

<a id="sym-215226"></a>

## SRigMapperValidationBanner::OnDismissClicked

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 37 · prototype

```
FReply SRigMapperValidationBanner::OnDismissClicked()
```

[Разбор связанной реализации](symbols-0216.md#sym-215212)

<a id="sym-215227"></a>

## SRigMapperValidationBanner::OnShowLogClicked

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 38 · prototype

```
FReply SRigMapperValidationBanner::OnShowLogClicked()
```

[Разбор связанной реализации](symbols-0216.md#sym-215213)

<a id="sym-215228"></a>

## SRigMapperValidationBanner::OnToggleDetailClicked

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperGraph/SRigMapperValidationBanner.h, строка 39 · prototype

```
FReply SRigMapperValidationBanner::OnToggleDetailClicked()
```

[Разбор связанной реализации](symbols-0216.md#sym-215214)

<a id="sym-215229"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetSupportedClass

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.cpp, строка 9 · function

```
UClass * FRigMapperLinkedDefinitionsAssetTypeActions::GetSupportedClass() const
```

Возвращает результат URigMapperLinkedDefinitions::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает URigMapperLinkedDefinitions::StaticClass()
```

<a id="sym-215230"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.cpp, строка 14 · function

```
FText FRigMapperLinkedDefinitionsAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "FRigMapperDefinitionAssetTypeActionsName", "Rig Mapper Linked Definitions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("FRigMapperDefinitionAssetTypeActionsName", "Rig Mapper Linked Definitions")
```

<a id="sym-215231"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetTypeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.cpp, строка 19 · function

```
FColor FRigMapperLinkedDefinitionsAssetTypeActions::GetTypeColor() const
```

AST · строки 19–22

```
21 Возвращает FColor::Yellow
```

<a id="sym-215232"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetCategories

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.cpp, строка 24 · function

```
uint32 FRigMapperLinkedDefinitionsAssetTypeActions::GetCategories()
```

AST · строки 24–27

```
26 Возвращает EAssetTypeCategories::Animation
```

<a id="sym-215233"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetSupportedClass

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.h, строка 16 · prototype

```
UE_API UClass * FRigMapperLinkedDefinitionsAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215229)

<a id="sym-215234"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetName

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.h, строка 17 · prototype

```
UE_API FText FRigMapperLinkedDefinitionsAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215230)

<a id="sym-215235"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetTypeColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.h, строка 18 · prototype

```
UE_API FColor FRigMapperLinkedDefinitionsAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215231)

<a id="sym-215236"></a>

## FRigMapperLinkedDefinitionsAssetTypeActions::GetCategories

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Private/RigMapperLinkedDefinitionsAssetTypeActions.h, строка 19 · prototype

```
UE_API uint32 FRigMapperLinkedDefinitionsAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0216.md#sym-215232)

<a id="sym-215237"></a>

## UAnimGraphNode_RigMapper::GetNodeTitle

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 27 · prototype

```
UE_API FText UAnimGraphNode_RigMapper::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214738)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-215238"></a>

## UAnimGraphNode_RigMapper::GetTooltipText

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 28 · prototype

```
UE_API FText UAnimGraphNode_RigMapper::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214739)

<a id="sym-215239"></a>

## UAnimGraphNode_RigMapper::GetMenuCategory

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 29 · prototype

```
UE_API FText UAnimGraphNode_RigMapper::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214740)

<a id="sym-215240"></a>

## UAnimGraphNode_RigMapper::GetNodeBodyTintColor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 30 · prototype

```
UE_API FLinearColor UAnimGraphNode_RigMapper::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214741)

<a id="sym-215241"></a>

## UAnimGraphNode_RigMapper::ValidateAnimNodeDuringCompilation

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 34 · prototype

```
UE_API void UAnimGraphNode_RigMapper::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0215.md#sym-214742)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-215242"></a>

## UAnimGraphNode_RigMapper::GetEditorMode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 35 · prototype

```
UE_API FEditorModeID UAnimGraphNode_RigMapper::GetEditorMode() const
```

[Разбор связанной реализации](symbols-0215.md#sym-214743)

<a id="sym-215243"></a>

## UAnimGraphNode_RigMapper::SupportsAssetClass

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 36 · prototype

```
UE_API EAnimAssetHandlerType UAnimGraphNode_RigMapper::SupportsAssetClass(const UClass * AssetClass) const
```

[Разбор связанной реализации](symbols-0215.md#sym-214744)

<a id="sym-215244"></a>

## UAnimGraphNode_RigMapper::CopyNodeDataToPreviewNode

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 37 · prototype

```
UE_API void UAnimGraphNode_RigMapper::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

[Разбор связанной реализации](symbols-0215.md#sym-214745)

<a id="sym-215245"></a>

## UAnimGraphNode_RigMapper::PostEditChangeProperty

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/AnimGraphNode_RigMapper.h, строка 38 · prototype

```
UE_API void UAnimGraphNode_RigMapper::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0215.md#sym-214746)

<a id="sym-215246"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigMapperEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-215247"></a>

## URigMapperEditorSubsystem::ConvertCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 39 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertCsv(const FFilePath & InputFile,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles=false)
```

[Разбор связанной реализации](symbols-0215.md#sym-214854)

Комментарий исходника

```
Remap a CSV file using the given definitions, and optionally outputting separate files for each definition's output
The following header is expected at the first line of the CSV file: curve_name, frame_number, value
```

<a id="sym-215248"></a>

## URigMapperEditorSubsystem::ConvertCsvToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 47 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertCsvToAnimSequence(const FFilePath & InputFile,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214862)

Комментарий исходника

```
Import a CSV file to an existing anim sequence, remapping it using the given definitions
The following header is expected at the first line of the CSV file: curve_name, frame_number, value
The target sequence rate will be unchanged (see SetAnimSequenceRate if required)
```

<a id="sym-215249"></a>

## URigMapperEditorSubsystem::ConvertCsvToAnimSequenceNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 54 · prototype

```
UE_API UAnimSequence * URigMapperEditorSubsystem::ConvertCsvToAnimSequenceNew(const FFilePath & InputFile,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FFrameRate & FrameRate,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214863)

Комментарий исходника

```
Import a CSV file to a new anim sequence asset, remapping it using the given definitions
The following header is expected at the first line of the CSV file: curve_name, frame_number, value
```

<a id="sym-215250"></a>

## URigMapperEditorSubsystem::ConvertCsvToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 63 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertCsvToControlRigSection(const FFilePath & InputFile,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214875)

Комментарий исходника

```
Import a CSV file to the given control rig section, remapping it using the given definitions
The following header is expected at the first line of the CSV file: curve_name, frame_number, value
Control Rig transform/vector2d/float channels are currently supported
The target sequence rate will be unchanged
```

<a id="sym-215251"></a>

## URigMapperEditorSubsystem::ConvertCsvToControlRigSectionNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 71 · prototype

```
UE_API UMovieSceneControlRigParameterSection * URigMapperEditorSubsystem::ConvertCsvToControlRigSectionNew(const FFilePath & InputFile,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FFrameRate & FrameRate,const TSubclassOf<UControlRig> & ControlRigClass,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214876)

Комментарий исходника

```
Import a CSV file to a control rig section in a new Level Sqeuence, remapping it using the given definitions
The following header is expected at the first line of the CSV file: curve_name, frame_number, value
Control Rig transform/vector2d/float channels are currently supported
```

<a id="sym-215252"></a>

## URigMapperEditorSubsystem::ConvertAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 78 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertAnimSequence(const UAnimSequence * Source,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214860)

Комментарий исходника

```
Remap an anim sequence to another existing one, remapping it using the given definitions
The target sequence rate will be unchanged (see SetAnimSequenceRate if required)
```

<a id="sym-215253"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 84 · prototype

```
UE_API UAnimSequence * URigMapperEditorSubsystem::ConvertAnimSequenceNew(const UAnimSequence * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214861)

Комментарий исходника

```
Remap an anim sequence to a new one, remapping it using the given definitions
```

<a id="sym-215254"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 90 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertAnimSequenceToCsv(const UAnimSequence * Source,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles=false)
```

[Разбор связанной реализации](symbols-0215.md#sym-214864)

Комментарий исходника

```
Export a CSV file from an anim sequence, remapping it using the given definitions
```

<a id="sym-215255"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 98 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSection(const UAnimSequence * Source,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214865)

Комментарий исходника

```
Convert an AnimSequence to an existing Control Rig section, remapping it using the given definitions
Control Rig transform/vector2d/float channels are currently supported
The target sequence rate will be unchanged
```

<a id="sym-215256"></a>

## URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSectionNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 105 · prototype

```
UE_API UMovieSceneControlRigParameterSection * URigMapperEditorSubsystem::ConvertAnimSequenceToControlRigSectionNew(const UAnimSequence * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const TSubclassOf<UControlRig> & ControlRigClass,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214866)

Комментарий исходника

```
Convert an AnimSequence to a Control Rig section in a new Level Sequence, remapping it using the given definitions
Control Rig transform/vector2d/float channels are currently supported
```

<a id="sym-215257"></a>

## URigMapperEditorSubsystem::ConvertControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 113 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertControlRigSection(const UMovieSceneControlRigParameterSection * Source,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214873)

Комментарий исходника

```
Convert a Control Rig section to another existing one, remapping it using the given definitions
Control Rig transform/vector2d/float channels are currently supported
The target sequence rate will be unchanged
```

<a id="sym-215258"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 120 · prototype

```
UE_API UMovieSceneControlRigParameterSection * URigMapperEditorSubsystem::ConvertControlRigSectionNew(const UMovieSceneControlRigParameterSection * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const TSubclassOf<UControlRig> & ControlRigClass,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214874)

Комментарий исходника

```
Convert a Control Rig section to a section in a new Level Sequence, remapping it using the given definitions
Control Rig transform/vector2d/float channels are currently supported
```

<a id="sym-215259"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 126 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertControlRigSectionToCsv(const UMovieSceneControlRigParameterSection * Source,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles=false)
```

[Разбор связанной реализации](symbols-0215.md#sym-214877)

Комментарий исходника

```
Export a CSV file from a Control Rig Section, remapping it using the given definitions
```

<a id="sym-215260"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 133 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequence(const UMovieSceneControlRigParameterSection * Source,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214878)

Комментарий исходника

```
Convert a Control Rig section to an existing AnimSequence, remapping it using the given definitions
The target sequence rate will be unchanged
```

<a id="sym-215261"></a>

## URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequenceNew

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 139 · prototype

```
UE_API UAnimSequence * URigMapperEditorSubsystem::ConvertControlRigSectionToAnimSequenceNew(const UMovieSceneControlRigParameterSection * Source,USkeletalMesh * TargetMesh,const TArray<URigMapperDefinition * > & Definitions,const FDirectoryPath & NewAssetPath,const FName NewAssetName)
```

[Разбор связанной реализации](symbols-0215.md#sym-214879)

Комментарий исходника

```
Convert a Control Rig section to a new AnimSequence asset, remapping it using the given definitions
```

<a id="sym-215262"></a>

## URigMapperEditorSubsystem::GetSequenceFromSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 142 · prototype

```
UE_API ULevelSequence * URigMapperEditorSubsystem::GetSequenceFromSection(const UMovieSceneControlRigParameterSection * Section)
```

[Разбор связанной реализации](symbols-0215.md#sym-214848)

<a id="sym-215263"></a>

## URigMapperEditorSubsystem::GetSectionsFromSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 145 · prototype

```
UE_API TArray<UMovieSceneControlRigParameterSection * > URigMapperEditorSubsystem::GetSectionsFromSequence(ULevelSequence * Sequence)
```

[Разбор связанной реализации](symbols-0215.md#sym-214849)

<a id="sym-215264"></a>

## URigMapperEditorSubsystem::GetAnimSequenceRate

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 148 · prototype

```
UE_API FFrameRate URigMapperEditorSubsystem::GetAnimSequenceRate(const UAnimSequence * AnimSequence)
```

[Разбор связанной реализации](symbols-0215.md#sym-214850)

<a id="sym-215265"></a>

## URigMapperEditorSubsystem::SetAnimSequenceRate

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 151 · prototype

```
UE_API void URigMapperEditorSubsystem::SetAnimSequenceRate(UAnimSequence * AnimSequence,FFrameRate FrameRate,bool bSetImportProperties)
```

[Разбор связанной реализации](symbols-0215.md#sym-214851)

<a id="sym-215266"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 157 · prototype

```
UE_API bool URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence(const UAnimSequence * InSource,const USkeleton * InSourceSkeleton,TArray<FName> & OutCurveNames,TArray<FFrameTime> & OutFrameTimes,FFrameValues & OutCurveValuesPerFrame,TArray<int32> & OutCurveFlags,TArray<FLinearColor> & OutCurveColors)
```

[Разбор связанной реализации](symbols-0215.md#sym-214858)

Комментарий исходника

```
Load curve values from animation sequence (not blueprint callable)
```

<a id="sym-215267"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 163 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertCurveValuesToCsv(TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,const FFilePath & OutputFile,const TArray<URigMapperDefinition * > & Definitions,bool bOutputIntermediateCsvFiles)
```

[Разбор связанной реализации](symbols-0215.md#sym-214852)

<a id="sym-215268"></a>

## URigMapperEditorSubsystem::WriteCurveValuesToCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 165 · prototype

```
UE_API bool URigMapperEditorSubsystem::WriteCurveValuesToCsv(const FFilePath & OutputFile,const TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,const FFrameValues & CurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0215.md#sym-214881)

<a id="sym-215269"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromCsv

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 167 · prototype

```
UE_API bool URigMapperEditorSubsystem::LoadCurveValuesFromCsv(const FFilePath & InputFile,TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0215.md#sym-214880)

<a id="sym-215270"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 169 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertCurveValuesToAnimSequence(TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,UAnimSequence * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214855)

<a id="sym-215271"></a>

## URigMapperEditorSubsystem::AddCurveValuesToAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 171 · prototype

```
UE_API bool URigMapperEditorSubsystem::AddCurveValuesToAnimSequence(UAnimSequence * Target,const TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,const FFrameValues & CurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0215.md#sym-214857)

<a id="sym-215272"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 173 · prototype

```
UE_API bool URigMapperEditorSubsystem::LoadCurveValuesFromAnimSequence(const UAnimSequence * Source,TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0215.md#sym-214859)

<a id="sym-215273"></a>

## URigMapperEditorSubsystem::ConvertCurveValuesToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 175 · prototype

```
UE_API bool URigMapperEditorSubsystem::ConvertCurveValuesToControlRigSection(TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,UMovieSceneControlRigParameterSection * Target,const TArray<URigMapperDefinition * > & Definitions)
```

[Разбор связанной реализации](symbols-0215.md#sym-214867)

<a id="sym-215274"></a>

## URigMapperEditorSubsystem::AddCurveValuesToControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 177 · prototype

```
UE_API bool URigMapperEditorSubsystem::AddCurveValuesToControlRigSection(UMovieSceneControlRigParameterSection * Target,const TArray<FString> & CurveNames,const TArray<FFrameTime> & FrameTimes,const FFrameValues & CurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0215.md#sym-214870)

<a id="sym-215275"></a>

## URigMapperEditorSubsystem::LoadCurveValuesFromControlRigSection

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 179 · prototype

```
UE_API bool URigMapperEditorSubsystem::LoadCurveValuesFromControlRigSection(const UMovieSceneControlRigParameterSection * Source,TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame,const TArray<FString> & InputNames)
```

[Разбор связанной реализации](symbols-0215.md#sym-214872)

<a id="sym-215276"></a>

## URigMapperEditorSubsystem::BakeSparseKeys

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 181 · prototype

```
UE_API bool URigMapperEditorSubsystem::BakeSparseKeys(const FFramePoses & Poses,const TArray<FString> & CurveNames,TArray<FFrameTime> & FrameTimes,FFrameValues & CurveValuesPerFrame)
```

[Разбор связанной реализации](symbols-0215.md#sym-214882)

<a id="sym-215277"></a>

## URigMapperEditorSubsystem::SparseBakeCurve

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/Public/RigMapperEditorSubsystem.h, строка 183 · prototype

```
UE_API void URigMapperEditorSubsystem::SparseBakeCurve(const FString & CurveName,int32 CurveIndex,float CurveValue,FFrameValues & CurveValuesPerFrame,const TArray<FFrameTime> & FrameTimesInOrder,int32 FrameIndex,const FFramePoses & Poses,const TArray<FFrameTime> & FrameTimes,const int32 ActualFrameIndex)
```

[Разбор связанной реализации](symbols-0215.md#sym-214883)

<a id="sym-215278"></a>

## MakeCurveColor

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 15 · function

```
FLinearColor MakeCurveColor(const FName & InCurveName)
```

AST · строки 15–21

```
18 Объявляет — FRandomStream Stream(GetTypeHash(InCurveName));
19 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
20 Возвращает FLinearColor::MakeFromHSV8(Hue, 196, 196)
```

<a id="sym-215279"></a>

## FRigMapperOpHelper::ProcessAnimSequenceCurves

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 23 · function

```
void FRigMapperOpHelper::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues,bool bCopyAllSourceCurves) const
```

AST · строки 23–88

```
31 Объявляет — FRigMapperProcessor RigMapperProcessorTemp = RigMapperProcessor;
32 Объявляет — TSet<FName> OutputNames;
34 Если (RigMapperProcessorTemp.IsValid())
36   Вызывает RigMapperProcessorTemp.EvaluateFrames(InCurveMetaData.Names, InCurveFrameValues, OutCurveMetaData.Names, OutCurveFrameValues)
37   Вызывает OutCurveMetaData.Flags.Init(4, OutCurveMetaData.Names.Num())
38   Вызывает OutCurveMetaData.Colors.SetNum(OutCurveMetaData.Names.Num())
39   Цикл — for (int32 Curve = 0; Curve < OutCurveMetaData.Names.Num(); ++Curve)
41     Записывает в OutCurveMetaData.Colors[Curve] значение MakeCurveColor(OutCurveMetaData.Names[Curve])
42     Вызывает OutputNames.Add(OutCurveMetaData.Names[Curve])
46   Если (bCopyAllSourceCurves)
48     Объявляет — TArray<int32> InputCurveIndicesToAdd;
49     Вызывает InputCurveIndicesToAdd.Reserve(InCurveMetaData.Names.Num())
50     Цикл — for (int32 InputCurve = 0; InputCurve < InCurveMetaData.Names.Num(); ++InputCurve)
52       Если (!OutputNames.Contains(InCurveMetaData.Names[InputCurve]))
54         Вызывает InputCurveIndicesToAdd.Add(InputCurve)
59     Вызывает OutCurveMetaData.Names.Reserve(OutCurveMetaData.Names.Num() + InputCurveIndicesToAdd.Num())
60     Вызывает OutCurveMetaData.Flags.Reserve(OutCurveMetaData.Flags.Num() + InputCurveIndicesToAdd.Num())
61     Вызывает OutCurveMetaData.Colors.Reserve(OutCurveMetaData.Colors.Num() + InputCurveIndicesToAdd.Num())
62     Объявляет — int32 Frame = 0;
63     Перебор — for (TArray<TOptional<float>>& OutputFrame : OutCurveFrameValues)
65       Вызывает OutputFrame.Reserve(OutputFrame.Num() + InputCurveIndicesToAdd.Num())
66       Перебор — for (int32 CurveIndex : InputCurveIndicesToAdd)
68         Вызывает OutputFrame.Add(InCurveFrameValues[Frame][CurveIndex])
71       Операция — Frame++
74     Перебор — for (int32 CurveIndex : InputCurveIndicesToAdd)
76       Вызывает OutCurveMetaData.Names.Add(InCurveMetaData.Names[CurveIndex])
77       Вызывает OutCurveMetaData.Flags.Add(InCurveMetaData.Flags[CurveIndex])
78       Вызывает OutCurveMetaData.Colors.Add(InCurveMetaData.Colors[CurveIndex])
82 Иначе
85   Записывает в OutCurveMetaData значение MoveTemp(InCurveMetaData)
86   Записывает в OutCurveFrameValues значение MoveTemp(InCurveFrameValues)
```

<a id="sym-215280"></a>

## FRigMapperOpHelper::CheckReInit

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 90 · function

```
bool FRigMapperOpHelper::CheckReInit(const TArray<URigMapperDefinition * > & InCurrentDefinitions)
```

AST · строки 90–112

```
92 Объявляет — bool bReInit = false;
94 Если (InCurrentDefinitions.Num() != LoadedDefinitions.Num())
96   Записывает в bReInit значение true
98 Иначе
100   Цикл — for (int32 DefinitionIndex = 0; DefinitionIndex < InCurrentDefinitions.Num(); DefinitionIndex++)
102     Объявляет — const bool bDefinitionEdittedAndNotValidated = InCurrentDefinitions[DefinitionIndex] != nullptr && !InCurrentDefinitions[DefinitionIndex]->WasDefinitionValidated();
103     Объявляет — const bool bDefinitionHasChanged = InCurrentDefinitions[DefinitionIndex] != LoadedDefinitions[DefinitionIndex];
104     Если (bDefinitionHasChanged || bDefinitionEdittedAndNotValidated)
106       Записывает в bReInit значение true
107       Выходит из ближайшего цикла или switch — break;
111 Возвращает bReInit
```

<a id="sym-215281"></a>

## FRigMapperOpHelper::InitializeRigMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 114 · function

```
bool FRigMapperOpHelper::InitializeRigMapping(const TArray<URigMapperDefinition * > & InDefinitions)
```

AST · строки 114–146

```
116 Записывает в RigMapperProcessor значение FRigMapperProcessor(InDefinitions)
117 Записывает в LoadedDefinitions значение InDefinitions
119 Если (!RigMapperProcessor.IsValid())
121   Возвращает false
125 Объявляет — const TArray<FName>& InputNames = RigMapperProcessor.GetInputNames();
126 Вызывает InputCurveMappings.Empty()
127 Вызывает InputCurveMappings.Reserve(InputNames.Num())
128 Цикл — for (int32 InputIndex = 0; InputIndex < InputNames.Num(); InputIndex++)
130   Вызывает InputCurveMappings.Add(InputNames[InputIndex], InputIndex)
134 Объявляет — const TArray<FName>& OutputNames = RigMapperProcessor.GetOutputNames();
135 Вызывает OutputCurveMappings.Empty()
136 Вызывает OutputCurveMappings.Reserve(OutputNames.Num())
137 Цикл — for (int32 OutputIndex = 0; OutputIndex < OutputNames.Num(); OutputIndex++)
139   Объявляет — const FName& CurveName = OutputNames[OutputIndex];
141   Объявляет — int32 InputIndex = InputNames.Find(CurveName);
142   Вызывает OutputCurveMappings.Add(OutputNames[OutputIndex], OutputIndex, InputIndex)
145 Возвращает true
```

<a id="sym-215282"></a>

## FRigMapperOpHelper::EvaluateRigMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 148 · function

```
void FRigMapperOpHelper::EvaluateRigMapping(const FBlendedCurve & InCurve,FBlendedCurve & OutCurve)
```

AST · строки 148–182

```
150 Если (!RigMapperProcessor.IsValid())
152   Завершает вызов без значения
156 Вызывает CachedInputValues.Reset(InputCurveMappings.Num())
157 Вызывает CachedInputValues.AddDefaulted(InputCurveMappings.Num())
158 Вызывает UE::Anim::FCurveUtils::BulkGet(InCurve, InputCurveMappings, [&Inputs = CachedInputValues](const FRigMapperCurveMapping& InBulkElement, const float InValue) { Inputs[InBulkElement.CurveIndex] = InValue; } )
167 Вызывает RigMapperProcessor.EvaluateFrame(RigMapperProcessor.GetInputNames(), CachedInputValues, CachedOutputValues)
172 Вызывает UE::Anim::FCurveUtils::BulkSet(OutCurve, OutputCurveMappings, [&Inputs = CachedInputValues, &Outputs = CachedOutputValues](const FRigMapperOutputCurveMapping& InBulkElement) { TOptional<float> Value = Outputs[InBulkElement.CurveIndex]; // If the value was not set by the rig mapper default to 0 return Value.Get(0.f); } )
```

<a id="sym-215283"></a>

## FRigMapperOpHelper::EvaluateRigMapping::__anon19cbe1cd0102

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 160 · function

```
FRigMapperOpHelper::EvaluateRigMapping::__anon19cbe1cd0102(const FRigMapperCurveMapping& InBulkElement, const float InValue)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [&Inputs = CachedInputValues]
161 Записывает в Inputs[InBulkElement.CurveIndex] значение InValue
```

<a id="sym-215284"></a>

## FRigMapperOpHelper::EvaluateRigMapping::__anon19cbe1cd0202

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 174 · function

```
FRigMapperOpHelper::EvaluateRigMapping::__anon19cbe1cd0202(const FRigMapperOutputCurveMapping& InBulkElement)
```

Лямбда AST · строки 174–179

```
173 Захват лямбды — [&Inputs = CachedInputValues, &Outputs = CachedOutputValues]
175 Объявляет — TOptional<float> Value = Outputs[InBulkElement.CurveIndex];
178 Возвращает Value.Get(0.f)
```

<a id="sym-215285"></a>

## FRigMapperOpHelper::GetUserDataFromMesh

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 184 · function

```
URigMapperDefinitionUserData * FRigMapperOpHelper::GetUserDataFromMesh(const USkeletalMesh * InMesh)
```

AST · строки 184–191

```
186 Если (!InMesh)
186   Возвращает nullptr
188 Объявляет — UAssetUserData* AssetUserData = const_cast<USkeletalMesh*>(InMesh)-> GetAssetUserDataOfClass(URigMapperDefinitionUserData::StaticClass());
190 Возвращает Cast<URigMapperDefinitionUserData>(AssetUserData)
```

<a id="sym-215286"></a>

## FIKRetargetRigMapperOp::Initialize

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 193 · function

```
bool FIKRetargetRigMapperOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 193–201

```
195 Объявляет — const FRetargetSkeleton& TargetSkeleton = InProcessor.GetSkeleton(ERetargetSourceOrTarget::Target);
197 Объявляет — TArray<URigMapperDefinition*> DefinitionsToLoad = GetDefinitionsToLoad(TargetSkeleton.SkeletalMesh);
198 Записывает в bIsInitialized значение Helper.InitializeRigMapping(DefinitionsToLoad)
200 Возвращает bIsInitialized
```

<a id="sym-215287"></a>

## FIKRetargetRigMapperOp::ProcessAnimSequenceCurves

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 203 · function

```
void FIKRetargetRigMapperOp::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues) const
```

Передаёт управление Helper.ProcessAnimSequenceCurves с аргументами InCurveMetaData, InCurveFrameValues, OutCurveMetaData, OutCurveFrameValues, Settings.bCopyAllSourceCurves. Сам вызов записан как отдельная инструкция.

AST · строки 203–207

```
206 Вызывает Helper.ProcessAnimSequenceCurves(InCurveMetaData, InCurveFrameValues, OutCurveMetaData, OutCurveFrameValues, Settings.bCopyAllSourceCurves)
```

<a id="sym-215288"></a>

## FIKRetargetRigMapperOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 209 · function

```
void FIKRetargetRigMapperOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

AST · строки 209–238

```
211 Если (!IsEnabled())
213   Завершает вызов без значения
216 Вызывает SourceCurves.Empty()
219 Объявляет — const UAnimInstance* SourceAnimInstance = SourceMeshComponent.GetAnimInstance();
220 Если (!SourceAnimInstance)
222   Завершает вызов без значения
227 Объявляет — const TMap<FName, float>& AnimCurveList = SourceAnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve);
228 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(SourceCurves, AnimCurveList)
232 Объявляет — USkeletalMesh* TargetMesh = TargetMeshComponent.GetSkeletalMeshAsset();
233 Объявляет — TArray<URigMapperDefinition*> DefinitionsToLoad = GetDefinitionsToLoad(TargetMesh);
234 Если (Helper.CheckReInit(DefinitionsToLoad))
236   Записывает в bIsInitialized значение Helper.InitializeRigMapping(DefinitionsToLoad)
```

<a id="sym-215289"></a>

## FIKRetargetRigMapperOp::AnimGraphEvaluateAnyThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 240 · function

```
void FIKRetargetRigMapperOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

AST · строки 240–272

```
242 Если (!IsEnabled())
244   Завершает вызов без значения
247 Объявляет — FBlendedCurve& OutputCurves = Output.Curve;
248 Объявляет — FBlendedCurve InputCurves;
250 Если (GetTakeInputCurvesFromSourceAnimInstance())
252   Вызывает InputCurves.CopyFrom(SourceCurves)
253   Если (Settings.bCopyAllSourceCurves)
255     Вызывает OutputCurves.CopyFrom(SourceCurves)
258 Иначе
260   Вызывает InputCurves.CopyFrom(OutputCurves)
262   Если (!Settings.bCopyAllSourceCurves)
264     Вызывает OutputCurves.ForEachElement([&OutputCurves](const UE::Anim::FCurveElement& InCurveElement) { OutputCurves.Set(InCurveElement.Name, 0.0f); })
271 Вызывает Helper.EvaluateRigMapping(InputCurves, OutputCurves)
```

<a id="sym-215290"></a>

## FIKRetargetRigMapperOp::AnimGraphEvaluateAnyThread::__anon19cbe1cd0302

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 265 · function

```
FIKRetargetRigMapperOp::AnimGraphEvaluateAnyThread::__anon19cbe1cd0302(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [&OutputCurves]
266 Вызывает OutputCurves.Set(InCurveElement.Name, 0.0f)
```

<a id="sym-215291"></a>

## FIKRetargetRigMapperOp::PostLoadSplitOp

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 274 · function

```
bool FIKRetargetRigMapperOp::PostLoadSplitOp(TArray<FInstancedStruct> & OutNewOps)
```

AST · строки 274–321

```
277 Если (Settings.Definitions.Num() <= 1)
280   Если (Settings.Definitions.Num() == 1)
282     Записывает в Settings.Definition значение Settings.Definitions[0]
283     Вызывает Settings.Definitions.Empty()
285   Возвращает false
289 Объявляет — const FName OriginalName = GetName();
290 Объявляет — const bool bOriginalEnabled = IsEnabled();
291 Объявляет — const FName ParentName = GetParentOpName();
293 Цикл — for (int32 DefinitionIndex = 0; DefinitionIndex < Settings.Definitions.Num(); DefinitionIndex++)
296   Объявляет — FInstancedStruct NewOpStruct;
297   Вызывает NewOpStruct.InitializeAs(FIKRetargetRigMapperOp::StaticStruct())
298   Объявляет — FIKRetargetRigMapperOp* NewOp = NewOpStruct.GetMutablePtr<FIKRetargetRigMapperOp>();
300   Если (NewOp)
303     Записывает в NewOp->Settings.bCopyAllSourceCurves значение Settings.bCopyAllSourceCurves
305     Записывает в NewOp->Settings.Definition значение Settings.Definitions[DefinitionIndex]
308     Вызывает NewOp->SetEnabled(bOriginalEnabled)
311     Если (!ParentName.IsNone())
313       Вызывает NewOp->SetParentOpName(ParentName)
316     Вызывает OutNewOps.Add(MoveTemp(NewOpStruct))
320 Возвращает true
```

<a id="sym-215292"></a>

## FIKRetargetRigMapperOp::GetDefinitionsToLoad

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 323 · function

```
TArray<URigMapperDefinition * > FIKRetargetRigMapperOp::GetDefinitionsToLoad(const USkeletalMesh * InTargetMesh)
```

AST · строки 323–342

```
325 Объявляет — TArray<URigMapperDefinition*> DefinitionsToLoad;
328 Если (Settings.bOverrideFromUserDataDefinitions)
330   Объявляет — URigMapperDefinitionUserData* UserData = FRigMapperOpHelper::GetUserDataFromMesh(InTargetMesh);
331   Если (UserData)
333     Записывает в DefinitionsToLoad значение UserData->Definitions
337 Иначе
337   Если (Settings.Definition)
339     Вызывает DefinitionsToLoad.Add(Settings.Definition)
341 Возвращает DefinitionsToLoad
```

<a id="sym-215293"></a>

## FIKRetargetRigMapperOpSettings::GetControllerType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 344 · function

```
const UClass * FIKRetargetRigMapperOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetRigMapperOpController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает UIKRetargetRigMapperOpController::StaticClass()
```

<a id="sym-215294"></a>

## FIKRetargetRigMapperOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 349 · function

```
void FIKRetargetRigMapperOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 349–358

```
352 Объявляет — const TArray<FName> PropertiesToIgnore = {};
353 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetRigMapperOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-215295"></a>

## FIKRetargetRigMapperUserDataOp::Initialize

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 360 · function

```
bool FIKRetargetRigMapperUserDataOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

AST · строки 360–368

```
362 Объявляет — const FRetargetSkeleton& TargetSkeleton = InProcessor.GetSkeleton(ERetargetSourceOrTarget::Target);
364 Объявляет — TArray<URigMapperDefinition*> DefinitionsToLoad = GetDefinitionsToLoad(TargetSkeleton.SkeletalMesh);
365 Записывает в bIsInitialized значение Helper.InitializeRigMapping(DefinitionsToLoad)
367 Возвращает bIsInitialized
```

<a id="sym-215296"></a>

## FIKRetargetRigMapperUserDataOp::ProcessAnimSequenceCurves

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 370 · function

```
void FIKRetargetRigMapperUserDataOp::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues) const
```

Передаёт управление Helper.ProcessAnimSequenceCurves с аргументами InCurveMetaData, InCurveFrameValues, OutCurveMetaData, OutCurveFrameValues, Settings.bCopyAllSourceCurves. Сам вызов записан как отдельная инструкция.

AST · строки 370–374

```
373 Вызывает Helper.ProcessAnimSequenceCurves(InCurveMetaData, InCurveFrameValues, OutCurveMetaData, OutCurveFrameValues, Settings.bCopyAllSourceCurves)
```

<a id="sym-215297"></a>

## FIKRetargetRigMapperUserDataOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 376 · function

```
void FIKRetargetRigMapperUserDataOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

AST · строки 376–405

```
378 Если (!IsEnabled())
380   Завершает вызов без значения
383 Вызывает SourceCurves.Empty()
386 Объявляет — const UAnimInstance* SourceAnimInstance = SourceMeshComponent.GetAnimInstance();
387 Если (!SourceAnimInstance)
389   Завершает вызов без значения
394 Объявляет — const TMap<FName, float>& AnimCurveList = SourceAnimInstance->GetAnimationCurveList(EAnimCurveType::AttributeCurve);
395 Вызывает UE::Anim::FCurveUtils::BuildUnsorted(SourceCurves, AnimCurveList)
399 Объявляет — USkeletalMesh* TargetMesh = TargetMeshComponent.GetSkeletalMeshAsset();
400 Объявляет — TArray<URigMapperDefinition*> DefinitionsToLoad = GetDefinitionsToLoad(TargetMesh);
401 Если (Helper.CheckReInit(DefinitionsToLoad))
403   Записывает в bIsInitialized значение Helper.InitializeRigMapping(DefinitionsToLoad)
```

<a id="sym-215298"></a>

## FIKRetargetRigMapperUserDataOp::AnimGraphEvaluateAnyThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 407 · function

```
void FIKRetargetRigMapperUserDataOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

AST · строки 407–439

```
409 Если (!IsEnabled())
411   Завершает вызов без значения
414 Объявляет — FBlendedCurve& OutputCurves = Output.Curve;
415 Объявляет — FBlendedCurve InputCurves;
417 Если (GetTakeInputCurvesFromSourceAnimInstance())
419   Вызывает InputCurves.CopyFrom(SourceCurves)
420   Если (Settings.bCopyAllSourceCurves)
422     Вызывает OutputCurves.CopyFrom(SourceCurves)
425 Иначе
427   Вызывает InputCurves.CopyFrom(OutputCurves)
429   Если (!Settings.bCopyAllSourceCurves)
431     Вызывает OutputCurves.ForEachElement([&OutputCurves](const UE::Anim::FCurveElement& InCurveElement) { OutputCurves.Set(InCurveElement.Name, 0.0f); })
438 Вызывает Helper.EvaluateRigMapping(InputCurves, OutputCurves)
```

<a id="sym-215299"></a>

## FIKRetargetRigMapperUserDataOp::AnimGraphEvaluateAnyThread::__anon19cbe1cd0402

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 432 · function

```
FIKRetargetRigMapperUserDataOp::AnimGraphEvaluateAnyThread::__anon19cbe1cd0402(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — [&OutputCurves]
433 Вызывает OutputCurves.Set(InCurveElement.Name, 0.0f)
```

<a id="sym-215300"></a>

## FIKRetargetRigMapperUserDataOp::GetDefinitionsToLoad

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 441 · function

```
TArray<URigMapperDefinition * > FIKRetargetRigMapperUserDataOp::GetDefinitionsToLoad(const USkeletalMesh * InTargetMesh)
```

AST · строки 441–452

```
443 Объявляет — TArray<URigMapperDefinition*> DefinitionsToLoad;
445 Объявляет — URigMapperDefinitionUserData* UserData = FRigMapperOpHelper::GetUserDataFromMesh(InTargetMesh);
446 Если (UserData)
448   Записывает в DefinitionsToLoad значение UserData->Definitions
451 Возвращает DefinitionsToLoad
```

<a id="sym-215301"></a>

## FIKRetargetRigMapperUserDataOpSettings::GetControllerType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 454 · function

```
const UClass * FIKRetargetRigMapperUserDataOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetRigMapperUserDataOpController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает UIKRetargetRigMapperUserDataOpController::StaticClass()
```

<a id="sym-215302"></a>

## FIKRetargetRigMapperUserDataOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 459 · function

```
void FIKRetargetRigMapperUserDataOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 459–468

```
462 Объявляет — const TArray<FName> PropertiesToIgnore = {};
463 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetRigMapperUserDataOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-215303"></a>

## UIKRetargetRigMapperOpController::SetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 470 · function

```
void UIKRetargetRigMapperOpController::SetSettings(FIKRetargetRigMapperOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 470–473

```
472 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-215304"></a>

## UIKRetargetRigMapperOpController::GetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 475 · function

```
FIKRetargetRigMapperOpSettings UIKRetargetRigMapperOpController::GetSettings()
```

AST · строки 475–478

```
477 Возвращает *reinterpret_cast<FIKRetargetRigMapperOpSettings*>(OpSettingsToControl)
```

<a id="sym-215305"></a>

## UIKRetargetRigMapperUserDataOpController::SetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 480 · function

```
void UIKRetargetRigMapperUserDataOpController::SetSettings(FIKRetargetRigMapperUserDataOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 480–483

```
482 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-215306"></a>

## UIKRetargetRigMapperUserDataOpController::GetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOp.cpp, строка 485 · function

```
FIKRetargetRigMapperUserDataOpSettings UIKRetargetRigMapperUserDataOpController::GetSettings()
```

AST · строки 485–488

```
487 Возвращает *reinterpret_cast<FIKRetargetRigMapperUserDataOpSettings*>(OpSettingsToControl)
```

<a id="sym-215307"></a>

## FRigMapperOpModule::StartupModule

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOpModule.cpp, строка 7 · function

```
void FRigMapperOpModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-215308"></a>

## FRigMapperOpModule::ShutdownModule

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Private/RigMapperOpModule.cpp, строка 11 · function

```
void FRigMapperOpModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-215309"></a>

## FIKRetargetRigMapperOpSettings::GetControllerType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 54 · prototype

```
UE_API const UClass * FIKRetargetRigMapperOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215293)

<a id="sym-215310"></a>

## FIKRetargetRigMapperOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 55 · prototype

```
UE_API void FIKRetargetRigMapperOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0216.md#sym-215294)

<a id="sym-215311"></a>

## FIKRetargetRigMapperUserDataOpSettings::GetControllerType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 63 · prototype

```
UE_API const UClass * FIKRetargetRigMapperUserDataOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215301)

<a id="sym-215312"></a>

## FIKRetargetRigMapperUserDataOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 64 · prototype

```
UE_API void FIKRetargetRigMapperUserDataOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0216.md#sym-215302)

<a id="sym-215313"></a>

## FRigMapperOpHelper::FRigMapperOpHelper

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 71 · prototype

```
FRigMapperOpHelper::FRigMapperOpHelper()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-215314"></a>

## FRigMapperOpHelper::InitializeRigMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 73 · prototype

```
bool FRigMapperOpHelper::InitializeRigMapping(const TArray<URigMapperDefinition * > & InDefinitions)
```

[Разбор связанной реализации](symbols-0216.md#sym-215281)

<a id="sym-215315"></a>

## FRigMapperOpHelper::ProcessAnimSequenceCurves

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 75 · prototype

```
void FRigMapperOpHelper::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues,bool bCopyAllSourceCurves) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215279)

<a id="sym-215316"></a>

## FRigMapperOpHelper::EvaluateRigMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 78 · prototype

```
void FRigMapperOpHelper::EvaluateRigMapping(const FBlendedCurve & InCurve,FBlendedCurve & OutCurve)
```

[Разбор связанной реализации](symbols-0216.md#sym-215282)

<a id="sym-215317"></a>

## FRigMapperOpHelper::CheckReInit

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 80 · prototype

```
bool FRigMapperOpHelper::CheckReInit(const TArray<URigMapperDefinition * > & InCurrentDefinitions)
```

[Разбор связанной реализации](symbols-0216.md#sym-215280)

<a id="sym-215318"></a>

## FRigMapperOpHelper::IsValid

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 82 · function

```
bool FRigMapperOpHelper::IsValid() const
```

Возвращает результат RigMapperProcessor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает RigMapperProcessor.IsValid()
```

<a id="sym-215319"></a>

## FRigMapperOpHelper::GetUserDataFromMesh

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 84 · prototype

```
URigMapperDefinitionUserData * FRigMapperOpHelper::GetUserDataFromMesh(const USkeletalMesh * InMesh)
```

[Разбор связанной реализации](symbols-0216.md#sym-215285)

<a id="sym-215320"></a>

## FRigMapperOpHelper::FRigMapperCurveMapping::FRigMapperCurveMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 103 · prototype

```
FRigMapperOpHelper::FRigMapperCurveMapping::FRigMapperCurveMapping()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-215321"></a>

## FRigMapperOpHelper::FRigMapperCurveMapping::FRigMapperCurveMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 105 · function

```
FRigMapperOpHelper::FRigMapperCurveMapping::FRigMapperCurveMapping(FName InName,int32 InCurveIndex)
```

AST · строки 105–109

```
106 Инициализирует — : Name(InName) , CurveIndex(InCurveIndex)
108 Пустое тело функции.
```

<a id="sym-215322"></a>

## FRigMapperOpHelper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 118 · prototype

```
FRigMapperOpHelper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-215323"></a>

## FRigMapperOpHelper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 120 · function

```
FRigMapperOpHelper::FRigMapperOutputCurveMapping::FRigMapperOutputCurveMapping(FName InName,int32 InOutputCurveIndex,int32 InInputCurveIndex)
```

AST · строки 120–124

```
121 Инициализирует — : FRigMapperCurveMapping(InName, InOutputCurveIndex) , InputCurveIndex(InInputCurveIndex)
123 Пустое тело функции.
```

<a id="sym-215324"></a>

## FIKRetargetRigMapperOp::Initialize

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 145 · prototype

```
bool FIKRetargetRigMapperOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0216.md#sym-215286)

<a id="sym-215325"></a>

## FIKRetargetRigMapperOp::Run

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 153 · function

```
void FIKRetargetRigMapperOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 153–157

```
157 Пустое тело функции.
```

<a id="sym-215326"></a>

## FIKRetargetRigMapperOp::GetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 159 · function

```
FIKRetargetOpSettingsBase * FIKRetargetRigMapperOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 159–162

```
161 Возвращает &Settings
```

<a id="sym-215327"></a>

## FIKRetargetRigMapperOp::SetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 164 · function

```
void FIKRetargetRigMapperOp::SetSettings(const FIKRetargetOpSettingsBase * InSettings)
```

AST · строки 164–167

```
166 Записывает в Settings значение *reinterpret_cast<const FIKRetargetRigMapperOpSettings*>(InSettings)
```

<a id="sym-215328"></a>

## FIKRetargetRigMapperOp::GetSettingsType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 169 · function

```
const UScriptStruct * FIKRetargetRigMapperOp::GetSettingsType() const
```

Возвращает результат FIKRetargetRigMapperOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает FIKRetargetRigMapperOpSettings::StaticStruct()
```

<a id="sym-215329"></a>

## FIKRetargetRigMapperOp::GetParentOpType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 174 · function

```
const UScriptStruct * FIKRetargetRigMapperOp::GetParentOpType() const
```

Возвращает результат FIKRetargetCurveRemapOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FIKRetargetCurveRemapOp::StaticStruct()
```

<a id="sym-215330"></a>

## FIKRetargetRigMapperOp::GetType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 179 · function

```
const UScriptStruct * FIKRetargetRigMapperOp::GetType() const
```

Возвращает результат FIKRetargetRigMapperOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FIKRetargetRigMapperOp::StaticStruct()
```

<a id="sym-215331"></a>

## FIKRetargetRigMapperOp::IsAbstract

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 184 · function

```
bool FIKRetargetRigMapperOp::IsAbstract() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–184

```
184 Возвращает false
```

<a id="sym-215332"></a>

## FIKRetargetRigMapperOp::IsSingleton

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 186 · function

```
bool FIKRetargetRigMapperOp::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-215333"></a>

## FIKRetargetRigMapperOp::ProcessAnimSequenceCurves

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 188 · prototype

```
void FIKRetargetRigMapperOp::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215287)

<a id="sym-215334"></a>

## FIKRetargetRigMapperOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 191 · prototype

```
UE_API void FIKRetargetRigMapperOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215288)

<a id="sym-215335"></a>

## FIKRetargetRigMapperOp::AnimGraphEvaluateAnyThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 193 · prototype

```
UE_API void FIKRetargetRigMapperOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0216.md#sym-215289)

<a id="sym-215336"></a>

## FIKRetargetRigMapperOp::PostLoadSplitOp

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 195 · prototype

```
bool FIKRetargetRigMapperOp::PostLoadSplitOp(TArray<FInstancedStruct> & OutNewOps)
```

[Разбор связанной реализации](symbols-0216.md#sym-215291)

<a id="sym-215337"></a>

## FIKRetargetRigMapperOp::GetDefinitionsToLoad

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 201 · prototype

```
TArray<URigMapperDefinition * > FIKRetargetRigMapperOp::GetDefinitionsToLoad(const USkeletalMesh * InTargetMesh)
```

[Разбор связанной реализации](symbols-0216.md#sym-215292)

<a id="sym-215338"></a>

## UIKRetargetRigMapperOpController::GetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 217 · prototype

```
UE_API FIKRetargetRigMapperOpSettings UIKRetargetRigMapperOpController::GetSettings()
```

[Разбор связанной реализации](symbols-0216.md#sym-215304)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetRigMapperOpSettings struct with the current settings used by the op.
```

<a id="sym-215339"></a>

## UIKRetargetRigMapperOpController::SetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 222 · prototype

```
UE_API void UIKRetargetRigMapperOpController::SetSettings(FIKRetargetRigMapperOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0216.md#sym-215303)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetRigMapperOpSettings struct containing all the settings to apply to this op
```

<a id="sym-215340"></a>

## FIKRetargetRigMapperUserDataOp::Initialize

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 232 · prototype

```
bool FIKRetargetRigMapperUserDataOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & Log)
```

[Разбор связанной реализации](symbols-0216.md#sym-215295)

<a id="sym-215341"></a>

## FIKRetargetRigMapperUserDataOp::Run

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 240 · function

```
void FIKRetargetRigMapperUserDataOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

Границы Ctags · строки 240–245

```
244 Пустое тело функции.
```

<a id="sym-215342"></a>

## FIKRetargetRigMapperUserDataOp::GetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 247 · function

```
FIKRetargetOpSettingsBase * FIKRetargetRigMapperUserDataOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 247–250

```
249 Возвращает &Settings
```

<a id="sym-215343"></a>

## FIKRetargetRigMapperUserDataOp::SetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 252 · function

```
void FIKRetargetRigMapperUserDataOp::SetSettings(const FIKRetargetOpSettingsBase * InSettings)
```

AST · строки 252–255

```
254 Записывает в Settings значение *reinterpret_cast<const FIKRetargetRigMapperUserDataOpSettings*>(InSettings)
```

<a id="sym-215344"></a>

## FIKRetargetRigMapperUserDataOp::GetSettingsType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 257 · function

```
const UScriptStruct * FIKRetargetRigMapperUserDataOp::GetSettingsType() const
```

Возвращает результат FIKRetargetRigMapperUserDataOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает FIKRetargetRigMapperUserDataOpSettings::StaticStruct()
```

<a id="sym-215345"></a>

## FIKRetargetRigMapperUserDataOp::GetParentOpType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 262 · function

```
const UScriptStruct * FIKRetargetRigMapperUserDataOp::GetParentOpType() const
```

Возвращает результат FIKRetargetCurveRemapOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FIKRetargetCurveRemapOp::StaticStruct()
```

<a id="sym-215346"></a>

## FIKRetargetRigMapperUserDataOp::GetType

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 267 · function

```
const UScriptStruct * FIKRetargetRigMapperUserDataOp::GetType() const
```

Возвращает результат FIKRetargetRigMapperUserDataOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает FIKRetargetRigMapperUserDataOp::StaticStruct()
```

<a id="sym-215347"></a>

## FIKRetargetRigMapperUserDataOp::IsAbstract

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 272 · function

```
bool FIKRetargetRigMapperUserDataOp::IsAbstract() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 272–272

```
272 Возвращает false
```

<a id="sym-215348"></a>

## FIKRetargetRigMapperUserDataOp::IsSingleton

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 274 · function

```
bool FIKRetargetRigMapperUserDataOp::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 274–274

```
274 Возвращает false
```

<a id="sym-215349"></a>

## FIKRetargetRigMapperUserDataOp::ProcessAnimSequenceCurves

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 276 · prototype

```
void FIKRetargetRigMapperUserDataOp::ProcessAnimSequenceCurves(FIKRetargetCurvesOpBase::FCurveData InCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues InCurveFrameValues,FIKRetargetCurvesOpBase::FCurveData & OutCurveMetaData,FIKRetargetCurvesOpBase::FFrameValues & OutCurveFrameValues) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215296)

<a id="sym-215350"></a>

## FIKRetargetRigMapperUserDataOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 279 · prototype

```
UE_API void FIKRetargetRigMapperUserDataOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215297)

<a id="sym-215351"></a>

## FIKRetargetRigMapperUserDataOp::AnimGraphEvaluateAnyThread

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 281 · prototype

```
UE_API void FIKRetargetRigMapperUserDataOp::AnimGraphEvaluateAnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0216.md#sym-215298)

<a id="sym-215352"></a>

## FIKRetargetRigMapperUserDataOp::GetDefinitionsToLoad

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 287 · prototype

```
TArray<URigMapperDefinition * > FIKRetargetRigMapperUserDataOp::GetDefinitionsToLoad(const USkeletalMesh * InTargetMesh)
```

[Разбор связанной реализации](symbols-0216.md#sym-215300)

<a id="sym-215353"></a>

## UIKRetargetRigMapperUserDataOpController::GetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 303 · prototype

```
UE_API FIKRetargetRigMapperUserDataOpSettings UIKRetargetRigMapperUserDataOpController::GetSettings()
```

[Разбор связанной реализации](symbols-0216.md#sym-215306)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetRigMapperUserDataOpSettings struct with the current settings used by the op.
```

<a id="sym-215354"></a>

## UIKRetargetRigMapperUserDataOpController::SetSettings

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOp.h, строка 308 · prototype

```
UE_API void UIKRetargetRigMapperUserDataOpController::SetSettings(FIKRetargetRigMapperUserDataOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0216.md#sym-215305)

Комментарий исходника

```
Set the op settings. Input is a custom struct type for this op.
@param InSettings a FIKRetargetRigMapperUserDataOpSettings struct containing all the settings to apply to this op
```

<a id="sym-215355"></a>

## FRigMapperOpModule::StartupModule

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOpModule.h, строка 12 · prototype

```
void FRigMapperOpModule::StartupModule()
```

[Разбор связанной реализации](symbols-0216.md#sym-215307)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-215356"></a>

## FRigMapperOpModule::ShutdownModule

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/Public/RigMapperOpModule.h, строка 13 · prototype

```
void FRigMapperOpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0216.md#sym-215308)

<a id="sym-215357"></a>

## FScribbleGraphData::Reset

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 12 · function

```
void FScribbleGraphData::Reset()
```

AST · строки 12–19

```
14 Записывает в ViewOffset значение FVector2f::ZeroVector
15 Записывает в ZoomAmount значение 1.0f
16 Вызывает Nodes.Reset()
17 Вызывает GuidToNode.Reset()
18 Вызывает NotifyChanged()
```

<a id="sym-215358"></a>

## FScribbleGraphData::IsEmpty

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 21 · function

```
bool FScribbleGraphData::IsEmpty() const
```

Возвращает результат Nodes.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Nodes.IsEmpty()
```

<a id="sym-215359"></a>

## FScribbleGraphData::NumNodes

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 26 · function

```
int32 FScribbleGraphData::NumNodes() const
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Nodes.Num()
```

<a id="sym-215360"></a>

## FScribbleGraphData::GetNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 31 · function

```
FScribbleNode * FScribbleGraphData::GetNode(int32 InNodeIndex)
```

AST · строки 31–38

```
33 Если (Nodes.IsValidIndex(InNodeIndex))
35   Возвращает Nodes[InNodeIndex].Get()
37 Возвращает nullptr
```

<a id="sym-215361"></a>

## FScribbleGraphData::GetNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 40 · function

```
const FScribbleNode * FScribbleGraphData::GetNode(int32 InNodeIndex) const
```

AST · строки 40–47

```
42 Если (Nodes.IsValidIndex(InNodeIndex))
44   Возвращает Nodes[InNodeIndex].Get()
46 Возвращает nullptr
```

<a id="sym-215362"></a>

## FScribbleGraphData::GetNodePtr

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 49 · function

```
TSharedPtr<FScribbleNode> FScribbleGraphData::GetNodePtr(int32 InNodeIndex) const
```

AST · строки 49–56

```
51 Если (Nodes.IsValidIndex(InNodeIndex))
53   Возвращает Nodes[InNodeIndex]
55 Возвращает nullptr
```

<a id="sym-215363"></a>

## FScribbleGraphData::FindNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 58 · function

```
FScribbleNode * FScribbleGraphData::FindNode(const FGuid & InId)
```

AST · строки 58–65

```
60 Если (const TSharedPtr<FScribbleNode>* Ptr = GuidToNode.Find(InId))
62   Возвращает Ptr->Get()
64 Возвращает nullptr
```

<a id="sym-215364"></a>

## FScribbleGraphData::FindNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 67 · function

```
const FScribbleNode * FScribbleGraphData::FindNode(const FGuid & InId) const
```

AST · строки 67–74

```
69 Если (const TSharedPtr<FScribbleNode>* Ptr = GuidToNode.Find(InId))
71   Возвращает Ptr->Get()
73 Возвращает nullptr
```

<a id="sym-215365"></a>

## FScribbleGraphData::FindNodePtr

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 76 · function

```
TSharedPtr<FScribbleNode> FScribbleGraphData::FindNodePtr(const FGuid & InId) const
```

AST · строки 76–83

```
78 Если (const TSharedPtr<FScribbleNode>* Ptr = GuidToNode.Find(InId))
80   Возвращает *Ptr
82 Возвращает nullptr
```

<a id="sym-215366"></a>

## FScribbleGraphData::operator []

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 85 · function

```
FScribbleNode * FScribbleGraphData::operator [](int32 InNodeIndex)
```

Возвращает результат GetNode с аргументами InNodeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает GetNode(InNodeIndex)
```

<a id="sym-215367"></a>

## FScribbleGraphData::operator []

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 90 · function

```
const FScribbleNode * FScribbleGraphData::operator [](int32 InNodeIndex) const
```

Возвращает результат GetNode с аргументами InNodeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GetNode(InNodeIndex)
```

<a id="sym-215368"></a>

## FScribbleGraphData::AddNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 95 · function

```
FGuid FScribbleGraphData::AddNode(const TSharedPtr<FScribbleNode> & InNode)
```

AST · строки 95–127

```
97 Если (!InNode)
99   Возвращает FGuid()
102 Если (InNode->GetGraph() == this)
104   Возвращает InNode->GetId()
107 Если (const FScribbleNode* ExistingNode = FindNode(InNode->GetId()))
109   Возвращает ExistingNode->GetId()
112 Вызывает check(!InNode->WeakGraph.IsValid())
114 Если (!InNode->Guid.IsValid())
116   Записывает в InNode->Guid значение FGuid::NewGuid()
119 Записывает в InNode->WeakGraph значение AsWeak()
121 Вызывает Modify()
122 Вызывает Nodes.Add(InNode)
123 Вызывает GuidToNode.Add(InNode->Guid, InNode)
125 Вызывает NotifyChanged()
126 Возвращает InNode->Guid
```

<a id="sym-215369"></a>

## FScribbleGraphData::RemoveNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 129 · function

```
bool FScribbleGraphData::RemoveNode(const TSharedPtr<FScribbleNode> & InNode)
```

AST · строки 129–153

```
131 Если (!InNode.IsValid())
133   Возвращает false
136 Вызывает Modify()
138 Объявляет — const int32 NumRemoved = Nodes.Remove(InNode);
139 Если (NumRemoved == 0)
141   Возвращает false
144 Вызывает InNode->WeakGraph.Reset()
146 Вызывает GuidToNode.Remove(InNode->Guid)
148 Если (NumRemoved > 0)
150   Вызывает NotifyChanged()
152 Возвращает NumRemoved > 0
```

<a id="sym-215370"></a>

## FScribbleGraphData::RemoveNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 155 · function

```
bool FScribbleGraphData::RemoveNode(const FGuid & InId)
```

AST · строки 155–163

```
157 Объявляет — TSharedPtr<FScribbleNode> Node = FindNodePtr(InId);
158 Если (!Node)
160   Возвращает false
162 Возвращает RemoveNode(Node)
```

<a id="sym-215371"></a>

## FScribbleGraphData::SupportsAnchors

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 165 · function

```
bool FScribbleGraphData::SupportsAnchors() const
```

AST · строки 165–168

```
167 Возвращает GetCurrentAnchorDelegate.IsBound() && ResolveAnchorDelegate.IsBound()
```

<a id="sym-215372"></a>

## FScribbleGraphData::GetCurrentAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 170 · function

```
FName FScribbleGraphData::GetCurrentAnchor() const
```

AST · строки 170–177

```
172 Если (GetCurrentAnchorDelegate.IsBound())
174   Возвращает GetCurrentAnchorDelegate.Execute()
176 Возвращает NAME_None
```

<a id="sym-215373"></a>

## FScribbleGraphData::GroupNodes

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 179 · function

```
TSharedPtr<FScribbleNode> FScribbleGraphData::GroupNodes(const TArray<TSharedPtr<FScribbleNode>> & InNodes)
```

AST · строки 179–251

```
181 Объявляет — int32 NumLineStrips = 0;
182 Объявляет — TArray<TSharedPtr<FScribbleNode>> NodesToGroup;
183 Перебор — for (const TSharedPtr<FScribbleNode>& Node : InNodes)
185   Если (!Node)
187     Переходит к следующей итерации — continue;
190   Если (Node->GetGraph() != this)
192     Переходит к следующей итерации — continue;
196   Если (Node->GetType() != EScribbleNodeType::LineStrip)
198     Переходит к следующей итерации — continue;
201   Вызывает NodesToGroup.Add(Node)
203   Если (const FLineStripScribbleNode* LineStripScribbleNode = Cast<FLineStripScribbleNode>(Node.Get()))
205     Обновляет NumLineStrips операцией += с LineStripScribbleNode->LineStrips.Num()
209 Если (NodesToGroup.Num() < 2)
211   Возвращает nullptr
214 Вызывает Modify()
215 Вызывает IncrementChangeBracket()
217 Объявляет — TSharedPtr<FLineStripScribbleNode> GroupedNode = MakeShared<FLineStripScribbleNode>();
218 Вызывает GroupedNode->LineStrips.Reserve(NumLineStrips)
219 Вызывает AddNode(GroupedNode)
221 Объявляет — const FVector2f GroupedNodePosition = GroupedNode->GetPosition();
222 Перебор — for (const TSharedPtr<FScribbleNode>& Node : NodesToGroup)
224   Объявляет — const FLineStripScribbleNode* LineStripScribbleNode = Cast<FLineStripScribbleNode>(Node.Get());
225   Если (!LineStripScribbleNode)
227     Переходит к следующей итерации — continue;
230   Объявляет — const FVector2f UngroupedNodePosition = LineStripScribbleNode->GetPosition();
231   Перебор — for (const FScribbleLineStrip& OldLineStrip : LineStripScribbleNode->LineStrips)
233     Вызывает GroupedNode->LineStrips.Add(OldLineStrip)
234     Объявляет — FScribbleLineStrip& NewLineStrip = GroupedNode->LineStrips.Last();
235     Перебор — for (FVector2f& Vertex : NewLineStrip.Vertices)
237       Записывает в Vertex значение (Vertex + UngroupedNodePosition) - GroupedNodePosition
242 Объявляет — const FBox2f Bounds = GroupedNode->GetContentBounds();
243 Если (Bounds.bIsValid)
245   Объявляет — const FVector2f TopLeft = GroupedNode->GetPosition() + Bounds.GetCenter() - Bounds.GetExtent();
246   Вызывает GroupedNode->OffsetPosition(TopLeft)
249 Вызывает DecrementChangeBracket()
250 Возвращает GroupedNode
```

<a id="sym-215374"></a>

## FScribbleGraphData::UngroupNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 253 · function

```
TArray<TSharedPtr<FScribbleNode>> FScribbleGraphData::UngroupNode(const TSharedPtr<FScribbleNode> & InNode)
```

AST · строки 253–301

```
255 Объявляет — TArray<TSharedPtr<FScribbleNode>> UngroupedNodes;
256 Если (!InNode || InNode->GetGraph() != this)
258   Возвращает UngroupedNodes
262 Если (InNode->GetType() != EScribbleNodeType::LineStrip)
264   Возвращает UngroupedNodes
267 Объявляет — const FLineStripScribbleNode* LineStripScribbleNode = Cast<FLineStripScribbleNode>(InNode.Get());
268 Если (!LineStripScribbleNode)
270   Возвращает UngroupedNodes
273 Вызывает Modify()
274 Вызывает IncrementChangeBracket()
276 Объявляет — const FVector2f GroupedNodePosition = LineStripScribbleNode->GetPosition();
277 Перебор — for (const FScribbleLineStrip& LineStrip : LineStripScribbleNode->LineStrips)
279   Объявляет — TSharedPtr<FLineStripScribbleNode> UngroupedNode = MakeShared<FLineStripScribbleNode>();
280   Вызывает UngroupedNode->LineStrips.Add(LineStrip)
281   Вызывает AddNode(UngroupedNode)
282   Объявляет — const FVector2f UngroupedNodePosition = UngroupedNode->GetPosition();
284   Объявляет — FScribbleLineStrip& NewLineStrip = UngroupedNode->LineStrips.Last();
285   Перебор — for (FVector2f& Vertex : NewLineStrip.Vertices)
287     Записывает в Vertex значение (Vertex + GroupedNodePosition) - UngroupedNodePosition
290   Объявляет — const FBox2f Bounds = UngroupedNode->GetContentBounds();
291   Если (Bounds.bIsValid)
293     Объявляет — const FVector2f TopLeft = UngroupedNode->GetPosition() + Bounds.GetCenter() - Bounds.GetExtent();
294     Вызывает UngroupedNode->OffsetPosition(TopLeft)
295     Вызывает UngroupedNodes.Add(UngroupedNode)
299 Вызывает DecrementChangeBracket()
300 Возвращает UngroupedNodes
```

<a id="sym-215375"></a>

## FScribbleGraphData::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 303 · function

```
bool FScribbleGraphData::Serialize(FArchive & Ar)
```

AST · строки 303–372

```
305 Вызывает Ar.UsingCustomVersion(FScribbleObjectVersion::GUID)
306 Вызывает IncrementChangeBracket()
308 Операция — Ar << ViewOffset
309 Операция — Ar << ZoomAmount
311 Объявляет — int32 Num = Nodes.Num();
312 Операция — Ar << Num
314 Если (Ar.IsLoading())
316   Вызывает Nodes.Reset()
317   Вызывает GuidToNode.Reset()
319   Цикл — for (int32 Index = 0; Index < Num; ++Index)
321     Объявляет — uint8 EnumAsByte = 0;
322     Операция — Ar << EnumAsByte
324     Объявляет — TSharedPtr<FScribbleNode> Node;
325     Выбор ветви — switch (static_cast<EScribbleNodeType::Type>(EnumAsByte))
327       Ветка EScribbleNodeType::LineStrip
329         Записывает в Node значение MakeShared<FLineStripScribbleNode>()
330         Выходит из ближайшего цикла или switch — break;
332       Ветка default
334         Вызывает checkNoEntry()
335         Выходит из ближайшего цикла или switch — break;
339     Если (!Node)
341       Переходит к следующей итерации — continue;
344     Если (!Node->Serialize(Ar))
346       Вызывает DecrementChangeBracket()
347       Возвращает false
350     Вызывает Nodes.Add(Node)
351     Вызывает GuidToNode.Add(Node->GetId(), Node)
352     Записывает в Node->WeakGraph значение AsWeak()
353     Вызывает NotifyChanged()
356 Иначе
358   Цикл — for (int32 Index = 0; Index < Num; ++Index)
360     Объявляет — uint8 EnumAsByte = Nodes[Index]->GetType();
361     Операция — Ar << EnumAsByte
362     Если (!Nodes[Index]->Serialize(Ar))
364       Вызывает DecrementChangeBracket()
365       Возвращает false
370 Вызывает DecrementChangeBracket()
371 Возвращает true
```

<a id="sym-215376"></a>

## FScribbleGraphData::IncrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 374 · function

```
void FScribbleGraphData::IncrementChangeBracket()
```

AST · строки 374–377

```
376 Операция — ChangeBracket++
```

<a id="sym-215377"></a>

## FScribbleGraphData::DecrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 379 · function

```
void FScribbleGraphData::DecrementChangeBracket()
```

AST · строки 379–383

```
381 Записывает в ChangeBracket значение FMath::Max(ChangeBracket - 1, 0)
382 Вызывает NotifyChanged()
```

<a id="sym-215378"></a>

## FScribbleGraphData::Modify

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 385 · function

```
void FScribbleGraphData::Modify()
```

Передаёт управление OnModifyEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает OnModifyEvent.Broadcast()
```

<a id="sym-215379"></a>

## FScribbleGraphData::SetView

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 390 · function

```
void FScribbleGraphData::SetView(const FVector2f & InViewOffset,float InZoomAmount)
```

AST · строки 390–401

```
392 Если (FMath::IsNearlyEqual(InZoomAmount, ZoomAmount) && InViewOffset.Equals(ViewOffset))
395   Завершает вызов без значения
398 Вызывает Modify()
399 Записывает в ViewOffset значение InViewOffset
400 Записывает в ZoomAmount значение InZoomAmount
```

<a id="sym-215380"></a>

## FScribbleGraphData::NotifyChanged

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 403 · function

```
void FScribbleGraphData::NotifyChanged()
```

AST · строки 403–414

```
405 Если (ChangeBracket == 0 && AccumulatedChanges > 0)
407   Записывает в AccumulatedChanges значение 0
408   Вызывает OnChangedEvent.Broadcast()
410 Иначе
412   Операция — AccumulatedChanges++
```

<a id="sym-215381"></a>

## FScribbleGraphData::ResolveAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 416 · function

```
TOptional<FVector2f> FScribbleGraphData::ResolveAnchor(const FName & InName) const
```

AST · строки 416–423

```
418 Если (ResolveAnchorDelegate.IsBound())
420   Возвращает ResolveAnchorDelegate.Execute(InName)
422 Возвращает TOptional<FVector2f>()
```

<a id="sym-215382"></a>

## FScribbleGraph::Reset

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 425 · function

```
void FScribbleGraph::Reset()
```

AST · строки 425–432

```
427 Если (!Data.IsValid())
429   Записывает в Data значение MakeShared<FScribbleGraphData>()
431 Вызывает Data->Reset()
```

<a id="sym-215383"></a>

## FScribbleGraph::IsValid

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 434 · function

```
bool FScribbleGraph::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает Data.IsValid()
```

<a id="sym-215384"></a>

## FScribbleGraph::GetData

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 439 · function

```
FScribbleGraphData * FScribbleGraph::GetData()
```

AST · строки 439–446

```
441 Если (Data.IsValid())
443   Возвращает Data.Get()
445 Возвращает nullptr
```

<a id="sym-215385"></a>

## FScribbleGraph::GetData

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 448 · function

```
const FScribbleGraphData * FScribbleGraph::GetData() const
```

AST · строки 448–455

```
450 Если (Data.IsValid())
452   Возвращает Data.Get()
454 Возвращает nullptr
```

<a id="sym-215386"></a>

## FScribbleGraph::GetOrCreateDataPtr

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 457 · function

```
TSharedPtr<FScribbleGraphData> FScribbleGraph::GetOrCreateDataPtr()
```

AST · строки 457–464

```
459 Если (!Data.IsValid())
461   Записывает в Data значение MakeShared<FScribbleGraphData>()
463 Возвращает Data
```

<a id="sym-215387"></a>

## FScribbleGraph::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 466 · function

```
bool FScribbleGraph::Serialize(FArchive & Ar)
```

AST · строки 466–505

```
468 Вызывает Ar.UsingCustomVersion(FScribbleObjectVersion::GUID)
470 Если (Ar.IsLoading())
472   Если (!Data.IsValid())
474     Записывает в Data значение MakeShared<FScribbleGraphData>()
477   Объявляет — bool bContainsData = false;
478   Операция — Ar << bContainsData
479   Если (bContainsData)
481     Если (!Data->Serialize(Ar))
483       Возвращает false
486   Иначе
488     Вызывает Data->Reset()
491 Иначе
491   Если (Ar.IsSaving())
493     Объявляет — bool bContainsData = Data.IsValid() && CVarScribbleEnabled.GetValueOnAnyThread();
494     Операция — Ar << bContainsData
495     Если (bContainsData)
497       Если (!Data->Serialize(Ar))
499         Возвращает false
504 Возвращает true
```

<a id="sym-215388"></a>

## FScribbleGraph::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleGraph.cpp, строка 507 · function

```
bool FScribbleGraph::Identical(const FScribbleGraph * Other,uint32 PortFlags) const
```

AST · строки 507–552

```
509 Если (!Other)
511   Возвращает false
513 Если (Data.IsValid() != Other->Data.IsValid())
515   Возвращает false
517 Если (!Data.IsValid())
519   Возвращает true
522 Объявляет — const TSharedPtr<FScribbleGraphData>& OtherData = Other->Data;
524 Если (Data->NumNodes() != OtherData->NumNodes())
526   Возвращает false
528 Если (!FMath::IsNearlyEqual(Data->GetZoomAmount(), OtherData->GetZoomAmount()))
530   Возвращает false
532 Если (!(Data->GetViewOffset() - OtherData->GetViewOffset()).IsNearlyZero())
534   Возвращает false
537 Цикл — for (int32 NodeIndex = 0; NodeIndex < Data->NumNodes(); NodeIndex++)
539   Объявляет — const FScribbleNode* Node = Data->GetNode(NodeIndex);
540   Объявляет — const FScribbleNode* OtherNode = OtherData->GetNode(NodeIndex);
541   Если (!Node || !OtherNode)
543     Возвращает false
545   Если (!Node->Identical(OtherNode, PortFlags))
547     Возвращает false
551 Возвращает true
```

<a id="sym-215389"></a>

## FScribbleModule::StartupModule

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleModule.cpp, строка 17 · function

```
void FScribbleModule::StartupModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-215390"></a>

## FScribbleModule::ShutdownModule

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleModule.cpp, строка 21 · function

```
void FScribbleModule::ShutdownModule()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-215391"></a>

## FScribbleNode::SetAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 16 · function

```
void FScribbleNode::SetAnchor(const FName & InAnchor)
```

AST · строки 16–21

```
18 Объявляет — const FVector2f OldPosition = GetPosition();
19 Записывает в Anchor значение InAnchor
20 Вызывает UpdateRelativePosition(OldPosition)
```

<a id="sym-215392"></a>

## FScribbleNode::GetPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 23 · function

```
FVector2f FScribbleNode::GetPosition(bool bResolveAnchor) const
```

AST · строки 23–36

```
25 Если (bResolveAnchor && !Anchor.IsNone())
27   Если (const FScribbleGraphData* Graph = GetGraph())
29     Если (const TOptional<FVector2f> AnchorPosition = Graph->ResolveAnchor(Anchor))
31       Возвращает AnchorPosition.GetValue() + RelativePosition
35 Возвращает Position
```

<a id="sym-215393"></a>

## FScribbleNode::SetPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 38 · function

```
void FScribbleNode::SetPosition(const FVector2f & InPosition)
```

AST · строки 38–51

```
40 Объявляет — const FVector2f CurrentPosition = GetPosition(false);
41 Если (CurrentPosition.Equals(InPosition, 0.001f))
43   Завершает вызов без значения
46 Вызывает Modify()
47 Записывает в Position значение InPosition
48 Вызывает UpdateRelativePosition(InPosition)
49 Вызывает PositionChangedEvent.Broadcast(Position)
50 Вызывает NotifyGraphChanged()
```

<a id="sym-215394"></a>

## FScribbleNode::UpdateRelativePosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 53 · function

```
void FScribbleNode::UpdateRelativePosition(const FVector2f & InAbsolutePosition)
```

AST · строки 53–66

```
55 Записывает в RelativePosition значение InAbsolutePosition
56 Если (!Anchor.IsNone())
58   Если (const FScribbleGraphData* Graph = GetGraph())
60     Если (const TOptional<FVector2f> AnchorPosition = Graph->ResolveAnchor(Anchor))
62       Записывает в RelativePosition значение InAbsolutePosition - AnchorPosition.GetValue()
```

<a id="sym-215395"></a>

## FScribbleNode::SetSize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 68 · function

```
void FScribbleNode::SetSize(const FVector2f & InSize)
```

AST · строки 68–80

```
70 Объявляет — const FVector2f NewSize(FMath::Max<float>(1,InSize.X), FMath::Max<float>(1,InSize.Y));
71 Если (Size.Equals(NewSize, 0.001f))
73   Завершает вызов без значения
76 Вызывает Modify()
77 Записывает в Size значение NewSize
78 Вызывает SizeChangedEvent.Broadcast(Size)
79 Вызывает NotifyGraphChanged()
```

<a id="sym-215396"></a>

## FScribbleNode::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 82 · function

```
bool FScribbleNode::Serialize(FArchive & Ar)
```

AST · строки 82–98

```
84 Вызывает Ar.UsingCustomVersion(FScribbleObjectVersion::GUID)
86 Если (Ar.IsSaving())
89   Записывает в Position значение GetPosition(true)
92 Операция — Ar << Guid
93 Операция — Ar << Anchor
94 Операция — Ar << Position
95 Операция — Ar << RelativePosition
96 Операция — Ar << Size
97 Возвращает true
```

<a id="sym-215397"></a>

## FScribbleNode::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 100 · function

```
bool FScribbleNode::Identical(const FScribbleNode * Other,uint32 PortFlags) const
```

AST · строки 100–109

```
102 Возвращает Type == Other->Type && Guid == Other->Guid && Anchor == Other->Anchor && (Position - Other->Position).IsNearlyZero() && (RelativePosition - Other->RelativePosition).IsNearlyZero() && (Size - Other->Size).IsNearlyZero()
```

<a id="sym-215398"></a>

## FScribbleNode::OnPaint

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 113 · function

```
int32 FScribbleNode::OnPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bSelected,float InZoomAmount) const
```

AST · строки 113–117

```
116 Возвращает InLayerId
```

<a id="sym-215399"></a>

## FScribbleNode::GetGraph

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 121 · function

```
const FScribbleGraphData * FScribbleNode::GetGraph() const
```

AST · строки 121–128

```
123 Если (WeakGraph.IsValid())
125   Возвращает WeakGraph.Pin().Get()
127 Возвращает nullptr
```

<a id="sym-215400"></a>

## FScribbleNode::GetGraph

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 130 · function

```
FScribbleGraphData * FScribbleNode::GetGraph()
```

AST · строки 130–137

```
132 Если (WeakGraph.IsValid())
134   Возвращает WeakGraph.Pin().Get()
136 Возвращает nullptr
```

<a id="sym-215401"></a>

## FScribbleNode::Modify

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 139 · function

```
void FScribbleNode::Modify()
```

AST · строки 139–145

```
141 Если (FScribbleGraphData* Graph = GetGraph())
143   Вызывает Graph->Modify()
```

<a id="sym-215402"></a>

## FScribbleNode::IncrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 147 · function

```
void FScribbleNode::IncrementChangeBracket()
```

AST · строки 147–150

```
149 Операция — ChangeBracket++
```

<a id="sym-215403"></a>

## FScribbleNode::DecrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 152 · function

```
void FScribbleNode::DecrementChangeBracket()
```

AST · строки 152–156

```
154 Записывает в ChangeBracket значение FMath::Max(ChangeBracket - 1, 0)
155 Вызывает NotifyGraphChanged()
```

<a id="sym-215404"></a>

## FScribbleNode::NotifyGraphChanged

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 158 · function

```
void FScribbleNode::NotifyGraphChanged()
```

AST · строки 158–172

```
160 Если (ChangeBracket == 0 && AccumulatedChanges > 0)
162   Если (FScribbleGraphData* Graph = GetGraph())
164     Вызывает Graph->NotifyChanged()
166   Записывает в AccumulatedChanges значение 0
168 Иначе
170   Операция — AccumulatedChanges++
```

<a id="sym-215405"></a>

## FScribbleLineStrip::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 174 · function

```
bool FScribbleLineStrip::Serialize(FArchive & Ar)
```

AST · строки 174–180

```
176 Операция — Ar << Vertices
177 Операция — Ar << Thickness
178 Операция — Ar << Color
179 Возвращает true
```

<a id="sym-215406"></a>

## FScribbleLineStrip::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 182 · function

```
bool FScribbleLineStrip::Identical(const FScribbleLineStrip * Other,uint32 PortFlags) const
```

AST · строки 182–210

```
184 Если (!Other)
186   Возвращает false
189 Если (Vertices.Num() != Other->Vertices.Num())
191   Возвращает false
193 Если (!FMath::IsNearlyEqual(Thickness, Other->Thickness))
195   Возвращает false
197 Если (!Color.Equals(Other->Color))
199   Возвращает false
201 Цикл — for(int32 VertexIndex = 0; VertexIndex < Vertices.Num(); VertexIndex++)
203   Если (!Vertices[VertexIndex].Equals(Other->Vertices[VertexIndex]))
205     Возвращает false
209 Возвращает true
```

<a id="sym-215407"></a>

## FLineStripScribbleNode::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 212 · function

```
bool FLineStripScribbleNode::Serialize(FArchive & Ar)
```

AST · строки 212–220

```
214 Если (!FScribbleNode::Serialize(Ar))
216   Возвращает false
218 Операция — Ar << LineStrips
219 Возвращает true
```

<a id="sym-215408"></a>

## FLineStripScribbleNode::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 222 · function

```
bool FLineStripScribbleNode::Identical(const FScribbleNode * Other,uint32 PortFlags) const
```

AST · строки 222–246

```
224 Если (!FScribbleNode::Identical(Other, PortFlags))
226   Возвращает false
229 Объявляет — const FLineStripScribbleNode* OtherNode = CastChecked<FLineStripScribbleNode>(Other);
230 Если (LineStrips.Num() != OtherNode->LineStrips.Num())
232   Возвращает false
235 Цикл — for (int32 LineStripIndex = 0; LineStripIndex < LineStrips.Num(); LineStripIndex++)
237   Объявляет — const FScribbleLineStrip& LineStrip = LineStrips[LineStripIndex];
238   Объявляет — const FScribbleLineStrip& OtherLineStrip = OtherNode->LineStrips[LineStripIndex];
239   Если (!LineStrip.Identical(&OtherLineStrip, PortFlags))
241     Возвращает false
245 Возвращает true
```

<a id="sym-215409"></a>

## FLineStripScribbleNode::OffsetPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 248 · function

```
void FLineStripScribbleNode::OffsetPosition(const FVector2f & InNewPosition)
```

AST · строки 248–275

```
250 Объявляет — const FVector2f CurrentPosition = GetPosition();
251 Если (InNewPosition.Equals(CurrentPosition, 0.001f))
253   Завершает вызов без значения
256 Вызывает Modify()
257 Вызывает IncrementChangeBracket()
259 Объявляет — FVector2f NewSize = FVector2f(1,1);
260 Объявляет — const FVector2f Delta = CurrentPosition - InNewPosition;
261 Перебор — for (FScribbleLineStrip& LineStrip : LineStrips)
263   Перебор — for (FVector2f& Vertex : LineStrip.Vertices)
265     Обновляет Vertex операцией += с Delta
266     Записывает в NewSize.X значение FMath::Max<float>(NewSize.X, Vertex.X)
267     Записывает в NewSize.Y значение FMath::Max<float>(NewSize.Y, Vertex.Y)
271 Вызывает SetPosition(InNewPosition)
272 Вызывает SetSize(NewSize)
274 Вызывает DecrementChangeBracket()
```

<a id="sym-215410"></a>

## FLineStripScribbleNode::DownSample

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 277 · function

```
bool FLineStripScribbleNode::DownSample(float InPrecision)
```

AST · строки 277–353

```
279 Вызывает Modify()
280 Вызывает IncrementChangeBracket()
282 Объявляет — TArray<FScribbleLineStrip> NewLineStrips;
283 Перебор — for (FScribbleLineStrip& LineStrip : LineStrips)
285   Объявляет — FScribbleLineStrip NewLineStrip;
286   Записывает в NewLineStrip.Color значение LineStrip.Color
287   Записывает в NewLineStrip.Thickness значение LineStrip.Thickness
289   Цикл — for (int32 Index = 0; Index < LineStrip.Vertices.Num(); Index++)
291     Объявляет — const FVector2f& Vertex = LineStrip.Vertices[Index];
292     Если (NewLineStrip.Vertices.IsEmpty())
294       Вызывает NewLineStrip.Vertices.Add(Vertex)
295       Переходит к следующей итерации — continue;
299     Объявляет — const FVector2f& LastVertex = NewLineStrip.Vertices.Last();
300     Если (FVector2f::Distance(Vertex, LastVertex) < InPrecision)
302       Вызывает NotifyGraphChanged()
303       Переходит к следующей итерации — continue;
306     Если (NewLineStrip.Vertices.Num() > 1)
310       Объявляет — const FVector2f& LastLastVertex = NewLineStrip.Vertices[NewLineStrip.Vertices.Num() - 2];
311       Объявляет — const FVector2f& PointOnSegment = FMath::ClosestPointOnSegment2D(LastVertex, LastLastVertex, Vertex);
312       Если (FVector2f::Distance(LastVertex, PointOnSegment) < InPrecision)
315         Объявляет — const FVector2f LastVertexWithSameDistance = LastLastVertex + (LastVertex - LastLastVertex).GetSafeNormal() * FVector2f::Distance(Vertex, LastLastVertex);
318         Вызывает NotifyGraphChanged()
319         Записывает в NewLineStrip.Vertices.Last() значение (LastVertexWithSameDistance + Vertex) * 0.5f
320         Переходит к следующей итерации — continue;
324     Вызывает NewLineStrip.Vertices.Add(Vertex)
328   Если (NewLineStrip.Vertices.Num() <= 1)
330     Вызывает NotifyGraphChanged()
331     Переходит к следующей итерации — continue;
335   Объявляет — FBox2f Bounds = FBox2f(EForceInit::ForceInit);
336   Перебор — for (const FVector2f& Vertex : NewLineStrip.Vertices)
338     Обновляет Bounds операцией += с Vertex
340   Если (Bounds.GetSize().X < InPrecision && Bounds.GetSize().Y < InPrecision)
342     Вызывает NotifyGraphChanged()
343     Переходит к следующей итерации — continue;
346   Вызывает NewLineStrips.Add(NewLineStrip)
349 Вызывает Swap(LineStrips, NewLineStrips)
350 Вызывает DecrementChangeBracket()
352 Возвращает !LineStrips.IsEmpty()
```

<a id="sym-215411"></a>

## FLineStripScribbleNode::GetContentBounds

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 355 · function

```
FBox2f FLineStripScribbleNode::GetContentBounds() const
```

AST · строки 355–366

```
357 Объявляет — FBox2f Bounds(EForceInit::ForceInit);
358 Перебор — for (const FScribbleLineStrip& LineStrip : LineStrips)
360   Перебор — for (const FVector2f& Vertex : LineStrip.Vertices)
362     Обновляет Bounds операцией += с Vertex
365 Возвращает Bounds
```

<a id="sym-215412"></a>

## FLineStripScribbleNode::OnPaint

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 370 · function

```
int32 FLineStripScribbleNode::OnPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bSelected,float InZoomAmount) const
```

AST · строки 370–477

```
373 Объявляет — int32 LastLayerId = FScribbleNode::OnPaint(InAllottedGeometry, OutDrawElements, InLayerId, InWidgetStyle, bSelected, InZoomAmount);
375 Объявляет — const FPaintGeometry PaintGeometry = InAllottedGeometry.ToPaintGeometry();
377 Объявляет — TOptional<FSlateResourceHandle> WhiteBrushResourceHandle;
378 Цикл — for (int32 LineStripIndex = 0; LineStripIndex < LineStrips.Num(); LineStripIndex++)
380   Объявляет — const FScribbleLineStrip& LineStrip = LineStrips[LineStripIndex];
381   Если (LineStrip.Vertices.Num() < 2)
383     Переходит к следующей итерации — continue;
385   Объявляет — FLinearColor Color = LineStrip.Color;
386   Если (bSelected)
388     Записывает в Color значение UScribbleEditorSettings::Get()->SelectionColor
391   Объявляет — const float Thickness = LineStrip.Thickness * InZoomAmount;
392   Если (Thickness < 0.75f)
394     Переходит к следующей итерации — continue;
397   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LastLayerId, PaintGeometry, LineStrip.Vertices, ESlateDrawEffect::None, Color, false, Thickness)
399   Если (Thickness > 4.f && LineStrip.Vertices.Num() > 2)
401     Вызывает VertexBuffer.Reset()
402     Вызывает IndexBuffer.Reset()
403     Вызывает VertexBuffer.Reserve((LineStrip.Vertices.Num() - 1) * 3)
404     Вызывает IndexBuffer.Reserve((LineStrip.Vertices.Num() - 1) * 3)
406     Объявляет — const FSlateRenderTransform& Transform = PaintGeometry.GetAccumulatedRenderTransform();
408     Объявляет — const float HalfThickness = LineStrip.Thickness * 0.5f;
409     Объявляет — const FColor CustomVertColor = Color.ToFColor(true);
410     Объявляет — const FVector2f* VertexA = &LineStrip.Vertices[0];
411     Объявляет — const FVector2f* VertexB = VertexA + 1;
412     Объявляет — const FVector2f* VertexC = VertexB + 1;
413     Цикл — for (int32 Index = 2; Index < LineStrip.Vertices.Num(); Index++)
417       Объявляет — const FVector2f DeltaABUnit = ((*VertexA) - (*VertexB)).GetSafeNormal();
418       Объявляет — const FVector2f NormalAB(-DeltaABUnit.Y, DeltaABUnit.X);
419       Объявляет — const FVector2f DeltaCBUnit = ((*VertexC) - (*VertexB)).GetSafeNormal();
420       Объявляет — const FVector2f NormalCB(-DeltaCBUnit.Y, DeltaCBUnit.X);
422       Объявляет — const float Dot = FMath::Abs<float>(DeltaABUnit.Dot(DeltaCBUnit));
423       Если (Dot < 1.f)
425         Объявляет — float FlipA = 1.f;
426         Если (DeltaCBUnit.Dot(NormalAB) > 0)
428           Записывает в FlipA значение -1.f
430         Объявляет — float FlipB = 1.f;
431         Если (DeltaABUnit.Dot(NormalCB) > 0)
433           Записывает в FlipB значение -1.f
436         Объявляет — FVector2f CornerB1 = (*VertexB) + NormalAB * HalfThickness * FlipA;
437         Объявляет — FVector2f CornerB2 = (*VertexB) + NormalCB * HalfThickness * FlipB;
438         Объявляет — FVector2f CornerB3 = (*VertexB) - NormalAB * HalfThickness * FlipA;
439         Объявляет — FVector2f CornerB4 = (*VertexB) - NormalCB * HalfThickness * FlipB;
441         Вызывает IndexBuffer.Add(VertexBuffer.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>( Transform, CornerB1, {0.f,0.f}, CustomVertColor )))
447         Вызывает IndexBuffer.Add(VertexBuffer.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>( Transform, CornerB2, {0.f,0.f}, CustomVertColor )))
453         Вызывает IndexBuffer.Add(VertexBuffer.Add(FSlateVertex::Make<ESlateVertexRounding::Disabled>( Transform, FMath::Lerp(CornerB3, CornerB4, 0.5f), {0.f,0.f}, CustomVertColor )))
461       Записывает в VertexA значение VertexB
462       Записывает в VertexB значение VertexC
463       Операция — VertexC++
466     Если (!VertexBuffer.IsEmpty() && !IndexBuffer.IsEmpty())
468       Если (!WhiteBrushResourceHandle.IsSet())
470         Записывает в WhiteBrushResourceHandle значение FSlateApplication::Get().GetRenderer()->GetResourceHandle(*FAppStyle::GetBrush("WhiteBrush"))
472       Вызывает FSlateDrawElement::MakeCustomVerts(OutDrawElements, LastLayerId, WhiteBrushResourceHandle.GetValue(), VertexBuffer, IndexBuffer, nullptr, 0, 0)
476 Возвращает LastLayerId
```

<a id="sym-215413"></a>

## FLineStripScribbleNode::AppendMouseEvent

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 479 · function

```
bool FLineStripScribbleNode::AppendMouseEvent(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FVector2f & InPanelPosition)
```

AST · строки 479–503

```
481 Если (LineStrips.IsEmpty())
483   Возвращает false
486 Объявляет — const FVector2f PositionInNode = InPanelPosition - GetPosition();
488 Объявляет — FScribbleLineStrip& LineStrip = LineStrips.Last();
489 Если (!LineStrip.Vertices.IsEmpty())
491   Если (LineStrip.Vertices.Last().Equals(PositionInNode, 1.f))
493     Возвращает false
497 Вызывает LineStrip.Vertices.Add(PositionInNode)
498 Вызывает SetSize({ FMath::Max<float>(Size.X, PositionInNode.X), FMath::Max<float>(Size.Y, PositionInNode.Y) })
502 Возвращает true
```

<a id="sym-215414"></a>

## FLineStripScribbleNode::IntersectsCursorPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleNode.cpp, строка 505 · function

```
bool FLineStripScribbleNode::IntersectsCursorPosition(const FVector2f & InLocalPosition) const
```

AST · строки 505–522

```
507 Перебор — for (const FScribbleLineStrip& LineStrip : LineStrips)
509   Цикл — for (int32 Index = 1; Index < LineStrip.Vertices.Num(); Index++)
511     Объявляет — const FVector2f& VertexA = LineStrip.Vertices[Index-1];
512     Объявляет — const FVector2f& VertexB = LineStrip.Vertices[Index];
513     Объявляет — const FVector2f& PointOnSegment = FMath::ClosestPointOnSegment2D(InLocalPosition, VertexA, VertexB);
514     Объявляет — const float Distance = FVector2f::Distance(InLocalPosition, PointOnSegment);
515     Если (Distance < LineStrip.Thickness + 8.f)
517       Возвращает true
521 Возвращает false
```

<a id="sym-215415"></a>

## UScribbleEditorSettings::UScribbleEditorSettings

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleSettings.cpp, строка 7 · function

```
UScribbleEditorSettings::UScribbleEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–17

```
8 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , Color(FLinearColor::Blue) , SelectionColor(FColor::FromHex(TEXT("515151FF"))) , AnchorColor(FColor::FromHex(TEXT("515151FF"))) , Thickness(4.f) , Precision(3.f)
16 Пустое тело функции.
```

<a id="sym-215416"></a>

## UScribbleEditorSettings::GetSmoothing

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleSettings.cpp, строка 21 · function

```
float UScribbleEditorSettings::GetSmoothing() const
```

AST · строки 21–24

```
23 Возвращает FMath::Clamp((Precision - 2.f) / 12.f, 0.0f, 1.0f)
```

<a id="sym-215417"></a>

## UScribbleEditorSettings::SetSmoothing

Plugins/Experimental/Animation/Scribble/Source/Scribble/Private/ScribbleSettings.cpp, строка 26 · function

```
void UScribbleEditorSettings::SetSmoothing(float InValue)
```

AST · строки 26–29

```
28 Записывает в Precision значение 2.f + InValue * 12.f
```

<a id="sym-215418"></a>

## FScribbleGraphData::FScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 26 · function

```
FScribbleGraphData::FScribbleGraphData()
```

AST · строки 26–32

```
27 Инициализирует — : ViewOffset(FVector2f::ZeroVector) , ZoomAmount(1.f) , ChangeBracket(0) , AccumulatedChanges(0)
31 Пустое тело функции.
```

<a id="sym-215419"></a>

## FScribbleGraphData::Reset

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 34 · prototype

```
UE_API void FScribbleGraphData::Reset()
```

[Разбор связанной реализации](symbols-0216.md#sym-215357)

<a id="sym-215420"></a>

## FScribbleGraphData::IsEmpty

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 35 · prototype

```
UE_API bool FScribbleGraphData::IsEmpty() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215358)

<a id="sym-215421"></a>

## FScribbleGraphData::NumNodes

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 36 · prototype

```
UE_API int32 FScribbleGraphData::NumNodes() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215359)

<a id="sym-215422"></a>

## FScribbleGraphData::GetNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 37 · prototype

```
UE_API FScribbleNode * FScribbleGraphData::GetNode(int32 InNodeIndex)
```

[Разбор связанной реализации](symbols-0216.md#sym-215360)

<a id="sym-215423"></a>

## FScribbleGraphData::GetNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 38 · prototype

```
UE_API const FScribbleNode * FScribbleGraphData::GetNode(int32 InNodeIndex) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215361)

<a id="sym-215424"></a>

## FScribbleGraphData::GetNodePtr

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 39 · prototype

```
UE_API TSharedPtr<FScribbleNode> FScribbleGraphData::GetNodePtr(int32 InNodeIndex) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215362)

<a id="sym-215425"></a>

## FScribbleGraphData::FindNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 40 · prototype

```
UE_API FScribbleNode * FScribbleGraphData::FindNode(const FGuid & InId)
```

[Разбор связанной реализации](symbols-0216.md#sym-215363)

<a id="sym-215426"></a>

## FScribbleGraphData::FindNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 41 · prototype

```
UE_API const FScribbleNode * FScribbleGraphData::FindNode(const FGuid & InId) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215364)

<a id="sym-215427"></a>

## FScribbleGraphData::FindNodePtr

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 42 · prototype

```
UE_API TSharedPtr<FScribbleNode> FScribbleGraphData::FindNodePtr(const FGuid & InId) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215365)

<a id="sym-215428"></a>

## FScribbleGraphData::operator []

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 43 · prototype

```
UE_API FScribbleNode * FScribbleGraphData::operator [](int32 InNodeIndex)
```

[Разбор связанной реализации](symbols-0216.md#sym-215366)

<a id="sym-215429"></a>

## FScribbleGraphData::operator []

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 44 · prototype

```
UE_API const FScribbleNode * FScribbleGraphData::operator [](int32 InNodeIndex) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215367)

<a id="sym-215430"></a>

## FScribbleGraphData::begin

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 45 · function

```
TArray<TSharedPtr<FScribbleNode>>::RangedForIteratorType FScribbleGraphData::begin()
```

Возвращает результат Nodes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Nodes.begin()
```

<a id="sym-215431"></a>

## FScribbleGraphData::end

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 46 · function

```
TArray<TSharedPtr<FScribbleNode>>::RangedForIteratorType FScribbleGraphData::end()
```

Возвращает результат Nodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Nodes.end()
```

<a id="sym-215432"></a>

## FScribbleGraphData::begin

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 47 · function

```
TArray<TSharedPtr<FScribbleNode>>::RangedForConstIteratorType FScribbleGraphData::begin() const
```

Возвращает результат Nodes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Nodes.begin()
```

<a id="sym-215433"></a>

## FScribbleGraphData::end

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 48 · function

```
TArray<TSharedPtr<FScribbleNode>>::RangedForConstIteratorType FScribbleGraphData::end() const
```

Возвращает результат Nodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Nodes.end()
```

<a id="sym-215434"></a>

## FScribbleGraphData::AddNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 50 · prototype

```
UE_API FGuid FScribbleGraphData::AddNode(const TSharedPtr<FScribbleNode> & InNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215368)

<a id="sym-215435"></a>

## FScribbleGraphData::RemoveNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 51 · prototype

```
UE_API bool FScribbleGraphData::RemoveNode(const TSharedPtr<FScribbleNode> & InNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215369)

<a id="sym-215436"></a>

## FScribbleGraphData::RemoveNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 52 · prototype

```
UE_API bool FScribbleGraphData::RemoveNode(const FGuid & InId)
```

[Разбор связанной реализации](symbols-0216.md#sym-215370)

<a id="sym-215437"></a>

## FScribbleGraphData::SupportsAnchors

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 54 · prototype

```
UE_API bool FScribbleGraphData::SupportsAnchors() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215371)

<a id="sym-215438"></a>

## FScribbleGraphData::GetCurrentAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 55 · prototype

```
UE_API FName FScribbleGraphData::GetCurrentAnchor() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215372)

<a id="sym-215439"></a>

## FScribbleGraphData::ResolveAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 56 · prototype

```
UE_API TOptional<FVector2f> FScribbleGraphData::ResolveAnchor(const FName & InName) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215381)

<a id="sym-215440"></a>

## FScribbleGraphData::GroupNodes

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 58 · prototype

```
UE_API TSharedPtr<FScribbleNode> FScribbleGraphData::GroupNodes(const TArray<TSharedPtr<FScribbleNode>> & InNodes)
```

[Разбор связанной реализации](symbols-0216.md#sym-215373)

<a id="sym-215441"></a>

## FScribbleGraphData::UngroupNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 59 · prototype

```
UE_API TArray<TSharedPtr<FScribbleNode>> FScribbleGraphData::UngroupNode(const TSharedPtr<FScribbleNode> & InNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215374)

<a id="sym-215442"></a>

## FScribbleGraphData::OnModify

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 61 · function

```
FSimpleMulticastDelegate & FScribbleGraphData::OnModify()
```

Границы Ctags · строки 61–61

```
61 Возвращает OnModifyEvent
```

<a id="sym-215443"></a>

## FScribbleGraphData::OnChanged

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 62 · function

```
FSimpleMulticastDelegate & FScribbleGraphData::OnChanged()
```

Границы Ctags · строки 62–62

```
62 Возвращает OnChangedEvent
```

<a id="sym-215444"></a>

## FScribbleGraphData::OnGetCurrentAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 63 · function

```
FScribbleGetCurrentAnchor & FScribbleGraphData::OnGetCurrentAnchor()
```

Границы Ctags · строки 63–63

```
63 Возвращает GetCurrentAnchorDelegate
```

<a id="sym-215445"></a>

## FScribbleGraphData::OnResolveAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 64 · function

```
FScribbleResolveAnchor & FScribbleGraphData::OnResolveAnchor()
```

Границы Ctags · строки 64–64

```
64 Возвращает ResolveAnchorDelegate
```

<a id="sym-215446"></a>

## FScribbleGraphData::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 66 · prototype

```
UE_API bool FScribbleGraphData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0216.md#sym-215375)

<a id="sym-215447"></a>

## FScribbleGraphData::Modify

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 67 · prototype

```
UE_API void FScribbleGraphData::Modify()
```

[Разбор связанной реализации](symbols-0216.md#sym-215378)

<a id="sym-215448"></a>

## FScribbleGraphData::GetViewOffset

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 69 · function

```
const FVector2f & FScribbleGraphData::GetViewOffset() const
```

Границы Ctags · строки 69–69

```
69 Возвращает ViewOffset
```

<a id="sym-215449"></a>

## FScribbleGraphData::GetZoomAmount

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 70 · function

```
float FScribbleGraphData::GetZoomAmount() const
```

AST · строки 70–70

```
70 Возвращает ZoomAmount
```

<a id="sym-215450"></a>

## FScribbleGraphData::SetView

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 71 · prototype

```
UE_API void FScribbleGraphData::SetView(const FVector2f & InViewOffset,float InZoomAmount)
```

[Разбор связанной реализации](symbols-0216.md#sym-215379)

<a id="sym-215451"></a>

## FScribbleGraphData::IncrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 75 · prototype

```
UE_API void FScribbleGraphData::IncrementChangeBracket()
```

[Разбор связанной реализации](symbols-0216.md#sym-215376)

<a id="sym-215452"></a>

## FScribbleGraphData::DecrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 76 · prototype

```
UE_API void FScribbleGraphData::DecrementChangeBracket()
```

[Разбор связанной реализации](symbols-0216.md#sym-215377)

<a id="sym-215453"></a>

## FScribbleGraphData::NotifyChanged

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 77 · prototype

```
UE_API void FScribbleGraphData::NotifyChanged()
```

[Разбор связанной реализации](symbols-0216.md#sym-215380)

<a id="sym-215454"></a>

## FScribbleGraph::FScribbleGraph

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 106 · function

```
FScribbleGraph::FScribbleGraph()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-215455"></a>

## FScribbleGraph::Reset

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 110 · prototype

```
UE_API void FScribbleGraph::Reset()
```

[Разбор связанной реализации](symbols-0216.md#sym-215382)

<a id="sym-215456"></a>

## FScribbleGraph::IsValid

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 111 · prototype

```
UE_API bool FScribbleGraph::IsValid() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215383)

<a id="sym-215457"></a>

## FScribbleGraph::GetData

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 112 · prototype

```
UE_API FScribbleGraphData * FScribbleGraph::GetData()
```

[Разбор связанной реализации](symbols-0216.md#sym-215384)

<a id="sym-215458"></a>

## FScribbleGraph::GetData

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 113 · prototype

```
UE_API const FScribbleGraphData * FScribbleGraph::GetData() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215385)

<a id="sym-215459"></a>

## FScribbleGraph::GetDataPtr

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 114 · function

```
TSharedPtr<FScribbleGraphData> FScribbleGraph::GetDataPtr() const
```

AST · строки 114–114

```
114 Возвращает Data
```

<a id="sym-215460"></a>

## FScribbleGraph::GetOrCreateDataPtr

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 115 · prototype

```
UE_API TSharedPtr<FScribbleGraphData> FScribbleGraph::GetOrCreateDataPtr()
```

[Разбор связанной реализации](symbols-0216.md#sym-215386)

<a id="sym-215461"></a>

## FScribbleGraph::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 117 · prototype

```
UE_API bool FScribbleGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0216.md#sym-215387)

<a id="sym-215462"></a>

## FScribbleGraph::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 118 · prototype

```
bool FScribbleGraph::Identical(const FScribbleGraph * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215388)

<a id="sym-215463"></a>

## operator <<

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleGraph.h, строка 120 · function

```
FArchive & operator <<(FArchive & Ar,FScribbleGraph & P)
```

Границы Ctags · строки 120–124

```
122 Вызывает P.Serialize(Ar)
123 Возвращает Ar
```

<a id="sym-215464"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FScribbleNodeDimensionsChanged,const FVector2f &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FScribbleNodeDimensionsChanged,const FVector2f &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-215465"></a>

## FScribbleNode::FScribbleNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 70 · function

```
FScribbleNode::FScribbleNode()
```

AST · строки 70–80

```
71 Инициализирует — : Type(EScribbleNodeType::Invalid) , Guid(FGuid()) , Anchor(NAME_None) , Position(FVector2f::ZeroVector) , RelativePosition(FVector2f::ZeroVector) , Size(1,1) , ChangeBracket(0) , AccumulatedChanges(0)
79 Пустое тело функции.
```

<a id="sym-215466"></a>

## FScribbleNode::FScribbleNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 82 · function

```
FScribbleNode::FScribbleNode(const EScribbleNodeType::Type & InType)
```

AST · строки 82–92

```
83 Инициализирует — : Type(InType) , Guid(FGuid::NewGuid()) , Anchor(NAME_None) , Position(FVector2f::ZeroVector) , RelativePosition(FVector2f::ZeroVector) , Size(1,1) , ChangeBracket(0) , AccumulatedChanges(0)
91 Пустое тело функции.
```

<a id="sym-215467"></a>

## FScribbleNode::~FScribbleNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 94 · function

```
FScribbleNode::~FScribbleNode()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-215468"></a>

## FScribbleNode::GetType

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 98 · function

```
const EScribbleNodeType::Type FScribbleNode::GetType() const
```

AST · строки 98–98

```
98 Возвращает Type
```

<a id="sym-215469"></a>

## FScribbleNode::GetId

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 99 · function

```
const FGuid & FScribbleNode::GetId() const
```

Границы Ctags · строки 99–99

```
99 Возвращает Guid
```

<a id="sym-215470"></a>

## FScribbleNode::GetAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 100 · function

```
const FName & FScribbleNode::GetAnchor() const
```

Границы Ctags · строки 100–100

```
100 Возвращает Anchor
```

<a id="sym-215471"></a>

## FScribbleNode::SetAnchor

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 101 · prototype

```
UE_API void FScribbleNode::SetAnchor(const FName & InAnchor)
```

[Разбор связанной реализации](symbols-0216.md#sym-215391)

<a id="sym-215472"></a>

## FScribbleNode::GetPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 103 · prototype

```
UE_API FVector2f FScribbleNode::GetPosition(bool bResolveAnchor=true) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215392)

<a id="sym-215473"></a>

## FScribbleNode::GetRelativePosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 104 · function

```
const FVector2f & FScribbleNode::GetRelativePosition() const
```

Границы Ctags · строки 104–104

```
104 Возвращает RelativePosition
```

<a id="sym-215474"></a>

## FScribbleNode::SetPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 105 · prototype

```
UE_API void FScribbleNode::SetPosition(const FVector2f & InPosition)
```

[Разбор связанной реализации](symbols-0216.md#sym-215393)

<a id="sym-215475"></a>

## FScribbleNode::OffsetPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 106 · function

```
void FScribbleNode::OffsetPosition(const FVector2f & InNewPosition)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-215476"></a>

## FScribbleNode::GetContentBounds

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 107 · function

```
FBox2f FScribbleNode::GetContentBounds() const
```

Возвращает результат FBox2f с аргументами EForceInit::ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает FBox2f(EForceInit::ForceInitToZero)
```

<a id="sym-215477"></a>

## FScribbleNode::GetSize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 108 · function

```
const FVector2f & FScribbleNode::GetSize() const
```

Границы Ctags · строки 108–108

```
108 Возвращает Size
```

<a id="sym-215478"></a>

## FScribbleNode::SetSize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 109 · prototype

```
UE_API void FScribbleNode::SetSize(const FVector2f & InSize)
```

[Разбор связанной реализации](symbols-0216.md#sym-215395)

<a id="sym-215479"></a>

## FScribbleNode::DownSample

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 110 · function

```
bool FScribbleNode::DownSample(float InPrecision)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-215480"></a>

## FScribbleNode::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 112 · prototype

```
UE_API bool FScribbleNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0216.md#sym-215396)

<a id="sym-215481"></a>

## FScribbleNode::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 113 · prototype

```
UE_API bool FScribbleNode::Identical(const FScribbleNode * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215397)

<a id="sym-215482"></a>

## FScribbleNode::OnPositionChanged

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 115 · function

```
FScribbleNodeDimensionsChanged & FScribbleNode::OnPositionChanged()
```

Границы Ctags · строки 115–115

```
115 Возвращает PositionChangedEvent
```

<a id="sym-215483"></a>

## FScribbleNode::OnSizeChanged

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 116 · function

```
FScribbleNodeDimensionsChanged & FScribbleNode::OnSizeChanged()
```

Границы Ctags · строки 116–116

```
116 Возвращает SizeChangedEvent
```

<a id="sym-215484"></a>

## FScribbleNode::OnPaint

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 119 · prototype

```
UE_API int32 FScribbleNode::OnPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bSelected,float InZoomAmount) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215398)

<a id="sym-215485"></a>

## FScribbleNode::AppendMouseEvent

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 120 · function

```
bool FScribbleNode::AppendMouseEvent(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FVector2f & InPanelPosition)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-215486"></a>

## FScribbleNode::IntersectsCursorPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 121 · function

```
bool FScribbleNode::IntersectsCursorPosition(const FVector2f & InLocalPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-215487"></a>

## FScribbleNode::IsClassOf

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 124 · function

```
bool FScribbleNode::IsClassOf(const FScribbleNode * InNode)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–127

```
126 Возвращает true
```

<a id="sym-215488"></a>

## FScribbleNode::GetScriptStruct

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 129 · function

```
UScriptStruct * FScribbleNode::GetScriptStruct() const
```

Возвращает результат FScribbleNode::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает FScribbleNode::StaticStruct()
```

<a id="sym-215489"></a>

## FScribbleNode::IsA

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 131 · function

```
bool FScribbleNode::IsA(const UScriptStruct * InScriptStruct) const
```

AST · строки 131–134

```
133 Возвращает GetScriptStruct()->IsChildOf(InScriptStruct)
```

<a id="sym-215490"></a>

## FScribbleNode::IsA

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 137 · function

```
bool FScribbleNode::IsA() const
```

Возвращает результат T::IsClassOf с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает T::IsClassOf(this)
```

<a id="sym-215491"></a>

## Cast

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 140 · function

```
const T * Cast(const FScribbleNode * InNode)
```

AST · строки 140–150

```
142 Если (InNode)
144   Если (InNode->IsA<T>())
146     Возвращает static_cast<const T*>(InNode)
149 Возвращает nullptr
```

<a id="sym-215492"></a>

## Cast

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 153 · function

```
T * Cast(FScribbleNode * InNode)
```

AST · строки 153–163

```
155 Если (InNode)
157   Если (InNode->IsA<T>())
159     Возвращает static_cast<T*>(InNode)
162 Возвращает nullptr
```

<a id="sym-215493"></a>

## CastChecked

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 166 · function

```
const T * CastChecked(const FScribbleNode * InNode)
```

AST · строки 166–171

```
168 Объявляет — const T* Node = Cast<T>(InNode);
169 Вызывает check(Node)
170 Возвращает Node
```

<a id="sym-215494"></a>

## CastChecked

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 174 · function

```
T * CastChecked(FScribbleNode * InNode)
```

AST · строки 174–179

```
176 Объявляет — T* Node = Cast<T>(InNode);
177 Вызывает check(Node)
178 Возвращает Node
```

<a id="sym-215495"></a>

## FScribbleNode::GetGraph

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 181 · prototype

```
UE_API const FScribbleGraphData * FScribbleNode::GetGraph() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215399)

<a id="sym-215496"></a>

## FScribbleNode::GetGraph

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 182 · prototype

```
UE_API FScribbleGraphData * FScribbleNode::GetGraph()
```

[Разбор связанной реализации](symbols-0216.md#sym-215400)

<a id="sym-215497"></a>

## FScribbleNode::Modify

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 186 · prototype

```
UE_API void FScribbleNode::Modify()
```

[Разбор связанной реализации](symbols-0216.md#sym-215401)

<a id="sym-215498"></a>

## FScribbleNode::IncrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 187 · prototype

```
UE_API void FScribbleNode::IncrementChangeBracket()
```

[Разбор связанной реализации](symbols-0216.md#sym-215402)

<a id="sym-215499"></a>

## FScribbleNode::DecrementChangeBracket

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 188 · prototype

```
UE_API void FScribbleNode::DecrementChangeBracket()
```

[Разбор связанной реализации](symbols-0216.md#sym-215403)

<a id="sym-215500"></a>

## FScribbleNode::NotifyGraphChanged

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 189 · prototype

```
UE_API void FScribbleNode::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-0216.md#sym-215404)

<a id="sym-215501"></a>

## FScribbleNode::UpdateRelativePosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 191 · prototype

```
void FScribbleNode::UpdateRelativePosition(const FVector2f & InAbsolutePosition)
```

[Разбор связанной реализации](symbols-0216.md#sym-215394)

<a id="sym-215502"></a>

## FScribbleLineStrip::FScribbleLineStrip

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 229 · function

```
FScribbleLineStrip::FScribbleLineStrip()
```

AST · строки 229–233

```
230 Инициализирует — : Thickness(1.f) , Color(FLinearColor::White)
232 Пустое тело функции.
```

<a id="sym-215503"></a>

## FScribbleLineStrip::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 244 · prototype

```
UE_API bool FScribbleLineStrip::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0216.md#sym-215405)

<a id="sym-215504"></a>

## FScribbleLineStrip::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 245 · prototype

```
UE_API bool FScribbleLineStrip::Identical(const FScribbleLineStrip * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215406)

<a id="sym-215505"></a>

## operator <<

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 247 · function

```
FArchive & operator <<(FArchive & Ar,FScribbleLineStrip & P)
```

Границы Ctags · строки 247–251

```
249 Вызывает P.Serialize(Ar)
250 Возвращает Ar
```

<a id="sym-215506"></a>

## FLineStripScribbleNode::FLineStripScribbleNode

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 260 · function

```
FLineStripScribbleNode FLineStripScribbleNode::FLineStripScribbleNode()
```

AST · строки 260–263

```
261 Инициализирует — : FScribbleNode(EScribbleNodeType::LineStrip)
262 Пустое тело функции.
```

<a id="sym-215507"></a>

## FLineStripScribbleNode::Serialize

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 268 · prototype

```
UE_API bool FLineStripScribbleNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0216.md#sym-215407)

<a id="sym-215508"></a>

## FLineStripScribbleNode::Identical

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 269 · prototype

```
UE_API bool FLineStripScribbleNode::Identical(const FScribbleNode * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215408)

<a id="sym-215509"></a>

## FLineStripScribbleNode::OffsetPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 270 · prototype

```
UE_API void FLineStripScribbleNode::OffsetPosition(const FVector2f & InNewPosition)
```

[Разбор связанной реализации](symbols-0216.md#sym-215409)

<a id="sym-215510"></a>

## FLineStripScribbleNode::DownSample

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 271 · prototype

```
UE_API bool FLineStripScribbleNode::DownSample(float InPrecision)
```

[Разбор связанной реализации](symbols-0216.md#sym-215410)

<a id="sym-215511"></a>

## FLineStripScribbleNode::GetContentBounds

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 272 · prototype

```
UE_API FBox2f FLineStripScribbleNode::GetContentBounds() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215411)

<a id="sym-215512"></a>

## FLineStripScribbleNode::OnPaint

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 275 · prototype

```
UE_API int32 FLineStripScribbleNode::OnPaint(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bSelected,float InZoomAmount) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215412)

<a id="sym-215513"></a>

## FLineStripScribbleNode::AppendMouseEvent

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 276 · prototype

```
UE_API bool FLineStripScribbleNode::AppendMouseEvent(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FVector2f & InPanelPosition)
```

[Разбор связанной реализации](symbols-0216.md#sym-215413)

<a id="sym-215514"></a>

## FLineStripScribbleNode::IntersectsCursorPosition

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleNode.h, строка 277 · prototype

```
UE_API bool FLineStripScribbleNode::IntersectsCursorPosition(const FVector2f & InLocalPosition) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215414)

<a id="sym-215515"></a>

## FScribbleObjectVersion::FScribbleObjectVersion

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleObjectVersion.h, строка 26 · function

```
FScribbleObjectVersion::FScribbleObjectVersion()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-215516"></a>

## UScribbleEditorSettings::GetSmoothing

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleSettings.h, строка 52 · prototype

```
UE_API float UScribbleEditorSettings::GetSmoothing() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215416)

<a id="sym-215517"></a>

## UScribbleEditorSettings::SetSmoothing

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleSettings.h, строка 53 · prototype

```
UE_API void UScribbleEditorSettings::SetSmoothing(float InValue)
```

[Разбор связанной реализации](symbols-0216.md#sym-215417)

<a id="sym-215518"></a>

## UScribbleEditorSettings::PostEditChangeProperty

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleSettings.h, строка 55 · function

```
void UScribbleEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 55–66

```
57 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
59 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
62   Вызывает SaveConfig()
65 Вызывает OnSettingChanged().Broadcast(this, PropertyChangedEvent)
```

<a id="sym-215519"></a>

## UScribbleEditorSettings::Get

Plugins/Experimental/Animation/Scribble/Source/Scribble/Public/ScribbleSettings.h, строка 69 · function

```
UScribbleEditorSettings * UScribbleEditorSettings::Get()
```

AST · строки 69–69

```
69 Возвращает GetMutableDefault<UScribbleEditorSettings>()
```

<a id="sym-215520"></a>

## FScribbleZoomLevelsContainer::FScribbleZoomLevelEntry::FScribbleZoomLevelEntry

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 33 · function

```
FScribbleZoomLevelsContainer::FScribbleZoomLevelEntry::FScribbleZoomLevelEntry(float InZoomAmount,const FText & InDisplayText,EGraphRenderingLOD::Type InLOD)
```

AST · строки 33–38

```
34 Инициализирует — : DisplayText(FText::Format(NSLOCTEXT("GraphEditor", "Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount) , LOD(InLOD)
37 Пустое тело функции.
```

<a id="sym-215521"></a>

## FScribbleZoomLevelsContainer::FScribbleZoomLevelsContainer

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 46 · function

```
FScribbleZoomLevelsContainer::FScribbleZoomLevelsContainer()
```

AST · строки 46–71

```
48 Вызывает ZoomLevels.Reserve(22)
49 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.025f, FText::FromString(TEXT("-14")), EGraphRenderingLOD::LowestDetail))
50 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.070f, FText::FromString(TEXT("-13")), EGraphRenderingLOD::LowestDetail))
51 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.100f, FText::FromString(TEXT("-12")), EGraphRenderingLOD::LowestDetail))
52 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.125f, FText::FromString(TEXT("-11")), EGraphRenderingLOD::LowestDetail))
53 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.150f, FText::FromString(TEXT("-10")), EGraphRenderingLOD::LowestDetail))
54 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.175f, FText::FromString(TEXT("-9")), EGraphRenderingLOD::LowestDetail))
55 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.200f, FText::FromString(TEXT("-8")), EGraphRenderingLOD::LowestDetail))
56 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.225f, FText::FromString(TEXT("-7")), EGraphRenderingLOD::LowDetail))
57 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.250f, FText::FromString(TEXT("-6")), EGraphRenderingLOD::LowDetail))
58 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.375f, FText::FromString(TEXT("-5")), EGraphRenderingLOD::MediumDetail))
59 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.500f, FText::FromString(TEXT("-4")), EGraphRenderingLOD::MediumDetail))
60 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.675f, FText::FromString(TEXT("-3")), EGraphRenderingLOD::MediumDetail))
61 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.750f, FText::FromString(TEXT("-2")), EGraphRenderingLOD::DefaultDetail))
62 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(0.875f, FText::FromString(TEXT("-1")), EGraphRenderingLOD::DefaultDetail))
63 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(1.000f, FText::FromString(TEXT("1:1")), EGraphRenderingLOD::DefaultDetail))
64 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(1.250f, FText::FromString(TEXT("+1")), EGraphRenderingLOD::DefaultDetail))
65 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(1.375f, FText::FromString(TEXT("+2")), EGraphRenderingLOD::DefaultDetail))
66 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(1.500f, FText::FromString(TEXT("+3")), EGraphRenderingLOD::FullyZoomedIn))
67 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(1.675f, FText::FromString(TEXT("+4")), EGraphRenderingLOD::FullyZoomedIn))
68 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(1.750f, FText::FromString(TEXT("+5")), EGraphRenderingLOD::FullyZoomedIn))
69 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(1.875f, FText::FromString(TEXT("+6")), EGraphRenderingLOD::FullyZoomedIn))
70 Вызывает ZoomLevels.Add(FScribbleZoomLevelEntry(2.000f, FText::FromString(TEXT("+7")), EGraphRenderingLOD::FullyZoomedIn))
```

<a id="sym-215522"></a>

## FScribbleZoomLevelsContainer::GetZoomAmount

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 73 · function

```
float FScribbleZoomLevelsContainer::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 73–77

```
75 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
76 Возвращает ZoomLevels[InZoomLevel].ZoomAmount
```

<a id="sym-215523"></a>

## FScribbleZoomLevelsContainer::GetNearestZoomLevel

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 79 · function

```
int32 FScribbleZoomLevelsContainer::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 79–90

```
81 Цикл — for (int32 ZoomLevelIndex=0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex)
83   Если (InZoomAmount <= GetZoomAmount(ZoomLevelIndex))
85     Возвращает ZoomLevelIndex
89 Возвращает GetDefaultZoomLevel()
```

<a id="sym-215524"></a>

## FScribbleZoomLevelsContainer::GetZoomText

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 92 · function

```
FText FScribbleZoomLevelsContainer::GetZoomText(int32 InZoomLevel) const
```

AST · строки 92–96

```
94 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
95 Возвращает ZoomLevels[InZoomLevel].DisplayText
```

<a id="sym-215525"></a>

## FScribbleZoomLevelsContainer::GetNumZoomLevels

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 98 · function

```
int32 FScribbleZoomLevelsContainer::GetNumZoomLevels() const
```

Возвращает результат ZoomLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ZoomLevels.Num()
```

<a id="sym-215526"></a>

## FScribbleZoomLevelsContainer::GetDefaultZoomLevel

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 103 · function

```
int32 FScribbleZoomLevelsContainer::GetDefaultZoomLevel() const
```

AST · строки 103–106

```
105 Возвращает 14
```

<a id="sym-215527"></a>

## FScribbleZoomLevelsContainer::GetLOD

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 108 · function

```
EGraphRenderingLOD::Type FScribbleZoomLevelsContainer::GetLOD(int32 InZoomLevel) const
```

AST · строки 108–112

```
110 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
111 Возвращает ZoomLevels[InZoomLevel].LOD
```

<a id="sym-215528"></a>

## SScribbleGraphPanel::SScribbleGraphPanel

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 118 · function

```
SScribbleGraphPanel::SScribbleGraphPanel()
```

AST · строки 118–123

```
119 Инициализирует — : ScribbleGraphObj(nullptr) , bAllowNavigation(true) , RoundedFrameBrush(MakeUnique<FSlateRoundedBoxBrush>(FStyleColors::Transparent, 16.0f, FStyleColors::White, 2.0f))
122 Пустое тело функции.
```

<a id="sym-215529"></a>

## SScribbleGraphPanel::~SScribbleGraphPanel

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 125 · function

```
SScribbleGraphPanel::~SScribbleGraphPanel()
```

AST · строки 125–134

```
127 Если (!GExitPurge)
129   Если ( ensure(ScribbleGraphObj) )
131     Вызывает ScribbleGraphObj->RemoveFromRoot()
```

<a id="sym-215530"></a>

## SScribbleGraphPanel::Construct

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 137 · function

```
void SScribbleGraphPanel::Construct(const FArguments & InArgs)
```

AST · строки 137–203

```
140 Записывает в ScribbleGraphObj значение NewObject<UScribbleEdGraph>()
141 Записывает в ScribbleGraphObj->Schema значение UScribbleEdGraphSchema::StaticClass()
142 Вызывает ScribbleGraphObj->AddToRoot()
143 Вызывает ScribbleGraphObj->Initialize(InArgs._GraphData)
145 Записывает в ScribbleEnabled значение InArgs._ScribbleEnabled
146 Записывает в ScribbleNodeType значение InArgs._ScribbleNodeType
147 Записывает в ScribbleColor значение InArgs._ScribbleColor
148 Если (!ScribbleColor.IsBound() && !ScribbleColor.IsSet())
150   Вызывает ScribbleColor.BindLambda([]() { return UScribbleEditorSettings::Get()->Color; })
155 Записывает в ScribbleThickness значение InArgs._ScribbleThickness
156 Если (!ScribbleThickness.IsBound() && !ScribbleThickness.IsSet())
158   Вызывает ScribbleThickness.BindLambda([]() { return UScribbleEditorSettings::Get()->Thickness; })
163 Записывает в ScribblePrecision значение InArgs._ScribblePrecision
164 Если (!ScribblePrecision.IsBound() && !ScribblePrecision.IsSet())
166   Вызывает ScribblePrecision.BindLambda([]() { return UScribbleEditorSettings::Get()->Precision; })
171 Записывает в bAllowNavigation значение InArgs._AllowNavigation
172 Записывает в WeakPanelToSync значение InArgs._PanelToSync
174 Если (WeakPanelToSync.IsValid())
176   Если (TSharedPtr<SGraphPanel> PanelToSync = WeakPanelToSync.Pin())
178     Записывает в ZoomLevel значение PanelToSync->GetZoomLevel()
179     Вызывает SetZoomLevelsContainer(PanelToSync->GetZoomLevels())
182 Иначе
184   Записывает в ZoomLevel значение FScribbleZoomLevelsContainer().GetDefaultZoomLevel()
185   Вызывает SetZoomLevelsContainer<FScribbleZoomLevelsContainer>()
188 Объявляет — SGraphPanel::FArguments GraphPanelArgs;
189 Вызывает GraphPanelArgs.GraphObj(ScribbleGraphObj)
190 Вызывает GraphPanelArgs.OnSelectionChanged(this, &SScribbleGraphPanel::HandleSelectionChanged)
191 Вызывает GraphPanelArgs.ShouldDrawBackground(InArgs._ShouldDrawBackground)
192 Вызывает GraphPanelArgs.ShouldDrawSurroundingShadow(InArgs._ShouldDrawSurroundingShadow)
193 Вызывает GraphPanelArgs.AllowZoom(bAllowNavigation)
194 Вызывает GraphPanelArgs.AllowPanning(bAllowNavigation)
196 Вызывает SGraphPanel::Construct(GraphPanelArgs)
198 Вызывает BindCommands()
200 Вызывает Update()
202 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-215531"></a>

## SScribbleGraphPanel::Construct::__anon8f95ee790102

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 151 · function

```
SScribbleGraphPanel::Construct::__anon8f95ee790102()
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — []
152 Возвращает UScribbleEditorSettings::Get()->Color
```

<a id="sym-215532"></a>

## SScribbleGraphPanel::Construct::__anon8f95ee790202

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 159 · function

```
SScribbleGraphPanel::Construct::__anon8f95ee790202()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — []
160 Возвращает UScribbleEditorSettings::Get()->Thickness
```

<a id="sym-215533"></a>

## SScribbleGraphPanel::Construct::__anon8f95ee790302

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 167 · function

```
SScribbleGraphPanel::Construct::__anon8f95ee790302()
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — []
168 Возвращает UScribbleEditorSettings::Get()->Precision
```

<a id="sym-215534"></a>

## SScribbleGraphPanel::IsScribbleEnabled

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 205 · function

```
bool SScribbleGraphPanel::IsScribbleEnabled() const
```

Возвращает результат ScribbleEnabled.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает ScribbleEnabled.Get(false)
```

<a id="sym-215535"></a>

## SScribbleGraphPanel::HasActiveNodeType

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 210 · function

```
bool SScribbleGraphPanel::HasActiveNodeType() const
```

AST · строки 210–213

```
212 Возвращает GetActiveNodeType() != EScribbleNodeType::Invalid
```

<a id="sym-215536"></a>

## SScribbleGraphPanel::ActivateSelectionMode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 215 · function

```
void SScribbleGraphPanel::ActivateSelectionMode()
```

Передаёт управление SetActiveNodeType с аргументами EScribbleNodeType::Invalid. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает SetActiveNodeType(EScribbleNodeType::Invalid)
```

<a id="sym-215537"></a>

## SScribbleGraphPanel::GetActiveNodeType

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 220 · function

```
EScribbleNodeType::Type SScribbleGraphPanel::GetActiveNodeType() const
```

Возвращает результат ScribbleNodeType.Get с аргументами EScribbleNodeType::Invalid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает ScribbleNodeType.Get(EScribbleNodeType::Invalid)
```

<a id="sym-215538"></a>

## SScribbleGraphPanel::SetActiveNodeType

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 225 · function

```
void SScribbleGraphPanel::SetActiveNodeType(EScribbleNodeType::Type InNodeType)
```

AST · строки 225–236

```
227 Если (OnSetNodeType.IsBound())
229   Вызывает OnSetNodeType.Execute(InNodeType)
230   Завершает вызов без значения
232 Если (!ScribbleNodeType.IsBound())
234   Записывает в ScribbleNodeType значение InNodeType
```

<a id="sym-215539"></a>

## SScribbleGraphPanel::GetScribbleEdGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 238 · function

```
UScribbleEdGraph * SScribbleGraphPanel::GetScribbleEdGraph()
```

AST · строки 238–241

```
240 Возвращает ScribbleGraphObj
```

<a id="sym-215540"></a>

## SScribbleGraphPanel::GetScribbleEdGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 243 · function

```
const UScribbleEdGraph * SScribbleGraphPanel::GetScribbleEdGraph() const
```

AST · строки 243–246

```
245 Возвращает ScribbleGraphObj
```

<a id="sym-215541"></a>

## SScribbleGraphPanel::GetScribbleGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 248 · function

```
FScribbleGraphData * SScribbleGraphPanel::GetScribbleGraph()
```

AST · строки 248–255

```
250 Если (UScribbleEdGraph* ScribbleEdGraph = GetScribbleEdGraph())
252   Возвращает ScribbleEdGraph->GetGraphData()
254 Возвращает nullptr
```

<a id="sym-215542"></a>

## SScribbleGraphPanel::GetScribbleGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 257 · function

```
const FScribbleGraphData * SScribbleGraphPanel::GetScribbleGraph() const
```

AST · строки 257–264

```
259 Если (const UScribbleEdGraph* ScribbleEdGraph = GetScribbleEdGraph())
261   Возвращает ScribbleEdGraph->GetGraphData()
263 Возвращает nullptr
```

<a id="sym-215543"></a>

## SScribbleGraphPanel::OnMouseButtonDown

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 266 · function

```
FReply SScribbleGraphPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 266–314

```
268 Если (!IsScribbleEnabled())
270   Возвращает FReply::Unhandled()
272 Если (HasActiveNodeType())
274   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
276     Записывает в bIsScribbleDragging значение true
277     Вызывает UpdateNewNode(MyGeometry, MouseEvent)
278     Возвращает FReply::Handled()
281 Объявляет — const FReply ReplyFromGraphPanel = SGraphPanel::OnMouseButtonDown(MyGeometry, MouseEvent);
282 Если (ReplyFromGraphPanel.IsEventHandled())
284   Если (NodeUnderMousePtr.IsValid())
286     Возвращает ReplyFromGraphPanel
290 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
291 Вызывает ArrangeChildNodes(MyGeometry, ArrangedChildren)
295 Объявляет — const FVector2f ArrangedSpacePosition = MouseEvent.GetScreenSpacePosition();
296 Объявляет — const int32 NumChildren = ArrangedChildren.Num();
297 Цикл — for( int32 ChildIndex=NumChildren-1; ChildIndex >= 0; --ChildIndex )
299   Объявляет — const FArrangedWidget& Candidate = ArrangedChildren[ChildIndex];
300   Если (Candidate.Geometry.IsUnderLocation( ArrangedSpacePosition ))
302     Объявляет — const FVector2f MousePositionInNode = Candidate.Geometry.AbsoluteToLocal(ArrangedSpacePosition);
303     Объявляет — const TSharedRef<SScribbleGraphNode>& ScribbleGraphNode = StaticCastSharedRef<SScribbleGraphNode, SWidget>(Candidate.Widget);
304     Если (ScribbleGraphNode->CanBeSelected(MousePositionInNode))
307       Вызывает this->OnBeginNodeInteraction(ScribbleGraphNode, MousePositionInNode)
308       Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
313 Возвращает ReplyFromGraphPanel
```

<a id="sym-215544"></a>

## SScribbleGraphPanel::OnMouseCaptureLost

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 316 · function

```
void SScribbleGraphPanel::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 316–330

```
318 Если (!IsScribbleEnabled())
320   Завершает вызов без значения
322 Если (HasActiveNodeType())
324   Если (bIsScribbleDragging.Get(false))
326     Вызывает CancelNewNode()
329 Вызывает SGraphPanel::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-215545"></a>

## SScribbleGraphPanel::OnMouseButtonUp

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 332 · function

```
FReply SScribbleGraphPanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 332–348

```
334 Если (!IsScribbleEnabled())
336   Возвращает FReply::Unhandled()
338 Если (HasActiveNodeType())
340   Если (bIsScribbleDragging.Get(false))
342     Вызывает UpdateNewNode(MyGeometry, MouseEvent)
343     Вызывает CommitNewNode()
344     Возвращает FReply::Handled()
347 Возвращает SGraphPanel::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-215546"></a>

## SScribbleGraphPanel::OnMouseMove

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 350 · function

```
FReply SScribbleGraphPanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 350–365

```
352 Если (!IsScribbleEnabled())
354   Возвращает FReply::Unhandled()
356 Если (HasActiveNodeType())
358   Если (bIsScribbleDragging.Get(false))
360     Вызывает UpdateNewNode(MyGeometry, MouseEvent)
361     Возвращает FReply::Handled()
364 Возвращает SGraphPanel::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-215547"></a>

## SScribbleGraphPanel::OnMouseLeave

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 367 · function

```
void SScribbleGraphPanel::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 367–374

```
369 Если (!IsScribbleEnabled())
371   Завершает вызов без значения
373 Вызывает SGraphPanel::OnMouseLeave(MouseEvent)
```

<a id="sym-215548"></a>

## SScribbleGraphPanel::OnKeyDown

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 376 · function

```
FReply SScribbleGraphPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 376–387

```
378 Если (!IsScribbleEnabled())
380   Возвращает FReply::Unhandled()
382 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
384   Возвращает FReply::Handled()
386 Возвращает SGraphPanel::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-215549"></a>

## SScribbleGraphPanel::Tick

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 389 · function

```
void SScribbleGraphPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 389–450

```
391 Вызывает SGraphPanel::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
392 Вызывает UpdateScribbleVisibility()
394 Если (WeakPanelToSync.IsValid())
396   Если (TSharedPtr<SGraphPanel> PanelToSync = WeakPanelToSync.Pin())
398     Если (IsScribbleEnabled())
400       Вызывает PanelToSync->SetViewOffset(GetViewOffset())
401       Вызывает PanelToSync->SetZoomLevel(ZoomLevel)
403     Иначе
405       Вызывает SetViewOffset(PanelToSync->GetViewOffset())
406       Вызывает SetZoomLevel(PanelToSync->GetZoomLevel())
411 Если (bAllowNavigation && !WeakPanelToSync.IsValid())
413   Если (FScribbleGraphData* ScribbleGraph = GetScribbleGraph())
415     Вызывает ScribbleGraph->SetView(GetViewOffset(), GetZoomAmount())
419 Если (const FScribbleGraphData* Graph = GetScribbleGraph())
421   Если (Graph->SupportsAnchors())
423     Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
424     Вызывает ArrangeChildNodes(AllottedGeometry, ArrangedChildren)
426     Цикл — for(int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ChildIndex++)
428       Объявляет — const FArrangedWidget& ArrangedWidget = ArrangedChildren[ChildIndex];
429       Объявляет — TSharedRef<SScribbleGraphNode> GraphNode = StaticCastSharedRef<SScribbleGraphNode, SWidget>(ArrangedWidget.Widget);
430       Объявляет — const FScribbleNode* ScribbleNode = GraphNode->GetScribbleNode();
431       Если (!ScribbleNode)
433         Переходит к следующей итерации — continue;
435       Если (ScribbleNode->GetAnchor().IsNone())
437         Переходит к следующей итерации — continue;
439       Объявляет — UScribbleEdGraphNode* EdGraphNode = GraphNode->GetScribbleEdGraphNode();
440       Если (!EdGraphNode)
442         Переходит к следующей итерации — continue;
444       Объявляет — const FVector2f NodePosition = ScribbleNode->GetPosition(true);
445       Записывает в EdGraphNode->NodePosX значение NodePosition.X
446       Записывает в EdGraphNode->NodePosY значение NodePosition.Y
```

<a id="sym-215550"></a>

## SScribbleGraphPanel::OnPaint

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 452 · function

```
int32 SScribbleGraphPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 452–555

```
455 Объявляет — int32 LastLayerId = LayerId;
457 Если (ScribbleEnabled.Get(false))
460   Если (!GetShouldDrawBackground())
462     Объявляет — static const FSlateBrush* DefaultBackground = FAppStyle::GetBrush(TEXT("Graph.Panel.SolidBackground"));
463     Объявляет — static constexpr FLinearColor DarkenColor = FLinearColor(1,1,1, 0.6f);
464     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, ++LastLayerId, AllottedGeometry.ToPaintGeometry(), DefaultBackground, ESlateDrawEffect::None, DarkenColor)
468 Если (GetZoomAmount() > 0.3f)
470   Если (const FScribbleGraphData* Graph = GetScribbleGraph())
472     Если (Graph->SupportsAnchors())
475       Объявляет — const FLinearColor LineColor = UScribbleEditorSettings::Get()->AnchorColor;
476       Объявляет — const FLinearColor FillColor = LineColor * FLinearColor(0.35f,0.35f,0.35f,0.35f);
476       Операция — ;
477       Записывает в RoundedFrameBrush->OutlineSettings.Color значение LineColor
478       Записывает в RoundedFrameBrush->TintColor значение FillColor
480       Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
481       Вызывает ArrangeChildNodes(AllottedGeometry, ArrangedChildren)
483       Цикл — for(int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ChildIndex++)
485         Объявляет — const FArrangedWidget& ArrangedWidget = ArrangedChildren[ChildIndex];
486         Объявляет — TSharedRef<SScribbleGraphNode> GraphNode = StaticCastSharedRef<SScribbleGraphNode, SWidget>(ArrangedWidget.Widget);
487         Объявляет — const FScribbleNode* ScribbleNode = GraphNode->GetScribbleNode();
488         Если (!ScribbleNode)
490           Переходит к следующей итерации — continue;
492         Если (ScribbleNode->GetAnchor().IsNone())
494           Переходит к следующей итерации — continue;
497         Объявляет — TOptional<FVector2f> AnchorPosition = Graph->ResolveAnchor(ScribbleNode->GetAnchor());
498         Если (!AnchorPosition.IsSet())
500           Переходит к следующей итерации — continue;
503         Объявляет — const FVector2f FrameOffset = FVector2f(20,20);
504         Объявляет — const FVector2f ScribbleNodePositionWithOffset = ScribbleNode->GetPosition(true) - FrameOffset;
505         Объявляет — const FVector2f ScribbleNodeSizeWithOffset = ScribbleNode->GetSize() + FrameOffset * 2.f;
506         Объявляет — FVector2f ScribbleNodeCorner = ScribbleNodePositionWithOffset;
509         Объявляет — const FVector2f ScribbleNodePositionInView = (ScribbleNodePositionWithOffset - GetViewOffset()) * GetZoomAmount();
510         Объявляет — const FVector2f ScribbleNodeSizeInView = ScribbleNodeSizeWithOffset * GetZoomAmount();
511         Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry(ScribbleNodeSizeInView, FSlateLayoutTransform(ScribbleNodePositionInView));
512         Вызывает FSlateDrawElement::MakeBox(OutDrawElements, ++LastLayerId, PaintGeometry, RoundedFrameBrush.Get(), ESlateDrawEffect::None, FillColor)
515         Объявляет — const TArray<FVector2f> ScribbleNodeCorners = { ScribbleNodeCorner, ScribbleNodeCorner + (ScribbleNodeSizeWithOffset) * FVector2f(1.f, 0.f), ScribbleNodeCorner + (ScribbleNodeSizeWithOffset) * FVector2f(1.f, 1.f), ScribbleNodeCorner + (ScribbleNodeSizeWithOffset) * FVector2f(0.f, 1.f), };
521         Объявляет — const TArray<FVector2f> ScribbleCandidates = { FMath::Lerp<FVector2f>(ScribbleNodeCorners[0], ScribbleNodeCorners[1], 0.1f), FMath::Lerp<FVector2f>(ScribbleNodeCorners[0], ScribbleNodeCorners[1], 0.9f), FMath::Lerp<FVector2f>(ScribbleNodeCorners[1], ScribbleNodeCorners[2], 0.1f), FMath::Lerp<FVector2f>(ScribbleNodeCorners[1], ScribbleNodeCorners[2], 0.9f), FMath::Lerp<FVector2f>(ScribbleNodeCorners[2], ScribbleNodeCorners[3], 0.1f), FMath::Lerp<FVector2f>(ScribbleNodeCorners[2], ScribbleNodeCorners[3], 0.9f), FMath::Lerp<FVector2f>(ScribbleNodeCorners[3], ScribbleNodeCorners[0], 0.1f), FMath::Lerp<FVector2f>(ScribbleNodeCorners[3], ScribbleNodeCorners[0], 0.9f) };
532         Объявляет — float ClosestDistance = FLT_MAX;
533         Перебор — for (const FVector2f& ScribbleCandidate : ScribbleCandidates)
535           Объявляет — const float Distance = FVector2f::DistSquared(ScribbleCandidate, AnchorPosition.GetValue());
536           Если (Distance < ClosestDistance)
538             Записывает в ClosestDistance значение Distance
539             Записывает в ScribbleNodeCorner значение ScribbleCandidate
544         Объявляет — const TArray<FVector2f> AnchorVertices = { (AnchorPosition.GetValue() - GetViewOffset()) * GetZoomAmount(), (ScribbleNodeCorner - GetViewOffset()) * GetZoomAmount() };
548         Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LastLayerId, AllottedGeometry.ToPaintGeometry(), AnchorVertices, ESlateDrawEffect::None, LineColor, false, RoundedFrameBrush->OutlineSettings.Width)
554 Возвращает SGraphPanel::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-215551"></a>

## SScribbleGraphPanel::PostUndo

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 557 · function

```
void SScribbleGraphPanel::PostUndo(bool bSuccess)
```

AST · строки 557–563

```
559 Если (UScribbleEdGraph* ScribbleEdGraph = GetScribbleEdGraph())
561   Вызывает ScribbleEdGraph->RebuildGraph()
```

<a id="sym-215552"></a>

## SScribbleGraphPanel::PostRedo

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 565 · function

```
void SScribbleGraphPanel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает PostUndo(bSuccess)
```

<a id="sym-215553"></a>

## SScribbleGraphPanel::BindCommands

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 570 · function

```
void SScribbleGraphPanel::BindCommands()
```

AST · строки 570–648

```
573 Объявляет — const FScribbleEdGraphCommands& Commands = FScribbleEdGraphCommands::Get();
575 Записывает в CommandList значение MakeShared<FUICommandList>()
577 Вызывает CommandList->MapAction(Commands.FrameSelection, FExecuteAction::CreateLambda([this] () { ZoomToFit(!ScribbleGraphObj->GetSelectedNodeIds().IsEmpty()); }), FCanExecuteAction::CreateLambda([this] () -> bool { return ScribbleGraphObj->GetNodes().Num() > 0; }) )
588 Вызывает CommandList->MapAction(Commands.DeleteSelection, FExecuteAction::CreateLambda([this] () { const FScopedTransaction _(LOCTEXT("RemoveSelectedScribbleNodes", "Remove Selected Scribble Nodes")); ScribbleGraphObj->RemoveSelectedNodes(); }), FCanExecuteAction::CreateLambda([this] () -> bool { return ScribbleGraphObj->GetSelectedNodeIds().Num() > 0; }) )
600 Вызывает CommandList->MapAction(Commands.SelectAll, FExecuteAction::CreateLambda([this] () { ScribbleGraphObj->SelectAllNodes(); }), FCanExecuteAction::CreateLambda([this] () -> bool { return true; }) )
611 Вызывает CommandList->MapAction(Commands.GroupSelection, FExecuteAction::CreateLambda([this] () { const FScopedTransaction _(LOCTEXT("GroupSelectedScribbleNodes", "Group Scribble Nodes")); ScribbleGraphObj->GroupSelectedNodes(); }), FCanExecuteAction::CreateLambda([this] () -> bool { return ScribbleGraphObj->GetSelectedNodeIds().Num() > 1; }) )
623 Вызывает CommandList->MapAction(Commands.UngroupSelection, FExecuteAction::CreateLambda([this] () { const FScopedTransaction _(LOCTEXT("UngroupSelectedScribbleNode", "Ungroup Scribble Node")); ScribbleGraphObj->UngroupSelectedNodes(); }), FCanExecuteAction::CreateLambda([this] () -> bool { return ScribbleGraphObj->GetSelectedNodeIds().Num() == 1; }) )
635 Вызывает CommandList->MapAction(Commands.SelectionTool, FExecuteAction::CreateLambda([this] () { ActivateSelectionMode(); }) )
642 Вызывает CommandList->MapAction(Commands.BrushTool, FExecuteAction::CreateLambda([this] () { SetActiveNodeType(EScribbleNodeType::LineStrip); }) )
```

<a id="sym-215554"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790402

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 579 · function

```
SScribbleGraphPanel::BindCommands::__anon8f95ee790402()
```

Лямбда AST · строки 579–581

```
578 Захват лямбды — [this]
580 Вызывает ZoomToFit(!ScribbleGraphObj->GetSelectedNodeIds().IsEmpty())
```

<a id="sym-215555"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790502

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 583 · function

```
bool SScribbleGraphPanel::BindCommands::__anon8f95ee790502()
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [this]
584 Возвращает ScribbleGraphObj->GetNodes().Num() > 0
```

<a id="sym-215556"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790602

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 590 · function

```
SScribbleGraphPanel::BindCommands::__anon8f95ee790602()
```

Лямбда AST · строки 590–593

```
589 Захват лямбды — [this]
591 Объявляет — const FScopedTransaction _(LOCTEXT("RemoveSelectedScribbleNodes", "Remove Selected Scribble Nodes"));
592 Вызывает ScribbleGraphObj->RemoveSelectedNodes()
```

<a id="sym-215557"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790702

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 595 · function

```
bool SScribbleGraphPanel::BindCommands::__anon8f95ee790702()
```

Лямбда AST · строки 595–597

```
594 Захват лямбды — [this]
596 Возвращает ScribbleGraphObj->GetSelectedNodeIds().Num() > 0
```

<a id="sym-215558"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790802

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 602 · function

```
SScribbleGraphPanel::BindCommands::__anon8f95ee790802()
```

Лямбда AST · строки 602–604

```
601 Захват лямбды — [this]
603 Вызывает ScribbleGraphObj->SelectAllNodes()
```

<a id="sym-215559"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790902

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 606 · function

```
bool SScribbleGraphPanel::BindCommands::__anon8f95ee790902()
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — [this]
607 Возвращает true
```

<a id="sym-215560"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790a02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 613 · function

```
SScribbleGraphPanel::BindCommands::__anon8f95ee790a02()
```

Лямбда AST · строки 613–616

```
612 Захват лямбды — [this]
614 Объявляет — const FScopedTransaction _(LOCTEXT("GroupSelectedScribbleNodes", "Group Scribble Nodes"));
615 Вызывает ScribbleGraphObj->GroupSelectedNodes()
```

<a id="sym-215561"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790b02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 618 · function

```
bool SScribbleGraphPanel::BindCommands::__anon8f95ee790b02()
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [this]
619 Возвращает ScribbleGraphObj->GetSelectedNodeIds().Num() > 1
```

<a id="sym-215562"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790c02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 625 · function

```
SScribbleGraphPanel::BindCommands::__anon8f95ee790c02()
```

Лямбда AST · строки 625–628

```
624 Захват лямбды — [this]
626 Объявляет — const FScopedTransaction _(LOCTEXT("UngroupSelectedScribbleNode", "Ungroup Scribble Node"));
627 Вызывает ScribbleGraphObj->UngroupSelectedNodes()
```

<a id="sym-215563"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790d02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 630 · function

```
bool SScribbleGraphPanel::BindCommands::__anon8f95ee790d02()
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this]
631 Возвращает ScribbleGraphObj->GetSelectedNodeIds().Num() == 1
```

<a id="sym-215564"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790e02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 637 · function

```
SScribbleGraphPanel::BindCommands::__anon8f95ee790e02()
```

Лямбда AST · строки 637–639

```
636 Захват лямбды — [this]
638 Вызывает ActivateSelectionMode()
```

<a id="sym-215565"></a>

## SScribbleGraphPanel::BindCommands::__anon8f95ee790f02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 644 · function

```
SScribbleGraphPanel::BindCommands::__anon8f95ee790f02()
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — [this]
645 Вызывает SetActiveNodeType(EScribbleNodeType::LineStrip)
```

<a id="sym-215566"></a>

## SScribbleGraphPanel::UpdateScribbleVisibility

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 650 · function

```
void SScribbleGraphPanel::UpdateScribbleVisibility()
```

AST · строки 650–657

```
652 Если (GetVisibility() == EVisibility::Visible || GetVisibility() == EVisibility::HitTestInvisible)
655   Вызывает SetVisibility(IsScribbleEnabled() ? EVisibility::Visible : EVisibility::HitTestInvisible)
```

<a id="sym-215567"></a>

## SScribbleGraphPanel::HandleSelectionChanged

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 659 · function

```
void SScribbleGraphPanel::HandleSelectionChanged(const FGraphPanelSelectionSet & SelectionSet)
```

AST · строки 659–682

```
661 Объявляет — UScribbleEdGraph* ScribbleEdGraph = GetScribbleEdGraph();
662 Если (!ScribbleEdGraph)
664   Завершает вызов без значения
667 Если (ScribbleEdGraph->bIsSelecting)
669   Завершает вызов без значения
671 Объявляет — const TGuardValue<bool> _(ScribbleEdGraph->bIsSelecting, true);
673 Объявляет — TArray<FGuid> NodeIds;
674 Перебор — for (const UObject* SelectedObject : SelectionSet)
676   Если (const UScribbleEdGraphNode* Node = Cast<UScribbleEdGraphNode>(SelectedObject))
678     Вызывает NodeIds.Add(Node->GetNodeId())
681 Вызывает ScribbleEdGraph->SelectNodes(NodeIds)
```

<a id="sym-215568"></a>

## SScribbleGraphPanel::UpdateNewNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 684 · function

```
bool SScribbleGraphPanel::UpdateNewNode(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 684–736

```
686 Если (!bIsScribbleDragging.Get(false))
688   Возвращает false
691 Если (!NewNode)
693   Записывает в Transaction значение MakeShared<FScopedTransaction>(LOCTEXT("AddScribbleNode", "Add Scribble Node"))
694   Если (FScribbleGraphData* ScribbleGraph = GetScribbleGraph())
696     Вызывает ScribbleGraph->Modify()
698   Выбор ветви — switch (ScribbleNodeType.Get(EScribbleNodeType::LineStrip))
700     Ветка EScribbleNodeType::LineStrip
702       Объявляет — TSharedPtr<FLineStripScribbleNode> LineStripScribbleNode = MakeShared<FLineStripScribbleNode>();
703       Вызывает LineStripScribbleNode->LineStrips.Emplace()
704       Записывает в LineStripScribbleNode->LineStrips.Last().Thickness значение ScribbleThickness.Get(4.f)
705       Записывает в LineStripScribbleNode->LineStrips.Last().Color значение ScribbleColor.Get(FLinearColor::Blue)
706       Записывает в NewNode значение LineStripScribbleNode
707       Выходит из ближайшего цикла или switch — break;
709     Ветка default
711       Возвращает false
715   Вызывает NewNode->SetPosition(GetViewOffset())
716   Вызывает ScribbleGraphObj->AddScribbleNode(NewNode)
717   Вызывает ScribbleGraphObj->ClearSelection()
721 Объявляет — const FVector2f MousePosition = MouseEvent.GetScreenSpacePosition();
722 Объявляет — const FVector2f GraphEditorLocation = GetViewOffset();
723 Объявляет — const float GraphEditorZoomAmount = GetZoomAmount();
724 Объявляет — const FVector2f WidgetPosition = MyGeometry.AbsoluteToLocal(MousePosition) / GraphEditorZoomAmount + GraphEditorLocation;
726 Если (!NewNode->AppendMouseEvent(MyGeometry, MouseEvent, WidgetPosition))
728   Возвращает false
730 Если (UScribbleEdGraphNode* EdGraphNode = ScribbleGraphObj->FindNode(NewNode->GetId()))
732   Вызывает EdGraphNode->SetPosition(NewNode->GetPosition())
733   Вызывает EdGraphNode->SetSize(NewNode->GetSize())
735 Возвращает true
```

<a id="sym-215569"></a>

## SScribbleGraphPanel::CancelNewNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 738 · function

```
bool SScribbleGraphPanel::CancelNewNode()
```

AST · строки 738–753

```
740 Вызывает bIsScribbleDragging.Reset()
741 Если (!NewNode)
743   Возвращает false
745 Вызывает ScribbleGraphObj->RemoveScribbleNode(NewNode)
746 Если (Transaction)
748   Вызывает Transaction->Cancel()
750 Вызывает Transaction.Reset()
751 Вызывает NewNode.Reset()
752 Возвращает true
```

<a id="sym-215570"></a>

## SScribbleGraphPanel::CommitNewNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 755 · function

```
bool SScribbleGraphPanel::CommitNewNode()
```

AST · строки 755–786

```
757 Вызывает bIsScribbleDragging.Reset()
758 Если (!NewNode)
760   Возвращает false
763 Если (!ScribbleGraphObj)
765   Вызывает NewNode.Reset()
766   Возвращает true
769 Объявляет — const FBox2f Bounds = NewNode->GetContentBounds();
770 Объявляет — const FVector2f TopLeft = NewNode->GetPosition() + Bounds.GetCenter() - Bounds.GetExtent();
772 Вызывает NewNode->Modify()
773 Вызывает NewNode->IncrementChangeBracket()
774 Если (!NewNode->DownSample(ScribblePrecision.Get(3.f)))
776   Вызывает NewNode->DecrementChangeBracket()
777   Возвращает CancelNewNode()
780 Вызывает NewNode->OffsetPosition(TopLeft)
781 Вызывает NewNode->DecrementChangeBracket()
782 Вызывает NewNode.Reset()
783 Вызывает Transaction.Reset()
785 Возвращает true
```

<a id="sym-215571"></a>

## SScribbleGraph::~SScribbleGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 788 · function

```
SScribbleGraph::~SScribbleGraph()
```

AST · строки 788–790

```
789 Пустое тело функции.
```

<a id="sym-215572"></a>

## SScribbleGraph::Construct

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 792 · function

```
void SScribbleGraph::Construct(const FArguments & InArgs)
```

AST · строки 792–1197

```
794 Записывает в bIsScribbleEnabled значение false
796 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0) [ SAssignNew(GraphPanel, SScribbleGraphPanel) .GraphData(InArgs._GraphData) .ScribbleEnabled(this, &SScribbleGraph::IsScribbleEnabled) .ScribbleColor(this, &SScribbleGraph::GetScribbleColor) .ScribbleThickness(this, &SScribbleGraph::GetScribbleThickness) .ScribblePrecision(this, &SScribbleGraph::GetScribblePrecision) .ShouldDrawBackground(InArgs._ShouldDrawBackground) .ShouldDrawSurroundingShadow(InArgs._ShouldDrawSurroundingShadow) .AllowNavigation(InArgs._AllowNavigation) .PanelToSync(InArgs._PanelToSync) ] +SOverlay::Slot() .HAlign(InArgs._ToolbarHAlignment) .VAlign(InArgs._ToolbarVAlignment) .Padding(InArgs._ToolbarPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText(LOCTEXT("EnabledTooltip", "Enabled")) .OnClicked_Lambda([this]() -> FReply { bIsScribbleEnabled = !bIsScribbleEnabled; return FReply::Handled(); }) .ContentPadding(2) [ SNew(SImage) .ColorAndOpacity_Lambda([this]() { if (bIsScribbleEnabled) { return FStyleColors::AccentBlue; } return FSlateColor::UseForeground(); }) .DesiredSizeOverride(FVector2D(20,20)) .Image(FAppStyle::Get().GetBrush("MeshPaint.Brush")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ SNew(SButton) .Visibility_Lambda([this]() { return bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed; }) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText(LOCTEXT("LineStripTooltip", "Draw Lines")) .OnClicked_Lambda([this]() -> FReply { if (GraphPanel->GetActiveNodeType() == EScribbleNodeType::Invalid) { GraphPanel->SetActiveNodeType(EScribbleNodeType::LineStrip); } else { GraphPanel->ActivateSelectionMode(); } return FReply::Handled(); }) .ContentPadding(2) [ SNew(SImage) .ColorAndOpacity_Lambda([this]() { if (GraphPanel->GetActiveNodeType() == EScribbleNodeType::Invalid) { return FStyleColors::AccentBlue; } return FSlateColor::UseForeground(); }) .DesiredSizeOverride(FVector2D(20,20)) .Image(FAppStyle::Get().GetBrush("MeshPaint.SelectVertex")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4,0,0,0) [ SNew(SColorBlock) .Visibility_Lambda([this]() { return bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed; }) .CornerRadius(FVector4(3.f, 3.f, 3.f, 3.f)) .Color_Lambda([]() -> FLinearColor { return UScribbleEditorSettings::Get()->Color; }) .OnMouseButtonDown_Lambda([this](const FGeometry&, const FPointerEvent&) -> FReply { FColorPickerArgs PickerArgs; PickerArgs.bIsModal = true; PickerArgs.ParentWidget = AsShared(); PickerArgs.InitialColor = UScribbleEditorSettings::Get()->Color; PickerArgs.OnColorCommitted = FOnLinearColorValueChanged::CreateLambda([](FLinearColor NewValue) { UScribbleEditorSettings::Get()->Color = NewValue; UScribbleEditorSettings::Get()->SaveConfig(); }); OpenColorPicker(PickerArgs); return FReply::Handled(); }) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0) [ SNew(SButton) .Visibility_Lambda([this]() { if (!bIsScribbleEnabled) { return EVisibility::Collapsed; } if (FScribbleGraphData* ScribbleGraph = GraphPanel->GetScribbleGraph()) { if (!ScribbleGraph->SupportsAnchors()) { return EVisibility::Collapsed; } } return EVisibility::Visible; }) .IsEnabled_Lambda([this] { if (FScribbleGraphData* ScribbleGraph = GraphPanel->GetScribbleGraph()) { if (!ScribbleGraph->GetCurrentAnchor().IsNone()) { return true; } } return false; }) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText(LOCTEXT("AnchorTooltip", "Anchor to selected node")) .OnClicked_Lambda([this]() -> FReply { if (UScribbleEdGraph* ScribbleEdGraph = GraphPanel->GetScribbleEdGraph()) { const TArray<FGuid> SelectedIds = ScribbleEdGraph->GetSelectedNodeIds(); if (!SelectedIds.IsEmpty()) { if (FScribbleGraphData* ScribbleGraph = GraphPanel->GetScribbleGraph()) { const FName& CurrentAnchor = ScribbleGraph->GetCurrentAnchor(); bool bShouldEnableAnchor = true; for (const FGuid& NodeId : SelectedIds) { if (FScribbleNode* ScribbleNode = ScribbleGraph->FindNode(NodeId)) { if (!ScribbleNode->GetAnchor().IsNone()) { bShouldEnableAnchor = false; break; } } } ScribbleGraph->Modify(); for (const FGuid& NodeId : SelectedIds) { if (FScribbleNode* ScribbleNode = ScribbleGraph->FindNode(NodeId)) { ScribbleNode->SetAnchor(bShouldEnableAnchor ? CurrentAnchor : NAME_None); } } } } } return FReply::Handled(); }) .ContentPadding(2) [ SNew(SImage) .ColorAndOpacity_Lambda([this]() { if (const UScribbleEdGraph* ScribbleEdGraph = GraphPanel->GetScribbleEdGraph()) { for (const FGuid& Guid : GraphPanel->GetScribbleEdGraph()->GetSelectedNodeIds()) { if (const UScribbleEdGraphNode* ScribbleEdGraphNode = ScribbleEdGraph->FindNode(Guid)) { if (!ScribbleEdGraphNode->GetScribbleNode()->GetAnchor().IsNone()) { return FStyleColors::AccentBlue; } } } } return FSlateColor::UseForeground(); }) .DesiredSizeOverride(FVector2D(20,20)) .Image(FAppStyle::Get().GetBrush("Icons.Snap")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4,0,0,0) [ SNew(SSpinBox<float>) .ToolTipText(LOCTEXT("ThicknessTooltip", "Thickness of the brush")) .Delta(0.25f) .MinSliderValue(3.f) .MaxSliderValue(24.f) .MinFractionalDigits(2) .MaxFractionalDigits(2) .PreventThrottling(true) .Visibility_Lambda([this]() { return bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed; }) .Value_Lambda([]() -> float { return UScribbleEditorSettings::Get()->Thickness; }) .OnValueChanged_Lambda([](float InNewValue) { UScribbleEditorSettings::Get()->Thickness = InNewValue; }) .OnValueCommitted_Lambda([](float InNewValue, ETextCommit::Type InCommitType) { UScribbleEditorSettings::Get()->Thickness = InNewValue; UScribbleEditorSettings::Get()->SaveConfig(); }) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4,0,0,0) [ SNew(SSpinBox<float>) .ToolTipText(LOCTEXT("SmoothingTooltip", "The smoothing of the strokes\n0 == maintain curvature\n1 == smooth / straigthen lines")) .Delta(0.025f) .MinSliderValue(0.0) .MaxSliderValue(1.0) .MinFractionalDigits(2) .MaxFractionalDigits(2) .PreventThrottling(true) .Visibility_Lambda([this]() { return bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed; }) .Value_Lambda([]() -> float { return UScribbleEditorSettings::Get()->GetSmoothing(); }) .OnValueChanged_Lambda([](float InNewValue) { UScribbleEditorSettings::Get()->SetSmoothing(InNewValue); }) .OnValueCommitted_Lambda([](float InNewValue, ETextCommit::Type InCommitType) { UScribbleEditorSettings::Get()->SetSmoothing(InNewValue); UScribbleEditorSettings::Get()->SaveConfig(); }) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(16,0,0,0) [ SNew(SButton) .Visibility_Lambda([this]() { if (!bIsScribbleEnabled) { return EVisibility::Collapsed; } return EVisibility::Visible; }) .IsEnabled_Lambda([this] { return GUnrealEd->Trans->CanUndo(); }) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText(LOCTEXT("Undo", "Undo")) .OnClicked_Lambda([this]() -> FReply { GEditor->UndoTransaction(); return FReply::Handled(); }) .ContentPadding(2) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("GenericCommands.Undo")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0) [ SNew(SButton) .Visibility_Lambda([this]() { if (!bIsScribbleEnabled) { return EVisibility::Collapsed; } return EVisibility::Visible; }) .IsEnabled_Lambda([this] { return GUnrealEd->Trans->CanRedo(); }) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText(LOCTEXT("Redo", "Redo")) .OnClicked_Lambda([this]() -> FReply { GEditor->RedoTransaction(); return FReply::Handled(); }) .ContentPadding(2) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("GenericCommands.Redo")) ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0) [ SNew(SButton) .Visibility_Lambda([this]() { if (!bIsScribbleEnabled) { return EVisibility::Collapsed; } return EVisibility::Visible; }) .IsEnabled_Lambda([this] { return !GraphPanel->GetScribbleEdGraph()->GetSelectedNodeIds().IsEmpty(); }) .ButtonStyle( FAppStyle::Get(), "SimpleButton" ) .ToolTipText(LOCTEXT("Delete", "Delete")) .OnClicked_Lambda([this]() -> FReply { GraphPanel->GetScribbleEdGraph()->RemoveSelectedNodes(); return FReply::Handled(); }) .ContentPadding(2) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] ] ]
1196 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-215573"></a>

## SScribbleGraph::Construct::__anon8f95ee791002

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 834 · function

```
FReply SScribbleGraph::Construct::__anon8f95ee791002()
```

Лямбда AST · строки 834–837

```
833 Захват лямбды — [this]
835 Записывает в bIsScribbleEnabled значение !bIsScribbleEnabled
836 Возвращает FReply::Handled()
```

<a id="sym-215574"></a>

## SScribbleGraph::Construct::__anon8f95ee791102

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 842 · function

```
SScribbleGraph::Construct::__anon8f95ee791102()
```

Лямбда AST · строки 842–848

```
841 Захват лямбды — [this]
843 Если (bIsScribbleEnabled)
845   Возвращает FStyleColors::AccentBlue
847 Возвращает FSlateColor::UseForeground()
```

<a id="sym-215575"></a>

## SScribbleGraph::Construct::__anon8f95ee791202

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 862 · function

```
SScribbleGraph::Construct::__anon8f95ee791202()
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [this]
863 Возвращает bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-215576"></a>

## SScribbleGraph::Construct::__anon8f95ee791302

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 868 · function

```
FReply SScribbleGraph::Construct::__anon8f95ee791302()
```

Лямбда AST · строки 868–878

```
867 Захват лямбды — [this]
869 Если (GraphPanel->GetActiveNodeType() == EScribbleNodeType::Invalid)
871   Вызывает GraphPanel->SetActiveNodeType(EScribbleNodeType::LineStrip)
873 Иначе
875   Вызывает GraphPanel->ActivateSelectionMode()
877 Возвращает FReply::Handled()
```

<a id="sym-215577"></a>

## SScribbleGraph::Construct::__anon8f95ee791402

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 883 · function

```
SScribbleGraph::Construct::__anon8f95ee791402()
```

Лямбда AST · строки 883–889

```
882 Захват лямбды — [this]
884 Если (GraphPanel->GetActiveNodeType() == EScribbleNodeType::Invalid)
886   Возвращает FStyleColors::AccentBlue
888 Возвращает FSlateColor::UseForeground()
```

<a id="sym-215578"></a>

## SScribbleGraph::Construct::__anon8f95ee791502

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 903 · function

```
SScribbleGraph::Construct::__anon8f95ee791502()
```

Лямбда AST · строки 903–905

```
902 Захват лямбды — [this]
904 Возвращает bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-215579"></a>

## SScribbleGraph::Construct::__anon8f95ee791602

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 908 · function

```
FLinearColor SScribbleGraph::Construct::__anon8f95ee791602()
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — []
909 Возвращает UScribbleEditorSettings::Get()->Color
```

<a id="sym-215580"></a>

## SScribbleGraph::Construct::__anon8f95ee791702

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 912 · function

```
FReply SScribbleGraph::Construct::__anon8f95ee791702(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 912–925

```
911 Захват лямбды — [this]
913 Объявляет — FColorPickerArgs PickerArgs;
914 Записывает в PickerArgs.bIsModal значение true
915 Записывает в PickerArgs.ParentWidget значение AsShared()
916 Записывает в PickerArgs.InitialColor значение UScribbleEditorSettings::Get()->Color
917 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([](FLinearColor NewValue) { UScribbleEditorSettings::Get()->Color = NewValue; UScribbleEditorSettings::Get()->SaveConfig(); })
923 Вызывает OpenColorPicker(PickerArgs)
924 Возвращает FReply::Handled()
```

<a id="sym-215581"></a>

## SScribbleGraph::Construct::__anon8f95ee791702::__anon8f95ee791802

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 918 · function

```
SScribbleGraph::Construct::__anon8f95ee791702::__anon8f95ee791802(FLinearColor NewValue)
```

Лямбда AST · строки 918–921

```
917 Захват лямбды — []
919 Записывает в UScribbleEditorSettings::Get()->Color значение NewValue
920 Вызывает UScribbleEditorSettings::Get()->SaveConfig()
```

<a id="sym-215582"></a>

## SScribbleGraph::Construct::__anon8f95ee791902

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 936 · function

```
SScribbleGraph::Construct::__anon8f95ee791902()
```

Лямбда AST · строки 936–949

```
935 Захват лямбды — [this]
937 Если (!bIsScribbleEnabled)
939   Возвращает EVisibility::Collapsed
941 Если (FScribbleGraphData* ScribbleGraph = GraphPanel->GetScribbleGraph())
943   Если (!ScribbleGraph->SupportsAnchors())
945     Возвращает EVisibility::Collapsed
948 Возвращает EVisibility::Visible
```

<a id="sym-215583"></a>

## SScribbleGraph::Construct::__anon8f95ee791a02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 951 · function

```
SScribbleGraph::Construct::__anon8f95ee791a02
```

Лямбда AST · строки 951–960

```
950 Захват лямбды — [this]
952 Если (FScribbleGraphData* ScribbleGraph = GraphPanel->GetScribbleGraph())
954   Если (!ScribbleGraph->GetCurrentAnchor().IsNone())
956     Возвращает true
959 Возвращает false
```

<a id="sym-215584"></a>

## SScribbleGraph::Construct::__anon8f95ee791b02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 964 · function

```
FReply SScribbleGraph::Construct::__anon8f95ee791b02()
```

Лямбда AST · строки 964–1000

```
963 Захват лямбды — [this]
965 Если (UScribbleEdGraph* ScribbleEdGraph = GraphPanel->GetScribbleEdGraph())
967   Объявляет — const TArray<FGuid> SelectedIds = ScribbleEdGraph->GetSelectedNodeIds();
968   Если (!SelectedIds.IsEmpty())
970     Если (FScribbleGraphData* ScribbleGraph = GraphPanel->GetScribbleGraph())
972       Объявляет — const FName& CurrentAnchor = ScribbleGraph->GetCurrentAnchor();
974       Объявляет — bool bShouldEnableAnchor = true;
975       Перебор — for (const FGuid& NodeId : SelectedIds)
977         Если (FScribbleNode* ScribbleNode = ScribbleGraph->FindNode(NodeId))
979           Если (!ScribbleNode->GetAnchor().IsNone())
981             Записывает в bShouldEnableAnchor значение false
982             Выходит из ближайшего цикла или switch — break;
987       Вызывает ScribbleGraph->Modify()
988       Перебор — for (const FGuid& NodeId : SelectedIds)
990         Если (FScribbleNode* ScribbleNode = ScribbleGraph->FindNode(NodeId))
992           Вызывает ScribbleNode->SetAnchor(bShouldEnableAnchor ? CurrentAnchor : NAME_None)
999 Возвращает FReply::Handled()
```

<a id="sym-215585"></a>

## SScribbleGraph::Construct::__anon8f95ee791c02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1005 · function

```
SScribbleGraph::Construct::__anon8f95ee791c02()
```

Лямбда AST · строки 1005–1020

```
1004 Захват лямбды — [this]
1006 Если (const UScribbleEdGraph* ScribbleEdGraph = GraphPanel->GetScribbleEdGraph())
1008   Перебор — for (const FGuid& Guid : GraphPanel->GetScribbleEdGraph()->GetSelectedNodeIds())
1010     Если (const UScribbleEdGraphNode* ScribbleEdGraphNode = ScribbleEdGraph->FindNode(Guid))
1012       Если (!ScribbleEdGraphNode->GetScribbleNode()->GetAnchor().IsNone())
1014         Возвращает FStyleColors::AccentBlue
1019 Возвращает FSlateColor::UseForeground()
```

<a id="sym-215586"></a>

## SScribbleGraph::Construct::__anon8f95ee791d02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1041 · function

```
SScribbleGraph::Construct::__anon8f95ee791d02()
```

Лямбда AST · строки 1041–1043

```
1040 Захват лямбды — [this]
1042 Возвращает bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-215587"></a>

## SScribbleGraph::Construct::__anon8f95ee791e02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1045 · function

```
float SScribbleGraph::Construct::__anon8f95ee791e02()
```

Лямбда AST · строки 1045–1047

```
1044 Захват лямбды — []
1046 Возвращает UScribbleEditorSettings::Get()->Thickness
```

<a id="sym-215588"></a>

## SScribbleGraph::Construct::__anon8f95ee791f02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1049 · function

```
SScribbleGraph::Construct::__anon8f95ee791f02(float InNewValue)
```

Лямбда AST · строки 1049–1051

```
1048 Захват лямбды — []
1050 Записывает в UScribbleEditorSettings::Get()->Thickness значение InNewValue
```

<a id="sym-215589"></a>

## SScribbleGraph::Construct::__anon8f95ee792002

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1053 · function

```
SScribbleGraph::Construct::__anon8f95ee792002(float InNewValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1053–1056

```
1052 Захват лямбды — []
1054 Записывает в UScribbleEditorSettings::Get()->Thickness значение InNewValue
1055 Вызывает UScribbleEditorSettings::Get()->SaveConfig()
```

<a id="sym-215590"></a>

## SScribbleGraph::Construct::__anon8f95ee792102

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1074 · function

```
SScribbleGraph::Construct::__anon8f95ee792102()
```

Лямбда AST · строки 1074–1076

```
1073 Захват лямбды — [this]
1075 Возвращает bIsScribbleEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-215591"></a>

## SScribbleGraph::Construct::__anon8f95ee792202

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1078 · function

```
float SScribbleGraph::Construct::__anon8f95ee792202()
```

Лямбда AST · строки 1078–1080

```
1077 Захват лямбды — []
1079 Возвращает UScribbleEditorSettings::Get()->GetSmoothing()
```

<a id="sym-215592"></a>

## SScribbleGraph::Construct::__anon8f95ee792302

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1082 · function

```
SScribbleGraph::Construct::__anon8f95ee792302(float InNewValue)
```

Лямбда AST · строки 1082–1084

```
1081 Захват лямбды — []
1083 Вызывает UScribbleEditorSettings::Get()->SetSmoothing(InNewValue)
```

<a id="sym-215593"></a>

## SScribbleGraph::Construct::__anon8f95ee792402

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1086 · function

```
SScribbleGraph::Construct::__anon8f95ee792402(float InNewValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1086–1089

```
1085 Захват лямбды — []
1087 Вызывает UScribbleEditorSettings::Get()->SetSmoothing(InNewValue)
1088 Вызывает UScribbleEditorSettings::Get()->SaveConfig()
```

<a id="sym-215594"></a>

## SScribbleGraph::Construct::__anon8f95ee792502

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1100 · function

```
SScribbleGraph::Construct::__anon8f95ee792502()
```

Лямбда AST · строки 1100–1106

```
1099 Захват лямбды — [this]
1101 Если (!bIsScribbleEnabled)
1103   Возвращает EVisibility::Collapsed
1105 Возвращает EVisibility::Visible
```

<a id="sym-215595"></a>

## SScribbleGraph::Construct::__anon8f95ee792602

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1108 · function

```
SScribbleGraph::Construct::__anon8f95ee792602
```

Лямбда AST · строки 1108–1110

```
1107 Захват лямбды — [this]
1109 Возвращает GUnrealEd->Trans->CanUndo()
```

<a id="sym-215596"></a>

## SScribbleGraph::Construct::__anon8f95ee792702

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1114 · function

```
FReply SScribbleGraph::Construct::__anon8f95ee792702()
```

Лямбда AST · строки 1114–1117

```
1113 Захват лямбды — [this]
1115 Вызывает GEditor->UndoTransaction()
1116 Возвращает FReply::Handled()
```

<a id="sym-215597"></a>

## SScribbleGraph::Construct::__anon8f95ee792802

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1134 · function

```
SScribbleGraph::Construct::__anon8f95ee792802()
```

Лямбда AST · строки 1134–1140

```
1133 Захват лямбды — [this]
1135 Если (!bIsScribbleEnabled)
1137   Возвращает EVisibility::Collapsed
1139 Возвращает EVisibility::Visible
```

<a id="sym-215598"></a>

## SScribbleGraph::Construct::__anon8f95ee792902

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1142 · function

```
SScribbleGraph::Construct::__anon8f95ee792902
```

Лямбда AST · строки 1142–1144

```
1141 Захват лямбды — [this]
1143 Возвращает GUnrealEd->Trans->CanRedo()
```

<a id="sym-215599"></a>

## SScribbleGraph::Construct::__anon8f95ee792a02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1148 · function

```
FReply SScribbleGraph::Construct::__anon8f95ee792a02()
```

Лямбда AST · строки 1148–1151

```
1147 Захват лямбды — [this]
1149 Вызывает GEditor->RedoTransaction()
1150 Возвращает FReply::Handled()
```

<a id="sym-215600"></a>

## SScribbleGraph::Construct::__anon8f95ee792b02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1168 · function

```
SScribbleGraph::Construct::__anon8f95ee792b02()
```

Лямбда AST · строки 1168–1174

```
1167 Захват лямбды — [this]
1169 Если (!bIsScribbleEnabled)
1171   Возвращает EVisibility::Collapsed
1173 Возвращает EVisibility::Visible
```

<a id="sym-215601"></a>

## SScribbleGraph::Construct::__anon8f95ee792c02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1176 · function

```
SScribbleGraph::Construct::__anon8f95ee792c02
```

Лямбда AST · строки 1176–1178

```
1175 Захват лямбды — [this]
1177 Возвращает !GraphPanel->GetScribbleEdGraph()->GetSelectedNodeIds().IsEmpty()
```

<a id="sym-215602"></a>

## SScribbleGraph::Construct::__anon8f95ee792d02

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1182 · function

```
FReply SScribbleGraph::Construct::__anon8f95ee792d02()
```

Лямбда AST · строки 1182–1185

```
1181 Захват лямбды — [this]
1183 Вызывает GraphPanel->GetScribbleEdGraph()->RemoveSelectedNodes()
1184 Возвращает FReply::Handled()
```

<a id="sym-215603"></a>

## SScribbleGraph::GetScribbleColor

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1199 · function

```
FLinearColor SScribbleGraph::GetScribbleColor() const
```

AST · строки 1199–1202

```
1201 Возвращает UScribbleEditorSettings::Get()->Color
```

<a id="sym-215604"></a>

## SScribbleGraph::GetScribbleThickness

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1204 · function

```
float SScribbleGraph::GetScribbleThickness() const
```

AST · строки 1204–1207

```
1206 Возвращает UScribbleEditorSettings::Get()->Thickness
```

<a id="sym-215605"></a>

## SScribbleGraph::GetScribblePrecision

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraph.cpp, строка 1209 · function

```
float SScribbleGraph::GetScribblePrecision() const
```

AST · строки 1209–1212

```
1211 Возвращает UScribbleEditorSettings::Get()->Precision
```

<a id="sym-215606"></a>

## SScribbleGraphNode::Construct

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 31 · function

```
void SScribbleGraphNode::Construct(const FArguments & InArgs,class UScribbleEdGraphNode * InNode)
```

AST · строки 31–35

```
33 Записывает в GraphNode значение InNode
34 Вызывает UpdateGraphNode()
```

<a id="sym-215607"></a>

## SScribbleGraphNode::GetShadowBrush

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 37 · function

```
const FSlateBrush * SScribbleGraphNode::GetShadowBrush(bool bSelected) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–40

```
39 Возвращает nullptr
```

<a id="sym-215608"></a>

## SScribbleGraphNode::UpdateGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 42 · function

```
void SScribbleGraphNode::UpdateGraphNode()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-215609"></a>

## SScribbleGraphNode::OnMouseButtonDown

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 46 · function

```
FReply SScribbleGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 46–56

```
48 Если (const FScribbleNode* ScribbleNode = GetScribbleNode())
50   Объявляет — const FVector2f LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
51   Если (!ScribbleNode->IntersectsCursorPosition(LocalPosition))
55 Возвращает SGraphNode::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-215610"></a>

## SScribbleGraphNode::OnMouseMove

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 58 · function

```
FReply SScribbleGraphNode::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SGraphNode::OnMouseMove с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает SGraphNode::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-215611"></a>

## SScribbleGraphNode::OnMouseButtonUp

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 63 · function

```
FReply SScribbleGraphNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SGraphNode::OnMouseButtonUp с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает SGraphNode::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-215612"></a>

## SScribbleGraphNode::MoveTo

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 68 · function

```
void SScribbleGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 68–74

```
70 Если (FScribbleNode* ScribbleNode = GetScribbleNode())
72   Вызывает ScribbleNode->SetPosition(NewPosition)
```

<a id="sym-215613"></a>

## SScribbleGraphNode::OnPaint

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 76 · function

```
int32 SScribbleGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 76–109

```
79 Объявляет — int32 LastLayerId = SGraphNode::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
80 Если (const UScribbleEdGraphNode* ScribbleEdGraphNode = GetScribbleEdGraphNode())
82   Если (const FScribbleNode* ScribbleNode = ScribbleEdGraphNode->GetScribbleNode())
84     Объявляет — bool bSelected = false;
85     Если (const UScribbleEdGraph* ScribbleEdGraph = Cast<UScribbleEdGraph>(ScribbleEdGraphNode->GetGraph()))
87       Записывает в bSelected значение ScribbleEdGraph->IsNodeSelected(ScribbleEdGraphNode)
90     Объявляет — float ZoomAmount = 1.f;
91     Если (OwnerGraphPanelPtr.IsValid())
93       Если (TSharedPtr<SScribbleGraphPanel> GraphPanel = StaticCastSharedPtr<SScribbleGraphPanel,SGraphPanel>(OwnerGraphPanelPtr.Pin()))
95         Записывает в ZoomAmount значение GraphPanel->GetZoomAmount()
99         Если (!GraphPanel->IsScribbleEnabled())
101           Записывает в bSelected значение false
105     Записывает в LastLayerId значение ScribbleNode->OnPaint(AllottedGeometry, OutDrawElements, ++LastLayerId, InWidgetStyle, bSelected, ZoomAmount)
108 Возвращает LastLayerId
```

<a id="sym-215614"></a>

## SScribbleGraphNode::ComputeDesiredSize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 111 · function

```
FVector2D SScribbleGraphNode::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 111–114

```
113 Возвращает FVector2D(GetSizeFromScribbleNode())
```

<a id="sym-215615"></a>

## SScribbleGraphNode::CanBeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 116 · function

```
bool SScribbleGraphNode::CanBeSelected(const FVector2f & MousePositionInNode) const
```

AST · строки 116–126

```
118 Если (const FScribbleNode* ScribbleNode = GetScribbleNode())
120   Если (!ScribbleNode->IntersectsCursorPosition(MousePositionInNode))
122     Возвращает false
125 Возвращает true
```

<a id="sym-215616"></a>

## SScribbleGraphNode::GetScribbleEdGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 128 · function

```
const UScribbleEdGraphNode * SScribbleGraphNode::GetScribbleEdGraphNode() const
```

AST · строки 128–131

```
130 Возвращает Cast<UScribbleEdGraphNode>(GraphNode)
```

<a id="sym-215617"></a>

## SScribbleGraphNode::GetScribbleEdGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 133 · function

```
UScribbleEdGraphNode * SScribbleGraphNode::GetScribbleEdGraphNode()
```

AST · строки 133–136

```
135 Возвращает Cast<UScribbleEdGraphNode>(GraphNode)
```

<a id="sym-215618"></a>

## SScribbleGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 138 · function

```
const FScribbleNode * SScribbleGraphNode::GetScribbleNode() const
```

AST · строки 138–145

```
140 Если (const UScribbleEdGraphNode* EdGraphNode = GetScribbleEdGraphNode())
142   Возвращает EdGraphNode->GetScribbleNode()
144 Возвращает nullptr
```

<a id="sym-215619"></a>

## SScribbleGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 147 · function

```
FScribbleNode * SScribbleGraphNode::GetScribbleNode()
```

AST · строки 147–154

```
149 Если (UScribbleEdGraphNode* EdGraphNode = GetScribbleEdGraphNode())
151   Возвращает EdGraphNode->GetScribbleNode()
153 Возвращает nullptr
```

<a id="sym-215620"></a>

## SScribbleGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 156 · function

```
const FScribbleGraphData * SScribbleGraphNode::GetScribbleGraphData() const
```

AST · строки 156–163

```
158 Если (const UScribbleEdGraphNode* EdGraphNode = GetScribbleEdGraphNode())
160   Возвращает EdGraphNode->GetScribbleGraphData()
162 Возвращает nullptr
```

<a id="sym-215621"></a>

## SScribbleGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 165 · function

```
FScribbleGraphData * SScribbleGraphNode::GetScribbleGraphData()
```

AST · строки 165–172

```
167 Если (UScribbleEdGraphNode* EdGraphNode = GetScribbleEdGraphNode())
169   Возвращает EdGraphNode->GetScribbleGraphData()
171 Возвращает nullptr
```

<a id="sym-215622"></a>

## SScribbleGraphNode::GetSizeFromScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/SScribbleGraphNode.cpp, строка 174 · function

```
FVector2f SScribbleGraphNode::GetSizeFromScribbleNode() const
```

AST · строки 174–181

```
176 Если (const UScribbleEdGraphNode* ScribbleEdGraphNode = GetScribbleEdGraphNode())
178   Возвращает ScribbleEdGraphNode->GetSize()
180 Возвращает FVector2f()
```

<a id="sym-215623"></a>

## UScribbleEdGraph::UScribbleEdGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 12 · function

```
UScribbleEdGraph::UScribbleEdGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer) , bIsSelecting(false)
15 Пустое тело функции.
```

<a id="sym-215624"></a>

## UScribbleEdGraph::Initialize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 18 · function

```
void UScribbleEdGraph::Initialize(const TSharedPtr<FScribbleGraphData> & InScribbleGraphData)
```

AST · строки 18–32

```
20 Если (!InScribbleGraphData)
22   Завершает вызов без значения
25 Записывает в GraphData значение InScribbleGraphData
27 Перебор — for (TSharedPtr<FScribbleNode> ScribbleNode : *InScribbleGraphData)
29   Вызывает check(ScribbleNode)
30   Вызывает AddScribbleNode(ScribbleNode)
```

<a id="sym-215625"></a>

## UScribbleEdGraph::FindNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 34 · function

```
const UScribbleEdGraphNode * UScribbleEdGraph::FindNode(const FGuid & InNodeId) const
```

AST · строки 34–41

```
36 Если (UScribbleEdGraphNode* const* NodePtr = NodeIdLookup.Find(InNodeId))
38   Возвращает *NodePtr
40 Возвращает nullptr
```

<a id="sym-215626"></a>

## UScribbleEdGraph::FindNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 43 · function

```
UScribbleEdGraphNode * UScribbleEdGraph::FindNode(const FGuid & InNodeId)
```

AST · строки 43–47

```
45 Объявляет — const UScribbleEdGraph* ConstThis = this;
46 Возвращает const_cast<UScribbleEdGraphNode*>(ConstThis->FindNode(InNodeId))
```

<a id="sym-215627"></a>

## UScribbleEdGraph::AddScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 49 · function

```
FGuid UScribbleEdGraph::AddScribbleNode(const TSharedPtr<FScribbleNode> & InNode)
```

AST · строки 49–69

```
51 Если (!GraphData || !InNode)
53   Возвращает FGuid()
56 Если (const UScribbleEdGraphNode* ExistingNode = FindNode(InNode->GetId()))
58   Возвращает ExistingNode->GetNodeId()
61 Операция — (void)GraphData->AddNode(InNode)
63 Объявляет — UScribbleEdGraphNode* ScribbleEdGraphNode = NewObject<UScribbleEdGraphNode>(this);
64 Вызывает ScribbleEdGraphNode->Initialize(InNode)
65 Вызывает NodeIdLookup.Add(InNode->GetId(), ScribbleEdGraphNode)
67 Вызывает AddNode(ScribbleEdGraphNode, false, false)
68 Возвращает InNode->GetId()
```

<a id="sym-215628"></a>

## UScribbleEdGraph::RemoveScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 71 · function

```
bool UScribbleEdGraph::RemoveScribbleNode(const TSharedPtr<FScribbleNode> & InNode)
```

AST · строки 71–92

```
73 Если (!GraphData || !InNode)
75   Возвращает false
78 Если (!GraphData->RemoveNode(InNode))
80   Возвращает false
83 Объявляет — UScribbleEdGraphNode* ScribbleEdGraphNode = FindNode(InNode->GetId());
84 Вызывает NodeIdLookup.Remove(InNode->GetId())
85 Вызывает SelectedNodes.Remove(InNode->GetId())
86 Если (ScribbleEdGraphNode)
88   Вызывает RemoveNode(ScribbleEdGraphNode)
91 Возвращает true
```

<a id="sym-215629"></a>

## UScribbleEdGraph::RemoveScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 94 · function

```
bool UScribbleEdGraph::RemoveScribbleNode(const FGuid & InGuid)
```

AST · строки 94–106

```
96 Если (!GraphData)
98   Возвращает false
100 Объявляет — TSharedPtr<FScribbleNode> Node = GraphData->FindNodePtr(InGuid);
101 Если (!Node)
103   Возвращает false
105 Возвращает RemoveScribbleNode(Node)
```

<a id="sym-215630"></a>

## UScribbleEdGraph::Contains

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 108 · function

```
bool UScribbleEdGraph::Contains(const FGuid & InNodeId) const
```

AST · строки 108–111

```
110 Возвращает FindNode(InNodeId) != nullptr
```

<a id="sym-215631"></a>

## UScribbleEdGraph::GetGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 113 · function

```
FScribbleGraphData * UScribbleEdGraph::GetGraphData()
```

Возвращает результат GraphData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GraphData.Get()
```

<a id="sym-215632"></a>

## UScribbleEdGraph::GetGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 118 · function

```
const FScribbleGraphData * UScribbleEdGraph::GetGraphData() const
```

Возвращает результат GraphData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает GraphData.Get()
```

<a id="sym-215633"></a>

## UScribbleEdGraph::RebuildGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 123 · function

```
void UScribbleEdGraph::RebuildGraph()
```

AST · строки 123–144

```
125 Если (!GraphData)
127   Завершает вызов без значения
131 Вызывает Nodes.Reset()
132 Вызывает NodeIdLookup.Reset()
134 Вызывает GraphData->IncrementChangeBracket()
136 Перебор — for (const TSharedPtr<FScribbleNode>& ScribbleNode : *GraphData)
138   Вызывает check(ScribbleNode)
139   Вызывает AddScribbleNode(ScribbleNode)
142 Вызывает GraphData->DecrementChangeBracket()
143 Вызывает NotifyGraphChanged()
```

<a id="sym-215634"></a>

## UScribbleEdGraph::SelectAllNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 146 · function

```
void UScribbleEdGraph::SelectAllNodes()
```

AST · строки 146–149

```
148 Вызывает SelectNodes(GetAllNodeIds())
```

<a id="sym-215635"></a>

## UScribbleEdGraph::ClearSelection

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 151 · function

```
void UScribbleEdGraph::ClearSelection()
```

Передаёт управление SelectNodes с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает SelectNodes({})
```

<a id="sym-215636"></a>

## UScribbleEdGraph::RemoveAllNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 156 · function

```
void UScribbleEdGraph::RemoveAllNodes()
```

AST · строки 156–184

```
158 Если (Nodes.IsEmpty())
160   Завершает вызов без значения
163 Если (!GraphData)
165   Завершает вызов без значения
168 Вызывает GraphData->IncrementChangeBracket()
170 Объявляет — TArray<UEdGraphNode*> NodesToRemove = Nodes;
171 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
173   Если (const UScribbleEdGraphNode* NodeToRemove = Cast<UScribbleEdGraphNode>(NodesToRemove[NodeIndex]))
175     Вызывает RemoveScribbleNode(NodeToRemove->GetNodeId())
179 Вызывает Nodes.Reset()
181 Вызывает GraphData->DecrementChangeBracket()
183 Вызывает NotifyGraphChanged()
```

<a id="sym-215637"></a>

## UScribbleEdGraph::GetAllNodeIds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 186 · function

```
TArray<FGuid> UScribbleEdGraph::GetAllNodeIds() const
```

AST · строки 186–198

```
188 Объявляет — TArray<FGuid> NodeIds;
189 Вызывает NodeIds.Reserve(Nodes.Num())
190 Перебор — for (const TObjectPtr<UEdGraphNode>& Node : Nodes)
192   Если (const UScribbleEdGraphNode* ScribbleEdGraphNode = Cast<UScribbleEdGraphNode>(Node))
194     Вызывает NodeIds.Add(ScribbleEdGraphNode->GetNodeId())
197 Возвращает NodeIds
```

<a id="sym-215638"></a>

## UScribbleEdGraph::RemoveSelectedNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 200 · function

```
void UScribbleEdGraph::RemoveSelectedNodes()
```

AST · строки 200–233

```
202 Если (Nodes.IsEmpty() || SelectedNodes.IsEmpty())
204   Завершает вызов без значения
207 Если (!GraphData)
209   Завершает вызов без значения
212 Вызывает GraphData->IncrementChangeBracket()
214 Объявляет — TArray<TObjectPtr<UEdGraphNode>> NodesToRemove = Nodes;
215 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
217   Объявляет — UScribbleEdGraphNode* ScribbleEdGraphNode = Cast<UScribbleEdGraphNode>(NodesToRemove[NodeIndex]);
218   Если (!ScribbleEdGraphNode)
220     Переходит к следующей итерации — continue;
222   Если (!SelectedNodes.Contains(ScribbleEdGraphNode->GetNodeId()))
224     Переходит к следующей итерации — continue;
226   Вызывает RemoveScribbleNode(ScribbleEdGraphNode->GetNodeId())
229 Вызывает SelectedNodes.Reset()
230 Вызывает GraphData->DecrementChangeBracket()
232 Вызывает NotifyGraphChanged()
```

<a id="sym-215639"></a>

## UScribbleEdGraph::IsNodeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 235 · function

```
bool UScribbleEdGraph::IsNodeSelected(const FGuid & InNodeId) const
```

Возвращает результат SelectedNodes.Contains с аргументами InNodeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает SelectedNodes.Contains(InNodeId)
```

<a id="sym-215640"></a>

## UScribbleEdGraph::IsNodeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 240 · function

```
bool UScribbleEdGraph::IsNodeSelected(const TSharedPtr<FScribbleNode> & InNode) const
```

AST · строки 240–247

```
242 Если (!InNode)
244   Возвращает false
246 Возвращает IsNodeSelected(InNode->GetId())
```

<a id="sym-215641"></a>

## UScribbleEdGraph::IsNodeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 249 · function

```
bool UScribbleEdGraph::IsNodeSelected(const UScribbleEdGraphNode * InNode) const
```

AST · строки 249–256

```
251 Если (!InNode)
253   Возвращает false
255 Возвращает IsNodeSelected(InNode->GetNodeId())
```

<a id="sym-215642"></a>

## UScribbleEdGraph::GroupSelectedNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 258 · function

```
void UScribbleEdGraph::GroupSelectedNodes()
```

AST · строки 258–296

```
260 Если (!GraphData)
262   Завершает вызов без значения
265 Объявляет — TArray<TSharedPtr<FScribbleNode>> NodesToGroup;
266 Перебор — for (const FGuid& NodeId : SelectedNodes)
268   Если (const UScribbleEdGraphNode* Node = FindNode(NodeId))
270     Если (TSharedPtr<FScribbleNode> ScribbleNode = Node->GetScribbleNodePtr())
272       Вызывает NodesToGroup.Add(ScribbleNode)
277 Объявляет — TSharedPtr<FScribbleNode> GroupedNode = GraphData->GroupNodes(NodesToGroup);
278 Если (!GroupedNode)
280   Завершает вызов без значения
283 Перебор — for (const TSharedPtr<FScribbleNode>& ScribbleNode : NodesToGroup)
285   Вызывает RemoveScribbleNode(ScribbleNode)
288 Вызывает AddScribbleNode(GroupedNode)
289 Если (IsAnchorEnabled.Get(false))
291   Вызывает GroupedNode->SetAnchor(GetGraphData()->GetCurrentAnchor())
293 Вызывает NotifyGraphChanged()
295 Вызывает SelectNodes({GroupedNode->GetId()})
```

<a id="sym-215643"></a>

## UScribbleEdGraph::UngroupSelectedNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 298 · function

```
void UScribbleEdGraph::UngroupSelectedNodes()
```

AST · строки 298–336

```
300 Если (!GraphData)
302   Завершает вызов без значения
305 Если (SelectedNodes.Num() != 1)
307   Завершает вызов без значения
310 Объявляет — TSharedPtr<FScribbleNode> GroupedNode;
311 Если (const UScribbleEdGraphNode* Node = FindNode(SelectedNodes[0]))
313   Если (TSharedPtr<FScribbleNode> ScribbleNode = Node->GetScribbleNodePtr())
315     Записывает в GroupedNode значение ScribbleNode
319 Объявляет — TArray<TSharedPtr<FScribbleNode>> UngroupedNodes = GraphData->UngroupNode(GroupedNode);
320 Если (UngroupedNodes.IsEmpty())
322   Завершает вызов без значения
325 Вызывает RemoveScribbleNode(GroupedNode)
327 Объявляет — TArray<FGuid> NodesToSelect;
328 Перебор — for (const TSharedPtr<FScribbleNode>& UngroupedNode : UngroupedNodes)
330   Вызывает AddScribbleNode(UngroupedNode)
331   Вызывает NodesToSelect.Add(UngroupedNode->GetId())
333 Вызывает NotifyGraphChanged()
335 Вызывает SelectNodes(NodesToSelect)
```

<a id="sym-215644"></a>

## UScribbleEdGraph::NotifyGraphChanged

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 338 · function

```
void UScribbleEdGraph::NotifyGraphChanged()
```

AST · строки 338–348

```
340 Если (GraphData)
342   Если (GraphData->ChangeBracket > 0)
344     Завершает вызов без значения
347 Вызывает Super::NotifyGraphChanged()
```

<a id="sym-215645"></a>

## UScribbleEdGraph::GetAllNodesBounds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 350 · function

```
FBox2D UScribbleEdGraph::GetAllNodesBounds() const
```

AST · строки 350–365

```
352 Если (Nodes.IsEmpty())
354   Возвращает FBox2D()
357 Объявляет — FBox2D Bounds(EForceInit::ForceInit);
358 Перебор — for (const TObjectPtr<UEdGraphNode>& Node : Nodes)
360   Объявляет — const FVector2D TopLeft(Node->NodePosX, Node->NodePosY);
361   Обновляет Bounds операцией += с TopLeft
362   Обновляет Bounds операцией += с TopLeft + FVector2D(Node->GetSize())
364 Возвращает Bounds
```

<a id="sym-215646"></a>

## UScribbleEdGraph::GetSelectedNodesBounds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 367 · function

```
FBox2D UScribbleEdGraph::GetSelectedNodesBounds() const
```

AST · строки 367–375

```
369 Если (Nodes.IsEmpty() || SelectedNodes.IsEmpty())
371   Возвращает FBox2D()
374 Возвращает GetNodesBounds(SelectedNodes)
```

<a id="sym-215647"></a>

## UScribbleEdGraph::SelectNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraph.cpp, строка 377 · function

```
void UScribbleEdGraph::SelectNodes(const TArray<FGuid> & InNodeIds)
```

AST · строки 377–402

```
379 Вызывает SelectedNodes.Reset()
381 Объявляет — TSet<const UEdGraphNode*> NodesToSelect;
382 Перебор — for (const FGuid& NodeId : InNodeIds)
384   Если (const UScribbleEdGraphNode* Node = FindNode(NodeId))
386     Вызывает SelectedNodes.Add(NodeId)
387     Вызывает NodesToSelect.Add(Node)
391 Если (NodesToSelect.IsEmpty())
393   Завершает вызов без значения
396 Если (bIsSelecting)
398   Завершает вызов без значения
400 Объявляет — const TGuardValue<bool> _(bIsSelecting, true);
401 Вызывает SelectNodeSet(NodesToSelect)
```

<a id="sym-215648"></a>

## FScribbleEdGraphCommands::RegisterCommands

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphCommands.cpp, строка 7 · function

```
void FScribbleEdGraphCommands::RegisterCommands()
```

AST · строки 7–16

```
9 Вызывает UI_COMMAND(FrameSelection, "Frame Selection", "Expands and frames the selection graph", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
10 Вызывает UI_COMMAND(DeleteSelection, "Delete Selection", "Delete the selected elements from the graph", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
11 Вызывает UI_COMMAND(SelectAll, "Select All", "Select all scribble elements", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
12 Вызывает UI_COMMAND(GroupSelection, "Group Selection", "Groups the selected elements in the graph", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::G))
13 Вызывает UI_COMMAND(UngroupSelection, "Ungroup Selection", "Ungroups the selected elements in the graph", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::G))
14 Вызывает UI_COMMAND(SelectionTool, "Selection Tool", "Enables / Disables the Selection Tool", EUserInterfaceActionType::Button, FInputChord(EKeys::V))
15 Вызывает UI_COMMAND(BrushTool, "Brush Tool", "Enables / Disables the Brush Tool", EUserInterfaceActionType::Button, FInputChord(EKeys::B))
```

<a id="sym-215649"></a>

## UScribbleEdGraphNode::UScribbleEdGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 11 · function

```
UScribbleEdGraphNode::UScribbleEdGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-215650"></a>

## UScribbleEdGraphNode::~UScribbleEdGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 16 · function

```
UScribbleEdGraphNode::~UScribbleEdGraphNode()
```

AST · строки 16–25

```
18 Объявляет — FScribbleNode* ScribbleNode = GetScribbleNode();
19 Если (!ScribbleNode)
21   Завершает вызов без значения
23 Вызывает ScribbleNode->OnPositionChanged().Remove(PositionChangedDelegateHandle)
24 Вызывает ScribbleNode->OnSizeChanged().Remove(SizeChangedDelegateHandle)
```

<a id="sym-215651"></a>

## UScribbleEdGraphNode::GetScribbleEdGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 27 · function

```
UScribbleEdGraph * UScribbleEdGraphNode::GetScribbleEdGraph() const
```

AST · строки 27–30

```
29 Возвращает CastChecked<UScribbleEdGraph>(GetOuter())
```

<a id="sym-215652"></a>

## UScribbleEdGraphNode::Initialize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 32 · function

```
void UScribbleEdGraphNode::Initialize(const TSharedPtr<FScribbleNode> & InScribbleNode)
```

AST · строки 32–67

```
34 Если (!InScribbleNode)
36   Завершает вызов без значения
38 Записывает в WeakScribbleNode значение InScribbleNode
40 Записывает в NodePosX значение InScribbleNode->GetPosition().X
41 Записывает в NodePosY значение InScribbleNode->GetPosition().Y
42 Записывает в NodeWidth значение InScribbleNode->GetSize().X
43 Записывает в NodeHeight значение InScribbleNode->GetSize().Y
45 Объявляет — TWeakObjectPtr<UScribbleEdGraphNode> WeakThis = this;
46 Записывает в PositionChangedDelegateHandle значение InScribbleNode->OnPositionChanged().AddLambda([WeakThis](const FVector2f& InNewPosition) { if(!WeakThis.IsValid()) { return; } UScribbleEdGraphNode* StrongThis = WeakThis.Get(); StrongThis->NodePosX = InNewPosition.X; StrongThis->NodePosY = InNewPosition.Y; })
57 Записывает в SizeChangedDelegateHandle значение InScribbleNode->OnSizeChanged().AddLambda([WeakThis](const FVector2f& InNewSize) { if(!WeakThis.IsValid()) { return; } UScribbleEdGraphNode* StrongThis = WeakThis.Get(); StrongThis->NodeWidth = InNewSize.X; StrongThis->NodeHeight = InNewSize.Y; })
```

<a id="sym-215653"></a>

## UScribbleEdGraphNode::Initialize::__anon527a83550102

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 47 · function

```
UScribbleEdGraphNode::Initialize::__anon527a83550102(const FVector2f& InNewPosition)
```

Лямбда AST · строки 47–55

```
46 Захват лямбды — [WeakThis]
48 Если (!WeakThis.IsValid())
50   Завершает вызов без значения
52 Объявляет — UScribbleEdGraphNode* StrongThis = WeakThis.Get();
53 Записывает в StrongThis->NodePosX значение InNewPosition.X
54 Записывает в StrongThis->NodePosY значение InNewPosition.Y
```

<a id="sym-215654"></a>

## UScribbleEdGraphNode::Initialize::__anon527a83550202

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 58 · function

```
UScribbleEdGraphNode::Initialize::__anon527a83550202(const FVector2f& InNewSize)
```

Лямбда AST · строки 58–66

```
57 Захват лямбды — [WeakThis]
59 Если (!WeakThis.IsValid())
61   Завершает вызов без значения
63 Объявляет — UScribbleEdGraphNode* StrongThis = WeakThis.Get();
64 Записывает в StrongThis->NodeWidth значение InNewSize.X
65 Записывает в StrongThis->NodeHeight значение InNewSize.Y
```

<a id="sym-215655"></a>

## UScribbleEdGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 69 · function

```
const FScribbleNode * UScribbleEdGraphNode::GetScribbleNode() const
```

AST · строки 69–76

```
71 Если (WeakScribbleNode.IsValid())
73   Возвращает WeakScribbleNode.Pin().Get()
75 Возвращает nullptr
```

<a id="sym-215656"></a>

## UScribbleEdGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 78 · function

```
FScribbleNode * UScribbleEdGraphNode::GetScribbleNode()
```

AST · строки 78–85

```
80 Если (WeakScribbleNode.IsValid())
82   Возвращает WeakScribbleNode.Pin().Get()
84 Возвращает nullptr
```

<a id="sym-215657"></a>

## UScribbleEdGraphNode::GetScribbleNodePtr

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 87 · function

```
TSharedPtr<FScribbleNode> UScribbleEdGraphNode::GetScribbleNodePtr() const
```

AST · строки 87–94

```
89 Если (WeakScribbleNode.IsValid())
91   Возвращает WeakScribbleNode.Pin()
93 Возвращает nullptr
```

<a id="sym-215658"></a>

## UScribbleEdGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 96 · function

```
const FScribbleGraphData * UScribbleEdGraphNode::GetScribbleGraphData() const
```

AST · строки 96–103

```
98 Если (const FScribbleNode* ScribbleNode = GetScribbleNode())
100   Возвращает ScribbleNode->GetGraph()
102 Возвращает nullptr
```

<a id="sym-215659"></a>

## UScribbleEdGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 105 · function

```
FScribbleGraphData * UScribbleEdGraphNode::GetScribbleGraphData()
```

AST · строки 105–112

```
107 Если (FScribbleNode* ScribbleNode = GetScribbleNode())
109   Возвращает ScribbleNode->GetGraph()
111 Возвращает nullptr
```

<a id="sym-215660"></a>

## UScribbleEdGraphNode::GetNodeId

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphNode.cpp, строка 114 · function

```
const FGuid & UScribbleEdGraphNode::GetNodeId() const
```

Границы Ctags · строки 114–122

```
116 Если (const FScribbleNode* ScribbleNode = GetScribbleNode())
118   Возвращает ScribbleNode->GetId()
120 Объявляет — static constexpr FGuid InvalidGuid = FGuid();
121 Возвращает InvalidGuid
```

<a id="sym-215661"></a>

## FScribbleEdGraphPanelNodeFactory::CreateNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphPanelNodeFactory.cpp, строка 11 · function

```
TSharedPtr<SGraphNode> FScribbleEdGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

AST · строки 11–21

```
13 Если (UScribbleEdGraphNode* ScribbleEdGraphNode = Cast<UScribbleEdGraphNode>(Node))
15   Объявляет — TSharedRef<SGraphNode> GraphNode = SNew(SScribbleGraphNode, ScribbleEdGraphNode);
18   Возвращает GraphNode
20 Возвращает nullptr
```

<a id="sym-215662"></a>

## UScribbleEdGraphSchema::UScribbleEdGraphSchema

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphSchema.cpp, строка 12 · function

```
UScribbleEdGraphSchema::UScribbleEdGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-215663"></a>

## UScribbleEdGraphSchema::CreateGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphSchema.cpp, строка 17 · function

```
UScribbleEdGraphNode * UScribbleEdGraphSchema::CreateGraphNode(UScribbleEdGraph * InGraph,const FGuid & InNodeId) const
```

AST · строки 17–45

```
19 Если (!InGraph)
21   Возвращает nullptr
24 Объявляет — const FScribbleGraphData* GraphData = InGraph->GetGraphData();
25 Если (!GraphData)
27   Возвращает nullptr
30 Объявляет — static constexpr bool bSelectNewNode = false;
32 Если (TSharedPtr<FScribbleNode> ScribbleNode = GraphData->FindNodePtr(InNodeId))
34   Объявляет — FGraphNodeCreator<UScribbleEdGraphNode> GraphNodeCreator(*InGraph);
35   Объявляет — UScribbleEdGraphNode* ScribbleEdGraphNode = GraphNodeCreator.CreateNode(bSelectNewNode);
36   Вызывает ScribbleEdGraphNode->Initialize(ScribbleNode)
37   Вызывает GraphNodeCreator.Finalize()
39   Вызывает InGraph->NodeIdLookup.Add(InNodeId, ScribbleEdGraphNode)
41   Возвращает ScribbleEdGraphNode
44 Возвращает nullptr
```

<a id="sym-215664"></a>

## UScribbleEdGraphSchema::CanCreateConnection

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphSchema.cpp, строка 47 · function

```
const FPinConnectionResponse UScribbleEdGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 47–52

```
49 Объявляет — FPinConnectionResponse Response;
50 Записывает в Response.Response значение CONNECT_RESPONSE_DISALLOW
51 Возвращает Response
```

<a id="sym-215665"></a>

## UScribbleEdGraphSchema::SetNodePosition

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphSchema.cpp, строка 54 · function

```
void UScribbleEdGraphSchema::SetNodePosition(UEdGraphNode * InNode,const FVector2f & InPosition) const
```

AST · строки 54–65

```
56 Вызывает Super::SetNodePosition(InNode, InPosition)
58 Если (UScribbleEdGraphNode* ScribbleEdGraphNode = Cast<UScribbleEdGraphNode>(InNode))
60   Если (FScribbleNode* ScribbleNode = ScribbleEdGraphNode->GetScribbleNode())
62     Вызывает ScribbleNode->SetPosition(InPosition)
```

<a id="sym-215666"></a>

## UScribbleEdGraphSchema::SetNodeSize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEdGraphSchema.cpp, строка 67 · function

```
void UScribbleEdGraphSchema::SetNodeSize(UEdGraphNode * InNode,const FVector2f & InSize) const
```

AST · строки 67–76

```
69 Если (UScribbleEdGraphNode* ScribbleEdGraphNode = Cast<UScribbleEdGraphNode>(InNode))
71   Если (FScribbleNode* ScribbleNode = ScribbleEdGraphNode->GetScribbleNode())
73     Вызывает ScribbleNode->SetSize(InSize)
```

<a id="sym-215667"></a>

## FScribbleEditorModule::StartupModule

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEditorModule.cpp, строка 11 · function

```
void FScribbleEditorModule::StartupModule()
```

AST · строки 11–16

```
13 Записывает в ScribbleEdGraphPanelNodeFactory значение MakeShareable(new FScribbleEdGraphPanelNodeFactory())
14 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(ScribbleEdGraphPanelNodeFactory)
15 Вызывает FScribbleEdGraphCommands::Register()
```

<a id="sym-215668"></a>

## FScribbleEditorModule::ShutdownModule

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Private/ScribbleEditorModule.cpp, строка 18 · function

```
void FScribbleEditorModule::ShutdownModule()
```

AST · строки 18–22

```
20 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(ScribbleEdGraphPanelNodeFactory)
21 Вызывает FScribbleEdGraphCommands::Unregister()
```

<a id="sym-215669"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FScribbleSetNodeType,EScribbleNodeType::Type)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FScribbleSetNodeType,EScribbleNodeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-215670"></a>

## SScribbleGraphPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 19 · function

```
SScribbleGraphPanel::SLATE_BEGIN_ARGS(SScribbleGraphPanel)
```

AST · строки 19–28

```
20 Инициализирует — : _ScribbleEnabled(true) , _ScribbleNodeType(EScribbleNodeType::Invalid) , _ScribbleColor() , _ScribbleThickness() , _ScribblePrecision() , _ShouldDrawBackground(false) , _ShouldDrawSurroundingShadow(false) , _AllowNavigation(true)
28 Пустое тело функции.
```

<a id="sym-215671"></a>

## SScribbleGraphPanel::SLATE_ARGUMENT

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 29 · prototype

```
SScribbleGraphPanel::SLATE_ARGUMENT(TSharedPtr<FScribbleGraphData>,GraphData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-215672"></a>

## SScribbleGraphPanel::~SScribbleGraphPanel

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 44 · prototype

```
UE_API SScribbleGraphPanel::~SScribbleGraphPanel()
```

[Разбор связанной реализации](symbols-0216.md#sym-215529)

<a id="sym-215673"></a>

## SScribbleGraphPanel::Construct

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 47 · prototype

```
UE_API void SScribbleGraphPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0216.md#sym-215530)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-215674"></a>

## SScribbleGraphPanel::IsScribbleEnabled

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 49 · prototype

```
UE_API bool SScribbleGraphPanel::IsScribbleEnabled() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215534)

<a id="sym-215675"></a>

## SScribbleGraphPanel::HasActiveNodeType

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 50 · prototype

```
UE_API bool SScribbleGraphPanel::HasActiveNodeType() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215535)

<a id="sym-215676"></a>

## SScribbleGraphPanel::ActivateSelectionMode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 51 · prototype

```
UE_API void SScribbleGraphPanel::ActivateSelectionMode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215536)

<a id="sym-215677"></a>

## SScribbleGraphPanel::GetActiveNodeType

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 52 · prototype

```
UE_API EScribbleNodeType::Type SScribbleGraphPanel::GetActiveNodeType() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215537)

<a id="sym-215678"></a>

## SScribbleGraphPanel::SetActiveNodeType

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 53 · prototype

```
UE_API void SScribbleGraphPanel::SetActiveNodeType(EScribbleNodeType::Type InNodeType)
```

[Разбор связанной реализации](symbols-0216.md#sym-215538)

<a id="sym-215679"></a>

## SScribbleGraphPanel::GetScribbleEdGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 55 · prototype

```
UE_API UScribbleEdGraph * SScribbleGraphPanel::GetScribbleEdGraph()
```

[Разбор связанной реализации](symbols-0216.md#sym-215539)

<a id="sym-215680"></a>

## SScribbleGraphPanel::GetScribbleEdGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 56 · prototype

```
UE_API const UScribbleEdGraph * SScribbleGraphPanel::GetScribbleEdGraph() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215540)

<a id="sym-215681"></a>

## SScribbleGraphPanel::GetScribbleGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 57 · prototype

```
UE_API FScribbleGraphData * SScribbleGraphPanel::GetScribbleGraph()
```

[Разбор связанной реализации](symbols-0216.md#sym-215541)

<a id="sym-215682"></a>

## SScribbleGraphPanel::GetScribbleGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 58 · prototype

```
UE_API const FScribbleGraphData * SScribbleGraphPanel::GetScribbleGraph() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215542)

<a id="sym-215683"></a>

## SScribbleGraphPanel::OnMouseButtonDown

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 60 · prototype

```
UE_API FReply SScribbleGraphPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215543)

<a id="sym-215684"></a>

## SScribbleGraphPanel::OnMouseCaptureLost

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 61 · prototype

```
UE_API void SScribbleGraphPanel::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215544)

<a id="sym-215685"></a>

## SScribbleGraphPanel::OnMouseButtonUp

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 62 · prototype

```
UE_API FReply SScribbleGraphPanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215545)

<a id="sym-215686"></a>

## SScribbleGraphPanel::OnMouseMove

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 63 · prototype

```
UE_API FReply SScribbleGraphPanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215546)

<a id="sym-215687"></a>

## SScribbleGraphPanel::OnMouseLeave

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 64 · prototype

```
UE_API void SScribbleGraphPanel::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215547)

<a id="sym-215688"></a>

## SScribbleGraphPanel::OnKeyDown

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 65 · prototype

```
UE_API FReply SScribbleGraphPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215548)

<a id="sym-215689"></a>

## SScribbleGraphPanel::Tick

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 66 · prototype

```
UE_API void SScribbleGraphPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0216.md#sym-215549)

<a id="sym-215690"></a>

## SScribbleGraphPanel::OnPaint

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 67 · prototype

```
UE_API int32 SScribbleGraphPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215550)

<a id="sym-215691"></a>

## SScribbleGraphPanel::PostUndo

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 70 · prototype

```
UE_API void SScribbleGraphPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0216.md#sym-215551)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-215692"></a>

## SScribbleGraphPanel::PostRedo

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 71 · prototype

```
UE_API void SScribbleGraphPanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0216.md#sym-215552)

<a id="sym-215693"></a>

## SScribbleGraphPanel::BindCommands

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 75 · prototype

```
void SScribbleGraphPanel::BindCommands()
```

[Разбор связанной реализации](symbols-0216.md#sym-215553)

<a id="sym-215694"></a>

## SScribbleGraphPanel::UpdateScribbleVisibility

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 76 · prototype

```
void SScribbleGraphPanel::UpdateScribbleVisibility()
```

[Разбор связанной реализации](symbols-0216.md#sym-215566)

<a id="sym-215695"></a>

## SScribbleGraphPanel::HandleSelectionChanged

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 77 · prototype

```
void SScribbleGraphPanel::HandleSelectionChanged(const FGraphPanelSelectionSet & SelectionSet)
```

[Разбор связанной реализации](symbols-0216.md#sym-215567)

<a id="sym-215696"></a>

## SScribbleGraphPanel::UpdateNewNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 79 · prototype

```
bool SScribbleGraphPanel::UpdateNewNode(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215568)

<a id="sym-215697"></a>

## SScribbleGraphPanel::CancelNewNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 80 · prototype

```
bool SScribbleGraphPanel::CancelNewNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215569)

<a id="sym-215698"></a>

## SScribbleGraphPanel::CommitNewNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 81 · prototype

```
bool SScribbleGraphPanel::CommitNewNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215570)

<a id="sym-215699"></a>

## SScribbleGraph::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 106 · function

```
SScribbleGraph::SLATE_BEGIN_ARGS(SScribbleGraph)
```

AST · строки 106–113

```
107 Инициализирует — : _ShouldDrawBackground(true) , _ShouldDrawSurroundingShadow(false) , _AllowNavigation(true) , _ToolbarHAlignment(HAlign_Left) , _ToolbarVAlignment(VAlign_Top) , _ToolbarPadding(20)
113 Пустое тело функции.
```

<a id="sym-215700"></a>

## SScribbleGraph::SLATE_ARGUMENT

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 114 · function

```
SScribbleGraph::SLATE_ARGUMENT(TSharedPtr<FScribbleGraphData>,GraphData)
```

Границы Ctags · строки 114–127

```
126 Пустое тело функции.
```

<a id="sym-215701"></a>

## SScribbleGraph::~SScribbleGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 129 · prototype

```
UE_API SScribbleGraph::~SScribbleGraph()
```

[Разбор связанной реализации](symbols-0216.md#sym-215571)

<a id="sym-215702"></a>

## SScribbleGraph::Construct

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 132 · prototype

```
UE_API void SScribbleGraph::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0216.md#sym-215572)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-215703"></a>

## SScribbleGraph::GetScribbleColor

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 136 · prototype

```
FLinearColor SScribbleGraph::GetScribbleColor() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215603)

<a id="sym-215704"></a>

## SScribbleGraph::GetScribbleThickness

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 137 · prototype

```
float SScribbleGraph::GetScribbleThickness() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215604)

<a id="sym-215705"></a>

## SScribbleGraph::GetScribblePrecision

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 138 · prototype

```
float SScribbleGraph::GetScribblePrecision() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215605)

<a id="sym-215706"></a>

## SScribbleGraph::IsScribbleEnabled

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraph.h, строка 139 · function

```
bool SScribbleGraph::IsScribbleEnabled() const
```

AST · строки 139–139

```
139 Возвращает bIsScribbleEnabled
```

<a id="sym-215707"></a>

## SScribbleGraphNode::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 22 · function

```
SScribbleGraphNode::SLATE_BEGIN_ARGS(SScribbleGraphNode)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-215708"></a>

## SScribbleGraphNode::SLATE_END_ARGS

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 24 · prototype

```
SScribbleGraphNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-215709"></a>

## SScribbleGraphNode::CreatePinWidgets

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 32 · function

```
void SScribbleGraphNode::CreatePinWidgets()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-215710"></a>

## SScribbleGraphNode::AddPin

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 33 · function

```
void SScribbleGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-215711"></a>

## SScribbleGraphNode::GetNodeTooltip

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 35 · function

```
FText SScribbleGraphNode::GetNodeTooltip() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FText()
```

<a id="sym-215712"></a>

## SScribbleGraphNode::GetNodeBodyColor

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 36 · function

```
FSlateColor SScribbleGraphNode::GetNodeBodyColor() const
```

Возвращает результат FLinearColor с аргументами 0,0,0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FLinearColor(0,0,0,0)
```

<a id="sym-215713"></a>

## SScribbleGraphNode::GetNodeBodyBrush

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 37 · function

```
const FSlateBrush * SScribbleGraphNode::GetNodeBodyBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-215714"></a>

## SScribbleGraphNode::GetShadowBrush

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 38 · prototype

```
UE_API const FSlateBrush * SScribbleGraphNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215607)

<a id="sym-215715"></a>

## SScribbleGraphNode::UpdateGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 39 · prototype

```
UE_API void SScribbleGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215608)

<a id="sym-215716"></a>

## SScribbleGraphNode::OnMouseButtonDown

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 40 · prototype

```
UE_API FReply SScribbleGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215609)

<a id="sym-215717"></a>

## SScribbleGraphNode::OnMouseMove

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 41 · prototype

```
UE_API FReply SScribbleGraphNode::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215610)

<a id="sym-215718"></a>

## SScribbleGraphNode::OnMouseButtonUp

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 42 · prototype

```
UE_API FReply SScribbleGraphNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0216.md#sym-215611)

<a id="sym-215719"></a>

## SScribbleGraphNode::MoveTo

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 43 · prototype

```
UE_API void SScribbleGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0216.md#sym-215612)

<a id="sym-215720"></a>

## SScribbleGraphNode::OnPaint

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 44 · prototype

```
UE_API int32 SScribbleGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215613)

<a id="sym-215721"></a>

## SScribbleGraphNode::ComputeDesiredSize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 45 · prototype

```
UE_API FVector2D SScribbleGraphNode::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215614)

<a id="sym-215722"></a>

## SScribbleGraphNode::GetDesiredSizeForMarquee2f

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 46 · function

```
FVector2f SScribbleGraphNode::GetDesiredSizeForMarquee2f() const
```

Возвращает результат GetSizeFromScribbleNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает GetSizeFromScribbleNode()
```

<a id="sym-215723"></a>

## SScribbleGraphNode::CanBeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 47 · prototype

```
UE_API bool SScribbleGraphNode::CanBeSelected(const FVector2f & MousePositionInNode) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215615)

<a id="sym-215724"></a>

## SScribbleGraphNode::GetScribbleEdGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 51 · prototype

```
const UScribbleEdGraphNode * SScribbleGraphNode::GetScribbleEdGraphNode() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215616)

<a id="sym-215725"></a>

## SScribbleGraphNode::GetScribbleEdGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 52 · prototype

```
UScribbleEdGraphNode * SScribbleGraphNode::GetScribbleEdGraphNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215617)

<a id="sym-215726"></a>

## SScribbleGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 53 · prototype

```
const FScribbleNode * SScribbleGraphNode::GetScribbleNode() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215618)

<a id="sym-215727"></a>

## SScribbleGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 54 · prototype

```
FScribbleNode * SScribbleGraphNode::GetScribbleNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215619)

<a id="sym-215728"></a>

## SScribbleGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 55 · prototype

```
const FScribbleGraphData * SScribbleGraphNode::GetScribbleGraphData() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215620)

<a id="sym-215729"></a>

## SScribbleGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 56 · prototype

```
FScribbleGraphData * SScribbleGraphNode::GetScribbleGraphData()
```

[Разбор связанной реализации](symbols-0216.md#sym-215621)

<a id="sym-215730"></a>

## SScribbleGraphNode::GetSizeFromScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/SScribbleGraphNode.h, строка 58 · prototype

```
FVector2f SScribbleGraphNode::GetSizeFromScribbleNode() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215622)

<a id="sym-215731"></a>

## UScribbleEdGraph::Initialize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 23 · prototype

```
void UScribbleEdGraph::Initialize(const TSharedPtr<FScribbleGraphData> & InScribbleGraphData)
```

[Разбор связанной реализации](symbols-0216.md#sym-215624)

<a id="sym-215732"></a>

## UScribbleEdGraph::GetGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 25 · prototype

```
FScribbleGraphData * UScribbleEdGraph::GetGraphData()
```

[Разбор связанной реализации](symbols-0216.md#sym-215631)

<a id="sym-215733"></a>

## UScribbleEdGraph::GetGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 26 · prototype

```
const FScribbleGraphData * UScribbleEdGraph::GetGraphData() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215632)

<a id="sym-215734"></a>

## UScribbleEdGraph::RebuildGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 29 · prototype

```
void UScribbleEdGraph::RebuildGraph()
```

[Разбор связанной реализации](symbols-0216.md#sym-215633)

Комментарий исходника

```
Rebuilds graph from selection
```

<a id="sym-215735"></a>

## UScribbleEdGraph::SelectNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 32 · prototype

```
void UScribbleEdGraph::SelectNodes(const TArray<FGuid> & InNodeIds)
```

[Разбор связанной реализации](symbols-0216.md#sym-215647)

Комментарий исходника

```
Select the nodes
```

<a id="sym-215736"></a>

## UScribbleEdGraph::GetNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 35 · function

```
const TArray<TObjectPtr<UEdGraphNode>> & UScribbleEdGraph::GetNodes() const
```

Границы Ctags · строки 35–35

```
35 Возвращает Nodes
```

<a id="sym-215737"></a>

## UScribbleEdGraph::FindNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 38 · prototype

```
const UScribbleEdGraphNode * UScribbleEdGraph::FindNode(const FGuid & InNodeId) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215625)

Комментарий исходника

```
Returns the node given a Node Id
```

<a id="sym-215738"></a>

## UScribbleEdGraph::FindNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 39 · prototype

```
UScribbleEdGraphNode * UScribbleEdGraph::FindNode(const FGuid & InNodeId)
```

[Разбор связанной реализации](symbols-0216.md#sym-215626)

<a id="sym-215739"></a>

## UScribbleEdGraph::AddScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 41 · prototype

```
FGuid UScribbleEdGraph::AddScribbleNode(const TSharedPtr<FScribbleNode> & InNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215627)

<a id="sym-215740"></a>

## UScribbleEdGraph::RemoveScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 42 · prototype

```
bool UScribbleEdGraph::RemoveScribbleNode(const TSharedPtr<FScribbleNode> & InNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215628)

<a id="sym-215741"></a>

## UScribbleEdGraph::RemoveScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 43 · prototype

```
bool UScribbleEdGraph::RemoveScribbleNode(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0216.md#sym-215629)

<a id="sym-215742"></a>

## UScribbleEdGraph::Contains

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 46 · prototype

```
bool UScribbleEdGraph::Contains(const FGuid & InNodeId) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215630)

Комментарий исходника

```
Returns true if the node given a Node Id exists
```

<a id="sym-215743"></a>

## UScribbleEdGraph::SelectAllNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 48 · prototype

```
void UScribbleEdGraph::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215634)

<a id="sym-215744"></a>

## UScribbleEdGraph::ClearSelection

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 49 · prototype

```
void UScribbleEdGraph::ClearSelection()
```

[Разбор связанной реализации](symbols-0216.md#sym-215635)

<a id="sym-215745"></a>

## UScribbleEdGraph::RemoveAllNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 50 · prototype

```
void UScribbleEdGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215636)

<a id="sym-215746"></a>

## UScribbleEdGraph::GetAllNodeIds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 51 · prototype

```
TArray<FGuid> UScribbleEdGraph::GetAllNodeIds() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215637)

<a id="sym-215747"></a>

## UScribbleEdGraph::GetSelectedNodeIds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 52 · function

```
const TArray<FGuid> & UScribbleEdGraph::GetSelectedNodeIds() const
```

Границы Ctags · строки 52–52

```
52 Возвращает SelectedNodes
```

<a id="sym-215748"></a>

## UScribbleEdGraph::RemoveSelectedNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 53 · prototype

```
void UScribbleEdGraph::RemoveSelectedNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215638)

<a id="sym-215749"></a>

## UScribbleEdGraph::IsNodeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 54 · prototype

```
bool UScribbleEdGraph::IsNodeSelected(const FGuid & InNodeId) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215639)

<a id="sym-215750"></a>

## UScribbleEdGraph::IsNodeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 55 · prototype

```
bool UScribbleEdGraph::IsNodeSelected(const TSharedPtr<FScribbleNode> & InNode) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215640)

<a id="sym-215751"></a>

## UScribbleEdGraph::IsNodeSelected

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 56 · prototype

```
bool UScribbleEdGraph::IsNodeSelected(const UScribbleEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215641)

<a id="sym-215752"></a>

## UScribbleEdGraph::GroupSelectedNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 58 · prototype

```
void UScribbleEdGraph::GroupSelectedNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215642)

<a id="sym-215753"></a>

## UScribbleEdGraph::UngroupSelectedNodes

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 59 · prototype

```
void UScribbleEdGraph::UngroupSelectedNodes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215643)

<a id="sym-215754"></a>

## UScribbleEdGraph::NotifyGraphChanged

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 61 · prototype

```
void UScribbleEdGraph::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-0216.md#sym-215644)

<a id="sym-215755"></a>

## UScribbleEdGraph::GetAllNodesBounds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 64 · prototype

```
FBox2D UScribbleEdGraph::GetAllNodesBounds() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215645)

<a id="sym-215756"></a>

## UScribbleEdGraph::GetSelectedNodesBounds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 65 · prototype

```
FBox2D UScribbleEdGraph::GetSelectedNodesBounds() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215646)

<a id="sym-215757"></a>

## UScribbleEdGraph::GetNodesBounds

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraph.h, строка 68 · function

```
FBox2D UScribbleEdGraph::GetNodesBounds(const RangeType & InNodeIds) const
```

AST · строки 68–81

```
70 Объявляет — FBox2D Bounds(EForceInit::ForceInit);
71 Перебор — for (const FGuid& NodeId : InNodeIds)
73   Если (const UScribbleEdGraphNode* Node = FindNode(NodeId))
75     Объявляет — const FVector2D TopLeft(Node->NodePosX, Node->NodePosY);
76     Обновляет Bounds операцией += с TopLeft
77     Обновляет Bounds операцией += с TopLeft + FVector2D(Node->GetSize())
80 Возвращает Bounds
```

<a id="sym-215758"></a>

## FScribbleEdGraphCommands::FScribbleEdGraphCommands

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphCommands.h, строка 12 · function

```
FScribbleEdGraphCommands::FScribbleEdGraphCommands()
```

AST · строки 12–19

```
12 Инициализирует — : TCommands<FScribbleEdGraphCommands> ( "ScribbleEdGraph", NSLOCTEXT("Contexts", "ScribbleEdGraph", "Scribble"), NAME_None, // "MainFrame" // @todo Fix this crash FAppStyle::Get().GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-215759"></a>

## FScribbleEdGraphCommands::RegisterCommands

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphCommands.h, строка 45 · prototype

```
void FScribbleEdGraphCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0216.md#sym-215648)

Комментарий исходника

```
Initialize commands
```

<a id="sym-215760"></a>

## UScribbleEdGraphNode::~UScribbleEdGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 23 · prototype

```
UScribbleEdGraphNode::~UScribbleEdGraphNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215650)

<a id="sym-215761"></a>

## UScribbleEdGraphNode::GetScribbleEdGraph

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 25 · prototype

```
class:UScribbleEdGraph * UScribbleEdGraphNode::GetScribbleEdGraph() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215651)

<a id="sym-215762"></a>

## UScribbleEdGraphNode::Initialize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 27 · prototype

```
void UScribbleEdGraphNode::Initialize(const TSharedPtr<FScribbleNode> & InScribbleNode)
```

[Разбор связанной реализации](symbols-0216.md#sym-215652)

<a id="sym-215763"></a>

## UScribbleEdGraphNode::AllocateDefaultPins

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 30 · function

```
void UScribbleEdGraphNode::AllocateDefaultPins()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-215764"></a>

## UScribbleEdGraphNode::ShowPaletteIconOnNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 31 · function

```
bool UScribbleEdGraphNode::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-215765"></a>

## UScribbleEdGraphNode::GetIconAndTint

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 32 · function

```
FSlateIcon UScribbleEdGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FSlateIcon()
```

<a id="sym-215766"></a>

## UScribbleEdGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 34 · prototype

```
const FScribbleNode * UScribbleEdGraphNode::GetScribbleNode() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215655)

<a id="sym-215767"></a>

## UScribbleEdGraphNode::GetScribbleNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 35 · prototype

```
FScribbleNode * UScribbleEdGraphNode::GetScribbleNode()
```

[Разбор связанной реализации](symbols-0216.md#sym-215656)

<a id="sym-215768"></a>

## UScribbleEdGraphNode::GetScribbleNodePtr

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 36 · prototype

```
TSharedPtr<FScribbleNode> UScribbleEdGraphNode::GetScribbleNodePtr() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215657)

<a id="sym-215769"></a>

## UScribbleEdGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 37 · prototype

```
const FScribbleGraphData * UScribbleEdGraphNode::GetScribbleGraphData() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215658)

<a id="sym-215770"></a>

## UScribbleEdGraphNode::GetScribbleGraphData

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 38 · prototype

```
FScribbleGraphData * UScribbleEdGraphNode::GetScribbleGraphData()
```

[Разбор связанной реализации](symbols-0216.md#sym-215659)

<a id="sym-215771"></a>

## UScribbleEdGraphNode::GetNodeId

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphNode.h, строка 40 · prototype

```
const FGuid & UScribbleEdGraphNode::GetNodeId() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215660)

<a id="sym-215772"></a>

## FScribbleEdGraphPanelNodeFactory::CreateNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphPanelNodeFactory.h, строка 14 · prototype

```
UE_API TSharedPtr<class SGraphNode> FScribbleEdGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215661)

<a id="sym-215773"></a>

## UScribbleEdGraphSchema::GetParentContextMenuName

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphSchema.h, строка 20 · function

```
FName UScribbleEdGraphSchema::GetParentContextMenuName() const
```

AST · строки 20–20

```
20 Возвращает NAME_None
```

<a id="sym-215774"></a>

## UScribbleEdGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphSchema.h, строка 21 · function

```
bool UScribbleEdGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-215775"></a>

## UScribbleEdGraphSchema::CanCreateConnection

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphSchema.h, строка 22 · prototype

```
const FPinConnectionResponse UScribbleEdGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215664)

<a id="sym-215776"></a>

## UScribbleEdGraphSchema::SetNodePosition

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphSchema.h, строка 23 · prototype

```
void UScribbleEdGraphSchema::SetNodePosition(UEdGraphNode * InNode,const FVector2f & InPosition) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215665)

<a id="sym-215777"></a>

## UScribbleEdGraphSchema::SetNodeSize

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphSchema.h, строка 24 · prototype

```
void UScribbleEdGraphSchema::SetNodeSize(UEdGraphNode * InNode,const FVector2f & InSize) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215666)

<a id="sym-215778"></a>

## UScribbleEdGraphSchema::CreateGraphNode

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/Public/ScribbleEdGraphSchema.h, строка 27 · prototype

```
UScribbleEdGraphNode * UScribbleEdGraphSchema::CreateGraphNode(UScribbleEdGraph * InGraph,const FGuid & InNodeId) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215663)

<a id="sym-215779"></a>

## UEraseMorphTargetBrushOpProps::GetStrength

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 24 · function

```
float UEraseMorphTargetBrushOpProps::GetStrength()
```

AST · строки 24–24

```
24 Возвращает Strength
```

<a id="sym-215780"></a>

## UEraseMorphTargetBrushOpProps::SetStrength

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 25 · function

```
void UEraseMorphTargetBrushOpProps::SetStrength(float NewStrength)
```

AST · строки 25–25

```
25 Записывает в Strength значение FMathf::Clamp(NewStrength, 0.0f, 1.0f)
```

<a id="sym-215781"></a>

## UEraseMorphTargetBrushOpProps::GetFalloff

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 26 · function

```
float UEraseMorphTargetBrushOpProps::GetFalloff()
```

AST · строки 26–26

```
26 Возвращает Falloff
```

<a id="sym-215782"></a>

## UEraseMorphTargetBrushOpProps::SupportsStrengthPressure

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 27 · function

```
bool UEraseMorphTargetBrushOpProps::SupportsStrengthPressure()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-215783"></a>

## FEraseMorphTargetBrushOp::FEraseMorphTargetBrushOp

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 40 · function

```
FEraseMorphTargetBrushOp::FEraseMorphTargetBrushOp(GetMeshWithoutCurrentMorphFuncType InFunc)
```

AST · строки 40–43

```
42 Записывает в GetMeshWithoutCurrentMorphFunc значение MoveTemp(InFunc)
```

<a id="sym-215784"></a>

## FEraseMorphTargetBrushOp::GetBrushTargetType

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 45 · function

```
ESculptBrushOpTargetType FEraseMorphTargetBrushOp::GetBrushTargetType() const
```

AST · строки 45–48

```
47 Возвращает ESculptBrushOpTargetType::SculptMesh
```

<a id="sym-215785"></a>

## FEraseMorphTargetBrushOp::SupportsStrokeType

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 52 · function

```
bool FEraseMorphTargetBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 52–63

```
54 Выбор ветви — switch (StrokeType)
56   Ветка EMeshSculptStrokeType::Airbrush
57   Ветка EMeshSculptStrokeType::Dots
58   Ветка EMeshSculptStrokeType::Spacing
59     Возвращает true
60   Ветка default
61     Возвращает false
```

<a id="sym-215786"></a>

## FEraseMorphTargetBrushOp::ApplyStamp

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 65 · function

```
void FEraseMorphTargetBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewPositionsOut)
```

AST · строки 65–90

```
67 Объявляет — const FDynamicMesh3* MeshWithoutCurentMorph = GetMeshWithoutCurrentMorphFunc();
69 Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
71 Объявляет — double UsePower = Stamp.Power * Stamp.Radius * Stamp.DeltaTime * BrushSpeedTuning;
73 Вызывает ParallelFor(Vertices.Num(), [&](int32 k) { int32 VertIdx = Vertices[k]; FVector3d OrigPos = Mesh->GetVertex(VertIdx); FVector3d TargetPos = MeshWithoutCurentMorph->GetVertex(VertIdx); FVector3d MaxDelta = TargetPos - OrigPos; FVector3d MoveVec = UE::Geometry::Normalized(TargetPos - OrigPos, FMathd::ZeroTolerance) * UsePower; double Falloff = GetFalloff().Evaluate(Stamp, OrigPos); MoveVec = MoveVec * Falloff; MoveVec = MoveVec.GetClampedToMaxSize(MaxDelta.Length()); FVector3d NewPos = OrigPos + MoveVec; NewPositionsOut[k] = NewPos; })
```

<a id="sym-215787"></a>

## FEraseMorphTargetBrushOp::ApplyStamp::__anonf88aaf3b0102

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/EraseMorphTargetBrushOps.h, строка 74 · function

```
FEraseMorphTargetBrushOp::ApplyStamp::__anonf88aaf3b0102(int32 k)
```

Лямбда AST · строки 74–89

```
73 Захват лямбды — [&]
75 Объявляет — int32 VertIdx = Vertices[k];
76 Объявляет — FVector3d OrigPos = Mesh->GetVertex(VertIdx);
77 Объявляет — FVector3d TargetPos = MeshWithoutCurentMorph->GetVertex(VertIdx);
78 Объявляет — FVector3d MaxDelta = TargetPos - OrigPos;
80 Объявляет — FVector3d MoveVec = UE::Geometry::Normalized(TargetPos - OrigPos, FMathd::ZeroTolerance) * UsePower;
82 Объявляет — double Falloff = GetFalloff().Evaluate(Stamp, OrigPos);
84 Записывает в MoveVec значение MoveVec * Falloff
85 Записывает в MoveVec значение MoveVec.GetClampedToMaxSize(MaxDelta.Length())
87 Объявляет — FVector3d NewPos = OrigPos + MoveVec;
88 Записывает в NewPositionsOut[k] значение NewPos
```

<a id="sym-215788"></a>

## IMorphTargetEditingToolInterface::SetupMorphEditingToolCommon

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/IMorphTargetEditingToolInterface.cpp, строка 11 · function

```
void IMorphTargetEditingToolInterface::SetupMorphEditingToolCommon()
```

AST · строки 11–23

```
13 Объявляет — UInteractiveTool* Tool = CastChecked<UInteractiveTool>(this);
14 Объявляет — USkeletalMeshEditorContextObjectBase* EditorContext = Tool->GetToolManager()->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>();
17 Объявляет — auto SetupFunction = [&](UMorphTargetEditingToolProperties* InProperties) { InProperties->EditMorphTargetName = EditorContext->GetEditingMorphTarget(); };
22 Вызывает SetupCommonProperties(SetupFunction)
```

<a id="sym-215789"></a>

## IMorphTargetEditingToolInterface::SetupMorphEditingToolCommon::__anondb3a246c0102

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/IMorphTargetEditingToolInterface.cpp, строка 18 · function

```
IMorphTargetEditingToolInterface::SetupMorphEditingToolCommon::__anondb3a246c0102(UMorphTargetEditingToolProperties* InProperties)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [&]
19 Записывает в InProperties->EditMorphTargetName значение EditorContext->GetEditingMorphTarget()
```

<a id="sym-215790"></a>

## IMorphTargetEditingToolInterface::ShutdownMorphEditingToolCommon

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/IMorphTargetEditingToolInterface.cpp, строка 25 · function

```
void IMorphTargetEditingToolInterface::ShutdownMorphEditingToolCommon()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-215791"></a>

## UMorphTargetMaskToolBuilder::CanBuildTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 34 · function

```
bool UMorphTargetMaskToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 34–48

```
36 Объявляет — USkeletalMeshEditorContextObjectBase* EditorContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>();
37 Если (!EditorContext)
39   Возвращает false
42 Если (EditorContext->GetEditingMorphTarget() == NAME_None)
44   Возвращает false
47 Возвращает Super::CanBuildTool(SceneState)
```

<a id="sym-215792"></a>

## UMorphTargetMaskToolBuilder::CreateNewTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 50 · function

```
UMeshSurfacePointTool * UMorphTargetMaskToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 50–55

```
52 Объявляет — UMorphTargetMaskTool* MorphTargetEditorTool = NewObject<UMorphTargetMaskTool>(SceneState.ToolManager);
53 Вызывает MorphTargetEditorTool->SetWorld(SceneState.World)
54 Возвращает MorphTargetEditorTool
```

<a id="sym-215793"></a>

## UMorphTargetMaskToolBuilder::GetTargetRequirements

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 57 · function

```
const FToolTargetTypeRequirements & UMorphTargetMaskToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 57–68

```
59 Объявляет — static FToolTargetTypeRequirements ToolRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), USceneComponentBackedTarget::StaticClass(), USkeletonProvider::StaticClass(), });
67 Возвращает ToolRequirements
```

<a id="sym-215794"></a>

## UMorphTargetMaskToolProperties::Setup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 70 · function

```
void UMorphTargetMaskToolProperties::Setup(UMorphTargetMaskTool * InTool,TArray<FName> InVertexAttributes)
```

AST · строки 70–107

```
72 Вызывает SetFlags(RF_Transactional)
75 Объявляет — FString AssetPath = TEXT("UnknownAsset");
76 Объявляет — UToolTarget* Target = InTool->GetTarget();
77 Если (Cast<ISkeletalMeshBackedTarget>(Target))
79   Если (USkeletalMesh* SkeletalMesh = Cast<ISkeletalMeshBackedTarget>(Target)->GetSkeletalMesh())
81     Записывает в AssetPath значение SkeletalMesh->GetPathName()
85 Записывает в PropertySetCacheIdentifier значение FString::Printf(TEXT("%s::%s"), *AssetPath, *InTool->GetEditingMorphTarget().ToString())
86 Вызывает RestoreProperties(InTool, PropertySetCacheIdentifier)
88 Вызывает InTool->GetMorphTargetWeights().GenerateKeyArray(MorphTargets)
89 Если (!MorphTargets.Contains(BaseMorphTarget))
91   Записывает в BaseMorphTarget значение InTool->GetEditingMorphTarget()
94 Вызывает VertexAttributeOptions.Add(CreateNewVertexAttributeOption)
95 Вызывает VertexAttributeOptions.Add(DoNotSaveVertexAttributeOption)
96 Вызывает VertexAttributeOptions.Append(InVertexAttributes)
97 Записывает в VertexAttributes значение MoveTemp(InVertexAttributes)
100 Если (VertexAttributeOption != CreateNewVertexAttributeOption && VertexAttributeOption != DoNotSaveVertexAttributeOption)
102   Если (!VertexAttributes.Contains(VertexAttributeOption))
104     Записывает в VertexAttributeOption значение CreateNewVertexAttributeOption
```

<a id="sym-215795"></a>

## UMorphTargetMaskToolProperties::Shutdown

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 109 · function

```
void UMorphTargetMaskToolProperties::Shutdown(UMorphTargetMaskTool * InTool,EToolShutdownType InShutdownType)
```

AST · строки 109–115

```
111 Если (InShutdownType != EToolShutdownType::Cancel)
113   Вызывает SaveProperties(InTool, PropertySetCacheIdentifier)
```

<a id="sym-215796"></a>

## UMorphTargetMaskToolProperties::ShouldSaveMask

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 117 · function

```
bool UMorphTargetMaskToolProperties::ShouldSaveMask() const
```

Результат определяет оператор != для левого операнда VertexAttributeOption и правого операнда DoNotSaveVertexAttributeOption.

AST · строки 117–120

```
119 Возвращает VertexAttributeOption != DoNotSaveVertexAttributeOption
```

<a id="sym-215797"></a>

## UMorphTargetMaskToolProperties::ShouldSaveNewMask

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 122 · function

```
bool UMorphTargetMaskToolProperties::ShouldSaveNewMask() const
```

Результат определяет оператор == для левого операнда VertexAttributeOption и правого операнда CreateNewVertexAttributeOption.

AST · строки 122–125

```
124 Возвращает VertexAttributeOption == CreateNewVertexAttributeOption
```

<a id="sym-215798"></a>

## UMorphTargetMaskToolProperties::GetMorphTargets

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 127 · function

```
const TArray<FName> & UMorphTargetMaskToolProperties::GetMorphTargets()
```

Границы Ctags · строки 127–130

```
129 Возвращает MorphTargets
```

<a id="sym-215799"></a>

## UMorphTargetMaskToolProperties::GetVertexAttributeOptions

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 132 · function

```
const TArray<FName> & UMorphTargetMaskToolProperties::GetVertexAttributeOptions()
```

Границы Ctags · строки 132–135

```
134 Возвращает VertexAttributeOptions
```

<a id="sym-215800"></a>

## UMorphTargetMaskToolProperties::GetVertexAttributeIndex

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 137 · function

```
TOptional<int32> UMorphTargetMaskToolProperties::GetVertexAttributeIndex()
```

AST · строки 137–146

```
139 Если (VertexAttributeOption != CreateNewVertexAttributeOption && VertexAttributeOption != DoNotSaveVertexAttributeOption)
142   Возвращает VertexAttributes.IndexOfByKey(VertexAttributeOption)
145 Возвращает {}
```

<a id="sym-215801"></a>

## UMorphTargetMaskTool::SetupToolMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 148 · function

```
bool UMorphTargetMaskTool::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

AST · строки 148–213

```
150 Объявляет — using namespace UE::Geometry;
152 Объявляет — TArray<FName> VertexAttributes;
153 Цикл — for (int32 WeightMapIndex = 0; WeightMapIndex < InOutToolMesh.Attributes()->NumWeightLayers(); WeightMapIndex++)
155   Объявляет — FName AttributeName = InOutToolMesh.Attributes()->GetWeightLayer(WeightMapIndex)->GetName();
156   Вызывает VertexAttributes.Add(AttributeName)
159 Вызывает MaskToolProperties->Setup(this, MoveTemp(VertexAttributes))
161 Записывает в MaskToolCommitMesh значение InOutToolMesh
164 Объявляет — FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = MaskToolCommitMesh.Attributes()->GetMorphTargetAttribute(ToolMorphTargetName);
166 Записывает в ToolMorphTargetBackupAttributeName значение TEXT("MorphTargetMaskTool_ToolMorphTargetBackup")
168 Цикл с условием — while (MaskToolCommitMesh.Attributes()->HasMorphTargetAttribute(ToolMorphTargetBackupAttributeName))
170   Вызывает ToolMorphTargetBackupAttributeName.SetNumber(ToolMorphTargetBackupAttributeName.GetNumber() + 1)
173 Объявляет — FDynamicMeshMorphTargetAttribute* ToolMorphTargetBackupAttribute = new FDynamicMeshMorphTargetAttribute(&MaskToolCommitMesh);
175 Вызывает ToolMorphTargetBackupAttribute->Copy(*MorphTargetAttribute)
176 Вызывает ToolMorphTargetBackupAttribute->SetName(ToolMorphTargetBackupAttributeName)
178 Вызывает MaskToolCommitMesh.Attributes()->AttachMorphTargetAttribute(ToolMorphTargetBackupAttributeName, ToolMorphTargetBackupAttribute)
182 Если (EditorContext.IsValid())
184   Объявляет — const TArray<int32>& IsolatedTriangles = EditorContext->GetIsolatedTriangles();
185   Если (!IsolatedTriangles.IsEmpty())
187     Записывает в IsolationSubmesh значение FDynamicSubmesh3(&MaskToolCommitMesh, IsolatedTriangles)
188     Записывает в InOutToolMesh значение IsolationSubmesh->GetSubmesh()
193 Объявляет — const int32 NumAttributeLayers = InOutToolMesh.Attributes()->NumWeightLayers();
194 Вызывает InOutToolMesh.Attributes()->SetNumWeightLayers(NumAttributeLayers + 1)
195 Объявляет — FDynamicMeshWeightAttribute* ActiveWeightMap = InOutToolMesh.Attributes()->GetWeightLayer(NumAttributeLayers);
196 Вызывает ActiveWeightMap->SetName(FName("PaintLayer"))
198 Записывает в TempPaintLayerAttributeIndex значение NumAttributeLayers
201 Если (TOptional<int32> AttributeIndex = MaskToolProperties->GetVertexAttributeIndex())
203   Записывает в OutInitialAttributeIndex значение *AttributeIndex
205 Иначе
207   Записывает в OutInitialAttributeIndex значение TempPaintLayerAttributeIndex
210 Записывает в CurrentAttributeIndex значение OutInitialAttributeIndex
212 Возвращает true
```

<a id="sym-215802"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 228 · function

```
UE::MorphTargetMaskTool::Private::SSaveMaskWindow::SLATE_BEGIN_ARGS(SSaveMaskWindow)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-215803"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::SLATE_ARGUMENT

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 229 · prototype

```
UE::MorphTargetMaskTool::Private::SSaveMaskWindow::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-215804"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 236 · function

```
void UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct(const FArguments & InArgs)
```

AST · строки 236–311

```
238 Записывает в WidgetWindow значение InArgs._WidgetWindow
239 Записывает в ExistingNames значение InArgs._ExistingNames
240 Записывает в ResultPtr значение InArgs._ResultPtr
242 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.0)) [ SNew(STextBlock) .Text(FText::FromString("Mask Name: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(6.f, 0.0)) [ SNew(SEditableTextBox) .Text_Lambda([this]() { return ResultPtr->AttributeName; }) .OnTextChanged_Lambda([this](const FText& InText) { ResultPtr->AttributeName = InText; }) .OnVerifyTextChanged_Lambda([this](const FText&, FText& OutErrorMessage) { FName Name = *ResultPtr->AttributeName.ToString(); if (ExistingNames.Contains(Name)) { OutErrorMessage = FText::FromString(TEXT("The name is already used by another attribute")); return false; } return true; }) .OnTextCommitted_Lambda([this](const FText&, ETextCommit::Type CommitType) { if (CommitType == ETextCommit::OnEnter) { OnSave(); } }) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("SSaveMaskWindow_SaveButton", "Save")) .OnClicked(this, &SSaveMaskWindow::OnSave) ] +SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("SSaveMaskWindow_SkipSavingButton", "Skip Saving")) .OnClicked(this, &SSaveMaskWindow::OnSkip) ] ] ]
```

<a id="sym-215805"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0102

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 264 · function

```
UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0102()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [this]
265 Возвращает ResultPtr->AttributeName
```

<a id="sym-215806"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0202

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 268 · function

```
UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0202(const FText& InText)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [this]
269 Записывает в ResultPtr->AttributeName значение InText
```

<a id="sym-215807"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0302

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 272 · function

```
UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0302(const FText&, FText& OutErrorMessage)
```

Лямбда AST · строки 272–281

```
271 Захват лямбды — [this]
273 Объявляет — FName Name = *ResultPtr->AttributeName.ToString();
274 Если (ExistingNames.Contains(Name))
276   Записывает в OutErrorMessage значение FText::FromString(TEXT("The name is already used by another attribute"))
277   Возвращает false
280 Возвращает true
```

<a id="sym-215808"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0402

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 283 · function

```
UE::MorphTargetMaskTool::Private::SSaveMaskWindow::Construct::__anon81c41a7a0402(const FText&, ETextCommit::Type CommitType)
```

Лямбда AST · строки 283–288

```
282 Захват лямбды — [this]
284 Если (CommitType == ETextCommit::OnEnter)
286   Вызывает OnSave()
```

<a id="sym-215809"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::SupportsKeyboardFocus

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 313 · function

```
bool UE::MorphTargetMaskTool::Private::SSaveMaskWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 313–313

```
313 Возвращает true
```

<a id="sym-215810"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::IsNameValid

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 315 · function

```
bool UE::MorphTargetMaskTool::Private::SSaveMaskWindow::IsNameValid()
```

AST · строки 315–318

```
317 Возвращает !ExistingNames.Contains(FName(*ResultPtr->AttributeName.ToString()))
```

<a id="sym-215811"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::OnSave

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 319 · function

```
FReply UE::MorphTargetMaskTool::Private::SSaveMaskWindow::OnSave()
```

AST · строки 319–328

```
321 Если (IsNameValid())
323   Записывает в ResultPtr->bSave значение true
324   Вызывает CloseWindow()
327 Возвращает FReply::Handled()
```

<a id="sym-215812"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::OnSkip

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 330 · function

```
FReply UE::MorphTargetMaskTool::Private::SSaveMaskWindow::OnSkip()
```

AST · строки 330–334

```
332 Вызывает CloseWindow()
333 Возвращает FReply::Handled()
```

<a id="sym-215813"></a>

## UE::MorphTargetMaskTool::Private::SSaveMaskWindow::CloseWindow

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 336 · function

```
void UE::MorphTargetMaskTool::Private::SSaveMaskWindow::CloseWindow()
```

AST · строки 336–342

```
338 Если ( WidgetWindow.IsValid() )
340   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-215814"></a>

## UMorphTargetMaskTool::CommitToolMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 353 · function

```
void UMorphTargetMaskTool::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

AST · строки 353–468

```
355 Объявляет — using namespace UE::Geometry;
357 Если (MaskToolProperties->ShouldSaveMask())
359   Объявляет — FDynamicMeshWeightAttribute* TargetWeightMap = nullptr;
360   Если (!MaskToolProperties->ShouldSaveNewMask())
362     Записывает в TargetWeightMap значение MaskToolCommitMesh.Attributes()->GetWeightLayer(CurrentAttributeIndex)
364   Иначе
367     Объявляет — TSharedRef<SWindow> SaveMaskModalWindow = SNew(SWindow) .Title(FText::FromString("Save Vertex Attribute")) .SizingRule(ESizingRule::Autosized);
372     Объявляет — using namespace UE::MorphTargetMaskTool::Private;
373     Объявляет — SSaveMaskWindow::FResult Result;
374     Объявляет — FName InitialName = FName(GetBaseMorphTarget().ToString() + TEXT("_Mask"));
376     Цикл с условием — while (MaskToolProperties->VertexAttributes.Contains(InitialName))
378       Вызывает InitialName.SetNumber(InitialName.GetNumber() + 1)
381     Записывает в Result.AttributeName значение FText::FromName(InitialName)
384     Объявляет — TSharedRef<SSaveMaskWindow> SaveMaskWindowWidget= SNew(SSaveMaskWindow) .WidgetWindow(SaveMaskModalWindow) .ExistingNames(MaskToolProperties->VertexAttributes) .ResultPtr(&Result);
390     Вызывает SaveMaskModalWindow->SetContent(SaveMaskWindowWidget)
393     Вызывает GEditor->EditorAddModalWindow(SaveMaskModalWindow)
395     Если (Result.bSave)
398       Объявляет — const int32 NumAttributeLayers = MaskToolCommitMesh.Attributes()->NumWeightLayers();
399       Вызывает MaskToolCommitMesh.Attributes()->SetNumWeightLayers(NumAttributeLayers + 1)
400       Записывает в TargetWeightMap значение MaskToolCommitMesh.Attributes()->GetWeightLayer(NumAttributeLayers)
401       Вызывает TargetWeightMap->SetName(*Result.AttributeName.ToString())
404       Записывает в MaskToolProperties->VertexAttributeOption значение TargetWeightMap->GetName()
408   Если (TargetWeightMap)
410     Объявляет — FDynamicMeshWeightAttribute* SourceWeightMap = InToolMesh.Attributes()->GetWeightLayer(CurrentAttributeIndex);
412     Если (IsolationSubmesh)
415       Вызывает ParallelFor(InToolMesh.MaxVertexID(), [this, SourceWeightMap, TargetWeightMap, &InToolMesh](int32 SubVID) { if (!InToolMesh.IsVertex(SubVID)) { return; } int32 FullVID = IsolationSubmesh->MapVertexToBaseMesh(SubVID); if (FullVID != FDynamicMesh3::InvalidID && MaskToolCommitMesh.IsVertex(FullVID)) { float Weight = 0.0f; SourceWeightMap->GetValue(SubVID, &Weight); TargetWeightMap->SetValue(FullVID, &Weight); } })
431     Иначе
433       Вызывает ParallelFor(MaskToolCommitMesh.MaxVertexID(), [this, SourceWeightMap, TargetWeightMap](int32 VertID) { if (!MaskToolCommitMesh.IsVertex(VertID)) { return; } float Weight = 0.0f; SourceWeightMap->GetValue(VertID, &Weight); TargetWeightMap->SetValue(VertID, &Weight); })
448 Вызывает MaskToolCommitMesh.Attributes()->RemoveMorphTargetAttribute(ToolMorphTargetBackupAttributeName)
450 Если (UInteractiveToolManager* ToolManager = GetToolManager())
452   Вызывает ToolManager->BeginUndoTransaction(LOCTEXT("MorphTargetMaskTool_TransactionName", "Mask Morph Target"))
458   Объявляет — constexpr bool bForceModifiedTopology = true;
459   Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, MaskToolCommitMesh, bForceModifiedTopology)
461   Вызывает ToolManager->EndUndoTransaction()
464 Если (EditorContext.IsValid())
466   Вызывает EditorContext->NotifyMorphTargetEdited()
```

<a id="sym-215815"></a>

## UMorphTargetMaskTool::CommitToolMesh::__anon81c41a7a0502

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 416 · function

```
UMorphTargetMaskTool::CommitToolMesh::__anon81c41a7a0502(int32 SubVID)
```

Лямбда AST · строки 416–429

```
415 Захват лямбды — [this, SourceWeightMap, TargetWeightMap, &InToolMesh]
417 Если (!InToolMesh.IsVertex(SubVID))
419   Завершает вызов без значения
422 Объявляет — int32 FullVID = IsolationSubmesh->MapVertexToBaseMesh(SubVID);
423 Если (FullVID != FDynamicMesh3::InvalidID && MaskToolCommitMesh.IsVertex(FullVID))
425   Объявляет — float Weight = 0.0f;
426   Вызывает SourceWeightMap->GetValue(SubVID, &Weight)
427   Вызывает TargetWeightMap->SetValue(FullVID, &Weight)
```

<a id="sym-215816"></a>

## UMorphTargetMaskTool::CommitToolMesh::__anon81c41a7a0602

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 434 · function

```
UMorphTargetMaskTool::CommitToolMesh::__anon81c41a7a0602(int32 VertID)
```

Лямбда AST · строки 434–443

```
433 Захват лямбды — [this, SourceWeightMap, TargetWeightMap]
435 Если (!MaskToolCommitMesh.IsVertex(VertID))
437   Завершает вызов без значения
440 Объявляет — float Weight = 0.0f;
441 Вызывает SourceWeightMap->GetValue(VertID, &Weight)
442 Вызывает TargetWeightMap->SetValue(VertID, &Weight)
```

<a id="sym-215817"></a>

## UMorphTargetMaskTool::UpdatePreview

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 470 · function

```
void UMorphTargetMaskTool::UpdatePreview(const TSet<int32> * TrianglesToUpdate,const TArray<int32> * VerticesToUpdate)
```

AST · строки 470–520

```
472 Вызывает Super::UpdatePreview(TrianglesToUpdate, VerticesToUpdate)
474 Объявляет — using namespace UE::Geometry;
476 Объявляет — FDynamicMeshMorphTargetAttribute* ToolMorphTargetCache = MaskToolCommitMesh.Attributes()->GetMorphTargetAttribute(ToolMorphTargetName);
478 Объявляет — FName BaseMorphTargetAttributeName = GetBaseMorphTarget() == ToolMorphTargetName ? ToolMorphTargetBackupAttributeName : GetBaseMorphTarget();
479 Объявляет — FDynamicMeshMorphTargetAttribute* BaseToolMorphTarget = MaskToolCommitMesh.Attributes()->GetMorphTargetAttribute(BaseMorphTargetAttributeName);
481 Объявляет — int32 NumVerts = VerticesToUpdate ? VerticesToUpdate->Num() : GetSculptMesh()->MaxVertexID();
483 Вызывает ParallelFor(NumVerts, [VerticesToUpdate, this, ToolMorphTargetCache, BaseToolMorphTarget](int32 ThreadID) { int32 SubVID = VerticesToUpdate ? (*VerticesToUpdate)[ThreadID] : ThreadID; // Remap submesh VID to full mesh VID for MaskToolCommitMesh access int32 FullVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToBaseMesh(SubVID) : SubVID; if (FullVID == FDynamicMesh3::InvalidID || !MaskToolCommitMesh.IsVertex(FullVID)) { return; } const float Weight = VertexData.GetValue(SubVID); FVector Delta; BaseToolMorphTarget->GetValue(FullVID, Delta); Delta *= (1.0f - Weight); ToolMorphTargetCache->SetValue(FullVID, Delta); })
506 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
507 Объявляет — const TMap<FName, float>& MorphTargetWeights = GetMorphTargetWeights();
508 Вызывает PosePreviewMesh(ComponentSpaceTransforms, MorphTargetWeights, TrianglesToUpdate, VerticesToUpdate)
510 Если (TrianglesToUpdate)
512   Вызывает Octree.ReinsertTriangles(*TrianglesToUpdate)
514 Иначе
516   Записывает в bRebuildOctree значение true
519 Записывает в bMeshSelectorNeedsUpdate значение true
```

<a id="sym-215818"></a>

## UMorphTargetMaskTool::UpdatePreview::__anon81c41a7a0702

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 484 · function

```
UMorphTargetMaskTool::UpdatePreview::__anon81c41a7a0702(int32 ThreadID)
```

Лямбда AST · строки 484–504

```
483 Захват лямбды — [VerticesToUpdate, this, ToolMorphTargetCache, BaseToolMorphTarget]
485 Объявляет — int32 SubVID = VerticesToUpdate ? (*VerticesToUpdate)[ThreadID] : ThreadID;
490 Объявляет — int32 FullVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToBaseMesh(SubVID) : SubVID;
492 Если (FullVID == FDynamicMesh3::InvalidID || !MaskToolCommitMesh.IsVertex(FullVID))
494   Завершает вызов без значения
497 Объявляет — const float Weight = VertexData.GetValue(SubVID);
499 Объявляет — FVector Delta;
500 Вызывает BaseToolMorphTarget->GetValue(FullVID, Delta)
502 Обновляет Delta операцией *= с (1.0f - Weight)
503 Вызывает ToolMorphTargetCache->SetValue(FullVID, Delta)
```

<a id="sym-215819"></a>

## UMorphTargetMaskTool::GetEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 522 · function

```
FName UMorphTargetMaskTool::GetEditingMorphTarget()
```

AST · строки 522–530

```
524 Если (EditorContext.IsValid())
526   Возвращает EditorContext->GetEditingMorphTarget()
529 Возвращает {}
```

<a id="sym-215820"></a>

## UMorphTargetMaskTool::GetBaseMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 532 · function

```
FName UMorphTargetMaskTool::GetBaseMorphTarget()
```

AST · строки 532–535

```
534 Возвращает MaskToolProperties->BaseMorphTarget
```

<a id="sym-215821"></a>

## UMorphTargetMaskTool::GetMorphTargetWeights

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 537 · function

```
TMap<FName,float> UMorphTargetMaskTool::GetMorphTargetWeights()
```

AST · строки 537–552

```
541 Если (IsBrushMirroringEnabled() && IsInBrushMode())
543   Возвращает {}
546 Если (EditorContext.IsValid())
548   Возвращает EditorContext->GetMorphTargetWeights()
551 Возвращает {}
```

<a id="sym-215822"></a>

## UMorphTargetMaskTool::GetComponentSpaceBoneTransforms

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 554 · function

```
const TArray<FTransform> & UMorphTargetMaskTool::GetComponentSpaceBoneTransforms()
```

Границы Ctags · строки 554–573

```
556 Если (IsBrushMirroringEnabled() && IsInBrushMode())
558   Возвращает ComponentSpaceTransformsRefPose
561 Если (EditorContext.IsValid())
563   Возвращает EditorContext->GetComponentSpaceBoneTransforms(GetTarget())
566 Если (DefaultComponentSpaceBoneTransforms.IsEmpty())
568   Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(GetTarget());
569   Вызывает SkeletonProvider->GetSkeleton().GetBoneAbsoluteTransforms(DefaultComponentSpaceBoneTransforms)
572 Возвращает DefaultComponentSpaceBoneTransforms
```

<a id="sym-215823"></a>

## UMorphTargetMaskTool::ToggleBoneManipulation

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 575 · function

```
void UMorphTargetMaskTool::ToggleBoneManipulation(bool bEnable)
```

AST · строки 575–581

```
577 Если (EditorContext.IsValid())
579   Вызывает EditorContext->ToggleBoneManipulation(bEnable)
```

<a id="sym-215824"></a>

## UMorphTargetMaskTool::HandlePoseChangeDetectorEvent

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 583 · function

```
void UMorphTargetMaskTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

AST · строки 583–601

```
585 Если (InStroke())
587   Завершает вызов без значения
590 Объявляет — using namespace SkeletalMeshToolsHelper;
591 Если (Payload.CurrentState == FPoseChangeDetector::PoseStoppedChanging)
593   Записывает в bRebuildOctree значение true
595 Иначе
595   Если (Payload.CurrentState == FPoseChangeDetector::PoseJustChanged || Payload.CurrentState == FPoseChangeDetector::PoseChanged)
598     Записывает в bFastDeformPreviewMesh значение true
599     Записывает в bMeshSelectorNeedsUpdate значение true
```

<a id="sym-215825"></a>

## UMorphTargetMaskTool::Setup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 605 · function

```
void UMorphTargetMaskTool::Setup()
```

AST · строки 605–679

```
607 Записывает в EditorContext значение GetToolManager()->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>()
608 Вызывает SetupMorphEditingToolCommon()
610 Записывает в ToolMorphTargetName значение GetEditingMorphTarget()
615 Записывает в MaskToolProperties значение NewObject<UMorphTargetMaskToolProperties>(this)
616 Вызывает AddToolPropertySource(MaskToolProperties)
621 Объявляет — const FReferenceSkeleton& RefSkeleton = CastChecked<ISkeletonProvider>(GetTarget())->GetSkeleton();
622 Вызывает RefSkeleton.GetBoneAbsoluteTransforms(ComponentSpaceTransformsRefPose)
624 Записывает в MorphTargetZeroWeights значение GetMorphTargetWeights()
625 Перебор — for (TPair<FName, float>& MorphInfo : MorphTargetZeroWeights)
627   Записывает в MorphInfo.Value значение 0.0f
630 Вызывает ToggleBoneManipulation(true)
632 Вызывает PoseChangeDetector.GetNotifier().AddUObject(this, &UMorphTargetMaskTool::HandlePoseChangeDetectorEvent)
635 Вызывает Super::Setup()
638 Вызывает BaseMorphTargetWatcher.Initialize([this]() { return GetBaseMorphTarget(); }, [this](const FName& InNewBaseMorphTarget) { UpdatePreview(); }, GetBaseMorphTarget())
649 Вызывает VertexAttributeOptionWatcher.Initialize([this]() { return MaskToolProperties->VertexAttributeOption; }, [this](const FName& InNewVertexAttributeOption) { if (InNewVertexAttributeOption != MaskToolProperties->CreateNewVertexAttributeOption && InNewVertexAttributeOption != MaskToolProperties->DoNotSaveVertexAttributeOption) { // Editing a specific attribute int32 WeightMapIndex = MaskToolProperties->VertexAttributes.IndexOfByKey(InNewVertexAttributeOption); SetAttributeToPaint(WeightMapIndex); CurrentAttributeIndex = WeightMapIndex; } else { if (CurrentAttributeIndex != TempPaintLayerAttributeIndex) { SetAttributeToPaint(TempPaintLayerAttributeIndex); CurrentAttributeIndex = TempPaintLayerAttributeIndex; } } }, MaskToolProperties->VertexAttributeOption)
676 Записывает в bAnyChangeMade значение true
678 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(GetSculptMeshComponent()))
```

<a id="sym-215826"></a>

## UMorphTargetMaskTool::Setup::__anon81c41a7a0802

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 639 · function

```
UMorphTargetMaskTool::Setup::__anon81c41a7a0802()
```

Лямбда AST · строки 639–641

```
638 Захват лямбды — [this]
640 Возвращает GetBaseMorphTarget()
```

<a id="sym-215827"></a>

## UMorphTargetMaskTool::Setup::__anon81c41a7a0902

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 643 · function

```
UMorphTargetMaskTool::Setup::__anon81c41a7a0902(const FName& InNewBaseMorphTarget)
```

Лямбда AST · строки 643–645

```
642 Захват лямбды — [this]
644 Вызывает UpdatePreview()
```

<a id="sym-215828"></a>

## UMorphTargetMaskTool::Setup::__anon81c41a7a0a02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 650 · function

```
UMorphTargetMaskTool::Setup::__anon81c41a7a0a02()
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — [this]
651 Возвращает MaskToolProperties->VertexAttributeOption
```

<a id="sym-215829"></a>

## UMorphTargetMaskTool::Setup::__anon81c41a7a0b02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 654 · function

```
UMorphTargetMaskTool::Setup::__anon81c41a7a0b02(const FName& InNewVertexAttributeOption)
```

Лямбда AST · строки 654–671

```
653 Захват лямбды — [this]
655 Если (InNewVertexAttributeOption != MaskToolProperties->CreateNewVertexAttributeOption && InNewVertexAttributeOption != MaskToolProperties->DoNotSaveVertexAttributeOption)
659   Объявляет — int32 WeightMapIndex = MaskToolProperties->VertexAttributes.IndexOfByKey(InNewVertexAttributeOption);
660   Вызывает SetAttributeToPaint(WeightMapIndex)
661   Записывает в CurrentAttributeIndex значение WeightMapIndex
663 Иначе
665   Если (CurrentAttributeIndex != TempPaintLayerAttributeIndex)
667     Вызывает SetAttributeToPaint(TempPaintLayerAttributeIndex)
668     Записывает в CurrentAttributeIndex значение TempPaintLayerAttributeIndex
```

<a id="sym-215830"></a>

## UMorphTargetMaskTool::Shutdown

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 683 · function

```
void UMorphTargetMaskTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 683–690

```
685 Вызывает Super::Shutdown(ShutdownType)
687 Вызывает MaskToolProperties->Shutdown(this, ShutdownType)
689 Вызывает ShutdownMorphEditingToolCommon()
```

<a id="sym-215831"></a>

## UMorphTargetMaskTool::OnTick

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 692 · function

```
void UMorphTargetMaskTool::OnTick(float DeltaTime)
```

AST · строки 692–725

```
694 Вызывает Super::OnTick(DeltaTime)
696 Если (!InStroke())
698   Вызывает BaseMorphTargetWatcher.CheckAndUpdate()
699   Вызывает VertexAttributeOptionWatcher.CheckAndUpdate()
701   Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
702   Объявляет — TMap<FName, float> MorphTargetWeights = GetMorphTargetWeights();
704   Вызывает PoseChangeDetector.CheckPose(ComponentSpaceTransforms, MorphTargetWeights)
706   Если (bFastDeformPreviewMesh)
708     Записывает в bFastDeformPreviewMesh значение false
709     Вызывает PosePreviewMesh(ComponentSpaceTransforms, MorphTargetWeights)
712   Если (GetEditingMode() == EMeshVertexAttributePaintToolEditMode::Mesh && bMeshSelectorNeedsUpdate)
714     Записывает в bMeshSelectorNeedsUpdate значение false
715     Вызывает MeshSelector->UpdateAfterMeshDeformation()
718   Если (bRebuildOctree)
720     Записывает в bRebuildOctree значение false
722     Вызывает RebuildOctree()
```

<a id="sym-215832"></a>

## UMorphTargetMaskTool::IsInputIsolationValidOnOutput

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 727 · function

```
bool UMorphTargetMaskTool::IsInputIsolationValidOnOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 727–730

```
729 Возвращает true
```

<a id="sym-215833"></a>

## UMorphTargetMaskTool::GetHotkeyHints

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 732 · function

```
void UMorphTargetMaskTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

AST · строки 732–736

```
734 Вызывает OutHints.Add({ LOCTEXT("HintBrushSize", "Brush Size"), LOCTEXT("HintBrushSizeChord", "B + drag left/right") })
735 Вызывает OutHints.Add({ LOCTEXT("HintAttribValue", "Attribute Value"), LOCTEXT("HintAttribValueChord", "B + drag up/down") })
```

<a id="sym-215834"></a>

## UMorphTargetMaskTool::SetupCommonProperties

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 738 · function

```
void UMorphTargetMaskTool::SetupCommonProperties(const TFunction<void (UMorphTargetEditingToolProperties *)> & InSetupFunction)
```

AST · строки 738–745

```
740 Записывает в EditorToolProperties значение NewObject<UMorphTargetEditingToolProperties>(this)
742 Вызывает InSetupFunction(EditorToolProperties)
744 Вызывает AddToolPropertySource(EditorToolProperties)
```

<a id="sym-215835"></a>

## UMorphTargetMaskTool::PosePreviewMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 747 · function

```
void UMorphTargetMaskTool::PosePreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights,const TSet<int32> * TrianglesToUpdate,const TArray<int32> * VerticesToUpdate)
```

AST · строки 747–811

```
749 Объявляет — using namespace SkeletalMeshToolsHelper;
751 Объявляет — TArray<FMatrix> BoneMatrices = ComputeBoneMatrices(ComponentSpaceTransformsRefPose, ComponentSpaceTransforms);
753 Объявляет — FDynamicMesh3& SculptMesh = *GetSculptMesh();
757 Объявляет — TArray<int32> FullMeshVertArrayForIsolation;
758 Если (IsolationSubmesh)
760   Если (VerticesToUpdate)
762     Вызывает FullMeshVertArrayForIsolation.Reserve(VerticesToUpdate->Num())
763     Перебор — for (int32 SubVID : *VerticesToUpdate)
765       Вызывает FullMeshVertArrayForIsolation.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID))
768   Иначе
770     Вызывает FullMeshVertArrayForIsolation.Reserve(IsolationSubmesh->GetSubmesh().VertexCount())
771     Перебор — for (int32 SubVID : IsolationSubmesh->GetSubmesh().VertexIndicesItr())
773       Вызывает FullMeshVertArrayForIsolation.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID))
778 Объявляет — const TArray<int32>* FinalFullMeshVertArrayPtr = nullptr;
779 Если (IsolationSubmesh)
781   Записывает в FinalFullMeshVertArrayPtr значение &FullMeshVertArrayForIsolation
783 Иначе
785   Записывает в FinalFullMeshVertArrayPtr значение VerticesToUpdate
788 Объявляет — auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { int32 SculptVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (SculptVID != FDynamicMesh3::InvalidID) { SculptMesh.SetVertex(SculptVID, PosedVertPos); } };
797 Вызывает GetPosedMesh(WriteFunc, MaskToolCommitMesh, BoneMatrices, NAME_None, MorphTargetWeights, FinalFullMeshVertArrayPtr ? *FinalFullMeshVertArrayPtr : TArray<int32>())
798 Если (!TrianglesToUpdate)
800   Вызывает FMeshNormals::QuickRecomputeOverlayNormals(SculptMesh)
802 Иначе
804   Вызывает FMeshNormals::RecomputeOverlayTriNormals(SculptMesh, TrianglesToUpdate->Array())
807 Объявляет — constexpr bool bNormal = true;
808 Вызывает CastChecked<UDynamicMeshComponent>(GetSculptMeshComponent())->FastNotifyPositionsUpdated(bNormal)
810 Вызывает MeshElementsDisplay->NotifyMeshChanged()
```

<a id="sym-215836"></a>

## UMorphTargetMaskTool::PosePreviewMesh::__anon81c41a7a0c02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetMaskTool.cpp, строка 789 · function

```
UMorphTargetMaskTool::PosePreviewMesh::__anon81c41a7a0c02(FVertInfo VertInfo, const FVector& PosedVertPos)
```

Лямбда AST · строки 789–795

```
788 Захват лямбды — [&]
790 Объявляет — int32 SculptVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID;
791 Если (SculptVID != FDynamicMesh3::InvalidID)
793   Вызывает SculptMesh.SetVertex(SculptVID, PosedVertPos)
```

<a id="sym-215837"></a>

## UMorphTargetVertexSculptToolBuilder::CanBuildTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 48 · function

```
bool UMorphTargetVertexSculptToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 48–62

```
50 Объявляет — USkeletalMeshEditorContextObjectBase* EditorContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>();
51 Если (!EditorContext)
53   Возвращает false
56 Если (EditorContext->GetEditingMorphTarget() == NAME_None)
58   Возвращает false
61 Возвращает Super::CanBuildTool(SceneState)
```

<a id="sym-215838"></a>

## UMorphTargetVertexSculptToolBuilder::CreateNewTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 64 · function

```
UMeshSurfacePointTool * UMorphTargetVertexSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 64–69

```
66 Объявляет — UMorphTargetVertexSculptTool* MorphTargetEditorTool = NewObject<UMorphTargetVertexSculptTool>(SceneState.ToolManager);
67 Вызывает MorphTargetEditorTool->SetWorld(SceneState.World)
68 Возвращает MorphTargetEditorTool
```

<a id="sym-215839"></a>

## UMorphTargetVertexSculptToolBuilder::GetTargetRequirements

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 71 · function

```
const FToolTargetTypeRequirements & UMorphTargetVertexSculptToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 71–82

```
73 Объявляет — static FToolTargetTypeRequirements ToolRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), USceneComponentBackedTarget::StaticClass(), USkeletonProvider::StaticClass(), });
81 Возвращает ToolRequirements
```

<a id="sym-215840"></a>

## UMorphTargetVertexSculptTool::GetEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 84 · function

```
FName UMorphTargetVertexSculptTool::GetEditingMorphTarget()
```

AST · строки 84–92

```
86 Если (EditorContext.IsValid())
88   Возвращает EditorContext->GetEditingMorphTarget()
91 Возвращает {}
```

<a id="sym-215841"></a>

## UMorphTargetVertexSculptTool::GetMorphTargetWeights

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 94 · function

```
TMap<FName,float> UMorphTargetVertexSculptTool::GetMorphTargetWeights()
```

AST · строки 94–102

```
96 Если (EditorContext.IsValid())
98   Возвращает EditorContext->GetMorphTargetWeights()
101 Возвращает {}
```

<a id="sym-215842"></a>

## UMorphTargetVertexSculptTool::GetComponentSpaceBoneTransforms

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 104 · function

```
const TArray<FTransform> & UMorphTargetVertexSculptTool::GetComponentSpaceBoneTransforms()
```

Границы Ctags · строки 104–118

```
106 Если (EditorContext.IsValid())
108   Возвращает EditorContext->GetComponentSpaceBoneTransforms(GetTarget())
111 Если (DefaultComponentSpaceBoneTransforms.IsEmpty())
113   Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(GetTarget());
114   Вызывает SkeletonProvider->GetSkeleton().GetBoneAbsoluteTransforms(DefaultComponentSpaceBoneTransforms)
117 Возвращает DefaultComponentSpaceBoneTransforms
```

<a id="sym-215843"></a>

## UMorphTargetVertexSculptTool::ToggleBoneManipulation

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 120 · function

```
void UMorphTargetVertexSculptTool::ToggleBoneManipulation(bool bEnable)
```

AST · строки 120–126

```
122 Если (EditorContext.IsValid())
124   Вызывает EditorContext->ToggleBoneManipulation(bEnable)
```

<a id="sym-215844"></a>

## UMorphTargetVertexSculptTool::HandlePoseChangeDetectorEvent

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 128 · function

```
void UMorphTargetVertexSculptTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

AST · строки 128–145

```
130 Если (!AllowToolMeshUpdates())
132   Завершает вызов без значения
135 Объявляет — using namespace SkeletalMeshToolsHelper;
136 Если (Payload.CurrentState == FPoseChangeDetector::PoseStoppedChanging)
138   Записывает в bFullRefreshSculptMesh значение true
140 Иначе
140   Если (Payload.CurrentState == FPoseChangeDetector::PoseJustChanged || Payload.CurrentState == FPoseChangeDetector::PoseChanged)
143     Записывает в bFastDeformSculptMesh значение true
```

<a id="sym-215845"></a>

## UMorphTargetVertexSculptTool::InitializeSculptMeshComponent

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 149 · function

```
void UMorphTargetVertexSculptTool::InitializeSculptMeshComponent(UBaseDynamicMeshComponent * Component,AActor * Actor)
```

AST · строки 149–194

```
151 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(Component, nullptr)
152 Вызывает Component->SetShadowsEnabled(false)
153 Вызывает Component->SetupAttachment(Actor->GetRootComponent())
154 Вызывает Component->RegisterComponent()
156 Объявляет — static FGetMeshParameters GetMeshParams;
157 Записывает в GetMeshParams.bWantMeshTangents значение true
158 Объявляет — FDynamicMesh3 FullMesh = UE::ToolTarget::GetDynamicMeshCopy(Target, GetMeshParams);
160 Записывает в ToolDynamicMesh значение NewObject<UDynamicMesh>()
161 Вызывает ToolDynamicMesh->SetMesh(MoveTemp(FullMesh))
164 Вызывает ToolDynamicMesh->ProcessMesh([&](const FDynamicMesh3& Mesh) { const FDynamicMesh3* MeshForPreview = &Mesh; if (EditorContext.IsValid()) { const TArray<int32>& IsolatedTriangles = EditorContext->GetIsolatedTriangles(); if (!IsolatedTriangles.IsEmpty()) { IsolationSubmesh = UE::Geometry::FDynamicSubmesh3(&Mesh, IsolatedTriangles); MeshForPreview = &IsolationSubmesh->GetSubmesh(); } } Component->SetMesh(FDynamicMesh3(*MeshForPreview)); })
193 Вызывает UE::ToolTarget::HideSourceObject(Target)
```

<a id="sym-215846"></a>

## UMorphTargetVertexSculptTool::InitializeSculptMeshComponent::__anona70cd7c70102

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 165 · function

```
UMorphTargetVertexSculptTool::InitializeSculptMeshComponent::__anona70cd7c70102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 165–179

```
164 Захват лямбды — [&]
166 Объявляет — const FDynamicMesh3* MeshForPreview = &Mesh;
168 Если (EditorContext.IsValid())
170   Объявляет — const TArray<int32>& IsolatedTriangles = EditorContext->GetIsolatedTriangles();
171   Если (!IsolatedTriangles.IsEmpty())
173     Записывает в IsolationSubmesh значение UE::Geometry::FDynamicSubmesh3(&Mesh, IsolatedTriangles)
174     Записывает в MeshForPreview значение &IsolationSubmesh->GetSubmesh()
178 Вызывает Component->SetMesh(FDynamicMesh3(*MeshForPreview))
```

<a id="sym-215847"></a>

## UMorphTargetVertexSculptTool::Setup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 196 · function

```
void UMorphTargetVertexSculptTool::Setup()
```

AST · строки 196–230

```
198 Записывает в EditorContext значение GetToolManager()->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>()
200 Вызывает SetupMorphEditingToolCommon()
204 Записывает в MinimumBrushAdaptiveSizeRatio значение 0.001
207 Вызывает Super::Setup()
209 Записывает в ViewProperties->MaterialMode значение EMeshEditingMaterialModes::ExistingMaterial
214 Вызывает GetSculptMesh()->Attributes()->RemoveAllMorphTargetAttributes()
215 Вызывает GetSculptMesh()->Attributes()->RemoveAllSkinWeightsAttributes()
217 Объявляет — constexpr bool bCopyNormals = false, bCopyColors = false, bCopyUVs = false, bCopyAttributes = false;
218 Вызывает PosedMeshWithoutEditingMorph.Copy(*GetSculptMesh(), bCopyNormals, bCopyColors, bCopyUVs, bCopyAttributes)
220 Записывает в ToolMorphTargetName значение GetEditingMorphTarget()
222 Объявляет — const FReferenceSkeleton& RefSkeleton = CastChecked<ISkeletonProvider>(GetTarget())->GetSkeleton();
223 Вызывает RefSkeleton.GetBoneAbsoluteTransforms(ComponentSpaceTransformsRefPose)
225 Вызывает ToggleBoneManipulation(true)
227 Вызывает PoseChangeDetector.GetNotifier().AddUObject(this, &UMorphTargetVertexSculptTool::HandlePoseChangeDetectorEvent)
229 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(GetSculptMeshComponent()))
```

<a id="sym-215848"></a>

## MorphTargetVertexSculptTool::Private::FMorphTargetSmoothBrushOp::SupportsStrokeType

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 241 · function

```
bool MorphTargetVertexSculptTool::Private::FMorphTargetSmoothBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 241–245

```
243 Возвращает StrokeType == EMeshSculptStrokeType::Spacing || FSmoothBrushOp::SupportsStrokeType(StrokeType)
```

<a id="sym-215849"></a>

## MorphTargetVertexSculptTool::Private::FMorphTargetFlattenBrushOp::SupportsStrokeType

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 251 · function

```
bool MorphTargetVertexSculptTool::Private::FMorphTargetFlattenBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 251–255

```
253 Возвращает StrokeType == EMeshSculptStrokeType::Spacing || FFlattenBrushOp::SupportsStrokeType(StrokeType)
```

<a id="sym-215850"></a>

## MorphTargetVertexSculptTool::Private::FMorphTargetInflateBrushOp::SupportsStrokeType

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 261 · function

```
bool MorphTargetVertexSculptTool::Private::FMorphTargetInflateBrushOp::SupportsStrokeType(EMeshSculptStrokeType StrokeType) const
```

AST · строки 261–265

```
263 Возвращает StrokeType == EMeshSculptStrokeType::Spacing || FInflateBrushOp::SupportsStrokeType(StrokeType)
```

<a id="sym-215851"></a>

## UMorphTargetVertexSculptTool::SetupBrushEditBehaviorSetup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 269 · function

```
void UMorphTargetVertexSculptTool::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

AST · строки 269–285

```
271 Вызывает Super::SetupBrushEditBehaviorSetup(OutBehavior)
275 Записывает в OutBehavior.HorizontalProperty.MutateDeltaFunc значение [this](float Delta) -> float { const float CameraDistance = static_cast<float>((CameraState.Position - LastBrushFrameWorld.Origin).Length()); if (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive) { const float RangeSize = BrushProperties->BrushSize.WorldSizeRange.Size(); return RangeSize > KINDA_SMALL_NUMBER ? Delta * CameraDistance / RangeSize : Delta; } return Delta * CameraDistance; }
```

<a id="sym-215852"></a>

## UMorphTargetVertexSculptTool::SetupBrushEditBehaviorSetup::__anona70cd7c70202

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 276 · function

```
float UMorphTargetVertexSculptTool::SetupBrushEditBehaviorSetup::__anona70cd7c70202(float Delta)
```

Лямбда AST · строки 276–284

```
275 Захват лямбды — [this]
277 Объявляет — const float CameraDistance = static_cast<float>((CameraState.Position - LastBrushFrameWorld.Origin).Length());
278 Если (BrushProperties->BrushSize.SizeType == EBrushToolSizeType::Adaptive)
280   Объявляет — const float RangeSize = BrushProperties->BrushSize.WorldSizeRange.Size();
281   Возвращает RangeSize > KINDA_SMALL_NUMBER ? Delta * CameraDistance / RangeSize : Delta
283 Возвращает Delta * CameraDistance
```

<a id="sym-215853"></a>

## UMorphTargetVertexSculptTool::RegisterBrushes

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 287 · function

```
void UMorphTargetVertexSculptTool::RegisterBrushes()
```

AST · строки 287–371

```
294 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Move, LOCTEXT("Move", "Move"), MakeUnique<TBasicMeshSculptBrushOpFactory<FMoveBrushOp>>(), NewObject<UMoveBrushOpProps>(this))
298 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Offset, LOCTEXT("Offset", "SculptN"), MakeUnique<TBasicMeshSculptBrushOpFactory<UE::Geometry::FSingleNormalSculptBrushOp>>(), NewObject<UStandardSculptBrushOpProps>(this))
302 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Inflate, LOCTEXT("Inflate", "Inflate"), MakeUnique<TBasicMeshSculptBrushOpFactory<MorphTargetVertexSculptTool::Private::FMorphTargetInflateBrushOp>>(), NewObject<UInflateBrushOpProps>(this))
306 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Flatten, LOCTEXT("Flatten", "Flatten"), MakeUnique<TBasicMeshSculptBrushOpFactory<MorphTargetVertexSculptTool::Private::FMorphTargetFlattenBrushOp>>(), NewObject<UFlattenBrushOpProps>(this))
312 Вызывает RegisterBrushType( (int32)EMeshVertexSculptBrushType::EraseSculptLayer, LOCTEXT("EraseSculptLayerBrushTypeName", "EraseSculptLayer"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FEraseMorphTargetBrushOp>(GetMeshWithoutCurrentMorphFunc);}), NewObject<UEraseMorphTargetBrushOpProps>(this))
318 Вызывает RegisterBrushType((int32)EMeshVertexSculptBrushType::Smooth, LOCTEXT("SmoothBrush", "Smooth"), MakeUnique<TBasicMeshSculptBrushOpFactory<MorphTargetVertexSculptTool::Private::FMorphTargetSmoothBrushOp>>(), NewObject<USmoothBrushOpProps>(this))
323 Вызывает RegisterSecondaryBrushType(0, LOCTEXT("Smooth", "Smooth"), MakeUnique<TBasicMeshSculptBrushOpFactory<MorphTargetVertexSculptTool::Private::FMorphTargetSmoothBrushOp>>(), NewObject<USecondarySmoothBrushOpProps>(this))
327 Записывает в GetMeshWithoutCurrentMorphFunc значение [this]() { if (bPosedMeshWithoutEditingMorphDirty) { UpdatePosedMeshWithoutEditingMorph(); } return &PosedMeshWithoutEditingMorph; }
345 Если (TObjectPtr<UMeshSculptBrushOpProps>* Props = BrushOpPropSets.Find((int32)EMeshVertexSculptBrushType::Move))
347   Если (UMoveBrushOpProps* MoveProps = Cast<UMoveBrushOpProps>(*Props))
349     Записывает в MoveProps->Falloff значение 1.0f
357 Если (TObjectPtr<UMeshSculptBrushOpProps>* Props = BrushOpPropSets.Find((int32)EMeshVertexSculptBrushType::Smooth))
359   Если (USmoothBrushOpProps* SmoothProps = Cast<USmoothBrushOpProps>(*Props))
361     Записывает в SmoothProps->bFavorPolyGroupEdges значение true
364 Если (TObjectPtr<UMeshSculptBrushOpProps>* Props = SecondaryBrushOpPropSets.Find(0))
366   Если (USecondarySmoothBrushOpProps* SmoothProps = Cast<USecondarySmoothBrushOpProps>(*Props))
368     Записывает в SmoothProps->bFavorPolyGroupEdges значение true
```

<a id="sym-215854"></a>

## UMorphTargetVertexSculptTool::RegisterBrushes::__anona70cd7c70302

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 315 · function

```
UMorphTargetVertexSculptTool::RegisterBrushes::__anona70cd7c70302()
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [this]
315 Возвращает MakeUnique<FEraseMorphTargetBrushOp>(GetMeshWithoutCurrentMorphFunc)
```

<a id="sym-215855"></a>

## UMorphTargetVertexSculptTool::RegisterBrushes::__anona70cd7c70402

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 328 · function

```
UMorphTargetVertexSculptTool::RegisterBrushes::__anona70cd7c70402()
```

Лямбда AST · строки 328–334

```
327 Захват лямбды — [this]
329 Если (bPosedMeshWithoutEditingMorphDirty)
331   Вызывает UpdatePosedMeshWithoutEditingMorph()
333 Возвращает &PosedMeshWithoutEditingMorph
```

<a id="sym-215856"></a>

## UMorphTargetVertexSculptTool::Shutdown

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 373 · function

```
void UMorphTargetVertexSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 373–378

```
375 Вызывает Super::Shutdown(ShutdownType)
377 Вызывает ShutdownMorphEditingToolCommon()
```

<a id="sym-215857"></a>

## UMorphTargetVertexSculptTool::CommitResult

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 380 · function

```
void UMorphTargetVertexSculptTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

AST · строки 380–396

```
382 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MorphTargetSculptMeshToolTransactionName", "Sculpt Morph Target"))
384 Вызывает ToolDynamicMesh->ProcessMesh([&](const FDynamicMesh3& InMesh) { // Commit the tool mesh cache instead of the sculpt mesh UE::ToolTarget::CommitDynamicMeshUpdate(Target, InMesh, bModifiedTopology); })
390 Если (EditorContext.IsValid())
392   Вызывает EditorContext->NotifyMorphTargetEdited()
395 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-215858"></a>

## UMorphTargetVertexSculptTool::CommitResult::__anona70cd7c70502

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 385 · function

```
UMorphTargetVertexSculptTool::CommitResult::__anona70cd7c70502(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 385–388

```
384 Захват лямбды — [&]
387 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, InMesh, bModifiedTopology)
```

<a id="sym-215859"></a>

## UMorphTargetVertexSculptTool::OnTick

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 398 · function

```
void UMorphTargetVertexSculptTool::OnTick(float DeltaTime)
```

AST · строки 398–429

```
400 Вызывает Super::OnTick(DeltaTime)
402 Если (!InStroke())
404   Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
405   Объявляет — const TMap<FName, float>& MorphTargetWeights = GetMorphTargetWeights();
407   Вызывает PoseChangeDetector.CheckPose(ComponentSpaceTransforms, MorphTargetWeights)
409   Если (bFastDeformSculptMesh)
411     Записывает в bFastDeformSculptMesh значение false
413     Вызывает PoseSculptMesh(ComponentSpaceTransforms, MorphTargetWeights)
416   Если (bFullRefreshSculptMesh)
418     Записывает в bFullRefreshSculptMesh значение false
421     Объявляет — TSharedPtr<FDynamicMesh3> DummySculptMesh = MakeShared<FDynamicMesh3>(*GetSculptMesh());
422     Объявляет — FMeshReplacementChange DummyChange(DummySculptMesh, DummySculptMesh);
423     Вызывает OnDynamicMeshComponentChanged(DynamicMeshComponent, &DummyChange, false)
428 Вызывает BrushIndicatorMesh->SetVisible(AlphaProperties->IsPropertySetEnabled() && AlphaProperties->Alpha != nullptr)
```

<a id="sym-215860"></a>

## UMorphTargetVertexSculptTool::OnPropertyModified

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 431 · function

```
void UMorphTargetVertexSculptTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление Super::OnPropertyModified с аргументами PropertySet, Property. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает Super::OnPropertyModified(PropertySet, Property)
```

<a id="sym-215861"></a>

## FMorphTargetVertexSculptNonSymmetricChange::Apply

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 444 · prototype

```
void FMorphTargetVertexSculptNonSymmetricChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0216.md#sym-215863)

<a id="sym-215862"></a>

## FMorphTargetVertexSculptNonSymmetricChange::Revert

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 445 · prototype

```
void FMorphTargetVertexSculptNonSymmetricChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0216.md#sym-215864)

<a id="sym-215863"></a>

## FMorphTargetVertexSculptNonSymmetricChange::Apply

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 449 · function

```
void FMorphTargetVertexSculptNonSymmetricChange::Apply(UObject * Object)
```

AST · строки 449–455

```
451 Если (Cast<UMorphTargetVertexSculptTool>(Object))
453   Вызывает Cast<UMorphTargetVertexSculptTool>(Object)->UndoRedo_RestoreSymmetryPossibleState(false)
```

<a id="sym-215864"></a>

## FMorphTargetVertexSculptNonSymmetricChange::Revert

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 456 · function

```
void FMorphTargetVertexSculptNonSymmetricChange::Revert(UObject * Object)
```

AST · строки 456–462

```
458 Если (Cast<UMorphTargetVertexSculptTool>(Object))
460   Вызывает Cast<UMorphTargetVertexSculptTool>(Object)->UndoRedo_RestoreSymmetryPossibleState(true)
```

<a id="sym-215865"></a>

## UMorphTargetVertexSculptTool::OnBeginStroke

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 464 · function

```
void UMorphTargetVertexSculptTool::OnBeginStroke(const FRay & WorldRay)
```

Передаёт управление Super::OnBeginStroke с аргументами WorldRay. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает Super::OnBeginStroke(WorldRay)
```

<a id="sym-215866"></a>

## UMorphTargetVertexSculptTool::OnEndStroke

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 473 · function

```
void UMorphTargetVertexSculptTool::OnEndStroke()
```

AST · строки 473–590

```
476 Записывает в bTargetDirty значение true
478 Вызывает GetActiveBrushOp()->EndStroke(GetSculptMesh(), LastStamp, VertexROI)
480 Вызывает check(ActiveVertexChange)
482 Объявляет — TMap<FName, float> MorphTargetWeights = MorphTargetWeightsForPosedMesh;
483 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = ComponentSpaceTransformsForPosedMesh;
485 Объявляет — float EditingMorphTargetWeight = MorphTargetWeights[ToolMorphTargetName];
488 Если (FMath::IsNearlyZero(EditingMorphTargetWeight))
490   Записывает в bFastDeformSculptMesh значение true
491   Записывает в bFullRefreshSculptMesh значение true
493 Иначе
496   Если (!ActiveVertexChange->Change->Vertices.IsEmpty())
498     Объявляет — FMeshMorphTargetChange* MorphTargetChange = new FMeshMorphTargetChange();
499     Записывает в MorphTargetChange->MorphTargetName значение ToolMorphTargetName
500     Записывает в MorphTargetChange->Vertices значение MoveTemp(ActiveVertexChange->Change->Vertices)
501     Вызывает MorphTargetChange->OldDeltas.SetNumUninitialized(MorphTargetChange->Vertices.Num())
502     Вызывает MorphTargetChange->NewDeltas.SetNumUninitialized(MorphTargetChange->Vertices.Num())
505     Вызывает MorphTargetWeights.Remove(ToolMorphTargetName)
507     Объявляет — using namespace SkeletalMeshToolsHelper;
508     Объявляет — TArray<FMatrix> BoneMatrices = ComputeBoneMatrices( ComponentSpaceTransformsRefPose, ComponentSpaceTransforms );
513     Вызывает ToolDynamicMesh->EditMesh([&](FDynamicMesh3& Mesh) { FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = Mesh.Attributes()->GetMorphTargetAttribute(ToolMorphTargetName); // MorphTargetChange records base VIDs and the GetUnposedMesh also // iterates base VIDs directly if (IsolationSubmesh) { for (int32& VID : MorphTargetChange->Vertices) { VID = IsolationSubmesh->MapVertexToBaseMesh(VID); } } auto WriteFunction = [&](FVertInfo VertInfo, const FVector& UnposedVertPos) { const int32 FullVID = VertInfo.VertID; if (!Mesh.IsVertex(FullVID)) { return; } FVector NewDelta = UnposedVertPos - Mesh.GetVertexRef(FullVID); NewDelta /= EditingMorphTargetWeight; FVector OldDelta; MorphTargetAttribute->GetValue(FullVID, OldDelta); MorphTargetAttribute->SetValue(FullVID, NewDelta); MorphTargetChange->OldDeltas[VertInfo.VertArrayIndex] = OldDelta; MorphTargetChange->NewDeltas[VertInfo.VertArrayIndex] = NewDelta; }; const FDynamicMesh3& SculptMesh = *GetSculptMesh(); const UE::Geometry::FDynamicSubmesh3* SubmeshPtr = IsolationSubmesh.GetPtrOrNull(); auto GetPosedVertexFunc = [&SculptMesh, SubmeshPtr](int32 BaseVID) -> FVector { const int32 PosedVID = SubmeshPtr ? SubmeshPtr->MapVertexToSubmesh(BaseVID) : BaseVID; return SculptMesh.GetVertex(PosedVID); }; GetUnposedMesh(WriteFunction, GetPosedVertexFunc, Mesh, BoneMatrices, NAME_None, MorphTargetWeights, MorphTargetChange->Vertices); })
559     Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshMorphTargetChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshMorphTargetChange>>();
561     Вызывает NewChange->WrappedChange.Reset(MorphTargetChange)
562     Записывает в NewChange->BeforeModify значение [this](bool bRevert) { WaitForPendingUndoRedoUpdate(); }
568     Записывает в NewChange->AfterModify значение [this](bool bRevert) { bFastDeformSculptMesh = true; bFullRefreshSculptMesh = true; }
574     Вызывает GetToolManager()->EmitObjectChange(ToolDynamicMesh, MoveTemp(NewChange), LOCTEXT("VertexSculptChange", "Brush Stroke"))
575     Если (bMeshSymmetryIsValid && bApplySymmetry == false)
578       Вызывает GetToolManager()->EmitObjectChange(this, MakeUnique<FMorphTargetVertexSculptNonSymmetricChange>(), LOCTEXT("DisableSymmetryChange", "Disable Symmetry"))
580       Записывает в bMeshSymmetryIsValid значение false
581       Записывает в SymmetryProperties->bSymmetryCanBeEnabled значение bMeshSymmetryIsValid
586 Вызывает LongTransactions.Close(GetToolManager())
588 Операция — delete ActiveVertexChange
589 Записывает в ActiveVertexChange значение nullptr
```

<a id="sym-215867"></a>

## UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70602

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 514 · function

```
UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70602(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 514–556

```
513 Захват лямбды — [&]
515 Объявляет — FDynamicMeshMorphTargetAttribute* MorphTargetAttribute = Mesh.Attributes()->GetMorphTargetAttribute(ToolMorphTargetName);
519 Если (IsolationSubmesh)
521   Перебор — for (int32& VID : MorphTargetChange->Vertices)
523     Записывает в VID значение IsolationSubmesh->MapVertexToBaseMesh(VID)
527 Объявляет — auto WriteFunction = [&](FVertInfo VertInfo, const FVector& UnposedVertPos) { const int32 FullVID = VertInfo.VertID; if (!Mesh.IsVertex(FullVID)) { return; } FVector NewDelta = UnposedVertPos - Mesh.GetVertexRef(FullVID); NewDelta /= EditingMorphTargetWeight; FVector OldDelta; MorphTargetAttribute->GetValue(FullVID, OldDelta); MorphTargetAttribute->SetValue(FullVID, NewDelta); MorphTargetChange->OldDeltas[VertInfo.VertArrayIndex] = OldDelta; MorphTargetChange->NewDeltas[VertInfo.VertArrayIndex] = NewDelta; };
546 Объявляет — const FDynamicMesh3& SculptMesh = *GetSculptMesh();
547 Объявляет — const UE::Geometry::FDynamicSubmesh3* SubmeshPtr = IsolationSubmesh.GetPtrOrNull();
549 Объявляет — auto GetPosedVertexFunc = [&SculptMesh, SubmeshPtr](int32 BaseVID) -> FVector { const int32 PosedVID = SubmeshPtr ? SubmeshPtr->MapVertexToSubmesh(BaseVID) : BaseVID; return SculptMesh.GetVertex(PosedVID); };
555 Вызывает GetUnposedMesh(WriteFunction, GetPosedVertexFunc, Mesh, BoneMatrices, NAME_None, MorphTargetWeights, MorphTargetChange->Vertices)
```

<a id="sym-215868"></a>

## UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70602::__anona70cd7c70702

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 528 · function

```
UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70602::__anona70cd7c70702(FVertInfo VertInfo, const FVector& UnposedVertPos)
```

Лямбда AST · строки 528–544

```
527 Захват лямбды — [&]
529 Объявляет — const int32 FullVID = VertInfo.VertID;
530 Если (!Mesh.IsVertex(FullVID))
532   Завершает вызов без значения
535 Объявляет — FVector NewDelta = UnposedVertPos - Mesh.GetVertexRef(FullVID);
536 Обновляет NewDelta операцией /= с EditingMorphTargetWeight
538 Объявляет — FVector OldDelta;
539 Вызывает MorphTargetAttribute->GetValue(FullVID, OldDelta)
540 Вызывает MorphTargetAttribute->SetValue(FullVID, NewDelta)
542 Записывает в MorphTargetChange->OldDeltas[VertInfo.VertArrayIndex] значение OldDelta
543 Записывает в MorphTargetChange->NewDeltas[VertInfo.VertArrayIndex] значение NewDelta
```

<a id="sym-215869"></a>

## UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70602::__anona70cd7c70802

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 550 · function

```
FVector UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70602::__anona70cd7c70802(int32 BaseVID)
```

Лямбда AST · строки 550–553

```
549 Захват лямбды — [&SculptMesh, SubmeshPtr]
551 Объявляет — const int32 PosedVID = SubmeshPtr ? SubmeshPtr->MapVertexToSubmesh(BaseVID) : BaseVID;
552 Возвращает SculptMesh.GetVertex(PosedVID)
```

<a id="sym-215870"></a>

## UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70902

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 563 · function

```
UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70902(bool bRevert)
```

Лямбда AST · строки 563–565

```
562 Захват лямбды — [this]
564 Вызывает WaitForPendingUndoRedoUpdate()
```

<a id="sym-215871"></a>

## UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70a02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 569 · function

```
UMorphTargetVertexSculptTool::OnEndStroke::__anona70cd7c70a02(bool bRevert)
```

Лямбда AST · строки 569–572

```
568 Захват лямбды — [this]
570 Записывает в bFastDeformSculptMesh значение true
571 Записывает в bFullRefreshSculptMesh значение true
```

<a id="sym-215872"></a>

## UMorphTargetVertexSculptTool::CanMirrorEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 592 · function

```
bool UMorphTargetVertexSculptTool::CanMirrorEditingMorphTarget() const
```

AST · строки 592–607

```
594 Если (InStroke())
596   Возвращает false
598 Если (!EditorContext.IsValid())
600   Возвращает false
602 Если (ToolMorphTargetName == NAME_None)
604   Возвращает false
606 Возвращает EditorContext->GetBaseMeshSymmetry() != nullptr
```

<a id="sym-215873"></a>

## UMorphTargetVertexSculptTool::MirrorEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 609 · function

```
void UMorphTargetVertexSculptTool::MirrorEditingMorphTarget()
```

AST · строки 609–661

```
611 Если (!CanMirrorEditingMorphTarget())
613   Завершает вызов без значения
616 Вызывает WaitForPendingStampUpdateConst()
617 Вызывает WaitForPendingUndoRedoUpdate()
620 Объявляет — const UE::Geometry::FMeshPlanarSymmetry* BaseSymmetry = EditorContext->GetBaseMeshSymmetry();
621 Если (!BaseSymmetry)
623   Завершает вызов без значения
626 Объявляет — FMeshMorphTargetChange* MorphChange = new FMeshMorphTargetChange();
627 Вызывает ToolDynamicMesh->EditMesh([&](FDynamicMesh3& Mesh) { SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh(Mesh, ToolMorphTargetName, *BaseSymmetry, MorphChange); })
632 Если (MorphChange->Vertices.IsEmpty())
635   Операция — delete MorphChange
636   Завершает вызов без значения
639 Объявляет — TUniquePtr<TWrappedToolCommandChange<FMeshMorphTargetChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FMeshMorphTargetChange>>();
641 Вызывает NewChange->WrappedChange.Reset(MorphChange)
642 Записывает в NewChange->BeforeModify значение [this](bool /*bRevert*/) { WaitForPendingUndoRedoUpdate(); }
646 Записывает в NewChange->AfterModify значение [this](bool /*bRevert*/) { bFastDeformSculptMesh = true; bFullRefreshSculptMesh = true; }
652 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MirrorMorphTargetTransaction", "Mirror Morph Target"))
653 Вызывает GetToolManager()->EmitObjectChange(ToolDynamicMesh, MoveTemp(NewChange), LOCTEXT("MirrorMorphTargetChange", "Mirror Morph Target"))
655 Вызывает GetToolManager()->EndUndoTransaction()
659 Записывает в bFastDeformSculptMesh значение true
660 Записывает в bFullRefreshSculptMesh значение true
```

<a id="sym-215874"></a>

## UMorphTargetVertexSculptTool::MirrorEditingMorphTarget::__anona70cd7c70b02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 628 · function

```
UMorphTargetVertexSculptTool::MirrorEditingMorphTarget::__anona70cd7c70b02(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 628–630

```
627 Захват лямбды — [&]
629 Вызывает SkeletalMeshToolsHelper::MirrorMorphTargetOnMesh(Mesh, ToolMorphTargetName, *BaseSymmetry, MorphChange)
```

<a id="sym-215875"></a>

## UMorphTargetVertexSculptTool::MirrorEditingMorphTarget::__anona70cd7c70c02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 643 · function

```
UMorphTargetVertexSculptTool::MirrorEditingMorphTarget::__anona70cd7c70c02(bool )
```

Лямбда AST · строки 643–645

```
642 Захват лямбды — [this]
644 Вызывает WaitForPendingUndoRedoUpdate()
```

<a id="sym-215876"></a>

## UMorphTargetVertexSculptTool::MirrorEditingMorphTarget::__anona70cd7c70d02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 647 · function

```
UMorphTargetVertexSculptTool::MirrorEditingMorphTarget::__anona70cd7c70d02(bool )
```

Лямбда AST · строки 647–650

```
646 Захват лямбды — [this]
648 Записывает в bFastDeformSculptMesh значение true
649 Записывает в bFullRefreshSculptMesh значение true
```

<a id="sym-215877"></a>

## UMorphTargetVertexSculptTool::RegisterActions

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 673 · function

```
void UMorphTargetVertexSculptTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 673–686

```
675 Объявляет — using namespace MorphTargetVertexSculptTool::Private;
677 Вызывает Super::RegisterActions(ActionSet)
679 Вызывает ActionSet.RegisterAction(this, static_cast<int32>(EStandardToolActions::BaseClientDefinedActionID) + 600, Commands::MirrorMorphTarget, LOCTEXT("MirrorMorphTargetAction", "Mirror Editing Morph Target"), LOCTEXT("MirrorMorphTargetActionTooltip", "Mirror the morph target currently selected for editing across the base mesh symmetry plane"), EModifierKey::None, EKeys::M, [this]() { MirrorEditingMorphTarget(); })
```

<a id="sym-215878"></a>

## UMorphTargetVertexSculptTool::RegisterActions::__anona70cd7c70e02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 685 · function

```
UMorphTargetVertexSculptTool::RegisterActions::__anona70cd7c70e02()
```

Лямбда AST · строки 685–685

```
685 Захват лямбды — [this]
685 Вызывает MirrorEditingMorphTarget()
```

<a id="sym-215879"></a>

## UMorphTargetVertexSculptTool::SetupCommonProperties

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 688 · function

```
void UMorphTargetVertexSculptTool::SetupCommonProperties(const TFunction<void (UMorphTargetEditingToolProperties *)> & InSetupFunction)
```

AST · строки 688–696

```
690 Записывает в EditorToolProperties значение NewObject<UMorphTargetEditingToolProperties>(this)
691 Вызывает EditorToolProperties->SetFlags(RF_Transactional)
693 Вызывает InSetupFunction(EditorToolProperties)
695 Вызывает AddToolPropertySource(EditorToolProperties)
```

<a id="sym-215880"></a>

## UMorphTargetVertexSculptTool::HandleSkeletalMeshModified

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 698 · function

```
void UMorphTargetVertexSculptTool::HandleSkeletalMeshModified(const TArray<FName> & Payload,const ESkeletalMeshNotifyType InNotifyType)
```

AST · строки 698–700

```
699 Пустое тело функции.
```

<a id="sym-215881"></a>

## UMorphTargetVertexSculptTool::IsInputIsolationValidOnOutput

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 702 · function

```
bool UMorphTargetVertexSculptTool::IsInputIsolationValidOnOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 702–705

```
704 Возвращает true
```

<a id="sym-215882"></a>

## UMorphTargetVertexSculptTool::GetHotkeyHints

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 707 · function

```
void UMorphTargetVertexSculptTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

AST · строки 707–717

```
709 Перебор — for (const TCHAR* CommandName : MorphTargetVertexSculptTool::Private::HotkeyHintCommands)
711   Вызывает IHotkeyHintProvider::TryAppendCommandHint(OutHints, ActionCommandsContextName, CommandName)
715 Вызывает OutHints.Add({ LOCTEXT("HintBrushSize", "Brush Size"), LOCTEXT("HintBrushSizeChord", "B + drag left/right") })
716 Вызывает OutHints.Add({ LOCTEXT("HintBrushStrength", "Brush Strength"), LOCTEXT("HintBrushStrengthChord", "B + drag up/down") })
```

<a id="sym-215883"></a>

## UMorphTargetVertexSculptTool::PoseSculptMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 719 · function

```
void UMorphTargetVertexSculptTool::PoseSculptMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

AST · строки 719–765

```
721 Объявляет — using namespace SkeletalMeshToolsHelper;
724 Вызывает WaitForPendingStampUpdateConst()
725 Вызывает WaitForPendingUndoRedoUpdate()
727 Объявляет — TArray<FMatrix> BoneMatrices = ComputeBoneMatrices(ComponentSpaceTransformsRefPose, ComponentSpaceTransforms);
729 Объявляет — FDynamicMesh3& SculptMesh = *GetSculptMesh();
731 Вызывает ToolDynamicMesh->ProcessMesh([&](const FDynamicMesh3& InMesh) { // When isolated, build full-mesh vertex array and remap in WriteFunc TArray<int32> FullMeshVertArray; if (IsolationSubmesh) { FullMeshVertArray.Reserve(IsolationSubmesh->GetSubmesh().VertexCount()); for (int32 SubVID : IsolationSubmesh->GetSubmesh().VertexIndicesItr()) { FullMeshVertArray.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID)); } } auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { int32 SculptVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (SculptVID != FDynamicMesh3::InvalidID) { SculptMesh.SetVertex(SculptVID, PosedVertPos); } }; GetPosedMesh(WriteFunc, InMesh, BoneMatrices, NAME_None, MorphTargetWeights, IsolationSubmesh ? FullMeshVertArray : TArray<int32>()); FMeshNormals::QuickRecomputeOverlayNormals(SculptMesh); ComponentSpaceTransformsForPosedMesh = ComponentSpaceTransforms; MorphTargetWeightsForPosedMesh = MorphTargetWeights; })
761 Записывает в bPosedMeshWithoutEditingMorphDirty значение true
763 Объявляет — constexpr bool bNormal = true;
764 Вызывает DynamicMeshComponent->FastNotifyPositionsUpdated(bNormal)
```

<a id="sym-215884"></a>

## UMorphTargetVertexSculptTool::PoseSculptMesh::__anona70cd7c70f02

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 732 · function

```
UMorphTargetVertexSculptTool::PoseSculptMesh::__anona70cd7c70f02(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 732–759

```
731 Захват лямбды — [&]
734 Объявляет — TArray<int32> FullMeshVertArray;
735 Если (IsolationSubmesh)
737   Вызывает FullMeshVertArray.Reserve(IsolationSubmesh->GetSubmesh().VertexCount())
738   Перебор — for (int32 SubVID : IsolationSubmesh->GetSubmesh().VertexIndicesItr())
740     Вызывает FullMeshVertArray.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID))
744 Объявляет — auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { int32 SculptVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (SculptVID != FDynamicMesh3::InvalidID) { SculptMesh.SetVertex(SculptVID, PosedVertPos); } };
753 Вызывает GetPosedMesh(WriteFunc, InMesh, BoneMatrices, NAME_None, MorphTargetWeights, IsolationSubmesh ? FullMeshVertArray : TArray<int32>())
755 Вызывает FMeshNormals::QuickRecomputeOverlayNormals(SculptMesh)
757 Записывает в ComponentSpaceTransformsForPosedMesh значение ComponentSpaceTransforms
758 Записывает в MorphTargetWeightsForPosedMesh значение MorphTargetWeights
```

<a id="sym-215885"></a>

## UMorphTargetVertexSculptTool::PoseSculptMesh::__anona70cd7c70f02::__anona70cd7c71002

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 745 · function

```
UMorphTargetVertexSculptTool::PoseSculptMesh::__anona70cd7c70f02::__anona70cd7c71002(FVertInfo VertInfo, const FVector& PosedVertPos)
```

Лямбда AST · строки 745–751

```
744 Захват лямбды — [&]
746 Объявляет — int32 SculptVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID;
747 Если (SculptVID != FDynamicMesh3::InvalidID)
749   Вызывает SculptMesh.SetVertex(SculptVID, PosedVertPos)
```

<a id="sym-215886"></a>

## UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 768 · function

```
void UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph()
```

AST · строки 768–808

```
770 Объявляет — using namespace SkeletalMeshToolsHelper;
772 Вызывает WaitForPendingStampUpdateConst()
773 Вызывает WaitForPendingUndoRedoUpdate()
775 Объявляет — TArray<FMatrix> BoneMatrices = ComputeBoneMatrices(ComponentSpaceTransformsRefPose, ComponentSpaceTransformsForPosedMesh);
778 Объявляет — TMap<FName, float> WeightsWithoutEditingMorph = MorphTargetWeightsForPosedMesh;
779 Вызывает WeightsWithoutEditingMorph.Remove(ToolMorphTargetName)
781 Вызывает ToolDynamicMesh->ProcessMesh([&](const FDynamicMesh3& InMesh) { // When isolated, build full-mesh vertex array and remap in WriteFunc TArray<int32> FullMeshVertArray; if (IsolationSubmesh) { FullMeshVertArray.Reserve(IsolationSubmesh->GetSubmesh().VertexCount()); for (int32 SubVID : IsolationSubmesh->GetSubmesh().VertexIndicesItr()) { FullMeshVertArray.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID)); } } auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { int32 WriteVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (WriteVID != FDynamicMesh3::InvalidID) { PosedMeshWithoutEditingMorph.SetVertex(WriteVID, PosedVertPos); } }; GetPosedMesh(WriteFunc, InMesh, BoneMatrices, NAME_None, WeightsWithoutEditingMorph, IsolationSubmesh ? FullMeshVertArray : TArray<int32>()); })
807 Записывает в bPosedMeshWithoutEditingMorphDirty значение false
```

<a id="sym-215887"></a>

## UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph::__anona70cd7c71102

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 782 · function

```
UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph::__anona70cd7c71102(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 782–805

```
781 Захват лямбды — [&]
784 Объявляет — TArray<int32> FullMeshVertArray;
785 Если (IsolationSubmesh)
787   Вызывает FullMeshVertArray.Reserve(IsolationSubmesh->GetSubmesh().VertexCount())
788   Перебор — for (int32 SubVID : IsolationSubmesh->GetSubmesh().VertexIndicesItr())
790     Вызывает FullMeshVertArray.Add(IsolationSubmesh->MapVertexToBaseMesh(SubVID))
794 Объявляет — auto WriteFunc = [&](FVertInfo VertInfo, const FVector& PosedVertPos) { int32 WriteVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID; if (WriteVID != FDynamicMesh3::InvalidID) { PosedMeshWithoutEditingMorph.SetVertex(WriteVID, PosedVertPos); } };
803 Вызывает GetPosedMesh(WriteFunc, InMesh, BoneMatrices, NAME_None, WeightsWithoutEditingMorph, IsolationSubmesh ? FullMeshVertArray : TArray<int32>())
```

<a id="sym-215888"></a>

## UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph::__anona70cd7c71102::__anona70cd7c71202

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptTool.cpp, строка 795 · function

```
UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph::__anona70cd7c71102::__anona70cd7c71202(FVertInfo VertInfo, const FVector& PosedVertPos)
```

Лямбда AST · строки 795–801

```
794 Захват лямбды — [&]
796 Объявляет — int32 WriteVID = IsolationSubmesh ? IsolationSubmesh->MapVertexToSubmesh(VertInfo.VertID) : VertInfo.VertID;
797 Если (WriteVID != FDynamicMesh3::InvalidID)
799   Вызывает PosedMeshWithoutEditingMorph.SetVertex(WriteVID, PosedVertPos)
```

<a id="sym-215889"></a>

## FMorphTargetVertexSculptToolActionCommands::FMorphTargetVertexSculptToolActionCommands

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptToolCommands.cpp, строка 9 · function

```
FMorphTargetVertexSculptToolActionCommands::FMorphTargetVertexSculptToolActionCommands()
```

AST · строки 9–16

```
10 Инициализирует — : TInteractiveToolCommands<FMorphTargetVertexSculptToolActionCommands>( UMorphTargetVertexSculptTool::ActionCommandsContextName, LOCTEXT("ContextDescription", "Skeletal Mesh Morph Target Vertex Sculpt Tool"), NAME_None, FAppStyle::GetAppStyleSetName())
15 Пустое тело функции.
```

<a id="sym-215890"></a>

## FMorphTargetVertexSculptToolActionCommands::GetToolDefaultObjectList

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptToolCommands.cpp, строка 18 · function

```
void FMorphTargetVertexSculptToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 18–21

```
20 Вызывает ToolCDOs.Add(GetMutableDefault<UMorphTargetVertexSculptTool>())
```

<a id="sym-215891"></a>

## FMorphTargetVertexSculptToolActionCommands::FMorphTargetVertexSculptToolActionCommands

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptToolCommands.h, строка 22 · prototype

```
FMorphTargetVertexSculptToolActionCommands::FMorphTargetVertexSculptToolActionCommands()
```

[Разбор связанной реализации](symbols-0216.md#sym-215889)

<a id="sym-215892"></a>

## FMorphTargetVertexSculptToolActionCommands::GetToolDefaultObjectList

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/MorphTargetVertexSculptToolCommands.h, строка 25 · prototype

```
void FMorphTargetVertexSculptToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

[Разбор связанной реализации](symbols-0216.md#sym-215890)

Комментарий исходника

```
TInteractiveToolCommands
```

<a id="sym-215893"></a>

## FSkeletalMeshMorphTargetEditingToolsCommands::FSkeletalMeshMorphTargetEditingToolsCommands

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsCommands.cpp, строка 10 · function

```
FSkeletalMeshMorphTargetEditingToolsCommands::FSkeletalMeshMorphTargetEditingToolsCommands()
```

AST · строки 10–18

```
11 Инициализирует — : TCommands<FSkeletalMeshMorphTargetEditingToolsCommands>( "SkeletalMeshMorphTargetEditingToolsCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "SkeletalMeshMorphTargetEditingToolsCommands", "Skeletal Mesh Morph Target Editing Tools"), // Localized context name for displaying NAME_None, // Parent FSkeletalMeshMorphTargetEditingToolsStyle::Get().GetStyleSetName() // Icon Style Set )
17 Пустое тело функции.
```

<a id="sym-215894"></a>

## FSkeletalMeshMorphTargetEditingToolsCommands::RegisterCommands

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsCommands.cpp, строка 20 · function

```
void FSkeletalMeshMorphTargetEditingToolsCommands::RegisterCommands()
```

AST · строки 20–26

```
22 Вызывает UI_COMMAND(BeginMorphTargetTool, "Morph", "Edit Morph Targets", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(BeginMorphTargetSculptTool, "Sculpt Morph Target", "To use this tool, select a Morph Target for editing from the morph target tab using the radio button", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(BeginMorphTargetMaskTool, "Mask Morph Target", "To use this tool, select a Morph Target for editing from the morph target tab using the radio button", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-215895"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::StartupModule

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsModule.cpp, строка 16 · function

```
void FSkeletalMeshMorphTargetEditingToolsModule::StartupModule()
```

AST · строки 16–23

```
18 Вызывает FSkeletalMeshMorphTargetEditingToolsStyle::Register()
19 Вызывает FSkeletalMeshMorphTargetEditingToolsCommands::Register()
20 Вызывает FMorphTargetVertexSculptToolActionCommands::Register()
21 Вызывает IModularFeatures::Get().RegisterModularFeature(ISkeletalMeshModelingModeToolExtension::GetModularFeatureName(), this)
```

<a id="sym-215896"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::ShutdownModule

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsModule.cpp, строка 25 · function

```
void FSkeletalMeshMorphTargetEditingToolsModule::ShutdownModule()
```

AST · строки 25–31

```
27 Вызывает IModularFeatures::Get().UnregisterModularFeature(ISkeletalMeshModelingModeToolExtension::GetModularFeatureName(), this)
28 Вызывает FMorphTargetVertexSculptToolActionCommands::Unregister()
29 Вызывает FSkeletalMeshMorphTargetEditingToolsCommands::Unregister()
30 Вызывает FSkeletalMeshMorphTargetEditingToolsStyle::Unregister()
```

<a id="sym-215897"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionTools

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsModule.cpp, строка 35 · function

```
void FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionTools(const FExtensionToolQueryInfo & QueryInfo,TArray<FExtensionToolDescription> & OutTools)
```

AST · строки 35–60

```
38 Объявляет — const FSkeletalMeshMorphTargetEditingToolsCommands& Commands = FSkeletalMeshMorphTargetEditingToolsCommands::Get();
40 Объявляет — FExtensionToolDescription ToolDesc;
41 Записывает в ToolDesc.ToolName значение LOCTEXT("SkeletalMeshMorphTargetSculptTool", "Sculpt Morph Target")
42 Записывает в ToolDesc.ToolCommand значение Commands.BeginMorphTargetSculptTool
43 Записывает в ToolDesc.ToolBuilder значение NewObject<UMorphTargetVertexSculptToolBuilder>()
46 Записывает в ToolDesc.ToolCommandsGetter значение []() -> const UE::IInteractiveToolCommandsInterface& { return FMorphTargetVertexSculptToolActionCommands::Get(); }
50 Вызывает OutTools.Add(ToolDesc)
54 Объявляет — FExtensionToolDescription ToolDesc;
55 Записывает в ToolDesc.ToolName значение LOCTEXT("SkeletalMeshMorphTargetMaskTool", "Mask Morph Target")
56 Записывает в ToolDesc.ToolCommand значение Commands.BeginMorphTargetMaskTool
57 Записывает в ToolDesc.ToolBuilder значение NewObject<UMorphTargetMaskToolBuilder>()
58 Вызывает OutTools.Add(ToolDesc)
```

<a id="sym-215898"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionTools::__anon5bab43960102

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsModule.cpp, строка 47 · function

```
const UE::IInteractiveToolCommandsInterface & FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionTools::__anon5bab43960102()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает FMorphTargetVertexSculptToolActionCommands::Get()
```

<a id="sym-215899"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionExtendedInfo

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsModule.cpp, строка 62 · function

```
bool FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & InfoOut)
```

AST · строки 62–67

```
64 Записывает в InfoOut.ExtensionCommand значение FSkeletalMeshMorphTargetEditingToolsCommands::Get().BeginMorphTargetTool
66 Возвращает true
```

<a id="sym-215900"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionToolTargets

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsModule.cpp, строка 69 · function

```
bool FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionToolTargets(TArray<TSubclassOf<UToolTargetFactory>> & ToolTargetFactoriesOut)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-215901"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::Get

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsStyle.cpp, строка 9 · function

```
FSkeletalMeshMorphTargetEditingToolsStyle & FSkeletalMeshMorphTargetEditingToolsStyle::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FSkeletalMeshMorphTargetEditingToolsStyle Instance;
12 Возвращает Instance
```

<a id="sym-215902"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::Register

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsStyle.cpp, строка 15 · function

```
void FSkeletalMeshMorphTargetEditingToolsStyle::Register()
```

AST · строки 15–18

```
17 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-215903"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::Unregister

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsStyle.cpp, строка 20 · function

```
void FSkeletalMeshMorphTargetEditingToolsStyle::Unregister()
```

AST · строки 20–23

```
22 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-215904"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::FSkeletalMeshMorphTargetEditingToolsStyle

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Private/SKMMorphTargetEditingToolsStyle.cpp, строка 25 · function

```
FSkeletalMeshMorphTargetEditingToolsStyle::FSkeletalMeshMorphTargetEditingToolsStyle()
```

AST · строки 25–45

```
26 Инициализирует — : FSlateStyleSet("SkeletalMeshMorphTargetEditingToolsStyle")
28 Объявляет — static const FVector2D IconSize10x10(10.0f, 10.0f);
29 Объявляет — static const FVector2D IconSize16x12(16.0f, 12.0f);
30 Объявляет — static const FVector2D IconSize16x16(16.0f, 16.0f);
31 Объявляет — static const FVector2D IconSize20x20(20.0f, 20.0f);
32 Объявляет — static const FVector2D IconSize64x64(64.0f, 64.0f);
34 Объявляет — static const FSlateColor DefaultForeground(FLinearColor(0.72f, 0.72f, 0.72f, 1.f));
37 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Resources"))
38 Вызывает Set("SkeletalMeshMorphTargetEditingToolsCommands.BeginMorphTargetTool", new IMAGE_BRUSH_SVG("MorphTarget_20", IconSize20x20))
42 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/ModelingToolsEditorMode/Content"))
43 Вызывает Set("SkeletalMeshMorphTargetEditingToolsCommands.BeginMorphTargetSculptTool", new IMAGE_BRUSH("Icons/Sculpt_40x", IconSize20x20))
```

<a id="sym-215905"></a>

## IMorphTargetEditingToolInterface::SetupMorphEditingToolCommon

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/IMorphTargetEditingToolInterface.h, строка 23 · prototype

```
void IMorphTargetEditingToolInterface::SetupMorphEditingToolCommon()
```

[Разбор связанной реализации](symbols-0216.md#sym-215788)

<a id="sym-215906"></a>

## IMorphTargetEditingToolInterface::ShutdownMorphEditingToolCommon

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/IMorphTargetEditingToolInterface.h, строка 24 · prototype

```
void IMorphTargetEditingToolInterface::ShutdownMorphEditingToolCommon()
```

[Разбор связанной реализации](symbols-0216.md#sym-215790)

<a id="sym-215907"></a>

## IMorphTargetEditingToolInterface::SetupCommonProperties

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/IMorphTargetEditingToolInterface.h, строка 25 · prototype

```
void IMorphTargetEditingToolInterface::SetupCommonProperties(const TFunction<void (UMorphTargetEditingToolProperties *)> & InSetupFunction)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-215908"></a>

## UMorphTargetMaskToolBuilder::CanBuildTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 25 · prototype

```
bool UMorphTargetMaskToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215791)

<a id="sym-215909"></a>

## UMorphTargetMaskToolBuilder::CreateNewTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 26 · prototype

```
UMeshSurfacePointTool * UMorphTargetMaskToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215792)

<a id="sym-215910"></a>

## UMorphTargetMaskToolBuilder::GetTargetRequirements

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 27 · prototype

```
const FToolTargetTypeRequirements & UMorphTargetMaskToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215793)

<a id="sym-215911"></a>

## UMorphTargetMaskToolProperties::Setup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 37 · prototype

```
void UMorphTargetMaskToolProperties::Setup(UMorphTargetMaskTool * InTool,TArray<FName> InVertexAttributes)
```

[Разбор связанной реализации](symbols-0216.md#sym-215794)

<a id="sym-215912"></a>

## UMorphTargetMaskToolProperties::Shutdown

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 38 · prototype

```
void UMorphTargetMaskToolProperties::Shutdown(UMorphTargetMaskTool * InTool,EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0216.md#sym-215795)

<a id="sym-215913"></a>

## UMorphTargetMaskToolProperties::ShouldSaveMask

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 39 · prototype

```
bool UMorphTargetMaskToolProperties::ShouldSaveMask() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215796)

<a id="sym-215914"></a>

## UMorphTargetMaskToolProperties::ShouldSaveNewMask

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 40 · prototype

```
bool UMorphTargetMaskToolProperties::ShouldSaveNewMask() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215797)

<a id="sym-215915"></a>

## UMorphTargetMaskToolProperties::GetMorphTargets

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 46 · prototype

```
const TArray<FName> & UMorphTargetMaskToolProperties::GetMorphTargets()
```

[Разбор связанной реализации](symbols-0216.md#sym-215798)

<a id="sym-215916"></a>

## UMorphTargetMaskToolProperties::GetVertexAttributeOptions

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 54 · prototype

```
const TArray<FName> & UMorphTargetMaskToolProperties::GetVertexAttributeOptions()
```

[Разбор связанной реализации](symbols-0216.md#sym-215799)

<a id="sym-215917"></a>

## UMorphTargetMaskToolProperties::GetVertexAttributeIndex

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 64 · prototype

```
TOptional<int32> UMorphTargetMaskToolProperties::GetVertexAttributeIndex()
```

[Разбор связанной реализации](symbols-0216.md#sym-215800)

<a id="sym-215918"></a>

## UMorphTargetMaskTool::SetupToolMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 79 · prototype

```
bool UMorphTargetMaskTool::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

[Разбор связанной реализации](symbols-0216.md#sym-215801)

<a id="sym-215919"></a>

## UMorphTargetMaskTool::CommitToolMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 80 · prototype

```
void UMorphTargetMaskTool::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

[Разбор связанной реализации](symbols-0216.md#sym-215814)

<a id="sym-215920"></a>

## UMorphTargetMaskTool::UpdatePreview

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 81 · prototype

```
void UMorphTargetMaskTool::UpdatePreview(const TSet<int32> * TrianglesToUpdate=nullptr,const TArray<int32> * VerticesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0216.md#sym-215817)

<a id="sym-215921"></a>

## UMorphTargetMaskTool::GetEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 83 · prototype

```
FName UMorphTargetMaskTool::GetEditingMorphTarget()
```

[Разбор связанной реализации](symbols-0216.md#sym-215819)

<a id="sym-215922"></a>

## UMorphTargetMaskTool::GetBaseMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 84 · prototype

```
FName UMorphTargetMaskTool::GetBaseMorphTarget()
```

[Разбор связанной реализации](symbols-0216.md#sym-215820)

<a id="sym-215923"></a>

## UMorphTargetMaskTool::GetMorphTargetWeights

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 85 · prototype

```
TMap<FName,float> UMorphTargetMaskTool::GetMorphTargetWeights()
```

[Разбор связанной реализации](symbols-0216.md#sym-215821)

<a id="sym-215924"></a>

## UMorphTargetMaskTool::GetComponentSpaceBoneTransforms

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 86 · prototype

```
const TArray<FTransform> & UMorphTargetMaskTool::GetComponentSpaceBoneTransforms()
```

[Разбор связанной реализации](symbols-0216.md#sym-215822)

<a id="sym-215925"></a>

## UMorphTargetMaskTool::ToggleBoneManipulation

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 87 · prototype

```
void UMorphTargetMaskTool::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0216.md#sym-215823)

<a id="sym-215926"></a>

## UMorphTargetMaskTool::Setup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 91 · prototype

```
void UMorphTargetMaskTool::Setup()
```

[Разбор связанной реализации](symbols-0216.md#sym-215825)

Комментарий исходника

```
UMeshVertexSculptTool overrides
```

<a id="sym-215927"></a>

## UMorphTargetMaskTool::Shutdown

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 92 · prototype

```
void UMorphTargetMaskTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0216.md#sym-215830)

<a id="sym-215928"></a>

## UMorphTargetMaskTool::OnTick

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 93 · prototype

```
void UMorphTargetMaskTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0216.md#sym-215831)

<a id="sym-215929"></a>

## UMorphTargetMaskTool::IsInputIsolationValidOnOutput

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 96 · prototype

```
bool UMorphTargetMaskTool::IsInputIsolationValidOnOutput() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215832)

Комментарий исходника

```
ISkeletalMeshGeometryIsolationAwareTool
```

<a id="sym-215930"></a>

## UMorphTargetMaskTool::GetHotkeyHints

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 99 · prototype

```
void UMorphTargetMaskTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215833)

Комментарий исходника

```
IHotkeyHintProvider
```

<a id="sym-215931"></a>

## UMorphTargetMaskTool::HandlePoseChangeDetectorEvent

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 104 · prototype

```
void UMorphTargetMaskTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

[Разбор связанной реализации](symbols-0216.md#sym-215824)

<a id="sym-215932"></a>

## UMorphTargetMaskTool::SetupCommonProperties

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 107 · prototype

```
void UMorphTargetMaskTool::SetupCommonProperties(const TFunction<void (UMorphTargetEditingToolProperties *)> & InSetupFunction)
```

[Разбор связанной реализации](symbols-0216.md#sym-215834)

Комментарий исходника

```
IMorphTargetEditingTool overrides
```

<a id="sym-215933"></a>

## UMorphTargetMaskTool::PosePreviewMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetMaskTool.h, строка 109 · prototype

```
void UMorphTargetMaskTool::PosePreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights,const TSet<int32> * TrianglesToUpdate=nullptr,const TArray<int32> * VerticesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0216.md#sym-215835)

<a id="sym-215934"></a>

## UMorphTargetVertexSculptToolBuilder::CanBuildTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 27 · prototype

```
bool UMorphTargetVertexSculptToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215837)

<a id="sym-215935"></a>

## UMorphTargetVertexSculptToolBuilder::CreateNewTool

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 28 · prototype

```
UMeshSurfacePointTool * UMorphTargetVertexSculptToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215838)

<a id="sym-215936"></a>

## UMorphTargetVertexSculptToolBuilder::GetTargetRequirements

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 29 · prototype

```
const FToolTargetTypeRequirements & UMorphTargetVertexSculptToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215839)

<a id="sym-215937"></a>

## UMorphTargetVertexSculptTool::GetEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 49 · prototype

```
FName UMorphTargetVertexSculptTool::GetEditingMorphTarget()
```

[Разбор связанной реализации](symbols-0216.md#sym-215840)

<a id="sym-215938"></a>

## UMorphTargetVertexSculptTool::GetMorphTargetWeights

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 50 · prototype

```
TMap<FName,float> UMorphTargetVertexSculptTool::GetMorphTargetWeights()
```

[Разбор связанной реализации](symbols-0216.md#sym-215841)

<a id="sym-215939"></a>

## UMorphTargetVertexSculptTool::GetComponentSpaceBoneTransforms

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 51 · prototype

```
const TArray<FTransform> & UMorphTargetVertexSculptTool::GetComponentSpaceBoneTransforms()
```

[Разбор связанной реализации](symbols-0216.md#sym-215842)

<a id="sym-215940"></a>

## UMorphTargetVertexSculptTool::ToggleBoneManipulation

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 52 · prototype

```
void UMorphTargetVertexSculptTool::ToggleBoneManipulation(bool bEnable)
```

[Разбор связанной реализации](symbols-0216.md#sym-215843)

<a id="sym-215941"></a>

## UMorphTargetVertexSculptTool::MirrorEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 57 · prototype

```
void UMorphTargetVertexSculptTool::MirrorEditingMorphTarget()
```

[Разбор связанной реализации](symbols-0216.md#sym-215873)

Комментарий исходника

```
Mirrors the editing morph target's deltas across the base-mesh symmetry plane in place,
emits a single undoable change, and queues a sculpt-mesh refresh on the next tick.
No-op while a stroke is in progress, no editing morph is selected, or no base-mesh symmetry is available.
```

<a id="sym-215942"></a>

## UMorphTargetVertexSculptTool::CanMirrorEditingMorphTarget

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 60 · prototype

```
bool UMorphTargetVertexSculptTool::CanMirrorEditingMorphTarget() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215872)

Комментарий исходника

```
True when MirrorEditingMorphTarget would actually do something.
```

<a id="sym-215943"></a>

## UMorphTargetVertexSculptTool::InitializeSculptMeshComponent

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 64 · prototype

```
void UMorphTargetVertexSculptTool::InitializeSculptMeshComponent(UBaseDynamicMeshComponent * Component,AActor * Actor)
```

[Разбор связанной реализации](symbols-0216.md#sym-215845)

Комментарий исходника

```
UMeshSculptToolBase overrides
```

<a id="sym-215944"></a>

## UMorphTargetVertexSculptTool::SetupBrushEditBehaviorSetup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 65 · prototype

```
void UMorphTargetVertexSculptTool::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

[Разбор связанной реализации](symbols-0216.md#sym-215851)

<a id="sym-215945"></a>

## UMorphTargetVertexSculptTool::Setup

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 68 · prototype

```
void UMorphTargetVertexSculptTool::Setup()
```

[Разбор связанной реализации](symbols-0216.md#sym-215847)

Комментарий исходника

```
UMeshVertexSculptTool overrides
```

<a id="sym-215946"></a>

## UMorphTargetVertexSculptTool::Shutdown

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 69 · prototype

```
void UMorphTargetVertexSculptTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0216.md#sym-215856)

<a id="sym-215947"></a>

## UMorphTargetVertexSculptTool::CommitResult

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 70 · prototype

```
void UMorphTargetVertexSculptTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

[Разбор связанной реализации](symbols-0216.md#sym-215857)

<a id="sym-215948"></a>

## UMorphTargetVertexSculptTool::OnTick

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 71 · prototype

```
void UMorphTargetVertexSculptTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0216.md#sym-215859)

<a id="sym-215949"></a>

## UMorphTargetVertexSculptTool::OnPropertyModified

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 72 · prototype

```
void UMorphTargetVertexSculptTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0216.md#sym-215860)

<a id="sym-215950"></a>

## UMorphTargetVertexSculptTool::OnBeginStroke

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 73 · prototype

```
void UMorphTargetVertexSculptTool::OnBeginStroke(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0216.md#sym-215865)

<a id="sym-215951"></a>

## UMorphTargetVertexSculptTool::OnEndStroke

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 74 · prototype

```
void UMorphTargetVertexSculptTool::OnEndStroke()
```

[Разбор связанной реализации](symbols-0216.md#sym-215866)

<a id="sym-215952"></a>

## UMorphTargetVertexSculptTool::RegisterActions

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 77 · prototype

```
void UMorphTargetVertexSculptTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0216.md#sym-215877)

Комментарий исходника

```
UInteractiveTool overrides
```

<a id="sym-215953"></a>

## UMorphTargetVertexSculptTool::IsInputIsolationValidOnOutput

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 80 · prototype

```
bool UMorphTargetVertexSculptTool::IsInputIsolationValidOnOutput() const
```

[Разбор связанной реализации](symbols-0216.md#sym-215881)

Комментарий исходника

```
ISkeletalMeshGeometryIsolationAwareTool
```

<a id="sym-215954"></a>

## UMorphTargetVertexSculptTool::GetHotkeyHints

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 83 · prototype

```
void UMorphTargetVertexSculptTool::GetHotkeyHints(TArray<FHotkeyHint> & OutHints) const
```

[Разбор связанной реализации](symbols-0216.md#sym-215882)

Комментарий исходника

```
IHotkeyHintProvider
```

<a id="sym-215955"></a>

## UMorphTargetVertexSculptTool::RegisterBrushes

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 87 · prototype

```
void UMorphTargetVertexSculptTool::RegisterBrushes()
```

[Разбор связанной реализации](symbols-0216.md#sym-215853)

<a id="sym-215956"></a>

## UMorphTargetVertexSculptTool::HandlePoseChangeDetectorEvent

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 89 · prototype

```
void UMorphTargetVertexSculptTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

[Разбор связанной реализации](symbols-0216.md#sym-215844)

<a id="sym-215957"></a>

## UMorphTargetVertexSculptTool::SetupCommonProperties

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 92 · prototype

```
void UMorphTargetVertexSculptTool::SetupCommonProperties(const TFunction<void (UMorphTargetEditingToolProperties *)> & InSetupFunction)
```

[Разбор связанной реализации](symbols-0216.md#sym-215879)

Комментарий исходника

```
IMorphTargetEditingTool overrides
```

<a id="sym-215958"></a>

## UMorphTargetVertexSculptTool::HandleSkeletalMeshModified

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 95 · prototype

```
void UMorphTargetVertexSculptTool::HandleSkeletalMeshModified(const TArray<FName> & Payload,const ESkeletalMeshNotifyType InNotifyType)
```

[Разбор связанной реализации](symbols-0216.md#sym-215880)

Комментарий исходника

```
ISkeletalMeshEditingInterface
```

<a id="sym-215959"></a>

## UMorphTargetVertexSculptTool::PoseSculptMesh

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 99 · prototype

```
void UMorphTargetVertexSculptTool::PoseSculptMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

[Разбор связанной реализации](symbols-0216.md#sym-215883)

<a id="sym-215960"></a>

## UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/MorphTargetVertexSculptTool.h, строка 110 · prototype

```
void UMorphTargetVertexSculptTool::UpdatePosedMeshWithoutEditingMorph()
```

[Разбор связанной реализации](symbols-0216.md#sym-215886)

<a id="sym-215961"></a>

## FSkeletalMeshMorphTargetEditingToolsCommands::FSkeletalMeshMorphTargetEditingToolsCommands

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsCommands.h, строка 11 · prototype

```
FSkeletalMeshMorphTargetEditingToolsCommands::FSkeletalMeshMorphTargetEditingToolsCommands()
```

[Разбор связанной реализации](symbols-0216.md#sym-215893)

<a id="sym-215962"></a>

## FSkeletalMeshMorphTargetEditingToolsCommands::RegisterCommands

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsCommands.h, строка 18 · prototype

```
void FSkeletalMeshMorphTargetEditingToolsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0216.md#sym-215894)

<a id="sym-215963"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::StartupModule

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsModule.h, строка 14 · prototype

```
void FSkeletalMeshMorphTargetEditingToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0216.md#sym-215895)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-215964"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::ShutdownModule

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsModule.h, строка 15 · prototype

```
void FSkeletalMeshMorphTargetEditingToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0216.md#sym-215896)

<a id="sym-215965"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionName

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsModule.h, строка 18 · function

```
FText FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionName()
```

AST · строки 18–18

```
18 Возвращает FText::FromString(TEXT("SkeletalMeshMorphTargetEditingTools"))
```

<a id="sym-215966"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetToolSectionName

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsModule.h, строка 20 · function

```
FText FSkeletalMeshMorphTargetEditingToolsModule::GetToolSectionName()
```

AST · строки 20–20

```
20 Возвращает FText::FromString(TEXT("Morph"))
```

<a id="sym-215967"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionTools

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsModule.h, строка 22 · prototype

```
void FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionTools(const FExtensionToolQueryInfo & QueryInfo,TArray<FExtensionToolDescription> & OutTools)
```

[Разбор связанной реализации](symbols-0216.md#sym-215897)

<a id="sym-215968"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionExtendedInfo

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsModule.h, строка 24 · prototype

```
bool FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & InfoOut)
```

[Разбор связанной реализации](symbols-0216.md#sym-215899)

<a id="sym-215969"></a>

## FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionToolTargets

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsModule.h, строка 26 · prototype

```
bool FSkeletalMeshMorphTargetEditingToolsModule::GetExtensionToolTargets(TArray<TSubclassOf<UToolTargetFactory>> & ToolTargetFactoriesOut)
```

[Разбор связанной реализации](symbols-0216.md#sym-215900)

<a id="sym-215970"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::Get

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsStyle.h, строка 12 · prototype

```
FSkeletalMeshMorphTargetEditingToolsStyle & FSkeletalMeshMorphTargetEditingToolsStyle::Get()
```

[Разбор связанной реализации](symbols-0216.md#sym-215901)

<a id="sym-215971"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::Register

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsStyle.h, строка 17 · prototype

```
void FSkeletalMeshMorphTargetEditingToolsStyle::Register()
```

[Разбор связанной реализации](symbols-0216.md#sym-215902)

<a id="sym-215972"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::Unregister

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsStyle.h, строка 18 · prototype

```
void FSkeletalMeshMorphTargetEditingToolsStyle::Unregister()
```

[Разбор связанной реализации](symbols-0216.md#sym-215903)

<a id="sym-215973"></a>

## FSkeletalMeshMorphTargetEditingToolsStyle::FSkeletalMeshMorphTargetEditingToolsStyle

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/Public/SKMMorphTargetEditingToolsStyle.h, строка 21 · prototype

```
FSkeletalMeshMorphTargetEditingToolsStyle::FSkeletalMeshMorphTargetEditingToolsStyle()
```

[Разбор связанной реализации](symbols-0216.md#sym-215904)

<a id="sym-215974"></a>

## GetSampleIndexFromTime

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 40 · function

```
int32 GetSampleIndexFromTime(const FFrameRate & InFrameRate,double InTime,int32 InSampleNum)
```

AST · строки 40–43

```
42 Возвращает FMath::Clamp(InFrameRate.AsFrameTime(InTime).FloorToFrame().Value, 0, InSampleNum - 1)
```

<a id="sym-215975"></a>

## PreviewViewportFocusOnTrajectory

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 45 · function

```
void PreviewViewportFocusOnTrajectory(const TSharedPtr<FPreviewData> & InPreviewData,const TSharedPtr<FEditorViewportClient> & InViewportClient)
```

AST · строки 45–64

```
47 Если (!InPreviewData || !InViewportClient)
49   Завершает вызов без значения
53 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
54 Перебор — for (const FGameplayTrajectory::FSample& OutputSample : InPreviewData->OutputTrajectory.Samples)
56   Обновляет BoundsBuilder операцией += с OutputSample.Position
59 Объявляет — const FBoxSphereBounds Bound = BoundsBuilder.IsValid() ? BoundsBuilder : FBoxSphereBounds(FSphere(FVector::ZeroVector, 250.0f));
62 Вызывает InViewportClient->SetViewLocation(Bound.Origin)
63 Вызывает InViewportClient->SetViewLocationForOrbiting(Bound.Origin, Bound.SphereRadius * 1.5f)
```

<a id="sym-215976"></a>

## SPreviewTrajectoryViewport::Construct

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 66 · function

```
void SPreviewTrajectoryViewport::Construct(const FArguments & InArgs)
```

AST · строки 66–89

```
68 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments() .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .AddMetaData<FTagMetaData>(TEXT("TrajectoryExport.Viewport")))
72 Записывает в PreviewData значение InArgs._PreviewData
74 Записывает в PreviewComponent значение NewObject<UDebugSkelMeshComponent>()
77 Записывает в PreviewComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
78 Вызывает PreviewComponent->SetProcessRootMotionMode(EProcessRootMotionMode::Ignore)
81 Записывает в PreviewComponent->PrimaryComponentTick.bStartWithTickEnabled значение false
82 Записывает в PreviewComponent->PrimaryComponentTick.bCanEverTick значение false
85 Вызывает PreviewComponent->SetAnimationMode(EAnimationMode::AnimationCustomMode)
88 Вызывает PreviewScene.AddComponent(PreviewComponent, FTransform::Identity)
```

<a id="sym-215977"></a>

## SPreviewTrajectoryViewport::OnKeyDown

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 91 · function

```
FReply SPreviewTrajectoryViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 91–100

```
93 Если (InKeyEvent.GetKey() == EKeys::F)
95   Вызывает PreviewViewportFocusOnTrajectory(PreviewData, GetViewportClient())
96   Возвращает FReply::Handled()
99 Возвращает FReply::Unhandled()
```

<a id="sym-215978"></a>

## SPreviewTrajectoryViewport::ResetPreviewSkeletalMesh

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 102 · function

```
void SPreviewTrajectoryViewport::ResetPreviewSkeletalMesh() const
```

AST · строки 102–172

```
105 Объявляет — const bool bHasNoSelectedTrajectory = PreviewData->SourceIndex == INDEX_NONE;
106 Если (bHasNoSelectedTrajectory || !IRewindDebugger::Instance() || !IRewindDebugger::Instance()->GetAnalysisSession())
108   Завершает вызов без значения
112 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
113 Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession();
114 Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
115 Объявляет — const IAnimationProvider* AnimationProvider = Session->ReadProvider<IAnimationProvider>("AnimationProvider");
118 Если (GameplayProvider && AnimationProvider)
120   Объявляет — FSkeletalMeshInfo SkeletalMeshInfoToPreview {};
122   Объявляет — const int32 ScrubSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Timeline.ScrubTime, PreviewData->OutputTrajectory.Samples.Num());
124   Цикл — for (int i = 0; i < PreviewData->OutputTrajectory.TraceInfo.Num(); ++i)
126     Если (PreviewData->OutputTrajectory.TraceInfo.Ranges[i].Contains(ScrubSampleIndex))
128       Записывает в SkeletalMeshInfoToPreview значение PreviewData->OutputTrajectory.TraceInfo.SkeletalMeshInfos[i]
129       Выходит из ближайшего цикла или switch — break;
133   Вызывает ensureMsgf(SkeletalMeshInfoToPreview.Id != 0, TEXT("Invalid skeletal mesh to preview. If this gets hit something went wrong."))
136   Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
137   Если (const FSkeletalMeshInfo* SkeletalMeshInfo = AnimationProvider->FindSkeletalMeshInfo(SkeletalMeshInfoToPreview.Id /*PreviewData->Viewport.SourceSkeletalMeshInfo.Id*/))
139     Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
140     Если (const FObjectInfo* SkeletalMeshObjectInfo = GameplayProvider->FindObjectInfo(SkeletalMeshInfoToPreview.Id /*PreviewData->Viewport.SourceSkeletalMeshInfo.Id)*/))
142       Объявляет — USkeletalMesh* SkeletalMesh = TSoftObjectPtr<USkeletalMesh>(FSoftObjectPath(SkeletalMeshObjectInfo->PathName)).LoadSynchronous();
145       Если (SkeletalMesh == nullptr)
148         Если (SkeletalMeshInfo->SkeletonId != 0)
150           Объявляет — const FObjectInfo& SkeletonObjectInfo = GameplayProvider->GetObjectInfo(SkeletalMeshInfo->SkeletonId);
152           Объявляет — USkeleton* Skeleton = TSoftObjectPtr<USkeleton>(FSoftObjectPath(SkeletonObjectInfo.PathName)).LoadSynchronous();
153           Если (Skeleton)
155             Записывает в SkeletalMesh значение Skeleton->GetPreviewMesh(true)
161       Если (SkeletalMesh)
163         Вызывает PreviewComponent->SetSkeletalMesh(SkeletalMesh)
170   Вызывает UpdatePreviewPoseFromScrubTime(0, RewindDebugger->CurrentTraceTime())
```

<a id="sym-215979"></a>

## SPreviewTrajectoryViewport::UpdatePreviewPoseFromScrubTime

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 174 · function

```
void SPreviewTrajectoryViewport::UpdatePreviewPoseFromScrubTime(double InTraceStartTime,double InTraceEndTime) const
```

AST · строки 174–221

```
176 Если (PreviewComponent->GetSkeletalMeshAsset() == nullptr || PreviewData->SourceIndex == INDEX_NONE)
178   Завершает вызов без значения
181 Если (PreviewData->SourceTrajectories[PreviewData->SourceIndex].Samples.IsEmpty() || PreviewData->SourceTrajectories[PreviewData->SourceIndex].Poses.IsEmpty())
183   Завершает вызов без значения
186 Объявляет — const int32 ScrubSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Timeline.ScrubTime, PreviewData->OutputTrajectory.Samples.Num());
187 Объявляет — const double ScrubSampleTime = PreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time;
188 Объявляет — const FVector ScrubSamplePosition = PreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Position;
189 Объявляет — const FQuat ScrubSampleOrientation = PreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Orientation;
192 Вызывает PreviewComponent->SetWorldTransform(FTransform(ScrubSampleOrientation, ScrubSamplePosition), false, nullptr, ETeleportType::TeleportPhysics)
195 Объявляет — TArray<FTransform>& EditablePose = PreviewComponent->GetEditableComponentSpaceTransforms();
196 Если (EditablePose.Num() == PreviewData->OutputTrajectory.Poses[ScrubSampleIndex].Num())
198   Записывает в EditablePose значение PreviewData->OutputTrajectory.Poses[ScrubSampleIndex]
200 Иначе
202   Вызывает UE_LOGFMT(LogTemp, Warning, "Preview Skeletal Mesh Cmp transform buffer does not match the recorded sample pose buffer size. {num1} vs {num2}", EditablePose.Num(), PreviewData->OutputTrajectory.Poses[ScrubSampleIndex].Num())
203   Завершает вызов без значения
207 Вызывает FTrajectoryToolsLibrary::GetPoseAtTimeInTrajectory(PreviewData->SourceTrajectories[PreviewData->SourceIndex], ScrubSampleTime, EditablePose)
210 Вызывает PreviewComponent->ApplyEditedComponentSpaceTransforms()
216 Вызывает PreviewComponent->UpdateLODStatus()
217 Вызывает PreviewComponent->UpdateChildTransforms(EUpdateTransformFlags::None, ETeleportType::TeleportPhysics)
218 Вызывает PreviewComponent->SetVisibility(true)
219 Вызывает PreviewComponent->MarkRenderStateDirty()
220 Вызывает PreviewComponent->SetDrawDebugSkeleton(true)
```

<a id="sym-215980"></a>

## SPreviewTrajectoryViewport::MakeEditorViewportClient

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 223 · function

```
TSharedRef<FEditorViewportClient> SPreviewTrajectoryViewport::MakeEditorViewportClient()
```

AST · строки 223–227

```
225 Объявляет — TSharedPtr<FEditorViewportClient> EditorViewportClient = MakeShareable(new FPreviewTrajectoryViewportClient(PreviewScene, SharedThis(this)));
226 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-215981"></a>

## FPreviewTrajectoryViewportClient::FPreviewTrajectoryViewportClient

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 229 · function

```
FPreviewTrajectoryViewportClient::FPreviewTrajectoryViewportClient(FPreviewScene & InPreviewScene,const TSharedRef<SPreviewTrajectoryViewport> & InPreviewTrajectoryViewport)
```

AST · строки 229–267

```
230 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InPreviewTrajectoryViewport))
232 Записывает в ViewportType значение LVT_Perspective
233 Записывает в bSetListenerPosition значение false
236 Вызывает SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
237 Вызывает SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
238 Вызывает SetViewLocationForOrbiting(FVector::ZeroVector)
242 Вызывает SetRealtime(true)
245 Вызывает SetViewMode(VMI_Lit)
248 Записывает в bUsingOrbitCamera значение true
249 Записывает в bDisableInput значение false
255 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
256 Вызывает EngineShowFlags.DisableAdvancedFeatures()
259 Записывает в DrawHelper.bDrawPivot значение false
260 Записывает в DrawHelper.bDrawWorldBox значение false
261 Записывает в DrawHelper.bDrawKillZ значение false
262 Записывает в DrawHelper.bDrawGrid значение true
263 Записывает в DrawHelper.GridColorAxis значение FColor(40, 40, 40)
264 Записывает в DrawHelper.GridColorMajor значение FColor(20, 20, 20)
265 Записывает в DrawHelper.GridColorMinor значение FColor(10, 10, 10)
266 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
```

<a id="sym-215982"></a>

## FPreviewTrajectoryViewportClient::Tick

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 269 · function

```
void FPreviewTrajectoryViewportClient::Tick(float DeltaTime)
```

AST · строки 269–293

```
271 Вызывает FEditorViewportClient::Tick(DeltaTime)
274 Объявляет — TWeakPtr<SPreviewTrajectoryViewport> PreviewEditorViewport = StaticCastWeakPtr<SPreviewTrajectoryViewport>(EditorViewportWidget);
276 Если (PreviewEditorViewport.IsValid())
278   Если (IRewindDebugger* RewindDebugger = IRewindDebugger::Instance())
281     Если (const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession())
283       Вызывает PreviewEditorViewport.Pin().Get()->UpdatePreviewPoseFromScrubTime(0, RewindDebugger->CurrentTraceTime())
289 Если (PreviewScene)
291   Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaTime)
```

<a id="sym-215983"></a>

## FPreviewTrajectoryViewportClient::Draw

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 295 · function

```
void FPreviewTrajectoryViewportClient::Draw(const FSceneView * InView,FPrimitiveDrawInterface * InPDI)
```

AST · строки 295–356

```
297 Объявляет — constexpr float DepthBias = 4.0f;
298 Объявляет — constexpr bool bScreenSpace = true;
300 Вызывает FEditorViewportClient::Draw(InView, InPDI)
302 Если (const TSharedPtr<SPreviewTrajectoryViewport> ViewportWidget = StaticCastSharedPtr<SPreviewTrajectoryViewport>(EditorViewportWidget.Pin()))
304   Если (const TSharedPtr<FPreviewData> PreviewData = ViewportWidget->GetPreviewData())
306     Если (!PreviewData->OutputTrajectory.Samples.IsEmpty())
309       Объявляет — const FFloatInterval& ExportRange = PreviewData->Details->ExportSettings.Range;
310       Объявляет — const bool bShouldDrawEntireTrajectory = FMath::IsNearlyZero(ExportRange.Size()) /*|| !ExportRange.IsValid()*/;
313       Цикл — for (int SampleIndex = 0; SampleIndex < PreviewData->OutputTrajectory.Samples.Num(); ++SampleIndex)
316         Объявляет — const FGameplayTrajectory::FSample& Sample = PreviewData->OutputTrajectory.Samples[SampleIndex];
317         Объявляет — const bool bIsSampleInRange = ExportRange.Contains(Sample.Time);
318         Объявляет — FTransform SampleTransform(Sample.Orientation, Sample.Position);
319         Объявляет — const uint8 SampleAlpha = bShouldDrawEntireTrajectory ? 255 : (bIsSampleInRange ? 255 : 25);
320         Объявляет — FLinearColor SampleColor = FColor::Black.WithAlpha(SampleAlpha);
323         Объявляет — constexpr double SampleTickSize = 5.0;
324         Вызывает InPDI->DrawTranslucentLine(Sample.Position, Sample.Position + SampleTransform.GetUnitAxis(EAxis::Z) * SampleTickSize, SampleColor, SDPG_World, 1.0f, DepthBias, bScreenSpace)
327         Если (SampleIndex + 1 < PreviewData->OutputTrajectory.Samples.Num())
329           Объявляет — const FGameplayTrajectory::FSample& FutureSample = PreviewData->OutputTrajectory.Samples[SampleIndex + 1];
330           Объявляет — const bool bIsFutureSampleInRange = ExportRange.Contains(FutureSample.Time);
331           Объявляет — const uint8 FutureSampleAlpha = bIsSampleInRange && bIsFutureSampleInRange ? 255 : 25;
332           Объявляет — FLinearColor FutureSampleColor = FColor::Black.WithAlpha(FutureSampleAlpha);
334           Вызывает InPDI->DrawTranslucentLine(Sample.Position, FutureSample.Position, FutureSampleColor, SDPG_World, 1.5f, DepthBias, bScreenSpace)
339       Если (PreviewData->Timeline.bShouldDrawScrubber)
341         Объявляет — const int32 ScrubSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Timeline.ScrubTime, PreviewData->OutputTrajectory.Samples.Num());
343         Вызывает InPDI->DrawPoint(PreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Position, FColor::White, 7.0f, SDPG_Foreground)
347       Если (PreviewData->Details->ExportSettings.bShouldForceOrigin)
349         Объявляет — const int32 OriginSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.OriginTime,PreviewData->OutputTrajectory.Samples.Num());
351         Вызывает InPDI->DrawPoint(PreviewData->OutputTrajectory.Samples[OriginSampleIndex].Position, FColor::Blue, 7.0f, SDPG_Foreground)
```

<a id="sym-215984"></a>

## FPreviewTrajectoryViewportClient::DrawCanvas

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 358 · function

```
void FPreviewTrajectoryViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & InView,FCanvas & InCanvas)
```

AST · строки 358–424

```
360 Вызывает FEditorViewportClient::DrawCanvas(InViewport, InView, InCanvas)
362 Если (const TSharedPtr<SPreviewTrajectoryViewport> ViewportWidget = StaticCastSharedPtr<SPreviewTrajectoryViewport>(EditorViewportWidget.Pin()))
364   Если (const TSharedPtr<FPreviewData> PreviewData = ViewportWidget->GetPreviewData())
366     Если (!PreviewData->OutputTrajectory.Samples.IsEmpty())
368       Объявляет — const auto DrawInfoStringForSample = [](FSceneView& InView, FCanvas& InCanvas, uint32 InSampleIndex, double InSampleTime, const FVector& InSamplePosition) { FVector2D PixelLocation; if (InView.WorldToPixel(InSamplePosition,PixelLocation)) { PixelLocation.X = FMath::RoundToFloat(PixelLocation.X); PixelLocation.Y = FMath::RoundToFloat(PixelLocation.Y); constexpr FColor LabelColor(200, 200, 200); constexpr FLinearColor ShadowColor(0, 0, 0, 0.3f); const UFont* Font = GEngine->GetLargeFont(); PixelLocation.Y -= Font->GetMaxCharHeight() * 2; InCanvas.DrawShadowedString(PixelLocation.X, PixelLocation.Y, FString::Format(TEXT("{0}* ({1}s)"), {InSampleIndex, InSampleTime}), Font, LabelColor, ShadowColor); } };
386       Если (PreviewData->Timeline.bShouldDrawScrubber)
388         Объявляет — const int32 ScrubSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Timeline.ScrubTime, PreviewData->OutputTrajectory.Samples.Num());
389         Объявляет — const double ScrubSampleTime = PreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Time;
390         Объявляет — const FVector& ScrubSamplePosition = PreviewData->OutputTrajectory.Samples[ScrubSampleIndex].Position;
392         Вызывает DrawInfoStringForSample(InView, InCanvas, ScrubSampleIndex, ScrubSampleTime, ScrubSamplePosition)
396       Если (PreviewData->Details->ExportSettings.bShouldForceOrigin)
398         Объявляет — const int32 OriginSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.OriginTime,PreviewData->OutputTrajectory.Samples.Num());
399         Объявляет — const double OriginSampleTime = PreviewData->OutputTrajectory.Samples[OriginSampleIndex].Time;
400         Объявляет — const FVector& OriginSamplePosition = PreviewData->OutputTrajectory.Samples[OriginSampleIndex].Position;
402         Вызывает DrawInfoStringForSample(InView, InCanvas, OriginSampleIndex, OriginSampleTime, OriginSamplePosition)
406       Объявляет — const FFloatInterval& ExportRange = PreviewData->Details->ExportSettings.Range;
407       Объявляет — const bool bDisplayBoundInfo = !FMath::IsNearlyZero(ExportRange.Size()) && ExportRange.IsValid();
408       Если (bDisplayBoundInfo)
410         Объявляет — const int32 LowerBoundSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.Range.Min, PreviewData->OutputTrajectory.Samples.Num());
411         Объявляет — const double LowerBoundSampleTime = PreviewData->OutputTrajectory.Samples[LowerBoundSampleIndex].Time;
412         Объявляет — const FVector& LowerBoundSamplePosition = PreviewData->OutputTrajectory.Samples[LowerBoundSampleIndex].Position;
414         Объявляет — const int32 UpperBoundSampleIndex = GetSampleIndexFromTime(PreviewData->Details->ExportSettings.FrameRate, PreviewData->Details->ExportSettings.Range.Max, PreviewData->OutputTrajectory.Samples.Num());
415         Объявляет — const double UpperBoundSampleTime = PreviewData->OutputTrajectory.Samples[UpperBoundSampleIndex].Time;
416         Объявляет — const FVector& UpperBoundSamplePosition = PreviewData->OutputTrajectory.Samples[UpperBoundSampleIndex].Position;
418         Вызывает DrawInfoStringForSample(InView, InCanvas, LowerBoundSampleIndex, LowerBoundSampleTime, LowerBoundSamplePosition)
419         Вызывает DrawInfoStringForSample(InView, InCanvas, UpperBoundSampleIndex, UpperBoundSampleTime, UpperBoundSamplePosition)
```

<a id="sym-215985"></a>

## FPreviewTrajectoryViewportClient::DrawCanvas::__anona7c6fb270102

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 369 · function

```
FPreviewTrajectoryViewportClient::DrawCanvas::__anona7c6fb270102(FSceneView& InView, FCanvas& InCanvas, uint32 InSampleIndex, double InSampleTime, const FVector& InSamplePosition)
```

Лямбда AST · строки 369–383

```
368 Захват лямбды — []
370 Объявляет — FVector2D PixelLocation;
371 Если (InView.WorldToPixel(InSamplePosition,PixelLocation))
373   Записывает в PixelLocation.X значение FMath::RoundToFloat(PixelLocation.X)
374   Записывает в PixelLocation.Y значение FMath::RoundToFloat(PixelLocation.Y)
376   Объявляет — constexpr FColor LabelColor(200, 200, 200);
377   Объявляет — constexpr FLinearColor ShadowColor(0, 0, 0, 0.3f);
378   Объявляет — const UFont* Font = GEngine->GetLargeFont();
380   Обновляет PixelLocation.Y операцией -= с Font->GetMaxCharHeight() * 2
381   Вызывает InCanvas.DrawShadowedString(PixelLocation.X, PixelLocation.Y, FString::Format(TEXT("{0}* ({1}s)"), {InSampleIndex, InSampleTime}), Font, LabelColor, ShadowColor)
```

<a id="sym-215986"></a>

## STrajectoryTimeline::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 430 · function

```
STrajectoryTimeline::SLATE_BEGIN_ARGS(STrajectoryTimeline)
```

AST · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-215987"></a>

## STrajectoryTimeline::SLATE_ARGUMENT

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 431 · function

```
STrajectoryTimeline::SLATE_ARGUMENT(TSharedPtr<FPreviewData>,PreviewData)
```

Границы Ctags · строки 431–506

```
438 Записывает в PreviewData значение InArgs._PreviewData
439 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
440 Записывает в OnScrubPositionChanged значение InArgs._OnScrubPositionChanged
442 Операция — ChildSlot [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .Text(LOCTEXT("NoTrajectoryInTimelineLabel", "No trajectory selected or available")) .Justification(ETextJustify::Center) .Visibility_Lambda([this](){ return PreviewData->OutputTrajectory.Samples.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SOverlay::Slot() [ SAssignNew(Timeline, SSimpleTimeSlider) .IsEnabled_Lambda([this](){ return !PreviewData->OutputTrajectory.Samples.IsEmpty(); }) .DesiredSize({100,24}) .ClampRangeHighlightSize(0.15f) .ClampRangeHighlightColor(FLinearColor::Red.CopyWithNewOpacity(0.5f)) .ScrubPosition_Lambda([this](){ return PreviewData->Timeline.ScrubTime; }) .ViewRange_Lambda([this]() { TRange<double> OutputRange(0, 0); if (!PreviewData->OutputTrajectory.Samples.IsEmpty()) { OutputRange.SetLowerBoundValue(PreviewData->OutputTrajectory.Samples[0].Time); OutputRange.SetUpperBoundValue(PreviewData->OutputTrajectory.Samples.Last().Time); } return OutputRange; }) .ClampRange_Lambda([this]() { TRange<double> OutputRange(0, 0); if (!PreviewData->OutputTrajectory.Samples.IsEmpty()) { OutputRange.SetLowerBoundValue(PreviewData->OutputTrajectory.Samples[0].Time); OutputRange.SetUpperBoundValue(PreviewData->OutputTrajectory.Samples.Last().Time); } return OutputRange; }) .OnEndScrubberMovement_Lambda([this]() { PreviewData->Timeline.bShouldDrawScrubber = Timeline->IsHovered(); }) .OnScrubPositionChanged_Lambda([this](double NewScrubTime, bool bIsScrubbing) { if (bIsScrubbing) { PreviewData->Timeline.ScrubTime = NewScrubTime; } PreviewData->Timeline.bShouldDrawScrubber = true; OnScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing); }) ] ]
```

<a id="sym-215988"></a>

## STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270202

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 454 · function

```
STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270202()
```

Лямбда AST · строки 454–454

```
454 Захват лямбды — [this]
454 Возвращает PreviewData->OutputTrajectory.Samples.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-215989"></a>

## STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270302

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 460 · function

```
STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270302()
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — [this]
460 Возвращает !PreviewData->OutputTrajectory.Samples.IsEmpty()
```

<a id="sym-215990"></a>

## STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270402

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 464 · function

```
STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270402()
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — [this]
464 Возвращает PreviewData->Timeline.ScrubTime
```

<a id="sym-215991"></a>

## STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270502

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 466 · function

```
STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270502()
```

Лямбда AST · строки 466–476

```
465 Захват лямбды — [this]
467 Объявляет — TRange<double> OutputRange(0, 0);
469 Если (!PreviewData->OutputTrajectory.Samples.IsEmpty())
471   Вызывает OutputRange.SetLowerBoundValue(PreviewData->OutputTrajectory.Samples[0].Time)
472   Вызывает OutputRange.SetUpperBoundValue(PreviewData->OutputTrajectory.Samples.Last().Time)
475 Возвращает OutputRange
```

<a id="sym-215992"></a>

## STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270602

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 478 · function

```
STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270602()
```

Лямбда AST · строки 478–488

```
477 Захват лямбды — [this]
479 Объявляет — TRange<double> OutputRange(0, 0);
481 Если (!PreviewData->OutputTrajectory.Samples.IsEmpty())
483   Вызывает OutputRange.SetLowerBoundValue(PreviewData->OutputTrajectory.Samples[0].Time)
484   Вызывает OutputRange.SetUpperBoundValue(PreviewData->OutputTrajectory.Samples.Last().Time)
487 Возвращает OutputRange
```

<a id="sym-215993"></a>

## STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270702

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 490 · function

```
STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270702()
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — [this]
491 Записывает в PreviewData->Timeline.bShouldDrawScrubber значение Timeline->IsHovered()
```

<a id="sym-215994"></a>

## STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270802

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 494 · function

```
STrajectoryTimeline::SLATE_ARGUMENT::__anona7c6fb270802(double NewScrubTime, bool bIsScrubbing)
```

Лямбда AST · строки 494–503

```
493 Захват лямбды — [this]
495 Если (bIsScrubbing)
497   Записывает в PreviewData->Timeline.ScrubTime значение NewScrubTime
500 Записывает в PreviewData->Timeline.bShouldDrawScrubber значение true
502 Вызывает OnScrubPositionChanged.ExecuteIfBound(NewScrubTime, bIsScrubbing)
```

<a id="sym-215995"></a>

## STrajectoryTimeline::OnMouseEnter

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 509 · function

```
void STrajectoryTimeline::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Выполняет присваивание PreviewData->Timeline.bShouldDrawScrubber из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–512

```
511 Записывает в PreviewData->Timeline.bShouldDrawScrubber значение true
```

<a id="sym-215996"></a>

## STrajectoryTimeline::OnMouseLeave

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 514 · function

```
void STrajectoryTimeline::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Выполняет присваивание PreviewData->Timeline.bShouldDrawScrubber из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 514–517

```
516 Записывает в PreviewData->Timeline.bShouldDrawScrubber значение false
```

<a id="sym-215997"></a>

## STrajectoryTimeline::OnKeyDown

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 519 · function

```
FReply STrajectoryTimeline::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 519–534

```
522 Объявляет — const bool bIsRightKey = InKeyEvent.GetKey() == EKeys::Right;
523 Объявляет — const bool bIsLeftKey = InKeyEvent.GetKey() == EKeys::Left;
525 Если ((bIsRightKey || bIsLeftKey) && IsValid(PreviewData->Details))
527   Объявляет — const float Multiplier = static_cast<float>(bIsRightKey) - static_cast<float>(bIsLeftKey);
528   Обновляет PreviewData->Timeline.ScrubTime операцией += с PreviewData->Details->ExportSettings.FrameRate.AsDecimal() * Multiplier
530   Возвращает FReply::Handled()
533 Возвращает FReply::Unhandled()
```

<a id="sym-215998"></a>

## STrajectoryTimeline::OnPreviewMouseButtonDown

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 536 · function

```
FReply STrajectoryTimeline::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 536–560

```
538 Объявляет — const FVector2f SummonLocation = InMouseEvent.GetScreenSpacePosition();
539 Объявляет — const bool bIsRightMouseButtonDown = InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
540 Объявляет — const bool bContextMenuOpeningBound = OnContextMenuOpening.IsBound();
542 Если (bIsRightMouseButtonDown)
544   Если (bContextMenuOpeningBound)
547     Объявляет — const TSharedPtr<SWidget> MenuContent = OnContextMenuOpening.Execute();
549     Если (MenuContent.IsValid())
551       Объявляет — const FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
552       Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
559 Возвращает FReply::Unhandled()
```

<a id="sym-215999"></a>

## STrajectoryTimeline::PaintBoneSection

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 562 · function

```
void STrajectoryTimeline::PaintBoneSection(const FGeometry & AllottedGeometry,const FSlateFontInfo & InFont,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const SSimpleTimeSlider::FScrubRangeToScreen & InRangeToScreen,uint32 InBoneCount,float InStartTime,float InEndTime,int InSectionId)
```

AST · строки 562–598

```
564 Объявляет — float LeftSection = InRangeToScreen.InputToLocalX(InStartTime);
565 Объявляет — float RightSection = InRangeToScreen.InputToLocalX(InEndTime);
567 Объявляет — float SectionSize = RightSection - LeftSection;
568 Объявляет — float SectionHorizontalPosition = LeftSection;
570 Объявляет — FString SectionString = FString::Format(TEXT("Bone Count: {0}"), { InBoneCount });
571 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
572 Объявляет — const FVector2D TextSize = FontMeasureService->Measure(SectionString, InFont);
573 Объявляет — FVector2f TextOffset = FVector2f(SectionSize * 0.5f - TextSize.X * 0.5f);
574 Объявляет — FLinearColor BackgroundColor = (FLinearColor::MakeRandomSeededColor(1999 + InSectionId) * 0.3f).ToFColorSRGB().WithAlpha(255);
575 Объявляет — float Height = AllottedGeometry.GetLocalSize().Y * 0.5f;
577 Объявляет — FPaintGeometry RangeGeometry;
578 Записывает в RangeGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(SectionSize, Height), FSlateLayoutTransform(FVector2f(SectionHorizontalPosition, -AllottedGeometry.GetLocalSize().Y + Height)))
579 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId + 1, RangeGeometry, FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, BackgroundColor )
588 Записывает в RangeGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(SectionSize, Height), FSlateLayoutTransform(FVector2f(SectionHorizontalPosition + TextOffset.X, -AllottedGeometry.GetLocalSize().Y + Height)))
589 Вызывает FSlateDrawElement::MakeText( OutDrawElements, InLayerId + 2, RangeGeometry, SectionString, InFont, ESlateDrawEffect::None, FLinearColor::White )
```

<a id="sym-216000"></a>

## STrajectoryTimeline::OnPaint

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/Private/SExportTrajectoriesWindow.cpp, строка 600 · function

```
int32 STrajectoryTimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 600–648

```
603 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
606 Если (PreviewData->SourceIndex != INDEX_NONE)
608   Объявляет — const FGameplayTrajectory SourceTrajectory = PreviewData->SourceTrajectories[PreviewData->SourceIndex];
610   Если (!SourceTrajectory.TraceInfo.IsEmpty())
612     Объявляет — const bool bEnabled = bParentEnabled;
613     Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
615     Объявляет — TRange<double> LocalViewRange = Timeline->GetTimeRange();
616     Объявляет — const float LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
617     Объявляет — const float LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
618     Объявляет — const float LocalSequenceLength = LocalViewRangeMax-LocalViewRangeMin;
619     Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
621     Объявляет — FVector2D Scale = FVector2D(1.0f,1.0f);
622     Если ( LocalSequenceLength > 0)
624       Объявляет — SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.GetLocalSize() );
629       Цикл — for (int i = 0; i < SourceTrajectory.TraceInfo.Num(); ++i)
631         Объявляет — int CurrentSplitIndex = SourceTrajectory.TraceInfo.Ranges[i].GetLowerBoundValue();
632         Объявляет — int NextSplitIndex = SourceTrajectory.TraceInfo.Ranges[i].GetUpperBoundValue();
634         Объявляет — const TArray<FTransform>& CurrentPoseRef = SourceTrajectory.Poses[CurrentSplitIndex];
635         Объявляет — const TArray<FTransform>& NextPoseRef = SourceTrajectory.Poses[NextSplitIndex];
637         Объявляет — const FGameplayTrajectory::FSample& CurrentSampleRef = SourceTrajectory.Samples[CurrentSplitIndex];
638         Объявляет — const FGameplayTrajectory::FSample& NextSampleRef = SourceTrajectory.Samples[NextSplitIndex];
640         Вызывает PaintBoneSection(AllottedGeometry, SmallLayoutFont, OutDrawElements, LayerId, RangeToScreen, CurrentPoseRef.Num(), CurrentSampleRef.Time, NextSampleRef.Time, i)
647 Возвращает LayerId
```

