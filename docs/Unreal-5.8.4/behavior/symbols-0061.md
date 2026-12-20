# Записи 60001–61000

[По модулям](README.md) · [Предыдущий том](symbols-0060.md) · [Следующий том](symbols-0062.md)

<a id="sym-60001"></a>

## UOptimusEditorGraph::Reset

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 29 · prototype

```
void UOptimusEditorGraph::Reset()
```

[Разбор связанной реализации](symbols-0060.md#sym-59986)

<a id="sym-60002"></a>

## UOptimusEditorGraph::GetModelGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 31 · function

```
UOptimusNodeGraph * UOptimusEditorGraph::GetModelGraph() const
```

AST · строки 31–31

```
31 Возвращает NodeGraph
```

<a id="sym-60003"></a>

## UOptimusEditorGraph::FindGraphNodeFromModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 33 · prototype

```
UEdGraphNode * UOptimusEditorGraph::FindGraphNodeFromModelNode(const UOptimusNode * InModelNode)
```

[Разбор связанной реализации](symbols-0060.md#sym-59997)

<a id="sym-60004"></a>

## UOptimusEditorGraph::FindModelNodeFromGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 34 · prototype

```
UOptimusNode * UOptimusEditorGraph::FindModelNodeFromGraphNode(const UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0060.md#sym-59998)

<a id="sym-60005"></a>

## UOptimusEditorGraph::FindOptimusGraphNodeFromModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 36 · prototype

```
UOptimusEditorGraphNode * UOptimusEditorGraph::FindOptimusGraphNodeFromModelNode(const UOptimusNode * InModelNode)
```

[Разбор связанной реализации](symbols-0060.md#sym-59996)

<a id="sym-60006"></a>

## UOptimusEditorGraph::GetSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 38 · function

```
const TSet<UEdGraphNode * > & UOptimusEditorGraph::GetSelectedNodes() const
```

Границы Ctags · строки 38–38

```
38 Возвращает SelectedNodes
```

<a id="sym-60007"></a>

## UOptimusEditorGraph::GetSelectedModelNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 40 · prototype

```
const TArray<UOptimusNode * > UOptimusEditorGraph::GetSelectedModelNodes() const
```

[Разбор связанной реализации](symbols-0060.md#sym-59987)

<a id="sym-60008"></a>

## UOptimusEditorGraph::HandleGraphNodeMoved

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 42 · prototype

```
void UOptimusEditorGraph::HandleGraphNodeMoved()
```

[Разбор связанной реализации](symbols-0060.md#sym-59988)

<a id="sym-60009"></a>

## UOptimusEditorGraph::GetBoundsForSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 44 · prototype

```
bool UOptimusEditorGraph::GetBoundsForSelectedNodes(FSlateRect & Rect)
```

[Разбор связанной реализации](symbols-0060.md#sym-59989)

<a id="sym-60010"></a>

## UOptimusEditorGraph::RefreshVisualNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 47 · prototype

```
void UOptimusEditorGraph::RefreshVisualNode(UOptimusEditorGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0060.md#sym-59990)

Комментарий исходника

```
Do a visual refresh of the node.
```

<a id="sym-60011"></a>

## UOptimusEditorGraph::GetGraphTypeIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 50 · prototype

```
const FSlateBrush * UOptimusEditorGraph::GetGraphTypeIcon(const UOptimusNodeGraph * InModelGraph)
```

[Разбор связанной реализации](symbols-0060.md#sym-59991)

<a id="sym-60012"></a>

## UOptimusEditorGraph::SetSelectedNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 55 · function

```
void UOptimusEditorGraph::SetSelectedNodes(const TSet<UEdGraphNode * > & InSelectedNodes)
```

Выполняет присваивание SelectedNodes из InSelectedNodes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в SelectedNodes значение InSelectedNodes
```

<a id="sym-60013"></a>

## UOptimusEditorGraph::HandleThisGraphModified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 61 · prototype

```
void UOptimusEditorGraph::HandleThisGraphModified(const FEdGraphEditAction & InEditAction)
```

[Разбор связанной реализации](symbols-0060.md#sym-59992)

<a id="sym-60014"></a>

## UOptimusEditorGraph::HandleNodeGraphModified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 65 · prototype

```
void UOptimusEditorGraph::HandleNodeGraphModified(EOptimusGraphNotifyType InNotifyType,UOptimusNodeGraph * InNodeGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0060.md#sym-59993)

<a id="sym-60015"></a>

## UOptimusEditorGraph::AddGraphNodeFromModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 71 · prototype

```
UEdGraphNode * UOptimusEditorGraph::AddGraphNodeFromModelNode(UOptimusNode * InModelNode)
```

[Разбор связанной реализации](symbols-0060.md#sym-59994)

<a id="sym-60016"></a>

## UOptimusEditorGraph::RemoveGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraph.h, строка 73 · prototype

```
bool UOptimusEditorGraph::RemoveGraphNode(UEdGraphNode * NodeToRemove,bool bBreakAllLinks=true)
```

[Разбор связанной реализации](symbols-0060.md#sym-59995)

<a id="sym-60017"></a>

## FOptimusEditorGraphCommands::FOptimusEditorGraphCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphCommands.cpp, строка 11 · function

```
FOptimusEditorGraphCommands::FOptimusEditorGraphCommands()
```

AST · строки 11–19

```
12 Инициализирует — : TCommands<FOptimusEditorGraphCommands>( "OptimusEditorGraph", // Context name for fast lookup NSLOCTEXT("Contexts", "DeformerGraphEditorGraph", "Deformer Graph Editor Graph"), // Localized context name for displaying NAME_None, FAppStyle::GetAppStyleSetName() )
18 Пустое тело функции.
```

<a id="sym-60018"></a>

## FOptimusEditorGraphCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphCommands.cpp, строка 22 · function

```
void FOptimusEditorGraphCommands::RegisterCommands()
```

AST · строки 22–34

```
24 Вызывает UI_COMMAND(ConvertToKernelFunction, "Convert to Kernel Function", "Convert the selected custom kernel nodes to a shareable kernel function.", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(ConvertFromKernelFunction, "Convert from Kernel Function", "Convert the selected kernel function nodes to a custom kernel.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(CollapseNodesToFunction, "Collapse to a Function", "Collapse the selected nodes to a reusable function graph, replacing the selected nodes with a single node.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(CollapseNodesToSubGraph, "Collapse to a Sub-Graph", "Collapse the selected nodes to a non-reusable sub-graph, replacing the selected nodes with a single node.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(ExpandCollapsedNode, "Expand Collapsed Node", "Replace the selected node with the collapsed nodes from inside the selected function or sub-graph node.", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(ConvertToFunction, "Convert to a Function", "Convert the selected SubGraph to a reusable Function.", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(ConvertToSubGraph, "Convert to a SubGraph", "Convert the selected Function to a non-reusable SubGraph.", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(FindInDeformer, "FindInDeformer", "Search the current deformer graph.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
```

<a id="sym-60019"></a>

## FOptimusEditorGraphCommands::FOptimusEditorGraphCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphCommands.h, строка 11 · prototype

```
FOptimusEditorGraphCommands::FOptimusEditorGraphCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60017)

<a id="sym-60020"></a>

## FOptimusEditorGraphCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphCommands.h, строка 14 · prototype

```
void FOptimusEditorGraphCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60018)

Комментарий исходника

```
TCommands<> overrides
```

<a id="sym-60021"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::FOptimusEditorGraphConnectionDrawingPolicy

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 6 · function

```
FOptimusEditorGraphConnectionDrawingPolicy::FOptimusEditorGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 6–17

```
13 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements), Graph(InGraphObj)
16 Пустое тело функции.
```

<a id="sym-60022"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 20 · function

```
void FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST с фрагментами · строки 20–87

```
22 Объявляет — auto DrawPin = [this, &ArrangedNodes](UEdGraphPin* ThePin, TSharedRef<SWidget>& InSomePinWidget) { if (ThePin->Direction == EGPD_Output) { for (int32 LinkIndex=0; LinkIndex < ThePin->LinkedTo.Num(); ++LinkIndex) { FArrangedWidget* LinkStartWidgetGeometry = nullptr; FArrangedWidget* LinkEndWidgetGeometry = nullptr; UEdGraphPin* TargetPin = ThePin->LinkedTo[LinkIndex]; DetermineLinkGeometry(ArrangedNodes, InSomePinWidget, ThePin, TargetPin, /*out*/ LinkStartWidgetGeometry, /*out*/ LinkEndWidgetGeometry); if (( LinkEndWidgetGeometry && LinkStartWidgetGeometry ) && !IsConnectionCulled( *LinkStartWidgetGeometry, *LinkEndWidgetGeometry )) { FConnectionParams Params; DetermineWiringStyle(ThePin, TargetPin, /*inout*/ Params); #if 0 if(UseLowDetailConnections()) { const float StartFudgeX = 4.0f; const float EndFudgeX = 4.0f; const FVector2D StartPoint = FGeometryHelper::VerticalMiddleRightOf(LinkStartWidgetGeometry->Geometry) - FVector2D(StartFudgeX, 0.0f); const FVector2D EndPoint = FGeometryHelper::VerticalMiddleLeftOf(LinkEndWidgetGeometry->Geometry) - FVector2D(EndFudgeX, 0); const FVector2D FakeTangent = (EndPoint - StartPoint).GetSafeNormal(); static TArray<FVector2D> LinePoints; LinePoints.SetNum(2); LinePoints[0] = StartPoint; LinePoints[1] = EndPoint; FSlateDrawElement::MakeLines(DrawElementsList, WireLayerID, FPaintGeometry(), LinePoints, ESlateDrawEffect::None, Params.WireColor); } else #endif { DrawSplineWithArrow(LinkStartWidgetGeometry->Geometry, LinkEndWidgetGeometry->Geometry, Params); } } } } };
67 Цикл — for (TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator ConnectorIt(InPinGeometries); ConnectorIt; ++ConnectorIt)
69   Объявляет — TSharedRef<SWidget> SomePinWidget = ConnectorIt.Key();
70   Объявляет — SGraphPin& PinWidget = static_cast<SGraphPin&>(SomePinWidget.Get());
72   Операция — struct Local { static void DrawSubPins_Recursive(UEdGraphPin* PinObj, TSharedRef<SWidget>& InSomePinWidget, const TFunctionRef<void(UEdGraphPin* Pin, TSharedRef<SWidget>& PinWidget)>& DrawPinFunction) { DrawPinFunction(PinObj, InSomePinWidget); for(UEdGraphPin* SubPin : PinObj->SubPins) { DrawSubPins_Recursive(SubPin, InSomePinWidget, DrawPinFunction); } } }
85   Вызывает Local::DrawSubPins_Recursive(PinWidget.GetPinObj(), SomePinWidget, DrawPin)
```

<a id="sym-60023"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries::__anon511d1f120102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 23 · function

```
FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries::__anon511d1f120102(UEdGraphPin* ThePin, TSharedRef<SWidget>& InSomePinWidget)
```

Лямбда AST с фрагментами · строки 23–65

```
22 Захват лямбды — [this, &ArrangedNodes]
24 Если (ThePin->Direction == EGPD_Output)
26   Цикл — for (int32 LinkIndex=0; LinkIndex < ThePin->LinkedTo.Num(); ++LinkIndex)
28     Объявляет — FArrangedWidget* LinkStartWidgetGeometry = nullptr;
29     Объявляет — FArrangedWidget* LinkEndWidgetGeometry = nullptr;
31     Объявляет — UEdGraphPin* TargetPin = ThePin->LinkedTo[LinkIndex];
33     Вызывает DetermineLinkGeometry(ArrangedNodes, InSomePinWidget, ThePin, TargetPin, /*out*/ LinkStartWidgetGeometry, /*out*/ LinkEndWidgetGeometry)
35     Если (( LinkEndWidgetGeometry && LinkStartWidgetGeometry ) && !IsConnectionCulled( *LinkStartWidgetGeometry, *LinkEndWidgetGeometry ))
37       Объявляет — FConnectionParams Params;
38       Вызывает DetermineWiringStyle(ThePin, TargetPin, /*inout*/ Params)
40       Ветка препроцессора — #if 0
41         Если (UseLowDetailConnections())
43           Объявляет — const float StartFudgeX = 4.0f;
44           Объявляет — const float EndFudgeX = 4.0f;
46           Объявляет — const FVector2D StartPoint = FGeometryHelper::VerticalMiddleRightOf(LinkStartWidgetGeometry->Geometry) - FVector2D(StartFudgeX, 0.0f);
47           Объявляет — const FVector2D EndPoint = FGeometryHelper::VerticalMiddleLeftOf(LinkEndWidgetGeometry->Geometry) - FVector2D(EndFudgeX, 0);
48           Объявляет — const FVector2D FakeTangent = (EndPoint - StartPoint).GetSafeNormal();
50           Объявляет — static TArray<FVector2D> LinePoints;
51           Вызывает LinePoints.SetNum(2)
52           Записывает в LinePoints[0] значение StartPoint
53           Записывает в LinePoints[1] значение EndPoint
55           Вызывает FSlateDrawElement::MakeLines(DrawElementsList, WireLayerID, FPaintGeometry(), LinePoints, ESlateDrawEffect::None, Params.WireColor)
57         Фрагмент с неоднозначным синтаксисом — else
60       Вызывает DrawSplineWithArrow(LinkStartWidgetGeometry->Geometry, LinkEndWidgetGeometry->Geometry, Params)
```

<a id="sym-60024"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries::Local::DrawSubPins_Recursive

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 74 · function

```
void FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries::Local::DrawSubPins_Recursive(UEdGraphPin * PinObj,TSharedRef<SWidget> & InSomePinWidget,const TFunctionRef<void (UEdGraphPin * Pin,TSharedRef<SWidget> & PinWidget)> & DrawPinFunction)
```

AST · строки 74–82

```
76 Вызывает DrawPinFunction(PinObj, InSomePinWidget)
78 Перебор — for(UEdGraphPin* SubPin : PinObj->SubPins)
80   Вызывает DrawSubPins_Recursive(SubPin, InSomePinWidget, DrawPinFunction)
```

<a id="sym-60025"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DetermineLinkGeometry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 89 · function

```
void FOptimusEditorGraphConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

AST · строки 89–107

```
98 Если (const TSharedPtr<SGraphPin>* OutputWidgetPtr = PinToPinWidgetMap.Find(OutputPin))
100   Записывает в StartWidgetGeometry значение PinGeometries->Find((*OutputWidgetPtr).ToSharedRef())
103 Если (const TSharedPtr<SGraphPin>* InputWidgetPtr = PinToPinWidgetMap.Find(InputPin))
105   Записывает в EndWidgetGeometry значение PinGeometries->Find((*InputWidgetPtr).ToSharedRef())
```

<a id="sym-60026"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::AddSubPinsToWidgetMap

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 109 · function

```
void FOptimusEditorGraphConnectionDrawingPolicy::AddSubPinsToWidgetMap(UEdGraphPin * InPinObj,TSharedPtr<SGraphPin> & InGraphPinWidget)
```

AST · строки 109–124

```
111 Перебор — for(UEdGraphPin* SubPin : InPinObj->SubPins)
114   Объявляет — const TSharedPtr<SGraphPin>* SubPinWidgetPtr = PinToPinWidgetMap.Find(SubPin);
115   Если (SubPinWidgetPtr == nullptr)
117     Записывает в SubPinWidgetPtr значение &InGraphPinWidget
120   Объявляет — TSharedPtr<SGraphPin> PinWidgetPtr = *SubPinWidgetPtr;
121   Вызывает PinToPinWidgetMap.Add(SubPin, PinWidgetPtr)
122   Вызывает AddSubPinsToWidgetMap(SubPin, PinWidgetPtr)
```

<a id="sym-60027"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 127 · function

```
void FOptimusEditorGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

AST · строки 127–140

```
130 Вызывает FConnectionDrawingPolicy::BuildPinToPinWidgetMap(InPinGeometries)
135 Цикл — for (TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator ConnectorIt(InPinGeometries); ConnectorIt; ++ConnectorIt)
137   Объявляет — TSharedPtr<SGraphPin> GraphPinWidget = StaticCastSharedRef<SGraphPin>(ConnectorIt.Key());
138   Вызывает AddSubPinsToWidgetMap(GraphPinWidget->GetPinObj(), GraphPinWidget)
```

<a id="sym-60028"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.cpp, строка 143 · function

```
void FOptimusEditorGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 143–157

```
149 Вызывает FConnectionDrawingPolicy::DetermineWiringStyle(OutputPin, InputPin, Params)
151 Если (ensure(Graph))
153   Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
155   Записывает в Params.WireColor значение Schema->GetPinTypeColor(OutputPin->PinType)
```

<a id="sym-60029"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::FOptimusEditorGraphConnectionDrawingPolicy

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.h, строка 11 · prototype

```
FOptimusEditorGraphConnectionDrawingPolicy::FOptimusEditorGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-0061.md#sym-60021)

<a id="sym-60030"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::~FOptimusEditorGraphConnectionDrawingPolicy

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.h, строка 20 · prototype

```
FOptimusEditorGraphConnectionDrawingPolicy::~FOptimusEditorGraphConnectionDrawingPolicy()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-60031"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.h, строка 23 · prototype

```
void FOptimusEditorGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0061.md#sym-60028)

<a id="sym-60032"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DetermineLinkGeometry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.h, строка 24 · prototype

```
void FOptimusEditorGraphConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

[Разбор связанной реализации](symbols-0061.md#sym-60025)

<a id="sym-60033"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.h, строка 27 · prototype

```
void FOptimusEditorGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

[Разбор связанной реализации](symbols-0061.md#sym-60027)

<a id="sym-60034"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.h, строка 28 · prototype

```
void FOptimusEditorGraphConnectionDrawingPolicy::DrawPinGeometries(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-0061.md#sym-60022)

<a id="sym-60035"></a>

## FOptimusEditorGraphConnectionDrawingPolicy::AddSubPinsToWidgetMap

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphConnectionDrawingPolicy.h, строка 31 · prototype

```
void FOptimusEditorGraphConnectionDrawingPolicy::AddSubPinsToWidgetMap(UEdGraphPin * InPinObj,TSharedPtr<SGraphPin> & InGraphPinWidget)
```

[Разбор связанной реализации](symbols-0061.md#sym-60026)

<a id="sym-60036"></a>

## CreateAdderPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 36 · function

```
void CreateAdderPins(UEdGraphNode * InGraphNode)
```

AST · строки 36–49

```
38 Объявляет — FEdGraphPinType PinType;
39 Записывает в PinType.PinCategory значение OptimusEditor::GetAdderPinCategoryName()
41 Объявляет — UEdGraphPin* InputAdderPin = InGraphNode->CreatePin(EGPD_Input, PinType, OptimusEditor::GetAdderPinName(EGPD_Input));
42 Объявляет — UEdGraphPin* OutputAdderPin = InGraphNode->CreatePin(EGPD_Output, PinType, OptimusEditor::GetAdderPinName(EGPD_Output));
45 Ветка препроцессора — #if WITH_EDITORONLY_DATA
46   Записывает в InputAdderPin->PinFriendlyName значение OptimusEditor::GetAdderPinFriendlyName(EGPD_Input)
47   Записывает в OutputAdderPin->PinFriendlyName значение OptimusEditor::GetAdderPinFriendlyName(EGPD_Output)
```

<a id="sym-60037"></a>

## UOptimusEditorGraphNode::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 51 · function

```
void UOptimusEditorGraphNode::Construct(UOptimusNode * InModelNode)
```

AST · строки 51–90

```
54 Вызывает ClearFlags(RF_Transactional)
56 Если (ensure(InModelNode))
58   Записывает в ModelNode значение InModelNode
60   Записывает в NodePosX значение int(InModelNode->GetGraphPosition().X)
61   Записывает в NodePosY значение int(InModelNode->GetGraphPosition().Y)
63   Вызывает UpdateTopLevelPins()
66   Перебор — for (const UOptimusNodePin* ModelPin : ModelNode->GetPins())
68     Если (ModelPin->GetDirection() == EOptimusNodePinDirection::Input)
70       Вызывает CreateGraphPinFromModelPin(ModelPin, EGPD_Input)
75   Перебор — for (const UOptimusNodePin* ModelPin : ModelNode->GetPins())
77     Если (ModelPin->GetDirection() == EOptimusNodePinDirection::Output)
79       Вызывает CreateGraphPinFromModelPin(ModelPin, EGPD_Output)
83   Если (const IOptimusNodeAdderPinProvider* AdderPinProvider = Cast<IOptimusNodeAdderPinProvider>(ModelNode))
85     Вызывает CreateAdderPins(this)
88   Вызывает SyncDiagnosticStateWithModelNode()
```

<a id="sym-60038"></a>

## UOptimusEditorGraphNode::FindModelPinFromGraphPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 93 · function

```
UOptimusNodePin * UOptimusEditorGraphNode::FindModelPinFromGraphPin(const UEdGraphPin * InGraphPin) const
```

AST · строки 93–102

```
97 Если (InGraphPin == nullptr)
99   Возвращает nullptr
101 Возвращает PathToModelPinMap.FindRef(InGraphPin->GetFName())
```

<a id="sym-60039"></a>

## UOptimusEditorGraphNode::FindGraphPinFromModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 104 · function

```
UEdGraphPin * UOptimusEditorGraphNode::FindGraphPinFromModelPin(const UOptimusNodePin * InModelPin) const
```

AST · строки 104–113

```
108 Если (InModelPin == nullptr)
110   Возвращает nullptr
112 Возвращает PathToGraphPinMap.FindRef(InModelPin->GetUniqueName())
```

<a id="sym-60040"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinNameWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 116 · function

```
void UOptimusEditorGraphNode::SynchronizeGraphPinNameWithModelPin(const UOptimusNodePin * InModelPin)
```

AST · строки 116–160

```
122 Объявляет — FName OldPinPath;
123 Перебор — for (const TPair<FName, UOptimusNodePin*>& Item : PathToModelPinMap)
125   Если (Item.Value == InModelPin)
127     Записывает в OldPinPath значение Item.Key
128     Выходит из ближайшего цикла или switch — break;
132 Объявляет — UEdGraphPin* GraphPin = nullptr;
134 Если (!OldPinPath.IsNone())
136   Записывает в GraphPin значение PathToGraphPinMap.FindRef(OldPinPath)
139 Если (GraphPin)
141   Объявляет — FName NewPinPath = InModelPin->GetUniqueName();
144   Вызывает PathToModelPinMap.Remove(OldPinPath)
145   Вызывает PathToModelPinMap.Add(NewPinPath, const_cast<UOptimusNodePin *>(InModelPin))
147   Вызывает PathToGraphPinMap.Remove(OldPinPath)
148   Вызывает PathToGraphPinMap.Add(NewPinPath, GraphPin)
150   Записывает в GraphPin->PinName значение NewPinPath
151   Записывает в GraphPin->PinFriendlyName значение InModelPin->GetDisplayName()
153   Перебор — for (UOptimusNodePin* ModelSubPin : InModelPin->GetSubPins())
155     Вызывает SynchronizeGraphPinNameWithModelPin(ModelSubPin)
```

<a id="sym-60041"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinValueWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 163 · function

```
void UOptimusEditorGraphNode::SynchronizeGraphPinValueWithModelPin(const UOptimusNodePin * InModelPin)
```

AST · строки 163–193

```
167 Если (ensure(InModelPin))
169   Если (InModelPin->GetSubPins().IsEmpty())
171     Объявляет — UEdGraphPin *GraphPin = FindGraphPinFromModelPin(InModelPin);
174     Если (ensure(GraphPin) && !GraphPin->bDefaultValueIsIgnored)
176       Объявляет — FString ValueString = InModelPin->GetValueAsString();
178       Если (GraphPin->DefaultValue != ValueString)
180         Вызывает GraphPin->Modify()
181         Записывает в GraphPin->DefaultValue значение ValueString
185   Иначе
187     Перебор — for (const UOptimusNodePin* ModelSubPin : InModelPin->GetSubPins())
189       Вызывает SynchronizeGraphPinValueWithModelPin(ModelSubPin)
```

<a id="sym-60042"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinTypeWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 196 · function

```
void UOptimusEditorGraphNode::SynchronizeGraphPinTypeWithModelPin(const UOptimusNodePin * InModelPin)
```

AST · строки 196–234

```
201 Объявляет — UEdGraphPin* GraphPin = FindGraphPinFromModelPin(InModelPin);
202 Если (ensure(GraphPin))
205   Вызывает RemoveGraphSubPins(GraphPin)
208   Если (!InModelPin->GetSubPins().IsEmpty())
210     Перебор — for (const UOptimusNodePin* ModelSubPin : InModelPin->GetSubPins())
212       Вызывает CreateGraphPinFromModelPin(ModelSubPin, GraphPin->Direction, GraphPin)
216   Если (InModelPin->IsGroupingPin())
218     Записывает в GraphPin->PinType.PinCategory значение GroupTypeName
220   Иначе
222     Объявляет — const FOptimusDataTypeHandle DataType = InModelPin->GetDataType();
223     Если (!ensure(DataType.IsValid()))
225       Завершает вызов без значения
228     Записывает в GraphPin->PinType значение UOptimusEditorGraphSchema::GetPinTypeFromDataType(DataType)
232   Операция — (void)NodePinsChanged.ExecuteIfBound()
```

<a id="sym-60043"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinExpansionWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 236 · function

```
void UOptimusEditorGraphNode::SynchronizeGraphPinExpansionWithModelPin(const UOptimusNodePin * InModelPin)
```

AST · строки 236–240

```
239 Операция — (void)NodePinExpansionChanged.ExecuteIfBound()
```

<a id="sym-60044"></a>

## UOptimusEditorGraphNode::SyncGraphNodeNameWithModelNodeName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 243 · function

```
void UOptimusEditorGraphNode::SyncGraphNodeNameWithModelNodeName()
```

AST · строки 243–246

```
245 Операция — (void)NodeTitleDirtied.ExecuteIfBound()
```

<a id="sym-60045"></a>

## UOptimusEditorGraphNode::SyncDiagnosticStateWithModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 249 · function

```
void UOptimusEditorGraphNode::SyncDiagnosticStateWithModelNode()
```

AST · строки 249–268

```
251 Объявляет — const EOptimusDiagnosticLevel DiagnosticLevel = ModelNode->GetDiagnosticLevel();
252 Выбор ветви — switch(DiagnosticLevel)
254   Ветка EOptimusDiagnosticLevel::None
255   Ветка EOptimusDiagnosticLevel::Info
256     Записывает в bHasCompilerMessage значение false
257     Записывает в ErrorType значение EMessageSeverity::Info
258     Выходит из ближайшего цикла или switch — break;
259   Ветка EOptimusDiagnosticLevel::Warning
260     Записывает в bHasCompilerMessage значение true
261     Записывает в ErrorType значение EMessageSeverity::Warning
262     Выходит из ближайшего цикла или switch — break;
263   Ветка EOptimusDiagnosticLevel::Error
264     Записывает в bHasCompilerMessage значение true
265     Записывает в ErrorType значение EMessageSeverity::Error
266     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-60046"></a>

## UOptimusEditorGraphNode::CanDuplicateNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 271 · function

```
bool UOptimusEditorGraphNode::CanDuplicateNode() const
```

AST · строки 271–274

```
273 Возвращает Super::CanDuplicateNode() && (!ModelNode || Cast<IOptimusNonCopyableNode>(ModelNode) == nullptr)
```

<a id="sym-60047"></a>

## UOptimusEditorGraphNode::CanUserDeleteNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 276 · function

```
bool UOptimusEditorGraphNode::CanUserDeleteNode() const
```

AST · строки 276–279

```
278 Возвращает Super::CanUserDeleteNode() && (!ModelNode || ModelNode->CanUserDeleteNode())
```

<a id="sym-60048"></a>

## UOptimusEditorGraphNode::GetNodeTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 282 · function

```
FText UOptimusEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 282–290

```
284 Если (ModelNode)
286   Возвращает ModelNode->GetDisplayName()
289 Возвращает {}
```

<a id="sym-60049"></a>

## UOptimusEditorGraphNode::GetNodeContextMenuActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 293 · function

```
void UOptimusEditorGraphNode::GetNodeContextMenuActions(UToolMenu * InMenu,UGraphNodeContextMenuContext * InContext) const
```

AST · строки 293–327

```
298 Если (InContext->Pin)
302 Иначе
302   Если (InContext->Node)
304     Объявляет — FToolMenuSection& Clipboard = InMenu->AddSection("OptimusNodeClipboard", LOCTEXT("NodeMenuClipboardHeader", "Clipboard"));
305     Вызывает Clipboard.AddMenuEntry(FGenericCommands::Get().Copy)
306     Вызывает Clipboard.AddMenuEntry(FGenericCommands::Get().Cut)
307     Вызывает Clipboard.AddMenuEntry(FGenericCommands::Get().Paste)
308     Вызывает Clipboard.AddMenuEntry(FGenericCommands::Get().Duplicate)
310     Объявляет — FToolMenuSection& PackagingSection = InMenu->AddSection("OptimusNodePackaging", LOCTEXT("NodeMenuPackagingHeader", "Packaging"));
311     Ветка препроцессора — #if 0
313       Вызывает PackagingSection.AddMenuEntry(FOptimusEditorGraphCommands::Get().ConvertToKernelFunction)
314       Вызывает PackagingSection.AddMenuEntry(FOptimusEditorGraphCommands::Get().ConvertFromKernelFunction)
316     Ветка препроцессора — #if 0
318       Вызывает PackagingSection.AddMenuEntry(FOptimusEditorGraphCommands::Get().CollapseNodesToFunction)
320     Вызывает PackagingSection.AddMenuEntry(FOptimusEditorGraphCommands::Get().CollapseNodesToSubGraph)
321     Вызывает PackagingSection.AddMenuEntry(FOptimusEditorGraphCommands::Get().ExpandCollapsedNode)
323     Вызывает PackagingSection.AddMenuEntry(FOptimusEditorGraphCommands::Get().ConvertToFunction)
324     Вызывает PackagingSection.AddMenuEntry(FOptimusEditorGraphCommands::Get().ConvertToSubGraph)
```

<a id="sym-60050"></a>

## UOptimusEditorGraphNode::GetNodeTitleColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 329 · function

```
FLinearColor UOptimusEditorGraphNode::GetNodeTitleColor() const
```

AST · строки 329–378

```
331 Если (ModelNode)
333   Объявляет — const FLinearColor ImmutableColor = FLinearColor::Green;
335   Если (ModelNode->GetOwningGraph()->GetGraphType() == EOptimusNodeGraphType::Update)
337     Если (Cast<IOptimusDataInterfaceProvider>(ModelNode))
339       Объявляет — const FOptimusDataTypeRegistry& TypeRegistry = FOptimusDataTypeRegistry::Get();
340       Объявляет — FOptimusDataTypeHandle ComponentSourceType = TypeRegistry.FindType(*UOptimusComponentSourceBinding::StaticClass());
343       Перебор — for (const UOptimusNodePin* Pin : ModelNode->GetPinsByDirection(EOptimusNodePinDirection::Input, true))
345         Если (Pin->GetDataType() != ComponentSourceType)
347           Возвращает Super::GetNodeTitleColor()
352     Если (ModelNode->GetOwningGraph()->DoesNodeHaveMutableInput(ModelNode, {}))
354       Возвращает Super::GetNodeTitleColor()
357     Если (IOptimusPinMutabilityDefiner* PinMutabilityDefiner = Cast<IOptimusPinMutabilityDefiner>(ModelNode))
359       Перебор — for (UOptimusNodePin* Pin : ModelNode->GetPins())
361         Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
363           Объявляет — const EOptimusPinMutability Mutability = PinMutabilityDefiner->GetOutputPinMutability(Pin);
364           Если (Mutability == EOptimusPinMutability::Mutable)
366             Возвращает Super::GetNodeTitleColor()
373     Возвращает ImmutableColor
377 Возвращает Super::GetNodeTitleColor()
```

<a id="sym-60051"></a>

## UOptimusEditorGraphNode::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 380 · function

```
FText UOptimusEditorGraphNode::GetTooltipText() const
```

AST · строки 380–388

```
382 Если (ensure(ModelNode))
384   Возвращает ModelNode->GetTooltipText()
387 Возвращает {}
```

<a id="sym-60052"></a>

## UOptimusEditorGraphNode::CreateGraphPinFromModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 391 · function

```
bool UOptimusEditorGraphNode::CreateGraphPinFromModelPin(const UOptimusNodePin * InModelPin,EEdGraphPinDirection InDirection,UEdGraphPin * InParentPin)
```

AST · строки 391–443

```
397 Объявляет — FEdGraphPinType PinType;
399 Если (InModelPin->IsGroupingPin())
401   Записывает в PinType.PinCategory значение GroupTypeName
403 Иначе
405   Объявляет — const FOptimusDataTypeHandle DataType = InModelPin->GetDataType();
406   Если (!ensure(DataType.IsValid()))
408     Возвращает false
411   Записывает в PinType значение UOptimusEditorGraphSchema::GetPinTypeFromDataType(DataType)
415 Объявляет — const FName PinPath = InModelPin->GetUniqueName();
416 Объявляет — UEdGraphPin *GraphPin = CreatePin(InDirection, PinType, PinPath);
418 Записывает в GraphPin->PinFriendlyName значение InModelPin->GetDisplayName()
420 Если (InParentPin)
422   Вызывает InParentPin->SubPins.Add(GraphPin)
423   Записывает в GraphPin->ParentPin значение InParentPin
428 Вызывает PathToModelPinMap.Add(PinPath, const_cast<UOptimusNodePin *>(InModelPin))
429 Вызывает PathToGraphPinMap.Add(PinPath, GraphPin)
431 Если (InModelPin->GetSubPins().IsEmpty())
433   Записывает в GraphPin->DefaultValue значение InModelPin->GetValueAsString()
435 Иначе
437   Перебор — for (const UOptimusNodePin* ModelSubPin : InModelPin->GetSubPins())
439     Вызывает CreateGraphPinFromModelPin(ModelSubPin, InDirection, GraphPin)
442 Возвращает true
```

<a id="sym-60053"></a>

## UOptimusEditorGraphNode::RemoveGraphSubPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 445 · function

```
void UOptimusEditorGraphNode::RemoveGraphSubPins(UEdGraphPin * InParentPin)
```

AST · строки 445–465

```
449 Объявляет — TArray<UEdGraphPin*> SubPins = InParentPin->SubPins;
451 Перебор — for (UEdGraphPin* SubPin: SubPins)
453   Вызывает PathToModelPinMap.Remove(SubPin->PinName)
454   Вызывает PathToGraphPinMap.Remove(SubPin->PinName)
457   Вызывает Pins.Remove(SubPin)
459   Если (!SubPin->SubPins.IsEmpty())
461     Вызывает RemoveGraphSubPins(SubPin)
464 Вызывает InParentPin->SubPins.Reset()
```

<a id="sym-60054"></a>

## UOptimusEditorGraphNode::ModelPinAdded

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 468 · function

```
bool UOptimusEditorGraphNode::ModelPinAdded(const UOptimusNodePin * InModelPin)
```

AST · строки 468–495

```
470 Объявляет — EEdGraphPinDirection GraphPinDirection;
472 Если (InModelPin->GetDirection() == EOptimusNodePinDirection::Input)
474   Записывает в GraphPinDirection значение EGPD_Input
476 Иначе
476   Если (InModelPin->GetDirection() == EOptimusNodePinDirection::Output)
478     Записывает в GraphPinDirection значение EGPD_Output
480   Иначе
482     Возвращает false
485 Если (!CreateGraphPinFromModelPin(InModelPin, GraphPinDirection))
487   Возвращает false
490 Вызывает UpdateTopLevelPins()
492 Операция — (void)NodePinsChanged.ExecuteIfBound()
494 Возвращает true
```

<a id="sym-60055"></a>

## UOptimusEditorGraphNode::ModelPinRemoved

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 498 · function

```
bool UOptimusEditorGraphNode::ModelPinRemoved(const UOptimusNodePin * InModelPin)
```

AST · строки 498–523

```
500 Объявляет — UEdGraphPin* GraphPin = FindGraphPinFromModelPin(InModelPin);
502 Если (ensure(GraphPin))
504   Вызывает PathToModelPinMap.Remove(GraphPin->PinName)
505   Вызывает PathToGraphPinMap.Remove(GraphPin->PinName)
508   Вызывает RemoveGraphSubPins(GraphPin)
509   Вызывает Pins.Remove(GraphPin)
511   Вызывает UpdateTopLevelPins()
515   Операция — (void)NodePinsChanged.ExecuteIfBound()
517   Возвращает true
519 Иначе
521   Возвращает false
```

<a id="sym-60056"></a>

## UOptimusEditorGraphNode::ModelPinMoved

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 525 · function

```
bool UOptimusEditorGraphNode::ModelPinMoved(const UOptimusNodePin * InModelPin)
```

AST · строки 525–558

```
529 Объявляет — const UOptimusNodePin* NextModelPin = InModelPin->GetNextPin();
530 Объявляет — UEdGraphPin* GraphPin = FindGraphPinFromModelPin(InModelPin);
531 Объявляет — UEdGraphPin* NextGraphPin = NextModelPin ? FindGraphPinFromModelPin(NextModelPin) : nullptr;
533 Если (ensure(GraphPin))
535   Вызывает Pins.RemoveSingle(GraphPin)
536   Если (NextGraphPin)
538     Объявляет — const int32 BeforeIndex = Pins.IndexOfByKey(NextGraphPin);
539     Вызывает Pins.Insert(GraphPin, BeforeIndex)
541   Иначе
543     Вызывает Pins.Add(GraphPin)
546   Вызывает UpdateTopLevelPins()
549   Операция — (void)NodePinsChanged.ExecuteIfBound()
551   Возвращает true
553 Иначе
555   Возвращает false
```

<a id="sym-60057"></a>

## UOptimusEditorGraphNode::UpdateTopLevelPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.cpp, строка 561 · function

```
void UOptimusEditorGraphNode::UpdateTopLevelPins()
```

AST · строки 561–580

```
563 Вызывает TopLevelInputPins.Empty()
564 Вызывает TopLevelOutputPins.Empty()
566 Если (ensure(ModelNode))
568   Перебор — for (UOptimusNodePin* Pin : ModelNode->GetPins())
570     Если (Pin->GetDirection() == EOptimusNodePinDirection::Input)
572       Вызывает TopLevelInputPins.Add(Pin)
574     Иначе
574       Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
576         Вызывает TopLevelOutputPins.Add(Pin)
```

<a id="sym-60058"></a>

## DECLARE_DELEGATE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 14 · prototype

```
DECLARE_DELEGATE(FOptimusNodeTitleDirtied)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOptimusNodeTitleDirtied). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-60059"></a>

## DECLARE_DELEGATE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 15 · prototype

```
DECLARE_DELEGATE(FOptimusNodePinsChanged)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOptimusNodePinsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-60060"></a>

## DECLARE_DELEGATE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 16 · prototype

```
DECLARE_DELEGATE(FOptimusNodePinExpansionChanged)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOptimusNodePinExpansionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-60061"></a>

## UOptimusEditorGraphNode::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 26 · prototype

```
void UOptimusEditorGraphNode::Construct(UOptimusNode * InNode)
```

[Разбор связанной реализации](symbols-0061.md#sym-60037)

<a id="sym-60062"></a>

## UOptimusEditorGraphNode::FindModelPinFromGraphPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 28 · prototype

```
UOptimusNodePin * UOptimusEditorGraphNode::FindModelPinFromGraphPin(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60038)

<a id="sym-60063"></a>

## UOptimusEditorGraphNode::FindGraphPinFromModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 29 · prototype

```
UEdGraphPin * UOptimusEditorGraphNode::FindGraphPinFromModelPin(const UOptimusNodePin * InModelPin) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60039)

<a id="sym-60064"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinNameWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 33 · prototype

```
void UOptimusEditorGraphNode::SynchronizeGraphPinNameWithModelPin(const UOptimusNodePin * InModelPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60040)

Комментарий исходника

```
Synchronize the stored name/value/type on the graph pin with the value stored on the node.
If the pin has sub-pins, the value update is done recursively.
```

<a id="sym-60065"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinValueWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 34 · prototype

```
void UOptimusEditorGraphNode::SynchronizeGraphPinValueWithModelPin(const UOptimusNodePin * InModelPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60041)

<a id="sym-60066"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinTypeWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 35 · prototype

```
void UOptimusEditorGraphNode::SynchronizeGraphPinTypeWithModelPin(const UOptimusNodePin * InModelPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60042)

<a id="sym-60067"></a>

## UOptimusEditorGraphNode::SynchronizeGraphPinExpansionWithModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 36 · prototype

```
void UOptimusEditorGraphNode::SynchronizeGraphPinExpansionWithModelPin(const UOptimusNodePin * InModelPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60043)

<a id="sym-60068"></a>

## UOptimusEditorGraphNode::SyncGraphNodeNameWithModelNodeName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 38 · prototype

```
void UOptimusEditorGraphNode::SyncGraphNodeNameWithModelNodeName()
```

[Разбор связанной реализации](symbols-0061.md#sym-60044)

<a id="sym-60069"></a>

## UOptimusEditorGraphNode::SyncDiagnosticStateWithModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 39 · prototype

```
void UOptimusEditorGraphNode::SyncDiagnosticStateWithModelNode()
```

[Разбор связанной реализации](symbols-0061.md#sym-60045)

<a id="sym-60070"></a>

## UOptimusEditorGraphNode::OnNodeTitleDirtied

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 41 · function

```
FOptimusNodeTitleDirtied & UOptimusEditorGraphNode::OnNodeTitleDirtied()
```

Границы Ctags · строки 41–41

```
41 Возвращает NodeTitleDirtied
```

<a id="sym-60071"></a>

## UOptimusEditorGraphNode::OnNodePinsChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 43 · function

```
FOptimusNodePinsChanged & UOptimusEditorGraphNode::OnNodePinsChanged()
```

Границы Ctags · строки 43–43

```
43 Возвращает NodePinsChanged
```

<a id="sym-60072"></a>

## UOptimusEditorGraphNode::OnNodePinExpansionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 44 · function

```
FOptimusNodePinExpansionChanged & UOptimusEditorGraphNode::OnNodePinExpansionChanged()
```

Границы Ctags · строки 44–44

```
44 Возвращает NodePinExpansionChanged
```

<a id="sym-60073"></a>

## UOptimusEditorGraphNode::CanDuplicateNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 47 · prototype

```
bool UOptimusEditorGraphNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60046)

Комментарий исходника

```
UEdGraphNode overrides
```

<a id="sym-60074"></a>

## UOptimusEditorGraphNode::CanUserDeleteNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 48 · prototype

```
bool UOptimusEditorGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60047)

<a id="sym-60075"></a>

## UOptimusEditorGraphNode::GetNodeTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 49 · prototype

```
FText UOptimusEditorGraphNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60048)

<a id="sym-60076"></a>

## UOptimusEditorGraphNode::GetNodeContextMenuActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 50 · prototype

```
void UOptimusEditorGraphNode::GetNodeContextMenuActions(UToolMenu * InMenu,UGraphNodeContextMenuContext * InContext) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60049)

<a id="sym-60077"></a>

## UOptimusEditorGraphNode::GetNodeTitleColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 51 · prototype

```
FLinearColor UOptimusEditorGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60050)

<a id="sym-60078"></a>

## UOptimusEditorGraphNode::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 52 · prototype

```
FText UOptimusEditorGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60051)

<a id="sym-60079"></a>

## UOptimusEditorGraphNode::GetTopLevelInputPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 62 · function

```
const TArray<UOptimusNodePin * > & UOptimusEditorGraphNode::GetTopLevelInputPins() const
```

Границы Ctags · строки 62–62

```
62 Возвращает TopLevelInputPins
```

<a id="sym-60080"></a>

## UOptimusEditorGraphNode::GetTopLevelOutputPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 63 · function

```
const TArray<UOptimusNodePin * > & UOptimusEditorGraphNode::GetTopLevelOutputPins() const
```

Границы Ctags · строки 63–63

```
63 Возвращает TopLevelOutputPins
```

<a id="sym-60081"></a>

## UOptimusEditorGraphNode::ModelPinAdded

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 66 · prototype

```
bool UOptimusEditorGraphNode::ModelPinAdded(const UOptimusNodePin * InModelPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60054)

Комментарий исходника

```
Called when a model pin is added after the node creation
```

<a id="sym-60082"></a>

## UOptimusEditorGraphNode::ModelPinRemoved

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 71 · prototype

```
bool UOptimusEditorGraphNode::ModelPinRemoved(const UOptimusNodePin * InModelPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60055)

Комментарий исходника

```
Called when a model pin is being removed
```

<a id="sym-60083"></a>

## UOptimusEditorGraphNode::ModelPinMoved

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 76 · prototype

```
bool UOptimusEditorGraphNode::ModelPinMoved(const UOptimusNodePin * InModelPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60056)

Комментарий исходника

```
Called after a model pin has been moved
```

<a id="sym-60084"></a>

## UOptimusEditorGraphNode::UpdateTopLevelPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 81 · prototype

```
void UOptimusEditorGraphNode::UpdateTopLevelPins()
```

[Разбор связанной реализации](symbols-0061.md#sym-60057)

<a id="sym-60085"></a>

## UOptimusEditorGraphNode::CreateGraphPinFromModelPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 83 · prototype

```
bool UOptimusEditorGraphNode::CreateGraphPinFromModelPin(const UOptimusNodePin * InModelPin,EEdGraphPinDirection InDirection,UEdGraphPin * InParentPin=nullptr)
```

[Разбор связанной реализации](symbols-0061.md#sym-60052)

<a id="sym-60086"></a>

## UOptimusEditorGraphNode::RemoveGraphSubPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode.h, строка 88 · prototype

```
void UOptimusEditorGraphNode::RemoveGraphSubPins(UEdGraphPin * InParentPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60053)

<a id="sym-60087"></a>

## FOptimusEditorGraphNodeFactory::CreateNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNodeFactory.cpp, строка 10 · function

```
TSharedPtr<SGraphNode> FOptimusEditorGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

AST · строки 10–35

```
12 Если (UOptimusEditorGraphNode* GraphNode = Cast<UOptimusEditorGraphNode>(InNode))
14   Объявляет — TSharedRef<SGraphNode> VisualNode = SNew(SOptimusEditorGraphNode).GraphNode(GraphNode);
17   Вызывает VisualNode->SlatePrepass()
20   Возвращает VisualNode
23 Если (UOptimusEditorGraphNode_Comment* CommentNode = Cast<UOptimusEditorGraphNode_Comment>(InNode))
25   Объявляет — TSharedRef<SGraphNode> VisualNode = SNew(SOptimusEditorGraphNode_Comment, CommentNode);
28   Вызывает VisualNode->SlatePrepass()
31   Возвращает VisualNode
34 Возвращает nullptr
```

<a id="sym-60088"></a>

## FOptimusEditorGraphNodeFactory::CreateNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNodeFactory.h, строка 9 · prototype

```
TSharedPtr<class SGraphNode> FOptimusEditorGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60087)

<a id="sym-60089"></a>

## UOptimusEditorGraphNode_Comment::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.cpp, строка 11 · function

```
void UOptimusEditorGraphNode_Comment::Construct(UOptimusNode_Comment * InCommentNode)
```

AST · строки 11–30

```
14 Вызывает ClearFlags(RF_Transactional)
15 Записывает в NodePosX значение UE::LWC::FloatToIntCastChecked<int32>(InCommentNode->GetGraphPosition().X)
16 Записывает в NodePosY значение UE::LWC::FloatToIntCastChecked<int32>(InCommentNode->GetGraphPosition().Y)
19 Записывает в NodeWidth значение UE::LWC::FloatToIntCastChecked<int32>(InCommentNode->GetSize().X)
20 Записывает в NodeHeight значение UE::LWC::FloatToIntCastChecked<int32>(InCommentNode->GetSize().Y)
21 Записывает в CommentColor значение InCommentNode->CommentColor
22 Записывает в NodeComment значение InCommentNode->Comment
23 Записывает в FontSize значение InCommentNode->FontSize
24 Записывает в bCommentBubbleVisible_InDetailsPanel значение InCommentNode->bBubbleVisible
25 Записывает в bCommentBubbleVisible значение bCommentBubbleVisible_InDetailsPanel
26 Записывает в bCommentBubblePinned значение bCommentBubbleVisible_InDetailsPanel
27 Записывает в bColorCommentBubble значение InCommentNode->bColorBubble
29 Вызывает InCommentNode->GetOnPropertyChanged().BindUObject(this, &UOptimusEditorGraphNode_Comment::OnModelNodePropertyChanged)
```

<a id="sym-60090"></a>

## UOptimusEditorGraphNode_Comment::OnModelNodePropertyChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.cpp, строка 32 · function

```
void UOptimusEditorGraphNode_Comment::OnModelNodePropertyChanged(UOptimusNode_Comment * InCommentNode)
```

AST · строки 32–46

```
34 Вызывает ResizeNode(InCommentNode->GetSize())
36 Записывает в CommentColor значение InCommentNode->CommentColor
37 Если (NodeComment != InCommentNode->Comment)
39   Вызывает OnRenameNode(InCommentNode->Comment)
41 Записывает в FontSize значение InCommentNode->FontSize
42 Записывает в bCommentBubbleVisible_InDetailsPanel значение InCommentNode->bBubbleVisible
43 Записывает в bCommentBubbleVisible значение bCommentBubbleVisible_InDetailsPanel
44 Записывает в bCommentBubblePinned значение bCommentBubbleVisible_InDetailsPanel
45 Записывает в bColorCommentBubble значение InCommentNode->bColorBubble
```

<a id="sym-60091"></a>

## UOptimusEditorGraphNode_Comment::OnPositionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.cpp, строка 48 · function

```
void UOptimusEditorGraphNode_Comment::OnPositionChanged()
```

Передаёт управление OnPositionChangedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает OnPositionChangedDelegate.ExecuteIfBound()
```

<a id="sym-60092"></a>

## UOptimusEditorGraphNode_Comment::ResizeNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.cpp, строка 53 · function

```
void UOptimusEditorGraphNode_Comment::ResizeNode(const FVector2f & NewSize)
```

AST · строки 53–59

```
55 Вызывает Super::ResizeNode(NewSize)
58 Вызывает OnSizeChangedDelegate.ExecuteIfBound()
```

<a id="sym-60093"></a>

## UOptimusEditorGraphNode_Comment::PostPlacedNewNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.cpp, строка 61 · function

```
void UOptimusEditorGraphNode_Comment::PostPlacedNewNode()
```

AST · строки 61–64

```
62 Пустое тело функции.
```

<a id="sym-60094"></a>

## DECLARE_DELEGATE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 11 · prototype

```
DECLARE_DELEGATE(FOptimusCommentNodeSizeChanged)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOptimusCommentNodeSizeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-60095"></a>

## DECLARE_DELEGATE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 12 · prototype

```
DECLARE_DELEGATE(FOptimusCommentNodePositionChanged)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOptimusCommentNodePositionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-60096"></a>

## UOptimusEditorGraphNode_Comment::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 20 · prototype

```
void UOptimusEditorGraphNode_Comment::Construct(UOptimusNode_Comment * InCommentNode)
```

[Разбор связанной реализации](symbols-0061.md#sym-60089)

<a id="sym-60097"></a>

## UOptimusEditorGraphNode_Comment::OnModelNodePropertyChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 21 · prototype

```
void UOptimusEditorGraphNode_Comment::OnModelNodePropertyChanged(UOptimusNode_Comment * InCommentNode)
```

[Разбор связанной реализации](symbols-0061.md#sym-60090)

<a id="sym-60098"></a>

## UOptimusEditorGraphNode_Comment::OnPositionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 23 · prototype

```
void UOptimusEditorGraphNode_Comment::OnPositionChanged()
```

[Разбор связанной реализации](symbols-0061.md#sym-60091)

<a id="sym-60099"></a>

## UOptimusEditorGraphNode_Comment::ResizeNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 25 · prototype

```
void UOptimusEditorGraphNode_Comment::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-0061.md#sym-60092)

<a id="sym-60100"></a>

## UOptimusEditorGraphNode_Comment::PostPlacedNewNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 26 · prototype

```
void UOptimusEditorGraphNode_Comment::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0061.md#sym-60093)

<a id="sym-60101"></a>

## UOptimusEditorGraphNode_Comment::GetOnSizeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 28 · function

```
FOptimusCommentNodeSizeChanged & UOptimusEditorGraphNode_Comment::GetOnSizeChanged()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnSizeChangedDelegate
```

<a id="sym-60102"></a>

## UOptimusEditorGraphNode_Comment::GetOnPositionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphNode_Comment.h, строка 29 · function

```
FOptimusCommentNodePositionChanged & UOptimusEditorGraphNode_Comment::GetOnPositionChanged()
```

Границы Ctags · строки 29–29

```
29 Возвращает OnPositionChangedDelegate
```

<a id="sym-60103"></a>

## FOptimusEditorGraphPinFactory::CreatePin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphPinFactory.cpp, строка 11 · function

```
TSharedPtr<SGraphPin> FOptimusEditorGraphPinFactory::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 11–39

```
13 Если (InPin)
15   Если (const UEdGraphNode* OwningNode = InPin->GetOwningNode())
18     Если (Cast<UOptimusEditorGraph>(OwningNode->GetGraph()) == nullptr)
20       Возвращает nullptr
24   Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
28     Возвращает SNew(SGraphPin, InPin)
32 Объявляет — TSharedPtr<SGraphPin> K2PinWidget = FNodeFactory::CreateK2PinWidget(InPin);
33 Если (K2PinWidget.IsValid())
35   Возвращает K2PinWidget
38 Возвращает nullptr
```

<a id="sym-60104"></a>

## FOptimusEditorGraphPinFactory::CreatePin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphPinFactory.h, строка 13 · prototype

```
TSharedPtr<class SGraphPin> FOptimusEditorGraphPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60103)

Комментарий исходника

```
FGraphPanelPinFactory interface
```

<a id="sym-60105"></a>

## IsValidAdderPinConnection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 37 · function

```
bool IsValidAdderPinConnection(const UEdGraphPin * InPinA,const UEdGraphPin * InPinB,TArray<IOptimusNodeAdderPinProvider::FAdderPinAction> * OutActions=nullptr,FString * OutReason=nullptr)
```

AST · строки 37–86

```
40 Объявляет — const bool bIsPinAAdderPin = OptimusEditor::IsAdderPin(InPinA);
41 Объявляет — const bool bIsPinBAdderPin = OptimusEditor::IsAdderPin(InPinB);
43 Если (bIsPinAAdderPin && bIsPinBAdderPin)
45   Если (OutReason)
47     Записывает в *OutReason значение TEXT("Can't connect adder pin to adder pin")
49   Возвращает false
53 Объявляет — UOptimusNodePin* ModelPinA = OptimusEditor::GetModelPinFromGraphPin(InPinA);
54 Объявляет — UOptimusNodePin* ModelPinB = OptimusEditor::GetModelPinFromGraphPin(InPinB);
55 Объявляет — UOptimusNode* ModelNodeA = OptimusEditor::GetModelNodeFromGraphPin(InPinA);
56 Объявляет — UOptimusNode* ModelNodeB = OptimusEditor::GetModelNodeFromGraphPin(InPinB);
59 Объявляет — EOptimusNodePinDirection NewPinDirection = InPinB->Direction == EGPD_Input? EOptimusNodePinDirection::Input : EOptimusNodePinDirection::Output;
62 Объявляет — UOptimusNode* TargetNode = ModelNodeB;
63 Объявляет — UOptimusNodePin* SourcePin = ModelPinA;
66 Если (bIsPinAAdderPin)
68   Записывает в NewPinDirection значение InPinA->Direction == EGPD_Input? EOptimusNodePinDirection::Input : EOptimusNodePinDirection::Output
71   Записывает в TargetNode значение ModelNodeA
72   Записывает в SourcePin значение ModelPinB
75 Объявляет — const IOptimusNodeAdderPinProvider *AdderPinProvider = Cast<IOptimusNodeAdderPinProvider>(TargetNode);
76 Вызывает check(AdderPinProvider)
78 Если (OutActions)
80   Записывает в *OutActions значение AdderPinProvider->GetAvailableAdderPinActions(SourcePin, NewPinDirection, OutReason)
81   Возвращает OutActions->Num() > 0
84 Объявляет — const TArray<IOptimusNodeAdderPinProvider::FAdderPinAction> Actions = AdderPinProvider->GetAvailableAdderPinActions(SourcePin, NewPinDirection, OutReason);
85 Возвращает Actions.Num() > 0
```

<a id="sym-60106"></a>

## UOptimusEditorGraphSchema::UOptimusEditorGraphSchema

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 88 · function

```
UOptimusEditorGraphSchema::UOptimusEditorGraphSchema()
```

AST · строки 88–91

```
89 Пустое тело функции.
```

<a id="sym-60107"></a>

## UOptimusEditorGraphSchema::GetGraphActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 94 · function

```
void UOptimusEditorGraphSchema::GetGraphActions(FGraphActionListBuilderBase & IoActionBuilder,const UEdGraphPin * InFromPin,const UEdGraph * InGraph) const
```

AST · строки 94–302

```
101 Перебор — for (UClass* Class : UOptimusNode::GetAllNodeClasses())
103   Объявляет — UOptimusNode* Node = Cast<UOptimusNode>(Class->GetDefaultObject());
104   Если (Node == nullptr)
106     Переходит к следующей итерации — continue;
109   Объявляет — const FText NodeName = Node->GetDisplayName();
110   Объявляет — const FText NodeCategory = FText::FromName(Node->GetNodeCategory());
112   Объявляет — TSharedPtr< FOptimusGraphSchemaAction_NewNode> Action( new FOptimusGraphSchemaAction_NewNode( NodeCategory, NodeName, /* Tooltip */{}, 0, /* Keywords */{} ));
119   Записывает в Action->NodeClass значение Class
121   Вызывает IoActionBuilder.AddAction(Action)
125 Перебор — for (FOptimusDataTypeHandle DataTypeHandle: FOptimusDataTypeRegistry::Get().GetAllTypes())
128   Если (DataTypeHandle->CanCreateProperty() && EnumHasAnyFlags(DataTypeHandle->UsageFlags, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::Property))
131     Объявляет — const FText NodeName = FText::Format(LOCTEXT("ConstantValueNode", "{0} Constant"), DataTypeHandle->DisplayName);
132     Объявляет — const FText NodeCategory = FText::FromName(UOptimusNode::CategoryName::Values);
134     Объявляет — TSharedPtr< FOptimusGraphSchemaAction_NewConstantValueNode> Action( new FOptimusGraphSchemaAction_NewConstantValueNode( NodeCategory, NodeName, /* Tooltip */{}, 0, /* Keywords */{} ));
141     Записывает в Action->DataType значение DataTypeHandle
143     Вызывает IoActionBuilder.AddAction(Action)
148 Перебор — for (UClass* Class : UOptimusComputeDataInterface::GetAllComputeDataInterfaceClasses())
150   Объявляет — UOptimusComputeDataInterface* DataInterface = Cast<UOptimusComputeDataInterface>(Class->GetDefaultObject());
151   Если (!ensure(DataInterface != nullptr))
153     Переходит к следующей итерации — continue;
156   Объявляет — const FText NodeName = FText::FromString(DataInterface->GetDisplayName());
158   Объявляет — const FText NodeCategory = FText::FromName(DataInterface->GetCategory());
160   Объявляет — TSharedPtr< FOptimusGraphSchemaAction_NewDataInterfaceNode> Action( new FOptimusGraphSchemaAction_NewDataInterfaceNode( NodeCategory, NodeName, /* Tooltip */{}, 0, /* Keywords */{} ));
167   Записывает в Action->DataInterfaceClass значение Class
169   Вызывает IoActionBuilder.AddAction(Action)
174 Если (const UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InGraph))
176   Если (UOptimusNodeGraph* ModelGraph = Graph->GetModelGraph())
178     Если (UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(ModelGraph->GetCollectionRoot()))
180       Перебор — for (UOptimusFunctionNodeGraph* FunctionNodeGraph : Deformer->GetFunctionGraphs(UOptimusFunctionNodeGraph::AccessSpecifierPrivateName))
182         Объявляет — FOptimusFunctionNodeGraphHeaderWithGuid Header = FunctionNodeGraph->GetHeaderWithGuid();
184         Объявляет — TSharedPtr< FOptimusGraphSchemaAction_NewFunctionReferenceNode> Action( new FOptimusGraphSchemaAction_NewFunctionReferenceNode( FText::FromName(Header.Category), FText::FromName(Header.FunctionName), /* Tooltip */{}, 0, /* Keywords */{} ));
191         Записывает в Action->AssetPath значение Deformer
192         Записывает в Action->FunctionGraphGuid значение Header.FunctionGraphGuid
194         Вызывает IoActionBuilder.AddAction(Action)
203 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
205 Объявляет — TArray<FAssetData> AssetDatas;
208 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UOptimusDeformer::StaticClass()->GetClassPathName(), AssetDatas)
210 Объявляет — auto AddPublicFunctionAction = [&IoActionBuilder](const FAssetData& AssetData, const FOptimusFunctionNodeGraphHeaderWithGuid& Header) { const FText FunctionName = FText::FromName(Header.FunctionName); const FText Category = FText::FromName(Header.Category); TSharedPtr< FOptimusGraphSchemaAction_NewFunctionReferenceNode> Action( new FOptimusGraphSchemaAction_NewFunctionReferenceNode( Category, FunctionName, /* Tooltip */{}, 0, /* Keywords */{} )); Action->AssetPath = AssetData.GetSoftObjectPath(); Action->FunctionGraphGuid = Header.FunctionGraphGuid; IoActionBuilder.AddAction(Action); };
229 Перебор — for (const FAssetData& AssetData : AssetDatas)
231   Объявляет — bool bPublicFunctionImported = false;
234   Объявляет — FString PublicFunctionString = AssetData.GetTagValueRef<FString>(UOptimusDeformer::PublicFunctionsWithGuidAssetTagName);
236   Если (!PublicFunctionString.IsEmpty())
238     Записывает в bPublicFunctionImported значение true
239     Объявляет — FOptimusFunctionNodeGraphHeaderWithGuidArray PublicFunctionHeaderArray;
241     Вызывает FOptimusFunctionNodeGraphHeaderWithGuidArray::StaticStruct()->ImportText(*PublicFunctionString, &PublicFunctionHeaderArray, nullptr, PPF_None, nullptr, {})
243     Перебор — for (const FOptimusFunctionNodeGraphHeaderWithGuid& Header : PublicFunctionHeaderArray.Headers)
245       Вызывает AddPublicFunctionAction(AssetData, Header)
251   Если (!bPublicFunctionImported)
253     Объявляет — FString PublicFunctionString = AssetData.GetTagValueRef<FString>(UOptimusDeformer::PublicFunctionsAssetTagName);
255     Если (!PublicFunctionString.IsEmpty())
257       Записывает в bPublicFunctionImported значение true
258       Объявляет — FOptimusFunctionNodeGraphHeaderArray PublicFunctionHeaderArray;
260       Вызывает FOptimusFunctionNodeGraphHeaderArray::StaticStruct()->ImportText(*PublicFunctionString, &PublicFunctionHeaderArray, nullptr, PPF_None, nullptr, {})
262       Перебор — for (const FOptimusFunctionNodeGraphHeader& Header : PublicFunctionHeaderArray.Headers)
266         Если (UOptimusFunctionNodeGraph* FunctionNodeGraph = Header.GraphPath.LoadSynchronous())
268           Объявляет — FOptimusFunctionNodeGraphHeaderWithGuid HeaderWithGuid = FunctionNodeGraph->GetHeaderWithGuid();
269           Вызывает AddPublicFunctionAction(AssetData, HeaderWithGuid)
281 Объявляет — TSharedPtr< FOptimusGraphSchemaAction_NewLoopTerminalNodes> Action( new FOptimusGraphSchemaAction_NewLoopTerminalNodes( {}, FText::FromName(TEXT("Loop")), /* Tooltip */{}, 0, /* Keywords */{} ));
288 Вызывает IoActionBuilder.AddAction(Action)
293 Объявляет — TSharedPtr< FOptimusGraphSchemaAction_NewCommentNode> Action( new FOptimusGraphSchemaAction_NewCommentNode( {}, FText::FromName(TEXT("Comment")), /* Tooltip */{}, 0, /* Keywords */{} ));
300 Вызывает IoActionBuilder.AddAction(Action)
```

<a id="sym-60108"></a>

## UOptimusEditorGraphSchema::GetGraphActions::__anona9fed4d70102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 211 · function

```
UOptimusEditorGraphSchema::GetGraphActions::__anona9fed4d70102(const FAssetData& AssetData, const FOptimusFunctionNodeGraphHeaderWithGuid& Header)
```

Лямбда AST · строки 211–227

```
210 Захват лямбды — [&IoActionBuilder]
212 Объявляет — const FText FunctionName = FText::FromName(Header.FunctionName);
214 Объявляет — const FText Category = FText::FromName(Header.Category);
216 Объявляет — TSharedPtr< FOptimusGraphSchemaAction_NewFunctionReferenceNode> Action( new FOptimusGraphSchemaAction_NewFunctionReferenceNode( Category, FunctionName, /* Tooltip */{}, 0, /* Keywords */{} ));
223 Записывает в Action->AssetPath значение AssetData.GetSoftObjectPath()
224 Записывает в Action->FunctionGraphGuid значение Header.FunctionGraphGuid
226 Вызывает IoActionBuilder.AddAction(Action)
```

<a id="sym-60109"></a>

## UOptimusEditorGraphSchema::TryCreateConnection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 305 · function

```
bool UOptimusEditorGraphSchema::TryCreateConnection(UEdGraphPin * InPinA,UEdGraphPin * InPinB) const
```

AST · строки 305–410

```
309 Ветка препроцессора — #if WITH_EDITOR
310   Если (GEditor)
312     Вызывает GEditor->CancelTransaction(0)
316 Если (InPinA->Direction == EGPD_Input)
318   Вызывает Swap(InPinA, InPinB)
322 Объявляет — UOptimusNodePin *OutputModelPin = OptimusEditor::GetModelPinFromGraphPin(InPinA);
323 Объявляет — UOptimusNodePin* InputModelPin = OptimusEditor::GetModelPinFromGraphPin(InPinB);
325 Если (OutputModelPin && InputModelPin)
327   Если (!OutputModelPin->CanCannect(InputModelPin))
329     Возвращает false
332   Объявляет — UOptimusNodeGraph *Graph = OutputModelPin->GetOwningNode()->GetOwningGraph();
333   Возвращает Graph->AddLink(OutputModelPin, InputModelPin)
337 Если (OptimusEditor::IsAdderPin(InPinA) || OptimusEditor::IsAdderPin(InPinB))
339   Объявляет — TArray<IOptimusNodeAdderPinProvider::FAdderPinAction> AvailableActions;
340   Объявляет — const bool bCanConnect = IsValidAdderPinConnection(InPinA, InPinB, &AvailableActions);
342   Если (!bCanConnect)
344     Возвращает false
347   Объявляет — UOptimusNode* TargetNode = OptimusEditor::GetModelNodeFromGraphPin(InPinB);
348   Объявляет — UOptimusNodePin* SourcePin = OutputModelPin;
351   Если (OptimusEditor::IsAdderPin(InPinA))
354     Записывает в TargetNode значение OptimusEditor::GetModelNodeFromGraphPin(InPinA)
355     Записывает в SourcePin значение InputModelPin
358   Объявляет — IOptimusNodeAdderPinProvider *AdderPinProvider = Cast<IOptimusNodeAdderPinProvider>(TargetNode);
359   Объявляет — UOptimusNodeGraph *Graph = TargetNode->GetOwningGraph();
361   Если (AvailableActions.Num() == 1)
363     Возвращает Graph->ConnectAdderPin(AdderPinProvider, AvailableActions[0], SourcePin)
366   Объявляет — FMenuBuilder MenuBuilder(true, NULL);
368   Вызывает MenuBuilder.BeginSection(NAME_None, FText::FromString(TEXT("Add Pin To Group")))
370   Перебор — for (const IOptimusNodeAdderPinProvider::FAdderPinAction& Action : AvailableActions)
372     Объявляет — FText EntryName;
374     Если (Action.bCanAutoLink)
376       Записывает в EntryName значение FText::FromString(Action.DisplayName.ToString() + TEXT(" * "))
378     Иначе
380       Записывает в EntryName значение FText::FromName(Action.DisplayName)
383     Вызывает MenuBuilder.AddMenuEntry( EntryName, Action.ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([AdderPinProvider, Graph, Action, SourcePin]() { Graph->ConnectAdderPin(AdderPinProvider, Action, SourcePin); }), FCanExecuteAction() ))
396   Вызывает MenuBuilder.EndSection()
398   Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetUserFocusedWidget(0).ToSharedRef(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu) )
406   Возвращает false
409 Возвращает false
```

<a id="sym-60110"></a>

## UOptimusEditorGraphSchema::TryCreateConnection::__anona9fed4d70202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 389 · function

```
UOptimusEditorGraphSchema::TryCreateConnection::__anona9fed4d70202()
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — [AdderPinProvider, Graph, Action, SourcePin]
390 Вызывает Graph->ConnectAdderPin(AdderPinProvider, Action, SourcePin)
```

<a id="sym-60111"></a>

## UOptimusEditorGraphSchema::CanCreateConnection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 413 · function

```
const FPinConnectionResponse UOptimusEditorGraphSchema::CanCreateConnection(const UEdGraphPin * InPinA,const UEdGraphPin * InPinB) const
```

AST · строки 413–449

```
418 Если (InPinA->Direction == EGPD_Input)
420   Вызывает Swap(InPinA, InPinB)
424 Объявляет — UOptimusNodePin* OutputModelPin = OptimusEditor::GetModelPinFromGraphPin(InPinA);
425 Объявляет — UOptimusNodePin* InputModelPin = OptimusEditor::GetModelPinFromGraphPin(InPinB);
427 Если (InputModelPin && OutputModelPin)
429   Объявляет — FString FailureReason;
430   Объявляет — bool bCanConnect = OutputModelPin->CanCannect(InputModelPin, &FailureReason);
432   Возвращает FPinConnectionResponse( bCanConnect ? CONNECT_RESPONSE_MAKE : CONNECT_RESPONSE_DISALLOW, FText::FromString(FailureReason))
438 Если (OptimusEditor::IsAdderPin(InPinA) || OptimusEditor::IsAdderPin(InPinB))
440   Объявляет — FString FailureReason;
441   Объявляет — const bool bCanConnect = IsValidAdderPinConnection(InPinA, InPinB, nullptr, &FailureReason);
443   Возвращает FPinConnectionResponse( bCanConnect ? CONNECT_RESPONSE_MAKE : CONNECT_RESPONSE_DISALLOW, FText::FromString(FailureReason))
448 Возвращает FPinConnectionResponse( CONNECT_RESPONSE_DISALLOW,FText::GetEmpty())
```

<a id="sym-60112"></a>

## UOptimusEditorGraphSchema::BreakPinLinks

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 452 · function

```
void UOptimusEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 452–468

```
454 Объявляет — UOptimusEditorGraphNode* GraphNode = Cast<UOptimusEditorGraphNode>(TargetPin.GetOwningNode());
455 Объявляет — UOptimusEditorGraph* EditorGraph = Cast<UOptimusEditorGraph>(GraphNode->GetGraph());
457 Если (ensure(EditorGraph))
459   Объявляет — UOptimusNodeGraph* ModelGraph = EditorGraph->GetModelGraph();
461   Объявляет — UOptimusNodePin *TargetModelPin = GraphNode->FindModelPinFromGraphPin(&TargetPin);
463   Если (ensure(TargetModelPin))
465     Вызывает ModelGraph->RemoveAllLinks(TargetModelPin)
```

<a id="sym-60113"></a>

## UOptimusEditorGraphSchema::BreakSinglePinLink

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 471 · function

```
void UOptimusEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 471–474

```
472 Пустое тело функции.
```

<a id="sym-60114"></a>

## UOptimusEditorGraphSchema::CreateConnectionDrawingPolicy

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 477 · function

```
FConnectionDrawingPolicy * UOptimusEditorGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

AST · строки 477–487

```
486 Возвращает new FOptimusEditorGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-60115"></a>

## UOptimusEditorGraphSchema::GetGraphContextActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 490 · function

```
void UOptimusEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & IoContextMenuBuilder) const
```

Передаёт управление GetGraphActions с аргументами IoContextMenuBuilder, IoContextMenuBuilder.FromPin, IoContextMenuBuilder.CurrentGraph. Сам вызов записан как отдельная инструкция.

AST · строки 490–495

```
494 Вызывает GetGraphActions(IoContextMenuBuilder, IoContextMenuBuilder.FromPin, IoContextMenuBuilder.CurrentGraph)
```

<a id="sym-60116"></a>

## UOptimusEditorGraphSchema::SafeDeleteNodeFromGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 498 · function

```
bool UOptimusEditorGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * InGraph,UEdGraphNode * InNode) const
```

AST · строки 498–503

```
500 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InNode->GetGraph());
502 Возвращает Graph->GetModelGraph()->RemoveNode(Graph->FindModelNodeFromGraphNode(InNode))
```

<a id="sym-60117"></a>

## UOptimusEditorGraphSchema::GetGraphDisplayInformation

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 505 · function

```
void UOptimusEditorGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 505–510

```
507 Объявляет — const UOptimusEditorGraph& EditorGraph = static_cast<const UOptimusEditorGraph&>(Graph);
508 Записывает в DisplayInfo.PlainName значение FText::FromString(EditorGraph.GetModelGraph()->GetName())
509 Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
```

<a id="sym-60118"></a>

## UOptimusEditorGraphSchema::GetPinTypeFromDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 513 · function

```
FEdGraphPinType UOptimusEditorGraphSchema::GetPinTypeFromDataType(FOptimusDataTypeHandle InDataType)
```

AST · строки 513–530

```
517 Объявляет — FEdGraphPinType PinType;
519 Если (InDataType.IsValid())
524   Записывает в PinType.PinCategory значение InDataType->TypeCategory
525   Записывает в PinType.PinSubCategory значение InDataType->TypeName
526   Записывает в PinType.PinSubCategoryObject значение InDataType->TypeObject
529 Возвращает PinType
```

<a id="sym-60119"></a>

## UOptimusEditorGraphSchema::GetPinTypeColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 534 · function

```
FLinearColor UOptimusEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & InPinType) const
```

Возвращает результат GetColorFromPinType с аргументами InPinType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–539

```
538 Возвращает GetColorFromPinType(InPinType)
```

<a id="sym-60120"></a>

## UOptimusEditorGraphSchema::GetIconFromPinType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 542 · function

```
const FSlateBrush * UOptimusEditorGraphSchema::GetIconFromPinType(const FEdGraphPinType & InPinType)
```

AST · строки 542–555

```
546 Объявляет — const FSlateBrush* IconBrush = FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"));
547 Объявляет — const UClass *PinObjectClass = Cast<UClass>(InPinType.PinSubCategoryObject.Get());
549 Если (PinObjectClass)
551   Записывает в IconBrush значение FSlateIconFinder::FindIconBrushForClass(PinObjectClass)
554 Возвращает IconBrush
```

<a id="sym-60121"></a>

## UOptimusEditorGraphSchema::GetColorFromPinType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 558 · function

```
FLinearColor UOptimusEditorGraphSchema::GetColorFromPinType(const FEdGraphPinType & InPinType)
```

AST · строки 558–595

```
560 Если (OptimusEditor::IsAdderPinType(InPinType))
562   Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
563   Возвращает Settings->WildcardPinTypeColor
566 Если (InPinType.PinCategory == UOptimusEditorGraphNode::GroupTypeName)
569   Объявляет — FOptimusDataTypeHandle ComponentSourceType = FOptimusDataTypeRegistry::Get().FindType(*UOptimusComponentSourceBinding::StaticClass());
571   Если (ensure(ComponentSourceType->bHasCustomPinColor))
573     Возвращает ComponentSourceType->CustomPinColor
579 Объявляет — FOptimusDataTypeHandle DataType = FOptimusDataTypeRegistry::Get().FindType(InPinType.PinSubCategory);
582 Если (!DataType.IsValid())
584   Возвращает FLinearColor::Black
589 Если (DataType->bHasCustomPinColor)
591   Возвращает DataType->CustomPinColor
594 Возвращает GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(InPinType)
```

<a id="sym-60122"></a>

## UOptimusEditorGraphSchema::GetPinDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 597 · function

```
FText UOptimusEditorGraphSchema::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 597–611

```
599 Если (UOptimusNodePin* ModelPin = OptimusEditor::GetModelPinFromGraphPin(Pin))
601   Если (const IOptimusUnnamedNodePinProvider* UnnamedNodePinProvider = Cast<const IOptimusUnnamedNodePinProvider>(ModelPin->GetOwningNode()))
603     Если (UnnamedNodePinProvider->IsPinNameHidden(ModelPin))
605       Возвращает FText::GetEmpty()
610 Возвращает Super::GetPinDisplayName(Pin)
```

<a id="sym-60123"></a>

## UOptimusEditorGraphSchema::TrySetDefaultValue

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.cpp, строка 614 · function

```
void UOptimusEditorGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified) const
```

AST · строки 614–628

```
620 Объявляет — UOptimusNodePin* ModelPin = OptimusEditor::GetModelPinFromGraphPin(&Pin);
621 Если (ensure(ModelPin))
624   Вызывает GEditor->CancelTransaction(0)
626   Вызывает ModelPin->SetValueFromString(NewDefaultValue)
```

<a id="sym-60124"></a>

## UOptimusEditorGraphSchema::UOptimusEditorGraphSchema

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 24 · prototype

```
UOptimusEditorGraphSchema::UOptimusEditorGraphSchema()
```

[Разбор связанной реализации](symbols-0061.md#sym-60106)

<a id="sym-60125"></a>

## UOptimusEditorGraphSchema::GetGraphActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 26 · prototype

```
void UOptimusEditorGraphSchema::GetGraphActions(FGraphActionListBuilderBase & IoActionBuilder,const UEdGraphPin * InFromPin,const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60107)

<a id="sym-60126"></a>

## UOptimusEditorGraphSchema::GetPinTypeFromDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 32 · prototype

```
FEdGraphPinType UOptimusEditorGraphSchema::GetPinTypeFromDataType(FOptimusDataTypeHandle InDataType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60118)

<a id="sym-60127"></a>

## UOptimusEditorGraphSchema::GetIconFromPinType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 33 · prototype

```
const FSlateBrush * UOptimusEditorGraphSchema::GetIconFromPinType(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60120)

<a id="sym-60128"></a>

## UOptimusEditorGraphSchema::GetColorFromPinType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 34 · prototype

```
FLinearColor UOptimusEditorGraphSchema::GetColorFromPinType(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60121)

<a id="sym-60129"></a>

## UOptimusEditorGraphSchema::GetPinDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 37 · prototype

```
FText UOptimusEditorGraphSchema::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60122)

Комментарий исходника

```
UEdGraphSchema overrides
```

<a id="sym-60130"></a>

## UOptimusEditorGraphSchema::TryCreateConnection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 38 · prototype

```
bool UOptimusEditorGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60109)

<a id="sym-60131"></a>

## UOptimusEditorGraphSchema::CanCreateConnection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 39 · prototype

```
const FPinConnectionResponse UOptimusEditorGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60111)

<a id="sym-60132"></a>

## UOptimusEditorGraphSchema::BreakPinLinks

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 40 · prototype

```
void UOptimusEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60112)

<a id="sym-60133"></a>

## UOptimusEditorGraphSchema::BreakSinglePinLink

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 41 · prototype

```
void UOptimusEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60113)

<a id="sym-60134"></a>

## UOptimusEditorGraphSchema::CreateConnectionDrawingPolicy

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 42 · prototype

```
FConnectionDrawingPolicy * UOptimusEditorGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60114)

<a id="sym-60135"></a>

## UOptimusEditorGraphSchema::GetGraphContextActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 43 · prototype

```
void UOptimusEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & IoContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60115)

<a id="sym-60136"></a>

## UOptimusEditorGraphSchema::SafeDeleteNodeFromGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 44 · prototype

```
bool UOptimusEditorGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60116)

<a id="sym-60137"></a>

## UOptimusEditorGraphSchema::GetGraphDisplayInformation

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 46 · prototype

```
void UOptimusEditorGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60117)

<a id="sym-60138"></a>

## UOptimusEditorGraphSchema::TrySetDefaultValue

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 48 · prototype

```
void UOptimusEditorGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60123)

<a id="sym-60139"></a>

## UOptimusEditorGraphSchema::GetPinTypeColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 50 · prototype

```
FLinearColor UOptimusEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & InPinType) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60119)

<a id="sym-60140"></a>

## UOptimusEditorGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchema.h, строка 53 · function

```
bool UOptimusEditorGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-60141"></a>

## FOptimusGraphSchemaAction_NewNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 22 · function

```
UEdGraphNode * FOptimusGraphSchemaAction_NewNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InFromPin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 22–46

```
29 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InParentGraph);
31 Если (ensure(Graph != nullptr) && ensure(NodeClass != nullptr))
33   Объявляет — UOptimusNode* ModelNode = Graph->GetModelGraph()->AddNode(NodeClass, FDeprecateSlateVector2D(InLocation));
37   Объявляет — UEdGraphNode* GraphNode = Graph->FindGraphNodeFromModelNode(ModelNode);
38   Если (GraphNode && bInSelectNewNode)
40     Вызывает Graph->SelectNodeSet({GraphNode})
42   Возвращает GraphNode
45 Возвращает nullptr
```

<a id="sym-60142"></a>

## FOptimusGraphSchemaAction_NewConstantValueNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 49 · function

```
UEdGraphNode * FOptimusGraphSchemaAction_NewConstantValueNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InFromPin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 49–73

```
56 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InParentGraph);
58 Если (ensure(Graph != nullptr) && ensure(DataType.IsValid()))
60   Объявляет — UOptimusNode* ModelNode = Graph->GetModelGraph()->AddValueNode(DataType, FDeprecateSlateVector2D(InLocation));
64   Объявляет — UEdGraphNode* GraphNode = Graph->FindGraphNodeFromModelNode(ModelNode);
65   Если (GraphNode && bInSelectNewNode)
67     Вызывает Graph->SelectNodeSet({GraphNode})
69   Возвращает GraphNode
72 Возвращает nullptr
```

<a id="sym-60143"></a>

## FOptimusGraphSchemaAction_NewDataInterfaceNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 76 · function

```
UEdGraphNode * FOptimusGraphSchemaAction_NewDataInterfaceNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InFromPin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 76–100

```
83 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InParentGraph);
85 Если (ensure(Graph != nullptr) && ensure(DataInterfaceClass != nullptr))
87   Объявляет — UOptimusNode* ModelNode = Graph->GetModelGraph()->AddDataInterfaceNode(DataInterfaceClass, FDeprecateSlateVector2D(InLocation));
91   Объявляет — UEdGraphNode* GraphNode = Graph->FindGraphNodeFromModelNode(ModelNode);
92   Если (GraphNode && bInSelectNewNode)
94     Вызывает Graph->SelectNodeSet({GraphNode})
96   Возвращает GraphNode
99 Возвращает nullptr
```

<a id="sym-60144"></a>

## FOptimusGraphSchemaAction_NewLoopTerminalNodes::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 102 · function

```
UEdGraphNode * FOptimusGraphSchemaAction_NewLoopTerminalNodes::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bInSelectNewNode)
```

AST · строки 102–123

```
105 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InParentGraph);
107 Если (ensure(Graph != nullptr))
109   Объявляет — TArray<UOptimusNode*> Nodes = Graph->GetModelGraph()->AddLoopTerminalNodes(FDeprecateSlateVector2D(Location));
111   Если (ensure(Nodes.Num() == 2))
113     Объявляет — UEdGraphNode* GraphNode = Graph->FindGraphNodeFromModelNode(Nodes[0]);
114     Если (GraphNode && bInSelectNewNode)
116       Вызывает Graph->SelectNodeSet({GraphNode})
118     Возвращает GraphNode
122 Возвращает nullptr
```

<a id="sym-60145"></a>

## FOptimusGraphSchemaAction_NewCommentNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 125 · function

```
UEdGraphNode * FOptimusGraphSchemaAction_NewCommentNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bInSelectNewNode)
```

AST · строки 125–143

```
128 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InParentGraph);
130 Если (ensure(Graph != nullptr))
132   Объявляет — UOptimusNode* ModelNode = OptimusEditor::CreateCommentNode(Graph, FDeprecateSlateVector2D(Location));
134   Объявляет — UEdGraphNode* GraphNode = Graph->FindGraphNodeFromModelNode(ModelNode);
135   Если (GraphNode && bInSelectNewNode)
137     Вызывает Graph->SelectNodeSet({GraphNode})
139   Возвращает GraphNode
142 Возвращает nullptr
```

<a id="sym-60146"></a>

## FOptimusGraphSchemaAction_NewFunctionReferenceNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 145 · function

```
UEdGraphNode * FOptimusGraphSchemaAction_NewFunctionReferenceNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InFromPin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 145–171

```
147 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(InParentGraph);
149 Если (ensure(Graph != nullptr))
151   Если (UOptimusDeformer* Deformer = AssetPath.LoadSynchronous())
153     Если (UOptimusFunctionNodeGraph* FunctionGraph = Deformer->FindFunctionByGuid(FunctionGraphGuid))
155       Объявляет — UOptimusNode* ModelNode = Graph->GetModelGraph()->AddFunctionReferenceNode(FunctionGraph, FDeprecateSlateVector2D(InLocation));
159       Объявляет — UEdGraphNode* GraphNode = Graph->FindGraphNodeFromModelNode(ModelNode);
160       Если (GraphNode && bInSelectNewNode)
162         Вызывает Graph->SelectNodeSet({GraphNode})
164       Возвращает GraphNode
170 Возвращает nullptr
```

<a id="sym-60147"></a>

## GetGraphTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 174 · function

```
FText GetGraphTooltip(UOptimusNodeGraph * InGraph)
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FText::GetEmpty()
```

<a id="sym-60148"></a>

## FOptimusSchemaAction_Graph::FOptimusSchemaAction_Graph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 180 · function

```
FOptimusSchemaAction_Graph::FOptimusSchemaAction_Graph(UOptimusNodeGraph * InGraph,const FText & InCategory)
```

AST · строки 180–194

```
182 Инициализирует — : FEdGraphSchemaAction( InCategory, FText::FromString(InGraph->GetName()), GetGraphTooltip(InGraph), 0, FText(), int32(EOptimusSchemaItemGroup::Graphs) ), GraphType(InGraph->GetGraphType())
193 Записывает в GraphPath значение InGraph->GetCollectionPath()
```

<a id="sym-60149"></a>

## FOptimusSchemaAction_Binding::FOptimusSchemaAction_Binding

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 197 · function

```
FOptimusSchemaAction_Binding::FOptimusSchemaAction_Binding(UOptimusComponentSourceBinding * InBinding)
```

AST · строки 197–211

```
199 Инициализирует — : FEdGraphSchemaAction( FText::GetEmpty(), FText::FromString(InBinding->GetName()), FText::GetEmpty(), 0, FText(), int32(EOptimusSchemaItemGroup::Bindings) )
210 Записывает в BindingName значение InBinding->GetFName()
```

<a id="sym-60150"></a>

## FOptimusSchemaAction_Resource::FOptimusSchemaAction_Resource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 214 · function

```
FOptimusSchemaAction_Resource::FOptimusSchemaAction_Resource(UOptimusResourceDescription * InResource)
```

AST · строки 214–227

```
216 Инициализирует — : FEdGraphSchemaAction( FText::GetEmpty(), FText::FromString(InResource->GetName()), FText::GetEmpty(), 0, FText(), int32(EOptimusSchemaItemGroup::Resources) )
226 Записывает в ResourceName значение InResource->GetFName()
```

<a id="sym-60151"></a>

## FOptimusSchemaAction_Variable::FOptimusSchemaAction_Variable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.cpp, строка 230 · function

```
FOptimusSchemaAction_Variable::FOptimusSchemaAction_Variable(UOptimusVariableDescription * InVariable)
```

AST · строки 230–242

```
232 Инициализирует — : FEdGraphSchemaAction( FText::GetEmpty(), FText::FromString(InVariable->GetName()), FText::GetEmpty(), 0, FText(), int32(EOptimusSchemaItemGroup::Variables))
241 Записывает в VariableName значение InVariable->GetFName()
```

<a id="sym-60152"></a>

## FOptimusGraphSchemaAction_NewNode::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 47 · function

```
FName FOptimusGraphSchemaAction_NewNode::StaticGetTypeId()
```

AST · строки 47–47

```
47 Объявляет — static FName Type("FOptimusDeformerGraphSchemaAction_NewNode");
47 Возвращает Type
```

<a id="sym-60153"></a>

## FOptimusGraphSchemaAction_NewNode::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 48 · function

```
FName FOptimusGraphSchemaAction_NewNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает StaticGetTypeId()
```

<a id="sym-60154"></a>

## FOptimusGraphSchemaAction_NewNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 51 · prototype

```
UEdGraphNode * FOptimusGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0061.md#sym-60141)

Комментарий исходника

```
FEdGraphSchemaAction overrides
```

<a id="sym-60155"></a>

## FOptimusGraphSchemaAction_NewConstantValueNode::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 66 · function

```
FName FOptimusGraphSchemaAction_NewConstantValueNode::StaticGetTypeId()
```

AST · строки 66–66

```
66 Объявляет — static FName Type("FOptimusGraphSchemaAction_NewConstantValueNode");
66 Возвращает Type
```

<a id="sym-60156"></a>

## FOptimusGraphSchemaAction_NewConstantValueNode::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 67 · function

```
FName FOptimusGraphSchemaAction_NewConstantValueNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает StaticGetTypeId()
```

<a id="sym-60157"></a>

## FOptimusGraphSchemaAction_NewConstantValueNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 70 · prototype

```
UEdGraphNode * FOptimusGraphSchemaAction_NewConstantValueNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0061.md#sym-60142)

Комментарий исходника

```
FEdGraphSchemaAction overrides
```

<a id="sym-60158"></a>

## FOptimusGraphSchemaAction_NewDataInterfaceNode::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 85 · function

```
FName FOptimusGraphSchemaAction_NewDataInterfaceNode::StaticGetTypeId()
```

AST · строки 85–85

```
85 Объявляет — static FName Type("FOptimusGraphSchemaAction_NewDataInterfaceNode");
85 Возвращает Type
```

<a id="sym-60159"></a>

## FOptimusGraphSchemaAction_NewDataInterfaceNode::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 86 · function

```
FName FOptimusGraphSchemaAction_NewDataInterfaceNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает StaticGetTypeId()
```

<a id="sym-60160"></a>

## FOptimusGraphSchemaAction_NewDataInterfaceNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 89 · prototype

```
UEdGraphNode * FOptimusGraphSchemaAction_NewDataInterfaceNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0061.md#sym-60143)

Комментарий исходника

```
FEdGraphSchemaAction overrides
```

<a id="sym-60161"></a>

## FOptimusGraphSchemaAction_NewLoopTerminalNodes::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 101 · function

```
FName FOptimusGraphSchemaAction_NewLoopTerminalNodes::StaticGetTypeId()
```

AST · строки 101–101

```
101 Объявляет — static FName Type("FOptimusGraphSchemaAction_LoopTerminal");
101 Возвращает Type
```

<a id="sym-60162"></a>

## FOptimusGraphSchemaAction_NewLoopTerminalNodes::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 102 · function

```
FName FOptimusGraphSchemaAction_NewLoopTerminalNodes::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает StaticGetTypeId()
```

<a id="sym-60163"></a>

## FOptimusGraphSchemaAction_NewLoopTerminalNodes::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 105 · prototype

```
UEdGraphNode * FOptimusGraphSchemaAction_NewLoopTerminalNodes::PerformAction(class UEdGraph * InParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0061.md#sym-60144)

Комментарий исходника

```
FEdGraphSchemaAction overrides
```

<a id="sym-60164"></a>

## FOptimusGraphSchemaAction_NewCommentNode::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 116 · function

```
FName FOptimusGraphSchemaAction_NewCommentNode::StaticGetTypeId()
```

AST · строки 116–116

```
116 Объявляет — static FName Type("FOptimusGraphSchemaAction_CommentNode");
116 Возвращает Type
```

<a id="sym-60165"></a>

## FOptimusGraphSchemaAction_NewCommentNode::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 117 · function

```
FName FOptimusGraphSchemaAction_NewCommentNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает StaticGetTypeId()
```

<a id="sym-60166"></a>

## FOptimusGraphSchemaAction_NewCommentNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 121 · prototype

```
UEdGraphNode * FOptimusGraphSchemaAction_NewCommentNode::PerformAction(class UEdGraph * InParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0061.md#sym-60145)

<a id="sym-60167"></a>

## FOptimusGraphSchemaAction_NewFunctionReferenceNode::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 137 · function

```
FName FOptimusGraphSchemaAction_NewFunctionReferenceNode::StaticGetTypeId()
```

AST · строки 137–137

```
137 Объявляет — static FName Type("FOptimusGraphSchemaAction_NewFunctionReferenceNode");
137 Возвращает Type
```

<a id="sym-60168"></a>

## FOptimusGraphSchemaAction_NewFunctionReferenceNode::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 138 · function

```
FName FOptimusGraphSchemaAction_NewFunctionReferenceNode::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает StaticGetTypeId()
```

<a id="sym-60169"></a>

## FOptimusGraphSchemaAction_NewFunctionReferenceNode::PerformAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 141 · prototype

```
UEdGraphNode * FOptimusGraphSchemaAction_NewFunctionReferenceNode::PerformAction(class UEdGraph * InParentGraph,UEdGraphPin * InFromPin,const FVector2f & InLocation,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0061.md#sym-60146)

Комментарий исходника

```
FEdGraphSchemaAction overrides
```

<a id="sym-60170"></a>

## FOptimusSchemaAction_Graph::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 151 · function

```
FName FOptimusSchemaAction_Graph::StaticGetTypeId()
```

AST · строки 151–155

```
153 Объявляет — static FName Type("FOptimusSchemaAction_Graph");
154 Возвращает Type
```

<a id="sym-60171"></a>

## FOptimusSchemaAction_Graph::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 156 · function

```
FName FOptimusSchemaAction_Graph::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает StaticGetTypeId()
```

<a id="sym-60172"></a>

## FOptimusSchemaAction_Graph::FOptimusSchemaAction_Graph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 162 · prototype

```
FOptimusSchemaAction_Graph::FOptimusSchemaAction_Graph()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-60173"></a>

## FOptimusSchemaAction_Graph::FOptimusSchemaAction_Graph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 164 · prototype

```
FOptimusSchemaAction_Graph::FOptimusSchemaAction_Graph(UOptimusNodeGraph * InGraph,const FText & InCategory=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0061.md#sym-60148)

<a id="sym-60174"></a>

## FOptimusSchemaAction_Graph::IsParentable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 169 · function

```
bool FOptimusSchemaAction_Graph::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-60175"></a>

## FOptimusSchemaAction_Binding::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 179 · function

```
FName FOptimusSchemaAction_Binding::StaticGetTypeId()
```

AST · строки 179–183

```
181 Объявляет — static FName Type("FOptimusSchemaAction_Binding");
182 Возвращает Type
```

<a id="sym-60176"></a>

## FOptimusSchemaAction_Binding::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 184 · function

```
FName FOptimusSchemaAction_Binding::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает StaticGetTypeId()
```

<a id="sym-60177"></a>

## FOptimusSchemaAction_Binding::FOptimusSchemaAction_Binding

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 188 · prototype

```
FOptimusSchemaAction_Binding::FOptimusSchemaAction_Binding()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-60178"></a>

## FOptimusSchemaAction_Binding::FOptimusSchemaAction_Binding

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 190 · prototype

```
FOptimusSchemaAction_Binding::FOptimusSchemaAction_Binding(UOptimusComponentSourceBinding * InBinding)
```

[Разбор связанной реализации](symbols-0061.md#sym-60149)

<a id="sym-60179"></a>

## FOptimusSchemaAction_Binding::IsParentable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 192 · function

```
bool FOptimusSchemaAction_Binding::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-60180"></a>

## FOptimusSchemaAction_Resource::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 202 · function

```
FName FOptimusSchemaAction_Resource::StaticGetTypeId()
```

AST · строки 202–206

```
204 Объявляет — static FName Type("FOptimusSchemaAction_Resource");
205 Возвращает Type
```

<a id="sym-60181"></a>

## FOptimusSchemaAction_Resource::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 207 · function

```
FName FOptimusSchemaAction_Resource::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–207

```
207 Возвращает StaticGetTypeId()
```

<a id="sym-60182"></a>

## FOptimusSchemaAction_Resource::FOptimusSchemaAction_Resource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 211 · prototype

```
FOptimusSchemaAction_Resource::FOptimusSchemaAction_Resource()
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-60183"></a>

## FOptimusSchemaAction_Resource::FOptimusSchemaAction_Resource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 213 · prototype

```
FOptimusSchemaAction_Resource::FOptimusSchemaAction_Resource(UOptimusResourceDescription * InResource)
```

[Разбор связанной реализации](symbols-0061.md#sym-60150)

<a id="sym-60184"></a>

## FOptimusSchemaAction_Resource::IsParentable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 216 · function

```
bool FOptimusSchemaAction_Resource::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 216–216

```
216 Возвращает false
```

<a id="sym-60185"></a>

## FOptimusSchemaAction_Variable::StaticGetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 226 · function

```
FName FOptimusSchemaAction_Variable::StaticGetTypeId()
```

AST · строки 226–230

```
228 Объявляет — static FName Type("FOptimusSchemaAction_Variable");
229 Возвращает Type
```

<a id="sym-60186"></a>

## FOptimusSchemaAction_Variable::GetTypeId

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 231 · function

```
FName FOptimusSchemaAction_Variable::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает StaticGetTypeId()
```

<a id="sym-60187"></a>

## FOptimusSchemaAction_Variable::FOptimusSchemaAction_Variable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 235 · prototype

```
FOptimusSchemaAction_Variable::FOptimusSchemaAction_Variable()
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-60188"></a>

## FOptimusSchemaAction_Variable::FOptimusSchemaAction_Variable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 237 · prototype

```
FOptimusSchemaAction_Variable::FOptimusSchemaAction_Variable(UOptimusVariableDescription * InVariable)
```

[Разбор связанной реализации](symbols-0061.md#sym-60151)

<a id="sym-60189"></a>

## FOptimusSchemaAction_Variable::IsParentable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorGraphSchemaActions.h, строка 240 · function

```
bool FOptimusSchemaAction_Variable::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–240

```
240 Возвращает false
```

<a id="sym-60190"></a>

## OptimusEditor::GetModelNodeFromGraphPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 15 · function

```
UOptimusNode * OptimusEditor::GetModelNodeFromGraphPin(const UEdGraphPin * InGraphPin)
```

AST · строки 15–18

```
17 Возвращает FindModelNodeFromGraphNode(InGraphPin->GetOwningNode())
```

<a id="sym-60191"></a>

## OptimusEditor::GetModelPinFromGraphPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 20 · function

```
UOptimusNodePin * OptimusEditor::GetModelPinFromGraphPin(const UEdGraphPin * InGraphPin)
```

AST · строки 20–30

```
22 Объявляет — const UOptimusNode* ModelNode = GetModelNodeFromGraphPin(InGraphPin);
24 Если (ensure(ModelNode))
26   Возвращает ModelNode->FindPin(InGraphPin->GetName())
29 Возвращает nullptr
```

<a id="sym-60192"></a>

## OptimusEditor::FindModelNodeFromGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 32 · function

```
UOptimusNode * OptimusEditor::FindModelNodeFromGraphNode(const UEdGraphNode * InGraphNode)
```

AST · строки 32–46

```
34 Если (!InGraphNode)
36   Возвращает nullptr
39 Объявляет — UOptimusEditorGraph* EditorGraph = Cast<UOptimusEditorGraph>(InGraphNode->GetGraph());
40 Если (!ensure(EditorGraph))
42   Возвращает nullptr
45 Возвращает EditorGraph->FindModelNodeFromGraphNode(InGraphNode)
```

<a id="sym-60193"></a>

## OptimusEditor::GetAdderPinName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 48 · function

```
FName OptimusEditor::GetAdderPinName(EEdGraphPinDirection InDirection)
```

AST · строки 48–51

```
50 Возвращает InDirection == EGPD_Input ? TEXT("_AdderPinInput") : TEXT("_AdderPinOutput")
```

<a id="sym-60194"></a>

## OptimusEditor::GetAdderPinFriendlyName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 53 · function

```
FText OptimusEditor::GetAdderPinFriendlyName(EEdGraphPinDirection InDirection)
```

AST · строки 53–56

```
55 Возвращает InDirection == EGPD_Input ? FText::FromString(TEXT("New Input")) : FText::FromString(TEXT("New Output"))
```

<a id="sym-60195"></a>

## OptimusEditor::GetAdderPinCategoryName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 58 · function

```
FName OptimusEditor::GetAdderPinCategoryName()
```

Возвращает результат TEXT с аргументами "OptimusAdderPin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TEXT("OptimusAdderPin")
```

<a id="sym-60196"></a>

## OptimusEditor::IsAdderPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 63 · function

```
bool OptimusEditor::IsAdderPin(const UEdGraphPin * InGraphPin)
```

AST · строки 63–71

```
65 Если (InGraphPin->PinType.PinCategory == GetAdderPinCategoryName())
67   Возвращает true
70 Возвращает false
```

<a id="sym-60197"></a>

## OptimusEditor::IsAdderPinType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 73 · function

```
bool OptimusEditor::IsAdderPinType(const FEdGraphPinType & InPinType)
```

AST · строки 73–80

```
75 Если (InPinType.PinCategory == GetAdderPinCategoryName())
77   Возвращает true
79 Возвращает false
```

<a id="sym-60198"></a>

## OptimusEditor::CreateCommentNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.cpp, строка 82 · function

```
UOptimusNode * OptimusEditor::CreateCommentNode(UOptimusEditorGraph * InEditorGraph,const FVector2D & InPosition)
```

AST · строки 82–94

```
84 Объявляет — const FVector2D DefaultSize(400, 100);
85 Объявляет — FSlateRect Rect;
86 Если (!InEditorGraph->GetBoundsForSelectedNodes(Rect))
88   Записывает в Rect значение FSlateRect(InPosition.X, InPosition.Y, InPosition.X+DefaultSize.X, InPosition.Y+DefaultSize.Y)
91 Объявляет — const UGraphEditorSettings* GraphEditorSettings = GetDefault<UGraphEditorSettings>();
92 Объявляет — constexpr bool bCreatedFromUI = true;
93 Возвращает InEditorGraph->GetModelGraph()->AddCommentNode(Rect.GetTopLeft(), Rect.GetSize(), GraphEditorSettings->DefaultCommentNodeTitleColor, bCreatedFromUI)
```

<a id="sym-60199"></a>

## OptimusEditor::GetModelNodeFromGraphPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 16 · prototype

```
UOptimusNode * OptimusEditor::GetModelNodeFromGraphPin(const UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60190)

<a id="sym-60200"></a>

## OptimusEditor::GetModelPinFromGraphPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 18 · prototype

```
UOptimusNodePin * OptimusEditor::GetModelPinFromGraphPin(const UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60191)

<a id="sym-60201"></a>

## OptimusEditor::FindModelNodeFromGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 20 · prototype

```
UOptimusNode * OptimusEditor::FindModelNodeFromGraphNode(const UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0061.md#sym-60192)

<a id="sym-60202"></a>

## OptimusEditor::GetAdderPinName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 22 · prototype

```
FName OptimusEditor::GetAdderPinName(EEdGraphPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0061.md#sym-60193)

<a id="sym-60203"></a>

## OptimusEditor::GetAdderPinFriendlyName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 24 · prototype

```
FText OptimusEditor::GetAdderPinFriendlyName(EEdGraphPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0061.md#sym-60194)

<a id="sym-60204"></a>

## OptimusEditor::GetAdderPinCategoryName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 26 · prototype

```
FName OptimusEditor::GetAdderPinCategoryName()
```

[Разбор связанной реализации](symbols-0061.md#sym-60195)

<a id="sym-60205"></a>

## OptimusEditor::IsAdderPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 28 · prototype

```
bool OptimusEditor::IsAdderPin(const UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60196)

<a id="sym-60206"></a>

## OptimusEditor::IsAdderPinType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 30 · prototype

```
bool OptimusEditor::IsAdderPinType(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60197)

<a id="sym-60207"></a>

## OptimusEditor::CreateCommentNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorHelpers.h, строка 32 · prototype

```
UOptimusNode * OptimusEditor::CreateCommentNode(UOptimusEditorGraph * InGraph,const FVector2D & InPosition)
```

[Разбор связанной реализации](symbols-0061.md#sym-60198)

<a id="sym-60208"></a>

## FOptimusEditorMode::FOptimusEditorMode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorMode.cpp, строка 16 · function

```
FOptimusEditorMode::FOptimusEditorMode(TSharedRef<FOptimusEditor> InEditorApp)
```

AST · строки 16–46

```
16 Инициализирует — : FApplicationMode(ModeId), EditorPtr(InEditorApp)
20 Вызывает TabFactories.RegisterFactory(MakeShared<FOptimusEditorNodePaletteTabSummoner>(InEditorApp))
21 Вызывает TabFactories.RegisterFactory(MakeShared<FOptimusEditorExplorerTabSummoner>(InEditorApp))
22 Вызывает TabFactories.RegisterFactory(MakeShared<FOptimusEditorGraphTabSummoner>(InEditorApp))
23 Вызывает TabFactories.RegisterFactory(MakeShared<FOptimusEditorFindTabSummoner>(InEditorApp))
24 Вызывает TabFactories.RegisterFactory(MakeShared<FOptimusEditorCompilerOutputTabSummoner>(InEditorApp))
25 Вызывает TabFactories.RegisterFactory(MakeShared<FOptimusEditorShaderTextEditorTabSummoner>(InEditorApp))
27 Объявляет — TSharedRef<FWorkflowCentricApplication> WorkflowCentricApp = StaticCastSharedRef<FWorkflowCentricApplication>(InEditorApp);
29 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
30 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateDetailsTabFactory(InEditorApp, FOnDetailsCreated::CreateSP(&InEditorApp.Get(), &FOptimusEditor::HandleDetailsCreated)))
32 Объявляет — FPersonaViewportArgs ViewportArgs(InEditorApp->GetPersonaToolkit()->GetPreviewScene());
33 Записывает в ViewportArgs.ContextName значение TEXT("OptimusEditor.Viewport")
34 Записывает в ViewportArgs.bShowStats значение true
35 Записывает в ViewportArgs.bShowPlaySpeedMenu значение false
36 Записывает в ViewportArgs.bShowTimeline значение true
37 Записывает в ViewportArgs.bShowTurnTable значение false
38 Записывает в ViewportArgs.bAlwaysShowTransformToolbar значение true
39 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(InEditorApp, &FOptimusEditor::HandleViewportCreated)
41 Вызывает PersonaModule.RegisterPersonaViewportTabFactories(TabFactories, InEditorApp, ViewportArgs)
43 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InEditorApp, InEditorApp->GetPersonaToolkit()->GetPreviewScene()))
45 Записывает в TabLayout значение CreatePaneLayout()
```

<a id="sym-60209"></a>

## FOptimusEditorMode::CreatePaneLayout

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorMode.cpp, строка 48 · function

```
TSharedRef<FTabManager::FLayout> FOptimusEditorMode::CreatePaneLayout()
```

AST · строки 48–119

```
69 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("Standalone_OptimusEditor_Layout_v07") ->AddArea( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split( // - Main work area FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split( // -- Preview + palette FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.3f) ->Split( // --- Preview widget FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(TEXT("Viewport"), ETabState::OpenedTab) ) ->Split( // --- Node palette FTabManager::NewStack() ->AddTab(FOptimusEditorNodePaletteTabSummoner::TabId, ETabState::OpenedTab) ->AddTab(FOptimusEditorExplorerTabSummoner::TabId, ETabState::OpenedTab) ->SetForegroundTab(FOptimusEditorNodePaletteTabSummoner::TabId) ) ) ->Split( // -- Graph + output FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.8f) ->Split( // --- Graph FTabManager::NewStack()->SetSizeCoefficient(0.8f) ->SetHideTabWell(true) ->AddTab(FOptimusEditorGraphTabSummoner::TabId, ETabState::OpenedTab) ) ->Split( // --- Output FTabManager::NewStack()->SetSizeCoefficient(0.2f) ->AddTab(FOptimusEditorCompilerOutputTabSummoner::TabId, ETabState::OpenedTab) ->AddTab(FOptimusEditorFindTabSummoner::TabId, ETabState::OpenedTab) ->SetForegroundTab(FOptimusEditorCompilerOutputTabSummoner::TabId) ) ) ->Split( // -- Details + Shader Text Editor FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.2f) ->Split( // --- Details FTabManager::NewStack() ->AddTab(FPersonaTabs::DetailsID, ETabState::OpenedTab) ->AddTab(FPersonaTabs::AdvancedPreviewSceneSettingsID, ETabState::OpenedTab) ->SetForegroundTab(FPersonaTabs::DetailsID) ) ->Split( // --- Shader Text Editor FTabManager::NewStack() ->AddTab(FOptimusEditorShaderTextEditorTabSummoner::TabId, ETabState::ClosedTab) ) ) ) );
118 Возвращает Layout
```

<a id="sym-60210"></a>

## FOptimusEditorMode::RegisterTabFactories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorMode.cpp, строка 122 · function

```
void FOptimusEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 122–132

```
124 Объявляет — TSharedPtr<FWorkflowCentricApplication> HostingApp = EditorPtr.Pin();
126 Если (HostingApp)
130   Вызывает HostingApp->PushTabFactories(TabFactories)
```

<a id="sym-60211"></a>

## FOptimusEditorMode::FOptimusEditorMode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorMode.h, строка 17 · prototype

```
FOptimusEditorMode::FOptimusEditorMode(TSharedRef<FOptimusEditor> InEditorApp)
```

[Разбор связанной реализации](symbols-0061.md#sym-60208)

<a id="sym-60212"></a>

## FOptimusEditorMode::RegisterTabFactories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorMode.h, строка 20 · prototype

```
void FOptimusEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0061.md#sym-60210)

Комментарий исходника

```
FApplicationMode overrides
```

<a id="sym-60213"></a>

## FOptimusEditorMode::CreatePaneLayout

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorMode.h, строка 23 · prototype

```
TSharedRef<FTabManager::FLayout> FOptimusEditorMode::CreatePaneLayout()
```

[Разбор связанной реализации](symbols-0061.md#sym-60209)

<a id="sym-60214"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 42 · prototype

```
DEFINE_LOG_CATEGORY(LogOptimusEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-60215"></a>

## FOptimusEditorModule::FOptimusEditorModule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 44 · function

```
FOptimusEditorModule::FOptimusEditorModule()
```

AST · строки 44–47

```
44 Инициализирует — : Clipboard(MakeShared<FOptimusEditorClipboard>())
46 Пустое тело функции.
```

<a id="sym-60216"></a>

## FOptimusEditorModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 49 · function

```
void FOptimusEditorModule::StartupModule()
```

AST · строки 49–74

```
51 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
53 Объявляет — TSharedRef<IAssetTypeActions> OptimusDeformerAssetAction = MakeShared<FOptimusDeformerAssetActions>();
54 Вызывает AssetTools.RegisterAssetTypeActions(OptimusDeformerAssetAction)
55 Вызывает RegisteredAssetTypeActions.Add(OptimusDeformerAssetAction)
57 Объявляет — TSharedRef<IAssetTypeActions> OptimusSourceAssetAction = MakeShared<FOptimusSourceAssetActions>();
58 Вызывает AssetTools.RegisterAssetTypeActions(OptimusSourceAssetAction)
59 Вызывает RegisteredAssetTypeActions.Add(OptimusSourceAssetAction)
61 Вызывает FOptimusEditorCommands::Register()
62 Вызывает FOptimusEditorGraphCommands::Register()
63 Вызывает FOptimusEditorGraphExplorerCommands::Register()
64 Вызывает FOptimusShaderTextEditorDocumentTextBoxCommands::Register()
65 Вызывает FOptimusEditorStyle::Register()
67 Записывает в GraphNodeFactory значение MakeShared<FOptimusEditorGraphNodeFactory>()
68 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(GraphNodeFactory)
70 Записывает в GraphPinFactory значение MakeShared<FOptimusEditorGraphPinFactory>()
71 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPinFactory)
73 Вызывает RegisterPropertyCustomizations()
```

<a id="sym-60217"></a>

## FOptimusEditorModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 76 · function

```
void FOptimusEditorModule::ShutdownModule()
```

AST · строки 76–97

```
78 Вызывает UnregisterPropertyCustomizations()
80 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPinFactory)
81 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(GraphNodeFactory)
83 Вызывает FOptimusEditorStyle::Unregister()
84 Вызывает FOptimusEditorGraphExplorerCommands::Unregister()
85 Вызывает FOptimusEditorGraphCommands::Unregister()
86 Вызывает FOptimusEditorCommands::Unregister()
88 Если (FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools"))
90   Объявляет — IAssetTools& AssetTools = AssetToolsModule->Get();
92   Перебор — for (const TSharedRef<IAssetTypeActions>& Action : RegisteredAssetTypeActions)
94     Вызывает AssetTools.UnregisterAssetTypeActions(Action)
```

<a id="sym-60218"></a>

## FOptimusEditorModule::CreateEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 99 · function

```
TSharedRef<IOptimusEditor> FOptimusEditorModule::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UOptimusDeformer * DeformerObject)
```

AST · строки 99–104

```
101 Объявляет — TSharedRef<FOptimusEditor> OptimusEditor = MakeShared<FOptimusEditor>();
102 Вызывает OptimusEditor->Construct(Mode, InitToolkitHost, DeformerObject)
103 Возвращает OptimusEditor
```

<a id="sym-60219"></a>

## FOptimusEditorModule::GetClipboard

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 106 · function

```
FOptimusEditorClipboard & FOptimusEditorModule::GetClipboard() const
```

Возвращает результат Clipboard.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–109

```
108 Возвращает Clipboard.Get()
```

<a id="sym-60220"></a>

## FOptimusEditorModule::PreChange

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 111 · function

```
void FOptimusEditorModule::PreChange(const UUserDefinedStruct * Changed,FStructureEditorUtils::EStructureEditorChangeInfo ChangedType)
```

AST · строки 111–152

```
119 Объявляет — UUserDefinedStruct* StructureToReinstance = (UUserDefinedStruct*)Changed;
121 Вызывает FUserDefinedStructureCompilerUtils::ReplaceStructWithTempDuplicateByPredicate( StructureToReinstance, [](FStructProperty* InStructProperty){ return Cast<UOptimusValueContainerGeneratorClass>(InStructProperty->GetOwnerClass()) != nullptr; }, [](UStruct*){})
126 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
127 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
130 Объявляет — TArray<FAssetIdentifier> Referencers;
131 Вызывает AssetRegistry.GetReferencers(Changed->GetPackage()->GetFName(), Referencers)
132 Перебор — for (const FAssetIdentifier& Identifier : Referencers)
134   Объявляет — TArray<FAssetData> Assets;
135   Вызывает AssetRegistry.GetAssetsByPackageName(Identifier.PackageName, Assets)
137   Перебор — for (const FAssetData& Asset : Assets)
140     Если (Asset.IsInstanceOf(UOptimusDeformer::StaticClass()))
143       Если (UOptimusDeformer* DeformerAsset = Cast<UOptimusDeformer>(Asset.FastGetAsset(false)))
145         Вызывает DeformerAsset->SetAllInstancesCanbeActive(false)
151 Операция — UserDefinedStructsPendingPostChange++
```

<a id="sym-60221"></a>

## FOptimusEditorModule::PreChange::__anon1185313a0102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 123 · function

```
FOptimusEditorModule::PreChange::__anon1185313a0102(FStructProperty* InStructProperty)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Возвращает Cast<UOptimusValueContainerGeneratorClass>(InStructProperty->GetOwnerClass()) != nullptr
```

<a id="sym-60222"></a>

## FOptimusEditorModule::PreChange::__anon1185313a0202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 124 · function

```
FOptimusEditorModule::PreChange::__anon1185313a0202(UStruct*)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Пустое тело функции.
```

<a id="sym-60223"></a>

## FOptimusEditorModule::PostChange

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 154 · function

```
void FOptimusEditorModule::PostChange(const UUserDefinedStruct * Changed,FStructureEditorUtils::EStructureEditorChangeInfo ChangedType)
```

AST · строки 154–189

```
157 Вызывает FOptimusDataTypeRegistry::Get().RefreshStructType(const_cast<UUserDefinedStruct*>(Changed))
159 Операция — UserDefinedStructsPendingPostChange--
162 Если (UserDefinedStructsPendingPostChange == 0)
164   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
165   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
168   Объявляет — TArray<FAssetIdentifier> Referencers;
169   Вызывает AssetRegistry.GetReferencers(Changed->GetPackage()->GetFName(), Referencers)
170   Перебор — for (const FAssetIdentifier& Identifier : Referencers)
172     Объявляет — TArray<FAssetData> Assets;
173     Вызывает AssetRegistry.GetAssetsByPackageName(Identifier.PackageName, Assets)
175     Перебор — for (const FAssetData& Asset : Assets)
177       Если (Asset.IsInstanceOf(UOptimusDeformer::StaticClass()))
180         Если (UOptimusDeformer* DeformerAsset = Cast<UOptimusDeformer>(Asset.FastGetAsset(false)))
182           Вызывает DeformerAsset->Compile()
183           Вызывает DeformerAsset->SetAllInstancesCanbeActive(true)
```

<a id="sym-60224"></a>

## FOptimusEditorModule::RegisterPropertyCustomizations

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 191 · function

```
void FOptimusEditorModule::RegisterPropertyCustomizations()
```

AST · строки 191–227

```
193 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
195 Объявляет — auto RegisterPropertyCustomization = [&](FName InStructName, auto InCustomizationFactory) { PropertyModule.RegisterCustomPropertyTypeLayout( InStructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(InCustomizationFactory) ); CustomizedProperties.Add(InStructName); };
204 Вызывает RegisterPropertyCustomization(FOptimusDataTypeRef::StaticStruct()->GetFName(), &FOptimusDataTypeRefCustomization::MakeInstance)
205 Вызывает RegisterPropertyCustomization(FOptimusExecutionDomain::StaticStruct()->GetFName(), &FOptimusExecutionDomainCustomization::MakeInstance)
206 Вызывает RegisterPropertyCustomization(FOptimusDataDomain::StaticStruct()->GetFName(), &FOptimusDataDomainCustomization::MakeInstance)
207 Вызывает RegisterPropertyCustomization(FOptimusShaderText::StaticStruct()->GetFName(), &FOptimusShaderTextCustomization::MakeInstance)
208 Вызывает RegisterPropertyCustomization(FOptimusParameterBinding::StaticStruct()->GetFName(), &FOptimusParameterBindingCustomization::MakeInstance)
209 Вызывает RegisterPropertyCustomization(FOptimusParameterBindingArray::StaticStruct()->GetFName(), &FOptimusParameterBindingArrayCustomization::MakeInstance)
210 Вызывает RegisterPropertyCustomization(FOptimusValueContainerStruct::StaticStruct()->GetFName(), &FOptimusValueContainerStructCustomization::MakeInstance)
211 Вызывает RegisterPropertyCustomization(FOptimusValidatedName::StaticStruct()->GetFName(), &FOptimusValidatedNameCustomization::MakeInstance)
212 Вызывает RegisterPropertyCustomization(FOptimusDeformerInstanceComponentBinding::StaticStruct()->GetFName(), &FOptimusDeformerInstanceComponentBindingCustomization::MakeInstance)
214 Объявляет — auto RegisterDetailCustomization = [&](FName InStructName, auto InCustomizationFactory) { PropertyModule.RegisterCustomClassLayout( InStructName, FOnGetDetailCustomizationInstance::CreateStatic(InCustomizationFactory) ); CustomizedClasses.Add(InStructName); };
223 Вызывает RegisterDetailCustomization(UOptimusSource::StaticClass()->GetFName(), &FOptimusSourceDetailsCustomization::MakeInstance)
224 Вызывает RegisterDetailCustomization(UOptimusComponentSourceBinding::StaticClass()->GetFName(), &FOptimusComponentSourceBindingDetailsCustomization::MakeInstance)
225 Вызывает RegisterDetailCustomization(UOptimusResourceDescription::StaticClass()->GetFName(), &FOptimusResourceDescriptionDetailsCustomization::MakeInstance)
226 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-60225"></a>

## FOptimusEditorModule::RegisterPropertyCustomizations::__anon1185313a0302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 196 · function

```
FOptimusEditorModule::RegisterPropertyCustomizations::__anon1185313a0302(FName InStructName, auto InCustomizationFactory)
```

Лямбда AST · строки 196–202

```
195 Захват лямбды — [&]
197 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( InStructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(InCustomizationFactory) )
201 Вызывает CustomizedProperties.Add(InStructName)
```

<a id="sym-60226"></a>

## FOptimusEditorModule::RegisterPropertyCustomizations::__anon1185313a0402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 215 · function

```
FOptimusEditorModule::RegisterPropertyCustomizations::__anon1185313a0402(FName InStructName, auto InCustomizationFactory)
```

Лямбда AST · строки 215–221

```
214 Захват лямбды — [&]
216 Вызывает PropertyModule.RegisterCustomClassLayout( InStructName, FOnGetDetailCustomizationInstance::CreateStatic(InCustomizationFactory) )
220 Вызывает CustomizedClasses.Add(InStructName)
```

<a id="sym-60227"></a>

## FOptimusEditorModule::UnregisterPropertyCustomizations

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.cpp, строка 229 · function

```
void FOptimusEditorModule::UnregisterPropertyCustomizations()
```

AST · строки 229–243

```
231 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
233   Перебор — for (const FName& PropertyName: CustomizedProperties)
235     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(PropertyName)
237   Перебор — for (const FName& ClassName : CustomizedClasses)
239     Вызывает PropertyModule->UnregisterCustomClassLayout(ClassName)
241   Вызывает PropertyModule->NotifyCustomizationModuleChanged()
```

<a id="sym-60228"></a>

## FOptimusEditorModule::FOptimusEditorModule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 15 · prototype

```
FOptimusEditorModule::FOptimusEditorModule()
```

[Разбор связанной реализации](symbols-0061.md#sym-60215)

<a id="sym-60229"></a>

## FOptimusEditorModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 18 · prototype

```
void FOptimusEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0061.md#sym-60216)

Комментарий исходника

```
IModuleInterface implementations
```

<a id="sym-60230"></a>

## FOptimusEditorModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 19 · prototype

```
void FOptimusEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0061.md#sym-60217)

<a id="sym-60231"></a>

## FOptimusEditorModule::CreateEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 22 · prototype

```
TSharedRef<IOptimusEditor> FOptimusEditorModule::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UOptimusDeformer * DeformerObject)
```

[Разбор связанной реализации](symbols-0061.md#sym-60218)

Комментарий исходника

```
IOptimusEditorModule implementations
```

<a id="sym-60232"></a>

## FOptimusEditorModule::GetClipboard

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 28 · prototype

```
FOptimusEditorClipboard & FOptimusEditorModule::GetClipboard() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60219)

<a id="sym-60233"></a>

## FOptimusEditorModule::PreChange

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 31 · prototype

```
void FOptimusEditorModule::PreChange(const UUserDefinedStruct * Changed,FStructureEditorUtils::EStructureEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60220)

Комментарий исходника

```
FStructureEditorUtils::INotifyOnStructChanged overrides to react to user defined struct member changes
```

<a id="sym-60234"></a>

## FOptimusEditorModule::PostChange

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 32 · prototype

```
void FOptimusEditorModule::PostChange(const UUserDefinedStruct * Changed,FStructureEditorUtils::EStructureEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60223)

<a id="sym-60235"></a>

## FOptimusEditorModule::RegisterPropertyCustomizations

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 35 · prototype

```
void FOptimusEditorModule::RegisterPropertyCustomizations()
```

[Разбор связанной реализации](symbols-0061.md#sym-60224)

<a id="sym-60236"></a>

## FOptimusEditorModule::UnregisterPropertyCustomizations

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorModule.h, строка 36 · prototype

```
void FOptimusEditorModule::UnregisterPropertyCustomizations()
```

[Разбор связанной реализации](symbols-0061.md#sym-60227)

<a id="sym-60237"></a>

## FOptimusEditorStyle::FOptimusEditorStyle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.cpp, строка 15 · function

```
FOptimusEditorStyle::FOptimusEditorStyle()
```

AST · строки 15–150

```
15 Инициализирует — : FSlateStyleSet("OptimusEditorStyle")
18 Объявляет — static const FVector2D IconSize10x10(10.0f, 10.0f);
19 Объявляет — static const FVector2D IconSize16x12(16.0f, 12.0f);
20 Объявляет — static const FVector2D IconSize16x16(16.0f, 16.0f);
21 Объявляет — static const FVector2D IconSize20x20(20.0f, 20.0f);
22 Объявляет — static const FVector2D IconSize64x64(64.0f, 64.0f);
24 Объявляет — static const FSlateColor DefaultForeground(FLinearColor(0.72f, 0.72f, 0.72f, 1.f));
26 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
27 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Animation/DeformerGraph/Resources"))
31 Вызывает Set("ClassIcon.OptimusDeformer", new IMAGE_BRUSH_SVG("Icons/DeformerGraph_16", IconSize16x16, DefaultForeground))
32 Вызывает Set("ClassThumbnail.OptimusDeformer", new IMAGE_BRUSH_SVG("Icons/DeformerGraph_64", IconSize64x64, DefaultForeground))
37 Объявляет — const FSlateFontInfo Consolas10 = FCoreStyle::GetDefaultFontStyle("Mono", 9);
39 Объявляет — const FTextBlockStyle NormalText = FTextBlockStyle() .SetFont(Consolas10) .SetColorAndOpacity(FLinearColor::White) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetSelectedBackgroundColor(FLinearColor::Blue) .SetHighlightColor(FLinearColor::Yellow) .SetHighlightShape(BOX_BRUSH("Images/TextBlockHighlightShape", FMargin(3.f / 8.f)));
48 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
49 Объявляет — const FTextBlockStyle ErrorText = FTextBlockStyle(NormalText) .SetUnderlineBrush(IMAGE_BRUSH("Images/White", Icon8x8, FLinearColor::Red, ESlateBrushTileType::Both)) .SetColorAndOpacity(FLinearColor::Red);
53 Вызывает Set("TextEditor.NormalText", NormalText)
55 Вызывает Set("SyntaxHighlight.HLSL.Normal", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor::White))
56 Вызывает Set("SyntaxHighlight.HLSL.Operator", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xffcfcfcf))))
57 Вызывает Set("SyntaxHighlight.HLSL.Keyword", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xff006ab4))))
58 Вызывает Set("SyntaxHighlight.HLSL.String", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xffdfd706))))
59 Вызывает Set("SyntaxHighlight.HLSL.Number", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xff6db3a8))))
60 Вызывает Set("SyntaxHighlight.HLSL.Comment", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xff57a64a))))
61 Вызывает Set("SyntaxHighlight.HLSL.PreProcessorKeyword", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xffcfcfcf))))
63 Вызывает Set("SyntaxHighlight.HLSL.Error", ErrorText)
65 Вызывает Set("TextEditor.Border", new BOX_BRUSH("Images/TextEditorBorder", FMargin(4.0f/16.0f), FLinearColor(0.02f,0.02f,0.02f,1)))
67 Объявляет — const FEditableTextBoxStyle EditableTextBoxStyle = FEditableTextBoxStyle() .SetTextStyle(NormalText) .SetBackgroundImageNormal( FSlateNoResource() ) .SetBackgroundImageHovered( FSlateNoResource() ) .SetBackgroundImageFocused( FSlateNoResource() ) .SetBackgroundImageReadOnly( FSlateNoResource() );
74 Вызывает Set("TextEditor.EditableTextBox", EditableTextBoxStyle)
76 Объявляет — FSearchBoxStyle SearchBoxStyle = FCoreStyle::Get().GetWidgetStyle<FSearchBoxStyle>("SearchBox");
77 Вызывает SearchBoxStyle.SetLeftAlignGlassImageAndClearButton(true)
78 Вызывает SearchBoxStyle.SetLeftAlignSearchResultButtons(false)
79 Вызывает Set("TextEditor.SearchBoxStyle", SearchBoxStyle)
85 Вызывает Set("Toolbar.CompileStatus.Background", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Background", IconSize20x20))
90 Вызывает Set("Toolbar.CompileStatus.Overlay.Modified", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Unknown_Badge", IconSize20x20, FStyleColors::AccentYellow))
91 Вызывает Set("Toolbar.CompileStatus.Overlay.Warning", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Warning_Badge", IconSize20x20, FStyleColors::Warning))
92 Вызывает Set("Toolbar.CompileStatus.Overlay.Good", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Good_Badge", IconSize20x20, FStyleColors::AccentGreen))
93 Вызывает Set("Toolbar.CompileStatus.Overlay.Error", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Fail_Badge", IconSize20x20, FStyleColors::Error))
98 Вызывает Set("GraphType.Setup", new IMAGE_BRUSH_SVG("Icons/Graph_Setup", IconSize16x16, DefaultForeground))
99 Вызывает Set("GraphType.Trigger", new IMAGE_BRUSH_SVG("Icons/Graph_Trigger", IconSize16x16, DefaultForeground))
100 Вызывает Set("GraphType.Update", new IMAGE_BRUSH_SVG("Icons/Graph_Update", IconSize16x16, DefaultForeground))
101 Вызывает Set("GraphType.SubGraph", new IMAGE_BRUSH_SVG("Icons/Graph_SubGraph", IconSize16x16, DefaultForeground))
106 Объявляет — FTextBlockStyle NormalText = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
107 Вызывает Set( "Node.PinLabel", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 9 ) ) .SetColorAndOpacity( FLinearColor(218.0f/255.0f,218.0f/255.0f,218.0f/255.0f) ) .SetShadowOffset( FVector2D::ZeroVector ) .SetShadowColorAndOpacity( FLinearColor(0.8f,0.8f,0.8f, 0.5) ) )
113 Вызывает Set( "Node.GroupLabel", FTextBlockStyle(GetWidgetStyle<FTextBlockStyle>("Node.PinLabel")) .SetFont( DEFAULT_FONT( "Bold", 9 ) ) )
117 Вызывает Set( "Node.ToolTipLabel", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Bold", 9 )) .SetColorAndOpacity(FLinearColor::Black) )
121 Вызывает Set( "Node.ToolTipContent", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 9)) .SetColorAndOpacity(FLinearColor::Black) )
127 Объявляет — const FTableViewStyle NodePinTreeViewStyle = FTableViewStyle();
128 Вызывает Set("Node.PinTreeView", NodePinTreeViewStyle)
130 Вызывает Set("Node.Pin.Resource_Connected", new IMAGE_BRUSH_SVG("Icons/Resource_Pin_Connected", IconSize16x12, DefaultForeground))
131 Вызывает Set("Node.Pin.Resource_Disconnected", new IMAGE_BRUSH_SVG("Icons/Resource_Pin_Disconnected", IconSize16x12, DefaultForeground))
133 Вызывает Set("Node.Pin.Value_Connected", new IMAGE_BRUSH_SVG("Icons/Value_Pin_Connected", IconSize16x12, DefaultForeground))
134 Вызывает Set("Node.Pin.Value_Disconnected", new IMAGE_BRUSH_SVG("Icons/Value_Pin_Disconnected", IconSize16x12, DefaultForeground))
136 Вызывает Set("Node.Pin.Grouping", new IMAGE_BRUSH_SVG("Icons/Grouping_Pin", IconSize16x12, DefaultForeground))
138 Вызывает Set("Node.PinTree.Arrow_Collapsed_Left", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Collapsed_Left", IconSize10x10, DefaultForeground))
139 Вызывает Set("Node.PinTree.Arrow_Collapsed_Hovered_Left", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Collapsed_Hovered_Left", IconSize10x10, DefaultForeground))
141 Вызывает Set("Node.PinTree.Arrow_Expanded_Left", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Expanded_Left", IconSize10x10, DefaultForeground))
142 Вызывает Set("Node.PinTree.Arrow_Expanded_Hovered_Left", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Expanded_Hovered_Left", IconSize10x10, DefaultForeground))
144 Вызывает Set("Node.PinTree.Arrow_Collapsed_Right", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Collapsed_Right", IconSize10x10, DefaultForeground))
145 Вызывает Set("Node.PinTree.Arrow_Collapsed_Hovered_Right", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Collapsed_Hovered_Right", IconSize10x10, DefaultForeground))
147 Вызывает Set("Node.PinTree.Arrow_Expanded_Right", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Expanded_Right", IconSize10x10, DefaultForeground))
148 Вызывает Set("Node.PinTree.Arrow_Expanded_Hovered_Right", new IMAGE_BRUSH_SVG("Icons/TreeArrow_Expanded_Hovered_Right", IconSize10x10, DefaultForeground))
```

<a id="sym-60238"></a>

## FOptimusEditorStyle::Register

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.cpp, строка 152 · function

```
void FOptimusEditorStyle::Register()
```

AST · строки 152–155

```
154 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-60239"></a>

## FOptimusEditorStyle::Unregister

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.cpp, строка 158 · function

```
void FOptimusEditorStyle::Unregister()
```

AST · строки 158–161

```
160 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-60240"></a>

## FOptimusEditorStyle::Get

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.cpp, строка 164 · function

```
FOptimusEditorStyle & FOptimusEditorStyle::Get()
```

Границы Ctags · строки 164–168

```
166 Объявляет — static FOptimusEditorStyle Instance;
167 Возвращает Instance
```

<a id="sym-60241"></a>

## FOptimusEditorStyle::Get

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.h, строка 12 · prototype

```
FOptimusEditorStyle & FOptimusEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0061.md#sym-60240)

<a id="sym-60242"></a>

## FOptimusEditorStyle::Register

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.h, строка 17 · prototype

```
void FOptimusEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0061.md#sym-60238)

<a id="sym-60243"></a>

## FOptimusEditorStyle::Unregister

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.h, строка 18 · prototype

```
void FOptimusEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0061.md#sym-60239)

<a id="sym-60244"></a>

## FOptimusEditorStyle::FOptimusEditorStyle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorStyle.h, строка 21 · prototype

```
FOptimusEditorStyle::FOptimusEditorStyle()
```

[Разбор связанной реализации](symbols-0061.md#sym-60237)

<a id="sym-60245"></a>

## FOptimusEditorNodePaletteTabSummoner::FOptimusEditorNodePaletteTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 26 · function

```
FOptimusEditorNodePaletteTabSummoner::FOptimusEditorNodePaletteTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

AST · строки 26–39

```
28 Инициализирует — : FWorkflowTabFactory(TabId, InEditorApp), EditorPtr(InEditorApp)
32 Записывает в TabLabel значение LOCTEXT("NodePaletteTab_TabLabel", "Palette")
33 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette")
35 Записывает в bIsSingleton значение true
37 Записывает в ViewMenuDescription значение LOCTEXT("NodePaletteTab_MenuLabel", "Node Palette")
38 Записывает в ViewMenuTooltip значение LOCTEXT("NodePaletteTab_MenuLabel_Tooltip", "Show the Node Palette tab")
```

<a id="sym-60246"></a>

## FOptimusEditorNodePaletteTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 42 · function

```
TSharedRef<SWidget> FOptimusEditorNodePaletteTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 42–45

```
44 Возвращает SNew(SOptimusNodePalette, EditorPtr.Pin())
```

<a id="sym-60247"></a>

## FOptimusEditorExplorerTabSummoner::FOptimusEditorExplorerTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 49 · function

```
FOptimusEditorExplorerTabSummoner::FOptimusEditorExplorerTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

AST · строки 49–62

```
51 Инициализирует — : FWorkflowTabFactory(TabId, InEditorApp), EditorPtr(InEditorApp)
55 Записывает в TabLabel значение LOCTEXT("NodeExplorerTab_TabLabel", "Explorer")
56 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.BlueprintCore")
58 Записывает в bIsSingleton значение true
60 Записывает в ViewMenuDescription значение LOCTEXT("NodeExplorerTab_MenuLabel", "Graph Explorer")
61 Записывает в ViewMenuTooltip значение LOCTEXT("NodeExplorerTab_MenuLabel_Tooltip", "Show the Graph Explorer tab")
```

<a id="sym-60248"></a>

## FOptimusEditorExplorerTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 65 · function

```
TSharedRef<SWidget> FOptimusEditorExplorerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 65–70

```
69 Возвращает SNew(SOptimusEditorGraphExplorer, EditorPtr.Pin())
```

<a id="sym-60249"></a>

## FOptimusEditorGraphTabSummoner::FOptimusEditorGraphTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 73 · function

```
FOptimusEditorGraphTabSummoner::FOptimusEditorGraphTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

AST · строки 73–86

```
75 Инициализирует — : FWorkflowTabFactory(TabId, InEditorApp), EditorPtr(InEditorApp)
79 Записывает в TabLabel значение LOCTEXT("NodeGraphTab_TabLabel", "Graph")
80 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")
82 Записывает в bIsSingleton значение false
84 Записывает в ViewMenuDescription значение LOCTEXT("NodeGraphTab_MenuLabel", "Node Graph")
85 Записывает в ViewMenuTooltip значение LOCTEXT("NodeGraphTab_MenuLabel_Tooltip", "Show the Node Graph tab")
```

<a id="sym-60250"></a>

## FOptimusEditorGraphTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 89 · function

```
TSharedRef<SWidget> FOptimusEditorGraphTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 89–96

```
93 Объявляет — TSharedRef<SWidget> Test = EditorPtr.Pin()->GetGraphEditorWidget().ToSharedRef();
95 Возвращает EditorPtr.Pin()->GetGraphEditorWidget().ToSharedRef()
```

<a id="sym-60251"></a>

## FOptimusEditorFindTabSummoner::FOptimusEditorFindTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 99 · function

```
FOptimusEditorFindTabSummoner::FOptimusEditorFindTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

AST · строки 99–112

```
101 Инициализирует — : FWorkflowTabFactory(TabId, InEditorApp), EditorPtr(InEditorApp)
105 Записывает в TabLabel значение LOCTEXT("FindTab_TabLabel", "Find")
106 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults")
108 Записывает в bIsSingleton значение false
110 Записывает в ViewMenuDescription значение LOCTEXT("FindTab_MenuLabel", "Find")
111 Записывает в ViewMenuTooltip значение LOCTEXT("FindTab_MenuLabel_Tooltip", "Search contents of the Graph")
```

<a id="sym-60252"></a>

## FOptimusEditorFindTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 115 · function

```
TSharedRef<SWidget> FOptimusEditorFindTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 115–120

```
119 Возвращает EditorPtr.Pin()->GetFindResultsWidget().ToSharedRef()
```

<a id="sym-60253"></a>

## FOptimusEditorCompilerOutputTabSummoner::FOptimusEditorCompilerOutputTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 123 · function

```
FOptimusEditorCompilerOutputTabSummoner::FOptimusEditorCompilerOutputTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

AST · строки 123–136

```
125 Инициализирует — : FWorkflowTabFactory(TabId, InEditorApp), EditorPtr(InEditorApp)
129 Записывает в TabLabel значение LOCTEXT("NodeCompilerOutputTab_TabLabel", "Compiler Output")
130 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer")
132 Записывает в bIsSingleton значение false
134 Записывает в ViewMenuDescription значение LOCTEXT("NodeCompilerOutputTab_MenuLabel", "Compiler Output")
135 Записывает в ViewMenuTooltip значение LOCTEXT("NodeCompilerOutputTab_MenuLabel_Tooltip", "Show the Compiler Output tab")
```

<a id="sym-60254"></a>

## FOptimusEditorCompilerOutputTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 139 · function

```
TSharedRef<SWidget> FOptimusEditorCompilerOutputTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 139–144

```
142 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
143 Возвращает MessageLogModule.CreateLogListingWidget(EditorPtr.Pin()->GetMessageLog())
```

<a id="sym-60255"></a>

## FOptimusEditorShaderTextEditorTabSummoner::FOptimusEditorShaderTextEditorTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 147 · function

```
FOptimusEditorShaderTextEditorTabSummoner::FOptimusEditorShaderTextEditorTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

AST · строки 147–158

```
149 Инициализирует — : FWorkflowTabFactory(TabId, InEditorApp), EditorPtr(InEditorApp)
153 Записывает в TabLabel значение LOCTEXT("ShaderTextEditorTab_TabLabel", "Shader Text Editor")
154 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.TextEditor")
156 Записывает в ViewMenuDescription значение LOCTEXT("ShaderTextEditorTab_MenuLabel", "Shader Text Editor")
157 Записывает в ViewMenuTooltip значение LOCTEXT("ShaderTextEditorTab_MenuLabel_Tooltip", "Show the Shader Text Editor Tab")
```

<a id="sym-60256"></a>

## FOptimusEditorShaderTextEditorTabSummoner::OnSpawnTab

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.cpp, строка 161 · function

```
TSharedRef<SDockTab> FOptimusEditorShaderTextEditorTabSummoner::OnSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

AST · строки 161–170

```
164 Объявляет — TSharedRef<SDockTab> ShaderTextEditorTab = FWorkflowTabFactory::OnSpawnTab(SpawnArgs, WeakTabManager);
166 Объявляет — const TSharedRef<SOptimusShaderTextEditor> ShaderTextEditorWidget = SNew(SOptimusShaderTextEditor, EditorPtr.Pin(), ShaderTextEditorTab);
167 Вызывает ShaderTextEditorTab->SetContent(ShaderTextEditorWidget)
169 Возвращает ShaderTextEditorTab
```

<a id="sym-60257"></a>

## FOptimusEditorNodePaletteTabSummoner::FOptimusEditorNodePaletteTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 14 · prototype

```
FOptimusEditorNodePaletteTabSummoner::FOptimusEditorNodePaletteTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

[Разбор связанной реализации](symbols-0061.md#sym-60245)

<a id="sym-60258"></a>

## FOptimusEditorNodePaletteTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 16 · prototype

```
TSharedRef<SWidget> FOptimusEditorNodePaletteTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60246)

<a id="sym-60259"></a>

## FOptimusEditorExplorerTabSummoner::FOptimusEditorExplorerTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 28 · prototype

```
FOptimusEditorExplorerTabSummoner::FOptimusEditorExplorerTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

[Разбор связанной реализации](symbols-0061.md#sym-60247)

<a id="sym-60260"></a>

## FOptimusEditorExplorerTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 30 · prototype

```
TSharedRef<SWidget> FOptimusEditorExplorerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60248)

<a id="sym-60261"></a>

## FOptimusEditorGraphTabSummoner::FOptimusEditorGraphTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 42 · prototype

```
FOptimusEditorGraphTabSummoner::FOptimusEditorGraphTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

[Разбор связанной реализации](symbols-0061.md#sym-60249)

<a id="sym-60262"></a>

## FOptimusEditorGraphTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 44 · prototype

```
TSharedRef<SWidget> FOptimusEditorGraphTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60250)

<a id="sym-60263"></a>

## FOptimusEditorFindTabSummoner::FOptimusEditorFindTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 56 · prototype

```
FOptimusEditorFindTabSummoner::FOptimusEditorFindTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

[Разбор связанной реализации](symbols-0061.md#sym-60251)

<a id="sym-60264"></a>

## FOptimusEditorFindTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 58 · prototype

```
TSharedRef<SWidget> FOptimusEditorFindTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60252)

<a id="sym-60265"></a>

## FOptimusEditorCompilerOutputTabSummoner::FOptimusEditorCompilerOutputTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 71 · prototype

```
FOptimusEditorCompilerOutputTabSummoner::FOptimusEditorCompilerOutputTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

[Разбор связанной реализации](symbols-0061.md#sym-60253)

<a id="sym-60266"></a>

## FOptimusEditorCompilerOutputTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 73 · prototype

```
TSharedRef<SWidget> FOptimusEditorCompilerOutputTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60254)

<a id="sym-60267"></a>

## FOptimusEditorShaderTextEditorTabSummoner::FOptimusEditorShaderTextEditorTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 86 · prototype

```
FOptimusEditorShaderTextEditorTabSummoner::FOptimusEditorShaderTextEditorTabSummoner(TSharedRef<FOptimusEditor> InEditorApp)
```

[Разбор связанной реализации](symbols-0061.md#sym-60255)

<a id="sym-60268"></a>

## FOptimusEditorShaderTextEditorTabSummoner::OnSpawnTab

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusEditorTabSummoners.h, строка 89 · prototype

```
TSharedRef<SDockTab> FOptimusEditorShaderTextEditorTabSummoner::OnSpawnTab(const FSpawnTabArgs & SpawnArgs,TWeakPtr<FTabManager> WeakTabManager) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60256)

Комментарий исходника

```
Callback function for spawning the tab
```

<a id="sym-60269"></a>

## FOptimusHLSLSyntaxHighlighter::Create

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.cpp, строка 10 · function

```
TSharedRef<FOptimusHLSLSyntaxHighlighter> FOptimusHLSLSyntaxHighlighter::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 10–13

```
12 Возвращает MakeShareable(new FOptimusHLSLSyntaxHighlighter(CreateTokenizer(), InSyntaxTextStyle))
```

<a id="sym-60270"></a>

## FOptimusHLSLSyntaxHighlighter::SetCompilerMessages

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.cpp, строка 15 · function

```
void FOptimusHLSLSyntaxHighlighter::SetCompilerMessages(const TArray<FOptimusCompilerDiagnostic> & InCompilerMessages)
```

AST · строки 15–24

```
17 Вызывает CompilerMessages.Reset()
19 Перебор — for (const FOptimusCompilerDiagnostic& Message: InCompilerMessages)
21   Вызывает CompilerMessages.Add(Message.Line - 1, Message)
23 Вызывает MakeDirty()
```

<a id="sym-60271"></a>

## FOptimusHLSLSyntaxHighlighter::FOptimusHLSLSyntaxHighlighter

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.cpp, строка 27 · function

```
FOptimusHLSLSyntaxHighlighter::FOptimusHLSLSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 27–30

```
27 Инициализирует — : FHLSLSyntaxHighlighterMarshaller(MoveTemp(InTokenizer), InSyntaxTextStyle)
29 Пустое тело функции.
```

<a id="sym-60272"></a>

## FOptimusHLSLSyntaxHighlighter::ParseTokens

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.cpp, строка 32 · function

```
void FOptimusHLSLSyntaxHighlighter::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

AST · строки 32–38

```
34 Вызывает LineHighlightsToAdd.Empty()
35 Вызывает FHLSLSyntaxHighlighterMarshaller::ParseTokens(SourceString, TargetTextLayout, TokenizedLines)
37 Вызывает TargetTextLayout.SetLineHighlights(LineHighlightsToAdd)
```

<a id="sym-60273"></a>

## FOptimusHLSLSyntaxHighlighter::ProcessTokenizedLine

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.cpp, строка 40 · function

```
FTextLayout::FNewLineData FOptimusHLSLSyntaxHighlighter::ProcessTokenizedLine(const ISyntaxTokenizer::FTokenizedLine & TokenizedLine,const int32 & LineNumber,const FString & SourceString,EParseState & CurrentParseState)
```

AST · строки 40–68

```
42 Объявляет — FTextLayout::FNewLineData LineData = FHLSLSyntaxHighlighterMarshaller::ProcessTokenizedLine(TokenizedLine, LineNumber, SourceString, CurrentParseState);
44 Объявляет — FTextBlockStyle ErrorTextStyle = SyntaxTextStyle.ErrorTextStyle;
45 Объявляет — TSharedPtr<FSlateTextUnderlineLineHighlighter> UnderlineLineHighlighter = FSlateTextUnderlineLineHighlighter::Create(ErrorTextStyle.UnderlineBrush, ErrorTextStyle.Font, ErrorTextStyle.ColorAndOpacity, ErrorTextStyle.ShadowOffset, ErrorTextStyle.ShadowColorAndOpacity);
47 Объявляет — TArray<const FOptimusCompilerDiagnostic *> Diagnostics;
48 Вызывает CompilerMessages.MultiFindPointer(LineNumber, Diagnostics)
50 Перебор — for (const FOptimusCompilerDiagnostic *Diagnostic: Diagnostics)
53   Объявляет — FTextRange UnderlineRange(Diagnostic->ColumnStart - 1, Diagnostic->ColumnEnd);
56   Перебор — for (TSharedRef< IRun > Run: LineData.Runs)
58     Объявляет — FTextRange ChoppedRange(Run->GetTextRange().Intersect(UnderlineRange));
60     Если (!ChoppedRange.IsEmpty())
62       Вызывает LineHighlightsToAdd.Add(FTextLineHighlight(LineNumber, UnderlineRange, FSlateTextUnderlineLineHighlighter::DefaultZIndex, UnderlineLineHighlighter.ToSharedRef()))
67 Возвращает LineData
```

<a id="sym-60274"></a>

## FOptimusHLSLSyntaxHighlighter::GetSyntaxTextStyle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.cpp, строка 70 · function

```
FOptimusHLSLSyntaxHighlighter::FSyntaxTextStyle FOptimusHLSLSyntaxHighlighter::GetSyntaxTextStyle()
```

AST · строки 70–80

```
72 Возвращает FSyntaxTextStyle( FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Normal"), FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Operator"), FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Keyword"), FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.String"), FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Number"), FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Comment"), FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.PreProcessorKeyword"), FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.HLSL.Error"))
```

<a id="sym-60275"></a>

## FOptimusHLSLSyntaxHighlighter::Create

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.h, строка 20 · prototype

```
TSharedRef<FOptimusHLSLSyntaxHighlighter> FOptimusHLSLSyntaxHighlighter::Create(const FSyntaxTextStyle & InSyntaxTextStyle=GetSyntaxTextStyle ())
```

[Разбор связанной реализации](symbols-0061.md#sym-60269)

<a id="sym-60276"></a>

## FOptimusHLSLSyntaxHighlighter::GetSyntaxTextStyle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.h, строка 21 · prototype

```
FSyntaxTextStyle FOptimusHLSLSyntaxHighlighter::GetSyntaxTextStyle()
```

[Разбор связанной реализации](symbols-0061.md#sym-60274)

<a id="sym-60277"></a>

## FOptimusHLSLSyntaxHighlighter::SetCompilerMessages

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.h, строка 23 · prototype

```
void FOptimusHLSLSyntaxHighlighter::SetCompilerMessages(const TArray<FOptimusCompilerDiagnostic> & InCompilerMessages)
```

[Разбор связанной реализации](symbols-0061.md#sym-60270)

<a id="sym-60278"></a>

## FOptimusHLSLSyntaxHighlighter::FOptimusHLSLSyntaxHighlighter

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.h, строка 27 · prototype

```
FOptimusHLSLSyntaxHighlighter::FOptimusHLSLSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-0061.md#sym-60271)

<a id="sym-60279"></a>

## FOptimusHLSLSyntaxHighlighter::ParseTokens

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.h, строка 29 · prototype

```
void FOptimusHLSLSyntaxHighlighter::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

[Разбор связанной реализации](symbols-0061.md#sym-60272)

<a id="sym-60280"></a>

## FOptimusHLSLSyntaxHighlighter::ProcessTokenizedLine

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusHLSLSyntaxHighlighter.h, строка 30 · prototype

```
FTextLayout::FNewLineData FOptimusHLSLSyntaxHighlighter::ProcessTokenizedLine(const ISyntaxTokenizer::FTokenizedLine & TokenizedLine,const int32 & LineNumber,const FString & SourceString,EParseState & CurrentParseState)
```

[Разбор связанной реализации](symbols-0061.md#sym-60273)

<a id="sym-60281"></a>

## FOptimusNameValidator::FOptimusNameValidator

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.cpp, строка 8 · function

```
FOptimusNameValidator::FOptimusNameValidator(const UObject * InOuter,const UClass * InObjectClass,FName InExistingName)
```

AST · строки 8–25

```
12 Инициализирует — : ExistingName(InExistingName)
15 Если (InOuter)
17   Вызывает ForEachObjectWithOuter(InOuter, [this, InObjectClass](const UObject* InObject) { if (InObject->IsA(InObjectClass)) { Names.Add(InObject->GetFName()); } }, EGetObjectsFlags::None)
```

<a id="sym-60282"></a>

## FOptimusNameValidator::FOptimusNameValidator::__anon77cab0940102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.cpp, строка 18 · function

```
FOptimusNameValidator::FOptimusNameValidator::__anon77cab0940102(const UObject* InObject)
```

Лямбда AST · строки 18–23

```
17 Захват лямбды — [this, InObjectClass]
19 Если (InObject->IsA(InObjectClass))
21   Вызывает Names.Add(InObject->GetFName())
```

<a id="sym-60283"></a>

## FOptimusNameValidator::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.cpp, строка 28 · function

```
EValidatorResult FOptimusNameValidator::IsValid(const FString & InName,bool)
```

AST · строки 28–40

```
30 Если (InName.Len() >= NAME_SIZE)
32   Возвращает EValidatorResult::TooLong
34 Иначе
34   Если (!FName::IsValidXName(InName, InvalidCharacters()))
36     Возвращает EValidatorResult::ContainsInvalidCharacters
39 Возвращает IsValid(FName(*InName))
```

<a id="sym-60284"></a>

## FOptimusNameValidator::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.cpp, строка 43 · function

```
EValidatorResult FOptimusNameValidator::IsValid(const FName & InName,bool)
```

AST · строки 43–61

```
45 Если (InName == NAME_None)
47   Возвращает EValidatorResult::EmptyName
49 Иначе
49   Если (InName == ExistingName)
51     Возвращает EValidatorResult::Ok
53   Иначе
53     Если (Names.Contains(InName))
55       Возвращает EValidatorResult::AlreadyInUse
57     Иначе
59       Возвращает EValidatorResult::Ok
```

<a id="sym-60285"></a>

## FOptimusNameValidator::FOptimusNameValidator

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.h, строка 15 · prototype

```
FOptimusNameValidator::FOptimusNameValidator(const UObject * InOuter,const UClass * InObjectClass,FName InExistingName)
```

[Разбор связанной реализации](symbols-0061.md#sym-60281)

<a id="sym-60286"></a>

## FOptimusNameValidator::InvalidCharacters

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.h, строка 20 · function

```
const TCHAR * FOptimusNameValidator::InvalidCharacters()
```

Возвращает результат TEXT с аргументами "./$ ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("./$ ")
```

<a id="sym-60287"></a>

## FOptimusNameValidator::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.h, строка 23 · prototype

```
EValidatorResult FOptimusNameValidator::IsValid(const FName & InName,bool bInOriginal=false)
```

[Разбор связанной реализации](symbols-0061.md#sym-60284)

Комментарий исходника

```
INameValidatorInterface overrides
```

<a id="sym-60288"></a>

## FOptimusNameValidator::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusNameValidator.h, строка 25 · prototype

```
EValidatorResult FOptimusNameValidator::IsValid(const FString & InName,bool bInOriginal=false)
```

[Разбор связанной реализации](symbols-0061.md#sym-60283)

<a id="sym-60289"></a>

## FOptimusSourceAssetActions::FOptimusSourceAssetActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.cpp, строка 6 · function

```
FOptimusSourceAssetActions::FOptimusSourceAssetActions(EAssetTypeCategories::Type InAssetCategoryBit)
```

AST · строки 6–9

```
7 Инициализирует — : AssetCategoryBit(InAssetCategoryBit)
8 Пустое тело функции.
```

<a id="sym-60290"></a>

## FOptimusSourceAssetActions::GetName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.cpp, строка 11 · function

```
FText FOptimusSourceAssetActions::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "OptimusSourceAssetName", "Deformer Source Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает NSLOCTEXT("AssetTypeActions", "OptimusSourceAssetName", "Deformer Source Library")
```

<a id="sym-60291"></a>

## FOptimusSourceAssetActions::GetTypeColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.cpp, строка 16 · function

```
FColor FOptimusSourceAssetActions::GetTypeColor() const
```

AST · строки 16–19

```
18 Возвращает FColor::Turquoise
```

<a id="sym-60292"></a>

## FOptimusSourceAssetActions::GetSupportedClass

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.cpp, строка 21 · function

```
UClass * FOptimusSourceAssetActions::GetSupportedClass() const
```

Возвращает результат UOptimusSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UOptimusSource::StaticClass()
```

<a id="sym-60293"></a>

## FOptimusSourceAssetActions::GetCategories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.cpp, строка 26 · function

```
uint32 FOptimusSourceAssetActions::GetCategories()
```

AST · строки 26–29

```
28 Возвращает AssetCategoryBit
```

<a id="sym-60294"></a>

## FOptimusSourceAssetActions::GetSubMenus

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.cpp, строка 31 · function

```
const TArray<FText> & FOptimusSourceAssetActions::GetSubMenus() const
```

Границы Ctags · строки 31–38

```
33 Объявляет — static const TArray<FText> SubMenus { NSLOCTEXT("AssetTypeActions", "AnimDeformersSubMenu", "Deformers") };
37 Возвращает SubMenus
```

<a id="sym-60295"></a>

## FOptimusSourceAssetActions::FOptimusSourceAssetActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.h, строка 12 · prototype

```
FOptimusSourceAssetActions::FOptimusSourceAssetActions(EAssetTypeCategories::Type InAssetCategoryBit=EAssetTypeCategories::Animation)
```

[Разбор связанной реализации](symbols-0061.md#sym-60289)

<a id="sym-60296"></a>

## FOptimusSourceAssetActions::GetName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.h, строка 16 · prototype

```
FText FOptimusSourceAssetActions::GetName() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60290)

Комментарий исходника

```
~ Begin FAssetTypeActions_Base Interface.
```

<a id="sym-60297"></a>

## FOptimusSourceAssetActions::GetTypeColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.h, строка 17 · prototype

```
FColor FOptimusSourceAssetActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60291)

<a id="sym-60298"></a>

## FOptimusSourceAssetActions::GetSupportedClass

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.h, строка 18 · prototype

```
UClass * FOptimusSourceAssetActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60292)

<a id="sym-60299"></a>

## FOptimusSourceAssetActions::GetCategories

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.h, строка 19 · prototype

```
uint32 FOptimusSourceAssetActions::GetCategories()
```

[Разбор связанной реализации](symbols-0061.md#sym-60293)

<a id="sym-60300"></a>

## FOptimusSourceAssetActions::GetSubMenus

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceAssetActions.h, строка 20 · prototype

```
const TArray<FText> & FOptimusSourceAssetActions::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60294)

<a id="sym-60301"></a>

## UOptimusSourceFactory::UOptimusSourceFactory

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceFactory.cpp, строка 8 · function

```
UOptimusSourceFactory::UOptimusSourceFactory()
```

AST · строки 8–13

```
10 Записывает в SupportedClass значение UOptimusSource::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
```

<a id="sym-60302"></a>

## UOptimusSourceFactory::FactoryCreateNew

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceFactory.cpp, строка 15 · function

```
UObject * UOptimusSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 15–20

```
17 Объявляет — UOptimusSource* Kernel = NewObject<UOptimusSource>(InParent, InClass, InName, Flags);
19 Возвращает Kernel
```

<a id="sym-60303"></a>

## UOptimusSourceFactory::UOptimusSourceFactory

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceFactory.h, строка 14 · prototype

```
UOptimusSourceFactory::UOptimusSourceFactory()
```

[Разбор связанной реализации](symbols-0061.md#sym-60301)

<a id="sym-60304"></a>

## UOptimusSourceFactory::FactoryCreateNew

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/OptimusSourceFactory.h, строка 16 · prototype

```
UObject * UOptimusSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0061.md#sym-60302)

<a id="sym-60305"></a>

## SOptimusDataTypeSelector::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 30 · function

```
void SOptimusDataTypeSelector::Construct(const FArguments & InArgs)
```

AST · строки 30–112

```
32 Записывает в CurrentDataType значение InArgs._CurrentDataType
33 Записывает в ViewType значение InArgs._ViewType
34 Записывает в bViewOnly значение InArgs._bViewOnly
35 Записывает в UsageMask значение InArgs._UsageMask
36 Записывает в OnDataTypeChanged значение InArgs._OnDataTypeChanged
39 Объявляет — TSharedPtr<SWidget> IconWidget;
40 Объявляет — TSharedPtr<SWidget> ViewWidget;
42 Записывает в IconWidget значение SNew(SImage) .Image(this, &SOptimusDataTypeSelector::GetTypeIconImage) .ColorAndOpacity(this, &SOptimusDataTypeSelector::GetTypeIconColor)
46 Если (ViewType == EViewType::IconOnly)
48   Записывает в ViewWidget значение IconWidget
50 Иначе
52   Записывает в ViewWidget значение SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ IconWidget.ToSharedRef() ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text(this, &SOptimusDataTypeSelector::GetTypeDescription) .Font(InArgs._Font) ]
72 Объявляет — TSharedPtr<SWidget> Widget;
74 Если (bViewOnly)
76   Записывает в Widget значение ViewWidget
78 Иначе
78   Если (ViewType == EViewType::IconOnly)
80     Записывает в Widget значение SAssignNew(TypeComboButton, SComboButton) .OnGetMenuContent(this, &SOptimusDataTypeSelector::GetMenuContent) .ContentPadding(0) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "BlueprintEditor.CompactPinTypeSelector") .ButtonContent() [ ViewWidget.ToSharedRef() ]
90   Иначе
92     Записывает в Widget значение SNew(SBox) .MinDesiredWidth(100.0f) [ SAssignNew(TypeComboButton, SComboButton) .MenuPlacement(EMenuPlacement::MenuPlacement_ComboBoxRight) .OnGetMenuContent(this, &SOptimusDataTypeSelector::GetMenuContent) .ContentPadding(0) .ButtonContent() [ ViewWidget.ToSharedRef() ] ]
106 Вызывает Widget->SetToolTipText(TAttribute<FText>(this, &SOptimusDataTypeSelector::GetTypeTooltip))
108 Операция — ChildSlot [ Widget.ToSharedRef() ]
```

<a id="sym-60306"></a>

## SOptimusDataTypeSelector::GetTypeIconImage

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 115 · function

```
const FSlateBrush * SOptimusDataTypeSelector::GetTypeIconImage(FOptimusDataTypeHandle InDataType) const
```

AST · строки 115–127

```
117 Если (InDataType.IsValid())
119   Объявляет — FEdGraphPinType PinType = UOptimusEditorGraphSchema::GetPinTypeFromDataType(InDataType);
121   Возвращает UOptimusEditorGraphSchema::GetIconFromPinType(PinType)
123 Иначе
125   Возвращает nullptr
```

<a id="sym-60307"></a>

## SOptimusDataTypeSelector::GetTypeIconColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 130 · function

```
FSlateColor SOptimusDataTypeSelector::GetTypeIconColor(FOptimusDataTypeHandle InDataType) const
```

AST · строки 130–141

```
132 Если (InDataType.IsValid())
134   Объявляет — FEdGraphPinType PinType = UOptimusEditorGraphSchema::GetPinTypeFromDataType(InDataType);
135   Возвращает GetDefault<UOptimusEditorGraphSchema>()->GetPinTypeColor(PinType)
137 Иначе
139   Возвращает FLinearColor::Transparent
```

<a id="sym-60308"></a>

## SOptimusDataTypeSelector::GetTypeDescription

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 144 · function

```
FText SOptimusDataTypeSelector::GetTypeDescription(FOptimusDataTypeHandle InDataType) const
```

AST · строки 144–171

```
146 Если (InDataType.IsValid())
148   Если (UsageMask.IsSet())
150     Если (EnumHasAnyFlags(InDataType->UsageFlags, UsageMask.Get()))
152       Если (UsageMask.Get() == EOptimusDataTypeUsageFlags::AnimAttributes)
154         Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InDataType->TypeObject))
156           Если (!UE::Anim::AttributeTypes::IsTypeRegistered(UserDefinedStruct))
158             Возвращает FText::FromString(TEXT("<Unregistered> ") + InDataType->DisplayName.ToString())
163       Возвращает InDataType->DisplayName
167   Возвращает FText::FromString(TEXT("<Unsupported> ") + InDataType->DisplayName.ToString())
170 Возвращает FText::FromString(TEXT("<None>"))
```

<a id="sym-60309"></a>

## SOptimusDataTypeSelector::GetTypeTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 174 · function

```
FText SOptimusDataTypeSelector::GetTypeTooltip(FOptimusDataTypeHandle InDataType) const
```

AST · строки 174–204

```
176 Если (!InDataType.IsValid())
178   Возвращает FText::GetEmpty()
181 Если (!UsageMask.IsSet())
183   Возвращает FText::GetEmpty()
186 Если (UsageMask.Get() == EOptimusDataTypeUsageFlags::AnimAttributes)
188   Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InDataType->TypeObject))
190     Если (!EnumHasAnyFlags(InDataType->UsageFlags, EOptimusDataTypeUsageFlags::AnimAttributes))
192       Возвращает FText::FromString(TEXT("Type contains unsupported members or nested arrays"))
194     Иначе
194       Если (!UE::Anim::AttributeTypes::IsTypeRegistered(UserDefinedStruct))
196         Возвращает FText::FromString(TEXT("Please register the type in Project Settings - Animation - CustomAttributes - User Defined Struct Animation Attributes."))
202 Возвращает FText::GetEmpty()
```

<a id="sym-60310"></a>

## SOptimusDataTypeSelector::GetTypeTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 206 · function

```
FText SOptimusDataTypeSelector::GetTypeTooltip() const
```

AST · строки 206–215

```
208 Объявляет — FText EditText;
209 Если (IsEnabled() && !bViewOnly)
211   Записывает в EditText значение LOCTEXT("DataTypeSelector", "Click to see the data type menu and change the current type.")
214 Возвращает FText::Format(LOCTEXT("TypeTooltip", "{0} Current Type: {1}"), EditText, GetTypeDescription())
```

<a id="sym-60311"></a>

## SOptimusDataTypeSelector::GetMenuContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 218 · function

```
TSharedRef<SWidget> SOptimusDataTypeSelector::GetMenuContent()
```

AST · строки 218–307

```
220 Вызывает AllDataTypeItems.Reset()
222 Объявляет — TArray<FOptimusDataTypeHandle> UnsupportedUserDefinedStructs;
223 Объявляет — FOptimusDataTypeHandle SelectedItem;
224 Перебор — for (FOptimusDataTypeHandle DataType : FOptimusDataTypeRegistry::Get().GetAllTypes())
226   Если (!UsageMask.IsSet() || UsageMask.Get() == EOptimusDataTypeUsageFlags::None || EnumHasAnyFlags(DataType->UsageFlags, UsageMask.Get()))
230     Вызывает AllDataTypeItems.Add(DataType)
232   Иначе
232     Если (UsageMask.Get() == EOptimusDataTypeUsageFlags::AnimAttributes)
234       Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(DataType->TypeObject.Get()))
236         Вызывает UnsupportedUserDefinedStructs.Add(DataType)
243 Вызывает AllDataTypeItems.Append(UnsupportedUserDefinedStructs)
245 Перебор — for (FOptimusDataTypeHandle DataType : AllDataTypeItems)
247   Если (DataType == CurrentDataType.Get())
249     Записывает в SelectedItem значение DataType
250     Выходит из ближайшего цикла или switch — break;
254 Записывает в ViewDataTypeItems значение AllDataTypeItems
256 Если (!MenuContent.IsValid())
258   Записывает в TypeListView значение SNew(SDataTypeListView) .ListItemsSource(&ViewDataTypeItems) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SOptimusDataTypeSelector::GenerateTypeListRow) .OnSelectionChanged(this, &SOptimusDataTypeSelector::OnTypeSelectionChanged) .ScrollbarVisibility(EVisibility::Visible)
265   Записывает в FilterBox значение SNew(SSearchBox) .OnTextChanged(this, &SOptimusDataTypeSelector::OnFilterTextChanged) .OnTextCommitted(this, &SOptimusDataTypeSelector::OnFilterTextCommitted)
269   Записывает в MenuContent значение SNew(SMenuOwner) [ SNew(SListViewSelectorDropdownMenu<FOptimusDataTypeHandle>, FilterBox, TypeListView) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 4.f) [ FilterBox.ToSharedRef() ] + SVerticalBox::Slot() .MaxHeight(400.0f) .Padding(4.f, 4.f, 4.f, 4.f) [ SNew(SBox) .MinDesiredWidth(150.0f) .MinDesiredHeight(200.0f) [ TypeListView.ToSharedRef() ] ] ] ]
296 Вызывает TypeListView->RebuildList()
299 Если (SelectedItem.IsValid())
301   Вызывает TypeListView->SetSelection(SelectedItem, ESelectInfo::OnNavigation)
304 Вызывает FilterBox->SetText(FText::GetEmpty())
306 Возвращает MenuContent.ToSharedRef()
```

<a id="sym-60312"></a>

## SOptimusDataTypeSelector::GenerateTypeListRow

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 310 · function

```
TSharedRef<ITableRow> SOptimusDataTypeSelector::GenerateTypeListRow(FOptimusDataTypeHandle InItem,const TSharedRef<STableViewBase> & InOwnerList)
```

AST · строки 310–343

```
315 Операция — using FDataTypeListRow = STableRow<FOptimusDataTypeHandle>;
317 Возвращает SNew(FDataTypeListRow, InOwnerList) .Content() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SImage) .Image_Lambda([InItem, this]() { return SOptimusDataTypeSelector::GetTypeIconImage(InItem); } ) .ColorAndOpacity_Lambda([InItem, this]() { return SOptimusDataTypeSelector::GetTypeIconColor(InItem); } ) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([InItem, this]() { return SOptimusDataTypeSelector::GetTypeDescription(InItem); }) .HighlightText(FilterText) .Font(FAppStyle::GetFontStyle(TEXT("Kismet.TypePicker.NormalFont"))) .ToolTipText_Lambda([InItem, this](){ return SOptimusDataTypeSelector::GetTypeTooltip(InItem); }) ] ]
```

<a id="sym-60313"></a>

## SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 328 · function

```
SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30102()
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [InItem, this]
328 Возвращает SOptimusDataTypeSelector::GetTypeIconImage(InItem)
```

<a id="sym-60314"></a>

## SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 329 · function

```
SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30202()
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [InItem, this]
329 Возвращает SOptimusDataTypeSelector::GetTypeIconColor(InItem)
```

<a id="sym-60315"></a>

## SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 337 · function

```
SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30302()
```

Лямбда AST · строки 337–337

```
337 Захват лямбды — [InItem, this]
337 Возвращает SOptimusDataTypeSelector::GetTypeDescription(InItem)
```

<a id="sym-60316"></a>

## SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 340 · function

```
SOptimusDataTypeSelector::GenerateTypeListRow::__anon44e576a30402()
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — [InItem, this]
340 Возвращает SOptimusDataTypeSelector::GetTypeTooltip(InItem)
```

<a id="sym-60317"></a>

## SOptimusDataTypeSelector::OnTypeSelectionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 346 · function

```
void SOptimusDataTypeSelector::OnTypeSelectionChanged(FOptimusDataTypeHandle InSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 346–360

```
351 Если (InSelectInfo != ESelectInfo::OnNavigation)
354   Если (TypeComboButton.IsValid())
356     Вызывает TypeComboButton->SetIsOpen(false)
358   Вызывает OnDataTypeChanged.ExecuteIfBound(InSelection)
```

<a id="sym-60318"></a>

## SOptimusDataTypeSelector::OnFilterTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 363 · function

```
void SOptimusDataTypeSelector::OnFilterTextChanged(const FText & InNewText)
```

AST · строки 363–376

```
365 Записывает в FilterText значение InNewText
367 Записывает в ViewDataTypeItems значение GetFilteredItems(AllDataTypeItems, InNewText)
368 Вызывает TypeListView->RequestListRefresh()
371 Если (!ViewDataTypeItems.IsEmpty())
374   Вызывает TypeListView->SetSelection(ViewDataTypeItems[0], ESelectInfo::OnNavigation)
```

<a id="sym-60319"></a>

## SOptimusDataTypeSelector::OnFilterTextCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 379 · function

```
void SOptimusDataTypeSelector::OnFilterTextCommitted(const FText & InNewText,ETextCommit::Type InCommitInfo)
```

AST · строки 379–390

```
381 Если (InCommitInfo == ETextCommit::OnEnter)
383   Объявляет — TArray<FOptimusDataTypeHandle> SelectedItems = TypeListView->GetSelectedItems();
384   Если (SelectedItems.Num() > 0)
387     Вызывает TypeListView->SetSelection(SelectedItems[0])
```

<a id="sym-60320"></a>

## SOptimusDataTypeSelector::GetFilteredItems

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.cpp, строка 393 · function

```
TArray<FOptimusDataTypeHandle> SOptimusDataTypeSelector::GetFilteredItems(const TArray<FOptimusDataTypeHandle> & InItems,const FText & InSearchText) const
```

AST · строки 393–445

```
399 Объявляет — FString TrimmedFilterString = FText::TrimPrecedingAndTrailing(InSearchText).ToString();
401 Если (TrimmedFilterString.IsEmpty())
403   Возвращает InItems
407 Объявляет — TArray<FString> FilterTerms;
408 Вызывает TrimmedFilterString.ParseIntoArray(FilterTerms, TEXT(" "), true)
411 Объявляет — TArray<FString> SanitizedFilterTerms;
412 Перебор — for (const FString& FilterTerm: FilterTerms)
414   Объявляет — FString EachString = FName::NameToDisplayString(FilterTerm, false);
415   Записывает в EachString значение EachString.Replace(TEXT(" "), TEXT(""))
416   Вызывает SanitizedFilterTerms.Add(EachString)
419 Объявляет — TArray<FOptimusDataTypeHandle> Result;
420 Перебор — for (FOptimusDataTypeHandle Item : InItems)
422   Объявляет — const FText LocalizedDescription = GetTypeDescription(Item);
423   Объявляет — const FString LocalizedDescriptionString = LocalizedDescription.ToString();
424   Объявляет — const FString* SourceDescriptionStringPtr = FTextInspector::GetSourceString(LocalizedDescription);
427   Объявляет — const FString MangledLocalizedDescriptionString = LocalizedDescriptionString.Replace(TEXT(" "), TEXT(""));
428   Объявляет — const FString MangledSourceDescriptionString = (SourceDescriptionStringPtr && *SourceDescriptionStringPtr != LocalizedDescriptionString) ? SourceDescriptionStringPtr->Replace(TEXT(" "), TEXT("")) : FString();
430   Объявляет — bool bFilterTextMatches = true;
431   Цикл — for (int32 Index = 0; Index < FilterTerms.Num() && bFilterTextMatches; ++Index)
433     Объявляет — const bool bMatchesLocalizedTerm = MangledLocalizedDescriptionString.Contains(FilterTerms[Index]) || MangledLocalizedDescriptionString.Contains(SanitizedFilterTerms[Index]);
434     Объявляет — const bool bMatchesSourceTerm = !MangledSourceDescriptionString.IsEmpty() && (MangledSourceDescriptionString.Contains(FilterTerms[Index]) || MangledSourceDescriptionString.Contains(SanitizedFilterTerms[Index]));
435     Записывает в bFilterTextMatches значение bFilterTextMatches && (bMatchesLocalizedTerm || bMatchesSourceTerm)
438   Если (bFilterTextMatches)
440     Вызывает Result.Add(Item)
444 Возвращает Result
```

<a id="sym-60321"></a>

## SOptimusDataTypeSelector::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 37 · function

```
SOptimusDataTypeSelector::SLATE_BEGIN_ARGS(SOptimusDataTypeSelector)
```

AST · строки 37–42

```
37 Инициализирует — : _ViewType(EViewType::IconAndText), _bViewOnly(false), _UsageMask(EOptimusDataTypeUsageFlags::None), _Font(FAppStyle::GetFontStyle(TEXT("NormalFont")))
42 Пустое тело функции.
```

<a id="sym-60322"></a>

## SOptimusDataTypeSelector::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 52 · prototype

```
void SOptimusDataTypeSelector::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0061.md#sym-60305)

<a id="sym-60323"></a>

## SOptimusDataTypeSelector::GetTypeIconImage

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 56 · prototype

```
const FSlateBrush * SOptimusDataTypeSelector::GetTypeIconImage(FOptimusDataTypeHandle InDataType) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60306)

<a id="sym-60324"></a>

## SOptimusDataTypeSelector::GetTypeIconImage

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 57 · function

```
const FSlateBrush * SOptimusDataTypeSelector::GetTypeIconImage() const
```

AST · строки 57–57

```
57 Возвращает GetTypeIconImage(CurrentDataType.Get())
```

<a id="sym-60325"></a>

## SOptimusDataTypeSelector::GetTypeIconColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 59 · prototype

```
FSlateColor SOptimusDataTypeSelector::GetTypeIconColor(FOptimusDataTypeHandle InDataType) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60307)

<a id="sym-60326"></a>

## SOptimusDataTypeSelector::GetTypeIconColor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 60 · function

```
FSlateColor SOptimusDataTypeSelector::GetTypeIconColor() const
```

AST · строки 60–60

```
60 Возвращает GetTypeIconColor(CurrentDataType.Get())
```

<a id="sym-60327"></a>

## SOptimusDataTypeSelector::GetTypeDescription

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 61 · prototype

```
FText SOptimusDataTypeSelector::GetTypeDescription(FOptimusDataTypeHandle InDataType) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60308)

<a id="sym-60328"></a>

## SOptimusDataTypeSelector::GetTypeDescription

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 62 · function

```
FText SOptimusDataTypeSelector::GetTypeDescription() const
```

AST · строки 62–62

```
62 Возвращает GetTypeDescription(CurrentDataType.Get())
```

<a id="sym-60329"></a>

## SOptimusDataTypeSelector::GetTypeTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 63 · prototype

```
FText SOptimusDataTypeSelector::GetTypeTooltip(FOptimusDataTypeHandle InDataType) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60309)

<a id="sym-60330"></a>

## SOptimusDataTypeSelector::GetTypeTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 64 · prototype

```
FText SOptimusDataTypeSelector::GetTypeTooltip() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60310)

<a id="sym-60331"></a>

## SOptimusDataTypeSelector::GetMenuContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 66 · prototype

```
TSharedRef<SWidget> SOptimusDataTypeSelector::GetMenuContent()
```

[Разбор связанной реализации](symbols-0061.md#sym-60311)

<a id="sym-60332"></a>

## SOptimusDataTypeSelector::GenerateTypeListRow

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 68 · prototype

```
TSharedRef<ITableRow> SOptimusDataTypeSelector::GenerateTypeListRow(FOptimusDataTypeHandle InItem,const TSharedRef<STableViewBase> & InOwnerList)
```

[Разбор связанной реализации](symbols-0061.md#sym-60312)

<a id="sym-60333"></a>

## SOptimusDataTypeSelector::OnTypeSelectionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 69 · prototype

```
void SOptimusDataTypeSelector::OnTypeSelectionChanged(FOptimusDataTypeHandle InSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0061.md#sym-60317)

<a id="sym-60334"></a>

## SOptimusDataTypeSelector::OnFilterTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 71 · prototype

```
void SOptimusDataTypeSelector::OnFilterTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0061.md#sym-60318)

<a id="sym-60335"></a>

## SOptimusDataTypeSelector::OnFilterTextCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 72 · prototype

```
void SOptimusDataTypeSelector::OnFilterTextCommitted(const FText & InNewText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0061.md#sym-60319)

<a id="sym-60336"></a>

## SOptimusDataTypeSelector::GetFilteredItems

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusDataTypeSelector.h, строка 74 · prototype

```
TArray<FOptimusDataTypeHandle> SOptimusDataTypeSelector::GetFilteredItems(const TArray<FOptimusDataTypeHandle> & InItems,const FText & InSearchText) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60320)

<a id="sym-60337"></a>

## FOptimusEditorGraphExplorerCommands::FOptimusEditorGraphExplorerCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 37 · function

```
FOptimusEditorGraphExplorerCommands::FOptimusEditorGraphExplorerCommands()
```

AST · строки 37–42

```
38 Инициализирует — : TCommands<FOptimusEditorGraphExplorerCommands>( TEXT("OptimusEditorGraphExplorer"), NSLOCTEXT("Contexts", "Explorer", "Explorer"), NAME_None, FAppStyle::GetAppStyleSetName())
41 Пустое тело функции.
```

<a id="sym-60338"></a>

## FOptimusEditorGraphExplorerCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 45 · function

```
void FOptimusEditorGraphExplorerCommands::RegisterCommands()
```

AST · строки 45–57

```
47 Вызывает UI_COMMAND(OpenGraph, "Open Graph", "Opens up this graph in the editor.", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(CreateSetupGraph, "Add New Setup Graph", "Create a new setup graph and show it in the editor.", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(CreateTriggerGraph, "Add New Trigger Graph", "Create a new external trigger graph and show it in the editor.", EUserInterfaceActionType::Button, FInputChord())
52 Вызывает UI_COMMAND(CreateBinding, "Add New Component Binding", "Create a component binding.", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(CreateResource, "Add New Resource", "Create a shader resource.", EUserInterfaceActionType::Button, FInputChord())
54 Вызывает UI_COMMAND(CreateVariable, "Add New Variable", "Create a variable on the asset.", EUserInterfaceActionType::Button, FInputChord())
56 Вызывает UI_COMMAND(DeleteEntry, "Delete", "Deletes this graph, resource or variable from this deformer.", EUserInterfaceActionType::Button, FInputChord(EKeys::Platform_Delete))
```

<a id="sym-60339"></a>

## SOptimusEditorGraphExplorer::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 60 · function

```
void SOptimusEditorGraphExplorer::Construct(const FArguments & InArgs,TWeakPtr<FOptimusEditor> InOptimusEditor)
```

AST · строки 60–73

```
62 Записывает в OptimusEditor значение InOptimusEditor
64 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
65 Если (Editor)
67   Вызывает Editor->OnRefresh().AddRaw(this, &SOptimusEditorGraphExplorer::Refresh)
70 Вызывает RegisterCommands()
72 Вызывает CreateWidgets()
```

<a id="sym-60340"></a>

## SOptimusEditorGraphExplorer::~SOptimusEditorGraphExplorer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 76 · function

```
SOptimusEditorGraphExplorer::~SOptimusEditorGraphExplorer()
```

AST · строки 76–83

```
78 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
79 Если (Editor)
81   Вызывает Editor->OnRefresh().RemoveAll(this)
```

<a id="sym-60341"></a>

## SOptimusEditorGraphExplorer::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 86 · function

```
void SOptimusEditorGraphExplorer::Refresh()
```

AST · строки 86–91

```
88 Записывает в bNeedsRefresh значение false
90 Вызывает GraphActionMenu->RefreshAllActions(/*bPreserveExpansion=*/ true)
```

<a id="sym-60342"></a>

## SOptimusEditorGraphExplorer::Tick

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 94 · function

```
void SOptimusEditorGraphExplorer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 94–103

```
96 Если (bNeedsRefresh)
98   Вызывает Refresh()
99   Записывает в bNeedsRefresh значение false
102 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-60343"></a>

## SOptimusEditorGraphExplorer::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 106 · function

```
void SOptimusEditorGraphExplorer::RegisterCommands()
```

AST · строки 106–150

```
108 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
110 Если (Editor)
112   Объявляет — TSharedPtr<FUICommandList> ToolKitCommandList = Editor->GetToolkitCommands();
114   Вызывает ToolKitCommandList->MapAction(FOptimusEditorGraphExplorerCommands::Get().OpenGraph, FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnOpenGraph), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SOptimusEditorGraphExplorer::CanOpenGraph))
119   Вызывает ToolKitCommandList->MapAction(FOptimusEditorGraphExplorerCommands::Get().CreateSetupGraph, FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnCreateSetupGraph), FCanExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::CanCreateSetupGraph) )
124   Вызывает ToolKitCommandList->MapAction(FOptimusEditorGraphExplorerCommands::Get().CreateTriggerGraph, FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnCreateTriggerGraph), FCanExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::CanCreateTriggerGraph))
128   Вызывает ToolKitCommandList->MapAction(FOptimusEditorGraphExplorerCommands::Get().CreateBinding, FExecuteAction::CreateLambda([this]() { OnCreateBinding(nullptr); }), FCanExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::CanCreateBinding))
132   Вызывает ToolKitCommandList->MapAction(FOptimusEditorGraphExplorerCommands::Get().CreateResource, FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnCreateResource), FCanExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::CanCreateResource))
136   Вызывает ToolKitCommandList->MapAction(FOptimusEditorGraphExplorerCommands::Get().CreateVariable, FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnCreateVariable), FCanExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::CanCreateVariable))
140   Вызывает ToolKitCommandList->MapAction(FOptimusEditorGraphExplorerCommands::Get().DeleteEntry, FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnDeleteEntry), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateSP(this, &SOptimusEditorGraphExplorer::CanDeleteEntry))
145   Вызывает ToolKitCommandList->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnRenameEntry), FCanExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::CanRenameEntry))
```

<a id="sym-60344"></a>

## SOptimusEditorGraphExplorer::RegisterCommands::__anonf4bf71500102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 129 · function

```
SOptimusEditorGraphExplorer::RegisterCommands::__anonf4bf71500102()
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [this]
129 Вызывает OnCreateBinding(nullptr)
```

<a id="sym-60345"></a>

## SOptimusEditorGraphExplorer::CreateWidgets

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 153 · function

```
void SOptimusEditorGraphExplorer::CreateWidgets()
```

AST · строки 153–259

```
155 Объявляет — TSharedPtr<SWidget> AddNewMenu = SNew(SPositiveActionButton) .ToolTipText(LOCTEXT("AddNewToolTip", "Add a new item.")) .OnGetMenuContent(this, &SOptimusEditorGraphExplorer::CreateAddNewMenuWidget) .IsEnabled(this, &SOptimusEditorGraphExplorer::IsEditingMode) .Icon(FAppStyle::GetBrush("Plus")) .Text(LOCTEXT("AddNew", "Add"));
162 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
164 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("ShowEmptySections", "Show Empty Sections"), LOCTEXT("ShowEmptySectionsTooltip", "Should we show empty sections? eg. Graphs, Functions...etc."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnToggleShowEmptySections), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SOptimusEditorGraphExplorer::IsShowingEmptySections)), NAME_None, EUserInterfaceActionType::ToggleButton, TEXT("OptimusGraphExplorer_ShowEmptySections"))
176 Вызывает SAssignNew(FilterBox, SSearchBox) .OnTextChanged_Lambda([this](const FText&) { GraphActionMenu->GenerateFilteredItems(true); } )
180 Вызывает SAssignNew(GraphActionMenu, SGraphActionMenu, false) .OnGetFilterText_Lambda([this]() { return FilterBox->GetText(); }) .OnCreateWidgetForAction(this, &SOptimusEditorGraphExplorer::OnCreateWidgetForAction) .OnCollectAllActions(this, &SOptimusEditorGraphExplorer::CollectAllActions) .OnCollectStaticSections(this, &SOptimusEditorGraphExplorer::CollectStaticSections) .OnActionDragged(this, &SOptimusEditorGraphExplorer::OnActionDragged) .OnCategoryDragged(this, &SOptimusEditorGraphExplorer::OnCategoryDragged) .OnActionSelected(this, &SOptimusEditorGraphExplorer::OnActionSelected) .OnActionDoubleClicked(this, &SOptimusEditorGraphExplorer::OnActionDoubleClicked) .OnContextMenuOpening(this, &SOptimusEditorGraphExplorer::OnContextMenuOpening) .OnCategoryTextCommitted(this, &SOptimusEditorGraphExplorer::OnCategoryNameCommitted) .OnCanRenameSelectedAction(this, &SOptimusEditorGraphExplorer::CanRequestRenameOnActionNode) .OnGetSectionTitle(this, &SOptimusEditorGraphExplorer::OnGetSectionTitle) .OnGetSectionWidget(this, &SOptimusEditorGraphExplorer::OnGetSectionWidget) .DefaultRowExpanderBaseIndentLevel(1) .AlphaSortItems(false) .UseSectionStyling(true)
199 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ AddNewMenu.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ FilterBox.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ComboButtonStyle(FAppStyle::Get(), "ToolbarComboButton") .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(false) .ContentPadding(0) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ViewOptions"))) .MenuContent() [ ViewOptions.MakeWidget() ] .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ GraphActionMenu.ToSharedRef() ] ]
258 Вызывает Refresh()
```

<a id="sym-60346"></a>

## SOptimusEditorGraphExplorer::CreateWidgets::__anonf4bf71500202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 177 · function

```
SOptimusEditorGraphExplorer::CreateWidgets::__anonf4bf71500202(const FText&)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [this]
177 Вызывает GraphActionMenu->GenerateFilteredItems(true)
```

<a id="sym-60347"></a>

## SOptimusEditorGraphExplorer::CreateWidgets::__anonf4bf71500302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 181 · function

```
SOptimusEditorGraphExplorer::CreateWidgets::__anonf4bf71500302()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Возвращает FilterBox->GetText()
```

<a id="sym-60348"></a>

## SOptimusEditorGraphExplorer::CreateAddNewMenuWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 262 · function

```
TSharedRef<SWidget> SOptimusEditorGraphExplorer::CreateAddNewMenuWidget()
```

AST · строки 262–269

```
264 Объявляет — FMenuBuilder MenuBuilder(/* bShouldCloseWindowAfterMenuSelection= */true, OptimusEditor.Pin()->GetToolkitCommands());
266 Вызывает BuildAddNewMenu(MenuBuilder)
268 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-60349"></a>

## SOptimusEditorGraphExplorer::BuildAddNewMenu

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 272 · function

```
void SOptimusEditorGraphExplorer::BuildAddNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 272–284

```
274 Вызывает MenuBuilder.BeginSection("AddNewItem", LOCTEXT("AddOperations", "Add New"))
276 Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().CreateSetupGraph)
277 Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().CreateTriggerGraph)
279 Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().CreateBinding)
280 Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().CreateResource)
281 Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().CreateVariable)
283 Вызывает MenuBuilder.EndSection()
```

<a id="sym-60350"></a>

## SOptimusEditorGraphExplorer::OnCreateWidgetForAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 287 · function

```
TSharedRef<SWidget> SOptimusEditorGraphExplorer::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 287–290

```
289 Возвращает SNew(SOptimusEditorGraphExplorerItem, InCreateData, OptimusEditor.Pin())
```

<a id="sym-60351"></a>

## SOptimusEditorGraphExplorer::CollectAllActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 292 · function

```
void SOptimusEditorGraphExplorer::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 292–332

```
294 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
295 Если (!Editor)
297   Завершает вызов без значения
301 Объявляет — UOptimusDeformer *Deformer = Editor->GetDeformer();
302 Если (!Deformer)
304   Завершает вызов без значения
307 Перебор — for (UOptimusNodeGraph* Graph : Deformer->GetGraphs())
309   Объявляет — TSharedPtr<FOptimusSchemaAction_Graph> GraphAction = MakeShared<FOptimusSchemaAction_Graph>(Graph);
310   Вызывает OutAllActions.AddAction(GraphAction)
312   Вызывает CollectChildGraphActions(OutAllActions, Graph, {})
315 Перебор — for (UOptimusComponentSourceBinding* Binding : Deformer->GetComponentBindings())
317   Объявляет — TSharedPtr<FOptimusSchemaAction_Binding> BindingAction = MakeShared<FOptimusSchemaAction_Binding>(Binding);
318   Вызывает OutAllActions.AddAction(BindingAction)
321 Перебор — for (UOptimusResourceDescription* Resource : Deformer->GetResources())
323   Объявляет — TSharedPtr<FOptimusSchemaAction_Resource> ResourceAction = MakeShared<FOptimusSchemaAction_Resource>(Resource);
324   Вызывает OutAllActions.AddAction(ResourceAction)
327 Перебор — for (UOptimusVariableDescription* Variable : Deformer->GetVariables())
329   Объявляет — TSharedPtr<FOptimusSchemaAction_Variable> VariableAction = MakeShared<FOptimusSchemaAction_Variable>(Variable);
330   Вызывает OutAllActions.AddAction(VariableAction)
```

<a id="sym-60352"></a>

## SOptimusEditorGraphExplorer::CollectChildGraphActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 335 · function

```
void SOptimusEditorGraphExplorer::CollectChildGraphActions(FGraphActionListBuilderBase & OutAllActions,const UOptimusNodeGraph * InParentGraph,const FText & InParentGraphCategory)
```

AST · строки 335–365

```
341 Объявляет — const FText ParentGraphName = FText::FromName(InParentGraph->GetFName());
342 Объявляет — FText Category;
343 Если (!InParentGraphCategory.IsEmpty())
345   Записывает в Category значение FText::Format(FText::FromString(TEXT("{0}|{1}")), InParentGraphCategory, ParentGraphName)
347 Иначе
349   Записывает в Category значение ParentGraphName
352 Перебор — for (UOptimusNodeGraph* SubGraph: InParentGraph->GetGraphs())
354   Объявляет — TSharedPtr<FOptimusSchemaAction_Graph> GraphAction = MakeShared<FOptimusSchemaAction_Graph>(SubGraph, Category);
355   Вызывает OutAllActions.AddAction(GraphAction)
358 Перебор — for (const UOptimusNodeGraph* SubGraph: InParentGraph->GetGraphs())
360   Если (!SubGraph->GetGraphs().IsEmpty())
362     Вызывает CollectChildGraphActions(OutAllActions, SubGraph, Category)
```

<a id="sym-60353"></a>

## SOptimusEditorGraphExplorer::CollectStaticSections

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 368 · function

```
void SOptimusEditorGraphExplorer::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

AST · строки 368–377

```
370 Если (IsShowingEmptySections())
372   Вызывает StaticSectionIDs.Add(int32(EOptimusSchemaItemGroup::Graphs))
373   Вызывает StaticSectionIDs.Add(int32(EOptimusSchemaItemGroup::Bindings))
374   Вызывает StaticSectionIDs.Add(int32(EOptimusSchemaItemGroup::Resources))
375   Вызывает StaticSectionIDs.Add(int32(EOptimusSchemaItemGroup::Variables))
```

<a id="sym-60354"></a>

## SOptimusEditorGraphExplorer::OnActionDragged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 380 · function

```
FReply SOptimusEditorGraphExplorer::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 380–417

```
382 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
383 Если (!Editor.IsValid())
385   Возвращает FReply::Unhandled()
388 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action(InActions.Num() > 0 ? InActions[0] : nullptr);
389 Если (!Action.IsValid())
391   Возвращает FReply::Unhandled()
394 Если (Action->GetTypeId() == FOptimusSchemaAction_Binding::StaticGetTypeId())
396   Объявляет — FOptimusSchemaAction_Binding* BindingAction = static_cast<FOptimusSchemaAction_Binding*>(Action.Get());
397   Объявляет — UOptimusComponentSourceBinding* Binding = Editor->GetDeformer()->ResolveComponentBinding(BindingAction->BindingName);
399   Возвращает FReply::Handled().BeginDragDrop(FOptimusEditorGraphDragAction_Binding::New(Action, Binding))
401 Иначе
401   Если (Action->GetTypeId() == FOptimusSchemaAction_Variable::StaticGetTypeId())
403     Объявляет — FOptimusSchemaAction_Variable* VariableAction = static_cast<FOptimusSchemaAction_Variable*>(Action.Get());
404     Объявляет — UOptimusVariableDescription* VariableDesc = Editor->GetDeformer()->ResolveVariable(VariableAction->VariableName);
406     Возвращает FReply::Handled().BeginDragDrop(FOptimusEditorGraphDragAction_Variable::New(Action, VariableDesc))
408   Иначе
408     Если (Action->GetTypeId() == FOptimusSchemaAction_Resource::StaticGetTypeId())
410       Объявляет — FOptimusSchemaAction_Resource* ResourceAction = static_cast<FOptimusSchemaAction_Resource*>(Action.Get());
411       Объявляет — UOptimusResourceDescription* ResourceDesc = Editor->GetDeformer()->ResolveResource(ResourceAction->ResourceName);
413       Возвращает FReply::Handled().BeginDragDrop(FOptimusEditorGraphDragAction_Resource::New(Action, ResourceDesc))
416 Возвращает FReply::Unhandled()
```

<a id="sym-60355"></a>

## SOptimusEditorGraphExplorer::OnCategoryDragged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 420 · function

```
FReply SOptimusEditorGraphExplorer::OnCategoryDragged(const FText & InCategory,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–424

```
423 Возвращает FReply::Unhandled()
```

<a id="sym-60356"></a>

## SOptimusEditorGraphExplorer::OnActionSelected

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 427 · function

```
void SOptimusEditorGraphExplorer::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

AST · строки 427–485

```
432 Если (!(InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || InSelectionType == ESelectInfo::OnNavigation || InActions.Num() == 0))
437   Завершает вызов без значения
440 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
441 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action(InActions.Num() > 0 ? InActions[0] : nullptr);
443 Если (!ensure(Editor) || !Action.IsValid())
445   Завершает вызов без значения
448 Если (Action->GetTypeId() == FOptimusSchemaAction_Graph::StaticGetTypeId())
450   Объявляет — FOptimusSchemaAction_Graph* GraphAction = static_cast<FOptimusSchemaAction_Graph*>(Action.Get());
451   Объявляет — UOptimusNodeGraph* NodeGraph = Editor->GetDeformerInterface<IOptimusPathResolver>()->ResolveGraphPath(GraphAction->GraphPath);
453   Если (NodeGraph)
455     Вызывает Editor->InspectObject(NodeGraph)
458 Иначе
458   Если (Action->GetTypeId() == FOptimusSchemaAction_Binding::StaticGetTypeId())
460     Объявляет — FOptimusSchemaAction_Binding* BindingAction = static_cast<FOptimusSchemaAction_Binding*>(Action.Get());
461     Объявляет — UOptimusComponentSourceBinding* Binding = Editor->GetDeformer()->ResolveComponentBinding(BindingAction->BindingName);
462     Если (Binding)
464       Вызывает Editor->InspectObject(Binding)
467   Иначе
467     Если (Action->GetTypeId() == FOptimusSchemaAction_Resource::StaticGetTypeId())
469       Объявляет — FOptimusSchemaAction_Resource* ResourceAction = static_cast<FOptimusSchemaAction_Resource*>(Action.Get());
470       Объявляет — UOptimusResourceDescription* Resource = Editor->GetDeformer()->ResolveResource(ResourceAction->ResourceName);
471       Если (Resource)
473         Вызывает Editor->InspectObject(Resource)
476     Иначе
476       Если (Action->GetTypeId() == FOptimusSchemaAction_Variable::StaticGetTypeId())
478         Объявляет — FOptimusSchemaAction_Variable* VariableAction = static_cast<FOptimusSchemaAction_Variable*>(Action.Get());
479         Объявляет — UOptimusVariableDescription* Variable = Editor->GetDeformer()->ResolveVariable(VariableAction->VariableName);
480         Если (Variable)
482           Вызывает Editor->InspectObject(Variable)
```

<a id="sym-60357"></a>

## SOptimusEditorGraphExplorer::OnActionDoubleClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 487 · function

```
void SOptimusEditorGraphExplorer::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

AST · строки 487–508

```
489 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
491 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action(InActions.Num() > 0 ? InActions[0] : nullptr);
493 Если (!Editor || !Action.IsValid())
495   Завершает вызов без значения
498 Если (Action->GetTypeId() == FOptimusSchemaAction_Graph::StaticGetTypeId())
500   Объявляет — FOptimusSchemaAction_Graph* GraphAction = static_cast<FOptimusSchemaAction_Graph *>(Action.Get());
501   Объявляет — UOptimusNodeGraph *NodeGraph = Editor->GetDeformerInterface<IOptimusPathResolver>()->ResolveGraphPath(GraphAction->GraphPath);
503   Если (NodeGraph)
505     Вызывает Editor->SetEditGraph(NodeGraph)
```

<a id="sym-60358"></a>

## SOptimusEditorGraphExplorer::OnContextMenuOpening

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 511 · function

```
TSharedPtr<SWidget> SOptimusEditorGraphExplorer::OnContextMenuOpening()
```

AST · строки 511–534

```
513 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
514 Если (!Editor.IsValid())
516   Возвращает TSharedPtr<SWidget>()
519 Объявляет — FMenuBuilder MenuBuilder(/*Close after selection*/true, Editor->GetToolkitCommands());
521 Если (SelectionHasContextMenu())
523   Вызывает MenuBuilder.BeginSection("BasicOperations")
524   Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().OpenGraph)
525   Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().DeleteEntry)
526   Вызывает MenuBuilder.EndSection()
528 Иначе
530   Вызывает BuildAddNewMenu(MenuBuilder)
533 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-60359"></a>

## SOptimusEditorGraphExplorer::OnCategoryNameCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 537 · function

```
void SOptimusEditorGraphExplorer::OnCategoryNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit,TWeakPtr<struct FGraphActionNode> InAction)
```

AST · строки 537–539

```
538 Пустое тело функции.
```

<a id="sym-60360"></a>

## SOptimusEditorGraphExplorer::CanRequestRenameOnActionNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 542 · function

```
bool SOptimusEditorGraphExplorer::CanRequestRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNode) const
```

AST · строки 542–554

```
544 Объявляет — TSharedPtr<FGraphActionNode> SelectedNode = InSelectedNode.Pin();
545 Если (SelectedNode)
547   Если (SelectedNode->IsActionNode())
549     Возвращает CanRenameAction(SelectedNode->Action)
553 Возвращает false
```

<a id="sym-60361"></a>

## SOptimusEditorGraphExplorer::CanRenameAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 557 · function

```
bool SOptimusEditorGraphExplorer::CanRenameAction(TSharedPtr<FEdGraphSchemaAction> InAction) const
```

AST · строки 557–584

```
559 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
561 Если (Editor.IsValid() && InAction.IsValid())
563   Если (InAction->GetTypeId() == FOptimusSchemaAction_Graph::StaticGetTypeId())
565     Объявляет — FOptimusSchemaAction_Graph* GraphAction = static_cast<FOptimusSchemaAction_Graph *>(InAction.Get());
566     Объявляет — UOptimusNodeGraph *NodeGraph = Editor->GetDeformerInterface<IOptimusPathResolver>()->ResolveGraphPath(GraphAction->GraphPath);
568     Если (NodeGraph)
571       Возвращает NodeGraph->GetGraphType() == EOptimusNodeGraphType::ExternalTrigger
574   Иначе
574     Если (InAction->GetTypeId() == FOptimusSchemaAction_Binding::StaticGetTypeId() || InAction->GetTypeId() == FOptimusSchemaAction_Resource::StaticGetTypeId() || InAction->GetTypeId() == FOptimusSchemaAction_Variable::StaticGetTypeId())
579       Возвращает true
583 Возвращает false
```

<a id="sym-60362"></a>

## SOptimusEditorGraphExplorer::OnGetSectionTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 587 · function

```
FText SOptimusEditorGraphExplorer::OnGetSectionTitle(int32 InSectionID)
```

AST · строки 587–609

```
589 Выбор ветви — switch (EOptimusSchemaItemGroup(InSectionID))
591   Ветка EOptimusSchemaItemGroup::InvalidGroup
592     Вызывает ensureMsgf(false, TEXT("Invalid group"))
593     Выходит из ближайшего цикла или switch — break;
595   Ветка EOptimusSchemaItemGroup::Graphs
596     Возвращает NSLOCTEXT("GraphActionNode", "Graphs", "Graphs")
598   Ветка EOptimusSchemaItemGroup::Bindings
599     Возвращает NSLOCTEXT("GraphActionNode", "ComponentBindings", "Component Bindings")
601   Ветка EOptimusSchemaItemGroup::Resources
602     Возвращает NSLOCTEXT("GraphActionNode", "Resources", "Resources")
604   Ветка EOptimusSchemaItemGroup::Variables
605     Возвращает NSLOCTEXT("GraphActionNode", "Variables", "Variables")
608 Возвращает FText::GetEmpty()
```

<a id="sym-60363"></a>

## SOptimusEditorGraphExplorer::OnGetSectionWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 612 · function

```
TSharedRef<SWidget> SOptimusEditorGraphExplorer::OnGetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

AST · строки 612–733

```
614 Объявляет — FText AddNewTooltipText;
616 Выбор ветви — switch (EOptimusSchemaItemGroup(InSectionID))
618   Ветка EOptimusSchemaItemGroup::InvalidGroup
619     Вызывает ensureMsgf(false, TEXT("Invalid group"))
620     Выходит из ближайшего цикла или switch — break;
622   Ветка EOptimusSchemaItemGroup::Graphs
623     Записывает в AddNewTooltipText значение LOCTEXT("AddNewGraphTooltip", "Create a new graph")
624     Выходит из ближайшего цикла или switch — break;
626   Ветка EOptimusSchemaItemGroup::Bindings
627     Записывает в AddNewTooltipText значение LOCTEXT("AddNewBindingTooltip", "Create a new component binding")
628     Выходит из ближайшего цикла или switch — break;
630   Ветка EOptimusSchemaItemGroup::Resources
631     Записывает в AddNewTooltipText значение LOCTEXT("AddNewResourceTooltip", "Create a new shader resource")
632     Выходит из ближайшего цикла или switch — break;
634   Ветка EOptimusSchemaItemGroup::Variables
635     Записывает в AddNewTooltipText значение LOCTEXT("AddNewVariableTooltip", "Create a new externally visible variable")
636     Выходит из ближайшего цикла или switch — break;
639 Объявляет — TWeakPtr<SWidget> WeakRowWidget(RowWidget);
641 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
642 Объявляет — TSharedPtr<FUICommandList> ToolKitCommandList;
643 Если (Editor)
645   Записывает в ToolKitCommandList значение Editor->GetToolkitCommands()
648 Объявляет — TSharedPtr<FUICommandInfo> AddCommand;
649 Объявляет — TSharedPtr<SWidget> AddMenuWidget;
651 Выбор ветви — switch (EOptimusSchemaItemGroup(InSectionID))
653   Ветка EOptimusSchemaItemGroup::InvalidGroup
654     Вызывает checkNoEntry()
655     Возвращает SNullWidget::NullWidget
657   Ветка EOptimusSchemaItemGroup::Graphs
659     Объявляет — FMenuBuilder MenuBuilder(true, ToolKitCommandList);
660     Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().CreateSetupGraph)
661     Вызывает MenuBuilder.AddMenuEntry(FOptimusEditorGraphExplorerCommands::Get().CreateTriggerGraph)
662     Записывает в AddMenuWidget значение MenuBuilder.MakeWidget()
664     Выходит из ближайшего цикла или switch — break;
666   Ветка EOptimusSchemaItemGroup::Bindings
668     Объявляет — FMenuBuilder MenuBuilder(true, ToolKitCommandList);
669     Объявляет — TArray<const UOptimusComponentSource*> Sources = UOptimusComponentSource::GetAllSources();
670     Вызывает Algo::Sort(Sources, [](const UOptimusComponentSource* ItemA, const UOptimusComponentSource* ItemB) { return ItemA->GetDisplayName().CompareTo(ItemB->GetDisplayName()) < 0; })
674     Перебор — for (const UOptimusComponentSource* Source: Sources)
676       Объявляет — FUIAction Action(FExecuteAction::CreateSP(this, &SOptimusEditorGraphExplorer::OnCreateBinding, Source));
677       Вызывает MenuBuilder.AddMenuEntry(FText::Format(LOCTEXT("AddComponentBinding", "Create {0} Binding"), Source->GetDisplayName()), FText(), FSlateIcon(), Action)
679     Записывает в AddMenuWidget значение MenuBuilder.MakeWidget()
681     Выходит из ближайшего цикла или switch — break;
683   Ветка EOptimusSchemaItemGroup::Resources
684     Записывает в AddCommand значение FOptimusEditorGraphExplorerCommands::Get().CreateResource
685     Выходит из ближайшего цикла или switch — break;
687   Ветка EOptimusSchemaItemGroup::Variables
688     Записывает в AddCommand значение FOptimusEditorGraphExplorerCommands::Get().CreateVariable
689     Выходит из ближайшего цикла или switch — break;
692 Если (AddMenuWidget.IsValid())
694   Возвращает SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "ToolbarComboButton") .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .OnGetMenuContent_Lambda([AddMenuWidget]() { return AddMenuWidget.ToSharedRef(); }) .IsEnabled(this, &SOptimusEditorGraphExplorer::CanAddNewElementToSection, InSectionID) .HasDownArrow(false) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(AddNewTooltipText) ]
712 Иначе
712   Если (AddCommand.IsValid())
714     Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .OnClicked(this, &SOptimusEditorGraphExplorer::OnAddButtonClickedOnSection, InSectionID) .IsEnabled(this, &SOptimusEditorGraphExplorer::CanAddNewElementToSection, InSectionID) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(AddNewTooltipText) ]
729   Иначе
731     Возвращает SNullWidget::NullWidget
```

<a id="sym-60364"></a>

## SOptimusEditorGraphExplorer::OnGetSectionWidget::__anonf4bf71500402

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 671 · function

```
SOptimusEditorGraphExplorer::OnGetSectionWidget::__anonf4bf71500402(const UOptimusComponentSource* ItemA, const UOptimusComponentSource* ItemB)
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — []
672 Возвращает ItemA->GetDisplayName().CompareTo(ItemB->GetDisplayName()) < 0
```

<a id="sym-60365"></a>

## SOptimusEditorGraphExplorer::OnGetSectionWidget::__anonf4bf71500502

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 699 · function

```
SOptimusEditorGraphExplorer::OnGetSectionWidget::__anonf4bf71500502()
```

Лямбда AST · строки 699–699

```
699 Захват лямбды — [AddMenuWidget]
699 Возвращает AddMenuWidget.ToSharedRef()
```

<a id="sym-60366"></a>

## SOptimusEditorGraphExplorer::OnAddButtonClickedOnSection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 737 · function

```
FReply SOptimusEditorGraphExplorer::OnAddButtonClickedOnSection(int32 InSectionID)
```

AST · строки 737–763

```
739 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
740 Если (Editor.IsValid())
742   Выбор ветви — switch (EOptimusSchemaItemGroup(InSectionID))
744     Ветка EOptimusSchemaItemGroup::Graphs
746       Выходит из ближайшего цикла или switch — break;
748     Ветка EOptimusSchemaItemGroup::Bindings
749       Вызывает Editor->GetToolkitCommands()->ExecuteAction(FOptimusEditorGraphExplorerCommands::Get().CreateBinding.ToSharedRef())
750       Выходит из ближайшего цикла или switch — break;
752     Ветка EOptimusSchemaItemGroup::Resources
753       Вызывает Editor->GetToolkitCommands()->ExecuteAction(FOptimusEditorGraphExplorerCommands::Get().CreateResource.ToSharedRef())
754       Выходит из ближайшего цикла или switch — break;
756     Ветка EOptimusSchemaItemGroup::Variables
757       Вызывает Editor->GetToolkitCommands()->ExecuteAction(FOptimusEditorGraphExplorerCommands::Get().CreateVariable.ToSharedRef())
758       Выходит из ближайшего цикла или switch — break;
762 Возвращает FReply::Handled()
```

<a id="sym-60367"></a>

## SOptimusEditorGraphExplorer::CanAddNewElementToSection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 766 · function

```
bool SOptimusEditorGraphExplorer::CanAddNewElementToSection(int32 InSectionID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 766–769

```
768 Возвращает true
```

<a id="sym-60368"></a>

## SOptimusEditorGraphExplorer::OnToggleShowEmptySections

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 772 · function

```
void SOptimusEditorGraphExplorer::OnToggleShowEmptySections()
```

AST · строки 772–778

```
775 Записывает в bShowEmptySections значение !bShowEmptySections
777 Вызывает Refresh()
```

<a id="sym-60369"></a>

## SOptimusEditorGraphExplorer::IsShowingEmptySections

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 781 · function

```
bool SOptimusEditorGraphExplorer::IsShowingEmptySections() const
```

AST · строки 781–784

```
783 Возвращает bShowEmptySections
```

<a id="sym-60370"></a>

## SOptimusEditorGraphExplorer::GetFirstSelectedAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 787 · function

```
TSharedPtr<FEdGraphSchemaAction> SOptimusEditorGraphExplorer::GetFirstSelectedAction(FName InTypeName) const
```

AST · строки 787–802

```
791 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
792 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
794 Объявляет — TSharedPtr<FEdGraphSchemaAction> SelectedAction(SelectedActions.Num() > 0 ? SelectedActions[0] : nullptr);
795 Если (SelectedAction.IsValid() && (SelectedAction->GetTypeId() == InTypeName || InTypeName == NAME_None))
798   Возвращает SelectedActions[0]
801 Возвращает TSharedPtr<FEdGraphSchemaAction>()
```

<a id="sym-60371"></a>

## SOptimusEditorGraphExplorer::OnOpenGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 805 · function

```
void SOptimusEditorGraphExplorer::OnOpenGraph()
```

AST · строки 805–819

```
807 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
809 Если (Editor)
811   Объявляет — FOptimusSchemaAction_Graph* GraphAction = SelectionAsType<FOptimusSchemaAction_Graph>();
812   Объявляет — UOptimusNodeGraph* NodeGraph = Editor->GetDeformerInterface<IOptimusPathResolver>()->ResolveGraphPath(GraphAction->GraphPath);
814   Если (NodeGraph)
816     Вызывает Editor->SetEditGraph(NodeGraph)
```

<a id="sym-60372"></a>

## SOptimusEditorGraphExplorer::CanOpenGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 822 · function

```
bool SOptimusEditorGraphExplorer::CanOpenGraph()
```

AST · строки 822–825

```
824 Возвращает SelectionAsType<FOptimusSchemaAction_Graph>() != nullptr
```

<a id="sym-60373"></a>

## SOptimusEditorGraphExplorer::OnCreateSetupGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 828 · function

```
void SOptimusEditorGraphExplorer::OnCreateSetupGraph()
```

AST · строки 828–840

```
830 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
831 Если (Editor)
833   Объявляет — UOptimusDeformer* Deformer = Editor->GetDeformer();
835   Если (Deformer)
837     Вызывает Deformer->AddSetupGraph()
```

<a id="sym-60374"></a>

## SOptimusEditorGraphExplorer::CanCreateSetupGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 843 · function

```
bool SOptimusEditorGraphExplorer::CanCreateSetupGraph()
```

AST · строки 843–853

```
845 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
846 Если (Editor)
848   Объявляет — const TArray<UOptimusNodeGraph *> Graphs = Editor->GetDeformer()->GetGraphs();
849   Возвращает Graphs[0]->GetGraphType() != EOptimusNodeGraphType::Setup
852 Возвращает false
```

<a id="sym-60375"></a>

## SOptimusEditorGraphExplorer::OnCreateTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 856 · function

```
void SOptimusEditorGraphExplorer::OnCreateTriggerGraph()
```

AST · строки 856–868

```
858 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
859 Если (Editor)
861   Объявляет — UOptimusDeformer* Deformer = Editor->GetDeformer();
863   Если (Deformer)
865     Вызывает Deformer->AddTriggerGraph(TEXT("TriggerGraph"))
```

<a id="sym-60376"></a>

## SOptimusEditorGraphExplorer::CanCreateTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 871 · function

```
bool SOptimusEditorGraphExplorer::CanCreateTriggerGraph()
```

Возвращает результат OptimusEditor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает OptimusEditor.IsValid()
```

<a id="sym-60377"></a>

## SOptimusEditorGraphExplorer::OnCreateBinding

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 877 · function

```
void SOptimusEditorGraphExplorer::OnCreateBinding(const UOptimusComponentSource * InComponentSource)
```

AST · строки 877–890

```
879 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
880 Если (Editor)
882   Объявляет — UOptimusDeformer* Deformer = Editor->GetDeformer();
884   Если (Deformer)
887     Вызывает Deformer->AddComponentBinding(InComponentSource)
```

<a id="sym-60378"></a>

## SOptimusEditorGraphExplorer::CanCreateResource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 893 · function

```
bool SOptimusEditorGraphExplorer::CanCreateResource()
```

Возвращает результат OptimusEditor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает OptimusEditor.IsValid()
```

<a id="sym-60379"></a>

## SOptimusEditorGraphExplorer::OnCreateResource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 899 · function

```
void SOptimusEditorGraphExplorer::OnCreateResource()
```

AST · строки 899–912

```
901 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
902 Если (Editor)
904   Объявляет — UOptimusDeformer* Deformer = Editor->GetDeformer();
906   Если (Deformer)
909     Вызывает Deformer->AddResource(FOptimusDataTypeRef())
```

<a id="sym-60380"></a>

## SOptimusEditorGraphExplorer::CanCreateBinding

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 915 · function

```
bool SOptimusEditorGraphExplorer::CanCreateBinding()
```

Возвращает результат OptimusEditor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает OptimusEditor.IsValid()
```

<a id="sym-60381"></a>

## SOptimusEditorGraphExplorer::OnCreateVariable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 921 · function

```
void SOptimusEditorGraphExplorer::OnCreateVariable()
```

AST · строки 921–934

```
923 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
924 Если (Editor)
926   Объявляет — UOptimusDeformer* Deformer = Editor->GetDeformer();
928   Если (Deformer)
931     Вызывает Deformer->AddVariable(FOptimusDataTypeRef())
```

<a id="sym-60382"></a>

## SOptimusEditorGraphExplorer::CanCreateVariable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 937 · function

```
bool SOptimusEditorGraphExplorer::CanCreateVariable()
```

Возвращает результат OptimusEditor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает OptimusEditor.IsValid()
```

<a id="sym-60383"></a>

## SOptimusEditorGraphExplorer::OnDeleteEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 943 · function

```
void SOptimusEditorGraphExplorer::OnDeleteEntry()
```

AST · строки 943–987

```
945 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
947 Если (Editor)
949   Объявляет — UOptimusDeformer* Deformer = Editor->GetDeformer();
951   Если (FOptimusSchemaAction_Graph* GraphAction = SelectionAsType<FOptimusSchemaAction_Graph>())
953     Объявляет — UOptimusNodeGraph* NodeGraph = Deformer->ResolveGraphPath(GraphAction->GraphPath);
955     Если (NodeGraph)
957       Вызывает Deformer->RemoveGraph(NodeGraph)
960   Иначе
960     Если (FOptimusSchemaAction_Binding* BindingAction = SelectionAsType<FOptimusSchemaAction_Binding>())
962       Объявляет — UOptimusComponentSourceBinding* Binding = Deformer->ResolveComponentBinding(BindingAction->BindingName);
964       Если (Binding)
966         Вызывает Deformer->RemoveComponentBinding(Binding)
969     Иначе
969       Если (FOptimusSchemaAction_Resource* ResourceAction = SelectionAsType<FOptimusSchemaAction_Resource>())
971         Объявляет — UOptimusResourceDescription* Resource = Deformer->ResolveResource(ResourceAction->ResourceName);
973         Если (Resource)
975           Вызывает Deformer->RemoveResource(Resource)
978       Иначе
978         Если (FOptimusSchemaAction_Variable* VariableAction = SelectionAsType<FOptimusSchemaAction_Variable>())
980           Объявляет — UOptimusVariableDescription* Variable = Editor->GetDeformer()->ResolveVariable(VariableAction->VariableName);
981           Если (Variable)
983             Вызывает Deformer->RemoveVariable(Variable)
```

<a id="sym-60384"></a>

## SOptimusEditorGraphExplorer::CanDeleteEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 990 · function

```
bool SOptimusEditorGraphExplorer::CanDeleteEntry()
```

AST · строки 990–1014

```
992 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
994 Если (Editor)
996   Если (FOptimusSchemaAction_Graph* GraphAction = SelectionAsType<FOptimusSchemaAction_Graph>())
998     Объявляет — UOptimusNodeGraph* NodeGraph = Editor->GetDeformerInterface<IOptimusPathResolver>()->ResolveGraphPath(GraphAction->GraphPath);
1000     Если (NodeGraph)
1003       Возвращает NodeGraph->GetGraphType() != EOptimusNodeGraphType::Update
1006   Иначе
1006     Если (SelectionAsType<FOptimusSchemaAction_Binding>() || SelectionAsType<FOptimusSchemaAction_Resource>() || SelectionAsType<FOptimusSchemaAction_Variable>())
1010       Возвращает true
1013 Возвращает false
```

<a id="sym-60385"></a>

## SOptimusEditorGraphExplorer::OnRenameEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 1017 · function

```
void SOptimusEditorGraphExplorer::OnRenameEntry()
```

Передаёт управление GraphActionMenu->OnRequestRenameOnActionNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1017–1020

```
1019 Вызывает GraphActionMenu->OnRequestRenameOnActionNode()
```

<a id="sym-60386"></a>

## SOptimusEditorGraphExplorer::CanRenameEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 1023 · function

```
bool SOptimusEditorGraphExplorer::CanRenameEntry()
```

AST · строки 1023–1026

```
1025 Возвращает CanRenameAction(GetFirstSelectedAction(NAME_None))
```

<a id="sym-60387"></a>

## SOptimusEditorGraphExplorer::IsEditingMode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 1029 · function

```
bool SOptimusEditorGraphExplorer::IsEditingMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1029–1032

```
1031 Возвращает true
```

<a id="sym-60388"></a>

## SOptimusEditorGraphExplorer::SelectionHasContextMenu

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.cpp, строка 1035 · function

```
bool SOptimusEditorGraphExplorer::SelectionHasContextMenu() const
```

AST · строки 1035–1040

```
1037 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
1038 Вызывает GraphActionMenu->GetSelectedActions(SelectedActions)
1039 Возвращает SelectedActions.Num() > 0
```

<a id="sym-60389"></a>

## FOptimusEditorGraphExplorerCommands::FOptimusEditorGraphExplorerCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 27 · prototype

```
FOptimusEditorGraphExplorerCommands::FOptimusEditorGraphExplorerCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60337)

<a id="sym-60390"></a>

## FOptimusEditorGraphExplorerCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 39 · prototype

```
void FOptimusEditorGraphExplorerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60338)

<a id="sym-60391"></a>

## SOptimusEditorGraphExplorer::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 46 · function

```
SOptimusEditorGraphExplorer::SLATE_BEGIN_ARGS(SOptimusEditorGraphExplorer)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-60392"></a>

## SOptimusEditorGraphExplorer::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 47 · prototype

```
SOptimusEditorGraphExplorer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-60393"></a>

## SOptimusEditorGraphExplorer::~SOptimusEditorGraphExplorer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 50 · prototype

```
SOptimusEditorGraphExplorer::~SOptimusEditorGraphExplorer()
```

[Разбор связанной реализации](symbols-0061.md#sym-60340)

<a id="sym-60394"></a>

## SOptimusEditorGraphExplorer::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 53 · prototype

```
void SOptimusEditorGraphExplorer::Refresh()
```

[Разбор связанной реализации](symbols-0061.md#sym-60341)

Комментарий исходника

```
Refresh the graph action menu.
```

<a id="sym-60395"></a>

## SOptimusEditorGraphExplorer::SetFocusedGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 54 · function

```
void SOptimusEditorGraphExplorer::SetFocusedGraph(UOptimusEditorGraph * InEditorGraph)
```

Выполняет присваивание EditorGraph из InEditorGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в EditorGraph значение InEditorGraph
```

<a id="sym-60396"></a>

## SOptimusEditorGraphExplorer::Tick

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 58 · prototype

```
void SOptimusEditorGraphExplorer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0061.md#sym-60342)

<a id="sym-60397"></a>

## SOptimusEditorGraphExplorer::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 61 · prototype

```
void SOptimusEditorGraphExplorer::RegisterCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60343)

<a id="sym-60398"></a>

## SOptimusEditorGraphExplorer::CreateWidgets

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 62 · prototype

```
void SOptimusEditorGraphExplorer::CreateWidgets()
```

[Разбор связанной реализации](symbols-0061.md#sym-60345)

<a id="sym-60399"></a>

## SOptimusEditorGraphExplorer::CreateAddNewMenuWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 64 · prototype

```
TSharedRef<SWidget> SOptimusEditorGraphExplorer::CreateAddNewMenuWidget()
```

[Разбор связанной реализации](symbols-0061.md#sym-60348)

<a id="sym-60400"></a>

## SOptimusEditorGraphExplorer::BuildAddNewMenu

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 66 · prototype

```
void SOptimusEditorGraphExplorer::BuildAddNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0061.md#sym-60349)

<a id="sym-60401"></a>

## SOptimusEditorGraphExplorer::OnCreateWidgetForAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 68 · prototype

```
TSharedRef<SWidget> SOptimusEditorGraphExplorer::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0061.md#sym-60350)

<a id="sym-60402"></a>

## SOptimusEditorGraphExplorer::CollectAllActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 69 · prototype

```
void SOptimusEditorGraphExplorer::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0061.md#sym-60351)

<a id="sym-60403"></a>

## SOptimusEditorGraphExplorer::CollectChildGraphActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 70 · prototype

```
void SOptimusEditorGraphExplorer::CollectChildGraphActions(FGraphActionListBuilderBase & OutAllActions,const UOptimusNodeGraph * InParentGraph,const FText & InParentGraphCategory)
```

[Разбор связанной реализации](symbols-0061.md#sym-60352)

<a id="sym-60404"></a>

## SOptimusEditorGraphExplorer::CollectStaticSections

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 71 · prototype

```
void SOptimusEditorGraphExplorer::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

[Разбор связанной реализации](symbols-0061.md#sym-60353)

<a id="sym-60405"></a>

## SOptimusEditorGraphExplorer::OnActionDragged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 73 · prototype

```
FReply SOptimusEditorGraphExplorer::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0061.md#sym-60354)

<a id="sym-60406"></a>

## SOptimusEditorGraphExplorer::OnCategoryDragged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 74 · prototype

```
FReply SOptimusEditorGraphExplorer::OnCategoryDragged(const FText & InCategory,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0061.md#sym-60355)

<a id="sym-60407"></a>

## SOptimusEditorGraphExplorer::OnActionSelected

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 75 · prototype

```
void SOptimusEditorGraphExplorer::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60356)

<a id="sym-60408"></a>

## SOptimusEditorGraphExplorer::OnActionDoubleClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 77 · prototype

```
void SOptimusEditorGraphExplorer::OnActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

[Разбор связанной реализации](symbols-0061.md#sym-60357)

<a id="sym-60409"></a>

## SOptimusEditorGraphExplorer::OnContextMenuOpening

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 78 · prototype

```
TSharedPtr<SWidget> SOptimusEditorGraphExplorer::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0061.md#sym-60358)

<a id="sym-60410"></a>

## SOptimusEditorGraphExplorer::OnCategoryNameCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 79 · prototype

```
void SOptimusEditorGraphExplorer::OnCategoryNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit,TWeakPtr<struct FGraphActionNode> InAction)
```

[Разбор связанной реализации](symbols-0061.md#sym-60359)

<a id="sym-60411"></a>

## SOptimusEditorGraphExplorer::CanRequestRenameOnActionNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 80 · prototype

```
bool SOptimusEditorGraphExplorer::CanRequestRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNode) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60360)

<a id="sym-60412"></a>

## SOptimusEditorGraphExplorer::CanRenameAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 81 · prototype

```
bool SOptimusEditorGraphExplorer::CanRenameAction(TSharedPtr<FEdGraphSchemaAction> InAction) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60361)

<a id="sym-60413"></a>

## SOptimusEditorGraphExplorer::OnGetSectionTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 84 · prototype

```
FText SOptimusEditorGraphExplorer::OnGetSectionTitle(int32 InSectionID)
```

[Разбор связанной реализации](symbols-0061.md#sym-60362)

<a id="sym-60414"></a>

## SOptimusEditorGraphExplorer::OnGetSectionWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 85 · prototype

```
TSharedRef<SWidget> SOptimusEditorGraphExplorer::OnGetSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

[Разбор связанной реализации](symbols-0061.md#sym-60363)

<a id="sym-60415"></a>

## SOptimusEditorGraphExplorer::OnAddButtonClickedOnSection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 87 · prototype

```
FReply SOptimusEditorGraphExplorer::OnAddButtonClickedOnSection(int32 InSectionID)
```

[Разбор связанной реализации](symbols-0061.md#sym-60366)

<a id="sym-60416"></a>

## SOptimusEditorGraphExplorer::CanAddNewElementToSection

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 88 · prototype

```
bool SOptimusEditorGraphExplorer::CanAddNewElementToSection(int32 InSectionID) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60367)

<a id="sym-60417"></a>

## SOptimusEditorGraphExplorer::OnToggleShowEmptySections

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 91 · prototype

```
void SOptimusEditorGraphExplorer::OnToggleShowEmptySections()
```

[Разбор связанной реализации](symbols-0061.md#sym-60368)

Комментарий исходника

```
Support functions for view options for Show Empty Sections
```

<a id="sym-60418"></a>

## SOptimusEditorGraphExplorer::IsShowingEmptySections

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 92 · prototype

```
bool SOptimusEditorGraphExplorer::IsShowingEmptySections() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60369)

<a id="sym-60419"></a>

## SOptimusEditorGraphExplorer::SelectionAsType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 95 · function

```
SchemaActionType * SOptimusEditorGraphExplorer::SelectionAsType() const
```

AST · строки 95–98

```
97 Возвращает static_cast<SchemaActionType*>(GetFirstSelectedAction(SchemaActionType::StaticGetTypeId()).Get())
```

<a id="sym-60420"></a>

## SOptimusEditorGraphExplorer::GetFirstSelectedAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 100 · prototype

```
TSharedPtr<FEdGraphSchemaAction> SOptimusEditorGraphExplorer::GetFirstSelectedAction(FName InTypeName) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60370)

<a id="sym-60421"></a>

## SOptimusEditorGraphExplorer::OnOpenGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 105 · prototype

```
void SOptimusEditorGraphExplorer::OnOpenGraph()
```

[Разбор связанной реализации](symbols-0061.md#sym-60371)

Комментарий исходника

```
Command functions
```

<a id="sym-60422"></a>

## SOptimusEditorGraphExplorer::CanOpenGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 106 · prototype

```
bool SOptimusEditorGraphExplorer::CanOpenGraph()
```

[Разбор связанной реализации](symbols-0061.md#sym-60372)

<a id="sym-60423"></a>

## SOptimusEditorGraphExplorer::OnCreateSetupGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 108 · prototype

```
void SOptimusEditorGraphExplorer::OnCreateSetupGraph()
```

[Разбор связанной реализации](symbols-0061.md#sym-60373)

<a id="sym-60424"></a>

## SOptimusEditorGraphExplorer::CanCreateSetupGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 109 · prototype

```
bool SOptimusEditorGraphExplorer::CanCreateSetupGraph()
```

[Разбор связанной реализации](symbols-0061.md#sym-60374)

<a id="sym-60425"></a>

## SOptimusEditorGraphExplorer::OnCreateTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 111 · prototype

```
void SOptimusEditorGraphExplorer::OnCreateTriggerGraph()
```

[Разбор связанной реализации](symbols-0061.md#sym-60375)

<a id="sym-60426"></a>

## SOptimusEditorGraphExplorer::CanCreateTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 112 · prototype

```
bool SOptimusEditorGraphExplorer::CanCreateTriggerGraph()
```

[Разбор связанной реализации](symbols-0061.md#sym-60376)

<a id="sym-60427"></a>

## SOptimusEditorGraphExplorer::OnCreateBinding

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 114 · prototype

```
void SOptimusEditorGraphExplorer::OnCreateBinding(const UOptimusComponentSource * InComponentSource)
```

[Разбор связанной реализации](symbols-0061.md#sym-60377)

<a id="sym-60428"></a>

## SOptimusEditorGraphExplorer::CanCreateBinding

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 115 · prototype

```
bool SOptimusEditorGraphExplorer::CanCreateBinding()
```

[Разбор связанной реализации](symbols-0061.md#sym-60380)

<a id="sym-60429"></a>

## SOptimusEditorGraphExplorer::OnCreateResource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 117 · prototype

```
void SOptimusEditorGraphExplorer::OnCreateResource()
```

[Разбор связанной реализации](symbols-0061.md#sym-60379)

<a id="sym-60430"></a>

## SOptimusEditorGraphExplorer::CanCreateResource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 118 · prototype

```
bool SOptimusEditorGraphExplorer::CanCreateResource()
```

[Разбор связанной реализации](symbols-0061.md#sym-60378)

<a id="sym-60431"></a>

## SOptimusEditorGraphExplorer::OnCreateVariable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 120 · prototype

```
void SOptimusEditorGraphExplorer::OnCreateVariable()
```

[Разбор связанной реализации](symbols-0061.md#sym-60381)

<a id="sym-60432"></a>

## SOptimusEditorGraphExplorer::CanCreateVariable

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 121 · prototype

```
bool SOptimusEditorGraphExplorer::CanCreateVariable()
```

[Разбор связанной реализации](symbols-0061.md#sym-60382)

<a id="sym-60433"></a>

## SOptimusEditorGraphExplorer::OnDeleteEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 123 · prototype

```
void SOptimusEditorGraphExplorer::OnDeleteEntry()
```

[Разбор связанной реализации](symbols-0061.md#sym-60383)

<a id="sym-60434"></a>

## SOptimusEditorGraphExplorer::CanDeleteEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 124 · prototype

```
bool SOptimusEditorGraphExplorer::CanDeleteEntry()
```

[Разбор связанной реализации](symbols-0061.md#sym-60384)

<a id="sym-60435"></a>

## SOptimusEditorGraphExplorer::OnRenameEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 126 · prototype

```
void SOptimusEditorGraphExplorer::OnRenameEntry()
```

[Разбор связанной реализации](symbols-0061.md#sym-60385)

<a id="sym-60436"></a>

## SOptimusEditorGraphExplorer::CanRenameEntry

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 127 · prototype

```
bool SOptimusEditorGraphExplorer::CanRenameEntry()
```

[Разбор связанной реализации](symbols-0061.md#sym-60386)

<a id="sym-60437"></a>

## SOptimusEditorGraphExplorer::IsEditingMode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 129 · prototype

```
bool SOptimusEditorGraphExplorer::IsEditingMode() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60387)

<a id="sym-60438"></a>

## SOptimusEditorGraphExplorer::SelectionHasContextMenu

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorer.h, строка 131 · prototype

```
bool SOptimusEditorGraphExplorer::SelectionHasContextMenu() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60388)

<a id="sym-60439"></a>

## GetIconAndColorFromDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 20 · function

```
bool GetIconAndColorFromDataType(FOptimusDataTypeHandle InDataType,const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,FSlateBrush const * & OutSecondaryBrush,FSlateColor & OutSecondaryColor)
```

AST · строки 20–41

```
28 Если (InDataType)
30   Объявляет — FEdGraphPinType PinType = UOptimusEditorGraphSchema::GetPinTypeFromDataType(InDataType);
32   Записывает в OutPrimaryBrush значение UOptimusEditorGraphSchema::GetIconFromPinType(PinType)
33   Записывает в OutIconColor значение UOptimusEditorGraphSchema::GetColorFromPinType(PinType)
34   Записывает в OutSecondaryBrush значение nullptr
35   Возвращает true
37 Иначе
39   Возвращает false
```

<a id="sym-60440"></a>

## FOptimusEditorGraphDragAction_Binding::New

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 44 · function

```
TSharedRef<FOptimusEditorGraphDragAction_Binding> FOptimusEditorGraphDragAction_Binding::New(TSharedPtr<FEdGraphSchemaAction> InAction,UOptimusComponentSourceBinding * InBinding)
```

AST · строки 44–55

```
49 Объявляет — TSharedRef<FOptimusEditorGraphDragAction_Binding> Operation = MakeShared<FOptimusEditorGraphDragAction_Binding>();
51 Записывает в Operation->SourceAction значение InAction
52 Записывает в Operation->WeakBinding значение InBinding
53 Вызывает Operation->Construct()
54 Возвращает Operation
```

<a id="sym-60441"></a>

## FOptimusEditorGraphDragAction_Binding::DroppedOnPanel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 58 · function

```
FReply FOptimusEditorGraphDragAction_Binding::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

AST · строки 58–87

```
65 Если (!InGraph.GetSchema()->IsA<UOptimusEditorGraphSchema>())
67   Возвращает FReply::Unhandled()
70 Объявляет — UOptimusComponentSourceBinding* Binding = WeakBinding.Get();
71 Если (!Binding)
73   Возвращает FReply::Unhandled()
76 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(&InGraph);
77 Если (!ensure(Graph))
79   Возвращает FReply::Unhandled()
82 Объявляет — UOptimusNodeGraph* ModelGraph = Graph->GetModelGraph();
84 Вызывает ModelGraph->AddComponentBindingGetNode(Binding, FDeprecateSlateVector2D(InGraphPosition))
86 Возвращает FReply::Handled()
```

<a id="sym-60442"></a>

## FOptimusEditorGraphDragAction_Variable::New

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 90 · function

```
TSharedRef<FOptimusEditorGraphDragAction_Variable> FOptimusEditorGraphDragAction_Variable::New(TSharedPtr<FEdGraphSchemaAction> InAction,UOptimusVariableDescription * InVariableDesc)
```

AST · строки 90–101

```
95 Объявляет — TSharedRef<FOptimusEditorGraphDragAction_Variable> Operation = MakeShared<FOptimusEditorGraphDragAction_Variable>();
97 Записывает в Operation->SourceAction значение InAction
98 Записывает в Operation->WeakVariableDesc значение InVariableDesc
99 Вызывает Operation->Construct()
100 Возвращает Operation
```

<a id="sym-60443"></a>

## FOptimusEditorGraphDragAction_Variable::HoverTargetChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 104 · function

```
void FOptimusEditorGraphDragAction_Variable::HoverTargetChanged()
```

Передаёт управление FGraphSchemaActionDragDropAction::HoverTargetChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает FGraphSchemaActionDragDropAction::HoverTargetChanged()
```

<a id="sym-60444"></a>

## FOptimusEditorGraphDragAction_Variable::DroppedOnPanel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 110 · function

```
FReply FOptimusEditorGraphDragAction_Variable::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

AST · строки 110–139

```
117 Если (!InGraph.GetSchema()->IsA<UOptimusEditorGraphSchema>())
119   Возвращает FReply::Unhandled()
122 Объявляет — UOptimusVariableDescription* VariableDesc = WeakVariableDesc.Get();
123 Если (!VariableDesc)
125   Возвращает FReply::Unhandled()
128 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(&InGraph);
129 Если (!ensure(Graph))
131   Возвращает FReply::Unhandled()
134 Объявляет — UOptimusNodeGraph* ModelGraph = Graph->GetModelGraph();
136 Вызывает ModelGraph->AddVariableGetNode(VariableDesc, FDeprecateSlateVector2D(InGraphPosition))
138 Возвращает FReply::Handled()
```

<a id="sym-60445"></a>

## FOptimusEditorGraphDragAction_Variable::GetDefaultStatusSymbol

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 142 · function

```
void FOptimusEditorGraphDragAction_Variable::GetDefaultStatusSymbol(const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,FSlateBrush const * & OutSecondaryBrush,FSlateColor & OutSecondaryColor) const
```

AST · строки 142–150

```
144 Объявляет — UOptimusVariableDescription* VariableDesc = WeakVariableDesc.Get();
145 Если (!VariableDesc || !GetIconAndColorFromDataType(VariableDesc->DataType.Resolve(), OutPrimaryBrush, OutIconColor, OutSecondaryBrush, OutSecondaryColor))
148   Возвращает FGraphSchemaActionDragDropAction::GetDefaultStatusSymbol(OutPrimaryBrush, OutIconColor, OutSecondaryBrush, OutSecondaryColor)
```

<a id="sym-60446"></a>

## FOptimusEditorGraphDragAction_Resource::New

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 153 · function

```
TSharedRef<FOptimusEditorGraphDragAction_Resource> FOptimusEditorGraphDragAction_Resource::New(TSharedPtr<FEdGraphSchemaAction> InAction,UOptimusResourceDescription * InResourceDesc)
```

AST · строки 153–164

```
158 Объявляет — TSharedRef<FOptimusEditorGraphDragAction_Resource> Operation = MakeShared<FOptimusEditorGraphDragAction_Resource>();
160 Записывает в Operation->SourceAction значение InAction
161 Записывает в Operation->WeakResourceDesc значение InResourceDesc
162 Вызывает Operation->Construct()
163 Возвращает Operation
```

<a id="sym-60447"></a>

## FOptimusEditorGraphDragAction_Resource::HoverTargetChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 167 · function

```
void FOptimusEditorGraphDragAction_Resource::HoverTargetChanged()
```

Передаёт управление FGraphSchemaActionDragDropAction::HoverTargetChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает FGraphSchemaActionDragDropAction::HoverTargetChanged()
```

<a id="sym-60448"></a>

## FOptimusEditorGraphDragAction_Resource::DroppedOnPanel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 173 · function

```
FReply FOptimusEditorGraphDragAction_Resource::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

AST · строки 173–246

```
180 Если (!InGraph.GetSchema()->IsA<UOptimusEditorGraphSchema>())
182   Возвращает FReply::Unhandled()
185 Объявляет — UOptimusResourceDescription *ResourceDesc = WeakResourceDesc.Get();
186 Если (!ResourceDesc)
188   Возвращает FReply::Unhandled()
191 Объявляет — UOptimusEditorGraph *Graph = Cast<UOptimusEditorGraph>(&InGraph);
192 Если (!ensure(Graph))
194   Возвращает FReply::Unhandled()
197 Объявляет — UOptimusNodeGraph *ModelGraph = Graph->GetModelGraph();
199 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
200 Объявляет — const FText ResourceNameText = FText::FromName(ResourceDesc->ResourceName);
202 Вызывает MenuBuilder.BeginSection("OptimusResourceDroppedOn", ResourceNameText)
204 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CreateResource", "Get/Set {0}"), ResourceNameText), FText::Format(LOCTEXT("CreateResourceToolTip", "Create Getter/Setter for resource '{0}'"), ResourceNameText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ModelGraph, ResourceDesc, InGraphPosition]() { ModelGraph->AddResourceNode(ResourceDesc, FDeprecateSlateVector2D(InGraphPosition)); }), FCanExecuteAction()))
214 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CreateGetResource", "Get {0}"), ResourceNameText), FText::Format(LOCTEXT("CreateGetResourceToolTip", "Create Getter for resource '{0}'"), ResourceNameText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ModelGraph, ResourceDesc, InGraphPosition]() { ModelGraph->AddResourceGetNode(ResourceDesc, FDeprecateSlateVector2D(InGraphPosition)); }), FCanExecuteAction()))
224 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CreateSetResource", "Set {0}"), ResourceNameText), FText::Format(LOCTEXT("CreateSetResourceToolTip", "Create Setter for resource '{0}'"), ResourceNameText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ModelGraph, ResourceDesc, InGraphPosition]() { ModelGraph->AddResourceSetNode(ResourceDesc, FDeprecateSlateVector2D(InGraphPosition)); }), FCanExecuteAction()))
234 Вызывает MenuBuilder.EndSection()
236 Объявляет — TSharedRef<SWidget> PanelWidget = InPanel;
238 Вызывает FSlateApplication::Get().PushMenu( PanelWidget, FWidgetPath(), MenuBuilder.MakeWidget(), InScreenPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
245 Возвращает FReply::Handled()
```

<a id="sym-60449"></a>

## FOptimusEditorGraphDragAction_Resource::DroppedOnPanel::__anond6c2f9410102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 209 · function

```
FOptimusEditorGraphDragAction_Resource::DroppedOnPanel::__anond6c2f9410102()
```

Лямбда AST · строки 209–211

```
209 Захват лямбды — [ModelGraph, ResourceDesc, InGraphPosition]
210 Вызывает ModelGraph->AddResourceNode(ResourceDesc, FDeprecateSlateVector2D(InGraphPosition))
```

<a id="sym-60450"></a>

## FOptimusEditorGraphDragAction_Resource::DroppedOnPanel::__anond6c2f9410202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 219 · function

```
FOptimusEditorGraphDragAction_Resource::DroppedOnPanel::__anond6c2f9410202()
```

Лямбда AST · строки 219–221

```
219 Захват лямбды — [ModelGraph, ResourceDesc, InGraphPosition]
220 Вызывает ModelGraph->AddResourceGetNode(ResourceDesc, FDeprecateSlateVector2D(InGraphPosition))
```

<a id="sym-60451"></a>

## FOptimusEditorGraphDragAction_Resource::DroppedOnPanel::__anond6c2f9410302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 229 · function

```
FOptimusEditorGraphDragAction_Resource::DroppedOnPanel::__anond6c2f9410302()
```

Лямбда AST · строки 229–231

```
229 Захват лямбды — [ModelGraph, ResourceDesc, InGraphPosition]
230 Вызывает ModelGraph->AddResourceSetNode(ResourceDesc, FDeprecateSlateVector2D(InGraphPosition))
```

<a id="sym-60452"></a>

## FOptimusEditorGraphDragAction_Resource::GetDefaultStatusSymbol

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.cpp, строка 249 · function

```
void FOptimusEditorGraphDragAction_Resource::GetDefaultStatusSymbol(const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,FSlateBrush const * & OutSecondaryBrush,FSlateColor & OutSecondaryColor) const
```

AST · строки 249–262

```
256 Объявляет — UOptimusResourceDescription *ResourceDesc = WeakResourceDesc.Get();
257 Если (!ResourceDesc || !GetIconAndColorFromDataType(ResourceDesc->DataType.Resolve(), OutPrimaryBrush, OutIconColor, OutSecondaryBrush, OutSecondaryColor) )
260   Возвращает FGraphSchemaActionDragDropAction::GetDefaultStatusSymbol(OutPrimaryBrush, OutIconColor, OutSecondaryBrush, OutSecondaryColor)
```

<a id="sym-60453"></a>

## FOptimusEditorGraphDragAction_Binding::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 19 · prototype

```
FOptimusEditorGraphDragAction_Binding::DRAG_DROP_OPERATOR_TYPE(FOptimusEditorGraphDragAction_Binding,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-60454"></a>

## FOptimusEditorGraphDragAction_Binding::DroppedOnPanel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 27 · prototype

```
FReply FOptimusEditorGraphDragAction_Binding::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

[Разбор связанной реализации](symbols-0061.md#sym-60441)

Комментарий исходника

```
FGraphEditorDragDropAction overrides
```

<a id="sym-60455"></a>

## FOptimusEditorGraphDragAction_Variable::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 43 · prototype

```
FOptimusEditorGraphDragAction_Variable::DRAG_DROP_OPERATOR_TYPE(FOptimusEditorGraphDragAction_Variable,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-60456"></a>

## FOptimusEditorGraphDragAction_Variable::HoverTargetChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 51 · prototype

```
void FOptimusEditorGraphDragAction_Variable::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0061.md#sym-60443)

Комментарий исходника

```
FGraphEditorDragDropAction overrides
```

<a id="sym-60457"></a>

## FOptimusEditorGraphDragAction_Variable::DroppedOnPanel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 52 · prototype

```
FReply FOptimusEditorGraphDragAction_Variable::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

[Разбор связанной реализации](symbols-0061.md#sym-60444)

<a id="sym-60458"></a>

## FOptimusEditorGraphDragAction_Variable::GetDefaultStatusSymbol

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 61 · prototype

```
void FOptimusEditorGraphDragAction_Variable::GetDefaultStatusSymbol(const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,FSlateBrush const * & OutSecondaryBrush,FSlateColor & OutSecondaryColor) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60445)

<a id="sym-60459"></a>

## FOptimusEditorGraphDragAction_Resource::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 79 · prototype

```
FOptimusEditorGraphDragAction_Resource::DRAG_DROP_OPERATOR_TYPE(FOptimusEditorGraphDragAction_Resource,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-60460"></a>

## FOptimusEditorGraphDragAction_Resource::HoverTargetChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 86 · prototype

```
void FOptimusEditorGraphDragAction_Resource::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0061.md#sym-60447)

Комментарий исходника

```
FGraphEditorDragDropAction overrides
```

<a id="sym-60461"></a>

## FOptimusEditorGraphDragAction_Resource::DroppedOnPanel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 87 · prototype

```
FReply FOptimusEditorGraphDragAction_Resource::DroppedOnPanel(const TSharedRef<SWidget> & InPanel,const FVector2f & InScreenPosition,const FVector2f & InGraphPosition,UEdGraph & InGraph)
```

[Разбор связанной реализации](symbols-0061.md#sym-60448)

<a id="sym-60462"></a>

## FOptimusEditorGraphDragAction_Resource::GetDefaultStatusSymbol

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerActions.h, строка 95 · prototype

```
void FOptimusEditorGraphDragAction_Resource::GetDefaultStatusSymbol(const FSlateBrush * & OutPrimaryBrush,FSlateColor & OutIconColor,FSlateBrush const * & OutSecondaryBrush,FSlateColor & OutSecondaryColor) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60452)

<a id="sym-60463"></a>

## SResourceDataTypeSelectorHelper::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 31 · function

```
SResourceDataTypeSelectorHelper::SLATE_BEGIN_ARGS(SResourceDataTypeSelectorHelper)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-60464"></a>

## SResourceDataTypeSelectorHelper::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 32 · function

```
SResourceDataTypeSelectorHelper::SLATE_END_ARGS()
```

Границы Ctags · строки 32–47

```
36 Записывает в WeakResource значение InResource
38 Операция — ChildSlot [ SNew(SOptimusDataTypeSelector) .CurrentDataType(this, &SResourceDataTypeSelectorHelper::OnGetDataType) .UsageMask(EOptimusDataTypeUsageFlags::Resource) .ViewType(SOptimusDataTypeSelector::EViewType::IconOnly) .bViewOnly(bInIsReadOnly.Get()) // FIXME: May be dynamic. .OnDataTypeChanged(this, &SResourceDataTypeSelectorHelper::OnDataTypeChanged) ]
```

<a id="sym-60465"></a>

## SResourceDataTypeSelectorHelper::OnGetDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 50 · function

```
FOptimusDataTypeHandle SResourceDataTypeSelectorHelper::OnGetDataType() const
```

AST · строки 50–60

```
52 Если (const UOptimusResourceDescription *Resource = WeakResource.Get())
54   Возвращает Resource->DataType.Resolve()
56 Иначе
58   Возвращает FOptimusDataTypeHandle()
```

<a id="sym-60466"></a>

## SResourceDataTypeSelectorHelper::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 62 · function

```
void SResourceDataTypeSelectorHelper::OnDataTypeChanged(FOptimusDataTypeHandle InDataType)
```

AST · строки 62–68

```
64 Если (UOptimusResourceDescription *Resource = WeakResource.Get())
66   Вызывает Resource->GetOwningDeformer()->SetResourceDataType(Resource, InDataType)
```

<a id="sym-60467"></a>

## SVariableDataTypeSelectorHelper::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 77 · function

```
SVariableDataTypeSelectorHelper::SLATE_BEGIN_ARGS(SVariableDataTypeSelectorHelper)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-60468"></a>

## SVariableDataTypeSelectorHelper::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 78 · function

```
SVariableDataTypeSelectorHelper::SLATE_END_ARGS()
```

Границы Ctags · строки 78–91

```
82 Записывает в WeakVariable значение InVariable
84 Операция — ChildSlot [SNew(SOptimusDataTypeSelector) .CurrentDataType(this, &SVariableDataTypeSelectorHelper::OnGetDataType) .UsageMask(EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::Property) .ViewType(SOptimusDataTypeSelector::EViewType::IconOnly) .bViewOnly(bInIsReadOnly.Get()) // FIXME: May be dynamic. .OnDataTypeChanged(this, &SVariableDataTypeSelectorHelper::OnDataTypeChanged)]
```

<a id="sym-60469"></a>

## SVariableDataTypeSelectorHelper::OnGetDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 94 · function

```
FOptimusDataTypeHandle SVariableDataTypeSelectorHelper::OnGetDataType() const
```

AST · строки 94–105

```
96 Объявляет — UOptimusVariableDescription* Variable = WeakVariable.Get();
97 Если (Variable)
99   Возвращает Variable->DataType.Resolve()
101 Иначе
103   Возвращает FOptimusDataTypeHandle()
```

<a id="sym-60470"></a>

## SVariableDataTypeSelectorHelper::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 107 · function

```
void SVariableDataTypeSelectorHelper::OnDataTypeChanged(FOptimusDataTypeHandle InDataType)
```

AST · строки 107–113

```
109 Если (UOptimusVariableDescription *Variable = WeakVariable.Get())
111   Вызывает Variable->GetOwningDeformer()->SetVariableDataType(Variable, InDataType)
```

<a id="sym-60471"></a>

## SBindingSourceSelectorHelper::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 122 · function

```
SBindingSourceSelectorHelper::SLATE_BEGIN_ARGS(SBindingSourceSelectorHelper)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-60472"></a>

## SBindingSourceSelectorHelper::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 123 · function

```
SBindingSourceSelectorHelper::SLATE_END_ARGS()
```

Границы Ctags · строки 123–157

```
127 Объявляет — UOptimusComponentSource* CurrentSource = InBinding->ComponentType->GetDefaultObject<UOptimusComponentSource>();
128 Объявляет — TSharedPtr<FString> CurrentSelection;
129 Перебор — for (const UOptimusComponentSource* Source: UOptimusComponentSource::GetAllSources())
131   Если (!InBinding->IsPrimaryBinding() || Source->IsUsableAsPrimarySource())
133     Объявляет — TSharedPtr<FString> SourceName = MakeShared<FString>(Source->GetDisplayName().ToString());
134     Если (Source == CurrentSource)
136       Записывает в CurrentSelection значение SourceName
138     Вызывает ComponentSources.Add(SourceName)
141 Вызывает Algo::Sort(ComponentSources, [](TSharedPtr<FString> ItemA, TSharedPtr<FString> ItemB) { return ItemA->Compare(*ItemB) < 0; })
146 Записывает в WeakBinding значение InBinding
148 Операция — ChildSlot [ SNew(STextComboBox) .OptionsSource(&ComponentSources) .InitiallySelectedItem(CurrentSelection) .OnSelectionChanged(this, &SBindingSourceSelectorHelper::ComponentSourceChanged) ]
156 Вызывает SetEnabled(TAttribute<bool>::Create([bInEnabled]() { return !bInEnabled.Get(); }))
```

<a id="sym-60473"></a>

## SBindingSourceSelectorHelper::SLATE_END_ARGS::__anon2c82fadf0102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 142 · function

```
SBindingSourceSelectorHelper::SLATE_END_ARGS::__anon2c82fadf0102(TSharedPtr<FString> ItemA, TSharedPtr<FString> ItemB)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — []
143 Возвращает ItemA->Compare(*ItemB) < 0
```

<a id="sym-60474"></a>

## SBindingSourceSelectorHelper::SLATE_END_ARGS::__anon2c82fadf0202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 156 · function

```
SBindingSourceSelectorHelper::SLATE_END_ARGS::__anon2c82fadf0202()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [bInEnabled]
156 Возвращает !bInEnabled.Get()
```

<a id="sym-60475"></a>

## SBindingSourceSelectorHelper::ComponentSourceChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 160 · function

```
void SBindingSourceSelectorHelper::ComponentSourceChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 160–173

```
162 Объявляет — UOptimusComponentSourceBinding* Binding = WeakBinding.Get();
163 Объявляет — UOptimusDeformer* Deformer = Binding->GetOwningDeformer();
165 Перебор — for (const UOptimusComponentSource* Source: UOptimusComponentSource::GetAllSources())
167   Если (*Selection == Source->GetDisplayName().ToString())
169     Вызывает Deformer->SetComponentBindingSource(Binding, Source)
170     Завершает вызов без значения
```

<a id="sym-60476"></a>

## SOptimusEditorGraphExplorerItem::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 181 · function

```
void SOptimusEditorGraphExplorerItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData,TWeakPtr<FOptimusEditor> InOptimusEditor)
```

AST · строки 181–246

```
187 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
188 Записывает в ActionPtr значение InCreateData->Action
189 Записывает в OptimusEditor значение InOptimusEditor
191 Объявляет — TWeakPtr<FEdGraphSchemaAction> WeakGraphAction = GraphAction;
192 Объявляет — const bool bIsReadOnlyCreate = InCreateData->bIsReadOnly;
194 Объявляет — FSlateFontInfo NameFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
196 Если (GraphAction->GetTypeId() != FOptimusSchemaAction_Binding::StaticGetTypeId())
198   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateIconWidget(InCreateData, bIsReadOnlyCreate) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(/* horizontal */ 3.0f, /* vertical */ 3.0f) [ CreateTextSlotWidget(InCreateData, bIsReadOnlyCreate) ] ]
216 Иначе
218   Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
219   Объявляет — FOptimusSchemaAction_Binding* BindingAction = static_cast<FOptimusSchemaAction_Binding*>(GraphAction.Get());
220   Объявляет — IOptimusPathResolver* PathResolver = Editor->GetDeformerInterface<IOptimusPathResolver>();
221   Объявляет — UOptimusComponentSourceBinding* Binding = PathResolver->ResolveComponentBinding(BindingAction->BindingName);
223   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f) [ CreateIconWidget(InCreateData, bIsReadOnlyCreate) ] + SHorizontalBox::Slot() .FillWidth(0.6f) .VAlign(VAlign_Center) .Padding(/* horizontal */ 3.0f, /* vertical */ 0.0f) [ CreateTextSlotWidget(InCreateData, bIsReadOnlyCreate || Binding->IsPrimaryBinding()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBindingSourceSelectorHelper, Binding, bIsReadOnlyCreate) ] ]
```

<a id="sym-60477"></a>

## SOptimusEditorGraphExplorerItem::CreateIconWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 249 · function

```
TSharedRef<SWidget> SOptimusEditorGraphExplorerItem::CreateIconWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bInIsReadOnly)
```

AST · строки 249–311

```
253 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = InCreateData->Action;
254 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
256 Объявляет — TSharedPtr<SWidget> IconWidget;
258 Если (ensure(Action) && ensure(Editor))
260   Объявляет — IOptimusPathResolver* PathResolver = Editor->GetDeformerInterface<IOptimusPathResolver>();
261   Если (Action->GetTypeId() == FOptimusSchemaAction_Graph::StaticGetTypeId())
263     Объявляет — const FOptimusSchemaAction_Graph* GraphAction = static_cast<FOptimusSchemaAction_Graph*>(Action.Get());
264     Объявляет — const UOptimusNodeGraph* NodeGraph = PathResolver->ResolveGraphPath(GraphAction->GraphPath);
265     Если (ensure(NodeGraph))
267       Записывает в IconWidget значение SNew(SImage) .Image(UOptimusEditorGraph::GetGraphTypeIcon(NodeGraph))
271   Иначе
271     Если (Action->GetTypeId() == FOptimusSchemaAction_Resource::StaticGetTypeId())
273       Объявляет — const FOptimusSchemaAction_Resource* ResourceAction = static_cast<FOptimusSchemaAction_Resource*>(Action.Get());
274       Объявляет — UOptimusResourceDescription* Resource = PathResolver->ResolveResource(ResourceAction->ResourceName);
275       Если (ensure(Resource))
278         Записывает в IconWidget значение SNew(SResourceDataTypeSelectorHelper, Resource, bInIsReadOnly)
281     Иначе
281       Если (Action->GetTypeId() == FOptimusSchemaAction_Variable::StaticGetTypeId())
283         Объявляет — const FOptimusSchemaAction_Variable* VariableAction = static_cast<FOptimusSchemaAction_Variable*>(Action.Get());
284         Объявляет — UOptimusVariableDescription* Variable = PathResolver->ResolveVariable(VariableAction->VariableName);
285         Если (ensure(Variable))
287           Записывает в IconWidget значение SNew(SVariableDataTypeSelectorHelper, Variable, bInIsReadOnly)
290       Иначе
290         Если (Action->GetTypeId() == FOptimusSchemaAction_Binding::StaticGetTypeId())
292           Объявляет — const FOptimusSchemaAction_Binding* BindingAction = static_cast<FOptimusSchemaAction_Binding*>(Action.Get());
293           Объявляет — const UOptimusComponentSourceBinding* Binding = PathResolver->ResolveComponentBinding(BindingAction->BindingName);
294           Если (ensure(Binding))
296             Записывает в IconWidget значение SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(FSlateIconFinder::FindIconBrushForClass(Binding->GetComponentSource()->GetComponentClass(), TEXT("SCS.Component")))
303 Если (IconWidget.IsValid())
305   Возвращает IconWidget.ToSharedRef()
307 Иначе
309   Возвращает SNullWidget::NullWidget
```

<a id="sym-60478"></a>

## SOptimusEditorGraphExplorerItem::CreateTextSlotWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 313 · function

```
TSharedRef<SWidget> SOptimusEditorGraphExplorerItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> InbIsReadOnly)
```

AST · строки 313–352

```
318 Объявляет — FOnVerifyTextChanged OnVerifyTextChanged;
319 Объявляет — FOnTextCommitted OnTextCommitted;
321 Если (false /* Check for specific action rename options */)
325 Иначе
327   Вызывает OnVerifyTextChanged.BindSP(this, &SOptimusEditorGraphExplorerItem::OnNameTextVerifyChanged)
328   Вызывает OnTextCommitted.BindSP(this, &SOptimusEditorGraphExplorerItem::OnNameTextCommitted)
331 Если (InCreateData->bHandleMouseButtonDown)
333   Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
338 Объявляет — TSharedPtr<SInlineEditableTextBlock> EditableTextElement = SNew(SInlineEditableTextBlock) .Text(this, &SOptimusEditorGraphExplorerItem::GetDisplayText) .HighlightText(InCreateData->HighlightText) // .ToolTip(ToolTipWidget) .OnVerifyTextChanged(OnVerifyTextChanged) .OnTextCommitted(OnTextCommitted) .IsSelected(InCreateData->IsRowSelectedDelegate) .IsReadOnly(InbIsReadOnly);
347 Записывает в InlineRenameWidget значение EditableTextElement.ToSharedRef()
349 Вызывает InCreateData->OnRenameRequest->BindSP(InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
351 Возвращает InlineRenameWidget.ToSharedRef()
```

<a id="sym-60479"></a>

## SOptimusEditorGraphExplorerItem::GetDisplayText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 355 · function

```
FText SOptimusEditorGraphExplorerItem::GetDisplayText() const
```

AST · строки 355–366

```
357 Объявляет — const UOptimusEditorGraphSchema* Schema = GetDefault<UOptimusEditorGraphSchema>();
358 Если (MenuDescriptionCache.IsOutOfDate(Schema))
360   Объявляет — TSharedPtr< FEdGraphSchemaAction > GraphAction = ActionPtr.Pin();
362   Вызывает MenuDescriptionCache.SetCachedText(ActionPtr.Pin()->GetMenuDescription(), Schema)
365 Возвращает MenuDescriptionCache
```

<a id="sym-60480"></a>

## SOptimusEditorGraphExplorerItem::OnNameTextVerifyChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 369 · function

```
bool SOptimusEditorGraphExplorerItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 369–439

```
374 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = ActionPtr.Pin();
375 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
378 Если (ensure(Action) && ensure(Editor))
380   Объявляет — FString NameStr = InNewText.ToString();
382   Объявляет — FName OriginalName;
383   Объявляет — const UObject* NamespaceObject = nullptr;
384   Объявляет — const UClass* NamespaceClass = nullptr;
386   Если (Action->GetTypeId() == FOptimusSchemaAction_Graph::StaticGetTypeId())
388     Объявляет — const FOptimusSchemaAction_Graph *GraphAction = static_cast<FOptimusSchemaAction_Graph *>(Action.Get());
389     Объявляет — UOptimusNodeGraph* NodeGraph = Editor->GetDeformerInterface<IOptimusPathResolver>()->ResolveGraphPath(GraphAction->GraphPath);
390     Если (ensure(NodeGraph))
392       Записывает в OriginalName значение NodeGraph->GetFName()
393       Записывает в NamespaceObject значение Cast<UObject>(NodeGraph->GetCollectionOwner())
394       Записывает в NamespaceClass значение UOptimusNodeGraph::StaticClass()
397   Иначе
397     Если (Action->GetTypeId() == FOptimusSchemaAction_Binding::StaticGetTypeId())
399       Объявляет — const FOptimusSchemaAction_Binding* BindingAction = static_cast<FOptimusSchemaAction_Binding*>(Action.Get());
400       Записывает в OriginalName значение BindingAction->BindingName
401       Записывает в NamespaceObject значение Editor->GetDeformer()
402       Записывает в NamespaceClass значение UOptimusComponentSourceBinding::StaticClass()
404     Иначе
404       Если (Action->GetTypeId() == FOptimusSchemaAction_Resource::StaticGetTypeId())
406         Объявляет — const FOptimusSchemaAction_Resource* ResourceAction = static_cast<FOptimusSchemaAction_Resource*>(Action.Get());
407         Записывает в OriginalName значение ResourceAction->ResourceName
408         Записывает в NamespaceObject значение Editor->GetDeformer()
409         Записывает в NamespaceClass значение UOptimusResourceDescription::StaticClass()
411       Иначе
411         Если (Action->GetTypeId() == FOptimusSchemaAction_Variable::StaticGetTypeId())
413           Объявляет — const FOptimusSchemaAction_Variable* VariableAction = static_cast<FOptimusSchemaAction_Variable*>(Action.Get());
414           Записывает в OriginalName значение VariableAction->VariableName
415           Записывает в NamespaceObject значение Editor->GetDeformer()
416           Записывает в NamespaceClass значение UOptimusVariableDescription::StaticClass()
419   Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = MakeShareable(new FOptimusNameValidator(NamespaceObject, NamespaceClass, OriginalName));
421   Объявляет — EValidatorResult ValidatorResult = NameValidator->IsValid(NameStr);
422   Выбор ветви — switch (ValidatorResult)
424     Ветка EValidatorResult::Ok
425     Ветка EValidatorResult::ExistingName
427       Выходит из ближайшего цикла или switch — break;
428     Ветка default
429       Записывает в OutErrorMessage значение INameValidatorInterface::GetErrorText(NameStr, ValidatorResult)
430       Выходит из ближайшего цикла или switch — break;
433   Возвращает OutErrorMessage.IsEmpty()
435 Иначе
437   Возвращает false
```

<a id="sym-60481"></a>

## SOptimusEditorGraphExplorerItem::OnNameTextCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.cpp, строка 442 · function

```
void SOptimusEditorGraphExplorerItem::OnNameTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 442–492

```
447 Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = ActionPtr.Pin();
448 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
450 Если (ensure(Action) && ensure(Editor))
452   Объявляет — FString NameStr = InNewText.ToString();
454   Если (Action->GetTypeId() == FOptimusSchemaAction_Graph::StaticGetTypeId())
456     Объявляет — FOptimusSchemaAction_Graph* GraphAction = static_cast<FOptimusSchemaAction_Graph*>(Action.Get());
457     Объявляет — UOptimusNodeGraph* NodeGraph = Editor->GetDeformerInterface<IOptimusPathResolver>()->ResolveGraphPath(GraphAction->GraphPath);
459     Если (ensure(NodeGraph))
461       Вызывает NodeGraph->GetCollectionOwner()->RenameGraph(NodeGraph, NameStr)
464   Иначе
464     Если (Action->GetTypeId() == FOptimusSchemaAction_Binding::StaticGetTypeId())
466       Объявляет — FOptimusSchemaAction_Binding* BindingAction = static_cast<FOptimusSchemaAction_Binding*>(Action.Get());
467       Объявляет — UOptimusComponentSourceBinding* Binding = Editor->GetDeformer()->ResolveComponentBinding(BindingAction->BindingName);
468       Если (ensure(Binding))
470         Вызывает Editor->GetDeformer()->RenameComponentBinding(Binding, FName(NameStr))
473     Иначе
473       Если (Action->GetTypeId() == FOptimusSchemaAction_Resource::StaticGetTypeId())
475         Объявляет — FOptimusSchemaAction_Resource* ResourceAction = static_cast<FOptimusSchemaAction_Resource*>(Action.Get());
476         Объявляет — UOptimusResourceDescription* Resource = Editor->GetDeformer()->ResolveResource(ResourceAction->ResourceName);
477         Если (ensure(Resource))
479           Вызывает Editor->GetDeformer()->RenameResource(Resource, FName(NameStr))
482       Иначе
482         Если (Action->GetTypeId() == FOptimusSchemaAction_Variable::StaticGetTypeId())
484           Объявляет — FOptimusSchemaAction_Variable* VariableAction = static_cast<FOptimusSchemaAction_Variable*>(Action.Get());
485           Объявляет — UOptimusVariableDescription* Variable = Editor->GetDeformer()->ResolveVariable(VariableAction->VariableName);
486           Если (ensure(Variable))
488             Вызывает Editor->GetDeformer()->RenameVariable(Variable, FName(NameStr))
```

<a id="sym-60482"></a>

## SOptimusEditorGraphExplorerItem::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.h, строка 19 · function

```
SOptimusEditorGraphExplorerItem::SLATE_BEGIN_ARGS(SOptimusEditorGraphExplorerItem)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-60483"></a>

## SOptimusEditorGraphExplorerItem::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.h, строка 22 · prototype

```
SOptimusEditorGraphExplorerItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-60484"></a>

## SOptimusEditorGraphExplorerItem::CreateIconWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.h, строка 29 · prototype

```
TSharedRef<SWidget> SOptimusEditorGraphExplorerItem::CreateIconWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bInIsReadOnly)
```

[Разбор связанной реализации](symbols-0061.md#sym-60477)

<a id="sym-60485"></a>

## SOptimusEditorGraphExplorerItem::CreateTextSlotWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.h, строка 36 · prototype

```
TSharedRef<SWidget> SOptimusEditorGraphExplorerItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

[Разбор связанной реализации](symbols-0061.md#sym-60478)

Комментарий исходника

```
SGraphPaletteItem overrides
```

<a id="sym-60486"></a>

## SOptimusEditorGraphExplorerItem::GetDisplayText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.h, строка 37 · prototype

```
FText SOptimusEditorGraphExplorerItem::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60479)

<a id="sym-60487"></a>

## SOptimusEditorGraphExplorerItem::OnNameTextVerifyChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.h, строка 38 · prototype

```
bool SOptimusEditorGraphExplorerItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0061.md#sym-60480)

<a id="sym-60488"></a>

## SOptimusEditorGraphExplorerItem::OnNameTextCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphExplorerItem.h, строка 39 · prototype

```
void SOptimusEditorGraphExplorerItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0061.md#sym-60481)

<a id="sym-60489"></a>

## SOptimusEditorExpanderArrow::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 51 · function

```
SOptimusEditorExpanderArrow::SLATE_BEGIN_ARGS(SOptimusEditorExpanderArrow)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-60490"></a>

## SOptimusEditorExpanderArrow::SLATE_ARGUMENT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 53 · function

```
SOptimusEditorExpanderArrow::SLATE_ARGUMENT(bool,LeftAligned)
```

Границы Ctags · строки 53–80

```
60 Записывает в bLeftAligned значение InArgs._LeftAligned
61 Записывает в bAlwaysVisible значение InArgs._AlwaysVisible
63 Вызывает SExpanderArrow::Construct( SExpanderArrow::FArguments() .IndentAmount(8.0f), TableRow)
69 Вызывает ChildSlot.Padding(TAttribute<FMargin>(this, &SOptimusEditorExpanderArrow::GetExpanderPadding_Extended))
72 Вызывает ExpanderArrow->SetContent( SNew(SImage) .Image(this, &SOptimusEditorExpanderArrow::GetExpanderImage_Extended) .ColorAndOpacity(FSlateColor::UseForeground()))
78 Вызывает ExpanderArrow->SetVisibility( TAttribute<EVisibility>(this, &SOptimusEditorExpanderArrow::GetExpanderVisibility_Extended))
```

<a id="sym-60491"></a>

## SOptimusEditorExpanderArrow::GetExpanderPadding_Extended

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 82 · function

```
FMargin SOptimusEditorExpanderArrow::GetExpanderPadding_Extended() const
```

AST · строки 82–87

```
84 Объявляет — const int32 NestingDepth = FMath::Max(0, OwnerRowPtr.Pin()->GetIndentLevel() - GetBaseIndentLevel());
85 Объявляет — const float Indent = GetIndentAmount();
86 Возвращает bLeftAligned ? FMargin(NestingDepth * Indent, 0, 0, 0) : FMargin(0, 0, NestingDepth * Indent, 0)
```

<a id="sym-60492"></a>

## SOptimusEditorExpanderArrow::GetExpanderVisibility_Extended

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 89 · function

```
EVisibility SOptimusEditorExpanderArrow::GetExpanderVisibility_Extended() const
```

AST · строки 89–96

```
91 Если (bAlwaysVisible)
93   Возвращает EVisibility::Visible
95 Возвращает SExpanderArrow::GetExpanderVisibility()
```

<a id="sym-60493"></a>

## SOptimusEditorExpanderArrow::GetExpanderImage_Extended

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 98 · function

```
const FSlateBrush * SOptimusEditorExpanderArrow::GetExpanderImage_Extended() const
```

AST · строки 98–136

```
100 Объявляет — const bool bIsItemExpanded = OwnerRowPtr.Pin()->IsItemExpanded();
103 Объявляет — FName ResourceName;
104 Если (bIsItemExpanded)
106   Если (ExpanderArrow->IsHovered())
108     Объявляет — static FName ExpandedHoveredLeftName("Node.PinTree.Arrow_Expanded_Hovered_Left");
109     Объявляет — static FName ExpandedHoveredRightName("Node.PinTree.Arrow_Expanded_Hovered_Right");
110     Записывает в ResourceName значение bLeftAligned ? ExpandedHoveredLeftName : ExpandedHoveredRightName
112   Иначе
114     Объявляет — static FName ExpandedLeftName("Node.PinTree.Arrow_Expanded_Left");
115     Объявляет — static FName ExpandedRightName("Node.PinTree.Arrow_Expanded_Right");
116     Записывает в ResourceName значение bLeftAligned ? ExpandedLeftName : ExpandedRightName
119 Иначе
121   Если (ExpanderArrow->IsHovered())
123     Объявляет — static FName CollapsedHoveredLeftName("Node.PinTree.Arrow_Collapsed_Hovered_Left");
124     Объявляет — static FName CollapsedHoveredRightName("Node.PinTree.Arrow_Collapsed_Hovered_Right");
125     Записывает в ResourceName значение bLeftAligned ? CollapsedHoveredLeftName : CollapsedHoveredRightName
127   Иначе
129     Объявляет — static FName CollapsedLeftName("Node.PinTree.Arrow_Collapsed_Left");
130     Объявляет — static FName CollapsedRightName("Node.PinTree.Arrow_Collapsed_Right");
131     Записывает в ResourceName значение bLeftAligned ? CollapsedLeftName : CollapsedRightName
135 Возвращает FOptimusEditorStyle::Get().GetBrush(ResourceName)
```

<a id="sym-60494"></a>

## SOptimusEditorExpanderArrow::OnCursorQuery

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 138 · function

```
FCursorReply SOptimusEditorExpanderArrow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает FCursorReply::Cursor(EMouseCursor::Default)
```

<a id="sym-60495"></a>

## SOptimusEditorGraphPinToolTipWidget::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 152 · function

```
SOptimusEditorGraphPinToolTipWidget::SLATE_BEGIN_ARGS(SOptimusEditorGraphPinToolTipWidget)
```

AST · строки 152–154

```
153 Инициализирует — : _ModelPin(nullptr)
154 Пустое тело функции.
```

<a id="sym-60496"></a>

## SOptimusEditorGraphPinToolTipWidget::SLATE_ARGUMENT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 155 · function

```
SOptimusEditorGraphPinToolTipWidget::SLATE_ARGUMENT(UOptimusNodePin *,ModelPin)
```

Границы Ctags · строки 155–194

```
160 Записывает в ModelPinPtr значение InArgs._ModelPin
162 Объявляет — TSharedRef<SGridPanel> GridPanel = SNew(SGridPanel) .FillColumn(1, 1.0);
165 Объявляет — int32 SlotIndex = 0;
166 Объявляет — auto AddEntry = [GridPanel, &SlotIndex](const FText& InLabel, const TAttribute<FText>& InValue) { GridPanel->AddSlot(0, SlotIndex) [ SNew(STextBlock) .TextStyle(FOptimusEditorStyle::Get(), NAME_ToolTipLabel_TextStyle) .Text(InLabel) ]; GridPanel->AddSlot(1, SlotIndex) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FOptimusEditorStyle::Get(), NAME_ToolTipContent_TextStyle) .Text(InValue) ]; SlotIndex++; };
184 Вызывает AddEntry(LOCTEXT("PinName", "Pin Name"), {this, &SOptimusEditorGraphPinToolTipWidget::GetPinName})
185 Вызывает AddEntry(LOCTEXT("PinType", "Data Type"), {this, &SOptimusEditorGraphPinToolTipWidget::GetPinDataType})
186 Вызывает AddEntry(LOCTEXT("PinDomain", "Data Domain"), {this, &SOptimusEditorGraphPinToolTipWidget::GetPinDataDomain})
187 Вызывает AddEntry(LOCTEXT("PinComponentSource", "Component Source"), {this, &SOptimusEditorGraphPinToolTipWidget::GetPinComponentSource})
188 Вызывает AddEntry(LOCTEXT("PinMutability", "Mutability"), {this, &SOptimusEditorGraphPinToolTipWidget::GetPinMutability})
190 Операция — ChildSlot [ GridPanel ]
```

<a id="sym-60497"></a>

## SOptimusEditorGraphPinToolTipWidget::SLATE_ARGUMENT::__anon94fb4f650102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 167 · function

```
SOptimusEditorGraphPinToolTipWidget::SLATE_ARGUMENT::__anon94fb4f650102(const FText& InLabel, const TAttribute<FText>& InValue)
```

Лямбда AST · строки 167–182

```
166 Захват лямбды — [GridPanel, &SlotIndex]
168 Операция — GridPanel->AddSlot(0, SlotIndex) [ SNew(STextBlock) .TextStyle(FOptimusEditorStyle::Get(), NAME_ToolTipLabel_TextStyle) .Text(InLabel) ]
174 Операция — GridPanel->AddSlot(1, SlotIndex) .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FOptimusEditorStyle::Get(), NAME_ToolTipContent_TextStyle) .Text(InValue) ]
181 Операция — SlotIndex++
```

<a id="sym-60498"></a>

## SOptimusEditorGraphPinToolTipWidget::GetPinName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 196 · function

```
FText SOptimusEditorGraphPinToolTipWidget::GetPinName() const
```

AST · строки 196–206

```
198 Если (TObjectPtr<UOptimusNodePin> ModelPin = ModelPinPtr.Get())
200   Возвращает FText::FromName(ModelPin->GetFName())
202 Иначе
204   Возвращает FText::GetEmpty()
```

<a id="sym-60499"></a>

## SOptimusEditorGraphPinToolTipWidget::GetPinDataType

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 208 · function

```
FText SOptimusEditorGraphPinToolTipWidget::GetPinDataType() const
```

AST · строки 208–233

```
210 Если (TObjectPtr<UOptimusNodePin> ModelPin = ModelPinPtr.Get())
212   Объявляет — FOptimusDataTypeRef DataType = ModelPin->GetDataType();
213   Если (DataType.IsValid())
215     Если (DataType->ShaderValueType.IsValid())
217       Возвращает FText::Format(LOCTEXT("ShaderTypeWithHLSL", "{0} (HLSL: {1})"), DataType->DisplayName, FText::FromString(DataType->ShaderValueType->ToString()))
219     Иначе
221       Возвращает DataType->DisplayName
224   Иначе
226     Возвращает LOCTEXT("InvalidDataType", "<Invalid>")
229 Иначе
231   Возвращает FText::GetEmpty()
```

<a id="sym-60500"></a>

## SOptimusEditorGraphPinToolTipWidget::GetPinDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 235 · function

```
FText SOptimusEditorGraphPinToolTipWidget::GetPinDataDomain() const
```

AST · строки 235–262

```
237 Если (TObjectPtr<UOptimusNodePin> ModelPin = ModelPinPtr.Get())
239   Объявляет — FOptimusDataDomain DataDomain = ModelPin->GetDataDomain();
240   Выбор ветви — switch(DataDomain.Type)
242     Ветка EOptimusDataDomainType::Dimensional
243       Если (DataDomain.IsSingleton())
245         Возвращает LOCTEXT("ValueDomain", "Value")
247       Если (DataDomain.Multiplier > 1)
249         Возвращает FText::Format(LOCTEXT("DimensionalMultiplierDomain", "{0} x {1} (Dimensional)"), FText::FromString(Optimus::FormatDimensionNames(DataDomain.DimensionNames)), FText::AsNumber(DataDomain.Multiplier))
253       Возвращает FText::Format(LOCTEXT("DimensionalDomain", "{0} (Dimensional)"), FText::FromString(Optimus::FormatDimensionNames(DataDomain.DimensionNames)))
256     Ветка EOptimusDataDomainType::Expression
257       Возвращает FText::Format(LOCTEXT("ExpressionDomain", "\"{0}\" (Expression)"), FText::FromString(DataDomain.Expression))
261 Возвращает FText::GetEmpty()
```

<a id="sym-60501"></a>

## SOptimusEditorGraphPinToolTipWidget::GetPinComponentSource

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 264 · function

```
FText SOptimusEditorGraphPinToolTipWidget::GetPinComponentSource() const
```

AST · строки 264–296

```
266 Если (TObjectPtr<UOptimusNodePin> ModelPin = ModelPinPtr.Get())
268   Объявляет — TSet<UOptimusComponentSourceBinding*> ComponentSourceBindings;
272   Если (ModelPin->GetPackage() != GetTransientPackage())
274     Записывает в ComponentSourceBindings значение ModelPin->GetComponentSourceBindings({})
277   Если (ComponentSourceBindings.IsEmpty())
279     Возвращает LOCTEXT("ComponentSourceBindingsEmpty", "<None>")
281   Иначе
283     Объявляет — TArray<FText> BindingNames;
284     Перебор — for (UOptimusComponentSourceBinding* Binding: ComponentSourceBindings)
286       Вызывает BindingNames.Add(FText::Format(LOCTEXT("ComponentBindingInfo", "{0} ({1})"), FText::FromName(Binding->BindingName), Binding->GetComponentSource()->GetDisplayName()))
290     Вызывает BindingNames.Sort(FText::FSortPredicate())
292     Возвращает FText::Join(LOCTEXT("Separator", ", "), BindingNames)
295 Возвращает FText::GetEmpty()
```

<a id="sym-60502"></a>

## SOptimusEditorGraphPinToolTipWidget::GetPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 298 · function

```
FText SOptimusEditorGraphPinToolTipWidget::GetPinMutability() const
```

AST · строки 298–317

```
300 Если (TObjectPtr<UOptimusNodePin> ModelPin = ModelPinPtr.Get())
302   Объявляет — TSet<UOptimusComponentSourceBinding*> ComponentSourceBindings;
306   Если (ModelPin->GetPackage() != GetTransientPackage())
308     Если (ModelPin->IsMutable({}))
310       Возвращает FText::FromName(TEXT("Mutable"))
313     Возвращает FText::FromName(TEXT("Immutable"))
316 Возвращает FText::GetEmpty()
```

<a id="sym-60503"></a>

## SOptimusEditorGraphPinWidget::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 327 · function

```
SOptimusEditorGraphPinWidget::SLATE_BEGIN_ARGS(SOptimusEditorGraphPinWidget)
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-60504"></a>

## SOptimusEditorGraphPinWidget::SLATE_ATTRIBUTE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 329 · function

```
SOptimusEditorGraphPinWidget::SLATE_ATTRIBUTE(FText,PinLabel)
```

Границы Ctags · строки 329–493

```
338 Объявляет — const UEdGraphPin* InGraphPin = InPinWidget->GetPinObj();
339 Вызывает check(InGraphPin)
340 Объявляет — const bool bIsLeaf = InGraphPin->SubPins.Num() == 0;
341 Объявляет — const bool bIsInput = InGraphPin->Direction == EGPD_Input;
342 Объявляет — const bool bLeftAligned = bIsInput;
343 Объявляет — const bool bIsGroupPin = InGraphPin->PinType.PinCategory == UOptimusEditorGraphNode::GroupTypeName;
344 Объявляет — const FName TextStyle = bIsGroupPin ? NAME_GroupLabel_TextStyle : NAME_PinLabel_TextStyle;
346 Объявляет — const TSharedRef<SWidget> LabelWidget = SNew(STextBlock) .Text(InArgs._PinLabel) .TextStyle(FOptimusEditorStyle::Get(), TextStyle) .ColorAndOpacity(FLinearColor::White) // .ColorAndOpacity(this, &SOptimusEditorGraphNode::GetPinTextColor, WeakPin) ;
353 Объявляет — TSharedRef<SWidget> LabelContent = LabelWidget;
354 Объявляет — const TSharedRef<SWidget> PinContent = InPinWidget;
356 Если (bIsLeaf && bIsInput && bShowValueWidget)
358   Объявляет — TSharedPtr<SWidget> InputValueWidget = InPinWidget->GetValueWidget();
360   Если (InputValueWidget.IsValid())
362     Объявляет — TSharedRef<SWidget> LabelAndInputWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.0f) [ LabelWidget ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 18.0f, 2.0f) [ InputValueWidget.IsValid() ? InputValueWidget.ToSharedRef() : SNew(SSpacer) ];
380     Записывает в LabelContent значение LabelAndInputWidget
388 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
389 Объявляет — FMargin InputPadding = Settings->GetInputPinPadding();
390 Записывает в InputPadding.Top значение InputPadding.Bottom = 3.0f
391 Записывает в InputPadding.Right значение 0.0f
393 Объявляет — FMargin OutputPadding = Settings->GetOutputPinPadding();
394 Записывает в OutputPadding.Top значение OutputPadding.Bottom = 3.0f
395 Записывает в OutputPadding.Left значение 2.0f
397 Объявляет — SHorizontalBox::FSlot* InnerContentSlotNativePtr = nullptr;
399 Объявляет — TSharedPtr<SWidget> ExpanderWidget;
400 Если (InOptionalOwnerRow.IsValid())
402   Записывает в ExpanderWidget значение SNew(SOptimusEditorExpanderArrow, InOptionalOwnerRow) .LeftAligned(bLeftAligned) .AlwaysVisible(false)
407 Иначе
411   Записывает в ExpanderWidget значение SNew(SSpacer) .Size(FVector2d(10.0f, 10.0f))
416 Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
418 Если (bLeftAligned)
420   Операция — ContentBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(InputPadding) [ SNew(SBox) [ PinContent ] ]
432   Операция — ContentBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ ExpanderWidget.ToSharedRef() ]
440   Операция — ContentBox->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f) .Expose(InnerContentSlotNativePtr) [ SNew(SBox) [ LabelContent ] ]
452 Иначе
454   Операция — ContentBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.0f) .Expose(InnerContentSlotNativePtr) [ SNew(SBox) [ LabelContent ] ]
467   Операция — ContentBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ExpanderWidget.ToSharedRef() ]
475   Операция — ContentBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(OutputPadding) [ SNew(SBox) [ PinContent ] ]
488 Операция — this->ChildSlot [ ContentBox ]
```

<a id="sym-60505"></a>

## SOptimusEditorGraphPinTreeRow::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 498 · function

```
SOptimusEditorGraphPinTreeRow::SLATE_BEGIN_ARGS(SOptimusEditorGraphPinTreeRow)
```

AST · строки 498–498

```
498 Пустое тело функции.
```

<a id="sym-60506"></a>

## SOptimusEditorGraphPinTreeRow::SLATE_DEFAULT_SLOT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 499 · function

```
SOptimusEditorGraphPinTreeRow::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 499–511

```
504 Объявляет — STableRow<UOptimusNodePin*>::FArguments TableRowArgs;
505 Операция — TableRowArgs .Content() [ InArgs._Content.Widget ]
510 Вызывает STableRow<UOptimusNodePin*>::Construct(TableRowArgs, InOwnerTableView)
```

<a id="sym-60507"></a>

## SOptimusEditorGraphPinTreeRow::GetBorder

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 513 · function

```
const FSlateBrush * SOptimusEditorGraphPinTreeRow::GetBorder() const
```

AST · строки 513–517

```
516 Возвращает FCoreStyle::Get().GetBrush("NoBrush")
```

<a id="sym-60508"></a>

## SOptimusEditorGraphPinTreeRow::ConstructChildren

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 520 · function

```
void SOptimusEditorGraphPinTreeRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 520–527

```
523 Операция — this->ChildSlot [ InContent ]
```

<a id="sym-60509"></a>

## SetTreeExpansion_Recursive

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 531 · function

```
void SetTreeExpansion_Recursive(TSharedPtr<STreeView<UOptimusNodePin * >> & InTreeWidget,TArrayView<UOptimusNodePin * const> InItems)
```

AST · строки 531–545

```
536 Перебор — for (UOptimusNodePin *Pin: InItems)
538   Если (Pin->GetIsExpanded())
540     Вызывает InTreeWidget->SetItemExpansion(Pin, true)
542     Вызывает SetTreeExpansion_Recursive(InTreeWidget, Pin->GetSubPins())
```

<a id="sym-60510"></a>

## SOptimusEditorGraphNode::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 547 · function

```
void SOptimusEditorGraphNode::Construct(const FArguments & InArgs)
```

AST · строки 547–652

```
549 Если (!CachedImg_Pin_Resource_Connected)
551   Записывает в CachedImg_Pin_Resource_Connected значение FOptimusEditorStyle::Get().GetBrush(NAME_Pin_Resource_Connected)
552   Записывает в CachedImg_Pin_Resource_Disconnected значение FOptimusEditorStyle::Get().GetBrush(NAME_Pin_Resource_Disconnected)
553   Записывает в CachedImg_Pin_Value_Connected значение FOptimusEditorStyle::Get().GetBrush(NAME_Pin_Value_Connected)
554   Записывает в CachedImg_Pin_Value_Disconnected значение FOptimusEditorStyle::Get().GetBrush(NAME_Pin_Value_Disconnected)
555   Записывает в CachedImg_Pin_Grouping значение FOptimusEditorStyle::Get().GetBrush(NAME_Pin_Grouping)
558 Записывает в GraphNode значение InArgs._GraphNode
560 Объявляет — UOptimusEditorGraphNode *EditorGraphNode = InArgs._GraphNode;
562 Вызывает SetCursor( EMouseCursor::CardinalCross )
563 Вызывает UpdateGraphNode()
565 Записывает в TreeScrollBar значение SNew(SScrollBar)
567 Операция — LeftNodeBox->AddSlot() .AutoHeight() [ SAssignNew(InputTree, STreeView<UOptimusNodePin*>) .Visibility(this, &SOptimusEditorGraphNode::GetInputTreeVisibility) .TreeViewStyle(&FOptimusEditorStyle::Get().GetWidgetStyle<FTableViewStyle>("Node.PinTreeView")) .TreeItemsSource(&EditorGraphNode->GetTopLevelInputPins()) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SOptimusEditorGraphNode::MakeTableRowWidget) .OnGetChildren(this, &SOptimusEditorGraphNode::HandleGetChildrenForTree) .OnExpansionChanged(this, &SOptimusEditorGraphNode::HandleExpansionChanged) .ExternalScrollbar(TreeScrollBar) ]
582 Если (EditorGraphNode->GetTopLevelInputPins().IsValidIndex(0) && EditorGraphNode->GetTopLevelInputPins()[0]->IsGroupingPin())
585   Операция — RightNodeBox->AddSlot() .MaxHeight(26.0f) [ SNew(SSpacer) .Size(FVector2d(1.0f,26.0f)) ]
593 Операция — RightNodeBox->AddSlot() .AutoHeight() [ SAssignNew(OutputTree, STreeView<UOptimusNodePin*>) .Visibility(this, &SOptimusEditorGraphNode::GetOutputTreeVisibility) .TreeViewStyle(&FOptimusEditorStyle::Get().GetWidgetStyle<FTableViewStyle>("Node.PinTreeView")) .TreeItemsSource(&EditorGraphNode->GetTopLevelOutputPins()) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SOptimusEditorGraphNode::MakeTableRowWidget) .OnGetChildren(this, &SOptimusEditorGraphNode::HandleGetChildrenForTree) .OnExpansionChanged(this, &SOptimusEditorGraphNode::HandleExpansionChanged) .ExternalScrollbar(TreeScrollBar) ]
608 Если (IOptimusNodeAdderPinProvider* AdderPinProvider = Cast<IOptimusNodeAdderPinProvider>(GetModelNode()))
610   Объявляет — const TArray<EEdGraphPinDirection> Directions = {EGPD_Input, EGPD_Output};
612   Перебор — for (const EEdGraphPinDirection& Direction : Directions)
614     Объявляет — UEdGraphPin* GraphPin = GraphNode->FindPin(OptimusEditor::GetAdderPinName(Direction), Direction);
615     Вызывает check(GraphPin)
617     Объявляет — TSharedPtr<SGraphPin> PinWidget = GetPinWidget(GraphPin);
618     Объявляет — TWeakPtr<SGraphPin> WeakPin = PinWidget;
619     Вызывает check(PinWidget.IsValid())
621     Объявляет — TSharedPtr<SVerticalBox> NodeBox = Direction == EGPD_Input ? LeftNodeBox : RightNodeBox;
622     Объявляет — EHorizontalAlignment Alignment = Direction == EGPD_Input ? HAlign_Left : HAlign_Right;
624     Операция — NodeBox->AddSlot() .MaxHeight(26.0f) .HAlign(Alignment) [ SNew(SHorizontalBox) .ToolTipText(LOCTEXT("OptimusNodeAdderPin_ToolTip", "Connect to add a new pin")) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SOptimusEditorGraphPinWidget, PinWidget.ToSharedRef(), false, nullptr) .PinLabel(this, &SOptimusEditorGraphNode::GetPinLabel, WeakPin) ] ]
640 Вызывает UpdatePinExpansionFromGraphPins()
642 Вызывает EditorGraphNode->OnNodeTitleDirtied().BindLambda([this]() { if (NodeTitle.IsValid()) { NodeTitle->MarkDirty(); } })
650 Вызывает EditorGraphNode->OnNodePinsChanged().BindSP(this, &SOptimusEditorGraphNode::SyncPinWidgetsWithGraphPins)
651 Вызывает EditorGraphNode->OnNodePinExpansionChanged().BindSP(this, &SOptimusEditorGraphNode::UpdatePinExpansionFromGraphPins)
```

<a id="sym-60511"></a>

## SOptimusEditorGraphNode::Construct::__anon94fb4f650202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 643 · function

```
SOptimusEditorGraphNode::Construct::__anon94fb4f650202()
```

Лямбда AST · строки 643–648

```
642 Захват лямбды — [this]
644 Если (NodeTitle.IsValid())
646   Вызывает NodeTitle->MarkDirty()
```

<a id="sym-60512"></a>

## SOptimusEditorGraphNode::GetTitleVisibility

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 654 · function

```
EVisibility SOptimusEditorGraphNode::GetTitleVisibility() const
```

AST · строки 654–658

```
657 Возвращает EVisibility::Visible
```

<a id="sym-60513"></a>

## SOptimusEditorGraphNode::CreateTitleWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 660 · function

```
TSharedRef<SWidget> SOptimusEditorGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

AST · строки 660–677

```
662 Записывает в NodeTitle значение InNodeTitle
664 Объявляет — TSharedRef<SWidget> WidgetRef = SGraphNode::CreateTitleWidget(NodeTitle);
665 Вызывает WidgetRef->SetVisibility(MakeAttributeSP(this, &SOptimusEditorGraphNode::GetTitleVisibility))
666 Если (NodeTitle.IsValid())
668   Вызывает NodeTitle->SetVisibility(MakeAttributeSP(this, &SOptimusEditorGraphNode::GetTitleVisibility))
671 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f) [ WidgetRef ]
```

<a id="sym-60514"></a>

## SOptimusEditorGraphNode::EndUserInteraction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 680 · function

```
void SOptimusEditorGraphNode::EndUserInteraction() const
```

AST · строки 680–687

```
682 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(GraphNode->GetGraph());
683 Если (ensure(Graph))
685   Вызывает Graph->HandleGraphNodeMoved()
```

<a id="sym-60515"></a>

## SOptimusEditorGraphNode::CreateStandardPinWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 690 · function

```
void SOptimusEditorGraphNode::CreateStandardPinWidget(UEdGraphPin * CurPin)
```

AST · строки 690–723

```
692 Объявляет — const bool bShowPin = ShouldPinBeHidden(CurPin);
694 Если (bShowPin)
697   Объявляет — TSharedRef<SGraphPin>* RecycledPin = PinsToKeep.Find(CurPin);
698   Объявляет — TSharedPtr<SGraphPin> NewPin;
699   Если (!RecycledPin)
701     Записывает в NewPin значение CreatePinWidget(CurPin)
702     Вызывает check(NewPin.IsValid())
704     Вызывает AddPin(NewPin.ToSharedRef())
706   Иначе
708     Вызывает UpdatePinIcon(*RecycledPin)
710     Записывает в NewPin значение *RecycledPin
713   Вызывает PinWidgetMap.Add(CurPin, NewPin)
714   Если (CurPin->Direction == EGPD_Input)
716     Вызывает InputPins.Add(NewPin.ToSharedRef())
718   Иначе
720     Вызывает OutputPins.Add(NewPin.ToSharedRef())
```

<a id="sym-60516"></a>

## SOptimusEditorGraphNode::AddPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 726 · function

```
void SOptimusEditorGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 726–741

```
728 Вызывает UpdatePinIcon(PinToAdd)
730 Вызывает PinToAdd->SetShowLabel(false)
733 Объявляет — TSharedPtr<SWrapBox> LabelAndValueWidget = PinToAdd->GetLabelAndValue();
734 Объявляет — TSharedPtr<SHorizontalBox> FullPinHorizontalRowWidget = PinToAdd->GetFullPinHorizontalRowWidget().Pin();
735 Если (LabelAndValueWidget.IsValid() && FullPinHorizontalRowWidget.IsValid())
737   Вызывает FullPinHorizontalRowWidget->RemoveSlot(LabelAndValueWidget.ToSharedRef())
740 Вызывает PinToAdd->SetOwner(SharedThis(this))
```

<a id="sym-60517"></a>

## SOptimusEditorGraphNode::UpdatePinIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 744 · function

```
void SOptimusEditorGraphNode::UpdatePinIcon(const TSharedRef<SGraphPin> & InPinToUpdate) const
```

AST · строки 744–774

```
748 Объявляет — const UOptimusEditorGraphNode* EditorGraphNode = GetEditorGraphNode();
749 Если (!ensure(EditorGraphNode))
751   Завершает вызов без значения
753 Объявляет — const UEdGraphPin* EdPinObj = InPinToUpdate->GetPinObj();
754 Если (const UOptimusNodePin *ModelPin = EditorGraphNode->FindModelPinFromGraphPin(EdPinObj))
756   Если (ModelPin->IsGroupingPin())
758     Вызывает InPinToUpdate->SetCustomPinIcon(CachedImg_Pin_Value_Connected, CachedImg_Pin_Value_Disconnected)
760   Иначе
760     Если (ModelPin->GetDataDomain().IsSingleton())
762       Вызывает InPinToUpdate->SetCustomPinIcon(CachedImg_Pin_Value_Connected, CachedImg_Pin_Value_Disconnected)
764     Иначе
766       Вызывает InPinToUpdate->SetCustomPinIcon(CachedImg_Pin_Resource_Connected, CachedImg_Pin_Resource_Disconnected)
769 Иначе
769   Если (OptimusEditor::IsAdderPin(EdPinObj))
772     Вызывает InPinToUpdate->SetCustomPinIcon(CachedImg_Pin_Value_Connected, CachedImg_Pin_Value_Disconnected)
```

<a id="sym-60518"></a>

## SOptimusEditorGraphNode::UpdatePinExpansionFromGraphPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 776 · function

```
void SOptimusEditorGraphNode::UpdatePinExpansionFromGraphPins()
```

AST · строки 776–783

```
778 Если (const UOptimusEditorGraphNode *EditorGraphNode = Cast<UOptimusEditorGraphNode>(GraphNode))
780   Вызывает SetTreeExpansion_Recursive(InputTree, EditorGraphNode->GetTopLevelInputPins())
781   Вызывает SetTreeExpansion_Recursive(OutputTree, EditorGraphNode->GetTopLevelOutputPins())
```

<a id="sym-60519"></a>

## SOptimusEditorGraphNode::GetHoveredPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 786 · function

```
TSharedPtr<SGraphPin> SOptimusEditorGraphNode::GetHoveredPin(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 786–812

```
788 Объявляет — TSharedPtr<SGraphPin> HoveredPin = SGraphNode::GetHoveredPin(MyGeometry, MouseEvent);
789 Ветка препроцессора — #if 0
790   Если (!HoveredPin.IsValid())
792     Объявляет — TArray<TSharedRef<SWidget>> ExtraWidgetArray;
793     Вызывает ExtraWidgetToPinMap.GenerateKeyArray(ExtraWidgetArray)
794     Объявляет — TSet<TSharedRef<SWidget>> ExtraWidgets(ExtraWidgetArray);
796     Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
797     Вызывает FindChildGeometries(MyGeometry, ExtraWidgets, Result)
799     Если (Result.Num() > 0)
801       Объявляет — FArrangedChildren ArrangedWidgets(EVisibility::Visible);
802       Вызывает Result.GenerateValueArray(ArrangedWidgets.GetInternalArray())
803       Объявляет — int32 HoveredWidgetIndex = SWidget::FindChildUnderMouse(ArrangedWidgets, MouseEvent);
804       Если (HoveredWidgetIndex != INDEX_NONE)
806         Возвращает *ExtraWidgetToPinMap.Find(ArrangedWidgets[HoveredWidgetIndex].Widget)
811 Возвращает HoveredPin
```

<a id="sym-60520"></a>

## SOptimusEditorGraphNode::RefreshErrorInfo

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 815 · function

```
void SOptimusEditorGraphNode::RefreshErrorInfo()
```

AST · строки 815–825

```
817 Если (GraphNode)
819   Если (CachedErrorType != GraphNode->ErrorType)
821     Вызывает SGraphNode::RefreshErrorInfo()
822     Записывает в CachedErrorType значение GraphNode->ErrorType
```

<a id="sym-60521"></a>

## SOptimusEditorGraphNode::Tick

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 828 · function

```
void SOptimusEditorGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 828–849

```
834 Вызывает SGraphNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
836 Если (GraphNode)
840   Вызывает RefreshErrorInfo()
843   Перебор — for (UEdGraphPin *PinToDelete: PinsToDelete)
845     Вызывает PinToDelete->MarkAsGarbage()
847   Вызывает PinsToDelete.Reset()
```

<a id="sym-60522"></a>

## SOptimusEditorGraphNode::UpdateGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 851 · function

```
void SOptimusEditorGraphNode::UpdateGraphNode()
```

AST · строки 851–863

```
853 Если (GraphNode)
858   Объявляет — FText ToolTipText = GraphNode->GetTooltipText();
859   Объявляет — TSharedRef<SToolTip> ToolTip = IDocumentation::Get()->CreateToolTip( ToolTipText, NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName() );
860   Вызывает SetToolTip(ToolTip)
862 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-60523"></a>

## SOptimusEditorGraphNode::GetEditorGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 866 · function

```
UOptimusEditorGraphNode * SOptimusEditorGraphNode::GetEditorGraphNode() const
```

AST · строки 866–869

```
868 Возвращает Cast<UOptimusEditorGraphNode>(GraphNode)
```

<a id="sym-60524"></a>

## SOptimusEditorGraphNode::GetModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 872 · function

```
UOptimusNode * SOptimusEditorGraphNode::GetModelNode() const
```

AST · строки 872–876

```
874 Объявляет — UOptimusEditorGraphNode* EditorGraphNode = GetEditorGraphNode();
875 Возвращает EditorGraphNode ? EditorGraphNode->ModelNode : nullptr
```

<a id="sym-60525"></a>

## SOptimusEditorGraphNode::GetPinWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 878 · function

```
TSharedPtr<SGraphPin> SOptimusEditorGraphNode::GetPinWidget(UEdGraphPin * InGraphPin)
```

AST · строки 878–888

```
880 Объявляет — TWeakPtr<SGraphPin>* PinWidgetPtr = PinWidgetMap.Find(InGraphPin);
881 Если (PinWidgetPtr)
883   Объявляет — TSharedPtr<SGraphPin> PinWidget = PinWidgetPtr->Pin();
884   Возвращает PinWidget
887 Возвращает nullptr
```

<a id="sym-60526"></a>

## SOptimusEditorGraphNode::SyncPinWidgetsWithGraphPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 892 · function

```
void SOptimusEditorGraphNode::SyncPinWidgetsWithGraphPins()
```

AST · строки 892–952

```
897 Объявляет — TSet<UEdGraphPin *> LocalPinsToDelete;
898 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: InputPins)
900   Вызывает LocalPinsToDelete.Add(GraphPin->GetPinObj())
902 Перебор — for (const TSharedRef<SGraphPin>& GraphPin: OutputPins)
904   Вызывает LocalPinsToDelete.Add(GraphPin->GetPinObj())
907 Вызывает check(PinsToKeep.IsEmpty())
909 Объявляет — UOptimusEditorGraphNode* EditorGraphNode = GetEditorGraphNode();
910 Перебор — for (const UEdGraphPin* LivePin: EditorGraphNode->Pins)
912   Объявляет — TWeakPtr<SGraphPin>* PinWidgetPtr = PinWidgetMap.Find(LivePin);
913   Если (PinWidgetPtr)
915     Объявляет — TSharedPtr<SGraphPin> PinWidget = PinWidgetPtr->Pin();
916     Если (PinWidget.IsValid())
918       Вызывает PinsToKeep.Add(LivePin, PinWidget.ToSharedRef())
921   Вызывает LocalPinsToDelete.Remove(LivePin)
924 Перебор — for (const UEdGraphPin* DeletingPin: LocalPinsToDelete)
926   Объявляет — TWeakPtr<SGraphPin>* PinWidgetPtr = PinWidgetMap.Find(DeletingPin);
927   Если (PinWidgetPtr)
929     Объявляет — TSharedPtr<SGraphPin> PinWidget = PinWidgetPtr->Pin();
930     Если (PinWidget.IsValid())
934       Вызывает PinWidget->InvalidateGraphData()
938 Вызывает PinsToDelete.Append(LocalPinsToDelete)
941 Вызывает InputPins.Reset()
942 Вызывает OutputPins.Reset()
943 Вызывает PinWidgetMap.Reset()
945 Вызывает CreatePinWidgets()
948 Вызывает PinsToKeep.Reset()
950 Вызывает InputTree->RebuildList()
951 Вызывает OutputTree->RebuildList()
```

<a id="sym-60527"></a>

## SOptimusEditorGraphNode::GetInputTreeVisibility

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 955 · function

```
EVisibility SOptimusEditorGraphNode::GetInputTreeVisibility() const
```

AST · строки 955–960

```
957 Объявляет — const UOptimusEditorGraphNode* EditorGraphNode = GetEditorGraphNode();
959 Возвращает EditorGraphNode && !EditorGraphNode->GetTopLevelInputPins().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-60528"></a>

## SOptimusEditorGraphNode::GetOutputTreeVisibility

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 962 · function

```
EVisibility SOptimusEditorGraphNode::GetOutputTreeVisibility() const
```

AST · строки 962–967

```
964 Объявляет — const UOptimusEditorGraphNode* EditorGraphNode = GetEditorGraphNode();
966 Возвращает EditorGraphNode && !EditorGraphNode->GetTopLevelOutputPins().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-60529"></a>

## SOptimusEditorGraphNode::MakeTableRowWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 970 · function

```
TSharedRef<ITableRow> SOptimusEditorGraphNode::MakeTableRowWidget(UOptimusNodePin * InModelPin,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 970–1011

```
975 Объявляет — const bool bShowValueWidget = InModelPin->GetDataDomain().IsSingleton() && InModelPin->GetPropertyFromPin() != nullptr && !InModelPin->GetDataType()->IsArrayType();
980 Объявляет — const UOptimusEditorGraphNode* EditorGraphNode = GetEditorGraphNode();
981 Объявляет — TSharedPtr<SGraphPin> PinWidget;
982 Объявляет — TWeakPtr<SGraphPin> WeakPin;
983 Если (ensure(EditorGraphNode))
985   Объявляет — UEdGraphPin* GraphPin = EditorGraphNode->FindGraphPinFromModelPin(InModelPin);
986   Записывает в PinWidget значение GetPinWidget(GraphPin)
987   Вызывает check(PinWidget)
988   Записывает в WeakPin значение PinWidget
991 Объявляет — TSharedPtr<SOptimusEditorGraphPinTreeRow> RowWidget;
993 Вызывает SAssignNew(RowWidget, SOptimusEditorGraphPinTreeRow, OwnerTable)
994 Если (!InModelPin->IsGroupingPin())
996   Вызывает RowWidget->SetToolTip(MakePinToolTip(InModelPin))
998 Иначе
1000   Вызывает RowWidget->SetToolTipText( LOCTEXT("GroupPinToolTip", "Group Pin accepts direct connection from Component Source Node"))
1005 Вызывает RowWidget->SetContent( SNew(SOptimusEditorGraphPinWidget, PinWidget.ToSharedRef(), bShowValueWidget, RowWidget) .PinLabel(this, &SOptimusEditorGraphNode::GetPinLabel, WeakPin) )
1010 Возвращает RowWidget.ToSharedRef()
```

<a id="sym-60530"></a>

## SOptimusEditorGraphNode::MakePinToolTip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 1014 · function

```
TSharedPtr<IToolTip> SOptimusEditorGraphNode::MakePinToolTip(UOptimusNodePin * InModelPin) const
```

AST · строки 1014–1025

```
1018 Возвращает SNew(SToolTip) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.BrightBackground")) .TextMargin(11.0f) [ SNew(SOptimusEditorGraphPinToolTipWidget) .ModelPin(InModelPin) ]
```

<a id="sym-60531"></a>

## SOptimusEditorGraphNode::HandleGetChildrenForTree

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 1028 · function

```
void SOptimusEditorGraphNode::HandleGetChildrenForTree(UOptimusNodePin * InItem,TArray<UOptimusNodePin * > & OutChildren)
```

AST · строки 1028–1034

```
1033 Вызывает OutChildren.Append(InItem->GetSubPins())
```

<a id="sym-60532"></a>

## SOptimusEditorGraphNode::HandleExpansionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 1037 · function

```
void SOptimusEditorGraphNode::HandleExpansionChanged(UOptimusNodePin * InItem,bool bExpanded)
```

Передаёт управление InItem->SetIsExpanded с аргументами bExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 1037–1043

```
1042 Вызывает InItem->SetIsExpanded(bExpanded)
```

<a id="sym-60533"></a>

## SOptimusEditorGraphNode::GetPinLabel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.cpp, строка 1046 · function

```
FText SOptimusEditorGraphNode::GetPinLabel(TWeakPtr<SGraphPin> InWeakGraphPin) const
```

AST · строки 1046–1057

```
1048 Объявляет — UOptimusEditorGraphNode* EditorGraphNode = GetEditorGraphNode();
1049 Объявляет — TSharedPtr<SGraphPin> GraphPin = InWeakGraphPin.Pin();
1052 Если (GraphPin.IsValid() && EditorGraphNode && EditorGraphNode->ModelNode)
1054   Возвращает EditorGraphNode->GetPinDisplayName(GraphPin->GetPinObj())
1056 Возвращает FText::GetEmpty()
```

<a id="sym-60534"></a>

## SOptimusEditorGraphNode::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 20 · function

```
SOptimusEditorGraphNode::SLATE_BEGIN_ARGS(SOptimusEditorGraphNode)
```

AST · строки 20–22

```
21 Инициализирует — : _GraphNode(nullptr)
22 Пустое тело функции.
```

<a id="sym-60535"></a>

## SOptimusEditorGraphNode::SLATE_ARGUMENT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 23 · prototype

```
SOptimusEditorGraphNode::SLATE_ARGUMENT(UOptimusEditorGraphNode *,GraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-60536"></a>

## SOptimusEditorGraphNode::EndUserInteraction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 29 · prototype

```
void SOptimusEditorGraphNode::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60514)

Комментарий исходника

```
SGraphNode overrides
```

<a id="sym-60537"></a>

## SOptimusEditorGraphNode::CreateStandardPinWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 30 · prototype

```
void SOptimusEditorGraphNode::CreateStandardPinWidget(UEdGraphPin * CurPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60515)

<a id="sym-60538"></a>

## SOptimusEditorGraphNode::AddPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 31 · prototype

```
void SOptimusEditorGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0061.md#sym-60516)

<a id="sym-60539"></a>

## SOptimusEditorGraphNode::GetHoveredPin

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 32 · prototype

```
TSharedPtr<SGraphPin> SOptimusEditorGraphNode::GetHoveredPin(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60519)

<a id="sym-60540"></a>

## SOptimusEditorGraphNode::RefreshErrorInfo

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 33 · prototype

```
void SOptimusEditorGraphNode::RefreshErrorInfo()
```

[Разбор связанной реализации](symbols-0061.md#sym-60520)

<a id="sym-60541"></a>

## SOptimusEditorGraphNode::Tick

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 34 · prototype

```
void SOptimusEditorGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0061.md#sym-60521)

<a id="sym-60542"></a>

## SOptimusEditorGraphNode::UpdateGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 35 · prototype

```
void SOptimusEditorGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0061.md#sym-60522)

<a id="sym-60543"></a>

## SOptimusEditorGraphNode::GetEditorGraphNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 38 · prototype

```
UOptimusEditorGraphNode * SOptimusEditorGraphNode::GetEditorGraphNode() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60523)

<a id="sym-60544"></a>

## SOptimusEditorGraphNode::GetModelNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 39 · prototype

```
UOptimusNode * SOptimusEditorGraphNode::GetModelNode() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60524)

<a id="sym-60545"></a>

## SOptimusEditorGraphNode::GetPinWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 40 · prototype

```
TSharedPtr<SGraphPin> SOptimusEditorGraphNode::GetPinWidget(UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0061.md#sym-60525)

<a id="sym-60546"></a>

## SOptimusEditorGraphNode::UpdatePinIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 41 · prototype

```
void SOptimusEditorGraphNode::UpdatePinIcon(const TSharedRef<SGraphPin> & PinToAdd) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60517)

<a id="sym-60547"></a>

## SOptimusEditorGraphNode::UpdatePinExpansionFromGraphPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 43 · prototype

```
void SOptimusEditorGraphNode::UpdatePinExpansionFromGraphPins()
```

[Разбор связанной реализации](symbols-0061.md#sym-60518)

<a id="sym-60548"></a>

## SOptimusEditorGraphNode::SyncPinWidgetsWithGraphPins

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 44 · prototype

```
void SOptimusEditorGraphNode::SyncPinWidgetsWithGraphPins()
```

[Разбор связанной реализации](symbols-0061.md#sym-60526)

<a id="sym-60549"></a>

## SOptimusEditorGraphNode::GetTitleVisibility

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 46 · prototype

```
EVisibility SOptimusEditorGraphNode::GetTitleVisibility() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60512)

<a id="sym-60550"></a>

## SOptimusEditorGraphNode::CreateTitleWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 49 · prototype

```
TSharedRef<SWidget> SOptimusEditorGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0061.md#sym-60513)

Комментарий исходника

```
SGraphNode protected overrides
```

<a id="sym-60551"></a>

## SOptimusEditorGraphNode::GetInputTreeVisibility

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 52 · prototype

```
EVisibility SOptimusEditorGraphNode::GetInputTreeVisibility() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60527)

Комментарий исходника

```
STreeView helper functions
```

<a id="sym-60552"></a>

## SOptimusEditorGraphNode::GetOutputTreeVisibility

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 53 · prototype

```
EVisibility SOptimusEditorGraphNode::GetOutputTreeVisibility() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60528)

<a id="sym-60553"></a>

## SOptimusEditorGraphNode::MakeTableRowWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 54 · prototype

```
TSharedRef<ITableRow> SOptimusEditorGraphNode::MakeTableRowWidget(UOptimusNodePin * InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0061.md#sym-60529)

<a id="sym-60554"></a>

## SOptimusEditorGraphNode::MakePinToolTip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 55 · prototype

```
TSharedPtr<IToolTip> SOptimusEditorGraphNode::MakePinToolTip(UOptimusNodePin * InItem) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60530)

<a id="sym-60555"></a>

## SOptimusEditorGraphNode::HandleGetChildrenForTree

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 56 · prototype

```
void SOptimusEditorGraphNode::HandleGetChildrenForTree(UOptimusNodePin * InItem,TArray<UOptimusNodePin * > & OutChildren)
```

[Разбор связанной реализации](symbols-0061.md#sym-60531)

<a id="sym-60556"></a>

## SOptimusEditorGraphNode::HandleExpansionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 57 · prototype

```
void SOptimusEditorGraphNode::HandleExpansionChanged(UOptimusNodePin * InItem,bool bExpanded)
```

[Разбор связанной реализации](symbols-0061.md#sym-60532)

<a id="sym-60557"></a>

## SOptimusEditorGraphNode::GetPinLabel

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode.h, строка 59 · prototype

```
FText SOptimusEditorGraphNode::GetPinLabel(TWeakPtr<SGraphPin> InWeakGraphPin) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60533)

<a id="sym-60558"></a>

## SOptimusEditorGraphNode_Comment::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.cpp, строка 12 · function

```
void SOptimusEditorGraphNode_Comment::Construct(const FArguments & InArgs,UOptimusEditorGraphNode_Comment * InGraphNode)
```

AST · строки 12–18

```
14 Вызывает InGraphNode->GetOnSizeChanged().BindSP(this, &SOptimusEditorGraphNode_Comment::OnSizeChanged)
15 Вызывает InGraphNode->GetOnPositionChanged().BindSP(this, &SOptimusEditorGraphNode_Comment::OnPositionChanged)
17 Вызывает SGraphNodeComment::Construct({}, InGraphNode)
```

<a id="sym-60559"></a>

## SOptimusEditorGraphNode_Comment::OnMouseButtonUp

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.cpp, строка 20 · function

```
FReply SOptimusEditorGraphNode_Comment::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 20–31

```
22 Объявляет — FReply Reply = SGraphNodeComment::OnMouseButtonUp(MyGeometry, MouseEvent);
24 Объявляет — UOptimusNode_Comment* CommentNode = Cast<UOptimusNode_Comment>(OptimusEditor::FindModelNodeFromGraphNode(GraphNode));
25 Если (ensure(CommentNode))
27   Вызывает CommentNode->SetSize(UserSize)
30 Возвращает Reply
```

<a id="sym-60560"></a>

## SOptimusEditorGraphNode_Comment::EndUserInteraction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.cpp, строка 33 · function

```
void SOptimusEditorGraphNode_Comment::EndUserInteraction() const
```

AST · строки 33–43

```
36 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(GraphNode->GetGraph());
37 Если (ensure(Graph))
39   Вызывает Graph->HandleGraphNodeMoved()
42 Вызывает SGraphNodeComment::EndUserInteraction()
```

<a id="sym-60561"></a>

## SOptimusEditorGraphNode_Comment::OnSizeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.cpp, строка 45 · function

```
void SOptimusEditorGraphNode_Comment::OnSizeChanged()
```

AST · строки 45–48

```
47 Записывает в UserSize значение FVector2D(GraphNode->NodeWidth, GraphNode->NodeHeight)
```

<a id="sym-60562"></a>

## SOptimusEditorGraphNode_Comment::OnPositionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.cpp, строка 50 · function

```
void SOptimusEditorGraphNode_Comment::OnPositionChanged()
```

AST · строки 50–64

```
55 Объявляет — bool bIsGraphNodeSelected = false;
56 Объявляет — UOptimusEditorGraph* Graph = Cast<UOptimusEditorGraph>(GraphNode->GetGraph());
57 Если (ensure(Graph))
59   Записывает в bIsGraphNodeSelected значение Graph->GetSelectedNodes().Contains(GraphNode)
62 Объявляет — constexpr bool bUpdateNodesUnderComment = true;
63 Вызывает HandleSelection(bIsGraphNodeSelected, bUpdateNodesUnderComment)
```

<a id="sym-60563"></a>

## SOptimusEditorGraphNode_Comment::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.h, строка 16 · function

```
SOptimusEditorGraphNode_Comment::SLATE_BEGIN_ARGS(SOptimusEditorGraphNode_Comment)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-60564"></a>

## SOptimusEditorGraphNode_Comment::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.h, строка 17 · prototype

```
SOptimusEditorGraphNode_Comment::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-60565"></a>

## SOptimusEditorGraphNode_Comment::OnMouseButtonUp

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.h, строка 21 · prototype

```
FReply SOptimusEditorGraphNode_Comment::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0061.md#sym-60559)

<a id="sym-60566"></a>

## SOptimusEditorGraphNode_Comment::EndUserInteraction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.h, строка 22 · prototype

```
void SOptimusEditorGraphNode_Comment::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60560)

<a id="sym-60567"></a>

## SOptimusEditorGraphNode_Comment::OnSizeChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.h, строка 24 · prototype

```
void SOptimusEditorGraphNode_Comment::OnSizeChanged()
```

[Разбор связанной реализации](symbols-0061.md#sym-60561)

<a id="sym-60568"></a>

## SOptimusEditorGraphNode_Comment::OnPositionChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusEditorGraphNode_Comment.h, строка 25 · prototype

```
void SOptimusEditorGraphNode_Comment::OnPositionChanged()
```

[Разбор связанной реализации](symbols-0061.md#sym-60562)

<a id="sym-60569"></a>

## SOptimusGraphTitleBar::~SOptimusGraphTitleBar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 22 · function

```
SOptimusGraphTitleBar::~SOptimusGraphTitleBar()
```

AST · строки 22–29

```
24 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
25 Если (Editor)
27   Вызывает Editor->OnRefresh().RemoveAll(this)
```

<a id="sym-60570"></a>

## SOptimusGraphTitleBar::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 32 · function

```
void SOptimusGraphTitleBar::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 32–161

```
34 Записывает в OptimusEditor значение InArgs._OptimusEditor
35 Записывает в OnGraphCrumbClickedEvent значение InArgs._OnGraphCrumbClickedEvent
38 Объявляет — FMargin BreadcrumbTrailPadding = FMargin(4.f, 2.f);
39 Объявляет — const FSlateBrush* BreadcrumbButtonImage = FAppStyle::GetBrush("BreadcrumbTrail.Delimiter");
41 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
42 Если (Editor)
44   Вызывает Editor->OnRefresh().AddRaw(this, &SOptimusGraphTitleBar::Refresh)
47 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("EventGraphTitleBar"))) [ SNew(SHorizontalBox) /* + SHorizontalBox::Slot() .AutoWidth() [ SNew(SGraphTitleBarAddNewBookmark) .EditorPtr(Kismet2Ptr) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] +SHorizontalBox::Slot() .AutoWidth() [ InArgs._HistoryNavigationWidget.ToSharedRef() ] */ + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Title text/icon + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 5.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SOptimusGraphTitleBar::GetGraphTypeIcon) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(BreadcrumbTrailScrollBox, SScrollBox) .Orientation(Orient_Horizontal) .ScrollBarVisibility(EVisibility::Collapsed) + SScrollBox::Slot() .Padding(0.f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // show fake 'root' breadcrumb for the title + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(BreadcrumbTrailPadding) [ SNew(STextBlock) .Text(this, &SOptimusGraphTitleBar::GetDeformerTitle) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Visibility( this, &SOptimusGraphTitleBar::IsDeformerTitleVisible ) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(BreadcrumbButtonImage) .Visibility( this, &SOptimusGraphTitleBar::IsDeformerTitleVisible ) ] // New style breadcrumb + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<UOptimusNodeGraph*>) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton") .TextStyle(FAppStyle::Get(), "GraphBreadcrumbButtonText") .ButtonContentPadding(BreadcrumbTrailPadding) .DelimiterImage(BreadcrumbButtonImage) .PersistentBreadcrumbs(true) .OnCrumbClicked(this, &SOptimusGraphTitleBar::OnBreadcrumbClicked) ] #if 0 + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) .ColorAndOpacity(FLinearColor(1, 1, 1, 0.5)) .Text(this, &SGraphTitleBar::GetTitleExtra) ] #endif ] ] ] ] ] ]
159 Вызывает Refresh()
160 Вызывает BreadcrumbTrailScrollBox->ScrollToEnd()
```

<a id="sym-60571"></a>

## SOptimusGraphTitleBar::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 164 · function

```
void SOptimusGraphTitleBar::Refresh()
```

AST · строки 164–176

```
167 Вызывает BreadcrumbTrail->ClearCrumbs(false)
169 Если (const TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin())
171   Если (const UOptimusEditorGraph *EditorGraph = Editor->GetGraph(); EditorGraph->GetModelGraph())
173     Вызывает BuildBreadcrumbTrail(EditorGraph->GetModelGraph())
```

<a id="sym-60572"></a>

## SOptimusGraphTitleBar::BuildBreadcrumbTrail

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 179 · function

```
void SOptimusGraphTitleBar::BuildBreadcrumbTrail(UOptimusNodeGraph * InGraph)
```

AST · строки 179–189

```
182 Если (InGraph->GetParentGraph())
184   Вызывает BuildBreadcrumbTrail(InGraph->GetParentGraph())
187 Объявляет — const auto CrumbName = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&SOptimusGraphTitleBar::GetGraphTitle, (const UOptimusNodeGraph*)InGraph));
188 Вызывает BreadcrumbTrail->PushCrumb(CrumbName, InGraph)
```

<a id="sym-60573"></a>

## SOptimusGraphTitleBar::GetGraphTypeIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 191 · function

```
const FSlateBrush * SOptimusGraphTitleBar::GetGraphTypeIcon() const
```

AST · строки 191–196

```
195 Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.Function_24x"))
```

<a id="sym-60574"></a>

## SOptimusGraphTitleBar::GetGraphTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 198 · function

```
FText SOptimusGraphTitleBar::GetGraphTitle(const UOptimusNodeGraph * InGraph)
```

AST · строки 198–201

```
200 Возвращает FText::FromName(InGraph->GetFName())
```

<a id="sym-60575"></a>

## SOptimusGraphTitleBar::OnBreadcrumbClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 204 · function

```
void SOptimusGraphTitleBar::OnBreadcrumbClicked(UOptimusNodeGraph * const & InModelGraph) const
```

Передаёт управление OnGraphCrumbClickedEvent.ExecuteIfBound с аргументами InModelGraph. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает OnGraphCrumbClickedEvent.ExecuteIfBound(InModelGraph)
```

<a id="sym-60576"></a>

## SOptimusGraphTitleBar::GetDeformerTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 210 · function

```
FText SOptimusGraphTitleBar::GetDeformerTitle() const
```

AST · строки 210–221

```
212 Объявляет — TSharedPtr<FOptimusEditor> Editor = OptimusEditor.Pin();
213 Если (Editor)
215   Возвращает Editor->GetGraphCollectionRootName()
217 Иначе
219   Возвращает FText::GetEmpty()
```

<a id="sym-60577"></a>

## SOptimusGraphTitleBar::IsDeformerTitleVisible

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.cpp, строка 224 · function

```
EVisibility SOptimusGraphTitleBar::IsDeformerTitleVisible() const
```

AST · строки 224–227

```
226 Возвращает OptimusEditor.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-60578"></a>

## SOptimusGraphTitleBar::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 21 · function

```
SOptimusGraphTitleBar::SLATE_BEGIN_ARGS(SOptimusGraphTitleBar)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-60579"></a>

## SOptimusGraphTitleBar::SLATE_ARGUMENT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 23 · prototype

```
SOptimusGraphTitleBar::SLATE_ARGUMENT(TWeakPtr<FOptimusEditor>,OptimusEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-60580"></a>

## SOptimusGraphTitleBar::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 29 · prototype

```
void SOptimusGraphTitleBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0061.md#sym-60570)

<a id="sym-60581"></a>

## SOptimusGraphTitleBar::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 32 · prototype

```
void SOptimusGraphTitleBar::Refresh()
```

[Разбор связанной реализации](symbols-0061.md#sym-60571)

Комментарий исходника

```
Forcibly refresh the title bar
```

<a id="sym-60582"></a>

## SOptimusGraphTitleBar::BuildBreadcrumbTrail

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 35 · prototype

```
void SOptimusGraphTitleBar::BuildBreadcrumbTrail(UOptimusNodeGraph * InGraph)
```

[Разбор связанной реализации](symbols-0061.md#sym-60572)

<a id="sym-60583"></a>

## SOptimusGraphTitleBar::GetGraphTypeIcon

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 37 · prototype

```
const FSlateBrush * SOptimusGraphTitleBar::GetGraphTypeIcon() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60573)

<a id="sym-60584"></a>

## SOptimusGraphTitleBar::GetGraphTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 39 · prototype

```
FText SOptimusGraphTitleBar::GetGraphTitle(const UOptimusNodeGraph * InGraph)
```

[Разбор связанной реализации](symbols-0061.md#sym-60574)

<a id="sym-60585"></a>

## SOptimusGraphTitleBar::OnBreadcrumbClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 41 · prototype

```
void SOptimusGraphTitleBar::OnBreadcrumbClicked(UOptimusNodeGraph * const & InModelGraph) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60575)

<a id="sym-60586"></a>

## SOptimusGraphTitleBar::GetDeformerTitle

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 43 · prototype

```
FText SOptimusGraphTitleBar::GetDeformerTitle() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60576)

<a id="sym-60587"></a>

## SOptimusGraphTitleBar::IsDeformerTitleVisible

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusGraphTitleBar.h, строка 44 · prototype

```
EVisibility SOptimusGraphTitleBar::IsDeformerTitleVisible() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60577)

<a id="sym-60588"></a>

## SOptimusNodePaletteItem::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 10 · function

```
void SOptimusNodePaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData)
```

AST с фрагментами · строки 10–63

```
14 Записывает в ActionPtr значение InCreateData->Action
20 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
21 Объявляет — const FSlateBrush* IconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
22 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
23 Объявляет — FText IconToolTip = GraphAction->GetTooltipDescription();
24 Объявляет — bool bIsReadOnly = false;
26 Объявляет — FSlateFontInfo NameFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
28 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget(IconToolTip, IconBrush, IconColor);
29 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, bIsReadOnly);
30 Ветка препроцессора — #if 0
31   Объявляет — TSharedRef<SWidget> HotkeyDisplayWidget = CreateHotkeyDisplayWidget(NameFont, HotkeyChord);
35 Операция — ChildSlot [ SNew(SHorizontalBox) // Icon slot + SHorizontalBox::Slot() .AutoWidth() [ IconWidget ] // Name slot + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(3, 0) [ NameSlotWidget ] // Hotkey slot #if 0 + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ HotkeyDisplayWidget ] #endif ]
```

<a id="sym-60589"></a>

## SOptimusNodePaletteItem::CreateHotkeyDisplayWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 66 · function

```
TSharedRef<SWidget> SOptimusNodePaletteItem::CreateHotkeyDisplayWidget(const FSlateFontInfo & NameFont,const TSharedPtr<const FInputChord> HotkeyChord)
```

AST · строки 66–76

```
68 Объявляет — FText HotkeyText;
69 Если (HotkeyChord.IsValid())
71   Записывает в HotkeyText значение HotkeyChord->GetInputText()
73 Возвращает SNew(STextBlock) .Text(HotkeyText) .Font(NameFont)
```

<a id="sym-60590"></a>

## SOptimusNodePaletteItem::GetItemTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 79 · function

```
FText SOptimusNodePaletteItem::GetItemTooltip() const
```

AST · строки 79–83

```
82 Возвращает FText::FromString(TEXT("Not a tooltip"))
```

<a id="sym-60591"></a>

## SOptimusNodePalette::~SOptimusNodePalette

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 86 · function

```
SOptimusNodePalette::~SOptimusNodePalette()
```

AST · строки 86–98

```
88 Объявляет — const TSharedPtr<FOptimusEditor> Editor = OwningEditor.Pin();
89 Если (Editor)
91   Вызывает Editor->OnRefresh().RemoveAll(this)
93   Если (Editor->GetDeformer())
95     Вызывает Editor->GetDeformer()->GetNotifyDelegate().RemoveAll(this)
```

<a id="sym-60592"></a>

## SOptimusNodePalette::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 101 · function

```
void SOptimusNodePalette::Construct(const FArguments & InArgs,TWeakPtr<FOptimusEditor> InEditor)
```

AST · строки 101–129

```
103 Записывает в OwningEditor значение InEditor
105 Операция — this->ChildSlot [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionDragged(this, &SOptimusNodePalette::OnActionDragged) .OnCreateWidgetForAction(this, &SOptimusNodePalette::OnCreateWidgetForAction) .OnCollectAllActions(this, &SOptimusNodePalette::CollectAllActions) .AutoExpandActionMenu(true) ] ]
119 Объявляет — const TSharedPtr<FOptimusEditor> Editor = OwningEditor.Pin();
120 Если (ensure(Editor))
122   Вызывает Editor->OnRefresh().AddRaw(this, &SOptimusNodePalette::Refresh)
124   Если (Editor->GetDeformer())
126     Вызывает Editor->GetDeformer()->GetNotifyDelegate().AddSP(this, &SOptimusNodePalette::GraphCollectionNotify)
```

<a id="sym-60593"></a>

## SOptimusNodePalette::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 131 · function

```
void SOptimusNodePalette::Refresh()
```

Передаёт управление GraphActionMenu->RefreshAllActions с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает GraphActionMenu->RefreshAllActions(true)
```

<a id="sym-60594"></a>

## SOptimusNodePalette::OnCreateWidgetForAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 137 · function

```
TSharedRef<SWidget> SOptimusNodePalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

Возвращает результат SNew с аргументами SOptimusNodePaletteItem, InCreateData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает SNew(SOptimusNodePaletteItem, InCreateData)
```

<a id="sym-60595"></a>

## SOptimusNodePalette::CollectAllActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 143 · function

```
void SOptimusNodePalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 143–151

```
145 Если (const TSharedPtr<FOptimusEditor> Editor = OwningEditor.Pin())
147   Объявляет — const UOptimusEditorGraphSchema* Schema = Cast<UOptimusEditorGraphSchema>(Editor->GetGraph()->GetSchema());
149   Вызывает Schema->GetGraphActions(OutAllActions, nullptr, Editor->GetGraph())
```

<a id="sym-60596"></a>

## SOptimusNodePalette::GraphCollectionNotify

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.cpp, строка 154 · function

```
void SOptimusNodePalette::GraphCollectionNotify(EOptimusGlobalNotifyType InType,UObject * InObject)
```

AST · строки 154–163

```
159 Если (InType == EOptimusGlobalNotifyType::NodeTypeAdded || InType == EOptimusGlobalNotifyType::NodeTypeRemoved)
161   Вызывает RefreshActionsList(true)
```

<a id="sym-60597"></a>

## SOptimusNodePaletteItem::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 18 · function

```
SOptimusNodePaletteItem::SLATE_BEGIN_ARGS(SOptimusNodePaletteItem)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-60598"></a>

## SOptimusNodePaletteItem::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 19 · prototype

```
SOptimusNodePaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-60599"></a>

## SOptimusNodePaletteItem::CreateHotkeyDisplayWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 25 · prototype

```
TSharedRef<SWidget> SOptimusNodePaletteItem::CreateHotkeyDisplayWidget(const FSlateFontInfo & NameFont,const TSharedPtr<const FInputChord> HotkeyChord)
```

[Разбор связанной реализации](symbols-0061.md#sym-60589)

Комментарий исходника

```
Create the hotkey display widget
```

<a id="sym-60600"></a>

## SOptimusNodePaletteItem::GetItemTooltip

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 27 · prototype

```
FText SOptimusNodePaletteItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60590)

<a id="sym-60601"></a>

## SOptimusNodePalette::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 37 · function

```
SOptimusNodePalette::SLATE_BEGIN_ARGS(SOptimusNodePalette)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-60602"></a>

## SOptimusNodePalette::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 38 · prototype

```
SOptimusNodePalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-60603"></a>

## SOptimusNodePalette::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 43 · prototype

```
void SOptimusNodePalette::Refresh()
```

[Разбор связанной реализации](symbols-0061.md#sym-60593)

Комментарий исходника

```
Forcibly refresh
```

<a id="sym-60604"></a>

## SOptimusNodePalette::OnCreateWidgetForAction

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 47 · prototype

```
TSharedRef<SWidget> SOptimusNodePalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0061.md#sym-60594)

Комментарий исходника

```
SGraphPalette overrides
```

<a id="sym-60605"></a>

## SOptimusNodePalette::CollectAllActions

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 48 · prototype

```
void SOptimusNodePalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0061.md#sym-60595)

<a id="sym-60606"></a>

## SOptimusNodePalette::GraphCollectionNotify

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusNodePalette.h, строка 52 · prototype

```
void SOptimusNodePalette::GraphCollectionNotify(EOptimusGlobalNotifyType InType,UObject * InObject)
```

[Разбор связанной реализации](symbols-0061.md#sym-60596)

<a id="sym-60607"></a>

## SOptimusShaderTextDocumentTab::SOptimusShaderTextDocumentTab

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 21 · function

```
SOptimusShaderTextDocumentTab::SOptimusShaderTextDocumentTab()
```

AST · строки 21–25

```
22 Инициализирует — : SyntaxHighlighterDeclarations(FOptimusHLSLSyntaxHighlighter::Create()) , SyntaxHighlighterShaderText(FOptimusHLSLSyntaxHighlighter::Create())
24 Пустое тело функции.
```

<a id="sym-60608"></a>

## SOptimusShaderTextDocumentTab::~SOptimusShaderTextDocumentTab

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 27 · function

```
SOptimusShaderTextDocumentTab::~SOptimusShaderTextDocumentTab()
```

AST · строки 27–36

```
29 Если (HasValidShaderTextProvider())
31   Если (TSharedPtr<FOptimusEditor> Editor = OwningEditor.Pin())
33     Вызывает Editor->OnDiagnosticsUpdated().RemoveAll(this)
```

<a id="sym-60609"></a>

## SOptimusShaderTextDocumentTab::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 38 · function

```
void SOptimusShaderTextDocumentTab::Construct(const FArguments & InArgs,UObject * InShaderTextProviderObject,TWeakPtr<FOptimusEditor> InEditor,TSharedRef<SDockTab> InDocumentHostTab)
```

AST · строки 38–101

```
40 Записывает в ShaderTextProviderObject значение InShaderTextProviderObject
41 Записывает в OwningEditor значение InEditor
43 Вызывает check(HasValidShaderTextProvider())
45 Если (TSharedPtr<FOptimusEditor> Editor = OwningEditor.Pin())
47   Вызывает Editor->OnDiagnosticsUpdated().AddSP(this, &SOptimusShaderTextDocumentTab::OnDiagnosticsUpdated)
50 Объявляет — const FText DeclarationsTitle = LOCTEXT("OptimusShaderTextDocumentTab_Declarations_Title", "Declarations (Read-Only)");
51 Объявляет — const FText ShaderTextTitle = LOCTEXT("OptimusShaderTextDocumentTab_ShaderText_Title", "Shader Text");
53 Объявляет — SExpandableArea::FArguments ExpandableAreaArgs;
54 Вызывает ExpandableAreaArgs.AreaTitleFont(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle"))
56 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Vertical) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) + SSplitter::Slot() .Value(1.0) .SizeRule(this, &SOptimusShaderTextDocumentTab::GetDeclarationsSectionSizeRule) [ SAssignNew(DeclarationsExpandableArea,SExpandableArea) = ExpandableAreaArgs .AreaTitle(DeclarationsTitle) .InitiallyCollapsed(true) .AllowAnimatedTransition(false) .BodyContent() [ SAssignNew(DeclarationsTextBox,SOptimusShaderTextDocumentTextBox) .Text(this, &SOptimusShaderTextDocumentTab::GetDeclarationsAsText) .IsReadOnly(true) .Marshaller(SyntaxHighlighterDeclarations) ] ] + SSplitter::Slot() .Value(1.0) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ConstructNonExpandableHeaderWidget(ExpandableAreaArgs.AreaTitle(ShaderTextTitle)) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ShaderTextTextBox, SOptimusShaderTextDocumentTextBox) .Text(this, &SOptimusShaderTextDocumentTab::GetShaderTextAsText) .IsReadOnly(this, &SOptimusShaderTextDocumentTab::IsShaderTextReadOnly) .Marshaller(SyntaxHighlighterShaderText) .OnTextChanged(this, &SOptimusShaderTextDocumentTab::OnShaderTextChanged) ] ] ]
100 Вызывает OnDiagnosticsUpdated()
```

<a id="sym-60610"></a>

## SOptimusShaderTextDocumentTab::ConstructNonExpandableHeaderWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 103 · function

```
TSharedRef<SWidget> SOptimusShaderTextDocumentTab::ConstructNonExpandableHeaderWidget(const SExpandableArea::FArguments & InArgs) const
```

AST · строки 103–139

```
105 Объявляет — const TAttribute<const FSlateBrush*> TitleBorderImage = FStyleDefaults::GetNoBrush();
106 Объявляет — const TAttribute<FSlateColor> TitleBorderBackgroundColor = FLinearColor::Transparent;
107 Объявляет — const FVector2d SpacerSize = InArgs._Style->CollapsedImage.GetImageSize();
109 Возвращает SNew(SBorder ) .BorderImage(TitleBorderImage) .BorderBackgroundColor(TitleBorderBackgroundColor) .Padding(0.0f) [ SNew( SButton ) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(InArgs._HeaderPadding) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(InArgs._AreaTitlePadding) .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(SpacerSize) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._AreaTitle) .Font(InArgs._AreaTitleFont) ] ] ]
```

<a id="sym-60611"></a>

## SOptimusShaderTextDocumentTab::GetDeclarationsSectionSizeRule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 142 · function

```
SSplitter::ESizeRule SOptimusShaderTextDocumentTab::GetDeclarationsSectionSizeRule() const
```

AST · строки 142–153

```
144 Объявляет — SSplitter::ESizeRule SizeRule = SSplitter::ESizeRule::FractionOfParent;
146 Если (ensure(DeclarationsExpandableArea.IsValid()))
148   Записывает в SizeRule значение DeclarationsExpandableArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
152 Возвращает SizeRule
```

<a id="sym-60612"></a>

## SOptimusShaderTextDocumentTab::HasValidShaderTextProvider

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 155 · function

```
bool SOptimusShaderTextDocumentTab::HasValidShaderTextProvider() const
```

AST · строки 155–158

```
157 Возвращает (GetProviderInterface() != nullptr)
```

<a id="sym-60613"></a>

## SOptimusShaderTextDocumentTab::GetProviderInterface

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 160 · function

```
IOptimusShaderTextProvider * SOptimusShaderTextDocumentTab::GetProviderInterface() const
```

AST · строки 160–163

```
162 Возвращает Cast<IOptimusShaderTextProvider>(ShaderTextProviderObject)
```

<a id="sym-60614"></a>

## SOptimusShaderTextDocumentTab::GetDeclarationsAsText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 165 · function

```
FText SOptimusShaderTextDocumentTab::GetDeclarationsAsText() const
```

AST · строки 165–172

```
167 Если (HasValidShaderTextProvider())
169   Возвращает FText::FromString(GetProviderInterface()->GetDeclarations())
171 Возвращает FText::GetEmpty()
```

<a id="sym-60615"></a>

## SOptimusShaderTextDocumentTab::GetShaderTextAsText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 174 · function

```
FText SOptimusShaderTextDocumentTab::GetShaderTextAsText() const
```

AST · строки 174–181

```
176 Если (HasValidShaderTextProvider())
178   Возвращает FText::FromString(GetProviderInterface()->GetShaderText())
180 Возвращает FText::GetEmpty()
```

<a id="sym-60616"></a>

## SOptimusShaderTextDocumentTab::OnShaderTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 183 · function

```
void SOptimusShaderTextDocumentTab::OnShaderTextChanged(const FText & InText) const
```

AST · строки 183–189

```
185 Если (HasValidShaderTextProvider())
187   Вызывает GetProviderInterface()->SetShaderText(InText.ToString())
```

<a id="sym-60617"></a>

## SOptimusShaderTextDocumentTab::OnDiagnosticsUpdated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 191 · function

```
void SOptimusShaderTextDocumentTab::OnDiagnosticsUpdated() const
```

AST · строки 191–207

```
193 Если (TSharedPtr<FOptimusEditor> Editor = OwningEditor.Pin())
195   Объявляет — TArray<FOptimusCompilerDiagnostic> Diagnostics;
196   Перебор — for (FOptimusCompilerDiagnostic const& Diagnostic : Editor->GetCompilationDiagnostics())
198     Если (Diagnostic.Object == ShaderTextProviderObject)
200       Вызывает Diagnostics.Add(Diagnostic)
204   Вызывает SyntaxHighlighterShaderText->SetCompilerMessages(Diagnostics)
205   Вызывает ShaderTextTextBox->Refresh()
```

<a id="sym-60618"></a>

## SOptimusShaderTextDocumentTab::IsShaderTextReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.cpp, строка 209 · function

```
bool SOptimusShaderTextDocumentTab::IsShaderTextReadOnly() const
```

AST · строки 209–217

```
211 Если (IOptimusShaderTextProvider* Provider = Cast<IOptimusShaderTextProvider>(ShaderTextProviderObject))
213   Возвращает Provider->IsShaderTextReadOnly()
216 Возвращает false
```

<a id="sym-60619"></a>

## SOptimusShaderTextDocumentTab::SOptimusShaderTextDocumentTab

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 24 · prototype

```
SOptimusShaderTextDocumentTab::SOptimusShaderTextDocumentTab()
```

[Разбор связанной реализации](symbols-0061.md#sym-60607)

<a id="sym-60620"></a>

## SOptimusShaderTextDocumentTab::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 27 · function

```
SOptimusShaderTextDocumentTab::SLATE_BEGIN_ARGS(SOptimusShaderTextDocumentTab)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-60621"></a>

## SOptimusShaderTextDocumentTab::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 28 · prototype

```
SOptimusShaderTextDocumentTab::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-60622"></a>

## SOptimusShaderTextDocumentTab::ConstructNonExpandableHeaderWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 33 · prototype

```
TSharedRef<SWidget> SOptimusShaderTextDocumentTab::ConstructNonExpandableHeaderWidget(const SExpandableArea::FArguments & InArgs) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60610)

<a id="sym-60623"></a>

## SOptimusShaderTextDocumentTab::GetDeclarationsSectionSizeRule

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 34 · prototype

```
SSplitter::ESizeRule SOptimusShaderTextDocumentTab::GetDeclarationsSectionSizeRule() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60611)

<a id="sym-60624"></a>

## SOptimusShaderTextDocumentTab::HasValidShaderTextProvider

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 36 · prototype

```
bool SOptimusShaderTextDocumentTab::HasValidShaderTextProvider() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60612)

<a id="sym-60625"></a>

## SOptimusShaderTextDocumentTab::GetProviderInterface

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 37 · prototype

```
IOptimusShaderTextProvider * SOptimusShaderTextDocumentTab::GetProviderInterface() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60613)

<a id="sym-60626"></a>

## SOptimusShaderTextDocumentTab::GetDeclarationsAsText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 38 · prototype

```
FText SOptimusShaderTextDocumentTab::GetDeclarationsAsText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60614)

<a id="sym-60627"></a>

## SOptimusShaderTextDocumentTab::GetShaderTextAsText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 39 · prototype

```
FText SOptimusShaderTextDocumentTab::GetShaderTextAsText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60615)

<a id="sym-60628"></a>

## SOptimusShaderTextDocumentTab::OnShaderTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 40 · prototype

```
void SOptimusShaderTextDocumentTab::OnShaderTextChanged(const FText & InText) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60616)

<a id="sym-60629"></a>

## SOptimusShaderTextDocumentTab::OnDiagnosticsUpdated

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 41 · prototype

```
void SOptimusShaderTextDocumentTab::OnDiagnosticsUpdated() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60617)

<a id="sym-60630"></a>

## SOptimusShaderTextDocumentTab::IsShaderTextReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTab.h, строка 42 · prototype

```
bool SOptimusShaderTextDocumentTab::IsShaderTextReadOnly() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60618)

<a id="sym-60631"></a>

## GetNumSpacesAtStartOfLine

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 22 · function

```
int32 GetNumSpacesAtStartOfLine(const FString & InLine)
```

AST · строки 22–36

```
24 Объявляет — int32 NumSpaces = 0;
25 Перебор — for (const TCHAR Char : InLine)
27   Если ((Char != TEXT(' ')))
29     Выходит из ближайшего цикла или switch — break;
32   Операция — NumSpaces++
35 Возвращает NumSpaces
```

<a id="sym-60632"></a>

## IsOpenBrace

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 38 · function

```
bool IsOpenBrace(const TCHAR & InCharacter)
```

AST · строки 38–41

```
40 Возвращает (InCharacter == TEXT('{') || InCharacter == TEXT('[') || InCharacter == TEXT('('))
```

<a id="sym-60633"></a>

## IsCloseBrace

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 43 · function

```
bool IsCloseBrace(const TCHAR & InCharacter)
```

AST · строки 43–46

```
45 Возвращает (InCharacter == TEXT('}') || InCharacter == TEXT(']') || InCharacter == TEXT(')'))
```

<a id="sym-60634"></a>

## GetMatchedCloseBrace

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 48 · function

```
TCHAR GetMatchedCloseBrace(const TCHAR & InCharacter)
```

AST · строки 48–52

```
50 Возвращает InCharacter == TEXT('{') ? TEXT('}') : (InCharacter == TEXT('[') ? TEXT(']') : TEXT(')'))
```

<a id="sym-60635"></a>

## IsWhiteSpace

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 54 · function

```
bool IsWhiteSpace(const TCHAR & InCharacter)
```

AST · строки 54–57

```
56 Возвращает InCharacter == TEXT(' ') || InCharacter == TEXT('\r') || InCharacter == TEXT('\n')
```

<a id="sym-60636"></a>

## FOptimusShaderTextEditorDocumentTextBoxCommands::FOptimusShaderTextEditorDocumentTextBoxCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 60 · function

```
FOptimusShaderTextEditorDocumentTextBoxCommands::FOptimusShaderTextEditorDocumentTextBoxCommands()
```

AST · строки 60–68

```
61 Инициализирует — : TCommands<FOptimusShaderTextEditorDocumentTextBoxCommands>( "OptimusShaderTextEditorDocumentTextBox", // Context name for fast lookup NSLOCTEXT("Contexts", "OptimusShaderTextEditorDocumentTextBox", "Deformer Shader Text Editor Document TextBox"), // Localized context name for displaying NAME_None, FAppStyle::GetAppStyleSetName() )
67 Пустое тело функции.
```

<a id="sym-60637"></a>

## FOptimusShaderTextEditorDocumentTextBoxCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 70 · function

```
void FOptimusShaderTextEditorDocumentTextBoxCommands::RegisterCommands()
```

AST · строки 70–77

```
72 Вызывает UI_COMMAND(Search, "Search", "Search for a String", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control))
73 Вызывает UI_COMMAND(NextOccurrence, "Next Occurrence", "Go to Next Occurrence", EUserInterfaceActionType::Button, FInputChord(EKeys::F3, EModifierKey::None))
74 Вызывает UI_COMMAND(PreviousOccurrence, "Previous Occurrence", "Go to Previous Occurrence", EUserInterfaceActionType::Button, FInputChord(EKeys::F3, EModifierKey::Shift))
76 Вызывает UI_COMMAND(ToggleComment, "Toggle Comment", "Comment/Uncomment selected lines", EUserInterfaceActionType::Button, FInputChord(EKeys::Slash, EModifierKey::Control))
```

<a id="sym-60638"></a>

## SOptimusShaderTextDocumentTextBox::SOptimusShaderTextDocumentTextBox

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 79 · function

```
SOptimusShaderTextDocumentTextBox::SOptimusShaderTextDocumentTextBox()
```

AST · строки 79–84

```
80 Инициализирует — : bIsSearchBarHidden(true) , TopLevelCommandList(MakeShared<FUICommandList>()) , TextCommandList(MakeShared<FUICommandList>())
83 Пустое тело функции.
```

<a id="sym-60639"></a>

## SOptimusShaderTextDocumentTextBox::~SOptimusShaderTextDocumentTextBox

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 86 · function

```
SOptimusShaderTextDocumentTextBox::~SOptimusShaderTextDocumentTextBox()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-60640"></a>

## SOptimusShaderTextDocumentTextBox::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 90 · function

```
void SOptimusShaderTextDocumentTextBox::Construct(const FArguments & InArgs)
```

AST · строки 90–172

```
92 Вызывает RegisterCommands()
94 Объявляет — const TSharedPtr<SScrollBar> HScrollBar = SNew(SScrollBar) .Orientation(EOrientation::Orient_Horizontal);
98 Объявляет — const TSharedPtr<SScrollBar> VScrollBar = SNew(SScrollBar) .Orientation(EOrientation::Orient_Vertical);
102 Объявляет — const FTextBlockStyle &TextStyle = FOptimusEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TextEditor.NormalText");
103 Объявляет — const FSlateFontInfo &Font = TextStyle.Font;
105 Объявляет — const bool bReadOnly = InArgs._IsReadOnly.Get();
106 Объявляет — const FOptimusShaderTextEditorDocumentTextBoxCommands& Commands = FOptimusShaderTextEditorDocumentTextBoxCommands::Get();
108 Записывает в Text значение SNew(SMultiLineEditableText) .Font(Font) .TextStyle(&TextStyle) .Text(InArgs._Text) .OnTextChanged(InArgs._OnTextChanged) .OnKeyCharHandler(this, &SOptimusShaderTextDocumentTextBox::OnTextKeyChar) .OnKeyDownHandler(this, &SOptimusShaderTextDocumentTextBox::OnTextKeyDown) // By default, the Tab key gets routed to "next widget". We want to disable that behaviour. .OnIsTypedCharValid_Lambda([](const TCHAR InChar) { return true; }) .Marshaller(InArgs._Marshaller) .AutoWrapText(false) .ClearTextSelectionOnFocusLoss(false) .AllowContextMenu(true) .ContextMenuExtender( FMenuExtensionDelegate::CreateLambda( [this, bReadOnly, Commands](FMenuBuilder& InBuilder) { if (!bReadOnly) { InBuilder.PushCommandList(TextCommandList); InBuilder.AddMenuEntry(Commands.ToggleComment); InBuilder.PopCommandList(); } })) .IsReadOnly(bReadOnly) .HScrollBar(HScrollBar) .VScrollBar(VScrollBar)
138 Записывает в SearchBar значение SNew(SOptimusShaderTextSearchWidget) .OnTextChanged(this, &SOptimusShaderTextDocumentTextBox::OnSearchTextChanged) .OnTextCommitted(this, &SOptimusShaderTextDocumentTextBox::OnSearchTextCommitted) .SearchResultData(this, &SOptimusShaderTextDocumentTextBox::GetSearchResultData) .OnResultNavigationButtonClicked(this, &SOptimusShaderTextDocumentTextBox::OnSearchResultNavigationButtonClicked)
145 Операция — ChildSlot [ SAssignNew(TabBody, SVerticalBox) + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FOptimusEditorStyle::Get().GetBrush("TextEditor.Border")) .BorderBackgroundColor(FLinearColor::Black) [ SNew(SGridPanel) .FillColumn(0,1.0f) .FillRow(0,1.0f) +SGridPanel::Slot(0,0) [ Text.ToSharedRef() ] +SGridPanel::Slot(1,0) [ VScrollBar.ToSharedRef() ] +SGridPanel::Slot(0,1) [ HScrollBar.ToSharedRef() ] ] ] ]
```

<a id="sym-60641"></a>

## SOptimusShaderTextDocumentTextBox::Construct::__anon1da4f44f0102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 117 · function

```
SOptimusShaderTextDocumentTextBox::Construct::__anon1da4f44f0102(const TCHAR InChar)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает true
```

<a id="sym-60642"></a>

## SOptimusShaderTextDocumentTextBox::Construct::__anon1da4f44f0202

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 125 · function

```
SOptimusShaderTextDocumentTextBox::Construct::__anon1da4f44f0202(FMenuBuilder& InBuilder)
```

Лямбда AST · строки 125–133

```
124 Захват лямбды — [this, bReadOnly, Commands]
126 Если (!bReadOnly)
128   Вызывает InBuilder.PushCommandList(TextCommandList)
129   Вызывает InBuilder.AddMenuEntry(Commands.ToggleComment)
130   Вызывает InBuilder.PopCommandList()
```

<a id="sym-60643"></a>

## SOptimusShaderTextDocumentTextBox::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 174 · function

```
void SOptimusShaderTextDocumentTextBox::RegisterCommands()
```

AST · строки 174–198

```
177 Объявляет — const FOptimusShaderTextEditorDocumentTextBoxCommands& Commands = FOptimusShaderTextEditorDocumentTextBoxCommands::Get();
179 Вызывает TopLevelCommandList->MapAction( Commands.Search, FExecuteAction::CreateSP(this, &SOptimusShaderTextDocumentTextBox::OnTriggerSearch) )
184 Вызывает TopLevelCommandList->MapAction( Commands.NextOccurrence, FExecuteAction::CreateSP(this, &SOptimusShaderTextDocumentTextBox::OnGoToNextOccurrence) )
188 Вызывает TopLevelCommandList->MapAction( Commands.PreviousOccurrence, FExecuteAction::CreateSP(this, &SOptimusShaderTextDocumentTextBox::OnGoToPreviousOccurrence) )
194 Вызывает TextCommandList->MapAction( Commands.ToggleComment, FExecuteAction::CreateSP(this, &SOptimusShaderTextDocumentTextBox::OnToggleComment) )
```

<a id="sym-60644"></a>

## SOptimusShaderTextDocumentTextBox::OnPreviewKeyDown

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 200 · function

```
FReply SOptimusShaderTextDocumentTextBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 200–218

```
202 Объявляет — const FKey Key = InKeyEvent.GetKey();
204 Если (Key == EKeys::Escape)
206   Если (HandleEscape())
208     Возвращает FReply::Handled()
212 Если (TopLevelCommandList->ProcessCommandBindings(InKeyEvent))
214   Возвращает FReply::Handled()
217 Возвращает SCompoundWidget::OnPreviewKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-60645"></a>

## SOptimusShaderTextDocumentTextBox::HandleEscape

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 220 · function

```
bool SOptimusShaderTextDocumentTextBox::HandleEscape()
```

AST · строки 220–228

```
222 Если (HideSearchBar())
224   Возвращает true
227 Возвращает false
```

<a id="sym-60646"></a>

## SOptimusShaderTextDocumentTextBox::ShowSearchBar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 230 · function

```
void SOptimusShaderTextDocumentTextBox::ShowSearchBar()
```

AST · строки 230–242

```
232 Если (bIsSearchBarHidden)
234   Записывает в bIsSearchBarHidden значение false
236   Операция — TabBody->InsertSlot(0) .AutoHeight() [ SearchBar.ToSharedRef() ]
```

<a id="sym-60647"></a>

## SOptimusShaderTextDocumentTextBox::HideSearchBar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 244 · function

```
bool SOptimusShaderTextDocumentTextBox::HideSearchBar()
```

AST · строки 244–259

```
246 Если (!bIsSearchBarHidden)
248   Записывает в bIsSearchBarHidden значение true
249   Вызывает SearchBar->ClearSearchText()
250   Вызывает TabBody->RemoveSlot(SearchBar.ToSharedRef())
252   Вызывает FSlateApplication::Get().ForEachUser([&](FSlateUser& User) { User.SetFocus(Text.ToSharedRef(), EFocusCause::SetDirectly); })
255   Возвращает true
258 Возвращает false
```

<a id="sym-60648"></a>

## SOptimusShaderTextDocumentTextBox::HideSearchBar::__anon1da4f44f0302

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 252 · function

```
SOptimusShaderTextDocumentTextBox::HideSearchBar::__anon1da4f44f0302(FSlateUser& User)
```

Лямбда AST · строки 252–254

```
252 Захват лямбды — [&]
253 Вызывает User.SetFocus(Text.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-60649"></a>

## SOptimusShaderTextDocumentTextBox::OnTriggerSearch

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 261 · function

```
void SOptimusShaderTextDocumentTextBox::OnTriggerSearch()
```

AST · строки 261–268

```
263 Вызывает ShowSearchBar()
265 Объявляет — FText SelectedText = Text->GetSelectedText();
267 Вызывает SearchBar->TriggerSearch(SelectedText)
```

<a id="sym-60650"></a>

## SOptimusShaderTextDocumentTextBox::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 270 · function

```
void SOptimusShaderTextDocumentTextBox::Refresh() const
```

Передаёт управление Text->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает Text->Refresh()
```

<a id="sym-60651"></a>

## SOptimusShaderTextDocumentTextBox::OnSearchTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 276 · function

```
void SOptimusShaderTextDocumentTextBox::OnSearchTextChanged(const FText & InTextToSearch)
```

AST · строки 276–283

```
280 Вызывает Text->GoTo(Text->GetSelection().GetBeginning())
282 Вызывает Text->SetSearchText(InTextToSearch)
```

<a id="sym-60652"></a>

## SOptimusShaderTextDocumentTextBox::OnSearchTextCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 285 · function

```
void SOptimusShaderTextDocumentTextBox::OnSearchTextCommitted(const FText & InTextToSearch,ETextCommit::Type InCommitType)
```

AST · строки 285–298

```
287 Если (!InTextToSearch.EqualTo(Text->GetSearchText()))
289   Вызывает Text->SetSearchText(InTextToSearch)
291 Иначе
293   Если (InCommitType == ETextCommit::Type::OnEnter)
295     Вызывает OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection::Next)
```

<a id="sym-60653"></a>

## SOptimusShaderTextDocumentTextBox::GetSearchResultData

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 300 · function

```
TOptional<SSearchBox::FSearchResultData> SOptimusShaderTextDocumentTextBox::GetSearchResultData() const
```

AST · строки 300–314

```
302 Объявляет — FText SearchText = Text->GetSearchText();
304 Если (!SearchText.IsEmpty())
306   Объявляет — SSearchBox::FSearchResultData Result;
307   Записывает в Result.CurrentSearchResultIndex значение Text->GetSearchResultIndex()
308   Записывает в Result.NumSearchResults значение Text->GetNumSearchResults()
310   Возвращает Result
313 Возвращает TOptional<SSearchBox::FSearchResultData>()
```

<a id="sym-60654"></a>

## SOptimusShaderTextDocumentTextBox::OnSearchResultNavigationButtonClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 316 · function

```
void SOptimusShaderTextDocumentTextBox::OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection InDirection)
```

Передаёт управление Text->AdvanceSearch с аргументами InDirection == SSearchBox::SearchDirection::Previous. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает Text->AdvanceSearch(InDirection == SSearchBox::SearchDirection::Previous)
```

<a id="sym-60655"></a>

## SOptimusShaderTextDocumentTextBox::OnGoToNextOccurrence

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 321 · function

```
void SOptimusShaderTextDocumentTextBox::OnGoToNextOccurrence()
```

Передаёт управление OnSearchResultNavigationButtonClicked с аргументами SSearchBox::SearchDirection::Next. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection::Next)
```

<a id="sym-60656"></a>

## SOptimusShaderTextDocumentTextBox::OnGoToPreviousOccurrence

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 326 · function

```
void SOptimusShaderTextDocumentTextBox::OnGoToPreviousOccurrence()
```

Передаёт управление OnSearchResultNavigationButtonClicked с аргументами SSearchBox::SearchDirection::Previous. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection::Previous)
```

<a id="sym-60657"></a>

## SOptimusShaderTextDocumentTextBox::OnTextKeyDown

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 331 · function

```
FReply SOptimusShaderTextDocumentTextBox::OnTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent) const
```

AST · строки 331–342

```
335 Если (TextCommandList->ProcessCommandBindings(InKeyEvent))
337   Возвращает FReply::Handled()
341 Возвращает FReply::Unhandled()
```

<a id="sym-60658"></a>

## SOptimusShaderTextDocumentTextBox::OnToggleComment

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 345 · function

```
void SOptimusShaderTextDocumentTextBox::OnToggleComment() const
```

AST · строки 345–461

```
347 Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
349 Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
351 Объявляет — const FTextSelection Selection = Text->GetSelection();
352 Объявляет — const FTextLocation SelectionStart = CursorLocation == Selection.GetBeginning() ? Selection.GetEnd() : Selection.GetBeginning();
356 Объявляет — FTextLocation NewCursorLocation = CursorLocation;
357 Объявляет — FTextLocation NewSelectionStart = SelectionStart;
359 Объявляет — const int32 StartLine = Selection.GetBeginning().GetLineIndex();
360 Объявляет — const int32 EndLine = Selection.GetEnd().GetLineIndex();
362 Объявляет — bool bShouldComment = false;
363 Объявляет — bool bAreAllLinesEmpty = true;
364 Объявляет — int32 MinNumLeadingSpaces = INDEX_NONE;
365 Цикл — for (int32 Index = StartLine; Index <= EndLine; Index++)
367   Объявляет — FString Line;
368   Вызывает Text->GetTextLine(Index, Line)
370   Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(Line);
371   Если (NumSpaces >= Line.Len())
373     Переходит к следующей итерации — continue;
376   Записывает в bAreAllLinesEmpty значение false
378   Объявляет — FStringView LineView(&Line[NumSpaces]);
379   Если (!LineView.StartsWith(TEXT("//")))
381     Записывает в bShouldComment значение true
384   Записывает в MinNumLeadingSpaces значение MinNumLeadingSpaces == INDEX_NONE ? NumSpaces : FMath::Min(MinNumLeadingSpaces, NumSpaces)
390 Записывает в MinNumLeadingSpaces значение MinNumLeadingSpaces / 4 * 4
393 Объявляет — const bool bShouldGoToNewLine = !Text->AnyTextSelected() && (bShouldComment || bAreAllLinesEmpty);
395 Цикл — for (int32 Index = StartLine; Index <= EndLine; Index++)
397   Объявляет — FString Line;
398   Вызывает Text->GetTextLine(Index, Line)
400   Если (!Line.IsEmpty())
402     Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(Line);
403     Если (NumSpaces < Line.Len())
405       Объявляет — int32 LineShift = 0;
406       Если (bShouldComment)
408         Вызывает Text->GoTo(FTextLocation(Index, MinNumLeadingSpaces))
409         Вызывает Text->InsertTextAtCursor(TEXT("// "))
410         Записывает в LineShift значение 3
412       Иначе
414         Объявляет — int32 CommentOffset = Line.Find("//");
415         Если (ensure(CommentOffset != INDEX_NONE))
417           Объявляет — int32 ContentOffset = Line.IsValidIndex(CommentOffset+2) && Line[CommentOffset+2] == TEXT(' ') ? 3 : 2;
420           Вызывает Text->SelectText({Index, CommentOffset}, {Index, CommentOffset+ContentOffset})
421           Вызывает Text->DeleteSelectedText()
422           Записывает в LineShift значение -ContentOffset
426       Если (Index == CursorLocation.GetLineIndex())
428         Записывает в NewCursorLocation значение FTextLocation(CursorLocation, LineShift)
431       Если (Index == SelectionStart.GetLineIndex())
433         Записывает в NewSelectionStart значение FTextLocation(SelectionStart, LineShift)
439 Если (bShouldGoToNewLine)
442   Объявляет — int32 LineIndex = CursorLocation.GetLineIndex() + 1;
443   Если (LineIndex < const_cast<const SMultiLineEditableText*>(Text.Get())->GetTextLineCount())
445     Объявляет — FString Line;
446     Вызывает Text->GetTextLine(LineIndex, Line)
448     Объявляет — int32 Offset = FMath::Min(CursorLocation.GetOffset(), Line.Len());
450     Вызывает Text->GoTo({LineIndex, Offset})
452   Иначе
454     Вызывает Text->GoTo(NewCursorLocation)
457 Иначе
459   Вызывает Text->SelectText(NewSelectionStart, NewCursorLocation)
```

<a id="sym-60659"></a>

## SOptimusShaderTextDocumentTextBox::OnTextKeyChar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 464 · function

```
FReply SOptimusShaderTextDocumentTextBox::OnTextKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

AST · строки 464–684

```
468 Если (Text->IsTextReadOnly())
470   Возвращает FReply::Unhandled()
473 Объявляет — const TCHAR Character = InCharacterEvent.GetCharacter();
475 Если (Character == TEXT('\b'))
477   Если (!Text->AnyTextSelected())
481     Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
482     Объявляет — const int Offset = CursorLocation.GetOffset();
483     Объявляет — FString Line;
484     Вызывает Text->GetTextLine(CursorLocation.GetLineIndex(), Line)
486     Если (Line.IsValidIndex(Offset) && Line.IsValidIndex(Offset-1))
488       Если (IsOpenBrace(Line[Offset-1]))
490         Если (Line[Offset] == GetMatchedCloseBrace(Line[Offset-1]))
492           Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction ScopedTransaction(Text);
493           Вызывает Text->SelectText(FTextLocation(CursorLocation, -1),FTextLocation(CursorLocation, 1))
494           Вызывает Text->DeleteSelectedText()
495           Вызывает Text->GoTo(FTextLocation(CursorLocation, -1))
496           Возвращает FReply::Handled()
503   Возвращает FReply::Unhandled()
505 Иначе
505   Если (Character == TEXT('\t'))
507     Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
509     Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
511     Объявляет — const bool bShouldIncreaseIndentation = InCharacterEvent.GetModifierKeys().IsShiftDown() ? false : true;
514     Объявляет — const bool bShouldIndentLine = Text->AnyTextSelected() || (!Text->AnyTextSelected() && !bShouldIncreaseIndentation);
516     Если (bShouldIndentLine)
519       Объявляет — const FTextSelection Selection = Text->GetSelection();
520       Объявляет — const FTextLocation SelectionStart = CursorLocation == Selection.GetBeginning() ? Selection.GetEnd() : Selection.GetBeginning();
524       Объявляет — FTextLocation NewCursorLocation;
525       Объявляет — FTextLocation NewSelectionStart;
527       Объявляет — const int32 StartLine = Selection.GetBeginning().GetLineIndex();
528       Объявляет — const int32 EndLine = Selection.GetEnd().GetLineIndex();
530       Цикл — for (int32 Index = StartLine; Index <= EndLine; Index++)
532         Объявляет — const FTextLocation LineStart(Index, 0);
533         Вызывает Text->GoTo(LineStart)
535         Объявляет — FString Line;
536         Вызывает Text->GetTextLine(Index, Line)
537         Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(Line);
538         Объявляет — const int32 NumExtraSpaces = NumSpaces % 4;
541         Объявляет — int32 NumSpacesForIndentation;
542         Если (bShouldIncreaseIndentation)
544           Записывает в NumSpacesForIndentation значение NumExtraSpaces == 0 ? 4 : 4 - NumExtraSpaces
545           Вызывает Text->InsertTextAtCursor(FString::ChrN(NumSpacesForIndentation, TEXT(' ')))
547         Иначе
549           Записывает в NumSpacesForIndentation значение NumExtraSpaces == 0 ? FMath::Min(4, NumSpaces) : NumExtraSpaces
550           Вызывает Text->SelectText(LineStart,FTextLocation(LineStart, NumSpacesForIndentation))
551           Вызывает Text->DeleteSelectedText()
554         Объявляет — const int32 CursorShiftDirection = bShouldIncreaseIndentation ? 1 : -1;
555         Объявляет — const int32 CursorShift = NumSpacesForIndentation * CursorShiftDirection;
557         Если (Index == CursorLocation.GetLineIndex())
559           Записывает в NewCursorLocation значение FTextLocation(CursorLocation, CursorShift)
562         Если (Index == SelectionStart.GetLineIndex())
564           Записывает в NewSelectionStart значение FTextLocation(SelectionStart, CursorShift)
568       Вызывает Text->SelectText(NewSelectionStart, NewCursorLocation)
570     Иначе
572       Объявляет — FString Line;
573       Вызывает Text->GetCurrentTextLine(Line)
575       Объявляет — const int32 Offset = CursorLocation.GetOffset();
578       Если (ensure(bShouldIncreaseIndentation))
580         Объявляет — const int32 NumSpacesForIndentation = 4 - Offset % 4;
581         Вызывает Text->InsertTextAtCursor(FString::ChrN(NumSpacesForIndentation, TEXT(' ')))
585     Возвращает FReply::Handled()
587   Иначе
587     Если (Character == TEXT('\n') || Character == TEXT('\r'))
589       Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
592       Вызывает HandleAutoIndent()
594       Возвращает FReply::Handled()
596     Иначе
596       Если (IsOpenBrace(Character))
598         Объявляет — const TCHAR CloseBrace = GetMatchedCloseBrace(Character);
599         Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
600         Объявляет — FString Line;
601         Вызывает Text->GetCurrentTextLine(Line)
603         Объявляет — bool bShouldAutoInsertBraces = false;
605         Если (CursorLocation.GetOffset() < Line.Len())
607           Объявляет — const TCHAR NextChar = Text->GetCharacterAt(CursorLocation);
609           Если (IsWhiteSpace(NextChar))
611             Записывает в bShouldAutoInsertBraces значение true
613           Иначе
613             Если (IsCloseBrace(NextChar))
615               Объявляет — int32 BraceBalancePrior = 0;
616               Цикл — for (int32 Index = 0; Index < CursorLocation.GetOffset() && Index < Line.Len(); Index++)
618                 Обновляет BraceBalancePrior операцией += с (Line[Index] == Character)
619                 Обновляет BraceBalancePrior операцией -= с (Line[Index] == CloseBrace)
622               Объявляет — int32 BraceBalanceLater = 0;
623               Цикл — for (int32 Index = CursorLocation.GetOffset(); Index < Line.Len(); Index++)
625                 Обновляет BraceBalanceLater операцией += с (Line[Index] == Character)
626                 Обновляет BraceBalanceLater операцией -= с (Line[Index] == CloseBrace)
629               Если (BraceBalancePrior >= -BraceBalanceLater)
631                 Записывает в bShouldAutoInsertBraces значение true
635         Иначе
637           Записывает в bShouldAutoInsertBraces значение true
642         Если (bShouldAutoInsertBraces)
645           Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
646           Вызывает Text->InsertTextAtCursor(FString::Chr(Character))
647           Вызывает Text->InsertTextAtCursor(FString::Chr(CloseBrace))
648           Объявляет — const FTextLocation NewCursorLocation(Text->GetCursorLocation(), -1);
649           Вызывает Text->GoTo(NewCursorLocation)
650           Возвращает FReply::Handled()
653         Возвращает FReply::Unhandled()
655       Иначе
655         Если (IsCloseBrace(Character))
657           Если (!Text->AnyTextSelected())
659             Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
660             Объявляет — FString Line;
661             Вызывает Text->GetTextLine(CursorLocation.GetLineIndex(), Line)
663             Объявляет — const int32 Offset =CursorLocation.GetOffset();
665             Если (Line.IsValidIndex(Offset))
667               Если (Line[Offset] == Character)
671                 Вызывает Text->GoTo(FTextLocation(CursorLocation, 1))
672                 Возвращает FReply::Handled()
677           Возвращает FReply::Unhandled()
679         Иначе
682           Возвращает FReply::Unhandled()
```

<a id="sym-60660"></a>

## SOptimusShaderTextDocumentTextBox::HandleAutoIndent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.cpp, строка 687 · function

```
void SOptimusShaderTextDocumentTextBox::HandleAutoIndent() const
```

AST · строки 687–756

```
689 Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
690 Объявляет — const int32 CurLineIndex = CursorLocation.GetLineIndex();
691 Объявляет — const int32 LastLineIndex = CurLineIndex - 1;
693 Если (LastLineIndex > 0)
695   Объявляет — FString LastLine;
696   Вызывает Text->GetTextLine(LastLineIndex, LastLine)
698   Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(LastLine);
700   Объявляет — const int32 NumSpacesForCurrentIndentation = NumSpaces/4*4;
701   Объявляет — const FString CurrentIndentation = FString::ChrN(NumSpacesForCurrentIndentation, TEXT(' '));
702   Объявляет — const FString NextIndentation = FString::ChrN(NumSpacesForCurrentIndentation + 4, TEXT(' '));
705   Объявляет — int32 BraceBalance = 0;
706   Перебор — for (const TCHAR Char : LastLine)
708     Обновляет BraceBalance операцией += с (Char == TEXT('{'))
709     Обновляет BraceBalance операцией -= с (Char == TEXT('}'))
712   Если (BraceBalance <= 0)
714     Вызывает Text->InsertTextAtCursor(CurrentIndentation)
716   Иначе
718     Вызывает Text->InsertTextAtCursor(NextIndentation)
721     Объявляет — FString CurLine;
722     Вызывает Text->GetTextLine(CurLineIndex, CurLine)
724     Записывает в BraceBalance значение 0
725     Объявляет — int32 CloseBraceOffset = 0;
726     Перебор — for (const TCHAR Char : CurLine)
728       Обновляет BraceBalance операцией += с (Char == TEXT('{'))
729       Обновляет BraceBalance операцией -= с (Char == TEXT('}'))
732       Если (BraceBalance < 0)
734         Выходит из ближайшего цикла или switch — break;
737       Операция — CloseBraceOffset++
740     Если (BraceBalance < 0)
742       Объявляет — const FTextLocation SavedCursorLocation = Text->GetCursorLocation();
743       Объявляет — const FTextLocation CloseBraceLocation(CurLineIndex, CloseBraceOffset);
746       Объявляет — FString NewLineAndIndent(TEXT("\n"));
747       Вызывает NewLineAndIndent.Append(CurrentIndentation)
749       Вызывает Text->GoTo(CloseBraceLocation)
750       Вызывает Text->InsertTextAtCursor(NewLineAndIndent)
752       Вызывает Text->GoTo(SavedCursorLocation)
```

<a id="sym-60661"></a>

## FOptimusShaderTextEditorDocumentTextBoxCommands::FOptimusShaderTextEditorDocumentTextBoxCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 22 · prototype

```
FOptimusShaderTextEditorDocumentTextBoxCommands::FOptimusShaderTextEditorDocumentTextBoxCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60636)

<a id="sym-60662"></a>

## FOptimusShaderTextEditorDocumentTextBoxCommands::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 25 · prototype

```
void FOptimusShaderTextEditorDocumentTextBoxCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60637)

Комментарий исходника

```
TCommands<> overrides
```

<a id="sym-60663"></a>

## SOptimusShaderTextDocumentTextBox::SOptimusShaderTextDocumentTextBox

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 38 · prototype

```
SOptimusShaderTextDocumentTextBox::SOptimusShaderTextDocumentTextBox()
```

[Разбор связанной реализации](symbols-0061.md#sym-60638)

<a id="sym-60664"></a>

## SOptimusShaderTextDocumentTextBox::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 41 · function

```
SOptimusShaderTextDocumentTextBox::SLATE_BEGIN_ARGS(SOptimusShaderTextDocumentTextBox)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-60665"></a>

## SOptimusShaderTextDocumentTextBox::SLATE_ATTRIBUTE

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 43 · prototype

```
SOptimusShaderTextDocumentTextBox::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The initial text that will appear in the widget.
```

<a id="sym-60666"></a>

## SOptimusShaderTextDocumentTextBox::Refresh

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 61 · prototype

```
void SOptimusShaderTextDocumentTextBox::Refresh() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60650)

<a id="sym-60667"></a>

## SOptimusShaderTextDocumentTextBox::OnPreviewKeyDown

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 67 · prototype

```
FReply SOptimusShaderTextDocumentTextBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0061.md#sym-60644)

Комментарий исходника

```
use Preview Key Down so that the commands related to this tab is given the priority
```

<a id="sym-60668"></a>

## SOptimusShaderTextDocumentTextBox::RegisterCommands

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 69 · prototype

```
void SOptimusShaderTextDocumentTextBox::RegisterCommands()
```

[Разбор связанной реализации](symbols-0061.md#sym-60643)

<a id="sym-60669"></a>

## SOptimusShaderTextDocumentTextBox::HandleEscape

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 71 · prototype

```
bool SOptimusShaderTextDocumentTextBox::HandleEscape()
```

[Разбор связанной реализации](symbols-0061.md#sym-60645)

<a id="sym-60670"></a>

## SOptimusShaderTextDocumentTextBox::ShowSearchBar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 73 · prototype

```
void SOptimusShaderTextDocumentTextBox::ShowSearchBar()
```

[Разбор связанной реализации](symbols-0061.md#sym-60646)

<a id="sym-60671"></a>

## SOptimusShaderTextDocumentTextBox::HideSearchBar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 74 · prototype

```
bool SOptimusShaderTextDocumentTextBox::HideSearchBar()
```

[Разбор связанной реализации](symbols-0061.md#sym-60647)

<a id="sym-60672"></a>

## SOptimusShaderTextDocumentTextBox::OnTriggerSearch

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 76 · prototype

```
void SOptimusShaderTextDocumentTextBox::OnTriggerSearch()
```

[Разбор связанной реализации](symbols-0061.md#sym-60649)

<a id="sym-60673"></a>

## SOptimusShaderTextDocumentTextBox::OnSearchTextChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 77 · prototype

```
void SOptimusShaderTextDocumentTextBox::OnSearchTextChanged(const FText & InTextToSearch)
```

[Разбор связанной реализации](symbols-0061.md#sym-60651)

<a id="sym-60674"></a>

## SOptimusShaderTextDocumentTextBox::OnSearchTextCommitted

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 78 · prototype

```
void SOptimusShaderTextDocumentTextBox::OnSearchTextCommitted(const FText & InTextToSearch,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0061.md#sym-60652)

<a id="sym-60675"></a>

## SOptimusShaderTextDocumentTextBox::GetSearchResultData

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 79 · prototype

```
TOptional<SSearchBox::FSearchResultData> SOptimusShaderTextDocumentTextBox::GetSearchResultData() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60653)

<a id="sym-60676"></a>

## SOptimusShaderTextDocumentTextBox::OnSearchResultNavigationButtonClicked

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 80 · prototype

```
void SOptimusShaderTextDocumentTextBox::OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection InDirection)
```

[Разбор связанной реализации](symbols-0061.md#sym-60654)

<a id="sym-60677"></a>

## SOptimusShaderTextDocumentTextBox::OnGoToNextOccurrence

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 81 · prototype

```
void SOptimusShaderTextDocumentTextBox::OnGoToNextOccurrence()
```

[Разбор связанной реализации](symbols-0061.md#sym-60655)

<a id="sym-60678"></a>

## SOptimusShaderTextDocumentTextBox::OnGoToPreviousOccurrence

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 82 · prototype

```
void SOptimusShaderTextDocumentTextBox::OnGoToPreviousOccurrence()
```

[Разбор связанной реализации](symbols-0061.md#sym-60656)

<a id="sym-60679"></a>

## SOptimusShaderTextDocumentTextBox::OnTextKeyDown

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 84 · prototype

```
FReply SOptimusShaderTextDocumentTextBox::OnTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InCharacterEvent) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60657)

<a id="sym-60680"></a>

## SOptimusShaderTextDocumentTextBox::OnToggleComment

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 87 · prototype

```
void SOptimusShaderTextDocumentTextBox::OnToggleComment() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60658)

<a id="sym-60681"></a>

## SOptimusShaderTextDocumentTextBox::OnTextKeyChar

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 89 · prototype

```
FReply SOptimusShaderTextDocumentTextBox::OnTextKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60659)

<a id="sym-60682"></a>

## SOptimusShaderTextDocumentTextBox::HandleAutoIndent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextDocumentTextBox.h, строка 93 · prototype

```
void SOptimusShaderTextDocumentTextBox::HandleAutoIndent() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60660)

Комментарий исходника

```
Figure out if we need to auto-indent.
```

<a id="sym-60683"></a>

## FOptimusShaderTextEditorDocumentTabSummoner::FOptimusShaderTextEditorDocumentTabSummoner

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 24 · function

```
FOptimusShaderTextEditorDocumentTabSummoner::FOptimusShaderTextEditorDocumentTabSummoner(TWeakPtr<FOptimusEditor> InEditor)
```

AST · строки 24–28

```
25 Инициализирует — : FDocumentTabFactory(SOptimusShaderTextEditor::DocumentTabId, InEditor.Pin()) , EditorPtr(InEditor)
27 Пустое тело функции.
```

<a id="sym-60684"></a>

## FOptimusShaderTextEditorDocumentTabSummoner::IsPayloadSupported

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 31 · function

```
bool FOptimusShaderTextEditorDocumentTabSummoner::IsPayloadSupported(TSharedRef<FTabPayload> Payload) const
```

AST · строки 31–42

```
33 Если (Payload->PayloadType == NAME_Object && Payload->IsValid())
35   Объявляет — UObject* DocumentID = FTabPayload_UObject::CastChecked<UObject>(Payload);
36   Если (IOptimusShaderTextProvider* Provider = Cast<IOptimusShaderTextProvider>(DocumentID))
38     Возвращает true
41 Возвращает false
```

<a id="sym-60685"></a>

## FOptimusShaderTextEditorDocumentTabSummoner::ConstructTabName

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 47 · function

```
TAttribute<FText> FOptimusShaderTextEditorDocumentTabSummoner::ConstructTabName(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 47–54

```
49 Вызывает check(Info.TabInfo.IsValid())
51 Объявляет — const IOptimusShaderTextProvider* Provider = FTabPayload_UObject::CastChecked<IOptimusShaderTextProvider>(Info.Payload);
53 Возвращает FText::FromString(Provider->GetNameForShaderTextEditor())
```

<a id="sym-60686"></a>

## FOptimusShaderTextEditorDocumentTabSummoner::CreateTabBody

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 56 · function

```
TSharedRef<SWidget> FOptimusShaderTextEditorDocumentTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 56–65

```
58 Вызывает check(Info.TabInfo.IsValid())
60 Объявляет — UObject* ProviderObject = FTabPayload_UObject::CastChecked<UObject>(Info.Payload);
62 Объявляет — TSharedRef<SDockTab> DocumentHostTab = Info.TabInfo->GetTab().Pin().ToSharedRef();
64 Возвращает SNew(SOptimusShaderTextDocumentTab, ProviderObject, EditorPtr, DocumentHostTab)
```

<a id="sym-60687"></a>

## SOptimusShaderTextEditor::GetAllTabIds

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 72 · function

```
TArray<FName> SOptimusShaderTextEditor::GetAllTabIds()
```

AST · строки 72–77

```
74 Объявляет — TArray<FName> TabIds;
75 Вызывает TabIds.AddUnique(DocumentTabId)
76 Возвращает TabIds
```

<a id="sym-60688"></a>

## SOptimusShaderTextEditor::~SOptimusShaderTextEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 79 · function

```
SOptimusShaderTextEditor::~SOptimusShaderTextEditor()
```

AST · строки 79–85

```
81 Если (OwningEditor.Pin())
83   Вызывает OwningEditor.Pin()->UnsubscribeToGraphNotifies(OnGraphNotifyDelegate.GetHandle())
```

<a id="sym-60689"></a>

## SOptimusShaderTextEditor::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 87 · function

```
void SOptimusShaderTextEditor::Construct(const FArguments & InArgs,TWeakPtr<FOptimusEditor> InEditor,const TSharedRef<SDockTab> & InShaderTextEditorHostTab)
```

AST · строки 87–130

```
89 Записывает в OwningEditor значение InEditor
90 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InShaderTextEditorHostTab)
91 Вызывает InShaderTextEditorHostTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateStatic(&SOptimusShaderTextEditor::OnHostTabClosed))
93 Записывает в DocumentTracker значение MakeShareable(new FDocumentTracker)
95 Вызывает DocumentTracker->Initialize(OwningEditor.Pin())
96 Объявляет — const TSharedRef<FDocumentTabFactory> ShaderTextDocumentTabFactory = MakeShareable(new FOptimusShaderTextEditorDocumentTabSummoner(OwningEditor));
97 Вызывает DocumentTracker->RegisterDocumentFactory(ShaderTextDocumentTabFactory)
98 Вызывает DocumentTracker->SetTabManager(TabManager.ToSharedRef())
100 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("SOptimusShaderTextEditor1.0") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->SetHideTabWell(false) ->AddTab(SOptimusShaderTextEditor::DocumentTabId, ETabState::ClosedTab) ) );
112 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow( InShaderTextEditorHostTab );
114 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0) [ TabManager->RestoreFrom(Layout, ParentWindow).ToSharedRef() ] ]
124 Если (ensure(OwningEditor.Pin()))
126   Вызывает OwningEditor.Pin()->OnSelectedNodesChanged().AddSP(this, &SOptimusShaderTextEditor::HandleSelectedNodesChanged)
129 Вызывает OnGraphNotifyDelegate.BindSP(this, &SOptimusShaderTextEditor::HandleGraphNotified)
```

<a id="sym-60690"></a>

## SOptimusShaderTextEditor::OnHostTabClosed

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 132 · function

```
void SOptimusShaderTextEditor::OnHostTabClosed(TSharedRef<SDockTab> InShaderTextEditorHostTab)
```

AST · строки 132–152

```
134 Объявляет — const TSharedPtr<FTabManager> SubTabManager = FGlobalTabmanager::Get()->GetTabManagerForMajorTab(InShaderTextEditorHostTab);
136 Объявляет — const TArray<FName> TabIdToFind = GetAllTabIds();
137 Перебор — for (const FName TabId : TabIdToFind)
139   Цикл с условием — while(true)
141     Объявляет — TSharedPtr<SDockTab> DocumentTab = SubTabManager->FindExistingLiveTab(TabId);
142     Если (DocumentTab.IsValid())
144       Вызывает DocumentTab->RequestCloseTab()
146     Иначе
148       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-60691"></a>

## SOptimusShaderTextEditor::HandleSelectedNodesChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 154 · function

```
void SOptimusShaderTextEditor::HandleSelectedNodesChanged(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects) const
```

AST · строки 154–173

```
156 Перебор — for (const TWeakObjectPtr<UObject>& Object : InSelectedObjects)
158   Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(Object.Get());
160   Если (TSharedPtr<SDockTab> OpenedTab = DocumentTracker->OpenDocument(Payload, FDocumentTracker::OpenNewDocument))
162     Если (UOptimusNode* Node = Cast<UOptimusNode>(Object))
164       Если (ensure(OwningEditor.Pin()))
168         Вызывает OwningEditor.Pin()->SubscribeToGraphNotifies(Node->GetOwningGraph(), OnGraphNotifyDelegate)
```

<a id="sym-60692"></a>

## SOptimusShaderTextEditor::HandleGraphNotified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.cpp, строка 175 · function

```
void SOptimusShaderTextEditor::HandleGraphNotified(EOptimusGraphNotifyType InNotifyType,UOptimusNodeGraph * InGraph,UObject * InSubject) const
```

AST · строки 175–204

```
177 Выбор ветви — switch (InNotifyType)
179   Ветка EOptimusGraphNotifyType::NodeRemoved
181     Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(InSubject);
182     Вызывает DocumentTracker->CloseTab(Payload)
183     Выходит из ближайшего цикла или switch — break;
185   Ветка EOptimusGraphNotifyType::NodeDisplayNameChanged
187     Если (IOptimusShaderTextProvider* ShaderTextProvider = Cast<IOptimusShaderTextProvider>(InSubject))
189       Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(InSubject);
190       Объявляет — TArray<TSharedPtr<SDockTab>> Results;
191       Вызывает DocumentTracker->FindMatchingTabs(Payload,Results)
192       Перебор — for (TSharedPtr<SDockTab> Tab : Results)
194         Вызывает Tab->SetLabel(FText::FromString(ShaderTextProvider->GetNameForShaderTextEditor()))
197     Выходит из ближайшего цикла или switch — break;
199   Ветка default
201     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-60693"></a>

## SOptimusShaderTextEditor::GetAllTabIds

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.h, строка 21 · prototype

```
TArray<FName> SOptimusShaderTextEditor::GetAllTabIds()
```

[Разбор связанной реализации](symbols-0061.md#sym-60687)

<a id="sym-60694"></a>

## SOptimusShaderTextEditor::OnHostTabClosed

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.h, строка 22 · prototype

```
void SOptimusShaderTextEditor::OnHostTabClosed(TSharedRef<SDockTab> InShaderTextEditorHostTab)
```

[Разбор связанной реализации](symbols-0061.md#sym-60690)

<a id="sym-60695"></a>

## SOptimusShaderTextEditor::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.h, строка 26 · function

```
SOptimusShaderTextEditor::SLATE_BEGIN_ARGS(SOptimusShaderTextEditor)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-60696"></a>

## SOptimusShaderTextEditor::SLATE_END_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.h, строка 27 · prototype

```
SOptimusShaderTextEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-60697"></a>

## SOptimusShaderTextEditor::HandleSelectedNodesChanged

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.h, строка 37 · prototype

```
void SOptimusShaderTextEditor::HandleSelectedNodesChanged(const TArray<TWeakObjectPtr<UObject>> & InSelectedObjects) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60691)

<a id="sym-60698"></a>

## SOptimusShaderTextEditor::HandleGraphNotified

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextEditor.h, строка 38 · prototype

```
void SOptimusShaderTextEditor::HandleGraphNotified(EOptimusGraphNotifyType InNotifyType,UOptimusNodeGraph * InGraph,UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60692)

<a id="sym-60699"></a>

## SOptimusShaderTextSearchWidget::SOptimusShaderTextSearchWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.cpp, строка 13 · function

```
SOptimusShaderTextSearchWidget::SOptimusShaderTextSearchWidget()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-60700"></a>

## SOptimusShaderTextSearchWidget::~SOptimusShaderTextSearchWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.cpp, строка 17 · function

```
SOptimusShaderTextSearchWidget::~SOptimusShaderTextSearchWidget()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-60701"></a>

## SOptimusShaderTextSearchWidget::Construct

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.cpp, строка 21 · function

```
void SOptimusShaderTextSearchWidget::Construct(const FArguments & InArgs)
```

AST · строки 21–53

```
24 Объявляет — const FSearchBoxStyle& SearchBoxStyle = FOptimusEditorStyle::Get().GetWidgetStyle<FSearchBoxStyle>(TEXT("TextEditor.SearchBoxStyle"));
26 Записывает в SearchBox значение SNew(SSearchBox) .HintText(NSLOCTEXT("SearchBox", "HelpHint", "Search For Text")) .Style(&SearchBoxStyle) .OnTextChanged(InArgs._OnTextChanged) .OnTextCommitted(InArgs._OnTextCommitted) .SearchResultData(InArgs._SearchResultData) .SelectAllTextWhenFocused(true) .DelayChangeNotificationsWhileTyping(true) .MinDesiredWidth(200) .OnSearch(InArgs._OnResultNavigationButtonClicked)
38 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(6.f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SearchBox.ToSharedRef() ] ] ]
```

<a id="sym-60702"></a>

## SOptimusShaderTextSearchWidget::FocusSearchBox

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.cpp, строка 55 · function

```
void SOptimusShaderTextSearchWidget::FocusSearchBox() const
```

AST · строки 55–58

```
57 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox, EFocusCause::SetDirectly)
```

<a id="sym-60703"></a>

## SOptimusShaderTextSearchWidget::TriggerSearch

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.cpp, строка 60 · function

```
void SOptimusShaderTextSearchWidget::TriggerSearch(const FText & InNewSearchText) const
```

AST · строки 60–94

```
62 Вызывает FocusSearchBox()
65 Объявляет — FString SingleLineString = InNewSearchText.ToString();
67 Вызывает SingleLineString.GetCharArray().RemoveAll([&](const TCHAR InChar) -> bool { if (InChar != 0) { const bool bIsCharAllowed = !FChar::IsLinebreak(InChar); return !bIsCharAllowed; } return false; })
78 Объявляет — FText SingleLineSearchText = FText::FromString(SingleLineString);
82 Вызывает SearchBox->SetText(FText::GetEmpty())
84 Если (InNewSearchText.IsEmpty())
86   Вызывает SearchBox->SetText(LastSearchedText)
88 Иначе
90   Вызывает SearchBox->SetText(SingleLineSearchText)
93 Вызывает SearchBox->SelectAllText()
```

<a id="sym-60704"></a>

## SOptimusShaderTextSearchWidget::TriggerSearch::__anon47e8cfdc0102

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.cpp, строка 68 · function

```
bool SOptimusShaderTextSearchWidget::TriggerSearch::__anon47e8cfdc0102(const TCHAR InChar)
```

Лямбда AST · строки 68–75

```
67 Захват лямбды — [&]
69 Если (InChar != 0)
71   Объявляет — const bool bIsCharAllowed = !FChar::IsLinebreak(InChar);
72   Возвращает !bIsCharAllowed
74 Возвращает false
```

<a id="sym-60705"></a>

## SOptimusShaderTextSearchWidget::ClearSearchText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.cpp, строка 96 · function

```
void SOptimusShaderTextSearchWidget::ClearSearchText()
```

AST · строки 96–104

```
102 Записывает в LastSearchedText значение SearchBox->GetText()
103 Вызывает SearchBox->SetText(FText::GetEmpty())
```

<a id="sym-60706"></a>

## SOptimusShaderTextSearchWidget::SOptimusShaderTextSearchWidget

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.h, строка 16 · prototype

```
SOptimusShaderTextSearchWidget::SOptimusShaderTextSearchWidget()
```

[Разбор связанной реализации](symbols-0061.md#sym-60699)

<a id="sym-60707"></a>

## SOptimusShaderTextSearchWidget::SLATE_BEGIN_ARGS

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.h, строка 19 · function

```
SOptimusShaderTextSearchWidget::SLATE_BEGIN_ARGS(SOptimusShaderTextSearchWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-60708"></a>

## SOptimusShaderTextSearchWidget::SLATE_EVENT

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.h, строка 22 · prototype

```
SOptimusShaderTextSearchWidget::SLATE_EVENT(FOnTextChanged,OnTextChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked whenever the text changes
```

<a id="sym-60709"></a>

## SOptimusShaderTextSearchWidget::FocusSearchBox

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.h, строка 40 · prototype

```
void SOptimusShaderTextSearchWidget::FocusSearchBox() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60702)

<a id="sym-60710"></a>

## SOptimusShaderTextSearchWidget::TriggerSearch

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.h, строка 42 · prototype

```
void SOptimusShaderTextSearchWidget::TriggerSearch(const FText & InNewSearchText) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60703)

<a id="sym-60711"></a>

## SOptimusShaderTextSearchWidget::ClearSearchText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Private/Widgets/SOptimusShaderTextSearchWidget.h, строка 44 · prototype

```
void SOptimusShaderTextSearchWidget::ClearSearchText()
```

[Разбор связанной реализации](symbols-0061.md#sym-60705)

<a id="sym-60712"></a>

## FFindInDeformerResult::FFindInDeformerResult

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/FindInDeformer.h, строка 16 · prototype

```
FFindInDeformerResult::FFindInDeformerResult(const FFindInGraphResult::FCreateParams & InCreateParams)
```

[Разбор связанной реализации](symbols-0060.md#sym-59562)

<a id="sym-60713"></a>

## FFindInDeformerResult::JumpToNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/FindInDeformer.h, строка 19 · prototype

```
void FFindInDeformerResult::JumpToNode(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit,const UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0060.md#sym-59563)

Комментарий исходника

```
~ Begin FFindInGraphResult Interface
```

<a id="sym-60714"></a>

## SFindInDeformer::MakeSearchResult

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/FindInDeformer.h, строка 31 · prototype

```
TSharedPtr<FFindInGraphResult> SFindInDeformer::MakeSearchResult(const FFindInGraphResult::FCreateParams & InParams)
```

[Разбор связанной реализации](symbols-0060.md#sym-59564)

Комментарий исходника

```
~ Begin SFindInGraph Interface
```

<a id="sym-60715"></a>

## SFindInDeformer::GetGraph

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/FindInDeformer.h, строка 32 · prototype

```
const UEdGraph * SFindInDeformer::GetGraph()
```

[Разбор связанной реализации](symbols-0060.md#sym-59565)

<a id="sym-60716"></a>

## SFindInDeformer::MatchTokensInNode

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/FindInDeformer.h, строка 33 · prototype

```
bool SFindInDeformer::MatchTokensInNode(const UEdGraphNode * Node,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0060.md#sym-59566)

<a id="sym-60717"></a>

## IOptimusEditor::~IOptimusEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/IOptimusEditor.h, строка 15 · prototype

```
IOptimusEditor::~IOptimusEditor()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-60718"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/IOptimusEditorModule.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOptimusEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-60719"></a>

## IOptimusEditorModule::Get

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/IOptimusEditorModule.h, строка 24 · function

```
IOptimusEditorModule & IOptimusEditorModule::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IOptimusEditorModule >(TEXT("OptimusEditor"))
```

<a id="sym-60720"></a>

## IOptimusEditorModule::CreateEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/IOptimusEditorModule.h, строка 34 · prototype

```
TSharedRef<IOptimusEditor> IOptimusEditorModule::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UOptimusDeformer * DeformerObject)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-60721"></a>

## IOptimusEditorModule::GetClipboard

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/IOptimusEditorModule.h, строка 37 · prototype

```
FOptimusEditorClipboard & IOptimusEditorModule::GetClipboard() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-60722"></a>

## FOptimusEditorClipboard::SetClipboardFromNodes

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/OptimusEditorClipboard.h, строка 20 · prototype

```
UE_API void FOptimusEditorClipboard::SetClipboardFromNodes(const TArray<UOptimusNode * > & InNodes)
```

[Разбор связанной реализации](symbols-0060.md#sym-59970)

<a id="sym-60723"></a>

## FOptimusEditorClipboard::GetGraphFromClipboardContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/OptimusEditorClipboard.h, строка 23 · prototype

```
UE_API UOptimusNodeGraph * FOptimusEditorClipboard::GetGraphFromClipboardContent(UPackage * InTargetPackage)
```

[Разбор связанной реализации](symbols-0060.md#sym-59971)

Комментарий исходника

```
Creates a self-contained
```

<a id="sym-60724"></a>

## FOptimusEditorClipboard::HasValidClipboardContent

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/OptimusEditorClipboard.h, строка 27 · prototype

```
UE_API bool FOptimusEditorClipboard::HasValidClipboardContent()
```

[Разбор связанной реализации](symbols-0060.md#sym-59972)

<a id="sym-60725"></a>

## FOptimusEditorClipboard::CanCreateObjectsFromText

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/OptimusEditorClipboard.h, строка 30 · prototype

```
UE_API bool FOptimusEditorClipboard::CanCreateObjectsFromText(const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-0060.md#sym-59973)

<a id="sym-60726"></a>

## FOptimusEditorClipboard::ProcessObjectBuffer

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/OptimusEditorClipboard.h, строка 32 · prototype

```
UE_API bool FOptimusEditorClipboard::ProcessObjectBuffer(UPackage * InPackage,UObject * InRootOuter,const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-0060.md#sym-59974)

<a id="sym-60727"></a>

## FOptimusEditorClipboard::CanCreateClass

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/OptimusEditorClipboard.h, строка 33 · prototype

```
UE_API bool FOptimusEditorClipboard::CanCreateClass(const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0060.md#sym-59977)

<a id="sym-60728"></a>

## FOptimusEditorClipboard::ProcessPostCreateObject

Plugins/Animation/DeformerGraph/Source/OptimusEditor/Public/OptimusEditorClipboard.h, строка 34 · prototype

```
UE_API bool FOptimusEditorClipboard::ProcessPostCreateObject(UObject * InRootOuter,UObject * InNewObject)
```

[Разбор связанной реализации](symbols-0060.md#sym-59978)

<a id="sym-60729"></a>

## Optimus::IsSupported

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 23 · function

```
bool Optimus::IsSupported(EShaderPlatform Platform)
```

AST · строки 23–27

```
25 Объявляет — static FShaderPlatformCachedIniValue<int32> PerPlatformCVar(TEXT("r.DeformerGraph.Enable"));
26 Возвращает PerPlatformCVar.Get(Platform) != 0 && ComputeFramework::IsSupported(Platform)
```

<a id="sym-60730"></a>

## Optimus::IsEnabled

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 29 · function

```
bool Optimus::IsEnabled()
```

Возвращает результат ComputeFramework::IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает ComputeFramework::IsEnabled()
```

<a id="sym-60731"></a>

## Optimus::IsAssetValidationEnabled

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 41 · function

```
bool Optimus::IsAssetValidationEnabled()
```

AST · строки 41–44

```
43 Возвращает CVarDeformerGraphEnableAssetValidation.GetValueOnAnyThread() != 0
```

<a id="sym-60732"></a>

## Optimus::GetEnableAssetValidationCVarName

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 46 · function

```
FName Optimus::GetEnableAssetValidationCVarName()
```

AST · строки 46–49

```
48 Возвращает DeformerGraphEnableAssetValidationCVarName
```

<a id="sym-60733"></a>

## UOptimusSettings::UOptimusSettings

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 53 · function

```
UOptimusSettings::UOptimusSettings(const FObjectInitializer & ObjectInitlaizer)
```

AST · строки 53–56

```
54 Инициализирует — : UDeveloperSettings(ObjectInitlaizer)
55 Пустое тело функции.
```

<a id="sym-60734"></a>

## FOptimusSettingsModule::IsSupported

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 58 · function

```
bool FOptimusSettingsModule::IsSupported(EShaderPlatform Platform) const
```

Возвращает результат Optimus::IsSupported с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Optimus::IsSupported(Platform)
```

<a id="sym-60735"></a>

## UOptimusSettings::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 67 · function

```
void UOptimusSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 67–71

```
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
70 Вызывает OnSettingsChange.Broadcast(this)
```

<a id="sym-60736"></a>

## FOptimusSettingsModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 76 · function

```
void FOptimusSettingsModule::StartupModule()
```

AST · строки 76–85

```
78 Вызывает IModularFeatures::Get().RegisterModularFeature(IMeshDeformerProvider::ModularFeatureName, this)
80 Ветка препроцессора — #if WITH_EDITOR
81   Вызывает UOptimusSettings::OnSettingsChange.AddRaw(this, &FOptimusSettingsModule::CacheDefaultMeshDeformers)
84 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FOptimusSettingsModule::CacheDefaultMeshDeformers)
```

<a id="sym-60737"></a>

## FOptimusSettingsModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 87 · function

```
void FOptimusSettingsModule::ShutdownModule()
```

AST · строки 87–94

```
89 Ветка препроцессора — #if WITH_EDITOR
90   Вызывает UOptimusSettings::OnSettingsChange.RemoveAll(this)
93 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMeshDeformerProvider::ModularFeatureName, this)
```

<a id="sym-60738"></a>

## FOptimusSettingsModule::CacheDefaultMeshDeformers

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 96 · function

```
void FOptimusSettingsModule::CacheDefaultMeshDeformers()
```

AST · строки 96–99

```
98 Вызывает CacheDefaultMeshDeformers(GetDefault<UOptimusSettings>())
```

<a id="sym-60739"></a>

## FOptimusSettingsModule::CacheDefaultMeshDeformers

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 101 · function

```
void FOptimusSettingsModule::CacheDefaultMeshDeformers(UOptimusSettings const * InSettings)
```

AST · строки 101–106

```
103 Объявляет — const bool bLoadDeformers = InSettings != nullptr && InSettings->DefaultMode != EOptimusDefaultDeformerMode::Never;
104 Записывает в DefaultDeformer значение TStrongObjectPtr<UMeshDeformer>(bLoadDeformers && !InSettings->DefaultDeformer.IsNull() ? InSettings->DefaultDeformer.LoadSynchronous() : nullptr)
105 Записывает в DefaultRecomputeTangentDeformer значение TStrongObjectPtr<UMeshDeformer>(bLoadDeformers && !InSettings->DefaultRecomputeTangentDeformer.IsNull() ? InSettings->DefaultRecomputeTangentDeformer.LoadSynchronous() : nullptr)
```

<a id="sym-60740"></a>

## FOptimusSettingsModule::GetDefaultMeshDeformer

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.cpp, строка 108 · function

```
TObjectPtr<UMeshDeformer> FOptimusSettingsModule::GetDefaultMeshDeformer(FDefaultMeshDeformerSetup const & Setup)
```

AST · строки 108–125

```
110 Объявляет — const UOptimusSettings* Settings = GetDefault<UOptimusSettings>();
111 Если (Settings != nullptr && (Settings->DefaultMode == EOptimusDefaultDeformerMode::Always || (Settings->DefaultMode == EOptimusDefaultDeformerMode::OptIn && Setup.bIsRequestingDeformer)))
115   Если (Setup.bIsRequestingRecomputeTangent && DefaultRecomputeTangentDeformer)
117     Возвращает DefaultRecomputeTangentDeformer.Get()
119   Если (DefaultDeformer)
121     Возвращает DefaultDeformer.Get()
124 Возвращает nullptr
```

<a id="sym-60741"></a>

## FOptimusSettingsModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.h, строка 14 · prototype

```
void FOptimusSettingsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0061.md#sym-60736)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-60742"></a>

## FOptimusSettingsModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.h, строка 15 · prototype

```
void FOptimusSettingsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0061.md#sym-60737)

<a id="sym-60743"></a>

## FOptimusSettingsModule::IsSupported

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.h, строка 18 · prototype

```
bool FOptimusSettingsModule::IsSupported(EShaderPlatform Platform) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60734)

Комментарий исходника

```
IMeshDeformerProvider implementation
```

<a id="sym-60744"></a>

## FOptimusSettingsModule::GetDefaultMeshDeformer

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.h, строка 19 · prototype

```
TObjectPtr<UMeshDeformer> FOptimusSettingsModule::GetDefaultMeshDeformer(FDefaultMeshDeformerSetup const & InSetup)
```

[Разбор связанной реализации](symbols-0061.md#sym-60740)

<a id="sym-60745"></a>

## FOptimusSettingsModule::CacheDefaultMeshDeformers

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.h, строка 22 · prototype

```
void FOptimusSettingsModule::CacheDefaultMeshDeformers()
```

[Разбор связанной реализации](symbols-0061.md#sym-60738)

<a id="sym-60746"></a>

## FOptimusSettingsModule::CacheDefaultMeshDeformers

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Private/OptimusSettingsModule.h, строка 23 · prototype

```
void FOptimusSettingsModule::CacheDefaultMeshDeformers(UOptimusSettings const * InSettings)
```

[Разбор связанной реализации](symbols-0061.md#sym-60739)

<a id="sym-60747"></a>

## UOptimusSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Public/OptimusSettings.h, строка 43 · prototype

```
UOptimusSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdateSettings,UOptimusSettings const *)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettings,UOptimusSettings const *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-60748"></a>

## UOptimusSettings::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Public/OptimusSettings.h, строка 46 · prototype

```
UE_API void UOptimusSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0061.md#sym-60735)

<a id="sym-60749"></a>

## Optimus::IsSupported

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Public/OptimusSettings.h, строка 53 · prototype

```
bool Optimus::IsSupported(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-0061.md#sym-60729)

Комментарий исходника

```
Returns true if DeformerGraph is supported on a platform.
```

<a id="sym-60750"></a>

## Optimus::IsEnabled

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Public/OptimusSettings.h, строка 56 · prototype

```
bool Optimus::IsEnabled()
```

[Разбор связанной реализации](symbols-0061.md#sym-60730)

Комментарий исходника

```
Returns true if DeformerGraph is currently enabled.
```

<a id="sym-60751"></a>

## Optimus::IsAssetValidationEnabled

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Public/OptimusSettings.h, строка 59 · prototype

```
bool Optimus::IsAssetValidationEnabled()
```

[Разбор связанной реализации](symbols-0061.md#sym-60731)

Комментарий исходника

```
Returns true if DeformerGraph should enable asset validation.
```

<a id="sym-60752"></a>

## Optimus::GetEnableAssetValidationCVarName

Plugins/Animation/DeformerGraph/Source/OptimusSettings/Public/OptimusSettings.h, строка 62 · prototype

```
FName Optimus::GetEnableAssetValidationCVarName()
```

[Разбор связанной реализации](symbols-0061.md#sym-60732)

Комментарий исходника

```
Returns the name of the CVar that toggles asset validation, used by warning messages.
```

<a id="sym-60753"></a>

## UAssetDefinition_EaseCurveLibrary::GetAssetDisplayName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/AssetDefinition/AssetDefinition_EaseCurveLibrary.h, строка 14 · function

```
FText UAssetDefinition_EaseCurveLibrary::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_EaseCurveLibrary", "Ease Curve Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_EaseCurveLibrary", "Ease Curve Library")
```

<a id="sym-60754"></a>

## UAssetDefinition_EaseCurveLibrary::GetAssetColor

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/AssetDefinition/AssetDefinition_EaseCurveLibrary.h, строка 15 · function

```
FLinearColor UAssetDefinition_EaseCurveLibrary::GetAssetColor() const
```

AST · строки 15–15

```
15 Возвращает FLinearColor(FColor(201, 29, 85))
```

<a id="sym-60755"></a>

## UAssetDefinition_EaseCurveLibrary::GetAssetClass

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/AssetDefinition/AssetDefinition_EaseCurveLibrary.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_EaseCurveLibrary::GetAssetClass() const
```

Возвращает результат UEaseCurveLibrary::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UEaseCurveLibrary::StaticClass()
```

<a id="sym-60756"></a>

## UAssetDefinition_EaseCurveLibrary::GetAssetCategories

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/AssetDefinition/AssetDefinition_EaseCurveLibrary.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EaseCurveLibrary::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "AssetDefinition_EaseCurveLibrarySubMenu", "Curve"), ECategoryMenuType::Section) };
20 Возвращает Categories
```

<a id="sym-60757"></a>

## UEaseCurve::UEaseCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 5 · function

```
UEaseCurve::UEaseCurve()
```

AST · строки 5–9

```
7 Записывает в StartKeyHandle значение FloatCurve.AddKey(0, 0)
8 Записывает в EndKeyHandle значение FloatCurve.AddKey(1, 1)
```

<a id="sym-60758"></a>

## UEaseCurve::OnCurveChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 11 · function

```
void UEaseCurve::OnCurveChanged(const TArray<FRichCurveEditInfo> & InRichCurveEditInfos)
```

Передаёт управление UCurveFloat::OnCurveChanged с аргументами InRichCurveEditInfos. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает UCurveFloat::OnCurveChanged(InRichCurveEditInfos)
```

<a id="sym-60759"></a>

## UEaseCurve::GetStartKeyHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 16 · function

```
FKeyHandle UEaseCurve::GetStartKeyHandle() const
```

AST · строки 16–19

```
18 Возвращает StartKeyHandle
```

<a id="sym-60760"></a>

## UEaseCurve::GetEndKeyHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 21 · function

```
FKeyHandle UEaseCurve::GetEndKeyHandle() const
```

AST · строки 21–24

```
23 Возвращает EndKeyHandle
```

<a id="sym-60761"></a>

## UEaseCurve::GetStartKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 26 · function

```
FRichCurveKey & UEaseCurve::GetStartKey()
```

Возвращает результат FloatCurve.GetKey с аргументами StartKeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–29

```
28 Возвращает FloatCurve.GetKey(StartKeyHandle)
```

<a id="sym-60762"></a>

## UEaseCurve::GetEndKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 31 · function

```
FRichCurveKey & UEaseCurve::GetEndKey()
```

Возвращает результат FloatCurve.GetKey с аргументами EndKeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает FloatCurve.GetKey(EndKeyHandle)
```

<a id="sym-60763"></a>

## UEaseCurve::GetStartKeyTime

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 36 · function

```
float UEaseCurve::GetStartKeyTime() const
```

AST · строки 36–39

```
38 Возвращает FloatCurve.GetKey(StartKeyHandle).Time
```

<a id="sym-60764"></a>

## UEaseCurve::GetStartKeyValue

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 41 · function

```
float UEaseCurve::GetStartKeyValue() const
```

AST · строки 41–44

```
43 Возвращает FloatCurve.GetKey(StartKeyHandle).Value
```

<a id="sym-60765"></a>

## UEaseCurve::GetEndKeyTime

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 46 · function

```
float UEaseCurve::GetEndKeyTime() const
```

AST · строки 46–49

```
48 Возвращает FloatCurve.GetKey(EndKeyHandle).Time
```

<a id="sym-60766"></a>

## UEaseCurve::GetEndKeyValue

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 51 · function

```
float UEaseCurve::GetEndKeyValue() const
```

AST · строки 51–54

```
53 Возвращает FloatCurve.GetKey(EndKeyHandle).Value
```

<a id="sym-60767"></a>

## UEaseCurve::GetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 56 · function

```
FEaseCurveTangents UEaseCurve::GetTangents() const
```

AST · строки 56–59

```
58 Возвращает FEaseCurveTangents(FloatCurve.GetKey(StartKeyHandle), FloatCurve.GetKey(EndKeyHandle))
```

<a id="sym-60768"></a>

## UEaseCurve::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 61 · function

```
void UEaseCurve::SetTangents(const FEaseCurveTangents & InTangents)
```

AST · строки 61–65

```
63 Вызывает SetStartTangent(InTangents.Start, InTangents.StartWeight)
64 Вызывает SetEndTangent(InTangents.End, InTangents.EndWeight)
```

<a id="sym-60769"></a>

## UEaseCurve::SetStartTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 67 · function

```
void UEaseCurve::SetStartTangent(const float InTangent,const float InTangentWeight)
```

AST · строки 67–80

```
69 Вызывает FloatCurve.SetKeyTime(StartKeyHandle, 0)
70 Вызывает FloatCurve.SetKeyValue(StartKeyHandle, 0)
71 Вызывает FloatCurve.SetKeyInterpMode(StartKeyHandle, ERichCurveInterpMode::RCIM_Cubic)
72 Вызывает FloatCurve.SetKeyTangentWeightMode(StartKeyHandle, ERichCurveTangentWeightMode::RCTWM_WeightedBoth, false)
73 Вызывает FloatCurve.SetKeyTangentMode(StartKeyHandle, ERichCurveTangentMode::RCTM_Break, false)
75 Объявляет — FRichCurveKey& StartKey = GetStartKey();
76 Записывает в StartKey.ArriveTangent значение 0
77 Записывает в StartKey.ArriveTangentWeight значение 0
78 Записывает в StartKey.LeaveTangent значение InTangent
79 Записывает в StartKey.LeaveTangentWeight значение InTangentWeight
```

<a id="sym-60770"></a>

## UEaseCurve::SetEndTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 82 · function

```
void UEaseCurve::SetEndTangent(const float InTangent,const float InTangentWeight)
```

AST · строки 82–95

```
84 Вызывает FloatCurve.SetKeyTime(EndKeyHandle, 1)
85 Вызывает FloatCurve.SetKeyValue(EndKeyHandle, 1)
86 Вызывает FloatCurve.SetKeyInterpMode(EndKeyHandle, ERichCurveInterpMode::RCIM_Cubic)
87 Вызывает FloatCurve.SetKeyTangentWeightMode(EndKeyHandle, ERichCurveTangentWeightMode::RCTWM_WeightedBoth, false)
88 Вызывает FloatCurve.SetKeyTangentMode(EndKeyHandle, ERichCurveTangentMode::RCTM_Break, false)
90 Объявляет — FRichCurveKey& EndKey = GetEndKey();
91 Записывает в EndKey.LeaveTangent значение 0
92 Записывает в EndKey.LeaveTangentWeight значение 0
93 Записывает в EndKey.ArriveTangent значение InTangent
94 Записывает в EndKey.ArriveTangentWeight значение InTangentWeight
```

<a id="sym-60771"></a>

## UEaseCurve::FlattenOrStraightenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 97 · function

```
void UEaseCurve::FlattenOrStraightenTangents(const FKeyHandle InKeyHandle,const bool bInFlattenTangents)
```

AST · строки 97–121

```
99 Объявляет — FRichCurveKey& Key = FloatCurve.GetKey(InKeyHandle);
101 Объявляет — float LeaveTangent = Key.LeaveTangent;
102 Объявляет — float ArriveTangent = Key.ArriveTangent;
104 Если (bInFlattenTangents)
106   Записывает в LeaveTangent значение 0.f
107   Записывает в ArriveTangent значение 0.f
109 Иначе
111   Записывает в LeaveTangent значение (LeaveTangent + ArriveTangent) * 0.5f
112   Записывает в ArriveTangent значение LeaveTangent
115 Записывает в Key.LeaveTangent значение LeaveTangent
116 Записывает в Key.ArriveTangent значение ArriveTangent
117 Если (Key.InterpMode == RCIM_Cubic && Key.TangentMode == RCTM_Auto)
119   Записывает в Key.TangentMode значение RCTM_User
```

<a id="sym-60772"></a>

## UEaseCurve::SetInterpMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 123 · function

```
void UEaseCurve::SetInterpMode(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode)
```

AST · строки 123–133

```
125 Если (InInterpMode != RCIM_Cubic)
127   Вызывает FloatCurve.SetKeyInterpMode(StartKeyHandle, InInterpMode)
128   Вызывает FloatCurve.SetKeyTangentMode(StartKeyHandle, InTangentMode)
130   Вызывает FloatCurve.SetKeyInterpMode(EndKeyHandle, InInterpMode)
131   Вызывает FloatCurve.SetKeyTangentMode(EndKeyHandle, InTangentMode)
```

<a id="sym-60773"></a>

## UEaseCurve::BroadcastUpdate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.cpp, строка 135 · function

```
void UEaseCurve::BroadcastUpdate()
```

AST · строки 135–140

```
137 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
138 Вызывает ChangedCurveEditInfos.Add(FRichCurveEditInfo(&FloatCurve))
139 Вызывает OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-60774"></a>

## UEaseCurve::UEaseCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 15 · prototype

```
UEaseCurve::UEaseCurve()
```

[Разбор связанной реализации](symbols-0061.md#sym-60757)

<a id="sym-60775"></a>

## UEaseCurve::GetStartKeyHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 17 · prototype

```
FKeyHandle UEaseCurve::GetStartKeyHandle() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60759)

<a id="sym-60776"></a>

## UEaseCurve::GetEndKeyHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 18 · prototype

```
FKeyHandle UEaseCurve::GetEndKeyHandle() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60760)

<a id="sym-60777"></a>

## UEaseCurve::GetStartKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 20 · prototype

```
FRichCurveKey & UEaseCurve::GetStartKey()
```

[Разбор связанной реализации](symbols-0061.md#sym-60761)

<a id="sym-60778"></a>

## UEaseCurve::GetEndKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 21 · prototype

```
FRichCurveKey & UEaseCurve::GetEndKey()
```

[Разбор связанной реализации](symbols-0061.md#sym-60762)

<a id="sym-60779"></a>

## UEaseCurve::GetStartKeyTime

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 23 · prototype

```
float UEaseCurve::GetStartKeyTime() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60763)

<a id="sym-60780"></a>

## UEaseCurve::GetStartKeyValue

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 24 · prototype

```
float UEaseCurve::GetStartKeyValue() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60764)

<a id="sym-60781"></a>

## UEaseCurve::GetEndKeyTime

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 25 · prototype

```
float UEaseCurve::GetEndKeyTime() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60765)

<a id="sym-60782"></a>

## UEaseCurve::GetEndKeyValue

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 26 · prototype

```
float UEaseCurve::GetEndKeyValue() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60766)

<a id="sym-60783"></a>

## UEaseCurve::GetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 28 · prototype

```
FEaseCurveTangents UEaseCurve::GetTangents() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60767)

<a id="sym-60784"></a>

## UEaseCurve::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 29 · prototype

```
void UEaseCurve::SetTangents(const FEaseCurveTangents & InTangents)
```

[Разбор связанной реализации](symbols-0061.md#sym-60768)

<a id="sym-60785"></a>

## UEaseCurve::SetStartTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 30 · prototype

```
void UEaseCurve::SetStartTangent(const float InTangent,const float InTangentWeight)
```

[Разбор связанной реализации](symbols-0061.md#sym-60769)

<a id="sym-60786"></a>

## UEaseCurve::SetEndTangent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 31 · prototype

```
void UEaseCurve::SetEndTangent(const float InTangent,const float InTangentWeight)
```

[Разбор связанной реализации](symbols-0061.md#sym-60770)

<a id="sym-60787"></a>

## UEaseCurve::FlattenOrStraightenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 33 · prototype

```
void UEaseCurve::FlattenOrStraightenTangents(const FKeyHandle InKeyHandle,const bool bInFlattenTangents)
```

[Разбор связанной реализации](symbols-0061.md#sym-60771)

<a id="sym-60788"></a>

## UEaseCurve::SetInterpMode

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 35 · prototype

```
void UEaseCurve::SetInterpMode(const ERichCurveInterpMode InInterpMode,const ERichCurveTangentMode InTangentMode)
```

[Разбор связанной реализации](symbols-0061.md#sym-60772)

<a id="sym-60789"></a>

## UEaseCurve::BroadcastUpdate

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 37 · prototype

```
void UEaseCurve::BroadcastUpdate()
```

[Разбор связанной реализации](symbols-0061.md#sym-60773)

<a id="sym-60790"></a>

## UEaseCurve::OnCurveChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurve.h, строка 40 · prototype

```
void UEaseCurve::OnCurveChanged(const TArray<FRichCurveEditInfo> & InRichCurveEditInfos)
```

[Разбор связанной реализации](symbols-0061.md#sym-60758)

Комментарий исходника

```
~ Begin UCurveFloat
```

<a id="sym-60791"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::FEaseCurveEditorExtension

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 21 · function

```
UE::EaseCurveTool::FEaseCurveEditorExtension::FEaseCurveEditorExtension(const TWeakPtr<FCurveEditor> & InWeakCurveEditor)
```

AST · строки 21–24

```
22 Инициализирует — : WeakCurveEditor(InWeakCurveEditor)
23 Пустое тело функции.
```

<a id="sym-60792"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::BindCommands

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 26 · function

```
void UE::EaseCurveTool::FEaseCurveEditorExtension::BindCommands(TSharedRef<FUICommandList> InCommandList)
```

AST · строки 26–29

```
27 Пустое тело функции.
```

<a id="sym-60793"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::MakeToolbarExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 31 · function

```
TSharedPtr<FExtender> UE::EaseCurveTool::FEaseCurveEditorExtension::MakeToolbarExtender(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 31–41

```
33 Объявляет — const TSharedRef<FExtender> Extender = MakeShared<FExtender>();
35 Вызывает Extender->AddToolBarExtension(TEXT("Tangents"), EExtensionHook::After, InCommandList, FToolBarExtensionDelegate::CreateRaw(this, &FEaseCurveEditorExtension::ExtendCurveEditorToolbar))
40 Возвращает Extender
```

<a id="sym-60794"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::ExtendCurveEditorToolbar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 43 · function

```
void UE::EaseCurveTool::FEaseCurveEditorExtension::ExtendCurveEditorToolbar(FToolBarBuilder & ToolBarBuilder)
```

AST · строки 43–71

```
45 Вызывает ToolBarBuilder.BeginSection(TEXT("EaseCurveTool"))
47 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
49 Объявляет — const FSlateIcon Icon = FSlateIcon(FEaseCurveStyle::Get().GetStyleSetName(), TEXT("Icon.ToolBar"));
51 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction( FExecuteAction::CreateRaw(this, &FEaseCurveEditorExtension::PopupToolbarMenu), FCanExecuteAction::CreateRaw(this, &FEaseCurveEditorExtension::IsButtonEnabled)) , NAME_None , LOCTEXT("EaseCurvePresetsLabel", "Ease Curve Presets") , TAttribute<FText>::CreateRaw(this, &FEaseCurveEditorExtension::GetEaseCurveTooltipText) , Icon)
59 Вызывает ToolBarBuilder.AddComboButton(FUIAction( FExecuteAction(), FCanExecuteAction::CreateRaw(this, &FEaseCurveEditorExtension::IsButtonEnabled)) , FOnGetContent::CreateRaw(this, &FEaseCurveEditorExtension::GetToolbarButtonMenuContent) , LOCTEXT("QuickEaseCurveLabel", "Quick Ease Curve") , TAttribute<FText>::CreateRaw(this, &FEaseCurveEditorExtension::GetEaseCurveTooltipText) , Icon , true , NAME_None , TAttribute<EVisibility>::CreateRaw(this, &FEaseCurveEditorExtension::GetToolbarButtonVisibility))
70 Вызывает ToolBarBuilder.EndSection()
```

<a id="sym-60795"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::PopupToolbarMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 73 · function

```
void UE::EaseCurveTool::FEaseCurveEditorExtension::PopupToolbarMenu()
```

AST · строки 73–104

```
75 Объявляет — const TSharedPtr<FEaseCurveTool> ToolInstance = GetToolInstance();
76 Если (!ToolInstance.IsValid())
78   Завершает вызов без значения
81 Объявляет — const Slate::FDeprecateVector2DResult CursorPosition = FSlateApplication::Get().GetCursorPos();
82 Объявляет — const FWidgetPath WidgetPath = FSlateApplication::Get().LocateWindowUnderMouse(CursorPosition , FSlateApplication::Get().GetInteractiveTopLevelWindows());
84 Если (!WidgetPath.IsValid())
86   Завершает вызов без значения
89 Объявляет — const TSharedPtr<SButton> ButtonWidget = StaticCastSharedRef<SButton>(WidgetPath.GetLastWidget());
90 Если (!ButtonWidget.IsValid())
92   Завершает вызов без значения
95 Объявляет — const FVector2D SummonLocation = FSlateApplication::Get().GetCursorPos();
97 Записывает в ButtonMenu значение MakeShared<FCurveEditorToolBarMenu>(GetToolInstance())
99 Вызывает FSlateApplication::Get().PushMenu(FSlateApplication::Get().GetActiveTopLevelWindow().ToSharedRef() , WidgetPath//FWidgetPath() , ButtonMenu->GenerateWidget() , SummonLocation , FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-60796"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonMenuContent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 106 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonMenuContent()
```

AST · строки 106–121

```
108 Объявляет — const TSharedPtr<FEaseCurveTool> ToolInstance = GetToolInstance();
109 Если (!ToolInstance.IsValid())
111   Возвращает SNullWidget::NullWidget
114 Объявляет — FMenuBuilder MenuBuilder(true, ToolInstance->GetCommandList());
116 Объявляет — const FName ToolId = FEaseCurveToolExtender::GetToolInstanceId(*ToolInstance);
117 Объявляет — const TSharedRef<SWidget> QuickPresetMenuWidget = FEaseCurveToolExtender::MakeQuickPresetMenu(ToolId);
118 Вызывает MenuBuilder.AddWidget(QuickPresetMenuWidget, FText::GetEmpty())
120 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-60797"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 123 · function

```
EVisibility UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonVisibility() const
```

AST · строки 123–130

```
125 Если (const UEaseCurveToolSettings* const ToolSettings = GetDefault<UEaseCurveToolSettings>())
127   Возвращает ToolSettings->ShouldShowCurveEditorToolbar() ? EVisibility::Visible : EVisibility::Collapsed
129 Возвращает EVisibility::Collapsed
```

<a id="sym-60798"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolInstance

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 132 · function

```
TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolInstance() const
```

AST · строки 132–139

```
134 Если (const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin())
136   Возвращает FEaseCurveToolExtender::Get().FindToolInstanceByCurveEditor(CurveEditor.ToSharedRef())
138 Возвращает nullptr
```

<a id="sym-60799"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::IsButtonEnabled

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 141 · function

```
bool UE::EaseCurveTool::FEaseCurveEditorExtension::IsButtonEnabled() const
```

AST · строки 141–151

```
143 Если (const TSharedPtr<FEaseCurveTool> ToolInstance = GetToolInstance())
147   Возвращает ToolInstance->IsCurveEditorSelection() && ToolInstance->HasCachedKeysToEase()
150 Возвращает false
```

<a id="sym-60800"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetEaseCurveTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.cpp, строка 153 · function

```
FText UE::EaseCurveTool::FEaseCurveEditorExtension::GetEaseCurveTooltipText() const
```

AST · строки 153–178

```
155 Объявляет — static const FText DefaultTooltipText = LOCTEXT("EaseCurveTooltip", "Apply an ease curve between the selected key tangents");
157 Объявляет — const TSharedPtr<FEaseCurveTool> ToolInstance = GetToolInstance();
158 Если (!ToolInstance.IsValid())
160   Возвращает FText::Format(LOCTEXT("NoToolInstanceTooltip", "{0}\n\nError: No tool instance!") , DefaultTooltipText)
164 Если (!ToolInstance->IsCurveEditorSelection() || !ToolInstance->HasCachedKeysToEase())
167   Возвращает FText::Format(LOCTEXT("NoSelectionTooltip", "{0}\n\nError: No selection!") , DefaultTooltipText)
171 Если (ToolInstance->GetSelectionError() != EEaseCurveToolError::None)
173   Возвращает FText::Format(LOCTEXT("NoEaseableKeysTooltip", "{0}\n\nError: {1}") , DefaultTooltipText, ToolInstance->GetSelectionErrorText())
177 Возвращает DefaultTooltipText
```

<a id="sym-60801"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::FEaseCurveEditorExtension

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 25 · prototype

```
UE::EaseCurveTool::FEaseCurveEditorExtension::FEaseCurveEditorExtension(const TWeakPtr<FCurveEditor> & InWeakCurveEditor)
```

[Разбор связанной реализации](symbols-0061.md#sym-60791)

<a id="sym-60802"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::BindCommands

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 28 · prototype

```
void UE::EaseCurveTool::FEaseCurveEditorExtension::BindCommands(TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0061.md#sym-60792)

Комментарий исходника

```
~ Begin ICurveEditorExtension
```

<a id="sym-60803"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::MakeToolbarExtender

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 29 · prototype

```
TSharedPtr<FExtender> UE::EaseCurveTool::FEaseCurveEditorExtension::MakeToolbarExtender(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0061.md#sym-60793)

<a id="sym-60804"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::ExtendCurveEditorToolbar

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 33 · prototype

```
void UE::EaseCurveTool::FEaseCurveEditorExtension::ExtendCurveEditorToolbar(FToolBarBuilder & ToolBarBuilder)
```

[Разбор связанной реализации](symbols-0061.md#sym-60794)

<a id="sym-60805"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::PopupToolbarMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 35 · prototype

```
void UE::EaseCurveTool::FEaseCurveEditorExtension::PopupToolbarMenu()
```

[Разбор связанной реализации](symbols-0061.md#sym-60795)

<a id="sym-60806"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonMenuContent

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonMenuContent()
```

[Разбор связанной реализации](symbols-0061.md#sym-60796)

<a id="sym-60807"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonVisibility

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 39 · prototype

```
EVisibility UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolbarButtonVisibility() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60797)

<a id="sym-60808"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolInstance

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 41 · prototype

```
TSharedPtr<FEaseCurveTool> UE::EaseCurveTool::FEaseCurveEditorExtension::GetToolInstance() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60798)

<a id="sym-60809"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::IsButtonEnabled

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 43 · prototype

```
bool UE::EaseCurveTool::FEaseCurveEditorExtension::IsButtonEnabled() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60799)

<a id="sym-60810"></a>

## UE::EaseCurveTool::FEaseCurveEditorExtension::GetEaseCurveTooltipText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveEditorExtension.h, строка 45 · prototype

```
FText UE::EaseCurveTool::FEaseCurveEditorExtension::GetEaseCurveTooltipText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60800)

<a id="sym-60811"></a>

## UE::EaseCurveTool::NormalizeChannelValues

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 27 · function

```
void UE::EaseCurveTool::NormalizeChannelValues(const FKeyHandle & InKeyHandle,const FKeyHandle & InNextKeyHandle,const FMovieSceneChannelHandle & InChannelHandle,const bool bInAutoFlipTangents,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,TArray<FEaseCurveTangents> & OutKeySetTangents,TArray<FEaseCurveTangents> & OutChangingTangents)
```

AST · строки 27–66

```
34 Объявляет — TMovieSceneChannelHandle<InChannelType> Channel = InChannelHandle.Cast<InChannelType>();
35 Объявляет — TMovieSceneChannelData<InChannelValue> ChannelData = Channel.Get()->GetData();
37 Объявляет — const TArrayView<InChannelValue> ChannelValues = ChannelData.GetValues();
38 Объявляет — const TArrayView<FFrameNumber> ChannelTimes = ChannelData.GetTimes();
40 Объявляет — const int32 KeyIndex = ChannelData.GetIndex(InKeyHandle);
41 Объявляет — const int32 NextKeyIndex = ChannelData.GetIndex(InNextKeyHandle);
45 Объявляет — const bool bIncreasingValue = ChannelValues[NextKeyIndex].Value >= ChannelValues[KeyIndex].Value;
47 Объявляет — FEaseCurveTangents Tangents = FEaseCurveTangents(ChannelValues[KeyIndex], ChannelValues[NextKeyIndex]);
49 Если (bInAutoFlipTangents && !bIncreasingValue)
51   Обновляет Tangents.Start операцией *= с -1.f
52   Обновляет Tangents.End операцией *= с -1.f
56 Объявляет — FEaseCurveTangents ScaledTangents = Tangents;
57 Вызывает ScaledTangents.Normalize(ChannelTimes[KeyIndex], ChannelValues[KeyIndex].Value , ChannelTimes[NextKeyIndex], ChannelValues[NextKeyIndex].Value , InDisplayRate, InTickResolution)
61 Вызывает OutKeySetTangents.Add(ScaledTangents)
62 Если (ChannelValues[KeyIndex].Value != ChannelValues[NextKeyIndex].Value)
64   Вызывает OutChangingTangents.Add(ScaledTangents)
```

<a id="sym-60812"></a>

## UE::EaseCurveTool::SetChannelValues

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 69 · function

```
void UE::EaseCurveTool::SetChannelValues(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation,const FKeyHandle & InKeyHandle,const FKeyHandle & InNextKeyHandle,const FMovieSceneChannelHandle & InChannelHandle,const bool bInAutoFlipTangents,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,const TObjectPtr<UMovieSceneSection> & InSection)
```

AST · строки 69–131

```
77 Объявляет — TMovieSceneChannelHandle<InChannelType> Channel = /*InChannelData.ChannelHandle*/InChannelHandle.Cast<InChannelType>();
78 Объявляет — TMovieSceneChannelData<InValueType> ChannelData = Channel.Get()->GetData();
79 Объявляет — TMovieSceneChannelHandle<FMovieSceneDoubleChannel> DoubleChannel;
80 Объявляет — TArrayView<InValueType> ChannelValues = ChannelData.GetValues();
81 Объявляет — const TArrayView<FFrameNumber> ChannelTimes = ChannelData.GetTimes();
83 Объявляет — const int32 KeyIndex = ChannelData.GetIndex(InKeyHandle);
84 Объявляет — const int32 NextKeyIndex = ChannelData.GetIndex(InNextKeyHandle);
86 Объявляет — FEaseCurveTangents ScaledTangents = InTangents;
90 Объявляет — const bool bIncreasingValue = ChannelValues[NextKeyIndex].Value >= ChannelValues[KeyIndex].Value;
92 Если (bInAutoFlipTangents && !bIncreasingValue)
94   Обновляет ScaledTangents.Start операцией *= с -1.f
95   Обновляет ScaledTangents.End операцией *= с -1.f
99 Вызывает ScaledTangents.ScaleUp(ChannelTimes[KeyIndex], ChannelValues[KeyIndex].Value , ChannelTimes[NextKeyIndex], ChannelValues[NextKeyIndex].Value , InDisplayRate, InTickResolution)
103 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("EaseCurveTool", "SetSequencerCurveTangents", "Set Sequencer Curve Tangents"));
106 Если (InSection)
108   Вызывает InSection->Modify()
109   Вызывает InSection->MarkAsChanged()
113 Если (InOperation == EEaseCurveToolOperation::Out || InOperation == EEaseCurveToolOperation::InOut)
115   Записывает в ChannelValues[KeyIndex].InterpMode значение ERichCurveInterpMode::RCIM_Cubic
116   Записывает в ChannelValues[KeyIndex].Tangent.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedBoth
117   Записывает в ChannelValues[KeyIndex].TangentMode значение ERichCurveTangentMode::RCTM_Break
118   Записывает в ChannelValues[KeyIndex].Tangent.LeaveTangent значение ScaledTangents.Start
119   Записывает в ChannelValues[KeyIndex].Tangent.LeaveTangentWeight значение ScaledTangents.StartWeight
123 Если (NextKeyIndex != INDEX_NONE && (InOperation == EEaseCurveToolOperation::In || InOperation == EEaseCurveToolOperation::InOut))
125   Записывает в ChannelValues[NextKeyIndex].InterpMode значение ERichCurveInterpMode::RCIM_Cubic
126   Записывает в ChannelValues[NextKeyIndex].Tangent.TangentWeightMode значение ERichCurveTangentWeightMode::RCTWM_WeightedBoth
127   Записывает в ChannelValues[NextKeyIndex].TangentMode значение ERichCurveTangentMode::RCTM_Break
128   Записывает в ChannelValues[NextKeyIndex].Tangent.ArriveTangent значение ScaledTangents.End
129   Записывает в ChannelValues[NextKeyIndex].Tangent.ArriveTangentWeight значение ScaledTangents.EndWeight
```

<a id="sym-60813"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::FEaseCurveKeySelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 133 · function

```
UE::EaseCurveTool::FEaseCurveKeySelection::FEaseCurveKeySelection(const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 133–206

```
135 Если (!InSequencer.IsValid())
137   Завершает вызов без значения
140 Если (const TSharedPtr<FCurveEditor> CurveEditor = FEaseCurveToolUtils::GetCurveEditorFromSequencer(InSequencer.ToSharedRef()))
142   Объявляет — const FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
143   Объявляет — const TMap<FCurveModelID, FKeyHandleSet> SelectedKeys = CurveEditorSelection.GetAll();
144   Если (!SelectedKeys.IsEmpty())
146     Объявляет — const TMap<FCurveModelID, TUniquePtr<FCurveModel>>& Curves = CurveEditor->GetCurves();
148     Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& SelectedKeyPair : SelectedKeys)
150       Объявляет — const TUniquePtr<FCurveModel>* CurveModelUniquePtr = Curves.Find(SelectedKeyPair.Key);
151       Если (!CurveModelUniquePtr)
153         Переходит к следующей итерации — continue;
156       Объявляет — FCurveModel& CurveModel = *CurveModelUniquePtr->Get();
158       Объявляет — bool bContinueProcessing = true;
160       Объявляет — FMovieSceneChannelHandle ChannelHandle;
161       Если (FEaseCurveToolUtils::FindChannelHandleFromCurveModel(CurveModel, ChannelHandle))
163         Перебор — for (const FKeyHandle& SelectedKey : SelectedKeyPair.Value.AsArray())
165           Если (!ProcessCurveEditorKeySelection(CurveModel, ChannelHandle, SelectedKey))
167             Записывает в bContinueProcessing значение false
168             Выходит из ближайшего цикла или switch — break;
173       Если (!bContinueProcessing)
175         Выходит из ближайшего цикла или switch — break;
182 Если (SelectionError == EEaseCurveToolError::None && CurveEditorKeyData.IsEmpty())
184   Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = InSequencer->GetViewModel();
185   Если (!SequencerViewModel.IsValid())
187     Завершает вызов без значения
190   Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = SequencerViewModel->GetSelection();
191   Если (!SequencerSelection.IsValid())
193     Завершает вызов без значения
196   Перебор — for (const FKeyHandle& Key : SequencerSelection->KeySelection)
198     Если (!ProcessSequencerKeySelection(SequencerSelection, Key))
200       Выходит из ближайшего цикла или switch — break;
205 Вызывает SetSelectionError()
```

<a id="sym-60814"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::SetSelectionError

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 208 · function

```
void UE::EaseCurveTool::FEaseCurveKeySelection::SetSelectionError()
```

AST · строки 208–279

```
210 Объявляет — bool bAllLast = true;
211 Объявляет — bool bAllWeightedBroken = true;
212 Объявляет — bool bAllSameValue = true;
213 Объявляет — bool bAnySameValue = false;
215 Объявляет — auto LoopKeyHandles = [&bAllLast, &bAllWeightedBroken, &bAllSameValue, &bAnySameValue](const TMap<FKeyHandle, EEaseCurveToolError>& InKeyErrors) { for (const TPair<FKeyHandle, EEaseCurveToolError>& KeyHandlePair : InKeyErrors) { if (EnumHasAnyFlags(KeyHandlePair.Value, EEaseCurveToolError::SameValues)) { bAnySameValue = true; } else { bAllSameValue = false; } if (!EnumHasAnyFlags(KeyHandlePair.Value, EEaseCurveToolError::LastKey)) { bAllLast = false; } if (EnumHasAnyFlags(KeyHandlePair.Value, EEaseCurveToolError::NoWeightedBrokenCubicTangents)) { bAllWeightedBroken = false; } } };
238 Если (CurveEditorKeyData.Num() > 0)
240   Перебор — for (const TPair<FCurveModelID, FEaseCurveChannelKeyCache>& KeyDataPair : CurveEditorKeyData)
242     Вызывает LoopKeyHandles(KeyDataPair.Value.KeyHandles)
245 Иначе
247   Перебор — for (const auto& [ChannelModel, KeyCache] : SequencerKeyData)
249     Вызывает LoopKeyHandles(KeyCache.KeyHandles)
253 Если (bAllSameValue)
255   Если (bAllLast)
257     Записывает в SelectionError значение EEaseCurveToolError::LastKey
259   Иначе
261     Записывает в SelectionError значение EEaseCurveToolError::SameValues
264 Иначе
264   Если (bAllLast)
266     Если (bAnySameValue)
268       Записывает в SelectionError значение EEaseCurveToolError::SameValues
270     Иначе
272       Записывает в SelectionError значение EEaseCurveToolError::LastKey
275   Иначе
275     Если (!bAllWeightedBroken)
277       Записывает в SelectionError значение EEaseCurveToolError::NoWeightedBrokenCubicTangents
```

<a id="sym-60815"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::SetSelectionError::__anondef5e0720102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 216 · function

```
UE::EaseCurveTool::FEaseCurveKeySelection::SetSelectionError::__anondef5e0720102(const TMap<FKeyHandle, EEaseCurveToolError>& InKeyErrors)
```

Лямбда AST · строки 216–236

```
215 Захват лямбды — [&bAllLast, &bAllWeightedBroken, &bAllSameValue, &bAnySameValue]
217 Перебор — for (const TPair<FKeyHandle, EEaseCurveToolError>& KeyHandlePair : InKeyErrors)
219   Если (EnumHasAnyFlags(KeyHandlePair.Value, EEaseCurveToolError::SameValues))
221     Записывает в bAnySameValue значение true
223   Иначе
225     Записывает в bAllSameValue значение false
227   Если (!EnumHasAnyFlags(KeyHandlePair.Value, EEaseCurveToolError::LastKey))
229     Записывает в bAllLast значение false
231   Если (EnumHasAnyFlags(KeyHandlePair.Value, EEaseCurveToolError::NoWeightedBrokenCubicTangents))
233     Записывает в bAllWeightedBroken значение false
```

<a id="sym-60816"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ProcessSequencerKeySelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 281 · function

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::ProcessSequencerKeySelection(const TSharedPtr<FSequencerSelection> & InSequencerSelection,const FKeyHandle InKey)
```

AST · строки 281–309

```
283 Если (!InSequencerSelection.IsValid() || InKey == FKeyHandle::Invalid())
285   Возвращает false
288 Объявляет — const TViewModelPtr<FChannelModel> ChannelModel = InSequencerSelection->KeySelection.GetModelForKey(InKey);
289 Если (!ChannelModel.IsValid())
291   Возвращает false
294 Объявляет — const TSharedPtr<IKeyArea> KeyArea = ChannelModel->GetKeyArea();
295 Если (!KeyArea.IsValid())
297   Возвращает false
300 Объявляет — const FMovieSceneChannelHandle& ChannelHandle = KeyArea->GetChannel();
301 Объявляет — FEaseCurveChannelKeyCache& Entry = SequencerKeyData.FindOrAdd(ChannelModel);
302 Записывает в Entry.Section значение ChannelModel->GetSection()
303 Записывает в Entry.ChannelHandle значение ChannelHandle
304 Вызывает Entry.KeyHandles.Add(InKey, FindErrorForKey(ChannelHandle, InKey))
306 Операция — TotalSelectedKeys++
308 Возвращает true
```

<a id="sym-60817"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ProcessCurveEditorKeySelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 311 · function

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::ProcessCurveEditorKeySelection(FCurveModel & InCurveModel,const FMovieSceneChannelHandle & InChannelHandle,const FKeyHandle & InKey)
```

AST · строки 311–329

```
314 Если (!InChannelHandle.Get())
316   Возвращает false
319 Объявляет — const FCurveModelID CurveId = InCurveModel.GetId().GetValue();
321 Объявляет — FEaseCurveChannelKeyCache& Entry = CurveEditorKeyData.FindOrAdd(CurveId);
322 Записывает в Entry.Section значение InCurveModel.GetOwningObjectOrOuter<UMovieSceneSection>()
323 Записывает в Entry.ChannelHandle значение InChannelHandle
324 Вызывает Entry.KeyHandles.Add(InKey, FindErrorForKey(InChannelHandle, InKey))
326 Операция — TotalSelectedKeys++
328 Возвращает true
```

<a id="sym-60818"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::FindErrorForKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 331 · function

```
EEaseCurveToolError UE::EaseCurveTool::FEaseCurveKeySelection::FindErrorForKey(const FMovieSceneChannelHandle & InChannelHandle,const FKeyHandle & InKey)
```

AST · строки 331–345

```
333 Объявляет — const FName ChannelTypeName = InChannelHandle.GetChannelTypeName();
335 Если (ChannelTypeName == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
337   Возвращает FindErrorForKey_Internal<FMovieSceneDoubleChannel, FMovieSceneDoubleValue>(InKey, InChannelHandle)
339 Если (ChannelTypeName == FMovieSceneFloatChannel::StaticStruct()->GetFName())
341   Возвращает FindErrorForKey_Internal<FMovieSceneFloatChannel, FMovieSceneFloatValue>(InKey, InChannelHandle)
344 Возвращает EEaseCurveToolError::None
```

<a id="sym-60819"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ForEachEaseableKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 347 · function

```
void UE::EaseCurveTool::FEaseCurveKeySelection::ForEachEaseableKey(const FProcessKeySignature & InCallable)
```

AST · строки 347–371

```
349 Если (!CurveEditorKeyData.IsEmpty())
351   Перебор — for (const TPair<FCurveModelID, FEaseCurveChannelKeyCache>& Entry : CurveEditorKeyData)
353     Если (!ForEachChannelKey(Entry.Value.ChannelHandle , Entry.Value.KeyHandles, Entry.Value.Section, InCallable))
356       Завершает вызов без значения
361   Завершает вызов без значения
364 Перебор — for (const auto& [ChannelModel, KeyCache] : SequencerKeyData)
366   Если (!ForEachChannelKey(KeyCache.ChannelHandle, KeyCache.KeyHandles, KeyCache.Section, InCallable))
368     Завершает вызов без значения
```

<a id="sym-60820"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ForEachChannelKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 373 · function

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::ForEachChannelKey(const FMovieSceneChannelHandle & InChannelHandle,const TMap<FKeyHandle,EEaseCurveToolError> & InKeyHandles,const TObjectPtr<UMovieSceneSection> & InSection,const FProcessKeySignature & InCallable)
```

AST · строки 373–392

```
378 Объявляет — const FName ChannelTypeName = InChannelHandle.GetChannelTypeName();
380 Если (ChannelTypeName == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
382   Возвращает ForEachChannelKey_Internal<FMovieSceneDoubleChannel, FMovieSceneDoubleValue>(InChannelHandle , InKeyHandles, InSection, InCallable)
385 Если (ChannelTypeName == FMovieSceneFloatChannel::StaticStruct()->GetFName())
387   Возвращает ForEachChannelKey_Internal<FMovieSceneFloatChannel, FMovieSceneFloatValue>(InChannelHandle , InKeyHandles, InSection, InCallable)
391 Возвращает true
```

<a id="sym-60821"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::AverageTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 394 · function

```
FEaseCurveTangents UE::EaseCurveTool::FEaseCurveKeySelection::AverageTangents(const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,const bool bInAutoFlipTangents,const bool bInFirstOnly)
```

AST · строки 394–424

```
399 Объявляет — TArray<FEaseCurveTangents> KeySetTangents;
400 Объявляет — TArray<FEaseCurveTangents> ChangingTangents;
402 Вызывает ForEachEaseableKey([&InDisplayRate, &InTickResolution, bInAutoFlipTangents, bInFirstOnly, &KeySetTangents, &ChangingTangents] (const FKeyHandle& InKeyHandle , const FKeyHandle& InNextKeyHandle , const FMovieSceneChannelHandle& InChannelHandle , const TObjectPtr<UMovieSceneSection>& InSection) { const FName ChannelTypeName = InChannelHandle.GetChannelTypeName(); if (ChannelTypeName == FMovieSceneDoubleChannel::StaticStruct()->GetFName()) { NormalizeChannelValues<FMovieSceneDoubleChannel, FMovieSceneDoubleValue>(InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, KeySetTangents, ChangingTangents); } else if (ChannelTypeName == FMovieSceneFloatChannel::StaticStruct()->GetFName()) { NormalizeChannelValues<FMovieSceneFloatChannel, FMovieSceneFloatValue>(InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, KeySetTangents, ChangingTangents); } return !bInFirstOnly; })
423 Возвращает FEaseCurveTangents::Average(ChangingTangents)
```

<a id="sym-60822"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::AverageTangents::__anondef5e0720202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 407 · function

```
UE::EaseCurveTool::FEaseCurveKeySelection::AverageTangents::__anondef5e0720202(const FKeyHandle& InKeyHandle , const FKeyHandle& InNextKeyHandle , const FMovieSceneChannelHandle& InChannelHandle , const TObjectPtr<UMovieSceneSection>& InSection)
```

Лямбда AST · строки 407–421

```
402 Захват лямбды — [&InDisplayRate, &InTickResolution, bInAutoFlipTangents, bInFirstOnly, &KeySetTangents, &ChangingTangents]
408 Объявляет — const FName ChannelTypeName = InChannelHandle.GetChannelTypeName();
409 Если (ChannelTypeName == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
411   Вызывает NormalizeChannelValues<FMovieSceneDoubleChannel, FMovieSceneDoubleValue>(InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, KeySetTangents, ChangingTangents)
414 Иначе
414   Если (ChannelTypeName == FMovieSceneFloatChannel::StaticStruct()->GetFName())
416     Вызывает NormalizeChannelValues<FMovieSceneFloatChannel, FMovieSceneFloatValue>(InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, KeySetTangents, ChangingTangents)
420 Возвращает !bInFirstOnly
```

<a id="sym-60823"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 426 · function

```
void UE::EaseCurveTool::FEaseCurveKeySelection::SetTangents(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,const bool bInAutoFlipTangents)
```

AST · строки 426–459

```
432 Если (TotalSelectedKeys == 0)
434   Завершает вызов без значения
437 Вызывает ForEachEaseableKey([&InDisplayRate, &InTickResolution, &InTangents, InOperation, bInAutoFlipTangents] (const FKeyHandle& InKeyHandle , const FKeyHandle& InNextKeyHandle , const FMovieSceneChannelHandle& InChannelHandle , const TObjectPtr<UMovieSceneSection>& InSection) { const FName ChannelTypeName = InChannelHandle.GetChannelTypeName(); if (ChannelTypeName == FMovieSceneDoubleChannel::StaticStruct()->GetFName()) { SetChannelValues<FMovieSceneDoubleChannel, FMovieSceneDoubleValue>(InTangents , InOperation, InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, InSection); } else if (ChannelTypeName == FMovieSceneFloatChannel::StaticStruct()->GetFName()) { SetChannelValues<FMovieSceneFloatChannel, FMovieSceneFloatValue>(InTangents , InOperation, InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, InSection); } return true; })
```

<a id="sym-60824"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::SetTangents::__anondef5e0720302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 442 · function

```
UE::EaseCurveTool::FEaseCurveKeySelection::SetTangents::__anondef5e0720302(const FKeyHandle& InKeyHandle , const FKeyHandle& InNextKeyHandle , const FMovieSceneChannelHandle& InChannelHandle , const TObjectPtr<UMovieSceneSection>& InSection)
```

Лямбда AST · строки 442–458

```
437 Захват лямбды — [&InDisplayRate, &InTickResolution, &InTangents, InOperation, bInAutoFlipTangents]
443 Объявляет — const FName ChannelTypeName = InChannelHandle.GetChannelTypeName();
444 Если (ChannelTypeName == FMovieSceneDoubleChannel::StaticStruct()->GetFName())
446   Вызывает SetChannelValues<FMovieSceneDoubleChannel, FMovieSceneDoubleValue>(InTangents , InOperation, InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, InSection)
450 Иначе
450   Если (ChannelTypeName == FMovieSceneFloatChannel::StaticStruct()->GetFName())
452     Вызывает SetChannelValues<FMovieSceneFloatChannel, FMovieSceneFloatValue>(InTangents , InOperation, InKeyHandle, InNextKeyHandle, InChannelHandle , bInAutoFlipTangents, InDisplayRate, InTickResolution, InSection)
457 Возвращает true
```

<a id="sym-60825"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::GetKeyChannelCount

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.cpp, строка 461 · function

```
int32 UE::EaseCurveTool::FEaseCurveKeySelection::GetKeyChannelCount() const
```

AST · строки 461–476

```
463 Объявляет — const int32 CurveEditorKeyCount = CurveEditorKeyData.Num();
464 Если (CurveEditorKeyCount > 0)
466   Возвращает CurveEditorKeyCount
469 Объявляет — const int32 SequencerKeyCount = SequencerKeyData.Num();
470 Если (SequencerKeyCount > 0)
472   Возвращает SequencerKeyCount
475 Возвращает 0
```

<a id="sym-60826"></a>

## UE::EaseCurveTool::FEaseCurveChannelKeyCache::GetChannelData

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 52 · function

```
TMovieSceneChannelData<InChannelValueType> UE::EaseCurveTool::FEaseCurveChannelKeyCache::GetChannelData()
```

AST · строки 52–56

```
54 Объявляет — const TMovieSceneChannelHandle<InChannelHandleType> Channel = ChannelHandle.Cast<InChannelHandleType>();
55 Возвращает Channel.Get()->GetData()
```

<a id="sym-60827"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::FEaseCurveKeySelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 63 · function

```
UE::EaseCurveTool::FEaseCurveKeySelection::FEaseCurveKeySelection()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-60828"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::FEaseCurveKeySelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 65 · prototype

```
UE::EaseCurveTool::FEaseCurveKeySelection::FEaseCurveKeySelection(const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0061.md#sym-60813)

Комментарий исходника

```
Constructs an ease curve key selection from a sequencer key selection
```

<a id="sym-60829"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::AverageTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 67 · prototype

```
FEaseCurveTangents UE::EaseCurveTool::FEaseCurveKeySelection::AverageTangents(const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,const bool bInAutoFlipTangents,const bool bInFirstOnly=false)
```

[Разбор связанной реализации](symbols-0061.md#sym-60821)

<a id="sym-60830"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::SetTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 72 · prototype

```
void UE::EaseCurveTool::FEaseCurveKeySelection::SetTangents(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,const bool bInAutoFlipTangents)
```

[Разбор связанной реализации](symbols-0061.md#sym-60823)

<a id="sym-60831"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::HasCachedKeysToEase

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 78 · function

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::HasCachedKeysToEase() const
```

AST · строки 78–81

```
80 Возвращает !CurveEditorKeyData.IsEmpty() || !SequencerKeyData.IsEmpty()
```

<a id="sym-60832"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::GetTotalSelectedKeys

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 83 · function

```
int32 UE::EaseCurveTool::FEaseCurveKeySelection::GetTotalSelectedKeys() const
```

AST · строки 83–86

```
85 Возвращает TotalSelectedKeys
```

<a id="sym-60833"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::IsCurveEditorSelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 88 · function

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::IsCurveEditorSelection() const
```

AST · строки 88–91

```
90 Возвращает !CurveEditorKeyData.IsEmpty()
```

<a id="sym-60834"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::GetKeyChannelCount

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 93 · prototype

```
int32 UE::EaseCurveTool::FEaseCurveKeySelection::GetKeyChannelCount() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60825)

<a id="sym-60835"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::GetSelectionError

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 96 · function

```
EEaseCurveToolError UE::EaseCurveTool::FEaseCurveKeySelection::GetSelectionError() const
```

AST · строки 96–99

```
98 Возвращает SelectionError
```

<a id="sym-60836"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::SetSelectionError

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 107 · prototype

```
void UE::EaseCurveTool::FEaseCurveKeySelection::SetSelectionError()
```

[Разбор связанной реализации](symbols-0061.md#sym-60814)

<a id="sym-60837"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::FindErrorForKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 109 · prototype

```
EEaseCurveToolError UE::EaseCurveTool::FEaseCurveKeySelection::FindErrorForKey(const FMovieSceneChannelHandle & InChannelHandle,const FKeyHandle & InKey)
```

[Разбор связанной реализации](symbols-0061.md#sym-60818)

<a id="sym-60838"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::FindErrorForKey_Internal

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 112 · function

```
EEaseCurveToolError UE::EaseCurveTool::FEaseCurveKeySelection::FindErrorForKey_Internal(const FKeyHandle & InKeyHandle,const FMovieSceneChannelHandle & InChannelHandle)
```

AST · строки 112–153

```
114 Объявляет — EEaseCurveToolError OutError = EEaseCurveToolError::None;
116 Объявляет — InChannelType* const Channel = static_cast<InChannelType*>(InChannelHandle.Get());
117 Если (!Channel)
119   Возвращает OutError
122 Объявляет — const int32 KeyIndex = Channel->GetIndex(InKeyHandle);
123 Если (KeyIndex == INDEX_NONE)
125   Возвращает OutError
128 Объявляет — const TArrayView<const InValueType> ChannelValues = Channel->GetValues();
129 Если (!ChannelValues.IsValidIndex(KeyIndex))
131   Возвращает OutError
134 Объявляет — const int32 NextKeyIndex = KeyIndex + 1;
135 Если (ChannelValues.IsValidIndex(NextKeyIndex))
137   Если (ChannelValues[KeyIndex].Value == ChannelValues[NextKeyIndex].Value)
139     Обновляет OutError операцией |= с EEaseCurveToolError::SameValues
142 Иначе
144   Обновляет OutError операцией |= с EEaseCurveToolError::LastKey
147 Если (!FEaseCurveToolUtils::HasWeightedBrokenTangents(ChannelValues[KeyIndex]))
149   Обновляет OutError операцией |= с EEaseCurveToolError::NoWeightedBrokenCubicTangents
152 Возвращает OutError
```

<a id="sym-60839"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ProcessSequencerKeySelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 155 · prototype

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::ProcessSequencerKeySelection(const TSharedPtr<Sequencer::FSequencerSelection> & InSequencerSelection,const FKeyHandle InKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-60840"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ProcessCurveEditorKeySelection

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 156 · prototype

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::ProcessCurveEditorKeySelection(FCurveModel & CurveModel,const FMovieSceneChannelHandle & ChannelHandle,const FKeyHandle & InKey)
```

[Разбор связанной реализации](symbols-0061.md#sym-60817)

<a id="sym-60841"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ForEachEaseableKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 158 · prototype

```
void UE::EaseCurveTool::FEaseCurveKeySelection::ForEachEaseableKey(const FProcessKeySignature & InCallable)
```

[Разбор связанной реализации](symbols-0061.md#sym-60819)

<a id="sym-60842"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ForEachChannelKey

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 160 · prototype

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::ForEachChannelKey(const FMovieSceneChannelHandle & InChannelHandle,const TMap<FKeyHandle,EEaseCurveToolError> & InKeyHandles,const TObjectPtr<UMovieSceneSection> & InSection,const FProcessKeySignature & InCallable)
```

[Разбор связанной реализации](symbols-0061.md#sym-60820)

<a id="sym-60843"></a>

## UE::EaseCurveTool::FEaseCurveKeySelection::ForEachChannelKey_Internal

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveKeySelection.h, строка 166 · function

```
bool UE::EaseCurveTool::FEaseCurveKeySelection::ForEachChannelKey_Internal(const FMovieSceneChannelHandle & InChannelHandle,const TMap<FKeyHandle,EEaseCurveToolError> & InKeyHandles,const TObjectPtr<UMovieSceneSection> & InSection,const FProcessKeySignature & InCallable)
```

AST · строки 166–218

```
171 Если (!InChannelHandle.Get())
173   Возвращает false
176 Объявляет — TMovieSceneChannelHandle<InChannelType> Channel = InChannelHandle.Cast<InChannelType>();
177 Объявляет — TMovieSceneChannelData<InValueType> ChannelData = Channel.Get()->GetData();
179 Объявляет — const TArrayView<InValueType> ChannelValues = ChannelData.GetValues();
180 Объявляет — const int32 KeyCount = ChannelValues.Num();
182 Перебор — for (const TPair<FKeyHandle, EEaseCurveToolError>& KeyHandlePair : InKeyHandles)
184   Если (KeyHandlePair.Key == FKeyHandle::Invalid())
186     Переходит к следующей итерации — continue;
189   Объявляет — const int32 KeyIndex = ChannelData.GetIndex(KeyHandlePair.Key);
190   Если (KeyIndex == INDEX_NONE)
192     Переходит к следующей итерации — continue;
197   Объявляет — int32 NextKeyIndex = KeyIndex + 1;
198   Записывает в NextKeyIndex значение (NextKeyIndex < KeyCount) ? NextKeyIndex : INDEX_NONE
199   Если (NextKeyIndex == INDEX_NONE)
201     Переходит к следующей итерации — continue;
205   Объявляет — const FKeyHandle NextKeyHandle = ChannelData.GetHandle(NextKeyIndex);
206   Если (NextKeyHandle == FKeyHandle::Invalid())
208     Переходит к следующей итерации — continue;
211   Если (!InCallable(KeyHandlePair.Key, NextKeyHandle, InChannelHandle, InSection))
213     Возвращает false
217 Возвращает true
```

<a id="sym-60844"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEaseCurveLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-60845"></a>

## UEaseCurveLibrary::GetDefaultPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 11 · function

```
TArray<FEaseCurvePreset> UEaseCurveLibrary::GetDefaultPresets()
```

AST · строки 11–68

```
13 Объявляет — TArray<FEaseCurvePreset> DefaultPresets;
15 Объявляет — static const FText EaseInOutCategory = LOCTEXT("EaseInOut", "Ease In Out");
16 Объявляет — static const FText EaseInCategory = LOCTEXT("EaseIn", "Ease In");
17 Объявляет — static const FText EaseOutCategory = LOCTEXT("EaseOut", "Ease Out");
19 Объявляет — static const FText SinePreset = LOCTEXT("Sine", "Sine");
20 Объявляет — static const FText CubicPreset = LOCTEXT("Cubic", "Cubic");
21 Объявляет — static const FText QuinticPreset = LOCTEXT("Quintic", "Quintic");
22 Объявляет — static const FText CircularPreset = LOCTEXT("Circular", "Circular");
23 Объявляет — static const FText QuadraticPreset = LOCTEXT("Quadratic", "Quadratic");
24 Объявляет — static const FText QuarticPreset = LOCTEXT("Quartic", "Quartic");
25 Объявляет — static const FText ExponentialPreset = LOCTEXT("Exponential", "Exponential");
26 Объявляет — static const FText BackPreset = LOCTEXT("Back", "Back");
28 Объявляет — auto AddPreset = [&DefaultPresets](const FText& InName , const FText& InCategory, const TStaticArray<double, 4>& InPoints) { DefaultPresets.Add(FEaseCurvePreset(InCategory, InName , FEaseCurveTangents::MakeFromCubicBezier(InPoints))); };
40 Вызывает AddPreset(SinePreset, EaseInOutCategory, { 0.37, 0.0, 0.63, 1.0 })
41 Вызывает AddPreset(CubicPreset, EaseInOutCategory, { 0.65, 0.0, 0.35, 1.0 })
42 Вызывает AddPreset(QuinticPreset, EaseInOutCategory, { 0.83, 0.0, 0.17, 1.0 })
43 Вызывает AddPreset(CircularPreset, EaseInOutCategory, { 0.85, 0.0, 0.15, 1.0 })
44 Вызывает AddPreset(QuadraticPreset, EaseInOutCategory, { 0.45, 0.0, 0.55, 1.0 })
45 Вызывает AddPreset(QuarticPreset, EaseInOutCategory, { 0.76, 0.0, 0.24, 1.0 })
46 Вызывает AddPreset(ExponentialPreset, EaseInOutCategory, { 0.87, 0.0, 0.13, 1.0 })
47 Вызывает AddPreset(BackPreset, EaseInOutCategory, { 0.68, -0.6, 0.32, 1.6 })
49 Вызывает AddPreset(SinePreset, EaseInCategory, { 0.12, 0.0, 0.39, 0.0 })
50 Вызывает AddPreset(CubicPreset, EaseInCategory, { 0.32, 0.0, 0.67, 0.0 })
51 Вызывает AddPreset(QuinticPreset, EaseInCategory, { 0.64, 0.0, 0.78, 0.0 })
52 Вызывает AddPreset(CircularPreset, EaseInCategory, { 0.55, 0.0, 1.0, 0.45 })
53 Вызывает AddPreset(QuadraticPreset, EaseInCategory, { 0.11, 0.0, 0.5, 0.0 })
54 Вызывает AddPreset(QuarticPreset, EaseInCategory, { 0.5, 0.0, 0.75, 0.0 })
55 Вызывает AddPreset(ExponentialPreset, EaseInCategory, { 0.7, 0.0, 0.84, 0.0 })
56 Вызывает AddPreset(BackPreset, EaseInCategory, { 0.36, -0.56, 0.66, 0.0 })
58 Вызывает AddPreset(SinePreset, EaseOutCategory, { 0.61, 1.0, 0.88, 1.0 })
59 Вызывает AddPreset(CubicPreset, EaseOutCategory, { 0.33, 1.0, 0.68, 1.0 })
60 Вызывает AddPreset(QuinticPreset, EaseOutCategory, { 0.22, 1.0, 0.36, 1.0 })
61 Вызывает AddPreset(CircularPreset, EaseOutCategory, { 0.0, 0.55, 0.45, 1.0 })
62 Вызывает AddPreset(QuadraticPreset, EaseOutCategory, { 0.5, 1.0, 0.89, 1.0 })
63 Вызывает AddPreset(QuarticPreset, EaseOutCategory, { 0.25, 1.0, 0.5, 1.0 })
64 Вызывает AddPreset(ExponentialPreset, EaseOutCategory, { 0.16, 1.0, 0.3, 1.0 })
65 Вызывает AddPreset(BackPreset, EaseOutCategory, { 0.34, 1.56, 0.64, 1.0 })
67 Возвращает DefaultPresets
```

<a id="sym-60846"></a>

## UEaseCurveLibrary::GetDefaultPresets::__anonddcf50f80102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 30 · function

```
UEaseCurveLibrary::GetDefaultPresets::__anonddcf50f80102(const FText& InName , const FText& InCategory, const TStaticArray<double, 4>& InPoints)
```

Лямбда AST · строки 30–33

```
28 Захват лямбды — [&DefaultPresets]
31 Вызывает DefaultPresets.Add(FEaseCurvePreset(InCategory, InName , FEaseCurveTangents::MakeFromCubicBezier(InPoints)))
```

<a id="sym-60847"></a>

## UEaseCurveLibrary::DoesPresetExist

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 70 · function

```
bool UEaseCurveLibrary::DoesPresetExist(const FEaseCurvePresetHandle & InPresetHandle) const
```

AST · строки 70–76

```
72 Возвращает Presets.ContainsByPredicate([&InPresetHandle](const FEaseCurvePreset& InPreset) { return InPreset == InPresetHandle; })
```

<a id="sym-60848"></a>

## UEaseCurveLibrary::DoesPresetExist::__anonddcf50f80202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 73 · function

```
UEaseCurveLibrary::DoesPresetExist::__anonddcf50f80202(const FEaseCurvePreset& InPreset)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [&InPresetHandle]
74 Возвращает InPreset == InPresetHandle
```

<a id="sym-60849"></a>

## UEaseCurveLibrary::GetPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 78 · function

```
const TArray<FEaseCurvePreset> & UEaseCurveLibrary::GetPresets() const
```

Границы Ctags · строки 78–81

```
80 Возвращает Presets
```

<a id="sym-60850"></a>

## UEaseCurveLibrary::GetCategories

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 83 · function

```
TArray<FText> UEaseCurveLibrary::GetCategories() const
```

AST · строки 83–112

```
85 Объявляет — TArray<FText> OutCategories;
87 Перебор — for (const FEaseCurvePreset& Preset : Presets)
89   Объявляет — bool bFound = false;
90   Перебор — for (const FText& ExistingCategory : OutCategories)
92     Если (Preset.Category.EqualToCaseIgnored(ExistingCategory))
94       Записывает в bFound значение true
95       Выходит из ближайшего цикла или switch — break;
98   Если (!bFound)
100     Вызывает OutCategories.Add(Preset.Category)
104 Вызывает OutCategories.Append(EmptyCategories)
106 Вызывает OutCategories.Sort([](const FText& InA, const FText& InB) { return InA.CompareToCaseIgnored(InB) < 0; })
111 Возвращает MoveTemp(OutCategories)
```

<a id="sym-60851"></a>

## UEaseCurveLibrary::GetCategories::__anonddcf50f80302

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 107 · function

```
UEaseCurveLibrary::GetCategories::__anonddcf50f80302(const FText& InA, const FText& InB)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает InA.CompareToCaseIgnored(InB) < 0
```

<a id="sym-60852"></a>

## UEaseCurveLibrary::GetCategoryPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 114 · function

```
TArray<FEaseCurvePreset> UEaseCurveLibrary::GetCategoryPresets(const FText & InCategory) const
```

AST · строки 114–127

```
116 Объявляет — TArray<FEaseCurvePreset> OutPresets;
118 Перебор — for (const FEaseCurvePreset& Preset : Presets)
120   Если (Preset.Category.EqualToCaseIgnored(InCategory))
122     Вызывает OutPresets.Add(Preset)
126 Возвращает MoveTemp(OutPresets)
```

<a id="sym-60853"></a>

## UEaseCurveLibrary::AddPreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 129 · function

```
bool UEaseCurveLibrary::AddPreset(const FEaseCurvePreset & InPreset)
```

AST · строки 129–147

```
131 Если (DoesPresetExist(InPreset.GetHandle()))
133   Вызывает UE_LOGF(LogEaseCurveLibrary, Warning, "UEaseCurveLibrary::AddPreset() - Preset already exists: %ls" , *InPreset.Name.ToString())
135   Возвращает false
138 Объявляет — const int32 NumAdded = Presets.Add(InPreset);
139 Объявляет — const bool bAdded = NumAdded > 0;
141 Если (bAdded)
143   Вызывает PresetChangedDelegate.Broadcast()
146 Возвращает bAdded
```

<a id="sym-60854"></a>

## UEaseCurveLibrary::AddPresetToNewCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 149 · function

```
bool UEaseCurveLibrary::AddPresetToNewCategory(const FText & InName,const FEaseCurveTangents & InTangents,FEaseCurvePreset & OutNewPreset)
```

AST · строки 149–161

```
151 Объявляет — const FText NewCategory = GetDefault<UEaseCurveToolSettings>()->GetNewPresetCategory();
152 Если (NewCategory.IsEmpty())
154   Записывает в OutNewPreset значение FEaseCurvePreset()
155   Возвращает false
158 Записывает в OutNewPreset значение FEaseCurvePreset(NewCategory, InName, InTangents)
160 Возвращает AddPreset(OutNewPreset)
```

<a id="sym-60855"></a>

## UEaseCurveLibrary::RemovePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 163 · function

```
bool UEaseCurveLibrary::RemovePreset(const FEaseCurvePresetHandle & InPresetHandle)
```

AST · строки 163–179

```
165 Объявляет — const int32 NumRemoved = Presets.RemoveAll([&InPresetHandle] (const FEaseCurvePreset& InThisPreset) { return InThisPreset == InPresetHandle; });
171 Объявляет — const bool bRemoved = NumRemoved > 0;
173 Если (bRemoved)
175   Вызывает PresetChangedDelegate.Broadcast()
178 Возвращает bRemoved
```

<a id="sym-60856"></a>

## UEaseCurveLibrary::RemovePreset::__anonddcf50f80402

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 167 · function

```
UEaseCurveLibrary::RemovePreset::__anonddcf50f80402(const FEaseCurvePreset& InThisPreset)
```

Лямбда AST · строки 167–169

```
165 Захват лямбды — [&InPresetHandle]
168 Возвращает InThisPreset == InPresetHandle
```

<a id="sym-60857"></a>

## UEaseCurveLibrary::ChangePresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 181 · function

```
bool UEaseCurveLibrary::ChangePresetCategory(const FEaseCurvePreset & InPreset,const FText & InNewCategory)
```

AST · строки 181–202

```
183 Объявляет — FEaseCurvePreset* FoundPreset = Presets.FindByPredicate([&InPreset] (const FEaseCurvePreset& InThisPreset) { return InThisPreset.Category.EqualToCaseIgnored(InPreset.Category) && InThisPreset.Name.EqualToCaseIgnored(InPreset.Name); });
189 Если (!FoundPreset)
191   Возвращает false
194 Записывает в FoundPreset->Category значение InNewCategory
196 Вызывает EmptyCategories.RemoveAll([&InNewCategory](const FText& InThisText) { return InThisText.EqualToCaseIgnored(InNewCategory); })
201 Возвращает true
```

<a id="sym-60858"></a>

## UEaseCurveLibrary::ChangePresetCategory::__anonddcf50f80502

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 185 · function

```
UEaseCurveLibrary::ChangePresetCategory::__anonddcf50f80502(const FEaseCurvePreset& InThisPreset)
```

Лямбда AST · строки 185–188

```
183 Захват лямбды — [&InPreset]
186 Возвращает InThisPreset.Category.EqualToCaseIgnored(InPreset.Category) && InThisPreset.Name.EqualToCaseIgnored(InPreset.Name)
```

<a id="sym-60859"></a>

## UEaseCurveLibrary::ChangePresetCategory::__anonddcf50f80602

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 197 · function

```
UEaseCurveLibrary::ChangePresetCategory::__anonddcf50f80602(const FText& InThisText)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [&InNewCategory]
198 Возвращает InThisText.EqualToCaseIgnored(InNewCategory)
```

<a id="sym-60860"></a>

## UEaseCurveLibrary::FindPreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 204 · function

```
bool UEaseCurveLibrary::FindPreset(const FEaseCurvePresetHandle & InPresetHandle,FEaseCurvePreset & OutPreset)
```

AST · строки 204–220

```
206 Объявляет — const FEaseCurvePreset* const FoundPreset = Presets.FindByPredicate([&InPresetHandle] (const FEaseCurvePreset& InThisPreset) { return InThisPreset == InPresetHandle; });
212 Если (FoundPreset)
214   Записывает в OutPreset значение *FoundPreset
215   Возвращает true
218 Записывает в OutPreset значение FEaseCurvePreset()
219 Возвращает false
```

<a id="sym-60861"></a>

## UEaseCurveLibrary::FindPreset::__anonddcf50f80702

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 208 · function

```
UEaseCurveLibrary::FindPreset::__anonddcf50f80702(const FEaseCurvePreset& InThisPreset)
```

Лямбда AST · строки 208–210

```
206 Захват лямбды — [&InPresetHandle]
209 Возвращает InThisPreset == InPresetHandle
```

<a id="sym-60862"></a>

## UEaseCurveLibrary::FindPresetByTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 222 · function

```
bool UEaseCurveLibrary::FindPresetByTangents(const FEaseCurveTangents & InTangents,FEaseCurvePreset & OutPreset,const double InErrorTolerance)
```

AST · строки 222–239

```
225 Объявляет — const FEaseCurvePreset* const FoundPreset = Presets.FindByPredicate([&InTangents, InErrorTolerance] (const FEaseCurvePreset& InThisPreset) { return InThisPreset.Tangents.IsNearlyEqual(InTangents, InErrorTolerance); });
231 Если (FoundPreset)
233   Записывает в OutPreset значение *FoundPreset
234   Возвращает true
237 Записывает в OutPreset значение FEaseCurvePreset()
238 Возвращает false
```

<a id="sym-60863"></a>

## UEaseCurveLibrary::FindPresetByTangents::__anonddcf50f80802

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 227 · function

```
UEaseCurveLibrary::FindPresetByTangents::__anonddcf50f80802(const FEaseCurvePreset& InThisPreset)
```

Лямбда AST · строки 227–229

```
225 Захват лямбды — [&InTangents, InErrorTolerance]
228 Возвращает InThisPreset.Tangents.IsNearlyEqual(InTangents, InErrorTolerance)
```

<a id="sym-60864"></a>

## UEaseCurveLibrary::DoesPresetCategoryExist

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 241 · function

```
bool UEaseCurveLibrary::DoesPresetCategoryExist(const FText & InCategory) const
```

AST · строки 241–258

```
243 Объявляет — const bool bExists = Presets.ContainsByPredicate([&InCategory] (const FEaseCurvePreset& InThisPreset) { return InThisPreset.Category.EqualToCaseIgnored(InCategory); });
248 Если (bExists)
250   Возвращает true
253 Объявляет — const FText* const FoundCategory = EmptyCategories.FindByPredicate([&InCategory](const FText& InThisText) { return InThisText.EqualToCaseIgnored(InCategory); });
257 Возвращает FoundCategory != nullptr
```

<a id="sym-60865"></a>

## UEaseCurveLibrary::DoesPresetCategoryExist::__anonddcf50f80902

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 245 · function

```
UEaseCurveLibrary::DoesPresetCategoryExist::__anonddcf50f80902(const FEaseCurvePreset& InThisPreset)
```

Лямбда AST · строки 245–247

```
243 Захват лямбды — [&InCategory]
246 Возвращает InThisPreset.Category.EqualToCaseIgnored(InCategory)
```

<a id="sym-60866"></a>

## UEaseCurveLibrary::DoesPresetCategoryExist::__anonddcf50f80a02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 254 · function

```
UEaseCurveLibrary::DoesPresetCategoryExist::__anonddcf50f80a02(const FText& InThisText)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [&InCategory]
255 Возвращает InThisText.EqualToCaseIgnored(InCategory)
```

<a id="sym-60867"></a>

## UEaseCurveLibrary::RenamePresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 260 · function

```
bool UEaseCurveLibrary::RenamePresetCategory(const FText & InCategory,const FText & InNewCategory)
```

AST · строки 260–285

```
262 Объявляет — bool bAnyRenamed = false;
264 Перебор — for (FEaseCurvePreset& Preset : Presets)
266   Если (Preset.Category.EqualToCaseIgnored(InCategory))
268     Записывает в Preset.Category значение InNewCategory
270     Записывает в bAnyRenamed значение true
274 Вызывает EmptyCategories.RemoveAll([&InNewCategory](const FText& InThisText) { return InThisText.EqualToCaseIgnored(InNewCategory); })
279 Если (bAnyRenamed)
281   Вызывает PresetChangedDelegate.Broadcast()
284 Возвращает bAnyRenamed
```

<a id="sym-60868"></a>

## UEaseCurveLibrary::RenamePresetCategory::__anonddcf50f80b02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 275 · function

```
UEaseCurveLibrary::RenamePresetCategory::__anonddcf50f80b02(const FText& InThisText)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [&InNewCategory]
276 Возвращает InThisText.EqualToCaseIgnored(InNewCategory)
```

<a id="sym-60869"></a>

## UEaseCurveLibrary::GenerateNewEmptyCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 287 · function

```
FText UEaseCurveLibrary::GenerateNewEmptyCategory()
```

AST · строки 287–312

```
289 Объявляет — static const FString DefaultNewCategoryName = TEXT("New Category");
291 Объявляет — FText NewCategoryText;
292 Объявляет — int32 CurrentNum = 1;
294 Цикл с условием — while (true)
296   Объявляет — const FString NewCategoryString = (CurrentNum == 1) ? DefaultNewCategoryName : DefaultNewCategoryName + TEXT(" ") + FString::FromInt(CurrentNum);
299   Записывает в NewCategoryText значение FText::FromString(NewCategoryString)
301   Если (!DoesPresetCategoryExist(NewCategoryText))
303     Выходит из ближайшего цикла или switch — break;
306   Операция — CurrentNum++
309 Вызывает EmptyCategories.Add(NewCategoryText)
311 Возвращает NewCategoryText
```

<a id="sym-60870"></a>

## UEaseCurveLibrary::RemovePresetCategory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 314 · function

```
bool UEaseCurveLibrary::RemovePresetCategory(const FText & InCategory)
```

AST · строки 314–334

```
316 Объявляет — const int32 NumRemoved = Presets.RemoveAll([InCategory](const FEaseCurvePreset& InThisPreset) { return InCategory.EqualToCaseIgnored(InThisPreset.Category); });
321 Объявляет — const int32 NumEmptyRemoved = EmptyCategories.RemoveAll([&InCategory](const FText& InThisText) { return InThisText.EqualToCaseIgnored(InCategory); });
326 Объявляет — const bool bRemoved = NumRemoved > 0 || NumEmptyRemoved > 0;
328 Если (bRemoved)
330   Вызывает PresetChangedDelegate.Broadcast()
333 Возвращает bRemoved
```

<a id="sym-60871"></a>

## UEaseCurveLibrary::RemovePresetCategory::__anonddcf50f80c02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 317 · function

```
UEaseCurveLibrary::RemovePresetCategory::__anonddcf50f80c02(const FEaseCurvePreset& InThisPreset)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [InCategory]
318 Возвращает InCategory.EqualToCaseIgnored(InThisPreset.Category)
```

<a id="sym-60872"></a>

## UEaseCurveLibrary::RemovePresetCategory::__anonddcf50f80d02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 322 · function

```
UEaseCurveLibrary::RemovePresetCategory::__anonddcf50f80d02(const FText& InThisText)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [&InCategory]
323 Возвращает InThisText.EqualToCaseIgnored(InCategory)
```

<a id="sym-60873"></a>

## UEaseCurveLibrary::RenamePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 336 · function

```
bool UEaseCurveLibrary::RenamePreset(const FEaseCurvePresetHandle & InPresetHandle,const FText & InNewPresetName)
```

AST · строки 336–353

```
338 Объявляет — FEaseCurvePreset* const FoundPreset = Presets.FindByPredicate([&InPresetHandle] (const FEaseCurvePreset& InThisPreset) { return InThisPreset == InPresetHandle; });
343 Если (!FoundPreset)
345   Возвращает false
348 Записывает в FoundPreset->Name значение InNewPresetName
350 Вызывает PresetChangedDelegate.Broadcast()
352 Возвращает true
```

<a id="sym-60874"></a>

## UEaseCurveLibrary::RenamePreset::__anonddcf50f80e02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 340 · function

```
UEaseCurveLibrary::RenamePreset::__anonddcf50f80e02(const FEaseCurvePreset& InThisPreset)
```

Лямбда AST · строки 340–342

```
338 Захват лямбды — [&InPresetHandle]
341 Возвращает InThisPreset == InPresetHandle
```

<a id="sym-60875"></a>

## UEaseCurveLibrary::SetToDefaultPresets

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 355 · function

```
void UEaseCurveLibrary::SetToDefaultPresets()
```

AST · строки 355–365

```
357 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetToDefaultPresets", "Set To Default Presets"));
359 Вызывает Modify()
361 Записывает в Presets значение GetDefaultPresets()
362 Вызывает Sort()
364 Вызывает PresetChangedDelegate.Broadcast()
```

<a id="sym-60876"></a>

## UEaseCurveLibrary::Sort

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 367 · function

```
void UEaseCurveLibrary::Sort()
```

AST · строки 367–373

```
369 Вызывает Presets.Sort([](const FEaseCurvePreset& InPresetA, const FEaseCurvePreset& InPresetB) { return InPresetA < InPresetB; })
```

<a id="sym-60877"></a>

## UEaseCurveLibrary::Sort::__anonddcf50f80f02

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibrary.cpp, строка 370 · function

```
UEaseCurveLibrary::Sort::__anonddcf50f80f02(const FEaseCurvePreset& InPresetA, const FEaseCurvePreset& InPresetB)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — []
371 Возвращает InPresetA < InPresetB
```

<a id="sym-60878"></a>

## UEaseCurveLibraryFactory::UEaseCurveLibraryFactory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.cpp, строка 8 · function

```
UEaseCurveLibraryFactory::UEaseCurveLibraryFactory()
```

AST · строки 8–13

```
10 Записывает в bCreateNew значение true
11 Записывает в bEditAfterNew значение true
12 Записывает в SupportedClass значение UEaseCurveLibrary::StaticClass()
```

<a id="sym-60879"></a>

## UEaseCurveLibraryFactory::GetDisplayName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.cpp, строка 15 · function

```
FText UEaseCurveLibraryFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Ease Curve Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("DisplayName", "Ease Curve Library")
```

<a id="sym-60880"></a>

## UEaseCurveLibraryFactory::GetToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.cpp, строка 20 · function

```
FText UEaseCurveLibraryFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Data asset that holds category and tangent data for ease curve presets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("Tooltip", "Data asset that holds category and tangent data for ease curve presets")
```

<a id="sym-60881"></a>

## UEaseCurveLibraryFactory::FactoryCreateNew

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.cpp, строка 25 · function

```
UObject * UEaseCurveLibraryFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–28

```
27 Возвращает NewObject<UEaseCurveLibrary>(InParent, InClass, InName, Flags)
```

<a id="sym-60882"></a>

## UEaseCurveLibraryFactory::ShouldShowInNewMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.cpp, строка 30 · function

```
bool UEaseCurveLibraryFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-60883"></a>

## UEaseCurveLibraryFactory::UEaseCurveLibraryFactory

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.h, строка 14 · prototype

```
UEaseCurveLibraryFactory::UEaseCurveLibraryFactory()
```

[Разбор связанной реализации](symbols-0061.md#sym-60878)

<a id="sym-60884"></a>

## UEaseCurveLibraryFactory::GetDisplayName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.h, строка 17 · prototype

```
FText UEaseCurveLibraryFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60879)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-60885"></a>

## UEaseCurveLibraryFactory::GetToolTip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.h, строка 18 · prototype

```
FText UEaseCurveLibraryFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60880)

<a id="sym-60886"></a>

## UEaseCurveLibraryFactory::FactoryCreateNew

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.h, строка 19 · prototype

```
UObject * UEaseCurveLibraryFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0061.md#sym-60881)

<a id="sym-60887"></a>

## UEaseCurveLibraryFactory::ShouldShowInNewMenu

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveLibraryFactory.h, строка 20 · prototype

```
bool UEaseCurveLibraryFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60882)

<a id="sym-60888"></a>

## FEaseCurvePresetHandle::FEaseCurvePresetHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 13 · function

```
FEaseCurvePresetHandle::FEaseCurvePresetHandle()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-60889"></a>

## FEaseCurvePresetHandle::FEaseCurvePresetHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 14 · function

```
FEaseCurvePresetHandle::FEaseCurvePresetHandle(const FText & InCategory,const FText & InName)
```

AST · строки 14–19

```
15 Инициализирует — : Category(InCategory), Name(InName)
17 Вызывает ensureMsgf(Category.IsEmpty() == false, TEXT("Category cannot be empty"))
18 Вызывает ensureMsgf(Name.IsEmpty() == false, TEXT("Name cannot be empty"))
```

<a id="sym-60890"></a>

## FEaseCurvePresetHandle::operator ==

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 21 · function

```
bool FEaseCurvePresetHandle::operator ==(const FEaseCurvePresetHandle & InRhs) const
```

AST · строки 21–24

```
23 Возвращает Name.EqualToCaseIgnored(InRhs.Name) && Category.EqualToCaseIgnored(InRhs.Category)
```

<a id="sym-60891"></a>

## FEaseCurvePreset::FEaseCurvePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 35 · function

```
FEaseCurvePreset::FEaseCurvePreset()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-60892"></a>

## FEaseCurvePreset::FEaseCurvePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 36 · function

```
FEaseCurvePreset::FEaseCurvePreset(const FText & InCategory,const FText & InName,const FEaseCurveTangents & InTangents)
```

AST · строки 36–38

```
37 Инициализирует — : Category(InCategory), Name(InName), Tangents(InTangents)
38 Пустое тело функции.
```

<a id="sym-60893"></a>

## FEaseCurvePreset::FEaseCurvePreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 39 · function

```
FEaseCurvePreset::FEaseCurvePreset(const FEaseCurvePresetHandle & InHandle,const FEaseCurveTangents & InTangents)
```

AST · строки 39–41

```
40 Инициализирует — : Category(InHandle.Category), Name(InHandle.Name), Tangents(InTangents)
41 Пустое тело функции.
```

<a id="sym-60894"></a>

## FEaseCurvePreset::operator ==

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 43 · function

```
bool FEaseCurvePreset::operator ==(const FEaseCurvePresetHandle & InRhs) const
```

AST · строки 43–46

```
45 Возвращает GetHandle() == InRhs
```

<a id="sym-60895"></a>

## FEaseCurvePreset::operator ==

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 47 · function

```
bool FEaseCurvePreset::operator ==(const FEaseCurvePreset & InRhs) const
```

AST · строки 47–50

```
49 Возвращает GetHandle() == InRhs.GetHandle()
```

<a id="sym-60896"></a>

## FEaseCurvePreset::operator !=

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 51 · function

```
bool FEaseCurvePreset::operator !=(const FEaseCurvePreset & InRhs) const
```

AST · строки 51–54

```
53 Возвращает !(*this == InRhs)
```

<a id="sym-60897"></a>

## FEaseCurvePreset::operator <

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 56 · function

```
bool FEaseCurvePreset::operator <(const FEaseCurvePreset & InRhs) const
```

AST · строки 56–62

```
59 Возвращает Category.CompareToCaseIgnored(InRhs.Category) < 0 && Name.CompareToCaseIgnored(InRhs.Name) < 0 && Tangents.CalculateCurveLength() < InRhs.Tangents.CalculateCurveLength()
```

<a id="sym-60898"></a>

## FEaseCurvePreset::GetHandle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePreset.h, строка 64 · function

```
FEaseCurvePresetHandle FEaseCurvePreset::GetHandle() const
```

Возвращает результат FEaseCurvePresetHandle с аргументами Category, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FEaseCurvePresetHandle(Category, Name)
```

<a id="sym-60899"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnCursorQuery

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.cpp, строка 12 · function

```
FCursorReply UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnCursorQuery()
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::GrabHandClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
```

<a id="sym-60900"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetDefaultDecorator

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.cpp, строка 17 · function

```
TSharedPtr<SWidget> UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetDefaultDecorator() const
```

AST · строки 17–31

```
19 Если (!WidgetWeak.IsValid())
21   Возвращает FDragDropOperation::GetDefaultDecorator()
24 Возвращает SNew(SBorder) .Padding(2.f) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Border"))) .Content() [ WidgetWeak.Pin().ToSharedRef() ]
```

<a id="sym-60901"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnDrop

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.cpp, строка 33 · function

```
void UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnDrop(bool bInDropWasHandled,const FPointerEvent & InMouseEvent)
```

AST · строки 33–49

```
35 Вызывает FDragDropOperation::OnDrop(bInDropWasHandled, InMouseEvent)
37 Если (const TSharedPtr<SEaseCurvePresetGroupItem> Widget = WidgetWeak.Pin())
39   Вызывает Widget->TriggerEndMove()
42 Перебор — for (const TWeakPtr<SEaseCurvePresetGroup>& GroupWidgetWeak : HoveredGroupWidgets)
44   Если (const TSharedPtr<SEaseCurvePresetGroup> GroupWidget = GroupWidgetWeak.Pin())
46     Вызывает GroupWidget->ResetDragBorder()
```

<a id="sym-60902"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::AddHoveredGroup

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.cpp, строка 51 · function

```
void UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::AddHoveredGroup(const TSharedRef<SEaseCurvePresetGroup> & InGroupWidget)
```

Передаёт управление HoveredGroupWidgets.Add с аргументами InGroupWidget. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает HoveredGroupWidgets.Add(InGroupWidget)
```

<a id="sym-60903"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.h, строка 19 · function

```
UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::DRAG_DROP_OPERATOR_TYPE(FEaseCurvePresetDragDropOperation,FDragDropOperation)
```

Границы Ctags · строки 19–23

```
23 Пустое тело функции.
```

<a id="sym-60904"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.h, строка 25 · function

```
TSharedPtr<SEaseCurvePresetGroupItem> UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetWidget() const
```

Возвращает результат WidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает WidgetWeak.Pin()
```

<a id="sym-60905"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetPreset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.h, строка 26 · function

```
TSharedPtr<FEaseCurvePreset> UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetPreset() const
```

AST · строки 26–26

```
26 Возвращает Preset
```

<a id="sym-60906"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnCursorQuery

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.h, строка 29 · prototype

```
FCursorReply UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnCursorQuery()
```

[Разбор связанной реализации](symbols-0061.md#sym-60899)

Комментарий исходника

```
~ Begin FDragDropOperation
```

<a id="sym-60907"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetDefaultDecorator

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.h, строка 30 · prototype

```
TSharedPtr<SWidget> UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60900)

<a id="sym-60908"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnDrop

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.h, строка 31 · prototype

```
void UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::OnDrop(bool bInDropWasHandled,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0061.md#sym-60901)

<a id="sym-60909"></a>

## UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::AddHoveredGroup

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurvePresetDragDropOperation.h, строка 34 · prototype

```
void UE::EaseCurveTool::FEaseCurvePresetDragDropOperation::AddHoveredGroup(const TSharedRef<SEaseCurvePresetGroup> & InGroupWidget)
```

[Разбор связанной реализации](symbols-0061.md#sym-60902)

<a id="sym-60910"></a>

## UEaseCurveSerializer::PromptUserForFilePath

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 13 · function

```
bool UEaseCurveSerializer::PromptUserForFilePath(FString & OutFilePath,const bool bInImport)
```

AST · строки 13–57

```
15 Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
16 Если (!DesktopPlatform)
18   Возвращает false
21 Объявляет — const void* const ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
22 Объявляет — const FString Title = TEXT("Select File Location");
23 Объявляет — const FString FileTypes = TEXT("All Files (*.*)|*.*");
25 Объявляет — bool bSuccess;
26 Объявляет — TArray<FString> OutFilePaths;
28 Если (bInImport)
30   Записывает в bSuccess значение DesktopPlatform->OpenFileDialog(ParentWindowHandle , Title , FPaths::GetPath(OutFilePath) , FPaths::GetBaseFilename(OutFilePath) , FileTypes , EFileDialogFlags::None , OutFilePaths)
38 Иначе
40   Записывает в bSuccess значение DesktopPlatform->SaveFileDialog(ParentWindowHandle , Title , FPaths::GetPath(OutFilePath) , FPaths::GetBaseFilename(OutFilePath) , FileTypes , EFileDialogFlags::None , OutFilePaths)
49 Если (!bSuccess || OutFilePaths.Num() != 1)
51   Возвращает false
54 Записывает в OutFilePath значение OutFilePaths[0]
56 Возвращает true
```

<a id="sym-60911"></a>

## UEaseCurveSerializer::GetDisplayName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 59 · function

```
FText UEaseCurveSerializer::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FText::GetEmpty()
```

<a id="sym-60912"></a>

## UEaseCurveSerializer::GetDisplayTooltip

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 64 · function

```
FText UEaseCurveSerializer::GetDisplayTooltip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FText::GetEmpty()
```

<a id="sym-60913"></a>

## UEaseCurveSerializer::IsFileExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 69 · function

```
bool UEaseCurveSerializer::IsFileExport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–72

```
71 Возвращает true
```

<a id="sym-60914"></a>

## UEaseCurveSerializer::SupportsExport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 74 · function

```
bool UEaseCurveSerializer::SupportsExport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–77

```
76 Возвращает false
```

<a id="sym-60915"></a>

## UEaseCurveSerializer::Export

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 79 · function

```
bool UEaseCurveSerializer::Export(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-60916"></a>

## UEaseCurveSerializer::IsFileImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 84 · function

```
bool UEaseCurveSerializer::IsFileImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-60917"></a>

## UEaseCurveSerializer::SupportsImport

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 89 · function

```
bool UEaseCurveSerializer::SupportsImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-60918"></a>

## UEaseCurveSerializer::Import

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveSerializer.cpp, строка 94 · function

```
bool UEaseCurveSerializer::Import(const FString & InFilePath,TSet<TWeakObjectPtr<UEaseCurveLibrary>> InWeakLibraries)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-60919"></a>

## FEaseCurveStyle::FEaseCurveStyle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveStyle.cpp, строка 16 · function

```
FEaseCurveStyle::FEaseCurveStyle()
```

AST · строки 16–84

```
17 Инициализирует — : FSlateStyleSet(TEXT("EaseCurveTool"))
19 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
20 Вызывает check(Plugin.IsValid())
22 Вызывает FSlateStyleSet::SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
23 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
25 Объявляет — static const FVector2D Icon16x16(16.0f, 16.0f);
26 Объявляет — static const FVector2D Icon20x20(20.0f, 20.0f);
28 Вызывает Set("Icon.ToolBar", new IMAGE_BRUSH_SVG("Icons/EaseCurveTool_16", Icon20x20))
29 Вызывает Set("Icon.Tab", new IMAGE_BRUSH_SVG("Icons/EaseCurveTool_16", Icon16x16))
31 Вызывает Set("Preset.Selected", new FSlateRoundedBoxBrush(FStyleColors::Transparent, FVector4(4.f, 0.f, 0.f, 4.f), FStyleColors::Select.GetSpecifiedColor(), 1.f))
33 Вызывает Set("EditMode.Background", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.f, FLinearColor(0.1f, 0.1f, 0.1f, 1.f), 1.f))
34 Вызывает Set("EditMode.Background.Highlight", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.f, FLinearColor(0.6f, 0.6f, 0.6f, 1.f), 1.f))
35 Вызывает Set("EditMode.Background.Over", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.f, FStyleColors::AccentBlue.GetSpecifiedColor(), 1.f))
37 Объявляет — const FButtonStyle& SimpleButtonStyle = FAppStyle::GetWidgetStyle<FButtonStyle>(TEXT("SimpleButton"));
39 Объявляет — constexpr float ToolButtonPadding = 2.f;
40 Вызывает Set("ToolButton.Padding", ToolButtonPadding)
42 Объявляет — constexpr float ToolButtonImageSize = 12.f;
43 Вызывает Set("ToolButton.ImageSize", ToolButtonImageSize)
45 Объявляет — const FButtonStyle ToolButtonStyle = FButtonStyle(SimpleButtonStyle) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.f)) .SetNormalPadding(FMargin(ToolButtonPadding)) .SetPressedPadding(FMargin(ToolButtonPadding, ToolButtonPadding + (ToolButtonPadding * 0.5f), ToolButtonPadding, ToolButtonPadding - (ToolButtonPadding * 0.5f)));
50 Вызывает Set("ToolButton", ToolButtonStyle)
52 Объявляет — const FButtonStyle ToolButtonNoPadStyle = FButtonStyle(ToolButtonStyle) .SetNormalPadding(FMargin(0.f)) .SetPressedPadding(FMargin(0.f));
55 Вызывает Set("ToolButton.NoPad", ToolButtonNoPadStyle)
57 Вызывает Set("ToolButton.Opaque", new FSlateRoundedBoxBrush(FStyleColors::Dropdown, 4.f))
59 Объявляет — const FCheckBoxStyle& ToggleButtonCheckboxStyle = FAppStyle::GetWidgetStyle<FCheckBoxStyle>(TEXT("ToggleButtonCheckbox"));
61 Объявляет — const FCheckBoxStyle ToolToggleButtonStyle = FCheckBoxStyle(ToggleButtonCheckboxStyle) .SetUncheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.f)) .SetUncheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::Hover, 4.f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryPress, 4.f)) .SetPadding(ToolButtonPadding);
67 Вызывает Set("ToolToggleButton", ToolToggleButtonStyle)
69 Вызывает Set("Editor.Border", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.f, FStyleColors::Dropdown, 1.f))
70 Вызывает Set("Editor.Border.Hover", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 4.f, FStyleColors::DropdownOutline, 1.f))
72 Вызывает Set("Editor.LabelFont", FSlateFontInfo(FCoreStyle::GetDefaultFont(), 7, TEXT("Regular")))
73 Вызывает Set("Editor.ErrorFont", FSlateFontInfo(FCoreStyle::GetDefaultFont(), 9, TEXT("Italic")))
75 Объявляет — FButtonStyle MenuHoverHintOnly = FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(), FStyleColors::Highlight.GetSpecifiedColor())) .SetPressed(CORE_BOX_BRUSH("Common/ButtonHoverHint", FMargin(), FStyleColors::Highlight.GetSpecifiedColor())) .SetNormalPadding(FMargin(0.f,0.f,0.f,1.f)) .SetPressedPadding(FMargin(0.f,1.f,0.f,0.f));
81 Вызывает Set("MenuHoverHintOnly", MenuHoverHintOnly)
83 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-60920"></a>

## FEaseCurveStyle::~FEaseCurveStyle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveStyle.cpp, строка 86 · function

```
FEaseCurveStyle::~FEaseCurveStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-60921"></a>

## FEaseCurveStyle::Get

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveStyle.h, строка 10 · function

```
FEaseCurveStyle & FEaseCurveStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FEaseCurveStyle Instance;
13 Возвращает Instance
```

<a id="sym-60922"></a>

## FEaseCurveStyle::FEaseCurveStyle

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveStyle.h, строка 16 · prototype

```
FEaseCurveStyle::FEaseCurveStyle()
```

[Разбор связанной реализации](symbols-0061.md#sym-60919)

<a id="sym-60923"></a>

## FEaseCurveTangents::FromString

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 12 · function

```
bool FEaseCurveTangents::FromString(const FString & InString,FEaseCurveTangents & OutTangents)
```

AST · строки 12–36

```
14 Объявляет — const FString TangentsString = InString.Replace(TEXT(" "), TEXT(""));
16 Объявляет — TArray<FString> ValueStrings;
17 Если (TangentsString.ParseIntoArray(ValueStrings, TEXT(",")) != 4)
19   Возвращает false
23 Объявляет — TStaticArray<double, 4> Values = { 0.0, 0.0, 0.0, 0.0 };
24 Цикл — for (int32 Index = 0; Index < 4; ++Index)
26   Если (!FDefaultValueHelper::ParseDouble(ValueStrings[Index], Values[Index]))
28     Возвращает false
33 Вызывает OutTangents.FromCubicBezier(Values)
35 Возвращает true
```

<a id="sym-60924"></a>

## FEaseCurveTangents::CanParseString

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 38 · function

```
bool FEaseCurveTangents::CanParseString(const FString & InString)
```

AST · строки 38–42

```
40 Объявляет — FEaseCurveTangents Tangents;
41 Возвращает FromString(InString, Tangents)
```

<a id="sym-60925"></a>

## FEaseCurveTangents::DefaultNumberFormattingOptions

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 44 · function

```
FNumberFormattingOptions FEaseCurveTangents::DefaultNumberFormattingOptions()
```

AST · строки 44–52

```
46 Объявляет — FNumberFormattingOptions NumberFormat;
47 Записывает в NumberFormat.MinimumIntegralDigits значение 1
48 Записывает в NumberFormat.MinimumFractionalDigits значение 2
49 Записывает в NumberFormat.MaximumFractionalDigits значение 2
50 Записывает в NumberFormat.UseGrouping значение false
51 Возвращает NumberFormat
```

<a id="sym-60926"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 54 · function

```
FEaseCurveTangents::FEaseCurveTangents(const FString & InTangentsString)
```

Передаёт управление FEaseCurveTangents::FromString с аргументами InTangentsString, *this. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает FEaseCurveTangents::FromString(InTangentsString, *this)
```

<a id="sym-60927"></a>

## FEaseCurveTangents::IsNearlyEqual

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 59 · function

```
bool FEaseCurveTangents::IsNearlyEqual(const FEaseCurveTangents & InOther,const double InErrorTolerance) const
```

AST · строки 59–65

```
61 Возвращает FMath::IsNearlyEqual(Start, InOther.Start, InErrorTolerance) && FMath::IsNearlyEqual(StartWeight, InOther.StartWeight, InErrorTolerance) && FMath::IsNearlyEqual(End, InOther.End, InErrorTolerance) && FMath::IsNearlyEqual(EndWeight, InOther.EndWeight, InErrorTolerance)
```

<a id="sym-60928"></a>

## FEaseCurveTangents::ToDisplayText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 67 · function

```
FText FEaseCurveTangents::ToDisplayText() const
```

AST · строки 67–76

```
69 Объявляет — const FNumberFormattingOptions NumberFormat = DefaultNumberFormattingOptions();
70 Объявляет — const FText StartTangentText = FText::AsNumber(Start, &NumberFormat);
71 Объявляет — const FText StartTangentWeightText = FText::AsNumber(StartWeight, &NumberFormat);
72 Объявляет — const FText EndTangentText = FText::AsNumber(End, &NumberFormat);
73 Объявляет — const FText EndTangentWeightText = FText::AsNumber(EndWeight, &NumberFormat);
74 Возвращает FText::Format(LOCTEXT("TangentText", "{0}, {1} - {2}, {3}") , { StartTangentText, StartTangentWeightText, EndTangentText, EndTangentWeightText })
```

<a id="sym-60929"></a>

## FEaseCurveTangents::ToDisplayString

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 78 · function

```
FString FEaseCurveTangents::ToDisplayString() const
```

AST · строки 78–81

```
80 Возвращает ToDisplayText().ToString()
```

<a id="sym-60930"></a>

## FEaseCurveTangents::ToJson

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 83 · function

```
FString FEaseCurveTangents::ToJson() const
```

AST · строки 83–97

```
86 Объявляет — TStaticArray<double, 4> CubicBezierPoints;
87 Вызывает ToCubicBezier(CubicBezierPoints)
89 Объявляет — const FNumberFormattingOptions NumberFormat = DefaultNumberFormattingOptions();
90 Объявляет — const FText PointAText = FText::AsNumber(CubicBezierPoints[0], &NumberFormat);
91 Объявляет — const FText PointBText = FText::AsNumber(CubicBezierPoints[1], &NumberFormat);
92 Объявляет — const FText PointCText = FText::AsNumber(CubicBezierPoints[2], &NumberFormat);
93 Объявляет — const FText PointDText = FText::AsNumber(CubicBezierPoints[3], &NumberFormat);
95 Возвращает FString::Printf(TEXT("%s, %s, %s, %s") , *PointAText.ToString(), *PointBText.ToString(), *PointCText.ToString(), *PointDText.ToString())
```

<a id="sym-60931"></a>

## FEaseCurveTangents::GetStartTangentText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 99 · function

```
FText FEaseCurveTangents::GetStartTangentText() const
```

AST · строки 99–105

```
101 Объявляет — const FNumberFormattingOptions NumberFormat = DefaultNumberFormattingOptions();
102 Объявляет — const FText StartTangentText = FText::AsNumber(Start, &NumberFormat);
103 Объявляет — const FText StartTangentWeightText = FText::AsNumber(StartWeight, &NumberFormat);
104 Возвращает FText::Format(LOCTEXT("StartTangentText", "Start: {0}, {1}"), { StartTangentText, StartTangentWeightText })
```

<a id="sym-60932"></a>

## FEaseCurveTangents::GetEndTangentText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 107 · function

```
FText FEaseCurveTangents::GetEndTangentText() const
```

AST · строки 107–113

```
109 Объявляет — const FNumberFormattingOptions NumberFormat = DefaultNumberFormattingOptions();
110 Объявляет — const FText EndTangentText = FText::AsNumber(End, &NumberFormat);
111 Объявляет — const FText EndTangentWeightText = FText::AsNumber(EndWeight, &NumberFormat);
112 Возвращает FText::Format(LOCTEXT("EndTangentText", "End: {0}, {1}"), { EndTangentText, EndTangentWeightText })
```

<a id="sym-60933"></a>

## FEaseCurveTangents::GetCubicBezierText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 115 · function

```
FText FEaseCurveTangents::GetCubicBezierText() const
```

AST · строки 115–118

```
117 Возвращает FText::FromString(ToJson())
```

<a id="sym-60934"></a>

## FEaseCurveTangents::MakeFromCubicBezier

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 120 · function

```
FEaseCurveTangents FEaseCurveTangents::MakeFromCubicBezier(const TStaticArray<double,4> & InPoints)
```

AST · строки 120–125

```
122 Объявляет — FEaseCurveTangents OutTangents;
123 Вызывает OutTangents.FromCubicBezier(InPoints)
124 Возвращает MoveTemp(OutTangents)
```

<a id="sym-60935"></a>

## FEaseCurveTangents::FromCubicBezier

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 127 · function

```
bool FEaseCurveTangents::FromCubicBezier(const TStaticArray<double,4> & InPoints)
```

AST · строки 127–141

```
129 Объявляет — using namespace UE::EaseCurveTool;
131 Объявляет — const FVector2d StartDir(InPoints[0], InPoints[1]);
132 Объявляет — const FVector2d EndDir(1.0 - InPoints[2], 1.0 - InPoints[3]);
134 Записывает в Start значение SEaseCurveEditor::CalcTangent(StartDir)
135 Записывает в End значение SEaseCurveEditor::CalcTangent(EndDir)
137 Записывает в StartWeight значение StartDir.Size()
138 Записывает в EndWeight значение EndDir.Size()
140 Возвращает true
```

<a id="sym-60936"></a>

## FEaseCurveTangents::ToCubicBezier

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 143 · function

```
bool FEaseCurveTangents::ToCubicBezier(TStaticArray<double,4> & OutPoints) const
```

AST · строки 143–156

```
145 Объявляет — using namespace UE::EaseCurveTool;
147 Объявляет — const FVector2d StartDir = SEaseCurveEditor::CalcTangentDir(Start) * StartWeight;
148 Объявляет — const FVector2d EndDir = SEaseCurveEditor::CalcTangentDir(End) * EndWeight;
150 Записывает в OutPoints[0] значение StartDir.X
151 Записывает в OutPoints[1] значение StartDir.Y
152 Записывает в OutPoints[2] значение 1.0 - EndDir.X
153 Записывает в OutPoints[3] значение 1.0 - EndDir.Y
155 Возвращает true
```

<a id="sym-60937"></a>

## FEaseCurveTangents::Normalize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 158 · function

```
void FEaseCurveTangents::Normalize(const FFrameNumber & InFrameNumber,const double InValue,const FFrameNumber & InNextFrameNumber,const double InNextValue,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

AST · строки 158–202

```
162 Объявляет — using namespace UE::EaseCurveTool;
165 Объявляет — const FFrameTime FrameTimeDifference = InNextFrameNumber - InFrameNumber;
166 Объявляет — const FQualifiedFrameTime QualifiedFrameTime(FrameTimeDifference, InTickResolution);
167 Объявляет — const FFrameTime ConvertedFrameTime = QualifiedFrameTime.ConvertTo(InDisplayRate);
170 Объявляет — FVector2d TimeValueRange;
171 Записывает в TimeValueRange.X значение InDisplayRate.AsSeconds(ConvertedFrameTime)
172 Записывает в TimeValueRange.Y значение FMath::Abs(InNextValue - InValue)
174 Объявляет — const double ScaleFactor = InTickResolution.AsDecimal();
177 Объявляет — FVector2d StartDir = SEaseCurveEditor::CalcTangentDir(Start * ScaleFactor);
178 Объявляет — FVector2d EndDir = SEaseCurveEditor::CalcTangentDir(End * ScaleFactor);
180 Обновляет StartDir операцией *= с StartWeight
181 Обновляет EndDir операцией *= с EndWeight
184 Объявляет — auto SafeDivide = [](const double InNumerator, const double InDenominator) { return FMath::IsNearlyZero(InDenominator) ? InNumerator : (InNumerator / InDenominator); };
188 Записывает в StartDir.X значение SafeDivide(StartDir.X, TimeValueRange.X)
189 Записывает в StartDir.Y значение SafeDivide(StartDir.Y, TimeValueRange.Y)
190 Записывает в EndDir.X значение SafeDivide(EndDir.X, TimeValueRange.X)
191 Записывает в EndDir.Y значение SafeDivide(EndDir.Y, TimeValueRange.Y)
194 Записывает в StartWeight значение StartDir.Size()
195 Записывает в EndWeight значение EndDir.Size()
197 Вызывает StartDir.Normalize()
198 Вызывает EndDir.Normalize()
200 Записывает в Start значение SEaseCurveEditor::CalcTangent(StartDir)
201 Записывает в End значение SEaseCurveEditor::CalcTangent(EndDir)
```

<a id="sym-60938"></a>

## FEaseCurveTangents::Normalize::__anon99cc8ca70102

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 185 · function

```
FEaseCurveTangents::Normalize::__anon99cc8ca70102(const double InNumerator, const double InDenominator)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — []
186 Возвращает FMath::IsNearlyZero(InDenominator) ? InNumerator : (InNumerator / InDenominator)
```

<a id="sym-60939"></a>

## FEaseCurveTangents::ScaleUp

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 204 · function

```
void FEaseCurveTangents::ScaleUp(const FFrameNumber & InFrameNumber,const double InValue,const FFrameNumber & InNextFrameNumber,const double InNextValue,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

AST · строки 204–246

```
208 Объявляет — using namespace UE::EaseCurveTool;
211 Объявляет — const FFrameTime FrameTimeDifference = InNextFrameNumber - InFrameNumber;
212 Объявляет — const FQualifiedFrameTime QualifiedFrameTime(FrameTimeDifference, InTickResolution);
213 Объявляет — const FFrameTime ConvertedFrameTime = QualifiedFrameTime.ConvertTo(InDisplayRate);
216 Объявляет — FVector2d TimeValueRange;
217 Записывает в TimeValueRange.X значение InDisplayRate.AsSeconds(ConvertedFrameTime)
218 Записывает в TimeValueRange.Y значение FMath::Abs(InNextValue - InValue)
220 Объявляет — FVector2d StartDir = SEaseCurveEditor::CalcTangentDir(Start);
221 Объявляет — FVector2d EndDir = SEaseCurveEditor::CalcTangentDir(End);
223 Обновляет StartDir операцией *= с StartWeight
224 Обновляет EndDir операцией *= с EndWeight
226 Обновляет StartDir операцией *= с TimeValueRange
227 Обновляет EndDir операцией *= с TimeValueRange
230 Записывает в StartWeight значение StartDir.Size()
231 Записывает в EndWeight значение EndDir.Size()
234 Объявляет — FVector2d NormalizedStartDir = StartDir;
235 Объявляет — FVector2d NormalizedEndDir = EndDir;
237 Объявляет — const double ScaleFactor = InTickResolution.AsDecimal();
238 Обновляет NormalizedStartDir.X операцией *= с ScaleFactor
239 Обновляет NormalizedEndDir.X операцией *= с ScaleFactor
241 Вызывает NormalizedStartDir.Normalize()
242 Вызывает NormalizedEndDir.Normalize()
244 Записывает в Start значение SEaseCurveEditor::CalcTangent(NormalizedStartDir)
245 Записывает в End значение SEaseCurveEditor::CalcTangent(NormalizedEndDir)
```

<a id="sym-60940"></a>

## FEaseCurveTangents::Average

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 248 · function

```
FEaseCurveTangents FEaseCurveTangents::Average(const TArray<FEaseCurveTangents> & InTangentArray)
```

AST · строки 248–276

```
250 Объявляет — const int32 KeySetTangentsCount = InTangentArray.Num();
251 Если (KeySetTangentsCount == 0)
253   Возвращает FEaseCurveTangents()
256 Объявляет — double TotalStartTangent = 0.0;
257 Объявляет — double TotalStartWeight = 0.0;
258 Объявляет — double TotalEndTangent = 0.0;
259 Объявляет — double TotalEndWeight = 0.0;
261 Перебор — for (const FEaseCurveTangents& Tangent : InTangentArray)
263   Обновляет TotalStartTangent операцией += с Tangent.Start
264   Обновляет TotalStartWeight операцией += с Tangent.StartWeight
265   Обновляет TotalEndTangent операцией += с Tangent.End
266   Обновляет TotalEndWeight операцией += с Tangent.EndWeight
269 Объявляет — FEaseCurveTangents AverageTangents;
270 Записывает в AverageTangents.Start значение TotalStartTangent / KeySetTangentsCount
271 Записывает в AverageTangents.StartWeight значение TotalStartWeight / KeySetTangentsCount
272 Записывает в AverageTangents.End значение TotalEndTangent / KeySetTangentsCount
273 Записывает в AverageTangents.EndWeight значение TotalEndWeight / KeySetTangentsCount
275 Возвращает AverageTangents
```

<a id="sym-60941"></a>

## FEaseCurveTangents::CalculateCurveLength

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 278 · function

```
double FEaseCurveTangents::CalculateCurveLength(const int32 SampleCount) const
```

AST · строки 278–321

```
280 Объявляет — TStaticArray<double, 4> CubicBezierPoints;
281 Вызывает ToCubicBezier(CubicBezierPoints)
283 Объявляет — const TArray<FVector2d> Points = { FVector2d(0.0, 0.0), FVector2d(CubicBezierPoints[0], CubicBezierPoints[1]), FVector2d(CubicBezierPoints[2], CubicBezierPoints[3]), FVector2d(1.0, 1.0) };
290 Объявляет — auto EvaluatePoint = [](const double InTime, double InStart, double InControlA, double InControlB, double InEnd) -> double { return InStart * (1.0 - InTime) * (1.0 - InTime) * (1.0 - InTime) + 3.0 * InControlA * (1.0 - InTime) * (1.0 - InTime) * InTime + 3.0 * InControlB * (1.0 - InTime) * InTime * InTime + InEnd * InTime * InTime * InTime; };
299 Объявляет — FVector2d SamplePoint;
300 Объявляет — FVector2d PreviousSamplePoint = FVector2d::ZeroVector;
301 Объявляет — double Length = 0.0;
303 Цикл — for (int32 Index = 0; Index <= SampleCount; Index++)
305   Объявляет — const double Time = (double)Index / (double)SampleCount;
307   Записывает в SamplePoint.X значение EvaluatePoint(Time, Points[0].X, Points[1].X, Points[2].X, Points[3].X)
308   Записывает в SamplePoint.Y значение EvaluatePoint(Time, Points[0].Y, Points[1].Y, Points[2].Y, Points[3].Y)
310   Если (Index > 0)
312     Объявляет — const double DifferenceX = SamplePoint.X - PreviousSamplePoint.X;
313     Объявляет — const double DifferenceY = SamplePoint.Y - PreviousSamplePoint.Y;
314     Обновляет Length операцией += с FMath::Sqrt(DifferenceX * DifferenceX + DifferenceY * DifferenceY)
317   Записывает в PreviousSamplePoint значение SamplePoint
320 Возвращает Length
```

<a id="sym-60942"></a>

## FEaseCurveTangents::CalculateCurveLength::__anon99cc8ca70202

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.cpp, строка 291 · function

```
double FEaseCurveTangents::CalculateCurveLength::__anon99cc8ca70202(const double InTime, double InStart, double InControlA, double InControlB, double InEnd)
```

Лямбда AST · строки 291–296

```
290 Захват лямбды — []
292 Возвращает InStart * (1.0 - InTime) * (1.0 - InTime) * (1.0 - InTime) + 3.0 * InControlA * (1.0 - InTime) * (1.0 - InTime) * InTime + 3.0 * InControlB * (1.0 - InTime) * InTime * InTime + InEnd * InTime * InTime * InTime
```

<a id="sym-60943"></a>

## FEaseCurveTangents::FromString

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 22 · prototype

```
bool FEaseCurveTangents::FromString(const FString & InString,FEaseCurveTangents & OutTangents)
```

[Разбор связанной реализации](symbols-0061.md#sym-60923)

<a id="sym-60944"></a>

## FEaseCurveTangents::CanParseString

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 23 · prototype

```
bool FEaseCurveTangents::CanParseString(const FString & InString)
```

[Разбор связанной реализации](symbols-0061.md#sym-60924)

<a id="sym-60945"></a>

## FEaseCurveTangents::DefaultNumberFormattingOptions

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 25 · prototype

```
FNumberFormattingOptions FEaseCurveTangents::DefaultNumberFormattingOptions()
```

[Разбор связанной реализации](symbols-0061.md#sym-60925)

<a id="sym-60946"></a>

## FEaseCurveTangents::Average

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 27 · prototype

```
FEaseCurveTangents FEaseCurveTangents::Average(const TArray<FEaseCurveTangents> & InTangentArray)
```

[Разбор связанной реализации](symbols-0061.md#sym-60940)

<a id="sym-60947"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 29 · function

```
FEaseCurveTangents::FEaseCurveTangents()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-60948"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 30 · function

```
FEaseCurveTangents::FEaseCurveTangents(const double InStart,const double InStartWeight,const double InEnd,const double InEndWeight)
```

AST · строки 30–33

```
31 Инициализирует — : Start(InStart), StartWeight(InStartWeight) , End(InEnd), EndWeight(InEndWeight)
33 Пустое тело функции.
```

<a id="sym-60949"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 34 · function

```
FEaseCurveTangents::FEaseCurveTangents(const FRichCurveKey & InRichCurveKey)
```

AST · строки 34–37

```
35 Инициализирует — : Start(InRichCurveKey.LeaveTangent), StartWeight(InRichCurveKey.LeaveTangentWeight) , End(InRichCurveKey.ArriveTangent), EndWeight(InRichCurveKey.ArriveTangentWeight)
37 Пустое тело функции.
```

<a id="sym-60950"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 38 · function

```
FEaseCurveTangents::FEaseCurveTangents(const FRichCurveKey & InStartRichCurveKey,const FRichCurveKey & InEndRichCurveKey)
```

AST · строки 38–41

```
39 Инициализирует — : Start(InStartRichCurveKey.LeaveTangent), StartWeight(InStartRichCurveKey.LeaveTangentWeight) , End(InEndRichCurveKey.ArriveTangent), EndWeight(InEndRichCurveKey.ArriveTangentWeight)
41 Пустое тело функции.
```

<a id="sym-60951"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 42 · function

```
FEaseCurveTangents::FEaseCurveTangents(const FMovieSceneDoubleValue & InMovieSceneDoubleValue)
```

AST · строки 42–45

```
43 Инициализирует — : Start(InMovieSceneDoubleValue.Tangent.LeaveTangent), StartWeight(InMovieSceneDoubleValue.Tangent.LeaveTangentWeight) , End(InMovieSceneDoubleValue.Tangent.ArriveTangent), EndWeight(InMovieSceneDoubleValue.Tangent.ArriveTangentWeight)
45 Пустое тело функции.
```

<a id="sym-60952"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 46 · function

```
FEaseCurveTangents::FEaseCurveTangents(const FMovieSceneDoubleValue & InStartMovieSceneDoubleValue,const FMovieSceneDoubleValue & InEndMovieSceneDoubleValue)
```

AST · строки 46–49

```
47 Инициализирует — : Start(InStartMovieSceneDoubleValue.Tangent.LeaveTangent), StartWeight(InStartMovieSceneDoubleValue.Tangent.LeaveTangentWeight) , End(InEndMovieSceneDoubleValue.Tangent.ArriveTangent), EndWeight(InEndMovieSceneDoubleValue.Tangent.ArriveTangentWeight)
49 Пустое тело функции.
```

<a id="sym-60953"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 50 · function

```
FEaseCurveTangents::FEaseCurveTangents(const FMovieSceneFloatValue & InMovieSceneFloatValue)
```

AST · строки 50–53

```
51 Инициализирует — : Start(InMovieSceneFloatValue.Tangent.LeaveTangent), StartWeight(InMovieSceneFloatValue.Tangent.LeaveTangentWeight) , End(InMovieSceneFloatValue.Tangent.ArriveTangent), EndWeight(InMovieSceneFloatValue.Tangent.ArriveTangentWeight)
53 Пустое тело функции.
```

<a id="sym-60954"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 54 · function

```
FEaseCurveTangents::FEaseCurveTangents(const FMovieSceneFloatValue & InStartMovieSceneFloatValue,const FMovieSceneFloatValue & InEndMovieSceneFloatValue)
```

AST · строки 54–57

```
55 Инициализирует — : Start(InStartMovieSceneFloatValue.Tangent.LeaveTangent), StartWeight(InStartMovieSceneFloatValue.Tangent.LeaveTangentWeight) , End(InEndMovieSceneFloatValue.Tangent.ArriveTangent), EndWeight(InEndMovieSceneFloatValue.Tangent.ArriveTangentWeight)
57 Пустое тело функции.
```

<a id="sym-60955"></a>

## FEaseCurveTangents::FEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 59 · prototype

```
FEaseCurveTangents::FEaseCurveTangents(const FString & InTangentsString)
```

[Разбор связанной реализации](symbols-0061.md#sym-60926)

Комментарий исходника

```
Constructor from string consisting of cubic bezier points. Ex. "0.45, 0.34, 0.0, 1.00"
```

<a id="sym-60956"></a>

## FEaseCurveTangents::operator ==

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 61 · function

```
bool FEaseCurveTangents::operator ==(const FEaseCurveTangents & InRhs) const
```

AST · строки 61–64

```
63 Возвращает Start == InRhs.Start && StartWeight == InRhs.StartWeight && End == InRhs.End && EndWeight == InRhs.EndWeight
```

<a id="sym-60957"></a>

## FEaseCurveTangents::operator !=

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 65 · function

```
bool FEaseCurveTangents::operator !=(const FEaseCurveTangents & InRhs) const
```

AST · строки 65–68

```
67 Возвращает !(*this == InRhs)
```

<a id="sym-60958"></a>

## FEaseCurveTangents::IsNearlyEqual

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 70 · prototype

```
bool FEaseCurveTangents::IsNearlyEqual(const FEaseCurveTangents & InOther,const double InErrorTolerance=UE_DOUBLE_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60927)

<a id="sym-60959"></a>

## FEaseCurveTangents::ToDisplayText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 72 · prototype

```
FText FEaseCurveTangents::ToDisplayText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60928)

<a id="sym-60960"></a>

## FEaseCurveTangents::ToDisplayString

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 73 · prototype

```
FString FEaseCurveTangents::ToDisplayString() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60929)

<a id="sym-60961"></a>

## FEaseCurveTangents::ToJson

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 75 · prototype

```
FString FEaseCurveTangents::ToJson() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60930)

<a id="sym-60962"></a>

## FEaseCurveTangents::GetStartTangentText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 77 · prototype

```
FText FEaseCurveTangents::GetStartTangentText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60931)

<a id="sym-60963"></a>

## FEaseCurveTangents::GetEndTangentText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 78 · prototype

```
FText FEaseCurveTangents::GetEndTangentText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60932)

<a id="sym-60964"></a>

## FEaseCurveTangents::GetCubicBezierText

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 79 · prototype

```
FText FEaseCurveTangents::GetCubicBezierText() const
```

[Разбор связанной реализации](symbols-0061.md#sym-60933)

<a id="sym-60965"></a>

## FEaseCurveTangents::MakeFromCubicBezier

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 81 · prototype

```
FEaseCurveTangents FEaseCurveTangents::MakeFromCubicBezier(const TStaticArray<double,4> & InPoints)
```

[Разбор связанной реализации](symbols-0061.md#sym-60934)

<a id="sym-60966"></a>

## FEaseCurveTangents::FromCubicBezier

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 83 · prototype

```
bool FEaseCurveTangents::FromCubicBezier(const TStaticArray<double,4> & InPoints)
```

[Разбор связанной реализации](symbols-0061.md#sym-60935)

<a id="sym-60967"></a>

## FEaseCurveTangents::ToCubicBezier

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 84 · prototype

```
bool FEaseCurveTangents::ToCubicBezier(TStaticArray<double,4> & OutPoints) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60936)

<a id="sym-60968"></a>

## FEaseCurveTangents::Normalize

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 86 · prototype

```
void FEaseCurveTangents::Normalize(const FFrameNumber & InFrameNumber,const double InValue,const FFrameNumber & InNextFrameNumber,const double InNextValue,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0061.md#sym-60937)

<a id="sym-60969"></a>

## FEaseCurveTangents::ScaleUp

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 90 · prototype

```
void FEaseCurveTangents::ScaleUp(const FFrameNumber & InFrameNumber,const double InValue,const FFrameNumber & InNextFrameNumber,const double InNextValue,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution)
```

[Разбор связанной реализации](symbols-0061.md#sym-60939)

<a id="sym-60970"></a>

## FEaseCurveTangents::CalculateCurveLength

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTangents.h, строка 95 · prototype

```
double FEaseCurveTangents::CalculateCurveLength(const int32 InSampleCount=10) const
```

[Разбор связанной реализации](symbols-0061.md#sym-60941)

Комментарий исходника

```
Calculates the length of this curve. The higher the sample count, the higher the calculation precision.
```

<a id="sym-60971"></a>

## UE::EaseCurveTool::FEaseCurveTool::FEaseCurveTool

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 37 · function

```
UE::EaseCurveTool::FEaseCurveTool::FEaseCurveTool(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 37–73

```
38 Инициализирует — : SequencerWeak(InSequencer) , ToolTab(MakeShared<FEaseCurveToolTab>(*this)) , CommandList(MakeShared<FUICommandList>())
42 Записывает в EaseCurve значение NewObject<UEaseCurve>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
44 Записывает в ToolSettings значение GetMutableDefault<UEaseCurveToolSettings>()
46 Записывает в WeakPresetLibrary значение ToolSettings->GetPresetLibrary()
48 Вызывает UpdateEaseCurveFromKeySelections()
50 Вызывает InSequencer->GetSelectionChangedObjectGuids().AddRaw(this, &FEaseCurveTool::OnSequencerSelectionChanged)
51 Вызывает InSequencer->OnMovieSceneDataChanged().AddRaw(this, &FEaseCurveTool::OnMovieSceneDataChanged)
52 Если (const TSharedPtr<FCurveEditor> CurveEditor = FEaseCurveToolUtils::GetCurveEditorFromSequencer(InSequencer))
54   Вызывает CurveEditor->Selection.OnSelectionChanged().AddRaw(this, &FEaseCurveTool::OnCurveEditorSelectionChanged)
57 Вызывает ToolTab->OnVisibilityChanged().AddRaw(this, &FEaseCurveTool::OnTabVisibilityChanged)
59 Объявляет — const FEaseCurveToolCommands& ToolCommands = FEaseCurveToolCommands::Get();
61 Вызывает CommandList->MapAction( ToolCommands.ToggleToolTabVisible, FExecuteAction::CreateRaw(this, &FEaseCurveTool::ToggleToolTabVisible), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FEaseCurveTool::IsToolTabVisible))
67 Вызывает ToolTab->Init()
69 Если (GEditor)
71   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-60972"></a>

## UE::EaseCurveTool::FEaseCurveTool::~FEaseCurveTool

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 75 · function

```
UE::EaseCurveTool::FEaseCurveTool::~FEaseCurveTool()
```

AST · строки 75–95

```
77 Если (GEditor)
79   Вызывает GEditor->UnregisterForUndo(this)
82 Если (const TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin())
84   Вызывает Sequencer->GetSelectionChangedObjectGuids().RemoveAll(this)
85   Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
87   Если (const TSharedPtr<FCurveEditor> CurveEditor = FEaseCurveToolUtils::GetCurveEditorFromSequencer(Sequencer.ToSharedRef()))
89     Вызывает CurveEditor->Selection.OnSelectionChanged().RemoveAll(this)
93 Вызывает ToolTab->OnVisibilityChanged().RemoveAll(this)
94 Вызывает ToolTab->Shutdown()
```

<a id="sym-60973"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnSequencerSelectionChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 97 · function

```
void UE::EaseCurveTool::FEaseCurveTool::OnSequencerSelectionChanged(TArray<FGuid> InObjectGuids)
```

Выполняет присваивание bRefreshForKeySelectionChange из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в bRefreshForKeySelectionChange значение true
```

<a id="sym-60974"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnMovieSceneDataChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 102 · function

```
void UE::EaseCurveTool::FEaseCurveTool::OnMovieSceneDataChanged(const EMovieSceneDataChangeType InMetaData)
```

Выполняет присваивание bRefreshForKeySelectionChange из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в bRefreshForKeySelectionChange значение true
```

<a id="sym-60975"></a>

## UE::EaseCurveTool::FEaseCurveTool::AddReferencedObjects

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 107 · function

```
void UE::EaseCurveTool::FEaseCurveTool::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами EaseCurve. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает Collector.AddReferencedObject(EaseCurve)
```

<a id="sym-60976"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetReferencerName

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 112 · function

```
FString UE::EaseCurveTool::FEaseCurveTool::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "EaseCurveTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает TEXT("EaseCurveTool")
```

<a id="sym-60977"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetSequencer

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 117 · function

```
TSharedPtr<ISequencer> UE::EaseCurveTool::FEaseCurveTool::GetSequencer() const
```

Возвращает результат SequencerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает SequencerWeak.Pin()
```

<a id="sym-60978"></a>

## UE::EaseCurveTool::FEaseCurveTool::IsToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 122 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::IsToolTabVisible() const
```

Возвращает результат ToolTab->IsToolTabVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает ToolTab->IsToolTabVisible()
```

<a id="sym-60979"></a>

## UE::EaseCurveTool::FEaseCurveTool::ShowHideToolTab

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 127 · function

```
void UE::EaseCurveTool::FEaseCurveTool::ShowHideToolTab(const bool bInVisible)
```

Передаёт управление ToolTab->ShowHideToolTab с аргументами bInVisible. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает ToolTab->ShowHideToolTab(bInVisible)
```

<a id="sym-60980"></a>

## UE::EaseCurveTool::FEaseCurveTool::ToggleToolTabVisible

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 132 · function

```
void UE::EaseCurveTool::FEaseCurveTool::ToggleToolTabVisible()
```

AST · строки 132–135

```
134 Вызывает ShowHideToolTab(!IsToolTabVisible())
```

<a id="sym-60981"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnTabVisibilityChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 137 · function

```
void UE::EaseCurveTool::FEaseCurveTool::OnTabVisibilityChanged(const bool bInVisible)
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-60982"></a>

## UE::EaseCurveTool::FEaseCurveTool::OnCurveEditorSelectionChanged

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 141 · function

```
void UE::EaseCurveTool::FEaseCurveTool::OnCurveEditorSelectionChanged()
```

AST · строки 141–163

```
147 Если ( // As UpdateEaseCurveFromKeySelections may in turn start a FScopedTransaction, we must process the change immediately so our changes become // part of the same transaction. GUndo // If selection changes as part of an undo / redo, we must process immediately so any FScopedTransaction we start is not appended to the undo // buffer. If we didn't, then at end of tick we would create a new transaction, which would override all the undo stack past the current // transaction. || GIsTransacting)
156   Вызывает UpdateEaseCurveFromKeySelections()
158 Иначе
161   Записывает в bRefreshForKeySelectionChange значение true
```

<a id="sym-60983"></a>

## UE::EaseCurveTool::FEaseCurveTool::GenerateWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 165 · function

```
TSharedRef<SWidget> UE::EaseCurveTool::FEaseCurveTool::GenerateWidget()
```

AST · строки 165–179

```
167 Вызывает UpdateEaseCurveFromKeySelections()
169 Если (!ToolWidget.IsValid())
171   Вызывает BindCommands()
173   Записывает в ToolWidget значение SNew(SEaseCurveTool, SharedThis(this)) .InitialTangents(GetEaseCurveTangents()) .ToolOperation(this, &FEaseCurveTool::GetToolOperation)
178 Возвращает ToolWidget.ToSharedRef()
```

<a id="sym-60984"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolWidget

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 181 · function

```
TSharedPtr<SEaseCurveTool> UE::EaseCurveTool::FEaseCurveTool::GetToolWidget() const
```

AST · строки 181–184

```
183 Возвращает ToolWidget
```

<a id="sym-60985"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 186 · function

```
UEaseCurveLibrary * UE::EaseCurveTool::FEaseCurveTool::GetPresetLibrary() const
```

Возвращает результат WeakPresetLibrary.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает WeakPresetLibrary.Get()
```

<a id="sym-60986"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetPresetLibrary

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 191 · function

```
void UE::EaseCurveTool::FEaseCurveTool::SetPresetLibrary(const TWeakObjectPtr<UEaseCurveLibrary> & InPresetLibrary)
```

AST · строки 191–202

```
193 Записывает в WeakPresetLibrary значение InPresetLibrary
195 Если (ToolSettings)
197   Вызывает ToolSettings->SetPresetLibrary(InPresetLibrary.Get())
198   Вызывает ToolSettings->SaveConfig()
201 Вызывает PresetLibraryChangedDelegate.Broadcast(WeakPresetLibrary)
```

<a id="sym-60987"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 204 · function

```
TObjectPtr<UEaseCurve> UE::EaseCurveTool::FEaseCurveTool::GetToolCurve() const
```

AST · строки 204–207

```
206 Возвращает EaseCurve
```

<a id="sym-60988"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetToolRichCurve

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 209 · function

```
FRichCurve * UE::EaseCurveTool::FEaseCurveTool::GetToolRichCurve() const
```

Применяет унарный оператор & к EaseCurve->FloatCurve и возвращает результат.

AST · строки 209–212

```
211 Возвращает &EaseCurve->FloatCurve
```

<a id="sym-60989"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 214 · function

```
FEaseCurveTangents UE::EaseCurveTool::FEaseCurveTool::GetEaseCurveTangents() const
```

AST · строки 214–221

```
216 Если (!IsValid(EaseCurve))
218   Возвращает FEaseCurveTangents()
220 Возвращает EaseCurve->GetTangents()
```

<a id="sym-60990"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents_Internal

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 223 · function

```
void UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents_Internal(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation,const bool bInBroadcastUpdate) const
```

AST · строки 223–242

```
225 Выбор ветви — switch (InOperation)
227   Ветка EEaseCurveToolOperation::InOut
228     Вызывает EaseCurve->SetTangents(InTangents)
229     Выходит из ближайшего цикла или switch — break;
230   Ветка EEaseCurveToolOperation::In
231     Вызывает EaseCurve->SetEndTangent(InTangents.End, InTangents.EndWeight)
232     Выходит из ближайшего цикла или switch — break;
233   Ветка EEaseCurveToolOperation::Out
234     Вызывает EaseCurve->SetStartTangent(InTangents.Start, InTangents.StartWeight)
235     Выходит из ближайшего цикла или switch — break;
238 Если (bInBroadcastUpdate)
240   Вызывает EaseCurve->BroadcastUpdate()
```

<a id="sym-60991"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 244 · function

```
void UE::EaseCurveTool::FEaseCurveTool::SetEaseCurveTangents(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation,const bool bInBroadcastUpdate,const bool bInSetSequencerTangents,const FText & InTransactionText)
```

AST · строки 244–271

```
250 Если (!IsValid(EaseCurve))
252   Завершает вызов без значения
255 Если (InTangents == GetEaseCurveTangents())
257   Завершает вызов без значения
260 Объявляет — const FScopedTransaction Transaction(InTransactionText, !GIsTransacting);
261 Вызывает EaseCurve->Modify()
263 Вызывает SetEaseCurveTangents_Internal(InTangents, InOperation, bInBroadcastUpdate)
265 Если (bInSetSequencerTangents)
267   Вызывает SetSequencerKeySelectionTangents(InTangents, InOperation)
270 Записывает в KeyCache значение FEaseCurveKeySelection(SequencerWeak.Pin())
```

<a id="sym-60992"></a>

## UE::EaseCurveTool::FEaseCurveTool::ResetEaseCurveTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 273 · function

```
void UE::EaseCurveTool::FEaseCurveTool::ResetEaseCurveTangents(const EEaseCurveToolOperation InOperation)
```

AST · строки 273–301

```
275 Объявляет — FText TransactionText;
277 Выбор ветви — switch (InOperation)
279   Ветка EEaseCurveToolOperation::InOut
280     Записывает в TransactionText значение LOCTEXT("ResetTangents", "Reset Tangents")
281     Выходит из ближайшего цикла или switch — break;
282   Ветка EEaseCurveToolOperation::In
283     Записывает в TransactionText значение LOCTEXT("ResetEndTangents", "Reset End Tangents")
284     Выходит из ближайшего цикла или switch — break;
285   Ветка EEaseCurveToolOperation::Out
286     Записывает в TransactionText значение LOCTEXT("ResetStartTangents", "Reset Start Tangents")
287     Выходит из ближайшего цикла или switch — break;
290 Объявляет — const FScopedTransaction Transaction(TransactionText);
291 Вызывает EaseCurve->ModifyOwner()
293 Объявляет — const FEaseCurveTangents ZeroTangents;
294 Вызывает SetEaseCurveTangents(ZeroTangents, InOperation, /*bInBroadcastUpdate=*/true, /*bInSetSequencerTangents=*/true, TransactionText)
297 Если (ToolWidget.IsValid())
299   Вызывает ToolWidget->SetTangents(ZeroTangents, InOperation, /*bInSetEaseCurve=*/false, /*bInBroadcastUpdate=*/false, /*bInSetSequencerTangents=*/false)
```

<a id="sym-60993"></a>

## UE::EaseCurveTool::FEaseCurveTool::FlattenOrStraightenTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 303 · function

```
void UE::EaseCurveTool::FEaseCurveTool::FlattenOrStraightenTangents(const EEaseCurveToolOperation InOperation,const bool bInFlattenTangents)
```

AST · строки 303–356

```
305 Объявляет — FText TransactionText;
306 Если (bInFlattenTangents)
308   Выбор ветви — switch (InOperation)
310     Ветка EEaseCurveToolOperation::InOut
311       Записывает в TransactionText значение LOCTEXT("FlattenTangents", "Flatten Tangents")
312       Выходит из ближайшего цикла или switch — break;
313     Ветка EEaseCurveToolOperation::In
314       Записывает в TransactionText значение LOCTEXT("FlattenEndTangents", "Flatten End Tangents")
315       Выходит из ближайшего цикла или switch — break;
316     Ветка EEaseCurveToolOperation::Out
317       Записывает в TransactionText значение LOCTEXT("FlattenStartTangents", "Flatten Start Tangents")
318       Выходит из ближайшего цикла или switch — break;
321 Иначе
323   Выбор ветви — switch (InOperation)
325     Ветка EEaseCurveToolOperation::InOut
326       Записывает в TransactionText значение LOCTEXT("StraightenTangents", "Straighten Tangents")
327       Выходит из ближайшего цикла или switch — break;
328     Ветка EEaseCurveToolOperation::In
329       Записывает в TransactionText значение LOCTEXT("StraightenEndTangents", "Straighten End Tangents")
330       Выходит из ближайшего цикла или switch — break;
331     Ветка EEaseCurveToolOperation::Out
332       Записывает в TransactionText значение LOCTEXT("StraightenStartTangents", "Straighten Start Tangents")
333       Выходит из ближайшего цикла или switch — break;
336 Объявляет — const FScopedTransaction Transaction(TransactionText);
337 Вызывает EaseCurve->ModifyOwner()
339 Если (InOperation == EEaseCurveToolOperation::Out || InOperation == EEaseCurveToolOperation::InOut)
341   Вызывает EaseCurve->FlattenOrStraightenTangents(EaseCurve->GetStartKeyHandle(), bInFlattenTangents)
343 Если (InOperation == EEaseCurveToolOperation::In || InOperation == EEaseCurveToolOperation::InOut)
345   Вызывает EaseCurve->FlattenOrStraightenTangents(EaseCurve->GetEndKeyHandle(), bInFlattenTangents)
348 Объявляет — const FEaseCurveTangents NewTangents = EaseCurve->GetTangents();
349 Вызывает SetEaseCurveTangents(NewTangents, InOperation, /*bInBroadcastUpdate=*/true, /*bInSetSequencerTangents=*/true, TransactionText)
352 Если (ToolWidget.IsValid())
354   Вызывает ToolWidget->SetTangents(NewTangents, InOperation, /*bInSetEaseCurve=*/false, /*bInBroadcastUpdate=*/false, /*bInSetSequencerTangents=*/false)
```

<a id="sym-60994"></a>

## UE::EaseCurveTool::FEaseCurveTool::CanApplyQuickEaseToSequencerKeySelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 358 · function

```
bool UE::EaseCurveTool::FEaseCurveTool::CanApplyQuickEaseToSequencerKeySelections() const
```

AST · строки 358–362

```
360 Объявляет — FEaseCurveTangents Tangents;
361 Возвращает FEaseCurveTangents::FromString(ToolSettings->GetQuickEaseTangents(), Tangents)
```

<a id="sym-60995"></a>

## UE::EaseCurveTool::FEaseCurveTool::ApplyQuickEaseToSequencerKeySelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 364 · function

```
void UE::EaseCurveTool::FEaseCurveTool::ApplyQuickEaseToSequencerKeySelections(const EEaseCurveToolOperation InOperation)
```

AST · строки 364–399

```
366 Объявляет — FEaseCurveTangents Tangents;
367 Если (!FEaseCurveTangents::FromString(ToolSettings->GetQuickEaseTangents(), Tangents))
369   Вызывает UE_LOGF(LogTemp, Warning, "Ease curve tool failed to apply quick ease tangents: " "Could not parse configured quick ease tangent string.")
371   Завершает вызов без значения
374 Вызывает SetEaseCurveTangents(Tangents, InOperation, /*bInBroadcastUpdate=*/true, /*bInSetSequencerTangents=*/true)
377 Если (ToolWidget.IsValid())
379   Вызывает ToolWidget->SetTangents(Tangents, InOperation, /*bInSetEaseCurve=*/false, /*bInBroadcastUpdate=*/false, /*bInSetSequencerTangents=*/false)
382 Если (FEngineAnalytics::IsAvailable())
384   Объявляет — FString ParamValue;
385   Выбор ветви — switch (InOperation)
387     Ветка EEaseCurveToolOperation::InOut
388       Записывает в ParamValue значение TEXT("InOut")
389       Выходит из ближайшего цикла или switch — break;
390     Ветка EEaseCurveToolOperation::In
391       Записывает в ParamValue значение TEXT("In")
392       Выходит из ближайшего цикла или switch — break;
393     Ветка EEaseCurveToolOperation::Out
394       Записывает в ParamValue значение TEXT("Out")
395       Выходит из ближайшего цикла или switch — break;
397   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.EaseCurveTool"), TEXT("QuickEase"), ParamValue)
```

<a id="sym-60996"></a>

## UE::EaseCurveTool::FEaseCurveTool::SetSequencerKeySelectionTangents

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 401 · function

```
void UE::EaseCurveTool::FEaseCurveTool::SetSequencerKeySelectionTangents(const FEaseCurveTangents & InTangents,const EEaseCurveToolOperation InOperation)
```

AST · строки 401–411

```
403 Записывает в KeyCache значение FEaseCurveKeySelection(SequencerWeak.Pin())
405 Если (KeyCache.GetTotalSelectedKeys() == 0)
407   Завершает вызов без значения
410 Вызывает KeyCache.SetTangents(InTangents, InOperation, GetDisplayRate(), GetTickResolution(), ToolSettings->GetAutoFlipTangents())
```

<a id="sym-60997"></a>

## UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeySelections

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 413 · function

```
void UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeySelections()
```

AST · строки 413–425

```
415 Записывает в bRefreshForKeySelectionChange значение false
417 Объявляет — const TSharedPtr<ISequencer> Sequencer = SequencerWeak.Pin();
418 Если (!Sequencer.IsValid() || !IsValid(EaseCurve))
420   Завершает вызов без значения
423 Записывает в KeyCache значение FEaseCurveKeySelection(Sequencer)
424 Вызывает UpdateEaseCurveFromKeyCache()
```

<a id="sym-60998"></a>

## UE::EaseCurveTool::FEaseCurveTool::GetAverageTangentsFromKeyCache

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 427 · function

```
FEaseCurveTangents UE::EaseCurveTool::FEaseCurveTool::GetAverageTangentsFromKeyCache()
```

AST · строки 427–431

```
429 Возвращает KeyCache.AverageTangents(GetDisplayRate() , GetTickResolution(), ToolSettings->GetAutoFlipTangents())
```

<a id="sym-60999"></a>

## UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeyCache

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 433 · function

```
void UE::EaseCurveTool::FEaseCurveTool::UpdateEaseCurveFromKeyCache()
```

AST · строки 433–446

```
435 Объявляет — const FEaseCurveTangents AverageTangents = GetAverageTangentsFromKeyCache();
437 Вызывает SetEaseCurveTangents(AverageTangents, EEaseCurveToolOperation::InOut , /*bInBroadcastUpdate=*/true, /*bInSetSequencerTangents=*/false)
441 Если (ToolWidget.IsValid())
443   Вызывает ToolWidget->SetTangents(AverageTangents, EEaseCurveToolOperation::InOut , /*bInSetEaseCurve=*/false, /*bInBroadcastUpdate=*/false, /*bInSetSequencerTangents*/false)
```

<a id="sym-61000"></a>

## UE::EaseCurveTool::FEaseCurveTool::CreateCurveAsset

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/Private/EaseCurveTool.cpp, строка 448 · function

```
UCurveBase * UE::EaseCurveTool::FEaseCurveTool::CreateCurveAsset() const
```

AST · строки 448–510

```
450 Объявляет — FAssetToolsModule* const AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>(TEXT("AssetTools"));
451 Если (!AssetToolsModule)
453   Возвращает nullptr
456 Объявляет — FString OutNewPackageName;
457 Объявляет — FString OutNewAssetName;
458 Вызывает AssetToolsModule->Get().CreateUniqueAssetName(TEXT("/Game/NewCurve"), TEXT(""), OutNewPackageName, OutNewAssetName)
460 Объявляет — const TSharedRef<SDlgPickAssetPath> NewAssetDialog = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateExternalCurve", "Create External Curve")) .DefaultAssetPath(FText::FromString(OutNewPackageName));
465 Если (NewAssetDialog->ShowModal() != EAppReturnType::Cancel)
467   Объявляет — const FString PackageName = NewAssetDialog->GetFullAssetPath().ToString();
468   Объявляет — const FName AssetName = FName(*NewAssetDialog->GetAssetName().ToString());
470   Объявляет — UPackage* const Package = CreatePackage(*PackageName);
473   Объявляет — UObject* NewCurveObject = nullptr;
475   Если (UCurveFactory* const CurveFactory = Cast<UCurveFactory>(NewObject<UFactory>(GetTransientPackage(), UCurveFactory::StaticClass())))
477     Записывает в CurveFactory->CurveClass значение UCurveFloat::StaticClass()
478     Записывает в NewCurveObject значение CurveFactory->FactoryCreateNew(CurveFactory->GetSupportedClass(), Package, AssetName, RF_Public | RF_Standalone, nullptr, GWarn)
481   Если (NewCurveObject)
483     Объявляет — UCurveBase* AssetCurve = nullptr;
486     Объявляет — UCurveFloat* const DestCurve = CastChecked<UCurveFloat>(NewCurveObject);
487     Если (EaseCurve && DestCurve)
489       Записывает в DestCurve->bIsEventCurve значение false
491       Записывает в AssetCurve значение DestCurve
493       Цикл — for (auto It(EaseCurve->FloatCurve.GetKeyIterator()); It; ++It)
495         Объявляет — const FRichCurveKey& Key = *It;
496         Объявляет — const FKeyHandle KeyHandle = DestCurve->FloatCurve.AddKey(Key.Time, Key.Value);
497         Записывает в DestCurve->FloatCurve.GetKey(KeyHandle) значение Key
501     Вызывает FAssetRegistryModule::AssetCreated(NewCurveObject)
503     Вызывает Package->GetOutermost()->MarkPackageDirty()
505     Возвращает AssetCurve
509 Возвращает nullptr
```

