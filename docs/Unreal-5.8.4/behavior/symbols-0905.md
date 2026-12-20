# Записи 904001–905000

[По модулям](README.md) · [Предыдущий том](symbols-0904.md) · [Следующий том](symbols-0906.md)

<a id="sym-904001"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::CompileExitTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConduitCompiler.cpp, строка 66 · function

```
void UE::SceneState::Editor::FStateMachineConduitCompiler::CompileExitTransitions()
```

AST · строки 66–78

```
68 Объявляет — const FStateMachineTransitionCompiler::FCompileParams CompileParams { .Context = Params.Context, .Node = Params.ConduitNode, .StateNodeIndexMap = Params.StateNodeIndexMap, .ConduitNodeIndexMap = Params.ConduitNodeIndexMap, };
76 Объявляет — FStateMachineTransitionCompiler TransitionCompiler(CompileParams);
77 Вызывает TransitionCompiler.Compile(Result.TransitionCompileResult)
```

<a id="sym-904002"></a>

## UE::SceneState::Editor::Private::IsTaskConnection

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 17 · function

```
bool UE::SceneState::Editor::Private::IsTaskConnection(UEdGraphPin * InOutputPin,UEdGraphPin * InInputPin)
```

AST · строки 17–23

```
19 Объявляет — UEdGraphNode* SourceNode = InInputPin ? InInputPin->GetOwningNodeUnchecked() : nullptr;
20 Объявляет — UEdGraphNode* TargetNode = InOutputPin ? InOutputPin->GetOwningNodeUnchecked() : nullptr;
22 Возвращает Cast<USceneStateMachineTaskNode>(SourceNode) || Cast<USceneStateMachineTaskNode>(TargetNode)
```

<a id="sym-904003"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 27 · function

```
UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 27–30

```
28 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
29 Пустое тело функции.
```

<a id="sym-904004"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineWiringStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 32 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * InOutputPin,UEdGraphPin * InInputPin,FConnectionParams & InOutParams)
```

AST · строки 32–83

```
34 Записывает в InOutParams.bUserFlag2 значение true
35 Записывает в InOutParams.AssociatedPin1 значение InOutputPin
36 Записывает в InOutParams.AssociatedPin2 значение InInputPin
38 Если (HoveredPins.Num() > 0)
40   Вызывает ApplyHoverDeemphasis(InOutputPin, InInputPin, InOutParams.WireThickness, InOutParams.WireColor)
44 Если (Private::IsTaskConnection(InOutputPin, InInputPin))
46   Записывает в InOutParams.WireThickness значение 1.5f
47   Записывает в InOutParams.WireColor значение FStateMachineEditorStyle::Get().GetColor("WireColor.Task")
50 Иначе
52   Записывает в InOutParams.WireThickness значение 2.f
53   Записывает в InOutParams.WireColor значение FStateMachineEditorStyle::Get().GetColor("WireColor.Transition")
57 Перебор — for (const FRelinkConnection& Connection : RelinkConnections)
59   Если (!InInputPin || !InOutputPin)
61     Переходит к следующей итерации — continue;
64   Объявляет — const FGraphPinHandle SourcePinHandle(Connection.SourcePin);
65   Объявляет — const FGraphPinHandle TargetPinHandle(Connection.TargetPin);
68   Если (InOutputPin->GetOwningNode()->NodeGuid == SourcePinHandle.NodeGuid)
71     Если (USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(InInputPin->GetOwningNode()))
73       Если (UEdGraphPin* TransitionOutputPin = TransitionNode->GetOutputPin())
75         Если (TargetPinHandle.NodeGuid == TransitionOutputPin->GetOwningNode()->NodeGuid)
77           Обновляет InOutParams.WireColor.A операцией *= с 0.2f
```

<a id="sym-904005"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::Draw

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 85 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & InArrangedNodes)
```

AST · строки 85–99

```
87 Объявляет — const int32 ArrangeNodeCount = InArrangedNodes.Num();
90 Вызывает NodeWidgetMap.Empty(ArrangeNodeCount)
92 Цикл — for (int32 NodeIndex = 0; NodeIndex < ArrangeNodeCount; ++NodeIndex)
94   Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(InArrangedNodes[NodeIndex].Widget);
95   Вызывает NodeWidgetMap.Add(ChildNode->GetNodeObj(), NodeIndex)
98 Вызывает FConnectionDrawingPolicy::Draw(InPinGeometries, InArrangedNodes)
```

<a id="sym-904006"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 101 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & InArrangedNodes,TSharedRef<SWidget> & InOutputPinWidget,UEdGraphPin * InOutputPin,UEdGraphPin * InInputPin,FArrangedWidget * & OutStartWidgetGeometry,FArrangedWidget * & OutEndWidgetGeometry)
```

AST · строки 101–156

```
108 Если (USceneStateMachineEntryNode* const EntryNode = Cast<USceneStateMachineEntryNode>(InOutputPin->GetOwningNode()))
110   Записывает в OutStartWidgetGeometry значение PinGeometries->Find(InOutputPinWidget)
112   Объявляет — USceneStateMachineNode* const Node = CastChecked<USceneStateMachineNode>(InInputPin->GetOwningNode());
113   Объявляет — const int32 NodeIndex = NodeWidgetMap.FindChecked(Node);
115   Записывает в OutEndWidgetGeometry значение &(InArrangedNodes[NodeIndex])
117 Иначе
117   Если (USceneStateMachineExitNode* const ExitNode = Cast<USceneStateMachineExitNode>(InInputPin->GetOwningNode()))
119     Записывает в OutStartWidgetGeometry значение PinGeometries->Find(InOutputPinWidget)
121     Объявляет — USceneStateMachineNode* const Node = CastChecked<USceneStateMachineNode>(InOutputPin->GetOwningNode());
122     Объявляет — const int32 NodeIndex = NodeWidgetMap.FindChecked(Node);
124     Записывает в OutEndWidgetGeometry значение &(InArrangedNodes[NodeIndex])
126   Иначе
126     Если (USceneStateMachineTransitionNode* const TransitionNode = Cast<USceneStateMachineTransitionNode>(InInputPin->GetOwningNode()))
128       Объявляет — USceneStateMachineNode* const SourceState = TransitionNode->GetSourceNode();
129       Объявляет — USceneStateMachineNode* const TargetState = TransitionNode->GetTargetNode();
131       Если (SourceState && TargetState)
133         Объявляет — const int32* SourceStateIndex = NodeWidgetMap.Find(SourceState);
134         Объявляет — const int32* TargetStateIndex = NodeWidgetMap.Find(TargetState);
135         Если (SourceStateIndex && TargetStateIndex)
137           Записывает в OutStartWidgetGeometry значение &(InArrangedNodes[*SourceStateIndex])
138           Записывает в OutEndWidgetGeometry значение &(InArrangedNodes[*TargetStateIndex])
142     Иначе
144       Объявляет — USceneStateMachineNode* SourceNode = Cast<USceneStateMachineNode>(InOutputPin->GetOwningNode());
145       Объявляет — USceneStateMachineNode* TargetNode = Cast<USceneStateMachineNode>(InInputPin->GetOwningNode());
147       Объявляет — const int32* SourceNodeIndex = NodeWidgetMap.Find(SourceNode);
148       Объявляет — const int32* TargetNodeIndex = NodeWidgetMap.Find(TargetNode);
150       Если (SourceNodeIndex && TargetNodeIndex)
152         Записывает в OutStartWidgetGeometry значение &(InArrangedNodes[*SourceNodeIndex])
153         Записывает в OutEndWidgetGeometry значение &(InArrangedNodes[*TargetNodeIndex])
```

<a id="sym-904007"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 158 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & InStartGeometry,const FGeometry & InEndGeometry,const FConnectionParams & InParams)
```

AST · строки 158–179

```
161 Объявляет — const FVector2f StartCenter = FGeometryHelper::CenterOf(InStartGeometry);
162 Объявляет — const FVector2f EndCenter = FGeometryHelper::CenterOf(InEndGeometry);
164 Объявляет — const FVector2f SeedPoint = (StartCenter + EndCenter) * 0.5f;
167 Объявляет — const FVector2f StartAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(InStartGeometry, SeedPoint);
168 Объявляет — const FVector2f EndAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(InEndGeometry, SeedPoint);
170 Объявляет — const float LineSeparationAmount = 4.f;
172 Объявляет — const FVector2f DeltaPosition = EndAnchorPoint - StartAnchorPoint;
173 Объявляет — const FVector2f DeltaNormal = FVector2f(DeltaPosition.Y, -DeltaPosition.X).GetSafeNormal();
176 Объявляет — const FVector2f DirectionBias = DeltaNormal * LineSeparationAmount;
178 Вызывает DrawSplineWithArrow(StartAnchorPoint + DirectionBias, EndAnchorPoint + DirectionBias, InParams)
```

<a id="sym-904008"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 181 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & InStartPoint,const FVector2f & InEndPoint,const FConnectionParams & InParams)
```

Передаёт управление DrawArrowLine с аргументами InStartPoint, InEndPoint, InParams. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает DrawArrowLine(InStartPoint, InEndPoint, InParams)
```

<a id="sym-904009"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawPreviewConnector

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 186 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & InPinGeometry,const FVector2f & InStartPoint,const FVector2f & InEndPoint,UEdGraphPin * InPin)
```

AST · строки 186–194

```
188 Объявляет — FConnectionParams Params;
189 Вызывает DetermineWiringStyle(InPin, nullptr, Params)
192 Записывает в Params.bUserFlag2 значение false
193 Вызывает DrawSplineWithArrow(FGeometryHelper::FindClosestPointOnGeom(InPinGeometry, InEndPoint), InEndPoint, Params)
```

<a id="sym-904010"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::ComputeSplineTangent

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 196 · function

```
FVector2f UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & InStart,const FVector2f & InEnd) const
```

AST · строки 196–199

```
198 Возвращает (InEnd - InStart).GetSafeNormal()
```

<a id="sym-904011"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawArrowLine

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 201 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawArrowLine(const FVector2f & InStartPoint,const FVector2f & InEndPoint,const FConnectionParams & InParams)
```

AST · строки 201–273

```
203 Объявляет — const bool bIsTaskConnection = Private::IsTaskConnection(InParams.AssociatedPin1, InParams.AssociatedPin2);
205 Объявляет — const float ArrowScale = bIsTaskConnection ? 0.75f : 1.0f;
206 Объявляет — const FVector2f ScaledArrowRadius = ArrowRadius * ArrowScale;
207 Объявляет — const FVector2f DeltaPosition = InEndPoint - InStartPoint;
208 Объявляет — const FVector2f UnitDelta = DeltaPosition.GetSafeNormal();
209 Объявляет — const FVector2f EndPoint = InEndPoint - (ScaledArrowRadius.X * UnitDelta);
210 Объявляет — const FVector2f ArrowPosition = EndPoint - ScaledArrowRadius;
211 Объявляет — FLinearColor ArrowHeadColor = InParams.WireColor;
214 Вызывает DrawConnection(WireLayerID, InStartPoint, EndPoint, InParams)
217 Объявляет — const FVector2f ClosestPoint = FMath::ClosestPointOnSegment2D(AbsoluteMousePosition, InStartPoint, EndPoint);
219 Объявляет — constexpr double RelinkHandleHoverRadius = 20.0;
221 Если ((ClosestPoint - AbsoluteMousePosition).Length() < RelinkHandleHoverRadius)
223   Объявляет — const double RelinkHoverRadiusSq = FMath::Square(RelinkHandleHoverRadius);
224   Объявляет — const double StartMouseSizeSq = FVector2f(InStartPoint - AbsoluteMousePosition).SizeSquared();
225   Объявляет — const double EndMouseSizeSq = FVector2f(EndPoint - AbsoluteMousePosition).SizeSquared();
227   Если (EndMouseSizeSq < RelinkHoverRadiusSq)
230     Объявляет — const double SquaredDistToPin1 = InParams.AssociatedPin1 ? StartMouseSizeSq : TNumericLimits<double>::Max();
231     Объявляет — const double SquaredDistToPin2 = InParams.AssociatedPin2 ? EndMouseSizeSq : TNumericLimits<double>::Max();
233     Записывает в SplineOverlapResult значение FGraphSplineOverlapResult(InParams.AssociatedPin1, InParams.AssociatedPin2, SquaredDistToPin2, SquaredDistToPin1, SquaredDistToPin2, true)
237   Если (RelinkConnections.IsEmpty() && InParams.bUserFlag2)
239     Если (EndMouseSizeSq < RelinkHoverRadiusSq)
242       Объявляет — const FSlateRoundedBoxBrush RoundedBoxBrush = FSlateRoundedBoxBrush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 9.0f, FStyleColors::AccentOrange, 100.0f);
244       Вызывает FSlateDrawElement::MakeBox(DrawElementsList , ArrowLayerID - 1 // Draw behind the arrow , FPaintGeometry(ArrowPosition, BubbleImage->ImageSize * ZoomFactor * ArrowScale, ZoomFactor) , &RoundedBoxBrush)
249       Записывает в ArrowHeadColor значение FLinearColor::Black
251     Иначе
254       Объявляет — const FVector2f CircleCenter = EndPoint - UnitDelta * 2.0;
255       Вызывает DrawCircle(CircleCenter, /*Radius*/10.f * ArrowScale, InParams.WireColor, /*Segments*/16)
260 Объявляет — const double ArrowAngle = FMath::Atan2(DeltaPosition.Y, DeltaPosition.X);
263 Вызывает FSlateDrawElement::MakeRotatedBox(DrawElementsList , ArrowLayerID , FPaintGeometry(ArrowPosition, ScaledArrowRadius * 2.0, ZoomFactor) , ArrowImage , ESlateDrawEffect::None , ArrowAngle , TOptional<FVector2f>() , FSlateDrawElement::RelativeToElement , ArrowHeadColor )
```

<a id="sym-904012"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawCircle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.cpp, строка 275 · function

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawCircle(const FVector2f & InCenter,float InRadius,const FLinearColor & InColor,int32 InSegments)
```

AST · строки 275–296

```
277 Вызывает check(InSegments > 0)
278 Объявляет — const float SegmentWeight = 1.f / static_cast<float>(InSegments);
280 Объявляет — TArray<FVector2f> Points;
281 Вызывает Points.Reserve(InSegments + 1)
283 Цикл — for (int32 Index = 0; Index <= InSegments; ++Index)
285   Объявляет — const float Angle = Index * SegmentWeight * TWO_PI;
286   Вызывает Points.Emplace(FMath::Cos(Angle) * InRadius, FMath::Sin(Angle) * InRadius)
289 Вызывает FSlateDrawElement::MakeLines(DrawElementsList , ArrowLayerID + 1 , FPaintGeometry(InCenter, FVector2f(InRadius, InRadius) * ZoomFactor, ZoomFactor) , Points , ESlateDrawEffect::None , InColor )
```

<a id="sym-904013"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 13 · prototype

```
UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

[Разбор связанной реализации](symbols-0905.md#sym-904003)

<a id="sym-904014"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineWiringStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 21 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * InOutputPin,UEdGraphPin * InInputPin,FConnectionParams & InOutParams)
```

[Разбор связанной реализации](symbols-0905.md#sym-904004)

Комментарий исходника

```
~ Begin FConnectionDrawingPolicy
```

<a id="sym-904015"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::Draw

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 22 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & InArrangedNodes)
```

[Разбор связанной реализации](symbols-0905.md#sym-904005)

<a id="sym-904016"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 23 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & InArrangedNodes,TSharedRef<SWidget> & InOutputPinWidget,UEdGraphPin * InOutputPin,UEdGraphPin * InInputPin,FArrangedWidget * & OutStartWidgetGeometry,FArrangedWidget * & OutEndWidgetGeometry)
```

[Разбор связанной реализации](symbols-0905.md#sym-904006)

<a id="sym-904017"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 24 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & InStartGeometry,const FGeometry & InEndGeometry,const FConnectionParams & InParams)
```

[Разбор связанной реализации](symbols-0905.md#sym-904007)

<a id="sym-904018"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 25 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & InStartPoint,const FVector2f & InEndPoint,const FConnectionParams & InParams)
```

[Разбор связанной реализации](symbols-0905.md#sym-904008)

<a id="sym-904019"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawPreviewConnector

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 26 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & InPinGeometry,const FVector2f & InStartPoint,const FVector2f & InEndPoint,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0905.md#sym-904009)

<a id="sym-904020"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::ComputeSplineTangent

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 27 · prototype

```
FVector2f UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & InStart,const FVector2f & InEnd) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904010)

<a id="sym-904021"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawArrowLine

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 30 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawArrowLine(const FVector2f & InStartPoint,const FVector2f & InEndPoint,const FConnectionParams & InParams)
```

[Разбор связанной реализации](symbols-0905.md#sym-904011)

<a id="sym-904022"></a>

## UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawCircle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineConnectionDrawingPolicy.h, строка 32 · prototype

```
void UE::SceneState::Editor::FStateMachineConnectionDrawingPolicy::DrawCircle(const FVector2f & InCenter,float InRadius,const FLinearColor & InColor,int32 InSegments)
```

[Разбор связанной реализации](symbols-0905.md#sym-904012)

<a id="sym-904023"></a>

## UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::CreateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.cpp, строка 14 · function

```
TSharedPtr<SGraphNode> UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

AST · строки 14–27

```
16 Если (!InNode)
18   Возвращает nullptr
21 Если (const TFunction<TSharedPtr<SGraphNode>(UEdGraphNode*)>* NodeFactory = NodeFactories.Find(InNode->GetClass()))
23   Возвращает (*NodeFactory)(InNode)
26 Возвращает nullptr
```

<a id="sym-904024"></a>

## UE::SceneState::Editor::FStateMachineEdGraphPinFactory::CreatePin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.cpp, строка 29 · function

```
TSharedPtr<SGraphPin> UE::SceneState::Editor::FStateMachineEdGraphPinFactory::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 29–48

```
31 Вызывает check(InPin)
33 Объявляет — const USceneStateMachineNode* const Node = Cast<USceneStateMachineNode>(InPin->GetOwningNodeUnchecked());
34 Если (!Node)
36   Возвращает nullptr
39 Выбор ветви — switch (Node->GetNodeType())
41   Ветка Graph::EStateMachineNodeType::Entry
42   Ветка Graph::EStateMachineNodeType::Exit
44     Возвращает SNew(SStateMachineEntryPin, InPin)
47 Возвращает SNew(SStateMachineOutputPin, InPin)
```

<a id="sym-904025"></a>

## UE::SceneState::Editor::FStateMachineEdGraphPinConnectionFactory::CreateConnectionPolicy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.cpp, строка 50 · function

```
FConnectionDrawingPolicy * UE::SceneState::Editor::FStateMachineEdGraphPinConnectionFactory::CreateConnectionPolicy(const UEdGraphSchema * InSchema,int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraph) const
```

AST · строки 50–63

```
58 Если (InSchema && InSchema->IsA<USceneStateMachineGraphSchema>())
60   Возвращает new FStateMachineConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
62 Возвращает nullptr
```

<a id="sym-904026"></a>

## UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::CreateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.h, строка 14 · prototype

```
TSharedPtr<SGraphNode> UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904023)

Комментарий исходника

```
~ Begin FGraphPanelNodeFactory
```

<a id="sym-904027"></a>

## UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::RegisterDefaultNodeFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.h, строка 18 · function

```
void UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::RegisterDefaultNodeFactory()
```

AST · строки 18–25

```
20 Вызывает NodeFactories.Add(InNodeType::StaticClass(), [](UEdGraphNode* InNode)->TSharedPtr<SGraphNode> { return SNew(InGraphNodeType, CastChecked<InNodeType>(InNode)); })
```

<a id="sym-904028"></a>

## UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::RegisterDefaultNodeFactory::__anon11e32a420102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.h, строка 22 · function

```
TSharedPtr<SGraphNode> UE::SceneState::Editor::FStateMachineEdGraphNodeFactory::RegisterDefaultNodeFactory::__anon11e32a420102(UEdGraphNode* InNode)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает SNew(InGraphNodeType, CastChecked<InNodeType>(InNode))
```

<a id="sym-904029"></a>

## UE::SceneState::Editor::FStateMachineEdGraphPinFactory::CreatePin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.h, строка 34 · prototype

```
TSharedPtr<SGraphPin> UE::SceneState::Editor::FStateMachineEdGraphPinFactory::CreatePin(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904024)

Комментарий исходника

```
~ Begin FGraphPanelPinFactory
```

<a id="sym-904030"></a>

## UE::SceneState::Editor::FStateMachineEdGraphPinConnectionFactory::CreateConnectionPolicy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEdGraphFactory.h, строка 41 · prototype

```
FConnectionDrawingPolicy * UE::SceneState::Editor::FStateMachineEdGraphPinConnectionFactory::CreateConnectionPolicy(const UEdGraphSchema * InSchema,int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904025)

Комментарий исходника

```
~ Begin FGraphPanelPinConnectionFactory
```

<a id="sym-904031"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.cpp, строка 27 · function

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::StartupModule()
```

AST · строки 27–31

```
29 Вызывает FStateMachineEditorStyle::Get()
30 Вызывает RegisterGraphFactories()
```

<a id="sym-904032"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.cpp, строка 33 · function

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::ShutdownModule()
```

Передаёт управление UnregisterGraphFactories без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает UnregisterGraphFactories()
```

<a id="sym-904033"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::RegisterGraphFactories

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.cpp, строка 38 · function

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::RegisterGraphFactories()
```

AST · строки 38–55

```
40 Записывает в NodeFactory значение MakeShared<FStateMachineEdGraphNodeFactory>()
41 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(NodeFactory)
43 Записывает в PinFactory значение MakeShared<FStateMachineEdGraphPinFactory>()
44 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(PinFactory)
46 Записывает в PinConnectionFactory значение MakeShared<FStateMachineEdGraphPinConnectionFactory>()
47 Вызывает FEdGraphUtilities::RegisterVisualPinConnectionFactory(PinConnectionFactory)
49 Вызывает NodeFactory->RegisterDefaultNodeFactory<USceneStateMachineStateNode, SStateMachineStateNode>()
50 Вызывает NodeFactory->RegisterDefaultNodeFactory<USceneStateMachineEntryNode, SStateMachineEntryNode>()
51 Вызывает NodeFactory->RegisterDefaultNodeFactory<USceneStateMachineExitNode, SStateMachineExitNode>()
52 Вызывает NodeFactory->RegisterDefaultNodeFactory<USceneStateMachineTransitionNode, SStateMachineTransitionNode>()
53 Вызывает NodeFactory->RegisterDefaultNodeFactory<USceneStateMachineTaskNode, SStateMachineTaskNode>()
54 Вызывает NodeFactory->RegisterDefaultNodeFactory<USceneStateMachineConduitNode, SStateMachineConduitNode>()
```

<a id="sym-904034"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::UnregisterGraphFactories

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.cpp, строка 57 · function

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::UnregisterGraphFactories()
```

AST · строки 57–67

```
59 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(NodeFactory)
60 Вызывает NodeFactory.Reset()
62 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(PinFactory)
63 Вызывает PinFactory.Reset()
65 Вызывает FEdGraphUtilities::UnregisterVisualPinConnectionFactory(PinConnectionFactory)
66 Вызывает PinConnectionFactory.Reset()
```

<a id="sym-904035"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::StartupModule

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.h, строка 21 · prototype

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0905.md#sym-904031)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-904036"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.h, строка 22 · prototype

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0905.md#sym-904032)

<a id="sym-904037"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::RegisterGraphFactories

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.h, строка 25 · prototype

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::RegisterGraphFactories()
```

[Разбор связанной реализации](symbols-0905.md#sym-904033)

<a id="sym-904038"></a>

## UE::SceneState::Editor::FStateStateMachineEditorModule::UnregisterGraphFactories

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorModule.h, строка 26 · prototype

```
void UE::SceneState::Editor::FStateStateMachineEditorModule::UnregisterGraphFactories()
```

[Разбор связанной реализации](symbols-0905.md#sym-904034)

<a id="sym-904039"></a>

## UE::SceneState::Editor::FStateMachineEditorStyle::FStateMachineEditorStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorStyle.cpp, строка 15 · function

```
UE::SceneState::Editor::FStateMachineEditorStyle::FStateMachineEditorStyle()
```

AST · строки 15–54

```
16 Инициализирует — : FSlateStyleSet(TEXT("SceneStateMachineEditor")) , DefaultNumberFormat(FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2))
21 Записывает в ParentStyleName значение FAppStyle::GetAppStyleSetName()
23 Записывает в ContentRootDir значение IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir()
24 Записывает в CoreContentRootDir значение FPaths::EngineContentDir() / TEXT("Slate")
26 Вызывает RegisterGraphStyles()
28 Вызывает Set("SpillColor.State.Inactive", FLinearColor(0.08f, 0.08f, 0.08f))
29 Вызывает Set("SpillColor.State.Active", FLinearColor(1.f, 0.6f, 0.35f))
30 Вызывает Set("SpillColor.State.Finished", FLinearColor(0.25, 1.f, 0.25f))
31 Вызывает Set("SpillColor.Conduit", FLinearColor(0.38f, 0.45f, 0.21f))
33 Вызывает Set("SpillColor.Task.Inactive", FLinearColor(0.08f, 0.08f, 0.08f))
34 Вызывает Set("SpillColor.Task.Active", FLinearColor(1.f, 0.6f, 0.35f))
35 Вызывает Set("SpillColor.Task.Finished", FLinearColor(0.25, 1.f, 0.25f))
37 Вызывает Set("NodeColor.State", FLinearColor(0.6f, 0.6f, 0.6f))
38 Вызывает Set("NodeColor.Enter", FLinearColor(0.0f, 0.25f, 0.0f))
39 Вызывает Set("NodeColor.Exit", FLinearColor(0.25f, 0.0f, 0.0f))
40 Вызывает Set("NodeColor.Task", FLinearColor(0.08f, 0.08f, 0.3f))
42 Вызывает Set("WireColor.Transition", FLinearColor::White)
43 Вызывает Set("WireColor.Task", FLinearColor(0.3f, 0.3f, 0.3f))
46 Вызывает Set("EntryNode.OuterBorder", new FSlateRoundedBoxBrush(FStyleColors::White, 20.0f))
47 Вызывает Set("EntryNode.InnerBorder", new FSlateRoundedBoxBrush(FStyleColors::White, 10.0f))
48 Вызывает Set("EntryNode.Shadow", new BOX_BRUSH("Graph/EntryNodeShadow", FMargin(26.0f/64.0f)))
49 Вызывает Set("EntryNode.ShadowSelected", new BOX_BRUSH("Graph/EntryNodeShadowSelected", FMargin(26.0f/64.0f)))
50 Вызывает Set("EntryPin.Normal", new FSlateRoundedBoxBrush(FStyleColors::Transparent, 20.0f))
51 Вызывает Set("EntryPin.Hovered", new FSlateRoundedBoxBrush(FStyleColors::White, 20.0f))
53 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-904040"></a>

## UE::SceneState::Editor::FStateMachineEditorStyle::~FStateMachineEditorStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorStyle.cpp, строка 56 · function

```
UE::SceneState::Editor::FStateMachineEditorStyle::~FStateMachineEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-904041"></a>

## UE::SceneState::Editor::FStateMachineEditorStyle::RegisterGraphStyles

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorStyle.cpp, строка 61 · function

```
void UE::SceneState::Editor::FStateMachineEditorStyle::RegisterGraphStyles()
```

AST · строки 61–76

```
63 Объявляет — const FTextBlockStyle GraphTaskNodeTitle = FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Graph.Node.NodeTitle")) .SetFont(DEFAULT_FONT("Regular", FCoreStyle::RegularTextSize)) .SetColorAndOpacity(FLinearColor(0.9f, 0.9f, 0.9f)) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.f));
69 Вызывает Set("Graph.TaskNode.Title", GraphTaskNodeTitle)
71 Вызывает Set("Graph.Node.NodeTitleExtraLines", FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Graph.Node.NodeTitleExtraLines")) .SetFontSize(FCoreStyle::SmallTextSize))
74 Вызывает Set("Graph.TaskNode.TitleInlineEditableText", FInlineEditableTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("Graph.StateNode.NodeTitleInlineEditableText")) .SetTextStyle(GraphTaskNodeTitle))
```

<a id="sym-904042"></a>

## UE::SceneState::Editor::FStateMachineEditorStyle::Get

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorStyle.h, строка 13 · function

```
FStateMachineEditorStyle & UE::SceneState::Editor::FStateMachineEditorStyle::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FStateMachineEditorStyle Instance;
16 Возвращает Instance
```

<a id="sym-904043"></a>

## UE::SceneState::Editor::FStateMachineEditorStyle::GetDefaultNumberFormat

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorStyle.h, строка 19 · function

```
const FNumberFormattingOptions & UE::SceneState::Editor::FStateMachineEditorStyle::GetDefaultNumberFormat() const
```

Границы Ctags · строки 19–22

```
21 Возвращает DefaultNumberFormat
```

<a id="sym-904044"></a>

## UE::SceneState::Editor::FStateMachineEditorStyle::FStateMachineEditorStyle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorStyle.h, строка 25 · prototype

```
UE::SceneState::Editor::FStateMachineEditorStyle::FStateMachineEditorStyle()
```

[Разбор связанной реализации](symbols-0905.md#sym-904039)

<a id="sym-904045"></a>

## UE::SceneState::Editor::FStateMachineEditorStyle::RegisterGraphStyles

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineEditorStyle.h, строка 29 · prototype

```
void UE::SceneState::Editor::FStateMachineEditorStyle::RegisterGraphStyles()
```

[Разбор связанной реализации](symbols-0905.md#sym-904041)

<a id="sym-904046"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::FStateMachineTaskCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTaskCompiler.cpp, строка 12 · function

```
UE::SceneState::Editor::FStateMachineTaskCompiler::FStateMachineTaskCompiler(UEdGraphPin * InSourceOutputPin,UObject * InOuter)
```

AST · строки 12–17

```
13 Инициализирует — : SourceOutputPin(InSourceOutputPin) , Outer(InOuter)
16 Вызывает check(SourceOutputPin && Outer)
```

<a id="sym-904047"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTaskCompiler.cpp, строка 19 · function

```
void UE::SceneState::Editor::FStateMachineTaskCompiler::Compile(FCompileResult & OutCompileResult)
```

AST · строки 19–42

```
21 Вызывает TaskInfos.Reset()
23 Объявляет — int32 TaskCount = 0;
25 Вызывает GatherTasks(SourceOutputPin)
28 Цикл с условием — while (TaskCount != TaskInfos.Num())
30   Объявляет — const int32 LastTaskCount = TaskCount;
31   Записывает в TaskCount значение TaskInfos.Num()
33   Цикл — for (int32 Index = LastTaskCount; Index < TaskCount; ++Index)
35     Вызывает GatherTasks(TaskInfos[Index].Node->GetOutputPin())
39 Объявляет — FCompileResult CompilationResult;
40 Вызывает CompileTasks(CompilationResult)
41 Записывает в OutCompileResult значение MoveTemp(CompilationResult)
```

<a id="sym-904048"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::GatherTasks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTaskCompiler.cpp, строка 44 · function

```
void UE::SceneState::Editor::FStateMachineTaskCompiler::GatherTasks(UEdGraphPin * InOutputPin)
```

AST · строки 44–102

```
46 Если (!InOutputPin)
48   Завершает вызов без значения
51 Объявляет — TArray<FTaskInfo> NewTaskInfos;
52 Вызывает NewTaskInfos.Reserve(InOutputPin->LinkedTo.Num())
54 Вызывает ProcessedNodes.Reserve(ProcessedNodes.Num() + InOutputPin->LinkedTo.Num())
55 Перебор — for (UEdGraphPin* Link : InOutputPin->LinkedTo)
57   Вызывает check(Link)
58   Объявляет — USceneStateMachineTaskNode* Node = Cast<USceneStateMachineTaskNode>(Link->GetOwningNode());
59   Если (!Node || ProcessedNodes.Contains(Node))
61     Переходит к следующей итерации — continue;
64   Объявляет — FTaskInfo TaskInfo = FStateMachineTaskCompiler::MakeTaskInfo(Node);
65   Если (!TaskInfo.Task.IsValid())
67     Переходит к следующей итерации — continue;
70   Вызывает NewTaskInfos.Emplace(MoveTemp(TaskInfo))
71   Вызывает ProcessedNodes.Add(Node, INDEX_NONE)
75 Вызывает NewTaskInfos.Sort( [](const FTaskInfo& A, const FTaskInfo& B) { // First sort rule by Pos X if (A.Node->NodePosX != B.Node->NodePosX) { return A.Node->NodePosX < B.Node->NodePosX; } // Second sort rule by Pos Y if (A.Node->NodePosY != B.Node->NodePosY) { return A.Node->NodePosY < B.Node->NodePosY; } return false; })
94 Объявляет — const int32 StartingIndex = TaskInfos.Num();
95 Объявляет — int32 CurrentIndex = 0;
96 Перебор — for (const FTaskInfo& TaskInfo : NewTaskInfos)
98   Записывает в ProcessedNodes[TaskInfo.Node] значение StartingIndex + CurrentIndex++
101 Вызывает TaskInfos.Append(MoveTemp(NewTaskInfos))
```

<a id="sym-904049"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::GatherTasks::__anonc5468a980102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTaskCompiler.cpp, строка 77 · function

```
UE::SceneState::Editor::FStateMachineTaskCompiler::GatherTasks::__anonc5468a980102(const FTaskInfo& A, const FTaskInfo& B)
```

Лямбда AST · строки 77–91

```
76 Захват лямбды — []
79 Если (A.Node->NodePosX != B.Node->NodePosX)
81   Возвращает A.Node->NodePosX < B.Node->NodePosX
85 Если (A.Node->NodePosY != B.Node->NodePosY)
87   Возвращает A.Node->NodePosY < B.Node->NodePosY
90 Возвращает false
```

<a id="sym-904050"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::MakeTaskInfo

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTaskCompiler.cpp, строка 104 · function

```
FStateMachineTaskCompiler::FTaskInfo UE::SceneState::Editor::FStateMachineTaskCompiler::MakeTaskInfo(USceneStateMachineTaskNode * InNode)
```

AST · строки 104–126

```
106 Объявляет — FTaskInfo TaskInfo;
107 Записывает в TaskInfo.Node значение InNode
108 Записывает в TaskInfo.Task значение InNode->GetTask()
109 Записывает в TaskInfo.TaskInstance значение InNode->GetTaskInstance()
110 Записывает в TaskInfo.Metadata.TaskId значение InNode->GetTaskId()
112 Объявляет — UEdGraphPin* InputPin = InNode->GetInputPin();
113 Вызывает check(InputPin)
115 Вызывает TaskInfo.Prerequisites.Reserve(InputPin->LinkedTo.Num())
116 Перебор — for (UEdGraphPin* Link : InputPin->LinkedTo)
118   Вызывает check(Link)
119   Если (USceneStateMachineTaskNode* Node = Cast<USceneStateMachineTaskNode>(Link->GetOwningNode()))
121     Вызывает TaskInfo.Prerequisites.Add(Node)
125 Возвращает TaskInfo
```

<a id="sym-904051"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::CompileTasks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTaskCompiler.cpp, строка 128 · function

```
void UE::SceneState::Editor::FStateMachineTaskCompiler::CompileTasks(FCompileResult & OutCompilationResult)
```

AST · строки 128–162

```
130 Вызывает OutCompilationResult.Tasks.Reserve(TaskInfos.Num())
131 Вызывает OutCompilationResult.TaskInstances.Reserve(TaskInfos.Num())
132 Вызывает OutCompilationResult.TaskMetadata.Reserve(TaskInfos.Num())
135 Вызывает OutCompilationResult.TaskPrerequisites.Reserve(Algo::Accumulate(TaskInfos, 0, [](int32 InValue, const FTaskInfo& InTaskInfo) { InValue += InTaskInfo.Prerequisites.Num(); return InValue; }))
142 Перебор — for (const FTaskInfo& TaskInfo : TaskInfos)
144   Объявляет — FSceneStateTask& Task = OutCompilationResult.Tasks.Emplace_GetRef(TaskInfo.Task).GetMutable<FSceneStateTask>();
145   Вызывает OutCompilationResult.TaskInstances.Add(TaskInfo.TaskInstance)
146   Вызывает OutCompilationResult.TaskMetadata.Add(TaskInfo.Metadata)
148   Записывает в Task.PrerequisiteRange.Index значение OutCompilationResult.TaskPrerequisites.Num()
149   Записывает в Task.PrerequisiteRange.Count значение 0
151   Перебор — for (const USceneStateMachineTaskNode* PrerequisiteNode : TaskInfo.Prerequisites)
153     Если (const uint16* PrerequisiteNodeIndex = ProcessedNodes.Find(PrerequisiteNode))
155       Вызывает OutCompilationResult.TaskPrerequisites.Add(*PrerequisiteNodeIndex)
156       Операция — ++Task.PrerequisiteRange.Count
161 Записывает в OutCompilationResult.TaskToIndexMap значение MoveTemp(ProcessedNodes)
```

<a id="sym-904052"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::CompileTasks::__anonc5468a980202

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTaskCompiler.cpp, строка 137 · function

```
UE::SceneState::Editor::FStateMachineTaskCompiler::CompileTasks::__anonc5468a980202(int32 InValue, const FTaskInfo& InTaskInfo)
```

Лямбда AST · строки 137–140

```
136 Захват лямбды — []
138 Обновляет InValue операцией += с InTaskInfo.Prerequisites.Num()
139 Возвращает InValue
```

<a id="sym-904053"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::FStateMachineTransitionCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTransitionCompiler.cpp, строка 13 · function

```
UE::SceneState::Editor::FStateMachineTransitionCompiler::FStateMachineTransitionCompiler(const FCompileParams & InParams)
```

AST · строки 13–17

```
14 Инициализирует — : Params(InParams)
16 Вызывает check(Params.Node)
```

<a id="sym-904054"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTransitionCompiler.cpp, строка 19 · function

```
void UE::SceneState::Editor::FStateMachineTransitionCompiler::Compile(FStateMachineTransitionCompileResult & OutResult)
```

AST · строки 19–38

```
22 Объявляет — TArray<USceneStateMachineTransitionNode*> TransitionNodes = Params.Node->GatherTransitions(/*bSortList*/true);
24 Вызывает Result.Transitions.Reset(TransitionNodes.Num())
25 Вызывает Result.Links.Reset(TransitionNodes.Num())
26 Вызывает Result.Metadata.Reset(TransitionNodes.Num())
27 Вызывает Result.Parameters.Reset(TransitionNodes.Num())
29 Перебор — for (USceneStateMachineTransitionNode* TransitionNode : TransitionNodes)
31   Если (IsNodeValid(TransitionNode))
33     Вызывает CompileTransitionNode(TransitionNode)
37 Записывает в OutResult значение MoveTemp(Result)
```

<a id="sym-904055"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::IsNodeValid

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTransitionCompiler.cpp, строка 40 · function

```
bool UE::SceneState::Editor::FStateMachineTransitionCompiler::IsNodeValid(const USceneStateMachineTransitionNode * InTransitionNode) const
```

AST · строки 40–70

```
43 Если (!ensure(InTransitionNode && InTransitionNode->GetSourceNode() == Params.Node))
45   Возвращает false
49 Объявляет — const USceneStateMachineNode* TargetNode = InTransitionNode->GetTargetNode();
50 Если (!ensure(TargetNode))
52   Возвращает false
56 Выбор ветви — switch (TargetNode->GetNodeType())
58   Ветка Graph::EStateMachineNodeType::State
59     Возвращает Params.StateNodeIndexMap.Contains(TargetNode)
61   Ветка Graph::EStateMachineNodeType::Exit
63     Возвращает true
65   Ветка Graph::EStateMachineNodeType::Conduit
66     Возвращает Params.ConduitNodeIndexMap.Contains(TargetNode)
69 Возвращает false
```

<a id="sym-904056"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::CompileTransitionNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTransitionCompiler.cpp, строка 72 · function

```
void UE::SceneState::Editor::FStateMachineTransitionCompiler::CompileTransitionNode(const USceneStateMachineTransitionNode * InTransitionNode)
```

AST · строки 72–102

```
75 Объявляет — FTransitionGraphCompileResult GraphCompileResult;
76 Записывает в GraphCompileResult.ReturnCode значение ETransitionGraphCompileReturnCode::SkippedAlwaysTrue
79 Если (USceneStateTransitionGraph* TransitionGraph = Cast<USceneStateTransitionGraph>(InTransitionNode->GetBoundGraph()))
81   Записывает в GraphCompileResult значение Params.Context.CompileTransitionGraph(TransitionGraph)
86 Если (GraphCompileResult.ReturnCode == ETransitionGraphCompileReturnCode::Failed || GraphCompileResult.ReturnCode == ETransitionGraphCompileReturnCode::SkippedAlwaysFalse)
88   Завершает вызов без значения
91 Объявляет — FSceneStateTransition& Transition = Result.Transitions.AddDefaulted_GetRef();
92 Записывает в Transition значение BuildTransition(InTransitionNode, GraphCompileResult)
94 Объявляет — FSceneStateTransitionLink& Link = Result.Links.AddDefaulted_GetRef();
95 Записывает в Link.EventName значение GraphCompileResult.EventName
96 Записывает в Link.ResultPropertyName значение GraphCompileResult.ResultPropertyName
98 Объявляет — FSceneStateTransitionMetadata& Metadata = Result.Metadata.AddDefaulted_GetRef();
99 Записывает в Metadata.ParametersId значение InTransitionNode->GetParametersId()
101 Вызывает Result.Parameters.Add(InTransitionNode->GetParameters())
```

<a id="sym-904057"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::BuildTransition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/SceneStateMachineTransitionCompiler.cpp, строка 104 · function

```
FSceneStateTransition UE::SceneState::Editor::FStateMachineTransitionCompiler::BuildTransition(const USceneStateMachineTransitionNode * InTransitionNode,const FTransitionGraphCompileResult & InGraphCompileResult)
```

AST · строки 104–144

```
106 Объявляет — FSceneStateTransition Transition;
110 Если (InGraphCompileResult.ReturnCode == ETransitionGraphCompileReturnCode::SkippedAlwaysTrue)
112   Обновляет Transition.EvaluationFlags операцией |= с ESceneStateTransitionEvaluationFlags::EvaluationEventAlwaysTrue
115 Если (InTransitionNode->ShouldWaitForTasksToFinish())
117   Обновляет Transition.EvaluationFlags операцией |= с ESceneStateTransitionEvaluationFlags::WaitForTasksToFinish
120 Объявляет — const USceneStateMachineNode* TargetNode = InTransitionNode->GetTargetNode();
121 Вызывает check(TargetNode)
123 Выбор ветви — switch (TargetNode->GetNodeType())
125   Ветка Graph::EStateMachineNodeType::State
126     Записывает в Transition.Target.Type значение ESceneStateTransitionTargetType::State
127     Записывает в Transition.Target.Index значение Params.StateNodeIndexMap[TargetNode]
128     Выходит из ближайшего цикла или switch — break;
130   Ветка Graph::EStateMachineNodeType::Exit
131     Записывает в Transition.Target.Type значение ESceneStateTransitionTargetType::Exit
132     Выходит из ближайшего цикла или switch — break;
134   Ветка Graph::EStateMachineNodeType::Conduit
135     Записывает в Transition.Target.Type значение ESceneStateTransitionTargetType::Conduit
136     Записывает в Transition.Target.Index значение Params.ConduitNodeIndexMap[TargetNode]
137     Выходит из ближайшего цикла или switch — break;
139   Ветка default
140     Вызывает checkNoEntry()
143 Возвращает Transition
```

<a id="sym-904058"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.cpp, строка 18 · function

```
void UE::SceneState::Editor::SStateMachineConduitNode::Construct(const FArguments & InArgs,USceneStateMachineConduitNode * InNode)
```

AST · строки 18–23

```
20 Записывает в GraphNode значение InNode
21 Вызывает SetCursor(EMouseCursor::CardinalCross)
22 Вызывает UpdateGraphNode()
```

<a id="sym-904059"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::MakeNodeInnerWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineConduitNode::MakeNodeInnerWidget()
```

AST · строки 25–71

```
27 Объявляет — TSharedRef<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
29 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SAssignNew(ErrorReporting, SErrorText) .BackgroundColor(this, &SStateMachineConduitNode::GetErrorColor) .ToolTipText(this, &SStateMachineConduitNode::GetErrorMsgToolTip) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Graph.ConduitNode.Icon"))) ] + SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f, 5.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FAppStyle::Get(), "Graph.StateNode.NodeTitleInlineEditableText") .Text(NodeTitle, &SNodeTitle::GetHeadTitle) .OnVerifyTextChanged(this, &SStateMachineConduitNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SStateMachineConduitNode::OnNameTextCommited) .IsReadOnly(this, &SStateMachineConduitNode::IsNameReadOnly) .IsSelected(this, &SStateMachineConduitNode::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ NodeTitle ] ]
```

<a id="sym-904060"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.cpp, строка 73 · function

```
void UE::SceneState::Editor::SStateMachineConduitNode::UpdateGraphNode()
```

AST · строки 73–116

```
75 Вызывает Super::UpdateGraphNode()
77 Объявляет — const FLinearColor& SpillColor = FStateMachineEditorStyle::Get().GetColor("SpillColor.Conduit");
79 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .BorderBackgroundColor(SpillColor) .Padding(0) [ SNew(SOverlay) // Pin Area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(RightNodeBox, SVerticalBox) ] // Conduit Name Area + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.ColorSpill")) .BorderBackgroundColor(SpillColor) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ MakeNodeInnerWidget() ] ] ] ]
114 Вызывает ErrorReporting->SetError(ErrorMsg)
115 Вызывает CreatePinWidgets()
```

<a id="sym-904061"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.cpp, строка 118 · function

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineConduitNode::GetComplexTooltip()
```

AST · строки 118–135

```
120 Объявляет — USceneStateMachineConduitNode* Node = CastChecked<USceneStateMachineConduitNode>(GraphNode);
122 Объявляет — UEdGraph* BoundGraph = Node->GetBoundGraph();
123 Если (!BoundGraph)
125   Возвращает nullptr
128 Возвращает SNew(SToolTip) [ // Create the tooltip preview, ensure to disable state overlays to stop PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, BoundGraph) .CornerOverlayText(FText::FromName(Node->GetNodeName())) .ShowGraphStateOverlay(false) ]
```

<a id="sym-904062"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.h, строка 17 · function

```
UE::SceneState::Editor::SStateMachineConduitNode::SLATE_BEGIN_ARGS(SStateMachineConduitNode)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-904063"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.h, строка 18 · prototype

```
UE::SceneState::Editor::SStateMachineConduitNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904064"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::MakeNodeInnerWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineConduitNode::MakeNodeInnerWidget()
```

[Разбор связанной реализации](symbols-0905.md#sym-904059)

<a id="sym-904065"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.h, строка 26 · prototype

```
void UE::SceneState::Editor::SStateMachineConduitNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904060)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-904066"></a>

## UE::SceneState::Editor::SStateMachineConduitNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineConduitNode.h, строка 27 · prototype

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineConduitNode::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-0905.md#sym-904061)

<a id="sym-904067"></a>

## UE::SceneState::Editor::SStateMachineEntryNode::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryNode.cpp, строка 15 · function

```
void UE::SceneState::Editor::SStateMachineEntryNode::Construct(const FArguments & InArgs,USceneStateMachineEntryNode * InNode)
```

AST · строки 15–20

```
17 Записывает в GraphNode значение InNode
18 Вызывает SetCursor(EMouseCursor::CardinalCross)
19 Вызывает UpdateGraphNode()
```

<a id="sym-904068"></a>

## UE::SceneState::Editor::SStateMachineEntryNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryNode.cpp, строка 22 · function

```
void UE::SceneState::Editor::SStateMachineEntryNode::UpdateGraphNode()
```

AST · строки 22–66

```
24 Вызывает Super::UpdateGraphNode()
26 Объявляет — const FStateMachineEditorStyle& Style = FStateMachineEditorStyle::Get();
28 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(Style.GetBrush("EntryNode.OuterBorder")) .BorderBackgroundColor(FLinearColor(0.08f, 0.08f, 0.08f)) .Padding(0) [ SNew(SOverlay) // Pin Area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(RightNodeBox, SVerticalBox) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10.0f) [ SNew(SBorder) .BorderImage(Style.GetBrush("EntryNode.InnerBorder")) .BorderBackgroundColor(Style.GetColor("NodeColor.Enter")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(5, 2) [ SNew(STextBlock) .Font(FAppStyle::GetWidgetStyle<FTextBlockStyle>("Graph.StateNode.NodeTitle").Font) .Text(GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)) ] ] ] ]
65 Вызывает CreatePinWidgets()
```

<a id="sym-904069"></a>

## UE::SceneState::Editor::SStateMachineEntryNode::GetShadowBrush

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryNode.cpp, строка 68 · function

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineEntryNode::GetShadowBrush(bool bInSelected) const
```

AST · строки 68–75

```
70 Объявляет — const FStateMachineEditorStyle& Style = FStateMachineEditorStyle::Get();
72 Возвращает bInSelected ? Style.GetBrush("EntryNode.ShadowSelected") : Style.GetBrush("EntryNode.Shadow")
```

<a id="sym-904070"></a>

## UE::SceneState::Editor::SStateMachineEntryNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryNode.h, строка 17 · function

```
UE::SceneState::Editor::SStateMachineEntryNode::SLATE_BEGIN_ARGS(SStateMachineEntryNode)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-904071"></a>

## UE::SceneState::Editor::SStateMachineEntryNode::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryNode.h, строка 18 · prototype

```
UE::SceneState::Editor::SStateMachineEntryNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904072"></a>

## UE::SceneState::Editor::SStateMachineEntryNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryNode.h, строка 24 · prototype

```
void UE::SceneState::Editor::SStateMachineEntryNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904068)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-904073"></a>

## UE::SceneState::Editor::SStateMachineEntryNode::GetShadowBrush

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryNode.h, строка 25 · prototype

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineEntryNode::GetShadowBrush(bool bInSelected) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904069)

<a id="sym-904074"></a>

## UE::SceneState::Editor::SStateMachineEntryPin::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryPin.cpp, строка 9 · function

```
void UE::SceneState::Editor::SStateMachineEntryPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 9–27

```
11 Вызывает SetCursor(EMouseCursor::Default)
13 Записывает в bShowLabel значение true
15 Записывает в GraphPinObj значение InPin
16 Вызывает check(InPin)
18 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
19 Вызывает check(Schema)
22 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(this, &SStateMachineEntryPin::GetEntryPinBorder) .BorderBackgroundColor(this, &SStateMachineEntryPin::GetPinColor) .OnMouseButtonDown(this, &SStateMachineEntryPin::OnPinMouseDown) .Cursor(this, &SStateMachineEntryPin::GetPinCursor))
```

<a id="sym-904075"></a>

## UE::SceneState::Editor::SStateMachineEntryPin::GetEntryPinBorder

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryPin.cpp, строка 29 · function

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineEntryPin::GetEntryPinBorder() const
```

AST · строки 29–36

```
31 Объявляет — const FStateMachineEditorStyle& Style = FStateMachineEditorStyle::Get();
33 Возвращает IsHovered() ? Style.GetBrush(TEXT("EntryPin.Hovered")) : Style.GetBrush(TEXT("EntryPin.Normal"))
```

<a id="sym-904076"></a>

## UE::SceneState::Editor::SStateMachineEntryPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryPin.h, строка 13 · function

```
UE::SceneState::Editor::SStateMachineEntryPin::SLATE_BEGIN_ARGS(SStateMachineEntryPin)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-904077"></a>

## UE::SceneState::Editor::SStateMachineEntryPin::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryPin.h, строка 14 · prototype

```
UE::SceneState::Editor::SStateMachineEntryPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904078"></a>

## UE::SceneState::Editor::SStateMachineEntryPin::GetEntryPinBorder

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineEntryPin.h, строка 19 · prototype

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineEntryPin::GetEntryPinBorder() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904075)

<a id="sym-904079"></a>

## UE::SceneState::Editor::SStateMachineExitNode::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineExitNode.cpp, строка 15 · function

```
void UE::SceneState::Editor::SStateMachineExitNode::Construct(const FArguments & InArgs,USceneStateMachineExitNode * InNode)
```

AST · строки 15–20

```
17 Записывает в GraphNode значение InNode
18 Вызывает SetCursor(EMouseCursor::CardinalCross)
19 Вызывает UpdateGraphNode()
```

<a id="sym-904080"></a>

## UE::SceneState::Editor::SStateMachineExitNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineExitNode.cpp, строка 22 · function

```
void UE::SceneState::Editor::SStateMachineExitNode::UpdateGraphNode()
```

AST · строки 22–66

```
24 Вызывает Super::UpdateGraphNode()
26 Объявляет — const FStateMachineEditorStyle& Style = FStateMachineEditorStyle::Get();
28 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(Style.GetBrush("EntryNode.OuterBorder")) .BorderBackgroundColor(FLinearColor(0.08f, 0.08f, 0.08f)) .Padding(0) [ SNew(SOverlay) // Pin Area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(LeftNodeBox, SVerticalBox) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10.0f) [ SNew(SBorder) .BorderImage(Style.GetBrush("EntryNode.InnerBorder")) .BorderBackgroundColor(Style.GetColor("NodeColor.Exit")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(5, 2) [ SNew(STextBlock) .Font(FAppStyle::GetWidgetStyle<FTextBlockStyle>("Graph.StateNode.NodeTitle").Font) .Text(GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)) ] ] ] ]
65 Вызывает CreatePinWidgets()
```

<a id="sym-904081"></a>

## UE::SceneState::Editor::SStateMachineExitNode::GetShadowBrush

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineExitNode.cpp, строка 68 · function

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineExitNode::GetShadowBrush(bool bInSelected) const
```

AST · строки 68–75

```
70 Объявляет — const FStateMachineEditorStyle& Style = FStateMachineEditorStyle::Get();
72 Возвращает bInSelected ? Style.GetBrush("EntryNode.ShadowSelected") : Style.GetBrush("EntryNode.Shadow")
```

<a id="sym-904082"></a>

## UE::SceneState::Editor::SStateMachineExitNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineExitNode.h, строка 17 · function

```
UE::SceneState::Editor::SStateMachineExitNode::SLATE_BEGIN_ARGS(SStateMachineExitNode)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-904083"></a>

## UE::SceneState::Editor::SStateMachineExitNode::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineExitNode.h, строка 18 · prototype

```
UE::SceneState::Editor::SStateMachineExitNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904084"></a>

## UE::SceneState::Editor::SStateMachineExitNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineExitNode.h, строка 24 · prototype

```
void UE::SceneState::Editor::SStateMachineExitNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904080)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-904085"></a>

## UE::SceneState::Editor::SStateMachineExitNode::GetShadowBrush

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineExitNode.h, строка 25 · prototype

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineExitNode::GetShadowBrush(bool bInSelected) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904081)

<a id="sym-904086"></a>

## UE::SceneState::Editor::SStateMachineNode::AddPinWidgetToSlot

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.cpp, строка 12 · function

```
void UE::SceneState::Editor::SStateMachineNode::AddPinWidgetToSlot(const TSharedRef<SGraphPin> & InPinWidget)
```

AST · строки 12–25

```
14 Объявляет — TSharedPtr<SVerticalBox>& NodeBox = InPinWidget->GetDirection() == EGPD_Input ? LeftNodeBox : RightNodeBox;
18 Операция — NodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) [ InPinWidget ]
```

<a id="sym-904087"></a>

## UE::SceneState::Editor::SStateMachineNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.cpp, строка 27 · function

```
void UE::SceneState::Editor::SStateMachineNode::UpdateGraphNode()
```

AST · строки 27–44

```
29 Если (!SWidget::GetToolTip().IsValid())
31   Объявляет — TSharedRef<SToolTip> DefaultToolTip = IDocumentation::Get()->CreateToolTip(TAttribute<FText>(this, &SGraphNode::GetNodeTooltip) , /*OverrideContent*/nullptr , GraphNode->GetDocumentationLink() , GraphNode->GetDocumentationExcerptName());
36   Вызывает SetToolTip(DefaultToolTip)
39 Вызывает InputPins.Empty()
40 Вызывает OutputPins.Empty()
42 Вызывает RightNodeBox.Reset()
43 Вызывает LeftNodeBox.Reset()
```

<a id="sym-904088"></a>

## UE::SceneState::Editor::SStateMachineNode::CreateStandardPinWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.cpp, строка 46 · function

```
void UE::SceneState::Editor::SStateMachineNode::CreateStandardPinWidget(UEdGraphPin * InPin)
```

AST · строки 46–49

```
48 Вызывает AddPin(CreatePinWidget(InPin).ToSharedRef())
```

<a id="sym-904089"></a>

## UE::SceneState::Editor::SStateMachineNode::AddPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.cpp, строка 51 · function

```
void UE::SceneState::Editor::SStateMachineNode::AddPin(const TSharedRef<SGraphPin> & InPinWidget)
```

AST · строки 51–70

```
53 Вызывает InPinWidget->SetOwner(SharedThis(this))
56 Если (InPinWidget->GetDirection() == EGPD_Input)
58   Вызывает InputPins.Add(InPinWidget)
60 Иначе
62   Вызывает OutputPins.Add(InPinWidget)
65 Объявляет — UEdGraphPin* const Pin = InPinWidget->GetPinObj();
66 Если (Pin && !Pin->bHidden)
68   Вызывает AddPinWidgetToSlot(InPinWidget)
```

<a id="sym-904090"></a>

## UE::SceneState::Editor::SStateMachineNode::AddPinWidgetToSlot

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.h, строка 16 · prototype

```
void UE::SceneState::Editor::SStateMachineNode::AddPinWidgetToSlot(const TSharedRef<SGraphPin> & InPinWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904086)

<a id="sym-904091"></a>

## UE::SceneState::Editor::SStateMachineNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.h, строка 19 · prototype

```
void UE::SceneState::Editor::SStateMachineNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904087)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-904092"></a>

## UE::SceneState::Editor::SStateMachineNode::CreateStandardPinWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.h, строка 20 · prototype

```
void UE::SceneState::Editor::SStateMachineNode::CreateStandardPinWidget(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0905.md#sym-904088)

<a id="sym-904093"></a>

## UE::SceneState::Editor::SStateMachineNode::AddPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineNode.h, строка 21 · prototype

```
void UE::SceneState::Editor::SStateMachineNode::AddPin(const TSharedRef<SGraphPin> & InPinWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904089)

<a id="sym-904094"></a>

## UE::SceneState::Editor::SStateMachineOutputPin::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineOutputPin.cpp, строка 8 · function

```
void UE::SceneState::Editor::SStateMachineOutputPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 8–26

```
10 Вызывает SetCursor(EMouseCursor::Default)
12 Записывает в bShowLabel значение true
14 Записывает в GraphPinObj значение InPin
15 Вызывает check(InPin)
17 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
18 Вызывает check(Schema)
21 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(this, &SStateMachineOutputPin::GetOutputPinBorder) .BorderBackgroundColor(this, &SStateMachineOutputPin::GetPinColor) .OnMouseButtonDown(this, &SStateMachineOutputPin::OnPinMouseDown) .Cursor(this, &SStateMachineOutputPin::GetPinCursor))
```

<a id="sym-904095"></a>

## UE::SceneState::Editor::SStateMachineOutputPin::GetDefaultValueWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineOutputPin.cpp, строка 28 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineOutputPin::GetDefaultValueWidget()
```

Возвращает результат SNew с аргументами STextBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает SNew(STextBlock)
```

<a id="sym-904096"></a>

## UE::SceneState::Editor::SStateMachineOutputPin::GetOutputPinBorder

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineOutputPin.cpp, строка 33 · function

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineOutputPin::GetOutputPinBorder() const
```

AST · строки 33–38

```
35 Возвращает IsHovered() ? FAppStyle::GetBrush(TEXT("Graph.StateNode.Pin.BackgroundHovered")) : FAppStyle::GetBrush(TEXT("Graph.StateNode.Pin.Background"))
```

<a id="sym-904097"></a>

## UE::SceneState::Editor::SStateMachineOutputPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineOutputPin.h, строка 13 · function

```
UE::SceneState::Editor::SStateMachineOutputPin::SLATE_BEGIN_ARGS(SStateMachineOutputPin)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-904098"></a>

## UE::SceneState::Editor::SStateMachineOutputPin::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineOutputPin.h, строка 14 · prototype

```
UE::SceneState::Editor::SStateMachineOutputPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904099"></a>

## UE::SceneState::Editor::SStateMachineOutputPin::GetDefaultValueWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineOutputPin.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineOutputPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0905.md#sym-904095)

Комментарий исходника

```
~ Begin SGraphPin
```

<a id="sym-904100"></a>

## UE::SceneState::Editor::SStateMachineOutputPin::GetOutputPinBorder

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineOutputPin.h, строка 23 · prototype

```
const FSlateBrush * UE::SceneState::Editor::SStateMachineOutputPin::GetOutputPinBorder() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904096)

<a id="sym-904101"></a>

## UE::SceneState::Editor::SStateMachineStateNode::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 30 · function

```
void UE::SceneState::Editor::SStateMachineStateNode::Construct(const FArguments & InArgs,USceneStateMachineStateNode * InNode)
```

AST · строки 30–41

```
32 Объявляет — const FStateMachineEditorStyle& Style = FStateMachineEditorStyle::Get();
34 Записывает в ActiveColor значение Style.GetColor("SpillColor.State.Active")
35 Записывает в FinishedColor значение Style.GetColor("SpillColor.State.Finished")
36 Записывает в InactiveColor значение Style.GetColor("SpillColor.State.Inactive")
38 Записывает в GraphNode значение InNode
39 Вызывает SetCursor(EMouseCursor::CardinalCross)
40 Вызывает UpdateGraphNode()
```

<a id="sym-904102"></a>

## UE::SceneState::Editor::SStateMachineStateNode::MakeNodeInnerWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 43 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineStateNode::MakeNodeInnerWidget()
```

AST · строки 43–89

```
45 Объявляет — TSharedRef<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
47 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SAssignNew(ErrorReporting, SErrorText) .BackgroundColor(this, &SStateMachineStateNode::GetErrorColor) .ToolTipText(this, &SStateMachineStateNode::GetErrorMsgToolTip) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Graph.StateNode.Icon"))) ] + SHorizontalBox::Slot() .Padding(FMargin(5.0f, 0.0f, 5.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FAppStyle::Get(), "Graph.StateNode.NodeTitleInlineEditableText") .Text(NodeTitle, &SNodeTitle::GetHeadTitle) .OnVerifyTextChanged(this, &SStateMachineStateNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SStateMachineStateNode::OnNameTextCommited) .IsReadOnly(this, &SStateMachineStateNode::IsNameReadOnly) .IsSelected(this, &SStateMachineStateNode::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ NodeTitle ] ]
```

<a id="sym-904103"></a>

## UE::SceneState::Editor::SStateMachineStateNode::GetStateBackgroundColor

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 91 · function

```
FSlateColor UE::SceneState::Editor::SStateMachineStateNode::GetStateBackgroundColor() const
```

AST · строки 91–112

```
93 Если (!StateStatus.IsSet())
95   Возвращает InactiveColor
98 Объявляет — const FLinearColor* TargetColor = &InactiveColor;
100 Выбор ветви — switch (*StateStatus)
102   Ветка EExecutionStatus::Running
103     Записывает в TargetColor значение &ActiveColor
104     Выходит из ближайшего цикла или switch — break;
106   Ветка EExecutionStatus::Finished
107     Записывает в TargetColor значение &FinishedColor
108     Выходит из ближайшего цикла или switch — break;
111 Возвращает FMath::Lerp(InactiveColor, *TargetColor, ActivePercentage)
```

<a id="sym-904104"></a>

## UE::SceneState::Editor::SStateMachineStateNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 114 · function

```
void UE::SceneState::Editor::SStateMachineStateNode::UpdateGraphNode()
```

AST · строки 114–162

```
116 Вызывает Super::UpdateGraphNode()
118 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .BorderBackgroundColor(this, &SStateMachineStateNode::GetStateBackgroundColor) .Padding(0) [ SNew(SOverlay) // Pin Area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(RightNodeBox, SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(OutputPinOverlay, SOverlay) ] ] // State Name Area + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.ColorSpill")) .BorderBackgroundColor(FStateMachineEditorStyle::Get().GetColor("NodeColor.State")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ MakeNodeInnerWidget() ] ] ] ]
160 Вызывает ErrorReporting->SetError(ErrorMsg)
161 Вызывает CreatePinWidgets()
```

<a id="sym-904105"></a>

## UE::SceneState::Editor::SStateMachineStateNode::AddPinWidgetToSlot

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 164 · function

```
void UE::SceneState::Editor::SStateMachineStateNode::AddPinWidgetToSlot(const TSharedRef<SGraphPin> & InPinWidget)
```

AST · строки 164–177

```
166 Объявляет — const UEdGraphPin* Pin = InPinWidget->GetPinObj();
168 Объявляет — const bool IsOutputPin = Pin && Pin->GetFName() == USceneStateMachineGraphSchema::PN_Out;
171 Операция — OutputPinOverlay->AddSlot(IsOutputPin ? 1 : 0) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ InPinWidget ]
```

<a id="sym-904106"></a>

## UE::SceneState::Editor::SStateMachineStateNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 179 · function

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineStateNode::GetComplexTooltip()
```

AST · строки 179–196

```
181 Объявляет — USceneStateMachineStateNode* Node = CastChecked<USceneStateMachineStateNode>(GraphNode);
183 Объявляет — UEdGraph* BoundGraph = Node->GetBoundGraph();
184 Если (!BoundGraph)
186   Возвращает nullptr
189 Возвращает SNew(SToolTip) [ // Create the tooltip preview, ensure to disable state overlays to stop PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, BoundGraph) .CornerOverlayText(FText::FromName(Node->GetNodeName())) .ShowGraphStateOverlay(false) ]
```

<a id="sym-904107"></a>

## UE::SceneState::Editor::SStateMachineStateNode::GetNodeInfoPopups

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 198 · function

```
void UE::SceneState::Editor::SStateMachineStateNode::GetNodeInfoPopups(FNodeInfoContext * InContext,TArray<FGraphInformationPopupInfo> & OutPopups) const
```

AST · строки 198–256

```
200 Записывает в ActivePercentage значение 0.f
201 Вызывает StateStatus.Reset()
203 Объявляет — const USceneStateMachineStateNode* const StateNode = Cast<USceneStateMachineStateNode>(GraphNode);
204 Если (!StateNode || !StateNode->GetCompiledIndex().IsSet())
206   Завершает вызов без значения
209 Объявляет — const UBlueprint* const Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode);
210 Если (!Blueprint)
212   Завершает вызов без значения
215 Объявляет — const USceneStateObject* const RootState = Cast<USceneStateObject>(Blueprint->GetObjectBeingDebugged());
216 Если (!RootState)
218   Завершает вызов без значения
221 Объявляет — const TSharedPtr<UE::SceneState::FDebugger> Debugger = RootState->GetDebugger();
222 Если (!Debugger.IsValid())
224   Завершает вызов без значения
227 Вызывает Debugger->ForEachDebugInstanceOfState(*StateNode->GetCompiledIndex(), [&OutPopups, This=this](const FDebugStateInstance& InDebugInstance) { const float CurrentActivePercentage = InDebugInstance.GetActivePercentage(); This->ActivePercentage = FMath::Max(This->ActivePercentage, CurrentActivePercentage); switch (InDebugInstance.GetExecutionStatus()) { case EExecutionStatus::Running: { This->StateStatus = EExecutionStatus::Running; const FText StateText = FText::Format(LOCTEXT("StateStatusFormat", "Active for {0} s") , FText::AsNumber(InDebugInstance.GetStatusElapsedTime(), &FStateMachineEditorStyle::Get().GetDefaultNumberFormat())); OutPopups.Emplace(/*Icon*/nullptr , FMath::Lerp(This->InactiveColor, This->ActiveColor, CurrentActivePercentage) , StateText.ToString()); } break; case EExecutionStatus::Finished: if (!This->StateStatus.IsSet()) { This->StateStatus = EExecutionStatus::Finished; } break; } })
```

<a id="sym-904108"></a>

## UE::SceneState::Editor::SStateMachineStateNode::GetNodeInfoPopups::__anond21e4baa0102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 229 · function

```
UE::SceneState::Editor::SStateMachineStateNode::GetNodeInfoPopups::__anond21e4baa0102(const FDebugStateInstance& InDebugInstance)
```

Лямбда AST · строки 229–255

```
228 Захват лямбды — [&OutPopups, This=this]
230 Объявляет — const float CurrentActivePercentage = InDebugInstance.GetActivePercentage();
231 Записывает в This->ActivePercentage значение FMath::Max(This->ActivePercentage, CurrentActivePercentage)
233 Выбор ветви — switch (InDebugInstance.GetExecutionStatus())
235   Ветка EExecutionStatus::Running
237     Записывает в This->StateStatus значение EExecutionStatus::Running
239     Объявляет — const FText StateText = FText::Format(LOCTEXT("StateStatusFormat", "Active for {0} s") , FText::AsNumber(InDebugInstance.GetStatusElapsedTime(), &FStateMachineEditorStyle::Get().GetDefaultNumberFormat()));
242     Вызывает OutPopups.Emplace(/*Icon*/nullptr , FMath::Lerp(This->InactiveColor, This->ActiveColor, CurrentActivePercentage) , StateText.ToString())
246     Выходит из ближайшего цикла или switch — break;
248   Ветка EExecutionStatus::Finished
249     Если (!This->StateStatus.IsSet())
251       Записывает в This->StateStatus значение EExecutionStatus::Finished
253     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-904109"></a>

## UE::SceneState::Editor::SStateMachineStateNode::OnMouseEnter

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 258 · function

```
void UE::SceneState::Editor::SStateMachineStateNode::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 258–283

```
261 Объявляет — const USceneStateMachineStateNode* Node = CastChecked<USceneStateMachineStateNode>(GraphNode);
263 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
264 Вызывает check(OwnerPanel.IsValid())
266 Если (const UEdGraphPin* OutputPin = Node->GetOutputPin())
268   Перебор — for (UEdGraphPin* Pin : OutputPin->LinkedTo)
270     Вызывает OwnerPanel->AddPinToHoverSet(Pin)
274 Если (const UEdGraphPin* TaskPin = Node->GetTaskPin())
276   Перебор — for (UEdGraphPin* Pin : TaskPin->LinkedTo)
278     Вызывает OwnerPanel->AddPinToHoverSet(Pin)
282 Вызывает Super::OnMouseEnter(InGeometry, InMouseEvent)
```

<a id="sym-904110"></a>

## UE::SceneState::Editor::SStateMachineStateNode::OnMouseLeave

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.cpp, строка 285 · function

```
void UE::SceneState::Editor::SStateMachineStateNode::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

AST · строки 285–310

```
288 Объявляет — const USceneStateMachineStateNode* Node = CastChecked<USceneStateMachineStateNode>(GraphNode);
290 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
291 Вызывает check(OwnerPanel.IsValid())
293 Если (const UEdGraphPin* OutputPin = Node->GetOutputPin())
295   Перебор — for (UEdGraphPin* Pin : OutputPin->LinkedTo)
297     Вызывает OwnerPanel->RemovePinFromHoverSet(Pin)
301 Если (const UEdGraphPin* TaskPin = Node->GetTaskPin())
303   Перебор — for (UEdGraphPin* Pin : TaskPin->LinkedTo)
305     Вызывает OwnerPanel->RemovePinFromHoverSet(Pin)
309 Вызывает Super::OnMouseLeave(InMouseEvent)
```

<a id="sym-904111"></a>

## UE::SceneState::Editor::SStateMachineStateNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 18 · function

```
UE::SceneState::Editor::SStateMachineStateNode::SLATE_BEGIN_ARGS(SStateMachineStateNode)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-904112"></a>

## UE::SceneState::Editor::SStateMachineStateNode::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 19 · prototype

```
UE::SceneState::Editor::SStateMachineStateNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904113"></a>

## UE::SceneState::Editor::SStateMachineStateNode::MakeNodeInnerWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineStateNode::MakeNodeInnerWidget()
```

[Разбор связанной реализации](symbols-0905.md#sym-904102)

<a id="sym-904114"></a>

## UE::SceneState::Editor::SStateMachineStateNode::GetStateBackgroundColor

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 26 · prototype

```
FSlateColor UE::SceneState::Editor::SStateMachineStateNode::GetStateBackgroundColor() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904103)

<a id="sym-904115"></a>

## UE::SceneState::Editor::SStateMachineStateNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 29 · prototype

```
void UE::SceneState::Editor::SStateMachineStateNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904104)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-904116"></a>

## UE::SceneState::Editor::SStateMachineStateNode::AddPinWidgetToSlot

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 30 · prototype

```
void UE::SceneState::Editor::SStateMachineStateNode::AddPinWidgetToSlot(const TSharedRef<SGraphPin> & InPinWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904105)

<a id="sym-904117"></a>

## UE::SceneState::Editor::SStateMachineStateNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 31 · prototype

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineStateNode::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-0905.md#sym-904106)

<a id="sym-904118"></a>

## UE::SceneState::Editor::SStateMachineStateNode::GetNodeInfoPopups

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 35 · prototype

```
void UE::SceneState::Editor::SStateMachineStateNode::GetNodeInfoPopups(FNodeInfoContext * InContext,TArray<FGraphInformationPopupInfo> & OutPopups) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904107)

Комментарий исходника

```
~ Begin SNodePanel::SNode
```

<a id="sym-904119"></a>

## UE::SceneState::Editor::SStateMachineStateNode::OnMouseEnter

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 39 · prototype

```
void UE::SceneState::Editor::SStateMachineStateNode::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904109)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-904120"></a>

## UE::SceneState::Editor::SStateMachineStateNode::OnMouseLeave

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineStateNode.h, строка 40 · prototype

```
void UE::SceneState::Editor::SStateMachineStateNode::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904110)

<a id="sym-904121"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 29 · function

```
void UE::SceneState::Editor::SStateMachineTaskNode::Construct(const FArguments & InArgs,USceneStateMachineTaskNode * InNode)
```

AST · строки 29–51

```
31 Записывает в GraphNode значение InNode
32 Записывает в TaskNodeWeak значение InNode
34 Объявляет — const FStateMachineEditorStyle& Style = FStateMachineEditorStyle::Get();
35 Записывает в StatusColors значение { { EExecutionStatus::NotStarted, Style.GetColor("SpillColor.Task.Inactive") }, { EExecutionStatus::Running , Style.GetColor("SpillColor.Task.Active") }, { EExecutionStatus::Finished , Style.GetColor("SpillColor.Task.Finished") }, }
42 Записывает в NodeTitle значение SNew(SNodeTitle, GraphNode) .StyleSet(&Style) .Style(TEXT("Graph.TaskNode.Title")) .ExtraLineStyle(TEXT("Graph.Node.NodeTitleExtraLines"))
47 Вызывает InNode->OnPostEditTask().AddSP(NodeTitle.ToSharedRef(), &SNodeTitle::MarkDirty)
49 Вызывает SetCursor(EMouseCursor::CardinalCross)
50 Вызывает UpdateGraphNode()
```

<a id="sym-904122"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::~SStateMachineTaskNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 53 · function

```
UE::SceneState::Editor::SStateMachineTaskNode::~SStateMachineTaskNode()
```

AST · строки 53–59

```
55 Если (USceneStateMachineTaskNode* TaskNode = TaskNodeWeak.Get(/*bEvenIfPendingKill*/true))
57   Вызывает TaskNode->OnPostEditTask().RemoveAll(this)
```

<a id="sym-904123"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::MakeNodeInnerWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 61 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineTaskNode::MakeNodeInnerWidget()
```

AST · строки 61–107

```
63 Объявляет — const USceneStateMachineTaskNode* Node = CastChecked<USceneStateMachineTaskNode>(GraphNode);
65 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SAssignNew(ErrorReporting, SErrorText) .BackgroundColor(this, &SStateMachineTaskNode::GetErrorColor) .ToolTipText(this, &SStateMachineTaskNode::GetErrorMsgToolTip) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0) [ SNew(SImage) .Image(FSlateIconFinder::FindCustomIconForClass(Node->GetTask().GetScriptStruct(), TEXT("TaskIcon")).GetIcon()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(5.0f, 0.0f, 5.0f, 0.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FStateMachineEditorStyle::Get(), "Graph.TaskNode.TitleInlineEditableText") .Text(NodeTitle.Get(), &SNodeTitle::GetHeadTitle) .OnVerifyTextChanged(this, &SStateMachineTaskNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SStateMachineTaskNode::OnNameTextCommited) .IsReadOnly(this, &SStateMachineTaskNode::IsNameReadOnly) .IsSelected(this, &SStateMachineTaskNode::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ NodeTitle.ToSharedRef() ] ]
```

<a id="sym-904124"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::GetTaskBackgroundColor

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 109 · function

```
FSlateColor UE::SceneState::Editor::SStateMachineTaskNode::GetTaskBackgroundColor() const
```

Возвращает результат индексирования StatusColors значением TaskStatus. Проверка допустимости индекса внутри оператора [] зависит от типа StatusColors.

AST · строки 109–112

```
111 Возвращает StatusColors[TaskStatus]
```

<a id="sym-904125"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 114 · function

```
void UE::SceneState::Editor::SStateMachineTaskNode::UpdateGraphNode()
```

AST · строки 114–156

```
116 Вызывает Super::UpdateGraphNode()
118 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .BorderBackgroundColor(this, &SStateMachineTaskNode::GetTaskBackgroundColor) .Padding(0) [ SNew(SOverlay) // Pin Area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(RightNodeBox, SVerticalBox) ] // Task Name Area + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStateMachineEditorStyle::Get().GetColor("NodeColor.Task")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(5) [ MakeNodeInnerWidget() ] ] ] ]
154 Вызывает ErrorReporting->SetError(ErrorMsg)
155 Вызывает CreatePinWidgets()
```

<a id="sym-904126"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 158 · function

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineTaskNode::GetComplexTooltip()
```

AST · строки 158–175

```
160 Объявляет — USceneStateMachineTaskNode* Node = CastChecked<USceneStateMachineTaskNode>(GraphNode);
162 Объявляет — UEdGraph* BoundGraph = Node->GetBoundGraph();
163 Если (!BoundGraph)
165   Возвращает nullptr
168 Возвращает SNew(SToolTip) [ // Create the tooltip preview, ensure to disable state overlays to stop PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, BoundGraph) .CornerOverlayText(FText::FromName(Node->GetNodeName())) .ShowGraphStateOverlay(false) ]
```

<a id="sym-904127"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::GetNodeInfoPopups

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 177 · function

```
void UE::SceneState::Editor::SStateMachineTaskNode::GetNodeInfoPopups(FNodeInfoContext * InContext,TArray<FGraphInformationPopupInfo> & OutPopups) const
```

AST · строки 177–236

```
179 Записывает в TaskStatus значение EExecutionStatus::NotStarted
181 Объявляет — const USceneStateMachineTaskNode* const Node = Cast<USceneStateMachineTaskNode>(GraphNode);
182 Если (!Node || !Node->GetCompiledIndex().IsSet())
184   Завершает вызов без значения
187 Объявляет — const UBlueprint* const Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode);
188 Если (!Blueprint)
190   Завершает вызов без значения
193 Объявляет — const USceneStateObject* const RootState = Cast<USceneStateObject>(Blueprint->GetObjectBeingDebugged());
194 Если (!RootState)
196   Завершает вызов без значения
199 Объявляет — const USceneStateTemplateData* TemplateData = RootState->GetTemplateData();
200 Если (!TemplateData)
202   Завершает вызов без значения
205 Объявляет — TOptional<EExecutionStatus> ResultStatus;
207 Вызывает TemplateData->ForEachTaskStatus(RootState->GetContextRegistry(), *Node->GetCompiledIndex(), [&OutPopups, &ResultStatus, &StatusColors = StatusColors](UE::SceneState::EExecutionStatus InTaskStatus) { // Get the lowest status to show if (InTaskStatus <= ResultStatus.Get(EExecutionStatus::Finished)) { ResultStatus = InTaskStatus; } FText Message; switch (InTaskStatus) { case EExecutionStatus::Running: Message = LOCTEXT("RunningStatusFormat", "Running"); break; case EExecutionStatus::Finished: Message = LOCTEXT("FinishedStatusFormat", "Finished"); break; default: return; } OutPopups.Emplace(nullptr, StatusColors[InTaskStatus], Message.ToString()); })
235 Записывает в TaskStatus значение ResultStatus.Get(EExecutionStatus::NotStarted)
```

<a id="sym-904128"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::GetNodeInfoPopups::__anonb598b95c0102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 209 · function

```
UE::SceneState::Editor::SStateMachineTaskNode::GetNodeInfoPopups::__anonb598b95c0102(UE::SceneState::EExecutionStatus InTaskStatus)
```

Лямбда AST · строки 209–232

```
208 Захват лямбды — [&OutPopups, &ResultStatus, &StatusColors = StatusColors]
211 Если (InTaskStatus <= ResultStatus.Get(EExecutionStatus::Finished))
213   Записывает в ResultStatus значение InTaskStatus
216 Объявляет — FText Message;
217 Выбор ветви — switch (InTaskStatus)
219   Ветка EExecutionStatus::Running
220     Записывает в Message значение LOCTEXT("RunningStatusFormat", "Running")
221     Выходит из ближайшего цикла или switch — break;
223   Ветка EExecutionStatus::Finished
224     Записывает в Message значение LOCTEXT("FinishedStatusFormat", "Finished")
225     Выходит из ближайшего цикла или switch — break;
227   Ветка default
228     Завершает вызов без значения
231 Вызывает OutPopups.Emplace(nullptr, StatusColors[InTaskStatus], Message.ToString())
```

<a id="sym-904129"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::OnMouseEnter

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 238 · function

```
void UE::SceneState::Editor::SStateMachineTaskNode::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 238–255

```
241 Объявляет — const USceneStateMachineTaskNode* Node = CastChecked<USceneStateMachineTaskNode>(GraphNode);
243 Если (const UEdGraphPin* OutputPin = Node->GetOutputPin())
245   Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
246   Вызывает check(OwnerPanel.IsValid())
248   Перебор — for (UEdGraphPin* Pin : OutputPin->LinkedTo)
250     Вызывает OwnerPanel->AddPinToHoverSet(Pin)
254 Вызывает Super::OnMouseEnter(InGeometry, InMouseEvent)
```

<a id="sym-904130"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::OnMouseLeave

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.cpp, строка 257 · function

```
void UE::SceneState::Editor::SStateMachineTaskNode::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

AST · строки 257–274

```
260 Объявляет — const USceneStateMachineTaskNode* Node = CastChecked<USceneStateMachineTaskNode>(GraphNode);
262 Если (const UEdGraphPin* OutputPin = Node->GetOutputPin())
264   Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
265   Вызывает check(OwnerPanel.IsValid())
267   Перебор — for (UEdGraphPin* Pin : OutputPin->LinkedTo)
269     Вызывает OwnerPanel->RemovePinFromHoverSet(Pin)
273 Вызывает Super::OnMouseLeave(InMouseEvent)
```

<a id="sym-904131"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 22 · function

```
UE::SceneState::Editor::SStateMachineTaskNode::SLATE_BEGIN_ARGS(SStateMachineTaskNode)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-904132"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 23 · prototype

```
UE::SceneState::Editor::SStateMachineTaskNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904133"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::MakeNodeInnerWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineTaskNode::MakeNodeInnerWidget()
```

[Разбор связанной реализации](symbols-0905.md#sym-904123)

<a id="sym-904134"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::GetTaskBackgroundColor

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 32 · prototype

```
FSlateColor UE::SceneState::Editor::SStateMachineTaskNode::GetTaskBackgroundColor() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904124)

<a id="sym-904135"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 35 · prototype

```
void UE::SceneState::Editor::SStateMachineTaskNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904125)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-904136"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 36 · prototype

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineTaskNode::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-0905.md#sym-904126)

<a id="sym-904137"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::GetNodeInfoPopups

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 40 · prototype

```
void UE::SceneState::Editor::SStateMachineTaskNode::GetNodeInfoPopups(FNodeInfoContext * InContext,TArray<FGraphInformationPopupInfo> & OutPopups) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904127)

Комментарий исходника

```
~ Begin SNodePanel::SNode
```

<a id="sym-904138"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::OnMouseEnter

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 44 · prototype

```
void UE::SceneState::Editor::SStateMachineTaskNode::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904129)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-904139"></a>

## UE::SceneState::Editor::SStateMachineTaskNode::OnMouseLeave

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTaskNode.h, строка 45 · prototype

```
void UE::SceneState::Editor::SStateMachineTaskNode::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904130)

<a id="sym-904140"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 19 · function

```
void UE::SceneState::Editor::SStateMachineTransitionNode::Construct(const FArguments & InArgs,USceneStateMachineTransitionNode * InNode)
```

AST · строки 19–23

```
21 Записывает в GraphNode значение InNode
22 Вызывает UpdateGraphNode()
```

<a id="sym-904141"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::MoveTo

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 25 · function

```
void UE::SceneState::Editor::SStateMachineTransitionNode::MoveTo(const FVector2f & InNewPosition,FNodeSet & InNodeFilter,bool bInMarkDirty)
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-904142"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::RequiresSecondPassLayout

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 30 · function

```
bool UE::SceneState::Editor::SStateMachineTransitionNode::RequiresSecondPassLayout() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–34

```
33 Возвращает true
```

<a id="sym-904143"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::PerformSecondPassLayout

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 36 · function

```
void UE::SceneState::Editor::SStateMachineTransitionNode::PerformSecondPassLayout(const TMap<UObject *,TSharedRef<SNode>> & InNodeToWidgetLookup) const
```

AST · строки 36–77

```
38 Объявляет — USceneStateMachineTransitionNode* TransitionNode = CastChecked<USceneStateMachineTransitionNode>(GraphNode);
41 Объявляет — FGeometry StartGeometry;
42 Объявляет — FGeometry EndGeometry;
44 Объявляет — int32 TransitionIndex = 0;
45 Объявляет — int32 TransitionCount = 1;
47 Объявляет — USceneStateMachineNode* SourceState = TransitionNode->GetSourceNode();
48 Объявляет — USceneStateMachineNode* TargetState = TransitionNode->GetTargetNode();
50 Если (SourceState && TargetState)
52   Объявляет — const TSharedRef<SNode>* SourceNodeWidget = InNodeToWidgetLookup.Find(SourceState);
53   Объявляет — const TSharedRef<SNode>* TargetNodeWidget = InNodeToWidgetLookup.Find(TargetState);
55   Если (SourceNodeWidget && TargetNodeWidget)
57     Записывает в StartGeometry значение FGeometry(SourceState->GetNodePosition(), FVector2D::ZeroVector, (*SourceNodeWidget)->GetDesiredSize(), 1.0f)
58     Записывает в EndGeometry значение FGeometry(TargetState->GetNodePosition(), FVector2D::ZeroVector, (*TargetNodeWidget)->GetDesiredSize(), 1.0f)
60     Объявляет — TArray<USceneStateMachineTransitionNode*> Transitions = SourceState->GatherTransitions();
62     Записывает в Transitions значение Transitions.FilterByPredicate( [TargetState](USceneStateMachineTransitionNode* InTransition) -> bool { return InTransition->GetTargetNode() == TargetState; })
68     Записывает в TransitionIndex значение Transitions.IndexOfByKey(TransitionNode)
69     Записывает в TransitionCount значение Transitions.Num()
71     Записывает в SourceNodeWidgetWeak значение *SourceNodeWidget
76 Вызывает PositionBetweenTwoNodesWithOffset(StartGeometry, EndGeometry, TransitionIndex, TransitionCount)
```

<a id="sym-904144"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::PerformSecondPassLayout::__anonf9875f340102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 64 · function

```
bool UE::SceneState::Editor::SStateMachineTransitionNode::PerformSecondPassLayout::__anonf9875f340102(USceneStateMachineTransitionNode* InTransition)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [TargetState]
65 Возвращает InTransition->GetTargetNode() == TargetState
```

<a id="sym-904145"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 79 · function

```
void UE::SceneState::Editor::SStateMachineTransitionNode::UpdateGraphNode()
```

AST · строки 79–101

```
81 Вызывает Super::UpdateGraphNode()
83 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.TransitionNode.ColorSpill")) ] +SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.TransitionNode.Icon")) ] ]
100 Вызывает CreatePinWidgets()
```

<a id="sym-904146"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 103 · function

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineTransitionNode::GetComplexTooltip()
```

AST · строки 103–120

```
105 Объявляет — USceneStateMachineTransitionNode* Node = CastChecked<USceneStateMachineTransitionNode>(GraphNode);
107 Объявляет — UEdGraph* BoundGraph = Node->GetBoundGraph();
108 Если (!BoundGraph)
110   Возвращает nullptr
113 Возвращает SNew(SToolTip) [ // Create the tooltip preview, ensure to disable state overlays to stop PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, BoundGraph) .CornerOverlayText(FText::FromName(Node->GetNodeName())) .ShowGraphStateOverlay(false) ]
```

<a id="sym-904147"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseEnter

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 122 · function

```
void UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 122–131

```
124 Объявляет — USceneStateMachineTransitionNode* TransitionNode = CastChecked<USceneStateMachineTransitionNode>(GraphNode);
125 Если (UEdGraphPin* Pin = TransitionNode->GetInputPin())
127   Вызывает GetOwnerPanel()->AddPinToHoverSet(Pin)
130 Вызывает Super::OnMouseEnter(InGeometry, InMouseEvent)
```

<a id="sym-904148"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseLeave

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 133 · function

```
void UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

AST · строки 133–142

```
135 Объявляет — USceneStateMachineTransitionNode* TransitionNode = CastChecked<USceneStateMachineTransitionNode>(GraphNode);
136 Если (UEdGraphPin* Pin = TransitionNode->GetInputPin())
138   Вызывает GetOwnerPanel()->RemovePinFromHoverSet(Pin)
141 Вызывает Super::OnMouseLeave(InMouseEvent)
```

<a id="sym-904149"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::PositionBetweenTwoNodesWithOffset

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 144 · function

```
void UE::SceneState::Editor::SStateMachineTransitionNode::PositionBetweenTwoNodesWithOffset(const FGeometry & InStartGeometry,const FGeometry & InEndGeometry,int32 InNodeIndex,int32 InMaxNodes) const
```

AST · строки 144–185

```
147 Объявляет — const FVector2D StartCenter = FGeometryHelper::CenterOf(InStartGeometry);
148 Объявляет — const FVector2D EndCenter = FGeometryHelper::CenterOf(InEndGeometry);
149 Объявляет — const FVector2D SeedPoint = (StartCenter + EndCenter) * 0.5;
152 Объявляет — const FVector2D StartAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(InStartGeometry, SeedPoint);
153 Объявляет — const FVector2D EndAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(InEndGeometry, SeedPoint);
156 Объявляет — constexpr float Height = 30.f;
158 Объявляет — const FVector2D DesiredNodeSize = GetDesiredSize();
160 Объявляет — FVector2D DeltaPosition(EndAnchorPoint - StartAnchorPoint);
161 Если (DeltaPosition.IsNearlyZero())
163   Записывает в DeltaPosition значение FVector2D(10.0, 0.0)
166 Объявляет — const FVector2D Normal = FVector2D(DeltaPosition.Y, -DeltaPosition.X).GetSafeNormal();
167 Объявляет — const FVector2D NewCenter = StartAnchorPoint + (0.5f * DeltaPosition) + (Height * Normal);
168 Объявляет — const FVector2D DeltaNormal = DeltaPosition.GetSafeNormal();
174 Объявляет — constexpr float MultiNodeSpace = 0.2f;
175 Объявляет — constexpr float MultiNodeStep = 1.0f + MultiNodeSpace;
177 Объявляет — const float MultiNodeStart = -((InMaxNodes - 1) * MultiNodeStep) * 0.5f;
178 Объявляет — const float MultiNodeOffset = MultiNodeStart + (InNodeIndex * MultiNodeStep);
181 Объявляет — const FVector2D NewCorner = NewCenter - (0.5 * DesiredNodeSize) + (DeltaNormal * MultiNodeOffset * DesiredNodeSize.Size());
183 Записывает в GraphNode->NodePosX значение static_cast<int32>(NewCorner.X)
184 Записывает в GraphNode->NodePosY значение static_cast<int32>(NewCorner.Y)
```

<a id="sym-904150"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::GenerateTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 187 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineTransitionNode::GenerateTooltip()
```

AST · строки 187–192

```
189 Возвращает SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Graph.TransitionNode.TooltipName")) .Text(GetPreviewCornerText())
```

<a id="sym-904151"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::GetPreviewCornerText

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.cpp, строка 194 · function

```
FText UE::SceneState::Editor::SStateMachineTransitionNode::GetPreviewCornerText() const
```

AST · строки 194–228

```
196 Объявляет — USceneStateMachineTransitionNode* TransitionNode = CastChecked<USceneStateMachineTransitionNode>(GraphNode);
198 Если (!TransitionNode->GetBoundGraph())
200   Возвращает LOCTEXT("InvalidGraphTooltip", "Error: No graph")
203 Объявляет — USceneStateMachineNode* SourceState = TransitionNode->GetSourceNode();
204 Объявляет — USceneStateMachineNode* TargetState = TransitionNode->GetTargetNode();
206 Если (!SourceState || !TargetState)
208   Возвращает LOCTEXT("BadTransition", "Bad transition (missing source or target)")
211 Объявляет — TArray<USceneStateMachineTransitionNode*> Transitions = SourceState->GatherTransitions();
214 Перебор — for (USceneStateMachineTransitionNode* Transition : Transitions)
216   Если (Transition->GetPriority() != TransitionNode->GetPriority())
218     Возвращает FText::Format(LOCTEXT("TransitionTooltipWithPriority", "{0} to {1} (Priority {2})") , FText::FromName(SourceState->GetNodeName()) , FText::FromName(TargetState->GetNodeName()) , FText::AsNumber(TransitionNode->GetPriority()))
225 Возвращает FText::Format(LOCTEXT("TransitionTooltip", "{0} to {1}") , FText::FromName(SourceState->GetNodeName()) , FText::FromName(TargetState->GetNodeName()))
```

<a id="sym-904152"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 17 · function

```
UE::SceneState::Editor::SStateMachineTransitionNode::SLATE_BEGIN_ARGS(SStateMachineTransitionNode)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-904153"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 18 · prototype

```
UE::SceneState::Editor::SStateMachineTransitionNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-904154"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::MoveTo

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 24 · prototype

```
void UE::SceneState::Editor::SStateMachineTransitionNode::MoveTo(const FVector2f & InNewPosition,FNodeSet & InNodeFilter,bool bInMarkDirty)
```

[Разбор связанной реализации](symbols-0905.md#sym-904141)

Комментарий исходника

```
~ Begin SNodePanel::SNode
```

<a id="sym-904155"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::RequiresSecondPassLayout

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 25 · prototype

```
bool UE::SceneState::Editor::SStateMachineTransitionNode::RequiresSecondPassLayout() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904142)

<a id="sym-904156"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::PerformSecondPassLayout

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 26 · prototype

```
void UE::SceneState::Editor::SStateMachineTransitionNode::PerformSecondPassLayout(const TMap<UObject *,TSharedRef<SNode>> & InNodeToWidgetLookup) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904143)

<a id="sym-904157"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::UpdateGraphNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 30 · prototype

```
void UE::SceneState::Editor::SStateMachineTransitionNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904145)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-904158"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::GetComplexTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 31 · prototype

```
TSharedPtr<SToolTip> UE::SceneState::Editor::SStateMachineTransitionNode::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-0905.md#sym-904146)

<a id="sym-904159"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseEnter

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 35 · prototype

```
void UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904147)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-904160"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseLeave

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 36 · prototype

```
void UE::SceneState::Editor::SStateMachineTransitionNode::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904148)

<a id="sym-904161"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::PositionBetweenTwoNodesWithOffset

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 40 · prototype

```
void UE::SceneState::Editor::SStateMachineTransitionNode::PositionBetweenTwoNodesWithOffset(const FGeometry & InStartGeometry,const FGeometry & InEndGeometry,int32 InNodeIndex,int32 InMaxNodes) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904149)

Комментарий исходника

```
Calculate position for multiple nodes to be placed between a start and end point, by providing this nodes index and max expected nodes
```

<a id="sym-904162"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::GenerateTooltip

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 42 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SStateMachineTransitionNode::GenerateTooltip()
```

[Разбор связанной реализации](symbols-0905.md#sym-904150)

<a id="sym-904163"></a>

## UE::SceneState::Editor::SStateMachineTransitionNode::GetPreviewCornerText

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Private/Widgets/SSceneStateMachineTransitionNode.h, строка 44 · prototype

```
FText UE::SceneState::Editor::SStateMachineTransitionNode::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904151)

<a id="sym-904164"></a>

## UE::SceneState::Editor::IStateMachineCompilerContext::GetTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/ISceneStateMachineCompilerContext.h, строка 44 · prototype

```
USceneStateTemplateData * UE::SceneState::Editor::IStateMachineCompilerContext::GetTemplateData()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-904165"></a>

## UE::SceneState::Editor::IStateMachineCompilerContext::CompileTransitionGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/ISceneStateMachineCompilerContext.h, строка 47 · prototype

```
FTransitionGraphCompileResult UE::SceneState::Editor::IStateMachineCompilerContext::CompileTransitionGraph(USceneStateTransitionGraph * InTransitionGraph)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-904166"></a>

## UE::SceneState::Editor::FStateMachineCompiler::FStateMachineCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 37 · prototype

```
UE_API UE::SceneState::Editor::FStateMachineCompiler::FStateMachineCompiler(USceneStateMachineGraph * InGraph,IStateMachineCompilerContext & InCompilerContext)
```

[Разбор связанной реализации](symbols-0904.md#sym-903985)

<a id="sym-904167"></a>

## UE::SceneState::Editor::FStateMachineCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 39 · prototype

```
UE_API FSceneStateMachine UE::SceneState::Editor::FStateMachineCompiler::Compile()
```

[Разбор связанной реализации](symbols-0904.md#sym-903986)

<a id="sym-904168"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileState

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 43 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileState(const USceneStateMachineStateNode * InStateNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903987)

Комментарий исходника

```
Compiles a single state (compiles state's tasks, substate machines)
```

<a id="sym-904169"></a>

## UE::SceneState::Editor::FStateMachineCompiler::FollowTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 46 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::FollowTransitions(TConstArrayView<USceneStateMachineTransitionNode * > InExitTransitions)
```

[Разбор связанной реализации](symbols-0904.md#sym-903988)

Комментарий исходника

```
Follows the given transitions to gather more states and conduits to process
```

<a id="sym-904170"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileSubStateMachines

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 49 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileSubStateMachines(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903989)

Комментарий исходника

```
Compiles the substate machines for a given state
```

<a id="sym-904171"></a>

## UE::SceneState::Editor::FStateMachineCompiler::AddConduitToCompile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 52 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::AddConduitToCompile(const USceneStateMachineConduitNode * InConduitNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903990)

Комментарий исходника

```
Adds the given conduit for later compilation
```

<a id="sym-904172"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileTasks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 55 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileTasks(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903991)

Комментарий исходника

```
Compiles the tasks connected to the state node, and writes the result into the given new state
```

<a id="sym-904173"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileEventHandlers

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 58 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileEventHandlers(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903993)

Комментарий исходника

```
Compiles the events handlers in the state node, and writes the result into the given new state
```

<a id="sym-904174"></a>

## UE::SceneState::Editor::FStateMachineCompiler::FinishTransitionCompilation

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 61 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::FinishTransitionCompilation(FSceneStateRange & OutTransitionRange,FStateMachineTransitionCompileResult && InCompileResult)
```

[Разбор связанной реализации](symbols-0904.md#sym-903994)

Комментарий исходника

```
Adds the compile result's transitions to the generated class, and returns the transition range mapping these transitions
```

<a id="sym-904175"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileStateTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 64 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileStateTransitions(FSceneState & InNewState,const USceneStateMachineStateNode * InStateNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903995)

Комментарий исходника

```
Compiles the transitions exiting the given state node, and writes the result into the given new state
```

<a id="sym-904176"></a>

## UE::SceneState::Editor::FStateMachineCompiler::CompileConduit

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 67 · prototype

```
void UE::SceneState::Editor::FStateMachineCompiler::CompileConduit(const USceneStateMachineConduitNode * InConduitNode)
```

[Разбор связанной реализации](symbols-0904.md#sym-903996)

Комментарий исходника

```
Compiles the given conduit node, and writes the result into the given new conduit
```

<a id="sym-904177"></a>

## UE::SceneState::Editor::FStateMachineCompiler::DuplicateObject

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineCompiler.h, строка 69 · prototype

```
UObject * UE::SceneState::Editor::FStateMachineCompiler::DuplicateObject(FObjectDuplicationParameters & InDuplicationParams)
```

[Разбор связанной реализации](symbols-0904.md#sym-903997)

<a id="sym-904178"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::FStateMachineConduitCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineConduitCompiler.h, строка 41 · prototype

```
UE::SceneState::Editor::FStateMachineConduitCompiler::FStateMachineConduitCompiler(const FCompileParams & InParams)
```

[Разбор связанной реализации](symbols-0904.md#sym-903998)

<a id="sym-904179"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineConduitCompiler.h, строка 44 · prototype

```
bool UE::SceneState::Editor::FStateMachineConduitCompiler::Compile(FStateMachineConduitCompileResult & OutResult)
```

[Разбор связанной реализации](symbols-0904.md#sym-903999)

Комментарий исходника

```
Compiles the conduit node
```

<a id="sym-904180"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::CompileConduitGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineConduitCompiler.h, строка 48 · prototype

```
bool UE::SceneState::Editor::FStateMachineConduitCompiler::CompileConduitGraph()
```

[Разбор связанной реализации](symbols-0904.md#sym-904000)

Комментарий исходника

```
Compiles the transition graph within the conduit itself (not the exit transitions')
```

<a id="sym-904181"></a>

## UE::SceneState::Editor::FStateMachineConduitCompiler::CompileExitTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineConduitCompiler.h, строка 51 · prototype

```
void UE::SceneState::Editor::FStateMachineConduitCompiler::CompileExitTransitions()
```

[Разбор связанной реализации](symbols-0905.md#sym-904001)

Комментарий исходника

```
Compiles the exit transitions of the conduit
```

<a id="sym-904182"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::FStateMachineTaskCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTaskCompiler.h, строка 39 · prototype

```
UE::SceneState::Editor::FStateMachineTaskCompiler::FStateMachineTaskCompiler(UEdGraphPin * InSourceOutputPin,UObject * InOuter)
```

[Разбор связанной реализации](symbols-0905.md#sym-904046)

<a id="sym-904183"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTaskCompiler.h, строка 54 · prototype

```
void UE::SceneState::Editor::FStateMachineTaskCompiler::Compile(FCompileResult & OutCompileResult)
```

[Разбор связанной реализации](symbols-0905.md#sym-904047)

<a id="sym-904184"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::MakeTaskInfo

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTaskCompiler.h, строка 57 · prototype

```
FTaskInfo UE::SceneState::Editor::FStateMachineTaskCompiler::MakeTaskInfo(USceneStateMachineTaskNode * InNode)
```

[Разбор связанной реализации](symbols-0905.md#sym-904050)

<a id="sym-904185"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::GatherTasks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTaskCompiler.h, строка 59 · prototype

```
void UE::SceneState::Editor::FStateMachineTaskCompiler::GatherTasks(UEdGraphPin * InOutputPin)
```

[Разбор связанной реализации](symbols-0905.md#sym-904048)

<a id="sym-904186"></a>

## UE::SceneState::Editor::FStateMachineTaskCompiler::CompileTasks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTaskCompiler.h, строка 61 · prototype

```
void UE::SceneState::Editor::FStateMachineTaskCompiler::CompileTasks(FCompileResult & OutCompilationResult)
```

[Разбор связанной реализации](symbols-0905.md#sym-904051)

<a id="sym-904187"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::FStateMachineTransitionCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTransitionCompiler.h, строка 55 · prototype

```
UE::SceneState::Editor::FStateMachineTransitionCompiler::FStateMachineTransitionCompiler(const FCompileParams & InParams)
```

[Разбор связанной реализации](symbols-0905.md#sym-904053)

<a id="sym-904188"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTransitionCompiler.h, строка 57 · prototype

```
void UE::SceneState::Editor::FStateMachineTransitionCompiler::Compile(FStateMachineTransitionCompileResult & OutResult)
```

[Разбор связанной реализации](symbols-0905.md#sym-904054)

<a id="sym-904189"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::IsNodeValid

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTransitionCompiler.h, строка 61 · prototype

```
bool UE::SceneState::Editor::FStateMachineTransitionCompiler::IsNodeValid(const USceneStateMachineTransitionNode * InTransitionNode) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904055)

Комментарий исходника

```
Determines whether the given node has a valid target
```

<a id="sym-904190"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::CompileTransitionNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTransitionCompiler.h, строка 64 · prototype

```
void UE::SceneState::Editor::FStateMachineTransitionCompiler::CompileTransitionNode(const USceneStateMachineTransitionNode * InTransitionNode)
```

[Разбор связанной реализации](symbols-0905.md#sym-904056)

Комментарий исходника

```
Compiles a single transition node
```

<a id="sym-904191"></a>

## UE::SceneState::Editor::FStateMachineTransitionCompiler::BuildTransition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/Public/SceneStateMachineTransitionCompiler.h, строка 67 · prototype

```
FSceneStateTransition UE::SceneState::Editor::FStateMachineTransitionCompiler::BuildTransition(const USceneStateMachineTransitionNode * InTransitionNode,const FTransitionGraphCompileResult & InGraphCompileResult)
```

[Разбор связанной реализации](symbols-0905.md#sym-904057)

Комментарий исходника

```
Builds the transition target based on the transition node's target node. Does not deal with the Transition Target yet
```

<a id="sym-904192"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.cpp, строка 12 · function

```
UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask(const FAssetData & InTaskAsset,int32 InSectionId)
```

AST · строки 12–32

```
13 Инициализирует — : BlueprintTaskAsset(InTaskAsset)
15 Записывает в SectionID значение InSectionId
17 Объявляет — auto GetTag = [&InTaskAsset](FName InTagKey, const FText& InDefaultValue) { FString TagValue; if (InTaskAsset.GetTagValue(InTagKey, TagValue)) { return FText::FromString(TagValue); } return InDefaultValue; };
27 Объявляет — const FText AssetNameText = FText::FromName(InTaskAsset.AssetName);
28 Вызывает UpdateSearchData(GetTag(FBlueprintTags::BlueprintDisplayName, AssetNameText) , GetTag(FBlueprintTags::BlueprintDescription, FText::GetEmpty()) , GetTag(FBlueprintTags::BlueprintCategory, FText::GetEmpty()) , FText::GetEmpty())
```

<a id="sym-904193"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask::__anon41351be40102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.cpp, строка 18 · function

```
UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask::__anon41351be40102(FName InTagKey, const FText& InDefaultValue)
```

Лямбда AST · строки 18–25

```
17 Захват лямбды — [&InTaskAsset]
19 Объявляет — FString TagValue;
20 Если (InTaskAsset.GetTagValue(InTagKey, TagValue))
22   Возвращает FText::FromString(TagValue)
24 Возвращает InDefaultValue
```

<a id="sym-904194"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.cpp, строка 34 · function

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 34–46

```
36 Объявляет — TSubclassOf<USceneStateBlueprintableTask> TaskBlueprintClass = ResolveBlueprintTaskClass();
37 Если (!TaskBlueprintClass)
39   Возвращает nullptr
42 Объявляет — USceneStateMachineTaskNode* TaskNodeTemplate = NewObject<USceneStateMachineTaskNode>();
43 Вызывает TaskNodeTemplate->SetTaskBlueprintClass(TaskBlueprintClass)
45 Возвращает FStateMachineAction_NewNode::SpawnNode<USceneStateMachineTaskNode>(InParentGraph, TaskNodeTemplate, InSourcePin, InLocation)
```

<a id="sym-904195"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::ResolveBlueprintTaskClass

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.cpp, строка 48 · function

```
TSubclassOf<USceneStateBlueprintableTask> UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::ResolveBlueprintTaskClass() const
```

AST · строки 48–67

```
50 Объявляет — UObject* TaskObject = BlueprintTaskAsset.GetAsset();
51 Если (!TaskObject)
53   Возвращает nullptr
56 Если (TSubclassOf<USceneStateBlueprintableTask> TaskClass = Cast<UClass>(TaskObject))
58   Возвращает TaskClass
61 Если (UBlueprint* Blueprint = Cast<UBlueprint>(TaskObject))
63   Возвращает Cast<UClass>(Blueprint->GeneratedClass)
66 Возвращает nullptr
```

<a id="sym-904196"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.h, строка 16 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-904197"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.h, строка 18 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::FStateMachineAction_NewBlueprintTask(const FAssetData & InBlueprintTaskAsset,int32 InSectionId)
```

[Разбор связанной реализации](symbols-0905.md#sym-904192)

<a id="sym-904198"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.h, строка 21 · prototype

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0905.md#sym-904194)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-904199"></a>

## UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::ResolveBlueprintTaskClass

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewBlueprintTask.h, строка 24 · prototype

```
TSubclassOf<USceneStateBlueprintableTask> UE::SceneState::Graph::FStateMachineAction_NewBlueprintTask::ResolveBlueprintTaskClass() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904195)

<a id="sym-904200"></a>

## UE::SceneState::Graph::FStateMachineAction_NewComment::FStateMachineAction_NewComment

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewComment.cpp, строка 12 · function

```
UE::SceneState::Graph::FStateMachineAction_NewComment::FStateMachineAction_NewComment(const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,int32 InGrouping)
```

AST · строки 12–15

```
13 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGrouping)
14 Пустое тело функции.
```

<a id="sym-904201"></a>

## UE::SceneState::Graph::FStateMachineAction_NewComment::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewComment.cpp, строка 17 · function

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewComment::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 17–34

```
19 Объявляет — UEdGraphNode_Comment* CommentTemplate = NewObject<UEdGraphNode_Comment>();
21 Объявляет — FVector2f SpawnLocation = InLocation;
23 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(InParentGraph);
25 Объявляет — FSlateRect Bounds;
26 Если (Blueprint && FKismetEditorUtilities::GetBoundsForSelectedNodes(Blueprint, Bounds, 50.0f))
28   Вызывает CommentTemplate->SetBounds(Bounds)
29   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
30   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
33 Возвращает FStateMachineAction_NewNode::SpawnNode<UEdGraphNode_Comment>(InParentGraph, CommentTemplate, InSourcePin, SpawnLocation)
```

<a id="sym-904202"></a>

## UE::SceneState::Graph::FStateMachineAction_NewComment::FStateMachineAction_NewComment

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewComment.h, строка 13 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewComment::FStateMachineAction_NewComment()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-904203"></a>

## UE::SceneState::Graph::FStateMachineAction_NewComment::FStateMachineAction_NewComment

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewComment.h, строка 15 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewComment::FStateMachineAction_NewComment(const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,int32 InGrouping)
```

[Разбор связанной реализации](symbols-0905.md#sym-904200)

<a id="sym-904204"></a>

## UE::SceneState::Graph::FStateMachineAction_NewComment::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewComment.h, строка 18 · prototype

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewComment::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0905.md#sym-904201)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-904205"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.cpp, строка 13 · function

```
UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode(UEdGraphNode * InTemplateNode)
```

AST · строки 13–16

```
14 Инициализирует — : TemplateNode(InTemplateNode)
15 Пустое тело функции.
```

<a id="sym-904206"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.cpp, строка 18 · function

```
UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode(UEdGraphNode * InTemplateNode,const FText & InNodeCategory,const FText & InMenuDesc,const FText & InTooltip,int32 InGrouping)
```

AST · строки 18–22

```
19 Инициализирует — : FEdGraphSchemaAction(InNodeCategory, InMenuDesc, InTooltip, InGrouping) , TemplateNode(InTemplateNode)
21 Пустое тело функции.
```

<a id="sym-904207"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.cpp, строка 24 · function

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 24–58

```
26 Если (!TemplateNode || !InParentGraph)
28   Возвращает nullptr
31 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
32 Вызывает InParentGraph->Modify()
34 Если (InSourcePin)
36   Вызывает InSourcePin->Modify()
39 Объявляет — UEdGraphNode* ResultNode = DuplicateObject<UEdGraphNode>(TemplateNode, InParentGraph);
40 Вызывает check(ResultNode)
41 Вызывает ResultNode->SetFlags(RF_Transactional)
43 Вызывает InParentGraph->AddNode(ResultNode, /*bUserAction*/true, bInSelectNewNode)
45 Вызывает ResultNode->CreateNewGuid()
46 Вызывает ResultNode->PostPlacedNewNode()
47 Вызывает ResultNode->AllocateDefaultPins()
48 Вызывает ResultNode->AutowireNewNode(InSourcePin)
50 Записывает в ResultNode->NodePosX значение static_cast<int32>(InLocation.X)
51 Записывает в ResultNode->NodePosY значение static_cast<int32>(InLocation.Y)
52 Вызывает ResultNode->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
54 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(InParentGraph);
55 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
57 Возвращает ResultNode
```

<a id="sym-904208"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.cpp, строка 60 · function

```
void UE::SceneState::Graph::FStateMachineAction_NewNode::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 60–64

```
62 Вызывает FEdGraphSchemaAction::AddReferencedObjects(InCollector)
63 Вызывает InCollector.AddReferencedObject(TemplateNode)
```

<a id="sym-904209"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.h, строка 13 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-904210"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.h, строка 15 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode(UEdGraphNode * InTemplateNode)
```

[Разбор связанной реализации](symbols-0905.md#sym-904205)

<a id="sym-904211"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.h, строка 17 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewNode::FStateMachineAction_NewNode(UEdGraphNode * InTemplateNode,const FText & InNodeCategory,const FText & InMenuDesc,const FText & InTooltip,int32 InGrouping)
```

[Разбор связанной реализации](symbols-0905.md#sym-904206)

<a id="sym-904212"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.h, строка 20 · prototype

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewNode::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0905.md#sym-904207)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-904213"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.h, строка 21 · prototype

```
void UE::SceneState::Graph::FStateMachineAction_NewNode::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0905.md#sym-904208)

<a id="sym-904214"></a>

## UE::SceneState::Graph::FStateMachineAction_NewNode::SpawnNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewNode.h, строка 25 · function

```
InNodeType * UE::SceneState::Graph::FStateMachineAction_NewNode::SpawnNode(UEdGraph * InParentGraph,InNodeType * InNewNode,UEdGraphPin * InSourcePin,const UE::Slate::FDeprecateVector2DParameter & InLocation=FVector2f::ZeroVector,bool bInSelectNewNode=true)
```

AST · строки 25–28

```
27 Возвращает Cast<InNodeType>(FStateMachineAction_NewNode(InNewNode).PerformAction(InParentGraph, InSourcePin, InLocation, bInSelectNewNode))
```

<a id="sym-904215"></a>

## UE::SceneState::Graph::FStateMachineAction_NewTask::FStateMachineAction_NewTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewTask.cpp, строка 10 · function

```
UE::SceneState::Graph::FStateMachineAction_NewTask::FStateMachineAction_NewTask(const UScriptStruct * InTaskStruct,int32 InSectionId)
```

AST · строки 10–19

```
11 Инициализирует — : TaskStruct(InTaskStruct)
13 Записывает в SectionID значение InSectionId
15 Вызывает UpdateSearchData(InTaskStruct->GetDisplayNameText() , InTaskStruct->GetToolTipText() , FText::FromString(InTaskStruct->GetMetaData(TEXT("Category"))) , FText::GetEmpty())
```

<a id="sym-904216"></a>

## UE::SceneState::Graph::FStateMachineAction_NewTask::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewTask.cpp, строка 21 · function

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewTask::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode)
```

AST · строки 21–27

```
23 Объявляет — USceneStateMachineTaskNode* TaskNodeTemplate = NewObject<USceneStateMachineTaskNode>();
24 Вызывает TaskNodeTemplate->SetTaskStruct(TaskStruct)
26 Возвращает FStateMachineAction_NewNode::SpawnNode<USceneStateMachineTaskNode>(InParentGraph, TaskNodeTemplate, InSourcePin, InLocation)
```

<a id="sym-904217"></a>

## UE::SceneState::Graph::FStateMachineAction_NewTask::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewTask.cpp, строка 29 · function

```
void UE::SceneState::Graph::FStateMachineAction_NewTask::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 29–33

```
31 Вызывает FEdGraphSchemaAction::AddReferencedObjects(InCollector)
32 Вызывает InCollector.AddReferencedObject(TaskStruct)
```

<a id="sym-904218"></a>

## UE::SceneState::Graph::FStateMachineAction_NewTask::FStateMachineAction_NewTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewTask.h, строка 13 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewTask::FStateMachineAction_NewTask()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-904219"></a>

## UE::SceneState::Graph::FStateMachineAction_NewTask::FStateMachineAction_NewTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewTask.h, строка 15 · prototype

```
UE::SceneState::Graph::FStateMachineAction_NewTask::FStateMachineAction_NewTask(const UScriptStruct * InTaskStruct,int32 InSectionId)
```

[Разбор связанной реализации](symbols-0905.md#sym-904215)

<a id="sym-904220"></a>

## UE::SceneState::Graph::FStateMachineAction_NewTask::PerformAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewTask.h, строка 18 · prototype

```
UEdGraphNode * UE::SceneState::Graph::FStateMachineAction_NewTask::PerformAction(UEdGraph * InParentGraph,UEdGraphPin * InSourcePin,const FVector2f & InLocation,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0905.md#sym-904216)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-904221"></a>

## UE::SceneState::Graph::FStateMachineAction_NewTask::AddReferencedObjects

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineAction_NewTask.h, строка 19 · prototype

```
void UE::SceneState::Graph::FStateMachineAction_NewTask::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0905.md#sym-904217)

<a id="sym-904222"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::FStateMachineAction_Node

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineNodeAction.cpp, строка 11 · function

```
UE::SceneState::Graph::FStateMachineAction_Node::FStateMachineAction_Node(const FArguments & InArgs)
```

AST · строки 11–20

```
13 Записывает в NodeWeak значение InArgs.Node
14 Записывает в SectionID значение InArgs.SectionID
16 Если (InArgs.Node)
18   Вызывает UpdateSearchData(FText::FromName(InArgs.Node->GetNodeName()), FText(), InArgs.Category, FText())
```

<a id="sym-904223"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::StaticGetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineNodeAction.cpp, строка 22 · function

```
FName UE::SceneState::Graph::FStateMachineAction_Node::StaticGetTypeId()
```

AST · строки 22–26

```
24 Объявляет — static FName Type = TEXT("UE::SceneState::Graph::FBlueprintAction_StateMachineNode");
25 Возвращает Type
```

<a id="sym-904224"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::IsParentable

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineNodeAction.cpp, строка 28 · function

```
bool UE::SceneState::Graph::FStateMachineAction_Node::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-904225"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::CanBeRenamed

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineNodeAction.cpp, строка 33 · function

```
bool UE::SceneState::Graph::FStateMachineAction_Node::CanBeRenamed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-904226"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::GetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineNodeAction.cpp, строка 38 · function

```
FName UE::SceneState::Graph::FStateMachineAction_Node::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает StaticGetTypeId()
```

<a id="sym-904227"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::GetPersistentItemDefiningObject

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Actions/SceneStateMachineNodeAction.cpp, строка 43 · function

```
FEdGraphSchemaActionDefiningObject UE::SceneState::Graph::FStateMachineAction_Node::GetPersistentItemDefiningObject() const
```

AST · строки 43–50

```
45 Если (USceneStateMachineNode* Node = NodeWeak.Get())
47   Возвращает FEdGraphSchemaActionDefiningObject(Node->GetOuter())
49 Возвращает FEdGraphSchemaActionDefiningObject(nullptr)
```

<a id="sym-904228"></a>

## USceneStateMachineConduitNode::USceneStateMachineConduitNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 10 · function

```
USceneStateMachineConduitNode::USceneStateMachineConduitNode()
```

AST · строки 10–16

```
12 Записывает в NodeName значение TEXT("Conduit")
13 Записывает в NodeType значение UE::SceneState::Graph::EStateMachineNodeType::Conduit
15 Записывает в bCanRenameNode значение true
```

<a id="sym-904229"></a>

## USceneStateMachineConduitNode::CreateBoundGraphInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 18 · function

```
UEdGraph * USceneStateMachineConduitNode::CreateBoundGraphInternal()
```

AST · строки 18–29

```
20 Объявляет — UEdGraph* NewGraph = FBlueprintEditorUtils::CreateNewGraph(this , NAME_None , USceneStateConduitGraph::StaticClass() , USceneStateConduitGraphSchema::StaticClass());
25 Вызывает check(NewGraph)
27 Вызывает FEdGraphUtilities::RenameGraphToNameOrCloseToName(NewGraph, TEXT("ConduitGraph"))
28 Возвращает NewGraph
```

<a id="sym-904230"></a>

## USceneStateMachineConduitNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 31 · function

```
void USceneStateMachineConduitNode::AllocateDefaultPins()
```

AST · строки 31–38

```
33 Объявляет — UEdGraphPin* InputPin = CreatePin(EGPD_Input, USceneStateMachineGraphSchema::PC_Transition, USceneStateMachineGraphSchema::PN_In);
34 Вызывает check(InputPin)
35 Записывает в InputPin->bHidden значение true
37 Вызывает CreatePin(EGPD_Output, USceneStateMachineGraphSchema::PC_Transition, USceneStateMachineGraphSchema::PN_Out)
```

<a id="sym-904231"></a>

## USceneStateMachineConduitNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 40 · function

```
bool USceneStateMachineConduitNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-904232"></a>

## USceneStateMachineConduitNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 45 · function

```
void USceneStateMachineConduitNode::PostPasteNode()
```

AST · строки 45–54

```
47 Вызывает GenerateNewNodeName()
50 Вызывает ConditionallyCreateBoundGraph()
51 Вызывает check(GetBoundGraph())
53 Вызывает Super::PostPasteNode()
```

<a id="sym-904233"></a>

## USceneStateMachineConduitNode::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 56 · function

```
void USceneStateMachineConduitNode::PostPlacedNewNode()
```

AST · строки 56–61

```
58 Вызывает Super::PostPlacedNewNode()
59 Вызывает GenerateNewNodeName()
60 Вызывает ConditionallyCreateBoundGraph()
```

<a id="sym-904234"></a>

## USceneStateMachineConduitNode::GetTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 63 · function

```
FText USceneStateMachineConduitNode::GetTitle() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::Type::MenuTitle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetNodeTitle(ENodeTitleType::Type::MenuTitle)
```

<a id="sym-904235"></a>

## USceneStateMachineConduitNode::IsBoundToGraphLifetime

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 68 · function

```
bool USceneStateMachineConduitNode::IsBoundToGraphLifetime(UEdGraph & InGraph) const
```

AST · строки 68–71

```
70 Возвращает &InGraph == GetBoundGraph()
```

<a id="sym-904236"></a>

## USceneStateMachineConduitNode::AsNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineConduitNode.cpp, строка 73 · function

```
UEdGraphNode * USceneStateMachineConduitNode::AsNode()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 73–76

```
75 Возвращает this
```

<a id="sym-904237"></a>

## USceneStateMachineEntryNode::USceneStateMachineEntryNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineEntryNode.cpp, строка 9 · function

```
USceneStateMachineEntryNode::USceneStateMachineEntryNode()
```

AST · строки 9–13

```
11 Записывает в NodeName значение TEXT("Entry")
12 Записывает в NodeType значение UE::SceneState::Graph::EStateMachineNodeType::Entry
```

<a id="sym-904238"></a>

## USceneStateMachineEntryNode::GetStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineEntryNode.cpp, строка 15 · function

```
USceneStateMachineStateNode * USceneStateMachineEntryNode::GetStateNode() const
```

AST · строки 15–31

```
17 Объявляет — UEdGraphPin* OutputPin = GetOutputPin();
18 Если (!OutputPin || OutputPin->LinkedTo.IsEmpty())
20   Возвращает nullptr
23 Вызывает ensure(OutputPin->LinkedTo.Num() == 1)
25 Если (UEdGraphPin* LinkedPin = OutputPin->LinkedTo[0])
27   Возвращает Cast<USceneStateMachineStateNode>(LinkedPin->GetOwningNode())
30 Возвращает nullptr
```

<a id="sym-904239"></a>

## USceneStateMachineEntryNode::GetInputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineEntryNode.cpp, строка 33 · function

```
UEdGraphPin * USceneStateMachineEntryNode::GetInputPin() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–36

```
35 Возвращает nullptr
```

<a id="sym-904240"></a>

## USceneStateMachineEntryNode::GetOutputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineEntryNode.cpp, строка 38 · function

```
UEdGraphPin * USceneStateMachineEntryNode::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 38–41

```
40 Возвращает Pins[0]
```

<a id="sym-904241"></a>

## USceneStateMachineEntryNode::HasValidPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineEntryNode.cpp, строка 43 · function

```
bool USceneStateMachineEntryNode::HasValidPins() const
```

AST · строки 43–46

```
45 Возвращает !!GetOutputPin()
```

<a id="sym-904242"></a>

## USceneStateMachineEntryNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineEntryNode.cpp, строка 48 · function

```
void USceneStateMachineEntryNode::AllocateDefaultPins()
```

AST · строки 48–51

```
50 Вызывает CreatePin(EGPD_Output, USceneStateMachineGraphSchema::PC_Transition, TEXT("Entry"))
```

<a id="sym-904243"></a>

## USceneStateMachineExitNode::USceneStateMachineExitNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineExitNode.cpp, строка 6 · function

```
USceneStateMachineExitNode::USceneStateMachineExitNode()
```

AST · строки 6–10

```
8 Записывает в NodeName значение TEXT("Exit")
9 Записывает в NodeType значение UE::SceneState::Graph::EStateMachineNodeType::Exit
```

<a id="sym-904244"></a>

## USceneStateMachineExitNode::GetInputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineExitNode.cpp, строка 12 · function

```
UEdGraphPin * USceneStateMachineExitNode::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 12–15

```
14 Возвращает Pins[0]
```

<a id="sym-904245"></a>

## USceneStateMachineExitNode::GetOutputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineExitNode.cpp, строка 17 · function

```
UEdGraphPin * USceneStateMachineExitNode::GetOutputPin() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 17–20

```
19 Возвращает nullptr
```

<a id="sym-904246"></a>

## USceneStateMachineExitNode::HasValidPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineExitNode.cpp, строка 22 · function

```
bool USceneStateMachineExitNode::HasValidPins() const
```

AST · строки 22–25

```
24 Возвращает !!GetInputPin()
```

<a id="sym-904247"></a>

## USceneStateMachineExitNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineExitNode.cpp, строка 27 · function

```
void USceneStateMachineExitNode::AllocateDefaultPins()
```

AST · строки 27–30

```
29 Вызывает CreatePin(EGPD_Input, USceneStateMachineGraphSchema::PC_Transition, TEXT("Exit"))
```

<a id="sym-904248"></a>

## USceneStateMachineNode::GatherTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 12 · function

```
TArray<USceneStateMachineTransitionNode * > USceneStateMachineNode::GatherTransitions(bool bInSortList) const
```

AST · строки 12–44

```
14 Объявляет — TArray<USceneStateMachineTransitionNode*> Transitions;
16 Объявляет — UEdGraphPin* OutputPin = GetOutputPin();
17 Вызывает check(OutputPin)
20 Вызывает Transitions.Reserve(OutputPin->LinkedTo.Num())
23 Перебор — for (UEdGraphPin* Link : OutputPin->LinkedTo)
25   Вызывает check(Link)
26   Если (USceneStateMachineTransitionNode* Transition = Cast<USceneStateMachineTransitionNode>(Link->GetOwningNode()))
28     Вызывает checkSlow(Transition->GetSourceNode() == this)
29     Вызывает Transitions.Add(Transition)
34 Если (bInSortList)
36   Вызывает Transitions.StableSort( [](const USceneStateMachineTransitionNode& A, const USceneStateMachineTransitionNode& B) { return A.GetPriority() < B.GetPriority(); })
43 Возвращает Transitions
```

<a id="sym-904249"></a>

## USceneStateMachineNode::GatherTransitions::__anon9dad73030102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 38 · function

```
USceneStateMachineNode::GatherTransitions::__anon9dad73030102(const USceneStateMachineTransitionNode& A, const USceneStateMachineTransitionNode& B)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Возвращает A.GetPriority() < B.GetPriority()
```

<a id="sym-904250"></a>

## USceneStateMachineNode::GetBoundGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 46 · function

```
UEdGraph * USceneStateMachineNode::GetBoundGraph() const
```

AST · строки 46–53

```
48 Если (BoundGraphs.IsEmpty())
50   Возвращает nullptr
52 Возвращает BoundGraphs[0]
```

<a id="sym-904251"></a>

## USceneStateMachineNode::ConditionallyCreateBoundGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 55 · function

```
bool USceneStateMachineNode::ConditionallyCreateBoundGraph()
```

AST · строки 55–83

```
57 Вызывает CleanInvalidBoundGraphs()
60 Если (!BoundGraphs.IsEmpty())
62   Возвращает false
65 Объявляет — UEdGraph* BoundGraph = CreateBoundGraphInternal();
66 Если (!BoundGraph)
68   Возвращает false
71 Вызывает BoundGraphs.Add(BoundGraph)
74 Объявляет — const UEdGraphSchema* Schema = BoundGraph->GetSchema();
75 Вызывает check(Schema)
76 Вызывает Schema->CreateDefaultNodesForGraph(*BoundGraph)
79 Объявляет — UEdGraph* ParentGraph = GetGraph();
80 Вызывает check(ParentGraph)
81 Вызывает ParentGraph->SubGraphs.AddUnique(BoundGraph)
82 Возвращает true
```

<a id="sym-904252"></a>

## USceneStateMachineNode::CleanInvalidBoundGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 85 · function

```
void USceneStateMachineNode::CleanInvalidBoundGraphs()
```

AST · строки 85–107

```
87 Вызывает BoundGraphs.RemoveAll( [This = this](UEdGraph* InBoundGraph) { // Remove nulls if (!InBoundGraph) { return true; } // Remove graphs that aren't outered to this node if (InBoundGraph->GetOuter() != This) { if (UEdGraph* ParentGraph = InBoundGraph->GetTypedOuter<UEdGraph>()) { ParentGraph->SubGraphs.Remove(InBoundGraph); } return true; } return false; })
```

<a id="sym-904253"></a>

## USceneStateMachineNode::CleanInvalidBoundGraphs::__anon9dad73030202

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 89 · function

```
USceneStateMachineNode::CleanInvalidBoundGraphs::__anon9dad73030202(UEdGraph* InBoundGraph)
```

Лямбда AST · строки 89–106

```
88 Захват лямбды — [This = this]
91 Если (!InBoundGraph)
93   Возвращает true
97 Если (InBoundGraph->GetOuter() != This)
99   Если (UEdGraph* ParentGraph = InBoundGraph->GetTypedOuter<UEdGraph>())
101     Вызывает ParentGraph->SubGraphs.Remove(InBoundGraph)
103   Возвращает true
105 Возвращает false
```

<a id="sym-904254"></a>

## USceneStateMachineNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 109 · function

```
void USceneStateMachineNode::PostPasteNode()
```

AST · строки 109–136

```
111 Вызывает Super::PostPasteNode()
113 Вызывает CleanInvalidBoundGraphs()
115 Перебор — for (UEdGraph* BoundGraph : BoundGraphs)
117   Перебор — for (UEdGraphNode* GraphNode : BoundGraph->Nodes)
119     Вызывает GraphNode->CreateNewGuid()
120     Вызывает GraphNode->PostPasteNode()
121     Вызывает GraphNode->ReconstructNode()
125   Если (UEdGraph* ParentGraph = GetGraph())
127     Вызывает ParentGraph->SubGraphs.AddUnique(BoundGraph)
131   Вызывает BoundGraph->SetFlags(RF_Transactional)
134 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
135 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-904255"></a>

## USceneStateMachineNode::OnRenameNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 138 · function

```
void USceneStateMachineNode::OnRenameNode(const FString & InNodeName)
```

AST · строки 138–141

```
140 Записывает в NodeName значение *InNodeName
```

<a id="sym-904256"></a>

## USceneStateMachineNode::AutowireNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 143 · function

```
void USceneStateMachineNode::AutowireNewNode(UEdGraphPin * InSourcePin)
```

AST · строки 143–161

```
145 Если (!InSourcePin)
147   Завершает вызов без значения
150 Объявляет — UEdGraphPin* const InputPin = GetInputPin();
151 Если (!InputPin)
153   Завершает вызов без значения
156 Объявляет — const UEdGraphSchema* Schema = GetSchema();
157 Если (Schema && Schema->TryCreateConnection(InSourcePin, InputPin))
159   Вызывает NodeConnectionListChanged()
```

<a id="sym-904257"></a>

## USceneStateMachineNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 163 · function

```
FText USceneStateMachineNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

Возвращает результат FText::FromName с аргументами NodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает FText::FromName(NodeName)
```

<a id="sym-904258"></a>

## USceneStateMachineNode::DestroyNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 168 · function

```
void USceneStateMachineNode::DestroyNode()
```

AST · строки 168–180

```
170 Вызывает Super::DestroyNode()
172 Перебор — for (UEdGraph* BoundGraph : BoundGraphs)
174   Вызывает UE::SceneState::Graph::RemoveGraph(BoundGraph)
176 Вызывает BoundGraphs.Reset()
178 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
179 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-904259"></a>

## USceneStateMachineNode::GetSubGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 182 · function

```
TArray<UEdGraph * > USceneStateMachineNode::GetSubGraphs() const
```

AST · строки 182–185

```
184 Возвращает BoundGraphs
```

<a id="sym-904260"></a>

## USceneStateMachineNode::GetJumpTargetForDoubleClick

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 187 · function

```
UObject * USceneStateMachineNode::GetJumpTargetForDoubleClick() const
```

AST · строки 187–190

```
189 Возвращает !BoundGraphs.IsEmpty() ? BoundGraphs[0] : nullptr
```

<a id="sym-904261"></a>

## USceneStateMachineNode::CanJumpToDefinition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 192 · function

```
bool USceneStateMachineNode::CanJumpToDefinition() const
```

AST · строки 192–195

```
194 Возвращает !!GetJumpTargetForDoubleClick()
```

<a id="sym-904262"></a>

## USceneStateMachineNode::JumpToDefinition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 197 · function

```
void USceneStateMachineNode::JumpToDefinition() const
```

AST · строки 197–203

```
199 Если (UObject* HyperlinkTarget = GetJumpTargetForDoubleClick())
201   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(HyperlinkTarget)
```

<a id="sym-904263"></a>

## USceneStateMachineNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 205 · function

```
bool USceneStateMachineNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * InSchema) const
```

AST · строки 205–209

```
207 Вызывает check(InSchema)
208 Возвращает InSchema->IsA<USceneStateMachineGraphSchema>()
```

<a id="sym-904264"></a>

## USceneStateMachineNode::MakeNameValidator

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 211 · function

```
TSharedPtr<INameValidatorInterface> USceneStateMachineNode::MakeNameValidator() const
```

AST · строки 211–214

```
213 Возвращает MakeShared<UE::SceneState::Graph::FStateMachineNodeNameValidator>(this)
```

<a id="sym-904265"></a>

## USceneStateMachineNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 216 · function

```
void USceneStateMachineNode::PostLoad()
```

AST · строки 216–220

```
218 Вызывает Super::PostLoad()
219 Вызывает CleanInvalidBoundGraphs()
```

<a id="sym-904266"></a>

## USceneStateMachineNode::HidePins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 222 · function

```
void USceneStateMachineNode::HidePins(TConstArrayView<FName> InPinNames)
```

AST · строки 222–231

```
224 Перебор — for (FName PinName : InPinNames)
226   Если (UEdGraphPin* Pin = FindPin(PinName))
228     Записывает в Pin->bHidden значение true
```

<a id="sym-904267"></a>

## USceneStateMachineNode::GenerateNewNodeName

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNode.cpp, строка 233 · function

```
void USceneStateMachineNode::GenerateNewNodeName()
```

AST · строки 233–240

```
235 Объявляет — const TSharedRef<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this).ToSharedRef();
237 Объявляет — FString NewNodeName = NodeName.GetPlainNameString();
238 Вызывает NameValidator->FindValidString(NewNodeName)
239 Записывает в NodeName значение *NewNodeName
```

<a id="sym-904268"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.cpp, строка 11 · function

```
UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator(const USceneStateMachineNode * InNodeToValidate)
```

AST · строки 11–37

```
13 Вызывает check(InNodeToValidate)
16 Объявляет — auto IsNodeRelevant = [NodeType = InNodeToValidate->GetNodeType()](const USceneStateMachineNode* InStateMachineNode) { return InStateMachineNode && InStateMachineNode->GetNodeType() == NodeType; };
21 Объявляет — const USceneStateMachineGraph* Graph = CastChecked<USceneStateMachineGraph>(InNodeToValidate->GetOuter());
23 Вызывает Names.Reserve(Algo::CountIf(Graph->Nodes, [&IsNodeRelevant](const UEdGraphNode* InNode) { return IsNodeRelevant(Cast<USceneStateMachineNode>(InNode)); }))
29 Перебор — for (const UEdGraphNode* Node : Graph->Nodes)
31   Объявляет — const USceneStateMachineNode* StateMachineNode = Cast<USceneStateMachineNode>(Node);
32   Если (IsNodeRelevant(StateMachineNode))
34     Вызывает Names.Add(StateMachineNode->GetNodeName())
```

<a id="sym-904269"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator::__anon1b478bea0102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.cpp, строка 17 · function

```
UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator::__anon1b478bea0102(const USceneStateMachineNode* InStateMachineNode)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [NodeType = InNodeToValidate->GetNodeType()]
18 Возвращает InStateMachineNode && InStateMachineNode->GetNodeType() == NodeType
```

<a id="sym-904270"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator::__anon1b478bea0202

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.cpp, строка 25 · function

```
UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator::__anon1b478bea0202(const UEdGraphNode* InNode)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&IsNodeRelevant]
26 Возвращает IsNodeRelevant(Cast<USceneStateMachineNode>(InNode))
```

<a id="sym-904271"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.cpp, строка 39 · function

```
EValidatorResult UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid(const FName & InName,bool bInOriginal)
```

AST · строки 39–52

```
41 Если (InName.IsNone())
43   Возвращает EValidatorResult::EmptyName
46 Если (Names.Contains(InName))
48   Возвращает EValidatorResult::AlreadyInUse
51 Возвращает EValidatorResult::Ok
```

<a id="sym-904272"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.cpp, строка 54 · function

```
EValidatorResult UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid(const FString & InName,bool bInOriginal)
```

AST · строки 54–57

```
56 Возвращает IsValid(FName(InName), bInOriginal)
```

<a id="sym-904273"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.h, строка 17 · prototype

```
UE::SceneState::Graph::FStateMachineNodeNameValidator::FStateMachineNodeNameValidator(const USceneStateMachineNode * InNodeToValidate)
```

[Разбор связанной реализации](symbols-0905.md#sym-904268)

<a id="sym-904274"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.h, строка 21 · prototype

```
EValidatorResult UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid(const FName & InName,bool bInOriginal)
```

[Разбор связанной реализации](symbols-0905.md#sym-904271)

Комментарий исходника

```
~ Begin INameValidatorInterface
```

<a id="sym-904275"></a>

## UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineNodeNameValidator.h, строка 22 · prototype

```
EValidatorResult UE::SceneState::Graph::FStateMachineNodeNameValidator::IsValid(const FString & InName,bool bInOriginal)
```

[Разбор связанной реализации](symbols-0905.md#sym-904272)

<a id="sym-904276"></a>

## USceneStateMachineStateNode::USceneStateMachineStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 13 · function

```
USceneStateMachineStateNode::USceneStateMachineStateNode()
```

AST · строки 13–19

```
15 Записывает в NodeName значение TEXT("State")
16 Записывает в NodeType значение UE::SceneState::Graph::EStateMachineNodeType::State
18 Записывает в bCanRenameNode значение true
```

<a id="sym-904277"></a>

## USceneStateMachineStateNode::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 21 · function

```
TMulticastDelegate<void (USceneStateMachineStateNode *)>::RegistrationType & USceneStateMachineStateNode::OnParametersChanged()
```

Границы Ctags · строки 21–24

```
23 Возвращает OnParametersChangedDelegate
```

<a id="sym-904278"></a>

## USceneStateMachineStateNode::NotifyParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 26 · function

```
void USceneStateMachineStateNode::NotifyParametersChanged()
```

Передаёт управление OnParametersChangedDelegate.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает OnParametersChangedDelegate.Broadcast(this)
```

<a id="sym-904279"></a>

## USceneStateMachineStateNode::GetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 31 · function

```
TOptional<uint16> USceneStateMachineStateNode::GetCompiledIndex() const
```

AST · строки 31–34

```
33 Возвращает CompiledIndex
```

<a id="sym-904280"></a>

## USceneStateMachineStateNode::SetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 36 · function

```
void USceneStateMachineStateNode::SetCompiledIndex(uint16 InCompiledIndex)
```

Выполняет присваивание CompiledIndex из InCompiledIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в CompiledIndex значение InCompiledIndex
```

<a id="sym-904281"></a>

## USceneStateMachineStateNode::FindEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 41 · function

```
bool USceneStateMachineStateNode::FindEventHandlerId(const FSceneStateEventSchemaHandle & InEventSchemaHandle,FGuid & OutHandlerId) const
```

AST · строки 41–53

```
43 Перебор — for (const FSceneStateEventHandler& EventHandler : EventHandlers)
45   Если (EventHandler.GetEventSchemaHandle() == InEventSchemaHandle)
47     Записывает в OutHandlerId значение EventHandler.GetHandlerId()
48     Возвращает true
52 Возвращает false
```

<a id="sym-904282"></a>

## USceneStateMachineStateNode::HasValidPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 55 · function

```
bool USceneStateMachineStateNode::HasValidPins() const
```

AST · строки 55–58

```
57 Возвращает Super::HasValidPins() && GetTaskPin()
```

<a id="sym-904283"></a>

## USceneStateMachineStateNode::CreateBoundGraphInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 60 · function

```
UEdGraph * USceneStateMachineStateNode::CreateBoundGraphInternal()
```

AST · строки 60–71

```
62 Объявляет — UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(this , TEXT("SceneStateMachine") , USceneStateMachineGraph::StaticClass() , USceneStateMachineGraphSchema::StaticClass());
67 Вызывает check(NewGraph)
69 Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(NewGraph, FNameValidatorFactory::MakeValidator(this), TEXT("SubStateMachine"))
70 Возвращает NewGraph
```

<a id="sym-904284"></a>

## USceneStateMachineStateNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 73 · function

```
void USceneStateMachineStateNode::AllocateDefaultPins()
```

AST · строки 73–81

```
75 Вызывает CreatePin(EGPD_Input, USceneStateMachineGraphSchema::PC_Transition, USceneStateMachineGraphSchema::PN_In)
76 Вызывает CreatePin(EGPD_Output, USceneStateMachineGraphSchema::PC_Transition, USceneStateMachineGraphSchema::PN_Out)
77 Вызывает CreatePin(EGPD_Output, USceneStateMachineGraphSchema::PC_Task, USceneStateMachineGraphSchema::PN_Task)
80 Вызывает HidePins(MakeArrayView(&USceneStateMachineGraphSchema::PN_In, 1))
```

<a id="sym-904285"></a>

## USceneStateMachineStateNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 83 · function

```
bool USceneStateMachineStateNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-904286"></a>

## USceneStateMachineStateNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 88 · function

```
void USceneStateMachineStateNode::PostPasteNode()
```

AST · строки 88–92

```
90 Вызывает Super::PostPasteNode()
91 Вызывает GenerateNewNodeName()
```

<a id="sym-904287"></a>

## USceneStateMachineStateNode::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 94 · function

```
void USceneStateMachineStateNode::PostPlacedNewNode()
```

AST · строки 94–98

```
96 Вызывает Super::PostPlacedNewNode()
97 Вызывает GenerateNewNodeName()
```

<a id="sym-904288"></a>

## USceneStateMachineStateNode::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 100 · function

```
void USceneStateMachineStateNode::PostInitProperties()
```

AST · строки 100–108

```
102 Вызывает Super::PostInitProperties()
104 Если (!IsTemplate())
106   Записывает в ParametersId значение FGuid::NewGuid()
```

<a id="sym-904289"></a>

## USceneStateMachineStateNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 110 · function

```
void USceneStateMachineStateNode::PostLoad()
```

AST · строки 110–124

```
112 Вызывает Super::PostLoad()
115 Вызывает HidePins(MakeArrayView(&USceneStateMachineGraphSchema::PN_In, 1))
118 Если (MainGraph && MainGraph->GetOuter() == this)
120   Вызывает BoundGraphs.Empty(0)
121   Вызывает BoundGraphs.Add(MainGraph)
123 Записывает в MainGraph значение nullptr
```

<a id="sym-904290"></a>

## USceneStateMachineStateNode::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 126 · function

```
void USceneStateMachineStateNode::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 126–130

```
128 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
129 Вызывает GenerateNewParametersId()
```

<a id="sym-904291"></a>

## USceneStateMachineStateNode::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 132 · function

```
void USceneStateMachineStateNode::PostEditImport()
```

AST · строки 132–136

```
134 Вызывает Super::PostEditImport()
135 Вызывает GenerateNewParametersId()
```

<a id="sym-904292"></a>

## USceneStateMachineStateNode::GenerateNewParametersId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineStateNode.cpp, строка 138 · function

```
void USceneStateMachineStateNode::GenerateNewParametersId()
```

AST · строки 138–143

```
140 Объявляет — const FGuid OldParametersId = ParametersId;
141 Записывает в ParametersId значение FGuid::NewGuid()
142 Вызывает UE::SceneState::HandleStructIdChanged(*this, OldParametersId, ParametersId)
```

<a id="sym-904293"></a>

## USceneStateMachineTaskNode::USceneStateMachineTaskNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 18 · function

```
USceneStateMachineTaskNode::USceneStateMachineTaskNode()
```

AST · строки 18–25

```
20 Записывает в NodeName значение NAME_None
21 Записывает в NodeType значение UE::SceneState::Graph::EStateMachineNodeType::Task
22 Записывает в bCanRenameNode значение true
24 Вызывает UE::SceneState::OnStructIdChanged.AddUObject(this, &USceneStateMachineTaskNode::OnStructIdChanged)
```

<a id="sym-904294"></a>

## USceneStateMachineTaskNode::SetTaskStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 27 · function

```
bool USceneStateMachineTaskNode::SetTaskStruct(const UScriptStruct * InTaskStruct)
```

AST · строки 27–43

```
29 Если (Task.GetScriptStruct() != InTaskStruct)
31   Если (InTaskStruct)
33     Вызывает Task.InitializeAsScriptStruct(InTaskStruct)
35   Иначе
37     Вызывает Task.Reset()
39   Вызывает OnTaskChanged()
40   Возвращает true
42 Возвращает false
```

<a id="sym-904295"></a>

## USceneStateMachineTaskNode::SetTaskBlueprintClass

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 45 · function

```
void USceneStateMachineTaskNode::SetTaskBlueprintClass(TSubclassOf<USceneStateBlueprintableTask> InTaskClass)
```

AST · строки 45–62

```
47 Объявляет — bool bTaskChanged = false;
49 Если (Task.GetScriptStruct() != FSceneStateBlueprintableTaskWrapper::StaticStruct())
51   Вызывает Task.InitializeAsScriptStruct(FSceneStateBlueprintableTaskWrapper::StaticStruct())
52   Записывает в bTaskChanged значение true
55 Объявляет — FSceneStateBlueprintableTaskWrapper& TaskWrapper = Task.GetMutable<FSceneStateBlueprintableTaskWrapper>();
56 Обновляет bTaskChanged операцией |= с TaskWrapper.SetTaskClass(InTaskClass)
58 Если (bTaskChanged)
60   Вызывает OnTaskChanged()
```

<a id="sym-904296"></a>

## USceneStateMachineTaskNode::FindDataViewById

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 64 · function

```
bool USceneStateMachineTaskNode::FindDataViewById(const FGuid & InStructId,FStructView & OutDataView)
```

AST · строки 64–85

```
66 Если (TaskId == InStructId)
68   Записывает в OutDataView значение GetTaskInstance()
69   Возвращает true
72 Объявляет — const FSceneStateTask* ResolvedTask = Task.GetPtr<FSceneStateTask>();
73 Если (!ResolvedTask)
75   Возвращает false
78 Если (const FSceneStateTaskBindingExtension* BindingExtension = ResolvedTask->GetBindingExtension())
80   Объявляет — uint16 DataIndex;
81   Возвращает BindingExtension->FindDataById(GetTaskInstance(), InStructId, OutDataView, /*out*/DataIndex)
84 Возвращает false
```

<a id="sym-904297"></a>

## USceneStateMachineTaskNode::GetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 87 · function

```
TOptional<uint16> USceneStateMachineTaskNode::GetCompiledIndex() const
```

AST · строки 87–90

```
89 Возвращает CompiledIndex
```

<a id="sym-904298"></a>

## USceneStateMachineTaskNode::SetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 92 · function

```
void USceneStateMachineTaskNode::SetCompiledIndex(uint16 InCompiledIndex)
```

Выполняет присваивание CompiledIndex из InCompiledIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в CompiledIndex значение InCompiledIndex
```

<a id="sym-904299"></a>

## USceneStateMachineTaskNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 97 · function

```
void USceneStateMachineTaskNode::AllocateDefaultPins()
```

AST · строки 97–104

```
99 Вызывает CreatePin(EGPD_Input, USceneStateMachineGraphSchema::PC_Task, USceneStateMachineGraphSchema::PN_In)
100 Вызывает CreatePin(EGPD_Output, USceneStateMachineGraphSchema::PC_Task, USceneStateMachineGraphSchema::PN_Out)
103 Вызывает HidePins(MakeArrayView(&USceneStateMachineGraphSchema::PN_In, 1))
```

<a id="sym-904300"></a>

## USceneStateMachineTaskNode::OnRenameNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 106 · function

```
void USceneStateMachineTaskNode::OnRenameNode(const FString & InNodeName)
```

AST · строки 106–111

```
108 Вызывает Super::OnRenameNode(InNodeName)
109 Записывает в CachedTaskDisplayName значение FText::GetEmpty()
110 Вызывает OnPostEditTaskDelegate.Broadcast()
```

<a id="sym-904301"></a>

## USceneStateMachineTaskNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 113 · function

```
FText USceneStateMachineTaskNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

AST · строки 113–143

```
115 Если (CachedTaskDisplayName.IsEmpty())
117   Если (Task.IsValid())
119     Объявляет — const FSceneStateTaskDesc& TaskDesc = FSceneStateTaskDescRegistry::Get().GetTaskDesc(Task.GetScriptStruct());
120     Записывает в CachedTaskDisplayName значение TaskDesc.GetDisplayName(MakeContext())
122   Иначе
124     Записывает в CachedTaskDisplayName значение LOCTEXT("NodeTitle_InvalidTaskClass", "Invalid Task Class")
128 Если (NodeName.IsNone())
130   Возвращает CachedTaskDisplayName
133 Объявляет — const FText NodeNameText = FText::FromName(NodeName);
135 Если (InTitleType == ENodeTitleType::FullTitle && !NodeNameText.EqualTo(CachedTaskDisplayName))
137   Возвращает FText::FormatNamed(LOCTEXT("NodeTitle_Full", "{NodeName}\n{TaskDisplayName}") , TEXT("NodeName"), NodeNameText , TEXT("TaskDisplayName"), CachedTaskDisplayName)
142 Возвращает NodeNameText
```

<a id="sym-904302"></a>

## USceneStateMachineTaskNode::GetTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 145 · function

```
FText USceneStateMachineTaskNode::GetTooltipText() const
```

AST · строки 145–149

```
147 Объявляет — const FSceneStateTaskDesc& TaskDesc = FSceneStateTaskDescRegistry::Get().GetTaskDesc(Task.GetScriptStruct());
148 Возвращает TaskDesc.GetTooltip(MakeContext())
```

<a id="sym-904303"></a>

## USceneStateMachineTaskNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 151 · function

```
bool USceneStateMachineTaskNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–154

```
153 Возвращает true
```

<a id="sym-904304"></a>

## USceneStateMachineTaskNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 156 · function

```
void USceneStateMachineTaskNode::PostPasteNode()
```

AST · строки 156–160

```
158 Вызывает Super::PostPasteNode()
159 Вызывает GenerateNewTaskId()
```

<a id="sym-904305"></a>

## USceneStateMachineTaskNode::GetJumpTargetForDoubleClick

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 162 · function

```
UObject * USceneStateMachineTaskNode::GetJumpTargetForDoubleClick() const
```

AST · строки 162–166

```
164 Объявляет — const FSceneStateTaskDesc& TaskDesc = FSceneStateTaskDescRegistry::Get().GetTaskDesc(Task.GetScriptStruct());
165 Возвращает TaskDesc.GetJumpTarget(MakeContext())
```

<a id="sym-904306"></a>

## USceneStateMachineTaskNode::MakeNameValidator

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 168 · function

```
TSharedPtr<INameValidatorInterface> USceneStateMachineTaskNode::MakeNameValidator() const
```

AST · строки 168–171

```
170 Возвращает MakeShared<FDummyNameValidator>(EValidatorResult::Ok)
```

<a id="sym-904307"></a>

## USceneStateMachineTaskNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 173 · function

```
void USceneStateMachineTaskNode::PostLoad()
```

AST · строки 173–179

```
175 Вызывает Super::PostLoad()
178 Вызывает HidePins(MakeArrayView(&USceneStateMachineGraphSchema::PN_In, 1))
```

<a id="sym-904308"></a>

## USceneStateMachineTaskNode::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 181 · function

```
void USceneStateMachineTaskNode::BeginDestroy()
```

AST · строки 181–185

```
183 Вызывает Super::BeginDestroy()
184 Вызывает UE::SceneState::OnStructIdChanged.RemoveAll(this)
```

<a id="sym-904309"></a>

## USceneStateMachineTaskNode::PostEditChangeChainProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 187 · function

```
void USceneStateMachineTaskNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 187–210

```
189 Объявляет — using namespace UE::SceneState;
191 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
193 Записывает в CachedTaskDisplayName значение FText::GetEmpty()
195 Объявляет — const ETaskObjectType ChangedObject = GetChangedObject(InPropertyChangedEvent);
197 Если (ChangedObject != ETaskObjectType::None)
199   Вызывает OnTaskChanged()
203   Если (InPropertyChangedEvent.PropertyChain.Num() > 1)
205     Вызывает PostEditChangeTask(InPropertyChangedEvent, ChangedObject)
209 Вызывает OnPostEditTaskDelegate.Broadcast()
```

<a id="sym-904310"></a>

## USceneStateMachineTaskNode::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 212 · function

```
void USceneStateMachineTaskNode::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 212–221

```
214 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
216 Если (!bInDuplicateForPIE)
218   Вызывает GenerateNewTaskId()
219   Вызывает RebuildTaskInstance()
```

<a id="sym-904311"></a>

## USceneStateMachineTaskNode::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 223 · function

```
void USceneStateMachineTaskNode::PostEditImport()
```

AST · строки 223–228

```
225 Вызывает Super::PostEditImport()
226 Вызывает GenerateNewTaskId()
227 Вызывает RebuildTaskInstance()
```

<a id="sym-904312"></a>

## USceneStateMachineTaskNode::GetChangedObject

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 230 · function

```
UE::SceneState::ETaskObjectType USceneStateMachineTaskNode::GetChangedObject(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 230–259

```
232 Объявляет — using namespace UE::SceneState;
234 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* const MemberPropertyNode = InPropertyChangedEvent.PropertyChain.GetHead();
235 Если (!MemberPropertyNode)
237   Возвращает ETaskObjectType::None
240 Объявляет — const FProperty* const MemberProperty = MemberPropertyNode->GetValue();
241 Если (!MemberProperty)
243   Возвращает ETaskObjectType::None
246 Объявляет — const FName MemberPropertyName = MemberProperty->GetFName();
248 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(USceneStateMachineTaskNode, Task))
250   Возвращает ETaskObjectType::Task
253 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(USceneStateMachineTaskNode, TaskInstance))
255   Возвращает ETaskObjectType::TaskInstance
258 Возвращает ETaskObjectType::None
```

<a id="sym-904313"></a>

## USceneStateMachineTaskNode::PostEditChangeTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 261 · function

```
void USceneStateMachineTaskNode::PostEditChangeTask(FPropertyChangedChainEvent & InPropertyChangedEvent,UE::SceneState::ETaskObjectType InChangedObject)
```

AST · строки 261–298

```
263 Если (!TaskInstance.IsValid())
265   Завершает вызов без значения
268 Объявляет — FSceneStateTask* const ResolvedTask = Task.GetMutablePtr<FSceneStateTask>();
269 Если (!ResolvedTask)
271   Завершает вызов без значения
274 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* MemberPropertyNode = InPropertyChangedEvent.PropertyChain.GetHead();
275 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ChangedPropertyNode = InPropertyChangedEvent.PropertyChain.GetTail();
276 Если (!MemberPropertyNode || !ChangedPropertyNode)
278   Завершает вызов без значения
282 Записывает в MemberPropertyNode значение MemberPropertyNode->GetNextNode()
283 Если (!MemberPropertyNode)
285   Завершает вызов без значения
288 Объявляет — UE::SceneState::FTaskEditChange TaskEditChange;
289 Записывает в TaskEditChange.ChangeType значение InPropertyChangedEvent.ChangeType
290 Записывает в TaskEditChange.MemberProperty значение MemberPropertyNode->GetValue()
291 Записывает в TaskEditChange.Property значение ChangedPropertyNode->GetValue()
293 Записывает в TaskEditChange.Outer значение this
294 Записывает в TaskEditChange.ChangedObject значение InChangedObject
296 Объявляет — FStructView TaskInstanceView(TaskInstance.GetScriptStruct(), TaskInstance.GetMutableMemory());
297 Вызывает ResolvedTask->PostEditChange(TaskEditChange, TaskInstanceView)
```

<a id="sym-904314"></a>

## USceneStateMachineTaskNode::MakeContext

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 300 · function

```
FSceneStateTaskDescContext USceneStateMachineTaskNode::MakeContext() const
```

AST · строки 300–307

```
302 Объявляет — FSceneStateTaskDescContext Context;
303 Записывает в Context.Task значение Task
304 Записывает в Context.TaskInstance значение TaskInstance
305 Записывает в Context.ContextObject значение this
306 Возвращает Context
```

<a id="sym-904315"></a>

## USceneStateMachineTaskNode::MakeMutableContext

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 309 · function

```
FSceneStateTaskDescMutableContext USceneStateMachineTaskNode::MakeMutableContext()
```

AST · строки 309–316

```
311 Объявляет — FSceneStateTaskDescMutableContext Context;
312 Записывает в Context.Task значение Task
313 Записывает в Context.TaskInstance значение TaskInstance
314 Записывает в Context.ContextObject значение this
315 Возвращает Context
```

<a id="sym-904316"></a>

## USceneStateMachineTaskNode::RebuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 318 · function

```
void USceneStateMachineTaskNode::RebuildTaskInstance()
```

AST · строки 318–325

```
320 Если (const FSceneStateTask* ResolvedTask = Task.GetPtr<FSceneStateTask>())
322   Объявляет — FStructView TaskInstanceView(TaskInstance.GetScriptStruct(), TaskInstance.GetMutableMemory());
323   Вызывает ResolvedTask->BuildTaskInstance(this, TaskInstanceView)
```

<a id="sym-904317"></a>

## USceneStateMachineTaskNode::OnTaskChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 327 · function

```
void USceneStateMachineTaskNode::OnTaskChanged()
```

AST · строки 327–350

```
329 Если (const FSceneStateTask* ResolvedTask = Task.GetPtr<FSceneStateTask>())
331   Если (const UScriptStruct* InstanceDataType = ResolvedTask->GetTaskInstanceType())
333     Если (TaskInstance.GetScriptStruct() != InstanceDataType)
335       Вызывает TaskInstance.InitializeAsScriptStruct(InstanceDataType)
337       Объявляет — FStructView TaskInstanceView(TaskInstance.GetScriptStruct(), TaskInstance.GetMutableMemory());
338       Вызывает ResolvedTask->BuildTaskInstance(this, TaskInstanceView)
341   Иначе
343     Вызывает TaskInstance.Reset()
346 Иначе
348   Вызывает TaskInstance.Reset()
```

<a id="sym-904318"></a>

## USceneStateMachineTaskNode::OnStructIdChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 352 · function

```
void USceneStateMachineTaskNode::OnStructIdChanged(const UE::SceneState::FStructIdChange & InChange)
```

AST · строки 352–360

```
355 Если (IsIn(InChange.BindingOwner))
357   Объявляет — const FSceneStateTaskDesc& TaskDesc = FSceneStateTaskDescRegistry::Get().GetTaskDesc(Task.GetScriptStruct());
358   Вызывает TaskDesc.NotifyStructIdsChanged(MakeMutableContext(), InChange)
```

<a id="sym-904319"></a>

## USceneStateMachineTaskNode::GenerateNewTaskId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTaskNode.cpp, строка 362 · function

```
void USceneStateMachineTaskNode::GenerateNewTaskId()
```

AST · строки 362–368

```
364 Объявляет — const FGuid OldTaskId = TaskId;
365 Записывает в TaskId значение FGuid::NewGuid()
367 Вызывает UE::SceneState::HandleStructIdChanged(*this, OldTaskId, TaskId)
```

<a id="sym-904320"></a>

## USceneStateMachineTransitionNode::USceneStateMachineTransitionNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 15 · function

```
USceneStateMachineTransitionNode::USceneStateMachineTransitionNode()
```

AST · строки 15–19

```
17 Записывает в NodeName значение TEXT("Transition")
18 Записывает в NodeType значение UE::SceneState::Graph::EStateMachineNodeType::Transition
```

<a id="sym-904321"></a>

## USceneStateMachineTransitionNode::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 21 · function

```
USceneStateMachineTransitionNode::FOnParametersChanged::RegistrationType & USceneStateMachineTransitionNode::OnParametersChanged()
```

Границы Ctags · строки 21–24

```
23 Возвращает OnParametersChangedDelegate
```

<a id="sym-904322"></a>

## USceneStateMachineTransitionNode::NotifyParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 26 · function

```
void USceneStateMachineTransitionNode::NotifyParametersChanged()
```

Передаёт управление OnParametersChangedDelegate.Broadcast с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает OnParametersChangedDelegate.Broadcast(*this)
```

<a id="sym-904323"></a>

## USceneStateMachineTransitionNode::GetTransitionsToRelink

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 31 · function

```
TArray<USceneStateMachineTransitionNode * > USceneStateMachineTransitionNode::GetTransitionsToRelink(UEdGraphPin * InSourcePin,UEdGraphPin * InOldTargetPin,TConstArrayView<UEdGraphNode * > InSelectedGraphNodes)
```

AST · строки 31–99

```
33 Вызывает check(InSourcePin)
35 Объявляет — USceneStateMachineNode* SourceNode = Cast<USceneStateMachineNode>(InSourcePin->GetOwningNode());
36 Если (!SourceNode || !SourceNode->HasValidPins())
38   Возвращает {}
41 Вызывает check(InOldTargetPin)
43 Объявляет — USceneStateMachineTransitionNode* OldTransitionNode = Cast<USceneStateMachineTransitionNode>(InOldTargetPin->GetOwningNode());
44 Если (!OldTransitionNode)
46   Возвращает {}
50 Объявляет — TArray<USceneStateMachineTransitionNode*> TransitionNodes = SourceNode->GatherTransitions();
53 Объявляет — UEdGraphNode* OldTargetNode = OldTransitionNode->GetTargetNode();
56 Цикл — for (TArray<USceneStateMachineTransitionNode*>::TIterator Iter(TransitionNodes); Iter; ++Iter)
58   Объявляет — USceneStateMachineTransitionNode* CurrentTransition = *Iter;
59   Если (!CurrentTransition)
61     Переходит к следующей итерации — continue;
65   Объявляет — UEdGraphNode* TargetNode = CurrentTransition->GetTargetNode();
66   Если (TargetNode != OldTargetNode)
68     Вызывает Iter.RemoveCurrent()
73 Объявляет — TSet<USceneStateMachineTransitionNode*> SelectedTransitionNodes;
74 Вызывает SelectedTransitionNodes.Reserve(InSelectedGraphNodes.Num())
76 Перебор — for (UEdGraphNode* GraphNode : InSelectedGraphNodes)
78   Объявляет — USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(GraphNode);
80   Если (TransitionNode && TransitionNodes.Contains(TransitionNode))
82     Вызывает SelectedTransitionNodes.Add(TransitionNode)
86 Если (!SelectedTransitionNodes.IsEmpty())
88   Цикл — for (TArray<USceneStateMachineTransitionNode*>::TIterator Iter(TransitionNodes); Iter; ++Iter)
91     Если (!SelectedTransitionNodes.Contains(*Iter))
93       Вызывает Iter.RemoveCurrent()
98 Возвращает TransitionNodes
```

<a id="sym-904324"></a>

## USceneStateMachineTransitionNode::GetSourceNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 101 · function

```
USceneStateMachineNode * USceneStateMachineTransitionNode::GetSourceNode() const
```

AST · строки 101–109

```
103 Объявляет — UEdGraphPin* InputPin = GetInputPin();
104 Если (!InputPin || InputPin->LinkedTo.IsEmpty() || !InputPin->LinkedTo[0])
106   Возвращает nullptr
108 Возвращает Cast<USceneStateMachineNode>(InputPin->LinkedTo[0]->GetOwningNode())
```

<a id="sym-904325"></a>

## USceneStateMachineTransitionNode::GetTargetNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 111 · function

```
USceneStateMachineNode * USceneStateMachineTransitionNode::GetTargetNode() const
```

AST · строки 111–119

```
113 Объявляет — UEdGraphPin* OutputPin = GetOutputPin();
114 Если (!OutputPin || OutputPin->LinkedTo.IsEmpty() || !OutputPin->LinkedTo[0])
116   Возвращает nullptr
118 Возвращает Cast<USceneStateMachineNode>(OutputPin->LinkedTo[0]->GetOwningNode())
```

<a id="sym-904326"></a>

## USceneStateMachineTransitionNode::CreateConnections

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 121 · function

```
void USceneStateMachineTransitionNode::CreateConnections(USceneStateMachineNode * InSourceState,USceneStateMachineNode * InTargetState)
```

AST · строки 121–151

```
123 Вызывает check(InSourceState && InTargetState)
127 Объявляет — UEdGraphPin* InputPin = GetInputPin();
128 Вызывает check(InputPin)
130 Вызывает InputPin->Modify()
131 Вызывает InputPin->LinkedTo.Empty()
133 Объявляет — UEdGraphPin* SourceOutputPin = InSourceState->GetOutputPin();
134 Вызывает check(SourceOutputPin)
135 Вызывает InputPin->MakeLinkTo(SourceOutputPin)
140 Объявляет — UEdGraphPin* OutputPin = GetOutputPin();
141 Вызывает check(OutputPin)
144 Вызывает OutputPin->Modify()
145 Вызывает OutputPin->LinkedTo.Empty()
147 Объявляет — UEdGraphPin* TargetInputPin = InTargetState->GetInputPin();
148 Вызывает check(TargetInputPin)
149 Вызывает OutputPin->MakeLinkTo(TargetInputPin)
```

<a id="sym-904327"></a>

## USceneStateMachineTransitionNode::RelinkHead

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 153 · function

```
void USceneStateMachineTransitionNode::RelinkHead(USceneStateMachineNode * InNewTargetState)
```

AST · строки 153–169

```
156 Объявляет — UEdGraphPin* OutputPin = GetOutputPin();
157 Вызывает check(OutputPin)
158 Вызывает OutputPin->Modify()
160 Если (USceneStateMachineNode* OldTargetState = GetTargetNode())
162   Вызывает OutputPin->BreakLinkTo(OldTargetState->GetInputPin())
165 Если (InNewTargetState)
167   Вызывает OutputPin->MakeLinkTo(InNewTargetState->GetInputPin())
```

<a id="sym-904328"></a>

## USceneStateMachineTransitionNode::CreateBoundGraphInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 171 · function

```
UEdGraph * USceneStateMachineTransitionNode::CreateBoundGraphInternal()
```

AST · строки 171–182

```
173 Объявляет — UEdGraph* NewGraph = FBlueprintEditorUtils::CreateNewGraph(this , NAME_None , USceneStateTransitionGraph::StaticClass() , USceneStateTransitionGraphSchema::StaticClass());
178 Вызывает check(NewGraph)
180 Вызывает FEdGraphUtilities::RenameGraphToNameOrCloseToName(NewGraph, TEXT("TransitionGraph"))
181 Возвращает NewGraph
```

<a id="sym-904329"></a>

## USceneStateMachineTransitionNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 184 · function

```
void USceneStateMachineTransitionNode::AllocateDefaultPins()
```

AST · строки 184–192

```
186 Объявляет — UEdGraphPin* InputPin = CreatePin(EGPD_Input, USceneStateMachineGraphSchema::PC_Transition, USceneStateMachineGraphSchema::PN_In);
187 Объявляет — UEdGraphPin* OutputPin = CreatePin(EGPD_Output, USceneStateMachineGraphSchema::PC_Transition, USceneStateMachineGraphSchema::PN_Out);
189 Вызывает check(InputPin && OutputPin)
190 Записывает в InputPin->bHidden значение true
191 Записывает в OutputPin->bHidden значение true
```

<a id="sym-904330"></a>

## USceneStateMachineTransitionNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 194 · function

```
FText USceneStateMachineTransitionNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

Возвращает результат GetTitle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает GetTitle()
```

<a id="sym-904331"></a>

## USceneStateMachineTransitionNode::GetTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 199 · function

```
FText USceneStateMachineTransitionNode::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "State transition node in a State Machine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает LOCTEXT("Tooltip", "State transition node in a State Machine")
```

<a id="sym-904332"></a>

## USceneStateMachineTransitionNode::PinConnectionListChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 204 · function

```
void USceneStateMachineTransitionNode::PinConnectionListChanged(UEdGraphPin * InPin)
```

AST · строки 204–219

```
206 Если (InPin && InPin->LinkedTo.IsEmpty())
209   Вызывает Modify()
212   Если (UEdGraph* ParentGraph = GetGraph())
214     Вызывает ParentGraph->Modify()
217   Вызывает DestroyNode()
```

<a id="sym-904333"></a>

## USceneStateMachineTransitionNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 221 · function

```
void USceneStateMachineTransitionNode::PostPasteNode()
```

AST · строки 221–240

```
223 Вызывает GenerateNewNodeName()
226 Вызывает ConditionallyCreateBoundGraph()
227 Вызывает check(GetBoundGraph())
229 Вызывает Super::PostPasteNode()
232 Перебор — for (UEdGraphPin* Pin : Pins)
234   Если (!Pin || Pin->LinkedTo.IsEmpty())
236     Вызывает DestroyNode()
237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-904334"></a>

## USceneStateMachineTransitionNode::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 242 · function

```
void USceneStateMachineTransitionNode::PostPlacedNewNode()
```

AST · строки 242–247

```
244 Вызывает Super::PostPlacedNewNode()
245 Вызывает GenerateNewNodeName()
246 Вызывает ConditionallyCreateBoundGraph()
```

<a id="sym-904335"></a>

## USceneStateMachineTransitionNode::GetTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 249 · function

```
FText USceneStateMachineTransitionNode::GetTitle() const
```

AST · строки 249–263

```
251 Объявляет — USceneStateMachineNode* SourceState = GetSourceNode();
252 Объявляет — USceneStateMachineNode* TargetState = GetTargetNode();
254 Если (SourceState && TargetState)
256   Объявляет — FFormatNamedArguments Args;
257   Вызывает Args.Add(TEXT("SourceState"), FText::FromName(SourceState->GetNodeName()))
258   Вызывает Args.Add(TEXT("TargetState"), FText::FromName(TargetState->GetNodeName()))
259   Возвращает FText::Format(LOCTEXT("SourceTargetTransitionTitle", "{SourceState} to {TargetState}"), Args)
262 Возвращает FText::Format(LOCTEXT("DefaultTransitionStateTitle", "Transition: {0}"), FText::FromName(GetNodeName()))
```

<a id="sym-904336"></a>

## USceneStateMachineTransitionNode::IsBoundToGraphLifetime

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 265 · function

```
bool USceneStateMachineTransitionNode::IsBoundToGraphLifetime(UEdGraph & InGraph) const
```

AST · строки 265–268

```
267 Возвращает &InGraph == GetBoundGraph()
```

<a id="sym-904337"></a>

## USceneStateMachineTransitionNode::AsNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 270 · function

```
UEdGraphNode * USceneStateMachineTransitionNode::AsNode()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 270–273

```
272 Возвращает this
```

<a id="sym-904338"></a>

## USceneStateMachineTransitionNode::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 275 · function

```
void USceneStateMachineTransitionNode::PostInitProperties()
```

AST · строки 275–283

```
277 Вызывает Super::PostInitProperties()
279 Если (!IsTemplate())
281   Записывает в ParametersId значение FGuid::NewGuid()
```

<a id="sym-904339"></a>

## USceneStateMachineTransitionNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 285 · function

```
void USceneStateMachineTransitionNode::PostLoad()
```

AST · строки 285–296

```
287 Вызывает Super::PostLoad()
290 Если (TransitionGraph && TransitionGraph->GetOuter() == this)
292   Вызывает BoundGraphs.Empty(0)
293   Вызывает BoundGraphs.Add(TransitionGraph)
295 Записывает в TransitionGraph значение nullptr
```

<a id="sym-904340"></a>

## USceneStateMachineTransitionNode::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 298 · function

```
void USceneStateMachineTransitionNode::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 298–302

```
300 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
301 Вызывает GenerateNewParametersId()
```

<a id="sym-904341"></a>

## USceneStateMachineTransitionNode::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 304 · function

```
void USceneStateMachineTransitionNode::PostEditImport()
```

AST · строки 304–308

```
306 Вызывает Super::PostEditImport()
307 Вызывает GenerateNewParametersId()
```

<a id="sym-904342"></a>

## USceneStateMachineTransitionNode::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 310 · function

```
void USceneStateMachineTransitionNode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 310–318

```
312 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
314 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(USceneStateMachineTransitionNode, Parameters))
316   Вызывает NotifyParametersChanged()
```

<a id="sym-904343"></a>

## USceneStateMachineTransitionNode::GenerateNewParametersId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Nodes/SceneStateMachineTransitionNode.cpp, строка 320 · function

```
void USceneStateMachineTransitionNode::GenerateNewParametersId()
```

AST · строки 320–326

```
322 Объявляет — const FGuid OldParametersId = ParametersId;
323 Записывает в ParametersId значение FGuid::NewGuid()
325 Вызывает UE::SceneState::HandleStructIdChanged(*this, OldParametersId, ParametersId)
```

<a id="sym-904344"></a>

## USceneStateMachineGraph::USceneStateMachineGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 12 · function

```
USceneStateMachineGraph::USceneStateMachineGraph()
```

AST · строки 12–16

```
14 Записывает в bAllowRenaming значение true
15 Записывает в bAllowDeletion значение true
```

<a id="sym-904345"></a>

## USceneStateMachineGraph::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 18 · function

```
USceneStateMachineGraph::FOnParametersChanged::RegistrationType & USceneStateMachineGraph::OnParametersChanged()
```

Границы Ctags · строки 18–21

```
20 Возвращает OnParametersChangedDelegate
```

<a id="sym-904346"></a>

## USceneStateMachineGraph::NotifyParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 23 · function

```
void USceneStateMachineGraph::NotifyParametersChanged()
```

Передаёт управление OnParametersChangedDelegate.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает OnParametersChangedDelegate.Broadcast(this)
```

<a id="sym-904347"></a>

## USceneStateMachineGraph::GetEntryNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 28 · function

```
USceneStateMachineEntryNode * USceneStateMachineGraph::GetEntryNode() const
```

AST · строки 28–50

```
30 Объявляет — USceneStateMachineEntryNode* LastEntryNode = nullptr;
32 Перебор — for (UEdGraphNode* Node : Nodes)
34   Объявляет — USceneStateMachineEntryNode* EntryNode = Cast<USceneStateMachineEntryNode>(Node);
35   Если (!EntryNode)
37     Переходит к следующей итерации — continue;
40   Записывает в LastEntryNode значение EntryNode
43   Если (LastEntryNode->GetStateNode())
45     Выходит из ближайшего цикла или switch — break;
49 Возвращает LastEntryNode
```

<a id="sym-904348"></a>

## USceneStateMachineGraph::GetParentStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 52 · function

```
USceneStateMachineStateNode * USceneStateMachineGraph::GetParentStateNode() const
```

AST · строки 52–55

```
54 Возвращает Cast<USceneStateMachineStateNode>(GetOuter())
```

<a id="sym-904349"></a>

## USceneStateMachineGraph::IsRootStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 57 · function

```
bool USceneStateMachineGraph::IsRootStateMachine() const
```

AST · строки 57–60

```
59 Возвращает !!Cast<UBlueprint>(GetOuter())
```

<a id="sym-904350"></a>

## USceneStateMachineGraph::GetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 62 · function

```
TOptional<uint16> USceneStateMachineGraph::GetCompiledIndex() const
```

AST · строки 62–65

```
64 Возвращает CompiledIndex
```

<a id="sym-904351"></a>

## USceneStateMachineGraph::SetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 67 · function

```
void USceneStateMachineGraph::SetCompiledIndex(uint16 InCompiledIndex)
```

Выполняет присваивание CompiledIndex из InCompiledIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в CompiledIndex значение InCompiledIndex
```

<a id="sym-904352"></a>

## USceneStateMachineGraph::AddNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 72 · function

```
void USceneStateMachineGraph::AddNode(UEdGraphNode * InNodeToAdd,bool bInUserAction,bool bInSelectNewNode)
```

AST · строки 72–85

```
74 Если (!InNodeToAdd)
76   Завершает вызов без значения
80 Объявляет — const UEdGraphSchema* GraphSchema = GetSchema();
81 Если (GraphSchema && InNodeToAdd->CanCreateUnderSpecifiedSchema(GraphSchema))
83   Вызывает Super::AddNode(InNodeToAdd, bInUserAction, bInSelectNewNode)
```

<a id="sym-904353"></a>

## USceneStateMachineGraph::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 87 · function

```
void USceneStateMachineGraph::PostInitProperties()
```

AST · строки 87–95

```
89 Вызывает Super::PostInitProperties()
91 Если (!IsTemplate())
93   Записывает в ParametersId значение FGuid::NewGuid()
```

<a id="sym-904354"></a>

## USceneStateMachineGraph::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 97 · function

```
void USceneStateMachineGraph::PostLoad()
```

AST · строки 97–109

```
99 Вызывает Super::PostLoad()
101 Цикл — for (TArray<TObjectPtr<UEdGraphNode>>::TIterator NodeIter(Nodes); NodeIter; ++NodeIter)
103   Объявляет — UEdGraphNode* Node = *NodeIter;
104   Если (!Node || Node->GetOuter() != this)
106     Вызывает NodeIter.RemoveCurrent()
```

<a id="sym-904355"></a>

## USceneStateMachineGraph::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 111 · function

```
void USceneStateMachineGraph::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 111–115

```
113 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
114 Вызывает GenerateNewParametersId()
```

<a id="sym-904356"></a>

## USceneStateMachineGraph::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 117 · function

```
void USceneStateMachineGraph::PostEditImport()
```

AST · строки 117–121

```
119 Вызывает Super::PostEditImport()
120 Вызывает GenerateNewParametersId()
```

<a id="sym-904357"></a>

## USceneStateMachineGraph::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 123 · function

```
void USceneStateMachineGraph::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 123–134

```
125 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
127 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(USceneStateMachineGraph, Category))
129   Если (UBlueprint* const Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(this))
131     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-904358"></a>

## USceneStateMachineGraph::GenerateNewParametersId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraph.cpp, строка 136 · function

```
void USceneStateMachineGraph::GenerateNewParametersId()
```

AST · строки 136–142

```
138 Объявляет — const FGuid OldParametersId = ParametersId;
139 Записывает в ParametersId значение FGuid::NewGuid()
141 Вызывает UE::SceneState::HandleStructIdChanged(*this, OldParametersId, ParametersId)
```

<a id="sym-904359"></a>

## UE::SceneState::Graph::Private::AddAction

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 38 · function

```
TSharedRef<InActionType> UE::SceneState::Graph::Private::AddAction(FGraphContextMenuBuilder & InContextMenuBuilder,const FString & InCategory,InArgTypes &&...InArgs)
```

AST · строки 38–44

```
40 Объявляет — TSharedRef<InActionType> Action = MakeShared<InActionType>(Forward<InArgTypes>(InArgs)...);
41 Вызывает Action->CosmeticUpdateRootCategory(FText::FromString(InCategory))
42 Вызывает InContextMenuBuilder.AddAction(Action)
43 Возвращает Action
```

<a id="sym-904360"></a>

## USceneStateMachineGraphSchema::PCC_Transition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 93 · prototype

```
const FLinearColor USceneStateMachineGraphSchema::PCC_Transition(FLinearColor::White)
```

Реализация для этой записи пока не установлена.

<a id="sym-904361"></a>

## USceneStateMachineGraphSchema::PCC_Task

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 94 · prototype

```
const FLinearColor USceneStateMachineGraphSchema::PCC_Task(FLinearColor::White)
```

Реализация для этой записи пока не установлена.

<a id="sym-904362"></a>

## USceneStateMachineGraphSchema::FindConnectedStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 96 · function

```
USceneStateMachineStateNode * USceneStateMachineGraphSchema::FindConnectedStateNode(const UEdGraphNode * InTaskNode)
```

AST · строки 96–140

```
98 Объявляет — TArray<const USceneStateMachineTaskNode*> TaskNodesToSearch { Cast<USceneStateMachineTaskNode>(InTaskNode) };
100 Цикл с условием — while (!TaskNodesToSearch.IsEmpty())
102   Объявляет — const USceneStateMachineTaskNode* TaskNode = TaskNodesToSearch.Pop();
103   Если (!TaskNode)
105     Переходит к следующей итерации — continue;
108   Объявляет — const UEdGraphPin* TaskInputPin = TaskNode->GetInputPin();
109   Если (!TaskInputPin || TaskInputPin->LinkedTo.IsEmpty())
111     Переходит к следующей итерации — continue;
114   Перебор — for (const UEdGraphPin* LinkedPin : TaskInputPin->LinkedTo)
116     Если (!LinkedPin)
118       Переходит к следующей итерации — continue;
121     Объявляет — UEdGraphNode* LinkedNode = LinkedPin->GetOwningNodeUnchecked();
122     Если (!LinkedNode)
124       Переходит к следующей итерации — continue;
127     Если (USceneStateMachineStateNode* LinkedStateNode = Cast<USceneStateMachineStateNode>(LinkedNode))
129       Возвращает LinkedStateNode
132     Если (USceneStateMachineTaskNode* LinkedTaskNode = Cast<USceneStateMachineTaskNode>(LinkedNode))
134       Вызывает TaskNodesToSearch.Add(LinkedTaskNode)
139 Возвращает nullptr
```

<a id="sym-904363"></a>

## USceneStateMachineGraphSchema::GetGraphType

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 142 · function

```
EGraphType USceneStateMachineGraphSchema::GetGraphType(const UEdGraph * InTestEdGraph) const
```

AST · строки 142–145

```
144 Возвращает GT_StateMachine
```

<a id="sym-904364"></a>

## USceneStateMachineGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 147 · function

```
void USceneStateMachineGraphSchema::CreateDefaultNodesForGraph(UEdGraph & InGraph) const
```

AST · строки 147–155

```
150 Объявляет — FGraphNodeCreator<USceneStateMachineEntryNode> NodeCreator(InGraph);
151 Объявляет — USceneStateMachineEntryNode* EntryNode = NodeCreator.CreateNode();
152 Вызывает NodeCreator.Finalize()
154 Вызывает SetNodeMetaData(EntryNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-904365"></a>

## USceneStateMachineGraphSchema::GetGraphContextActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 157 · function

```
void USceneStateMachineGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

AST · строки 157–161

```
159 Вызывает GetGraphContextCoreActions(InContextMenuBuilder)
160 Вызывает GetGraphContextTaskActions(InContextMenuBuilder)
```

<a id="sym-904366"></a>

## USceneStateMachineGraphSchema::GetContextMenuActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 163 · function

```
void USceneStateMachineGraphSchema::GetContextMenuActions(UToolMenu * InMenu,UGraphNodeContextMenuContext * InContext) const
```

AST · строки 163–192

```
165 Если (!InContext)
167   Завершает вызов без значения
171 Если (!InContext->bIsDebugging && InContext->Node)
173   Объявляет — FToolMenuSection& NodeSection = InMenu->AddSection(TEXT("SceneStateMachineNodeActions"), LOCTEXT("NodeActionsTitle", "Node Actions"));
175   Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
177   Вызывает NodeSection.AddMenuEntry(GenericCommands.Delete)
178   Вызывает NodeSection.AddMenuEntry(GenericCommands.Cut)
179   Вызывает NodeSection.AddMenuEntry(GenericCommands.Copy)
180   Вызывает NodeSection.AddMenuEntry(GenericCommands.Duplicate)
182   Объявляет — const FGraphEditorCommandsImpl& GraphEditorCommands = FGraphEditorCommands::Get();
184   Вызывает NodeSection.AddMenuEntry(GraphEditorCommands.ReconstructNodes)
185   Вызывает NodeSection.AddMenuEntry(GraphEditorCommands.BreakNodeLinks)
187   Если (InContext->Node->bCanRenameNode)
189     Вызывает NodeSection.AddMenuEntry(GenericCommands.Rename)
```

<a id="sym-904367"></a>

## USceneStateMachineGraphSchema::CanCreateConnection

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 194 · function

```
const FPinConnectionResponse USceneStateMachineGraphSchema::CanCreateConnection(const UEdGraphPin * InSourcePin,const UEdGraphPin * InTargetPin) const
```

AST · строки 194–249

```
196 Объявляет — using namespace UE::SceneState::Graph;
198 Если (!InSourcePin || !InTargetPin)
200   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("DisallowConnection_InvalidPins", "Pins are invalid!"))
203 Если (InSourcePin->LinkedTo.Contains(InTargetPin))
205   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("DisallowConnection_Redundant", "Pins are already connected"))
208 Объявляет — USceneStateMachineNode* const SourceNode = Cast<USceneStateMachineNode>(InSourcePin->GetOwningNode());
209 Объявляет — USceneStateMachineNode* const TargetNode = Cast<USceneStateMachineNode>(InTargetPin->GetOwningNode());
211 Если (!SourceNode || !TargetNode || !SourceNode->HasValidPins() || !TargetNode->HasValidPins())
213   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("DisallowConnection_InvalidNodes", "Pin nodes are invalid!"))
217 Если (SourceNode == TargetNode)
219   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("DisallowConnection_SameNode", "Both pins are on the same node"))
222 Объявляет — const EStateMachineNodeType SourceType = SourceNode->GetNodeType();
223 Объявляет — const EStateMachineNodeType TargetType = TargetNode->GetNodeType();
225 Объявляет — const ECanCreateConnectionResponse* const ConnectionResponse = Private::GConnectionTypes.Find(FNodeConnectionType(SourceType, TargetType));
228 Если (!ConnectionResponse)
230   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("DisallowConnection_IncompatibleType", "Type connection is incompatible"))
234 Если (const USceneStateMachineStateNode* const TargetStateNode = FindConnectedStateNode(TargetNode))
236   Объявляет — const USceneStateMachineStateNode* SourceStateNode = Cast<USceneStateMachineStateNode>(SourceNode);
237   Если (!SourceStateNode)
239     Записывает в SourceStateNode значение FindConnectedStateNode(SourceNode)
242   Если (TargetStateNode != SourceStateNode)
244     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("DisallowConnection_CrossStateTasks", "Task is already connected to a State!"))
248 Возвращает FPinConnectionResponse(*ConnectionResponse, LOCTEXT("AllowConnection", "Connect node"))
```

<a id="sym-904368"></a>

## USceneStateMachineGraphSchema::TryCreateConnection

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 251 · function

```
bool USceneStateMachineGraphSchema::TryCreateConnection(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

AST · строки 251–280

```
253 Вызывает check(InSourcePin && InTargetPin)
256 Если (InSourcePin->Direction == InTargetPin->Direction)
258   Если (USceneStateMachineNode* TargetNode = Cast<USceneStateMachineNode>(InTargetPin->GetOwningNode()))
260     Если (InSourcePin->Direction == EGPD_Input)
262       Записывает в InTargetPin значение TargetNode->GetOutputPin()
264     Иначе
266       Записывает в InTargetPin значение TargetNode->GetInputPin()
271 Объявляет — const bool bModified = UEdGraphSchema::TryCreateConnection(InSourcePin, InTargetPin);
273 Если (bModified)
275   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(InSourcePin->GetOwningNode());
276   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
279 Возвращает bModified
```

<a id="sym-904369"></a>

## USceneStateMachineGraphSchema::CreateAutomaticConversionNodeAndConnections

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 282 · function

```
bool USceneStateMachineGraphSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

AST · строки 282–321

```
284 Объявляет — using namespace UE::SceneState::Graph;
286 Объявляет — USceneStateMachineNode* const SourceNode = Cast<USceneStateMachineNode>(InSourcePin->GetOwningNode());
287 Объявляет — USceneStateMachineNode* const TargetNode = Cast<USceneStateMachineNode>(InTargetPin->GetOwningNode());
289 Если (!SourceNode || !TargetNode)
291   Возвращает false
294 Объявляет — const EStateMachineNodeType SourceNodeType = SourceNode->GetNodeType();
295 Объявляет — const EStateMachineNodeType TargetNodeType = TargetNode->GetNodeType();
298 Если (Private::GTransitionTypes.Contains(FNodeConnectionType(SourceNodeType, TargetNodeType)))
300   Объявляет — FTransitionConnectionParams Params;
301   Записывает в Params.SourceNode значение SourceNode
302   Записывает в Params.TargetNode значение TargetNode
303   Записывает в Params.SourcePin значение InSourcePin
304   Записывает в Params.TargetPin значение InTargetPin
306   Вызывает CreateConnectionWithTransition(Params)
307   Возвращает true
311 Если (SourceNodeType == EStateMachineNodeType::State && TargetNodeType == EStateMachineNodeType::Task)
314   Объявляет — UEdGraphPin* StateTaskPin = CastChecked<USceneStateMachineStateNode>(SourceNode)->GetTaskPin();
315   Вызывает check(StateTaskPin)
316   Вызывает StateTaskPin->MakeLinkTo(InTargetPin)
317   Возвращает true
320 Возвращает false
```

<a id="sym-904370"></a>

## USceneStateMachineGraphSchema::TryRelinkConnectionTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 323 · function

```
bool USceneStateMachineGraphSchema::TryRelinkConnectionTarget(UEdGraphPin * InSourcePin,UEdGraphPin * InOldTargetPin,UEdGraphPin * InNewTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes) const
```

AST · строки 323–370

```
325 Объявляет — using namespace UE::SceneState::Graph;
327 Объявляет — const FPinConnectionResponse Response = CanCreateConnection(InSourcePin, InNewTargetPin);
328 Если (Response.Response == CONNECT_RESPONSE_DISALLOW)
330   Возвращает false
333 Объявляет — USceneStateMachineNode* const OldTargetNode = Cast<USceneStateMachineNode>(InOldTargetPin->GetOwningNode());
334 Объявляет — USceneStateMachineNode* const NewTargetNode = Cast<USceneStateMachineNode>(InNewTargetPin->GetOwningNode());
336 Если (!OldTargetNode || !OldTargetNode->HasValidPins()|| !NewTargetNode || !NewTargetNode->HasValidPins())
338   Возвращает false
341 Объявляет — const EStateMachineNodeType OldTargetType = OldTargetNode->GetNodeType();
342 Объявляет — const EStateMachineNodeType NewTargetType = NewTargetNode->GetNodeType();
343 Если (!Private::GRelinkingTypes.Contains(FNodeConnectionType(OldTargetType, NewTargetType)))
345   Возвращает false
349 Объявляет — const TArray<USceneStateMachineTransitionNode*> TransitionNodes = USceneStateMachineTransitionNode::GetTransitionsToRelink(InSourcePin, InOldTargetPin, InSelectedGraphNodes);
350 Если (!TransitionNodes.IsEmpty())
352   Перебор — for (USceneStateMachineTransitionNode* TransitionNode : TransitionNodes)
354     Вызывает TransitionNode->RelinkHead(NewTargetNode)
357   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(InSourcePin->GetOwningNode());
358   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
360   Вызывает InSourcePin->GetOwningNode()->PinConnectionListChanged(InSourcePin)
361   Вызывает InOldTargetPin->GetOwningNode()->PinConnectionListChanged(InOldTargetPin)
362   Вызывает InNewTargetPin->GetOwningNode()->PinConnectionListChanged(InNewTargetPin)
363   Возвращает true
368 Вызывает InSourcePin->BreakLinkTo(InOldTargetPin)
369 Возвращает TryCreateConnection(InSourcePin, InNewTargetPin)
```

<a id="sym-904371"></a>

## USceneStateMachineGraphSchema::IsConnectionRelinkingAllowed

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 372 · function

```
bool USceneStateMachineGraphSchema::IsConnectionRelinkingAllowed(UEdGraphPin * InPin) const
```

AST · строки 372–375

```
374 Возвращает InPin && InPin->GetOwningNode()->IsA<USceneStateMachineNode>()
```

<a id="sym-904372"></a>

## USceneStateMachineGraphSchema::CanRelinkConnectionToPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 377 · function

```
const FPinConnectionResponse USceneStateMachineGraphSchema::CanRelinkConnectionToPin(const UEdGraphPin * InOldSourcePin,const UEdGraphPin * InTargetPin) const
```

AST · строки 377–385

```
379 Объявляет — FPinConnectionResponse Response = CanCreateConnection(InOldSourcePin, InTargetPin);
380 Если (Response.Response != CONNECT_RESPONSE_DISALLOW)
382   Записывает в Response.Message значение LOCTEXT("AllowConnection_Relink", "Relink")
384 Возвращает Response
```

<a id="sym-904373"></a>

## USceneStateMachineGraphSchema::GetPinTypeColor

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 387 · function

```
FLinearColor USceneStateMachineGraphSchema::GetPinTypeColor(const FEdGraphPinType & InPinType) const
```

AST · строки 387–400

```
389 Если (InPinType.PinCategory == PC_Transition)
391   Возвращает PCC_Transition
394 Если (InPinType.PinCategory == PC_Task)
396   Возвращает PCC_Task
399 Возвращает GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(InPinType)
```

<a id="sym-904374"></a>

## USceneStateMachineGraphSchema::GetGraphDisplayInformation

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 402 · function

```
void USceneStateMachineGraphSchema::GetGraphDisplayInformation(const UEdGraph & InGraph,FGraphDisplayInfo & OutDisplayInfo) const
```

AST · строки 402–407

```
404 Записывает в OutDisplayInfo.PlainName значение FText::FromName(InGraph.GetFName())
405 Записывает в OutDisplayInfo.DisplayName значение OutDisplayInfo.PlainName
406 Записывает в OutDisplayInfo.Tooltip значение InGraph.GetClass()->GetToolTipText()
```

<a id="sym-904375"></a>

## USceneStateMachineGraphSchema::BreakNodeLinks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 409 · function

```
void USceneStateMachineGraphSchema::BreakNodeLinks(UEdGraphNode & InTargetNode) const
```

AST · строки 409–417

```
411 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakNodeLinks", "Break Node Links"));
412 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(&InTargetNode);
414 Вызывает Super::BreakNodeLinks(InTargetNode)
416 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-904376"></a>

## USceneStateMachineGraphSchema::BreakPinLinks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 419 · function

```
void USceneStateMachineGraphSchema::BreakPinLinks(UEdGraphPin & InTargetPin,bool bInSendsNodeNotification) const
```

AST · строки 419–427

```
421 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakPinLinks", "Break Pin Links"));
422 Объявляет — UBlueprint* const Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(InTargetPin.GetOwningNode());
424 Вызывает Super::BreakPinLinks(InTargetPin, bInSendsNodeNotification)
426 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-904377"></a>

## USceneStateMachineGraphSchema::BreakSinglePinLink

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 429 · function

```
void USceneStateMachineGraphSchema::BreakSinglePinLink(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

AST · строки 429–439

```
431 Вызывает check(InSourcePin && InTargetPin)
433 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakSinglePinLink", "Break Pin Link"));
434 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(InTargetPin->GetOwningNode());
436 Вызывает Super::BreakSinglePinLink(InSourcePin, InTargetPin)
438 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-904378"></a>

## USceneStateMachineGraphSchema::CreateConnectionWithTransition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 441 · function

```
void USceneStateMachineGraphSchema::CreateConnectionWithTransition(const FTransitionConnectionParams & InParams) const
```

AST · строки 441–460

```
443 Объявляет — using namespace UE::SceneState::Graph;
445 Объявляет — const FVector2D Location = 0.5 * (InParams.SourceNode->GetNodePosition() + InParams.TargetNode->GetNodePosition());
447 Объявляет — USceneStateMachineTransitionNode* TransitionNode;
448 Записывает в TransitionNode значение NewObject<USceneStateMachineTransitionNode>()
449 Записывает в TransitionNode значение FStateMachineAction_NewNode::SpawnNode(InParams.SourceNode->GetGraph(), TransitionNode, /*SourcePin*/nullptr, Location, /*bSelectNewNode*/false)
450 Вызывает check(TransitionNode)
452 Если (InParams.SourcePin->Direction == EGPD_Output)
454   Вызывает TransitionNode->CreateConnections(InParams.SourceNode, InParams.TargetNode)
456 Иначе
458   Вызывает TransitionNode->CreateConnections(InParams.TargetNode, InParams.SourceNode)
```

<a id="sym-904379"></a>

## USceneStateMachineGraphSchema::GetGraphContextCoreActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 462 · function

```
void USceneStateMachineGraphSchema::GetGraphContextCoreActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

AST · строки 462–524

```
464 Объявляет — using namespace UE::SceneState;
466 Объявляет — const FString CoreCategory;
467 Объявляет — constexpr int32 CoreSectionId = 1;
470 Вызывает Graph::Private::AddAction<Graph::FStateMachineAction_NewNode>(InContextMenuBuilder , CoreCategory , NewObject<USceneStateMachineStateNode>(InContextMenuBuilder.OwnerOfTemporaries) , FText::GetEmpty() , LOCTEXT("AddState", "Add State") , LOCTEXT("AddStateTooltip", "A new state") , CoreSectionId)
479 Вызывает Graph::Private::AddAction<Graph::FStateMachineAction_NewNode>(InContextMenuBuilder , CoreCategory , NewObject<USceneStateMachineConduitNode>(InContextMenuBuilder.OwnerOfTemporaries) , FText::GetEmpty() , LOCTEXT("AddConduit", "Add Conduit") , LOCTEXT("AddConduitTooltip", "Add new conduit") , CoreSectionId)
488 Объявляет — bool bHasEntryNode = InContextMenuBuilder.CurrentGraph->Nodes.ContainsByPredicate( [](UEdGraphNode* InNode) { return InNode && InNode->IsA<USceneStateMachineEntryNode>(); });
494 Если (!bHasEntryNode)
496   Вызывает Graph::Private::AddAction<Graph::FStateMachineAction_NewNode>(InContextMenuBuilder , CoreCategory , NewObject<USceneStateMachineEntryNode>(InContextMenuBuilder.OwnerOfTemporaries) , FText::GetEmpty() , LOCTEXT("AddEntry", "Add Entry Point") , LOCTEXT("AddEntryTooltip", "Define the state machine's entry point") , CoreSectionId)
506 Вызывает Graph::Private::AddAction<Graph::FStateMachineAction_NewNode>(InContextMenuBuilder , CoreCategory , NewObject<USceneStateMachineExitNode>(InContextMenuBuilder.OwnerOfTemporaries) , FText::GetEmpty() , LOCTEXT("AddExit", "Add Exit Point") , LOCTEXT("AddExitTooltip", "Define a state machine's exit point") , CoreSectionId)
515 Если (!InContextMenuBuilder.FromPin)
517   Вызывает Graph::Private::AddAction<Graph::FStateMachineAction_NewComment>(InContextMenuBuilder , CoreCategory , FText::GetEmpty() , LOCTEXT("AddComment", "Add Comment") , LOCTEXT("CreateCommentSelectionTooltip", "Create a resizeable comment box around selected nodes.") , CoreSectionId)
```

<a id="sym-904380"></a>

## USceneStateMachineGraphSchema::GetGraphContextCoreActions::__anon69f1d6f80102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 490 · function

```
USceneStateMachineGraphSchema::GetGraphContextCoreActions::__anon69f1d6f80102(UEdGraphNode* InNode)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — []
491 Возвращает InNode && InNode->IsA<USceneStateMachineEntryNode>()
```

<a id="sym-904381"></a>

## USceneStateMachineGraphSchema::GetGraphContextTaskActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 526 · function

```
void USceneStateMachineGraphSchema::GetGraphContextTaskActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

AST · строки 526–616

```
528 Объявляет — using namespace UE::SceneState;
530 Объявляет — const ISceneStateSchemaProvider* const SchemaProvider = Cast<ISceneStateSchemaProvider>(FBlueprintEditorUtils::FindBlueprintForGraph(InContextMenuBuilder.CurrentGraph));
531 Если (!SchemaProvider)
533   Завершает вызов без значения
536 Объявляет — const USceneStateSchema* const SceneStateSchema = SchemaProvider->GetSceneStateSchemaClass().GetDefaultObject();
537 Если (!SceneStateSchema)
539   Завершает вызов без значения
542 Объявляет — const FString TaskCategory;
543 Объявляет — constexpr int32 TaskSectionId = 0;
545 Объявляет — const bool bContextObjectImplementsWorld = [SceneStateSchema] { const UObject* const DefaultContextObject = SceneStateSchema->GetContextObjectClass().GetDefaultObject(); return DefaultContextObject && DefaultContextObject->ImplementsGetWorld(); }();
553 Объявляет — TArray<uint8, TInlineAllocator<64>> TaskBuffer;
556 Перебор — for (UScriptStruct* Struct : TObjectRange<UScriptStruct>())
558   Объявляет — constexpr bool bIncludeSuperStructs = true;
559   Если (Editor::StructHasMetaData(Struct, Editor::MD_Hidden, !bIncludeSuperStructs) || !Struct->IsChildOf<FSceneStateTask>())
561     Переходит к следующей итерации — continue;
564   Если (!SceneStateSchema->IsTaskStructAllowed(Struct))
566     Переходит к следующей итерации — continue;
570   Если (!bContextObjectImplementsWorld && Editor::StructHasMetaData(Struct, Editor::MD_RequiresContextWorld, bIncludeSuperStructs))
572     Переходит к следующей итерации — continue;
576   Если (Editor::StructHasMetaData(Struct, Editor::MD_WithSupportsSchema, bIncludeSuperStructs))
578     Объявляет — const int32 StructSize = Struct->GetStructureSize();
579     Объявляет — const int32 MinAlignment = Struct->GetMinAlignment();
581     Вызывает TaskBuffer.SetNum(StructSize + MinAlignment, EAllowShrinking::No)
583     Объявляет — uint8* const StructBytes = Align(TaskBuffer.GetData(), MinAlignment);
584     Вызывает Struct->InitializeStruct(StructBytes)
586     Объявляет — const FSceneStateTask* Task = reinterpret_cast<const FSceneStateTask*>(StructBytes);
587     Объявляет — const bool bTaskSupportsSchema = Task->SupportsSchema(SceneStateSchema);
589     Вызывает Struct->DestroyStruct(StructBytes)
591     Если (!bTaskSupportsSchema)
593       Переходит к следующей итерации — continue;
597   Вызывает Graph::Private::AddAction<Graph::FStateMachineAction_NewTask>(InContextMenuBuilder, TaskCategory, Struct, TaskSectionId)
602 Объявляет — const FTopLevelAssetPath TaskBlueprintPath(TEXT("/Script/SceneStateBlueprint.SceneStateTaskBlueprint"));
604 Объявляет — TArray<FAssetData> TaskAssets;
605 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry")).Get();
606 Вызывает AssetRegistry.GetAssetsByClass(TaskBlueprintPath, TaskAssets, /*bSearchSubClasses*/true)
608 Перебор — for (const FAssetData& TaskAsset : TaskAssets)
610   Если (SceneStateSchema->IsTaskAssetAllowed(TaskAsset))
612     Вызывает Graph::Private::AddAction<Graph::FStateMachineAction_NewBlueprintTask>(InContextMenuBuilder, TaskCategory, TaskAsset, TaskSectionId)
```

<a id="sym-904382"></a>

## USceneStateMachineGraphSchema::GetGraphContextTaskActions::__anon69f1d6f80202

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphSchema.cpp, строка 547 · function

```
USceneStateMachineGraphSchema::GetGraphContextTaskActions::__anon69f1d6f80202
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — [SceneStateSchema]
548 Объявляет — const UObject* const DefaultContextObject = SceneStateSchema->GetContextObjectClass().GetDefaultObject();
549 Возвращает DefaultContextObject && DefaultContextObject->ImplementsGetWorld()
```

<a id="sym-904383"></a>

## UE::SceneState::Graph::CanDirectlyRemoveGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphUtils.cpp, строка 11 · function

```
bool UE::SceneState::Graph::CanDirectlyRemoveGraph(UEdGraph * InGraph)
```

AST · строки 11–24

```
13 Если (!InGraph || !InGraph->bAllowDeletion)
15   Возвращает false
18 Если (USceneStateMachineNode* const ParentNode = Cast<USceneStateMachineNode>(InGraph->GetOuter()))
20   Возвращает !ParentNode->GetBoundGraphs().Contains(InGraph)
23 Возвращает true
```

<a id="sym-904384"></a>

## UE::SceneState::Graph::RemoveGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphUtils.cpp, строка 26 · function

```
void UE::SceneState::Graph::RemoveGraph(UEdGraph * InGraph)
```

AST · строки 26–47

```
28 Если (!InGraph)
30   Завершает вызов без значения
33 Если (UEdGraph* const ParentGraph = InGraph->GetTypedOuter<UEdGraph>())
35   Вызывает ParentGraph->SubGraphs.Remove(InGraph)
38 Если (UBlueprint* const Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(InGraph))
40   Вызывает Blueprint->LastEditedDocuments.RemoveAll( [InGraph](const FEditedDocumentInfo& InEditedDocumentInfo) { UObject* EditedObject = InEditedDocumentInfo.EditedObjectPath.ResolveObject(); return EditedObject && (EditedObject == InGraph || EditedObject->IsIn(InGraph)); })
```

<a id="sym-904385"></a>

## UE::SceneState::Graph::RemoveGraph::__anon574502780102

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphUtils.cpp, строка 42 · function

```
UE::SceneState::Graph::RemoveGraph::__anon574502780102(const FEditedDocumentInfo& InEditedDocumentInfo)
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — [InGraph]
43 Объявляет — UObject* EditedObject = InEditedDocumentInfo.EditedObjectPath.ResolveObject();
44 Возвращает EditedObject && (EditedObject == InGraph || EditedObject->IsIn(InGraph))
```

<a id="sym-904386"></a>

## UE::SceneState::Graph::GetPropertyDescAsPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineGraphUtils.cpp, строка 49 · function

```
FEdGraphPinType UE::SceneState::Graph::GetPropertyDescAsPin(const FPropertyBagPropertyDesc & InPropertyDesc)
```

AST · строки 49–61

```
51 Объявляет — FEdGraphPinType PinType = UE::StructUtils::GetPropertyDescAsPin(InPropertyDesc);
55 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Enum)
57   Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
60 Возвращает PinType
```

<a id="sym-904387"></a>

## UE::SceneState::Graph::FNodeConnectionType::FNodeConnectionType

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineNodeConnectionType.h, строка 13 · prototype

```
UE::SceneState::Graph::FNodeConnectionType::FNodeConnectionType()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-904388"></a>

## UE::SceneState::Graph::FNodeConnectionType::FNodeConnectionType

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineNodeConnectionType.h, строка 15 · function

```
UE::SceneState::Graph::FNodeConnectionType::FNodeConnectionType(EStateMachineNodeType InSourceType,EStateMachineNodeType InTargetType)
```

AST · строки 15–19

```
16 Инициализирует — : SourceType(InSourceType) , TargetType(InTargetType)
18 Пустое тело функции.
```

<a id="sym-904389"></a>

## UE::SceneState::Graph::GetTypeHash

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineNodeConnectionType.h, строка 21 · function

```
uint32 UE::SceneState::Graph::GetTypeHash(const FNodeConnectionType & InNodeConnectionType)
```

Возвращает результат InNodeConnectionType.AsNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает InNodeConnectionType.AsNumber()
```

<a id="sym-904390"></a>

## UE::SceneState::Graph::FNodeConnectionType::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineNodeConnectionType.h, строка 26 · function

```
bool UE::SceneState::Graph::FNodeConnectionType::operator ==(const FNodeConnectionType & InOther) const
```

AST · строки 26–29

```
28 Возвращает AsNumber() == InOther.AsNumber()
```

<a id="sym-904391"></a>

## UE::SceneState::Graph::FNodeConnectionType::AsNumber

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/SceneStateMachineNodeConnectionType.h, строка 31 · function

```
uint16 UE::SceneState::Graph::FNodeConnectionType::AsNumber() const
```

AST · строки 31–34

```
33 Возвращает static_cast<uint16>(SourceType) << 8 | static_cast<uint16>(TargetType)
```

<a id="sym-904392"></a>

## USceneStateTransitionParametersNode::USceneStateTransitionParametersNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 14 · function

```
USceneStateTransitionParametersNode::USceneStateTransitionParametersNode()
```

AST · строки 14–20

```
16 Записывает в bIsEditable значение false
18 Записывает в OnParametersChangedHandle значение USceneStateMachineTransitionNode::OnParametersChanged().AddUObject(this , &USceneStateTransitionParametersNode::OnTransitionParametersChanged)
```

<a id="sym-904393"></a>

## USceneStateTransitionParametersNode::OnTransitionParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 22 · function

```
void USceneStateTransitionParametersNode::OnTransitionParametersChanged(USceneStateMachineTransitionNode & InTransitionNode)
```

AST · строки 22–28

```
24 Если (&InTransitionNode == GetTypedOuter<USceneStateMachineTransitionNode>())
26   Вызывает ReconstructNode()
```

<a id="sym-904394"></a>

## USceneStateTransitionParametersNode::BuildParameterPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 30 · function

```
void USceneStateTransitionParametersNode::BuildParameterPins()
```

AST · строки 30–57

```
32 Объявляет — const USceneStateMachineTransitionNode* TransitionNode = GetTypedOuter<USceneStateMachineTransitionNode>();
33 Если (!TransitionNode)
35   Завершает вызов без значения
38 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs;
39 Если (const UPropertyBag* PropertyBag = TransitionNode->GetParameters().GetPropertyBagStruct())
41   Записывает в PropertyDescs значение PropertyBag->GetPropertyDescs()
45 Если (IsStructurallyEqual(PropertyDescs))
47   Завершает вызов без значения
50 Вызывает ClearPins()
52 Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : PropertyDescs)
54   Объявляет — const FEdGraphPinType PinType = UE::SceneState::Graph::GetPropertyDescAsPin(PropertyDesc);
55   Вызывает CreateUserDefinedPin(PropertyDesc.Name, PinType, EGPD_Output, /*bUseUniqueName*/false)
```

<a id="sym-904395"></a>

## USceneStateTransitionParametersNode::CreatePinFromUserDefinition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 59 · function

```
UEdGraphPin * USceneStateTransitionParametersNode::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> InNewPinInfo)
```

AST · строки 59–68

```
61 Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, InNewPinInfo->PinType, InNewPinInfo->PinName);
62 Вызывает check(NewPin)
64 Объявляет — const USceneStateTransitionGraphSchema* Schema = GetDefault<USceneStateTransitionGraphSchema>();
65 Вызывает Schema->SetPinAutogeneratedDefaultValue(NewPin, InNewPinInfo->PinDefaultValue)
67 Возвращает NewPin
```

<a id="sym-904396"></a>

## USceneStateTransitionParametersNode::CanCreateUserDefinedPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 70 · function

```
bool USceneStateTransitionParametersNode::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

AST · строки 70–74

```
72 Записывает в OutErrorMessage значение LOCTEXT("NotEditableError", "Cannot edit this node!")
73 Возвращает false
```

<a id="sym-904397"></a>

## USceneStateTransitionParametersNode::ModifyUserDefinedPinDefaultValue

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 76 · function

```
bool USceneStateTransitionParametersNode::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> InPinInfo,const FString & InNewDefaultValue)
```

AST · строки 76–85

```
78 Если (Super::ModifyUserDefinedPinDefaultValue(InPinInfo, InNewDefaultValue))
80   Объявляет — const USceneStateTransitionGraphSchema* Schema = GetDefault<USceneStateTransitionGraphSchema>();
81   Вызывает Schema->HandleParameterDefaultValueChanged(this)
82   Возвращает true
84 Возвращает false
```

<a id="sym-904398"></a>

## USceneStateTransitionParametersNode::IsNodePure

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 87 · function

```
bool USceneStateTransitionParametersNode::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-904399"></a>

## USceneStateTransitionParametersNode::GetMenuActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 92 · function

```
void USceneStateTransitionParametersNode::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 92–102

```
94 Объявляет — UClass* ActionKey = GetClass();
96 Если (InActionRegistrar.IsOpenForRegistration(ActionKey))
98   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
99   Вызывает check(NodeSpawner)
100   Вызывает InActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-904400"></a>

## USceneStateTransitionParametersNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 104 · function

```
FText USceneStateTransitionParametersNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

AST · строки 104–107

```
106 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-904401"></a>

## USceneStateTransitionParametersNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 109 · function

```
void USceneStateTransitionParametersNode::AllocateDefaultPins()
```

AST · строки 109–113

```
111 Вызывает Super::AllocateDefaultPins()
112 Вызывает BuildParameterPins()
```

<a id="sym-904402"></a>

## USceneStateTransitionParametersNode::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 115 · function

```
void USceneStateTransitionParametersNode::BeginDestroy()
```

AST · строки 115–121

```
117 Вызывает Super::BeginDestroy()
119 Вызывает USceneStateMachineTransitionNode::OnParametersChanged().Remove(OnParametersChangedHandle)
120 Вызывает OnParametersChangedHandle.Reset()
```

<a id="sym-904403"></a>

## USceneStateTransitionParametersNode::IsStructurallyEqual

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 123 · function

```
bool USceneStateTransitionParametersNode::IsStructurallyEqual(TConstArrayView<FPropertyBagPropertyDesc> InPropertyDescs) const
```

AST · строки 123–154

```
125 Если (InPropertyDescs.Num() != Pins.Num())
127   Возвращает false
130 Цикл — for (int32 Index = 0; Index < Pins.Num(); ++Index)
132   Объявляет — const UEdGraphPin* const Pin = Pins[Index];
133   Если (!Pin)
135     Возвращает false
138   Объявляет — const FPropertyBagPropertyDesc& PropertyDesc = InPropertyDescs[Index];
139   Если (PropertyDesc.Name != Pin->PinName)
141     Возвращает false
144   Объявляет — FPropertyBagPropertyDesc PinDesc;
145   Вызывает UE::StructUtils::SetPropertyDescFromPin(PinDesc, Pin->PinType)
147   Если (!PropertyDesc.CompatibleType(PinDesc))
149     Возвращает false
153 Возвращает true
```

<a id="sym-904404"></a>

## USceneStateTransitionParametersNode::ClearPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Private/Transition/SceneStateTransitionParametersNode.cpp, строка 156 · function

```
void USceneStateTransitionParametersNode::ClearPins()
```

AST · строки 156–172

```
158 Объявляет — const UBlueprint* Blueprint = GetBlueprint();
159 Перебор — for (UEdGraphPin* Pin : Pins)
161   Вызывает Pin->Modify()
162   Вызывает Pin->MarkAsGarbage()
164   Если (Blueprint)
166     Вызывает FKismetDebugUtilities::RemovePinWatch(Blueprint, Pin)
170 Вызывает Pins.Reset()
171 Вызывает UserDefinedPins.Reset()
```

<a id="sym-904405"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::FStateMachineAction_Node

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 17 · prototype

```
UE::SceneState::Graph::FStateMachineAction_Node::FStateMachineAction_Node()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-904406"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::FStateMachineAction_Node

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 25 · prototype

```
UE_API UE::SceneState::Graph::FStateMachineAction_Node::FStateMachineAction_Node(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0905.md#sym-904222)

<a id="sym-904407"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::StaticGetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 27 · prototype

```
UE_API FName UE::SceneState::Graph::FStateMachineAction_Node::StaticGetTypeId()
```

[Разбор связанной реализации](symbols-0905.md#sym-904223)

<a id="sym-904408"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::GetNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 29 · function

```
USceneStateMachineNode * UE::SceneState::Graph::FStateMachineAction_Node::GetNode() const
```

Возвращает результат NodeWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает NodeWeak.Get()
```

<a id="sym-904409"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::IsParentable

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 35 · prototype

```
UE_API bool UE::SceneState::Graph::FStateMachineAction_Node::IsParentable() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904224)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-904410"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::CanBeRenamed

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 36 · prototype

```
UE_API bool UE::SceneState::Graph::FStateMachineAction_Node::CanBeRenamed() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904225)

<a id="sym-904411"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::GetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 37 · prototype

```
UE_API FName UE::SceneState::Graph::FStateMachineAction_Node::GetTypeId() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904226)

<a id="sym-904412"></a>

## UE::SceneState::Graph::FStateMachineAction_Node::GetPersistentItemDefiningObject

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Actions/SceneStateMachineNodeAction.h, строка 38 · prototype

```
UE_API FEdGraphSchemaActionDefiningObject UE::SceneState::Graph::FStateMachineAction_Node::GetPersistentItemDefiningObject() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904227)

<a id="sym-904413"></a>

## USceneStateMachineConduitNode::USceneStateMachineConduitNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 15 · prototype

```
USceneStateMachineConduitNode::USceneStateMachineConduitNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904228)

<a id="sym-904414"></a>

## USceneStateMachineConduitNode::ShouldWaitForTasksToFinish

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 17 · function

```
bool USceneStateMachineConduitNode::ShouldWaitForTasksToFinish() const
```

AST · строки 17–20

```
19 Возвращает bWaitForTasksToFinish
```

<a id="sym-904415"></a>

## USceneStateMachineConduitNode::CreateBoundGraphInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 23 · prototype

```
UEdGraph * USceneStateMachineConduitNode::CreateBoundGraphInternal()
```

[Разбор связанной реализации](symbols-0905.md#sym-904229)

Комментарий исходника

```
~ Begin USceneStateMachineNode
```

<a id="sym-904416"></a>

## USceneStateMachineConduitNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 27 · prototype

```
void USceneStateMachineConduitNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904230)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904417"></a>

## USceneStateMachineConduitNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 28 · prototype

```
bool USceneStateMachineConduitNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904231)

<a id="sym-904418"></a>

## USceneStateMachineConduitNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 29 · prototype

```
void USceneStateMachineConduitNode::PostPasteNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904232)

<a id="sym-904419"></a>

## USceneStateMachineConduitNode::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 30 · prototype

```
void USceneStateMachineConduitNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904233)

<a id="sym-904420"></a>

## USceneStateMachineConduitNode::GetTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 34 · prototype

```
FText USceneStateMachineConduitNode::GetTitle() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904234)

Комментарий исходника

```
~ Begin ISceneStateTransitionGraphProvider
```

<a id="sym-904421"></a>

## USceneStateMachineConduitNode::IsBoundToGraphLifetime

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 35 · prototype

```
bool USceneStateMachineConduitNode::IsBoundToGraphLifetime(UEdGraph & InGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904235)

<a id="sym-904422"></a>

## USceneStateMachineConduitNode::AsNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineConduitNode.h, строка 36 · prototype

```
UEdGraphNode * USceneStateMachineConduitNode::AsNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904236)

<a id="sym-904423"></a>

## USceneStateMachineEntryNode::USceneStateMachineEntryNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineEntryNode.h, строка 18 · prototype

```
USceneStateMachineEntryNode::USceneStateMachineEntryNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904237)

<a id="sym-904424"></a>

## USceneStateMachineEntryNode::GetStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineEntryNode.h, строка 21 · prototype

```
UE_API USceneStateMachineStateNode * USceneStateMachineEntryNode::GetStateNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904238)

Комментарий исходника

```
Retrieves the first State Node in the State Machine
```

<a id="sym-904425"></a>

## USceneStateMachineEntryNode::GetInputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineEntryNode.h, строка 24 · prototype

```
UEdGraphPin * USceneStateMachineEntryNode::GetInputPin() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904239)

Комментарий исходника

```
~ Begin USceneStateMachineNode
```

<a id="sym-904426"></a>

## USceneStateMachineEntryNode::GetOutputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineEntryNode.h, строка 25 · prototype

```
UEdGraphPin * USceneStateMachineEntryNode::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904240)

<a id="sym-904427"></a>

## USceneStateMachineEntryNode::HasValidPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineEntryNode.h, строка 26 · prototype

```
bool USceneStateMachineEntryNode::HasValidPins() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904241)

<a id="sym-904428"></a>

## USceneStateMachineEntryNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineEntryNode.h, строка 30 · prototype

```
void USceneStateMachineEntryNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904242)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904429"></a>

## USceneStateMachineExitNode::USceneStateMachineExitNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineExitNode.h, строка 14 · prototype

```
USceneStateMachineExitNode::USceneStateMachineExitNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904243)

<a id="sym-904430"></a>

## USceneStateMachineExitNode::GetInputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineExitNode.h, строка 17 · prototype

```
UEdGraphPin * USceneStateMachineExitNode::GetInputPin() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904244)

Комментарий исходника

```
~ Begin USceneStateMachineNode
```

<a id="sym-904431"></a>

## USceneStateMachineExitNode::GetOutputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineExitNode.h, строка 18 · prototype

```
UEdGraphPin * USceneStateMachineExitNode::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904245)

<a id="sym-904432"></a>

## USceneStateMachineExitNode::HasValidPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineExitNode.h, строка 19 · prototype

```
bool USceneStateMachineExitNode::HasValidPins() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904246)

<a id="sym-904433"></a>

## USceneStateMachineExitNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineExitNode.h, строка 23 · prototype

```
void USceneStateMachineExitNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904247)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904434"></a>

## USceneStateMachineNode::GatherTransitions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 20 · prototype

```
UE_API TArray<USceneStateMachineTransitionNode * > USceneStateMachineNode::GatherTransitions(bool bInSortList=false) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904248)

Комментарий исходника

```
Gathers and returns all the transition nodes connected to this state (including bi-directional transitions)
```

<a id="sym-904435"></a>

## USceneStateMachineNode::GetNodeName

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 22 · function

```
FName USceneStateMachineNode::GetNodeName() const
```

AST · строки 22–25

```
24 Возвращает NodeName
```

<a id="sym-904436"></a>

## USceneStateMachineNode::GetNodeType

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 27 · function

```
UE::SceneState::Graph::EStateMachineNodeType USceneStateMachineNode::GetNodeType() const
```

AST · строки 27–30

```
29 Возвращает NodeType
```

<a id="sym-904437"></a>

## USceneStateMachineNode::GetBoundGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 32 · prototype

```
UE_API UEdGraph * USceneStateMachineNode::GetBoundGraph() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904250)

<a id="sym-904438"></a>

## USceneStateMachineNode::GetBoundGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 34 · function

```
TConstArrayView<UEdGraph * > USceneStateMachineNode::GetBoundGraphs() const
```

AST · строки 34–37

```
36 Возвращает BoundGraphs
```

<a id="sym-904439"></a>

## USceneStateMachineNode::GetNodePosition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 39 · function

```
FVector2D USceneStateMachineNode::GetNodePosition() const
```

Возвращает результат FVector2D с аргументами NodePosX, NodePosY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FVector2D(NodePosX, NodePosY)
```

<a id="sym-904440"></a>

## USceneStateMachineNode::GetInputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 44 · function

```
UEdGraphPin * USceneStateMachineNode::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 44–47

```
46 Возвращает Pins[0]
```

<a id="sym-904441"></a>

## USceneStateMachineNode::GetOutputPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 49 · function

```
UEdGraphPin * USceneStateMachineNode::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 49–52

```
51 Возвращает Pins[1]
```

<a id="sym-904442"></a>

## USceneStateMachineNode::HasValidPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 54 · function

```
bool USceneStateMachineNode::HasValidPins() const
```

AST · строки 54–57

```
56 Возвращает GetInputPin() && GetOutputPin()
```

<a id="sym-904443"></a>

## USceneStateMachineNode::ConditionallyCreateBoundGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 59 · prototype

```
bool USceneStateMachineNode::ConditionallyCreateBoundGraph()
```

[Разбор связанной реализации](symbols-0905.md#sym-904251)

<a id="sym-904444"></a>

## USceneStateMachineNode::CreateBoundGraphInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 61 · function

```
UEdGraph * USceneStateMachineNode::CreateBoundGraphInternal()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–64

```
63 Возвращает nullptr
```

<a id="sym-904445"></a>

## USceneStateMachineNode::CleanInvalidBoundGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 67 · prototype

```
void USceneStateMachineNode::CleanInvalidBoundGraphs()
```

[Разбор связанной реализации](symbols-0905.md#sym-904252)

Комментарий исходника

```
Removes null graphs and graphs not outered to this node
```

<a id="sym-904446"></a>

## USceneStateMachineNode::DestroyNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 70 · prototype

```
void USceneStateMachineNode::DestroyNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904258)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904447"></a>

## USceneStateMachineNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 71 · prototype

```
void USceneStateMachineNode::PostPasteNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904254)

<a id="sym-904448"></a>

## USceneStateMachineNode::OnRenameNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 72 · prototype

```
void USceneStateMachineNode::OnRenameNode(const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0905.md#sym-904255)

<a id="sym-904449"></a>

## USceneStateMachineNode::AutowireNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 73 · prototype

```
void USceneStateMachineNode::AutowireNewNode(UEdGraphPin * InSourcePin)
```

[Разбор связанной реализации](symbols-0905.md#sym-904256)

<a id="sym-904450"></a>

## USceneStateMachineNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 74 · prototype

```
FText USceneStateMachineNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904257)

<a id="sym-904451"></a>

## USceneStateMachineNode::GetSubGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 75 · prototype

```
TArray<UEdGraph * > USceneStateMachineNode::GetSubGraphs() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904259)

<a id="sym-904452"></a>

## USceneStateMachineNode::GetJumpTargetForDoubleClick

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 76 · prototype

```
UObject * USceneStateMachineNode::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904260)

<a id="sym-904453"></a>

## USceneStateMachineNode::CanJumpToDefinition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 77 · prototype

```
bool USceneStateMachineNode::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904261)

<a id="sym-904454"></a>

## USceneStateMachineNode::JumpToDefinition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 78 · prototype

```
void USceneStateMachineNode::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904262)

<a id="sym-904455"></a>

## USceneStateMachineNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 79 · prototype

```
bool USceneStateMachineNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * InSchema) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904263)

<a id="sym-904456"></a>

## USceneStateMachineNode::MakeNameValidator

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 80 · prototype

```
TSharedPtr<INameValidatorInterface> USceneStateMachineNode::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904264)

<a id="sym-904457"></a>

## USceneStateMachineNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 84 · prototype

```
void USceneStateMachineNode::PostLoad()
```

[Разбор связанной реализации](symbols-0905.md#sym-904265)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-904458"></a>

## USceneStateMachineNode::HidePins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 89 · prototype

```
void USceneStateMachineNode::HidePins(TConstArrayView<FName> InPinNames)
```

[Разбор связанной реализации](symbols-0905.md#sym-904266)

Комментарий исходника

```
Finds the given pin and sets bHidden true to it
```

<a id="sym-904459"></a>

## USceneStateMachineNode::GenerateNewNodeName

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineNode.h, строка 91 · prototype

```
void USceneStateMachineNode::GenerateNewNodeName()
```

[Разбор связанной реализации](symbols-0905.md#sym-904267)

<a id="sym-904460"></a>

## USceneStateMachineStateNode::USceneStateMachineStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 21 · prototype

```
USceneStateMachineStateNode::USceneStateMachineStateNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904276)

<a id="sym-904461"></a>

## USceneStateMachineStateNode::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 23 · prototype

```
UE_INTERNAL UE_API FOnParametersChanged::RegistrationType & USceneStateMachineStateNode::OnParametersChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-904462"></a>

## USceneStateMachineStateNode::NotifyParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 25 · prototype

```
UE_INTERNAL UE_API void USceneStateMachineStateNode::NotifyParametersChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-904463"></a>

## USceneStateMachineStateNode::GetTaskPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 27 · function

```
UEdGraphPin * USceneStateMachineStateNode::GetTaskPin() const
```

Возвращает результат индексирования Pins значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 27–30

```
29 Возвращает Pins[2]
```

<a id="sym-904464"></a>

## USceneStateMachineStateNode::GetEventHandlers

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 32 · function

```
TConstArrayView<FSceneStateEventHandler> USceneStateMachineStateNode::GetEventHandlers() const
```

AST · строки 32–35

```
34 Возвращает EventHandlers
```

<a id="sym-904465"></a>

## USceneStateMachineStateNode::GetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 38 · prototype

```
UE_INTERNAL UE_API TOptional<uint16> USceneStateMachineStateNode::GetCompiledIndex() const
```

Комментарий исходника

```
Gets the index to the state this node compiled to last
```

<a id="sym-904466"></a>

## USceneStateMachineStateNode::SetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 41 · prototype

```
UE_INTERNAL UE_API void USceneStateMachineStateNode::SetCompiledIndex(uint16 InCompiledIndex)
```

Комментарий исходника

```
Sets the index to the state this node compiled to last
```

<a id="sym-904467"></a>

## USceneStateMachineStateNode::FindEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 44 · prototype

```
bool USceneStateMachineStateNode::FindEventHandlerId(const FSceneStateEventSchemaHandle & InEventSchemaHandle,FGuid & OutHandlerId) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904281)

Комментарий исходника

```
~ Begin ISceneStateEventHandlerProvider
```

<a id="sym-904468"></a>

## USceneStateMachineStateNode::HasValidPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 48 · prototype

```
bool USceneStateMachineStateNode::HasValidPins() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904282)

Комментарий исходника

```
~ Begin USceneStateMachineNode
```

<a id="sym-904469"></a>

## USceneStateMachineStateNode::CreateBoundGraphInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 49 · prototype

```
UEdGraph * USceneStateMachineStateNode::CreateBoundGraphInternal()
```

[Разбор связанной реализации](symbols-0905.md#sym-904283)

<a id="sym-904470"></a>

## USceneStateMachineStateNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 53 · prototype

```
void USceneStateMachineStateNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904284)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904471"></a>

## USceneStateMachineStateNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 54 · prototype

```
bool USceneStateMachineStateNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904285)

<a id="sym-904472"></a>

## USceneStateMachineStateNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 55 · prototype

```
void USceneStateMachineStateNode::PostPasteNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904286)

<a id="sym-904473"></a>

## USceneStateMachineStateNode::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 56 · prototype

```
void USceneStateMachineStateNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904287)

<a id="sym-904474"></a>

## USceneStateMachineStateNode::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 60 · prototype

```
void USceneStateMachineStateNode::PostInitProperties()
```

[Разбор связанной реализации](symbols-0905.md#sym-904288)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-904475"></a>

## USceneStateMachineStateNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 61 · prototype

```
void USceneStateMachineStateNode::PostLoad()
```

[Разбор связанной реализации](symbols-0905.md#sym-904289)

<a id="sym-904476"></a>

## USceneStateMachineStateNode::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 62 · prototype

```
void USceneStateMachineStateNode::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0905.md#sym-904290)

<a id="sym-904477"></a>

## USceneStateMachineStateNode::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 63 · prototype

```
void USceneStateMachineStateNode::PostEditImport()
```

[Разбор связанной реализации](symbols-0905.md#sym-904291)

<a id="sym-904478"></a>

## USceneStateMachineStateNode::GenerateNewParametersId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineStateNode.h, строка 67 · prototype

```
void USceneStateMachineStateNode::GenerateNewParametersId()
```

[Разбор связанной реализации](symbols-0905.md#sym-904292)

Комментарий исходника

```
Called to set a new unique id for parameters (e.g. after duplicating)
```

<a id="sym-904479"></a>

## USceneStateMachineTaskNode::USceneStateMachineTaskNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 29 · prototype

```
USceneStateMachineTaskNode::USceneStateMachineTaskNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904293)

<a id="sym-904480"></a>

## USceneStateMachineTaskNode::GetTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 31 · function

```
TConstStructView<FSceneStateTask> USceneStateMachineTaskNode::GetTask() const
```

AST · строки 31–34

```
33 Возвращает Task
```

<a id="sym-904481"></a>

## USceneStateMachineTaskNode::GetTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 36 · function

```
TStructView<FSceneStateTaskInstance> USceneStateMachineTaskNode::GetTaskInstance()
```

AST · строки 36–39

```
38 Возвращает TaskInstance
```

<a id="sym-904482"></a>

## USceneStateMachineTaskNode::OnPostEditTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 41 · function

```
TMulticastDelegateRegistration<void ()> & USceneStateMachineTaskNode::OnPostEditTask() const
```

Границы Ctags · строки 41–44

```
43 Возвращает OnPostEditTaskDelegate
```

<a id="sym-904483"></a>

## USceneStateMachineTaskNode::SetTaskStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 46 · prototype

```
UE_API bool USceneStateMachineTaskNode::SetTaskStruct(const UScriptStruct * InTaskStruct)
```

[Разбор связанной реализации](symbols-0905.md#sym-904294)

<a id="sym-904484"></a>

## USceneStateMachineTaskNode::SetTaskBlueprintClass

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 48 · prototype

```
UE_API void USceneStateMachineTaskNode::SetTaskBlueprintClass(TSubclassOf<USceneStateBlueprintableTask> InTaskClass)
```

[Разбор связанной реализации](symbols-0905.md#sym-904295)

<a id="sym-904485"></a>

## USceneStateMachineTaskNode::FindDataViewById

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 50 · prototype

```
UE_API bool USceneStateMachineTaskNode::FindDataViewById(const FGuid & InStructId,FStructView & OutDataView)
```

[Разбор связанной реализации](symbols-0905.md#sym-904296)

<a id="sym-904486"></a>

## USceneStateMachineTaskNode::GetTaskId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 52 · function

```
const FGuid & USceneStateMachineTaskNode::GetTaskId() const
```

Границы Ctags · строки 52–55

```
54 Возвращает TaskId
```

<a id="sym-904487"></a>

## USceneStateMachineTaskNode::GetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 58 · prototype

```
UE_INTERNAL UE_API TOptional<uint16> USceneStateMachineTaskNode::GetCompiledIndex() const
```

Комментарий исходника

```
Gets the index to the task this node compiled to last
```

<a id="sym-904488"></a>

## USceneStateMachineTaskNode::SetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 61 · prototype

```
UE_INTERNAL UE_API void USceneStateMachineTaskNode::SetCompiledIndex(uint16 InCompiledIndex)
```

Комментарий исходника

```
Sets the index to the task this node compiled to last
```

<a id="sym-904489"></a>

## USceneStateMachineTaskNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 64 · prototype

```
void USceneStateMachineTaskNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904299)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904490"></a>

## USceneStateMachineTaskNode::OnRenameNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 65 · prototype

```
void USceneStateMachineTaskNode::OnRenameNode(const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0905.md#sym-904300)

<a id="sym-904491"></a>

## USceneStateMachineTaskNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 66 · prototype

```
FText USceneStateMachineTaskNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904301)

<a id="sym-904492"></a>

## USceneStateMachineTaskNode::GetTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 67 · prototype

```
FText USceneStateMachineTaskNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904302)

<a id="sym-904493"></a>

## USceneStateMachineTaskNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 68 · prototype

```
bool USceneStateMachineTaskNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904303)

<a id="sym-904494"></a>

## USceneStateMachineTaskNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 69 · prototype

```
void USceneStateMachineTaskNode::PostPasteNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904304)

<a id="sym-904495"></a>

## USceneStateMachineTaskNode::GetJumpTargetForDoubleClick

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 70 · prototype

```
UObject * USceneStateMachineTaskNode::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904305)

<a id="sym-904496"></a>

## USceneStateMachineTaskNode::MakeNameValidator

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 71 · prototype

```
TSharedPtr<INameValidatorInterface> USceneStateMachineTaskNode::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904306)

<a id="sym-904497"></a>

## USceneStateMachineTaskNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 75 · prototype

```
void USceneStateMachineTaskNode::PostLoad()
```

[Разбор связанной реализации](symbols-0905.md#sym-904307)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-904498"></a>

## USceneStateMachineTaskNode::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 76 · prototype

```
void USceneStateMachineTaskNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0905.md#sym-904308)

<a id="sym-904499"></a>

## USceneStateMachineTaskNode::PostEditChangeChainProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 77 · prototype

```
void USceneStateMachineTaskNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904309)

<a id="sym-904500"></a>

## USceneStateMachineTaskNode::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 78 · prototype

```
void USceneStateMachineTaskNode::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0905.md#sym-904310)

<a id="sym-904501"></a>

## USceneStateMachineTaskNode::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 79 · prototype

```
void USceneStateMachineTaskNode::PostEditImport()
```

[Разбор связанной реализации](symbols-0905.md#sym-904311)

<a id="sym-904502"></a>

## USceneStateMachineTaskNode::GetTaskPropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 82 · function

```
FName USceneStateMachineTaskNode::GetTaskPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneStateMachineTaskNode, Task. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GET_MEMBER_NAME_CHECKED(USceneStateMachineTaskNode, Task)
```

<a id="sym-904503"></a>

## USceneStateMachineTaskNode::GetTaskInstancePropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 87 · function

```
FName USceneStateMachineTaskNode::GetTaskInstancePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneStateMachineTaskNode, TaskInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GET_MEMBER_NAME_CHECKED(USceneStateMachineTaskNode, TaskInstance)
```

<a id="sym-904504"></a>

## USceneStateMachineTaskNode::GetChangedObject

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 94 · prototype

```
UE::SceneState::ETaskObjectType USceneStateMachineTaskNode::GetChangedObject(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904312)

Комментарий исходника

```
Determines whether the changed property comes from the task or task instance object, or none of them
```

<a id="sym-904505"></a>

## USceneStateMachineTaskNode::PostEditChangeTask

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 97 · prototype

```
void USceneStateMachineTaskNode::PostEditChangeTask(FPropertyChangedChainEvent & InPropertyChangedEvent,UE::SceneState::ETaskObjectType InChangedObject)
```

[Разбор связанной реализации](symbols-0905.md#sym-904313)

Комментарий исходника

```
Called on PostEditChangeChainProperty when the property that changed came from a Task or task instance object
```

<a id="sym-904506"></a>

## USceneStateMachineTaskNode::MakeContext

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 100 · prototype

```
FSceneStateTaskDescContext USceneStateMachineTaskNode::MakeContext() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904314)

Комментарий исходника

```
Create context for this task node
```

<a id="sym-904507"></a>

## USceneStateMachineTaskNode::MakeMutableContext

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 103 · prototype

```
FSceneStateTaskDescMutableContext USceneStateMachineTaskNode::MakeMutableContext()
```

[Разбор связанной реализации](symbols-0905.md#sym-904315)

Комментарий исходника

```
Creates a mutable context for this task node
```

<a id="sym-904508"></a>

## USceneStateMachineTaskNode::RebuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 106 · prototype

```
void USceneStateMachineTaskNode::RebuildTaskInstance()
```

[Разбор связанной реализации](symbols-0905.md#sym-904316)

Комментарий исходника

```
Rebuilds the task instance by recreating any instanced objects / or re-initializing any 'instance' guid property
```

<a id="sym-904509"></a>

## USceneStateMachineTaskNode::OnTaskChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 109 · prototype

```
void USceneStateMachineTaskNode::OnTaskChanged()
```

[Разбор связанной реализации](symbols-0905.md#sym-904317)

Комментарий исходника

```
Called when the task has changed its type, or a property related to the task / task instance has changed.
```

<a id="sym-904510"></a>

## USceneStateMachineTaskNode::OnStructIdChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 112 · prototype

```
void USceneStateMachineTaskNode::OnStructIdChanged(const UE::SceneState::FStructIdChange & InChange)
```

[Разбор связанной реализации](symbols-0905.md#sym-904318)

Комментарий исходника

```
Called when a struct id has changed
```

<a id="sym-904511"></a>

## USceneStateMachineTaskNode::GenerateNewTaskId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTaskNode.h, строка 115 · prototype

```
void USceneStateMachineTaskNode::GenerateNewTaskId()
```

[Разбор связанной реализации](symbols-0905.md#sym-904319)

Комментарий исходника

```
Generates a new task id for this task node, notifying the binding owner of a struct id change
```

<a id="sym-904512"></a>

## USceneStateMachineTransitionNode::USceneStateMachineTransitionNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 18 · prototype

```
USceneStateMachineTransitionNode::USceneStateMachineTransitionNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904320)

<a id="sym-904513"></a>

## USceneStateMachineTransitionNode::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 22 · prototype

```
FOnParametersChanged::RegistrationType & USceneStateMachineTransitionNode::OnParametersChanged()
```

[Разбор связанной реализации](symbols-0905.md#sym-904321)

<a id="sym-904514"></a>

## USceneStateMachineTransitionNode::NotifyParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 24 · prototype

```
void USceneStateMachineTransitionNode::NotifyParametersChanged()
```

[Разбор связанной реализации](symbols-0905.md#sym-904322)

<a id="sym-904515"></a>

## USceneStateMachineTransitionNode::GetTransitionsToRelink

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 26 · prototype

```
UE_API TArray<USceneStateMachineTransitionNode * > USceneStateMachineTransitionNode::GetTransitionsToRelink(UEdGraphPin * InSourcePin,UEdGraphPin * InOldTargetPin,TConstArrayView<UEdGraphNode * > InSelectedGraphNodes)
```

[Разбор связанной реализации](symbols-0905.md#sym-904323)

<a id="sym-904516"></a>

## USceneStateMachineTransitionNode::GetSourceNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 30 · prototype

```
UE_API USceneStateMachineNode * USceneStateMachineTransitionNode::GetSourceNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904324)

<a id="sym-904517"></a>

## USceneStateMachineTransitionNode::GetTargetNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 32 · prototype

```
UE_API USceneStateMachineNode * USceneStateMachineTransitionNode::GetTargetNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904325)

<a id="sym-904518"></a>

## USceneStateMachineTransitionNode::GetPriority

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 34 · function

```
int32 USceneStateMachineTransitionNode::GetPriority() const
```

AST · строки 34–37

```
36 Возвращает Priority
```

<a id="sym-904519"></a>

## USceneStateMachineTransitionNode::ShouldWaitForTasksToFinish

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 39 · function

```
bool USceneStateMachineTransitionNode::ShouldWaitForTasksToFinish() const
```

AST · строки 39–42

```
41 Возвращает bWaitForTasksToFinish
```

<a id="sym-904520"></a>

## USceneStateMachineTransitionNode::GetParametersId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 44 · function

```
const FGuid & USceneStateMachineTransitionNode::GetParametersId() const
```

Границы Ctags · строки 44–47

```
46 Возвращает ParametersId
```

<a id="sym-904521"></a>

## USceneStateMachineTransitionNode::GetParameters

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 49 · function

```
const FInstancedPropertyBag & USceneStateMachineTransitionNode::GetParameters() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Parameters
```

<a id="sym-904522"></a>

## USceneStateMachineTransitionNode::GetParametersMutable

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 54 · function

```
FInstancedPropertyBag & USceneStateMachineTransitionNode::GetParametersMutable()
```

Границы Ctags · строки 54–57

```
56 Возвращает Parameters
```

<a id="sym-904523"></a>

## USceneStateMachineTransitionNode::CreateConnections

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 59 · prototype

```
void USceneStateMachineTransitionNode::CreateConnections(USceneStateMachineNode * InSourceState,USceneStateMachineNode * InTargetState)
```

[Разбор связанной реализации](symbols-0905.md#sym-904326)

<a id="sym-904524"></a>

## USceneStateMachineTransitionNode::RelinkHead

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 65 · prototype

```
void USceneStateMachineTransitionNode::RelinkHead(USceneStateMachineNode * InNewTargetState)
```

[Разбор связанной реализации](symbols-0905.md#sym-904327)

Комментарий исходника

```
Relink transition head (where the arrow is of a state transition) to a new state.
@param InNewTargetState The new transition target
```

<a id="sym-904525"></a>

## USceneStateMachineTransitionNode::CreateBoundGraphInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 68 · prototype

```
UEdGraph * USceneStateMachineTransitionNode::CreateBoundGraphInternal()
```

[Разбор связанной реализации](symbols-0905.md#sym-904328)

Комментарий исходника

```
~ Begin USceneStateMachineNode
```

<a id="sym-904526"></a>

## USceneStateMachineTransitionNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 72 · prototype

```
void USceneStateMachineTransitionNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904329)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904527"></a>

## USceneStateMachineTransitionNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 73 · prototype

```
FText USceneStateMachineTransitionNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904330)

<a id="sym-904528"></a>

## USceneStateMachineTransitionNode::GetTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 74 · prototype

```
FText USceneStateMachineTransitionNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904331)

<a id="sym-904529"></a>

## USceneStateMachineTransitionNode::PinConnectionListChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 75 · prototype

```
void USceneStateMachineTransitionNode::PinConnectionListChanged(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0905.md#sym-904332)

<a id="sym-904530"></a>

## USceneStateMachineTransitionNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 76 · function

```
bool USceneStateMachineTransitionNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-904531"></a>

## USceneStateMachineTransitionNode::PostPasteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 77 · prototype

```
void USceneStateMachineTransitionNode::PostPasteNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904333)

<a id="sym-904532"></a>

## USceneStateMachineTransitionNode::PostPlacedNewNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 78 · prototype

```
void USceneStateMachineTransitionNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904334)

<a id="sym-904533"></a>

## USceneStateMachineTransitionNode::GetTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 82 · prototype

```
FText USceneStateMachineTransitionNode::GetTitle() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904335)

Комментарий исходника

```
~ Begin ISceneStateTransitionGraphProvider
```

<a id="sym-904534"></a>

## USceneStateMachineTransitionNode::IsBoundToGraphLifetime

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 83 · prototype

```
bool USceneStateMachineTransitionNode::IsBoundToGraphLifetime(UEdGraph & InGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904336)

<a id="sym-904535"></a>

## USceneStateMachineTransitionNode::AsNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 84 · prototype

```
UEdGraphNode * USceneStateMachineTransitionNode::AsNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904337)

<a id="sym-904536"></a>

## USceneStateMachineTransitionNode::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 88 · prototype

```
void USceneStateMachineTransitionNode::PostInitProperties()
```

[Разбор связанной реализации](symbols-0905.md#sym-904338)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-904537"></a>

## USceneStateMachineTransitionNode::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 89 · prototype

```
void USceneStateMachineTransitionNode::PostLoad()
```

[Разбор связанной реализации](symbols-0905.md#sym-904339)

<a id="sym-904538"></a>

## USceneStateMachineTransitionNode::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 90 · prototype

```
void USceneStateMachineTransitionNode::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0905.md#sym-904340)

<a id="sym-904539"></a>

## USceneStateMachineTransitionNode::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 91 · prototype

```
void USceneStateMachineTransitionNode::PostEditImport()
```

[Разбор связанной реализации](symbols-0905.md#sym-904341)

<a id="sym-904540"></a>

## USceneStateMachineTransitionNode::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 92 · prototype

```
void USceneStateMachineTransitionNode::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904342)

<a id="sym-904541"></a>

## USceneStateMachineTransitionNode::GetParametersIdName

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 95 · function

```
FName USceneStateMachineTransitionNode::GetParametersIdName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneStateMachineTransitionNode, ParametersId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GET_MEMBER_NAME_CHECKED(USceneStateMachineTransitionNode, ParametersId)
```

<a id="sym-904542"></a>

## USceneStateMachineTransitionNode::GetParametersName

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 100 · function

```
FName USceneStateMachineTransitionNode::GetParametersName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneStateMachineTransitionNode, Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает GET_MEMBER_NAME_CHECKED(USceneStateMachineTransitionNode, Parameters)
```

<a id="sym-904543"></a>

## USceneStateMachineTransitionNode::GenerateNewParametersId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Nodes/SceneStateMachineTransitionNode.h, строка 107 · prototype

```
void USceneStateMachineTransitionNode::GenerateNewParametersId()
```

[Разбор связанной реализации](symbols-0905.md#sym-904343)

Комментарий исходника

```
Called to set a new unique id for parameters (e.g. after duplicating)
```

<a id="sym-904544"></a>

## USceneStateMachineGraph::USceneStateMachineGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 23 · prototype

```
USceneStateMachineGraph::USceneStateMachineGraph()
```

[Разбор связанной реализации](symbols-0905.md#sym-904344)

<a id="sym-904545"></a>

## USceneStateMachineGraph::OnParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 25 · prototype

```
UE_API FOnParametersChanged::RegistrationType & USceneStateMachineGraph::OnParametersChanged()
```

[Разбор связанной реализации](symbols-0905.md#sym-904345)

<a id="sym-904546"></a>

## USceneStateMachineGraph::NotifyParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 27 · prototype

```
UE_API void USceneStateMachineGraph::NotifyParametersChanged()
```

[Разбор связанной реализации](symbols-0905.md#sym-904346)

<a id="sym-904547"></a>

## USceneStateMachineGraph::GetEntryNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 29 · prototype

```
UE_API USceneStateMachineEntryNode * USceneStateMachineGraph::GetEntryNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904347)

<a id="sym-904548"></a>

## USceneStateMachineGraph::GetParentStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 32 · prototype

```
UE_API USceneStateMachineStateNode * USceneStateMachineGraph::GetParentStateNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904348)

Комментарий исходника

```
Returns the parent node if it's a state machine nested in a state node
```

<a id="sym-904549"></a>

## USceneStateMachineGraph::IsRootStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 35 · prototype

```
UE_API bool USceneStateMachineGraph::IsRootStateMachine() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904349)

Комментарий исходника

```
Returns whether the state machine is at the root level (i.e. directly under the blueprint and not nested under a state node)
```

<a id="sym-904550"></a>

## USceneStateMachineGraph::GetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 38 · prototype

```
UE_INTERNAL UE_API TOptional<uint16> USceneStateMachineGraph::GetCompiledIndex() const
```

Комментарий исходника

```
Get the index to the state machine this node compiled to last
```

<a id="sym-904551"></a>

## USceneStateMachineGraph::SetCompiledIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 41 · prototype

```
UE_INTERNAL UE_API void USceneStateMachineGraph::SetCompiledIndex(uint16 InCompiledIndex)
```

Комментарий исходника

```
Sets the index to the state machine this node compiled to last
```

<a id="sym-904552"></a>

## USceneStateMachineGraph::AddNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 44 · prototype

```
UE_API void USceneStateMachineGraph::AddNode(UEdGraphNode * InNodeToAdd,bool bInUserAction,bool bInSelectNewNode)
```

[Разбор связанной реализации](symbols-0905.md#sym-904352)

Комментарий исходника

```
~ Begin UEdGraph
```

<a id="sym-904553"></a>

## USceneStateMachineGraph::PostInitProperties

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 48 · prototype

```
UE_API void USceneStateMachineGraph::PostInitProperties()
```

[Разбор связанной реализации](symbols-0905.md#sym-904353)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-904554"></a>

## USceneStateMachineGraph::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 49 · prototype

```
UE_API void USceneStateMachineGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0905.md#sym-904354)

<a id="sym-904555"></a>

## USceneStateMachineGraph::PostDuplicate

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 50 · prototype

```
UE_API void USceneStateMachineGraph::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0905.md#sym-904355)

<a id="sym-904556"></a>

## USceneStateMachineGraph::PostEditImport

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 51 · prototype

```
UE_API void USceneStateMachineGraph::PostEditImport()
```

[Разбор связанной реализации](symbols-0905.md#sym-904356)

<a id="sym-904557"></a>

## USceneStateMachineGraph::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 52 · prototype

```
UE_API void USceneStateMachineGraph::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904357)

<a id="sym-904558"></a>

## USceneStateMachineGraph::GenerateNewParametersId

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraph.h, строка 56 · prototype

```
void USceneStateMachineGraph::GenerateNewParametersId()
```

[Разбор связанной реализации](symbols-0905.md#sym-904358)

Комментарий исходника

```
Called to set a new unique id for parameters (e.g. after duplicating)
```

<a id="sym-904559"></a>

## USceneStateMachineGraphSchema::FindConnectedStateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 33 · prototype

```
UE_API USceneStateMachineStateNode * USceneStateMachineGraphSchema::FindConnectedStateNode(const UEdGraphNode * InTaskNode)
```

[Разбор связанной реализации](symbols-0905.md#sym-904362)

Комментарий исходника

```
Attempts to find the State Node connected to the given Task Node
```

<a id="sym-904560"></a>

## USceneStateMachineGraphSchema::GetGraphType

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 36 · prototype

```
EGraphType USceneStateMachineGraphSchema::GetGraphType(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904363)

Комментарий исходника

```
~ Begin UEdGraphSchema
```

<a id="sym-904561"></a>

## USceneStateMachineGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 37 · prototype

```
void USceneStateMachineGraphSchema::CreateDefaultNodesForGraph(UEdGraph & InGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904364)

<a id="sym-904562"></a>

## USceneStateMachineGraphSchema::GetGraphContextActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 38 · prototype

```
void USceneStateMachineGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904365)

<a id="sym-904563"></a>

## USceneStateMachineGraphSchema::GetContextMenuActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 39 · prototype

```
void USceneStateMachineGraphSchema::GetContextMenuActions(UToolMenu * InMenu,UGraphNodeContextMenuContext * InContext) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904366)

<a id="sym-904564"></a>

## USceneStateMachineGraphSchema::CanCreateConnection

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 40 · prototype

```
const FPinConnectionResponse USceneStateMachineGraphSchema::CanCreateConnection(const UEdGraphPin * InSourcePin,const UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904367)

<a id="sym-904565"></a>

## USceneStateMachineGraphSchema::TryCreateConnection

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 41 · prototype

```
bool USceneStateMachineGraphSchema::TryCreateConnection(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904368)

<a id="sym-904566"></a>

## USceneStateMachineGraphSchema::CreateAutomaticConversionNodeAndConnections

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 42 · prototype

```
bool USceneStateMachineGraphSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904369)

<a id="sym-904567"></a>

## USceneStateMachineGraphSchema::TryRelinkConnectionTarget

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 43 · prototype

```
bool USceneStateMachineGraphSchema::TryRelinkConnectionTarget(UEdGraphPin * InSourcePin,UEdGraphPin * InOldTargetPin,UEdGraphPin * InNewTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904370)

<a id="sym-904568"></a>

## USceneStateMachineGraphSchema::IsConnectionRelinkingAllowed

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 44 · prototype

```
bool USceneStateMachineGraphSchema::IsConnectionRelinkingAllowed(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904371)

<a id="sym-904569"></a>

## USceneStateMachineGraphSchema::CanRelinkConnectionToPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 45 · prototype

```
const FPinConnectionResponse USceneStateMachineGraphSchema::CanRelinkConnectionToPin(const UEdGraphPin * InOldSourcePin,const UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904372)

<a id="sym-904570"></a>

## USceneStateMachineGraphSchema::GetPinTypeColor

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 46 · prototype

```
FLinearColor USceneStateMachineGraphSchema::GetPinTypeColor(const FEdGraphPinType & InPinType) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904373)

<a id="sym-904571"></a>

## USceneStateMachineGraphSchema::GetGraphDisplayInformation

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 47 · prototype

```
void USceneStateMachineGraphSchema::GetGraphDisplayInformation(const UEdGraph & InGraph,FGraphDisplayInfo & OutDisplayInfo) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904374)

<a id="sym-904572"></a>

## USceneStateMachineGraphSchema::BreakNodeLinks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 48 · prototype

```
void USceneStateMachineGraphSchema::BreakNodeLinks(UEdGraphNode & InTargetNode) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904375)

<a id="sym-904573"></a>

## USceneStateMachineGraphSchema::BreakPinLinks

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 49 · prototype

```
void USceneStateMachineGraphSchema::BreakPinLinks(UEdGraphPin & InTargetPin,bool bInSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904376)

<a id="sym-904574"></a>

## USceneStateMachineGraphSchema::BreakSinglePinLink

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 50 · prototype

```
void USceneStateMachineGraphSchema::BreakSinglePinLink(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904377)

<a id="sym-904575"></a>

## USceneStateMachineGraphSchema::CreateConnectionWithTransition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 60 · prototype

```
void USceneStateMachineGraphSchema::CreateConnectionWithTransition(const FTransitionConnectionParams & InParams) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904378)

<a id="sym-904576"></a>

## USceneStateMachineGraphSchema::GetGraphContextCoreActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 64 · prototype

```
void USceneStateMachineGraphSchema::GetGraphContextCoreActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904379)

Комментарий исходника

```
Gathers the core actions for the context menu
```

<a id="sym-904577"></a>

## USceneStateMachineGraphSchema::GetGraphContextTaskActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphSchema.h, строка 67 · prototype

```
void USceneStateMachineGraphSchema::GetGraphContextTaskActions(FGraphContextMenuBuilder & InContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904381)

Комментарий исходника

```
Gathers the task actions for the context menu
```

<a id="sym-904578"></a>

## UE::SceneState::Graph::CanDirectlyRemoveGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphUtils.h, строка 15 · prototype

```
UE_API bool UE::SceneState::Graph::CanDirectlyRemoveGraph(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0905.md#sym-904383)

<a id="sym-904579"></a>

## UE::SceneState::Graph::RemoveGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphUtils.h, строка 17 · prototype

```
UE_API void UE::SceneState::Graph::RemoveGraph(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0905.md#sym-904384)

<a id="sym-904580"></a>

## UE::SceneState::Graph::GetPropertyDescAsPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/SceneStateMachineGraphUtils.h, строка 20 · prototype

```
UE_API FEdGraphPinType UE::SceneState::Graph::GetPropertyDescAsPin(const FPropertyBagPropertyDesc & InPropertyDesc)
```

[Разбор связанной реализации](symbols-0905.md#sym-904386)

Комментарий исходника

```
Gets the given property desc as a pin compatible for blueprints
```

<a id="sym-904581"></a>

## USceneStateTransitionParametersNode::USceneStateTransitionParametersNode

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 17 · prototype

```
USceneStateTransitionParametersNode::USceneStateTransitionParametersNode()
```

[Разбор связанной реализации](symbols-0905.md#sym-904392)

<a id="sym-904582"></a>

## USceneStateTransitionParametersNode::OnTransitionParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 19 · prototype

```
void USceneStateTransitionParametersNode::OnTransitionParametersChanged(USceneStateMachineTransitionNode & InTransitionNode)
```

[Разбор связанной реализации](symbols-0905.md#sym-904393)

<a id="sym-904583"></a>

## USceneStateTransitionParametersNode::BuildParameterPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 23 · prototype

```
void USceneStateTransitionParametersNode::BuildParameterPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904394)

Комментарий исходника

```
Builds the pins matching the outer state machine graph's parameters
```

<a id="sym-904584"></a>

## USceneStateTransitionParametersNode::IsStructurallyEqual

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 26 · prototype

```
bool USceneStateTransitionParametersNode::IsStructurallyEqual(TConstArrayView<FPropertyBagPropertyDesc> InPropertyDescs) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904403)

Комментарий исходника

```
Returns whether the Pin structure is equal with the property desc structure (i.e. same count, same names and same types)
```

<a id="sym-904585"></a>

## USceneStateTransitionParametersNode::ClearPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 29 · prototype

```
void USceneStateTransitionParametersNode::ClearPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904404)

Комментарий исходника

```
Removes all the user pin definitions and pins from this node
```

<a id="sym-904586"></a>

## USceneStateTransitionParametersNode::CreatePinFromUserDefinition

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 32 · prototype

```
UEdGraphPin * USceneStateTransitionParametersNode::CreatePinFromUserDefinition(const TSharedPtr<FUserPinInfo> InNewPinInfo)
```

[Разбор связанной реализации](symbols-0905.md#sym-904395)

Комментарий исходника

```
~ Begin UK2Node_EditablePinBase
```

<a id="sym-904587"></a>

## USceneStateTransitionParametersNode::CanCreateUserDefinedPin

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 33 · prototype

```
bool USceneStateTransitionParametersNode::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0905.md#sym-904396)

<a id="sym-904588"></a>

## USceneStateTransitionParametersNode::ModifyUserDefinedPinDefaultValue

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 34 · prototype

```
bool USceneStateTransitionParametersNode::ModifyUserDefinedPinDefaultValue(TSharedPtr<FUserPinInfo> InPinInfo,const FString & InNewDefaultValue)
```

[Разбор связанной реализации](symbols-0905.md#sym-904397)

<a id="sym-904589"></a>

## USceneStateTransitionParametersNode::IsNodePure

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 38 · prototype

```
bool USceneStateTransitionParametersNode::IsNodePure() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904398)

Комментарий исходника

```
~ Begin UK2Node
```

<a id="sym-904590"></a>

## USceneStateTransitionParametersNode::GetMenuActions

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 39 · prototype

```
void USceneStateTransitionParametersNode::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904399)

<a id="sym-904591"></a>

## USceneStateTransitionParametersNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 43 · prototype

```
FText USceneStateTransitionParametersNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904400)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904592"></a>

## USceneStateTransitionParametersNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 44 · prototype

```
void USceneStateTransitionParametersNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904401)

<a id="sym-904593"></a>

## USceneStateTransitionParametersNode::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/Public/Transition/SceneStateTransitionParametersNode.h, строка 48 · prototype

```
void USceneStateTransitionParametersNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0905.md#sym-904402)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-904594"></a>

## FSceneStateBooleanFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateBooleanFunctions.cpp, строка 6 · function

```
const UScriptStruct * FSceneStateBooleanFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904595"></a>

## FSceneStateBooleanAndFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateBooleanFunctions.cpp, строка 12 · function

```
void FSceneStateBooleanAndFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 12–16

```
14 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
15 Записывает в InstanceData.bOutput значение InstanceData.bLeft && InstanceData.bRight
```

<a id="sym-904596"></a>

## FSceneStateBooleanOrFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateBooleanFunctions.cpp, строка 18 · function

```
void FSceneStateBooleanOrFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 18–22

```
20 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
21 Записывает в InstanceData.bOutput значение InstanceData.bLeft || InstanceData.bRight
```

<a id="sym-904597"></a>

## FSceneStateBooleanXorFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateBooleanFunctions.cpp, строка 24 · function

```
void FSceneStateBooleanXorFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 24–28

```
26 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
27 Записывает в InstanceData.bOutput значение InstanceData.bLeft ^ InstanceData.bRight
```

<a id="sym-904598"></a>

## FSceneStateBooleanNotFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateBooleanFunctions.cpp, строка 31 · function

```
const UScriptStruct * FSceneStateBooleanNotFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904599"></a>

## FSceneStateBooleanNotFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateBooleanFunctions.cpp, строка 37 · function

```
void FSceneStateBooleanNotFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 37–41

```
39 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
40 Записывает в InstanceData.bOutput значение !InstanceData.bInput
```

<a id="sym-904600"></a>

## FSceneStateDoubleFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateFloatFunctions.cpp, строка 8 · function

```
const UScriptStruct * FSceneStateDoubleFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904601"></a>

## FSceneStateAddDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateFloatFunctions.cpp, строка 14 · function

```
void FSceneStateAddDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 14–18

```
16 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
17 Записывает в InstanceData.Output значение InstanceData.Left + InstanceData.Right
```

<a id="sym-904602"></a>

## FSceneStateSubtractDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateFloatFunctions.cpp, строка 20 · function

```
void FSceneStateSubtractDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 20–24

```
22 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
23 Записывает в InstanceData.Output значение InstanceData.Left - InstanceData.Right
```

<a id="sym-904603"></a>

## FSceneStateMultiplyDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateFloatFunctions.cpp, строка 26 · function

```
void FSceneStateMultiplyDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 26–30

```
28 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
29 Записывает в InstanceData.Output значение InstanceData.Left * InstanceData.Right
```

<a id="sym-904604"></a>

## FSceneStateDivideDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateFloatFunctions.cpp, строка 32 · function

```
void FSceneStateDivideDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 32–44

```
34 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
35 Если (!FMath::IsNearlyZero(InstanceData.Right))
37   Записывает в InstanceData.Output значение InstanceData.Left / InstanceData.Right
39 Иначе
41   Вызывает UE_LOGF(LogSceneStateTasks, Warning, "[%ls] Attempting to divide %f by zero", *InContext.GetExecutionContextName(), InstanceData.Left)
42   Записывает в InstanceData.Output значение 0.0
```

<a id="sym-904605"></a>

## FSceneStateTextFromStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateFromStringFunctions.cpp, строка 5 · function

```
void FSceneStateTextFromStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 5–9

```
7 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
8 Записывает в InstanceData.Output значение FText::FromString(InstanceData.String)
```

<a id="sym-904606"></a>

## FSceneStateNameFromStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateFromStringFunctions.cpp, строка 11 · function

```
void FSceneStateNameFromStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 11–15

```
13 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
14 Записывает в InstanceData.Output значение FName(InstanceData.String)
```

<a id="sym-904607"></a>

## FSceneStateIntegerFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateIntegerFunctions.cpp, строка 8 · function

```
const UScriptStruct * FSceneStateIntegerFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904608"></a>

## FSceneStateAddIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateIntegerFunctions.cpp, строка 14 · function

```
void FSceneStateAddIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 14–18

```
16 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
17 Записывает в InstanceData.Output значение InstanceData.Left + InstanceData.Right
```

<a id="sym-904609"></a>

## FSceneStateSubtractIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateIntegerFunctions.cpp, строка 20 · function

```
void FSceneStateSubtractIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 20–24

```
22 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
23 Записывает в InstanceData.Output значение InstanceData.Left - InstanceData.Right
```

<a id="sym-904610"></a>

## FSceneStateMultiplyIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateIntegerFunctions.cpp, строка 26 · function

```
void FSceneStateMultiplyIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 26–30

```
28 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
29 Записывает в InstanceData.Output значение InstanceData.Left * InstanceData.Right
```

<a id="sym-904611"></a>

## FSceneStateDivideIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateIntegerFunctions.cpp, строка 32 · function

```
void FSceneStateDivideIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 32–44

```
34 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
35 Если (InstanceData.Right != 0)
37   Записывает в InstanceData.Output значение InstanceData.Left / InstanceData.Right
39 Иначе
41   Вызывает UE_LOGF(LogSceneStateTasks, Warning, "[%ls] Attempting to divide %d by zero", *InContext.GetExecutionContextName(), InstanceData.Left)
42   Записывает в InstanceData.Output значение 0
```

<a id="sym-904612"></a>

## FSceneStateConcatenateStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateStringFunctions.cpp, строка 6 · function

```
const UScriptStruct * FSceneStateConcatenateStringFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904613"></a>

## FSceneStateConcatenateStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateStringFunctions.cpp, строка 12 · function

```
void FSceneStateConcatenateStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 12–16

```
14 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
15 Записывает в InstanceData.Output значение InstanceData.Left + InstanceData.Right
```

<a id="sym-904614"></a>

## FSceneStateTextToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateToStringFunctions.cpp, строка 5 · function

```
void FSceneStateTextToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 5–9

```
7 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
8 Записывает в InstanceData.Output значение InstanceData.Value.ToString()
```

<a id="sym-904615"></a>

## FSceneStateNameToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateToStringFunctions.cpp, строка 11 · function

```
void FSceneStateNameToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 11–15

```
13 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
14 Записывает в InstanceData.Output значение InstanceData.Value.ToString()
```

<a id="sym-904616"></a>

## FSceneStateIntegerToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateToStringFunctions.cpp, строка 17 · function

```
void FSceneStateIntegerToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 17–21

```
19 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
20 Записывает в InstanceData.Output значение FString::FromInt(InstanceData.Value)
```

<a id="sym-904617"></a>

## FSceneStateDoubleToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Functions/SceneStateToStringFunctions.cpp, строка 23 · function

```
void FSceneStateDoubleToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 23–27

```
25 Объявляет — FInstanceDataType& InstanceData = InFunctionInstance.Get<FInstanceDataType>();
26 Записывает в InstanceData.Output значение FString::SanitizeFloat(InstanceData.Value)
```

<a id="sym-904618"></a>

## FSceneStateDelayTask::FSceneStateDelayTask

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateDelayTask.cpp, строка 6 · function

```
FSceneStateDelayTask::FSceneStateDelayTask()
```

Передаёт управление SetFlags с аргументами ESceneStateTaskFlags::Ticks. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает SetFlags(ESceneStateTaskFlags::Ticks)
```

<a id="sym-904619"></a>

## FSceneStateDelayTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateDelayTask.cpp, строка 12 · function

```
const UScriptStruct * FSceneStateDelayTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904620"></a>

## FSceneStateDelayTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateDelayTask.cpp, строка 18 · function

```
void FSceneStateDelayTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 18–27

```
20 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
21 Записывает в Instance.ElapsedTime значение 0.f
23 Если (Instance.Delay < UE_SMALL_NUMBER)
25   Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904621"></a>

## FSceneStateDelayTask::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateDelayTask.cpp, строка 29 · function

```
void FSceneStateDelayTask::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

AST · строки 29–38

```
31 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
32 Обновляет Instance.ElapsedTime операцией += с InDeltaSeconds
34 Если (Instance.ElapsedTime >= Instance.Delay)
36   Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904622"></a>

## FSceneStatePrintStringTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStatePrintStringTask.cpp, строка 8 · function

```
const UScriptStruct * FSceneStatePrintStringTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904623"></a>

## FSceneStatePrintStringTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStatePrintStringTask.cpp, строка 14 · function

```
void FSceneStatePrintStringTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 14–29

```
16 Ветка препроцессора — #if !NO_LOGGING
17   Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
19   Вызывает UKismetSystemLibrary::PrintString(InContext.GetContextObject() , Instance.Message , Instance.PrintSettings.bPrintToScreen , Instance.PrintSettings.bPrintToLog , Instance.PrintSettings.TextColor , Instance.PrintSettings.Duration , Instance.PrintSettings.Key)
28 Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904624"></a>

## FSceneStateSpawnActorTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateSpawnActorTask.cpp, строка 17 · function

```
const UScriptStruct * FSceneStateSpawnActorTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904625"></a>

## FSceneStateSpawnActorTask::OnPostTaskEditChange

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateSpawnActorTask.cpp, строка 22 · function

```
void FSceneStateSpawnActorTask::OnPostTaskEditChange(UE::SceneState::FTaskEditChange & InEditChange,FStructView InTaskInstance)
```

AST · строки 22–30

```
24 Объявляет — using namespace UE::SceneState;
26 Если (InEditChange.IsTaskChange() && InEditChange.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FSceneStateSpawnActorTask, ActorClass))
28   Вызывает UpdateActorTemplate(InEditChange.Outer, InTaskInstance)
```

<a id="sym-904626"></a>

## FSceneStateSpawnActorTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateSpawnActorTask.cpp, строка 33 · function

```
void FSceneStateSpawnActorTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST с фрагментами · строки 33–86

```
35 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
37 Объявляет — AActor* SpawnedActor = nullptr;
39 Операция — ON_SCOPE_EXIT { SetSpawnedActor(InContext, SpawnedActor, Instance.SpawnedActor)
42 Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904627"></a>

## FSceneStateSpawnActorTask::UpdateActorTemplate

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateSpawnActorTask.cpp, строка 89 · function

```
void FSceneStateSpawnActorTask::UpdateActorTemplate(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 89–164

```
91 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
93 Объявляет — TObjectPtr<AActor>& TemplateActor = Instance.ActorTemplate.Template;
94 Если (TemplateActor && TemplateActor->GetClass() == ActorClass && TemplateActor->GetOuter() == InOuter)
96   Завершает вызов без значения
99 Если (!ActorClass)
101   Записывает в TemplateActor значение nullptr
102   Завершает вызов без значения
106 Объявляет — UWorld* const World = GWorld;
107 Если (!World)
109   Записывает в TemplateActor значение nullptr
110   Вызывает UE_LOGF(LogSceneStateTasks, Error, "Unable to create an actor of class %ls. No valid world found.", *ActorClass->GetName())
111   Завершает вызов без значения
114 Объявляет — const FAssetData ActorClassAssetData(ActorClass);
118 Объявляет — UActorFactory* ActorFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(ActorClassAssetData.GetAsset());
119 Если (!ActorFactory)
121   Записывает в TemplateActor значение nullptr
122   Вызывает UE_LOGF(LogSceneStateTasks, Error, "Unable to find an actor factory for class %ls.", *ActorClass->GetName())
123   Завершает вызов без значения
126 Объявляет — FText ErrorText;
127 Если (!ActorFactory->CanCreateActorFrom(ActorClassAssetData, ErrorText))
129   Записывает в TemplateActor значение nullptr
130   Вызывает UE_LOGF(LogSceneStateTasks, Error, "Unable to create actor of class %ls. Reason: %ls", *ActorClass->GetName(), *ErrorText.ToString())
131   Завершает вызов без значения
134 Объявляет — FActorSpawnParameters SpawnParams;
135 Записывает в SpawnParams.ObjectFlags значение RF_Transient | RF_Transactional
137 Объявляет — AActor* const SpawnedActor = ActorFactory->CreateActor(ActorClassAssetData.GetAsset(), World->PersistentLevel, FTransform::Identity, SpawnParams);
138 Если (!SpawnedActor)
140   Записывает в TemplateActor значение nullptr
141   Вызывает UE_LOGF(LogSceneStateTasks, Error, "Unable to create actor of class %ls. Actor Factory failed to create actor.", *ActorClass->GetName())
142   Завершает вызов без значения
145 Объявляет — constexpr bool bCallModify = false;
146 Записывает в TemplateActor значение Cast<AActor>(StaticDuplicateObject(SpawnedActor, InOuter, NAME_None, RF_AllFlags & ~RF_Transient))
147 Вызывает TemplateActor->DetachFromActor(FDetachmentTransformRules(EDetachmentRule::KeepRelative, bCallModify))
148 Записывает в TemplateActor->bIsEditorPreviewActor значение false
160 Вызывает TemplateActor->SetFlags(RF_ArchetypeObject)
162 Объявляет — constexpr bool bNetForce = false;
163 Вызывает World->DestroyActor(SpawnedActor, bNetForce, bCallModify)
```

<a id="sym-904628"></a>

## FSceneStateSpawnActorTask::SetSpawnedActor

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateSpawnActorTask.cpp, строка 167 · function

```
void FSceneStateSpawnActorTask::SetSpawnedActor(const FSceneStateExecutionContext & InContext,AActor * InSpawnedActor,const FSceneStatePropertyReference & InSpawnedActorReference) const
```

AST · строки 167–193

```
170 Если (!InSpawnedActorReference.IsValidIndex())
172   Завершает вызов без значения
175 Объявляет — UE::SceneState::FResolvePropertyResult Result;
176 Если (ResolveProperty(InContext, InSpawnedActorReference, Result))
178   Если (!UE::SceneState::SetValue<AActor*>(Result.ValuePtr, *Result.ResolvedReference, InSpawnedActor))
180     Вызывает UE_LOGF(LogSceneStateTasks, Warning, "[%ls] Spawned Actor Reference was not set for spawned actor '%ls' (Class: %ls). Failed to set value." , *InContext.GetExecutionContextName() , *InSpawnedActor->GetActorNameOrLabel() , *GetNameSafe(InSpawnedActor->GetClass()))
186 Иначе
188   Вызывает UE_LOGF(LogSceneStateTasks, Warning, "[%ls] Spawned Actor Reference was not set for spawned actor '%ls' (Class: %ls). Failed to resolve property." , *InContext.GetExecutionContextName() , *InSpawnedActor->GetActorNameOrLabel() , *GetNameSafe(InSpawnedActor->GetClass()))
```

<a id="sym-904629"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/SceneStateTasksModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneStateTasks)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-904630"></a>

## FSceneStateSetBoolTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetBoolTask.cpp, строка 7 · function

```
const UScriptStruct * FSceneStateSetBoolTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904631"></a>

## FSceneStateSetBoolTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetBoolTask.cpp, строка 13 · function

```
void FSceneStateSetBoolTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 13–17

```
15 Вызывает UE::SceneState::SetValue<bool>(*this, InContext, InTaskInstance)
16 Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904632"></a>

## FSceneStateSetFloatTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetFloatTask.cpp, строка 7 · function

```
const UScriptStruct * FSceneStateSetFloatTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904633"></a>

## FSceneStateSetFloatTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetFloatTask.cpp, строка 13 · function

```
void FSceneStateSetFloatTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 13–17

```
15 Вызывает UE::SceneState::SetValue<double, float>(*this, InContext, InTaskInstance)
16 Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904634"></a>

## FSceneStateSetIntegerTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetIntegerTask.cpp, строка 7 · function

```
const UScriptStruct * FSceneStateSetIntegerTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904635"></a>

## FSceneStateSetIntegerTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetIntegerTask.cpp, строка 13 · function

```
void FSceneStateSetIntegerTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 13–17

```
15 Вызывает UE::SceneState::SetValue<int32>(*this, InContext, InTaskInstance)
16 Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904636"></a>

## FSceneStateSetStringTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetStringTask.cpp, строка 7 · function

```
const UScriptStruct * FSceneStateSetStringTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904637"></a>

## FSceneStateSetStringTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetStringTask.cpp, строка 13 · function

```
void FSceneStateSetStringTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 13–17

```
15 Вызывает UE::SceneState::SetValue<FString>(*this, InContext, InTaskInstance)
16 Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904638"></a>

## FSceneStateSetTextTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetTextTask.cpp, строка 7 · function

```
const UScriptStruct * FSceneStateSetTextTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904639"></a>

## FSceneStateSetTextTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetTextTask.cpp, строка 13 · function

```
void FSceneStateSetTextTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 13–17

```
15 Вызывает UE::SceneState::SetValue<FText>(*this, InContext, InTaskInstance)
16 Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-904640"></a>

## UE::SceneState::CallValueSetter

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Private/Setters/SceneStateSetterUtils.cpp, строка 8 · function

```
bool UE::SceneState::CallValueSetter(uint8 * InDestValuePtr,const FSceneStateBindingResolvedReference & InPropertyReference,const uint8 * InSourceValuePtr,int32 InArrayIndex)
```

AST · строки 8–30

```
10 Объявляет — const FProperty* const DestProperty = InPropertyReference.SourceLeafProperty;
11 Если (!ensureMsgf(InArrayIndex >= 0 && InArrayIndex < DestProperty->ArrayDim, TEXT("Index %d outside property array dim bounds %d!"), InArrayIndex, DestProperty->ArrayDim))
13   Возвращает false
17 Если (!DestProperty->HasSetter())
19   Возвращает false
23 Объявляет — uint8* const DestContainerPtr = InDestValuePtr - (DestProperty->GetOffset_ForInternal() + DestProperty->GetElementSize() * InArrayIndex);
26 Вызывает checkf(DestProperty->ContainerPtrToValuePtr<uint8>(DestContainerPtr) == InDestValuePtr, TEXT("ValuePtrToContainerPtr logic outdated. Verify against ContainerPtrToValuePtr."))
28 Вызывает DestProperty->CallSetter(DestContainerPtr, InSourceValuePtr)
29 Возвращает true
```

<a id="sym-904641"></a>

## FSceneStateBooleanFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateBooleanFunctions.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateBooleanFunction::OnGetFunctionDataType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904594)

<a id="sym-904642"></a>

## FSceneStateBooleanAndFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateBooleanFunctions.h, строка 48 · prototype

```
void FSceneStateBooleanAndFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904595)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904643"></a>

## FSceneStateBooleanOrFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateBooleanFunctions.h, строка 60 · prototype

```
void FSceneStateBooleanOrFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904596)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904644"></a>

## FSceneStateBooleanXorFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateBooleanFunctions.h, строка 72 · prototype

```
void FSceneStateBooleanXorFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904597)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904645"></a>

## FSceneStateBooleanNotFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateBooleanFunctions.h, строка 100 · prototype

```
const UScriptStruct * FSceneStateBooleanNotFunction::OnGetFunctionDataType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904598)

<a id="sym-904646"></a>

## FSceneStateBooleanNotFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateBooleanFunctions.h, строка 102 · prototype

```
void FSceneStateBooleanNotFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904599)

<a id="sym-904647"></a>

## FSceneStateDoubleFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFloatFunctions.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateDoubleFunction::OnGetFunctionDataType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904600)

<a id="sym-904648"></a>

## FSceneStateAddDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFloatFunctions.h, строка 48 · prototype

```
void FSceneStateAddDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904601)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904649"></a>

## FSceneStateSubtractDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFloatFunctions.h, строка 60 · prototype

```
void FSceneStateSubtractDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904602)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904650"></a>

## FSceneStateMultiplyDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFloatFunctions.h, строка 72 · prototype

```
void FSceneStateMultiplyDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904603)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904651"></a>

## FSceneStateDivideDoubleFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFloatFunctions.h, строка 84 · prototype

```
void FSceneStateDivideDoubleFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904604)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904652"></a>

## FSceneStateTextFromStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFromStringFunctions.h, строка 40 · function

```
const UScriptStruct * FSceneStateTextFromStringFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904653"></a>

## FSceneStateTextFromStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFromStringFunctions.h, строка 45 · prototype

```
void FSceneStateTextFromStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904605)

<a id="sym-904654"></a>

## FSceneStateNameFromStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFromStringFunctions.h, строка 71 · function

```
const UScriptStruct * FSceneStateNameFromStringFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904655"></a>

## FSceneStateNameFromStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateFromStringFunctions.h, строка 76 · prototype

```
void FSceneStateNameFromStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904606)

<a id="sym-904656"></a>

## FSceneStateIntegerFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateIntegerFunctions.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateIntegerFunction::OnGetFunctionDataType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904607)

<a id="sym-904657"></a>

## FSceneStateAddIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateIntegerFunctions.h, строка 48 · prototype

```
void FSceneStateAddIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904608)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904658"></a>

## FSceneStateSubtractIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateIntegerFunctions.h, строка 60 · prototype

```
void FSceneStateSubtractIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904609)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904659"></a>

## FSceneStateMultiplyIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateIntegerFunctions.h, строка 72 · prototype

```
void FSceneStateMultiplyIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904610)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904660"></a>

## FSceneStateDivideIntegerFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateIntegerFunctions.h, строка 84 · prototype

```
void FSceneStateDivideIntegerFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904611)

Комментарий исходника

```
~ Begin FSceneStateFunction
```

<a id="sym-904661"></a>

## FSceneStateConcatenateStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateStringFunctions.h, строка 34 · prototype

```
const UScriptStruct * FSceneStateConcatenateStringFunction::OnGetFunctionDataType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904612)

<a id="sym-904662"></a>

## FSceneStateConcatenateStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateStringFunctions.h, строка 36 · prototype

```
void FSceneStateConcatenateStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904613)

<a id="sym-904663"></a>

## FSceneStateTextToStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 40 · function

```
const UScriptStruct * FSceneStateTextToStringFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904664"></a>

## FSceneStateTextToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 45 · prototype

```
void FSceneStateTextToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904614)

<a id="sym-904665"></a>

## FSceneStateNameToStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 71 · function

```
const UScriptStruct * FSceneStateNameToStringFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904666"></a>

## FSceneStateNameToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 76 · prototype

```
void FSceneStateNameToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904615)

<a id="sym-904667"></a>

## FSceneStateIntegerToStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 102 · function

```
const UScriptStruct * FSceneStateIntegerToStringFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904668"></a>

## FSceneStateIntegerToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 107 · prototype

```
void FSceneStateIntegerToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904616)

<a id="sym-904669"></a>

## FSceneStateDoubleToStringFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 133 · function

```
const UScriptStruct * FSceneStateDoubleToStringFunction::OnGetFunctionDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904670"></a>

## FSceneStateDoubleToStringFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Functions/SceneStateToStringFunctions.h, строка 138 · prototype

```
void FSceneStateDoubleToStringFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904617)

<a id="sym-904671"></a>

## FSceneStateDelayTask::FSceneStateDelayTask

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateDelayTask.h, строка 30 · prototype

```
FSceneStateDelayTask::FSceneStateDelayTask()
```

[Разбор связанной реализации](symbols-0905.md#sym-904618)

<a id="sym-904672"></a>

## FSceneStateDelayTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateDelayTask.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateDelayTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904619)

<a id="sym-904673"></a>

## FSceneStateDelayTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateDelayTask.h, строка 37 · prototype

```
void FSceneStateDelayTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904620)

<a id="sym-904674"></a>

## FSceneStateDelayTask::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateDelayTask.h, строка 38 · prototype

```
void FSceneStateDelayTask::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904621)

<a id="sym-904675"></a>

## FSceneStatePrintStringTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStatePrintStringTask.h, строка 59 · prototype

```
const UScriptStruct * FSceneStatePrintStringTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904622)

<a id="sym-904676"></a>

## FSceneStatePrintStringTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStatePrintStringTask.h, строка 61 · prototype

```
void FSceneStatePrintStringTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904623)

<a id="sym-904677"></a>

## FSceneStateSpawnActorTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateSpawnActorTask.h, строка 60 · prototype

```
UE_API const UScriptStruct * FSceneStateSpawnActorTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904624)

<a id="sym-904678"></a>

## FSceneStateSpawnActorTask::OnPostTaskEditChange

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateSpawnActorTask.h, строка 61 · prototype

```
UE_API void FSceneStateSpawnActorTask::OnPostTaskEditChange(UE::SceneState::FTaskEditChange & InEditChange,FStructView InTaskInstance)
```

[Разбор связанной реализации](symbols-0905.md#sym-904625)

<a id="sym-904679"></a>

## FSceneStateSpawnActorTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateSpawnActorTask.h, строка 63 · prototype

```
UE_API void FSceneStateSpawnActorTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904626)

<a id="sym-904680"></a>

## FSceneStateSpawnActorTask::UpdateActorTemplate

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateSpawnActorTask.h, строка 68 · prototype

```
void FSceneStateSpawnActorTask::UpdateActorTemplate(UObject * InOuter,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904627)

Комментарий исходника

```
Called to update the actor template from the task instance to match the current actor class
```

<a id="sym-904681"></a>

## FSceneStateSpawnActorTask::SetSpawnedActor

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateSpawnActorTask.h, строка 77 · prototype

```
void FSceneStateSpawnActorTask::SetSpawnedActor(const FSceneStateExecutionContext & InContext,AActor * InSpawnedActor,const FSceneStatePropertyReference & InSpawnedActorReference) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904628)

Комментарий исходника

```
Updates the spawned actor reference value (if set) to the newly spawned actor
@param InContext the execution context that is running this task
@param InSpawnedActor the value to set the property reference to
@param InSpawnedActorReference the actor property reference to set
```

<a id="sym-904682"></a>

## FSceneStateSpawnActorTask::ShouldSpawnActor

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateSpawnActorTask.h, строка 85 · function

```
bool FSceneStateSpawnActorTask::ShouldSpawnActor(FStructView InTaskInstance,FText & OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-904683"></a>

## FSceneStateSpawnActorTask::OnActorSpawned

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateSpawnActorTask.h, строка 95 · function

```
void FSceneStateSpawnActorTask::OnActorSpawned(AActor * InActorChecked,FStructView InTaskInstance) const
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-904684"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/SceneStateTasksLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneStateTasks,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-904685"></a>

## FSceneStateSetBoolTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetBoolTask.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateSetBoolTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904630)

<a id="sym-904686"></a>

## FSceneStateSetBoolTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetBoolTask.h, строка 37 · prototype

```
void FSceneStateSetBoolTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904631)

<a id="sym-904687"></a>

## FSceneStateSetFloatTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetFloatTask.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateSetFloatTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904632)

<a id="sym-904688"></a>

## FSceneStateSetFloatTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetFloatTask.h, строка 37 · prototype

```
void FSceneStateSetFloatTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904633)

<a id="sym-904689"></a>

## FSceneStateSetIntegerTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetIntegerTask.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateSetIntegerTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904634)

<a id="sym-904690"></a>

## FSceneStateSetIntegerTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetIntegerTask.h, строка 37 · prototype

```
void FSceneStateSetIntegerTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904635)

<a id="sym-904691"></a>

## FSceneStateSetStringTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetStringTask.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateSetStringTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904636)

<a id="sym-904692"></a>

## FSceneStateSetStringTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetStringTask.h, строка 37 · prototype

```
void FSceneStateSetStringTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904637)

<a id="sym-904693"></a>

## FSceneStateSetTextTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetTextTask.h, строка 35 · prototype

```
const UScriptStruct * FSceneStateSetTextTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904638)

<a id="sym-904694"></a>

## FSceneStateSetTextTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetTextTask.h, строка 37 · prototype

```
void FSceneStateSetTextTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904639)

<a id="sym-904695"></a>

## UE::SceneState::CallValueSetter

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetterUtils.h, строка 24 · prototype

```
UE_API bool UE::SceneState::CallValueSetter(uint8 * InDestValuePtr,const FSceneStateBindingResolvedReference & InPropertyReference,const uint8 * InSourceValuePtr,int32 InArrayIndex=0)
```

[Разбор связанной реализации](symbols-0905.md#sym-904640)

Комментарий исходника

```
Attempts to call the Dest Property's setter with a provided source value
@param InDestValuePtr the value pointer to get the container ptr from (to pass back into FProperty::CallSetter)
@param InPropertyReference the property reference describing the destination value ptr
@param InSourceValuePtr pointer to the source data to copy from
@param InArrayIndex the array index to set within the destination property (necessary if property has an Array Dim > 1, 0 otherwise)
@return true if the setter call was made
```

<a id="sym-904696"></a>

## UE::SceneState::SetValue

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetterUtils.h, строка 45 · function

```
bool UE::SceneState::SetValue(uint8 * InDestValuePtr,const FSceneStateBindingResolvedReference & InPropertyReference,const InValueType & InValue)
```

AST · строки 45–58

```
47 Если (TDataTypeHelper<InTargetType>::IsValid(InPropertyReference.SourceLeafProperty))
50   Если (!CallValueSetter(InDestValuePtr, InPropertyReference, reinterpret_cast<const uint8*>(&InValue)))
53     Записывает в *reinterpret_cast<InTargetType*>(InDestValuePtr) значение InValue
55   Возвращает true
57 Возвращает false
```

<a id="sym-904697"></a>

## UE::SceneState::SetValue

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/Public/Setters/SceneStateSetterUtils.h, строка 67 · function

```
bool UE::SceneState::SetValue(const InTaskType & InTask,const FSceneStateExecutionContext & InContext,FStructView InTaskInstance)
```

AST · строки 67–77

```
69 Объявляет — typename InTaskType::FInstanceDataType& Instance = InTaskInstance.Get<typename InTaskType::FInstanceDataType>();
71 Объявляет — FResolvePropertyResult Result;
72 Если (ResolveProperty(InContext, Instance.Target, Result))
74   Возвращает (SetValue<InTargetTypes>(Result.ValuePtr, *Result.ResolvedReference, Instance.Value) || ...)
76 Возвращает false
```

<a id="sym-904698"></a>

## USceneStateTransitionResultNode::GetDescriptiveCompiledName

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 10 · function

```
FString USceneStateTransitionResultNode::GetDescriptiveCompiledName() const
```

AST · строки 10–13

```
12 Возвращает FString::Printf(TEXT("Result_%d"), GetFName().GetNumber())
```

<a id="sym-904699"></a>

## USceneStateTransitionResultNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 15 · function

```
bool USceneStateTransitionResultNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * InSchema) const
```

AST · строки 15–18

```
17 Возвращает InSchema && InSchema->IsA<USceneStateTransitionGraphSchema>()
```

<a id="sym-904700"></a>

## USceneStateTransitionResultNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 20 · function

```
void USceneStateTransitionResultNode::AllocateDefaultPins()
```

AST · строки 20–41

```
22 Объявляет — using namespace UE::SceneState::Graph;
24 Вызывает Super::AllocateDefaultPins()
26 Объявляет — FStructProperty* StructProperty = FindFProperty<FStructProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(USceneStateTransitionResultNode, Result));
28 Объявляет — TArray<FOptionalPinFromProperty> ShowPinForProperties;
30 Объявляет — UObject* NodeDefaults = GetArchetype();
33 Объявляет — FTransitionOptionalPinManager OptionalPinManager;
34 Вызывает OptionalPinManager.RebuildPropertyList(ShowPinForProperties, StructProperty->Struct)
35 Вызывает OptionalPinManager.CreateVisiblePins(ShowPinForProperties , StructProperty->Struct , EGPD_Input , this , StructProperty->ContainerPtrToValuePtr<uint8>(this) , NodeDefaults ? StructProperty->ContainerPtrToValuePtr<uint8>(NodeDefaults) : nullptr)
```

<a id="sym-904701"></a>

## USceneStateTransitionResultNode::CanUserDeleteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 43 · function

```
bool USceneStateTransitionResultNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-904702"></a>

## USceneStateTransitionResultNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 48 · function

```
bool USceneStateTransitionResultNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-904703"></a>

## USceneStateTransitionResultNode::GetNodeTitleColor

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 53 · function

```
FLinearColor USceneStateTransitionResultNode::GetNodeTitleColor() const
```

AST · строки 53–56

```
55 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-904704"></a>

## USceneStateTransitionResultNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 58 · function

```
FText USceneStateTransitionResultNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Title", "Result". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("Title", "Result")
```

<a id="sym-904705"></a>

## USceneStateTransitionResultNode::GetTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 63 · function

```
FText USceneStateTransitionResultNode::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "This expression is evaluated to determine if the state transition can be taken". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("Tooltip", "This expression is evaluated to determine if the state transition can be taken")
```

<a id="sym-904706"></a>

## USceneStateTransitionResultNode::IsNodeRootSet

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/Nodes/SceneStateTransitionResultNode.cpp, строка 68 · function

```
bool USceneStateTransitionResultNode::IsNodeRootSet() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-904707"></a>

## USceneStateTransitionGraphSchema::GetGraphType

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 11 · function

```
EGraphType USceneStateTransitionGraphSchema::GetGraphType(const UEdGraph * InGraph) const
```

AST · строки 11–14

```
13 Возвращает GT_StateMachine
```

<a id="sym-904708"></a>

## USceneStateTransitionGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 16 · function

```
void USceneStateTransitionGraphSchema::CreateDefaultNodesForGraph(UEdGraph & InGraph) const
```

AST · строки 16–26

```
18 Объявляет — FGraphNodeCreator<USceneStateTransitionResultNode> NodeCreator(InGraph);
19 Объявляет — USceneStateTransitionResultNode* ResultNode = NodeCreator.CreateNode();
20 Вызывает NodeCreator.Finalize()
22 Вызывает SetNodeMetaData(ResultNode, FNodeMetadata::DefaultGraphNode)
24 Объявляет — USceneStateTransitionGraph* Graph = CastChecked<USceneStateTransitionGraph>(&InGraph);
25 Записывает в Graph->ResultNode значение ResultNode
```

<a id="sym-904709"></a>

## USceneStateTransitionGraphSchema::CanDuplicateGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 28 · function

```
bool USceneStateTransitionGraphSchema::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-904710"></a>

## USceneStateTransitionGraphSchema::GetGraphDisplayInformation

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 33 · function

```
void USceneStateTransitionGraphSchema::GetGraphDisplayInformation(const UEdGraph & InGraph,FGraphDisplayInfo & OutDisplayInfo) const
```

AST · строки 33–44

```
35 Записывает в OutDisplayInfo.PlainName значение FText::FromName(InGraph.GetFName())
37 Если (ISceneStateTransitionGraphProvider* Provider = Cast<ISceneStateTransitionGraphProvider>(InGraph.GetOuter()))
39   Записывает в OutDisplayInfo.PlainName значение FText::Format(LOCTEXT("TransitionRuleGraphTitle", "{0} (rule)"), Provider->GetTitle())
40   Записывает в OutDisplayInfo.Tooltip значение LOCTEXT("GraphTooltip", "Transitions contain rules that define when to move between states")
43 Записывает в OutDisplayInfo.DisplayName значение OutDisplayInfo.PlainName
```

<a id="sym-904711"></a>

## USceneStateTransitionGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 46 · function

```
bool USceneStateTransitionGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-904712"></a>

## USceneStateTransitionGraphSchema::HandleGraphBeingDeleted

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 51 · function

```
void USceneStateTransitionGraphSchema::HandleGraphBeingDeleted(UEdGraph & InGraphBeingRemoved) const
```

AST · строки 51–81

```
53 Вызывает Super::HandleGraphBeingDeleted(InGraphBeingRemoved)
55 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(&InGraphBeingRemoved))
57   Объявляет — TArray<ISceneStateTransitionGraphProvider*> Providers;
58   Вызывает FBlueprintEditorUtils::GetAllNodesOfClassEx<ISceneStateTransitionGraphProvider>(Blueprint, Providers)
60   Объявляет — TSet<ISceneStateTransitionGraphProvider*> ProvidersToDelete;
61   Перебор — for (ISceneStateTransitionGraphProvider* Provider : Providers)
63     Вызывает check(Provider)
64     Если (Provider->IsBoundToGraphLifetime(InGraphBeingRemoved))
66       Вызывает ProvidersToDelete.Add(Provider)
71   Вызывает ensure(ProvidersToDelete.Num() <= 1)
73   Перебор — for (ISceneStateTransitionGraphProvider* ProviderToDelete : ProvidersToDelete)
75     Если (UEdGraphNode* Node = ProviderToDelete->AsNode())
77       Вызывает FBlueprintEditorUtils::RemoveNode(Blueprint, Node, true)
```

<a id="sym-904713"></a>

## USceneStateTransitionGraphSchema::DoesSupportCollapsedNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 83 · function

```
bool USceneStateTransitionGraphSchema::DoesSupportCollapsedNodes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-904714"></a>

## USceneStateTransitionGraphSchema::DoesSupportEventDispatcher

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionGraphSchema.cpp, строка 88 · function

```
bool USceneStateTransitionGraphSchema::DoesSupportEventDispatcher() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-904715"></a>

## UE::SceneState::Graph::FTransitionOptionalPinManager::PostInitNewPin

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionOptionalPinManager.cpp, строка 10 · function

```
void UE::SceneState::Graph::FTransitionOptionalPinManager::PostInitNewPin(UEdGraphPin * InPin,FOptionalPinFromProperty & InRecord,int32 InArrayIndex,FProperty * InProperty,uint8 * InPropertyAddress,uint8 * InDefaultPropertyAddress) const
```

AST · строки 10–26

```
17 Вызывает check(InPropertyAddress)
19 Объявляет — const USceneStateTransitionGraphSchema* Schema = GetDefault<USceneStateTransitionGraphSchema>();
20 Вызывает check(Schema)
23 Объявляет — FString StringValue;
24 Вызывает FBlueprintEditorUtils::PropertyValueToString_Direct(InProperty, InPropertyAddress, StringValue)
25 Вызывает Schema->SetPinDefaultValueAtConstruction(InPin, StringValue)
```

<a id="sym-904716"></a>

## UE::SceneState::Graph::FTransitionOptionalPinManager::PostInitNewPin

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Private/SceneStateTransitionOptionalPinManager.h, строка 13 · prototype

```
void UE::SceneState::Graph::FTransitionOptionalPinManager::PostInitNewPin(UEdGraphPin * InPin,FOptionalPinFromProperty & InRecord,int32 InArrayIndex,FProperty * InProperty,uint8 * InPropertyAddress,uint8 * InDefaultPropertyAddress) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904715)

Комментарий исходника

```
~ Begin FOptionalPinManager
```

<a id="sym-904717"></a>

## ISceneStateTransitionGraphProvider::GetTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/ISceneStateTransitionGraphProvider.h, строка 24 · prototype

```
FText ISceneStateTransitionGraphProvider::GetTitle() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-904718"></a>

## ISceneStateTransitionGraphProvider::IsBoundToGraphLifetime

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/ISceneStateTransitionGraphProvider.h, строка 30 · prototype

```
bool ISceneStateTransitionGraphProvider::IsBoundToGraphLifetime(UEdGraph & InGraph) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-904719"></a>

## ISceneStateTransitionGraphProvider::AsNode

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/ISceneStateTransitionGraphProvider.h, строка 33 · prototype

```
UEdGraphNode * ISceneStateTransitionGraphProvider::AsNode()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-904720"></a>

## USceneStateTransitionResultNode::GetDescriptiveCompiledName

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 16 · prototype

```
FString USceneStateTransitionResultNode::GetDescriptiveCompiledName() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904698)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-904721"></a>

## USceneStateTransitionResultNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 17 · prototype

```
bool USceneStateTransitionResultNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * InSchema) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904699)

<a id="sym-904722"></a>

## USceneStateTransitionResultNode::AllocateDefaultPins

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 18 · prototype

```
void USceneStateTransitionResultNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0905.md#sym-904700)

<a id="sym-904723"></a>

## USceneStateTransitionResultNode::CanUserDeleteNode

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 19 · prototype

```
bool USceneStateTransitionResultNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904701)

<a id="sym-904724"></a>

## USceneStateTransitionResultNode::CanDuplicateNode

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 20 · prototype

```
bool USceneStateTransitionResultNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904702)

<a id="sym-904725"></a>

## USceneStateTransitionResultNode::GetNodeTitleColor

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 21 · prototype

```
FLinearColor USceneStateTransitionResultNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904703)

<a id="sym-904726"></a>

## USceneStateTransitionResultNode::GetNodeTitle

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 22 · prototype

```
FText USceneStateTransitionResultNode::GetNodeTitle(ENodeTitleType::Type InTitleType) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904704)

<a id="sym-904727"></a>

## USceneStateTransitionResultNode::GetTooltipText

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 23 · prototype

```
FText USceneStateTransitionResultNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904705)

<a id="sym-904728"></a>

## USceneStateTransitionResultNode::IsNodeRootSet

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/Nodes/SceneStateTransitionResultNode.h, строка 24 · prototype

```
bool USceneStateTransitionResultNode::IsNodeRootSet() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904706)

<a id="sym-904729"></a>

## USceneStateTransitionGraphSchema::GetGraphType

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 15 · prototype

```
EGraphType USceneStateTransitionGraphSchema::GetGraphType(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904707)

Комментарий исходника

```
~ Begin UEdGraphSchema
```

<a id="sym-904730"></a>

## USceneStateTransitionGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 16 · prototype

```
void USceneStateTransitionGraphSchema::CreateDefaultNodesForGraph(UEdGraph & InGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904708)

<a id="sym-904731"></a>

## USceneStateTransitionGraphSchema::CanDuplicateGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 17 · prototype

```
bool USceneStateTransitionGraphSchema::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904709)

<a id="sym-904732"></a>

## USceneStateTransitionGraphSchema::GetGraphDisplayInformation

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 18 · prototype

```
void USceneStateTransitionGraphSchema::GetGraphDisplayInformation(const UEdGraph & InGraph,FGraphDisplayInfo & OutDisplayInfo) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904710)

<a id="sym-904733"></a>

## USceneStateTransitionGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 19 · prototype

```
bool USceneStateTransitionGraphSchema::ShouldAlwaysPurgeOnModification() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904711)

<a id="sym-904734"></a>

## USceneStateTransitionGraphSchema::HandleGraphBeingDeleted

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 20 · prototype

```
void USceneStateTransitionGraphSchema::HandleGraphBeingDeleted(UEdGraph & InGraphBeingRemoved) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904712)

<a id="sym-904735"></a>

## USceneStateTransitionGraphSchema::DoesSupportCollapsedNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 24 · prototype

```
bool USceneStateTransitionGraphSchema::DoesSupportCollapsedNodes() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904713)

Комментарий исходника

```
~ Begin UEdGraphSchema_K2
```

<a id="sym-904736"></a>

## USceneStateTransitionGraphSchema::DoesSupportEventDispatcher

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/Public/SceneStateTransitionGraphSchema.h, строка 25 · prototype

```
bool USceneStateTransitionGraphSchema::DoesSupportEventDispatcher() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904714)

<a id="sym-904737"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateDataLinkLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneStateDataLink,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-904738"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateDataLinkModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneStateDataLink)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-904739"></a>

## FSceneStateDataLinkRequestTaskInstance::CreateDataLinkInstance

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateRunDataLinkTask.cpp, строка 13 · function

```
FDataLinkInstance FSceneStateDataLinkRequestTaskInstance::CreateDataLinkInstance() const
```

AST · строки 13–20

```
15 Возвращает FDataLinkInstance { .DataLinkGraph = DataLinkGraph, .InputData = InputData }
```

<a id="sym-904740"></a>

## FSceneStateRunDataLinkTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateRunDataLinkTask.cpp, строка 23 · function

```
const UScriptStruct * FSceneStateRunDataLinkTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-904741"></a>

## FSceneStateRunDataLinkTask::OnBuildTaskInstance

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateRunDataLinkTask.cpp, строка 28 · function

```
void FSceneStateRunDataLinkTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 28–32

```
30 Объявляет — FInstanceDataType& TaskInstance = InTaskInstance.Get<FInstanceDataType>();
31 Вызывает UE::DataLink::SetInputData(TaskInstance.DataLinkGraph, TaskInstance.InputData)
```

<a id="sym-904742"></a>

## FSceneStateRunDataLinkTask::OnStart

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateRunDataLinkTask.cpp, строка 35 · function

```
void FSceneStateRunDataLinkTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST с фрагментами · строки 35–50

```
37 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
39 Объявляет — const UE::SceneState::FTaskExecutionContext TaskExecutionContext(*this, InContext);
41 Записывает в Instance.Executor значение FDataLinkExecutor::Create(FDataLinkExecutorArguments(Instance.CreateDataLinkInstance()) #if WITH_DATALINK_CONTEXT .SetContextName(InContext.GetExecutionContextName()) #endif .SetContextObject(InContext.GetContextObject()) .SetOnOutputData(FOnDataLinkOutputData::CreateStatic(&FSceneStateRunDataLinkTask::OnOutputData, TaskExecutionContext)) .SetOnFinished(FOnDataLinkExecutionFinished::CreateStatic(&FSceneStateRunDataLinkTask::OnFinished, TaskExecutionContext)))
49 Вызывает Instance.Executor->Run()
```

<a id="sym-904743"></a>

## FSceneStateRunDataLinkTask::OnStop

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateRunDataLinkTask.cpp, строка 52 · function

```
void FSceneStateRunDataLinkTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

AST · строки 52–60

```
54 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
55 Если (Instance.Executor.IsValid())
57   Вызывает Instance.Executor->Stop()
58   Вызывает Instance.Executor.Reset()
```

<a id="sym-904744"></a>

## FSceneStateRunDataLinkTask::OnOutputData

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateRunDataLinkTask.cpp, строка 62 · function

```
void FSceneStateRunDataLinkTask::OnOutputData(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView,UE::SceneState::FTaskExecutionContext InTaskContext)
```

AST · строки 62–117

```
64 Если (!InOutputDataView.IsValid())
66   Вызывает InTaskContext.FinishTask()
67   Завершает вызов без значения
70 Объявляет — const FSceneStateExecutionContext* const ExecutionContext = InTaskContext.GetExecutionContext();
71 Если (!ExecutionContext)
73   Вызывает InTaskContext.FinishTask()
74   Завершает вызов без значения
77 Объявляет — FInstanceDataType* const Instance = InTaskContext.GetTaskInstance().GetPtr<FInstanceDataType>();
80 Если (!Instance || !ensure(Instance->Executor.Get() == &InExecutor))
82   Завершает вызов без значения
85 Объявляет — UE::SceneState::FResolvePropertyResult Result;
86 Если (!UE::SceneState::ResolveProperty(*ExecutionContext, Instance->OutputTarget, Result))
88   Вызывает UE_LOGF(LogSceneStateDataLink, Warning, "[%ls] Data Link Request Task failed. Output Target could not be resolved.", *ExecutionContext->GetExecutionContextName())
89   Вызывает InTaskContext.FinishTask()
90   Завершает вызов без значения
94 Вызывает check(Result.ResolvedReference && Result.ResolvedReference->SourceLeafProperty)
97 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Result.ResolvedReference->SourceLeafProperty);
98 Если (!StructProperty)
100   Вызывает UE_LOGF(LogSceneStateDataLink, Error, "[%ls] Data Link Request Task failed. Output Target is not bound to a struct property" , *ExecutionContext->GetExecutionContextName())
102   Вызывает InTaskContext.FinishTask()
103   Завершает вызов без значения
106 Если (!StructProperty->Struct || StructProperty->Struct != InOutputDataView.GetScriptStruct())
108   Вызывает UE_LOGF(LogSceneStateDataLink, Warning, "[%ls] Data Link Request Task failed. Output Target struct ('%ls') and Data Link Output struct ('%ls') do not match!" , *ExecutionContext->GetExecutionContextName() , *GetNameSafe(StructProperty->Struct) , *GetNameSafe(InOutputDataView.GetScriptStruct()))
112   Вызывает InTaskContext.FinishTask()
113   Завершает вызов без значения
116 Вызывает StructProperty->Struct->CopyScriptStruct(Result.ValuePtr, InOutputDataView.GetMemory())
```

<a id="sym-904745"></a>

## FSceneStateRunDataLinkTask::OnFinished

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Private/SceneStateRunDataLinkTask.cpp, строка 119 · function

```
void FSceneStateRunDataLinkTask::OnFinished(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult,UE::SceneState::FTaskExecutionContext InTaskContext)
```

Передаёт управление InTaskContext.FinishTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает InTaskContext.FinishTask()
```

<a id="sym-904746"></a>

## FSceneStateDataLinkRequestTaskInstance::CreateDataLinkInstance

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Public/SceneStateRunDataLinkTask.h, строка 26 · prototype

```
FDataLinkInstance FSceneStateDataLinkRequestTaskInstance::CreateDataLinkInstance() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904739)

Комментарий исходника

```
Creates a FDataLinkInstance from this Task Instance
```

<a id="sym-904747"></a>

## FSceneStateRunDataLinkTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Public/SceneStateRunDataLinkTask.h, строка 61 · prototype

```
const UScriptStruct * FSceneStateRunDataLinkTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904740)

<a id="sym-904748"></a>

## FSceneStateRunDataLinkTask::OnBuildTaskInstance

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Public/SceneStateRunDataLinkTask.h, строка 62 · prototype

```
void FSceneStateRunDataLinkTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904741)

<a id="sym-904749"></a>

## FSceneStateRunDataLinkTask::OnStart

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Public/SceneStateRunDataLinkTask.h, строка 64 · prototype

```
void FSceneStateRunDataLinkTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904742)

<a id="sym-904750"></a>

## FSceneStateRunDataLinkTask::OnStop

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Public/SceneStateRunDataLinkTask.h, строка 65 · prototype

```
void FSceneStateRunDataLinkTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904743)

<a id="sym-904751"></a>

## FSceneStateRunDataLinkTask::OnOutputData

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Public/SceneStateRunDataLinkTask.h, строка 70 · prototype

```
void FSceneStateRunDataLinkTask::OnOutputData(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView,UE::SceneState::FTaskExecutionContext InTaskContext)
```

[Разбор связанной реализации](symbols-0905.md#sym-904744)

Комментарий исходника

```
Called when data link has broadcast output data
```

<a id="sym-904752"></a>

## FSceneStateRunDataLinkTask::OnFinished

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/Public/SceneStateRunDataLinkTask.h, строка 73 · prototype

```
void FSceneStateRunDataLinkTask::OnFinished(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult,UE::SceneState::FTaskExecutionContext InTaskContext)
```

[Разбор связанной реализации](symbols-0905.md#sym-904745)

Комментарий исходника

```
Called when a data link execution has finished
```

<a id="sym-904753"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeHeader

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 15 · function

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-904754"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::~FRequestTaskInstanceDetails

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 19 · function

```
UE::SceneStateDataLink::FRequestTaskInstanceDetails::~FRequestTaskInstanceDetails()
```

AST · строки 19–22

```
21 Вызывает UDataLinkGraph::OnGraphCompiled().RemoveAll(this)
```

<a id="sym-904755"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeChildren

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 24 · function

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 24–50

```
26 Вызывает UDataLinkGraph::OnGraphCompiled().RemoveAll(this)
27 Вызывает UDataLinkGraph::OnGraphCompiled().AddSP(this, &FRequestTaskInstanceDetails::OnGraphCompiled)
29 Записывает в DataLinkGraphHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStateDataLinkRequestTaskInstance, DataLinkGraph))
30 Вызывает check(DataLinkGraphHandle.IsValid())
31 Вызывает DataLinkGraphHandle->MarkHiddenByCustomization()
32 Вызывает DataLinkGraphHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FRequestTaskInstanceDetails::OnGraphChanged))
34 Записывает в InputDataHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStateDataLinkRequestTaskInstance, InputData))
35 Вызывает check(InputDataHandle.IsValid())
36 Вызывает InputDataHandle->MarkHiddenByCustomization()
38 Объявляет — TSharedRef<IPropertyHandle> OutputDataHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSceneStateDataLinkRequestTaskInstance, OutputTarget)).ToSharedRef();
39 Вызывает OutputDataHandle->MarkHiddenByCustomization()
41 Объявляет — const FGuid TaskId = SceneState::Editor::FindTaskId(InPropertyHandle);
42 Вызывает UE::SceneState::Editor::AssignBindingId(InputDataHandle.ToSharedRef(), TaskId)
43 Вызывает UE::SceneState::Editor::AssignBindingId(OutputDataHandle, TaskId)
45 Вызывает InChildBuilder.AddProperty(DataLinkGraphHandle.ToSharedRef())
46 Вызывает InChildBuilder.AddProperty(InputDataHandle.ToSharedRef())
47 Вызывает InChildBuilder.AddProperty(OutputDataHandle)
49 Вызывает UpdateInputData()
```

<a id="sym-904756"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetDataLinkGraph

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 52 · function

```
UDataLinkGraph * UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetDataLinkGraph() const
```

AST · строки 52–60

```
54 Объявляет — UObject* DataLinkGraph = nullptr;
55 Если (DataLinkGraphHandle.IsValid() && DataLinkGraphHandle->GetValue(DataLinkGraph) == FPropertyAccess::Success)
57   Возвращает Cast<UDataLinkGraph>(DataLinkGraph)
59 Возвращает nullptr
```

<a id="sym-904757"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetInputData

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 62 · function

```
TArray<FDataLinkInputData> * UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetInputData() const
```

AST · строки 62–70

```
64 Объявляет — void* InputData = nullptr;
65 Если (InputDataHandle.IsValid() && InputDataHandle->GetValueData(InputData) == FPropertyAccess::Success)
67   Возвращает static_cast<TArray<FDataLinkInputData>*>(InputData)
69 Возвращает nullptr
```

<a id="sym-904758"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphCompiled

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 72 · function

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphCompiled(UDataLinkGraph * InDataLinkGraph)
```

AST · строки 72–78

```
74 Если (InDataLinkGraph == GetDataLinkGraph())
76   Вызывает OnGraphChanged()
```

<a id="sym-904759"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphChanged

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 80 · function

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphChanged()
```

AST · строки 80–90

```
82 Если (!InputDataHandle.IsValid())
84   Завершает вызов без значения
87 Вызывает InputDataHandle->NotifyPreChange()
88 Вызывает UpdateInputData()
89 Вызывает InputDataHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-904760"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::UpdateInputData

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.cpp, строка 92 · function

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::UpdateInputData()
```

AST · строки 92–98

```
94 Если (TArray<FDataLinkInputData>* InputData = GetInputData())
96   Вызывает UE::DataLink::SetInputData(GetDataLinkGraph(), *InputData)
```

<a id="sym-904761"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::MakeInstance

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> UE::SceneStateDataLink::FRequestTaskInstanceDetails::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FRequestTaskInstanceDetails>()
```

<a id="sym-904762"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeHeader

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 26 · prototype

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0905.md#sym-904753)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-904763"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeChildren

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 27 · prototype

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0905.md#sym-904755)

<a id="sym-904764"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetDataLinkGraph

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 32 · prototype

```
UDataLinkGraph * UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetDataLinkGraph() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904756)

Комментарий исходника

```
Gets the value of the data link graph property handle
```

<a id="sym-904765"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetInputData

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 34 · prototype

```
TArray<FDataLinkInputData> * UE::SceneStateDataLink::FRequestTaskInstanceDetails::GetInputData() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904757)

Комментарий исходника

```
Gets the value of the input data property handle
```

<a id="sym-904766"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphCompiled

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 37 · prototype

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphCompiled(UDataLinkGraph * InDataLinkGraph)
```

[Разбор связанной реализации](symbols-0905.md#sym-904758)

Комментарий исходника

```
Called when a data link graph has compiled. Used to update the input data
```

<a id="sym-904767"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphChanged

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 39 · prototype

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::OnGraphChanged()
```

[Разбор связанной реализации](symbols-0905.md#sym-904759)

Комментарий исходника

```
Called when the graph has changed to update the input data
```

<a id="sym-904768"></a>

## UE::SceneStateDataLink::FRequestTaskInstanceDetails::UpdateInputData

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/DetailsView/SceneStateDataLinkRequestTaskDetails.h, строка 42 · prototype

```
void UE::SceneStateDataLink::FRequestTaskInstanceDetails::UpdateInputData()
```

[Разбор связанной реализации](symbols-0905.md#sym-904760)

Комментарий исходника

```
Updates the input data array to match the data link graph's input pins
```

<a id="sym-904769"></a>

## UE::SceneStateDataLink::FEditorModule::StartupModule

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.cpp, строка 14 · function

```
void UE::SceneStateDataLink::FEditorModule::StartupModule()
```

Передаёт управление RegisterDetailCustomizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает RegisterDetailCustomizations()
```

<a id="sym-904770"></a>

## UE::SceneStateDataLink::FEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.cpp, строка 19 · function

```
void UE::SceneStateDataLink::FEditorModule::ShutdownModule()
```

Передаёт управление UnregisterDetailCustomizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает UnregisterDetailCustomizations()
```

<a id="sym-904771"></a>

## UE::SceneStateDataLink::FEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.cpp, строка 24 · function

```
void UE::SceneStateDataLink::FEditorModule::RegisterDetailCustomizations()
```

AST · строки 24–30

```
26 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
28 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(CustomizedTypes.Add_GetRef(FSceneStateDataLinkRequestTaskInstance::StaticStruct()->GetFName()) , FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FRequestTaskInstanceDetails::MakeInstance))
```

<a id="sym-904772"></a>

## UE::SceneStateDataLink::FEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.cpp, строка 32 · function

```
void UE::SceneStateDataLink::FEditorModule::UnregisterDetailCustomizations()
```

AST · строки 32–42

```
34 Если (FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
36   Перебор — for (FName CustomizedType : CustomizedTypes)
38     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(CustomizedType)
40   Вызывает CustomizedTypes.Reset()
```

<a id="sym-904773"></a>

## UE::SceneStateDataLink::FEditorModule::StartupModule

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.h, строка 16 · prototype

```
void UE::SceneStateDataLink::FEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0905.md#sym-904769)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-904774"></a>

## UE::SceneStateDataLink::FEditorModule::ShutdownModule

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.h, строка 17 · prototype

```
void UE::SceneStateDataLink::FEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0905.md#sym-904770)

<a id="sym-904775"></a>

## UE::SceneStateDataLink::FEditorModule::RegisterDetailCustomizations

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.h, строка 21 · prototype

```
void UE::SceneStateDataLink::FEditorModule::RegisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0905.md#sym-904771)

<a id="sym-904776"></a>

## UE::SceneStateDataLink::FEditorModule::UnregisterDetailCustomizations

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/Private/SceneStateDataLinkEditorModule.h, строка 22 · prototype

```
void UE::SceneStateDataLink::FEditorModule::UnregisterDetailCustomizations()
```

[Разбор связанной реализации](symbols-0905.md#sym-904772)

<a id="sym-904777"></a>

## FAssetTypeActions_SequencerPlaylist::GetSupportedClass

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/AssetTypeActions_SequencerPlaylist.cpp, строка 10 · function

```
UClass * FAssetTypeActions_SequencerPlaylist::GetSupportedClass() const
```

Возвращает результат USequencerPlaylist::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает USequencerPlaylist::StaticClass()
```

<a id="sym-904778"></a>

## FAssetTypeActions_SequencerPlaylist::OpenAssetEditor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/AssetTypeActions_SequencerPlaylist.cpp, строка 15 · function

```
void FAssetTypeActions_SequencerPlaylist::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> InEditWithinLevelEditor)
```

AST · строки 15–25

```
17 Перебор — for (UObject* PlaylistObj : InObjects)
19   Если (USequencerPlaylist* Playlist = Cast<USequencerPlaylist>(PlaylistObj))
21     Объявляет — FSequencerPlaylistsModule& Module = static_cast<FSequencerPlaylistsModule&>(FSequencerPlaylistsModule::Get());
22     Вызывает Module.SpawnEditorForPlaylist(Playlist)
```

<a id="sym-904779"></a>

## FAssetTypeActions_SequencerPlaylist::GetName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/AssetTypeActions_SequencerPlaylist.h, строка 11 · function

```
FText FAssetTypeActions_SequencerPlaylist::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SequencerPlaylist", "Sequencer Playlist". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–11

```
11 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SequencerPlaylist", "Sequencer Playlist")
```

<a id="sym-904780"></a>

## FAssetTypeActions_SequencerPlaylist::GetCategories

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/AssetTypeActions_SequencerPlaylist.h, строка 12 · function

```
uint32 FAssetTypeActions_SequencerPlaylist::GetCategories()
```

AST · строки 12–12

```
12 Возвращает EAssetTypeCategories::None
```

<a id="sym-904781"></a>

## FAssetTypeActions_SequencerPlaylist::GetTypeColor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/AssetTypeActions_SequencerPlaylist.h, строка 13 · function

```
FColor FAssetTypeActions_SequencerPlaylist::GetTypeColor() const
```

Возвращает результат FColor с аргументами 0, 232, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FColor(0, 232, 0)
```

<a id="sym-904782"></a>

## FAssetTypeActions_SequencerPlaylist::GetSupportedClass

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/AssetTypeActions_SequencerPlaylist.h, строка 14 · prototype

```
UClass * FAssetTypeActions_SequencerPlaylist::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904777)

<a id="sym-904783"></a>

## FAssetTypeActions_SequencerPlaylist::OpenAssetEditor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/AssetTypeActions_SequencerPlaylist.h, строка 15 · prototype

```
void FAssetTypeActions_SequencerPlaylist::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> InEditWithinLevelEditor)
```

[Разбор связанной реализации](symbols-0905.md#sym-904778)

<a id="sym-904784"></a>

## UE::Private::SequencerPlaylistItem_Sequence::IsTimeWithinSection

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 22 · function

```
bool UE::Private::SequencerPlaylistItem_Sequence::IsTimeWithinSection(FQualifiedFrameTime InTime,UMovieSceneSection * Section)
```

AST · строки 22–31

```
24 Вызывает check(Section)
26 Объявляет — UMovieScene* SectionScene = Section->GetTypedOuter<UMovieScene>();
27 Вызывает check(SectionScene)
29 Объявляет — const FFrameTime Time_SceneTicks = InTime.ConvertTo(SectionScene->GetTickResolution());
30 Возвращает Section->IsTimeWithinSection(Time_SceneTicks.FloorToFrame())
```

<a id="sym-904785"></a>

## UE::Private::SequencerPlaylistItem_Sequence::IsTimeWithinAnySection

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 34 · function

```
UMovieSceneSubSection * UE::Private::SequencerPlaylistItem_Sequence::IsTimeWithinAnySection(FQualifiedFrameTime InTime,TArrayView<TWeakObjectPtr<UMovieSceneSubSection>> WeakSectionArray)
```

AST · строки 34–48

```
36 Перебор — for (TWeakObjectPtr<UMovieSceneSubSection> WeakSection : WeakSectionArray)
38   Если (UMovieSceneSubSection* Section = WeakSection.Get())
40     Если (IsTimeWithinSection(InTime, Section))
42       Возвращает Section
47 Возвращает nullptr
```

<a id="sym-904786"></a>

## USequencerPlaylistItem_Sequence::GetSequencePropertyName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 52 · function

```
FName USequencerPlaylistItem_Sequence::GetSequencePropertyName()
```

AST · строки 52–58

```
54 Объявляет — static const FName SequencePropertyName = GET_MEMBER_NAME_CHECKED(USequencerPlaylistItem_Sequence, Sequence);
57 Возвращает SequencePropertyName
```

<a id="sym-904787"></a>

## USequencerPlaylistItem_Sequence::GetDisplayName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 61 · function

```
FText USequencerPlaylistItem_Sequence::GetDisplayName()
```

AST · строки 61–64

```
63 Возвращает Sequence ? Sequence->GetDisplayName() : LOCTEXT("SequenceItemNullDisplayName", "(No sequence)")
```

<a id="sym-904788"></a>

## USequencerPlaylistItem_Sequence::PostEditChangeProperty

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 67 · function

```
void USequencerPlaylistItem_Sequence::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 67–84

```
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
71 Объявляет — const FName ChangedPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
75 Если (ChangedPropertyName == NAME_None || ChangedPropertyName == GetSequencePropertyName())
77   Объявляет — USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>();
79   Если (Subsystem)
81     Вызывает Subsystem->UpdatePreloadSet()
```

<a id="sym-904789"></a>

## USequencerPlaylistItem_Sequence::SetSequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 87 · function

```
void USequencerPlaylistItem_Sequence::SetSequence(ULevelSequence * NewSequence)
```

AST · строки 87–95

```
89 Записывает в Sequence значение NewSequence
91 Если (USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>())
93   Вызывает Subsystem->UpdatePreloadSet()
```

<a id="sym-904790"></a>

## FSequencerPlaylistItemPlayer_Sequence::FSequencerPlaylistItemPlayer_Sequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 98 · function

```
FSequencerPlaylistItemPlayer_Sequence::FSequencerPlaylistItemPlayer_Sequence(TSharedRef<ISequencer> Sequencer)
```

AST · строки 98–102

```
99 Инициализирует — : WeakSequencer(Sequencer)
101 Вызывает Sequencer->OnStopEvent().AddRaw(this, &FSequencerPlaylistItemPlayer_Sequence::ClearItemStates)
```

<a id="sym-904791"></a>

## FSequencerPlaylistItemPlayer_Sequence::~FSequencerPlaylistItemPlayer_Sequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 105 · function

```
FSequencerPlaylistItemPlayer_Sequence::~FSequencerPlaylistItemPlayer_Sequence()
```

AST · строки 105–111

```
107 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
109   Вызывает Sequencer->OnStopEvent().RemoveAll(this)
```

<a id="sym-904792"></a>

## FSequencerPlaylistItemPlayer_Sequence::Play

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 114 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::Play(USequencerPlaylistItem * Item,ESequencerPlaylistPlaybackDirection Direction)
```

AST · строки 114–122

```
119 Объявляет — FPlayParams PlayParams;
120 Записывает в PlayParams.Direction значение Direction
121 Возвращает InternalPlay(Item, PlayParams)
```

<a id="sym-904793"></a>

## FSequencerPlaylistItemPlayer_Sequence::TogglePause

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 125 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::TogglePause(USequencerPlaylistItem * Item)
```

Возвращает результат InternalPause с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает InternalPause(Item)
```

<a id="sym-904794"></a>

## FSequencerPlaylistItemPlayer_Sequence::Stop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 131 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::Stop(USequencerPlaylistItem * Item)
```

Возвращает результат InternalStop с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает InternalStop(Item)
```

<a id="sym-904795"></a>

## FSequencerPlaylistItemPlayer_Sequence::AddHold

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 137 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::AddHold(USequencerPlaylistItem * Item)
```

AST · строки 137–140

```
139 Возвращает InternalAddHold(Item, FHoldParams())
```

<a id="sym-904796"></a>

## FSequencerPlaylistItemPlayer_Sequence::Reset

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 143 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::Reset(USequencerPlaylistItem * Item)
```

Возвращает результат InternalReset с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает InternalReset(Item)
```

<a id="sym-904797"></a>

## FSequencerPlaylistItemPlayer_Sequence::GetPlaybackState

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 150 · function

```
FSequencerPlaylistPlaybackState FSequencerPlaylistItemPlayer_Sequence::GetPlaybackState(USequencerPlaylistItem * Item) const
```

AST · строки 150–184

```
152 Объявляет — FSequencerPlaylistPlaybackState Result;
154 Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = CastChecked<USequencerPlaylistItem_Sequence>(Item);
155 Если (!SequenceItem || !SequenceItem->GetSequence())
157   Возвращает Result
160 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
161 Если (!ensure(Sequencer))
163   Возвращает Result
166 Если (IsSequencerRecordingOrPlaying())
168   Объявляет — const FItemState* ItemState = ItemStates.Find(Item);
169   Если (!ItemState)
171     Возвращает Result
174   Записывает в Result.bIsPlaying значение ItemState->PlayingUntil_RootTicks > Sequencer->GetGlobalTime().Time.FloorToFrame().Value
175   Записывает в Result.bIsPaused значение ItemState->WeakHoldSection.IsValid()
176   Записывает в Result.PlaybackDirection значение ItemState->LastPlayDirection
178 Иначе
180   Записывает в Result.bIsPaused значение Item->bHoldAtFirstFrame
183 Возвращает Result
```

<a id="sym-904798"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalPlay

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 187 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalPlay(USequencerPlaylistItem * Item,const FPlayParams & PlayParams)
```

AST · строки 187–287

```
192 Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = CastChecked<USequencerPlaylistItem_Sequence>(Item);
193 Если (!SequenceItem || !SequenceItem->GetSequence())
195   Возвращает false
198 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
199 Если (!ensure(Sequencer))
201   Возвращает false
204 Объявляет — ULevelSequence* RootSequence = Cast<ULevelSequence>(Sequencer->GetRootMovieSceneSequence());
205 Объявляет — UMovieScene* RootScene = RootSequence->GetMovieScene();
207 Если (!FSubTrackEditorUtil::CanAddSubSequence(RootSequence, *SequenceItem->GetSequence()))
209   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("InvalidSequence", "Invalid level sequence {0}. There could be a circular dependency."), SequenceItem->GetSequence()->GetDisplayName()));
210   Записывает в Info.bUseLargeFont значение false
211   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
212   Возвращает false
215 Вызывает RootSequence->Modify()
217 Объявляет — FItemState& ItemState = ItemStates.FindOrAdd(Item);
218 Объявляет — UMovieSceneSubTrack* WorkingTrack = GetOrCreateWorkingTrack(Item);
220 Если (UMovieSceneSubSection* HoldSection = ItemState.WeakHoldSection.Get())
222   Вызывает EndSection(HoldSection)
223   Вызывает TruncatePlayingUntil(ItemState)
224   Вызывает ItemState.WeakHoldSection.Reset()
227 Записывает в ItemState.LastPlayDirection значение PlayParams.Direction
229 Объявляет — UMovieScene* PlayScene = SequenceItem->GetSequence()->GetMovieScene();
230 Объявляет — const TRange<FFrameNumber> SequencePlayRange = PlayScene->GetPlaybackRange();
232 Объявляет — const FFrameTime StartFrameOffset_Ticks = PlayParams.StartFrameOffset_SceneTicks.IsSet() ? PlayParams.StartFrameOffset_SceneTicks.GetValue() : ConvertFrameTime(FFrameNumber(SequenceItem->StartFrameOffset), PlayScene->GetDisplayRate(), PlayScene->GetTickResolution());
237 Объявляет — const FFrameTime EndFrameOffset_Ticks = PlayParams.EndFrameOffset_SceneTicks.IsSet() ? PlayParams.EndFrameOffset_SceneTicks.GetValue() : ConvertFrameTime(FFrameNumber(SequenceItem->EndFrameOffset), PlayScene->GetDisplayRate(), PlayScene->GetTickResolution());
242 Объявляет — TRange<FFrameNumber> SectionRange( SequencePlayRange.GetLowerBoundValue() + StartFrameOffset_Ticks.FloorToFrame(), SequencePlayRange.GetUpperBoundValue() - EndFrameOffset_Ticks.FloorToFrame());
246 Объявляет — const float TimeScale = FMath::Max(SMALL_NUMBER, SequenceItem->PlaybackSpeed);
247 Объявляет — const FFrameTime SingleLoopDuration = ConvertFrameTime(SectionRange.Size<FFrameTime>() / TimeScale, PlayScene->GetTickResolution(), RootScene->GetTickResolution());
250 Объявляет — const FFrameNumber NowFrame = Sequencer->GetGlobalTime().Time.FloorToFrame();
251 Объявляет — const FFrameNumber EnqueueFrame = FMath::Max(ItemState.PlayingUntil_RootTicks, NowFrame.Value);
252 Объявляет — const FFrameNumber StartFrame = PlayParams.bEnqueueExtraPlays ? EnqueueFrame : NowFrame;
254 Объявляет — const int32 MinDuration = 1;
255 Объявляет — const int32 MaxDuration = TNumericLimits<int32>::Max() - StartFrame.Value - 1;
256 Объявляет — const int32 Duration = FMath::Clamp( (SingleLoopDuration * FMath::Max(1, SequenceItem->NumLoops + 1)).FloorToFrame().Value, MinDuration, MaxDuration);
260 Записывает в ItemState.PlayingUntil_RootTicks значение FMath::Max(StartFrame.Value + Duration, ItemState.PlayingUntil_RootTicks)
262 Объявляет — UMovieSceneSubSection* WorkingSubSection = WorkingTrack->AddSequence(SequenceItem->GetSequence(), StartFrame, Duration);
264 Записывает в WorkingSubSection->Parameters.TimeScale значение TimeScale
265 Записывает в WorkingSubSection->Parameters.StartFrameOffset значение StartFrameOffset_Ticks.FloorToFrame()
266 Записывает в WorkingSubSection->Parameters.EndFrameOffset значение EndFrameOffset_Ticks.FloorToFrame()
268 Если (SequenceItem->NumLoops != 0)
270   Записывает в WorkingSubSection->Parameters.bCanLoop значение true
273 Если (PlayParams.Direction == ESequencerPlaylistPlaybackDirection::Reverse)
275   Вызывает WorkingSubSection->Parameters.TimeScale.ScaleBy(-1.0f)
281   Записывает в WorkingSubSection->Parameters.FirstLoopStartFrameOffset значение -SingleLoopDuration.FloorToFrame().Value
284 Вызывает ItemState.WeakPlaySections.Add(WorkingSubSection)
286 Возвращает true
```

<a id="sym-904799"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalPause

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 290 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalPause(USequencerPlaylistItem * Item)
```

AST · строки 290–340

```
292 Объявляет — using namespace UE::Private::SequencerPlaylistItem_Sequence;
294 Объявляет — bool bSequenceWasModified = false;
296 Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = CastChecked<USequencerPlaylistItem_Sequence>(Item);
297 Если (!SequenceItem || !SequenceItem->GetSequence())
299   Возвращает bSequenceWasModified
302 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
303 Если (!ensure(Sequencer))
305   Возвращает bSequenceWasModified
308 Если (IsSequencerRecordingOrPlaying())
310   Объявляет — FItemState& ItemState = ItemStates.FindOrAdd(Item);
311   Если (UMovieSceneSubSection* HoldSection = ItemState.WeakHoldSection.Get())
314     Объявляет — FPlayParams PlayParams;
315     Записывает в PlayParams.Direction значение ItemState.LastPlayDirection
316     Записывает в PlayParams.StartFrameOffset_SceneTicks значение HoldSection->Parameters.StartFrameOffset
317     Обновляет bSequenceWasModified операцией |= с InternalPlay(Item, PlayParams)
319   Иначе
321     Объявляет — FHoldParams HoldParams;
323     Объявляет — const FQualifiedFrameTime GlobalTime = Sequencer->GetGlobalTime();
324     Объявляет — UMovieSceneSubSection* CurrentPlayingSection = IsTimeWithinAnySection(GlobalTime, ItemState.WeakPlaySections);
325     Если (CurrentPlayingSection && IsTimeWithinSection(GlobalTime, CurrentPlayingSection))
327       Записывает в HoldParams.StartFrameOffset_SceneTicks значение CurrentPlayingSection->OuterToInnerTransform().TransformTime(GlobalTime.Time)
330     Обновляет bSequenceWasModified операцией |= с Stop(Item)
331     Обновляет bSequenceWasModified операцией |= с InternalAddHold(Item, HoldParams)
334 Иначе
336   Записывает в Item->bHoldAtFirstFrame значение !Item->bHoldAtFirstFrame
339 Возвращает bSequenceWasModified
```

<a id="sym-904800"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalStop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 343 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalStop(USequencerPlaylistItem * Item)
```

AST · строки 343–379

```
345 Объявляет — bool bSequenceWasModified = false;
347 Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = CastChecked<USequencerPlaylistItem_Sequence>(Item);
348 Если (!SequenceItem || !SequenceItem->GetSequence())
350   Возвращает bSequenceWasModified
353 Объявляет — FItemState& ItemState = ItemStates.FindOrAdd(Item);
354 Объявляет — UMovieSceneSubSection* HoldSection = ItemState.WeakHoldSection.Get();
356 Если (ItemState.WeakPlaySections.Num() == 0 && HoldSection == nullptr)
358   Возвращает bSequenceWasModified
361 Если (HoldSection)
363   Обновляет bSequenceWasModified операцией |= с EndSection(HoldSection)
364   Вызывает ItemState.WeakHoldSection.Reset()
367 Перебор — for (const TWeakObjectPtr<UMovieSceneSubSection>& WeakPlaySection : ItemState.WeakPlaySections)
369   Если (UMovieSceneSubSection* PlaySection = WeakPlaySection.Get())
371     Обновляет bSequenceWasModified операцией |= с EndSection(PlaySection)
375 Вызывает ItemState.WeakPlaySections.Empty()
376 Вызывает TruncatePlayingUntil(ItemState)
378 Возвращает bSequenceWasModified
```

<a id="sym-904801"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalAddHold

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 382 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalAddHold(USequencerPlaylistItem * Item,const FHoldParams & HoldParams)
```

AST · строки 382–439

```
384 Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = CastChecked<USequencerPlaylistItem_Sequence>(Item);
385 Если (!SequenceItem || !SequenceItem->GetSequence())
387   Возвращает false
390 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
391 Если (!ensure(Sequencer))
393   Возвращает false
396 Объявляет — FItemState& ItemState = ItemStates.FindOrAdd(Item);
397 Объявляет — UMovieSceneSubSection* HoldSection = ItemState.WeakHoldSection.Get();
398 Если (HoldSection)
400   Возвращает false
403 Объявляет — ULevelSequence* RootSequence = Cast<ULevelSequence>(Sequencer->GetRootMovieSceneSequence());
404 Объявляет — UMovieScene* RootScene = RootSequence->GetMovieScene();
406 Если (!FSubTrackEditorUtil::CanAddSubSequence(RootSequence, *SequenceItem->GetSequence()))
408   Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("InvalidSequence", "Invalid level sequence {0}. There could be a circular dependency."), SequenceItem->GetSequence()->GetDisplayName()));
409   Записывает в Info.bUseLargeFont значение false
410   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
411   Возвращает false
414 Вызывает RootSequence->Modify()
416 Объявляет — UMovieSceneSubTrack* WorkingTrack = GetOrCreateWorkingTrack(Item);
418 Объявляет — ULevelSequence* HoldSequence = SequenceItem->GetSequence();
419 Объявляет — UMovieScene* HoldScene = HoldSequence->GetMovieScene();
421 Объявляет — const FQualifiedFrameTime GlobalTime = Sequencer->GetGlobalTime();
422 Объявляет — const FFrameNumber StartFrame = GlobalTime.Time.FloorToFrame();
423 Объявляет — const int32 MaxDuration = TNumericLimits<int32>::Max() - StartFrame.Value - 1;
424 Записывает в HoldSection значение WorkingTrack->AddSequence(HoldSequence, StartFrame, MaxDuration)
425 Записывает в ItemState.PlayingUntil_RootTicks значение TNumericLimits<int32>::Max()
427 Объявляет — const FFrameTime StartFrameOffset_Ticks = HoldParams.StartFrameOffset_SceneTicks.IsSet() ? HoldParams.StartFrameOffset_SceneTicks.GetValue() : ConvertFrameTime(FFrameNumber(SequenceItem->StartFrameOffset), HoldScene->GetDisplayRate(), HoldScene->GetTickResolution());
432 Записывает в HoldSection->Parameters.StartFrameOffset значение StartFrameOffset_Ticks.FloorToFrame()
434 Записывает в HoldSection->Parameters.TimeScale значение 0.f
436 Записывает в ItemState.WeakHoldSection значение HoldSection
438 Возвращает true
```

<a id="sym-904802"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalReset

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 442 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalReset(USequencerPlaylistItem * Item)
```

AST · строки 442–459

```
444 Объявляет — bool bSequenceWasModified = false;
446 Если (!Item)
448   Возвращает bSequenceWasModified
451 Обновляет bSequenceWasModified операцией |= с Stop(Item)
453 Если (Item->bHoldAtFirstFrame)
455   Обновляет bSequenceWasModified операцией |= с AddHold(Item)
458 Возвращает bSequenceWasModified
```

<a id="sym-904803"></a>

## FSequencerPlaylistItemPlayer_Sequence::IsSequencerRecordingOrPlaying

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 462 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::IsSequencerRecordingOrPlaying() const
```

AST · строки 462–477

```
464 Объявляет — UTakeRecorder* Recorder = UTakeRecorder::GetActiveRecorder();
465 Если (Recorder && Recorder->GetState() == ETakeRecorderState::Started)
467   Возвращает true
470 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
471 Если (!ensure(Sequencer))
473   Возвращает false
476 Возвращает Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing
```

<a id="sym-904804"></a>

## FSequencerPlaylistItemPlayer_Sequence::TruncatePlayingUntil

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 480 · function

```
void FSequencerPlaylistItemPlayer_Sequence::TruncatePlayingUntil(FItemState & InItemState)
```

AST · строки 480–487

```
482 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
484   Объявляет — const FFrameNumber Now = Sequencer->GetGlobalTime().Time.FloorToFrame();
485   Записывает в InItemState.PlayingUntil_RootTicks значение FMath::Min(Now.Value, InItemState.PlayingUntil_RootTicks)
```

<a id="sym-904805"></a>

## FSequencerPlaylistItemPlayer_Sequence::ClearItemStates

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 490 · function

```
void FSequencerPlaylistItemPlayer_Sequence::ClearItemStates()
```

Передаёт управление ItemStates.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает ItemStates.Empty()
```

<a id="sym-904806"></a>

## FSequencerPlaylistItemPlayer_Sequence::GetOrCreateWorkingTrack

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 496 · function

```
UMovieSceneSubTrack * FSequencerPlaylistItemPlayer_Sequence::GetOrCreateWorkingTrack(USequencerPlaylistItem * Item)
```

AST · строки 496–555

```
498 Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = CastChecked<USequencerPlaylistItem_Sequence>(Item);
499 Если (!SequenceItem || !SequenceItem->GetSequence())
501   Возвращает nullptr
504 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
505 Если (!ensure(Sequencer))
507   Возвращает nullptr
510 Объявляет — FItemState& ItemState = ItemStates.FindOrAdd(Item);
512 Объявляет — ULevelSequence* RootSequence = Cast<ULevelSequence>(Sequencer->GetRootMovieSceneSequence());
513 Объявляет — UMovieScene* RootScene = RootSequence->GetMovieScene();
516 Если (ItemState.WeakTrack.IsValid() && ItemState.WeakTrack->GetTypedOuter<ULevelSequence>() == RootSequence)
518   Возвращает ItemState.WeakTrack.Get()
521 Объявляет — UMovieSceneSubTrack* NewWorkingTrack = RootScene->AddTrack<UMovieSceneSubTrack>();
522 Вызывает NewWorkingTrack->SetDisplayName(FText::Format(LOCTEXT("SequenceItemTrackName", "Item - {0}"), SequenceItem->GetSequence()->GetDisplayName()))
525 Объявляет — FText PlaylistName = FText::GetEmpty();
526 Если (USequencerPlaylist* OuterPlaylist = SequenceItem->GetTypedOuter<USequencerPlaylist>())
528   Записывает в PlaylistName значение FText::FromString(*OuterPlaylist->GetName())
531 Объявляет — const FText PlaylistFolderNameText = FText::Format(LOCTEXT("PlaylistFolderName", "Playlist - {0}"), PlaylistName);
532 Объявляет — const FName PlaylistFolderName = FName(*PlaylistFolderNameText.ToString());
534 Объявляет — UMovieSceneFolder* FolderToUse = nullptr;
535 Перебор — for (UMovieSceneFolder* Folder : RootScene->GetRootFolders())
537   Если (Folder->GetFolderName() == PlaylistFolderName)
539     Записывает в FolderToUse значение Folder
540     Выходит из ближайшего цикла или switch — break;
544 Если (FolderToUse == nullptr)
546   Записывает в FolderToUse значение NewObject<UMovieSceneFolder>(RootScene, NAME_None, RF_Transactional)
547   Вызывает FolderToUse->SetFolderName(PlaylistFolderName)
548   Вызывает RootScene->AddRootFolder(FolderToUse)
551 Вызывает FolderToUse->AddChildTrack(NewWorkingTrack)
553 Записывает в ItemState.WeakTrack значение NewWorkingTrack
554 Возвращает NewWorkingTrack
```

<a id="sym-904807"></a>

## FSequencerPlaylistItemPlayer_Sequence::EndSection

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.cpp, строка 558 · function

```
bool FSequencerPlaylistItemPlayer_Sequence::EndSection(UMovieSceneSection * Section)
```

AST · строки 558–632

```
560 Объявляет — using namespace UE::Private::SequencerPlaylistItem_Sequence;
562 Объявляет — bool bSequenceWasModified = false;
564 Если (!ensure(Section))
566   Возвращает bSequenceWasModified
569 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
570 Если (!ensure(Sequencer))
572   Возвращает bSequenceWasModified
575 Объявляет — ULevelSequence* RootSequence = Cast<ULevelSequence>(Sequencer->GetRootMovieSceneSequence());
577 Объявляет — UMovieScene* SectionScene = Section->GetTypedOuter<UMovieScene>();
578 Вызывает check(SectionScene)
580 Объявляет — const FQualifiedFrameTime GlobalTime = Sequencer->GetGlobalTime();
581 Объявляет — const FFrameTime Now_SceneTicks = GlobalTime.ConvertTo(SectionScene->GetTickResolution());
582 Объявляет — const FFrameTime SectionStart_SceneTicks = Section->GetInclusiveStartFrame();
583 Если (SectionStart_SceneTicks > Now_SceneTicks)
586   Если (UMovieSceneTrack* SectionTrack = Section->GetTypedOuter<UMovieSceneTrack>())
588     Вызывает RootSequence->Modify()
589     Записывает в bSequenceWasModified значение true
591     Вызывает SectionTrack->Modify()
592     Вызывает SectionTrack->RemoveSection(*Section)
593     Возвращает bSequenceWasModified
596 Иначе
596   Если (IsTimeWithinSection(GlobalTime, Section))
599     Вызывает RootSequence->Modify()
600     Записывает в bSequenceWasModified значение true
602     Вызывает Section->SetEndFrame(TRangeBound<FFrameNumber>::Exclusive(Now_SceneTicks.FloorToFrame()))
605     Если (Section->GetRange().IsEmpty())
607       Если (UMovieSceneTrack* SectionTrack = Section->GetTypedOuter<UMovieSceneTrack>())
609         Вызывает SectionTrack->Modify()
610         Вызывает SectionTrack->RemoveSection(*Section)
611         Возвращает bSequenceWasModified
616     Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
618       Если (SubSection->Parameters.bCanLoop)
620         Объявляет — FMovieSceneSubSequenceData SubData(*SubSection);
622         Объявляет — TOptional<FFrameTime> FirstLoopEndTime = SubData.OuterToInnerTransform.Inverse().TryTransformTime(SubData.PlayRange.Value.GetUpperBoundValue());
623         Если (FirstLoopEndTime && GlobalTime.Time <= FirstLoopEndTime.GetValue())
625           Записывает в SubSection->Parameters.bCanLoop значение false
631 Возвращает bSequenceWasModified
```

<a id="sym-904808"></a>

## USequencerPlaylistItem_Sequence::GetSequencePropertyName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 24 · prototype

```
FName USequencerPlaylistItem_Sequence::GetSequencePropertyName()
```

[Разбор связанной реализации](symbols-0905.md#sym-904786)

<a id="sym-904809"></a>

## USequencerPlaylistItem_Sequence::GetDisplayName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 27 · prototype

```
FText USequencerPlaylistItem_Sequence::GetDisplayName()
```

[Разбор связанной реализации](symbols-0905.md#sym-904787)

Комментарий исходника

```
~ Begin USequencerPlaylistItem interface
```

<a id="sym-904810"></a>

## USequencerPlaylistItem_Sequence::PostEditChangeProperty

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 31 · prototype

```
void USequencerPlaylistItem_Sequence::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904788)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-904811"></a>

## USequencerPlaylistItem_Sequence::SetSequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 35 · prototype

```
void USequencerPlaylistItem_Sequence::SetSequence(ULevelSequence * NewSequence)
```

[Разбор связанной реализации](symbols-0905.md#sym-904789)

<a id="sym-904812"></a>

## USequencerPlaylistItem_Sequence::GetSequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 37 · function

```
ULevelSequence * USequencerPlaylistItem_Sequence::GetSequence() const
```

AST · строки 37–37

```
37 Возвращает Sequence
```

<a id="sym-904813"></a>

## FSequencerPlaylistItemPlayer_Sequence::FSequencerPlaylistItemPlayer_Sequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 57 · prototype

```
FSequencerPlaylistItemPlayer_Sequence::FSequencerPlaylistItemPlayer_Sequence(TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0905.md#sym-904790)

<a id="sym-904814"></a>

## FSequencerPlaylistItemPlayer_Sequence::Play

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 61 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::Play(USequencerPlaylistItem * Item,ESequencerPlaylistPlaybackDirection Direction=ESequencerPlaylistPlaybackDirection::Forward)
```

[Разбор связанной реализации](symbols-0905.md#sym-904792)

Комментарий исходника

```
~ Begin ISequencerPlaylistItemPlayer
```

<a id="sym-904815"></a>

## FSequencerPlaylistItemPlayer_Sequence::TogglePause

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 63 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::TogglePause(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904793)

<a id="sym-904816"></a>

## FSequencerPlaylistItemPlayer_Sequence::Stop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 64 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::Stop(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904794)

<a id="sym-904817"></a>

## FSequencerPlaylistItemPlayer_Sequence::AddHold

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 65 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::AddHold(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904795)

<a id="sym-904818"></a>

## FSequencerPlaylistItemPlayer_Sequence::Reset

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 66 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::Reset(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904796)

<a id="sym-904819"></a>

## FSequencerPlaylistItemPlayer_Sequence::GetPlaybackState

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 68 · prototype

```
FSequencerPlaylistPlaybackState FSequencerPlaylistItemPlayer_Sequence::GetPlaybackState(USequencerPlaylistItem * Item) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904797)

<a id="sym-904820"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalPlay

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 87 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalPlay(USequencerPlaylistItem * Item,const FPlayParams & PlayParams)
```

[Разбор связанной реализации](symbols-0905.md#sym-904798)

<a id="sym-904821"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalPause

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 88 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalPause(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904799)

<a id="sym-904822"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalStop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 89 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalStop(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904800)

<a id="sym-904823"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalAddHold

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 96 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalAddHold(USequencerPlaylistItem * Item,const FHoldParams & HoldParams)
```

[Разбор связанной реализации](symbols-0905.md#sym-904801)

<a id="sym-904824"></a>

## FSequencerPlaylistItemPlayer_Sequence::InternalReset

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 97 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::InternalReset(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904802)

<a id="sym-904825"></a>

## FSequencerPlaylistItemPlayer_Sequence::IsSequencerRecordingOrPlaying

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 99 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::IsSequencerRecordingOrPlaying() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904803)

<a id="sym-904826"></a>

## FSequencerPlaylistItemPlayer_Sequence::TruncatePlayingUntil

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 100 · prototype

```
void FSequencerPlaylistItemPlayer_Sequence::TruncatePlayingUntil(FItemState & InItemState)
```

[Разбор связанной реализации](symbols-0905.md#sym-904804)

<a id="sym-904827"></a>

## FSequencerPlaylistItemPlayer_Sequence::ClearItemStates

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 101 · prototype

```
void FSequencerPlaylistItemPlayer_Sequence::ClearItemStates()
```

[Разбор связанной реализации](symbols-0905.md#sym-904805)

<a id="sym-904828"></a>

## FSequencerPlaylistItemPlayer_Sequence::GetOrCreateWorkingTrack

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 103 · prototype

```
UMovieSceneSubTrack * FSequencerPlaylistItemPlayer_Sequence::GetOrCreateWorkingTrack(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904806)

<a id="sym-904829"></a>

## FSequencerPlaylistItemPlayer_Sequence::EndSection

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistItem_Sequence.h, строка 109 · prototype

```
bool FSequencerPlaylistItemPlayer_Sequence::EndSection(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0905.md#sym-904807)

Комментарий исходника

```
Marks the end of a section based on the item player's Sequencer.
@return true if the current sequence was modified, otherwise false.
```

<a id="sym-904830"></a>

## USequencerPlaylistPlayer::USequencerPlaylistPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 22 · function

```
USequencerPlaylistPlayer::USequencerPlaylistPlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–33

```
23 Инициализирует — : Super(ObjectInitializer)
25 Если (!HasAnyFlags(RF_ClassDefaultObject))
27   Вызывает UTakeRecorder::OnRecordingInitialized().AddUObject(this, &USequencerPlaylistPlayer::OnTakeRecorderInitialized)
28   Если (UTakeRecorder* ExistingRecorder = UTakeRecorder::GetActiveRecorder())
30     Вызывает OnTakeRecorderInitialized(ExistingRecorder)
```

<a id="sym-904831"></a>

## USequencerPlaylistPlayer::BeginDestroy

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 36 · function

```
void USequencerPlaylistPlayer::BeginDestroy()
```

AST · строки 36–49

```
38 Вызывает Super::BeginDestroy()
40 Записывает в PlaylistTicker значение {}
42 Вызывает UTakeRecorder::OnRecordingInitialized().RemoveAll(this)
44 Если (UTakeRecorder* BoundRecorder = WeakRecorder.Get())
46   Вызывает BoundRecorder->OnRecordingStarted().RemoveAll(this)
47   Вызывает BoundRecorder->OnRecordingStopped().RemoveAll(this)
```

<a id="sym-904832"></a>

## USequencerPlaylistPlayer::SetPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 52 · function

```
void USequencerPlaylistPlayer::SetPlaylist(USequencerPlaylist * InPlaylist)
```

AST · строки 52–60

```
55 Если (InPlaylist != Playlist)
57   Вызывает OnPlaylistSet.Broadcast(this, InPlaylist)
58   Записывает в Playlist значение InPlaylist
```

<a id="sym-904833"></a>

## USequencerPlaylistPlayer::PlayItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 63 · function

```
bool USequencerPlaylistPlayer::PlayItem(USequencerPlaylistItem * Item,ESequencerPlaylistPlaybackDirection Direction)
```

AST · строки 63–88

```
68 Если (!Item)
70   Возвращает false
73 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
75 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("PlayItemTransaction", "Begin playback of {0}"), Item->GetDisplayName()));
77 Вызывает EnterUnboundedPlayIfNotRecording()
79 Если (GetCheckedItemPlayer(Item)->Play(Item, Direction))
81   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
82   Возвращает true
84 Иначе
86   Возвращает false
```

<a id="sym-904834"></a>

## USequencerPlaylistPlayer::PauseItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 91 · function

```
bool USequencerPlaylistPlayer::PauseItem(USequencerPlaylistItem * Item)
```

AST · строки 91–111

```
93 Если (!Item)
95   Возвращает false
98 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
100 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("PauseItemTransaction", "Toggle pause of {0}"), Item->GetDisplayName()));
102 Если (GetCheckedItemPlayer(Item)->TogglePause(Item))
104   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
105   Возвращает true
107 Иначе
109   Возвращает false
```

<a id="sym-904835"></a>

## USequencerPlaylistPlayer::StopItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 114 · function

```
bool USequencerPlaylistPlayer::StopItem(USequencerPlaylistItem * Item)
```

AST · строки 114–134

```
116 Если (!Item)
118   Возвращает false
121 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
123 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("StopItemTransaction", "Stop playback of {0}"), Item->GetDisplayName()));
125 Если (GetCheckedItemPlayer(Item)->Stop(Item))
127   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
128   Возвращает true
130 Иначе
132   Возвращает false
```

<a id="sym-904836"></a>

## USequencerPlaylistPlayer::ResetItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 137 · function

```
bool USequencerPlaylistPlayer::ResetItem(USequencerPlaylistItem * Item)
```

AST · строки 137–157

```
139 Если (!Item)
141   Возвращает false
144 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
146 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ResetItemTransaction", "Reset playback of {0}"), Item->GetDisplayName()));
148 Если (GetCheckedItemPlayer(Item)->Reset(Item))
150   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
151   Возвращает true
153 Иначе
155   Возвращает false
```

<a id="sym-904837"></a>

## USequencerPlaylistPlayer::IsPlaying

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 160 · function

```
bool USequencerPlaylistPlayer::IsPlaying(USequencerPlaylistItem * Item)
```

AST · строки 160–163

```
162 Возвращает GetPlaybackState(Item).bIsPlaying
```

<a id="sym-904838"></a>

## USequencerPlaylistPlayer::GetPlaybackState

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 166 · function

```
FSequencerPlaylistPlaybackState USequencerPlaylistPlayer::GetPlaybackState(USequencerPlaylistItem * Item)
```

AST · строки 166–186

```
168 Объявляет — FSequencerPlaylistPlaybackState Result;
170 Если (!Item)
172   Возвращает Result
176 Если (WeakSequencer.IsValid())
178   Записывает в Result значение GetCheckedItemPlayer(Item)->GetPlaybackState(Item)
180 Иначе
182   Записывает в Result.bIsPaused значение Item->bHoldAtFirstFrame
185 Возвращает Result
```

<a id="sym-904839"></a>

## UE::Private::PlaylistPlayer::ComputeNewRange

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 192 · function

```
TOptional<TRange<double>> UE::Private::PlaylistPlayer::ComputeNewRange(TSharedPtr<ISequencer> & Sequencer)
```

AST · строки 192–211

```
194 Объявляет — FAnimatedRange Range = Sequencer->GetViewRange();
195 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetRootMovieSceneSequence();
196 Если (Sequence)
198   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
199   Если (MovieScene)
201     Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
202     Объявляет — FQualifiedFrameTime GlobalTime = Sequencer->GetGlobalTime();
203     Объявляет — FFrameTime CurrentFrameTime = GlobalTime.ConvertTo(FrameRate);
204     Объявляет — double CurrentTimeSeconds = FrameRate.AsSeconds(CurrentFrameTime) + 0.5f;
205     Записывает в CurrentTimeSeconds значение CurrentTimeSeconds > Range.GetUpperBoundValue() ? CurrentTimeSeconds : Range.GetUpperBoundValue()
206     Объявляет — TRange<double> NewRange(Range.GetLowerBoundValue(), CurrentTimeSeconds);
207     Возвращает NewRange
210 Возвращает {}
```

<a id="sym-904840"></a>

## UE::Private::PlaylistPlayer::AdjustMovieSceneRangeForPlay

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 213 · function

```
void UE::Private::PlaylistPlayer::AdjustMovieSceneRangeForPlay(TSharedPtr<ISequencer> & Sequencer)
```

AST · строки 213–223

```
215 Вызывает check(Sequencer)
217 Объявляет — TOptional<TRange<double>> NewRange = ComputeNewRange(Sequencer);
218 Если (NewRange)
220   Вызывает Sequencer->SetViewRange(*NewRange, EViewRangeInterpolation::Immediate)
221   Вызывает Sequencer->SetClampRange(Sequencer->GetViewRange())
```

<a id="sym-904841"></a>

## UE::Private::PlaylistPlayer::GetFrameTime

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 225 · function

```
FFrameTime UE::Private::PlaylistPlayer::GetFrameTime(UMovieScene * MovieScene,FQualifiedFrameTime GlobalTime)
```

AST · строки 225–229

```
227 Объявляет — FFrameRate FrameRate = MovieScene->GetTickResolution();
228 Возвращает GlobalTime.ConvertTo(FrameRate)
```

<a id="sym-904842"></a>

## UE::Private::PlaylistPlayer::SetInfinitePlayRange

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 231 · function

```
void UE::Private::PlaylistPlayer::SetInfinitePlayRange(TSharedPtr<ISequencer> & Sequencer)
```

AST · строки 231–239

```
233 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetRootMovieSceneSequence();
234 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
236 Объявляет — TRange<FFrameNumber> Range = MovieScene->GetPlaybackRange();
238 Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(Range.GetLowerBoundValue(), TNumericLimits<int32>::Max() - 1), false)
```

<a id="sym-904843"></a>

## UE::Private::PlaylistPlayer::StopPlaybackAndAdjustTime

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 241 · function

```
void UE::Private::PlaylistPlayer::StopPlaybackAndAdjustTime(TSharedPtr<ISequencer> & Sequencer)
```

AST · строки 241–258

```
243 Вызывает check(Sequencer)
245 Вызывает Sequencer->Pause()
246 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetRootMovieSceneSequence();
247 Если (Sequence)
249   Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
250   Если (MovieScene)
252     Объявляет — FFrameTime CurrentFrameTime = GetFrameTime(MovieScene, Sequencer->GetGlobalTime());
253     Объявляет — TRange<FFrameNumber> Range = MovieScene->GetPlaybackRange();
255     Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(Range.GetLowerBoundValue(), CurrentFrameTime.GetFrame()), false)
```

<a id="sym-904844"></a>

## USequencerPlaylistPlayer::Tick

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 262 · function

```
void USequencerPlaylistPlayer::Tick(float DeltaTime)
```

AST · строки 262–284

```
264 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
265 Если (!Sequencer)
267   Завершает вызов без значения
270 Если (Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Paused)
272   Завершает вызов без значения
275 Если (Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped)
277   Записывает в PlaylistTicker значение {}
278   Вызывает UE::Private::PlaylistPlayer::StopPlaybackAndAdjustTime(Sequencer)
279   Завершает вызов без значения
283 Вызывает UE::Private::PlaylistPlayer::AdjustMovieSceneRangeForPlay(Sequencer)
```

<a id="sym-904845"></a>

## USequencerPlaylistPlayer::EnterUnboundedPlayIfNotRecording

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 286 · function

```
void USequencerPlaylistPlayer::EnterUnboundedPlayIfNotRecording()
```

AST · строки 286–305

```
288 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
289 Объявляет — UTakeRecorder* Recorder = UTakeRecorder::GetActiveRecorder();
291 Объявляет — const bool bInRecorder = Recorder && Recorder->GetState() != ETakeRecorderState::Stopped;
292 Если (!PlaylistTicker || !bInRecorder)
294   Записывает в PlaylistTicker значение MakeUnique<FTickablePlaylist>(this)
297 Если (PlaylistTicker && Sequencer->GetPlaybackStatus() != EMovieScenePlayerStatus::Playing)
299   Вызывает UE::Private::PlaylistPlayer::SetInfinitePlayRange(Sequencer)
300   Вызывает Sequencer->SetPlaybackStatus(EMovieScenePlayerStatus::Playing)
303   Вызывает Tick(0.0)
```

<a id="sym-904846"></a>

## USequencerPlaylistPlayer::PlayAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 307 · function

```
bool USequencerPlaylistPlayer::PlayAll(ESequencerPlaylistPlaybackDirection Direction)
```

AST · строки 307–350

```
311 Если (!ensure(Playlist) || !Playlist->Items.Num())
313   Возвращает false
316 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
318 Объявляет — FScopedTransaction Transaction(LOCTEXT("PlayAllTransaction", "Begin playback of all Playlist items"));
320 Вызывает EnterUnboundedPlayIfNotRecording()
322 Объявляет — bool bAnyChange = false;
324 Перебор — for (USequencerPlaylistItem* Item : Playlist->Items)
326   Если (Item->bMute)
328     Переходит к следующей итерации — continue;
331   Объявляет — TSharedPtr<ISequencerPlaylistItemPlayer> Player = GetCheckedItemPlayer(Item);
332   Объявляет — const FSequencerPlaylistPlaybackState ItemState = Player->GetPlaybackState(Item);
334   Если (ItemState.bIsPaused)
336     Обновляет bAnyChange операцией |= с Player->TogglePause(Item)
338   Иначе
340     Обновляет bAnyChange операцией |= с Player->Play(Item, Direction)
344 Если (bAnyChange)
346   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
349 Возвращает bAnyChange
```

<a id="sym-904847"></a>

## USequencerPlaylistPlayer::PauseAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 353 · function

```
bool USequencerPlaylistPlayer::PauseAll()
```

AST · строки 353–395

```
355 Если (!ensure(Playlist) || !Playlist->Items.Num())
357   Возвращает false
360 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
361 Объявляет — UTakeRecorder* Recorder = UTakeRecorder::GetActiveRecorder();
363 Объявляет — const bool bPlaying = Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing;
364 Объявляет — const bool bRecording = Recorder && Recorder->GetState() != ETakeRecorderState::Stopped;
366 Объявляет — bool bAnyChange = false;
368 Объявляет — FScopedTransaction Transaction(LOCTEXT("PauseAllTransaction", "Pause playback of all Playlist items"));
372 Перебор — for (USequencerPlaylistItem* Item : Playlist->Items)
374   Объявляет — TSharedPtr<ISequencerPlaylistItemPlayer> Player = GetCheckedItemPlayer(Item);
375   Объявляет — const FSequencerPlaylistPlaybackState ItemState = Player->GetPlaybackState(Item);
376   Если (bPlaying || bRecording)
378     Если (ItemState.bIsPlaying && !ItemState.bIsPaused)
380       Обновляет bAnyChange операцией |= с Player->TogglePause(Item)
383   Иначе
383     Если (!ItemState.bIsPaused)
385       Обновляет bAnyChange операцией |= с Player->AddHold(Item)
389 Если (bAnyChange)
391   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
394 Возвращает bAnyChange
```

<a id="sym-904848"></a>

## USequencerPlaylistPlayer::StopAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 398 · function

```
bool USequencerPlaylistPlayer::StopAll()
```

AST · строки 398–430

```
400 Если (!ensure(Playlist) || !Playlist->Items.Num())
402   Возвращает false
405 Объявляет — bool bAnyChange = false;
407 Объявляет — FScopedTransaction Transaction(LOCTEXT("StopAllTransaction", "Stop playback of all Playlist items"));
408 Перебор — for (USequencerPlaylistItem* Item : Playlist->Items)
410   Обновляет bAnyChange операцией |= с GetCheckedItemPlayer(Item)->Stop(Item)
413 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
415 Объявляет — UTakeRecorder* Recorder = UTakeRecorder::GetActiveRecorder();
416 Объявляет — const bool bInRecorder = Recorder && Recorder->GetState() != ETakeRecorderState::Stopped;
417 Если (!bInRecorder && Sequencer->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing)
419   Вызывает UE::Private::PlaylistPlayer::StopPlaybackAndAdjustTime(Sequencer)
422 Если (bAnyChange)
424   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
427 Записывает в PlaylistTicker значение {}
429 Возвращает bAnyChange
```

<a id="sym-904849"></a>

## USequencerPlaylistPlayer::ResetAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 433 · function

```
bool USequencerPlaylistPlayer::ResetAll()
```

AST · строки 433–464

```
435 Если (!ensure(Playlist) || !Playlist->Items.Num())
437   Возвращает false
440 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
442 Объявляет — bool bAnyChange = false;
444 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetAllTransaction", "Reset playback of all Playlist items"));
445 Перебор — for (USequencerPlaylistItem* Item : Playlist->Items)
447   Если (Item->bMute)
450     Обновляет bAnyChange операцией |= с GetCheckedItemPlayer(Item)->Stop(Item)
452   Иначе
454     Обновляет bAnyChange операцией |= с GetCheckedItemPlayer(Item)->Reset(Item)
458 Если (bAnyChange)
460   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::RefreshAllImmediately)
463 Возвращает bAnyChange
```

<a id="sym-904850"></a>

## USequencerPlaylistPlayer::GetOrCreateSequencer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 467 · function

```
TSharedPtr<ISequencer> USequencerPlaylistPlayer::GetOrCreateSequencer()
```

AST · строки 467–508

```
469 Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
471   Возвращает Sequencer
474 Объявляет — ULevelSequence* RootSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
475 Если (!RootSequence)
477   Объявляет — UTakePreset* Preset = UTakePreset::AllocateTransientPreset(GetDefault<UTakeRecorderUserSettings>()->LastOpenedPreset.Get());
479   Если (!Preset->GetLevelSequence())
481     Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateEmptyTake", "Create Empty Playlist Sequence"));
483     Вызывает Preset->Modify()
484     Вызывает Preset->CreateLevelSequence()
487   Записывает в RootSequence значение Preset->GetLevelSequence()
490 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(RootSequence)
491 Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(RootSequence, false);
492 Объявляет — ILevelSequenceEditorToolkit* LevelSequenceEditor = static_cast<ILevelSequenceEditorToolkit*>(AssetEditor);
494 Объявляет — TSharedPtr<ISequencer> Sequencer = LevelSequenceEditor ? LevelSequenceEditor->GetSequencer() : nullptr;
495 Если (!Sequencer)
497   Вызывает UE_LOGF(LogSequencerPlaylists, Error, "USequencerPlaylistPlayer::GetSequencer: Unable to open Sequencer for asset")
499 Иначе
501   Вызывает Sequencer->OnCloseEvent().AddWeakLambda(this, [this](TSharedRef<ISequencer>) { // Existing item players invalidated by their sequencer going away. ItemPlayersByType.Empty(); })
506 Записывает в WeakSequencer значение Sequencer
507 Возвращает Sequencer
```

<a id="sym-904851"></a>

## USequencerPlaylistPlayer::GetOrCreateSequencer::__anon915818960102

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 501 · function

```
USequencerPlaylistPlayer::GetOrCreateSequencer::__anon915818960102(TSharedRef<ISequencer>)
```

Лямбда AST · строки 501–504

```
501 Захват лямбды — [this]
503 Вызывает ItemPlayersByType.Empty()
```

<a id="sym-904852"></a>

## USequencerPlaylistPlayer::OnTakeRecorderInitialized

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 511 · function

```
void USequencerPlaylistPlayer::OnTakeRecorderInitialized(UTakeRecorder * InRecorder)
```

AST · строки 511–525

```
513 Если (InRecorder)
515   Если (UTakeRecorder* PrevRecorder = WeakRecorder.Get())
517     Вызывает PrevRecorder->OnRecordingStarted().RemoveAll(this)
518     Вызывает PrevRecorder->OnRecordingStopped().RemoveAll(this)
521   Вызывает InRecorder->OnRecordingStarted().AddUObject(this, &USequencerPlaylistPlayer::OnTakeRecorderStarted)
522   Вызывает InRecorder->OnRecordingStopped().AddUObject(this, &USequencerPlaylistPlayer::OnTakeRecorderStopped)
523   Записывает в WeakRecorder значение InRecorder
```

<a id="sym-904853"></a>

## USequencerPlaylistPlayer::OnTakeRecorderStarted

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 528 · function

```
void USequencerPlaylistPlayer::OnTakeRecorderStarted(UTakeRecorder * InRecorder)
```

AST · строки 528–547

```
530 Если (!ensure(Playlist))
532   Завершает вызов без значения
535 Если (TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer())
537   Объявляет — FScopedTransaction Transaction(LOCTEXT("TakeRecorderStartedTransaction", "Playlist - Take Recorder started"));
539   Перебор — for (USequencerPlaylistItem* Item : Playlist->Items)
541     Если (Item->bHoldAtFirstFrame && !Item->bMute)
543       Вызывает GetCheckedItemPlayer(Item)->AddHold(Item)
```

<a id="sym-904854"></a>

## USequencerPlaylistPlayer::OnTakeRecorderStopped

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 550 · function

```
void USequencerPlaylistPlayer::OnTakeRecorderStopped(UTakeRecorder * InRecorder)
```

AST · строки 550–575

```
552 Если (!ensure(Playlist))
554   Завершает вызов без значения
558 Если (TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer())
560   Объявляет — FScopedTransaction Transaction(LOCTEXT("TakeRecorderStoppedTransaction", "Playlist - Take Recorder stopped"));
561   Объявляет — bool bAnySequencesModified = false;
563   Перебор — for (USequencerPlaylistItem* Item : Playlist->Items)
565     Обновляет bAnySequencesModified операцией |= с GetCheckedItemPlayer(Item)->Stop(Item)
568   Если (!bAnySequencesModified)
572     Вызывает Transaction.Cancel()
```

<a id="sym-904855"></a>

## USequencerPlaylistPlayer::GetCheckedItemPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistPlayer.cpp, строка 578 · function

```
TSharedPtr<ISequencerPlaylistItemPlayer> USequencerPlaylistPlayer::GetCheckedItemPlayer(USequencerPlaylistItem * Item)
```

AST · строки 578–597

```
580 Вызывает check(Item)
582 Объявляет — TSubclassOf<USequencerPlaylistItem> ItemClass = Item->GetClass();
583 Если (TSharedRef<ISequencerPlaylistItemPlayer>* ExistingPlayer = ItemPlayersByType.Find(ItemClass))
585   Возвращает *ExistingPlayer
588 Объявляет — TSharedPtr<ISequencer> Sequencer = GetOrCreateSequencer();
589 Вызывает check(Sequencer.IsValid())
591 Объявляет — TSharedPtr<ISequencerPlaylistItemPlayer> NewPlayer = static_cast<FSequencerPlaylistsModule&>(FSequencerPlaylistsModule::Get()).CreateItemPlayerForClass(ItemClass, Sequencer.ToSharedRef());
593 Вызывает check(NewPlayer)
595 Вызывает ItemPlayersByType.Add(ItemClass, NewPlayer.ToSharedRef())
596 Возвращает NewPlayer
```

<a id="sym-904856"></a>

## FSequencerPlaylistsCommands::RegisterCommands

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsCommands.cpp, строка 8 · function

```
void FSequencerPlaylistsCommands::RegisterCommands()
```

AST · строки 8–11

```
10 Вызывает UI_COMMAND(OpenPluginWindow, "Sequencer Playlists", "Bring up Sequencer Playlists window", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-904857"></a>

## FSequencerPlaylistsCommands::FSequencerPlaylistsCommands

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsCommands.h, строка 12 · function

```
FSequencerPlaylistsCommands::FSequencerPlaylistsCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands<FSequencerPlaylistsCommands>(TEXT("SequencerPlaylists"), NSLOCTEXT("Contexts", "SequencerPlaylists", "Sequencer Playlists Plugin"), NAME_None, FSequencerPlaylistsStyle::GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-904858"></a>

## FSequencerPlaylistsCommands::RegisterCommands

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsCommands.h, строка 18 · prototype

```
void FSequencerPlaylistsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0905.md#sym-904856)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-904859"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 25 · function

```
DEFINE_LOG_CATEGORY(LogSequencerPlaylists)
```

Границы Ctags · строки 25–81

```
35 Вызывает RegisterItemPlayer(USequencerPlaylistItem_Sequence::StaticClass(), FSequencerPlaylistItemPlayerFactory::CreateLambda( [](TSharedRef<ISequencer> Sequencer) { return MakeShared<FSequencerPlaylistItemPlayer_Sequence>(Sequencer); } ))
42 Вызывает FSequencerPlaylistsStyle::Initialize()
43 Вызывает FSequencerPlaylistsStyle::ReloadTextures()
45 Вызывает FSequencerPlaylistsCommands::Register()
47 Записывает в PluginCommands значение MakeShared<FUICommandList>()
49 Вызывает PluginCommands->MapAction( FSequencerPlaylistsCommands::Get().OpenPluginWindow, FExecuteAction::CreateRaw(this, &FSequencerPlaylistsModule::PluginButtonClicked), FCanExecuteAction())
54 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FSequencerPlaylistsModule::RegisterMenus))
56 Объявляет — const FText TabSpawnerDisplayName = LOCTEXT("TabSpawnerDisplayName", "Playlists");
57 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MainTabType, FOnSpawnTab::CreateRaw(this, &FSequencerPlaylistsModule::OnSpawnPluginTab)) .SetDisplayName(TabSpawnerDisplayName) .SetTooltipText(LOCTEXT("TabSpawnerTooltipText", "Open the Sequencer Playlists tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory()) .SetIcon(FSlateIcon(FSequencerPlaylistsStyle::GetStyleSetName(), "SequencerPlaylists.TabIcon"))
64 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(AssetEditorTabType, FOnSpawnTab::CreateRaw(this, &FSequencerPlaylistsModule::OnSpawnPluginTab)) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetDisplayName(TabSpawnerDisplayName) .SetIcon(FSlateIcon(FSequencerPlaylistsStyle::GetStyleSetName(), "SequencerPlaylists.TabIcon")) .SetReuseTabMethod(FOnFindTabToReuse::CreateLambda([] (const FTabId&) { return nullptr; } ))
74 Объявляет — const FVector2D DefaultPlaylistSize(800.0, 600.0);
75 Вызывает FTabManager::RegisterDefaultTabWindowSize(MainTabType, DefaultPlaylistSize)
76 Вызывает FTabManager::RegisterDefaultTabWindowSize(AssetEditorTabType, DefaultPlaylistSize)
78 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
79 Записывает в AssetTypeActions значение MakeShared<FAssetTypeActions_SequencerPlaylist>()
80 Вызывает AssetTools.RegisterAssetTypeActions(AssetTypeActions.ToSharedRef())
```

<a id="sym-904860"></a>

## DEFINE_LOG_CATEGORY::__anon3d92ece20102

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 37 · function

```
DEFINE_LOG_CATEGORY::__anon3d92ece20102(TSharedRef<ISequencer> Sequencer)
```

Лямбда AST · строки 37–39

```
37 Захват лямбды — []
38 Возвращает MakeShared<FSequencerPlaylistItemPlayer_Sequence>(Sequencer)
```

<a id="sym-904861"></a>

## DEFINE_LOG_CATEGORY::__anon3d92ece20202

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 69 · function

```
DEFINE_LOG_CATEGORY::__anon3d92ece20202(const FTabId&)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает nullptr
```

<a id="sym-904862"></a>

## FSequencerPlaylistsModule::ShutdownModule

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 84 · function

```
void FSequencerPlaylistsModule::ShutdownModule()
```

AST · строки 84–108

```
89 Вызывает UToolMenus::UnRegisterStartupCallback(this)
91 Вызывает UToolMenus::UnregisterOwner(this)
93 Вызывает FSequencerPlaylistsStyle::Shutdown()
95 Вызывает FSequencerPlaylistsCommands::Unregister()
97 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MainTabType)
98 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(AssetEditorTabType)
100 Вызывает FTabManager::UnregisterDefaultTabWindowSize(MainTabType)
101 Вызывает FTabManager::UnregisterDefaultTabWindowSize(AssetEditorTabType)
103 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetTools")))
105   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
106   Вызывает AssetTools.UnregisterAssetTypeActions(AssetTypeActions.ToSharedRef())
```

<a id="sym-904863"></a>

## FSequencerPlaylistsModule::RegisterItemPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 111 · function

```
bool FSequencerPlaylistsModule::RegisterItemPlayer(TSubclassOf<USequencerPlaylistItem> ItemClass,FSequencerPlaylistItemPlayerFactory PlayerFactory)
```

AST · строки 111–120

```
113 Если (ItemPlayerFactories.Contains(ItemClass))
115   Возвращает false
118 Вызывает ItemPlayerFactories.Add(ItemClass, PlayerFactory)
119 Возвращает true
```

<a id="sym-904864"></a>

## FSequencerPlaylistsModule::CreateItemPlayerForClass

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 123 · function

```
TSharedPtr<ISequencerPlaylistItemPlayer> FSequencerPlaylistsModule::CreateItemPlayerForClass(TSubclassOf<USequencerPlaylistItem> ItemClass,TSharedRef<ISequencer> Sequencer)
```

AST · строки 123–131

```
125 Если (FSequencerPlaylistItemPlayerFactory* Factory = ItemPlayerFactories.Find(ItemClass))
127   Возвращает Factory->Execute(Sequencer)
130 Возвращает nullptr
```

<a id="sym-904865"></a>

## FSequencerPlaylistsModule::OnSpawnPluginTab

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 134 · function

```
TSharedRef<SDockTab> FSequencerPlaylistsModule::OnSpawnPluginTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 134–161

```
136 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
139 Объявляет — TSharedRef<SSequencerPlaylistPanel> Panel = SNew(SSequencerPlaylistPanel, DockTab);
141 Объявляет — USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>();
142 Объявляет — USequencerPlaylistPlayer* Player = Subsystem->CreatePlayerForEditor(Panel);
143 Вызывает Panel->SetPlayer(Player)
145 Вызывает DockTab->SetContent(Panel)
146 Вызывает DockTab->SetLabel(TAttribute<FText>::CreateLambda( [ WeakPanel = TWeakPtr<SSequencerPlaylistPanel>(Panel) ]() -> FText { if (TSharedPtr<SSequencerPlaylistPanel> Panel = WeakPanel.Pin()) { return FText::AsCultureInvariant(Panel->GetDisplayTitle()); } return FText::GetEmpty(); } ))
160 Возвращает DockTab
```

<a id="sym-904866"></a>

## FSequencerPlaylistsModule::OnSpawnPluginTab::__anon3d92ece20302

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 150 · function

```
FText FSequencerPlaylistsModule::OnSpawnPluginTab::__anon3d92ece20302()
```

Лямбда AST · строки 150–157

```
147 Захват лямбды — [ WeakPanel = TWeakPtr<SSequencerPlaylistPanel>(Panel) ]
151 Если (TSharedPtr<SSequencerPlaylistPanel> Panel = WeakPanel.Pin())
153   Возвращает FText::AsCultureInvariant(Panel->GetDisplayTitle())
156 Возвращает FText::GetEmpty()
```

<a id="sym-904867"></a>

## FSequencerPlaylistsModule::SpawnEditorForPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 164 · function

```
TSharedRef<SDockTab> FSequencerPlaylistsModule::SpawnEditorForPlaylist(USequencerPlaylist * Playlist)
```

AST · строки 164–176

```
167 Объявляет — FTabId TabId = FTabId(AssetEditorTabType, ETabIdFlags::None);
169 Объявляет — TSharedPtr<SDockTab> PlaylistTab = FGlobalTabmanager::Get()->TryInvokeTab(TabId);
170 Вызывает check(PlaylistTab)
172 Объявляет — TSharedRef<SSequencerPlaylistPanel> Panel = StaticCastSharedRef<SSequencerPlaylistPanel>(PlaylistTab->GetContent());
173 Вызывает Panel->LoadPlaylist(Playlist)
175 Возвращает PlaylistTab.ToSharedRef()
```

<a id="sym-904868"></a>

## FSequencerPlaylistsModule::PluginButtonClicked

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 179 · function

```
void FSequencerPlaylistsModule::PluginButtonClicked()
```

AST · строки 179–182

```
181 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MainTabType)
```

<a id="sym-904869"></a>

## FSequencerPlaylistsModule::RegisterMenus

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.cpp, строка 185 · function

```
void FSequencerPlaylistsModule::RegisterMenus()
```

AST · строки 185–200

```
188 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
191 Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar");
193 Объявляет — FToolMenuSection& Section = ToolbarMenu->FindOrAddSection("Settings");
195 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(FSequencerPlaylistsCommands::Get().OpenPluginWindow));
196 Вызывает Entry.SetCommandList(PluginCommands)
```

<a id="sym-904870"></a>

## FSequencerPlaylistsModule::StartupModule

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 22 · prototype

```
void FSequencerPlaylistsModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-904871"></a>

## FSequencerPlaylistsModule::ShutdownModule

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 23 · prototype

```
void FSequencerPlaylistsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0905.md#sym-904862)

<a id="sym-904872"></a>

## FSequencerPlaylistsModule::RegisterItemPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 27 · prototype

```
bool FSequencerPlaylistsModule::RegisterItemPlayer(TSubclassOf<USequencerPlaylistItem> ItemClass,FSequencerPlaylistItemPlayerFactory PlayerFactory)
```

[Разбор связанной реализации](symbols-0905.md#sym-904863)

Комментарий исходника

```
~ Begin ISequencerPlaylistsModule
```

<a id="sym-904873"></a>

## FSequencerPlaylistsModule::CreateItemPlayerForClass

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 30 · prototype

```
TSharedPtr<ISequencerPlaylistItemPlayer> FSequencerPlaylistsModule::CreateItemPlayerForClass(TSubclassOf<USequencerPlaylistItem> ItemClass,TSharedRef<ISequencer> Sequencer)
```

[Разбор связанной реализации](symbols-0905.md#sym-904864)

<a id="sym-904874"></a>

## FSequencerPlaylistsModule::GetCommandList

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 32 · function

```
TSharedPtr<FUICommandList> FSequencerPlaylistsModule::GetCommandList()
```

AST · строки 32–32

```
32 Возвращает PluginCommands
```

<a id="sym-904875"></a>

## FSequencerPlaylistsModule::SpawnEditorForPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 34 · prototype

```
TSharedRef<SDockTab> FSequencerPlaylistsModule::SpawnEditorForPlaylist(USequencerPlaylist * Playlist)
```

[Разбор связанной реализации](symbols-0905.md#sym-904867)

<a id="sym-904876"></a>

## FSequencerPlaylistsModule::PluginButtonClicked

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 38 · prototype

```
void FSequencerPlaylistsModule::PluginButtonClicked()
```

[Разбор связанной реализации](symbols-0905.md#sym-904868)

Комментарий исходника

```
This function will be bound to Command (by default it will bring up plugin window)
```

<a id="sym-904877"></a>

## FSequencerPlaylistsModule::RegisterMenus

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 40 · prototype

```
void FSequencerPlaylistsModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0905.md#sym-904869)

<a id="sym-904878"></a>

## FSequencerPlaylistsModule::OnSpawnPluginTab

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsModule.h, строка 42 · prototype

```
TSharedRef<SDockTab> FSequencerPlaylistsModule::OnSpawnPluginTab(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0905.md#sym-904865)

<a id="sym-904879"></a>

## FSequencerPlaylistsStyle::Initialize

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.cpp, строка 28 · function

```
void FSequencerPlaylistsStyle::Initialize()
```

AST · строки 28–35

```
30 Если (!StyleInstance.IsValid())
32   Записывает в StyleInstance значение Create()
33   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-904880"></a>

## FSequencerPlaylistsStyle::Shutdown

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.cpp, строка 37 · function

```
void FSequencerPlaylistsStyle::Shutdown()
```

AST · строки 37–42

```
39 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
40 Вызывает ensure(StyleInstance.IsUnique())
41 Вызывает StyleInstance.Reset()
```

<a id="sym-904881"></a>

## FSequencerPlaylistsStyle::GetStyleSetName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.cpp, строка 44 · function

```
FName FSequencerPlaylistsStyle::GetStyleSetName()
```

AST · строки 44–48

```
46 Объявляет — static FName StyleSetName(TEXT("SequencerPlaylistsStyle"));
47 Возвращает StyleSetName
```

<a id="sym-904882"></a>

## FSequencerPlaylistsStyle::MakeColorVariation

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.cpp, строка 50 · function

```
FLinearColor FSequencerPlaylistsStyle::MakeColorVariation(FLinearColor InColor,EColorVariation Variation)
```

AST · строки 50–61

```
52 Объявляет — const FLinearColor HsvColor = InColor.LinearRGBToHSV();
53 Выбор ветви — switch (Variation)
55   Ветка EColorVariation::Desaturated
55     Возвращает FLinearColor(HsvColor.R, HsvColor.G * .5, HsvColor.B, HsvColor.A).HSVToLinearRGB()
56   Ветка EColorVariation::Dimmed
56     Возвращает FLinearColor(HsvColor.R, HsvColor.G, HsvColor.B * .5, HsvColor.A).HSVToLinearRGB()
57   Ветка default
57     Вызывает checkNoEntry()
60 Возвращает InColor
```

<a id="sym-904883"></a>

## FSequencerPlaylistsStyle::Create

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.cpp, строка 63 · function

```
TSharedRef<FSlateStyleSet> FSequencerPlaylistsStyle::Create()
```

AST с фрагментами · строки 63–296

```
65 Объявляет — static const FVector2D Icon12x12(12.0f, 12.0f);
66 Объявляет — static const FVector2D Icon16x16(16.0f, 16.0f);
67 Объявляет — static const FVector2D Icon20x20(20.0f, 20.0f);
68 Объявляет — static const FVector2D Icon24x24(24.0f, 24.0f);
70 Объявляет — const FString PluginContentRoot = IPluginManager::Get().FindPlugin("SequencerPlaylists")->GetBaseDir() / TEXT("Resources");
71 Объявляет — const FString EngineSlateDir = FPaths::EngineContentDir() / TEXT("Slate");
72 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Slate");
74 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShareable(new FSlateStyleSet("SequencerPlaylistsStyle"));
75 Вызывает Style->SetContentRoot(PluginContentRoot)
77 Вызывает Style->Set("SequencerPlaylists.TabIcon", new IMAGE_BRUSH_SVG("Playlist", Icon16x16))
78 Вызывает Style->Set("SequencerPlaylists.Panel.Background", new FSlateColorBrush(FStyleColors::Panel))
80 Объявляет — FLinearColor DimColor(FSlateColor(EStyleColor::Background).GetSpecifiedColor());
81 Записывает в DimColor.A значение 0.5f
82 Вызывает Style->Set("SequencerPlaylists.Item.Dim", new FSlateColorBrush(DimColor))
84 Вызывает Style->Set("SequencerPlaylists.NewPlaylist", new IMAGE_BRUSH_SVG("PlaylistNew", Icon20x20))
86 Вызывает Style->Set("SequencerPlaylists.OpenPlaylist", new IMAGE_BRUSH_SVG("PlaylistLoad", Icon20x20))
88 Вызывает Style->Set("SequencerPlaylists.PlayMode", new IMAGE_BRUSH_SVG("PlaybackAuto", Icon20x20))
90 Вызывает Style->Set("SequencerPlaylists.HoldFrame", new IMAGE_BRUSH_SVG("HoldFrame", Icon16x16))
92 Вызывает Style->Set("SequencerPlaylists.Loop.Disabled", new IMAGE_BRUSH_SVG("LoopNot", Icon16x16))
93 Вызывает Style->Set("SequencerPlaylists.Loop.Finite", new IMAGE_BRUSH_SVG("LoopNumber", Icon16x16))
96 Вызывает Style->Set("SequencerPlaylists.Pause", new IMAGE_BRUSH_SVG("Pause", Icon20x20))
97 Вызывает Style->Set("SequencerPlaylists.Pause.Small", new IMAGE_BRUSH_SVG("Pause", Icon16x16))
98 Вызывает Style->Set("SequencerPlaylists.PlayReverse", new IMAGE_BRUSH_SVG("PlayReverse", Icon20x20))
99 Вызывает Style->Set("SequencerPlaylists.PlayReverse.Small", new IMAGE_BRUSH_SVG("PlayReverse", Icon16x16))
103 Объявляет — const FToolBarStyle& SlimToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
104 Объявляет — FToolBarStyle MainToolbarStyle = FToolBarStyle(SlimToolbarStyle) .SetIconSize(Icon20x20) .SetComboButtonPadding(FMargin(2.0f, 0.0f));
108 Объявляет — FButtonStyle MainToolbarButtonStyle = FButtonStyle(SlimToolbarStyle.ButtonStyle) .SetNormalPadding(FMargin(4.f, 4.f, 4.f, 4.f)) .SetPressedPadding(FMargin(4.f, 5.f, 4.f, 3.f));
111 Вызывает MainToolbarStyle.SetButtonStyle(MainToolbarButtonStyle)
113 Объявляет — FComboButtonStyle MainToolbarComboButtonStyle = FComboButtonStyle(SlimToolbarStyle.ComboButtonStyle) .SetDownArrowPadding(FMargin(1.f, 0.f, 0.f, 0.f)) .SetButtonStyle(MainToolbarButtonStyle);
116 Вызывает MainToolbarStyle.SetComboButtonStyle(MainToolbarComboButtonStyle)
120 Вызывает Style->SetContentRoot(EngineSlateDir)
121 Операция — ON_SCOPE_EXIT{ Style->SetContentRoot(PluginContentRoot); }
123 Объявляет — FComboButtonStyle MainToolbarSettingsComboButtonStyle = FComboButtonStyle(SlimToolbarStyle.SettingsComboButton) .SetDownArrowImage(IMAGE_BRUSH_SVG("Starship/Common/ellipsis-vertical-narrow", FVector2D(4, 16)));
125 Вызывает MainToolbarStyle.SetSettingsComboButtonStyle(MainToolbarSettingsComboButtonStyle)
128 Объявляет — FCheckBoxStyle MainToolbarToggleButtonStyle = FCheckBoxStyle(SlimToolbarStyle.ToggleButton) .SetPadding(FMargin(4.f, 4.f, 4.f, 4.f));
130 Вызывает MainToolbarStyle.SetToggleButtonStyle(MainToolbarToggleButtonStyle)
132 Вызывает Style->Set("SequencerPlaylists.MainToolbar", MainToolbarStyle)
135 Объявляет — const FLinearColor PlayColor = FStyleColors::AccentGreen.GetSpecifiedColor();
136 Объявляет — const FLinearColor StopColor = FStyleColors::AccentRed.GetSpecifiedColor();
137 Объявляет — const FLinearColor PauseResetColor = FStyleColors::AccentBlue.GetSpecifiedColor();
138 Объявляет — const FLinearColor PlayPressedColor = MakeColorVariation(PlayColor, EColorVariation::Dimmed);
139 Объявляет — const FLinearColor StopPressedColor = MakeColorVariation(StopColor, EColorVariation::Dimmed);
140 Объявляет — const FLinearColor PauseResetPressedColor = MakeColorVariation(PauseResetColor, EColorVariation::Dimmed);
142 Объявляет — const float CornerRadius = 4.0f;
143 Объявляет — const FVector4 AllCorners(CornerRadius, CornerRadius, CornerRadius, CornerRadius);
144 Объявляет — const FVector4 LeftCorners(CornerRadius, 0.0f, 0.0f, CornerRadius);
145 Объявляет — const FVector4 MiddleCorners(0.0f, 0.0f, 0.0f, 0.0f);
146 Объявляет — const FVector4 RightCorners(0.0f, CornerRadius, CornerRadius, 0.0f);
150 Объявляет — const FTableRowStyle& NormalTableRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
151 Объявляет — FTableRowStyle PlaylistItemRowStyle = FTableRowStyle(NormalTableRowStyle) .SetEvenRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundBrush(FSlateNoResource()) .SetEvenRowBackgroundHoveredBrush(FSlateNoResource()) .SetOddRowBackgroundHoveredBrush(FSlateNoResource());
156 Вызывает Style->Set("SequencerPlaylists.ItemRow", PlaylistItemRowStyle)
158 Вызывает Style->Set("SequencerPlaylists.ItemRow.BackgroundOuter", new FSlateColorBrush(FStyleColors::Recessed))
159 Вызывает Style->Set("SequencerPlaylists.ItemRow.BackgroundInner", new FSlateRoundedBoxBrush(FStyleColors::Panel, AllCorners))
163 Объявляет — const FSlateRoundedBoxBrush LeftBrush(FStyleColors::Dropdown, LeftCorners);
164 Объявляет — const FSlateRoundedBoxBrush MiddleBrush(FStyleColors::Dropdown, MiddleCorners);
165 Объявляет — const FSlateRoundedBoxBrush RightBrush(FStyleColors::Dropdown, RightCorners);
167 Объявляет — FButtonStyle TransportButtonStyle = FButtonStyle() .SetNormalForeground(FStyleColors::Foreground) .SetDisabledForeground(FStyleColors::Foreground);
171 Объявляет — const FButtonStyle LeftTransportButton = FButtonStyle(TransportButtonStyle) .SetNormal(LeftBrush) .SetHovered(LeftBrush) .SetPressed(LeftBrush) .SetDisabled(LeftBrush) .SetNormalPadding(FMargin(8.f, 4.f, 6.f, 4.f)) .SetPressedPadding(FMargin(8.f, 4.f, 6.f, 4.f));
179 Объявляет — const FButtonStyle MiddleTransportButton = FButtonStyle(TransportButtonStyle) .SetNormal(MiddleBrush) .SetHovered(MiddleBrush) .SetPressed(MiddleBrush) .SetDisabled(MiddleBrush) .SetNormalPadding(FMargin(6.f, 4.f, 6.f, 4.f)) .SetPressedPadding(FMargin(6.f, 4.f, 6.f, 4.f));
187 Объявляет — const FButtonStyle RightTransportButton = FButtonStyle(TransportButtonStyle) .SetNormal(RightBrush) .SetHovered(RightBrush) .SetPressed(RightBrush) .SetDisabled(RightBrush) .SetNormalPadding(FMargin(6.f, 4.f, 8.f, 4.f)) .SetPressedPadding(FMargin(6.f, 4.f, 8.f, 4.f));
195 Объявляет — const FButtonStyle PlayReverseTransportButton = FButtonStyle(LeftTransportButton) .SetHoveredForeground(PlayColor) .SetPressedForeground(PlayPressedColor);
199 Объявляет — const FButtonStyle PauseTransportButton = FButtonStyle(MiddleTransportButton) .SetHoveredForeground(PauseResetColor) .SetPressedForeground(PauseResetPressedColor);
203 Объявляет — const FButtonStyle PlayTransportButton = FButtonStyle(MiddleTransportButton) .SetHoveredForeground(PlayColor) .SetPressedForeground(PlayPressedColor);
207 Объявляет — const FButtonStyle StopTransportButton = FButtonStyle(MiddleTransportButton) .SetHoveredForeground(StopColor) .SetPressedForeground(StopPressedColor);
211 Объявляет — const FButtonStyle ResetTransportButton = FButtonStyle(RightTransportButton) .SetHoveredForeground(PauseResetColor) .SetPressedForeground(PauseResetPressedColor);
215 Вызывает Style->Set("SequencerPlaylists.TransportButton.PlayReverse", PlayReverseTransportButton)
216 Вызывает Style->Set("SequencerPlaylists.TransportButton.Pause", PauseTransportButton)
217 Вызывает Style->Set("SequencerPlaylists.TransportButton.Play", PlayTransportButton)
218 Вызывает Style->Set("SequencerPlaylists.TransportButton.Stop", StopTransportButton)
219 Вызывает Style->Set("SequencerPlaylists.TransportButton.Reset", ResetTransportButton)
221 Объявляет — const FButtonStyle HoverTransportButtonStyle = FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetNormalForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(0, 0, 0, 0)) .SetPressedPadding(FMargin(0, 0, 0, 0));
229 Объявляет — const FButtonStyle PlayHoverTransportButton = FButtonStyle(HoverTransportButtonStyle) .SetHoveredForeground(PlayColor) .SetPressedForeground(PlayPressedColor);
233 Объявляет — const FButtonStyle PauseHoverTransportButton = FButtonStyle(HoverTransportButtonStyle) .SetHoveredForeground(PauseResetColor) .SetPressedForeground(PauseResetPressedColor);
237 Объявляет — const FButtonStyle StopHoverTransportButton = FButtonStyle(HoverTransportButtonStyle) .SetHoveredForeground(StopColor) .SetPressedForeground(StopPressedColor);
241 Объявляет — const FButtonStyle ResetHoverTransportButton = FButtonStyle(HoverTransportButtonStyle) .SetHoveredForeground(PauseResetColor) .SetPressedForeground(PauseResetPressedColor);
245 Объявляет — const FButtonStyle PlayReverseHoverTransportButton = FButtonStyle(HoverTransportButtonStyle) .SetHoveredForeground(PlayColor) .SetPressedForeground(PlayPressedColor);
249 Вызывает Style->Set("SequencerPlaylists.HoverTransport.Play", PlayHoverTransportButton)
250 Вызывает Style->Set("SequencerPlaylists.HoverTransport.Pause", PauseHoverTransportButton)
251 Вызывает Style->Set("SequencerPlaylists.HoverTransport.Stop", StopHoverTransportButton)
252 Вызывает Style->Set("SequencerPlaylists.HoverTransport.Reset", ResetHoverTransportButton)
253 Вызывает Style->Set("SequencerPlaylists.HoverTransport.PlayReverse", PlayReverseHoverTransportButton)
255 Объявляет — FEditableTextBoxStyle EditableTextStyle = FEditableTextBoxStyle() .SetTextStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .SetBackgroundImageNormal(FSlateNoResource()) .SetBackgroundImageHovered(FSlateNoResource()) .SetBackgroundImageFocused(FSlateNoResource()) .SetBackgroundImageReadOnly(FSlateNoResource()) .SetBackgroundColor(FLinearColor::Transparent) .SetForegroundColor(FSlateColor::UseForeground());
265 Вызывает Style->Set("SequencerPlaylists.EditableTextBox", EditableTextStyle)
266 Вызывает Style->Set("SequencerPlaylists.TitleFont", FCoreStyle::GetDefaultFontStyle("Regular", 13))
267 Вызывает Style->Set("SequencerPlaylists.DescriptionFont", FCoreStyle::GetDefaultFontStyle("Regular", 8))
271 Операция — ON_SCOPE_EXIT{ Style->SetContentRoot(PluginContentRoot); }
275 Вызывает Style->SetContentRoot(EngineSlateDir)
276 Вызывает Style->Set("SequencerPlaylists.Ellipsis", new IMAGE_BRUSH_SVG("Starship/Common/ellipsis-vertical-narrow", FVector2D(6, 24)))
281 Вызывает Style->SetContentRoot(EngineEditorSlateDir)
282 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
284 Вызывает Style->Set("SequencerPlaylists.SavePlaylist", new IMAGE_BRUSH_SVG("Starship/Common/SaveCurrent", Icon20x20))
286 Вызывает Style->Set("SequencerPlaylists.Play", new IMAGE_BRUSH_SVG("Starship/Common/play", Icon20x20))
287 Вызывает Style->Set("SequencerPlaylists.Play.Small", new IMAGE_BRUSH_SVG("Starship/Common/play", Icon16x16))
288 Вызывает Style->Set("SequencerPlaylists.Stop", new IMAGE_BRUSH_SVG("Starship/Common/stop", Icon20x20))
289 Вызывает Style->Set("SequencerPlaylists.Stop.Small", new IMAGE_BRUSH_SVG("Starship/Common/stop", Icon16x16))
290 Вызывает Style->Set("SequencerPlaylists.Reset", new IMAGE_BRUSH_SVG("Starship/Common/Reset", Icon20x20))
291 Вызывает Style->Set("SequencerPlaylists.Reset.Small", new IMAGE_BRUSH_SVG("Starship/Common/Reset", Icon16x16))
295 Возвращает Style
```

<a id="sym-904884"></a>

## FSequencerPlaylistsStyle::ReloadTextures

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.cpp, строка 298 · function

```
void FSequencerPlaylistsStyle::ReloadTextures()
```

AST · строки 298–304

```
300 Если (FSlateApplication::IsInitialized())
302   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-904885"></a>

## FSequencerPlaylistsStyle::Get

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.cpp, строка 306 · function

```
const ISlateStyle & FSequencerPlaylistsStyle::Get()
```

Границы Ctags · строки 306–309

```
308 Возвращает *StyleInstance
```

<a id="sym-904886"></a>

## FSequencerPlaylistsStyle::Initialize

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.h, строка 13 · prototype

```
void FSequencerPlaylistsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0905.md#sym-904879)

<a id="sym-904887"></a>

## FSequencerPlaylistsStyle::Shutdown

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.h, строка 14 · prototype

```
void FSequencerPlaylistsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0905.md#sym-904880)

<a id="sym-904888"></a>

## FSequencerPlaylistsStyle::ReloadTextures

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.h, строка 17 · prototype

```
void FSequencerPlaylistsStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0905.md#sym-904884)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-904889"></a>

## FSequencerPlaylistsStyle::Get

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.h, строка 20 · prototype

```
const ISlateStyle & FSequencerPlaylistsStyle::Get()
```

[Разбор связанной реализации](symbols-0905.md#sym-904885)

Комментарий исходника

```
@return The Slate style set
```

<a id="sym-904890"></a>

## FSequencerPlaylistsStyle::GetStyleSetName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.h, строка 22 · prototype

```
FName FSequencerPlaylistsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0905.md#sym-904881)

<a id="sym-904891"></a>

## FSequencerPlaylistsStyle::MakeColorVariation

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.h, строка 31 · prototype

```
FLinearColor FSequencerPlaylistsStyle::MakeColorVariation(FLinearColor InColor,EColorVariation Variation)
```

[Разбор связанной реализации](symbols-0905.md#sym-904882)

<a id="sym-904892"></a>

## FSequencerPlaylistsStyle::Create

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsStyle.h, строка 33 · prototype

```
TSharedRef<class FSlateStyleSet> FSequencerPlaylistsStyle::Create()
```

[Разбор связанной реализации](symbols-0905.md#sym-904883)

<a id="sym-904893"></a>

## USequencerPlaylistsSubsystem::Initialize

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 21 · function

```
void USequencerPlaylistsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 21–36

```
23 Вызывает Super::Initialize(Collection)
25 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
27   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
28   Вызывает ConcertClient->OnSessionStartup().AddUObject(this, &USequencerPlaylistsSubsystem::OnConcertSessionStartup)
29   Вызывает ConcertClient->OnSessionShutdown().AddUObject(this, &USequencerPlaylistsSubsystem::OnConcertSessionShutdown)
31   Если (TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
33     Вызывает OnConcertSessionStartup(ConcertClientSession.ToSharedRef())
```

<a id="sym-904894"></a>

## USequencerPlaylistsSubsystem::Deinitialize

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 39 · function

```
void USequencerPlaylistsSubsystem::Deinitialize()
```

AST · строки 39–46

```
41 Вызывает Super::Deinitialize()
43 Вызывает ensureMsgf(EditorPlaylists.Num() == 0, TEXT("USequencerPlaylistsSubsystem::EditorPlaylists leak"))
44 Вызывает ensureMsgf(EditorPlayers.Num() == 0, TEXT("USequencerPlaylistsSubsystem::EditorPlayers leak"))
45 Вызывает ensureMsgf(EditorPackages.Num() == 0, TEXT("USequencerPlaylistsSubsystem::EditorPackages leak"))
```

<a id="sym-904895"></a>

## USequencerPlaylistsSubsystem::CreatePlayerForEditor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 49 · function

```
USequencerPlaylistPlayer * USequencerPlaylistsSubsystem::CreatePlayerForEditor(TSharedRef<SSequencerPlaylistPanel> Editor)
```

AST · строки 49–71

```
51 Объявляет — FSequencerPlaylistEditorHandle EditorHandle(&Editor.Get());
53 Объявляет — TObjectPtr<USequencerPlaylistPlayer>* ExistingPlayer = EditorPlayers.Find(EditorHandle);
54 Если (!ensure(ExistingPlayer == nullptr))
56   Возвращает *ExistingPlayer
59 Вызывает ensure(EditorPackages.Find(EditorHandle) == nullptr)
60 Вызывает ensure(EditorPlaylists.Find(EditorHandle) == nullptr)
62 Объявляет — USequencerPlaylist* NewPlaylist = CreateTransientPlaylistForEditor(Editor);
63 Вызывает EditorPlaylists.Add(EditorHandle, NewPlaylist)
64 Вызывает EditorPackages.Add(EditorHandle, NewPlaylist->GetPackage())
66 Объявляет — USequencerPlaylistPlayer* NewPlayer = NewObject<USequencerPlaylistPlayer>();
67 Вызывает EditorPlayers.Add(EditorHandle, NewPlayer)
68 Вызывает NewPlayer->SetPlaylist(NewPlaylist)
70 Возвращает NewPlayer
```

<a id="sym-904896"></a>

## USequencerPlaylistsSubsystem::CreateTransientPlaylistForEditor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 74 · function

```
USequencerPlaylist * USequencerPlaylistsSubsystem::CreateTransientPlaylistForEditor(TSharedRef<SSequencerPlaylistPanel> Editor)
```

AST · строки 74–79

```
76 Объявляет — FName PackageName = ::MakeUniqueObjectName(GetTransientPackage(), UPackage::StaticClass(), TEXT("SequencerPlaylist"));
77 Объявляет — UPackage* PlaylistPackage = NewObject<UPackage>(nullptr, PackageName, RF_Transient | RF_Transactional);
78 Возвращает NewObject<USequencerPlaylist>(PlaylistPackage, TEXT("UntitledPlaylist"), RF_Transactional)
```

<a id="sym-904897"></a>

## USequencerPlaylistsSubsystem::NotifyEditorClosed

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 82 · function

```
void USequencerPlaylistsSubsystem::NotifyEditorClosed(SSequencerPlaylistPanel * Editor)
```

AST · строки 82–93

```
84 Вызывает check(Editor)
86 Объявляет — FSequencerPlaylistEditorHandle EditorHandle(Editor);
88 Вызывает ensure(EditorPlaylists.Remove(EditorHandle))
89 Вызывает ensure(EditorPlayers.Remove(EditorHandle))
90 Вызывает ensure(EditorPackages.Remove(EditorHandle))
92 Вызывает UpdatePreloadSet()
```

<a id="sym-904898"></a>

## USequencerPlaylistsSubsystem::IsPreloadingActive

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 96 · function

```
bool USequencerPlaylistsSubsystem::IsPreloadingActive() const
```

Возвращает результат WeakSession.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–100

```
99 Возвращает WeakSession.IsValid()
```

<a id="sym-904899"></a>

## USequencerPlaylistsSubsystem::GetPreloadStatusForSequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 103 · function

```
TPair<EConcertSequencerPreloadStatus,FText> USequencerPlaylistsSubsystem::GetPreloadStatusForSequence(const FTopLevelAssetPath & SequencePath)
```

AST · строки 103–206

```
105 Объявляет — TPair<EConcertSequencerPreloadStatus, FText> Result;
107 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
108 Если (!ensure(Session))
110   Записывает в Result.Key значение EConcertSequencerPreloadStatus::Failed
111   Записывает в Result.Value значение LOCTEXT("PreloadStatusNoSession", "Not in multi-user session")
112   Возвращает Result
115 Объявляет — const TArray<FConcertSessionClientInfo> AllClients = Session->GetSessionClients();
116 Объявляет — TSet<FGuid> PendingClients, FailedClients;
117 Объявляет — TMap<FGuid, FConcertClientInfo> ClientGuidToInfo;
118 Перебор — for (const FConcertSessionClientInfo& Client : AllClients)
120   Вызывает ClientGuidToInfo.Add(Client.ClientEndpointId, Client.ClientInfo)
122   Объявляет — const FClientSequenceKey CompositeKey{ Client.ClientEndpointId, SequencePath };
123   Объявляет — EConcertSequencerPreloadStatus Status = EConcertSequencerPreloadStatus::Pending;
124   Если (const EConcertSequencerPreloadStatus* MaybeStatus = PreloadStates.Find(CompositeKey))
126     Записывает в Status значение *MaybeStatus
129   Выбор ветви — switch (Status)
131     Ветка EConcertSequencerPreloadStatus::Pending
132       Вызывает PendingClients.Add(Client.ClientEndpointId)
133       Выходит из ближайшего цикла или switch — break;
134     Ветка EConcertSequencerPreloadStatus::Failed
135       Вызывает FailedClients.Add(Client.ClientEndpointId)
136       Выходит из ближайшего цикла или switch — break;
141 Если (FailedClients.Num() > 0)
143   Записывает в Result.Key значение EConcertSequencerPreloadStatus::Failed
145 Иначе
145   Если (PendingClients.Num() > 0)
147     Записывает в Result.Key значение EConcertSequencerPreloadStatus::Pending
149   Иначе
151     Записывает в Result.Key значение EConcertSequencerPreloadStatus::Succeeded
155 Объявляет — const FText PreloadClientDelimiter = LOCTEXT("PreloadStatusClientDelimiter", ", ");
156 Объявляет — TArray<FText> StatusGroups;
157 Если (FailedClients.Num())
159   Объявляет — TArray<FText> ClientDisplayNames;
160   Перебор — for (const FGuid& ClientId : FailedClients)
162     Вызывает ClientDisplayNames.Add(FText::FromString(ClientGuidToInfo[ClientId].DisplayName))
164   Вызывает StatusGroups.Add(FText::Format( LOCTEXT("PreloadStatusFailedList", "Failed: {0}"), FText::Join(PreloadClientDelimiter, ClientDisplayNames)))
169 Если (PendingClients.Num())
171   Объявляет — TArray<FText> ClientDisplayNames;
172   Перебор — for (const FGuid& ClientId : PendingClients)
174     Вызывает ClientDisplayNames.Add(FText::FromString(ClientGuidToInfo[ClientId].DisplayName))
176   Вызывает StatusGroups.Add(FText::Format( LOCTEXT("PreloadStatusPendingList", "Pending: {0}"), FText::Join(PreloadClientDelimiter, ClientDisplayNames)))
181 Если (FailedClients.Num() == 0 && PendingClients.Num() == 0)
183   Вызывает StatusGroups.Add(LOCTEXT("PreloadStatusAllSuccessful", "All clients preloaded successfully."))
185 Иначе
187   Объявляет — TArray<FText> ClientDisplayNames;
188   Перебор — for (const FConcertSessionClientInfo& Client : AllClients)
190     Если (!FailedClients.Contains(Client.ClientEndpointId) && !PendingClients.Contains(Client.ClientEndpointId))
192       Вызывает ClientDisplayNames.Add(FText::FromString(Client.ClientInfo.DisplayName))
196   Если (ClientDisplayNames.Num())
198     Вызывает StatusGroups.Add(FText::Format( LOCTEXT("PreloadStatusCompleteList", "Complete: {0}"), FText::Join(PreloadClientDelimiter, ClientDisplayNames)))
204 Записывает в Result.Value значение FText::Join(LOCTEXT("PreloadGroupsDelimiter", "\n"), StatusGroups)
205 Возвращает Result
```

<a id="sym-904900"></a>

## USequencerPlaylistsSubsystem::UpdatePreloadSet

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 209 · function

```
void USequencerPlaylistsSubsystem::UpdatePreloadSet()
```

AST · строки 209–261

```
213 Объявляет — const TSet<TObjectPtr<ULevelSequence>> PreviousPreload = PreloadSequences;
215 Вызывает PreloadSequences.Empty(PreloadSequences.Num())
217 Операция — using FPlaylistPair = TPair<FSequencerPlaylistEditorHandle, TObjectPtr<USequencerPlaylist>>;
218 Перебор — for (const FPlaylistPair& EditorPlaylist : EditorPlaylists)
220   Перебор — for (USequencerPlaylistItem* Item : EditorPlaylist.Value->Items)
222     Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = Cast<USequencerPlaylistItem_Sequence>(Item);
223     Если (SequenceItem && SequenceItem->GetSequence())
225       Вызывает PreloadSequences.Add(SequenceItem->GetSequence())
230 Объявляет — FConcertSequencerPreloadRequest PreloadAddedEvent{ .bShouldBePreloaded = true };
231 Объявляет — FConcertSequencerPreloadRequest PreloadRemovedEvent{ .bShouldBePreloaded = false };
233 Объявляет — const TSet<TObjectPtr<ULevelSequence>> PreloadUnion = PreviousPreload.Union(PreloadSequences);
234 Перебор — for (const TObjectPtr<ULevelSequence>& Sequence : PreloadUnion)
236   Объявляет — const FTopLevelAssetPath SequenceObjectPath(Sequence);
237   Если (!PreviousPreload.Contains(Sequence))
239     Вызывает UE_LOGFMT(LogSequencerPlaylists, Verbose, "Adding sequence '{Asset}' to preload set", UE::FAssetLog(Sequence))
240     Вызывает PreloadAddedEvent.SequenceObjectPaths.Add(SequenceObjectPath)
242   Иначе
242     Если (!PreloadSequences.Contains(Sequence))
244       Вызывает UE_LOGFMT(LogSequencerPlaylists, Verbose, "Removing sequence '{Asset}' from preload set", UE::FAssetLog(Sequence))
245       Вызывает PreloadRemovedEvent.SequenceObjectPaths.Add(SequenceObjectPath)
249 Если (TSharedPtr<IConcertClientSession> Session = WeakSession.Pin())
251   Если (PreloadAddedEvent.SequenceObjectPaths.Num() > 0)
253     Вызывает Session->SendCustomEvent(PreloadAddedEvent, Session->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
256   Если (PreloadRemovedEvent.SequenceObjectPaths.Num() > 0)
258     Вызывает Session->SendCustomEvent(PreloadRemovedEvent, Session->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-904901"></a>

## USequencerPlaylistsSubsystem::OnConcertSessionStartup

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 264 · function

```
void USequencerPlaylistsSubsystem::OnConcertSessionStartup(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 264–283

```
266 Записывает в WeakSession значение InSession
268 Вызывает InSession->OnSessionClientChanged().AddUObject(this, &USequencerPlaylistsSubsystem::HandleSessionClientChanged)
269 Вызывает InSession->RegisterCustomEventHandler<FConcertSequencerPreloadClientStatusMap>(this, &USequencerPlaylistsSubsystem::HandleSequencerPreloadStatusEvent)
272 Объявляет — FConcertSequencerPreloadRequest PreloadEvent{ .bShouldBePreloaded = true };
274 Перебор — for (const TObjectPtr<ULevelSequence>& Sequence : PreloadSequences)
276   Вызывает PreloadEvent.SequenceObjectPaths.Add(FTopLevelAssetPath(Sequence))
279 Если (PreloadEvent.SequenceObjectPaths.Num() > 0)
281   Вызывает InSession->SendCustomEvent(PreloadEvent, InSession->GetSessionServerEndpointId(), EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-904902"></a>

## USequencerPlaylistsSubsystem::OnConcertSessionShutdown

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 286 · function

```
void USequencerPlaylistsSubsystem::OnConcertSessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 286–290

```
288 Вызывает ensure(WeakSession == InSession)
289 Записывает в WeakSession значение nullptr
```

<a id="sym-904903"></a>

## USequencerPlaylistsSubsystem::HandleSessionClientChanged

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 293 · function

```
void USequencerPlaylistsSubsystem::HandleSessionClientChanged(IConcertClientSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

AST · строки 293–308

```
296 Если (InClientStatus == EConcertClientStatus::Disconnected)
298   Объявляет — const FGuid& DisconnectingClient = InClientInfo.ClientEndpointId;
299   Цикл — for (TMap<FClientSequenceKey, EConcertSequencerPreloadStatus>::TIterator Iter = PreloadStates.CreateIterator(); Iter; ++Iter)
301     Объявляет — const FClientSequenceKey& ClientSeqPair = Iter->Key;
302     Если (ClientSeqPair.Key == DisconnectingClient)
304       Вызывает Iter.RemoveCurrent()
```

<a id="sym-904904"></a>

## USequencerPlaylistsSubsystem::HandleSequencerPreloadStatusEvent

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.cpp, строка 311 · function

```
void USequencerPlaylistsSubsystem::HandleSequencerPreloadStatusEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadClientStatusMap & InEvent)
```

AST · строки 311–325

```
313 Перебор — for (const TPair<FGuid, FConcertSequencerPreloadAssetStatusMap>& EndpointStatus : InEvent.ClientEndpoints)
315   Объявляет — const FGuid& Endpoint = EndpointStatus.Key;
316   Перебор — for (const TPair<FTopLevelAssetPath, EConcertSequencerPreloadStatus>& Status : EndpointStatus.Value.Sequences)
318     Объявляет — const FClientSequenceKey CacheKey{ Endpoint, Status.Key };
319     Записывает в PreloadStates.FindOrAdd(CacheKey) значение Status.Value
321     Вызывает UE_LOGFMT(LogSequencerPlaylists, Verbose, "Remote endpoint {Endpoint} reported {Result} for preload of '{Asset}'", Endpoint.ToString(), static_cast<int32>(Status.Value), Status.Key.ToString() )
```

<a id="sym-904905"></a>

## FSequencerPlaylistEditorHandle::FSequencerPlaylistEditorHandle

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 26 · function

```
FSequencerPlaylistEditorHandle::FSequencerPlaylistEditorHandle()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-904906"></a>

## FSequencerPlaylistEditorHandle::FSequencerPlaylistEditorHandle

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 28 · function

```
FSequencerPlaylistEditorHandle::FSequencerPlaylistEditorHandle(SSequencerPlaylistPanel * InEditor)
```

AST · строки 28–31

```
29 Инициализирует — : Editor(InEditor)
30 Пустое тело функции.
```

<a id="sym-904907"></a>

## FSequencerPlaylistEditorHandle::operator ==

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 33 · function

```
bool FSequencerPlaylistEditorHandle::operator ==(const FSequencerPlaylistEditorHandle & Other) const
```

Результат определяет оператор == для левого операнда Editor и правого операнда Other.Editor.

AST · строки 33–36

```
35 Возвращает Editor == Other.Editor
```

<a id="sym-904908"></a>

## GetTypeHash

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 38 · function

```
uint32 GetTypeHash(const FSequencerPlaylistEditorHandle & Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.Editor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetTypeHash(Handle.Editor)
```

<a id="sym-904909"></a>

## USequencerPlaylistsSubsystem::Initialize

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 54 · prototype

```
void USequencerPlaylistsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0905.md#sym-904893)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-904910"></a>

## USequencerPlaylistsSubsystem::Deinitialize

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 55 · prototype

```
void USequencerPlaylistsSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0905.md#sym-904894)

<a id="sym-904911"></a>

## USequencerPlaylistsSubsystem::CreatePlayerForEditor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 59 · prototype

```
USequencerPlaylistPlayer * USequencerPlaylistsSubsystem::CreatePlayerForEditor(TSharedRef<SSequencerPlaylistPanel> Editor)
```

[Разбор связанной реализации](symbols-0905.md#sym-904895)

Комментарий исходника

```
For every tab, we manage the lifetime of the associated Player and its transient Playlist.
```

<a id="sym-904912"></a>

## USequencerPlaylistsSubsystem::NotifyEditorClosed

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 60 · prototype

```
void USequencerPlaylistsSubsystem::NotifyEditorClosed(SSequencerPlaylistPanel * Editor)
```

[Разбор связанной реализации](symbols-0905.md#sym-904897)

<a id="sym-904913"></a>

## USequencerPlaylistsSubsystem::UpdatePreloadSet

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 62 · prototype

```
void USequencerPlaylistsSubsystem::UpdatePreloadSet()
```

[Разбор связанной реализации](symbols-0905.md#sym-904900)

<a id="sym-904914"></a>

## USequencerPlaylistsSubsystem::IsPreloadingActive

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 64 · prototype

```
bool USequencerPlaylistsSubsystem::IsPreloadingActive() const
```

[Разбор связанной реализации](symbols-0905.md#sym-904898)

<a id="sym-904915"></a>

## USequencerPlaylistsSubsystem::GetPreloadStatusForSequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 69 · prototype

```
TPair<EConcertSequencerPreloadStatus,FText> USequencerPlaylistsSubsystem::GetPreloadStatusForSequence(const FTopLevelAssetPath & SequencePath)
```

[Разбор связанной реализации](symbols-0905.md#sym-904899)

Комментарий исходника

```
If any client has failed or is pending, the enum will indicate failure or pending respectively (otherwise, success).
The accompanying text contains a (potentially multi-line) summary of which multi-user clients are in which states.
```

<a id="sym-904916"></a>

## USequencerPlaylistsSubsystem::GetWeakSession

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 71 · function

```
TWeakPtr<IConcertClientSession> USequencerPlaylistsSubsystem::GetWeakSession() const
```

AST · строки 71–74

```
73 Возвращает WeakSession
```

<a id="sym-904917"></a>

## USequencerPlaylistsSubsystem::CreateTransientPlaylistForEditor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 76 · prototype

```
USequencerPlaylist * USequencerPlaylistsSubsystem::CreateTransientPlaylistForEditor(TSharedRef<SSequencerPlaylistPanel> Editor)
```

[Разбор связанной реализации](symbols-0905.md#sym-904896)

<a id="sym-904918"></a>

## USequencerPlaylistsSubsystem::OnConcertSessionStartup

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 78 · prototype

```
void USequencerPlaylistsSubsystem::OnConcertSessionStartup(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0905.md#sym-904901)

<a id="sym-904919"></a>

## USequencerPlaylistsSubsystem::OnConcertSessionShutdown

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 79 · prototype

```
void USequencerPlaylistsSubsystem::OnConcertSessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0905.md#sym-904902)

<a id="sym-904920"></a>

## USequencerPlaylistsSubsystem::HandleSessionClientChanged

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 81 · prototype

```
void USequencerPlaylistsSubsystem::HandleSessionClientChanged(IConcertClientSession & InSession,EConcertClientStatus InClientStatus,const FConcertSessionClientInfo & InClientInfo)
```

[Разбор связанной реализации](symbols-0905.md#sym-904903)

<a id="sym-904921"></a>

## USequencerPlaylistsSubsystem::HandleSequencerPreloadStatusEvent

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsSubsystem.h, строка 82 · prototype

```
void USequencerPlaylistsSubsystem::HandleSequencerPreloadStatusEvent(const FConcertSessionContext & InEventContext,const FConcertSequencerPreloadClientStatusMap & InEvent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904904)

<a id="sym-904922"></a>

## SSequencerPlaylistPanel::Construct

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 61 · function

```
void SSequencerPlaylistPanel::Construct(const FArguments & InArgs,TSharedPtr<SDockTab> InContainingTab)
```

AST · строки 61–176

```
63 Записывает в WeakContainingTab значение InContainingTab
65 Записывает в SearchTextFilter значение MakeShared<TTextFilter<const FSequencerPlaylistRowData&>>( TTextFilter<const FSequencerPlaylistRowData&>::FItemToStringArray::CreateSP(this, &SSequencerPlaylistPanel::GetSearchStrings))
67 Вызывает SearchTextFilter->OnChanged().AddSP(this, &SSequencerPlaylistPanel::RegenerateRows)
69 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Panel.Background")) ] + SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ Construct_LeftToolbar() ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ Construct_RightToolbar() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 4.0f, 8.0f, 8.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FSequencerPlaylistsStyle::Get().GetFontStyle("SequencerPlaylists.TitleFont")) .Text(TAttribute<FText>::CreateLambda([this]() { return FText::AsCultureInvariant(GetDisplayTitle()); })) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Construct_Transport() ] ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(150.0f) .Padding(8.0f, 0.0f) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) .MinDesiredHeight(35.0f) [ SNew(SMultiLineEditableTextBox) .Padding(0) .Margin(0) .AutoWrapText(true) .Style(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.EditableTextBox") .Font(FSequencerPlaylistsStyle::Get().GetFontStyle("SequencerPlaylists.DescriptionFont")) .HintText(LOCTEXT("PlaylistDescriptionHint", "<playlist description>")) .Text(TAttribute<FText>::CreateLambda([this]() { if (USequencerPlaylist* Playlist = GetPlaylist()) { return Playlist->Description; } return FText::GetEmpty(); })) .OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitType) { if (USequencerPlaylist* Playlist = GetPlaylist()) { Playlist->Description = NewText; } }) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 6.0f) [ Construct_AddSearchRow() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ Construct_ItemListView() ] ] ]
170 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
172   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
173   Вызывает ConcertClient->OnSessionStartup().AddRaw(this, &SSequencerPlaylistPanel::OnConcertSessionStartup)
174   Вызывает ConcertClient->OnSessionShutdown().AddRaw(this, &SSequencerPlaylistPanel::OnConcertSessionShutdown)
```

<a id="sym-904923"></a>

## SSequencerPlaylistPanel::Construct::__anon2e9f9e930102

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 111 · function

```
SSequencerPlaylistPanel::Construct::__anon2e9f9e930102()
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [this]
111 Возвращает FText::AsCultureInvariant(GetDisplayTitle())
```

<a id="sym-904924"></a>

## SSequencerPlaylistPanel::Construct::__anon2e9f9e930202

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 139 · function

```
SSequencerPlaylistPanel::Construct::__anon2e9f9e930202()
```

Лямбда AST · строки 139–146

```
139 Захват лямбды — [this]
140 Если (USequencerPlaylist* Playlist = GetPlaylist())
142   Возвращает Playlist->Description
145 Возвращает FText::GetEmpty()
```

<a id="sym-904925"></a>

## SSequencerPlaylistPanel::Construct::__anon2e9f9e930302

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 147 · function

```
SSequencerPlaylistPanel::Construct::__anon2e9f9e930302(const FText& NewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 147–152

```
147 Захват лямбды — [this]
148 Если (USequencerPlaylist* Playlist = GetPlaylist())
150   Записывает в Playlist->Description значение NewText
```

<a id="sym-904926"></a>

## SSequencerPlaylistPanel::~SSequencerPlaylistPanel

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 179 · function

```
SSequencerPlaylistPanel::~SSequencerPlaylistPanel()
```

AST · строки 179–189

```
181 Вызывает GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>()->NotifyEditorClosed(this)
183 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
185   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
186   Вызывает ConcertClient->OnSessionStartup().RemoveAll(this)
187   Вызывает ConcertClient->OnSessionShutdown().RemoveAll(this)
```

<a id="sym-904927"></a>

## SSequencerPlaylistPanel::GetDisplayTitle

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 192 · function

```
FString SSequencerPlaylistPanel::GetDisplayTitle()
```

AST · строки 192–212

```
194 Объявляет — FString DisplayTitle;
196 Объявляет — USequencerPlaylist* WorkingPlaylist = GetPlaylist();
198 Если (USequencerPlaylist* LoadedFrom = WeakLoadedPlaylist.Get())
200   Записывает в DisplayTitle значение LoadedFrom->GetName()
201   Если (WorkingPlaylist && WorkingPlaylist->GetPackage() && WorkingPlaylist->GetPackage()->IsDirty())
203     Вызывает DisplayTitle.AppendChar(TEXT('*'))
206 Иначе
206   Если (WorkingPlaylist)
208     Записывает в DisplayTitle значение WorkingPlaylist->GetName()
211 Возвращает DisplayTitle
```

<a id="sym-904928"></a>

## SSequencerPlaylistPanel::SetPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 215 · function

```
void SSequencerPlaylistPanel::SetPlayer(USequencerPlaylistPlayer * Player)
```

AST · строки 215–220

```
217 Записывает в WeakPlayer значение Player
219 Вызывает RegenerateRows()
```

<a id="sym-904929"></a>

## SSequencerPlaylistPanel::MatchesContext

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 223 · function

```
bool SSequencerPlaylistPanel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 223–239

```
225 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectPair : TransactionObjectContexts)
227   Объявляет — UObject* Object = TransactionObjectPair.Key;
228   Цикл с условием — while (Object != nullptr)
230     Если (Object->GetClass()->IsChildOf(USequencerPlaylist::StaticClass()))
232       Возвращает true
234     Записывает в Object значение Object->GetOuter()
238 Возвращает false
```

<a id="sym-904930"></a>

## SSequencerPlaylistPanel::PostUndo

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 242 · function

```
void SSequencerPlaylistPanel::PostUndo(bool bSuccess)
```

AST · строки 242–248

```
244 Если (bSuccess)
246   Вызывает RegenerateRows()
```

<a id="sym-904931"></a>

## SSequencerPlaylistPanel::PostRedo

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 251 · function

```
void SSequencerPlaylistPanel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает PostUndo(bSuccess)
```

<a id="sym-904932"></a>

## SSequencerPlaylistPanel::Construct_LeftToolbar

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 257 · function

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_LeftToolbar()
```

AST · строки 257–306

```
259 Объявляет — FSequencerPlaylistsModule& Module = static_cast<FSequencerPlaylistsModule&>(ISequencerPlaylistsModule::Get());
260 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(Module.GetCommandList(), FMultiBoxCustomization::None, nullptr, true);
261 Вызывает ToolBarBuilder.SetStyle(&FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.MainToolbar")
263 Вызывает ToolBarBuilder.BeginSection("Playlists")
265 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SSequencerPlaylistPanel::OnNewPlaylist)), NAME_None, LOCTEXT("NewPlaylist", "New Playlist"), LOCTEXT("NewPlaylistTooltip", "New Playlist"), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.NewPlaylist"))
272 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SSequencerPlaylistPanel::OnSavePlaylist)), NAME_None, LOCTEXT("SavePlaylist", "Save Playlist"), LOCTEXT("SavePlaylistTooltip", "Save Playlist"), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.SavePlaylist"))
279 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateLambda([this]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry( LOCTEXT("SavePlaylistAs", "Save Playlist As..."), LOCTEXT("SavePlaylistAsTooltip", "Save Playlist as..."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSequencerPlaylistPanel::OnSavePlaylistAs)) ); return MenuBuilder.MakeWidget(); }), LOCTEXT("SavePlaylistOptions", "Save Playlist Options"), LOCTEXT("SavePlaylistOptionsTooltip", "Save Playlist options"), TAttribute<FSlateIcon>(), true)
296 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SSequencerPlaylistPanel::BuildOpenPlaylistMenu), LOCTEXT("OpenPlaylist", "Load Playlist"), LOCTEXT("OpenPlaylistTooltip", "Load Playlist"), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.OpenPlaylist"))
303 Вызывает ToolBarBuilder.EndSection()
305 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-904933"></a>

## SSequencerPlaylistPanel::Construct_LeftToolbar::__anon2e9f9e930402

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 281 · function

```
SSequencerPlaylistPanel::Construct_LeftToolbar::__anon2e9f9e930402()
```

Лямбда AST · строки 281–290

```
281 Захват лямбды — [this]
282 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
283 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SavePlaylistAs", "Save Playlist As..."), LOCTEXT("SavePlaylistAsTooltip", "Save Playlist as..."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSequencerPlaylistPanel::OnSavePlaylistAs)) )
289 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-904934"></a>

## SSequencerPlaylistPanel::Construct_RightToolbar

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 309 · function

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_RightToolbar()
```

AST · строки 309–336

```
311 Объявляет — FSequencerPlaylistsModule& Module = static_cast<FSequencerPlaylistsModule&>(ISequencerPlaylistsModule::Get());
312 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(Module.GetCommandList(), FMultiBoxCustomization::None, nullptr, true);
313 Вызывает ToolBarBuilder.SetStyle(&FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.MainToolbar")
315 Вызывает ToolBarBuilder.BeginSection("PlayMode")
317 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this]() { bPlayMode = !bPlayMode; }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return InPlayMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, LOCTEXT("TogglePlayMode", "Toggle Play Mode"), LOCTEXT("TogglePlayModeTooltip", "Enable or disable Play Mode. Play Mode disables editing and provides larger play buttons for easier playback."), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.PlayMode"), EUserInterfaceActionType::ToggleButton)
333 Вызывает ToolBarBuilder.EndSection()
335 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-904935"></a>

## SSequencerPlaylistPanel::Construct_RightToolbar::__anon2e9f9e930502

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 319 · function

```
SSequencerPlaylistPanel::Construct_RightToolbar::__anon2e9f9e930502()
```

Лямбда AST · строки 319–321

```
319 Захват лямбды — [this]
320 Записывает в bPlayMode значение !bPlayMode
```

<a id="sym-904936"></a>

## SSequencerPlaylistPanel::Construct_RightToolbar::__anon2e9f9e930602

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 323 · function

```
SSequencerPlaylistPanel::Construct_RightToolbar::__anon2e9f9e930602()
```

Лямбда AST · строки 323–325

```
323 Захват лямбды — [this]
324 Возвращает InPlayMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-904937"></a>

## SSequencerPlaylistPanel::Construct_Transport

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 339 · function

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_Transport()
```

AST · строки 339–423

```
341 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.PlayReverse") .ContentPadding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SSequencerPlaylistPanel::HandleClicked_PlayAllReverse) .ToolTipText(LOCTEXT("PlayAllReverseButtonTooltip", "Play all items in reverse simultaneously.")) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.PlayReverse")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Pause") .ContentPadding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SSequencerPlaylistPanel::HandleClicked_PauseAll) .ToolTipText(LOCTEXT("PauseAllButtonTooltip", "Pause all items.")) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Pause")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Play") .ContentPadding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SSequencerPlaylistPanel::HandleClicked_PlayAll) .ToolTipText(LOCTEXT("PlayAllButtonTooltip", "Play all items simultaneously.")) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Play")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Stop") .ContentPadding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SSequencerPlaylistPanel::HandleClicked_StopAll) .ToolTipText(LOCTEXT("StopAllButtonTooltip", "Stop all currently playing items.")) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Stop")) .DesiredSizeOverride(FVector2D(18.0f, 18.0f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Reset") .ContentPadding(FMargin(0.0f, 2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SSequencerPlaylistPanel::HandleClicked_ResetAll) .ToolTipText(LOCTEXT("ResetAllButtonTooltip", "Stop all currently playing items and re-hold, if specified.")) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Reset")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-904938"></a>

## SSequencerPlaylistPanel::Construct_AddSearchRow

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 426 · function

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_AddSearchRow()
```

AST · строки 426–447

```
428 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPositiveActionButton) .OnClicked(this, &SSequencerPlaylistPanel::HandleClicked_AddSequence) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddItemButton", "Item")) .ToolTipText(LOCTEXT("AddItemButtonTooltip", "Add a new level sequence Playlist item")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.0f, 0.0f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search Playlist Items")) .OnTextChanged(this, &SSequencerPlaylistPanel::OnSearchTextChanged) .DelayChangeNotificationsWhileTyping(true) ]
```

<a id="sym-904939"></a>

## SSequencerPlaylistPanel::Construct_ItemListView

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 450 · function

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_ItemListView()
```

AST · строки 450–534

```
452 Объявляет — TSharedRef<SWidget> Widget = SAssignNew(ItemListView, SListView<TSharedPtr<FSequencerPlaylistRowData>>) .SelectionMode(ESelectionMode::Single) // See TODO in HandleAcceptDrop .ListItemsSource(&ItemRows) .OnGenerateRow_Lambda([this](TSharedPtr<FSequencerPlaylistRowData> InData, const TSharedRef<STableViewBase>& OwnerTableView) { return SNew(SSequencerPlaylistItemWidget, InData, OwnerTableView) .PlayMode(this, &SSequencerPlaylistPanel::InPlayMode) .IsPlaying_Lambda([this, WeakItem = InData->WeakItem]() -> bool { USequencerPlaylistItem* Item = WeakItem.Get(); USequencerPlaylistPlayer* Player = WeakPlayer.Get(); if (Item && Player) { return Player->GetPlaybackState(Item).bIsPlaying; } else { return false; } }) .IsPaused_Lambda([this, WeakItem = InData->WeakItem]() -> bool { USequencerPlaylistItem* Item = WeakItem.Get(); USequencerPlaylistPlayer* Player = WeakPlayer.Get(); if (Item && Player) { return Player->GetPlaybackState(Item).bIsPaused; } else { return false; } }) .OnPlayClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Play) .OnPlayReverseClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_PlayReverse) .OnPauseClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Pause) .OnStopClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Stop) .OnResetClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Reset) .OnRemoveClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Remove) .OnIsPropertyVisible(this, &SSequencerPlaylistPanel::HandleItemDetailsIsPropertyVisible) .OnCanAcceptDrop(this, &SSequencerPlaylistPanel::HandleCanAcceptDrop) .OnAcceptDrop(this, &SSequencerPlaylistPanel::HandleAcceptDrop); }) .HeaderRow( SAssignNew(HeaderRow, SHeaderRow) + SHeaderRow::Column(ColumnName_HoverTransport) .DefaultLabel(FText::GetEmpty()) .FillSized(60.0f) + SHeaderRow::Column(ColumnName_Preload) .DefaultLabel(LOCTEXT("ColumnLabelPreload", "Preload")) .FillSized(60.0f) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) + SHeaderRow::Column(ColumnName_Items) .DefaultLabel(LOCTEXT("ColumnLabelItems", "Playlist Items")) .FillWidth(1.0f) + SHeaderRow::Column(ColumnName_Offset) .DefaultLabel(LOCTEXT("ColumnLabelOffset", "Offset")) .FillSized(45.0f) + SHeaderRow::Column(ColumnName_Pause) .DefaultLabel(LOCTEXT("ColumnLabelPause", "Pause")) .FillSized(45.0f) .HAlignCell(HAlign_Center) + SHeaderRow::Column(ColumnName_Loop) .DefaultLabel(LOCTEXT("ColumnLabelLoop", "Loop")) .FillSized(80.0f) + SHeaderRow::Column(ColumnName_HoverDetails) .DefaultLabel(FText::GetEmpty()) .FillSized(30.0f) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) );
523 Если (ensure(HeaderRow))
525   Объявляет — bool bPreloadVisible = false;
526   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
528     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
529     Записывает в bPreloadVisible значение ConcertClient->GetCurrentSession().IsValid()
531   Вызывает HeaderRow->SetShowGeneratedColumn(ColumnName_Preload, bPreloadVisible)
533 Возвращает Widget
```

<a id="sym-904940"></a>

## SSequencerPlaylistPanel::Construct_ItemListView::__anon2e9f9e930702

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 456 · function

```
SSequencerPlaylistPanel::Construct_ItemListView::__anon2e9f9e930702(TSharedPtr<FSequencerPlaylistRowData> InData, const TSharedRef<STableViewBase>& OwnerTableView)
```

Лямбда AST · строки 456–492

```
455 Захват лямбды — [this]
457 Возвращает SNew(SSequencerPlaylistItemWidget, InData, OwnerTableView) .PlayMode(this, &SSequencerPlaylistPanel::InPlayMode) .IsPlaying_Lambda([this, WeakItem = InData->WeakItem]() -> bool { USequencerPlaylistItem* Item = WeakItem.Get(); USequencerPlaylistPlayer* Player = WeakPlayer.Get(); if (Item && Player) { return Player->GetPlaybackState(Item).bIsPlaying; } else { return false; } }) .IsPaused_Lambda([this, WeakItem = InData->WeakItem]() -> bool { USequencerPlaylistItem* Item = WeakItem.Get(); USequencerPlaylistPlayer* Player = WeakPlayer.Get(); if (Item && Player) { return Player->GetPlaybackState(Item).bIsPaused; } else { return false; } }) .OnPlayClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Play) .OnPlayReverseClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_PlayReverse) .OnPauseClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Pause) .OnStopClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Stop) .OnResetClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Reset) .OnRemoveClicked(this, &SSequencerPlaylistPanel::HandleClicked_Item_Remove) .OnIsPropertyVisible(this, &SSequencerPlaylistPanel::HandleItemDetailsIsPropertyVisible) .OnCanAcceptDrop(this, &SSequencerPlaylistPanel::HandleCanAcceptDrop) .OnAcceptDrop(this, &SSequencerPlaylistPanel::HandleAcceptDrop)
```

<a id="sym-904941"></a>

## SSequencerPlaylistPanel::Construct_ItemListView::__anon2e9f9e930702::__anon2e9f9e930802

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 459 · function

```
bool SSequencerPlaylistPanel::Construct_ItemListView::__anon2e9f9e930702::__anon2e9f9e930802()
```

Лямбда AST · строки 459–470

```
459 Захват лямбды — [this, WeakItem = InData->WeakItem]
460 Объявляет — USequencerPlaylistItem* Item = WeakItem.Get();
461 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
462 Если (Item && Player)
464   Возвращает Player->GetPlaybackState(Item).bIsPlaying
466 Иначе
468   Возвращает false
```

<a id="sym-904942"></a>

## SSequencerPlaylistPanel::Construct_ItemListView::__anon2e9f9e930702::__anon2e9f9e930902

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 471 · function

```
bool SSequencerPlaylistPanel::Construct_ItemListView::__anon2e9f9e930702::__anon2e9f9e930902()
```

Лямбда AST · строки 471–482

```
471 Захват лямбды — [this, WeakItem = InData->WeakItem]
472 Объявляет — USequencerPlaylistItem* Item = WeakItem.Get();
473 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
474 Если (Item && Player)
476   Возвращает Player->GetPlaybackState(Item).bIsPaused
478 Иначе
480   Возвращает false
```

<a id="sym-904943"></a>

## SSequencerPlaylistPanel::GetCheckedPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 537 · function

```
USequencerPlaylist * SSequencerPlaylistPanel::GetCheckedPlaylist()
```

AST · строки 537–548

```
539 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
540 Если (!ensure(Player))
542   Возвращает nullptr
545 Объявляет — USequencerPlaylist* Playlist = Player->GetPlaylist();
546 Вызывает ensure(Playlist)
547 Возвращает Playlist
```

<a id="sym-904944"></a>

## SSequencerPlaylistPanel::GetPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 551 · function

```
USequencerPlaylist * SSequencerPlaylistPanel::GetPlaylist()
```

AST · строки 551–560

```
553 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
554 Если (!Player)
556   Возвращает nullptr
559 Возвращает Player->GetPlaylist()
```

<a id="sym-904945"></a>

## SSequencerPlaylistPanel::RegenerateRows

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 563 · function

```
void SSequencerPlaylistPanel::RegenerateRows()
```

AST · строки 563–584

```
565 Объявляет — USequencerPlaylist* Playlist = GetCheckedPlaylist();
566 Если (!Playlist)
568   Завершает вызов без значения
571 Объявляет — const int32 ItemCount = Playlist->Items.Num();
572 Вызывает ItemRows.Empty(ItemCount)
573 Цикл — for (int32 ItemIndex = 0; ItemIndex < ItemCount; ++ItemIndex)
575   Объявляет — USequencerPlaylistItem* Item = Playlist->Items[ItemIndex];
576   Объявляет — FSequencerPlaylistRowData Row(ItemIndex, Item);
577   Если (SearchTextFilter->PassesFilter(Row))
579     Вызывает ItemRows.Emplace(MakeShared<FSequencerPlaylistRowData>(Row))
583 Вызывает ItemListView->RequestListRefresh()
```

<a id="sym-904946"></a>

## SSequencerPlaylistPanel::BuildOpenPlaylistMenu

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 587 · function

```
TSharedRef<SWidget> SSequencerPlaylistPanel::BuildOpenPlaylistMenu()
```

AST · строки 587–626

```
589 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
591 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
593 Объявляет — FAssetPickerConfig AssetPickerConfig;
595 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
596 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
597 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
598 Записывает в AssetPickerConfig.bAllowNullSelection значение false
599 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
600 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
601 Записывает в AssetPickerConfig.bAllowDragging значение false
602 Записывает в AssetPickerConfig.bCanShowClasses значение false
603 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
604 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
605 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
607 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("OpenPlaylistNoAssetsWarning", "No Playlists Found")
608 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USequencerPlaylist::StaticClass()->GetClassPathName())
609 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SSequencerPlaylistPanel::OnLoadPlaylist)
612 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("OpenPlaylistMenuSection", "Load Playlist"))
614 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
621 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
623 Вызывает MenuBuilder.EndSection()
625 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-904947"></a>

## OpenSaveDialog

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 629 · function

```
bool OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,FString & OutPackageName)
```

AST · строки 629–650

```
631 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
633 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
634 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InNewNameSuggestion
635 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(USequencerPlaylist::StaticClass()->GetClassPathName())
636 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
637 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SavePlaylistDialogTitle", "Save Sequencer Playlist")
640 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
641 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
643 Если (!SaveObjectPath.IsEmpty())
645   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
646   Возвращает true
649 Возвращает false
```

<a id="sym-904948"></a>

## GetSavePlaylistPackageName

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 653 · function

```
bool GetSavePlaylistPackageName(FString & OutName)
```

AST · строки 653–706

```
658 Объявляет — FDateTime Today = FDateTime::Now();
660 Объявляет — TMap<FString, FStringFormatArg> FormatArgs;
661 Вызывает FormatArgs.Add(TEXT("date"), Today.ToString())
664 Объявляет — const FString DefaultSaveDirectory;
666 Объявляет — FString DialogStartPath;
667 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultSaveDirectory, DialogStartPath)
668 Если (DialogStartPath.IsEmpty())
670   Записывает в DialogStartPath значение TEXT("/Game")
674 Объявляет — FString DefaultName = LOCTEXT("NewPlaylistDefaultName", "NewSequencerPlaylist").ToString();
676 Объявляет — FString UniquePackageName;
677 Объявляет — FString UniqueAssetName;
679 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
680 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DialogStartPath / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
682 Объявляет — FString DialogStartName = FPaths::GetCleanFilename(UniqueAssetName);
684 Объявляет — FString UserPackageName;
685 Объявляет — FString NewPackageName;
688 Объявляет — bool bFilenameValid = false;
689 Цикл с условием — while (!bFilenameValid)
691   Если (!OpenSaveDialog(DialogStartPath, DialogStartName, UserPackageName))
693     Возвращает false
696   Записывает в NewPackageName значение FString::Format(*UserPackageName, FormatArgs)
698   Объявляет — FText OutError;
699   Записывает в bFilenameValid значение FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError)
704 Записывает в OutName значение MoveTemp(NewPackageName)
705 Возвращает true
```

<a id="sym-904949"></a>

## SSequencerPlaylistPanel::OnSavePlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 709 · function

```
void SSequencerPlaylistPanel::OnSavePlaylist()
```

AST · строки 709–721

```
711 Если (!WeakLoadedPlaylist.IsValid() || !WeakLoadedPlaylist->GetPackage() || !WeakLoadedPlaylist->GetPackage()->GetLoadedPath().HasPackageName())
715   Вызывает OnSavePlaylistAs()
716   Завершает вызов без значения
719 Объявляет — FString PackageName = WeakLoadedPlaylist->GetPackage()->GetLoadedPath().GetPackageName();
720 Вызывает SavePlaylistAs(PackageName)
```

<a id="sym-904950"></a>

## SSequencerPlaylistPanel::OnSavePlaylistAs

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 724 · function

```
void SSequencerPlaylistPanel::OnSavePlaylistAs()
```

AST · строки 724–733

```
726 Объявляет — FString PackageName;
727 Если (!GetSavePlaylistPackageName(PackageName))
729   Завершает вызов без значения
732 Вызывает SavePlaylistAs(PackageName)
```

<a id="sym-904951"></a>

## SSequencerPlaylistPanel::SavePlaylistAs

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 735 · function

```
void SSequencerPlaylistPanel::SavePlaylistAs(const FString & PackageName)
```

AST · строки 735–766

```
737 Объявляет — USequencerPlaylist* Playlist = GetCheckedPlaylist();
738 Если (!Playlist)
740   Завершает вызов без значения
743 Объявляет — const FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
744 Объявляет — UPackage* Package = CreatePackage(*PackageName);
745 Объявляет — USequencerPlaylist* NewPlaylist = NewObject<USequencerPlaylist>(Package, *AssetName, RF_Public | RF_Standalone | RF_Transactional);
746 Если (NewPlaylist)
748   Записывает в NewPlaylist->Description значение Playlist->Description
750   Перебор — for (USequencerPlaylistItem* Item : Playlist->Items)
752     Вызывает NewPlaylist->Items.Add(DuplicateObject<USequencerPlaylistItem>(Item, NewPlaylist))
755   Вызывает NewPlaylist->MarkPackageDirty()
756   Вызывает FAssetRegistryModule::AssetCreated(NewPlaylist)
758   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ Package }, false, false)
761 Записывает в WeakLoadedPlaylist значение NewPlaylist
762 Если (Playlist->GetPackage())
764   Вызывает Playlist->GetPackage()->ClearDirtyFlag()
```

<a id="sym-904952"></a>

## SSequencerPlaylistPanel::OnLoadPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 769 · function

```
void SSequencerPlaylistPanel::OnLoadPlaylist(const FAssetData & InPreset)
```

AST · строки 769–773

```
771 Вызывает FSlateApplication::Get().DismissAllMenus()
772 Вызывает LoadPlaylist(CastChecked<USequencerPlaylist>(InPreset.GetAsset()))
```

<a id="sym-904953"></a>

## SSequencerPlaylistPanel::LoadPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 776 · function

```
void SSequencerPlaylistPanel::LoadPlaylist(USequencerPlaylist * PlaylistToLoad)
```

AST · строки 776–809

```
778 Если (!ensure(PlaylistToLoad))
780   Завершает вызов без значения
783 Объявляет — USequencerPlaylist* Playlist = GetCheckedPlaylist();
784 Если (!Playlist)
786   Завершает вызов без значения
789 Записывает в Playlist->Description значение PlaylistToLoad->Description
791 Вызывает Playlist->Items.Empty()
792 Перебор — for (USequencerPlaylistItem* Item : PlaylistToLoad->Items)
794   Вызывает Playlist->Items.Add(DuplicateObject<USequencerPlaylistItem>(Item, Playlist))
797 Вызывает RegenerateRows()
799 Записывает в WeakLoadedPlaylist значение PlaylistToLoad
800 Если (Playlist->GetPackage())
802   Вызывает Playlist->GetPackage()->ClearDirtyFlag()
805 Если (USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>())
807   Вызывает Subsystem->UpdatePreloadSet()
```

<a id="sym-904954"></a>

## SSequencerPlaylistPanel::OnNewPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 812 · function

```
void SSequencerPlaylistPanel::OnNewPlaylist()
```

AST · строки 812–825

```
814 Объявляет — USequencerPlaylist* Playlist = GetCheckedPlaylist();
815 Если (!Playlist)
817   Завершает вызов без значения
820 Записывает в Playlist->Description значение FText::GetEmpty()
821 Вызывает Playlist->Items.Empty()
822 Вызывает RegenerateRows()
824 Записывает в WeakLoadedPlaylist значение nullptr
```

<a id="sym-904955"></a>

## SSequencerPlaylistPanel::GetSearchStrings

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 828 · function

```
void SSequencerPlaylistPanel::GetSearchStrings(const FSequencerPlaylistRowData & Row,TArray<FString> & OutSearchStrings)
```

AST · строки 828–834

```
830 Если (USequencerPlaylistItem* Item = Row.WeakItem.Get())
832   Вызывает OutSearchStrings.Add(Item->GetDisplayName().ToString())
```

<a id="sym-904956"></a>

## SSequencerPlaylistPanel::OnSearchTextChanged

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 837 · function

```
void SSequencerPlaylistPanel::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 837–841

```
839 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
840 Вызывает SearchBox->SetError(SearchTextFilter->GetFilterErrorText())
```

<a id="sym-904957"></a>

## SSequencerPlaylistPanel::HandleClicked_PlayAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 844 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_PlayAll()
```

AST · строки 844–854

```
846 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
847 Если (!ensure(Player))
849   Возвращает FReply::Unhandled()
852 Вызывает Player->PlayAll()
853 Возвращает FReply::Handled()
```

<a id="sym-904958"></a>

## SSequencerPlaylistPanel::HandleClicked_PlayAllReverse

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 857 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_PlayAllReverse()
```

AST · строки 857–867

```
859 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
860 Если (!ensure(Player))
862   Возвращает FReply::Unhandled()
865 Вызывает Player->PlayAll(ESequencerPlaylistPlaybackDirection::Reverse)
866 Возвращает FReply::Handled()
```

<a id="sym-904959"></a>

## SSequencerPlaylistPanel::HandleClicked_PauseAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 870 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_PauseAll()
```

AST · строки 870–880

```
872 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
873 Если (!ensure(Player))
875   Возвращает FReply::Unhandled()
878 Вызывает Player->PauseAll()
879 Возвращает FReply::Handled()
```

<a id="sym-904960"></a>

## SSequencerPlaylistPanel::HandleClicked_StopAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 883 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_StopAll()
```

AST · строки 883–893

```
885 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
886 Если (!ensure(Player))
888   Возвращает FReply::Unhandled()
891 Вызывает Player->StopAll()
892 Возвращает FReply::Handled()
```

<a id="sym-904961"></a>

## SSequencerPlaylistPanel::HandleClicked_ResetAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 896 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_ResetAll()
```

AST · строки 896–906

```
898 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
899 Если (!ensure(Player))
901   Возвращает FReply::Unhandled()
904 Вызывает Player->ResetAll()
905 Возвращает FReply::Handled()
```

<a id="sym-904962"></a>

## SSequencerPlaylistPanel::HandleClicked_AddSequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 909 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_AddSequence()
```

AST · строки 909–926

```
911 Объявляет — USequencerPlaylist* Playlist = GetCheckedPlaylist();
912 Если (!Playlist)
914   Возвращает FReply::Unhandled()
917 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddSequenceTransaction", "Add Sequence Item To Playlist"));
918 Вызывает Playlist->Modify()
920 Объявляет — USequencerPlaylistItem_Sequence* NewItem = NewObject<USequencerPlaylistItem_Sequence>(Playlist);
921 Вызывает NewItem->SetFlags(RF_Transactional)
922 Вызывает Playlist->Items.Add(NewItem)
923 Вызывает RegenerateRows()
925 Возвращает FReply::Handled()
```

<a id="sym-904963"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Play

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 929 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Play(SSequencerPlaylistItemWidget & ItemWidget)
```

AST · строки 929–939

```
931 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
932 Если (!ensure(Player))
934   Возвращает FReply::Unhandled()
937 Вызывает Player->PlayItem(ItemWidget.GetItem())
938 Возвращает FReply::Handled()
```

<a id="sym-904964"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_PlayReverse

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 942 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_PlayReverse(SSequencerPlaylistItemWidget & ItemWidget)
```

AST · строки 942–952

```
944 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
945 Если (!ensure(Player))
947   Возвращает FReply::Unhandled()
950 Вызывает Player->PlayItem(ItemWidget.GetItem(), ESequencerPlaylistPlaybackDirection::Reverse)
951 Возвращает FReply::Handled()
```

<a id="sym-904965"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Pause

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 955 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Pause(SSequencerPlaylistItemWidget & ItemWidget)
```

AST · строки 955–965

```
957 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
958 Если (!ensure(Player))
960   Возвращает FReply::Unhandled()
963 Вызывает Player->PauseItem(ItemWidget.GetItem())
964 Возвращает FReply::Handled()
```

<a id="sym-904966"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Stop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 968 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Stop(SSequencerPlaylistItemWidget & ItemWidget)
```

AST · строки 968–978

```
970 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
971 Если (!ensure(Player))
973   Возвращает FReply::Unhandled()
976 Вызывает Player->StopItem(ItemWidget.GetItem())
977 Возвращает FReply::Handled()
```

<a id="sym-904967"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Reset

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 981 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Reset(SSequencerPlaylistItemWidget & ItemWidget)
```

AST · строки 981–991

```
983 Объявляет — USequencerPlaylistPlayer* Player = WeakPlayer.Get();
984 Если (!ensure(Player))
986   Возвращает FReply::Unhandled()
989 Вызывает Player->ResetItem(ItemWidget.GetItem())
990 Возвращает FReply::Handled()
```

<a id="sym-904968"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Remove

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 994 · function

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Remove(SSequencerPlaylistItemWidget & ItemWidget)
```

AST · строки 994–1008

```
996 Объявляет — USequencerPlaylist* Playlist = GetCheckedPlaylist();
997 Если (!Playlist)
999   Возвращает FReply::Unhandled()
1002 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSequenceTransaction", "Remove Sequence Item From Playlist"));
1003 Вызывает Playlist->Modify()
1005 Вызывает ensure(Playlist->Items.RemoveSingle(ItemWidget.GetItem()))
1006 Вызывает RegenerateRows()
1007 Возвращает FReply::Handled()
```

<a id="sym-904969"></a>

## SSequencerPlaylistPanel::HandleItemDetailsIsPropertyVisible

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1011 · function

```
bool SSequencerPlaylistPanel::HandleItemDetailsIsPropertyVisible(const FPropertyAndParent & PropertyAndParent)
```

AST · строки 1011–1035

```
1013 Объявляет — static TMap<FName, FName> PropertyNameToColumnName;
1014 Объявляет — static bool bMapInitialized = false;
1015 Если (bMapInitialized == false)
1017   Вызывает PropertyNameToColumnName.Add("Sequence", ColumnName_Items)
1019   Вызывает PropertyNameToColumnName.Add("StartFrameOffset", ColumnName_Offset)
1020   Вызывает PropertyNameToColumnName.Add("EndFrameOffset", ColumnName_Offset)
1021   Вызывает PropertyNameToColumnName.Add("NumLoops", ColumnName_Loop)
1023   Записывает в bMapInitialized значение true
1026 Если (const FName* ColumnName = PropertyNameToColumnName.Find(PropertyAndParent.Property.GetFName()))
1028   Если (ItemListView->GetHeaderRow()->IsColumnVisible(*ColumnName))
1030     Возвращает false
1034 Возвращает true
```

<a id="sym-904970"></a>

## SSequencerPlaylistPanel::HandleCanAcceptDrop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1038 · function

```
TOptional<EItemDropZone> SSequencerPlaylistPanel::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FSequencerPlaylistRowData> RowData)
```

AST · строки 1038–1047

```
1040 Объявляет — TSharedPtr<FSequencerPlaylistItemDragDropOp> DragDropOperation = DragDropEvent.GetOperationAs<FSequencerPlaylistItemDragDropOp>();
1041 Если (DragDropOperation.IsValid())
1043   Возвращает DropZone == EItemDropZone::OntoItem ? EItemDropZone::BelowItem : DropZone
1046 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-904971"></a>

## SSequencerPlaylistPanel::HandleAcceptDrop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1050 · function

```
FReply SSequencerPlaylistPanel::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FSequencerPlaylistRowData> RowData)
```

AST · строки 1050–1099

```
1052 Объявляет — USequencerPlaylist* Playlist = GetCheckedPlaylist();
1053 Если (!Playlist)
1055   Возвращает FReply::Unhandled()
1058 Объявляет — TSharedPtr<FSequencerPlaylistItemDragDropOp> Operation = DragDropEvent.GetOperationAs<FSequencerPlaylistItemDragDropOp>();
1059 Если (Operation.IsValid())
1064   Если (ensure(Operation->SelectedItems.Num() == 1))
1066     Объявляет — const int32 SrcIndex = Operation->SelectedItems[0]->PlaylistIndex;
1067     Объявляет — const int32 DropTargetIndex = RowData->PlaylistIndex;
1069     Если (SrcIndex == DropTargetIndex)
1071       Возвращает FReply::Handled()
1074     Объявляет — int32 DestIndexAdjustment = 0;
1075     Если (DropZone == EItemDropZone::BelowItem)
1077       Обновляет DestIndexAdjustment операцией += с 1
1080     Если (SrcIndex < DropTargetIndex)
1082       Обновляет DestIndexAdjustment операцией -= с 1
1085     Объявляет — const int32 DestIndex = DropTargetIndex + DestIndexAdjustment;
1086     Объявляет — TArray<TObjectPtr<USequencerPlaylistItem>>& Items = Playlist->Items;
1087     Если (ensure(Items.IsValidIndex(SrcIndex)) && ensure(Items.IsValidIndex(DestIndex)))
1089       Объявляет — USequencerPlaylistItem* ItemToMove = Items[SrcIndex];
1090       Вызывает Items.RemoveAt(SrcIndex)
1091       Вызывает Items.Insert(ItemToMove, DestIndex)
1092       Вызывает RegenerateRows()
1093       Возвращает FReply::Handled()
1098 Возвращает FReply::Unhandled()
```

<a id="sym-904972"></a>

## SSequencerPlaylistPanel::OnConcertSessionStartup

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1102 · function

```
void SSequencerPlaylistPanel::OnConcertSessionStartup(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 1102–1108

```
1104 Если (ensure(HeaderRow))
1106   Вызывает HeaderRow->SetShowGeneratedColumn(ColumnName_Preload, true)
```

<a id="sym-904973"></a>

## SSequencerPlaylistPanel::OnConcertSessionShutdown

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1110 · function

```
void SSequencerPlaylistPanel::OnConcertSessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 1110–1116

```
1112 Если (ensure(HeaderRow))
1114   Вызывает HeaderRow->SetShowGeneratedColumn(ColumnName_Preload, false)
```

<a id="sym-904974"></a>

## FSequencerPlaylistItemDragDropOp::New

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1119 · function

```
TSharedRef<FSequencerPlaylistItemDragDropOp> FSequencerPlaylistItemDragDropOp::New(const TArray<TSharedPtr<FSequencerPlaylistRowData>> & InSelectedItems)
```

AST · строки 1119–1143

```
1121 Объявляет — TSharedRef<FSequencerPlaylistItemDragDropOp> Operation = MakeShared<FSequencerPlaylistItemDragDropOp>();
1123 Записывает в Operation->SelectedItems значение InSelectedItems
1125 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
1126 Записывает в Operation->Decorator значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("ItemDragHint", "Move {0} {0}|plural(one=item,other=items)"), InSelectedItems.Num())) ] ]
1140 Вызывает Operation->Construct()
1142 Возвращает Operation
```

<a id="sym-904975"></a>

## FSequencerPlaylistItemDragDropOp::~FSequencerPlaylistItemDragDropOp

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1146 · function

```
FSequencerPlaylistItemDragDropOp::~FSequencerPlaylistItemDragDropOp()
```

AST · строки 1146–1148

```
1147 Пустое тело функции.
```

<a id="sym-904976"></a>

## SSequencerPlaylistItemWidget::Construct

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1158 · function

```
void SSequencerPlaylistItemWidget::Construct(const FArguments & InArgs,TSharedPtr<FSequencerPlaylistRowData> InRowData,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 1158–1185

```
1160 Вызывает check(InRowData && InRowData->WeakItem.IsValid())
1161 Записывает в RowData значение InRowData
1163 Записывает в LoopMode значение InRowData->WeakItem->NumLoops == 0 ? ELoopMode::None : ELoopMode::Finite
1165 Записывает в PlayMode значение InArgs._PlayMode
1166 Записывает в IsPlaying значение InArgs._IsPlaying
1167 Записывает в IsPaused значение InArgs._IsPaused
1169 Записывает в PlayClickedDelegate значение InArgs._OnPlayClicked
1170 Записывает в PlayReverseClickedDelegate значение InArgs._OnPlayReverseClicked
1171 Записывает в PauseClickedDelegate значение InArgs._OnPauseClicked
1172 Записывает в StopClickedDelegate значение InArgs._OnStopClicked
1173 Записывает в ResetClickedDelegate значение InArgs._OnResetClicked
1174 Записывает в RemoveClickedDelegate значение InArgs._OnRemoveClicked
1176 Записывает в IsPropertyVisibleDelegate значение InArgs._OnIsPropertyVisible
1178 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .OnDragDetected(this, &SSequencerPlaylistItemWidget::HandleDragDetected) .Style(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.ItemRow") , OwnerTableView)
```

<a id="sym-904977"></a>

## SSequencerPlaylistItemWidget::ConstructChildren

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1188 · function

```
void SSequencerPlaylistItemWidget::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 1188–1313

```
1192 Записывает в Content значение InContent
1194 Операция — ChildSlot .Padding(InPadding) [ SNew(SOverlay) + SOverlay::Slot() .Padding(1.0f) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.ItemRow.BackgroundOuter")) ] + SOverlay::Slot() .Padding(8.0f, 4.0f) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.ItemRow.BackgroundInner")) ] + SOverlay::Slot() .Padding(0.0f, 4.0f) [ InContent ] + SOverlay::Slot() .Padding(1.0f) [ SNew(SImage) .Visibility(this, &SSequencerPlaylistItemWidget::GetRowDimmingVisibility) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Item.Dim")) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SSequencerPlaylistItemWidget::GetPlayModeTransportVisibility) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.PlayReverse") .ContentPadding(6.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { return PlayReverseClickedDelegate.Execute(*this); }) .ToolTipText(PlayReverseItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.PlayReverse")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Pause") .ContentPadding(6.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { return PauseClickedDelegate.Execute(*this); }) .ToolTipText(PauseItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Pause")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Play") .ContentPadding(6.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { return PlayClickedDelegate.Execute(*this); }) .ToolTipText(PlayItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Play")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Stop") .ContentPadding(6.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { return StopClickedDelegate.Execute(*this); }) .ToolTipText(StopItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Stop")) .DesiredSizeOverride(FVector2D(18.0f, 18.0f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.TransportButton.Reset") .ContentPadding(6.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { return ResetClickedDelegate.Execute(*this); }) .ToolTipText(ResetItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Reset")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
1312 Записывает в InnerContentSlot значение &ChildSlot.AsSlot()
```

<a id="sym-904978"></a>

## SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930a02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1236 · function

```
SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930a02()
```

Лямбда AST · строки 1236–1236

```
1236 Захват лямбды — [this]
1236 Возвращает PlayReverseClickedDelegate.Execute(*this)
```

<a id="sym-904979"></a>

## SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930b02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1252 · function

```
SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930b02()
```

Лямбда AST · строки 1252–1252

```
1252 Захват лямбды — [this]
1252 Возвращает PauseClickedDelegate.Execute(*this)
```

<a id="sym-904980"></a>

## SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930c02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1268 · function

```
SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930c02()
```

Лямбда AST · строки 1268–1268

```
1268 Захват лямбды — [this]
1268 Возвращает PlayClickedDelegate.Execute(*this)
```

<a id="sym-904981"></a>

## SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930d02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1284 · function

```
SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930d02()
```

Лямбда AST · строки 1284–1284

```
1284 Захват лямбды — [this]
1284 Возвращает StopClickedDelegate.Execute(*this)
```

<a id="sym-904982"></a>

## SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930e02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1301 · function

```
SSequencerPlaylistItemWidget::ConstructChildren::__anon2e9f9e930e02()
```

Лямбда AST · строки 1301–1301

```
1301 Захват лямбды — [this]
1301 Возвращает ResetClickedDelegate.Execute(*this)
```

<a id="sym-904983"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1316 · function

```
TSharedRef<SWidget> SSequencerPlaylistItemWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1316–1672

```
1318 Объявляет — USequencerPlaylistItem* Item = GetItem();
1320 Если (!ensure(Item))
1322   Возвращает SNullWidget::NullWidget
1325 Объявляет — TWeakObjectPtr<USequencerPlaylistItem> WeakItem = Item;
1327 Объявляет — static const FName PropertyEditorModuleName("PropertyEditor");
1328 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditorModuleName);
1329 Объявляет — FSinglePropertyParams SinglePropParams;
1330 Записывает в SinglePropParams.NamePlacement значение EPropertyNamePlacement::Hidden
1332 Если (ColumnName == SSequencerPlaylistPanel::ColumnName_HoverTransport)
1334   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(12.0f, 4.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.HoverTransport.PlayReverse") .ContentPadding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this]() { return (IsHovered() && !InPlayMode()) ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked_Lambda([this]() { return PlayReverseClickedDelegate.Execute(*this); }) .ToolTipText(PlayReverseItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.PlayReverse.Small")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.HoverTransport.Play") .ContentPadding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this]() { return (IsHovered() && !InPlayMode()) ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked_Lambda([this]() { return PlayClickedDelegate.Execute(*this); }) .ToolTipText(PlayItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Play.Small")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .Padding(12.0f, 2.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.HoverTransport.Stop") .ContentPadding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this]() { return (IsPlaying.Get() || (IsHovered() && !InPlayMode())) ? EVisibility::Visible : EVisibility::Hidden; }) .ForegroundColor_Lambda([this]() { return IsPlaying.Get() ? FStyleColors::AccentRed : FSlateColor::UseStyle(); }) .OnClicked_Lambda([this]() { return StopClickedDelegate.Execute(*this); }) .ToolTipText(StopItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Stop.Small")) .DesiredSizeOverride(FVector2D(14.0f, 14.0f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FSequencerPlaylistsStyle::Get(), "SequencerPlaylists.HoverTransport.Reset") .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 1.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this]() { return (IsHovered() && !InPlayMode()) ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked_Lambda([this]() { return ResetClickedDelegate.Execute(*this); }) .ToolTipText(ResetItemTooltipText) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Reset.Small")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
1417 Если (ColumnName == SSequencerPlaylistPanel::ColumnName_Items)
1419   Объявляет — USequencerPlaylistItem_Sequence* SequenceItem = CastChecked<USequencerPlaylistItem_Sequence>(Item);
1422   Объявляет — TSharedPtr<ISinglePropertyView> PropView = PropertyEditorModule.CreateSingleProperty(SequenceItem, USequencerPlaylistItem_Sequence::GetSequencePropertyName(), SinglePropParams);
1426   Возвращает SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) [ PropView.ToSharedRef() ]
1433 Если (ColumnName == SSequencerPlaylistPanel::ColumnName_Offset)
1435   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .ToolTipText(LOCTEXT("StartFrameOffsetTooltip", "Number of frames by which to clip the in point of sections played from this item. Will also affect the first frame for hold.")) .MinSliderValue(0) .MaxSliderValue(this, &SSequencerPlaylistItemWidget::GetItemLengthDisplayFrames) .Value(TAttribute<TOptional<int32>>::CreateLambda([WeakItem]() { return WeakItem.IsValid() ? WeakItem->StartFrameOffset : TOptional<int32>(); })) .OnValueChanged_Lambda([WeakItem](int32 NewValue) { if (WeakItem.IsValid()) { WeakItem->StartFrameOffset = NewValue; } }) .OnValueCommitted_Lambda([WeakItem](int32 NewValue, ETextCommit::Type) { if (WeakItem.IsValid()) { WeakItem->StartFrameOffset = NewValue; } }) ] + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .ToolTipText(LOCTEXT("EndFrameOffsetTooltip", "Number of frames by which to clip the out point of sections played from this item.")) .MinSliderValue(0) .MaxSliderValue(this, &SSequencerPlaylistItemWidget::GetItemLengthDisplayFrames) .Value(TAttribute<TOptional<int32>>::CreateLambda([WeakItem]() { return WeakItem.IsValid() ? WeakItem->EndFrameOffset : TOptional<int32>(); })) .OnValueChanged_Lambda([WeakItem](int32 NewValue) { if (WeakItem.IsValid()) { WeakItem->EndFrameOffset = NewValue; } }) .OnValueCommitted_Lambda([WeakItem](int32 NewValue, ETextCommit::Type) { if (WeakItem.IsValid()) { WeakItem->EndFrameOffset = NewValue; } }) ]
1482 Если (ColumnName == SSequencerPlaylistPanel::ColumnName_Pause)
1484   Объявляет — TSharedRef<SWidget> PauseToggle = SNew(SCheckBox) .Padding(FMargin(4.0f, 2.0f)) .HAlign(HAlign_Center) .ToolTipText(LOCTEXT("TogglePauseTooltip", "Enable or disable pause. Pause will infinitely hold the first frame of this item until manually played. Items are put into a pause state at the start of a take, or manually by hitting \"Reset.\"")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([this]() { return IsPaused.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InState) { PauseClickedDelegate.Execute(*this); }) [ SNew(SImage) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Pause")) .ColorAndOpacity(FSlateColor::UseForeground()) ];
1497   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 1.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ PauseToggle ] + SVerticalBox::Slot() [ SNullWidget::NullWidget ]
1510 Если (ColumnName == SSequencerPlaylistPanel::ColumnName_Loop)
1512   Объявляет — TSharedRef<SWidget> LoopModeCombo = SNew(SComboButton) .ContentPadding(0) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("LoopModeComboTooltip", "Toggle between looping a specified number of times or not looping.")) .OnGetMenuContent_Lambda([this]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry( LOCTEXT("LoopModeNone", "No Loop"), LOCTEXT("LoopModeNoneTooltip", "No Loop"), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.Loop.Disabled"), FUIAction( FExecuteAction::CreateLambda([this]() { SetLoopMode(ELoopMode::None); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return LoopMode == ELoopMode::None ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check ); MenuBuilder.AddMenuEntry( // U+1D62F = "Mathematical Sans-Serif Italic Small N" LOCTEXT("LoopModeFinite", "Loop [\U0001D62F] Times"), LOCTEXT("LoopModeFiniteTooltip", "Loop [\U0001D62F] Times"), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.Loop.Finite"), FUIAction( FExecuteAction::CreateLambda([this]() { SetLoopMode(ELoopMode::Finite); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return LoopMode == ELoopMode::Finite ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check ); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this]() -> const FSlateBrush* { switch (LoopMode) { case ELoopMode::None: return FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Loop.Disabled"); case ELoopMode::Finite: return FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Loop.Finite"); default: checkNoEntry(); return nullptr; } }) ] ];
1565   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LoopModeCombo ] + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .ToolTipText(LOCTEXT("LoopCountTooltip", "Number of times to loop before stopping. A value of 1 will result in a sequence playing twice before stopping.")) .Value(TAttribute<TOptional<int32>>::CreateLambda([WeakItem]() { return WeakItem.IsValid() ? WeakItem->NumLoops : TOptional<int32>(); })) .Visibility_Lambda([this]() { return LoopMode == ELoopMode::Finite ? EVisibility::Visible : EVisibility::Hidden; }) .OnValueChanged_Lambda([WeakItem](int32 NewValue) { if (WeakItem.IsValid()) { WeakItem->NumLoops = NewValue; } }) .OnValueCommitted_Lambda([WeakItem](int32 NewValue, ETextCommit::Type) { if (WeakItem.IsValid()) { WeakItem->NumLoops = NewValue; } }) ] ] + SVerticalBox::Slot() [ SNullWidget::NullWidget ]
1603 Если (ColumnName == SSequencerPlaylistPanel::ColumnName_Preload)
1605   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.18")) .Text(FEditorFontGlyphs::Circle) .ColorAndOpacity_Lambda([this, WeakItem]() { USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>(); USequencerPlaylistItem_Sequence* SeqItem = Cast<USequencerPlaylistItem_Sequence>(WeakItem); const bool bHasSession = Subsystem ? Subsystem->GetWeakSession().IsValid() : false; if (bHasSession && SeqItem) { const FTopLevelAssetPath SeqPath(SeqItem->GetSequence()); TPair<EConcertSequencerPreloadStatus, FText> Status = Subsystem->GetPreloadStatusForSequence(SeqPath); switch (Status.Key) { case EConcertSequencerPreloadStatus::Succeeded: return FSlateColor(EStyleColor::Success); case EConcertSequencerPreloadStatus::Pending: return FSlateColor(EStyleColor::Warning); } } return FSlateColor(EStyleColor::Error); }) .ToolTipText_Lambda([this, WeakItem]() { USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>(); USequencerPlaylistItem_Sequence* SeqItem = Cast<USequencerPlaylistItem_Sequence>(WeakItem); const bool bHasSession = Subsystem ? Subsystem->GetWeakSession().IsValid() : false; if (bHasSession && SeqItem) { const FTopLevelAssetPath SeqPath(SeqItem->GetSequence()); TPair<EConcertSequencerPreloadStatus, FText> Status = Subsystem->GetPreloadStatusForSequence(SeqPath); return Status.Value; } return FText::GetEmpty(); }) ]
1644 Если (ColumnName == SSequencerPlaylistPanel::ColumnName_HoverDetails)
1646   Возвращает SAssignNew(DetailsAnchor, SMenuAnchor) .Padding(FMargin(0.0f, 0.0f, 8.0f, 0.0f)) .Placement(MenuPlacement_MenuLeft) .OnGetMenuContent(this, &SSequencerPlaylistItemWidget::EnsureSelectedAndBuildContextMenu) [ SNew(SBox) .HeightOverride(24.0f) .WidthOverride(18.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(0) .OnClicked_Lambda([this]() { DetailsAnchor->SetIsOpen(!DetailsAnchor->IsOpen()); return FReply::Handled(); }) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Visibility_Lambda([this]() { return IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Ellipsis")) ] ] ]
1671 Возвращает SNullWidget::NullWidget
```

<a id="sym-904984"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e930f02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1347 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e930f02()
```

Лямбда AST · строки 1347–1347

```
1347 Захват лямбды — [this]
1347 Возвращает (IsHovered() && !InPlayMode()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-904985"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931002

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1348 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931002()
```

Лямбда AST · строки 1348–1348

```
1348 Захват лямбды — [this]
1348 Возвращает PlayReverseClickedDelegate.Execute(*this)
```

<a id="sym-904986"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931102

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1364 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931102()
```

Лямбда AST · строки 1364–1364

```
1364 Захват лямбды — [this]
1364 Возвращает (IsHovered() && !InPlayMode()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-904987"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931202

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1365 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931202()
```

Лямбда AST · строки 1365–1365

```
1365 Захват лямбды — [this]
1365 Возвращает PlayClickedDelegate.Execute(*this)
```

<a id="sym-904988"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931302

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1386 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931302()
```

Лямбда AST · строки 1386–1386

```
1386 Захват лямбды — [this]
1386 Возвращает (IsPlaying.Get() || (IsHovered() && !InPlayMode())) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-904989"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931402

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1387 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931402()
```

Лямбда AST · строки 1387–1387

```
1387 Захват лямбды — [this]
1387 Возвращает IsPlaying.Get() ? FStyleColors::AccentRed : FSlateColor::UseStyle()
```

<a id="sym-904990"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931502

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1388 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931502()
```

Лямбда AST · строки 1388–1388

```
1388 Захват лямбды — [this]
1388 Возвращает StopClickedDelegate.Execute(*this)
```

<a id="sym-904991"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931602

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1405 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931602()
```

Лямбда AST · строки 1405–1405

```
1405 Захват лямбды — [this]
1405 Возвращает (IsHovered() && !InPlayMode()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-904992"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931702

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1406 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931702()
```

Лямбда AST · строки 1406–1406

```
1406 Захват лямбды — [this]
1406 Возвращает ResetClickedDelegate.Execute(*this)
```

<a id="sym-904993"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931802

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1444 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931802()
```

Лямбда AST · строки 1444–1444

```
1444 Захват лямбды — [WeakItem]
1444 Возвращает WeakItem.IsValid() ? WeakItem->StartFrameOffset : TOptional<int32>()
```

<a id="sym-904994"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931902

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1445 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931902(int32 NewValue)
```

Лямбда AST · строки 1445–1450

```
1445 Захват лямбды — [WeakItem]
1446 Если (WeakItem.IsValid())
1448   Записывает в WeakItem->StartFrameOffset значение NewValue
```

<a id="sym-904995"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931a02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1451 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931a02(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 1451–1456

```
1451 Захват лямбды — [WeakItem]
1452 Если (WeakItem.IsValid())
1454   Записывает в WeakItem->StartFrameOffset значение NewValue
```

<a id="sym-904996"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931b02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1466 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931b02()
```

Лямбда AST · строки 1466–1466

```
1466 Захват лямбды — [WeakItem]
1466 Возвращает WeakItem.IsValid() ? WeakItem->EndFrameOffset : TOptional<int32>()
```

<a id="sym-904997"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931c02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1467 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931c02(int32 NewValue)
```

Лямбда AST · строки 1467–1472

```
1467 Захват лямбды — [WeakItem]
1468 Если (WeakItem.IsValid())
1470   Записывает в WeakItem->EndFrameOffset значение NewValue
```

<a id="sym-904998"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931d02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1473 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931d02(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 1473–1478

```
1473 Захват лямбды — [WeakItem]
1474 Если (WeakItem.IsValid())
1476   Записывает в WeakItem->EndFrameOffset значение NewValue
```

<a id="sym-904999"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931e02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1489 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931e02()
```

Лямбда AST · строки 1489–1489

```
1489 Захват лямбды — [this]
1489 Возвращает IsPaused.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-905000"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931f02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1490 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e931f02(ECheckBoxState InState)
```

Лямбда AST · строки 1490–1490

```
1490 Захват лямбды — [this]
1490 Вызывает PauseClickedDelegate.Execute(*this)
```

