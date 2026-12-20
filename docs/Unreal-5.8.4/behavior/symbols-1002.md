# Записи 1001001–1002000

[По модулям](README.md) · [Предыдущий том](symbols-1001.md) · [Следующий том](symbols-1003.md)

<a id="sym-1001001"></a>

## UK2Node_PlayMontage::GetNodeTitle

Source/Editor/AnimGraph/Public/K2Node_PlayMontage.h, строка 25 · prototype

```
FText UK2Node_PlayMontage::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999176)

<a id="sym-1001002"></a>

## UK2Node_PlayMontage::GetPinHoverText

Source/Editor/AnimGraph/Public/K2Node_PlayMontage.h, строка 26 · prototype

```
void UK2Node_PlayMontage::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999178)

<a id="sym-1001003"></a>

## UK2Node_PlayMontage::GetMenuCategory

Source/Editor/AnimGraph/Public/K2Node_PlayMontage.h, строка 30 · prototype

```
FText UK2Node_PlayMontage::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999177)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1001004"></a>

## UK2Node_TransitionRuleGetter::AllocateDefaultPins

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 59 · prototype

```
void UK2Node_TransitionRuleGetter::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1000.md#sym-999180)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-1001005"></a>

## UK2Node_TransitionRuleGetter::PreloadRequiredAssets

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 60 · prototype

```
void UK2Node_TransitionRuleGetter::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-1000.md#sym-999181)

<a id="sym-1001006"></a>

## UK2Node_TransitionRuleGetter::GetNodeTitle

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 61 · prototype

```
FText UK2Node_TransitionRuleGetter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999183)

<a id="sym-1001007"></a>

## UK2Node_TransitionRuleGetter::GetTooltipText

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 62 · prototype

```
FText UK2Node_TransitionRuleGetter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999195)

<a id="sym-1001008"></a>

## UK2Node_TransitionRuleGetter::ShowPaletteIconOnNode

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 63 · function

```
bool UK2Node_TransitionRuleGetter::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1001009"></a>

## UK2Node_TransitionRuleGetter::CanCreateUnderSpecifiedSchema

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 64 · prototype

```
bool UK2Node_TransitionRuleGetter::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999196)

<a id="sym-1001010"></a>

## UK2Node_TransitionRuleGetter::IsActionFilteredOut

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 65 · prototype

```
bool UK2Node_TransitionRuleGetter::IsActionFilteredOut(FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-1000.md#sym-999198)

<a id="sym-1001011"></a>

## UK2Node_TransitionRuleGetter::GetMenuActions

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 69 · prototype

```
void UK2Node_TransitionRuleGetter::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999194)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-1001012"></a>

## UK2Node_TransitionRuleGetter::IsNodePure

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 70 · function

```
bool UK2Node_TransitionRuleGetter::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-1001013"></a>

## UK2Node_TransitionRuleGetter::GetOutputPin

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 74 · prototype

```
UEdGraphPin * UK2Node_TransitionRuleGetter::GetOutputPin() const
```

[Разбор связанной реализации](symbols-1000.md#sym-999200)

Комментарий исходника

```
@todo document
```

<a id="sym-1001014"></a>

## UK2Node_TransitionRuleGetter::GetFriendlyName

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 77 · prototype

```
FText UK2Node_TransitionRuleGetter::GetFriendlyName(ETransitionGetter::Type TypeID)
```

[Разбор связанной реализации](symbols-1000.md#sym-999182)

Комментарий исходника

```
@todo document
```

<a id="sym-1001015"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 81 · prototype

```
void UK2Node_TransitionRuleGetter::GetStateSpecificAnimGraphSchemaMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const UAnimBlueprint * AnimBlueprint,UAnimStateNode * StateNode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999184)

Комментарий исходника

```
Helper function for GetStateSpecificMenuActions, finds actions for AnimBlueprint states that can be used in AnimGraphSchema graphs
```

<a id="sym-1001016"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 84 · prototype

```
void UK2Node_TransitionRuleGetter::GetStateSpecificAnimTransitionSchemaMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const UAnimBlueprint * AnimBlueprint,UAnimStateNode * StateNode) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999187)

Комментарий исходника

```
Helper function for GetStateSpecificMenuActions, finds actions for AnimBlueprint states that can be used in AnimTransitionSchema graphs
```

<a id="sym-1001017"></a>

## UK2Node_TransitionRuleGetter::GetStateSpecificMenuActions

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 87 · prototype

```
void UK2Node_TransitionRuleGetter::GetStateSpecificMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const UAnimBlueprint * AnimBlueprint) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999190)

Комментарий исходника

```
Helper function for GetMenuActions, goes through all states in an AnimBlueprint and finds possible actions
```

<a id="sym-1001018"></a>

## UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions

Source/Editor/AnimGraph/Public/K2Node_TransitionRuleGetter.h, строка 90 · prototype

```
void UK2Node_TransitionRuleGetter::GetNonStateSpecificMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1000.md#sym-999191)

Комментарий исходника

```
Helper function for GetMenuActions, generates non-state specific actions that use this node
```

<a id="sym-1001019"></a>

## FAnimGraphConnectionDrawingPolicy::FAnimGraphConnectionDrawingPolicy

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 39 · function

```
FAnimGraphConnectionDrawingPolicy::FAnimGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 39–42

```
40 Инициализирует — : FKismetConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
41 Пустое тело функции.
```

<a id="sym-1001020"></a>

## FAnimGraphConnectionDrawingPolicy::TreatWireAsExecutionPin

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 44 · function

```
bool FAnimGraphConnectionDrawingPolicy::TreatWireAsExecutionPin(UEdGraphPin * InputPin,UEdGraphPin * OutputPin) const
```

AST · строки 44–49

```
46 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
48 Возвращает (InputPin != NULL) && (Schema->IsPosePin(OutputPin->PinType))
```

<a id="sym-1001021"></a>

## FAnimGraphConnectionDrawingPolicy::BuildExecutionRoadmap

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 51 · function

```
void FAnimGraphConnectionDrawingPolicy::BuildExecutionRoadmap()
```

AST · строки 51–104

```
53 Если (UAnimBlueprint* TargetBP = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(GraphObj)))
55   Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintClass = (UAnimBlueprintGeneratedClass*)(*(TargetBP->GeneratedClass));
57   Если (TargetBP->GetObjectBeingDebugged() == NULL)
59     Завершает вызов без значения
62   Объявляет — FAnimBlueprintDebugData& DebugInfo = AnimBlueprintClass->GetAnimBlueprintDebugData();
63   Цикл — for (auto VisitIt = DebugInfo.UpdatedNodesThisFrame.CreateIterator(); VisitIt; ++VisitIt)
65     Объявляет — const FAnimBlueprintDebugData::FNodeVisit& VisitRecord = *VisitIt;
67     Объявляет — const int32 NumAnimNodeProperties = AnimBlueprintClass->GetAnimNodeProperties().Num();
68     Если ((VisitRecord.SourceID >= 0) && (VisitRecord.SourceID < NumAnimNodeProperties) && (VisitRecord.TargetID >= 0) && (VisitRecord.TargetID < NumAnimNodeProperties))
70       Объявляет — const int32 ReverseSourceID = NumAnimNodeProperties - 1 - VisitRecord.SourceID;
71       Объявляет — const int32 ReverseTargetID = NumAnimNodeProperties - 1 - VisitRecord.TargetID;
73       Если (const UAnimGraphNode_Base* SourceNode = Cast<const UAnimGraphNode_Base>(DebugInfo.NodePropertyIndexToNodeMap.FindRef(ReverseSourceID)))
75         Если (const UAnimGraphNode_Base* TargetNode = Cast<const UAnimGraphNode_Base>(DebugInfo.NodePropertyIndexToNodeMap.FindRef(ReverseTargetID)))
77           Объявляет — UEdGraphPin* PoseNet = NULL;
79           Объявляет — UAnimationGraphSchema const* AnimSchema = GetDefault<UAnimationGraphSchema>();
80           Цикл — for (int32 PinIndex = 0; PinIndex < TargetNode->Pins.Num(); ++PinIndex)
82             Объявляет — UEdGraphPin* Pin = TargetNode->Pins[PinIndex];
83             Вызывает check(Pin)
84             Если (AnimSchema->IsPosePin(Pin->PinType) && (Pin->Direction == EGPD_Output))
86               Записывает в PoseNet значение Pin
87               Выходит из ближайшего цикла или switch — break;
91           Если (PoseNet != NULL)
94             Объявляет — FExecPairingMap& Predecessors = PredecessorPins.FindOrAdd((UEdGraphNode*)SourceNode);
95             Объявляет — FTimePair& Timings = Predecessors.FindOrAdd(PoseNet);
96             Записывает в Timings.PredExecTime значение 0.0
97             Записывает в Timings.ThisExecTime значение FMath::Clamp(VisitRecord.Weight, 0.f, 1.f)
```

<a id="sym-1001022"></a>

## FAnimGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 106 · function

```
void FAnimGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

AST · строки 106–132

```
108 Вызывает FKismetConnectionDrawingPolicy::BuildPinToPinWidgetMap(InPinGeometries)
111 Вызывает PinAttributes.Reset()
112 Объявляет — bool bFoundPanelZoom = false;
113 Записывает в PanelZoom значение 1.0f
115 Перебор — for(const TPair<UEdGraphPin*, TSharedPtr<SGraphPin>>& PinWidgetPair : PinToPinWidgetMap)
117   Если (PinWidgetPair.Key->Direction == EGPD_Output && UAnimationGraphSchema::IsPosePin(PinWidgetPair.Key->PinType) && PinWidgetPair.Key->GetOwningNode()->IsA<UAnimGraphNode_Base>())
120     Вызывает check(PinWidgetPair.Value->GetType() == TEXT("SGraphPinPose"))
121     Объявляет — TSharedPtr<SGraphPinPose> PosePin = StaticCastSharedPtr<SGraphPinPose>(PinWidgetPair.Value);
123     Вызывает PinAttributes.Add(PinWidgetPair.Key, PosePin->GetAttributeInfo())
125     Если (!bFoundPanelZoom)
127       Записывает в PanelZoom значение PosePin->GetZoomAmount()
128       Записывает в bFoundPanelZoom значение true
```

<a id="sym-1001023"></a>

## FAnimGraphConnectionDrawingPolicy::DetermineStyleOfExecWire

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 134 · function

```
void FAnimGraphConnectionDrawingPolicy::DetermineStyleOfExecWire(float & Thickness,FLinearColor & WireColor,bool & bDrawBubbles,const FTimePair & Times)
```

AST · строки 134–146

```
137 Объявляет — const double BlendWeight = Times.ThisExecTime;
139 Объявляет — const float HeavyBlendThickness = AttackWireThickness;
140 Объявляет — const float LightBlendThickness = SustainWireThickness;
142 Записывает в Thickness значение FMath::Lerp<float>(LightBlendThickness, HeavyBlendThickness, BlendWeight)
143 Записывает в WireColor значение WireColor * static_cast<float>(BlendWeight * 0.5 + 0.5)
145 Записывает в bDrawBubbles значение true
```

<a id="sym-1001024"></a>

## FAnimGraphConnectionDrawingPolicy::DrawConnection

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 148 · function

```
void FAnimGraphConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2f & Start,const FVector2f & End,const FConnectionParams & Params)
```

AST · строки 148–295

```
150 Объявляет — bool bCompositeWire = false;
153 Если (Params.AssociatedPin1 && Params.AssociatedPin2)
155   Если (UAnimationGraphSchema::IsPosePin(Params.AssociatedPin1->PinType))
158     Объявляет — UEdGraphPin* UsePin1 = Params.AssociatedPin1;
159     Если (Params.AssociatedPin1->GetOwningNode()->IsA<UK2Node_Knot>())
161       Записывает в UsePin1 значение FBlueprintEditorUtils::FindFirstCompilerRelevantLinkedPin(Params.AssociatedPin1)
164     Объявляет — UEdGraphPin* UsePin2 = Params.AssociatedPin2;
165     Если (Params.AssociatedPin2->GetOwningNode()->IsA<UK2Node_Knot>())
167       Записывает в UsePin2 значение FBlueprintEditorUtils::FindFirstCompilerRelevantLinkedPin(Params.AssociatedPin2)
170     Если (UsePin1 && UsePin2)
172       Объявляет — UAnimGraphNode_Base* Node1 = Cast<UAnimGraphNode_Base>(UsePin1->GetOwningNode());
173       Объявляет — UAnimGraphNode_Base* Node2 = Cast<UAnimGraphNode_Base>(UsePin2->GetOwningNode());
174       Если (Node1 && Node2)
176         Объявляет — const TArrayView<const SGraphPinPose::FAttributeInfo>& AdditionalAttributeInfo = PinAttributes.FindRef(UsePin1);
178         Если (AdditionalAttributeInfo.Num() > 0)
180           Объявляет — const float MaxAttributeWireThickness = 3.0f;
181           Объявляет — const float MinAttributeWireThickness = 1.0f;
182           Объявляет — const float MaxWireGap = 2.0f;
183           Объявляет — const float MinWireGap = 0.5f;
186           Объявляет — const float ZoomLevelAlpha = FMath::GetMappedRangeValueClamped(TRange<float>(0.375f, 1.0f), TRange<float>(0.0f, 1.0f), PanelZoom);
187           Объявляет — const float AttributeWireThickness = FMath::Lerp(MinAttributeWireThickness, MaxAttributeWireThickness, ZoomLevelAlpha);
188           Объявляет — const float WireGap = FMath::Lerp(MinWireGap, MaxWireGap, ZoomLevelAlpha);
190           Объявляет — const FVector2f& P0 = Start;
191           Объявляет — const FVector2f& P1 = End;
193           Объявляет — const FVector2f SplineTangent = ComputeSplineTangent(P0, P1);
194           Объявляет — const FVector2f P0Tangent = (Params.StartDirection == EGPD_Output) ? SplineTangent : -SplineTangent;
195           Объявляет — const FVector2f P1Tangent = (Params.EndDirection == EGPD_Input) ? SplineTangent : -SplineTangent;
197           Записывает в bCompositeWire значение true
199           Объявляет — float TotalThickness = Params.WireThickness;
201           Объявляет — static TArray<float> CachedWireThicknesses;
202           Вызывает check(CachedWireThicknesses.Num() == 0)
203           Вызывает CachedWireThicknesses.SetNumZeroed(AdditionalAttributeInfo.Num())
205           Цикл — for (int32 AttributeInfoIndex = 0; AttributeInfoIndex < AdditionalAttributeInfo.Num(); ++AttributeInfoIndex)
207             Объявляет — const SGraphPinPose::FAttributeInfo& AttributeInfo = AdditionalAttributeInfo[AttributeInfoIndex];
209             Объявляет — float WireThickness = 0.0f;
210             Выбор ветви — switch (AttributeInfo.Blend)
212               Ветка EAnimGraphAttributeBlend::Blendable
214                 Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(GraphObj)))
216                   Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintClass = (UAnimBlueprintGeneratedClass*)(*(AnimBlueprint->GeneratedClass));
217                   Объявляет — int32 SourceNodeId = AnimBlueprintClass->GetNodeIndexFromGuid(Node1->NodeGuid);
218                   Объявляет — int32 TargetNodeId = AnimBlueprintClass->GetNodeIndexFromGuid(Node2->NodeGuid);
219                   Если (SourceNodeId != INDEX_NONE && TargetNodeId != INDEX_NONE)
221                     Объявляет — const TArray<FAnimBlueprintDebugData::FAttributeRecord>* LinkAttributes = AnimBlueprintClass->GetAnimBlueprintDebugData().NodeOutputAttributesThisFrame.Find(SourceNodeId);
222                     Объявляет — const bool bAttributeUsedInLink = LinkAttributes && LinkAttributes->ContainsByPredicate( [&AttributeInfo, TargetNodeId](const FAnimBlueprintDebugData::FAttributeRecord& InRecord) { return InRecord.Attribute == AttributeInfo.Attribute && InRecord.OtherNode == TargetNodeId; });
229                     Записывает в WireThickness значение bAttributeUsedInLink ? AttributeWireThickness : 0.0f
232                 Выходит из ближайшего цикла или switch — break;
234               Ветка EAnimGraphAttributeBlend::NonBlendable
235                 Записывает в WireThickness значение AttributeWireThickness
236                 Выходит из ближайшего цикла или switch — break;
239             Записывает в CachedWireThicknesses[AttributeInfoIndex] значение WireThickness
240             Обновляет TotalThickness операцией += с WireThickness != 0.0f ? (WireThickness + WireGap) : 0.0f
243           Объявляет — const float InitialOffset = TotalThickness * 0.5f;
244           Объявляет — FVector2f SubWireP0 = P0;
245           Обновляет SubWireP0.Y операцией += с InitialOffset
246           Объявляет — FVector2f SubWireP1 = P1;
247           Обновляет SubWireP1.Y операцией += с InitialOffset
250           Цикл — for (int32 AttributeInfoIndex = AdditionalAttributeInfo.Num() - 1; AttributeInfoIndex >= 0; --AttributeInfoIndex)
252             Объявляет — float Thickness = CachedWireThicknesses[AttributeInfoIndex];
253             Если (Thickness > 0.0f)
255               Объявляет — const SGraphPinPose::FAttributeInfo& AttributeInfo = AdditionalAttributeInfo[AttributeInfoIndex];
256               Объявляет — FLinearColor Color = AttributeInfo.Color;
258               Если (HoveredPins.Num() > 0)
260                 Вызывает ApplyHoverDeemphasis(Params.AssociatedPin1, Params.AssociatedPin2, Thickness, Color)
263               Обновляет SubWireP0.Y операцией -= с Thickness + WireGap
264               Обновляет SubWireP1.Y операцией -= с Thickness + WireGap
267               Вызывает FSlateDrawElement::MakeDrawSpaceSpline( DrawElementsList, LayerId, SubWireP0, P0Tangent, SubWireP1, P1Tangent, Thickness, ESlateDrawEffect::None, Color )
279           Обновляет SubWireP0.Y операцией -= с Params.WireThickness + WireGap
280           Обновляет SubWireP1.Y операцией -= с Params.WireThickness + WireGap
282           Вызывает FKismetConnectionDrawingPolicy::DrawConnection(LayerId, SubWireP0, SubWireP1, Params)
284           Вызывает CachedWireThicknesses.Reset()
291 Если (!bCompositeWire)
293   Вызывает FKismetConnectionDrawingPolicy::DrawConnection(LayerId, Start, End, Params)
```

<a id="sym-1001025"></a>

## FAnimGraphConnectionDrawingPolicy::DrawConnection::__anon56368ac40102

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 224 · function

```
FAnimGraphConnectionDrawingPolicy::DrawConnection::__anon56368ac40102(const FAnimBlueprintDebugData::FAttributeRecord& InRecord)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&AttributeInfo, TargetNodeId]
225 Возвращает InRecord.Attribute == AttributeInfo.Attribute && InRecord.OtherNode == TargetNodeId
```

<a id="sym-1001026"></a>

## FAnimGraphConnectionDrawingPolicy::ApplyHoverDeemphasis

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.cpp, строка 297 · function

```
void FAnimGraphConnectionDrawingPolicy::ApplyHoverDeemphasis(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,float & Thickness,FLinearColor & WireColor)
```

AST · строки 297–303

```
300 Объявляет — float OriginalThickness = Thickness;
301 Вызывает FKismetConnectionDrawingPolicy::ApplyHoverDeemphasis(OutputPin, InputPin, Thickness, WireColor)
302 Записывает в Thickness значение OriginalThickness
```

<a id="sym-1001027"></a>

## FAnimGraphConnectionDrawingPolicy::FAnimGraphConnectionDrawingPolicy

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.h, строка 31 · prototype

```
FAnimGraphConnectionDrawingPolicy::FAnimGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001019)

Комментарий исходника

```
Constructor
```

<a id="sym-1001028"></a>

## FAnimGraphConnectionDrawingPolicy::TreatWireAsExecutionPin

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.h, строка 34 · prototype

```
bool FAnimGraphConnectionDrawingPolicy::TreatWireAsExecutionPin(UEdGraphPin * InputPin,UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001020)

Комментарий исходника

```
FKismetConnectionDrawingPolicy interface
```

<a id="sym-1001029"></a>

## FAnimGraphConnectionDrawingPolicy::BuildExecutionRoadmap

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.h, строка 35 · prototype

```
void FAnimGraphConnectionDrawingPolicy::BuildExecutionRoadmap()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001021)

<a id="sym-1001030"></a>

## FAnimGraphConnectionDrawingPolicy::DetermineStyleOfExecWire

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.h, строка 36 · prototype

```
void FAnimGraphConnectionDrawingPolicy::DetermineStyleOfExecWire(float & Thickness,FLinearColor & WireColor,bool & bDrawBubbles,const FTimePair & Times)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001023)

<a id="sym-1001031"></a>

## FAnimGraphConnectionDrawingPolicy::DrawConnection

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.h, строка 37 · prototype

```
void FAnimGraphConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2f & Start,const FVector2f & End,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001024)

<a id="sym-1001032"></a>

## FAnimGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.h, строка 38 · prototype

```
void FAnimGraphConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001022)

<a id="sym-1001033"></a>

## FAnimGraphConnectionDrawingPolicy::ApplyHoverDeemphasis

Source/Editor/AnimationBlueprintEditor/Private/AnimGraphConnectionDrawingPolicy.h, строка 39 · prototype

```
void FAnimGraphConnectionDrawingPolicy::ApplyHoverDeemphasis(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,float & Thickness,FLinearColor & WireColor)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001026)

<a id="sym-1001034"></a>

## SortedContainerDifference

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 171 · function

```
void SortedContainerDifference(const TContainerType & LhsContainer,const TContainerType & RhsContainer,TContainerType & OutLhsDifference,TContainerType & OutRhsDifference,const TPredicate & SortPredicate)
```

AST · строки 171–191

```
173 Цикл — for (unsigned int LhsIndex = 0, RhsIndex = 0, LhsMax = LhsContainer.Num(), RhsMax = RhsContainer.Num(); (LhsIndex < LhsMax) || (RhsIndex < RhsMax); )
175   Если ((LhsIndex < LhsMax) && (!(RhsIndex < RhsMax) || SortPredicate(LhsContainer[LhsIndex], RhsContainer[RhsIndex])))
177     Вызывает OutRhsDifference.Add(LhsContainer[LhsIndex])
178     Операция — ++LhsIndex
180   Иначе
180     Если ((RhsIndex < RhsMax) && (!(LhsIndex < LhsMax) || SortPredicate(RhsContainer[RhsIndex], LhsContainer[LhsIndex])))
182       Вызывает OutLhsDifference.Add(RhsContainer[RhsIndex])
183       Операция — ++RhsIndex
185     Иначе
187       Операция — ++LhsIndex
188       Операция — ++RhsIndex
```

<a id="sym-1001035"></a>

## FAnimationBlueprintEditor::NotifyAllNodesOnSelection

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 193 · function

```
void FAnimationBlueprintEditor::NotifyAllNodesOnSelection(const bool bInIsSelected)
```

AST · строки 193–208

```
195 Объявляет — FEditorModeTools& ModeTools = GetEditorModeManager();
197 Перебор — for (TWeakObjectPtr< class UAnimGraphNode_Base > CurrentAnimGraphNode : SelectedAnimGraphNodes)
199   Объявляет — UAnimGraphNode_Base* const CurrentAnimGraphNodePtr = CurrentAnimGraphNode.Get();
200   Объявляет — FAnimNode_Base* const PreviewNode = FindAnimNode(CurrentAnimGraphNodePtr);
203   Если (CurrentAnimGraphNodePtr && (!bInIsSelected || PreviewNode))
205     Вызывает CurrentAnimGraphNodePtr->OnNodeSelected(bInIsSelected, ModeTools, PreviewNode)
```

<a id="sym-1001036"></a>

## FAnimationBlueprintEditor::NotifyAllNodesOnPoseWatchChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 210 · function

```
void FAnimationBlueprintEditor::NotifyAllNodesOnPoseWatchChanged(const bool IsPoseWatchEnabled)
```

AST · строки 210–230

```
212 Объявляет — UAnimBlueprint* const AnimBP = GetAnimBlueprint();
214 Если (AnimBP)
216   Объявляет — FEditorModeTools& ModeTools = GetEditorModeManager();
218   Перебор — for (const TObjectPtr<UPoseWatch>& CurrentPoseWatch : AnimBP->PoseWatches)
220     Объявляет — UAnimGraphNode_Base* const CurrentAnimGraphNodePtr = Cast<UAnimGraphNode_Base>(CurrentPoseWatch->Node.Get());
221     Объявляет — FAnimNode_Base* const PreviewNode = FindAnimNode(CurrentAnimGraphNodePtr);
224     Если (CurrentAnimGraphNodePtr && (!IsPoseWatchEnabled || PreviewNode))
226       Вызывает CurrentAnimGraphNodePtr->OnPoseWatchChanged(IsPoseWatchEnabled, CurrentPoseWatch, ModeTools, PreviewNode)
```

<a id="sym-1001037"></a>

## FAnimationBlueprintEditor::ReleaseAllManagedNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 232 · function

```
void FAnimationBlueprintEditor::ReleaseAllManagedNodes()
```

AST · строки 232–236

```
234 Вызывает NotifyAllNodesOnPoseWatchChanged(false)
235 Вызывает NotifyAllNodesOnSelection(false)
```

<a id="sym-1001038"></a>

## FAnimationBlueprintEditor::AcquireAllManagedNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 238 · function

```
void FAnimationBlueprintEditor::AcquireAllManagedNodes()
```

AST · строки 238–242

```
240 Вызывает NotifyAllNodesOnPoseWatchChanged(true)
241 Вызывает NotifyAllNodesOnSelection(true)
```

<a id="sym-1001039"></a>

## SAnimBlueprintPreviewPropertyEditor::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 250 · function

```
SAnimBlueprintPreviewPropertyEditor::SLATE_BEGIN_ARGS(SAnimBlueprintPreviewPropertyEditor)
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-1001040"></a>

## SAnimBlueprintPreviewPropertyEditor::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 257 · function

```
void SAnimBlueprintPreviewPropertyEditor::Construct(const FArguments & InArgs,TSharedPtr<FAnimationBlueprintEditor> InAnimationBlueprintEditor)
```

AST · строки 257–264

```
259 Записывает в AnimationBlueprintEditorPtr значение InAnimationBlueprintEditor
261 Вызывает SSingleObjectDetailsPanel::Construct(SSingleObjectDetailsPanel::FArguments().HostCommandList(InAnimationBlueprintEditor->GetToolkitCommands()).HostTabManager(InAnimationBlueprintEditor->GetTabManager()), /*bAutomaticallyObserveViaGetObjectToObserve*/ true, /*bAllowSearch*/ true)
263 Вызывает PropertyView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateStatic([] { return !GIntraFrameDebuggingGameThread; }))
```

<a id="sym-1001041"></a>

## SAnimBlueprintPreviewPropertyEditor::Construct::__anon6f88ea9d0102

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 263 · function

```
SAnimBlueprintPreviewPropertyEditor::Construct::__anon6f88ea9d0102
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — []
263 Возвращает !GIntraFrameDebuggingGameThread
```

<a id="sym-1001042"></a>

## SAnimBlueprintPreviewPropertyEditor::GetObjectToObserve

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 267 · function

```
UObject * SAnimBlueprintPreviewPropertyEditor::GetObjectToObserve() const
```

AST · строки 267–275

```
269 Если (UDebugSkelMeshComponent* PreviewMeshComponent = AnimationBlueprintEditorPtr.Pin()->GetPersonaToolkit()->GetPreviewMeshComponent())
271   Возвращает PreviewMeshComponent->GetAnimInstance()
274 Возвращает nullptr
```

<a id="sym-1001043"></a>

## SAnimBlueprintPreviewPropertyEditor::PopulateSlot

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 277 · function

```
TSharedRef<SWidget> SAnimBlueprintPreviewPropertyEditor::PopulateSlot(TSharedRef<SWidget> PropertyEditorWidget)
```

AST · строки 277–299

```
279 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 8.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Persona.PreviewPropertiesWarning")) [ SNew(STextBlock) .Text(LOCTEXT("AnimBlueprintEditPreviewText", "Changes to preview options are not saved in the asset.")) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .ShadowColorAndOpacity(FLinearColor::Black.CopyWithNewOpacity(0.3f)) .ShadowOffset(FVector2D::UnitVector) ] ] +SVerticalBox::Slot() .FillHeight(1) [ PropertyEditorWidget ]
```

<a id="sym-1001044"></a>

## FAnimationBlueprintEditor::FAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 306 · function

```
FAnimationBlueprintEditor::FAnimationBlueprintEditor()
```

AST · строки 306–313

```
307 Инициализирует — : PersonaMeshDetailLayout(nullptr) , DebuggedMeshComponent(nullptr)
310 Вызывает GEditor->OnBlueprintPreCompile().AddRaw(this, &FAnimationBlueprintEditor::OnBlueprintPreCompile)
311 Вызывает LastGraphPinType.ResetToDefaults()
312 Записывает в LastGraphPinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
```

<a id="sym-1001045"></a>

## FAnimationBlueprintEditor::~FAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 315 · function

```
FAnimationBlueprintEditor::~FAnimationBlueprintEditor()
```

AST · строки 315–345

```
318 Объявляет — UAnimationBlueprintEditorSettings* AnimationBlueprintEditorSettings = GetMutableDefault<UAnimationBlueprintEditorSettings>();
319 Вызывает AnimationBlueprintEditorSettings->UnregisterOnUpdateSettings(AnimationBlueprintEditorSettingsChangedHandle)
323 Вызывает RemoveAllSelectionPoseWatches()
325 Вызывает GEditor->OnBlueprintPreCompile().RemoveAll(this)
327 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
328 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
332 Вызывает SaveEditorSettings()
336 Вызывает PersonaToolkit.Reset()
341 Объявляет — FEditorModeTools& ModeTools = GetEditorModeManager();
342 Вызывает ((FAssetEditorModeManager&)ModeTools).SetPreviewScene(nullptr)
344 Вызывает FBlueprintCoreDelegates::OnScriptException.Remove(ScriptExceptionHandle)
```

<a id="sym-1001046"></a>

## FAnimationBlueprintEditor::HandleUpdateSettings

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 347 · function

```
void FAnimationBlueprintEditor::HandleUpdateSettings(const UAnimationBlueprintEditorSettings * AnimationBlueprintEditorSettings,EPropertyChangeType::Type ChangeType)
```

AST · строки 347–358

```
349 Если (AnimationBlueprintEditorSettings->bPoseWatchSelectedNodes != bPreviousPoseWatchSelectedNodes)
351   Записывает в bPreviousPoseWatchSelectedNodes значение AnimationBlueprintEditorSettings->bPoseWatchSelectedNodes
352   Вызывает RemoveAllSelectionPoseWatches()
353   Если (AnimationBlueprintEditorSettings->bPoseWatchSelectedNodes)
355     Вызывает HandlePoseWatchSelectedNodes()
```

<a id="sym-1001047"></a>

## FAnimationBlueprintEditor::GetAnimBlueprint

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 360 · function

```
UAnimBlueprint * FAnimationBlueprintEditor::GetAnimBlueprint() const
```

AST · строки 360–363

```
362 Возвращает Cast<UAnimBlueprint>(GetBlueprintObj())
```

<a id="sym-1001048"></a>

## FAnimationBlueprintEditor::ExtendMenu

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 365 · function

```
void FAnimationBlueprintEditor::ExtendMenu()
```

AST · строки 365–407

```
367 Если (MenuExtender.IsValid())
369   Вызывает RemoveMenuExtender(MenuExtender)
370   Вызывает MenuExtender.Reset()
373 Записывает в MenuExtender значение MakeShareable(new FExtender)
374 Вызывает AddMenuExtender(MenuExtender)
377 Объявляет — FAnimationBlueprintEditorModule& AnimationBlueprintEditorModule = FModuleManager::LoadModuleChecked<FAnimationBlueprintEditorModule>("AnimationBlueprintEditor");
378 Вызывает AddMenuExtender(AnimationBlueprintEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
380 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
383 Объявляет — static const FName MenuName = GetToolMenuName();
384 Объявляет — static const FName ToolsMenuName = *(MenuName.ToString() + TEXT(".") + TEXT("Tools"));
386 Объявляет — UToolMenu* ToolsMenu = UToolMenus::Get()->ExtendMenu(ToolsMenuName);
387 Объявляет — const FToolMenuInsert SectionInsertLocation("Programming", EToolMenuInsertType::Before);
389 Объявляет — UAnimBlueprint* AnimBlueprint = PersonaToolkit->GetAnimBlueprint();
390 Если (AnimBlueprint && AnimBlueprint->BlueprintType != BPTYPE_Interface && !AnimBlueprint->bIsTemplate)
392   Вызывает ToolsMenu->AddDynamicSection("Persona", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { TSharedPtr<FAnimationBlueprintEditor> AnimationBlueprintEditor = GetAnimationBlueprintEditor(InToolMenu->Context); if (AnimationBlueprintEditor.IsValid() && AnimationBlueprintEditor->PersonaToolkit.IsValid()) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); FPersonaModule::FCommonToolbarExtensionArgs Args; Args.bPreviewAnimation = false; Args.bPreviewMesh = true; Args.bReferencePose = false; Args.bCreateAsset = true; PersonaModule.AddCommonMenuExtensions(InToolMenu, Args); } }), SectionInsertLocation)
```

<a id="sym-1001049"></a>

## FAnimationBlueprintEditor::ExtendMenu::__anon6f88ea9d0202

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 393 · function

```
FAnimationBlueprintEditor::ExtendMenu::__anon6f88ea9d0202(UToolMenu* InToolMenu)
```

Лямбда AST · строки 393–405

```
392 Захват лямбды — []
394 Объявляет — TSharedPtr<FAnimationBlueprintEditor> AnimationBlueprintEditor = GetAnimationBlueprintEditor(InToolMenu->Context);
395 Если (AnimationBlueprintEditor.IsValid() && AnimationBlueprintEditor->PersonaToolkit.IsValid())
397   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
398   Объявляет — FPersonaModule::FCommonToolbarExtensionArgs Args;
399   Записывает в Args.bPreviewAnimation значение false
400   Записывает в Args.bPreviewMesh значение true
401   Записывает в Args.bReferencePose значение false
402   Записывает в Args.bCreateAsset значение true
403   Вызывает PersonaModule.AddCommonMenuExtensions(InToolMenu, Args)
```

<a id="sym-1001050"></a>

## FAnimationBlueprintEditor::RegisterMenus

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 409 · function

```
void FAnimationBlueprintEditor::RegisterMenus()
```

Передаёт управление FBlueprintEditor::RegisterMenus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает FBlueprintEditor::RegisterMenus()
```

<a id="sym-1001051"></a>

## FAnimationBlueprintEditor::InitAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 414 · function

```
void FAnimationBlueprintEditor::InitAnimationBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UAnimBlueprint * InAnimBlueprint)
```

AST · строки 414–566

```
417 Объявляет — bool bNewlyCreated = InAnimBlueprint->bIsNewlyCreated;
418 Записывает в InAnimBlueprint->bIsNewlyCreated значение false
420 Если (!Toolbar.IsValid())
422   Записывает в Toolbar значение MakeShareable(new FBlueprintEditorToolbar(SharedThis(this)))
425 Вызывает LoadEditorSettings()
427 Вызывает GetToolkitCommands()->Append(FPlayWorldCommands::GlobalPlayWorldActions.ToSharedRef())
429 Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
430 Записывает в PersonaToolkit значение PersonaModule.CreatePersonaToolkit(InAnimBlueprint, FPersonaToolkitArgs())
432 Вызывает PersonaToolkit->GetPreviewScene()->SetDefaultAnimationMode(EPreviewSceneDefaultAnimationMode::AnimationBlueprint)
433 Вызывает PersonaToolkit->GetPreviewScene()->RegisterOnPreviewMeshChanged(FOnPreviewMeshChanged::CreateSP(this, &FAnimationBlueprintEditor::HandlePreviewMeshChanged))
436 Если (FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(PersonaToolkit->GetPreviewScene()->GetWorld()))
438   Объявляет — static constexpr TCHAR Format[] = TEXT("AnimBPEditor (%s)");
439   Записывает в WorldContext->CustomDescription значение FString::Printf(Format, *InAnimBlueprint->GetName())
442 Вызывает PersonaModule.RecordAssetOpened(InAnimBlueprint)
444 Если (InAnimBlueprint->BlueprintType != BPTYPE_Interface && !InAnimBlueprint->bIsTemplate)
447   Объявляет — FSkeletonTreeArgs SkeletonTreeArgs;
448   Записывает в SkeletonTreeArgs.OnSelectionChanged значение FOnSkeletonTreeSelectionChanged::CreateSP(this, &FAnimationBlueprintEditor::HandleSelectionChanged)
449   Записывает в SkeletonTreeArgs.PreviewScene значение GetPreviewScene()
450   Записывает в SkeletonTreeArgs.ContextName значение GetToolkitFName()
452   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
453   Записывает в SkeletonTree значение SkeletonEditorModule.CreateSkeletonTree(PersonaToolkit->GetSkeleton(), SkeletonTreeArgs)
457 Вызывает InAnimBlueprint->OnCompiled().AddSP(this, &FAnimationBlueprintEditor::OnBlueprintPostCompile)
460 Объявляет — TArray<UObject*> ObjectsBeingEdited;
461 Вызывает ObjectsBeingEdited.Add(InAnimBlueprint)
463 Вызывает CreateDefaultCommands()
465 Вызывает BindCommands()
467 Вызывает RegisterMenus()
470 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
471 Объявляет — const bool bCreateDefaultToolbar = true;
472 Вызывает InitAssetEditor(Mode, InitToolkitHost, AnimationBlueprintEditorAppName, FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsBeingEdited)
474 Объявляет — TArray<UBlueprint*> AnimBlueprints;
475 Вызывает AnimBlueprints.Add(InAnimBlueprint)
477 Вызывает CommonInitialization(AnimBlueprints, /*bShouldOpenInDefaultsMode=*/ false)
480 Вызывает DocumentManager->RegisterDocumentFactory(MakeShared<FBlendSpaceDocumentTabFactory>(SharedThis(this)))
482 Объявляет — bool bHasBlueprintPreview = false;
484 Если (InAnimBlueprint->BlueprintType == BPTYPE_Interface)
486   Вызывает AddApplicationMode( FAnimationBlueprintEditorModes::AnimationBlueprintInterfaceEditorMode, MakeShareable(new FAnimationBlueprintInterfaceEditorMode(SharedThis(this))))
490   Вызывает ExtendMenu()
491   Вызывает ExtendToolbar()
492   Вызывает RegenerateMenusAndToolbars()
495   Вызывает SetCurrentMode(FAnimationBlueprintEditorModes::AnimationBlueprintInterfaceEditorMode)
497 Иначе
497   Если (InAnimBlueprint->bIsTemplate)
499     Вызывает AddApplicationMode( FAnimationBlueprintEditorModes::AnimationBlueprintTemplateEditorMode, MakeShareable(new FAnimationBlueprintEditorMode(SharedThis(this))))
503     Записывает в bHasBlueprintPreview значение true
505     Вызывает ExtendMenu()
506     Вызывает ExtendToolbar()
507     Вызывает RegenerateMenusAndToolbars()
510     Вызывает SetCurrentMode(FAnimationBlueprintEditorModes::AnimationBlueprintTemplateEditorMode)
512   Иначе
514     Вызывает AddApplicationMode( FAnimationBlueprintEditorModes::AnimationBlueprintEditorMode, MakeShareable(new FAnimationBlueprintEditorMode(SharedThis(this))))
518     Записывает в bHasBlueprintPreview значение true
520     Вызывает ExtendMenu()
521     Вызывает ExtendToolbar()
522     Вызывает RegenerateMenusAndToolbars()
525     Вызывает SetCurrentMode(FAnimationBlueprintEditorModes::AnimationBlueprintEditorMode)
528 Если (bHasBlueprintPreview)
530   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
531   Объявляет — UAnimBlueprint* AnimBlueprint = PersonaToolkit->GetAnimBlueprint();
532   Объявляет — UAnimBlueprint* PreviewAnimBlueprint = AnimBlueprint->GetPreviewAnimationBlueprint();
534   Если (PreviewAnimBlueprint)
536     Вызывает PersonaToolkit->GetPreviewScene()->SetPreviewAnimationBlueprint(PreviewAnimBlueprint, AnimBlueprint)
537     Вызывает PreviewAnimBlueprint->OnCompiled().AddSP(this, &FAnimationBlueprintEditor::HandlePreviewAnimBlueprintCompiled)
539   Иначе
541     Вызывает PersonaToolkit->GetPreviewScene()->SetPreviewAnimationBlueprint(AnimBlueprint, nullptr)
544   Вызывает PersonaUtils::SetObjectBeingDebugged(AnimBlueprint, PreviewMeshComponent->GetAnimInstance())
548 Вызывает PostLayoutBlueprintEditorInitialization()
552 Вызывает PersonaModule.CustomizeBlueprintEditorDetails(Inspector->GetPropertyView().ToSharedRef(), FOnInvokeTab::CreateSP(this, &FAssetEditorToolkit::InvokeTab))
554 Если (bNewlyCreated && InAnimBlueprint->BlueprintType == BPTYPE_Interface)
556   Вызывает NewDocument_OnClick(CGT_NewAnimationLayer)
560 Записывает в AnimationBlueprintEditorSettingsChangedHandle значение GetMutableDefault<UAnimationBlueprintEditorSettings>()->RegisterOnUpdateSettings( UAnimationBlueprintEditorSettings::FOnUpdateSettingsMulticaster::FDelegate::CreateSP(this, &FAnimationBlueprintEditor::HandleUpdateSettings))
563 Вызывает PersonaToolkit->GetPreviewScene()->SetAllowMeshHitProxies(false)
565 Записывает в ScriptExceptionHandle значение FBlueprintCoreDelegates::OnScriptException.AddSP(this, &FAnimationBlueprintEditor::HandleScriptException)
```

<a id="sym-1001052"></a>

## FAnimationBlueprintEditor::BindCommands

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 568 · function

```
void FAnimationBlueprintEditor::BindCommands()
```

AST · строки 568–572

```
570 Вызывает GetToolkitCommands()->MapAction(FPersonaCommonCommands::Get().TogglePlay, FExecuteAction::CreateRaw(&GetPersonaToolkit()->GetPreviewScene().Get(), &IPersonaPreviewScene::TogglePlayback))
```

<a id="sym-1001053"></a>

## FAnimationBlueprintEditor::GetAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 574 · function

```
TSharedPtr<FAnimationBlueprintEditor> FAnimationBlueprintEditor::GetAnimationBlueprintEditor(const FToolMenuContext & InMenuContext)
```

AST · строки 574–585

```
576 Если (UAnimationBlueprintToolMenuContext* Context = InMenuContext.FindContext<UAnimationBlueprintToolMenuContext>())
578   Если (Context->AnimationBlueprintEditor.IsValid())
580     Возвращает StaticCastSharedPtr<FAnimationBlueprintEditor>(Context->AnimationBlueprintEditor.Pin())
584 Возвращает TSharedPtr<FAnimationBlueprintEditor>()
```

<a id="sym-1001054"></a>

## FAnimationBlueprintEditor::ExtendToolbar

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 587 · function

```
void FAnimationBlueprintEditor::ExtendToolbar()
```

AST · строки 587–628

```
590 Если (ToolbarExtender.IsValid())
592   Вызывает RemoveToolbarExtender(ToolbarExtender)
593   Вызывает ToolbarExtender.Reset()
596 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
598 Вызывает AddToolbarExtender(ToolbarExtender)
600 Объявляет — FAnimationBlueprintEditorModule& AnimationBlueprintEditorModule = FModuleManager::LoadModuleChecked<FAnimationBlueprintEditorModule>("AnimationBlueprintEditor");
601 Вызывает AddToolbarExtender(AnimationBlueprintEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
603 Объявляет — TArray<IAnimationBlueprintEditorModule::FAnimationBlueprintEditorToolbarExtender> ToolbarExtenderDelegates = AnimationBlueprintEditorModule.GetAllAnimationBlueprintEditorToolbarExtenders();
605 Перебор — for (auto& ToolbarExtenderDelegate : ToolbarExtenderDelegates)
607   Если (ToolbarExtenderDelegate.IsBound())
609     Вызывает AddToolbarExtender(ToolbarExtenderDelegate.Execute(GetToolkitCommands(), SharedThis(this)))
613 Объявляет — UAnimBlueprint* AnimBlueprint = PersonaToolkit->GetAnimBlueprint();
614 Если (AnimBlueprint && AnimBlueprint->BlueprintType != BPTYPE_Interface && !AnimBlueprint->bIsTemplate)
616   Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ParentToolbarBuilder) { FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(GetBlueprintObj()); AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily)); } ))
```

<a id="sym-1001055"></a>

## FAnimationBlueprintEditor::ExtendToolbar::__anon6f88ea9d0302

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 621 · function

```
FAnimationBlueprintEditor::ExtendToolbar::__anon6f88ea9d0302(FToolBarBuilder& ParentToolbarBuilder)
```

Лямбда AST · строки 621–625

```
620 Захват лямбды — [this]
622 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
623 Объявляет — TSharedRef<class IAssetFamily> AssetFamily = PersonaModule.CreatePersonaAssetFamily(GetBlueprintObj());
624 Вызывает AddToolbarWidget(PersonaModule.CreateAssetFamilyShortcutWidget(SharedThis(this), AssetFamily))
```

<a id="sym-1001056"></a>

## FAnimationBlueprintEditor::GetBlueprintObj

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 630 · function

```
UBlueprint * FAnimationBlueprintEditor::GetBlueprintObj() const
```

AST · строки 630–638

```
632 Объявляет — const TArray<UObject*>& EditingObjs = GetEditingObjects();
633 Цикл — for (int32 i = 0; i < EditingObjs.Num(); ++i)
635   Если (EditingObjs[i]->IsA<UAnimBlueprint>())
635     Возвращает (UBlueprint*)EditingObjs[i]
637 Возвращает nullptr
```

<a id="sym-1001057"></a>

## FAnimationBlueprintEditor::SetDetailObjects

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 640 · function

```
void FAnimationBlueprintEditor::SetDetailObjects(const TArray<UObject * > & InObjects)
```

Передаёт управление Inspector->ShowDetailsForObjects с аргументами InObjects. Сам вызов записан как отдельная инструкция.

AST · строки 640–643

```
642 Вызывает Inspector->ShowDetailsForObjects(InObjects)
```

<a id="sym-1001058"></a>

## FAnimationBlueprintEditor::SetDetailObject

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 645 · function

```
void FAnimationBlueprintEditor::SetDetailObject(UObject * Obj)
```

AST · строки 645–653

```
647 Объявляет — TArray<UObject*> Objects;
648 Если (Obj)
650   Вызывает Objects.Add(Obj)
652 Вызывает SetDetailObjects(Objects)
```

<a id="sym-1001059"></a>

## FAnimationBlueprintEditor::OnGraphEditorFocused

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 656 · function

```
void FAnimationBlueprintEditor::OnGraphEditorFocused(const TSharedRef<class SGraphEditor> & InGraphEditor)
```

AST · строки 656–683

```
659 Если (GetDefault<UAnimationBlueprintEditorSettings>()->bPoseWatchSelectedNodes)
661   Вызывает RemoveAllSelectionPoseWatches()
665 Вызывает FBlueprintEditor::OnGraphEditorFocused(InGraphEditor)
668 Объявляет — UAnimationGraph* AnimationGraph = Cast<UAnimationGraph>(InGraphEditor->GetCurrentGraph());
669 Если (AnimationGraph)
671   Записывает в OnPinDefaultValueChangedHandle значение AnimationGraph->OnPinDefaultValueChanged.Add(FOnPinDefaultValueChanged::FDelegate::CreateSP(this, &FAnimationBlueprintEditor::HandlePinDefaultValueChanged))
674 Если (bHideUnrelatedNodes && GetSelectedNodes().Num() <= 0)
676   Вызывает ResetAllNodesUnrelatedStates()
679 Если (GetDefault<UAnimationBlueprintEditorSettings>()->bPoseWatchSelectedNodes)
681   Вызывает HandlePoseWatchSelectedNodes()
```

<a id="sym-1001060"></a>

## FAnimationBlueprintEditor::OnGraphEditorBackgrounded

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 685 · function

```
void FAnimationBlueprintEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

AST · строки 685–694

```
687 Вызывает FBlueprintEditor::OnGraphEditorBackgrounded(InGraphEditor)
689 Объявляет — UAnimationGraph* AnimationGraph = Cast<UAnimationGraph>(InGraphEditor->GetCurrentGraph());
690 Если (AnimationGraph)
692   Вызывает AnimationGraph->OnPinDefaultValueChanged.Remove(OnPinDefaultValueChangedHandle)
```

<a id="sym-1001061"></a>

## FAnimationBlueprintEditor::CreateDefaultCommands

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 697 · function

```
void FAnimationBlueprintEditor::CreateDefaultCommands()
```

Передаёт управление FBlueprintEditor::CreateDefaultCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 697–702

```
700 Вызывает FBlueprintEditor::CreateDefaultCommands()
```

<a id="sym-1001062"></a>

## FAnimationBlueprintEditor::OnCreateGraphEditorCommands

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 704 · function

```
void FAnimationBlueprintEditor::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

AST · строки 704–784

```
706 Вызывает GraphEditorCommandsList->MapAction(FAnimGraphCommands::Get().TogglePoseWatch, FExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::OnTogglePoseWatch), FCanExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::CanTogglePoseWatch) )
711 Вызывает GraphEditorCommandsList->MapAction(FAnimGraphCommands::Get().HideUnboundPropertyPins, FExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::OnHideUnboundPropertyPins), FCanExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::CanHideUnboundPropertyPins) )
716 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().AddBlendListPin, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnAddPosePin ), FCanExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::CanAddPosePin ) )
721 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().RemoveBlendListPin, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnRemovePosePin ), FCanExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::CanRemovePosePin ) )
726 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().ConvertToSeqEvaluator, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnConvertToSequenceEvaluator ) )
730 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().ConvertToSeqPlayer, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnConvertToSequencePlayer ) )
734 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().ConvertToBSEvaluator, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnConvertToBlendSpaceEvaluator ) )
738 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().ConvertToBSPlayer, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnConvertToBlendSpacePlayer ) )
742 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().ConvertToBSGraph, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnConvertToBlendSpaceGraph ) )
746 Вызывает GraphEditorCommandsList->MapAction(FAnimGraphCommands::Get().ConvertToAimOffsetLookAt, FExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::OnConvertToAimOffsetLookAt) )
750 Вызывает GraphEditorCommandsList->MapAction(FAnimGraphCommands::Get().ConvertToAimOffsetSimple, FExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::OnConvertToAimOffsetSimple) )
754 Вызывает GraphEditorCommandsList->MapAction(FAnimGraphCommands::Get().ConvertToAimOffsetGraph, FExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::OnConvertToAimOffsetGraph) )
758 Вызывает GraphEditorCommandsList->MapAction(FAnimGraphCommands::Get().ConvertToPoseBlender, FExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::OnConvertToPoseBlender) )
762 Вызывает GraphEditorCommandsList->MapAction(FAnimGraphCommands::Get().ConvertToPoseByName, FExecuteAction::CreateSP(this, &FAnimationBlueprintEditor::OnConvertToPoseByName) )
766 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().OpenRelatedAsset, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnOpenRelatedAsset ) )
770 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().CreateSelfTransition, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnCreateSelfTransition ) )
774 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().SetActiveState, FUIAction( FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnSetActiveState ), FCanExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::CanSetActiveState ) ) )
781 Вызывает GraphEditorCommandsList->MapAction( FAnimGraphCommands::Get().ReverseTransition, FExecuteAction::CreateSP( this, &FAnimationBlueprintEditor::OnReverseTransition ) )
```

<a id="sym-1001063"></a>

## FAnimationBlueprintEditor::OnAddPosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 787 · function

```
void FAnimationBlueprintEditor::OnAddPosePin()
```

AST · строки 787–813

```
789 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
790 Если (SelectedNodes.Num() == 1)
792   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
794     Объявляет — UObject* Node = *NodeIt;
796     Если (UAnimGraphNode_BlendListByInt* BlendNode = Cast<UAnimGraphNode_BlendListByInt>(Node))
798       Вызывает BlendNode->AddPinToBlendList()
799       Выходит из ближайшего цикла или switch — break;
801     Иначе
801       Если (UAnimGraphNode_LayeredBoneBlend* FilterNode = Cast<UAnimGraphNode_LayeredBoneBlend>(Node))
803         Вызывает FilterNode->AddPinToBlendByFilter()
804         Выходит из ближайшего цикла или switch — break;
806       Иначе
806         Если (UAnimGraphNode_MultiWayBlend* MultiBlendNode = Cast<UAnimGraphNode_MultiWayBlend>(Node))
808           Вызывает MultiBlendNode->AddPinToBlendNode()
809           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1001064"></a>

## FAnimationBlueprintEditor::CanAddPosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 815 · function

```
bool FAnimationBlueprintEditor::CanAddPosePin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 815–818

```
817 Возвращает true
```

<a id="sym-1001065"></a>

## FAnimationBlueprintEditor::OnRemovePosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 820 · function

```
void FAnimationBlueprintEditor::OnRemovePosePin()
```

AST · строки 820–889

```
822 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
823 Объявляет — UAnimGraphNode_BlendListByInt* BlendListIntNode = nullptr;
824 Объявляет — UAnimGraphNode_LayeredBoneBlend* BlendByFilterNode = nullptr;
825 Объявляет — UAnimGraphNode_MultiWayBlend* BlendByMultiway = nullptr;
827 Если (SelectedNodes.Num() == 1)
829   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
831     Если (UAnimGraphNode_BlendListByInt* BlendNode = Cast<UAnimGraphNode_BlendListByInt>(*NodeIt))
833       Записывает в BlendListIntNode значение BlendNode
834       Выходит из ближайшего цикла или switch — break;
836     Иначе
836       Если (UAnimGraphNode_LayeredBoneBlend* LayeredBlendNode = Cast<UAnimGraphNode_LayeredBoneBlend>(*NodeIt))
838         Записывает в BlendByFilterNode значение LayeredBlendNode
839         Выходит из ближайшего цикла или switch — break;
841       Иначе
841         Если (UAnimGraphNode_MultiWayBlend* MultiwayBlendNode = Cast<UAnimGraphNode_MultiWayBlend>(*NodeIt))
843           Записывает в BlendByMultiway значение MultiwayBlendNode
844           Выходит из ближайшего цикла или switch — break;
850 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
851 Если (FocusedGraphEd.IsValid())
856   Если (BlendListIntNode)
859     Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu();
861     Вызывает BlendListIntNode->RemovePinFromBlendList(SelectedPin)
864     Вызывает FocusedGraphEd->NotifyGraphChanged()
867   Если (BlendByFilterNode)
870     Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu();
872     Вызывает BlendByFilterNode->RemovePinFromBlendByFilter(SelectedPin)
875     Вызывает FocusedGraphEd->NotifyGraphChanged()
878   Если (BlendByMultiway)
881     Объявляет — UEdGraphPin* SelectedPin = FocusedGraphEd->GetGraphPinForMenu();
883     Вызывает BlendByMultiway->RemovePinFromBlendNode(SelectedPin)
886     Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1001066"></a>

## FAnimationBlueprintEditor::CanTogglePoseWatch

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 891 · function

```
bool FAnimationBlueprintEditor::CanTogglePoseWatch()
```

AST · строки 891–919

```
893 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
894 Объявляет — UAnimBlueprint* AnimBP = GetAnimBlueprint();
897 Если (UAnimBlueprint::FindRootAnimBlueprint(AnimBP))
899   Возвращает false
902 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
904   Если (UAnimGraphNode_Base* SelectedNode = Cast<UAnimGraphNode_Base>(*NodeIt))
906     Объявляет — UPoseWatch* ExistingPoseWatch = AnimationEditorUtils::FindPoseWatchForNode(SelectedNode, AnimBP);
907     Если (ExistingPoseWatch)
909       Возвращает true
911     Если (SelectedNode->IsPoseWatchable())
913       Возвращает true
918 Возвращает false
```

<a id="sym-1001067"></a>

## FAnimationBlueprintEditor::CanHideUnboundPropertyPins

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 921 · function

```
bool FAnimationBlueprintEditor::CanHideUnboundPropertyPins()
```

AST · строки 921–933

```
923 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
924 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
926   Если (UAnimGraphNode_LinkedAnimGraphBase* SelectedNode = Cast<UAnimGraphNode_LinkedAnimGraphBase>(*NodeIt))
928     Возвращает true
932 Возвращает false
```

<a id="sym-1001068"></a>

## FAnimationBlueprintEditor::OnTogglePoseWatch

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 935 · function

```
void FAnimationBlueprintEditor::OnTogglePoseWatch()
```

AST · строки 935–979

```
937 Вызывает ReleaseAllManagedNodes()
939 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
940 Объявляет — UAnimBlueprint* AnimBP = GetAnimBlueprint();
943 Если (UAnimBlueprint::FindRootAnimBlueprint(AnimBP))
945   Завершает вызов без значения
948 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
950   Если (UAnimGraphNode_Base* SelectedNode = Cast<UAnimGraphNode_Base>(*NodeIt))
952     Объявляет — UPoseWatch* ExistingPoseWatch = AnimationEditorUtils::FindPoseWatchForNode(SelectedNode, AnimBP);
953     Если (ExistingPoseWatch)
956       Если (ExistingPoseWatch->GetShouldDeleteOnDeselect())
958         Вызывает ExistingPoseWatch->SetShouldDeleteOnDeselect(false)
960       Иначе
960         Если (GetDefault<UAnimationBlueprintEditorSettings>()->bPoseWatchSelectedNodes)
962           Вызывает ExistingPoseWatch->SetShouldDeleteOnDeselect(true)
964         Иначе
966           Вызывает AnimationEditorUtils::RemovePoseWatch(ExistingPoseWatch, AnimBP)
968       Вызывает AnimationEditorUtils::OnPoseWatchesChanged().Broadcast(AnimBP, ExistingPoseWatch->Node.Get())
970     Иначе
970       Если (SelectedNode->IsPoseWatchable())
972         Объявляет — UPoseWatch* NewPoseWatch = AnimationEditorUtils::MakePoseWatchForNode(AnimBP, SelectedNode);
973         Вызывает AnimationEditorUtils::OnPoseWatchesChanged().Broadcast(AnimBP, NewPoseWatch->Node.Get())
978 Вызывает AcquireAllManagedNodes()
```

<a id="sym-1001069"></a>

## FAnimationBlueprintEditor::OnHideUnboundPropertyPins

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 981 · function

```
void FAnimationBlueprintEditor::OnHideUnboundPropertyPins()
```

AST · строки 981–992

```
983 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
985 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
987   Если (UAnimGraphNode_LinkedAnimGraphBase* SelectedNode = Cast<UAnimGraphNode_LinkedAnimGraphBase>(*NodeIt))
989     Вызывает UAnimationGraphSchema::HideUnboundPropertyPins(SelectedNode)
```

<a id="sym-1001070"></a>

## CopyPinData

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 995 · function

```
void CopyPinData(UEdGraphNode * InOldNode,UEdGraphNode * InNewNode,const TCHAR * InPinName)
```

AST · строки 995–1004

```
997 Объявляет — UEdGraphPin* OldPin = InOldNode->FindPin(InPinName);
998 Объявляет — UEdGraphPin* NewPin = InNewNode->FindPin(InPinName);
1000 Если (ensure(OldPin && NewPin))
1002   Вызывает NewPin->MovePersistentDataFromOldPin(*OldPin)
```

<a id="sym-1001071"></a>

## FAnimationBlueprintEditor::OnConvertToSequenceEvaluator

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1006 · function

```
void FAnimationBlueprintEditor::OnConvertToSequenceEvaluator()
```

AST · строки 1006–1055

```
1008 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1010 Если (SelectedNodes.Num() > 0)
1013   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToSequenceEvaluator", "Convert to Single Frame Animation") );
1015   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1017     Объявляет — UAnimGraphNode_SequencePlayer* OldNode = Cast<UAnimGraphNode_SequencePlayer>(*NodeIter);
1020     Если ( OldNode && OldNode->Node.GetSequence() )
1022       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1023       Вызывает TargetGraph->Modify()
1024       Вызывает OldNode->Modify()
1027       Объявляет — FGraphNodeCreator<UAnimGraphNode_SequenceEvaluator> NodeCreator(*TargetGraph);
1028       Объявляет — UAnimGraphNode_SequenceEvaluator* NewNode = NodeCreator.CreateNode();
1029       Вызывает NewNode->Node.SetSequence(OldNode->Node.GetSequence())
1030       Вызывает NodeCreator.Finalize()
1033       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1035       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1038       Вызывает NodeIter.RemoveCurrent()
1039       Вызывает TargetGraph->RemoveNode(OldNode)
1046   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1049   Вызывает FocusedGraphEd->NotifyGraphChanged()
1051   Вызывает FocusedGraphEd->ClearSelectionSet()
1053   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001072"></a>

## FAnimationBlueprintEditor::OnConvertToSequencePlayer

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1057 · function

```
void FAnimationBlueprintEditor::OnConvertToSequencePlayer()
```

AST · строки 1057–1105

```
1059 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1060 Если (SelectedNodes.Num() > 0)
1062   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToSequencePlayer", "Convert to Sequence Player") );
1064   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1066     Объявляет — UAnimGraphNode_SequenceEvaluator* OldNode = Cast<UAnimGraphNode_SequenceEvaluator>(*NodeIter);
1069     Если ( OldNode && OldNode->Node.GetSequence() )
1072       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1073       Вызывает TargetGraph->Modify()
1074       Вызывает OldNode->Modify()
1077       Объявляет — FGraphNodeCreator<UAnimGraphNode_SequencePlayer> NodeCreator(*TargetGraph);
1078       Объявляет — UAnimGraphNode_SequencePlayer* NewNode = NodeCreator.CreateNode();
1079       Вызывает NewNode->Node.SetSequence(OldNode->Node.GetSequence())
1080       Вызывает NodeCreator.Finalize()
1083       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1085       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1088       Вызывает NodeIter.RemoveCurrent()
1089       Вызывает TargetGraph->RemoveNode(OldNode)
1096   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1099   Вызывает FocusedGraphEd->NotifyGraphChanged()
1101   Вызывает FocusedGraphEd->ClearSelectionSet()
1103   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001073"></a>

## FAnimationBlueprintEditor::OnConvertToBlendSpaceEvaluator

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1107 · function

```
void FAnimationBlueprintEditor::OnConvertToBlendSpaceEvaluator()
```

AST · строки 1107–1158

```
1109 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1111 Если (SelectedNodes.Num() > 0)
1113   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToBlendSpaceEvaluator", "Convert to Single Frame Blend Space") );
1115   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1117     Объявляет — UAnimGraphNode_BlendSpacePlayer* OldNode = Cast<UAnimGraphNode_BlendSpacePlayer>(*NodeIter);
1120     Если ( OldNode && OldNode->Node.GetBlendSpace() )
1123       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1124       Вызывает TargetGraph->Modify()
1125       Вызывает OldNode->Modify()
1128       Объявляет — FGraphNodeCreator<UAnimGraphNode_BlendSpaceEvaluator> NodeCreator(*TargetGraph);
1129       Объявляет — UAnimGraphNode_BlendSpaceEvaluator* NewNode = NodeCreator.CreateNode();
1130       Вызывает NewNode->Node.SetBlendSpace(OldNode->Node.GetBlendSpace())
1131       Вызывает NodeCreator.Finalize()
1134       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1136       Вызывает CopyPinData(OldNode, NewNode, TEXT("X"))
1137       Вызывает CopyPinData(OldNode, NewNode, TEXT("Y"))
1138       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1141       Вызывает NodeIter.RemoveCurrent()
1142       Вызывает TargetGraph->RemoveNode(OldNode)
1149   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1152   Вызывает FocusedGraphEd->NotifyGraphChanged()
1154   Вызывает FocusedGraphEd->ClearSelectionSet()
1156   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001074"></a>

## FAnimationBlueprintEditor::OnConvertToBlendSpacePlayer

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1159 · function

```
void FAnimationBlueprintEditor::OnConvertToBlendSpacePlayer()
```

AST · строки 1159–1208

```
1161 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1162 Если (SelectedNodes.Num() > 0)
1164   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToBlendSpacePlayer", "Convert to Blend Space Player") );
1166   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1168     Объявляет — UAnimGraphNode_BlendSpaceEvaluator* OldNode = Cast<UAnimGraphNode_BlendSpaceEvaluator>(*NodeIter);
1171     Если ( OldNode && OldNode->Node.GetBlendSpace() )
1174       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1175       Вызывает TargetGraph->Modify()
1176       Вызывает OldNode->Modify()
1179       Объявляет — FGraphNodeCreator<UAnimGraphNode_BlendSpacePlayer> NodeCreator(*TargetGraph);
1180       Объявляет — UAnimGraphNode_BlendSpacePlayer* NewNode = NodeCreator.CreateNode();
1181       Вызывает NewNode->Node.SetBlendSpace(OldNode->Node.GetBlendSpace())
1182       Вызывает NodeCreator.Finalize()
1185       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1187       Вызывает CopyPinData(OldNode, NewNode, TEXT("X"))
1188       Вызывает CopyPinData(OldNode, NewNode, TEXT("Y"))
1189       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1192       Вызывает NodeIter.RemoveCurrent()
1193       Вызывает TargetGraph->RemoveNode(OldNode)
1200   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1202   Вызывает FocusedGraphEd->NotifyGraphChanged()
1204   Вызывает FocusedGraphEd->ClearSelectionSet()
1206   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001075"></a>

## FAnimationBlueprintEditor::OnConvertToBlendSpaceGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1210 · function

```
void FAnimationBlueprintEditor::OnConvertToBlendSpaceGraph()
```

AST · строки 1210–1263

```
1212 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1213 Если (SelectedNodes.Num() > 0)
1215   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToblendSpaceGraph", "Convert to Blend Space Graph") );
1217   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1219     Объявляет — UAnimGraphNode_BlendSpacePlayer* OldNode = Cast<UAnimGraphNode_BlendSpacePlayer>(*NodeIter);
1222     Если (OldNode && OldNode->Node.GetBlendSpace())
1225       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1226       Вызывает TargetGraph->Modify()
1227       Вызывает OldNode->Modify()
1230       Объявляет — FGraphNodeCreator<UAnimGraphNode_BlendSpaceGraph> NodeCreator(*TargetGraph);
1231       Объявляет — UAnimGraphNode_BlendSpaceGraph* NewNode = NodeCreator.CreateNode();
1232       Если (OldNode->Node.GetGroupName() != NAME_None && OldNode->Node.GetGroupMethod() == EAnimSyncMethod::SyncGroup)
1234         Вызывает NewNode->SetSyncGroupName(OldNode->Node.GetGroupName())
1236       Вызывает NewNode->SetupFromAsset(OldNode->Node.GetBlendSpace(), false)
1237       Вызывает NodeCreator.Finalize()
1240       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1242       Вызывает CopyPinData(OldNode, NewNode, TEXT("X"))
1243       Вызывает CopyPinData(OldNode, NewNode, TEXT("Y"))
1244       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1247       Вызывает NodeIter.RemoveCurrent()
1248       Вызывает TargetGraph->RemoveNode(OldNode)
1255   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1257   Вызывает FocusedGraphEd->NotifyGraphChanged()
1259   Вызывает FocusedGraphEd->ClearSelectionSet()
1261   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001076"></a>

## FAnimationBlueprintEditor::OnConvertToPoseBlender

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1265 · function

```
void FAnimationBlueprintEditor::OnConvertToPoseBlender()
```

AST · строки 1265–1313

```
1267 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1268 Если (SelectedNodes.Num() > 0)
1270   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToPoseBlender", "Convert to Pose Blender") );
1272   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1274     Объявляет — UAnimGraphNode_PoseByName* OldNode = Cast<UAnimGraphNode_PoseByName>(*NodeIter);
1277     Если (OldNode && OldNode->Node.PoseAsset)
1280       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1281       Вызывает TargetGraph->Modify()
1282       Вызывает OldNode->Modify()
1285       Объявляет — FGraphNodeCreator<UAnimGraphNode_PoseBlendNode> NodeCreator(*TargetGraph);
1286       Объявляет — UAnimGraphNode_PoseBlendNode* NewNode = NodeCreator.CreateNode();
1287       Записывает в NewNode->Node.PoseAsset значение OldNode->Node.PoseAsset
1288       Вызывает NodeCreator.Finalize()
1291       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1293       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1296       Вызывает NodeIter.RemoveCurrent()
1297       Вызывает TargetGraph->RemoveNode(OldNode)
1304   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1307   Вызывает FocusedGraphEd->NotifyGraphChanged()
1309   Вызывает FocusedGraphEd->ClearSelectionSet()
1311   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001077"></a>

## FAnimationBlueprintEditor::OnConvertToPoseByName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1315 · function

```
void FAnimationBlueprintEditor::OnConvertToPoseByName()
```

AST · строки 1315–1363

```
1317 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1318 Если (SelectedNodes.Num() > 0)
1320   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToPoseByName", "Convert to Pose By Name") );
1322   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1324     Объявляет — UAnimGraphNode_PoseBlendNode* OldNode = Cast<UAnimGraphNode_PoseBlendNode>(*NodeIter);
1327     Если (OldNode && OldNode->Node.PoseAsset)
1330       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1331       Вызывает TargetGraph->Modify()
1332       Вызывает OldNode->Modify()
1335       Объявляет — FGraphNodeCreator<UAnimGraphNode_PoseByName> NodeCreator(*TargetGraph);
1336       Объявляет — UAnimGraphNode_PoseByName* NewNode = NodeCreator.CreateNode();
1337       Записывает в NewNode->Node.PoseAsset значение OldNode->Node.PoseAsset
1338       Вызывает NodeCreator.Finalize()
1341       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1343       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1346       Вызывает NodeIter.RemoveCurrent()
1347       Вызывает TargetGraph->RemoveNode(OldNode)
1354   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1357   Вызывает FocusedGraphEd->NotifyGraphChanged()
1359   Вызывает FocusedGraphEd->ClearSelectionSet()
1361   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001078"></a>

## FAnimationBlueprintEditor::OnConvertToAimOffsetLookAt

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1365 · function

```
void FAnimationBlueprintEditor::OnConvertToAimOffsetLookAt()
```

AST · строки 1365–1418

```
1367 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1369 Если (SelectedNodes.Num() > 0)
1371   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToAimOffsetLookAt", "Convert to Aim Offset LookAt") );
1373   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1375     Объявляет — UAnimGraphNode_RotationOffsetBlendSpace* OldNode = Cast<UAnimGraphNode_RotationOffsetBlendSpace>(*NodeIter);
1378     Если (OldNode && OldNode->Node.GetBlendSpace())
1381       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1382       Вызывает TargetGraph->Modify()
1383       Вызывает OldNode->Modify()
1386       Объявляет — FGraphNodeCreator<UAnimGraphNode_AimOffsetLookAt> NodeCreator(*TargetGraph);
1387       Объявляет — UAnimGraphNode_AimOffsetLookAt* NewNode = NodeCreator.CreateNode();
1388       Вызывает NewNode->Node.SetBlendSpace(OldNode->Node.GetBlendSpace())
1389       Вызывает NodeCreator.Finalize()
1392       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1394       Вызывает CopyPinData(OldNode, NewNode, TEXT("X"))
1395       Вызывает CopyPinData(OldNode, NewNode, TEXT("Y"))
1396       Вызывает CopyPinData(OldNode, NewNode, TEXT("Alpha"))
1397       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1398       Вызывает CopyPinData(OldNode, NewNode, TEXT("BasePose"))
1401       Вызывает NodeIter.RemoveCurrent()
1402       Вызывает TargetGraph->RemoveNode(OldNode)
1409   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1412   Вызывает FocusedGraphEd->NotifyGraphChanged()
1414   Вызывает FocusedGraphEd->ClearSelectionSet()
1416   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001079"></a>

## FAnimationBlueprintEditor::OnConvertToAimOffsetSimple

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1420 · function

```
void FAnimationBlueprintEditor::OnConvertToAimOffsetSimple()
```

AST · строки 1420–1470

```
1422 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1423 Если (SelectedNodes.Num() > 0)
1425   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToSimpleAimOffset", "Convert to Simple Aim Offset") );
1427   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1429     Объявляет — UAnimGraphNode_AimOffsetLookAt* OldNode = Cast<UAnimGraphNode_AimOffsetLookAt>(*NodeIter);
1432     Если (OldNode && OldNode->Node.GetBlendSpace())
1435       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1436       Вызывает TargetGraph->Modify()
1437       Вызывает OldNode->Modify()
1440       Объявляет — FGraphNodeCreator<UAnimGraphNode_RotationOffsetBlendSpace> NodeCreator(*TargetGraph);
1441       Объявляет — UAnimGraphNode_RotationOffsetBlendSpace* NewNode = NodeCreator.CreateNode();
1442       Вызывает NewNode->Node.SetBlendSpace(OldNode->Node.GetBlendSpace())
1443       Вызывает NodeCreator.Finalize()
1446       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1448       Вызывает CopyPinData(OldNode, NewNode, TEXT("X"))
1449       Вызывает CopyPinData(OldNode, NewNode, TEXT("Y"))
1450       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1451       Вызывает CopyPinData(OldNode, NewNode, TEXT("BasePose"))
1454       Вызывает NodeIter.RemoveCurrent()
1455       Вызывает TargetGraph->RemoveNode(OldNode)
1462   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1464   Вызывает FocusedGraphEd->NotifyGraphChanged()
1466   Вызывает FocusedGraphEd->ClearSelectionSet()
1468   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001080"></a>

## FAnimationBlueprintEditor::OnConvertToAimOffsetGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1472 · function

```
void FAnimationBlueprintEditor::OnConvertToAimOffsetGraph()
```

AST · строки 1472–1527

```
1474 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1475 Если (SelectedNodes.Num() > 0)
1477   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ConvertToAimOffsetGraph", "Convert to Aim Offset Graph") );
1479   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1481     Объявляет — UAnimGraphNode_RotationOffsetBlendSpace* OldNode = Cast<UAnimGraphNode_RotationOffsetBlendSpace>(*NodeIter);
1484     Если (OldNode && OldNode->Node.GetBlendSpace())
1487       Объявляет — UEdGraph* TargetGraph = OldNode->GetGraph();
1488       Вызывает TargetGraph->Modify()
1489       Вызывает OldNode->Modify()
1492       Объявляет — FGraphNodeCreator<UAnimGraphNode_RotationOffsetBlendSpaceGraph> NodeCreator(*TargetGraph);
1493       Объявляет — UAnimGraphNode_RotationOffsetBlendSpaceGraph* NewNode = NodeCreator.CreateNode();
1494       Если (OldNode->Node.GetGroupName() != NAME_None && OldNode->Node.GetGroupMethod() == EAnimSyncMethod::SyncGroup)
1496         Вызывает NewNode->SetSyncGroupName(OldNode->Node.GetGroupName())
1498       Вызывает NewNode->SetupFromAsset(OldNode->Node.GetBlendSpace(), false)
1499       Вызывает NodeCreator.Finalize()
1502       Вызывает FEdGraphUtilities::CopyCommonState(OldNode, NewNode)
1504       Вызывает CopyPinData(OldNode, NewNode, TEXT("X"))
1505       Вызывает CopyPinData(OldNode, NewNode, TEXT("Y"))
1506       Вызывает CopyPinData(OldNode, NewNode, TEXT("Alpha"))
1507       Вызывает CopyPinData(OldNode, NewNode, TEXT("Pose"))
1508       Вызывает CopyPinData(OldNode, NewNode, TEXT("BasePose"))
1511       Вызывает NodeIter.RemoveCurrent()
1512       Вызывает TargetGraph->RemoveNode(OldNode)
1519   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1521   Вызывает FocusedGraphEd->NotifyGraphChanged()
1523   Вызывает FocusedGraphEd->ClearSelectionSet()
1525   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-1001081"></a>

## FAnimationBlueprintEditor::OnOpenRelatedAsset

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1529 · function

```
void FAnimationBlueprintEditor::OnOpenRelatedAsset()
```

AST · строки 1529–1548

```
1531 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1533 Объявляет — EToolkitMode::Type Mode = EToolkitMode::Standalone;
1534 Если (SelectedNodes.Num() > 0)
1536   Цикл — for (auto NodeIter = SelectedNodes.CreateIterator(); NodeIter; ++NodeIter)
1538     Если (UAnimGraphNode_Base* Node = Cast<UAnimGraphNode_Base>(*NodeIter))
1540       Объявляет — UAnimationAsset* AnimAsset = Node->GetAnimationAsset();
1541       Если (AnimAsset)
1543         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimAsset, Mode)
```

<a id="sym-1001082"></a>

## FAnimationBlueprintEditor::OnCreateSelfTransition

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1550 · function

```
void FAnimationBlueprintEditor::OnCreateSelfTransition()
```

AST · строки 1550–1591

```
1552 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1553 Если (SelectedNodes.Num() == 0)
1555   Завершает вызов без значения
1558 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateSelfTransition", "Create Self Transition"));
1560 Перебор — for (UObject* Node : SelectedNodes)
1562   Если (UAnimStateNode* StateNode = Cast<UAnimStateNode>(Node))
1564     Объявляет — UEdGraph* TargetGraph = StateNode->GetGraph();
1565     Вызывает TargetGraph->Modify()
1567     Объявляет — FGraphNodeCreator<UAnimStateAliasNode> AliasNodeCreator(*TargetGraph);
1568     Объявляет — UAnimStateAliasNode* AliasNode = AliasNodeCreator.CreateNode();
1569     Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = AliasNode->MakeNameValidator();
1570     Вызывает check(NameValidator.IsValid())
1571     Объявляет — FString NewName(TEXT("Self"));
1572     Вызывает NameValidator->FindValidString(NewName)
1573     Записывает в AliasNode->StateAliasName значение NewName
1574     Вызывает AliasNodeCreator.Finalize()
1576     Вызывает AliasNode->SetNodePosX(StateNode->GetNodePosX() + 200)
1577     Вызывает AliasNode->SetNodePosY(StateNode->GetNodePosY() - 100)
1578     Вызывает AliasNode->GetAliasedStates().Add(StateNode)
1580     Объявляет — FGraphNodeCreator<UAnimStateTransitionNode> TransitionNodeCreator(*TargetGraph);
1581     Объявляет — UAnimStateTransitionNode* TransitionNode = TransitionNodeCreator.CreateNode();
1582     Вызывает TransitionNodeCreator.Finalize()
1585     Записывает в TransitionNode->bAllowInertializationForSelfTransitions значение true
1587     Записывает в TransitionNode->MinTimeBeforeReentry значение 0.0f
1588     Вызывает TransitionNode->CreateConnections(AliasNode, StateNode)
```

<a id="sym-1001083"></a>

## FAnimationBlueprintEditor::GetSelectedStateInstance

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1593 · function

```
FAnimNode_StateMachine * FAnimationBlueprintEditor::GetSelectedStateInstance(int32 & OutSelectedState) const
```

AST · строки 1593–1640

```
1595 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1596 Если (SelectedNodes.Num() != 1)
1598   Возвращает nullptr
1601 Объявляет — UAnimStateNode* StateNode = Cast<UAnimStateNode>(*SelectedNodes.begin());
1602 Если (StateNode == nullptr)
1604   Возвращает nullptr
1607 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(StateNode));
1608 Если (AnimBlueprint == nullptr)
1610   Возвращает nullptr
1613 Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
1614 Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
1616 Если ((ActiveObject == nullptr) || (Class == nullptr) || Class->GetAnimNodeProperties().Num() == 0)
1618   Возвращает nullptr
1621 Объявляет — FStateMachineDebugData* DebugInfo = Class->GetAnimBlueprintDebugData().StateMachineDebugData.Find(StateNode->GetGraph());
1622 Если (DebugInfo == nullptr)
1624   Возвращает nullptr
1627 Объявляет — int32* StateIndexPtr = DebugInfo->NodeToStateIndex.Find(StateNode);
1628 Если (StateIndexPtr == nullptr)
1630   Возвращает nullptr
1633 Если (!Class->BakedStateMachines.IsValidIndex(DebugInfo->MachineIndex))
1635   Возвращает nullptr
1638 Записывает в OutSelectedState значение *StateIndexPtr
1639 Возвращает const_cast<FAnimNode_StateMachine*>(ActiveObject->GetStateMachineInstanceFromName(Class->BakedStateMachines[DebugInfo->MachineIndex].MachineName))
```

<a id="sym-1001084"></a>

## FAnimationBlueprintEditor::CanSetActiveState

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1642 · function

```
bool FAnimationBlueprintEditor::CanSetActiveState() const
```

AST · строки 1642–1646

```
1644 Объявляет — int32 StateIndex = 0;
1645 Возвращает GetSelectedStateInstance(StateIndex) != nullptr
```

<a id="sym-1001085"></a>

## FAnimationBlueprintEditor::OnSetActiveState

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1648 · function

```
void FAnimationBlueprintEditor::OnSetActiveState()
```

AST · строки 1648–1658

```
1650 Объявляет — int32 StateIndex = 0;
1651 Объявляет — FAnimNode_StateMachine* StateMachineInstance = GetSelectedStateInstance(StateIndex);
1652 Если (StateMachineInstance == nullptr)
1654   Завершает вызов без значения
1657 Вызывает StateMachineInstance->DebugForceState(StateIndex)
```

<a id="sym-1001086"></a>

## FAnimationBlueprintEditor::OnReverseTransition

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1660 · function

```
void FAnimationBlueprintEditor::OnReverseTransition()
```

AST · строки 1660–1677

```
1662 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
1663 Если (SelectedNodes.Num() == 0)
1665   Завершает вызов без значения
1668 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReverseTransition", "Reverse Transition"));
1670 Перебор — for (UObject* Node : SelectedNodes)
1672   Если (UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(Node))
1674     Вызывает TransitionNode->Reverse()
```

<a id="sym-1001087"></a>

## FAnimationBlueprintEditor::CanRemovePosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1679 · function

```
bool FAnimationBlueprintEditor::CanRemovePosePin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1679–1682

```
1681 Возвращает true
```

<a id="sym-1001088"></a>

## FAnimationBlueprintEditor::RecompileAnimBlueprintIfDirty

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1684 · function

```
void FAnimationBlueprintEditor::RecompileAnimBlueprintIfDirty()
```

AST · строки 1684–1693

```
1686 Если (UBlueprint* Blueprint = GetBlueprintObj())
1688   Если (!Blueprint->IsUpToDate())
1690     Вызывает Compile()
```

<a id="sym-1001089"></a>

## FAnimationBlueprintEditor::GetToolkitFName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1695 · function

```
FName FAnimationBlueprintEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "AnimationBlueprintEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1695–1698

```
1697 Возвращает FName("AnimationBlueprintEditor")
```

<a id="sym-1001090"></a>

## FAnimationBlueprintEditor::GetToolkitContextFName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1700 · function

```
FName FAnimationBlueprintEditor::GetToolkitContextFName() const
```

Возвращает результат FName с аргументами "AnimationBlueprintEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1700–1703

```
1702 Возвращает FName("AnimationBlueprintEditor")
```

<a id="sym-1001091"></a>

## FAnimationBlueprintEditor::GetBaseToolkitName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1705 · function

```
FText FAnimationBlueprintEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Animation Blueprint Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1705–1708

```
1707 Возвращает LOCTEXT("AppLabel", "Animation Blueprint Editor")
```

<a id="sym-1001092"></a>

## FAnimationBlueprintEditor::GetToolkitToolTipText

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1710 · function

```
FText FAnimationBlueprintEditor::GetToolkitToolTipText() const
```

AST · строки 1710–1713

```
1712 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(GetBlueprintObj())
```

<a id="sym-1001093"></a>

## FAnimationBlueprintEditor::GetWorldCentricTabPrefix

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1715 · function

```
FString FAnimationBlueprintEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1715–1718

```
1717 Возвращает LOCTEXT("WorldCentricTabPrefix", "Animation Blueprint Editor ").ToString()
```

<a id="sym-1001094"></a>

## FAnimationBlueprintEditor::GetWorldCentricTabColorScale

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1721 · function

```
FLinearColor FAnimationBlueprintEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.5f, 0.25f, 0.35f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1724

```
1723 Возвращает FLinearColor( 0.5f, 0.25f, 0.35f, 0.5f )
```

<a id="sym-1001095"></a>

## FAnimationBlueprintEditor::InitToolMenuContext

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1726 · function

```
void FAnimationBlueprintEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 1726–1738

```
1728 Вызывает IAnimationBlueprintEditor::InitToolMenuContext(MenuContext)
1730 Объявляет — UAnimationBlueprintToolMenuContext* AnimationBlueprintToolMenuContext = NewObject<UAnimationBlueprintToolMenuContext>();
1731 Записывает в AnimationBlueprintToolMenuContext->AnimationBlueprintEditor значение SharedThis(this)
1732 Вызывает MenuContext.AddObject(AnimationBlueprintToolMenuContext)
1734 Объявляет — UPersonaToolMenuContext* Context = NewObject<UPersonaToolMenuContext>();
1735 Вызывает Context->SetToolkit(GetPersonaToolkit())
1737 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-1001096"></a>

## FAnimationBlueprintEditor::GetAssetBrowser

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1740 · function

```
IAnimationSequenceBrowser * FAnimationBlueprintEditor::GetAssetBrowser() const
```

AST · строки 1740–1743

```
1742 Возвращает SequenceBrowser.Pin().Get()
```

<a id="sym-1001097"></a>

## FAnimationBlueprintEditor::OnActiveTabChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1745 · function

```
void FAnimationBlueprintEditor::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 1745–1756

```
1747 Если (!NewlyActivated.IsValid())
1749   Объявляет — TArray<UObject*> ObjArray;
1750   Вызывает Inspector->ShowDetailsForObjects(ObjArray)
1752 Иначе
1754   Вызывает FBlueprintEditor::OnActiveTabChanged(PreviouslyActive, NewlyActivated)
```

<a id="sym-1001098"></a>

## FAnimationBlueprintEditor::SetPreviewMesh

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1758 · function

```
void FAnimationBlueprintEditor::SetPreviewMesh(USkeletalMesh * NewPreviewMesh)
```

AST · строки 1758–1764

```
1760 Если (SkeletonTree.IsValid())
1762   Вызывает SkeletonTree->SetSkeletalMesh(NewPreviewMesh)
```

<a id="sym-1001099"></a>

## FAnimationBlueprintEditor::RefreshPreviewInstanceTrackCurves

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1766 · function

```
void FAnimationBlueprintEditor::RefreshPreviewInstanceTrackCurves()
```

AST · строки 1766–1774

```
1769 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
1770 Если (PreviewMeshComponent->PreviewInstance)
1772   Вызывает PreviewMeshComponent->PreviewInstance->RefreshCurveBoneControllers()
```

<a id="sym-1001100"></a>

## FAnimationBlueprintEditor::PostUndo

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1776 · function

```
void FAnimationBlueprintEditor::PostUndo(bool bSuccess)
```

AST · строки 1776–1798

```
1778 Вызывает DocumentManager->CleanInvalidTabs()
1779 Вызывает DocumentManager->RefreshAllTabs()
1781 Вызывает FBlueprintEditor::PostUndo(bSuccess)
1784 Вызывает RefreshEditors()
1787 Вызывает OnPostUndo.Broadcast()
1789 Вызывает RefreshPreviewInstanceTrackCurves()
1795 Вызывает ClearupPreviewMeshAnimNotifyStates()
1797 Вызывает OnPostCompile()
```

<a id="sym-1001101"></a>

## FAnimationBlueprintEditor::ClearupPreviewMeshAnimNotifyStates

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1800 · function

```
void FAnimationBlueprintEditor::ClearupPreviewMeshAnimNotifyStates()
```

AST · строки 1800–1815

```
1802 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
1803 Если ( PreviewMeshComponent )
1805   Объявляет — UAnimInstance* AnimInstanace = PreviewMeshComponent->GetAnimInstance();
1807   Если (AnimInstanace)
1812     Вызывает AnimInstanace->ActiveAnimNotifyState.Empty()
```

<a id="sym-1001102"></a>

## FAnimationBlueprintEditor::GetPreviewInstance

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1817 · function

```
UAnimInstance * FAnimationBlueprintEditor::GetPreviewInstance() const
```

AST · строки 1817–1842

```
1819 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
1820 Если (PreviewMeshComponent->IsAnimBlueprintInstanced())
1822   Объявляет — UAnimInstance* PreviewInstance = PreviewMeshComponent->GetAnimInstance();
1823   Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
1824   Объявляет — UAnimBlueprint* PreviewAnimBlueprint = AnimBlueprint->GetPreviewAnimationBlueprint();
1825   Если (PreviewAnimBlueprint)
1827     Объявляет — EPreviewAnimationBlueprintApplicationMethod ApplicationMethod = AnimBlueprint->GetPreviewAnimationBlueprintApplicationMethod();
1828     Если (ApplicationMethod == EPreviewAnimationBlueprintApplicationMethod::LinkedLayers)
1830       Записывает в PreviewInstance значение PreviewInstance->GetLinkedAnimLayerInstanceByClass(AnimBlueprint->GeneratedClass.Get())
1832     Иначе
1832       Если (ApplicationMethod == EPreviewAnimationBlueprintApplicationMethod::LinkedAnimGraph)
1834         Записывает в PreviewInstance значение PreviewInstance->GetLinkedAnimGraphInstanceByTag(AnimBlueprint->GetPreviewAnimationBlueprintTag())
1838   Возвращает PreviewInstance
1841 Возвращает nullptr
```

<a id="sym-1001103"></a>

## FAnimationBlueprintEditor::GetCustomDebugObjects

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1844 · function

```
void FAnimationBlueprintEditor::GetCustomDebugObjects(TArray<FCustomDebugObject> & DebugList) const
```

AST · строки 1844–1860

```
1846 Объявляет — UAnimInstance* PreviewInstance = GetPreviewInstance();
1847 Если (PreviewInstance == nullptr)
1849   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
1850   Записывает в PreviewInstance значение PreviewMeshComponent->SavedAnimScriptInstance
1853 Если (PreviewInstance)
1855   Операция — new (DebugList) FCustomDebugObject(PreviewInstance, LOCTEXT("PreviewObjectLabel", "Preview Instance").ToString())
1858 Объявляет — FAnimationBlueprintEditorModule& AnimationBlueprintEditorModule = FModuleManager::GetModuleChecked<FAnimationBlueprintEditorModule>("AnimationBlueprintEditor");
1859 Вызывает AnimationBlueprintEditorModule.OnGetCustomDebugObjects().Broadcast(*this, DebugList)
```

<a id="sym-1001104"></a>

## FAnimationBlueprintEditor::GetCustomDebugObjectLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1862 · function

```
FString FAnimationBlueprintEditor::GetCustomDebugObjectLabel(UObject * ObjectBeingDebugged) const
```

AST · строки 1862–1877

```
1864 Объявляет — UAnimInstance* PreviewInstance = GetPreviewInstance();
1865 Если (PreviewInstance == nullptr)
1867   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
1868   Записывает в PreviewInstance значение PreviewMeshComponent->SavedAnimScriptInstance
1871 Если (PreviewInstance == ObjectBeingDebugged)
1873   Возвращает LOCTEXT("PreviewObjectLabel", "Preview Instance").ToString()
1876 Возвращает FString()
```

<a id="sym-1001105"></a>

## FAnimationBlueprintEditor::CreateDefaultTabContents

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1879 · function

```
void FAnimationBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

AST · строки 1879–1884

```
1881 Вызывает FBlueprintEditor::CreateDefaultTabContents(InBlueprints)
1883 Записывает в PreviewEditor значение SNew(SAnimBlueprintPreviewPropertyEditor, SharedThis(this))
```

<a id="sym-1001106"></a>

## FAnimationBlueprintEditor::GetGraphAppearance

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1886 · function

```
FGraphAppearanceInfo FAnimationBlueprintEditor::GetGraphAppearance(UEdGraph * InGraph) const
```

AST · строки 1886–1896

```
1888 Объявляет — FGraphAppearanceInfo AppearanceInfo = FBlueprintEditor::GetGraphAppearance(InGraph);
1890 Если ( GetBlueprintObj()->IsA(UAnimBlueprint::StaticClass()) )
1892   Записывает в AppearanceInfo.CornerText значение (GetDefault<UAnimationBlueprintEditorSettings>()->bShowGraphCornerText) ? LOCTEXT("AppearanceCornerText_Animation", "ANIMATION") : FText::GetEmpty()
1895 Возвращает AppearanceInfo
```

<a id="sym-1001107"></a>

## FAnimationBlueprintEditor::ClearSelectedActor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1898 · function

```
void FAnimationBlueprintEditor::ClearSelectedActor()
```

AST · строки 1898–1901

```
1900 Вызывает GetPreviewScene()->ClearSelectedActor()
```

<a id="sym-1001108"></a>

## FAnimationBlueprintEditor::ClearSelectedAnimGraphNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1903 · function

```
void FAnimationBlueprintEditor::ClearSelectedAnimGraphNodes()
```

AST · строки 1903–1908

```
1905 Вызывает ReleaseAllManagedNodes()
1907 Вызывает SelectedAnimGraphNodes.Empty()
```

<a id="sym-1001109"></a>

## FAnimationBlueprintEditor::DeselectAll

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1910 · function

```
void FAnimationBlueprintEditor::DeselectAll()
```

AST · строки 1910–1918

```
1912 Если (SkeletonTree)
1914   Вызывает SkeletonTree->DeselectAll()
1916 Вызывает ClearSelectedActor()
1917 Вызывает ClearSelectedAnimGraphNodes()
```

<a id="sym-1001110"></a>

## FAnimationBlueprintEditor::PostRedo

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1920 · function

```
void FAnimationBlueprintEditor::PostRedo(bool bSuccess)
```

AST · строки 1920–1937

```
1922 Вызывает DocumentManager->RefreshAllTabs()
1924 Вызывает FBlueprintEditor::PostRedo(bSuccess)
1927 Вызывает OnPostUndo.Broadcast()
1933 Вызывает ClearupPreviewMeshAnimNotifyStates()
1936 Вызывает OnPostCompile()
```

<a id="sym-1001111"></a>

## FAnimationBlueprintEditor::UndoAction

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1939 · function

```
void FAnimationBlueprintEditor::UndoAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1939–1942

```
1941 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1001112"></a>

## FAnimationBlueprintEditor::RedoAction

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1944 · function

```
void FAnimationBlueprintEditor::RedoAction()
```

Передаёт управление GEditor->RedoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1944–1947

```
1946 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1001113"></a>

## FAnimationBlueprintEditor::NotifyPostChange

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1949 · function

```
void FAnimationBlueprintEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 1949–1964

```
1951 Вызывает FBlueprintEditor::NotifyPostChange(PropertyChangedEvent, PropertyThatChanged)
1954 Перебор — for (TWeakObjectPtr< class UAnimGraphNode_Base > CurrentAnimGraphNode : SelectedAnimGraphNodes)
1956   Если (UAnimGraphNode_Base* CurrentNode = CurrentAnimGraphNode.Get())
1958     Если (FAnimNode_Base* PreviewNode = FindAnimNode(CurrentNode))
1960       Вызывает CurrentNode->CopyNodeDataToPreviewNode(PreviewNode)
```

<a id="sym-1001114"></a>

## FAnimationBlueprintEditor::Tick

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1966 · function

```
void FAnimationBlueprintEditor::Tick(float DeltaTime)
```

AST · строки 1966–1971

```
1968 Вызывает FBlueprintEditor::Tick(DeltaTime)
1970 Вызывает GetPreviewScene()->InvalidateViews()
```

<a id="sym-1001115"></a>

## FAnimationBlueprintEditor::IsEditable

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1973 · function

```
bool FAnimationBlueprintEditor::IsEditable(UEdGraph * InGraph) const
```

AST · строки 1973–1983

```
1975 Объявляет — bool bEditable = FBlueprintEditor::IsEditable(InGraph);
1977 Если (InGraph)
1979   Обновляет bEditable операцией &= с (InGraph->GetTypedOuter<UBlueprint>() == GetBlueprintObj())
1982 Возвращает bEditable
```

<a id="sym-1001116"></a>

## FAnimationBlueprintEditor::GetGraphDecorationString

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1985 · function

```
FText FAnimationBlueprintEditor::GetGraphDecorationString(UEdGraph * InGraph) const
```

AST · строки 1985–1992

```
1987 Если (!IsGraphInCurrentBlueprint(InGraph))
1989   Возвращает LOCTEXT("PersonaExternalGraphDecoration", " External Graph Preview")
1991 Возвращает FText::GetEmpty()
```

<a id="sym-1001117"></a>

## FAnimationBlueprintEditor::GetStatId

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1994 · function

```
TStatId FAnimationBlueprintEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAnimationBlueprintEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1994–1997

```
1996 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAnimationBlueprintEditor, STATGROUP_Tickables)
```

<a id="sym-1001118"></a>

## FAnimationBlueprintEditor::OnBlueprintPreCompile

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 1999 · function

```
void FAnimationBlueprintEditor::OnBlueprintPreCompile(UBlueprint * BlueprintToCompile)
```

AST · строки 1999–2040

```
2001 Если (PersonaToolkit.IsValid())
2003   Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = PersonaToolkit->GetPreviewMeshComponent();
2004   Если (PreviewMeshComponent && PreviewMeshComponent->PreviewInstance)
2009     Объявляет — UAnimPreviewInstance* Instance = PreviewMeshComponent->PreviewInstance;
2010     Объявляет — USkeletalMeshComponent* SkelMeshComp = Instance->GetSkelMeshComponent();
2012     Цикл — for(int32 Idx = Instance->ActiveAnimNotifyState.Num() - 1 ; Idx >= 0 ; --Idx)
2014       Объявляет — FAnimNotifyEvent& Event = Instance->ActiveAnimNotifyState[Idx];
2015       Объявляет — const FAnimNotifyEventReference& EventReference = Instance->ActiveAnimNotifyEventReference[Idx];
2016       Если (Event.NotifyStateClass->GetClass() == BlueprintToCompile->GeneratedClass)
2018         Вызывает Event.NotifyStateClass->NotifyEnd(SkelMeshComp, Cast<UAnimSequenceBase>(Event.NotifyStateClass->GetOuter()), EventReference)
2019         Вызывает check(Instance->ActiveAnimNotifyState.Num() == Instance->ActiveAnimNotifyEventReference.Num())
2020         Вызывает Instance->ActiveAnimNotifyState.RemoveAt(Idx)
2021         Вызывает Instance->ActiveAnimNotifyEventReference.RemoveAt(Idx)
2027 Если (GetObjectsCurrentlyBeingEdited()->Num() > 0 && BlueprintToCompile == GetBlueprintObj())
2030   Записывает в DebuggedMeshComponent значение nullptr
2032   Объявляет — UAnimInstance* CurrentDebugObject = Cast<UAnimInstance>(BlueprintToCompile->GetObjectBeingDebugged());
2033   Если (CurrentDebugObject)
2036     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseOtherEditors(CurrentDebugObject, nullptr)
2037     Записывает в DebuggedMeshComponent значение CurrentDebugObject->GetSkelMeshComponent()
```

<a id="sym-1001119"></a>

## FAnimationBlueprintEditor::OnBlueprintPostCompile

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2042 · function

```
void FAnimationBlueprintEditor::OnBlueprintPostCompile(UBlueprint * InBlueprint)
```

AST · строки 2042–2087

```
2044 Если (InBlueprint == GetBlueprintObj())
2046   Если (DebuggedMeshComponent != nullptr)
2048     Если (DebuggedMeshComponent->GetAnimInstance() == nullptr)
2051       Вызывает DebuggedMeshComponent->InitAnim(true)
2055     Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
2056     Объявляет — UAnimBlueprint* PreviewAnimBlueprint = AnimBlueprint ? AnimBlueprint->GetPreviewAnimationBlueprint() : nullptr;
2058     Если (PreviewAnimBlueprint)
2060       Вызывает PersonaToolkit->GetPreviewScene()->SetPreviewAnimationBlueprint(PreviewAnimBlueprint, AnimBlueprint)
2063     Если (UAnimInstance* NewInstance = DebuggedMeshComponent->GetAnimInstance())
2065       Если ((AnimBlueprint && NewInstance->IsA(AnimBlueprint->GeneratedClass)) || (PreviewAnimBlueprint && NewInstance->IsA(PreviewAnimBlueprint->GeneratedClass)))
2067         Вызывает PersonaUtils::SetObjectBeingDebugged(AnimBlueprint, NewInstance)
2073   Вызывает ClearSelectedAnimGraphNodes()
2076   Вызывает OnPostCompile()
2079   Записывает в DebuggedMeshComponent значение nullptr
2083 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetPreviewScene()->GetPreviewMeshComponent())
2085   Вызывает SkeletalMeshComponent->SetComponentTickEnabled(true)
```

<a id="sym-1001120"></a>

## FAnimationBlueprintEditor::OnBlueprintChangedImpl

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2089 · function

```
void FAnimationBlueprintEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled)
```

AST · строки 2089–2095

```
2091 Вызывает FBlueprintEditor::OnBlueprintChangedImpl(InBlueprint, bIsJustBeingCompiled)
2094 Вызывает OnPostCompile()
```

<a id="sym-1001121"></a>

## FAnimationBlueprintEditor::CreateEditorModeManager

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2097 · function

```
void FAnimationBlueprintEditor::CreateEditorModeManager()
```

AST · строки 2097–2100

```
2099 Записывает в EditorModeManager значение MakeShareable(FModuleManager::LoadModuleChecked<FPersonaModule>("Persona").CreatePersonaEditorModeManager())
```

<a id="sym-1001122"></a>

## FAnimationBlueprintEditor::IsSectionVisible

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2102 · function

```
bool FAnimationBlueprintEditor::IsSectionVisible(NodeSectionID::Type InSectionID) const
```

AST · строки 2102–2134

```
2104 Объявляет — const UAnimBlueprintSettings* AnimBlueprintSettings = GetDefault<UAnimBlueprintSettings>();
2106 Выбор ветви — switch (InSectionID)
2108   Ветка NodeSectionID::GRAPH
2109     Возвращает AnimBlueprintSettings->bAllowEventGraphs
2110   Ветка NodeSectionID::ANIMGRAPH
2111   Ветка NodeSectionID::ANIMLAYER
2112   Ветка NodeSectionID::FUNCTION
2113   Ветка NodeSectionID::FUNCTION_OVERRIDABLE
2114   Ветка NodeSectionID::INTERFACE
2115     Возвращает true
2116   Ветка NodeSectionID::MACRO
2117     Возвращает AnimBlueprintSettings->bAllowMacros
2118   Ветка NodeSectionID::VARIABLE
2119     Возвращает true
2120   Ветка NodeSectionID::COMPONENT
2121     Возвращает false
2122   Ветка NodeSectionID::DELEGATE
2123     Возвращает AnimBlueprintSettings->bAllowDelegates
2124   Ветка NodeSectionID::USER_ENUM
2125   Ветка NodeSectionID::LOCAL_VARIABLE
2126   Ветка NodeSectionID::USER_STRUCT
2127   Ветка NodeSectionID::USER_SORTED
2128     Возвращает true
2129   Ветка default
2130     Выходит из ближайшего цикла или switch — break;
2133 Возвращает true
```

<a id="sym-1001123"></a>

## FAnimationBlueprintEditor::AreEventGraphsAllowed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2136 · function

```
bool FAnimationBlueprintEditor::AreEventGraphsAllowed() const
```

AST · строки 2136–2140

```
2138 Объявляет — const UAnimBlueprintSettings* AnimBlueprintSettings = GetDefault<UAnimBlueprintSettings>();
2139 Возвращает AnimBlueprintSettings->bAllowEventGraphs
```

<a id="sym-1001124"></a>

## FAnimationBlueprintEditor::AreMacrosAllowed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2142 · function

```
bool FAnimationBlueprintEditor::AreMacrosAllowed() const
```

AST · строки 2142–2146

```
2144 Объявляет — const UAnimBlueprintSettings* AnimBlueprintSettings = GetDefault<UAnimBlueprintSettings>();
2145 Возвращает AnimBlueprintSettings->bAllowMacros
```

<a id="sym-1001125"></a>

## FAnimationBlueprintEditor::AreDelegatesAllowed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2148 · function

```
bool FAnimationBlueprintEditor::AreDelegatesAllowed() const
```

AST · строки 2148–2152

```
2150 Объявляет — const UAnimBlueprintSettings* AnimBlueprintSettings = GetDefault<UAnimBlueprintSettings>();
2151 Возвращает AnimBlueprintSettings->bAllowDelegates
```

<a id="sym-1001126"></a>

## FAnimationBlueprintEditor::OnCreateComment

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2154 · function

```
void FAnimationBlueprintEditor::OnCreateComment()
```

AST · строки 2154–2165

```
2156 Объявляет — TSharedPtr<SGraphEditor> GraphEditor = FocusedGraphEdPtr.Pin();
2157 Если (GraphEditor.IsValid())
2159   Если (UEdGraph* Graph = GraphEditor->GetCurrentGraph())
2161     Объявляет — FEdGraphSchemaAction_K2AddComment CommentAction;
2162     Вызывает CommentAction.PerformAction(Graph, nullptr, GraphEditor->GetPasteLocation2f())
```

<a id="sym-1001127"></a>

## FAnimationBlueprintEditor::JumpToHyperlink

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2167 · function

```
void FAnimationBlueprintEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename)
```

AST · строки 2167–2178

```
2169 Если (const UBlendSpaceGraph* BlendSpaceGraph = Cast<UBlendSpaceGraph>(ObjectReference))
2171   Объявляет — TSharedRef<FTabPayload_BlendSpaceGraph> Payload = FTabPayload_BlendSpaceGraph::Make(BlendSpaceGraph);
2172   Вызывает DocumentManager->OpenDocument(Payload, FDocumentTracker::OpenNewDocument)
2174 Иначе
2176   Вызывает FBlueprintEditor::JumpToHyperlink(ObjectReference, bRequestRename)
```

<a id="sym-1001128"></a>

## FAnimationBlueprintEditor::GetPreviewScene

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2180 · function

```
TSharedRef<IPersonaPreviewScene> FAnimationBlueprintEditor::GetPreviewScene() const
```

Возвращает результат PersonaToolkit->GetPreviewScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2180–2183

```
2182 Возвращает PersonaToolkit->GetPreviewScene()
```

<a id="sym-1001129"></a>

## FAnimationBlueprintEditor::HandleObjectsSelected

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2185 · function

```
void FAnimationBlueprintEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

Передаёт управление SetDetailObjects с аргументами InObjects. Сам вызов записан как отдельная инструкция.

AST · строки 2185–2188

```
2187 Вызывает SetDetailObjects(InObjects)
```

<a id="sym-1001130"></a>

## FAnimationBlueprintEditor::HandleObjectSelected

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2190 · function

```
void FAnimationBlueprintEditor::HandleObjectSelected(UObject * InObject)
```

Передаёт управление SetDetailObject с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 2190–2193

```
2192 Вызывает SetDetailObject(InObject)
```

<a id="sym-1001131"></a>

## FAnimationBlueprintEditor::HandleSelectionChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2195 · function

```
void FAnimationBlueprintEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

AST · строки 2195–2200

```
2197 Объявляет — TArray<UObject*> Objects;
2198 Вызывает Algo::TransformIf(InSelectedItems, Objects, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject() != nullptr; }, [](const TSharedPtr<ISkeletonTreeItem>& InItem) { return InItem->GetObject(); })
2199 Вызывает SetDetailObjects(Objects)
```

<a id="sym-1001132"></a>

## FAnimationBlueprintEditor::HandleSelectionChanged::__anon6f88ea9d0402

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2198 · function

```
FAnimationBlueprintEditor::HandleSelectionChanged::__anon6f88ea9d0402(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1001132)

<a id="sym-1001133"></a>

## FAnimationBlueprintEditor::HandleSelectionChanged::__anon6f88ea9d0502

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2198 · function

```
FAnimationBlueprintEditor::HandleSelectionChanged::__anon6f88ea9d0502(const TSharedPtr<ISkeletonTreeItem>& InItem)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1001133)

<a id="sym-1001134"></a>

## FAnimationBlueprintEditor::HandleGetObject

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2202 · function

```
UObject * FAnimationBlueprintEditor::HandleGetObject()
```

Возвращает результат GetEditingObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2202–2205

```
2204 Возвращает GetEditingObject()
```

<a id="sym-1001135"></a>

## FAnimationBlueprintEditor::HandleOpenNewAsset

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2207 · function

```
void FAnimationBlueprintEditor::HandleOpenNewAsset(UObject * InNewAsset)
```

AST · строки 2207–2210

```
2209 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InNewAsset)
```

<a id="sym-1001136"></a>

## FAnimationBlueprintEditor::AddReferencedObjects

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2212 · function

```
void FAnimationBlueprintEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  EditorOptions . Сам вызов записан как отдельная инструкция.

AST · строки 2212–2215

```
2214 Вызывает Collector.AddReferencedObject( EditorOptions )
```

<a id="sym-1001137"></a>

## FAnimationBlueprintEditor::FindAnimNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2217 · function

```
FAnimNode_Base * FAnimationBlueprintEditor::FindAnimNode(UAnimGraphNode_Base * AnimGraphNode) const
```

AST · строки 2217–2239

```
2219 Объявляет — FAnimNode_Base* AnimNode = nullptr;
2220 Если (AnimGraphNode)
2222   Объявляет — USkeletalMeshComponent* SkeletalMeshComponentToUse = nullptr;
2223   Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(GetAnimBlueprint()->GetObjectBeingDebugged()))
2225     Записывает в SkeletalMeshComponentToUse значение AnimInstance->GetSkelMeshComponent()
2227   Иначе
2229     Записывает в SkeletalMeshComponentToUse значение GetPreviewScene()->GetPreviewMeshComponent()
2232   Если (SkeletalMeshComponentToUse != nullptr && SkeletalMeshComponentToUse->GetAnimInstance() != nullptr)
2234     Записывает в AnimNode значение AnimGraphNode->FindDebugAnimNode(SkeletalMeshComponentToUse)
2238 Возвращает AnimNode
```

<a id="sym-1001138"></a>

## FAnimationBlueprintEditor::OnSelectedNodesChangedImpl

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2241 · function

```
void FAnimationBlueprintEditor::OnSelectedNodesChangedImpl(const TSet<class UObject * > & NewSelection)
```

AST · строки 2241–2322

```
2243 Вызывает FBlueprintEditor::OnSelectedNodesChangedImpl(NewSelection)
2245 Объявляет — IPersonaEditorModeManager* const PersonaEditorModeManager = static_cast<IPersonaEditorModeManager*>(&GetEditorModeManager());
2247 Если (PersonaEditorModeManager)
2251   Операция — using FSelectedNodePtr = TWeakObjectPtr< class UAnimGraphNode_Base >;
2253   Объявляет — TArray< FSelectedNodePtr > AddSelection;
2254   Объявляет — TArray< FSelectedNodePtr > RemSelection;
2258   Объявляет — TArray< FSelectedNodePtr > OldSelectionSorted(SelectedAnimGraphNodes);
2259   Объявляет — TArray< FSelectedNodePtr > NewSelectionSorted;
2261   Перебор — for (UObject* NewSelectedObject : NewSelection)
2263     Если (UAnimGraphNode_Base* NewSelectedAnimGraphNode = Cast<UAnimGraphNode_Base>(NewSelectedObject))
2265       Вызывает NewSelectionSorted.Add(NewSelectedAnimGraphNode)
2269   Объявляет — auto SortPredicate = [](const FSelectedNodePtr& Lhs, const FSelectedNodePtr& Rhs) { return Lhs.Get() < Rhs.Get(); };
2271   Вызывает OldSelectionSorted.Sort(SortPredicate)
2272   Вызывает NewSelectionSorted.Sort(SortPredicate)
2274   Вызывает SortedContainerDifference(OldSelectionSorted, NewSelectionSorted, AddSelection, RemSelection, SortPredicate)
2277   Вызывает ReleaseAllManagedNodes()
2281   Перебор — for (FSelectedNodePtr CurrentAnimGraphNode : RemSelection)
2283     Вызывает SelectedAnimGraphNodes.Remove(CurrentAnimGraphNode)
2287   Перебор — for (FSelectedNodePtr CurrentAnimGraphNode : AddSelection)
2289     Вызывает SelectedAnimGraphNodes.Add(CurrentAnimGraphNode)
2292   Вызывает AcquireAllManagedNodes()
2295 Записывает в bSelectRegularNode значение false
2296 Цикл — for (FGraphPanelSelectionSet::TConstIterator It(NewSelection); It; ++It)
2298   Объявляет — UEdGraphNode_Comment* SeqNode = Cast<UEdGraphNode_Comment>(*It);
2299   Объявляет — UAnimStateNodeBase* AnimGraphNodeBase = Cast<UAnimStateNodeBase>(*It);
2300   Объявляет — UAnimStateEntryNode* AnimStateEntryNode = Cast<UAnimStateEntryNode>(*It);
2301   Если (!SeqNode && !AnimGraphNodeBase && !AnimStateEntryNode)
2303     Записывает в bSelectRegularNode значение true
2304     Выходит из ближайшего цикла или switch — break;
2308 Если (bHideUnrelatedNodes && !bLockNodeFadeState)
2310   Вызывает ResetAllNodesUnrelatedStates()
2312   Если ( bSelectRegularNode )
2314     Вызывает HideUnrelatedNodes()
2318 Если (GetDefault<UAnimationBlueprintEditorSettings>()->bPoseWatchSelectedNodes)
2320   Вызывает HandlePoseWatchSelectedNodes()
```

<a id="sym-1001139"></a>

## FAnimationBlueprintEditor::OnSelectedNodesChangedImpl::__anon6f88ea9d0602

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2269 · function

```
FAnimationBlueprintEditor::OnSelectedNodesChangedImpl::__anon6f88ea9d0602(const FSelectedNodePtr& Lhs, const FSelectedNodePtr& Rhs)
```

Лямбда AST · строки 2269–2269

```
2269 Захват лямбды — []
2269 Возвращает Lhs.Get() < Rhs.Get()
```

<a id="sym-1001140"></a>

## FAnimationBlueprintEditor::HandlePoseWatchSelectedNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2324 · function

```
void FAnimationBlueprintEditor::HandlePoseWatchSelectedNodes()
```

AST · строки 2324–2362

```
2326 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
2327 Если (FocusedGraphEd.IsValid())
2329   Вызывает ReleaseAllManagedNodes()
2331   Объявляет — UAnimBlueprint* AnimBP = GetAnimBlueprint();
2332   Объявляет — TArray<UEdGraphNode*> AllNodes = FocusedGraphEd->GetCurrentGraph()->Nodes;
2334   Объявляет — FGraphPanelSelectionSet SelectionNodes = GetSelectedNodes();
2336   Перебор — for (UEdGraphNode* Node : AllNodes)
2338     Объявляет — UAnimGraphNode_Base* GraphNode = Cast<UAnimGraphNode_Base>(Node);
2339     Объявляет — UPoseWatch* PoseWatch = AnimationEditorUtils::FindPoseWatchForNode(GraphNode, AnimBP);
2340     Если (GraphNode)
2342       Если (SelectionNodes.Contains(Node))
2344         Если (!PoseWatch && GraphNode->IsPoseWatchable())
2346           Записывает в PoseWatch значение AnimationEditorUtils::MakePoseWatchForNode(AnimBP, GraphNode)
2347           Вызывает PoseWatch->SetShouldDeleteOnDeselect(true)
2350       Иначе
2352         Если (PoseWatch && PoseWatch->GetShouldDeleteOnDeselect())
2354           Вызывает AnimationEditorUtils::RemovePoseWatch(PoseWatch, AnimBP)
2360   Вызывает AcquireAllManagedNodes()
```

<a id="sym-1001141"></a>

## FAnimationBlueprintEditor::RemoveAllSelectionPoseWatches

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2364 · function

```
void FAnimationBlueprintEditor::RemoveAllSelectionPoseWatches()
```

AST · строки 2364–2389

```
2366 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
2367 Если (FocusedGraphEd.IsValid())
2369   Вызывает ReleaseAllManagedNodes()
2371   Объявляет — UAnimBlueprint* AnimBP = GetAnimBlueprint();
2372   Объявляет — TArray<UEdGraphNode*> AllNodes = FocusedGraphEd->GetCurrentGraph()->Nodes;
2374   Перебор — for (UEdGraphNode* Node : AllNodes)
2376     Объявляет — UAnimGraphNode_Base* GraphNode = Cast<UAnimGraphNode_Base>(Node);
2377     Если (GraphNode)
2379       Объявляет — UPoseWatch* PoseWatch = AnimationEditorUtils::FindPoseWatchForNode(GraphNode, AnimBP);
2380       Если (PoseWatch && PoseWatch->GetShouldDeleteOnDeselect())
2382         Вызывает AnimationEditorUtils::RemovePoseWatch(PoseWatch, AnimBP)
2387   Вызывает AcquireAllManagedNodes()
```

<a id="sym-1001142"></a>

## FAnimationBlueprintEditor::OnPostCompile

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2390 · function

```
void FAnimationBlueprintEditor::OnPostCompile()
```

AST · строки 2390–2418

```
2393 Если (CurrentUISelection == FBlueprintEditor::SelectionState_Graph)
2395   Объявляет — FGraphPanelSelectionSet SelectionSet = GetSelectedNodes();
2396   Вызывает OnSelectedNodesChangedImpl(SelectionSet)
2397   Вызывает FocusInspectorOnGraphSelection(SelectionSet, /*bForceRefresh=*/ true)
2401 Объявляет — UEdGraph* FocusedGraph = GetFocusedGraph();
2402 Если (FocusedGraph)
2405   Перебор — for (UEdGraphNode* Node : FocusedGraph->Nodes)
2407     Объявляет — UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(Node);
2408     Если (AnimGraphNode)
2410       Объявляет — FAnimNode_Base* AnimNode = FindAnimNode(AnimGraphNode);
2411       Если (AnimNode)
2413         Вызывает AnimGraphNode->CopyNodeDataToPreviewNode(AnimNode)
```

<a id="sym-1001143"></a>

## FAnimationBlueprintEditor::HandlePinDefaultValueChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2420 · function

```
void FAnimationBlueprintEditor::HandlePinDefaultValueChanged(UEdGraphPin * InPinThatChanged)
```

AST · строки 2420–2431

```
2422 Объявляет — UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(InPinThatChanged->GetOwningNode());
2423 Если (AnimGraphNode)
2425   Объявляет — FAnimNode_Base* AnimNode = FindAnimNode(AnimGraphNode);
2426   Если (AnimNode)
2428     Вызывает AnimGraphNode->CopyNodeDataToPreviewNode(AnimNode)
```

<a id="sym-1001144"></a>

## FAnimationBlueprintEditor::HandleSetObjectBeingDebugged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2433 · function

```
void FAnimationBlueprintEditor::HandleSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 2433–2490

```
2435 Вызывает FBlueprintEditor::HandleSetObjectBeingDebugged(InObject)
2438 Если (CurrentUISelection == FBlueprintEditor::SelectionState_Graph)
2440   Объявляет — FGraphPanelSelectionSet SelectionSet = GetSelectedNodes();
2441   Вызывает OnSelectedNodesChangedImpl(SelectionSet)
2444 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(InObject))
2446   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = AnimInstance->GetSkelMeshComponent();
2447   Если (SkeletalMeshComponent)
2450     Если (InObject->GetWorld()->IsPreviewWorld())
2452       Вызывает GetPreviewScene()->ShowDefaultMode()
2453       Если (GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance)
2455         Вызывает GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->SetDebugSkeletalMeshComponent(nullptr)
2457       Если (GetPreviewScene()->GetPreviewMeshComponent()->bTrackAttachedInstanceLOD)
2459         Записывает в GetPreviewScene()->GetPreviewMeshComponent()->bTrackAttachedInstanceLOD значение false
2460         Вызывает GetPreviewScene()->GetPreviewMeshComponent()->SetForcedLOD(0)
2463     Иначе
2466       Вызывает GetPreviewScene()->GetPreviewMeshComponent()->EnablePreview(true, nullptr)
2467       Если (GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance)
2469         Вызывает GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->SetDebugSkeletalMeshComponent(SkeletalMeshComponent)
2470         Записывает в GetPreviewScene()->GetPreviewMeshComponent()->bTrackAttachedInstanceLOD значение true
2475 Иначе
2478   Вызывает GetPreviewScene()->ShowDefaultMode()
2479   Если (GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance)
2481     Вызывает GetPreviewScene()->GetPreviewMeshComponent()->PreviewInstance->SetDebugSkeletalMeshComponent(nullptr)
2484   Если (GetPreviewScene()->GetPreviewMeshComponent()->bTrackAttachedInstanceLOD)
2486     Записывает в GetPreviewScene()->GetPreviewMeshComponent()->bTrackAttachedInstanceLOD значение false
2487     Вызывает GetPreviewScene()->GetPreviewMeshComponent()->SetForcedLOD(0)
```

<a id="sym-1001145"></a>

## FAnimationBlueprintEditor::HandlePreviewMeshChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2492 · function

```
void FAnimationBlueprintEditor::HandlePreviewMeshChanged(USkeletalMesh * OldPreviewMesh,USkeletalMesh * NewPreviewMesh)
```

AST · строки 2492–2499

```
2494 Объявляет — UObject* Object = GetBlueprintObj()->GetObjectBeingDebugged();
2495 Если (Object)
2497   Вызывает HandleSetObjectBeingDebugged(Object)
```

<a id="sym-1001146"></a>

## FAnimationBlueprintEditor::HandleViewportCreated

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2501 · function

```
void FAnimationBlueprintEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

AST · строки 2501–2683

```
2503 Объявляет — auto GetCompilationStateText = [this]() { if (UBlueprint* Blueprint = GetBlueprintObj()) { switch (Blueprint->Status) { case BS_UpToDate: case BS_UpToDateWithWarnings: // Fall thru and return empty string break; case BS_Dirty: return LOCTEXT("AnimBP_Dirty", "Preview out of date"); case BS_Error: return LOCTEXT("AnimBP_CompileError", "Compile Error"); default: return LOCTEXT("AnimBP_UnknownStatus", "Unknown Status"); } } return FText::GetEmpty(); };
2525 Объявляет — auto GetCompilationStateVisibility = [this]() { if (UBlueprint* Blueprint = GetBlueprintObj()) { const bool bUpToDate = (Blueprint->Status == BS_UpToDate) || (Blueprint->Status == BS_UpToDateWithWarnings); return bUpToDate ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; };
2536 Объявляет — auto GetCompileButtonVisibility = [this]() { if (UBlueprint* Blueprint = GetBlueprintObj()) { return (Blueprint->Status == BS_Dirty) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; };
2546 Объявляет — auto CompileBlueprint = [this]() { if (UBlueprint* Blueprint = GetBlueprintObj()) { if (!Blueprint->IsUpToDate()) { Compile(); } } return FReply::Handled(); };
2559 Объявляет — auto GetErrorSeverity = [this]() { if (UBlueprint* Blueprint = GetBlueprintObj()) { return (Blueprint->Status == BS_Error) ? EMessageSeverity::Error : EMessageSeverity::Warning; } return EMessageSeverity::Warning; };
2569 Объявляет — auto GetIcon = [this]() { if (UBlueprint* Blueprint = GetBlueprintObj()) { return (Blueprint->Status == BS_Error) ? FEditorFontGlyphs::Exclamation_Triangle : FEditorFontGlyphs::Eye; } return FEditorFontGlyphs::Eye; };
2579 Вызывает InPersonaViewport->AddNotification(MakeAttributeLambda(GetErrorSeverity), false, SNew(SHorizontalBox) .Visibility_Lambda(GetCompilationStateVisibility) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) .ToolTipText_Lambda(GetCompilationStateText) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text_Lambda(GetIcon) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda(GetCompilationStateText) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .Visibility_Lambda(GetCompileButtonVisibility) .ToolTipText(LOCTEXT("AnimBPViewportCompileButtonToolTip", "Compile this Animation Blueprint to update the preview to reflect any recent changes.")) .OnClicked_Lambda(CompileBlueprint) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Cog) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Text(LOCTEXT("AnimBPViewportCompileButtonLabel", "Compile")) ] ] ], FPersonaViewportNotificationOptions(TAttribute<EVisibility>::Create(GetCompilationStateVisibility)) )
2643 Объявляет — auto GetInfiniteLoopVisibility = [this]() { if (USkeletalMeshComponent* SkeletalMeshComponent = GetPreviewScene()->GetPreviewMeshComponent()) { return SkeletalMeshComponent->IsComponentTickEnabled() ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; };
2652 Вызывает InPersonaViewport->AddNotification(EMessageSeverity::Error, false, SNew(SHorizontalBox) .Visibility_Lambda(GetInfiniteLoopVisibility) +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 4.0f) [ SNew(SHorizontalBox) .ToolTipText_Lambda(GetCompilationStateText) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text(LOCTEXT("InfiniteLoopDetected", "Infinite Loop Detected")) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") ] ], FPersonaViewportNotificationOptions(TAttribute<EVisibility>::Create(GetInfiniteLoopVisibility)) )
```

<a id="sym-1001147"></a>

## FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0702

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2504 · function

```
FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0702()
```

Лямбда AST · строки 2504–2523

```
2503 Захват лямбды — [this]
2505 Если (UBlueprint* Blueprint = GetBlueprintObj())
2507   Выбор ветви — switch (Blueprint->Status)
2509     Ветка BS_UpToDate
2510     Ветка BS_UpToDateWithWarnings
2512       Выходит из ближайшего цикла или switch — break;
2513     Ветка BS_Dirty
2514       Возвращает LOCTEXT("AnimBP_Dirty", "Preview out of date")
2515     Ветка BS_Error
2516       Возвращает LOCTEXT("AnimBP_CompileError", "Compile Error")
2517     Ветка default
2518       Возвращает LOCTEXT("AnimBP_UnknownStatus", "Unknown Status")
2522 Возвращает FText::GetEmpty()
```

<a id="sym-1001148"></a>

## FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0802

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2526 · function

```
FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0802()
```

Лямбда AST · строки 2526–2534

```
2525 Захват лямбды — [this]
2527 Если (UBlueprint* Blueprint = GetBlueprintObj())
2529   Объявляет — const bool bUpToDate = (Blueprint->Status == BS_UpToDate) || (Blueprint->Status == BS_UpToDateWithWarnings);
2530   Возвращает bUpToDate ? EVisibility::Collapsed : EVisibility::Visible
2533 Возвращает EVisibility::Collapsed
```

<a id="sym-1001149"></a>

## FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0902

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2537 · function

```
FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0902()
```

Лямбда AST · строки 2537–2544

```
2536 Захват лямбды — [this]
2538 Если (UBlueprint* Blueprint = GetBlueprintObj())
2540   Возвращает (Blueprint->Status == BS_Dirty) ? EVisibility::Visible : EVisibility::Collapsed
2543 Возвращает EVisibility::Collapsed
```

<a id="sym-1001150"></a>

## FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0a02

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2547 · function

```
FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0a02()
```

Лямбда AST · строки 2547–2557

```
2546 Захват лямбды — [this]
2548 Если (UBlueprint* Blueprint = GetBlueprintObj())
2550   Если (!Blueprint->IsUpToDate())
2552     Вызывает Compile()
2556 Возвращает FReply::Handled()
```

<a id="sym-1001151"></a>

## FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0b02

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2560 · function

```
FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0b02()
```

Лямбда AST · строки 2560–2567

```
2559 Захват лямбды — [this]
2561 Если (UBlueprint* Blueprint = GetBlueprintObj())
2563   Возвращает (Blueprint->Status == BS_Error) ? EMessageSeverity::Error : EMessageSeverity::Warning
2566 Возвращает EMessageSeverity::Warning
```

<a id="sym-1001152"></a>

## FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0c02

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2570 · function

```
FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0c02()
```

Лямбда AST · строки 2570–2577

```
2569 Захват лямбды — [this]
2571 Если (UBlueprint* Blueprint = GetBlueprintObj())
2573   Возвращает (Blueprint->Status == BS_Error) ? FEditorFontGlyphs::Exclamation_Triangle : FEditorFontGlyphs::Eye
2576 Возвращает FEditorFontGlyphs::Eye
```

<a id="sym-1001153"></a>

## FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0d02

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2644 · function

```
FAnimationBlueprintEditor::HandleViewportCreated::__anon6f88ea9d0d02()
```

Лямбда AST · строки 2644–2650

```
2643 Захват лямбды — [this]
2645 Если (USkeletalMeshComponent* SkeletalMeshComponent = GetPreviewScene()->GetPreviewMeshComponent())
2647   Возвращает SkeletalMeshComponent->IsComponentTickEnabled() ? EVisibility::Collapsed : EVisibility::Visible
2649 Возвращает EVisibility::Collapsed
```

<a id="sym-1001154"></a>

## FAnimationBlueprintEditor::LoadEditorSettings

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2685 · function

```
void FAnimationBlueprintEditor::LoadEditorSettings()
```

AST · строки 2685–2693

```
2687 Записывает в EditorOptions значение NewObject<UAnimationBlueprintEditorOptions>()
2689 Если (EditorOptions->bHideUnrelatedNodes)
2691   Вызывает ToggleHideUnrelatedNodes()
```

<a id="sym-1001155"></a>

## FAnimationBlueprintEditor::SaveEditorSettings

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2695 · function

```
void FAnimationBlueprintEditor::SaveEditorSettings()
```

AST · строки 2695–2702

```
2697 Если ( EditorOptions )
2699   Записывает в EditorOptions->bHideUnrelatedNodes значение bHideUnrelatedNodes
2700   Вызывает EditorOptions->SaveConfig()
```

<a id="sym-1001156"></a>

## FAnimationBlueprintEditor::HandlePreviewAnimBlueprintCompiled

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2704 · function

```
void FAnimationBlueprintEditor::HandlePreviewAnimBlueprintCompiled(UBlueprint * InBlueprint)
```

AST · строки 2704–2712

```
2706 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
2707 Объявляет — UAnimBlueprint* PreviewAnimBlueprint = AnimBlueprint->GetPreviewAnimationBlueprint();
2708 Если (PreviewAnimBlueprint)
2710   Вызывает GetPreviewScene()->SetPreviewAnimationBlueprint(PreviewAnimBlueprint, AnimBlueprint)
```

<a id="sym-1001157"></a>

## FAnimationBlueprintEditor::HandleAnimationSequenceBrowserCreated

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2714 · function

```
void FAnimationBlueprintEditor::HandleAnimationSequenceBrowserCreated(const TSharedRef<IAnimationSequenceBrowser> & InSequenceBrowser)
```

Выполняет присваивание SequenceBrowser из InSequenceBrowser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2714–2717

```
2716 Записывает в SequenceBrowser значение InSequenceBrowser
```

<a id="sym-1001158"></a>

## FAnimationBlueprintEditor::HandleScriptException

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.cpp, строка 2719 · function

```
void FAnimationBlueprintEditor::HandleScriptException(const UObject * InObject,const FFrame & InFrame,const FBlueprintExceptionInfo & InInfo)
```

AST · строки 2719–2737

```
2722 Если (InInfo.GetType() == EBlueprintExceptionType::InfiniteLoop)
2724   Если (InObject && InObject->IsA<UAnimInstance>())
2726     Объявляет — UWorld* ObjectWorld = InObject->GetWorld();
2727     Объявляет — TSharedRef<IPersonaPreviewScene> ThisPreviewScene = GetPreviewScene();
2728     Если (ObjectWorld == ThisPreviewScene->GetWorld())
2730       Если (USkeletalMeshComponent* SkeletalMeshComponent = ThisPreviewScene->GetPreviewMeshComponent())
2732         Вызывает SkeletalMeshComponent->SetComponentTickEnabled(false)
```

<a id="sym-1001159"></a>

## FAnimationBlueprintEditorModes::GetLocalizedMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 57 · function

```
FText FAnimationBlueprintEditorModes::GetLocalizedMode(const FName InMode)
```

AST · строки 57–72

```
59 Объявляет — static TMap< FName, FText > LocModes;
61 Если (LocModes.Num() == 0)
63   Вызывает LocModes.Add(AnimationBlueprintEditorMode, NSLOCTEXT("AnimationBlueprintEditorModes", "AnimationBlueprintEditorMode", "Animation Blueprint"))
64   Вызывает LocModes.Add(AnimationBlueprintInterfaceEditorMode, NSLOCTEXT("AnimationBlueprintEditorModes", "AnimationBlueprintInterface EditorMode", "Animation Blueprint Interface"))
65   Вызывает LocModes.Add(AnimationBlueprintTemplateEditorMode, NSLOCTEXT("AnimationBlueprintEditorModes", "AnimationBlueprintTemplate EditorMode", "Animation Blueprint Template"))
68 Вызывает check(InMode != NAME_None)
69 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
70 Вызывает check(OutDesc)
71 Возвращает *OutDesc
```

<a id="sym-1001160"></a>

## FAnimationBlueprintEditorModes::FAnimationBlueprintEditorModes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 74 · function

```
FAnimationBlueprintEditorModes::FAnimationBlueprintEditorModes()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1001161"></a>

## FAnimationBlueprintEditor::InitAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 111 · prototype

```
void FAnimationBlueprintEditor::InitAnimationBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UAnimBlueprint * InAnimBlueprint)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001051)

Комментарий исходника

```
Edits the specified character asset(s)

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InitSkeleton			The skeleton to edit.  If specified, Blueprint must be NULL.
@param	InitAnimBlueprint		The blueprint object to start editing.  If specified, Skeleton and AnimationAsset must be NULL.
@param	InitAnimationAsset		The animation asset to edit.  If specified, Blueprint must be NULL.
@param	InitMesh				The mesh asset to edit.  If specified, Blueprint must be NULL.
```

<a id="sym-1001162"></a>

## FAnimationBlueprintEditor::FAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 114 · prototype

```
FAnimationBlueprintEditor::FAnimationBlueprintEditor()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001044)

<a id="sym-1001163"></a>

## FAnimationBlueprintEditor::~FAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 116 · prototype

```
FAnimationBlueprintEditor::~FAnimationBlueprintEditor()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001045)

<a id="sym-1001164"></a>

## FAnimationBlueprintEditor::SetDetailObjects

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 119 · prototype

```
void FAnimationBlueprintEditor::SetDetailObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001057)

Комментарий исходника

```
Update the inspector that displays information about the current selection
```

<a id="sym-1001165"></a>

## FAnimationBlueprintEditor::SetDetailObject

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 120 · prototype

```
void FAnimationBlueprintEditor::SetDetailObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001058)

<a id="sym-1001166"></a>

## FAnimationBlueprintEditor::GetLastGraphPinTypeUsed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 123 · function

```
const FEdGraphPinType & FAnimationBlueprintEditor::GetLastGraphPinTypeUsed() const
```

Границы Ctags · строки 123–123

```
123 Возвращает LastGraphPinType
```

<a id="sym-1001167"></a>

## FAnimationBlueprintEditor::SetLastGraphPinTypeUsed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 124 · function

```
void FAnimationBlueprintEditor::SetLastGraphPinTypeUsed(const FEdGraphPinType & InType)
```

Выполняет присваивание LastGraphPinType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в LastGraphPinType значение InType
```

<a id="sym-1001168"></a>

## FAnimationBlueprintEditor::GetAssetBrowser

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 125 · prototype

```
IAnimationSequenceBrowser * FAnimationBlueprintEditor::GetAssetBrowser() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001096)

<a id="sym-1001169"></a>

## FAnimationBlueprintEditor::GetPreviewInstance

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 126 · prototype

```
UAnimInstance * FAnimationBlueprintEditor::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001102)

<a id="sym-1001170"></a>

## FAnimationBlueprintEditor::GetPersonaToolkit

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 129 · function

```
TSharedRef<class IPersonaToolkit> FAnimationBlueprintEditor::GetPersonaToolkit() const
```

Возвращает результат PersonaToolkit.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает PersonaToolkit.ToSharedRef()
```

<a id="sym-1001171"></a>

## FAnimationBlueprintEditor::OnActiveTabChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 132 · prototype

```
void FAnimationBlueprintEditor::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001097)

Комментарий исходника

```
FBlueprintEditor interface
```

<a id="sym-1001172"></a>

## FAnimationBlueprintEditor::OnSelectedNodesChangedImpl

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 133 · prototype

```
void FAnimationBlueprintEditor::OnSelectedNodesChangedImpl(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001138)

<a id="sym-1001173"></a>

## FAnimationBlueprintEditor::HandleSetObjectBeingDebugged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 134 · prototype

```
void FAnimationBlueprintEditor::HandleSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001144)

<a id="sym-1001174"></a>

## FAnimationBlueprintEditor::GetAnimBlueprint

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 137 · prototype

```
UAnimBlueprint * FAnimationBlueprintEditor::GetAnimBlueprint() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001047)

Комментарий исходника

```
Gets the Anim Blueprint being edited/viewed by this Persona instance
```

<a id="sym-1001175"></a>

## FAnimationBlueprintEditor::SetPreviewMesh

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 140 · prototype

```
void FAnimationBlueprintEditor::SetPreviewMesh(USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001098)

Комментарий исходника

```
Sets the current preview mesh
```

<a id="sym-1001176"></a>

## FAnimationBlueprintEditor::ClearSelectedActor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 143 · prototype

```
void FAnimationBlueprintEditor::ClearSelectedActor()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001107)

Комментарий исходника

```
Clears the selected actor
```

<a id="sym-1001177"></a>

## FAnimationBlueprintEditor::ClearSelectedAnimGraphNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 146 · prototype

```
void FAnimationBlueprintEditor::ClearSelectedAnimGraphNodes()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001108)

Комментарий исходника

```
Clears the selected anim graph nodes
```

<a id="sym-1001178"></a>

## FAnimationBlueprintEditor::DeselectAll

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 149 · prototype

```
void FAnimationBlueprintEditor::DeselectAll()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001109)

Комментарий исходника

```
Clears the selection (both sockets and bones). Also broadcasts this
```

<a id="sym-1001179"></a>

## FAnimationBlueprintEditor::GetPreviewScene

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 152 · prototype

```
TSharedRef<class IPersonaPreviewScene> FAnimationBlueprintEditor::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001128)

Комментарий исходника

```
Returns the editors preview scene
```

<a id="sym-1001180"></a>

## FAnimationBlueprintEditor::HandleObjectsSelected

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 155 · prototype

```
void FAnimationBlueprintEditor::HandleObjectsSelected(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001129)

Комментарий исходника

```
Handle general object selection
```

<a id="sym-1001181"></a>

## FAnimationBlueprintEditor::HandleObjectSelected

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 156 · prototype

```
void FAnimationBlueprintEditor::HandleObjectSelected(UObject * InObject)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001130)

<a id="sym-1001182"></a>

## FAnimationBlueprintEditor::HandleSelectionChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 157 · prototype

```
void FAnimationBlueprintEditor::HandleSelectionChanged(const TArrayView<TSharedPtr<ISkeletonTreeItem>> & InSelectedItems,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001131)

<a id="sym-1001183"></a>

## FAnimationBlueprintEditor::HandleGetObject

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 160 · prototype

```
UObject * FAnimationBlueprintEditor::HandleGetObject()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001134)

Комментарий исходника

```
Get the object to be displayed in the asset properties
```

<a id="sym-1001184"></a>

## FAnimationBlueprintEditor::AddReferencedObjects

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 163 · prototype

```
void FAnimationBlueprintEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001136)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-1001185"></a>

## FAnimationBlueprintEditor::HandleOpenNewAsset

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 167 · prototype

```
void FAnimationBlueprintEditor::HandleOpenNewAsset(UObject * InNewAsset)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001135)

Комментарий исходника

```
Handle opening a new asset from the asset browser
```

<a id="sym-1001186"></a>

## FAnimationBlueprintEditor::GetToolkitFName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 171 · prototype

```
FName FAnimationBlueprintEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001089)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-1001187"></a>

## FAnimationBlueprintEditor::GetToolkitContextFName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 172 · prototype

```
FName FAnimationBlueprintEditor::GetToolkitContextFName() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001090)

<a id="sym-1001188"></a>

## FAnimationBlueprintEditor::GetBaseToolkitName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 173 · prototype

```
FText FAnimationBlueprintEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001091)

<a id="sym-1001189"></a>

## FAnimationBlueprintEditor::GetToolkitToolTipText

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 174 · prototype

```
FText FAnimationBlueprintEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001092)

<a id="sym-1001190"></a>

## FAnimationBlueprintEditor::GetWorldCentricTabPrefix

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 175 · prototype

```
FString FAnimationBlueprintEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001093)

<a id="sym-1001191"></a>

## FAnimationBlueprintEditor::GetWorldCentricTabColorScale

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 176 · prototype

```
FLinearColor FAnimationBlueprintEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001094)

<a id="sym-1001192"></a>

## FAnimationBlueprintEditor::InitToolMenuContext

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 177 · prototype

```
void FAnimationBlueprintEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001095)

<a id="sym-1001193"></a>

## FAnimationBlueprintEditor::GetDocumentationLink

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 181 · function

```
FString FAnimationBlueprintEditor::GetDocumentationLink() const
```

AST · строки 181–184

```
183 Возвращает FString(TEXT("Engine/Animation/Persona"))
```

<a id="sym-1001194"></a>

## FAnimationBlueprintEditor::GetBlueprintObj

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 187 · prototype

```
UBlueprint * FAnimationBlueprintEditor::GetBlueprintObj() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001056)

Комментарий исходника

```
Returns a pointer to the Blueprint object we are currently editing, as long as we are editing exactly one
```

<a id="sym-1001195"></a>

## FAnimationBlueprintEditor::Tick

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 190 · prototype

```
void FAnimationBlueprintEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001114)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-1001196"></a>

## FAnimationBlueprintEditor::GetStatId

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 191 · prototype

```
TStatId FAnimationBlueprintEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001117)

<a id="sym-1001197"></a>

## FAnimationBlueprintEditor::JumpToHyperlink

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 195 · prototype

```
void FAnimationBlueprintEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001127)

Комментарий исходника

```
~ Begin FBlueprintEditor Interface
```

<a id="sym-1001198"></a>

## FAnimationBlueprintEditor::GetPreviewEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 198 · function

```
TSharedRef<SWidget> FAnimationBlueprintEditor::GetPreviewEditor()
```

Возвращает результат PreviewEditor.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает PreviewEditor.ToSharedRef()
```

<a id="sym-1001199"></a>

## FAnimationBlueprintEditor::RefreshPreviewInstanceTrackCurves

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 200 · prototype

```
void FAnimationBlueprintEditor::RefreshPreviewInstanceTrackCurves()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001099)

Комментарий исходника

```
Refresh Preview Instance Track Curves *
```

<a id="sym-1001200"></a>

## FAnimationBlueprintEditor::RecompileAnimBlueprintIfDirty

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 202 · prototype

```
void FAnimationBlueprintEditor::RecompileAnimBlueprintIfDirty()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001088)

<a id="sym-1001201"></a>

## FAnimationBlueprintEditor::GetSkeletonTree

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 205 · function

```
TSharedPtr<class ISkeletonTree> FAnimationBlueprintEditor::GetSkeletonTree() const
```

AST · строки 205–205

```
205 Возвращает SkeletonTree
```

<a id="sym-1001202"></a>

## FAnimationBlueprintEditor::CreateDefaultCommands

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 213 · prototype

```
void FAnimationBlueprintEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001061)

Комментарий исходника

```
~ Begin FBlueprintEditor Interface
virtual void CreateDefaultToolbar() override;
```

<a id="sym-1001203"></a>

## FAnimationBlueprintEditor::OnCreateGraphEditorCommands

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 214 · prototype

```
void FAnimationBlueprintEditor::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001062)

<a id="sym-1001204"></a>

## FAnimationBlueprintEditor::OnGraphEditorFocused

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 215 · prototype

```
void FAnimationBlueprintEditor::OnGraphEditorFocused(const TSharedRef<class SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001059)

<a id="sym-1001205"></a>

## FAnimationBlueprintEditor::OnGraphEditorBackgrounded

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 216 · prototype

```
void FAnimationBlueprintEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001060)

<a id="sym-1001206"></a>

## FAnimationBlueprintEditor::IsInAScriptingMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 217 · function

```
bool FAnimationBlueprintEditor::IsInAScriptingMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–217

```
217 Возвращает true
```

<a id="sym-1001207"></a>

## FAnimationBlueprintEditor::GetCustomDebugObjects

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 218 · prototype

```
void FAnimationBlueprintEditor::GetCustomDebugObjects(TArray<FCustomDebugObject> & DebugList) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001103)

<a id="sym-1001208"></a>

## FAnimationBlueprintEditor::GetCustomDebugObjectLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 219 · prototype

```
FString FAnimationBlueprintEditor::GetCustomDebugObjectLabel(UObject * ObjectBeingDebugged) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001104)

<a id="sym-1001209"></a>

## FAnimationBlueprintEditor::CreateDefaultTabContents

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 220 · prototype

```
void FAnimationBlueprintEditor::CreateDefaultTabContents(const TArray<UBlueprint * > & InBlueprints)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001105)

<a id="sym-1001210"></a>

## FAnimationBlueprintEditor::GetGraphAppearance

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 221 · prototype

```
FGraphAppearanceInfo FAnimationBlueprintEditor::GetGraphAppearance(class UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001106)

<a id="sym-1001211"></a>

## FAnimationBlueprintEditor::IsEditable

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 222 · prototype

```
bool FAnimationBlueprintEditor::IsEditable(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001115)

<a id="sym-1001212"></a>

## FAnimationBlueprintEditor::GetGraphDecorationString

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 223 · prototype

```
FText FAnimationBlueprintEditor::GetGraphDecorationString(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001116)

<a id="sym-1001213"></a>

## FAnimationBlueprintEditor::OnBlueprintChangedImpl

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 224 · prototype

```
void FAnimationBlueprintEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled=false)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001120)

<a id="sym-1001214"></a>

## FAnimationBlueprintEditor::CreateEditorModeManager

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 225 · prototype

```
void FAnimationBlueprintEditor::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001121)

<a id="sym-1001215"></a>

## FAnimationBlueprintEditor::IsSectionVisible

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 226 · prototype

```
bool FAnimationBlueprintEditor::IsSectionVisible(NodeSectionID::Type InSectionID) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001122)

<a id="sym-1001216"></a>

## FAnimationBlueprintEditor::AreEventGraphsAllowed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 227 · prototype

```
bool FAnimationBlueprintEditor::AreEventGraphsAllowed() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001123)

<a id="sym-1001217"></a>

## FAnimationBlueprintEditor::AreMacrosAllowed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 228 · prototype

```
bool FAnimationBlueprintEditor::AreMacrosAllowed() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001124)

<a id="sym-1001218"></a>

## FAnimationBlueprintEditor::AreDelegatesAllowed

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 229 · prototype

```
bool FAnimationBlueprintEditor::AreDelegatesAllowed() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001125)

<a id="sym-1001219"></a>

## FAnimationBlueprintEditor::OnCreateComment

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 230 · prototype

```
void FAnimationBlueprintEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001126)

<a id="sym-1001220"></a>

## FAnimationBlueprintEditor::PostUndo

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 234 · prototype

```
void FAnimationBlueprintEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001100)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1001221"></a>

## FAnimationBlueprintEditor::PostRedo

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 235 · prototype

```
void FAnimationBlueprintEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001110)

<a id="sym-1001222"></a>

## FAnimationBlueprintEditor::NotifyPostChange

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 239 · prototype

```
void FAnimationBlueprintEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001113)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-1001223"></a>

## FAnimationBlueprintEditor::CanTogglePoseWatch

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 243 · prototype

```
bool FAnimationBlueprintEditor::CanTogglePoseWatch()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001066)

Комментарий исходника

```
Toggle pose watch on selected nodes
```

<a id="sym-1001224"></a>

## FAnimationBlueprintEditor::OnTogglePoseWatch

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 244 · prototype

```
void FAnimationBlueprintEditor::OnTogglePoseWatch()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001068)

<a id="sym-1001225"></a>

## FAnimationBlueprintEditor::CanHideUnboundPropertyPins

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 247 · prototype

```
bool FAnimationBlueprintEditor::CanHideUnboundPropertyPins()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001067)

Комментарий исходника

```
Hide unbound pins on selected nodes
```

<a id="sym-1001226"></a>

## FAnimationBlueprintEditor::OnHideUnboundPropertyPins

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 248 · prototype

```
void FAnimationBlueprintEditor::OnHideUnboundPropertyPins()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001069)

<a id="sym-1001227"></a>

## FAnimationBlueprintEditor::BindCommands

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 250 · prototype

```
void FAnimationBlueprintEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001052)

<a id="sym-1001228"></a>

## FAnimationBlueprintEditor::ClearupPreviewMeshAnimNotifyStates

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 255 · prototype

```
void FAnimationBlueprintEditor::ClearupPreviewMeshAnimNotifyStates()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001101)

Комментарий исходника

```
Clear up Preview Mesh's AnimNotifyStates. Called when undo or redo*
```

<a id="sym-1001229"></a>

## FAnimationBlueprintEditor::RegisterOnPostUndo

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 270 · function

```
void FAnimationBlueprintEditor::RegisterOnPostUndo(const FOnPostUndo & Delegate)
```

Передаёт управление OnPostUndo.Add с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает OnPostUndo.Add(Delegate)
```

<a id="sym-1001230"></a>

## FAnimationBlueprintEditor::UnregisterOnPostUndo

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 276 · function

```
void FAnimationBlueprintEditor::UnregisterOnPostUndo(SWidget * Widget)
```

Передаёт управление OnPostUndo.RemoveAll с аргументами Widget. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает OnPostUndo.RemoveAll(Widget)
```

<a id="sym-1001231"></a>

## FAnimationBlueprintEditor::UndoAction

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 286 · prototype

```
void FAnimationBlueprintEditor::UndoAction()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001111)

Комментарий исходника

```
Undo Action*
```

<a id="sym-1001232"></a>

## FAnimationBlueprintEditor::RedoAction

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 288 · prototype

```
void FAnimationBlueprintEditor::RedoAction()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001112)

Комментарий исходника

```
Redo Action *
```

<a id="sym-1001233"></a>

## FAnimationBlueprintEditor::ExtendMenu

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 293 · prototype

```
void FAnimationBlueprintEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001048)

Комментарий исходника

```
Extend menu
```

<a id="sym-1001234"></a>

## FAnimationBlueprintEditor::RegisterMenus

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 296 · prototype

```
void FAnimationBlueprintEditor::RegisterMenus()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001050)

Комментарий исходника

```
Register menus
```

<a id="sym-1001235"></a>

## FAnimationBlueprintEditor::ExtendToolbar

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 299 · prototype

```
void FAnimationBlueprintEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001054)

Комментарий исходника

```
Extend toolbar
```

<a id="sym-1001236"></a>

## FAnimationBlueprintEditor::GetAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 302 · prototype

```
TSharedPtr<FAnimationBlueprintEditor> FAnimationBlueprintEditor::GetAnimationBlueprintEditor(const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001053)

Комментарий исходника

```
Get the anim BP editor referenced by the supplied tool menu context
```

<a id="sym-1001237"></a>

## FAnimationBlueprintEditor::OnBlueprintPreCompile

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 305 · prototype

```
void FAnimationBlueprintEditor::OnBlueprintPreCompile(UBlueprint * BlueprintToCompile)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001118)

Комментарий исходника

```
Called immediately prior to a blueprint compilation
```

<a id="sym-1001238"></a>

## FAnimationBlueprintEditor::OnBlueprintPostCompile

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 308 · prototype

```
void FAnimationBlueprintEditor::OnBlueprintPostCompile(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001119)

Комментарий исходника

```
Called immediately after to a blueprint compilation
```

<a id="sym-1001239"></a>

## FAnimationBlueprintEditor::OnPostCompile

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 311 · prototype

```
void FAnimationBlueprintEditor::OnPostCompile()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001142)

Комментарий исходника

```
Called post compile to copy node data
```

<a id="sym-1001240"></a>

## FAnimationBlueprintEditor::NotifyAllNodesOnSelection

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 314 · prototype

```
void FAnimationBlueprintEditor::NotifyAllNodesOnSelection(const bool bInIsSelected)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001035)

Комментарий исходника

```
Call OnNodeSelected for each selected node *
```

<a id="sym-1001241"></a>

## FAnimationBlueprintEditor::NotifyAllNodesOnPoseWatchChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 317 · prototype

```
void FAnimationBlueprintEditor::NotifyAllNodesOnPoseWatchChanged(const bool IsPoseWatchActive)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001036)

Комментарий исходника

```
Call OnPoseWatchChanged for each pose watched node *
```

<a id="sym-1001242"></a>

## FAnimationBlueprintEditor::ReleaseAllManagedNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 320 · prototype

```
void FAnimationBlueprintEditor::ReleaseAllManagedNodes()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001037)

Комментарий исходника

```
Called to notify all Nodes before any change to node selection or pose watch status *
```

<a id="sym-1001243"></a>

## FAnimationBlueprintEditor::AcquireAllManagedNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 323 · prototype

```
void FAnimationBlueprintEditor::AcquireAllManagedNodes()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001038)

Комментарий исходника

```
Called to notify all Nodes after any change to node selection or pose watch status *
```

<a id="sym-1001244"></a>

## FAnimationBlueprintEditor::FindAnimNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 326 · prototype

```
struct:FAnimNode_Base * FAnimationBlueprintEditor::FindAnimNode(class UAnimGraphNode_Base * AnimGraphNode) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001137)

Комментарий исходника

```
Helper function used to keep skeletal controls in preview & instance in sync
```

<a id="sym-1001245"></a>

## FAnimationBlueprintEditor::HandlePinDefaultValueChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 329 · prototype

```
void FAnimationBlueprintEditor::HandlePinDefaultValueChanged(UEdGraphPin * InPinThatChanged)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001143)

Комментарий исходника

```
Handle a pin's default value changing be propagating it to the preview
```

<a id="sym-1001246"></a>

## FAnimationBlueprintEditor::HandlePreviewMeshChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 332 · prototype

```
void FAnimationBlueprintEditor::HandlePreviewMeshChanged(USkeletalMesh * OldPreviewMesh,USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001145)

Комментарий исходника

```
Handle the preview mesh changing (so we can re-hook debug anim links etc.)
```

<a id="sym-1001247"></a>

## FAnimationBlueprintEditor::HandleViewportCreated

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 335 · prototype

```
void FAnimationBlueprintEditor::HandleViewportCreated(const TSharedRef<IPersonaViewport> & InPersonaViewport)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001146)

Комментарий исходника

```
Handle the viewport being created
```

<a id="sym-1001248"></a>

## FAnimationBlueprintEditor::HandlePreviewAnimBlueprintCompiled

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 338 · prototype

```
void FAnimationBlueprintEditor::HandlePreviewAnimBlueprintCompiled(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001156)

Комментарий исходника

```
Handle the preview anim blueprint being compiled
```

<a id="sym-1001249"></a>

## FAnimationBlueprintEditor::HandlePoseWatchSelectedNodes

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 341 · prototype

```
void FAnimationBlueprintEditor::HandlePoseWatchSelectedNodes()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001140)

Комментарий исходника

```
Enable/disable pose watch on selected nodes
```

<a id="sym-1001250"></a>

## FAnimationBlueprintEditor::RemoveAllSelectionPoseWatches

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 344 · prototype

```
void FAnimationBlueprintEditor::RemoveAllSelectionPoseWatches()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001141)

Комментарий исходника

```
Removes all pose watches created by selection from the current view
```

<a id="sym-1001251"></a>

## FAnimationBlueprintEditor::LoadEditorSettings

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 349 · prototype

```
void FAnimationBlueprintEditor::LoadEditorSettings()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001154)

Комментарий исходника

```
Load editor settings from disk (docking state, window pos/size, option state, etc).
```

<a id="sym-1001252"></a>

## FAnimationBlueprintEditor::SaveEditorSettings

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 354 · prototype

```
void FAnimationBlueprintEditor::SaveEditorSettings()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001155)

Комментарий исходника

```
Saves editor settings to disk (docking state, window pos/size, option state, etc).
```

<a id="sym-1001253"></a>

## FAnimationBlueprintEditor::HandleAnimationSequenceBrowserCreated

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 356 · prototype

```
void FAnimationBlueprintEditor::HandleAnimationSequenceBrowserCreated(const TSharedRef<IAnimationSequenceBrowser> & InSequenceBrowser)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001157)

<a id="sym-1001254"></a>

## FAnimationBlueprintEditor::HandleScriptException

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 359 · prototype

```
void FAnimationBlueprintEditor::HandleScriptException(const UObject * InObject,const FFrame & InFrame,const FBlueprintExceptionInfo & InInfo)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001158)

Комментарий исходника

```
Hook the BP exception handler to deal with infinite loops (more) gracefully
```

<a id="sym-1001255"></a>

## FAnimationBlueprintEditor::HandleUpdateSettings

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 361 · prototype

```
void FAnimationBlueprintEditor::HandleUpdateSettings(const UAnimationBlueprintEditorSettings * AnimationBlueprintEditorSettings,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001046)

<a id="sym-1001256"></a>

## FAnimationBlueprintEditor::ChoosePoseWatchColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 364 · prototype

```
FColor FAnimationBlueprintEditor::ChoosePoseWatchColor() const
```

Комментарий исходника

```
Chooses a suitable pose watch color automatically - i.e. one that isn't already in use (if possible)
```

<a id="sym-1001257"></a>

## FAnimationBlueprintEditor::OnAddPosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 367 · prototype

```
void FAnimationBlueprintEditor::OnAddPosePin()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001063)

Комментарий исходника

```
Pose pin UI handlers
```

<a id="sym-1001258"></a>

## FAnimationBlueprintEditor::CanAddPosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 368 · prototype

```
bool FAnimationBlueprintEditor::CanAddPosePin() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001064)

<a id="sym-1001259"></a>

## FAnimationBlueprintEditor::OnRemovePosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 369 · prototype

```
void FAnimationBlueprintEditor::OnRemovePosePin()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001065)

<a id="sym-1001260"></a>

## FAnimationBlueprintEditor::CanRemovePosePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 370 · prototype

```
bool FAnimationBlueprintEditor::CanRemovePosePin() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001087)

<a id="sym-1001261"></a>

## FAnimationBlueprintEditor::OnConvertToSequenceEvaluator

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 373 · prototype

```
void FAnimationBlueprintEditor::OnConvertToSequenceEvaluator()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001071)

Комментарий исходника

```
Node conversion functions
```

<a id="sym-1001262"></a>

## FAnimationBlueprintEditor::OnConvertToSequencePlayer

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 374 · prototype

```
void FAnimationBlueprintEditor::OnConvertToSequencePlayer()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001072)

<a id="sym-1001263"></a>

## FAnimationBlueprintEditor::OnConvertToBlendSpaceEvaluator

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 375 · prototype

```
void FAnimationBlueprintEditor::OnConvertToBlendSpaceEvaluator()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001073)

<a id="sym-1001264"></a>

## FAnimationBlueprintEditor::OnConvertToBlendSpacePlayer

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 376 · prototype

```
void FAnimationBlueprintEditor::OnConvertToBlendSpacePlayer()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001074)

<a id="sym-1001265"></a>

## FAnimationBlueprintEditor::OnConvertToBlendSpaceGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 377 · prototype

```
void FAnimationBlueprintEditor::OnConvertToBlendSpaceGraph()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001075)

<a id="sym-1001266"></a>

## FAnimationBlueprintEditor::OnConvertToPoseBlender

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 378 · prototype

```
void FAnimationBlueprintEditor::OnConvertToPoseBlender()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001076)

<a id="sym-1001267"></a>

## FAnimationBlueprintEditor::OnConvertToPoseByName

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 379 · prototype

```
void FAnimationBlueprintEditor::OnConvertToPoseByName()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001077)

<a id="sym-1001268"></a>

## FAnimationBlueprintEditor::OnConvertToAimOffsetLookAt

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 380 · prototype

```
void FAnimationBlueprintEditor::OnConvertToAimOffsetLookAt()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001078)

<a id="sym-1001269"></a>

## FAnimationBlueprintEditor::OnConvertToAimOffsetSimple

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 381 · prototype

```
void FAnimationBlueprintEditor::OnConvertToAimOffsetSimple()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001079)

<a id="sym-1001270"></a>

## FAnimationBlueprintEditor::OnConvertToAimOffsetGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 382 · prototype

```
void FAnimationBlueprintEditor::OnConvertToAimOffsetGraph()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001080)

<a id="sym-1001271"></a>

## FAnimationBlueprintEditor::OnOpenRelatedAsset

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 385 · prototype

```
void FAnimationBlueprintEditor::OnOpenRelatedAsset()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001081)

Комментарий исходника

```
Opens the associated asset of the selected nodes
```

<a id="sym-1001272"></a>

## FAnimationBlueprintEditor::OnCreateSelfTransition

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 388 · prototype

```
void FAnimationBlueprintEditor::OnCreateSelfTransition()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001082)

Комментарий исходника

```
State machine functions
```

<a id="sym-1001273"></a>

## FAnimationBlueprintEditor::GetSelectedStateInstance

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 389 · prototype

```
FAnimNode_StateMachine * FAnimationBlueprintEditor::GetSelectedStateInstance(int32 & OutSelectedState) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001083)

<a id="sym-1001274"></a>

## FAnimationBlueprintEditor::CanSetActiveState

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 390 · prototype

```
bool FAnimationBlueprintEditor::CanSetActiveState() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001084)

<a id="sym-1001275"></a>

## FAnimationBlueprintEditor::OnSetActiveState

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 391 · prototype

```
void FAnimationBlueprintEditor::OnSetActiveState()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001085)

<a id="sym-1001276"></a>

## FAnimationBlueprintEditor::OnReverseTransition

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditor.h, строка 392 · prototype

```
void FAnimationBlueprintEditor::OnReverseTransition()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001086)

<a id="sym-1001277"></a>

## UE::Anim::BP::Editor::CreateLeftBottomStack

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.cpp, строка 37 · function

```
TSharedRef<FTabManager::FStack> UE::Anim::BP::Editor::CreateLeftBottomStack(bool bIsTemplate)
```

AST · строки 37–51

```
39 Объявляет — TSharedRef<FTabManager::FStack> Stack = FTabManager::NewStack();
41 Если (!bIsTemplate)
43   Вызывает Stack->AddTab(AnimationBlueprintEditorTabs::CurveNamesTab, ETabState::ClosedTab)
44   Вызывает Stack->AddTab(AnimationBlueprintEditorTabs::SkeletonTreeTab, ETabState::ClosedTab)
47 Вызывает Stack->AddTab(AnimationBlueprintEditorTabs::PoseWatchTab, ETabState::OpenedTab)
48 Вызывает Stack->AddTab(FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab)
50 Возвращает Stack
```

<a id="sym-1001278"></a>

## UE::Anim::BP::Editor::CreateRightBottomStack

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.cpp, строка 53 · function

```
TSharedRef<FTabManager::FStack> UE::Anim::BP::Editor::CreateRightBottomStack(bool bIsTemplate)
```

AST · строки 53–68

```
55 Объявляет — TSharedRef<FTabManager::FStack> Stack = FTabManager::NewStack();
57 Вызывает Stack->AddTab(AnimationBlueprintEditorTabs::AnimBlueprintPreviewEditorTab, ETabState::OpenedTab)
58 Вызывает Stack->AddTab(AnimationBlueprintEditorTabs::AssetBrowserTab, ETabState::OpenedTab)
60 Если (!bIsTemplate)
62   Вызывает Stack->AddTab(AnimationBlueprintEditorTabs::SlotNamesTab, ETabState::ClosedTab)
65 Вызывает Stack->SetForegroundTab(AnimationBlueprintEditorTabs::AnimBlueprintPreviewEditorTab)
67 Возвращает Stack
```

<a id="sym-1001279"></a>

## FAnimationBlueprintEditorMode::FAnimationBlueprintEditorMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.cpp, строка 71 · function

```
FAnimationBlueprintEditorMode::FAnimationBlueprintEditorMode(const TSharedRef<FAnimationBlueprintEditor> & InAnimationBlueprintEditor)
```

AST · строки 71–207

```
72 Инициализирует — : FBlueprintEditorApplicationMode(InAnimationBlueprintEditor, FAnimationBlueprintEditorModes::AnimationBlueprintEditorMode, FAnimationBlueprintEditorModes::GetLocalizedMode, false, false)
74 Записывает в PreviewScenePtr значение InAnimationBlueprintEditor->GetPreviewScene()
75 Записывает в AnimBlueprintPtr значение CastChecked<UAnimBlueprint>(InAnimationBlueprintEditor->GetBlueprintObj())
77 Объявляет — bool bIsTemplate = false;
78 Если (UAnimBlueprint* AnimBlueprint = AnimBlueprintPtr.Get())
80   Записывает в bIsTemplate значение AnimBlueprint->bIsTemplate
83 Записывает в TabLayout значение FTabManager::NewLayout( "Stanalone_AnimationBlueprintEditMode_Layout_v1.6" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( // Main application area FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( // Left side FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( // Left top - viewport FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetHideTabWell(true) ->AddTab(AnimationBlueprintEditorTabs::ViewportTab, ETabState::OpenedTab) ) ->Split ( // Left bottom - preview settings UE::Anim::BP::Editor::CreateLeftBottomStack(bIsTemplate) ->SetSizeCoefficient(0.5f) ) ) ->Split ( // Middle FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.55f) ->Split ( // Middle top - document edit area FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab("Document", ETabState::ClosedTab) ) ->Split ( // Middle bottom - compiler results & find FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab) ->AddTab(FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab) ->AddTab(AnimationBlueprintEditorTabs::FindReplaceTab, ETabState::ClosedTab) ) ) ->Split ( // Right side FTabManager::NewSplitter() ->SetSizeCoefficient(0.2f) ->SetOrientation(Orient_Vertical) ->Split ( // Right top - selection details panel & overrides FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.5f) ->AddTab(FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab) ->AddTab(AnimationBlueprintEditorTabs::AdvancedPreviewTab, ETabState::OpenedTab) ->AddTab(AnimationBlueprintEditorTabs::AssetOverridesTab, ETabState::ClosedTab) ->SetForegroundTab(FBlueprintEditorTabs::DetailsID) ) ->Split ( // Right bottom - Asset browser & advanced preview settings UE::Anim::BP::Editor::CreateRightBottomStack(bIsTemplate) ->SetHideTabWell(false) ->SetSizeCoefficient(0.5f) ) ) ) )
165 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
167 Объявляет — FPersonaViewportArgs ViewportArgs(InAnimationBlueprintEditor->GetPersonaToolkit()->GetPreviewScene());
168 Записывает в ViewportArgs.OnViewportCreated значение FOnViewportCreated::CreateSP(&InAnimationBlueprintEditor.Get(), &FAnimationBlueprintEditor::HandleViewportCreated)
168 Записывает в ViewportArgs.BlueprintEditor значение InAnimationBlueprintEditor
169 Записывает в ViewportArgs.bShowStats значение false
170 Записывает в ViewportArgs.ContextName значение TEXT("AnimationBlueprintEditor.Viewport")
172 Вызывает PersonaModule.RegisterPersonaViewportTabFactories(TabFactories, InAnimationBlueprintEditor, ViewportArgs)
174 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAdvancedPreviewSceneTabFactory(InAnimationBlueprintEditor, InAnimationBlueprintEditor->GetPersonaToolkit()->GetPreviewScene()))
175 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimationAssetBrowserTabFactory(InAnimationBlueprintEditor, InAnimationBlueprintEditor->GetPersonaToolkit(), FOnOpenNewAsset::CreateSP(&InAnimationBlueprintEditor.Get(), &FAnimationBlueprintEditor::HandleOpenNewAsset), FOnAnimationSequenceBrowserCreated(), true))
176 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimBlueprintPreviewTabFactory(InAnimationBlueprintEditor, InAnimationBlueprintEditor->GetPersonaToolkit()->GetPreviewScene()))
177 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimBlueprintAssetOverridesTabFactory(InAnimationBlueprintEditor, InAnimationBlueprintEditor->GetPersonaToolkit()->GetAnimBlueprint(), InAnimationBlueprintEditor->OnPostUndo))
178 Вызывает TabFactories.RegisterFactory(PersonaModule.CreatePoseWatchTabFactory(InAnimationBlueprintEditor))
179 Объявляет — TSharedPtr<ISkeletonTree> SkeletonTree = InAnimationBlueprintEditor->GetSkeletonTree();
180 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateCurveViewerTabFactory(InAnimationBlueprintEditor, SkeletonTree.IsValid() ? SkeletonTree->GetEditableSkeleton().ToSharedPtr() : nullptr, InAnimationBlueprintEditor->GetPersonaToolkit()->GetPreviewScene(), FOnObjectsSelected::CreateSP(&InAnimationBlueprintEditor.Get(), &FAnimationBlueprintEditor::HandleObjectsSelected)))
181 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAttributeViewerTabFactory(InAnimationBlueprintEditor, InAnimationBlueprintEditor->GetPersonaToolkit()->GetPreviewScene()))
182 Вызывает TabFactories.RegisterFactory(PersonaModule.CreateAnimAssetFindReplaceTabFactory(InAnimationBlueprintEditor, FAnimAssetFindReplaceConfig()))
184 Если (!bIsTemplate)
186   Объявляет — ISkeletonEditorModule& SkeletonEditorModule = FModuleManager::LoadModuleChecked<ISkeletonEditorModule>("SkeletonEditor");
187   Вызывает TabFactories.RegisterFactory(SkeletonEditorModule.CreateSkeletonTreeTabFactory(InAnimationBlueprintEditor, InAnimationBlueprintEditor->GetSkeletonTree().ToSharedRef()))
188   Вызывает TabFactories.RegisterFactory(PersonaModule.CreateSkeletonSlotNamesTabFactory(InAnimationBlueprintEditor, InAnimationBlueprintEditor->GetSkeletonTree()->GetEditableSkeleton(), FOnObjectSelected::CreateSP(&InAnimationBlueprintEditor.Get(), &FAnimationBlueprintEditor::HandleObjectSelected)))
193 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
195 Если (UToolMenu* Toolbar = InAnimationBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
197   Вызывает InAnimationBlueprintEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
198   Вызывает InAnimationBlueprintEditor->GetToolbarBuilder()->AddScriptingToolbar(Toolbar)
199   Вызывает InAnimationBlueprintEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
200   Вызывает InAnimationBlueprintEditor->GetToolbarBuilder()->AddDebuggingToolbar(Toolbar)
203 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InAnimationBlueprintEditor)
204 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
205 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
206 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-1001280"></a>

## FAnimationBlueprintEditorMode::RegisterTabFactories

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.cpp, строка 209 · function

```
void FAnimationBlueprintEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 209–219

```
211 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
213 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
216 Вызывает BP->PushTabFactories(CoreTabFactories)
217 Вызывает BP->PushTabFactories(BlueprintEditorTabFactories)
218 Вызывает BP->PushTabFactories(TabFactories)
```

<a id="sym-1001281"></a>

## FAnimationBlueprintEditorMode::PreDeactivateMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.cpp, строка 221 · function

```
void FAnimationBlueprintEditorMode::PreDeactivateMode()
```

AST · строки 221–228

```
223 Если (UAnimBlueprint* AnimBlueprint = AnimBlueprintPtr.Get())
225   Вызывает AnimBlueprint->SetObjectBeingDebugged(nullptr)
227 Вызывает FBlueprintEditorApplicationMode::PreDeactivateMode()
```

<a id="sym-1001282"></a>

## FAnimationBlueprintEditorMode::PostActivateMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.cpp, строка 230 · function

```
void FAnimationBlueprintEditorMode::PostActivateMode()
```

AST · строки 230–252

```
232 Если (UAnimBlueprint* AnimBlueprint = AnimBlueprintPtr.Get())
235   Вызывает PreviewScenePtr.Pin()->SetPreviewAnimationAsset(NULL, false)
238   Объявляет — UDebugSkelMeshComponent* PreviewComponent = PreviewScenePtr.Pin()->GetPreviewMeshComponent();
239   Если ((AnimBlueprint->GetObjectBeingDebugged() == NULL) && (PreviewComponent->IsAnimBlueprintInstanced()))
241     Вызывает PersonaUtils::SetObjectBeingDebugged(AnimBlueprint, PreviewComponent->GetAnimInstance())
245   Если (UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint))
247     Вызывает MyBlueprintEditor.Pin()->GetTabManager()->TryInvokeTab(AnimationBlueprintEditorTabs::AssetOverridesTab)
251 Вызывает FBlueprintEditorApplicationMode::PostActivateMode()
```

<a id="sym-1001283"></a>

## FAnimationBlueprintEditorMode::FAnimationBlueprintEditorMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.h, строка 23 · prototype

```
FAnimationBlueprintEditorMode::FAnimationBlueprintEditorMode(const TSharedRef<FAnimationBlueprintEditor> & InAnimationBlueprintEditor)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001279)

<a id="sym-1001284"></a>

## FAnimationBlueprintEditorMode::RegisterTabFactories

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.h, строка 26 · prototype

```
void FAnimationBlueprintEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001280)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1001285"></a>

## FAnimationBlueprintEditorMode::PreDeactivateMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.h, строка 27 · prototype

```
void FAnimationBlueprintEditorMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001281)

<a id="sym-1001286"></a>

## FAnimationBlueprintEditorMode::PostActivateMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorMode.h, строка 28 · prototype

```
void FAnimationBlueprintEditorMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001282)

<a id="sym-1001287"></a>

## IMPLEMENT_MODULE

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 47 · prototype

```
IMPLEMENT_MODULE(FAnimationBlueprintEditorModule,AnimationBlueprintEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1001288"></a>

## FAnimationBlueprintEditorModule::StartupModule

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 51 · function

```
void FAnimationBlueprintEditorModule::StartupModule()
```

AST · строки 51–82

```
53 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
54 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
56 Записывает в AnimGraphNodeFactory значение MakeShareable(new FAnimationGraphNodeFactory())
57 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(AnimGraphNodeFactory)
59 Записывает в AnimGraphPinFactory значение MakeShareable(new FAnimationGraphPinFactory())
60 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(AnimGraphPinFactory)
62 Записывает в AnimGraphPinConnectionFactory значение MakeShareable(new FAnimationGraphPinConnectionFactory())
63 Вызывает FEdGraphUtilities::RegisterVisualPinConnectionFactory(AnimGraphPinConnectionFactory)
65 Вызывает FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback(this, UAnimInstance::StaticClass(), FKismetEditorUtilities::FOnBlueprintCreated::CreateRaw(this, &FAnimationBlueprintEditorModule::OnNewBlueprintCreated))
67 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
68 Объявляет — FMessageLogInitializationOptions InitOptions;
69 Записывает в InitOptions.bShowFilters значение true
70 Записывает в InitOptions.bShowPages значение true
71 Вызывает MessageLogModule.RegisterLogListing("AnimBlueprintLog", LOCTEXT("AnimBlueprintLog", "Anim Blueprint Log"), InitOptions)
73 Объявляет — TSharedRef<IMessageLogListing> LogListing = MessageLogModule.GetLogListing("AnimBlueprintLog");
74 Вызывает LogListing->OnMessageTokenClicked().AddRaw(this, &FAnimationBlueprintEditorModule::HandleMessageTokenClicked)
76 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
77 Вызывает SettingsModule.RegisterSettings("Editor", "ContentEditors", "AnimationBlueprintEditor", LOCTEXT("AnimationBlueprintEditorSettingsName", "Animation Blueprint Editor"), LOCTEXT("AnimationBlueprintEditorSettingsDescription", "Configure the look and feel of the Animation Blueprint Editor."), GetMutableDefault<UAnimationBlueprintEditorSettings>())
```

<a id="sym-1001289"></a>

## FAnimationBlueprintEditorModule::ShutdownModule

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 84 · function

```
void FAnimationBlueprintEditorModule::ShutdownModule()
```

AST · строки 84–101

```
86 Вызывает FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(this)
88 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(AnimGraphNodeFactory)
89 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(AnimGraphPinFactory)
90 Вызывает FEdGraphUtilities::UnregisterVisualPinConnectionFactory(AnimGraphPinConnectionFactory)
92 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
93 Объявляет — TSharedRef<IMessageLogListing> LogListing = MessageLogModule.GetLogListing("AnimBlueprintLog");
94 Вызывает LogListing->OnMessageTokenClicked().RemoveAll(this)
96 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
97 Вызывает SettingsModule.UnregisterSettings("Editor", "ContentEditors", "AnimationBlueprintEditor")
99 Вызывает MenuExtensibilityManager.Reset()
100 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-1001290"></a>

## FAnimationBlueprintEditorModule::CreateAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 103 · function

```
TSharedRef<IAnimationBlueprintEditor> FAnimationBlueprintEditorModule::CreateAnimationBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,class UAnimBlueprint * InAnimBlueprint)
```

AST · строки 103–108

```
105 Объявляет — TSharedRef< FAnimationBlueprintEditor > NewAnimationBlueprintEditor( new FAnimationBlueprintEditor() );
106 Вызывает NewAnimationBlueprintEditor->InitAnimationBlueprintEditor( Mode, InitToolkitHost, InAnimBlueprint)
107 Возвращает NewAnimationBlueprintEditor
```

<a id="sym-1001291"></a>

## FAnimationBlueprintEditorModule::GetTypeActions

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 110 · function

```
void FAnimationBlueprintEditorModule::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 110–176

```
112 Если (!ActionRegistrar.IsOpenForRegistration(UAnimBlueprint::StaticClass()))
114   Завершает вызов без значения
118 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
119 Объявляет — FARFilter Filter;
120 Записывает в Filter.bRecursiveClasses значение true
122 Если (FBlueprintActionDatabase::IsClassAllowed(UAnimSequenceBase::StaticClass(), FBlueprintActionDatabase::EPermissionsContext::Asset))
124   Вызывает Filter.ClassPaths.Add(UAnimSequenceBase::StaticClass()->GetClassPathName())
127 Если (FBlueprintActionDatabase::IsClassAllowed(USkeleton::StaticClass(), FBlueprintActionDatabase::EPermissionsContext::Asset))
129   Вызывает Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
132 Если (Filter.ClassPaths.Num() == 0)
134   Завершает вызов без значения
137 Объявляет — TArray<FAssetData> FoundAssetData;
138 Вызывает AssetRegistryModule.Get().GetAssets(Filter, FoundAssetData)
140 Объявляет — TMap<FSoftObjectPath, TSet<FName>> NotifiesPerSkeleton;
141 Перебор — for (const FAssetData& AssetData : FoundAssetData)
143   Объявляет — const FString TagValue = AssetData.GetTagValueRef<FString>(USkeleton::AnimNotifyTag);
144   Если (!TagValue.IsEmpty())
146     Объявляет — FSoftObjectPath SkeletonPath;
147     Если (AssetData.GetClass() == USkeleton::StaticClass())
149       Записывает в SkeletonPath значение AssetData.ToSoftObjectPath()
151     Иначе
153       Записывает в SkeletonPath значение FSoftObjectPath(AssetData.GetTagValueRef<FString>("Skeleton"))
155     Объявляет — TSet<FName>& NotifyNames = NotifiesPerSkeleton.FindOrAdd(SkeletonPath);
157     Вызывает UE::String::ParseTokens(TagValue, USkeleton::AnimNotifyTagDelimiter, [&NotifyNames](FStringView InToken) { FName NotifyName(InToken); if(NotifyName != NAME_None) { NotifyNames.Add(NotifyName); } }, UE::String::EParseTokensOptions::SkipEmpty)
168 Перебор — for (const TPair<FSoftObjectPath, TSet<FName>>& SkeletonPathNamesPair : NotifiesPerSkeleton)
170   Перебор — for (FName NotifyName : SkeletonPathNamesPair.Value)
172     Объявляет — UAnimNotifyEventNodeSpawner* NodeSpawner = UAnimNotifyEventNodeSpawner::Create(SkeletonPathNamesPair.Key, NotifyName);
173     Вызывает ActionRegistrar.AddBlueprintAction(UAnimBlueprint::StaticClass(), NodeSpawner)
```

<a id="sym-1001292"></a>

## FAnimationBlueprintEditorModule::GetTypeActions::__anon4a9d7ce30102

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 158 · function

```
FAnimationBlueprintEditorModule::GetTypeActions::__anon4a9d7ce30102(FStringView InToken)
```

Лямбда AST · строки 158–164

```
157 Захват лямбды — [&NotifyNames]
159 Объявляет — FName NotifyName(InToken);
160 Если (NotifyName != NAME_None)
162   Вызывает NotifyNames.Add(NotifyName)
```

<a id="sym-1001293"></a>

## FAnimationBlueprintEditorModule::GetInstanceActions

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 178 · function

```
void FAnimationBlueprintEditorModule::GetInstanceActions(const UAnimBlueprint * InAnimBlueprint,FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 178–198

```
180 Если (UAnimBlueprintGeneratedClass* GeneratedClass = InAnimBlueprint->GetAnimBlueprintGeneratedClass())
182   Объявляет — FSoftObjectPath SkeletonPath;
183   Если (InAnimBlueprint->TargetSkeleton)
185     Записывает в SkeletonPath значение FSoftObjectPath(InAnimBlueprint->TargetSkeleton)
188   Цикл — for (int32 NotifyIdx = 0; NotifyIdx < GeneratedClass->GetAnimNotifies().Num(); NotifyIdx++)
190     Объявляет — FName NotifyName = GeneratedClass->GetAnimNotifies()[NotifyIdx].NotifyName;
191     Если (NotifyName != NAME_None)
193       Объявляет — UAnimNotifyEventNodeSpawner* NodeSpawner = UAnimNotifyEventNodeSpawner::Create(SkeletonPath, NotifyName);
194       Вызывает ActionRegistrar.AddBlueprintAction(GeneratedClass, NodeSpawner)
```

<a id="sym-1001294"></a>

## FAnimationBlueprintEditorModule::OnNewBlueprintCreated

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 200 · function

```
void FAnimationBlueprintEditorModule::OnNewBlueprintCreated(UBlueprint * InBlueprint)
```

AST · строки 200–230

```
202 Если (InBlueprint->UbergraphPages.Num() > 0)
204   Объявляет — UEdGraph* EventGraph = InBlueprint->UbergraphPages[0];
206   Объявляет — int32 SafeXPosition = 0;
207   Объявляет — int32 SafeYPosition = 0;
209   Если (EventGraph->Nodes.Num() != 0)
211     Записывает в SafeXPosition значение EventGraph->Nodes[0]->NodePosX
212     Записывает в SafeYPosition значение EventGraph->Nodes[EventGraph->Nodes.Num() - 1]->NodePosY + EventGraph->Nodes[EventGraph->Nodes.Num() - 1]->NodeHeight + 100
216   Объявляет — UK2Node_CallFunction* GetOwnerNode = NewObject<UK2Node_CallFunction>(EventGraph);
217   Объявляет — UFunction* MakeNodeFunction = UAnimInstance::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UAnimInstance, TryGetPawnOwner));
218   Вызывает GetOwnerNode->CreateNewGuid()
219   Вызывает GetOwnerNode->PostPlacedNewNode()
220   Вызывает GetOwnerNode->SetFromFunction(MakeNodeFunction)
221   Вызывает GetOwnerNode->SetFlags(RF_Transactional)
222   Вызывает GetOwnerNode->AllocateDefaultPins()
223   Записывает в GetOwnerNode->NodePosX значение SafeXPosition
224   Записывает в GetOwnerNode->NodePosY значение SafeYPosition
225   Вызывает UEdGraphSchema_K2::SetNodeMetaData(GetOwnerNode, FNodeMetadata::DefaultGraphNode)
226   Вызывает GetOwnerNode->MakeAutomaticallyPlacedGhostNode()
228   Вызывает EventGraph->AddNode(GetOwnerNode)
```

<a id="sym-1001295"></a>

## FAnimationBlueprintEditorModule::HandleMessageTokenClicked

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.cpp, строка 232 · function

```
void FAnimationBlueprintEditorModule::HandleMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

AST · строки 232–284

```
234 Если (InMessageToken->GetType() == EMessageToken::Object)
236   Объявляет — const TSharedRef<FUObjectToken> ObjectToken = StaticCastSharedRef<FUObjectToken>(InMessageToken);
237   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(ObjectToken->GetObject().Get());
238   Если (Node)
240     Объявляет — UEdGraph* Graph = Node->GetGraph();
241     Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Graph->GetOuter()))
243       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
244       Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
247         Вызывает AnimBlueprintEditor->JumpToHyperlink(Node)
252 Иначе
252   Если (InMessageToken->GetType() == EMessageToken::EdGraph)
254     Объявляет — const TSharedRef<FEdGraphToken> EdGraphToken = StaticCastSharedRef<FEdGraphToken>(InMessageToken);
255     Объявляет — const UEdGraphPin* Pin = EdGraphToken->GetPin();
256     Объявляет — const UEdGraphNode* Node = Cast<UEdGraphNode>(EdGraphToken->GetGraphObject());
257     Если (Pin)
259       Объявляет — UEdGraph* Graph = Pin->GetOwningNode()->GetGraph();
260       Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Graph->GetOuter()))
262         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
263         Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
266           Вызывает AnimBlueprintEditor->JumpToPin(Pin)
270     Иначе
270       Если (Node)
272         Объявляет — UEdGraph* Graph = Node->GetGraph();
273         Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Graph->GetOuter()))
275           Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AnimBlueprint)
276           Если (IAnimationBlueprintEditor* AnimBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, true)))
279             Вызывает AnimBlueprintEditor->JumpToHyperlink(Node)
```

<a id="sym-1001296"></a>

## FAnimationBlueprintEditorModule::StartupModule

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 24 · prototype

```
void FAnimationBlueprintEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001288)

Комментарий исходника

```
Called right after the module's DLL has been loaded and the module object has been created
```

<a id="sym-1001297"></a>

## FAnimationBlueprintEditorModule::ShutdownModule

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 29 · prototype

```
void FAnimationBlueprintEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001289)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1001298"></a>

## FAnimationBlueprintEditorModule::CreateAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 32 · prototype

```
TSharedRef<class IAnimationBlueprintEditor> FAnimationBlueprintEditorModule::CreateAnimationBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UAnimBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001290)

Комментарий исходника

```
IAnimationBlueprintEditorModule interface
```

<a id="sym-1001299"></a>

## FAnimationBlueprintEditorModule::GetAllAnimationBlueprintEditorToolbarExtenders

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 33 · function

```
TArray<FAnimationBlueprintEditorToolbarExtender> & FAnimationBlueprintEditorModule::GetAllAnimationBlueprintEditorToolbarExtenders()
```

Границы Ctags · строки 33–33

```
33 Возвращает AnimationBlueprintEditorToolbarExtenders
```

<a id="sym-1001300"></a>

## FAnimationBlueprintEditorModule::GetTypeActions

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 34 · prototype

```
void FAnimationBlueprintEditorModule::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001291)

<a id="sym-1001301"></a>

## FAnimationBlueprintEditorModule::GetInstanceActions

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 35 · prototype

```
void FAnimationBlueprintEditorModule::GetInstanceActions(const UAnimBlueprint * InAnimBlueprint,FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001293)

<a id="sym-1001302"></a>

## FAnimationBlueprintEditorModule::GetMenuExtensibilityManager

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 38 · function

```
TSharedPtr<FExtensibilityManager> FAnimationBlueprintEditorModule::GetMenuExtensibilityManager()
```

AST · строки 38–38

```
38 Возвращает MenuExtensibilityManager
```

<a id="sym-1001303"></a>

## FAnimationBlueprintEditorModule::GetToolBarExtensibilityManager

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 39 · function

```
TSharedPtr<FExtensibilityManager> FAnimationBlueprintEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 39–39

```
39 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1001304"></a>

## FAnimationBlueprintEditorModule::OnGetCustomDebugObjects

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 41 · function

```
FOnGetCustomDebugObjects & FAnimationBlueprintEditorModule::OnGetCustomDebugObjects()
```

Границы Ctags · строки 41–41

```
41 Возвращает OnGetCustomDebugObjectsDelegate
```

<a id="sym-1001305"></a>

## FAnimationBlueprintEditorModule::OnNewBlueprintCreated

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 45 · prototype

```
void FAnimationBlueprintEditorModule::OnNewBlueprintCreated(class UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001294)

Комментарий исходника

```
When a new AnimBlueprint is created, this will handle post creation work such as adding non-event default nodes
```

<a id="sym-1001306"></a>

## FAnimationBlueprintEditorModule::HandleMessageTokenClicked

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorModule.h, строка 46 · prototype

```
void FAnimationBlueprintEditorModule::HandleMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001295)

<a id="sym-1001307"></a>

## UAnimationBlueprintEditorSettings::PostEditChangeProperty

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintEditorSettings.cpp, строка 7 · function

```
void UAnimationBlueprintEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 7–11

```
9 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
10 Вызывает OnSettingsChange.Broadcast(this, PropertyChangedEvent.ChangeType)
```

<a id="sym-1001308"></a>

## FAnimationBlueprintInterfaceEditorMode::FAnimationBlueprintInterfaceEditorMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintInterfaceEditorMode.cpp, строка 21 · function

```
FAnimationBlueprintInterfaceEditorMode::FAnimationBlueprintInterfaceEditorMode(const TSharedRef<FAnimationBlueprintEditor> & InAnimationBlueprintEditor)
```

AST · строки 21–97

```
22 Инициализирует — : FBlueprintInterfaceApplicationMode(InAnimationBlueprintEditor, FAnimationBlueprintEditorModes::AnimationBlueprintInterfaceEditorMode, FAnimationBlueprintEditorModes::GetLocalizedMode)
24 Записывает в AnimBlueprintPtr значение CastChecked<UAnimBlueprint>(InAnimationBlueprintEditor->GetBlueprintObj())
26 Записывает в TabLayout значение FTabManager::NewLayout( "Standalone_AnimationBlueprintInterfaceEditMode_Layout_v1.1" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( // Main application area FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( // Middle FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.75f) ->Split ( // Middle top - document edit area FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab("Document", ETabState::ClosedTab) ) ->Split ( // Middle bottom - compiler results & find FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(FBlueprintEditorTabs::CompilerResultsID, ETabState::ClosedTab) ->AddTab(FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab) ) ) ->Split ( // Right side FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( // Right top - details and my blueprint FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.5f) ->AddTab(FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab) ) ->Split ( // Middle bottom - compiler results & find FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab) ) ) ) )
83 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
85 Записывает в ToolbarExtender значение MakeShareable(new FExtender)
87 Если (UToolMenu* Toolbar = InAnimationBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
89   Вызывает InAnimationBlueprintEditor->GetToolbarBuilder()->AddCompileToolbar(Toolbar)
90   Вызывает InAnimationBlueprintEditor->GetToolbarBuilder()->AddBlueprintGlobalOptionsToolbar(Toolbar)
93 Вызывает PersonaModule.OnRegisterTabs().Broadcast(TabFactories, InAnimationBlueprintEditor)
94 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
95 Вызывает PersonaModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender.Get())
96 Вызывает TabLayout->ProcessExtensions(*LayoutExtender.Get())
```

<a id="sym-1001309"></a>

## FAnimationBlueprintInterfaceEditorMode::RegisterTabFactories

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintInterfaceEditorMode.cpp, строка 99 · function

```
void FAnimationBlueprintInterfaceEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 99–107

```
101 Объявляет — TSharedPtr<FBlueprintEditor> BP = MyBlueprintEditor.Pin();
103 Вызывает BP->RegisterToolbarTab(InTabManager.ToSharedRef())
106 Вызывает BP->PushTabFactories(BlueprintInterfaceTabFactories)
```

<a id="sym-1001310"></a>

## FAnimationBlueprintInterfaceEditorMode::FAnimationBlueprintInterfaceEditorMode

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintInterfaceEditorMode.h, строка 20 · prototype

```
FAnimationBlueprintInterfaceEditorMode::FAnimationBlueprintInterfaceEditorMode(const TSharedRef<FAnimationBlueprintEditor> & InAnimationBlueprintEditor)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001308)

<a id="sym-1001311"></a>

## FAnimationBlueprintInterfaceEditorMode::RegisterTabFactories

Source/Editor/AnimationBlueprintEditor/Private/AnimationBlueprintInterfaceEditorMode.h, строка 23 · prototype

```
void FAnimationBlueprintInterfaceEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001309)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-1001312"></a>

## FAnimationGraphNodeFactory::CreateNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationGraphFactory.cpp, строка 50 · function

```
TSharedPtr<class SGraphNode> FAnimationGraphNodeFactory::CreateNode(class UEdGraphNode * InNode) const
```

AST · строки 50–113

```
52 Если (UAnimGraphNode_Base* BaseAnimNode = Cast<UAnimGraphNode_Base>(InNode))
54   Если (UAnimGraphNode_Root* RootAnimNode = Cast<UAnimGraphNode_Root>(InNode))
56     Возвращает SNew(SGraphNodeAnimationResult, RootAnimNode)
58   Иначе
58     Если (UAnimGraphNode_StateMachineBase* StateMachineInstance = Cast<UAnimGraphNode_StateMachineBase>(InNode))
60       Возвращает SNew(SGraphNodeStateMachineInstance, StateMachineInstance)
62     Иначе
62       Если (UAnimGraphNode_SequencePlayer* SequencePlayer = Cast<UAnimGraphNode_SequencePlayer>(InNode))
64         Возвращает SNew(SGraphNodeSequencePlayer, SequencePlayer)
66       Иначе
66         Если (UAnimGraphNode_LayeredBoneBlend* LayeredBlend = Cast<UAnimGraphNode_LayeredBoneBlend>(InNode))
68           Возвращает SNew(SGraphNodeLayeredBoneBlend, LayeredBlend)
70         Иначе
70           Если (UAnimGraphNode_BlendSpaceBase* BlendSpacePlayer = Cast<UAnimGraphNode_BlendSpaceBase>(InNode))
72             Возвращает SNew(SGraphNodeBlendSpacePlayer, BlendSpacePlayer)
74           Иначе
74             Если (UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceGraph = Cast<UAnimGraphNode_BlendSpaceGraphBase>(InNode))
76               Возвращает SNew(SGraphNodeBlendSpaceGraph, BlendSpaceGraph)
78             Иначе
78               Если (UAnimGraphNode_LinkedAnimGraph* LinkedAnimLayer = Cast<UAnimGraphNode_LinkedAnimGraph>(InNode))
80                 Возвращает SNew(SGraphNodeLinkedLayer, LinkedAnimLayer)
82               Иначе
84                 Возвращает SNew(SAnimationGraphNode, BaseAnimNode)
87 Иначе
87   Если (UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(InNode))
89     Возвращает SNew(SGraphNodeAnimTransition, TransitionNode)
91   Иначе
91     Если (UAnimStateNode* StateNode = Cast<UAnimStateNode>(InNode))
93       Возвращает SNew(SGraphNodeAnimState, StateNode)
95     Иначе
95       Если (UAnimStateAliasNode* StateAliasNode = Cast<UAnimStateAliasNode>(InNode))
97         Возвращает SNew(SGraphNodeAnimStateAlias, StateAliasNode)
99       Иначе
99         Если (UAnimStateConduitNode* ConduitNode = Cast<UAnimStateConduitNode>(InNode))
101           Возвращает SNew(SGraphNodeAnimConduit, ConduitNode)
103         Иначе
103           Если (UAnimStateEntryNode* EntryNode = Cast<UAnimStateEntryNode>(InNode))
105             Возвращает SNew(SGraphNodeAnimStateEntry, EntryNode)
107           Иначе
107             Если (UK2Node_AnimNodeReference* AnimNodeReference = Cast<UK2Node_AnimNodeReference>(InNode))
109               Возвращает SNew(SAnimNodeReference, AnimNodeReference)
112 Возвращает nullptr
```

<a id="sym-1001313"></a>

## FAnimationGraphPinFactory::CreatePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationGraphFactory.cpp, строка 115 · function

```
TSharedPtr<class SGraphPin> FAnimationGraphPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 115–131

```
117 Если (InPin->GetSchema()->IsA<UAnimationGraphSchema>() && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
119   Если ((InPin->PinType.PinSubCategoryObject == FPoseLink::StaticStruct()) || (InPin->PinType.PinSubCategoryObject == FComponentSpacePoseLink::StaticStruct()))
121     Возвращает SNew(SGraphPinPose, InPin)
125 Если (InPin->GetSchema()->IsA<UAnimationStateMachineSchema>() && InPin->PinType.PinCategory == UAnimationStateMachineSchema::PC_Exec)
127   Возвращает SNew(SGraphPinExec, InPin)
130 Возвращает nullptr
```

<a id="sym-1001314"></a>

## FAnimationGraphPinConnectionFactory::CreateConnectionPolicy

Source/Editor/AnimationBlueprintEditor/Private/AnimationGraphFactory.cpp, строка 133 · function

```
class:FConnectionDrawingPolicy * FAnimationGraphPinConnectionFactory::CreateConnectionPolicy(const class UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const class FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 133–145

```
135 Если (Schema->IsA(UAnimationGraphSchema::StaticClass()))
137   Возвращает new FAnimGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
139 Иначе
139   Если (Schema->IsA(UAnimationStateMachineSchema::StaticClass()))
141     Возвращает new FStateMachineConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
144 Возвращает nullptr
```

<a id="sym-1001315"></a>

## FAnimationGraphNodeFactory::CreateNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationGraphFactory.h, строка 13 · prototype

```
UE_API TSharedPtr<class SGraphNode> FAnimationGraphNodeFactory::CreateNode(class UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001312)

<a id="sym-1001316"></a>

## FAnimationGraphPinFactory::CreatePin

Source/Editor/AnimationBlueprintEditor/Private/AnimationGraphFactory.h, строка 19 · prototype

```
UE_API TSharedPtr<class SGraphPin> FAnimationGraphPinFactory::CreatePin(class UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001313)

<a id="sym-1001317"></a>

## FAnimationGraphPinConnectionFactory::CreateConnectionPolicy

Source/Editor/AnimationBlueprintEditor/Private/AnimationGraphFactory.h, строка 25 · prototype

```
UE_API class FConnectionDrawingPolicy * FAnimationGraphPinConnectionFactory::CreateConnectionPolicy(const class UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const class FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001314)

<a id="sym-1001318"></a>

## SAnimNodeReference::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.cpp, строка 26 · function

```
void SAnimNodeReference::Construct(const FArguments & InArgs,UK2Node_AnimNodeReference * InNode)
```

AST · строки 26–30

```
28 Записывает в GraphNode значение InNode
29 Вызывает UpdateGraphNode()
```

<a id="sym-1001319"></a>

## SAnimNodeReference::UpdateTitleWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.cpp, строка 32 · function

```
TSharedRef<SWidget> SAnimNodeReference::UpdateTitleWidget(FText InTitleText,TSharedPtr<SWidget> InTitleWidget,EHorizontalAlignment & InOutTitleHAlign,FMargin & InOutTitleMargin) const
```

AST · строки 32–68

```
34 Объявляет — UK2Node_AnimNodeReference* K2Node_AnimNodeReference = CastChecked<UK2Node_AnimNodeReference>(GraphNode);
36 Записывает в InTitleWidget значение SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SAnimNodeReference::UseLowDetailNodeTitles) .LowDetail() [ SNew(SSpacer) ] .HighDetail() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text_Lambda([K2Node_AnimNodeReference]() { return K2Node_AnimNodeReference->GetLabelText(); }) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("NodeSubTitle", "Anim Node Reference")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimGraph.AnimNodeReference.Subtitle")) ] ]
64 Записывает в InOutTitleHAlign значение HAlign_Left
65 Записывает в InOutTitleMargin значение FMargin(12.0f, 8.0f, 36.0f, 6.0f)
67 Возвращает InTitleWidget.ToSharedRef()
```

<a id="sym-1001320"></a>

## SAnimNodeReference::UpdateTitleWidget::__anona536a8b60102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.cpp, строка 51 · function

```
SAnimNodeReference::UpdateTitleWidget::__anona536a8b60102()
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [K2Node_AnimNodeReference]
52 Возвращает K2Node_AnimNodeReference->GetLabelText()
```

<a id="sym-1001321"></a>

## SAnimNodeReference::CreatePinWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.cpp, строка 70 · function

```
TSharedPtr<SGraphPin> SAnimNodeReference::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 70–76

```
72 Объявляет — TSharedPtr<SGraphPin> DefaultWidget = SGraphNodeK2Var::CreatePinWidget(Pin);
73 Вызывает DefaultWidget->SetShowLabel(false)
75 Возвращает DefaultWidget
```

<a id="sym-1001322"></a>

## SAnimNodeReference::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.h, строка 20 · function

```
SAnimNodeReference::SLATE_BEGIN_ARGS(SAnimNodeReference)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1001323"></a>

## SAnimNodeReference::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.h, строка 24 · prototype

```
void SAnimNodeReference::Construct(const FArguments & InArgs,UK2Node_AnimNodeReference * InNode)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001318)

<a id="sym-1001324"></a>

## SAnimNodeReference::CreatePinWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.h, строка 27 · prototype

```
TSharedPtr<SGraphPin> SAnimNodeReference::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001321)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001325"></a>

## SAnimNodeReference::UpdateTitleWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimNodeReference.h, строка 30 · prototype

```
TSharedRef<SWidget> SAnimNodeReference::UpdateTitleWidget(FText InTitleText,TSharedPtr<SWidget> InTitleWidget,EHorizontalAlignment & InOutTitleHAlign,FMargin & InOutTitleMargin) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001319)

Комментарий исходника

```
SGraphNodeK2Var interface
```

<a id="sym-1001326"></a>

## SAnimationGraphNode::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 73 · function

```
void SAnimationGraphNode::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

AST · строки 73–95

```
75 Записывает в this->GraphNode значение InNode
77 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
79 Вызывает this->UpdateGraphNode()
81 Вызывает ReconfigurePinWidgetsForPropertyBindings(CastChecked<UAnimGraphNode_Base>(GraphNode), SharedThis(this), [this](UEdGraphPin* InPin){ return FindWidgetForPin(InPin); })
83 Объявляет — const FSlateBrush* ImageBrush = FAppStyle::Get().GetBrush(TEXT("Graph.AnimationFastPathIndicator"));
85 Записывает в IndicatorWidget значение SNew(SImage) .Image(ImageBrush) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("AnimGraphNodeIndicatorTooltip", "Fast path enabled: This node is not using any Blueprint calls to update its data."), NULL, TEXT("Shared/GraphNodes/Animation"), TEXT("GraphNode_FastPathInfo"))) .Visibility(EVisibility::Visible)
92 Записывает в PoseViewWidget значение SNew(SPoseWatchOverlay, InNode)
94 Записывает в LastHighDetailSize значение FVector2D::ZeroVector
```

<a id="sym-1001327"></a>

## SAnimationGraphNode::Construct::__anon41efb6b40102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 81 · function

```
SAnimationGraphNode::Construct::__anon41efb6b40102(UEdGraphPin* InPin)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [this]
81 Возвращает FindWidgetForPin(InPin)
```

<a id="sym-1001328"></a>

## SAnimationGraphNode::Tick

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 97 · function

```
void SAnimationGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 97–105

```
99 Вызывает SGraphNodeK2Base::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
101 Если (CachedContentArea != nullptr && !UseLowDetailNodeContent())
103   Записывает в LastHighDetailSize значение CachedContentArea->GetTickSpaceGeometry().Size
```

<a id="sym-1001329"></a>

## SAnimationGraphNode::GetOverlayWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 107 · function

```
TArray<FOverlayWidgetInfo> SAnimationGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 107–134

```
109 Объявляет — TArray<FOverlayWidgetInfo> Widgets;
111 Если (UAnimGraphNode_Base* AnimNode = CastChecked<UAnimGraphNode_Base>(GraphNode, ECastCheckedType::NullAllowed))
113   Если (AnimNode->BlueprintUsage == EBlueprintUsage::DoesNotUseBlueprint)
115     Объявляет — const FSlateBrush* ImageBrush = FAppStyle::Get().GetBrush(TEXT("Graph.AnimationFastPathIndicator"));
117     Объявляет — FOverlayWidgetInfo Info;
118     Записывает в Info.OverlayOffset значение FVector2f(WidgetSize.X - (ImageBrush->ImageSize.X * 0.5f), -(ImageBrush->ImageSize.Y * 0.5f))
119     Записывает в Info.Widget значение IndicatorWidget
121     Вызывает Widgets.Add(Info)
124   Если (PoseViewWidget->IsPoseWatchValid())
126     Объявляет — FOverlayWidgetInfo Info;
127     Записывает в Info.OverlayOffset значение PoseViewWidget->GetOverlayOffset()
128     Записывает в Info.Widget значение PoseViewWidget
129     Вызывает Widgets.Add(Info)
133 Возвращает Widgets
```

<a id="sym-1001330"></a>

## SAnimationGraphNode::CreateTitleWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 137 · function

```
TSharedRef<SWidget> SAnimationGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

AST · строки 137–147

```
140 Записывает в NodeTitle значение InNodeTitle
143 Объявляет — UAnimGraphNode_Base* AnimGraphNode = CastChecked<UAnimGraphNode_Base>(GraphNode);
144 Вызывает AnimGraphNode->OnNodeTitleChangedEvent().AddSP(this, &SAnimationGraphNode::HandleNodeTitleChanged)
146 Возвращает SGraphNodeK2Base::CreateTitleWidget(InNodeTitle)
```

<a id="sym-1001331"></a>

## SAnimationGraphNode::HandleNodeTitleChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 149 · function

```
void SAnimationGraphNode::HandleNodeTitleChanged()
```

AST · строки 149–155

```
151 Если (NodeTitle.IsValid())
153   Вызывает NodeTitle->MarkDirty()
```

<a id="sym-1001332"></a>

## SAnimationGraphNode::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 157 · function

```
void SAnimationGraphNode::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 157–203

```
159 Вызывает SGraphNodeK2Base::GetNodeInfoPopups(Context, Popups)
161 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode));
162 Если (AnimBlueprint)
164   Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
165   Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
167   Объявляет — const FLinearColor Color(1.f, 0.5f, 0.25f);
170   Если ((ActiveObject != NULL) && (Class != NULL))
172     Если (Class->GetAnimNodeProperties().Num())
174       Если (int32* NodeIndexPtr = Class->GetAnimBlueprintDebugData().NodePropertyToIndexMap.Find(TWeakObjectPtr<UAnimGraphNode_Base>(Cast<UAnimGraphNode_Base>(GraphNode))))
176         Объявляет — int32 AnimNodeIndex = *NodeIndexPtr;
178         Записывает в AnimNodeIndex значение Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1
180         Объявляет — FString PopupText;
181         Перебор — for(auto & NodeValue : Class->GetAnimBlueprintDebugData().NodeValuesThisFrame)
183           Если (NodeValue.NodeID == AnimNodeIndex)
185             Если (PopupText.IsEmpty())
187               Записывает в PopupText значение NodeValue.Text
189             Иначе
191               Записывает в PopupText значение FString::Format(TEXT("{0}\n{1}"), {PopupText, NodeValue.Text})
195         Если (!PopupText.IsEmpty())
197           Вызывает Popups.Emplace(nullptr, Color, PopupText)
```

<a id="sym-1001333"></a>

## SAnimationGraphNode::CreateBelowPinControls

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 205 · function

```
void SAnimationGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 205–242

```
207 Если (UAnimGraphNode_Base* AnimNode = CastChecked<UAnimGraphNode_Base>(GraphNode, ECastCheckedType::NullAllowed))
209   Объявляет — auto UseLowDetailNode = [this]() { return GetCurrentLOD() <= EGraphRenderingLOD::LowDetail; };
215   Операция — MainBox->InsertSlot(FMath::Max(0, MainBox->NumSlots() - TagAndFunctionsSlotReverseIndex)) .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ SNew(SVerticalBox) .IsEnabled_Lambda([this](){ return IsNodeEditable(); }) +SVerticalBox::Slot() .AutoHeight() [ CreateNodeFunctionsWidget(AnimNode, MakeAttributeLambda(UseLowDetailNode)) ] ]
228   Операция — MainBox->InsertSlot(FMath::Max(0, MainBox->NumSlots() - TagAndFunctionsSlotReverseIndex)) .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ SNew(SVerticalBox) .IsEnabled_Lambda([this](){ return IsNodeEditable(); }) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ CreateNodeTagWidget(AnimNode, MakeAttributeLambda(UseLowDetailNode)) ] ]
```

<a id="sym-1001334"></a>

## SAnimationGraphNode::CreateBelowPinControls::__anon41efb6b40202

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 210 · function

```
SAnimationGraphNode::CreateBelowPinControls::__anon41efb6b40202()
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Возвращает GetCurrentLOD() <= EGraphRenderingLOD::LowDetail
```

<a id="sym-1001335"></a>

## SAnimationGraphNode::CreateBelowPinControls::__anon41efb6b40302

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 220 · function

```
SAnimationGraphNode::CreateBelowPinControls::__anon41efb6b40302()
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [this]
220 Возвращает IsNodeEditable()
```

<a id="sym-1001336"></a>

## SAnimationGraphNode::CreateBelowPinControls::__anon41efb6b40402

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 233 · function

```
SAnimationGraphNode::CreateBelowPinControls::__anon41efb6b40402()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [this]
233 Возвращает IsNodeEditable()
```

<a id="sym-1001337"></a>

## SAnimationGraphNode::CreateNodeContentArea

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 244 · function

```
TSharedRef<SWidget> SAnimationGraphNode::CreateNodeContentArea()
```

AST · строки 244–259

```
246 Записывает в CachedContentArea значение SGraphNodeK2Base::CreateNodeContentArea()
248 Возвращает SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SAnimationGraphNode::UseLowDetailNodeContent) .LowDetail() [ SNew(SSpacer) .Size(this, &SAnimationGraphNode::GetLowDetailDesiredSize) ] .HighDetail() [ CachedContentArea.ToSharedRef() ]
```

<a id="sym-1001338"></a>

## SAnimationGraphNode::UseLowDetailNodeContent

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 261 · function

```
bool SAnimationGraphNode::UseLowDetailNodeContent() const
```

AST · строки 261–273

```
263 Если (LastHighDetailSize.IsNearlyZero())
265   Возвращает false
268 Если (const SGraphPanel* MyOwnerPanel = GetOwnerPanel().Get())
270   Возвращает (MyOwnerPanel->GetCurrentLOD() <= EGraphRenderingLOD::LowestDetail)
272 Возвращает false
```

<a id="sym-1001339"></a>

## SAnimationGraphNode::GetLowDetailDesiredSize

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 275 · function

```
FVector2D SAnimationGraphNode::GetLowDetailDesiredSize() const
```

AST · строки 275–278

```
277 Возвращает LastHighDetailSize
```

<a id="sym-1001340"></a>

## SAnimNodeFunctionsWidget::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 284 · function

```
SAnimNodeFunctionsWidget::SLATE_BEGIN_ARGS(SAnimNodeFunctionsWidget)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1001341"></a>

## SAnimNodeFunctionsWidget::SLATE_ATTRIBUTE

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 286 · function

```
SAnimNodeFunctionsWidget::SLATE_ATTRIBUTE(bool,UseLowDetail)
```

Границы Ctags · строки 286–319

```
293 Если (OutPropertyHandle.IsValid() || OutDetailTreeNode.IsValid())
295   Завершает вызов без значения
298 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
299 Вызывает InRootNode->GetChildren(Children)
302 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : Children)
304   Объявляет — const TSharedPtr<IPropertyHandle> ChildPropertyHandle = ChildNode->CreatePropertyHandle();
307   Если (ChildPropertyHandle.IsValid() && ChildPropertyHandle->GetProperty() && ChildPropertyHandle->GetProperty()->GetFName() == InMemberName && ChildPropertyHandle->GetMetaData(TEXT("Category")) == InCategory)
309     Записывает в OutDetailTreeNode значение ChildNode
310     Записывает в OutPropertyHandle значение ChildPropertyHandle
313     Завершает вызов без значения
317   Вызывает FindFunctionBindingPropertyNode(InNode, OutPropertyHandle, OutDetailTreeNode, ChildNode, InCategory, InMemberName)
```

<a id="sym-1001342"></a>

## SAnimNodeFunctionsWidget::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 321 · function

```
void SAnimNodeFunctionsWidget::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

AST · строки 321–425

```
323 Записывает в UseLowDetail значение InArgs._UseLowDetail
325 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
326 Записывает в PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(FPropertyRowGeneratorArgs())
327 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(FMemberReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FBlueprintMemberReferenceDetails::MakeInstance))
328 Вызывает PropertyRowGenerator->SetObjects({ InNode })
330 Объявляет — TSharedPtr<SGridPanel> GridPanel;
332 Операция — ChildSlot [ SAssignNew(GridPanel, SGridPanel) ]
337 Вызывает GridPanel->SetVisibility(EVisibility::Collapsed)
339 Объявляет — int32 RowIndex = 0;
342 Объявляет — TArray<TPair<FName, FName>> FunctionBindingsInfo;
343 Вызывает InNode->GetBoundFunctionsInfo(FunctionBindingsInfo)
346 Перебор — for (const TPair<FName, FName> & FunctionBindingInfo : FunctionBindingsInfo)
348   Объявляет — FName Category = FunctionBindingInfo.Key;
349   Объявляет — FName MemberName = FunctionBindingInfo.Value;
351   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
352   Объявляет — TSharedPtr<IDetailTreeNode> DetailTreeNode;
354   Вызывает GridPanel->SetVisibility(EVisibility::Visible)
357   Перебор — for (const TSharedRef<IDetailTreeNode>& RootTreeNode : PropertyRowGenerator->GetRootTreeNodes())
359     Если (Category.ToString().Contains(RootTreeNode->GetNodeName().ToString()))
361       Вызывает FindFunctionBindingPropertyNode(InNode, PropertyHandle, DetailTreeNode, RootTreeNode, Category, MemberName)
366   Если (DetailTreeNode.IsValid() && PropertyHandle.IsValid())
369     Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([InNode]() { InNode->ReconstructNode(); }))
374     Вызывает DetailNodes.Add(DetailTreeNode)
376     Объявляет — const FNodeWidgets NodeWidgets = DetailTreeNode->CreateNodeWidgets();
379     Операция — GridPanel->AddSlot(0, RowIndex) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(10.0f, 2.0f, 2.0f, 2.0f) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(UseLowDetail) .LowDetail() [ SNew(SSpacer) .Size(FVector2D(24.0f, 24.f)) ] .HighDetail() [ NodeWidgets.NameWidget.ToSharedRef() ] ]
398     Операция — GridPanel->AddSlot(1, RowIndex) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 10.0f, 2.0f) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(UseLowDetail) .LowDetail() [ SNew(SSpacer) .Size(FVector2D(24.0f, 24.f)) ] .HighDetail() [ NodeWidgets.ValueWidget.ToSharedRef() ] ]
416     Операция — RowIndex++
420 Если (DetailNodes.Num() == 0)
423   Вызывает PropertyRowGenerator.Reset()
```

<a id="sym-1001343"></a>

## SAnimNodeFunctionsWidget::Construct::__anon41efb6b40502

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 370 · function

```
SAnimNodeFunctionsWidget::Construct::__anon41efb6b40502()
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [InNode]
371 Вызывает InNode->ReconstructNode()
```

<a id="sym-1001344"></a>

## SAnimationGraphNode::CreateNodeFunctionsWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 437 · function

```
TSharedRef<SWidget> SAnimationGraphNode::CreateNodeFunctionsWidget(UAnimGraphNode_Base * InAnimNode,TAttribute<bool> InUseLowDetail)
```

AST · строки 437–441

```
439 Возвращает SNew(SAnimNodeFunctionsWidget, InAnimNode) .UseLowDetail(InUseLowDetail)
```

<a id="sym-1001345"></a>

## SAnimationGraphNode::CreateNodeTagWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 443 · function

```
TSharedRef<SWidget> SAnimationGraphNode::CreateNodeTagWidget(UAnimGraphNode_Base * InAnimNode,TAttribute<bool> InUseLowDetail)
```

AST · строки 443–465

```
445 Возвращает SNew(SLevelOfDetailBranchNode) .Visibility_Lambda([InAnimNode](){ return (InAnimNode->Tag != NAME_None) ? EVisibility::Visible : EVisibility::Collapsed; }) .UseLowDetailSlot(InUseLowDetail) .LowDetail() [ SNew(SSpacer) .Size(FVector2D(24.0f, 24.f)) ] .HighDetail() [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 4.0f, 4.0f)) [ SNew(SInlineEditableTextBlock) .ToolTipText_Lambda([InAnimNode](){ return FText::Format(LOCTEXT("TagFormat_Tooltip", "Tag: {0}\nThis node can be referenced elsewhere in this Anim Blueprint using this tag"), FText::FromName(InAnimNode->GetTag())); }) .Style(&FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("AnimGraph.Node.Tag")) .Text_Lambda([InAnimNode](){ return FText::FromName(InAnimNode->GetTag()); }) .OnTextCommitted_Lambda([InAnimNode](const FText& InText, ETextCommit::Type InCommitType){ InAnimNode->SetTag(*InText.ToString()); }) ] ]
```

<a id="sym-1001346"></a>

## SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40602

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 446 · function

```
SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40602()
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [InAnimNode]
446 Возвращает (InAnimNode->Tag != NAME_None) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1001347"></a>

## SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40702

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 459 · function

```
SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40702()
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [InAnimNode]
459 Возвращает FText::Format(LOCTEXT("TagFormat_Tooltip", "Tag: {0}\nThis node can be referenced elsewhere in this Anim Blueprint using this tag"), FText::FromName(InAnimNode->GetTag()))
```

<a id="sym-1001348"></a>

## SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40802

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 461 · function

```
SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40802()
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [InAnimNode]
461 Возвращает FText::FromName(InAnimNode->GetTag())
```

<a id="sym-1001349"></a>

## SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40902

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 462 · function

```
SAnimationGraphNode::CreateNodeTagWidget::__anon41efb6b40902(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 462–462

```
462 Захват лямбды — [InAnimNode]
462 Вызывает InAnimNode->SetTag(*InText.ToString())
```

<a id="sym-1001350"></a>

## SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 467 · function

```
void SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings(UAnimGraphNode_Base * InAnimGraphNode,TSharedRef<SGraphNode> InGraphNodeWidget,TFunctionRef<TSharedPtr<SGraphPin> (UEdGraphPin *)> InFindWidgetForPin)
```

AST · строки 467–518

```
469 Перебор — for(UEdGraphPin* Pin : InAnimGraphNode->Pins)
471   Объявляет — FEdGraphPinType PinType = Pin->PinType;
472   Если (Pin->Direction == EGPD_Input && !UAnimationGraphSchema::IsPosePin(PinType))
474     Объявляет — TSharedPtr<SGraphPin> PinWidget = InFindWidgetForPin(Pin);
476     Если (PinWidget.IsValid())
479       Вызывает PinWidget->GetLabelAndValue()->SetInnerSlotPadding(FVector2D(2.0f, 0.0f))
481       Объявляет — TAttribute<bool> bIsEnabled = MakeAttributeLambda([WeakWidget = TWeakPtr<SGraphNode>(InGraphNodeWidget)]() { return WeakWidget.IsValid() ? WeakWidget.Pin()->IsNodeEditable() : false; });
485       Объявляет — TSharedPtr<SWidget> PropertyBindingWidget = UAnimationGraphSchema::MakeBindingWidgetForPin({ InAnimGraphNode }, Pin->GetFName(), true, bIsEnabled);
486       Если (PropertyBindingWidget.IsValid())
489         Операция — PinWidget->GetLabelAndValue()->AddSlot() [ PropertyBindingWidget.ToSharedRef() ]
495         Если (PinWidget->GetValueWidget() != SNullWidget::NullWidget)
497           Вызывает PinWidget->GetValueWidget()->SetVisibility(MakeAttributeLambda([WeakPropertyBindingWidget = TWeakPtr<SWidget>(PropertyBindingWidget), WeakPinWidget = TWeakPtr<SGraphPin>(PinWidget)]() { EVisibility Visibility = EVisibility::Collapsed; if (WeakPinWidget.IsValid()) { Visibility = WeakPinWidget.Pin()->GetDefaultValueVisibility(); } if(Visibility == EVisibility::Visible && WeakPropertyBindingWidget.IsValid()) { Visibility = WeakPropertyBindingWidget.Pin()->GetVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible; } return Visibility; }))
```

<a id="sym-1001351"></a>

## SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings::__anon41efb6b40a02

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 482 · function

```
SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings::__anon41efb6b40a02()
```

Лямбда AST · строки 482–484

```
481 Захват лямбды — [WeakWidget = TWeakPtr<SGraphNode>(InGraphNodeWidget)]
483 Возвращает WeakWidget.IsValid() ? WeakWidget.Pin()->IsNodeEditable() : false
```

<a id="sym-1001352"></a>

## SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings::__anon41efb6b40b02

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SAnimationGraphNode.cpp, строка 498 · function

```
SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings::__anon41efb6b40b02()
```

Лямбда AST · строки 498–512

```
497 Захват лямбды — [WeakPropertyBindingWidget = TWeakPtr<SWidget>(PropertyBindingWidget), WeakPinWidget = TWeakPtr<SGraphPin>(PinWidget)]
499 Объявляет — EVisibility Visibility = EVisibility::Collapsed;
501 Если (WeakPinWidget.IsValid())
503   Записывает в Visibility значение WeakPinWidget.Pin()->GetDefaultValueVisibility()
506 Если (Visibility == EVisibility::Visible && WeakPropertyBindingWidget.IsValid())
508   Записывает в Visibility значение WeakPropertyBindingWidget.Pin()->GetVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible
511 Возвращает Visibility
```

<a id="sym-1001353"></a>

## SBlendSpacePreview::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 29 · function

```
void SBlendSpacePreview::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

AST · строки 29–62

```
31 Вызывает check(InNode)
33 Записывает в Node значение InNode
35 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
37 Объявляет — FBlendSpacePreviewArgs Args;
39 Записывает в Args.PreviewBlendSpace значение MakeAttributeLambda([this](){ return CachedBlendSpace.Get(); })
40 Записывает в Args.PreviewPosition значение MakeAttributeLambda([this]() { return CachedPosition; })
41 Записывает в Args.PreviewFilteredPosition значение MakeAttributeLambda([this]() { return CachedFilteredPosition; })
42 Записывает в Args.OnGetBlendSpaceSampleName значение InArgs._OnGetBlendSpaceSampleName
44 Операция — ChildSlot [ SNew(SBox) .MinDesiredHeight_Lambda([this]() { return 100.0f; }) .Visibility(this, &SBlendSpacePreview::GetBlendSpaceVisibility) [ PersonaModule.CreateBlendSpacePreviewWidget(Args) ] ]
57 Вызывает RegisterActiveTimer(1.0f / 60.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { GetBlendSpaceInfo(CachedBlendSpace, CachedPosition, CachedFilteredPosition); return EActiveTimerReturnType::Continue; }))
```

<a id="sym-1001354"></a>

## SBlendSpacePreview::Construct::__anondadf02af0102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 39 · function

```
SBlendSpacePreview::Construct::__anondadf02af0102()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [this]
39 Возвращает CachedBlendSpace.Get()
```

<a id="sym-1001355"></a>

## SBlendSpacePreview::Construct::__anondadf02af0202

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 40 · function

```
SBlendSpacePreview::Construct::__anondadf02af0202()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Возвращает CachedPosition
```

<a id="sym-1001356"></a>

## SBlendSpacePreview::Construct::__anondadf02af0302

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 41 · function

```
SBlendSpacePreview::Construct::__anondadf02af0302()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [this]
41 Возвращает CachedFilteredPosition
```

<a id="sym-1001357"></a>

## SBlendSpacePreview::Construct::__anondadf02af0402

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 48 · function

```
SBlendSpacePreview::Construct::__anondadf02af0402()
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [this]
49 Возвращает 100.0f
```

<a id="sym-1001358"></a>

## SBlendSpacePreview::Construct::__anondadf02af0502

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 58 · function

```
SBlendSpacePreview::Construct::__anondadf02af0502(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [this]
59 Вызывает GetBlendSpaceInfo(CachedBlendSpace, CachedPosition, CachedFilteredPosition)
60 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1001359"></a>

## SBlendSpacePreview::GetBlendSpaceVisibility

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 64 · function

```
EVisibility SBlendSpacePreview::GetBlendSpaceVisibility() const
```

AST · строки 64–81

```
66 Если (Node.Get() != nullptr)
68   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(Node.Get()))
70     Если (FProperty* Property = FKismetDebugUtilities::FindClassPropertyForNode(Blueprint, Node.Get()))
72       Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
74         Возвращает EVisibility::Visible
80 Возвращает EVisibility::Collapsed
```

<a id="sym-1001360"></a>

## SBlendSpacePreview::GetBlendSpaceInfo

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 83 · function

```
bool SBlendSpacePreview::GetBlendSpaceInfo(TWeakObjectPtr<const UBlendSpace> & OutBlendSpace,FVector & OutPosition,FVector & OutFilteredPosition) const
```

AST · строки 83–124

```
85 Если (Node.Get() != nullptr)
87   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(Node.Get()))
89     Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
91       Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(ActiveObject->GetClass()))
93         Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Class->ClassGeneratedBy))
95           Объявляет — UAnimBlueprint* RootAnimBP = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint);
96           Записывает в AnimBlueprint значение RootAnimBP ? RootAnimBP : AnimBlueprint
98           Объявляет — const FAnimBlueprintDebugData& DebugData = AnimBlueprint->GetAnimBlueprintGeneratedClass()->GetAnimBlueprintDebugData();
99           Если (const int32* NodeIndexPtr = DebugData.NodePropertyToIndexMap.Find(Node))
101             Объявляет — int32 AnimNodeIndex = *NodeIndexPtr;
103             Записывает в AnimNodeIndex значение Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1
105             Если (const FAnimBlueprintDebugData::FBlendSpacePlayerRecord* DebugInfo = DebugData.BlendSpacePlayerRecordsThisFrame.FindByPredicate( [AnimNodeIndex](const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord){ return InRecord.NodeID == AnimNodeIndex; }))
108               Записывает в OutBlendSpace значение DebugInfo->BlendSpace.Get()
109               Записывает в OutPosition значение DebugInfo->Position
110               Записывает в OutFilteredPosition значение DebugInfo->FilteredPosition
111               Возвращает true
120 Записывает в OutBlendSpace значение nullptr
121 Записывает в OutPosition значение FVector::ZeroVector
122 Записывает в OutFilteredPosition значение FVector::ZeroVector
123 Возвращает false
```

<a id="sym-1001361"></a>

## SBlendSpacePreview::GetBlendSpaceInfo::__anondadf02af0602

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SBlendSpacePreview.cpp, строка 106 · function

```
SBlendSpacePreview::GetBlendSpaceInfo::__anondadf02af0602(const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [AnimNodeIndex]
106 Возвращает InRecord.NodeID == AnimNodeIndex
```

<a id="sym-1001362"></a>

## SGraphNodeAnimationResult::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeAnimationResult.cpp, строка 22 · function

```
void SGraphNodeAnimationResult::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

AST · строки 22–31

```
24 Записывает в this->GraphNode значение InNode
26 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
28 Вызывает this->UpdateGraphNode()
30 Вызывает SAnimationGraphNode::Construct(SAnimationGraphNode::FArguments(), InNode)
```

<a id="sym-1001363"></a>

## SGraphNodeAnimationResult::CreateNodeContentArea

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeAnimationResult.cpp, строка 33 · function

```
TSharedRef<SWidget> SGraphNodeAnimationResult::CreateNodeContentArea()
```

AST · строки 33–65

```
35 Возвращает SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding( FMargin(0,3) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.AnimationResultNode.Body") ) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
```

<a id="sym-1001364"></a>

## SGraphNodeAnimationResult::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeAnimationResult.h, строка 14 · function

```
SGraphNodeAnimationResult::SLATE_BEGIN_ARGS(SGraphNodeAnimationResult)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1001365"></a>

## SGraphNodeAnimationResult::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeAnimationResult.h, строка 15 · prototype

```
SGraphNodeAnimationResult::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001366"></a>

## SGraphNodeAnimationResult::CreateNodeContentArea

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeAnimationResult.h, строка 21 · prototype

```
TSharedRef<SWidget> SGraphNodeAnimationResult::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001363)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001367"></a>

## SGraphNodeBlendSpaceGraph::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 57 · function

```
void SGraphNodeBlendSpaceGraph::Construct(const FArguments & InArgs,UAnimGraphNode_BlendSpaceGraphBase * InNode)
```

AST · строки 57–73

```
59 Записывает в GraphNode значение InNode
61 Вызывает SetCursor(EMouseCursor::CardinalCross)
63 Записывает в FastPathWidget значение SNew(SImage) .Image(FAppStyle::Get().GetBrush(TEXT("Graph.AnimationFastPathIndicator"))) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("AnimGraphNodeIndicatorTooltip", "Fast path enabled: This node is not using any Blueprint calls to update its data."), nullptr, TEXT("Shared/GraphNodes/Animation"), TEXT("GraphNode_FastPathInfo"))) .Visibility(EVisibility::Visible)
68 Записывает в PoseWatchWidget значение SNew(SPoseWatchOverlay, InNode)
70 Вызывает UpdateGraphNode()
72 Вызывает SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings(CastChecked<UAnimGraphNode_Base>(GraphNode), SharedThis(this), [this](UEdGraphPin* InPin){ return FindWidgetForPin(InPin); })
```

<a id="sym-1001368"></a>

## SGraphNodeBlendSpaceGraph::Construct::__anon9af6a6370102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 72 · function

```
SGraphNodeBlendSpaceGraph::Construct::__anon9af6a6370102(UEdGraphPin* InPin)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [this]
72 Возвращает FindWidgetForPin(InPin)
```

<a id="sym-1001369"></a>

## SGraphNodeBlendSpaceGraph::GetInnerGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 75 · function

```
UEdGraph * SGraphNodeBlendSpaceGraph::GetInnerGraph() const
```

AST · строки 75–80

```
77 Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(GraphNode);
79 Возвращает BlendSpaceNode->GetBlendSpaceGraph()
```

<a id="sym-1001370"></a>

## SGraphNodeBlendSpaceGraph::GetOverlayWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 82 · function

```
TArray<FOverlayWidgetInfo> SGraphNodeBlendSpaceGraph::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 82–109

```
84 Объявляет — TArray<FOverlayWidgetInfo> Widgets;
86 Если (UAnimGraphNode_Base* AnimNode = CastChecked<UAnimGraphNode_Base>(GraphNode, ECastCheckedType::NullAllowed))
88   Если (AnimNode->BlueprintUsage == EBlueprintUsage::DoesNotUseBlueprint)
90     Объявляет — const FSlateBrush* ImageBrush = FAppStyle::Get().GetBrush(TEXT("Graph.AnimationFastPathIndicator"));
92     Объявляет — FOverlayWidgetInfo Info;
93     Записывает в Info.OverlayOffset значение FVector2f(WidgetSize.X - (ImageBrush->ImageSize.X * 0.5f), -(ImageBrush->ImageSize.Y * 0.5f))
94     Записывает в Info.Widget значение FastPathWidget
96     Вызывает Widgets.Add(Info)
99   Если (PoseWatchWidget->IsPoseWatchValid())
101     Объявляет — FOverlayWidgetInfo Info;
102     Записывает в Info.OverlayOffset значение PoseWatchWidget->GetOverlayOffset()
103     Записывает в Info.Widget значение PoseWatchWidget
104     Вызывает Widgets.Add(Info)
108 Возвращает Widgets
```

<a id="sym-1001371"></a>

## SGraphNodeBlendSpaceGraph::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 111 · function

```
TSharedPtr<SToolTip> SGraphNodeBlendSpaceGraph::GetComplexTooltip()
```

AST · строки 111–185

```
113 Если (UBlendSpaceGraph* BlendSpaceGraph = CastChecked<UBlendSpaceGraph>(GetInnerGraph()))
115   Операция — struct LocalUtils { static bool IsInteractive() { const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); return ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() ); } }
124   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
126   Объявляет — FBlendSpacePreviewArgs Args;
127   Записывает в Args.PreviewBlendSpace значение BlendSpaceGraph->BlendSpace
129   Объявляет — TSharedPtr<SToolTip> FinalToolTip = nullptr;
130   Объявляет — TSharedPtr<SVerticalBox> Container = nullptr;
131   Операция — SAssignNew(FinalToolTip, SToolTip) .IsInteractive_Static(&LocalUtils::IsInteractive) [ SAssignNew(Container, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(this, &SGraphNodeBlendSpaceGraph::GetTooltipTextForNode) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .WidthOverride(200.0f) .HeightOverride(150.0f) [ PersonaModule.CreateBlendSpacePreviewWidget(Args) ] ] ]
156   Объявляет — TSharedRef<IDocumentationPage> DocPage = IDocumentation::Get()->GetPage(GraphNode->GetDocumentationLink(), nullptr);
157   Если (DocPage->HasExcerpt(GraphNode->GetDocumentationExcerptName()))
159     Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin( 0.0f, 5.0f )) [ IDocumentation::Get()->CreateToolTip(FText::FromString("Documentation"), nullptr, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName()) ]
167   Возвращает FinalToolTip
169 Иначе
171   Возвращает SNew(SToolTip) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(LOCTEXT("InvalidBlendspaceMessage", "ERROR: Invalid Blendspace")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] ]
```

<a id="sym-1001372"></a>

## SGraphNodeBlendSpaceGraph::GetComplexTooltip::LocalUtils::IsInteractive

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 117 · function

```
bool SGraphNodeBlendSpaceGraph::GetComplexTooltip::LocalUtils::IsInteractive()
```

AST · строки 117–121

```
119 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
120 Возвращает ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() )
```

<a id="sym-1001373"></a>

## SGraphNodeBlendSpaceGraph::CreateNodeBody

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 187 · function

```
TSharedRef<SWidget> SGraphNodeBlendSpaceGraph::CreateNodeBody()
```

AST · строки 187–242

```
189 Объявляет — TSharedRef<SWidget> NodeBody = SGraphNodeK2Composite::CreateNodeBody();
191 Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(GraphNode);
193 Объявляет — auto UseLowDetailNode = [this]() { return GetCurrentLOD() <= EGraphRenderingLOD::LowDetail; };
198 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ NodeBody ] +SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ SAnimationGraphNode::CreateNodeFunctionsWidget(BlendSpaceNode, MakeAttributeLambda(UseLowDetailNode)) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot_Lambda(UseLowDetailNode) .LowDetail() [ SNew(SSpacer) .Size(FVector2D(100.0f, 100.f)) ] .HighDetail() [ SNew(SBlendSpacePreview, CastChecked<UAnimGraphNode_Base>(GraphNode)) .OnGetBlendSpaceSampleName(FOnGetBlendSpaceSampleName::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](int32 InSampleIndex) -> FName { if(WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); return BlendSpaceNode->GetGraphs()[InSampleIndex]->GetFName(); } return NAME_None; })) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ SAnimationGraphNode::CreateNodeTagWidget(BlendSpaceNode, MakeAttributeLambda(UseLowDetailNode)) ]
```

<a id="sym-1001374"></a>

## SGraphNodeBlendSpaceGraph::CreateNodeBody::__anon9af6a6370202

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 194 · function

```
SGraphNodeBlendSpaceGraph::CreateNodeBody::__anon9af6a6370202()
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [this]
195 Возвращает GetCurrentLOD() <= EGraphRenderingLOD::LowDetail
```

<a id="sym-1001375"></a>

## SGraphNodeBlendSpaceGraph::CreateNodeBody::__anon9af6a6370302

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.cpp, строка 224 · function

```
FName SGraphNodeBlendSpaceGraph::CreateNodeBody::__anon9af6a6370302(int32 InSampleIndex)
```

Лямбда AST · строки 224–232

```
223 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
225 Если (WeakBlendSpaceNode.Get())
227   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
228   Возвращает BlendSpaceNode->GetGraphs()[InSampleIndex]->GetFName()
231 Возвращает NAME_None
```

<a id="sym-1001376"></a>

## SGraphNodeBlendSpaceGraph::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.h, строка 20 · function

```
SGraphNodeBlendSpaceGraph::SLATE_BEGIN_ARGS(SGraphNodeBlendSpaceGraph)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1001377"></a>

## SGraphNodeBlendSpaceGraph::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.h, строка 21 · prototype

```
SGraphNodeBlendSpaceGraph::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001378"></a>

## SGraphNodeBlendSpaceGraph::GetInnerGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.h, строка 27 · prototype

```
UEdGraph * SGraphNodeBlendSpaceGraph::GetInnerGraph() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001369)

Комментарий исходника

```
SGraphNodeK2Composite interface
```

<a id="sym-1001379"></a>

## SGraphNodeBlendSpaceGraph::GetOverlayWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.h, строка 28 · prototype

```
TArray<FOverlayWidgetInfo> SGraphNodeBlendSpaceGraph::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001370)

<a id="sym-1001380"></a>

## SGraphNodeBlendSpaceGraph::CreateNodeBody

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.h, строка 29 · prototype

```
TSharedRef<SWidget> SGraphNodeBlendSpaceGraph::CreateNodeBody()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001373)

<a id="sym-1001381"></a>

## SGraphNodeBlendSpaceGraph::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpaceGraph.h, строка 32 · prototype

```
TSharedPtr<SToolTip> SGraphNodeBlendSpaceGraph::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001371)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001382"></a>

## SGraphNodeBlendSpacePlayer::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.cpp, строка 32 · function

```
void SGraphNodeBlendSpacePlayer::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

AST · строки 32–49

```
34 Записывает в this->GraphNode значение InNode
36 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
38 Вызывает this->UpdateGraphNode()
40 Записывает в CachedSyncGroupName значение NAME_None
42 Вызывает SAnimationGraphNode::Construct(SAnimationGraphNode::FArguments(), InNode)
44 Вызывает RegisterActiveTimer(1.0f / 60.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { UpdateGraphSyncLabel(); return EActiveTimerReturnType::Continue; }))
```

<a id="sym-1001383"></a>

## SGraphNodeBlendSpacePlayer::Construct::__anon15bdc5720102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.cpp, строка 45 · function

```
SGraphNodeBlendSpacePlayer::Construct::__anon15bdc5720102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [this]
46 Вызывает UpdateGraphSyncLabel()
47 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1001384"></a>

## SGraphNodeBlendSpacePlayer::CreateBelowPinControls

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.cpp, строка 51 · function

```
void SGraphNodeBlendSpacePlayer::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 51–73

```
53 Вызывает SAnimationGraphNode::CreateBelowPinControls(MainBox)
56 Операция — MainBox->InsertSlot(FMath::Max(0, MainBox->NumSlots() - DebugGridSlotReverseIndex)) .AutoHeight() .VAlign(VAlign_Fill) .Padding(0.0f) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SGraphNodeBlendSpacePlayer::UseLowDetailNodeTitles) .LowDetail() [ SNew(SSpacer) .Size(FVector2D(100.0f, 100.f)) ] .HighDetail() [ SNew(SBlendSpacePreview, CastChecked<UAnimGraphNode_Base>(GraphNode)) ] ]
```

<a id="sym-1001385"></a>

## SGraphNodeBlendSpacePlayer::UpdateGraphSyncLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.cpp, строка 75 · function

```
void SGraphNodeBlendSpacePlayer::UpdateGraphSyncLabel()
```

AST · строки 75–109

```
77 Если (UAnimGraphNode_BlendSpacePlayer* VisualBlendSpacePlayer = Cast<UAnimGraphNode_BlendSpacePlayer>(GraphNode))
79   Объявляет — FName CurrentSyncGroupName = NAME_None;
81   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode)))
83     Если (UAnimBlueprintGeneratedClass* GeneratedClass = AnimBlueprint->GetAnimBlueprintGeneratedClass())
85       Если (UObject* ActiveObject = AnimBlueprint->GetObjectBeingDebugged())
87         Если (VisualBlendSpacePlayer->Node.GetGroupMethod() == EAnimSyncMethod::Graph)
89           Объявляет — int32 NodeIndex = GeneratedClass->GetNodeIndexFromGuid(VisualBlendSpacePlayer->NodeGuid);
90           Если (NodeIndex != INDEX_NONE)
92             Если (const FName* SyncGroupNamePtr = GeneratedClass->GetAnimBlueprintDebugData().NodeSyncsThisFrame.Find(NodeIndex))
94               Записывает в CurrentSyncGroupName значение *SyncGroupNamePtr
102   Если (CachedSyncGroupName != CurrentSyncGroupName)
105     Вызывает VisualBlendSpacePlayer->OnNodeTitleChangedEvent().Broadcast()
106     Записывает в CachedSyncGroupName значение CurrentSyncGroupName
```

<a id="sym-1001386"></a>

## SGraphNodeBlendSpacePlayer::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.h, строка 17 · function

```
SGraphNodeBlendSpacePlayer::SLATE_BEGIN_ARGS(SGraphNodeBlendSpacePlayer)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1001387"></a>

## SGraphNodeBlendSpacePlayer::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.h, строка 18 · prototype

```
SGraphNodeBlendSpacePlayer::SLATE_END_ARGS() const
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001388"></a>

## SGraphNodeBlendSpacePlayer::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.h, строка 23 · prototype

```
void SGraphNodeBlendSpacePlayer::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001382)

<a id="sym-1001389"></a>

## SGraphNodeBlendSpacePlayer::CreateBelowPinControls

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.h, строка 26 · prototype

```
void SGraphNodeBlendSpacePlayer::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001384)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001390"></a>

## SGraphNodeBlendSpacePlayer::UpdateGraphSyncLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeBlendSpacePlayer.h, строка 31 · prototype

```
void SGraphNodeBlendSpacePlayer::UpdateGraphSyncLabel()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001385)

Комментарий исходника

```
Invalidates the node's label if we are syncing based on graph context
```

<a id="sym-1001391"></a>

## SGraphNodeLayeredBoneBlend::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLayeredBoneBlend.cpp, строка 21 · function

```
void SGraphNodeLayeredBoneBlend::Construct(const FArguments & InArgs,UAnimGraphNode_LayeredBoneBlend * InNode)
```

AST · строки 21–30

```
23 Записывает в this->GraphNode значение Node = InNode
25 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
27 Вызывает this->UpdateGraphNode()
29 Вызывает SAnimationGraphNode::Construct(SAnimationGraphNode::FArguments(), InNode)
```

<a id="sym-1001392"></a>

## SGraphNodeLayeredBoneBlend::CreateInputSideAddButton

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLayeredBoneBlend.cpp, строка 32 · function

```
void SGraphNodeLayeredBoneBlend::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 32–49

```
34 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("LayeredBoneBlendNode", "LayeredBoneBlendNodeAddPinButton", "Add pin"), NSLOCTEXT("LayeredBoneBlendNode", "LayeredBoneBlendNodeAddPinButton_Tooltip", "Adds a input pose to the node"), false);
39 Объявляет — FMargin AddPinPadding = Settings->GetInputPinPadding();
40 Обновляет AddPinPadding.Top операцией += с 6.0f
42 Операция — InputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-1001393"></a>

## SGraphNodeLayeredBoneBlend::OnAddPin

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLayeredBoneBlend.cpp, строка 51 · function

```
FReply SGraphNodeLayeredBoneBlend::OnAddPin()
```

AST · строки 51–56

```
53 Вызывает Node->AddPinToBlendByFilter()
55 Возвращает FReply::Handled()
```

<a id="sym-1001394"></a>

## SGraphNodeLayeredBoneBlend::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLayeredBoneBlend.h, строка 16 · function

```
SGraphNodeLayeredBoneBlend::SLATE_BEGIN_ARGS(SGraphNodeLayeredBoneBlend)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1001395"></a>

## SGraphNodeLayeredBoneBlend::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLayeredBoneBlend.h, строка 17 · prototype

```
SGraphNodeLayeredBoneBlend::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001396"></a>

## SGraphNodeLayeredBoneBlend::CreateInputSideAddButton

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLayeredBoneBlend.h, строка 23 · prototype

```
void SGraphNodeLayeredBoneBlend::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001392)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001397"></a>

## SGraphNodeLayeredBoneBlend::OnAddPin

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLayeredBoneBlend.h, строка 24 · prototype

```
FReply SGraphNodeLayeredBoneBlend::OnAddPin()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001393)

<a id="sym-1001398"></a>

## SGraphNodeLinkedLayer::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLinkedLayer.cpp, строка 24 · function

```
void SGraphNodeLinkedLayer::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

AST · строки 24–38

```
26 Записывает в this->GraphNode значение InNode
27 Вызывает this->UpdateGraphNode()
29 Записывает в CachedTargetName значение NAME_None
31 Вызывает SAnimationGraphNode::Construct(SAnimationGraphNode::FArguments(), InNode)
33 Вызывает RegisterActiveTimer(1.0f / 10.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { UpdateNodeLabel(); return EActiveTimerReturnType::Continue; }))
```

<a id="sym-1001399"></a>

## SGraphNodeLinkedLayer::Construct::__anoncabfa9280102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLinkedLayer.cpp, строка 34 · function

```
SGraphNodeLinkedLayer::Construct::__anoncabfa9280102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — [this]
35 Вызывает UpdateNodeLabel()
36 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1001400"></a>

## SGraphNodeLinkedLayer::UpdateNodeLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLinkedLayer.cpp, строка 40 · function

```
void SGraphNodeLinkedLayer::UpdateNodeLabel()
```

AST · строки 40–74

```
42 Если (UAnimGraphNode_LinkedAnimGraph* VisualLinkedAnimLayer = Cast<UAnimGraphNode_LinkedAnimGraph>(GraphNode))
44   Объявляет — FName FoundName = NAME_None;
46   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode)))
48     Если (const UAnimInstance* InstanceBeingDebugged = Cast<const UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged()))
50       Объявляет — USkeletalMeshComponent* Component = InstanceBeingDebugged->GetSkelMeshComponent();
51       Если (Component != nullptr)
53         Если (const FAnimNode_LinkedAnimGraph* AnimGraphNode = static_cast<FAnimNode_LinkedAnimGraph*>(VisualLinkedAnimLayer->FindDebugAnimNode(Component)))
55           Если (const UAnimInstance* TargetInstance = AnimGraphNode->GetTargetInstance<UAnimInstance>())
57             Записывает в FoundName значение TargetInstance->GetFName()
59             Если (FoundName != CachedTargetName)
61               Вызывает VisualLinkedAnimLayer->OnNodeTitleChangedEvent().Broadcast()
62               Записывает в CachedTargetName значение FoundName
63               Если (IAssetEditorInstance* EditorInstance = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, false))
65                 Вызывает static_cast<IBlueprintEditor*>(EditorInstance)->RefreshMyBlueprint()
```

<a id="sym-1001401"></a>

## SGraphNodeLinkedLayer::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLinkedLayer.h, строка 14 · function

```
SGraphNodeLinkedLayer::SLATE_BEGIN_ARGS(SGraphNodeLinkedLayer)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1001402"></a>

## SGraphNodeLinkedLayer::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLinkedLayer.h, строка 15 · prototype

```
SGraphNodeLinkedLayer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001403"></a>

## SGraphNodeLinkedLayer::UpdateNodeLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeLinkedLayer.h, строка 20 · prototype

```
void SGraphNodeLinkedLayer::UpdateNodeLabel()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001400)

<a id="sym-1001404"></a>

## SGraphNodeSequencePlayer::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 53 · function

```
void SGraphNodeSequencePlayer::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

AST · строки 53–70

```
55 Записывает в this->GraphNode значение InNode
57 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
59 Вызывает this->UpdateGraphNode()
61 Записывает в CachedSyncGroupName значение NAME_None
63 Вызывает SAnimationGraphNode::Construct(SAnimationGraphNode::FArguments(), InNode)
65 Вызывает RegisterActiveTimer(1.0f / 60.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { UpdateGraphSyncLabel(); return EActiveTimerReturnType::Continue; }))
```

<a id="sym-1001405"></a>

## SGraphNodeSequencePlayer::Construct::__anon6017399a0102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 66 · function

```
SGraphNodeSequencePlayer::Construct::__anon6017399a0102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [this]
67 Вызывает UpdateGraphSyncLabel()
68 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1001406"></a>

## SGraphNodeSequencePlayer::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 72 · function

```
void SGraphNodeSequencePlayer::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 72–118

```
74 Вызывает SGraphNodeK2Base::GetNodeInfoPopups(Context, Popups)
76 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode));
77 Если (AnimBlueprint)
79   Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
80   Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
82   Объявляет — const FLinearColor Color(1.f, 0.5f, 0.25f);
85   Если ((ActiveObject != NULL) && (Class != NULL))
87     Если (Class->GetAnimNodeProperties().Num())
89       Если (int32* NodeIndexPtr = Class->GetAnimBlueprintDebugData().NodePropertyToIndexMap.Find(TWeakObjectPtr<UAnimGraphNode_Base>(Cast<UAnimGraphNode_Base>(GraphNode))))
91         Объявляет — int32 AnimNodeIndex = *NodeIndexPtr;
93         Записывает в AnimNodeIndex значение Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1
95         Объявляет — FString PopupText;
96         Перебор — for(auto & NodeValue : Class->GetAnimBlueprintDebugData().NodeValuesThisFrame)
98           Если (NodeValue.NodeID == AnimNodeIndex && NodeValue.Text.Contains("Asset ="))
100             Если (PopupText.IsEmpty())
102               Записывает в PopupText значение NodeValue.Text
104             Иначе
106               Записывает в PopupText значение FString::Format(TEXT("{0}\n{1}"), {PopupText, NodeValue.Text})
110         Если (!PopupText.IsEmpty())
112           Вызывает Popups.Emplace(nullptr, Color, PopupText)
```

<a id="sym-1001407"></a>

## SGraphNodeSequencePlayer::GetPositionTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 120 · function

```
FText SGraphNodeSequencePlayer::GetPositionTooltip() const
```

AST · строки 120–149

```
122 Объявляет — float Position;
123 Объявляет — float Length;
124 Объявляет — int32 FrameCount;
125 Если (GetSequencePositionInfo(/*out*/ Position, /*out*/ Length, /*out*/ FrameCount))
127   Объявляет — const int32 Minutes = FMath::TruncToInt(Position/60.0f);
128   Объявляет — const int32 Seconds = FMath::TruncToInt(Position) % 60;
129   Объявляет — const int32 Hundredths = FMath::TruncToInt(FMath::Fractional(Position)*100);
131   Объявляет — FString MinuteStr;
132   Если (Minutes > 0)
134     Записывает в MinuteStr значение FString::Printf(TEXT("%dm"), Minutes)
137   Объявляет — const FString SecondStr = FString::Printf(TEXT("%02ds"), Seconds);
139   Объявляет — const FString HundredthsStr = FString::Printf(TEXT(".%02d"), Hundredths);
141   Объявляет — const int32 CurrentFrame = FMath::TruncToInt((Position / Length) * FrameCount);
143   Объявляет — const FString FramesStr = FString::Printf(TEXT("Frame %d"), CurrentFrame);
145   Возвращает FText::FromString(FString::Printf(TEXT("%s (%s%s%s)"), *FramesStr, *MinuteStr, *SecondStr, *HundredthsStr))
148 Возвращает NSLOCTEXT("SGraphNodeSequencePlayer", "PositionToolTip_Default", "Position")
```

<a id="sym-1001408"></a>

## SGraphNodeSequencePlayer::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 151 · function

```
void SGraphNodeSequencePlayer::UpdateGraphNode()
```

Передаёт управление SGraphNode::UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-1001409"></a>

## SGraphNodeSequencePlayer::CreateBelowPinControls

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 156 · function

```
void SGraphNodeSequencePlayer::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 156–191

```
158 Вызывает SAnimationGraphNode::CreateBelowPinControls(MainBox)
160 Объявляет — auto UseLowDetailNode = [this]() { return GetCurrentLOD() <= EGraphRenderingLOD::LowDetail; };
166 Операция — MainBox->InsertSlot(FMath::Max(0, MainBox->NumSlots() - DebugSliderSlotReverseIndex)) .AutoHeight() .VAlign( VAlign_Fill ) .Padding(FMargin(4.0f, 0.0f)) [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot_Lambda(UseLowDetailNode) .LowDetail() [ SNew(SSpacer) .Size(FVector2D(16.0f, 16.f)) ] .HighDetail() [ SNew(SSlider) .Style(&FAppStyle::Get().GetWidgetStyle<FSliderStyle>("AnimBlueprint.AssetPlayerSlider")) .ToolTipText(this, &SGraphNodeSequencePlayer::GetPositionTooltip) .Visibility(this, &SGraphNodeSequencePlayer::GetSliderVisibility) .Value(this, &SGraphNodeSequencePlayer::GetSequencePositionRatio) .OnValueChanged(this, &SGraphNodeSequencePlayer::SetSequencePositionRatio) .Locked(false) .SliderHandleColor(FStyleColors::White) .SliderBarColor(FStyleColors::Foreground) ] ]
```

<a id="sym-1001410"></a>

## SGraphNodeSequencePlayer::CreateBelowPinControls::__anon6017399a0202

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 161 · function

```
SGraphNodeSequencePlayer::CreateBelowPinControls::__anon6017399a0202()
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this]
162 Возвращает GetCurrentLOD() <= EGraphRenderingLOD::LowDetail
```

<a id="sym-1001411"></a>

## SGraphNodeSequencePlayer::GetSequencePlayer

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 193 · function

```
FAnimNode_SequencePlayer * SGraphNodeSequencePlayer::GetSequencePlayer() const
```

AST · строки 193–209

```
195 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode))
197   Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
199     Если (UAnimGraphNode_SequencePlayer* VisualSequencePlayer = Cast<UAnimGraphNode_SequencePlayer>(GraphNode))
201       Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>((UObject*)ActiveObject->GetClass()))
203         Возвращает Class->GetPropertyInstance<FAnimNode_SequencePlayer>(ActiveObject, VisualSequencePlayer)
208 Возвращает NULL
```

<a id="sym-1001412"></a>

## SGraphNodeSequencePlayer::GetSliderVisibility

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 211 · function

```
EVisibility SGraphNodeSequencePlayer::GetSliderVisibility() const
```

AST · строки 211–225

```
213 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode))
215   Если (FProperty* Property = FKismetDebugUtilities::FindClassPropertyForNode(Blueprint, GraphNode))
217     Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
219       Возвращает EVisibility::Visible
224 Возвращает EVisibility::Collapsed
```

<a id="sym-1001413"></a>

## SGraphNodeSequencePlayer::GetSequencePositionInfo

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 227 · function

```
bool SGraphNodeSequencePlayer::GetSequencePositionInfo(float & Out_Position,float & Out_Length,int32 & Out_FrameCount) const
```

AST · строки 227–261

```
229 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode))
231   Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
233     Если (UAnimGraphNode_SequencePlayer* VisualSequencePlayer = Cast<UAnimGraphNode_SequencePlayer>(GraphNode))
235       Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>((UObject*)ActiveObject->GetClass()))
237         Если (int32* NodeIndexPtr = Class->GetAnimBlueprintDebugData().NodePropertyToIndexMap.Find(TWeakObjectPtr<UAnimGraphNode_Base>(Cast<UAnimGraphNode_Base>(GraphNode))))
239           Объявляет — int32 AnimNodeIndex = *NodeIndexPtr;
241           Записывает в AnimNodeIndex значение Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1
243           Если (FAnimBlueprintDebugData::FSequencePlayerRecord* DebugInfo = Class->GetAnimBlueprintDebugData().SequencePlayerRecordsThisFrame.FindByPredicate([AnimNodeIndex](const FAnimBlueprintDebugData::FSequencePlayerRecord& InRecord){ return InRecord.NodeID == AnimNodeIndex; }))
245             Записывает в Out_Position значение DebugInfo->Position
246             Записывает в Out_Length значение DebugInfo->Length
247             Записывает в Out_FrameCount значение DebugInfo->FrameCount
249             Возвращает true
257 Записывает в Out_Position значение 0.0f
258 Записывает в Out_Length значение 0.0f
259 Записывает в Out_FrameCount значение 0
260 Возвращает false
```

<a id="sym-1001414"></a>

## SGraphNodeSequencePlayer::GetSequencePositionInfo::__anon6017399a0302

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 243 · function

```
SGraphNodeSequencePlayer::GetSequencePositionInfo::__anon6017399a0302(const FAnimBlueprintDebugData::FSequencePlayerRecord& InRecord)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [AnimNodeIndex]
243 Возвращает InRecord.NodeID == AnimNodeIndex
```

<a id="sym-1001415"></a>

## SGraphNodeSequencePlayer::GetSequencePositionRatio

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 263 · function

```
float SGraphNodeSequencePlayer::GetSequencePositionRatio() const
```

AST · строки 263–273

```
265 Объявляет — float Position;
266 Объявляет — float Length;
267 Объявляет — int32 FrameCount;
268 Если (GetSequencePositionInfo(/*out*/ Position, /*out*/ Length, /*out*/ FrameCount))
270   Возвращает Position / Length
272 Возвращает 0.0f
```

<a id="sym-1001416"></a>

## SGraphNodeSequencePlayer::SetSequencePositionRatio

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 275 · function

```
void SGraphNodeSequencePlayer::SetSequencePositionRatio(float NewRatio)
```

AST · строки 275–286

```
277 Если (FAnimNode_SequencePlayer* SequencePlayer = GetSequencePlayer())
279   Объявляет — UAnimSequenceBase* Sequence = SequencePlayer->GetSequence();
280   Если (Sequence != NULL)
282     Объявляет — const float NewTime = NewRatio * Sequence->GetPlayLength();
283     Вызывает SequencePlayer->SetAccumulatedTime(NewTime)
```

<a id="sym-1001417"></a>

## SGraphNodeSequencePlayer::UpdateGraphSyncLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.cpp, строка 288 · function

```
void SGraphNodeSequencePlayer::UpdateGraphSyncLabel()
```

AST · строки 288–322

```
290 Если (UAnimGraphNode_SequencePlayer* VisualSequencePlayer = Cast<UAnimGraphNode_SequencePlayer>(GraphNode))
292   Объявляет — FName CurrentSyncGroupName = NAME_None;
294   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode)))
296     Если (UAnimBlueprintGeneratedClass* GeneratedClass = AnimBlueprint->GetAnimBlueprintGeneratedClass())
298       Если (UObject* ActiveObject = AnimBlueprint->GetObjectBeingDebugged())
300         Если (VisualSequencePlayer->Node.GetGroupMethod() == EAnimSyncMethod::Graph)
302           Объявляет — int32 NodeIndex = GeneratedClass->GetNodeIndexFromGuid(VisualSequencePlayer->NodeGuid);
303           Если (NodeIndex != INDEX_NONE)
305             Если (const FName* SyncGroupNamePtr = GeneratedClass->GetAnimBlueprintDebugData().NodeSyncsThisFrame.Find(NodeIndex))
307               Записывает в CurrentSyncGroupName значение *SyncGroupNamePtr
315   Если (CachedSyncGroupName != CurrentSyncGroupName)
318     Вызывает VisualSequencePlayer->OnNodeTitleChangedEvent().Broadcast()
319     Записывает в CachedSyncGroupName значение CurrentSyncGroupName
```

<a id="sym-1001418"></a>

## SGraphNodeSequencePlayer::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 22 · function

```
SGraphNodeSequencePlayer::SLATE_BEGIN_ARGS(SGraphNodeSequencePlayer)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1001419"></a>

## SGraphNodeSequencePlayer::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 23 · prototype

```
SGraphNodeSequencePlayer::SLATE_END_ARGS() const
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001420"></a>

## SGraphNodeSequencePlayer::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 28 · prototype

```
void SGraphNodeSequencePlayer::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001404)

<a id="sym-1001421"></a>

## SGraphNodeSequencePlayer::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 31 · prototype

```
void SGraphNodeSequencePlayer::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001406)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1001422"></a>

## SGraphNodeSequencePlayer::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 35 · prototype

```
void SGraphNodeSequencePlayer::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001408)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001423"></a>

## SGraphNodeSequencePlayer::CreateBelowPinControls

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 36 · prototype

```
void SGraphNodeSequencePlayer::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001409)

<a id="sym-1001424"></a>

## SGraphNodeSequencePlayer::GetSequencePlayer

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 41 · prototype

```
struct:FAnimNode_SequencePlayer * SGraphNodeSequencePlayer::GetSequencePlayer() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001411)

Комментарий исходника

```
Get the sequence player associated with this graph node
```

<a id="sym-1001425"></a>

## SGraphNodeSequencePlayer::GetSliderVisibility

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 42 · prototype

```
EVisibility SGraphNodeSequencePlayer::GetSliderVisibility() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001412)

<a id="sym-1001426"></a>

## SGraphNodeSequencePlayer::GetSequencePositionRatio

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 43 · prototype

```
float SGraphNodeSequencePlayer::GetSequencePositionRatio() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001415)

<a id="sym-1001427"></a>

## SGraphNodeSequencePlayer::SetSequencePositionRatio

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 44 · prototype

```
void SGraphNodeSequencePlayer::SetSequencePositionRatio(float NewRatio)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001416)

<a id="sym-1001428"></a>

## SGraphNodeSequencePlayer::GetPositionTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 46 · prototype

```
FText SGraphNodeSequencePlayer::GetPositionTooltip() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001407)

<a id="sym-1001429"></a>

## SGraphNodeSequencePlayer::GetSequencePositionInfo

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 48 · prototype

```
bool SGraphNodeSequencePlayer::GetSequencePositionInfo(float & Out_Position,float & Out_Length,int32 & FrameCount) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001413)

<a id="sym-1001430"></a>

## SGraphNodeSequencePlayer::UpdateGraphSyncLabel

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeSequencePlayer.h, строка 51 · prototype

```
void SGraphNodeSequencePlayer::UpdateGraphSyncLabel()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001417)

Комментарий исходника

```
Invalidates the node's label if we are syncing based on graph context
```

<a id="sym-1001431"></a>

## SGraphNodeStateMachineInstance::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.cpp, строка 23 · function

```
void SGraphNodeStateMachineInstance::Construct(const FArguments & InArgs,UAnimGraphNode_StateMachineBase * InNode)
```

AST · строки 23–32

```
25 Записывает в GraphNode значение InNode
27 Вызывает SetCursor(EMouseCursor::CardinalCross)
29 Записывает в PoseWatchWidget значение SNew(SPoseWatchOverlay, InNode)
31 Вызывает UpdateGraphNode()
```

<a id="sym-1001432"></a>

## SGraphNodeStateMachineInstance::GetInnerGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.cpp, строка 34 · function

```
UEdGraph * SGraphNodeStateMachineInstance::GetInnerGraph() const
```

AST · строки 34–39

```
36 Объявляет — UAnimGraphNode_StateMachineBase* StateMachineInstance = CastChecked<UAnimGraphNode_StateMachineBase>(GraphNode);
38 Возвращает StateMachineInstance->EditorStateMachineGraph
```

<a id="sym-1001433"></a>

## SGraphNodeStateMachineInstance::GetOverlayWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.cpp, строка 41 · function

```
TArray<FOverlayWidgetInfo> SGraphNodeStateMachineInstance::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 41–57

```
43 Объявляет — TArray<FOverlayWidgetInfo> Widgets;
45 Если (UAnimGraphNode_Base* AnimNode = CastChecked<UAnimGraphNode_Base>(GraphNode, ECastCheckedType::NullAllowed))
47   Если (PoseWatchWidget->IsPoseWatchValid())
49     Объявляет — FOverlayWidgetInfo Info;
50     Записывает в Info.OverlayOffset значение PoseWatchWidget->GetOverlayOffset()
51     Записывает в Info.Widget значение PoseWatchWidget
52     Вызывает Widgets.Add(Info)
56 Возвращает Widgets
```

<a id="sym-1001434"></a>

## SGraphNodeStateMachineInstance::CreateNodeBody

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.cpp, строка 59 · function

```
TSharedRef<SWidget> SGraphNodeStateMachineInstance::CreateNodeBody()
```

AST · строки 59–83

```
61 Объявляет — TSharedRef<SWidget> NodeBody = SGraphNodeK2Composite::CreateNodeBody();
63 Объявляет — UAnimGraphNode_StateMachineBase* StateMachineNode = CastChecked<UAnimGraphNode_StateMachineBase>(GraphNode);
65 Объявляет — auto UseLowDetailNode = [this]() { return GetCurrentLOD() <= EGraphRenderingLOD::LowDetail; };
70 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ NodeBody ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(4.0f, 2.0f, 4.0f, 2.0f) [ SAnimationGraphNode::CreateNodeTagWidget(StateMachineNode, MakeAttributeLambda(UseLowDetailNode)) ]
```

<a id="sym-1001435"></a>

## SGraphNodeStateMachineInstance::CreateNodeBody::__anon3616595f0102

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.cpp, строка 66 · function

```
SGraphNodeStateMachineInstance::CreateNodeBody::__anon3616595f0102()
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [this]
67 Возвращает GetCurrentLOD() <= EGraphRenderingLOD::LowDetail
```

<a id="sym-1001436"></a>

## SGraphNodeStateMachineInstance::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.h, строка 18 · function

```
SGraphNodeStateMachineInstance::SLATE_BEGIN_ARGS(SGraphNodeStateMachineInstance)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1001437"></a>

## SGraphNodeStateMachineInstance::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.h, строка 19 · prototype

```
SGraphNodeStateMachineInstance::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001438"></a>

## SGraphNodeStateMachineInstance::GetInnerGraph

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.h, строка 25 · prototype

```
UEdGraph * SGraphNodeStateMachineInstance::GetInnerGraph() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001432)

Комментарий исходника

```
SGraphNodeK2Composite interface
```

<a id="sym-1001439"></a>

## SGraphNodeStateMachineInstance::GetOverlayWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.h, строка 26 · prototype

```
TArray<FOverlayWidgetInfo> SGraphNodeStateMachineInstance::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001433)

<a id="sym-1001440"></a>

## SGraphNodeStateMachineInstance::CreateNodeBody

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SGraphNodeStateMachineInstance.h, строка 27 · prototype

```
TSharedRef<SWidget> SGraphNodeStateMachineInstance::CreateNodeBody()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001434)

<a id="sym-1001441"></a>

## SPoseWatchOverlay::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.cpp, строка 22 · function

```
void SPoseWatchOverlay::Construct(const FArguments & InArgs,UEdGraphNode * InNode)
```

AST · строки 22–42

```
24 Записывает в IconVisible значение FAppStyle::GetBrush("Level.VisibleIcon16x")
25 Записывает в IconNotVisible значение FAppStyle::GetBrush("Level.NotVisibleIcon16x")
27 Записывает в GraphNode значение InNode
29 Записывает в PoseWatch значение AnimationEditorUtils::FindPoseWatchForNode(InNode)
30 Вызывает AnimationEditorUtils::OnPoseWatchesChanged().AddSP(this, &SPoseWatchOverlay::HandlePoseWatchesChanged)
32 Операция — ChildSlot [ SNew(SButton) .ToolTipText(LOCTEXT("TogglePoseWatchVisibility", "Click to toggle visibility")) .OnClicked(this, &SPoseWatchOverlay::TogglePoseWatchVisibility) .ButtonColorAndOpacity(this, &SPoseWatchOverlay::GetPoseViewColor) [ SNew(SImage).Image(this, &SPoseWatchOverlay::GetPoseViewIcon) ] ]
```

<a id="sym-1001442"></a>

## SPoseWatchOverlay::HandlePoseWatchesChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.cpp, строка 44 · function

```
void SPoseWatchOverlay::HandlePoseWatchesChanged(UAnimBlueprint * InAnimBlueprint,UEdGraphNode * InNode)
```

AST · строки 44–47

```
46 Записывает в PoseWatch значение AnimationEditorUtils::FindPoseWatchForNode(GraphNode.Get())
```

<a id="sym-1001443"></a>

## SPoseWatchOverlay::GetPoseViewColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.cpp, строка 49 · function

```
FSlateColor SPoseWatchOverlay::GetPoseViewColor() const
```

AST · строки 49–66

```
51 Объявляет — static constexpr float AlphaTemporary = 0.5f;
52 Объявляет — static constexpr float AlphaPermanent = 0.9f;
54 Объявляет — UPoseWatch* CurPoseWatch = PoseWatch.Get();
55 Если (CurPoseWatch)
57   Объявляет — TObjectPtr<UPoseWatchPoseElement> PoseElement = CurPoseWatch->GetFirstElementOfType<UPoseWatchPoseElement>();
58   Если (PoseElement)
60     Объявляет — FLinearColor OutColor = PoseElement->GetColor();
61     Записывает в OutColor.A значение CurPoseWatch->GetShouldDeleteOnDeselect() ? AlphaTemporary : AlphaPermanent
62     Возвращает FSlateColor(OutColor)
65 Возвращает FSlateColor(FColor::Black)
```

<a id="sym-1001444"></a>

## SPoseWatchOverlay::GetPoseViewIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.cpp, строка 68 · function

```
const FSlateBrush * SPoseWatchOverlay::GetPoseViewIcon() const
```

AST · строки 68–71

```
70 Возвращает (PoseWatch.IsValid() && PoseWatch->GetIsVisible()) ? IconVisible : IconNotVisible
```

<a id="sym-1001445"></a>

## SPoseWatchOverlay::TogglePoseWatchVisibility

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.cpp, строка 73 · function

```
FReply SPoseWatchOverlay::TogglePoseWatchVisibility()
```

AST · строки 73–81

```
75 Если (PoseWatch.IsValid())
77   Вызывает PoseWatch->ToggleIsVisible()
78   Возвращает FReply::Handled()
80 Возвращает FReply::Unhandled()
```

<a id="sym-1001446"></a>

## SPoseWatchOverlay::GetOverlayOffset

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.cpp, строка 83 · function

```
FVector2D SPoseWatchOverlay::GetOverlayOffset() const
```

AST · строки 83–86

```
85 Возвращает FVector2D(0 - (IconVisible->ImageSize.X * 0.5f), -(IconVisible->ImageSize.Y * 0.5f))
```

<a id="sym-1001447"></a>

## SPoseWatchOverlay::IsPoseWatchValid

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.cpp, строка 88 · function

```
bool SPoseWatchOverlay::IsPoseWatchValid() const
```

Возвращает результат PoseWatch.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает PoseWatch.IsValid()
```

<a id="sym-1001448"></a>

## SPoseWatchOverlay::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 20 · function

```
SPoseWatchOverlay::SLATE_BEGIN_ARGS(SPoseWatchOverlay)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1001449"></a>

## SPoseWatchOverlay::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 21 · prototype

```
SPoseWatchOverlay::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001450"></a>

## SPoseWatchOverlay::GetOverlayOffset

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 24 · prototype

```
FVector2D SPoseWatchOverlay::GetOverlayOffset() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001446)

<a id="sym-1001451"></a>

## SPoseWatchOverlay::IsPoseWatchValid

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 25 · prototype

```
bool SPoseWatchOverlay::IsPoseWatchValid() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001447)

<a id="sym-1001452"></a>

## SPoseWatchOverlay::HandlePoseWatchesChanged

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 28 · prototype

```
void SPoseWatchOverlay::HandlePoseWatchesChanged(UAnimBlueprint * InAnimBlueprint,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001442)

<a id="sym-1001453"></a>

## SPoseWatchOverlay::GetPoseViewColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 30 · prototype

```
FSlateColor SPoseWatchOverlay::GetPoseViewColor() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001443)

<a id="sym-1001454"></a>

## SPoseWatchOverlay::GetPoseViewIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 31 · prototype

```
const FSlateBrush * SPoseWatchOverlay::GetPoseViewIcon() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001444)

<a id="sym-1001455"></a>

## SPoseWatchOverlay::TogglePoseWatchVisibility

Source/Editor/AnimationBlueprintEditor/Private/AnimationNodes/SPoseWatchOverlay.h, строка 32 · prototype

```
FReply SPoseWatchOverlay::TogglePoseWatchVisibility()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001445)

<a id="sym-1001456"></a>

## SGraphPinPose::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 46 · function

```
void SGraphPinPose::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 46–56

```
48 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
50 Записывает в CachedImg_Pin_ConnectedHovered значение FAppStyle::GetBrush(TEXT("Graph.PosePin.ConnectedHovered"))
51 Записывает в CachedImg_Pin_Connected значение FAppStyle::GetBrush(TEXT("Graph.PosePin.Connected"))
52 Записывает в CachedImg_Pin_DisconnectedHovered значение FAppStyle::GetBrush(TEXT("Graph.PosePin.DisconnectedHovered"))
53 Записывает в CachedImg_Pin_Disconnected значение FAppStyle::GetBrush(TEXT("Graph.PosePin.Disconnected"))
55 Вызывает ReconfigureWidgetForAttributes()
```

<a id="sym-1001457"></a>

## SGraphPinPose::GetPinIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 58 · function

```
const FSlateBrush * SGraphPinPose::GetPinIcon() const
```

AST · строки 58–72

```
60 Объявляет — const FSlateBrush* Brush = NULL;
62 Если (IsConnected())
64   Записывает в Brush значение IsHovered() ? CachedImg_Pin_ConnectedHovered : CachedImg_Pin_Connected
66 Иначе
68   Записывает в Brush значение IsHovered() ? CachedImg_Pin_DisconnectedHovered : CachedImg_Pin_Disconnected
71 Возвращает Brush
```

<a id="sym-1001458"></a>

## SAttributeIndicator::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 90 · function

```
SAttributeIndicator::SLATE_BEGIN_ARGS(SAttributeIndicator)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1001459"></a>

## SAttributeIndicator::SLATE_ARGUMENT

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 92 · function

```
SAttributeIndicator::SLATE_ARGUMENT(FName,Attribute)
```

Границы Ctags · строки 92–114

```
98 Записывает в AnimBlueprint значение InAnimBlueprint
99 Записывает в AttributeDesc значение InAttributeDesc
100 Записывает в Pin значение InPin
101 Записывает в Usage значение InUsage
102 Записывает в AnimGraphNode значение InAnimGraphNode
103 Записывает в ActiveColor значение AttributeDesc->Color.GetSpecifiedColor()
104 Записывает в Color значение ActiveColor
105 Записывает в Value значение 0.0f
107 Операция — ChildSlot [ SNew(SImage) .Visibility_Lambda([this](){ return Value == 0.0f ? EVisibility::Hidden : EVisibility::Visible; }) .Image(&AttributeDesc->Icon) .ColorAndOpacity_Lambda([this](){ return Color; }) ]
```

<a id="sym-1001460"></a>

## SAttributeIndicator::SLATE_ARGUMENT::__anon99966d6d0102

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 110 · function

```
SAttributeIndicator::SLATE_ARGUMENT::__anon99966d6d0102()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [this]
110 Возвращает Value == 0.0f ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1001461"></a>

## SAttributeIndicator::SLATE_ARGUMENT::__anon99966d6d0202

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 112 · function

```
SAttributeIndicator::SLATE_ARGUMENT::__anon99966d6d0202()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Возвращает Color
```

<a id="sym-1001462"></a>

## SAttributeIndicator::Tick

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 116 · function

```
void SAttributeIndicator::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 116–150

```
118 Объявляет — bool bActive = false;
120 Если ((Usage == EAttributeUsage::Used || AttributeDesc->Blend == EAnimGraphAttributeBlend::Blendable) && AnimBlueprint && AnimBlueprint->GetObjectBeingDebugged() != nullptr)
122   Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintClass = (UAnimBlueprintGeneratedClass*)(*(AnimBlueprint->GeneratedClass));
123   Объявляет — int32 SourceNodeId = AnimBlueprintClass->GetNodeIndexFromGuid(AnimGraphNode->NodeGuid);
124   Если (SourceNodeId != INDEX_NONE)
126     Объявляет — const TArray<FAnimBlueprintDebugData::FAttributeRecord>* LinkAttributes;
127     Если (Pin->Direction == EGPD_Input)
129       Записывает в LinkAttributes значение AnimBlueprintClass->GetAnimBlueprintDebugData().NodeInputAttributesThisFrame.Find(SourceNodeId)
131     Иначе
133       Записывает в LinkAttributes значение AnimBlueprintClass->GetAnimBlueprintDebugData().NodeOutputAttributesThisFrame.Find(SourceNodeId)
136     Записывает в bActive значение LinkAttributes && LinkAttributes->ContainsByPredicate([this](const FAnimBlueprintDebugData::FAttributeRecord& InRecord){ return InRecord.Attribute == AttributeDesc->Name; })
140 Если (bActive)
142   Записывает в Value значение 1.0f
144 Иначе
146   Записывает в Value значение FMath::FInterpTo(Value, 0.0f, InDeltaTime, 4.0f)
149 Записывает в Color значение FMath::Lerp(FLinearColor::Transparent, ActiveColor, Value)
```

<a id="sym-1001463"></a>

## SAttributeIndicator::Tick::__anon99966d6d0302

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 136 · function

```
SAttributeIndicator::Tick::__anon99966d6d0302(const FAnimBlueprintDebugData::FAttributeRecord& InRecord)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Возвращает InRecord.Attribute == AttributeDesc->Name
```

<a id="sym-1001464"></a>

## SGraphPinPose::ReconfigureWidgetForAttributes

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 162 · function

```
void SGraphPinPose::ReconfigureWidgetForAttributes()
```

AST · строки 162–285

```
164 Вызывает AttributeInfos.Empty()
166 Если (UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(GraphPinObj->GetOwningNode()))
168   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(AnimGraphNode)))
171     Объявляет — auto AddAttributes = [this, AnimBlueprint, AnimGraphNode](TArrayView<const FName> InUsedAttributes, TArrayView<const FName> InUnusedAttributes, TArrayView<const FName> InPassThroughAttributes) { auto AddAttribute = [this, AnimBlueprint, AnimGraphNode](FName InAttribute, EAttributeUsage InUsage) { const FAnimGraphAttributeDesc* AttributeDesc = GetDefault<UAnimGraphAttributes>()->FindAttributeDesc(InAttribute); // Early out if we don't want to display this attribute if(AttributeDesc) { if(AttributeDesc->DisplayMode == EAnimGraphAttributesDisplayMode::HideOnPins) { return; } // Only store cached attributes for wires on used pins if(InUsage != EAttributeUsage::Unused) { AttributeInfos.Emplace(InAttribute, AttributeDesc->Color.GetSpecifiedColor(), AttributeDesc->Blend, AttributeDesc->SortOrder); // Skip displaying passthrough attributes on pins if(InUsage != EAttributeUsage::Passthrough && AnimGraphNode->ShouldShowAttributesOnPins()) { const UAnimGraphNode_Base* ProxyGraphNode = AnimGraphNode->GetProxyNodeForAttributes(); GetLabelAndValue()->AddSlot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SAttributeIndicator, AnimBlueprint, AttributeDesc, GraphPinObj, InUsage, ProxyGraphNode) ]; } } } }; for(const FName& Attribute : InUsedAttributes) { AddAttribute(Attribute, EAttributeUsage::Used); } for(const FName& Attribute : InUnusedAttributes) { AddAttribute(Attribute, EAttributeUsage::Unused); } for(const FName& Attribute : InPassThroughAttributes) { AddAttribute(Attribute, EAttributeUsage::Passthrough); } };
221     Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintClass = (UAnimBlueprintGeneratedClass*)(*(AnimBlueprint->GeneratedClass));
223     Объявляет — UAnimGraphNode_Base::FNodeAttributeArray PinAttributes;
224     Выбор ветви — switch(GraphPinObj->Direction)
226       Ветка EGPD_Input
227         Вызывает AnimGraphNode->GetInputLinkAttributes(PinAttributes)
228         Выходит из ближайшего цикла или switch — break;
229       Ветка EGPD_Output
230         Вызывает AnimGraphNode->GetOutputLinkAttributes(PinAttributes)
231         Выходит из ближайшего цикла или switch — break;
234     Объявляет — UAnimGraphNode_Base::FNodeAttributeArray NodeAttributes;
235     Вызывает AnimGraphNode->GetInputLinkAttributes(NodeAttributes)
236     Вызывает AnimGraphNode->GetOutputLinkAttributes(NodeAttributes)
239     Если (GraphPinObj->LinkedTo.Num() == 0 || AnimBlueprintClass == nullptr)
241       Вызывает AddAttributes(TArrayView<const FName>(), PinAttributes, TArrayView<const FName>())
243     Иначе
243       Если (GraphPinObj->LinkedTo.Num() > 0)
245         Объявляет — TArrayView<const FName> CompilerGeneratedAttributes = AnimBlueprintClass->GetAnimBlueprintDebugData().GetNodeAttributes(AnimGraphNode);
246         Объявляет — UAnimGraphNode_Base::FNodeAttributeArray UsedAttributes;
247         Объявляет — UAnimGraphNode_Base::FNodeAttributeArray UnusedAttributes;
248         Если (PinAttributes.Num() > 0)
250           Перебор — for(const FName& Name : PinAttributes)
252             Если (CompilerGeneratedAttributes.Contains(Name))
254               Вызывает UsedAttributes.Add(Name)
256             Иначе
258               Вызывает UnusedAttributes.Add(Name)
263         Объявляет — UAnimGraphNode_Base::FNodeAttributeArray PassthroughAttributes;
264         Перебор — for(const FName& Name : CompilerGeneratedAttributes)
266           Если (!PinAttributes.Contains(Name))
268             Вызывает PassthroughAttributes.Add(Name)
272         Вызывает AddAttributes(UsedAttributes, UnusedAttributes, PassthroughAttributes)
276     Вызывает Algo::Sort(AttributeInfos, [](const FAttributeInfo& InValue0, const FAttributeInfo& InValue1) { return InValue0.SortOrder < InValue1.SortOrder; })
282     Вызывает SetToolTipText(MakeAttributeSP(this, &SGraphPinPose::GetAttributeTooltipText))
```

<a id="sym-1001465"></a>

## SGraphPinPose::ReconfigureWidgetForAttributes::__anon99966d6d0402

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 172 · function

```
SGraphPinPose::ReconfigureWidgetForAttributes::__anon99966d6d0402(TArrayView<const FName> InUsedAttributes, TArrayView<const FName> InUnusedAttributes, TArrayView<const FName> InPassThroughAttributes)
```

Лямбда AST · строки 172–219

```
171 Захват лямбды — [this, AnimBlueprint, AnimGraphNode]
173 Объявляет — auto AddAttribute = [this, AnimBlueprint, AnimGraphNode](FName InAttribute, EAttributeUsage InUsage) { const FAnimGraphAttributeDesc* AttributeDesc = GetDefault<UAnimGraphAttributes>()->FindAttributeDesc(InAttribute); // Early out if we don't want to display this attribute if(AttributeDesc) { if(AttributeDesc->DisplayMode == EAnimGraphAttributesDisplayMode::HideOnPins) { return; } // Only store cached attributes for wires on used pins if(InUsage != EAttributeUsage::Unused) { AttributeInfos.Emplace(InAttribute, AttributeDesc->Color.GetSpecifiedColor(), AttributeDesc->Blend, AttributeDesc->SortOrder); // Skip displaying passthrough attributes on pins if(InUsage != EAttributeUsage::Passthrough && AnimGraphNode->ShouldShowAttributesOnPins()) { const UAnimGraphNode_Base* ProxyGraphNode = AnimGraphNode->GetProxyNodeForAttributes(); GetLabelAndValue()->AddSlot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SAttributeIndicator, AnimBlueprint, AttributeDesc, GraphPinObj, InUsage, ProxyGraphNode) ]; } } } };
205 Перебор — for(const FName& Attribute : InUsedAttributes)
207   Вызывает AddAttribute(Attribute, EAttributeUsage::Used)
210 Перебор — for(const FName& Attribute : InUnusedAttributes)
212   Вызывает AddAttribute(Attribute, EAttributeUsage::Unused)
215 Перебор — for(const FName& Attribute : InPassThroughAttributes)
217   Вызывает AddAttribute(Attribute, EAttributeUsage::Passthrough)
```

<a id="sym-1001466"></a>

## SGraphPinPose::ReconfigureWidgetForAttributes::__anon99966d6d0402::__anon99966d6d0502

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 174 · function

```
SGraphPinPose::ReconfigureWidgetForAttributes::__anon99966d6d0402::__anon99966d6d0502(FName InAttribute, EAttributeUsage InUsage)
```

Лямбда AST · строки 174–203

```
173 Захват лямбды — [this, AnimBlueprint, AnimGraphNode]
175 Объявляет — const FAnimGraphAttributeDesc* AttributeDesc = GetDefault<UAnimGraphAttributes>()->FindAttributeDesc(InAttribute);
178 Если (AttributeDesc)
180   Если (AttributeDesc->DisplayMode == EAnimGraphAttributesDisplayMode::HideOnPins)
182     Завершает вызов без значения
186   Если (InUsage != EAttributeUsage::Unused)
188     Вызывает AttributeInfos.Emplace(InAttribute, AttributeDesc->Color.GetSpecifiedColor(), AttributeDesc->Blend, AttributeDesc->SortOrder)
191     Если (InUsage != EAttributeUsage::Passthrough && AnimGraphNode->ShouldShowAttributesOnPins())
193       Объявляет — const UAnimGraphNode_Base* ProxyGraphNode = AnimGraphNode->GetProxyNodeForAttributes();
195       Операция — GetLabelAndValue()->AddSlot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SAttributeIndicator, AnimBlueprint, AttributeDesc, GraphPinObj, InUsage, ProxyGraphNode) ]
```

<a id="sym-1001467"></a>

## SGraphPinPose::ReconfigureWidgetForAttributes::__anon99966d6d0602

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 277 · function

```
SGraphPinPose::ReconfigureWidgetForAttributes::__anon99966d6d0602(const FAttributeInfo& InValue0, const FAttributeInfo& InValue1)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — []
278 Возвращает InValue0.SortOrder < InValue1.SortOrder
```

<a id="sym-1001468"></a>

## SGraphPinPose::GetAttributeInfo

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 287 · function

```
TArrayView<const SGraphPinPose::FAttributeInfo> SGraphPinPose::GetAttributeInfo() const
```

AST · строки 287–299

```
289 Объявляет — SGraphNode* MyOwnerNode = OwnerNodePtr.Pin().Get();
290 Если (MyOwnerNode && MyOwnerNode->GetOwnerPanel().IsValid())
292   Если (MyOwnerNode->GetOwnerPanel()->GetCurrentLOD() <= EGraphRenderingLOD::LowDetail)
294     Возвращает TArrayView<const FAttributeInfo>()
298 Возвращает AttributeInfos
```

<a id="sym-1001469"></a>

## SGraphPinPose::GetZoomAmount

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 301 · function

```
float SGraphPinPose::GetZoomAmount() const
```

AST · строки 301–310

```
303 Объявляет — SGraphNode* MyOwnerNode = OwnerNodePtr.Pin().Get();
304 Если (MyOwnerNode && MyOwnerNode->GetOwnerPanel().IsValid())
306   Возвращает MyOwnerNode->GetOwnerPanel()->GetZoomAmount()
309 Возвращает 1.0f
```

<a id="sym-1001470"></a>

## SGraphPinPose::GetAttributeTooltipText

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 312 · function

```
FText SGraphPinPose::GetAttributeTooltipText() const
```

AST · строки 312–383

```
314 Если (GraphPinObj)
316   Объявляет — UEdGraphPin* OtherPin = GraphPinObj->LinkedTo.Num() > 0 ? GraphPinObj->LinkedTo[0] : nullptr;
317   Если (OtherPin)
319     Объявляет — UAnimGraphNode_Base* Node1 = Cast<UAnimGraphNode_Base>(GraphPinObj->GetOwningNode());
320     Объявляет — UAnimGraphNode_Base* Node2 = Cast<UAnimGraphNode_Base>(OtherPin->GetOwningNode());
321     Если (Node1 && Node2)
323       Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(Node1)))
325         Если (AnimBlueprint->GetObjectBeingDebugged() != nullptr)
327           Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintClass = (UAnimBlueprintGeneratedClass*)(*(AnimBlueprint->GeneratedClass));
328           Объявляет — int32 SourceNodeId = AnimBlueprintClass->GetNodeIndexFromGuid(Node1->NodeGuid);
329           Объявляет — int32 TargetNodeId = AnimBlueprintClass->GetNodeIndexFromGuid(Node2->NodeGuid);
331           Если (AttributeInfos.Num() > 0)
333             Объявляет — FTextBuilder TextBuilder;
334             Вызывает TextBuilder.AppendLine(SGraphPin::GetTooltipText())
336             Объявляет — bool bAddedAttributeSubtitle = false;
338             Перебор — for(const SGraphPinPose::FAttributeInfo& AttributeInfo : AttributeInfos)
342               Если (SourceNodeId != INDEX_NONE && TargetNodeId != INDEX_NONE)
344                 Объявляет — const TArray<FAnimBlueprintDebugData::FAttributeRecord>* LinkAttributes;
346                 Если (GraphPinObj->Direction == EGPD_Input)
348                   Записывает в LinkAttributes значение AnimBlueprintClass->GetAnimBlueprintDebugData().NodeInputAttributesThisFrame.Find(SourceNodeId)
350                 Иначе
352                   Записывает в LinkAttributes значение AnimBlueprintClass->GetAnimBlueprintDebugData().NodeOutputAttributesThisFrame.Find(SourceNodeId)
355                 Объявляет — const bool bAttributeUsedInLink = LinkAttributes && LinkAttributes->ContainsByPredicate( [&AttributeInfo, TargetNodeId](const FAnimBlueprintDebugData::FAttributeRecord& InRecord) { return InRecord.Attribute == AttributeInfo.Attribute && InRecord.OtherNode == TargetNodeId; });
361                 Если (bAttributeUsedInLink)
363                   Если (!bAddedAttributeSubtitle)
365                     Вызывает TextBuilder.AppendLine(LOCTEXT("AttributesSubtitle", "Attributes:"))
366                     Записывает в bAddedAttributeSubtitle значение true
369                   Вызывает TextBuilder.AppendLine(AttributeInfo.Attribute)
374             Возвращает TextBuilder.ToText()
382 Возвращает SGraphPin::GetTooltipText()
```

<a id="sym-1001471"></a>

## SGraphPinPose::GetAttributeTooltipText::__anon99966d6d0702

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.cpp, строка 357 · function

```
SGraphPinPose::GetAttributeTooltipText::__anon99966d6d0702(const FAnimBlueprintDebugData::FAttributeRecord& InRecord)
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [&AttributeInfo, TargetNodeId]
358 Возвращает InRecord.Attribute == AttributeInfo.Attribute && InRecord.OtherNode == TargetNodeId
```

<a id="sym-1001472"></a>

## SGraphPinPose::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 22 · function

```
SGraphPinPose::SLATE_BEGIN_ARGS(SGraphPinPose)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1001473"></a>

## SGraphPinPose::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 23 · prototype

```
SGraphPinPose::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001474"></a>

## SGraphPinPose::FAttributeInfo::FAttributeInfo

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 30 · function

```
SGraphPinPose::FAttributeInfo::FAttributeInfo(FName InAttribute,const FLinearColor & InColor,EAnimGraphAttributeBlend InBlend,int32 InSortOrder)
```

AST · строки 30–35

```
31 Инициализирует — : Attribute(InAttribute) , Color(InColor) , Blend(InBlend) , SortOrder(InSortOrder)
35 Пустое тело функции.
```

<a id="sym-1001475"></a>

## SGraphPinPose::GetAttributeInfo

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 44 · prototype

```
TArrayView<const FAttributeInfo> SGraphPinPose::GetAttributeInfo() const
```

Комментарий исходника

```
Get the attribute info used to draw connections. This varies based on LOD level.
```

<a id="sym-1001476"></a>

## SGraphPinPose::GetZoomAmount

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 47 · prototype

```
float SGraphPinPose::GetZoomAmount() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001469)

Комментарий исходника

```
Exposes the parent panel's zoom scalar for use when drawing links
```

<a id="sym-1001477"></a>

## SGraphPinPose::ReconfigureWidgetForAttributes

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 50 · prototype

```
void SGraphPinPose::ReconfigureWidgetForAttributes()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001464)

<a id="sym-1001478"></a>

## SGraphPinPose::GetAttributeTooltipText

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 53 · prototype

```
FText SGraphPinPose::GetAttributeTooltipText() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001470)

Комментарий исходника

```
Get tooltip text with attributes included
```

<a id="sym-1001479"></a>

## SGraphPinPose::GetPinIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationPins/SGraphPinPose.h, строка 57 · prototype

```
const FSlateBrush * SGraphPinPose::GetPinIcon() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001457)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1001480"></a>

## SGraphNodeAnimState::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 58 · function

```
void SGraphNodeAnimState::Construct(const FArguments & InArgs,UAnimStateNodeBase * InNode)
```

AST · строки 58–65

```
60 Записывает в this->GraphNode значение InNode
62 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
64 Вызывает this->UpdateGraphNode()
```

<a id="sym-1001481"></a>

## SGraphNodeAnimState::GetStateInfoPopup

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 67 · function

```
void SGraphNodeAnimState::GetStateInfoPopup(TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 67–112

```
69 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode));
70 Если (AnimBlueprint)
72   Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
73   Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
75   Объявляет — FLinearColor CurrentStateColor = GetBorderBackgroundColor().GetSpecifiedColor();
78   Если ((ActiveObject != NULL) && (Class != NULL))
80     Если (Class->GetAnimNodeProperties().Num())
82       Если (FStateMachineDebugData* DebugInfo = Class->GetAnimBlueprintDebugData().StateMachineDebugData.Find(GraphNode->GetGraph()))
84         Если (int32* StateIndexPtr = DebugInfo->NodeToStateIndex.Find(GraphNode))
86           Перебор — for(const FStateMachineStateDebugData& StateData : Class->GetAnimBlueprintDebugData().StateData)
88             Если (StateData.StateMachineIndex == DebugInfo->MachineIndex && StateData.StateIndex == *StateIndexPtr)
90               Если (StateData.Weight > 0.0f)
92                 Объявляет — FText StateText;
93                 Если (StateData.ElapsedTime > 0.0f)
95                   Записывает в StateText значение FText::Format(LOCTEXT("ActiveStateWeightFormat", "{0}\nActive for {1}s"), FText::AsPercent(StateData.Weight), FText::AsNumber(StateData.ElapsedTime))
97                 Иначе
99                   Записывает в StateText значение FText::Format(LOCTEXT("StateWeightFormat", "{0}"), FText::AsPercent(StateData.Weight))
102                 Вызывает Popups.Emplace(nullptr, CurrentStateColor, StateText.ToString())
103                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1001482"></a>

## SGraphNodeAnimState::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 114 · function

```
void SGraphNodeAnimState::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

Передаёт управление GetStateInfoPopup с аргументами Popups. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает GetStateInfoPopup(Popups)
```

<a id="sym-1001483"></a>

## SGraphNodeAnimState::GetBorderBackgroundColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 119 · function

```
FSlateColor SGraphNodeAnimState::GetBorderBackgroundColor() const
```

AST · строки 119–127

```
121 Объявляет — FLinearColor InactiveStateColor(0.08f, 0.08f, 0.08f);
122 Объявляет — FLinearColor ActiveStateColorDim = InactiveStateColor;
123 Объявляет — FLinearColor ActiveStateColorBright = FStyleColors::AccentOrange.GetSpecifiedColor().Desaturate(0.25f);
124 Записывает в ActiveStateColorBright.A значение 1.0f
126 Возвращает GetBorderBackgroundColor_Internal(InactiveStateColor, ActiveStateColorDim, ActiveStateColorBright)
```

<a id="sym-1001484"></a>

## SGraphNodeAnimState::GetBorderBackgroundColor_Internal

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 129 · function

```
FSlateColor SGraphNodeAnimState::GetBorderBackgroundColor_Internal(FLinearColor InactiveStateColor,FLinearColor ActiveStateColorDim,FLinearColor ActiveStateColorBright) const
```

AST · строки 129–160

```
131 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode));
132 Если (AnimBlueprint)
134   Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
135   Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
138   Если ((ActiveObject != NULL) && (Class != NULL))
140     Если (FStateMachineDebugData* DebugInfo = Class->GetAnimBlueprintDebugData().StateMachineDebugData.Find(GraphNode->GetGraph()))
142       Если (int32* StateIndexPtr = DebugInfo->NodeToStateIndex.Find(GraphNode))
144         Перебор — for(const FStateMachineStateDebugData& StateData : Class->GetAnimBlueprintDebugData().StateData)
146           Если (StateData.StateMachineIndex == DebugInfo->MachineIndex && StateData.StateIndex == *StateIndexPtr)
148             Если (StateData.Weight > 0.0f)
150               Возвращает FMath::Lerp<FLinearColor>(ActiveStateColorDim, ActiveStateColorBright, StateData.Weight)
159 Возвращает InactiveStateColor
```

<a id="sym-1001485"></a>

## SGraphNodeAnimState::OnMouseEnter

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 162 · function

```
void SGraphNodeAnimState::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 162–180

```
165 Если (const UAnimStateNodeBase* StateNode = Cast<UAnimStateNodeBase>(GraphNode))
167   Если (const UEdGraphPin* OutputPin = StateNode->GetOutputPin())
169     Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
170     Вызывает check(OwnerPanel.IsValid())
172     Цикл — for (int32 LinkIndex = 0; LinkIndex < OutputPin->LinkedTo.Num(); ++LinkIndex)
174       Вызывает OwnerPanel->AddPinToHoverSet(OutputPin->LinkedTo[LinkIndex])
179 Вызывает SGraphNode::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1001486"></a>

## SGraphNodeAnimState::OnMouseLeave

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 182 · function

```
void SGraphNodeAnimState::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 182–200

```
185 Если (const UAnimStateNodeBase* StateNode = Cast<UAnimStateNodeBase>(GraphNode))
187   Если (const UEdGraphPin* OutputPin = StateNode->GetOutputPin())
189     Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
190     Вызывает check(OwnerPanel.IsValid())
192     Цикл — for (int32 LinkIndex = 0; LinkIndex < OutputPin->LinkedTo.Num(); ++LinkIndex)
194       Вызывает OwnerPanel->RemovePinFromHoverSet(OutputPin->LinkedTo[LinkIndex])
199 Вызывает SGraphNode::OnMouseLeave(MouseEvent)
```

<a id="sym-1001487"></a>

## SGraphNodeAnimState::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 202 · function

```
void SGraphNodeAnimState::UpdateGraphNode()
```

AST · строки 202–352

```
204 Вызывает InputPins.Empty()
205 Вызывает OutputPins.Empty()
208 Вызывает RightNodeBox.Reset()
209 Вызывает LeftNodeBox.Reset()
211 Объявляет — const FSlateBrush* NodeTypeIcon = GetNameIcon();
212 Объявляет — const FSlateBrush* BodyBrush = FAppStyle::GetBrush( "Graph.AnimStateNode.Body" );
213 Объявляет — const FSlateBrush* SpillBrush = FAppStyle::GetBrush( "Graph.AnimStateNode.ColorSpill" );
214 Объявляет — const FSlateBrush* SelectionBrush = FAppStyle::GetBrush( "Graph.AnimStateNode.Selection" );
216 Если (GraphNode->IsA<UAnimStateAliasNode>())
218   Записывает в BodyBrush значение FAppStyle::GetBrush( "Graph.AnimAliasNode.Body" )
219   Записывает в SpillBrush значение FAppStyle::GetBrush( "Graph.AnimAliasNode.ColorSpill" )
220   Записывает в SelectionBrush значение FAppStyle::GetBrush( "Graph.AnimAliasNode.Selection" )
222 Иначе
222   Если (GraphNode->IsA<UAnimStateConduitNode>())
224     Записывает в BodyBrush значение FAppStyle::GetBrush( "Graph.AnimConduitNode.Body" )
225     Записывает в SpillBrush значение FAppStyle::GetBrush( "Graph.AnimConduitNode.ColorSpill" )
226     Записывает в SelectionBrush значение FAppStyle::GetBrush( "Graph.AnimConduitNode.Selection" )
229 Объявляет — FLinearColor TitleShadowColor(0.6f, 0.6f, 0.6f);
230 Объявляет — TSharedPtr<SErrorText> ErrorText;
231 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
234 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
236 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) +SOverlay::Slot() .Padding(2.0f) [ SNew(SBorder) .BorderImage( BodyBrush ) .Padding(0) .BorderBackgroundColor( this, &SGraphNodeAnimState::GetBorderBackgroundColor ) [ SNew(SOverlay) // PIN AREA +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(RightNodeBox, SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) [ SAssignNew(PinOverlay, SOverlay) ] ] // STATE NAME AREA +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(12.0f) [ SNew(SBorder) .BorderImage( SpillBrush ) .BorderBackgroundColor( TitleShadowColor ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 2.0f, 0.0f, 2.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ // POPUP ERROR MESSAGE SAssignNew(ErrorText, SErrorText ) .BackgroundColor( this, &SGraphNodeAnimState::GetErrorColor ) .ToolTipText( this, &SGraphNodeAnimState::GetErrorMsgToolTip ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(7.0f, 4.0f, 2.0f, 4.0f)) [ SNew(SImage) .Image(NodeTypeIcon) .ColorAndOpacity( this, &SGraphNodeAnimState::GetIconColor ) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(MakeAttributeLambda([this]() -> FMargin { return InlineEditableText->IsInEditMode() ? FMargin(0.0f, 0.0f, 0.0f, 0.0f) : FMargin(5.0f, 0.0f, 13.0f, 0.0f); })) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( FAppStyle::Get(), "Graph.AnimStateNode.NodeTitleInlineEditableText" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .OnVerifyTextChanged(this, &SGraphNodeAnimState::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNodeAnimState::OnNameTextCommited) .IsReadOnly( this, &SGraphNodeAnimState::IsNameReadOnly ) .IsSelected(this, &SGraphNodeAnimState::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] ] ] ] +SOverlay::Slot() [ SNew(SBorder) .BorderImage(SelectionBrush) .Padding(0) .Visibility_Lambda([this]() { TSharedPtr<SGraphPanel> OwnerPanel = OwnerGraphPanelPtr.Pin(); if (!OwnerPanel.IsValid()) { return EVisibility::Hidden; } return OwnerPanel->SelectionManager.IsNodeSelected(GraphNode) ? EVisibility::HitTestInvisible : EVisibility::Hidden; }) ] ]
349 Записывает в ErrorReporting значение ErrorText
350 Вызывает ErrorReporting->SetError(ErrorMsg)
351 Вызывает CreatePinWidgets()
```

<a id="sym-1001488"></a>

## SGraphNodeAnimState::UpdateGraphNode::__anon92c74b9b0102

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 307 · function

```
FMargin SGraphNodeAnimState::UpdateGraphNode::__anon92c74b9b0102()
```

Лямбда AST · строки 307–311

```
306 Захват лямбды — [this]
308 Возвращает InlineEditableText->IsInEditMode() ? FMargin(0.0f, 0.0f, 0.0f, 0.0f) : FMargin(5.0f, 0.0f, 13.0f, 0.0f)
```

<a id="sym-1001489"></a>

## SGraphNodeAnimState::UpdateGraphNode::__anon92c74b9b0202

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 337 · function

```
SGraphNodeAnimState::UpdateGraphNode::__anon92c74b9b0202()
```

Лямбда AST · строки 337–345

```
336 Захват лямбды — [this]
338 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = OwnerGraphPanelPtr.Pin();
339 Если (!OwnerPanel.IsValid())
341   Возвращает EVisibility::Hidden
344 Возвращает OwnerPanel->SelectionManager.IsNodeSelected(GraphNode) ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-1001490"></a>

## SGraphNodeAnimState::CreatePinWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 354 · function

```
void SGraphNodeAnimState::CreatePinWidgets()
```

AST · строки 354–370

```
356 Объявляет — UAnimStateNodeBase* StateNode = CastChecked<UAnimStateNodeBase>(GraphNode);
358 Объявляет — UEdGraphPin* OutputPin = StateNode->GetOutputPin();
359 Если (!OutputPin->bHidden)
361   Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SStateMachineOutputPin, OutputPin);
362   Вызывает this->AddPin(NewPin.ToSharedRef())
364 Объявляет — UEdGraphPin* InputPin = StateNode->GetInputPin();
365 Если (!InputPin->bHidden)
367   Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SStateMachineInputPin, InputPin);
368   Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1001491"></a>

## SGraphNodeAnimState::AddPin

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 372 · function

```
void SGraphNodeAnimState::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 372–393

```
374 Вызывает PinToAdd->SetOwner(SharedThis(this))
375 Операция — PinOverlay->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ PinToAdd ]
382 Выбор ветви — switch (PinToAdd->GetPinObj()->Direction)
384   Ветка EGPD_Input
385     Вызывает InputPins.Add(PinToAdd)
386     Выходит из ближайшего цикла или switch — break;
387   Ветка EGPD_Output
388     Вызывает OutputPins.Add(PinToAdd)
389     Выходит из ближайшего цикла или switch — break;
390   Ветка default
391     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1001492"></a>

## SGraphNodeAnimState::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 395 · function

```
TSharedPtr<SToolTip> SGraphNodeAnimState::GetComplexTooltip()
```

AST · строки 395–421

```
397 Объявляет — UAnimStateNodeBase* StateNode = CastChecked<UAnimStateNodeBase>(GraphNode);
399 Возвращает SNew(SToolTip) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ // Create the tooltip preview, ensure to disable state overlays to stop // PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, StateNode->GetBoundGraph()) .CornerOverlayText(this, &SGraphNodeAnimState::GetPreviewCornerText) .ShowGraphStateOverlay(false) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f, 0.0f, 0.0f)) [ IDocumentation::Get()->CreateToolTip(FText::FromString("Documentation"), NULL, StateNode->GetDocumentationLink(), StateNode->GetDocumentationExcerptName()) ] ]
```

<a id="sym-1001493"></a>

## SGraphNodeAnimState::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 423 · function

```
FText SGraphNodeAnimState::GetPreviewCornerText() const
```

AST · строки 423–428

```
425 Объявляет — UAnimStateNodeBase* StateNode = CastChecked<UAnimStateNodeBase>(GraphNode);
427 Возвращает FText::Format(NSLOCTEXT("SGraphNodeAnimState", "PreviewCornerStateText", "{0} state"), FText::FromString(StateNode->GetStateName()))
```

<a id="sym-1001494"></a>

## SGraphNodeAnimState::GetNameIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 430 · function

```
const FSlateBrush * SGraphNodeAnimState::GetNameIcon() const
```

AST · строки 430–433

```
432 Возвращает FAppStyle::GetBrush( TEXT("Graph.StateNode.Icon") )
```

<a id="sym-1001495"></a>

## SGraphNodeAnimState::GetIconColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 435 · function

```
FSlateColor SGraphNodeAnimState::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.8f, 0.8f, 0.8f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает FLinearColor(0.8f, 0.8f, 0.8f)
```

<a id="sym-1001496"></a>

## SGraphNodeAnimState::GetShadowBrush

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 440 · function

```
const FSlateBrush * SGraphNodeAnimState::GetShadowBrush(bool bSelected) const
```

AST · строки 440–448

```
442 Если (GraphNode->IsA<UAnimStateAliasNode>())
444   Возвращает FAppStyle::GetBrush(TEXT("Graph.AnimAliasNode.Shadow"))
447 Возвращает FAppStyle::GetBrush(TEXT("Graph.Node.Shadow"))
```

<a id="sym-1001497"></a>

## SGraphNodeAnimConduit::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 453 · function

```
void SGraphNodeAnimConduit::Construct(const FArguments & InArgs,UAnimStateConduitNode * InNode)
```

AST · строки 453–456

```
455 Вызывает SGraphNodeAnimState::Construct(SGraphNodeAnimState::FArguments(), InNode)
```

<a id="sym-1001498"></a>

## SGraphNodeAnimConduit::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 458 · function

```
void SGraphNodeAnimConduit::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 458–461

```
459 Пустое тело функции.
```

<a id="sym-1001499"></a>

## SGraphNodeAnimConduit::GetBorderBackgroundColor_Internal

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 463 · function

```
FSlateColor SGraphNodeAnimConduit::GetBorderBackgroundColor_Internal(FLinearColor InactiveStateColor,FLinearColor ActiveStateColorDim,FLinearColor ActiveStateColorBright) const
```

AST · строки 463–467

```
466 Возвращает SGraphNodeAnimState::GetBorderBackgroundColor_Internal(FLinearColor(0.38f, 0.45f, 0.21f), ActiveStateColorDim, ActiveStateColorBright)
```

<a id="sym-1001500"></a>

## SGraphNodeAnimConduit::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 469 · function

```
FText SGraphNodeAnimConduit::GetPreviewCornerText() const
```

AST · строки 469–474

```
471 Объявляет — UAnimStateNodeBase* StateNode = CastChecked<UAnimStateNodeBase>(GraphNode);
473 Возвращает FText::Format(NSLOCTEXT("SGraphNodeAnimState", "PreviewCornerConduitText", "{0} conduit"), FText::FromString(StateNode->GetStateName()))
```

<a id="sym-1001501"></a>

## SGraphNodeAnimConduit::GetNameIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 476 · function

```
const FSlateBrush * SGraphNodeAnimConduit::GetNameIcon() const
```

AST · строки 476–479

```
478 Возвращает FAppStyle::GetBrush( TEXT("Graph.ConduitNode.Icon") )
```

<a id="sym-1001502"></a>

## SGraphNodeAnimConduit::GetIconColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.cpp, строка 481 · function

```
FSlateColor SGraphNodeAnimConduit::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.38f, 0.45f, 0.21f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает FLinearColor(0.38f, 0.45f, 0.21f)
```

<a id="sym-1001503"></a>

## SGraphNodeAnimState::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 27 · function

```
SGraphNodeAnimState::SLATE_BEGIN_ARGS(SGraphNodeAnimState)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1001504"></a>

## SGraphNodeAnimState::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 28 · prototype

```
SGraphNodeAnimState::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001505"></a>

## SGraphNodeAnimState::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 33 · prototype

```
void SGraphNodeAnimState::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001482)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1001506"></a>

## SGraphNodeAnimState::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 37 · prototype

```
void SGraphNodeAnimState::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001487)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001507"></a>

## SGraphNodeAnimState::CreatePinWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 38 · prototype

```
void SGraphNodeAnimState::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001490)

<a id="sym-1001508"></a>

## SGraphNodeAnimState::AddPin

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 39 · prototype

```
void SGraphNodeAnimState::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001491)

<a id="sym-1001509"></a>

## SGraphNodeAnimState::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 40 · prototype

```
TSharedPtr<SToolTip> SGraphNodeAnimState::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001492)

<a id="sym-1001510"></a>

## SGraphNodeAnimState::GetShadowBrush

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 41 · prototype

```
const FSlateBrush * SGraphNodeAnimState::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001496)

<a id="sym-1001511"></a>

## SGraphNodeAnimState::OnMouseEnter

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 45 · prototype

```
void SGraphNodeAnimState::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001485)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1001512"></a>

## SGraphNodeAnimState::OnMouseLeave

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 46 · prototype

```
void SGraphNodeAnimState::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001486)

<a id="sym-1001513"></a>

## SGraphNodeAnimState::GetStateInfoPopup

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 49 · prototype

```
void SGraphNodeAnimState::GetStateInfoPopup(TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001481)

<a id="sym-1001514"></a>

## SGraphNodeAnimState::GetBorderBackgroundColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 51 · prototype

```
FSlateColor SGraphNodeAnimState::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001483)

<a id="sym-1001515"></a>

## SGraphNodeAnimState::GetBorderBackgroundColor_Internal

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 52 · prototype

```
FSlateColor SGraphNodeAnimState::GetBorderBackgroundColor_Internal(FLinearColor InactiveStateColor,FLinearColor ActiveStateColorDim,FLinearColor ActiveStateColorBright) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001484)

<a id="sym-1001516"></a>

## SGraphNodeAnimState::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 53 · prototype

```
FText SGraphNodeAnimState::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001493)

<a id="sym-1001517"></a>

## SGraphNodeAnimState::GetNameIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 54 · prototype

```
const FSlateBrush * SGraphNodeAnimState::GetNameIcon() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001494)

<a id="sym-1001518"></a>

## SGraphNodeAnimState::GetIconColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 55 · prototype

```
FSlateColor SGraphNodeAnimState::GetIconColor() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001495)

<a id="sym-1001519"></a>

## SGraphNodeAnimConduit::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 64 · function

```
SGraphNodeAnimConduit::SLATE_BEGIN_ARGS(SGraphNodeAnimConduit)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1001520"></a>

## SGraphNodeAnimConduit::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 65 · prototype

```
SGraphNodeAnimConduit::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001521"></a>

## SGraphNodeAnimConduit::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 70 · prototype

```
void SGraphNodeAnimConduit::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001498)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1001522"></a>

## SGraphNodeAnimConduit::GetBorderBackgroundColor_Internal

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 73 · prototype

```
FSlateColor SGraphNodeAnimConduit::GetBorderBackgroundColor_Internal(FLinearColor InactiveStateColor,FLinearColor ActiveStateColorDim,FLinearColor ActiveStateColorBright) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001499)

<a id="sym-1001523"></a>

## SGraphNodeAnimConduit::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 74 · prototype

```
FText SGraphNodeAnimConduit::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001500)

<a id="sym-1001524"></a>

## SGraphNodeAnimConduit::GetNameIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 75 · prototype

```
const FSlateBrush * SGraphNodeAnimConduit::GetNameIcon() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001501)

<a id="sym-1001525"></a>

## SGraphNodeAnimConduit::GetIconColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimState.h, строка 76 · prototype

```
FSlateColor SGraphNodeAnimConduit::GetIconColor() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001502)

<a id="sym-1001526"></a>

## SGraphNodeAnimStateAlias::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 37 · function

```
void SGraphNodeAnimStateAlias::Construct(const FArguments & InArgs,UAnimStateAliasNode * InNode)
```

AST · строки 37–40

```
39 Вызывает SGraphNodeAnimState::Construct(SGraphNodeAnimState::FArguments(), InNode)
```

<a id="sym-1001527"></a>

## SGraphNodeAnimStateAlias::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 42 · function

```
void SGraphNodeAnimStateAlias::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

Передаёт управление GetStateInfoPopup с аргументами GraphNode, Popups. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает GetStateInfoPopup(GraphNode, Popups)
```

<a id="sym-1001528"></a>

## SGraphNodeAnimStateAlias::GetBorderBackgroundColor_Internal

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 47 · function

```
FSlateColor SGraphNodeAnimStateAlias::GetBorderBackgroundColor_Internal(FLinearColor InactiveStateColor,FLinearColor ActiveStateColorDim,FLinearColor ActiveStateColorBright) const
```

AST · строки 47–108

```
49 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode));
50 Если (AnimBlueprint)
52   Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
53   Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
56   Если ((ActiveObject != NULL) && (Class != NULL))
58     Объявляет — UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(GraphNode->GetGraph());
59     Объявляет — UAnimStateAliasNode* StateAliasNode = CastChecked<UAnimStateAliasNode>(GraphNode);
61     Если (FStateMachineDebugData* DebugInfo = Class->GetAnimBlueprintDebugData().StateMachineDebugData.Find(StateMachineGraph))
63       Объявляет — TArray<int32, TInlineAllocator<16>> StatesToCheck;
66       Объявляет — TArray<FStateMachineDebugData::FStateAliasTransitionStateIndexPair> TransitionStatePairs;
67       Вызывает DebugInfo->StateAliasNodeToTransitionStatePairs.MultiFind(StateAliasNode, TransitionStatePairs)
68       Объявляет — const int32 PairsNum = TransitionStatePairs.Num();
69       Цикл — for (int32 Index = 0; Index < PairsNum; ++Index)
71         Объявляет — auto& TransStatePair = TransitionStatePairs[Index];
72         Если (SGraphNodeAnimTransition::IsTransitionActive(TransStatePair.TransitionIndex, *Class, *StateMachineGraph, *ActiveObject))
75           Вызывает StatesToCheck.Add(TransStatePair.AssociatedStateIndex)
80       Объявляет — float Weight = 0.0f;
81       Перебор — for (const int32 StateIndex : StatesToCheck)
83         Если (TWeakObjectPtr<UAnimStateNodeBase>* StateNodeWeakPtr = DebugInfo->StateIndexToNode.Find(StateIndex))
85           Если (StateAliasNode->GetAliasedStates().Contains(*StateNodeWeakPtr))
87             Перебор — for (const FStateMachineStateDebugData& StateData : Class->GetAnimBlueprintDebugData().StateData)
89               Если (StateData.StateMachineIndex == DebugInfo->MachineIndex && StateData.StateIndex == StateIndex)
91                 Записывает в Weight значение FMath::Max(Weight, StateData.Weight)
98       Если (Weight > 0.0f)
100         Возвращает FMath::Lerp<FLinearColor>(ActiveStateColorDim, ActiveStateColorBright, Weight)
107 Возвращает FLinearColor(0.45f, 0.33f, 0.37f)
```

<a id="sym-1001529"></a>

## SGraphNodeAnimStateAlias::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 110 · function

```
FText SGraphNodeAnimStateAlias::GetPreviewCornerText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FText()
```

<a id="sym-1001530"></a>

## SGraphNodeAnimStateAlias::GetNameIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 115 · function

```
const FSlateBrush * SGraphNodeAnimStateAlias::GetNameIcon() const
```

AST · строки 115–118

```
117 Возвращает FAppStyle::GetBrush(TEXT("Graph.AliasNode.Icon"))
```

<a id="sym-1001531"></a>

## SGraphNodeAnimStateAlias::GetIconColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 120 · function

```
FSlateColor SGraphNodeAnimStateAlias::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.45f, 0.33f, 0.37f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FLinearColor(0.45f, 0.33f, 0.37f)
```

<a id="sym-1001532"></a>

## SGraphNodeAnimStateAlias::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 125 · function

```
TSharedPtr<SToolTip> SGraphNodeAnimStateAlias::GetComplexTooltip()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 125–128

```
127 Возвращает nullptr
```

<a id="sym-1001533"></a>

## SGraphNodeAnimStateAlias::GetStateInfoPopup

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.cpp, строка 130 · function

```
void SGraphNodeAnimStateAlias::GetStateInfoPopup(UEdGraphNode * GraphNode,TArray<FGraphInformationPopupInfo> & Popups)
```

AST · строки 130–193

```
132 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(GraphNode));
133 Если (AnimBlueprint)
135   Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
136   Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
138   Объявляет — static const FLinearColor PopupColor(1.f, 0.5f, 0.25f);
141   Если ((ActiveObject != NULL) && (Class != NULL))
143     Объявляет — UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(GraphNode->GetGraph());
144     Объявляет — UAnimStateAliasNode* StateAliasNode = CastChecked<UAnimStateAliasNode>(GraphNode);
146     Если (FStateMachineDebugData* DebugInfo = Class->GetAnimBlueprintDebugData().StateMachineDebugData.Find(StateMachineGraph))
148       Объявляет — TArray<int32, TInlineAllocator<16>> StatesToCheck;
151       Объявляет — TArray<FStateMachineDebugData::FStateAliasTransitionStateIndexPair> TransitionStatePairs;
152       Вызывает DebugInfo->StateAliasNodeToTransitionStatePairs.MultiFind(StateAliasNode, TransitionStatePairs)
153       Объявляет — const int32 PairsNum = TransitionStatePairs.Num();
154       Цикл — for (int32 Index = 0; Index < PairsNum; ++Index)
156         Объявляет — auto& TransStatePair = TransitionStatePairs[Index];
157         Если (SGraphNodeAnimTransition::IsTransitionActive(TransStatePair.TransitionIndex, *Class, *StateMachineGraph, *ActiveObject))
160           Вызывает StatesToCheck.Add(TransStatePair.AssociatedStateIndex)
165       Перебор — for (const int32 StateIndex : StatesToCheck)
167         Если (TWeakObjectPtr<UAnimStateNodeBase>* StateNodeWeakPtr = DebugInfo->StateIndexToNode.Find(StateIndex))
169           Если (UAnimStateNodeBase* StateNode = StateNodeWeakPtr->Get())
171             Если (StateAliasNode->bGlobalAlias || StateAliasNode->GetAliasedStates().Contains(StateNode))
173               Перебор — for (const FStateMachineStateDebugData& StateData : Class->GetAnimBlueprintDebugData().StateData)
175                 Если (StateData.StateMachineIndex == DebugInfo->MachineIndex && StateData.StateIndex == StateIndex)
177                   Объявляет — FText StateText;
178                   Записывает в StateText значение FText::Format(LOCTEXT("ActiveAliasedStateFormat", "{0}(Alias) {1}\nActive for {2}s"), FText::FromString(StateNode->GetStateName()), FText::AsPercent(StateData.Weight), FText::AsNumber(StateData.ElapsedTime))
182                   Вызывает Popups.Emplace(nullptr, PopupColor, StateText.ToString())
183                   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1001534"></a>

## SGraphNodeAnimStateAlias::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 23 · function

```
SGraphNodeAnimStateAlias::SLATE_BEGIN_ARGS(SGraphNodeAnimStateAlias)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1001535"></a>

## SGraphNodeAnimStateAlias::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 24 · prototype

```
SGraphNodeAnimStateAlias::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001536"></a>

## SGraphNodeAnimStateAlias::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 29 · prototype

```
void SGraphNodeAnimStateAlias::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001527)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1001537"></a>

## SGraphNodeAnimStateAlias::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 30 · prototype

```
TSharedPtr<SToolTip> SGraphNodeAnimStateAlias::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001532)

<a id="sym-1001538"></a>

## SGraphNodeAnimStateAlias::GetStateInfoPopup

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 33 · prototype

```
void SGraphNodeAnimStateAlias::GetStateInfoPopup(UEdGraphNode * GraphNode,TArray<FGraphInformationPopupInfo> & Popups)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001533)

<a id="sym-1001539"></a>

## SGraphNodeAnimStateAlias::GetBorderBackgroundColor_Internal

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 36 · prototype

```
FSlateColor SGraphNodeAnimStateAlias::GetBorderBackgroundColor_Internal(FLinearColor InactiveStateColor,FLinearColor ActiveStateColorDim,FLinearColor ActiveStateColorBright) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001528)

<a id="sym-1001540"></a>

## SGraphNodeAnimStateAlias::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 37 · prototype

```
FText SGraphNodeAnimStateAlias::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001529)

<a id="sym-1001541"></a>

## SGraphNodeAnimStateAlias::GetNameIcon

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 38 · prototype

```
const FSlateBrush * SGraphNodeAnimStateAlias::GetNameIcon() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001530)

<a id="sym-1001542"></a>

## SGraphNodeAnimStateAlias::GetIconColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateAlias.h, строка 39 · prototype

```
FSlateColor SGraphNodeAnimStateAlias::GetIconColor() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001531)

<a id="sym-1001543"></a>

## SGraphNodeAnimStateEntry::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 33 · function

```
void SGraphNodeAnimStateEntry::Construct(const FArguments & InArgs,UAnimStateEntryNode * InNode)
```

AST · строки 33–40

```
35 Записывает в this->GraphNode значение InNode
37 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
39 Вызывает this->UpdateGraphNode()
```

<a id="sym-1001544"></a>

## SGraphNodeAnimStateEntry::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 42 · function

```
void SGraphNodeAnimStateEntry::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-1001545"></a>

## SGraphNodeAnimStateEntry::GetBorderBackgroundColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 47 · function

```
FSlateColor SGraphNodeAnimStateEntry::GetBorderBackgroundColor() const
```

AST · строки 47–54

```
49 Объявляет — FLinearColor InactiveStateColor(0.08f, 0.08f, 0.08f);
50 Объявляет — FLinearColor ActiveStateColorDim(0.4f, 0.3f, 0.15f);
51 Объявляет — FLinearColor ActiveStateColorBright(1.f, 0.6f, 0.35f);
53 Возвращает InactiveStateColor
```

<a id="sym-1001546"></a>

## SGraphNodeAnimStateEntry::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 56 · function

```
void SGraphNodeAnimStateEntry::UpdateGraphNode()
```

AST · строки 56–148

```
58 Вызывает InputPins.Empty()
59 Вызывает OutputPins.Empty()
62 Вызывает RightNodeBox.Reset()
63 Вызывает LeftNodeBox.Reset()
67 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
69 Объявляет — FLinearColor TitleShadowColor(0.6f, 0.6f, 0.6f);
71 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) +SOverlay::Slot() .Padding(1.0f) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.AnimConduitNode.Body" ) ) .Padding(0) .BorderBackgroundColor( this, &SGraphNodeAnimStateEntry::GetBorderBackgroundColor ) [ SNew(SOverlay) // PIN AREA +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(RightNodeBox, SVerticalBox) ] // STATE NAME AREA +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(12.0f) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.AnimConduitNode.ColorSpill" ) ) .BorderBackgroundColor( TitleShadowColor ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 2.0f, 2.0f, 2.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(8.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.EntryNode.Icon")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 2.5f, 8.0f, 2.5f)) [ SNew(STextBlock) .Text(LOCTEXT("EntryName", "Entry")) .TextStyle(FAppStyle::Get(), "Graph.AnimStateNode.NodeTitle") ] ] ] ] ] +SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush( "Graph.AnimConduitNode.Selection")) .Padding(0) .Visibility_Lambda([this]() { TSharedPtr<SGraphPanel> OwnerPanel = OwnerGraphPanelPtr.Pin(); if (!OwnerPanel.IsValid()) { return EVisibility::Hidden; } return OwnerPanel->SelectionManager.IsNodeSelected(GraphNode) ? EVisibility::HitTestInvisible : EVisibility::Hidden; }) ] ]
147 Вызывает CreatePinWidgets()
```

<a id="sym-1001547"></a>

## SGraphNodeAnimStateEntry::UpdateGraphNode::__anona2dbd7ed0102

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 135 · function

```
SGraphNodeAnimStateEntry::UpdateGraphNode::__anona2dbd7ed0102()
```

Лямбда AST · строки 135–143

```
134 Захват лямбды — [this]
136 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = OwnerGraphPanelPtr.Pin();
137 Если (!OwnerPanel.IsValid())
139   Возвращает EVisibility::Hidden
142 Возвращает OwnerPanel->SelectionManager.IsNodeSelected(GraphNode) ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-1001548"></a>

## SGraphNodeAnimStateEntry::CreatePinWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 150 · function

```
void SGraphNodeAnimStateEntry::CreatePinWidgets()
```

AST · строки 150–161

```
152 Объявляет — UAnimStateEntryNode* StateNode = CastChecked<UAnimStateEntryNode>(GraphNode);
154 Объявляет — UEdGraphPin* CurPin = StateNode->GetOutputPin();
155 Если (!CurPin->bHidden)
157   Объявляет — TSharedPtr<SGraphPin> NewPin = SNew(SStateMachineOutputPin, CurPin);
159   Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1001549"></a>

## SGraphNodeAnimStateEntry::AddPin

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 163 · function

```
void SGraphNodeAnimStateEntry::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 163–174

```
165 Вызывает PinToAdd->SetOwner( SharedThis(this) )
166 Операция — RightNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) [ PinToAdd ]
173 Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-1001550"></a>

## SGraphNodeAnimStateEntry::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 176 · function

```
FText SGraphNodeAnimStateEntry::GetPreviewCornerText() const
```

Возвращает результат LOCTEXT с аргументами "CornerTextDescription", "Entry point for state machine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает LOCTEXT("CornerTextDescription", "Entry point for state machine")
```

<a id="sym-1001551"></a>

## SGraphNodeAnimStateEntry::GetShadowBrush

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.cpp, строка 181 · function

```
const FSlateBrush * SGraphNodeAnimStateEntry::GetShadowBrush(bool bSelected) const
```

AST · строки 181–184

```
183 Возвращает FAppStyle::GetBrush(TEXT("Graph.Node.Shadow"))
```

<a id="sym-1001552"></a>

## SGraphNodeAnimStateEntry::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 20 · function

```
SGraphNodeAnimStateEntry::SLATE_BEGIN_ARGS(SGraphNodeAnimStateEntry)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1001553"></a>

## SGraphNodeAnimStateEntry::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 21 · prototype

```
SGraphNodeAnimStateEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001554"></a>

## SGraphNodeAnimStateEntry::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 26 · prototype

```
void SGraphNodeAnimStateEntry::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001544)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1001555"></a>

## SGraphNodeAnimStateEntry::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 30 · prototype

```
void SGraphNodeAnimStateEntry::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001546)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001556"></a>

## SGraphNodeAnimStateEntry::AddPin

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 31 · prototype

```
void SGraphNodeAnimStateEntry::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001549)

<a id="sym-1001557"></a>

## SGraphNodeAnimStateEntry::GetShadowBrush

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 32 · prototype

```
const FSlateBrush * SGraphNodeAnimStateEntry::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001551)

<a id="sym-1001558"></a>

## SGraphNodeAnimStateEntry::CreatePinWidgets

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 33 · prototype

```
void SGraphNodeAnimStateEntry::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001548)

<a id="sym-1001559"></a>

## SGraphNodeAnimStateEntry::GetBorderBackgroundColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 38 · prototype

```
FSlateColor SGraphNodeAnimStateEntry::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001545)

<a id="sym-1001560"></a>

## SGraphNodeAnimStateEntry::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimStateEntry.h, строка 40 · prototype

```
FText SGraphNodeAnimStateEntry::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001550)

<a id="sym-1001561"></a>

## SGraphNodeAnimTransition::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 59 · function

```
void SGraphNodeAnimTransition::Construct(const FArguments & InArgs,UAnimStateTransitionNode * InNode)
```

AST · строки 59–63

```
61 Записывает в this->GraphNode значение InNode
62 Вызывает this->UpdateGraphNode()
```

<a id="sym-1001562"></a>

## SGraphNodeAnimTransition::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 65 · function

```
void SGraphNodeAnimTransition::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1001563"></a>

## SGraphNodeAnimTransition::MoveTo

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 69 · function

```
void SGraphNodeAnimTransition::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 69–72

```
70 Пустое тело функции.
```

<a id="sym-1001564"></a>

## SGraphNodeAnimTransition::RequiresSecondPassLayout

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 74 · function

```
bool SGraphNodeAnimTransition::RequiresSecondPassLayout() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–77

```
76 Возвращает true
```

<a id="sym-1001565"></a>

## SGraphNodeAnimTransition::PerformSecondPassLayout

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 79 · function

```
void SGraphNodeAnimTransition::PerformSecondPassLayout(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup) const
```

AST · строки 79–121

```
81 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
84 Объявляет — FGeometry StartGeom;
85 Объявляет — FGeometry EndGeom;
87 Объявляет — int32 TransIndex = 0;
88 Объявляет — int32 NumOfTrans = 1;
90 Объявляет — UAnimStateNodeBase* PrevState = TransNode->GetPreviousState();
91 Объявляет — UAnimStateNodeBase* NextState = TransNode->GetNextState();
92 Если ((PrevState != NULL) && (NextState != NULL))
94   Объявляет — const TSharedRef<SNode>* pPrevNodeWidget = NodeToWidgetLookup.Find(PrevState);
95   Объявляет — const TSharedRef<SNode>* pNextNodeWidget = NodeToWidgetLookup.Find(NextState);
96   Если ((pPrevNodeWidget != NULL) && (pNextNodeWidget != NULL))
98     Объявляет — const TSharedRef<SNode>& PrevNodeWidget = *pPrevNodeWidget;
99     Объявляет — const TSharedRef<SNode>& NextNodeWidget = *pNextNodeWidget;
101     Записывает в StartGeom значение FGeometry(FVector2D(PrevState->NodePosX, PrevState->NodePosY), FVector2D::ZeroVector, PrevNodeWidget->GetDesiredSize(), 1.0f)
102     Записывает в EndGeom значение FGeometry(FVector2D(NextState->NodePosX, NextState->NodePosY), FVector2D::ZeroVector, NextNodeWidget->GetDesiredSize(), 1.0f)
104     Объявляет — TArray<UAnimStateTransitionNode*> Transitions;
105     Вызывает PrevState->GetTransitionList(Transitions)
107     Записывает в Transitions значение Transitions.FilterByPredicate([NextState](const UAnimStateTransitionNode* InTransition) -> bool { return InTransition->GetNextState() == NextState; })
112     Записывает в TransIndex значение Transitions.IndexOfByKey(TransNode)
113     Записывает в NumOfTrans значение Transitions.Num()
115     Записывает в PrevStateNodeWidgetPtr значение PrevNodeWidget
120 Вызывает PositionBetweenTwoNodesWithOffset(StartGeom, EndGeom, TransIndex, NumOfTrans)
```

<a id="sym-1001566"></a>

## SGraphNodeAnimTransition::PerformSecondPassLayout::__anonec496c850102

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 108 · function

```
bool SGraphNodeAnimTransition::PerformSecondPassLayout::__anonec496c850102(const UAnimStateTransitionNode* InTransition)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [NextState]
109 Возвращает InTransition->GetNextState() == NextState
```

<a id="sym-1001567"></a>

## SGraphNodeAnimTransition::GenerateRichTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 123 · function

```
TSharedRef<SWidget> SGraphNodeAnimTransition::GenerateRichTooltip()
```

AST · строки 123–224

```
125 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
127 Если (TransNode->BoundGraph == NULL)
129   Возвращает SNew(STextBlock).Text(LOCTEXT("NoAnimGraphBoundToNodeMessage", "Error: No graph"))
133 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
135 Объявляет — UEdGraphPin* CanExecPin = NULL;
137 Если (UAnimationTransitionGraph* TransGraph = Cast<UAnimationTransitionGraph>(TransNode->BoundGraph))
139   Если (UAnimGraphNode_TransitionResult* ResultNode = TransGraph->GetResultNode())
141     Записывает в CanExecPin значение ResultNode->FindPin(TEXT("bCanEnterTransition"))
145 Объявляет — TSharedRef<SVerticalBox> Widget = SNew(SVerticalBox);
147 Объявляет — const FText TooltipDesc = GetPreviewCornerText(false);
151 Операция — Widget->AddSlot() .AutoHeight() .Padding( 2.0f ) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), TEXT("Graph.TransitionNode.TooltipName") ) .Text(TooltipDesc) ]
160 Если (TransNode->bAutomaticRuleBasedOnSequencePlayerInState)
162   Если (CanExecPin != nullptr && CanExecPin->LinkedTo.Num() > 0)
164     Операция — Widget->AddSlot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Graph.TransitionNode.TooltipRule")) .Text(LOCTEXT("AnimGraphNodeAutomaticRuleWarning_ToolTip", "Warning : Automatic Rule Based Transition will override graph exit rule.")) .ColorAndOpacity(FCoreStyle::Get().GetColor("ErrorReporting.WarningBackgroundColor")) ]
174   Иначе
176     Операция — Widget->AddSlot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("Graph.TransitionNode.TooltipRule")) .Text(LOCTEXT("AnimGraphNodeAutomaticRule_ToolTip", "Automatic Rule")) ]
186 Иначе
188   Операция — Widget->AddSlot() .AutoHeight() .Padding( 2.0f ) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), TEXT("Graph.TransitionNode.TooltipRule") ) .Text(LOCTEXT("AnimGraphNodeTransitionRule_ToolTip", "Transition Rule (in words)")) ]
197   Операция — Widget->AddSlot() .AutoHeight() .Padding( 2.0f ) [ SNew(SKismetLinearExpression, CanExecPin) ]
205 Если (TransNode->bDisabled)
207   Операция — Widget->AddSlot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TransitionRuleDisabled", "Disabled")) ]
216 Операция — Widget->AddSlot() .AutoHeight() .Padding( 2.0f ) [ IDocumentation::Get()->CreateToolTip(FText::FromString("Documentation"), NULL, TransNode->GetDocumentationLink(), TransNode->GetDocumentationExcerptName()) ]
223 Возвращает Widget
```

<a id="sym-1001568"></a>

## SGraphNodeAnimTransition::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 226 · function

```
TSharedPtr<SToolTip> SGraphNodeAnimTransition::GetComplexTooltip()
```

AST · строки 226–232

```
228 Возвращает SNew(SToolTip) [ GenerateRichTooltip() ]
```

<a id="sym-1001569"></a>

## SGraphNodeAnimTransition::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 234 · function

```
void SGraphNodeAnimTransition::UpdateGraphNode()
```

AST · строки 234–291

```
236 Вызывает InputPins.Empty()
237 Вызывает OutputPins.Empty()
240 Вызывает RightNodeBox.Reset()
241 Вызывает LeftNodeBox.Reset()
243 Объявляет — TSharedRef<SImage> DirectionImage = SNew(SImage) .Image(this, &SGraphNodeAnimTransition::GetTransitionIconImage) .ColorAndOpacity(FStyleColors::Background);
247 Вызывает DirectionImage->SetRenderTransform(MakeAttributeLambda([this]()-> TOptional<FSlateRenderTransform> { UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode); return FSlateRenderTransform(FQuat2D(TransNode->CachedRotation)); }))
252 Вызывает DirectionImage->SetRenderTransformPivot(FVector2D(0.5f, 0.5f))
254 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) +SOverlay::Slot() .Padding(2.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.AnimTransitionNode.ColorSpill")) .ColorAndOpacity(this, &SGraphNodeAnimTransition::GetTransitionColor) ] +SOverlay::Slot() [ SNew(SBox) .Padding(4.0f) [ DirectionImage ] ] +SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.AnimTransitionNode.Selection")) .Padding(0) .Visibility_Lambda([this]() { TSharedPtr<SGraphPanel> OwnerPanel = OwnerGraphPanelPtr.Pin(); if (!OwnerPanel.IsValid()) { return EVisibility::Hidden; } return OwnerPanel->SelectionManager.IsNodeSelected(GraphNode) ? EVisibility::HitTestInvisible : EVisibility::Hidden; }) ] ]
```

<a id="sym-1001570"></a>

## SGraphNodeAnimTransition::UpdateGraphNode::__anonec496c850202

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 248 · function

```
TOptional<FSlateRenderTransform> SGraphNodeAnimTransition::UpdateGraphNode::__anonec496c850202()
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — [this]
249 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
250 Возвращает FSlateRenderTransform(FQuat2D(TransNode->CachedRotation))
```

<a id="sym-1001571"></a>

## SGraphNodeAnimTransition::UpdateGraphNode::__anonec496c850302

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 280 · function

```
SGraphNodeAnimTransition::UpdateGraphNode::__anonec496c850302()
```

Лямбда AST · строки 280–288

```
279 Захват лямбды — [this]
281 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = OwnerGraphPanelPtr.Pin();
282 Если (!OwnerPanel.IsValid())
284   Возвращает EVisibility::Hidden
287 Возвращает OwnerPanel->SelectionManager.IsNodeSelected(GraphNode) ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-1001572"></a>

## SGraphNodeAnimTransition::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 293 · function

```
FText SGraphNodeAnimTransition::GetPreviewCornerText(bool bReverse) const
```

AST · строки 293–333

```
295 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
297 Объявляет — UAnimStateNodeBase* PrevState = (bReverse ? TransNode->GetNextState() : TransNode->GetPreviousState());
298 Объявляет — UAnimStateNodeBase* NextState = (bReverse ? TransNode->GetPreviousState() : TransNode->GetNextState());
300 Объявляет — FText Result = LOCTEXT("BadTransition", "Bad transition (missing source or target)");
303 Если (PrevState != NULL)
305   Если (NextState != NULL)
307     Объявляет — TArray<UAnimStateTransitionNode*> TransitionFromSource;
308     Вызывает PrevState->GetTransitionList(/*out*/ TransitionFromSource)
310     Объявляет — bool bMultiplePriorities = false;
311     Если (TransitionFromSource.Num() > 1)
314       Цикл — for (int32 Index = 0; (Index < TransitionFromSource.Num()) && !bMultiplePriorities; ++Index)
316         Объявляет — const bool bDifferentPriority = (TransitionFromSource[Index]->PriorityOrder != TransNode->PriorityOrder);
317         Обновляет bMultiplePriorities операцией |= с bDifferentPriority
321     Если (bMultiplePriorities)
323       Записывает в Result значение FText::Format(LOCTEXT("TransitionXToYWithPriority", "{0} to {1} (Priority {2})"), FText::FromString(PrevState->GetStateName()), FText::FromString(NextState->GetStateName()), FText::AsNumber(TransNode->PriorityOrder))
325     Иначе
327       Записывает в Result значение FText::Format(LOCTEXT("TransitionXToY", "{0} to {1}"), FText::FromString(PrevState->GetStateName()), FText::FromString(NextState->GetStateName()))
332 Возвращает Result
```

<a id="sym-1001573"></a>

## SGraphNodeAnimTransition::StaticGetTransitionColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 335 · function

```
FSlateColor SGraphNodeAnimTransition::StaticGetTransitionColor(UAnimStateTransitionNode * TransNode,bool bIsHovered)
```

AST · строки 335–409

```
337 Объявляет — FLinearColor ActiveColor = FStyleColors::AccentOrange.GetSpecifiedColor().Desaturate(0.25f);
338 Записывает в ActiveColor.A значение 1.0f
339 Объявляет — const FSlateColor HoverColor = FStyleColors::AccentOrange;
340 Объявляет — FSlateColor BaseColor = FStyleColors::Foreground;
343 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNodeChecked(TransNode));
344 Вызывает check(AnimBlueprint)
345 Объявляет — UAnimInstance* ActiveObject = Cast<UAnimInstance>(AnimBlueprint->GetObjectBeingDebugged());
346 Объявляет — UAnimBlueprintGeneratedClass* Class = AnimBlueprint->GetAnimBlueprintGeneratedClass();
349 Если (AnimBlueprint->bWarnAboutBlueprintUsage || ((ActiveObject != nullptr) && (ActiveObject->PCV_ShouldNotifyAboutNodesNotUsingFastPath() || ActiveObject->PCV_ShouldWarnAboutNodesNotUsingFastPath())))
351   Если (UAnimationTransitionGraph* TransGraph = Cast<UAnimationTransitionGraph>(TransNode->GetBoundGraph()))
353     Если (UAnimGraphNode_TransitionResult* ResultNode = TransGraph->GetResultNode())
355       Если (ResultNode->BlueprintUsage == EBlueprintUsage::UsesBlueprint)
357         Записывает в BaseColor значение FLinearColor(0.4f, 0.4f, 1.0f)
363 Если ((ActiveObject != NULL) && (Class != NULL))
365   Объявляет — UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(TransNode->GetGraph());
366   Если (FStateMachineDebugData* DebugInfo = Class->GetAnimBlueprintDebugData().StateMachineDebugData.Find(StateMachineGraph))
369     Объявляет — TArray<int32> TransitionIndices;
370     Вызывает DebugInfo->NodeToTransitionIndex.MultiFind(TransNode, TransitionIndices)
371     Объявляет — const int32 TransNum = TransitionIndices.Num();
372     Цикл — for (int32 Index = 0; Index < TransNum; ++Index)
374       Если (IsTransitionActive(TransitionIndices[Index], *Class, *StateMachineGraph, *ActiveObject))
377         Возвращает ActiveColor
393 Если (TransNode->bSharedRules)
396   Объявляет — FLinearColor SharedColor(TransNode->SharedColor);
397   Записывает в SharedColor.A значение 1.0f
398   Записывает в BaseColor значение SharedColor
401 Если (TransNode->bDisabled)
403   Объявляет — FLinearColor DisabledColor(BaseColor.GetSpecifiedColor());
404   Обновляет DisabledColor.A операцией *= с 0.5f
405   Записывает в BaseColor значение DisabledColor
408 Возвращает bIsHovered ? HoverColor : BaseColor
```

<a id="sym-1001574"></a>

## SGraphNodeAnimTransition::IsTransitionActive

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 411 · function

```
bool SGraphNodeAnimTransition::IsTransitionActive(int32 TransitionIndex,UAnimBlueprintGeneratedClass & AnimClass,UAnimationStateMachineGraph & StateMachineGraph,UAnimInstance & AnimInstance)
```

AST · строки 411–424

```
413 Если (AnimClass.GetAnimNodeProperties().Num())
415   Если (FAnimNode_StateMachine* CurrentInstance = AnimClass.GetPropertyInstance<FAnimNode_StateMachine>(&AnimInstance, StateMachineGraph.OwnerAnimGraphNode))
417     Если (CurrentInstance->IsTransitionActive(TransitionIndex))
419       Возвращает true
423 Возвращает false
```

<a id="sym-1001575"></a>

## SGraphNodeAnimTransition::GetTransitionColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 426 · function

```
FSlateColor SGraphNodeAnimTransition::GetTransitionColor() const
```

AST · строки 426–431

```
429 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
430 Возвращает StaticGetTransitionColor(TransNode, (IsHovered() || (PrevStateNodeWidgetPtr.IsValid() && PrevStateNodeWidgetPtr.Pin()->IsHovered())))
```

<a id="sym-1001576"></a>

## SGraphNodeAnimTransition::GetTransitionIconImage

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 433 · function

```
const FSlateBrush * SGraphNodeAnimTransition::GetTransitionIconImage() const
```

AST · строки 433–439

```
435 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
436 Возвращает (TransNode->LogicType == ETransitionLogicType::TLT_Inertialization) ? FAppStyle::GetBrush("Graph.AnimTransitionNode.Icon_Inertialization") : FAppStyle::GetBrush("Graph.AnimTransitionNode.Icon")
```

<a id="sym-1001577"></a>

## SGraphNodeAnimTransition::GetCurrentDuration

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 441 · function

```
FString SGraphNodeAnimTransition::GetCurrentDuration() const
```

AST · строки 441–446

```
443 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
445 Возвращает FString::Printf(TEXT("%.2f seconds"), TransNode->CrossfadeDuration)
```

<a id="sym-1001578"></a>

## SGraphNodeAnimTransition::OnMouseEnter

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 448 · function

```
void SGraphNodeAnimTransition::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 448–457

```
450 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
451 Если (UEdGraphPin* Pin = TransNode->GetInputPin())
453   Вызывает GetOwnerPanel()->AddPinToHoverSet(Pin)
456 Вызывает SGraphNode::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1001579"></a>

## SGraphNodeAnimTransition::OnMouseLeave

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 459 · function

```
void SGraphNodeAnimTransition::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 459–468

```
461 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
462 Если (UEdGraphPin* Pin = TransNode->GetInputPin())
464   Вызывает GetOwnerPanel()->RemovePinFromHoverSet(Pin)
467 Вызывает SGraphNode::OnMouseLeave(MouseEvent)
```

<a id="sym-1001580"></a>

## SGraphNodeAnimTransition::OnPaint

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 470 · function

```
int32 SGraphNodeAnimTransition::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Возвращает результат SGraphNode::OnPaint с аргументами Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + 100, InWidgetStyle, bParentEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–474

```
473 Возвращает SGraphNode::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId + 100, InWidgetStyle, bParentEnabled)
```

<a id="sym-1001581"></a>

## SGraphNodeAnimTransition::PositionBetweenTwoNodesWithOffset

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 476 · function

```
void SGraphNodeAnimTransition::PositionBetweenTwoNodesWithOffset(const FGeometry & StartGeom,const FGeometry & EndGeom,int32 NodeIndex,int32 MaxNodes) const
```

AST · строки 476–523

```
479 Объявляет — const FVector2D StartCenter = FGeometryHelper::CenterOf(StartGeom);
480 Объявляет — const FVector2D EndCenter = FGeometryHelper::CenterOf(EndGeom);
481 Объявляет — const FVector2D SeedPoint = (StartCenter + EndCenter) * 0.5f;
484 Объявляет — const FVector2D StartAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(StartGeom, SeedPoint);
485 Объявляет — const FVector2D EndAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(EndGeom, SeedPoint);
488 Объявляет — const float Height = 24.0f;
490 Объявляет — const FVector2D DesiredNodeSize = GetDesiredSize();
492 Объявляет — FVector2D DeltaPos(EndAnchorPoint - StartAnchorPoint);
494 Если (DeltaPos.IsNearlyZero())
496   Записывает в DeltaPos значение FVector2D(10.0f, 0.0f)
499 Объявляет — const FVector2D Normal = FVector2D(DeltaPos.Y, -DeltaPos.X).GetSafeNormal();
501 Объявляет — const FVector2D NewCenter = StartAnchorPoint + (0.5f * DeltaPos) + (Height * Normal);
503 Объявляет — FVector2D DeltaNormal = DeltaPos.GetSafeNormal();
509 Объявляет — const float MutliNodeSpace = 0.0f;
510 Объявляет — const float MultiNodeStep = (1.f + MutliNodeSpace);
512 Объявляет — const float MultiNodeStart = -((MaxNodes - 1) * MultiNodeStep) / 2.f;
513 Объявляет — const float MultiNodeOffset = MultiNodeStart + (NodeIndex * MultiNodeStep);
516 Объявляет — const FVector2D NewCorner = NewCenter - (0.5f * DesiredNodeSize) + (DeltaNormal * MultiNodeOffset * DesiredNodeSize.X);
518 Записывает в GraphNode->NodePosX значение static_cast<int32>(NewCorner.X)
519 Записывает в GraphNode->NodePosY значение static_cast<int32>(NewCorner.Y)
521 Объявляет — UAnimStateTransitionNode* TransNode = CastChecked<UAnimStateTransitionNode>(GraphNode);
522 Записывает в TransNode->CachedRotation значение DeltaNormal
```

<a id="sym-1001582"></a>

## SGraphNodeAnimTransition::GetShadowBrush

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.cpp, строка 525 · function

```
const FSlateBrush * SGraphNodeAnimTransition::GetShadowBrush(bool bSelected) const
```

AST · строки 525–528

```
527 Возвращает FAppStyle::GetBrush(TEXT("Graph.AnimTransitionNode.Shadow"))
```

<a id="sym-1001583"></a>

## SGraphNodeAnimTransition::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 30 · function

```
SGraphNodeAnimTransition::SLATE_BEGIN_ARGS(SGraphNodeAnimTransition)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1001584"></a>

## SGraphNodeAnimTransition::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 31 · prototype

```
SGraphNodeAnimTransition::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001585"></a>

## SGraphNodeAnimTransition::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 36 · prototype

```
void SGraphNodeAnimTransition::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001562)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-1001586"></a>

## SGraphNodeAnimTransition::MoveTo

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 37 · prototype

```
void SGraphNodeAnimTransition::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001563)

<a id="sym-1001587"></a>

## SGraphNodeAnimTransition::RequiresSecondPassLayout

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 38 · prototype

```
bool SGraphNodeAnimTransition::RequiresSecondPassLayout() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001564)

<a id="sym-1001588"></a>

## SGraphNodeAnimTransition::PerformSecondPassLayout

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 39 · prototype

```
void SGraphNodeAnimTransition::PerformSecondPassLayout(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001565)

<a id="sym-1001589"></a>

## SGraphNodeAnimTransition::UpdateGraphNode

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 43 · prototype

```
void SGraphNodeAnimTransition::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001569)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001590"></a>

## SGraphNodeAnimTransition::GetComplexTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 44 · prototype

```
TSharedPtr<SToolTip> SGraphNodeAnimTransition::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001568)

<a id="sym-1001591"></a>

## SGraphNodeAnimTransition::GetShadowBrush

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 45 · prototype

```
const FSlateBrush * SGraphNodeAnimTransition::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001582)

<a id="sym-1001592"></a>

## SGraphNodeAnimTransition::OnMouseEnter

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 49 · prototype

```
void SGraphNodeAnimTransition::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001578)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1001593"></a>

## SGraphNodeAnimTransition::OnMouseLeave

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 50 · prototype

```
void SGraphNodeAnimTransition::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001579)

<a id="sym-1001594"></a>

## SGraphNodeAnimTransition::OnPaint

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 51 · prototype

```
int32 SGraphNodeAnimTransition::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001580)

<a id="sym-1001595"></a>

## SGraphNodeAnimTransition::PositionBetweenTwoNodesWithOffset

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 55 · prototype

```
void SGraphNodeAnimTransition::PositionBetweenTwoNodesWithOffset(const FGeometry & StartGeom,const FGeometry & EndGeom,int32 NodeIndex,int32 MaxNodes) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001581)

Комментарий исходника

```
Calculate position for multiple nodes to be placed between a start and end point, by providing this nodes index and max expected nodes
```

<a id="sym-1001596"></a>

## SGraphNodeAnimTransition::StaticGetTransitionColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 57 · prototype

```
FSlateColor SGraphNodeAnimTransition::StaticGetTransitionColor(UAnimStateTransitionNode * TransNode,bool bIsHovered)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001573)

<a id="sym-1001597"></a>

## SGraphNodeAnimTransition::IsTransitionActive

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 59 · prototype

```
bool SGraphNodeAnimTransition::IsTransitionActive(int32 TransitionIndex,class UAnimBlueprintGeneratedClass & AnimClass,class UAnimationStateMachineGraph & StateMachineGraph,class UAnimInstance & AnimInstance)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001574)

<a id="sym-1001598"></a>

## SGraphNodeAnimTransition::GetPreviewCornerText

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 67 · prototype

```
FText SGraphNodeAnimTransition::GetPreviewCornerText(bool reverse) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001572)

<a id="sym-1001599"></a>

## SGraphNodeAnimTransition::GetTransitionColor

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 68 · prototype

```
FSlateColor SGraphNodeAnimTransition::GetTransitionColor() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001575)

<a id="sym-1001600"></a>

## SGraphNodeAnimTransition::GetTransitionIconImage

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 69 · prototype

```
const FSlateBrush * SGraphNodeAnimTransition::GetTransitionIconImage() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001576)

<a id="sym-1001601"></a>

## SGraphNodeAnimTransition::GenerateInlineDisplayOrEditingWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 71 · prototype

```
TSharedRef<SWidget> SGraphNodeAnimTransition::GenerateInlineDisplayOrEditingWidget(bool bShowGraphPreview)
```

Реализация для этой записи пока не установлена.

<a id="sym-1001602"></a>

## SGraphNodeAnimTransition::GenerateRichTooltip

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 72 · prototype

```
TSharedRef<SWidget> SGraphNodeAnimTransition::GenerateRichTooltip()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001567)

<a id="sym-1001603"></a>

## SGraphNodeAnimTransition::GetCurrentDuration

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SGraphNodeAnimTransition.h, строка 74 · prototype

```
FString SGraphNodeAnimTransition::GetCurrentDuration() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001577)

<a id="sym-1001604"></a>

## SStateMachineInputPin::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineInputPin.cpp, строка 7 · function

```
void SStateMachineInputPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 7–22

```
9 Вызывает this->SetCursor(EMouseCursor::Default)
11 Записывает в bShowLabel значение false
13 Записывает в GraphPinObj значение InPin
14 Вызывает check(GraphPinObj != nullptr)
16 Вызывает SetVisibility(EVisibility::HitTestInvisible)
19 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage(nullptr) )
```

<a id="sym-1001605"></a>

## SStateMachineInputPin::GetDefaultValueWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineInputPin.cpp, строка 24 · function

```
TSharedRef<SWidget> SStateMachineInputPin::GetDefaultValueWidget()
```

AST · строки 24–27

```
26 Возвращает SNullWidget::NullWidget
```

<a id="sym-1001606"></a>

## SStateMachineInputPin::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineInputPin.h, строка 10 · function

```
SStateMachineInputPin::SLATE_BEGIN_ARGS(SStateMachineInputPin)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1001607"></a>

## SStateMachineInputPin::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineInputPin.h, строка 11 · prototype

```
SStateMachineInputPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001608"></a>

## SStateMachineInputPin::GetDefaultValueWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineInputPin.h, строка 16 · prototype

```
TSharedRef<SWidget> SStateMachineInputPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001605)

Комментарий исходника

```
Begin SGraphPin interface
```

<a id="sym-1001609"></a>

## SStateMachineOutputPin::Construct

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineOutputPin.cpp, строка 11 · function

```
void SStateMachineOutputPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 11–30

```
13 Вызывает this->SetCursor( EMouseCursor::Default )
15 Записывает в bShowLabel значение true
17 Записывает в GraphPinObj значение InPin
18 Вызывает check(GraphPinObj != NULL)
20 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
21 Вызывает check(Schema)
24 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( this, &SStateMachineOutputPin::GetPinBorder ) .BorderBackgroundColor( this, &SStateMachineOutputPin::GetPinColor ) .OnMouseButtonDown( this, &SStateMachineOutputPin::OnPinMouseDown ) .Cursor( this, &SStateMachineOutputPin::GetPinCursor ) )
```

<a id="sym-1001610"></a>

## SStateMachineOutputPin::GetDefaultValueWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineOutputPin.cpp, строка 32 · function

```
TSharedRef<SWidget> SStateMachineOutputPin::GetDefaultValueWidget()
```

Возвращает результат SNew с аргументами STextBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает SNew(STextBlock)
```

<a id="sym-1001611"></a>

## SStateMachineOutputPin::GetPinBorder

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineOutputPin.cpp, строка 37 · function

```
const FSlateBrush * SStateMachineOutputPin::GetPinBorder() const
```

AST · строки 37–75

```
39 Объявляет — UEdGraphNode* Node = GraphPinObj->GetOwningNode();
40 Если (Node)
42   Если (Node->IsA<UAnimStateAliasNode>())
44     Возвращает ( IsHovered() ) ? FAppStyle::GetBrush( TEXT("Graph.AnimAliasNode.Pin.BackgroundHovered") ) : FAppStyle::GetBrush( TEXT("Graph.AnimStateNode.Pin.Background") )
48   Иначе
48     Если (Node->IsA<UAnimStateConduitNode>() || Node->IsA<UAnimStateEntryNode>())
50       Возвращает ( IsHovered() ) ? FAppStyle::GetBrush( TEXT("Graph.AnimConduitNode.Pin.BackgroundHovered") ) : FAppStyle::GetBrush( TEXT("Graph.AnimStateNode.Pin.Background") )
56 Объявляет — bool bAliasHovered = false;
57 Если (UAnimStateNode* StateNode = Cast<UAnimStateNode>(Node))
59   Объявляет — const TSharedPtr<SGraphNode> OwnerNode = OwnerNodePtr.Pin();
60   Если (OwnerNode.IsValid())
62     Если (UAnimStateAliasNode* HoveredAlias = Cast<UAnimStateAliasNode>(OwnerNode->GetOwnerPanel()->GetCurrentHoveredNode()))
64       Если (HoveredAlias->bGlobalAlias || HoveredAlias->GetAliasedStates().Contains(StateNode))
66         Записывает в bAliasHovered значение true
72 Возвращает ( IsHovered() || bAliasHovered ) ? FAppStyle::GetBrush( TEXT("Graph.AnimStateNode.Pin.BackgroundHovered") ) : FAppStyle::GetBrush( TEXT("Graph.AnimStateNode.Pin.Background") )
```

<a id="sym-1001612"></a>

## SStateMachineOutputPin::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineOutputPin.h, строка 10 · function

```
SStateMachineOutputPin::SLATE_BEGIN_ARGS(SStateMachineOutputPin)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1001613"></a>

## SStateMachineOutputPin::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineOutputPin.h, строка 11 · prototype

```
SStateMachineOutputPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001614"></a>

## SStateMachineOutputPin::GetDefaultValueWidget

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineOutputPin.h, строка 16 · prototype

```
TSharedRef<SWidget> SStateMachineOutputPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001610)

Комментарий исходника

```
Begin SGraphPin interface
```

<a id="sym-1001615"></a>

## SStateMachineOutputPin::GetPinBorder

Source/Editor/AnimationBlueprintEditor/Private/AnimationStateNodes/SStateMachineOutputPin.h, строка 19 · prototype

```
const FSlateBrush * SStateMachineOutputPin::GetPinBorder() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001611)

<a id="sym-1001616"></a>

## SBlendSpaceDocumentTab::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 69 · function

```
SBlendSpaceDocumentTab::SLATE_BEGIN_ARGS(SBlendSpaceDocumentTab)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1001617"></a>

## SBlendSpaceDocumentTab::SLATE_DEFAULT_SLOT

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 71 · function

```
SBlendSpaceDocumentTab::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 71–83

```
77 Записывает в BlendSpaceGraph значение InBlendSpaceGraph
79 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1001618"></a>

## FBlendSpaceDocumentTabFactory::FBlendSpaceDocumentTabFactory

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 88 · function

```
FBlendSpaceDocumentTabFactory::FBlendSpaceDocumentTabFactory(TSharedPtr<FAnimationBlueprintEditor> InBlueprintEditorPtr)
```

AST · строки 88–92

```
89 Инициализирует — : FDocumentTabFactory(BlendSpaceEditorID, InBlueprintEditorPtr) , BlueprintEditorPtr(InBlueprintEditorPtr)
91 Пустое тело функции.
```

<a id="sym-1001619"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 94 · function

```
TSharedRef<SWidget> FBlendSpaceDocumentTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 94–342

```
96 Объявляет — UBlendSpaceGraph* BlendSpaceGraph = FTabPayload_BlendSpaceGraph::GetBlendSpaceGraph(Info.Payload);
98 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
100 Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter());
102 Объявляет — FBlendSpaceEditorArgs Args;
104 Записывает в Args.OnBlendSpaceCanvasDoubleClicked значение FOnBlendSpaceCanvasDoubleClicked::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]() { UBlueprintEditorSettings const* Settings = GetDefault<UBlueprintEditorSettings>(); if (Settings->bDoubleClickNavigatesToParent) { if(BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); BlueprintEditorPtr.Pin()->JumpToHyperlink(BlendSpaceNode->GetOuter(), false); } } })
117 Записывает в Args.OnBlendSpaceNavigateUp значение FOnBlendSpaceNavigateUp::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]() { if(BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); BlueprintEditorPtr.Pin()->JumpToHyperlink(BlendSpaceNode->GetOuter(), false); } })
126 Записывает в Args.OnBlendSpaceNavigateDown значение FOnBlendSpaceNavigateDown::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]() { if(BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); TArrayView<UEdGraph* const> Graphs = BlendSpaceNode->GetGraphs(); if (Graphs.Num() > 1) { // Display a child jump list FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection("NavigateToGraph", LOCTEXT("ChildGraphPickerDesc", "Navigate to graph")); TArray<const UEdGraph*> SortedGraphs(Graphs); SortedGraphs.Sort([](const UEdGraph& A, const UEdGraph& B) { return FBlueprintEditor::GetGraphDisplayName(&A).CompareToCaseIgnored(FBlueprintEditor::GetGraphDisplayName(&B)) < 0; }); for (const UEdGraph* Graph : SortedGraphs) { MenuBuilder.AddMenuEntry( BlueprintEditorPtr.Pin()->GetGraphDisplayName(Graph), LOCTEXT("ChildGraphPickerTooltip", "Pick the graph to enter"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this,Graph]() { BlueprintEditorPtr.Pin()->OpenDocument(Graph, FDocumentTracker::NavigatingCurrentDocument); }), FCanExecuteAction())); } MenuBuilder.EndSection(); FSlateApplication::Get().PushMenu( BlueprintEditorPtr.Pin()->GetToolkitHost()->GetParentWidget(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), // summon location FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) ); } else if (Graphs.Num() == 1) { BlueprintEditorPtr.Pin()->JumpToHyperlink(Graphs[0], false); } } })
172 Записывает в Args.OnBlendSpaceSampleDoubleClicked значение FOnBlendSpaceSampleDoubleClicked::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](int32 InSampleIndex) { if(BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); if(BlendSpaceNode->GetGraphs().IsValidIndex(InSampleIndex)) { BlueprintEditorPtr.Pin()->JumpToHyperlink(BlendSpaceNode->GetGraphs()[InSampleIndex], false); } } })
184 Записывает в Args.OnBlendSpaceSampleAdded значение FOnBlendSpaceSampleAdded::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](UAnimSequence* InSequence, const FVector& InSamplePoint, bool bRunAnalysis) -> int32 { int32 Index = INDEX_NONE; if(WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); UAnimationBlendSpaceSampleGraph* NewGraph = BlendSpaceNode->AddGraph(TEXT("NewSample"), InSequence); Index = BlendSpaceNode->GetSampleIndex(NewGraph); BlueprintEditorPtr.Pin()->RefreshMyBlueprint(); BlueprintEditorPtr.Pin()->RenameNewlyAddedAction(NewGraph->GetFName()); } return Index; })
198 Записывает в Args.OnBlendSpaceSampleRemoved значение FOnBlendSpaceSampleRemoved::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](int32 InSampleIndex) { if(WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); BlendSpaceNode->RemoveGraph(InSampleIndex); BlueprintEditorPtr.Pin()->RefreshMyBlueprint(); } })
208 Записывает в Args.OnBlendSpaceSampleReplaced значение FOnBlendSpaceSampleReplaced::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](int32 InSampleIndex, UAnimSequence* InSequence) { if(WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); BlendSpaceNode->ReplaceGraph(InSampleIndex, InSequence); BlueprintEditorPtr.Pin()->RefreshMyBlueprint(); } })
218 Записывает в Args.OnGetBlendSpaceSampleName значение FOnGetBlendSpaceSampleName::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](int32 InSampleIndex) -> FName { if(WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); return BlendSpaceNode->GetGraphs()[InSampleIndex]->GetFName(); } return NAME_None; })
229 Записывает в Args.OnExtendSampleTooltip значение FOnExtendBlendSpaceSampleTooltip::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](int32 InSampleIndex) -> TSharedRef<SWidget> { if(WeakBlendSpaceNode.Get()) { UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get(); if(BlendSpaceNode->GetGraphs().IsValidIndex(InSampleIndex)) { return SNew(SGraphPreviewer, BlendSpaceNode->GetGraphs()[InSampleIndex]) .CornerOverlayText(LOCTEXT("SampleGraphOverlay", "ANIMATION")) .ShowGraphStateOverlay(false); } } return SNullWidget::NullWidget; })
245 Записывает в Args.PreviewPosition значение MakeAttributeLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]() { if(WeakBlendSpaceNode.Get()) { if (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(WeakBlendSpaceNode.Get())) { if (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged()) { if (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(ActiveObject->GetClass())) { if(int32* NodeIndexPtr = Class->GetAnimBlueprintDebugData().NodePropertyToIndexMap.Find(WeakBlendSpaceNode)) { int32 AnimNodeIndex = *NodeIndexPtr; // reverse node index temporarily because of a bug in NodeGuidToIndexMap AnimNodeIndex = Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1; if (FAnimBlueprintDebugData::FBlendSpacePlayerRecord* DebugInfo = Class->GetAnimBlueprintDebugData().BlendSpacePlayerRecordsThisFrame.FindByPredicate( [AnimNodeIndex](const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord){ return InRecord.NodeID == AnimNodeIndex; })) { return DebugInfo->Position; } } } } } } return FVector::ZeroVector; })
275 Записывает в Args.PreviewFilteredPosition значение MakeAttributeLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]() { if (WeakBlendSpaceNode.Get()) { if (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(WeakBlendSpaceNode.Get())) { if (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged()) { if (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(ActiveObject->GetClass())) { if (int32* NodeIndexPtr = Class->GetAnimBlueprintDebugData().NodePropertyToIndexMap.Find(WeakBlendSpaceNode)) { int32 AnimNodeIndex = *NodeIndexPtr; // reverse node index temporarily because of a bug in NodeGuidToIndexMap AnimNodeIndex = Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1; if (FAnimBlueprintDebugData::FBlendSpacePlayerRecord* DebugInfo = Class->GetAnimBlueprintDebugData().BlendSpacePlayerRecordsThisFrame.FindByPredicate( [AnimNodeIndex](const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord) { return InRecord.NodeID == AnimNodeIndex; })) { return DebugInfo->FilteredPosition; } } } } } } return FVector::ZeroVector; })
305 Записывает в Args.OnSetPreviewPosition значение FOnSetBlendSpacePreviewPosition::CreateLambda([this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)](FVector InPreviewPosition) { if(WeakBlendSpaceNode.Get()) { if (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(WeakBlendSpaceNode.Get())) { if (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged()) { if (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(ActiveObject->GetClass())) { if(FAnimNode_BlendSpaceGraphBase* BlendSpaceGraphNode = Class->GetPropertyInstance<FAnimNode_BlendSpaceGraphBase>(ActiveObject, WeakBlendSpaceNode.Get())) { BlendSpaceGraphNode->SetPreviewPosition(InPreviewPosition); } } } } } })
325 Записывает в Args.StatusBarName значение TEXT("AssetEditor.AnimationBlueprintEditor.MainMenu")
327 Возвращает SNew(SBlendSpaceDocumentTab, BlendSpaceGraph) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ BlueprintEditorPtr.Pin()->CreateGraphTitleBarWidget(Info.TabInfo.ToSharedRef(), BlendSpaceGraph) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ PersonaModule.CreateBlendSpaceEditWidget(BlendSpaceGraph->BlendSpace, Args) ] ]
```

<a id="sym-1001620"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000102

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 105 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000102()
```

Лямбда AST · строки 105–115

```
104 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
106 Объявляет — UBlueprintEditorSettings const* Settings = GetDefault<UBlueprintEditorSettings>();
107 Если (Settings->bDoubleClickNavigatesToParent)
109   Если (BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get())
111     Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
112     Вызывает BlueprintEditorPtr.Pin()->JumpToHyperlink(BlendSpaceNode->GetOuter(), false)
```

<a id="sym-1001621"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000202

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 118 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000202()
```

Лямбда AST · строки 118–124

```
117 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
119 Если (BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get())
121   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
122   Вызывает BlueprintEditorPtr.Pin()->JumpToHyperlink(BlendSpaceNode->GetOuter(), false)
```

<a id="sym-1001622"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000302

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 127 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000302()
```

Лямбда AST · строки 127–170

```
126 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
128 Если (BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get())
130   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
131   Объявляет — TArrayView<UEdGraph* const> Graphs = BlendSpaceNode->GetGraphs();
132   Если (Graphs.Num() > 1)
135     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
136     Вызывает MenuBuilder.BeginSection("NavigateToGraph", LOCTEXT("ChildGraphPickerDesc", "Navigate to graph"))
138     Объявляет — TArray<const UEdGraph*> SortedGraphs(Graphs);
139     Вызывает SortedGraphs.Sort([](const UEdGraph& A, const UEdGraph& B) { return FBlueprintEditor::GetGraphDisplayName(&A).CompareToCaseIgnored(FBlueprintEditor::GetGraphDisplayName(&B)) < 0; })
141     Перебор — for (const UEdGraph* Graph : SortedGraphs)
143       Вызывает MenuBuilder.AddMenuEntry( BlueprintEditorPtr.Pin()->GetGraphDisplayName(Graph), LOCTEXT("ChildGraphPickerTooltip", "Pick the graph to enter"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this,Graph]() { BlueprintEditorPtr.Pin()->OpenDocument(Graph, FDocumentTracker::NavigatingCurrentDocument); }), FCanExecuteAction()))
155     Вызывает MenuBuilder.EndSection()
157     Вызывает FSlateApplication::Get().PushMenu( BlueprintEditorPtr.Pin()->GetToolkitHost()->GetParentWidget(), FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), // summon location FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
165   Иначе
165     Если (Graphs.Num() == 1)
167       Вызывает BlueprintEditorPtr.Pin()->JumpToHyperlink(Graphs[0], false)
```

<a id="sym-1001623"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000302::__anonab3631000402

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 139 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000302::__anonab3631000402(const UEdGraph& A, const UEdGraph& B)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Возвращает FBlueprintEditor::GetGraphDisplayName(&A).CompareToCaseIgnored(FBlueprintEditor::GetGraphDisplayName(&B)) < 0
```

<a id="sym-1001624"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000302::__anonab3631000502

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 150 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000302::__anonab3631000502()
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [this,Graph]
151 Вызывает BlueprintEditorPtr.Pin()->OpenDocument(Graph, FDocumentTracker::NavigatingCurrentDocument)
```

<a id="sym-1001625"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000602

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 173 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000602(int32 InSampleIndex)
```

Лямбда AST · строки 173–182

```
172 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
174 Если (BlueprintEditorPtr.IsValid() && WeakBlendSpaceNode.Get())
176   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
177   Если (BlendSpaceNode->GetGraphs().IsValidIndex(InSampleIndex))
179     Вызывает BlueprintEditorPtr.Pin()->JumpToHyperlink(BlendSpaceNode->GetGraphs()[InSampleIndex], false)
```

<a id="sym-1001626"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000702

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 185 · function

```
int32 FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000702(UAnimSequence* InSequence, const FVector& InSamplePoint, bool bRunAnalysis)
```

Лямбда AST · строки 185–196

```
184 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
186 Объявляет — int32 Index = INDEX_NONE;
187 Если (WeakBlendSpaceNode.Get())
189   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
190   Объявляет — UAnimationBlendSpaceSampleGraph* NewGraph = BlendSpaceNode->AddGraph(TEXT("NewSample"), InSequence);
191   Записывает в Index значение BlendSpaceNode->GetSampleIndex(NewGraph)
192   Вызывает BlueprintEditorPtr.Pin()->RefreshMyBlueprint()
193   Вызывает BlueprintEditorPtr.Pin()->RenameNewlyAddedAction(NewGraph->GetFName())
195 Возвращает Index
```

<a id="sym-1001627"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000802

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 199 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000802(int32 InSampleIndex)
```

Лямбда AST · строки 199–206

```
198 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
200 Если (WeakBlendSpaceNode.Get())
202   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
203   Вызывает BlendSpaceNode->RemoveGraph(InSampleIndex)
204   Вызывает BlueprintEditorPtr.Pin()->RefreshMyBlueprint()
```

<a id="sym-1001628"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000902

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 209 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000902(int32 InSampleIndex, UAnimSequence* InSequence)
```

Лямбда AST · строки 209–216

```
208 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
210 Если (WeakBlendSpaceNode.Get())
212   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
213   Вызывает BlendSpaceNode->ReplaceGraph(InSampleIndex, InSequence)
214   Вызывает BlueprintEditorPtr.Pin()->RefreshMyBlueprint()
```

<a id="sym-1001629"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000a02

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 219 · function

```
FName FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000a02(int32 InSampleIndex)
```

Лямбда AST · строки 219–227

```
218 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
220 Если (WeakBlendSpaceNode.Get())
222   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
223   Возвращает BlendSpaceNode->GetGraphs()[InSampleIndex]->GetFName()
226 Возвращает NAME_None
```

<a id="sym-1001630"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000b02

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 230 · function

```
TSharedRef<SWidget> FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000b02(int32 InSampleIndex)
```

Лямбда AST · строки 230–243

```
229 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
231 Если (WeakBlendSpaceNode.Get())
233   Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceNode = WeakBlendSpaceNode.Get();
234   Если (BlendSpaceNode->GetGraphs().IsValidIndex(InSampleIndex))
236     Возвращает SNew(SGraphPreviewer, BlendSpaceNode->GetGraphs()[InSampleIndex]) .CornerOverlayText(LOCTEXT("SampleGraphOverlay", "ANIMATION")) .ShowGraphStateOverlay(false)
242 Возвращает SNullWidget::NullWidget
```

<a id="sym-1001631"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000c02

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 246 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000c02()
```

Лямбда AST · строки 246–273

```
245 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
247 Если (WeakBlendSpaceNode.Get())
249   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(WeakBlendSpaceNode.Get()))
251     Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
253       Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(ActiveObject->GetClass()))
255         Если (int32* NodeIndexPtr = Class->GetAnimBlueprintDebugData().NodePropertyToIndexMap.Find(WeakBlendSpaceNode))
257           Объявляет — int32 AnimNodeIndex = *NodeIndexPtr;
259           Записывает в AnimNodeIndex значение Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1
261           Если (FAnimBlueprintDebugData::FBlendSpacePlayerRecord* DebugInfo = Class->GetAnimBlueprintDebugData().BlendSpacePlayerRecordsThisFrame.FindByPredicate( [AnimNodeIndex](const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord){ return InRecord.NodeID == AnimNodeIndex; }))
264             Возвращает DebugInfo->Position
272 Возвращает FVector::ZeroVector
```

<a id="sym-1001632"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000c02::__anonab3631000d02

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 262 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000c02::__anonab3631000d02(const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [AnimNodeIndex]
262 Возвращает InRecord.NodeID == AnimNodeIndex
```

<a id="sym-1001633"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000e02

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 276 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000e02()
```

Лямбда AST · строки 276–303

```
275 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
277 Если (WeakBlendSpaceNode.Get())
279   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(WeakBlendSpaceNode.Get()))
281     Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
283       Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(ActiveObject->GetClass()))
285         Если (int32* NodeIndexPtr = Class->GetAnimBlueprintDebugData().NodePropertyToIndexMap.Find(WeakBlendSpaceNode))
287           Объявляет — int32 AnimNodeIndex = *NodeIndexPtr;
289           Записывает в AnimNodeIndex значение Class->GetAnimNodeProperties().Num() - AnimNodeIndex - 1
291           Если (FAnimBlueprintDebugData::FBlendSpacePlayerRecord* DebugInfo = Class->GetAnimBlueprintDebugData().BlendSpacePlayerRecordsThisFrame.FindByPredicate( [AnimNodeIndex](const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord) { return InRecord.NodeID == AnimNodeIndex; }))
294             Возвращает DebugInfo->FilteredPosition
302 Возвращает FVector::ZeroVector
```

<a id="sym-1001634"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000e02::__anonab3631000f02

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 292 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631000e02::__anonab3631000f02(const FAnimBlueprintDebugData::FBlendSpacePlayerRecord& InRecord)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — [AnimNodeIndex]
292 Возвращает InRecord.NodeID == AnimNodeIndex
```

<a id="sym-1001635"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631001002

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 306 · function

```
FBlendSpaceDocumentTabFactory::CreateTabBody::__anonab3631001002(FVector InPreviewPosition)
```

Лямбда AST · строки 306–323

```
305 Захват лямбды — [this, WeakBlendSpaceNode = TWeakObjectPtr<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceNode)]
307 Если (WeakBlendSpaceNode.Get())
309   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(WeakBlendSpaceNode.Get()))
311     Если (UObject* ActiveObject = Blueprint->GetObjectBeingDebugged())
313       Если (UAnimBlueprintGeneratedClass* Class = Cast<UAnimBlueprintGeneratedClass>(ActiveObject->GetClass()))
315         Если (FAnimNode_BlendSpaceGraphBase* BlendSpaceGraphNode = Class->GetPropertyInstance<FAnimNode_BlendSpaceGraphBase>(ActiveObject, WeakBlendSpaceNode.Get()))
317           Вызывает BlendSpaceGraphNode->SetPreviewPosition(InPreviewPosition)
```

<a id="sym-1001636"></a>

## FBlendSpaceDocumentTabFactory::GetTabIcon

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 344 · function

```
const FSlateBrush * FBlendSpaceDocumentTabFactory::GetTabIcon(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 344–356

```
346 Объявляет — UBlendSpaceGraph* BlendSpaceGraph = FTabPayload_BlendSpaceGraph::GetBlendSpaceGraph(Info.Payload);
348 Если (UBlendSpace1D* BlendSpace1D = Cast<UBlendSpace1D>(BlendSpaceGraph->BlendSpace))
350   Возвращает FAppStyle::GetBrush("ClassIcon.BlendSpace1D")
352 Иначе
354   Возвращает FAppStyle::GetBrush("ClassIcon.BlendSpace")
```

<a id="sym-1001637"></a>

## FBlendSpaceDocumentTabFactory::IsPayloadSupported

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 358 · function

```
bool FBlendSpaceDocumentTabFactory::IsPayloadSupported(TSharedRef<FTabPayload> Payload) const
```

AST · строки 358–361

```
360 Возвращает (Payload->PayloadType == UBlendSpaceGraph::StaticClass()->GetFName() && Payload->IsValid())
```

<a id="sym-1001638"></a>

## FBlendSpaceDocumentTabFactory::IsPayloadValid

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 363 · function

```
bool FBlendSpaceDocumentTabFactory::IsPayloadValid(TSharedRef<FTabPayload> Payload) const
```

AST · строки 363–370

```
365 Если (Payload->PayloadType == UBlendSpaceGraph::StaticClass()->GetFName())
367   Возвращает Payload->IsValid()
369 Возвращает false
```

<a id="sym-1001639"></a>

## FBlendSpaceDocumentTabFactory::ConstructTabName

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 372 · function

```
TAttribute<FText> FBlendSpaceDocumentTabFactory::ConstructTabName(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 372–382

```
374 Вызывает check(Info.Payload.IsValid())
376 Объявляет — UBlendSpaceGraph* BlendSpaceGraph = FTabPayload_BlendSpaceGraph::GetBlendSpaceGraph(Info.Payload);
378 Возвращает MakeAttributeLambda([WeakBlendSpace = TWeakObjectPtr<UBlendSpace>(BlendSpaceGraph->BlendSpace)]() { return WeakBlendSpace.Get() ? FText::FromName(WeakBlendSpace->GetFName()) : FText::GetEmpty(); })
```

<a id="sym-1001640"></a>

## FBlendSpaceDocumentTabFactory::ConstructTabName::__anonab3631001102

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 379 · function

```
FBlendSpaceDocumentTabFactory::ConstructTabName::__anonab3631001102()
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [WeakBlendSpace = TWeakObjectPtr<UBlendSpace>(BlendSpaceGraph->BlendSpace)]
380 Возвращает WeakBlendSpace.Get() ? FText::FromName(WeakBlendSpace->GetFName()) : FText::GetEmpty()
```

<a id="sym-1001641"></a>

## FBlendSpaceDocumentTabFactory::OnTabActivated

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 384 · function

```
void FBlendSpaceDocumentTabFactory::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 384–394

```
386 Объявляет — TSharedRef<SBlendSpaceDocumentTab> BlendSpaceDocumentTab = StaticCastSharedRef<SBlendSpaceDocumentTab>(Tab->GetContent());
387 Если (UBlendSpaceGraph* BlendSpaceGraph = BlendSpaceDocumentTab->BlendSpaceGraph.Get())
389   Если (TSharedPtr<FAnimationBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin())
391     Вызывает BlueprintEditor->SetDetailObject(BlendSpaceGraph)
```

<a id="sym-1001642"></a>

## FBlendSpaceDocumentTabFactory::OnTabForegrounded

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.cpp, строка 396 · function

```
void FBlendSpaceDocumentTabFactory::OnTabForegrounded(TSharedPtr<SDockTab> Tab) const
```

AST · строки 396–406

```
398 Объявляет — TSharedRef<SBlendSpaceDocumentTab> BlendSpaceDocumentTab = StaticCastSharedRef<SBlendSpaceDocumentTab>(Tab->GetContent());
399 Если (UBlendSpaceGraph* BlendSpaceGraph = BlendSpaceDocumentTab->BlendSpaceGraph.Get())
401   Если (TSharedPtr<FAnimationBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin())
403     Вызывает BlueprintEditor->SetDetailObject(BlendSpaceGraph)
```

<a id="sym-1001643"></a>

## FBlendSpaceDocumentTabFactory::FBlendSpaceDocumentTabFactory

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 18 · prototype

```
FBlendSpaceDocumentTabFactory::FBlendSpaceDocumentTabFactory(TSharedPtr<FAnimationBlueprintEditor> InBlueprintEditorPtr)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001618)

<a id="sym-1001644"></a>

## FBlendSpaceDocumentTabFactory::CreateTabBody

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 22 · prototype

```
TSharedRef<SWidget> FBlendSpaceDocumentTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001619)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-1001645"></a>

## FBlendSpaceDocumentTabFactory::GetTabIcon

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 23 · prototype

```
const FSlateBrush * FBlendSpaceDocumentTabFactory::GetTabIcon(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001636)

<a id="sym-1001646"></a>

## FBlendSpaceDocumentTabFactory::IsPayloadSupported

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 24 · prototype

```
bool FBlendSpaceDocumentTabFactory::IsPayloadSupported(TSharedRef<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001637)

<a id="sym-1001647"></a>

## FBlendSpaceDocumentTabFactory::IsPayloadValid

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 25 · prototype

```
bool FBlendSpaceDocumentTabFactory::IsPayloadValid(TSharedRef<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001638)

<a id="sym-1001648"></a>

## FBlendSpaceDocumentTabFactory::ConstructTabName

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 26 · prototype

```
TAttribute<FText> FBlendSpaceDocumentTabFactory::ConstructTabName(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001639)

<a id="sym-1001649"></a>

## FBlendSpaceDocumentTabFactory::OnTabActivated

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 27 · prototype

```
void FBlendSpaceDocumentTabFactory::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001641)

<a id="sym-1001650"></a>

## FBlendSpaceDocumentTabFactory::OnTabForegrounded

Source/Editor/AnimationBlueprintEditor/Private/BlendSpaceDocumentTabFactory.h, строка 28 · prototype

```
void FBlendSpaceDocumentTabFactory::OnTabForegrounded(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001642)

<a id="sym-1001651"></a>

## FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 35 · function

```
FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 35–40

```
36 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , GraphObj(InGraphObj)
39 Записывает в ArrowImage значение FAppStyle::GetBrush( TEXT("Graph.AnimStateNode.ConnectionArrow") )
```

<a id="sym-1001652"></a>

## FStateMachineConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 42 · function

```
void FStateMachineConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 42–69

```
44 Записывает в Params.AssociatedPin1 значение OutputPin
45 Записывает в Params.AssociatedPin2 значение InputPin
46 Записывает в Params.WireThickness значение 1.5f
48 Если (InputPin)
50   Если (UAnimStateTransitionNode* TransNode = Cast<UAnimStateTransitionNode>(InputPin->GetOwningNode()))
52     Объявляет — const bool IsInputPinHovered = HoveredPins.Contains(InputPin);
53     Записывает в Params.WireColor значение SGraphNodeAnimTransition::StaticGetTransitionColor(TransNode, IsInputPinHovered).GetSpecifiedColor()
54     Записывает в Params.bUserFlag1 значение TransNode->Bidirectional
58 Объявляет — const bool bDeemphasizeUnhoveredPins = HoveredPins.Num() > 0;
59 Если (bDeemphasizeUnhoveredPins && !Params.bUserFlag2)
61   Вызывает ApplyHoverDeemphasis(OutputPin, InputPin, /*inout*/ Params.WireThickness, /*inout*/ Params.WireColor)
65 Если (Params.bUserFlag2)
67   Записывает в Params.WireColor.A значение 0.5f
```

<a id="sym-1001653"></a>

## FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 71 · function

```
void FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

AST · строки 71–103

```
80 Если (UAnimStateEntryNode* EntryNode = Cast<UAnimStateEntryNode>(OutputPin->GetOwningNode()))
82   Записывает в StartWidgetGeometry значение PinGeometries->Find(OutputPinWidget)
84   Объявляет — UAnimStateNodeBase* State = CastChecked<UAnimStateNodeBase>(InputPin->GetOwningNode());
85   Объявляет — int32 StateIndex = NodeWidgetMap.FindChecked(State);
86   Записывает в EndWidgetGeometry значение &(ArrangedNodes[StateIndex])
88 Иначе
88   Если (UAnimStateTransitionNode* TransNode = Cast<UAnimStateTransitionNode>(InputPin->GetOwningNode()))
90     Объявляет — UAnimStateNodeBase* PrevState = TransNode->GetPreviousState();
91     Объявляет — UAnimStateNodeBase* NextState = TransNode->GetNextState();
92     Если ((PrevState != NULL) && (NextState != NULL))
94       Объявляет — int32* PrevNodeIndex = NodeWidgetMap.Find(PrevState);
95       Объявляет — int32* NextNodeIndex = NodeWidgetMap.Find(NextState);
96       Если ((PrevNodeIndex != NULL) && (NextNodeIndex != NULL))
98         Записывает в StartWidgetGeometry значение &(ArrangedNodes[*PrevNodeIndex])
99         Записывает в EndWidgetGeometry значение &(ArrangedNodes[*NextNodeIndex])
```

<a id="sym-1001654"></a>

## FStateMachineConnectionDrawingPolicy::Draw

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 105 · function

```
void FStateMachineConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 105–118

```
108 Вызывает NodeWidgetMap.Empty()
109 Цикл — for (int32 NodeIndex = 0; NodeIndex < ArrangedNodes.Num(); ++NodeIndex)
111   Объявляет — FArrangedWidget& CurWidget = ArrangedNodes[NodeIndex];
112   Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(CurWidget.Widget);
113   Вызывает NodeWidgetMap.Add(ChildNode->GetNodeObj(), NodeIndex)
117 Вызывает FConnectionDrawingPolicy::Draw(InPinGeometries, ArrangedNodes)
```

<a id="sym-1001655"></a>

## FStateMachineConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 120 · function

```
void FStateMachineConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

AST · строки 120–134

```
122 Объявляет — FConnectionParams Params;
123 Записывает в Params.bUserFlag2 значение true
124 Объявляет — UEdGraphPin* InputPin = Pin->Direction == EGPD_Input ? Pin : nullptr;
125 Объявляет — UEdGraphPin* OutputPin = Pin->Direction == EGPD_Output ? Pin : nullptr;
126 Вызывает DetermineWiringStyle(InputPin, OutputPin, /*inout*/ Params)
128 Объявляет — const FVector2f SeedPoint = Pin->Direction == EGPD_Input ? StartPoint : EndPoint;
129 Объявляет — const FVector2f AdjustedSeedPoint = FGeometryHelper::FindClosestPointOnGeom(PinGeometry, SeedPoint);
130 Объявляет — const FVector2f AdjustedStartPoint = Pin->Direction == EGPD_Input ? StartPoint : AdjustedSeedPoint;
131 Объявляет — const FVector2f AdjustedEndPoint = Pin->Direction == EGPD_Input ? AdjustedSeedPoint : EndPoint;
133 Вызывает DrawSplineWithArrow(AdjustedStartPoint, AdjustedEndPoint, Params)
```

<a id="sym-1001656"></a>

## FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 137 · function

```
void FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartAnchorPoint,const FVector2f & EndAnchorPoint,const FConnectionParams & Params)
```

AST · строки 137–146

```
139 Вызывает Internal_DrawLineWithArrow(StartAnchorPoint, EndAnchorPoint, Params)
142 Если (Params.bUserFlag1)
144   Вызывает Internal_DrawLineWithArrow(EndAnchorPoint, StartAnchorPoint, Params)
```

<a id="sym-1001657"></a>

## FStateMachineConnectionDrawingPolicy::Internal_DrawLineWithArrow

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 148 · function

```
void FStateMachineConnectionDrawingPolicy::Internal_DrawLineWithArrow(const FVector2f & StartAnchorPoint,const FVector2f & EndAnchorPoint,const FConnectionParams & Params)
```

AST · строки 148–274

```
150 Объявляет — const float LineSeparationAmount = 6.0f * ZoomFactor;
152 Объявляет — const FVector2f DeltaPos = EndAnchorPoint - StartAnchorPoint;
153 Объявляет — const FVector2f UnitDelta = DeltaPos.GetSafeNormal();
154 Объявляет — const FVector2f Normal = FVector2f(DeltaPos.Y, -DeltaPos.X).GetSafeNormal();
157 Объявляет — const FVector2f DirectionBias = Normal * LineSeparationAmount;
158 Объявляет — const FVector2f LengthBias = ArrowRadius.X * UnitDelta;
159 Объявляет — const FVector2f StartPoint = StartAnchorPoint + DirectionBias + LengthBias;
160 Объявляет — const FVector2f EndPoint = EndAnchorPoint + DirectionBias - LengthBias;
161 Объявляет — FLinearColor ArrowHeadColor = Params.WireColor;
165 Вызывает DrawConnection(WireLayerID, StartPoint, EndPoint - (LengthBias * 0.8f), Params)
167 Объявляет — const FVector2f ArrowDrawPos = EndPoint - ArrowRadius;
168 Объявляет — const double AngleInRadians = FMath::Atan2(DeltaPos.Y, DeltaPos.X);
171 Объявляет — bool bStartHovered = false;
172 Объявляет — bool bEndHovered = false;
173 Объявляет — const FVector2f FVecMousePos = FVector2f(AbsoluteMousePosition.X, AbsoluteMousePosition.Y);
174 Объявляет — const FVector2f ClosestPoint = FMath::ClosestPointOnSegment2D(FVecMousePos, StartPoint, EndPoint);
175 Если ((ClosestPoint - FVecMousePos).Length() < RelinkHandleHoverRadius * ZoomFactor)
177   Записывает в bStartHovered значение (StartPoint - AbsoluteMousePosition).Length() < RelinkHandleHoverRadius * ZoomFactor
178   Записывает в bEndHovered значение (EndPoint - AbsoluteMousePosition).Length() < RelinkHandleHoverRadius * ZoomFactor
179   Объявляет — FVector2f HoverIndicatorPosition = bStartHovered ? StartPoint : EndPoint;
182   Объявляет — const float SquaredDistToPin1 = (Params.AssociatedPin1 != nullptr) ? (StartPoint - AbsoluteMousePosition).SizeSquared() : FLT_MAX;
183   Объявляет — const float SquaredDistToPin2 = (Params.AssociatedPin2 != nullptr) ? (EndPoint - AbsoluteMousePosition).SizeSquared() : FLT_MAX;
184   Объявляет — UEdGraphPin* Pin1 = Params.AssociatedPin1;
185   Объявляет — UEdGraphPin* Pin2 = Params.AssociatedPin2;
186   Если (Pin2)
189     Если (UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(Pin2->GetOwningNode()))
191       Записывает в Pin2 значение TransitionNode->GetNextState()->GetInputPin()
195   Если (bStartHovered)
197     Записывает в SplineOverlapResult значение FGraphSplineOverlapResult(Pin2, Pin1, FMath::Min(SquaredDistToPin1, SquaredDistToPin2), SquaredDistToPin2, SquaredDistToPin1, true)
199   Иначе
199     Если (bEndHovered)
201       Записывает в SplineOverlapResult значение FGraphSplineOverlapResult(Pin1, Pin2, FMath::Min(SquaredDistToPin1, SquaredDistToPin2), SquaredDistToPin1, SquaredDistToPin2, true)
205   Если (RelinkConnections.IsEmpty() && !Params.bUserFlag2)
207     Если (bStartHovered)
210       Объявляет — static FSlateRoundedBoxBrush RoundedBoxBrush = FSlateRoundedBoxBrush(FStyleColors::Foreground, ArrowImage->ImageSize.X * 0.5f);
212       Вызывает FSlateDrawElement::MakeBox(DrawElementsList, ArrowLayerID-1, // Draw behind the arrow FPaintGeometry(StartPoint - ArrowRadius + (LengthBias * 0.2f), ArrowImage->ImageSize * ZoomFactor, ZoomFactor), &RoundedBoxBrush, ESlateDrawEffect::None, FStyleColors::AccentOrange.GetSpecifiedColor())
219     Иначе
219       Если (bEndHovered)
222         Объявляет — static FSlateRoundedBoxBrush RoundedBoxBrush = FSlateRoundedBoxBrush(FStyleColors::Foreground, ArrowImage->ImageSize.X * 0.5f);
224         Вызывает FSlateDrawElement::MakeBox(DrawElementsList, ArrowLayerID-1, // Draw behind the arrow FPaintGeometry(EndPoint - ArrowRadius - (LengthBias * 0.2f), ArrowImage->ImageSize * ZoomFactor, ZoomFactor), &RoundedBoxBrush, ESlateDrawEffect::None, FStyleColors::AccentOrange.GetSpecifiedColor())
231         Записывает в ArrowHeadColor значение FLinearColor::Black
237 Если (!RelinkConnections.IsEmpty() && Params.bUserFlag2)
240   Объявляет — int32 NumRelinkedTransitions = 0;
241   Перебор — for (const FRelinkConnection& Connection : RelinkConnections)
243     Обновляет NumRelinkedTransitions операцией += с UAnimStateTransitionNode::GetListTransitionNodesToRelink(Connection.SourcePin, Connection.TargetPin, SelectedGraphNodes).Num()
245     Если (UAnimStateEntryNode* EntryNode = Cast<UAnimStateEntryNode>(Connection.SourcePin->GetOwningNode()))
247       Обновляет NumRelinkedTransitions операцией += с 1
251   Объявляет — const FVector2f TransitionCenter = StartAnchorPoint + DeltaPos * 0.5f;
252   Объявляет — const FVector2f TextPosition = TransitionCenter + Normal * 15.0f * ZoomFactor;
254   Вызывает FSlateDrawElement::MakeText( DrawElementsList, ArrowLayerID, FPaintGeometry(TextPosition, ArrowImage->ImageSize * ZoomFactor, ZoomFactor), FText::AsNumber(NumRelinkedTransitions), FCoreStyle::Get().GetFontStyle("SmallFont"))
263 Вызывает FSlateDrawElement::MakeRotatedBox( DrawElementsList, ArrowLayerID, FPaintGeometry(ArrowDrawPos, ArrowImage->ImageSize * ZoomFactor, ZoomFactor), ArrowImage, ESlateDrawEffect::None, static_cast<float>(AngleInRadians), TOptional<FVector2f>(), FSlateDrawElement::RelativeToElement, ArrowHeadColor )
```

<a id="sym-1001658"></a>

## FStateMachineConnectionDrawingPolicy::DrawCircle

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 276 · function

```
void FStateMachineConnectionDrawingPolicy::DrawCircle(const FVector2f & Center,float Radius,const FLinearColor & Color,const int NumLineSegments)
```

AST · строки 276–299

```
278 Вызывает TempPoints.Empty()
280 Объявляет — const float NumFloatLineSegments = (float)NumLineSegments;
281 Цикл — for (int i = 0; i <= NumLineSegments; i++)
283   Объявляет — const float Angle = (i / NumFloatLineSegments) * TWO_PI;
285   Объявляет — FVector2f PointOnCircle;
286   Записывает в PointOnCircle.X значение cosf(Angle) * Radius
287   Записывает в PointOnCircle.Y значение sinf(Angle) * Radius
288   Вызывает TempPoints.Add(PointOnCircle)
291 Вызывает FSlateDrawElement::MakeLines( DrawElementsList, ArrowLayerID + 1, FPaintGeometry(Center, FVector2f(Radius, Radius) * ZoomFactor, ZoomFactor), TempPoints, ESlateDrawEffect::None, Color )
```

<a id="sym-1001659"></a>

## FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 301 · function

```
void FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

AST · строки 301–313

```
304 Объявляет — const FVector2f StartCenter = FGeometryHelper::CenterOf(StartGeom);
305 Объявляет — const FVector2f EndCenter = FGeometryHelper::CenterOf(EndGeom);
306 Объявляет — const FVector2f SeedPoint = (StartCenter + EndCenter) * 0.5f;
309 Объявляет — const FVector2f StartAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(StartGeom, SeedPoint);
310 Объявляет — const FVector2f EndAnchorPoint = FGeometryHelper::FindClosestPointOnGeom(EndGeom, SeedPoint);
312 Вызывает DrawSplineWithArrow(StartAnchorPoint, EndAnchorPoint, Params)
```

<a id="sym-1001660"></a>

## FStateMachineConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.cpp, строка 315 · function

```
FVector2f FStateMachineConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 315–321

```
317 Объявляет — const FVector2f Delta = End - Start;
318 Объявляет — const FVector2f NormDelta = Delta.GetSafeNormal();
320 Возвращает NormDelta
```

<a id="sym-1001661"></a>

## FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 35 · prototype

```
FStateMachineConnectionDrawingPolicy::FStateMachineConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001651)

<a id="sym-1001662"></a>

## FStateMachineConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 38 · prototype

```
void FStateMachineConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001652)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-1001663"></a>

## FStateMachineConnectionDrawingPolicy::Draw

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 39 · prototype

```
void FStateMachineConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & PinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001654)

<a id="sym-1001664"></a>

## FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 40 · prototype

```
void FStateMachineConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001653)

<a id="sym-1001665"></a>

## FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 48 · prototype

```
void FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001659)

<a id="sym-1001666"></a>

## FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 49 · prototype

```
void FStateMachineConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartPoint,const FVector2f & EndPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001656)

<a id="sym-1001667"></a>

## FStateMachineConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 50 · prototype

```
void FStateMachineConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001655)

<a id="sym-1001668"></a>

## FStateMachineConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 51 · prototype

```
FVector2f FStateMachineConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001660)

<a id="sym-1001669"></a>

## FStateMachineConnectionDrawingPolicy::Internal_DrawLineWithArrow

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 55 · prototype

```
void FStateMachineConnectionDrawingPolicy::Internal_DrawLineWithArrow(const FVector2f & StartAnchorPoint,const FVector2f & EndAnchorPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001657)

<a id="sym-1001670"></a>

## FStateMachineConnectionDrawingPolicy::DrawCircle

Source/Editor/AnimationBlueprintEditor/Private/StateMachineConnectionDrawingPolicy.h, строка 58 · prototype

```
void FStateMachineConnectionDrawingPolicy::DrawCircle(const FVector2f & Center,float Radius,const FLinearColor & Color,const int NumLineSegments)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001658)

Комментарий исходника

```
Draw line-based circle (no solid filling)
```

<a id="sym-1001671"></a>

## FTabPayload_BlendSpaceGraph::Make

Source/Editor/AnimationBlueprintEditor/Private/TabPayload_BlendSpaceGraph.h, строка 14 · function

```
TSharedRef<FTabPayload_BlendSpaceGraph> FTabPayload_BlendSpaceGraph::Make(const UBlendSpaceGraph * DocumentID)
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FTabPayload_BlendSpaceGraph(const_cast<UBlendSpaceGraph*>(DocumentID)))
```

<a id="sym-1001672"></a>

## FTabPayload_BlendSpaceGraph::IsEqual

Source/Editor/AnimationBlueprintEditor/Private/TabPayload_BlendSpaceGraph.h, строка 20 · function

```
bool FTabPayload_BlendSpaceGraph::IsEqual(const TSharedRef<FTabPayload> & OtherPayload) const
```

AST · строки 20–33

```
22 Если (OtherPayload->PayloadType == PayloadType)
24   Возвращает this->DocumentID.HasSameIndexAndSerialNumber(StaticCastSharedRef<FTabPayload_BlendSpaceGraph>(OtherPayload)->DocumentID)
26 Иначе
26   Если (OtherPayload->PayloadType == NAME_Object)
28     Объявляет — TWeakObjectPtr<UObject> WeakObject = FTabPayload_UObject::CastChecked<UObject>(OtherPayload);
29     Возвращает WeakObject.HasSameIndexAndSerialNumber(DocumentID)
32 Возвращает false
```

<a id="sym-1001673"></a>

## FTabPayload_BlendSpaceGraph::IsValid

Source/Editor/AnimationBlueprintEditor/Private/TabPayload_BlendSpaceGraph.h, строка 35 · function

```
bool FTabPayload_BlendSpaceGraph::IsValid() const
```

Возвращает результат DocumentID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает DocumentID.IsValid()
```

<a id="sym-1001674"></a>

## FTabPayload_BlendSpaceGraph::~FTabPayload_BlendSpaceGraph

Source/Editor/AnimationBlueprintEditor/Private/TabPayload_BlendSpaceGraph.h, строка 40 · prototype

```
FTabPayload_BlendSpaceGraph::~FTabPayload_BlendSpaceGraph()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1001675"></a>

## FTabPayload_BlendSpaceGraph::GetBlendSpaceGraph

Source/Editor/AnimationBlueprintEditor/Private/TabPayload_BlendSpaceGraph.h, строка 43 · function

```
UBlendSpaceGraph * FTabPayload_BlendSpaceGraph::GetBlendSpaceGraph(TSharedPtr<FTabPayload> Payload)
```

AST · строки 43–48

```
45 Вызывает check((Payload.IsValid()) && (Payload->PayloadType == UBlendSpaceGraph::StaticClass()->GetFName()))
47 Возвращает StaticCastSharedPtr<FTabPayload_BlendSpaceGraph>(Payload)->DocumentID.Get(true)
```

<a id="sym-1001676"></a>

## FTabPayload_BlendSpaceGraph::FTabPayload_BlendSpaceGraph

Source/Editor/AnimationBlueprintEditor/Private/TabPayload_BlendSpaceGraph.h, строка 52 · function

```
FTabPayload_BlendSpaceGraph::FTabPayload_BlendSpaceGraph(UBlendSpaceGraph * InDocumentID)
```

AST · строки 52–56

```
53 Инициализирует — : FTabPayload(UBlendSpaceGraph::StaticClass()->GetFName()) , DocumentID(InDocumentID)
55 Пустое тело функции.
```

<a id="sym-1001677"></a>

## UAnimationBlueprintEditorSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/AnimationBlueprintEditor/Public/AnimationBlueprintEditorSettings.h, строка 33 · prototype

```
UAnimationBlueprintEditorSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateSettingsMulticaster,const UAnimationBlueprintEditorSettings *,EPropertyChangeType::Type)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettingsMulticaster,const UAnimationBlueprintEditorSettings *,EPropertyChangeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1001678"></a>

## UAnimationBlueprintEditorSettings::RegisterOnUpdateSettings

Source/Editor/AnimationBlueprintEditor/Public/AnimationBlueprintEditorSettings.h, строка 36 · function

```
FDelegateHandle UAnimationBlueprintEditorSettings::RegisterOnUpdateSettings(const FOnUpdateSettingsMulticaster::FDelegate & Delegate)
```

Возвращает результат OnSettingsChange.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает OnSettingsChange.Add(Delegate)
```

<a id="sym-1001679"></a>

## UAnimationBlueprintEditorSettings::UnregisterOnUpdateSettings

Source/Editor/AnimationBlueprintEditor/Public/AnimationBlueprintEditorSettings.h, строка 41 · function

```
void UAnimationBlueprintEditorSettings::UnregisterOnUpdateSettings(FDelegateHandle Object)
```

Передаёт управление OnSettingsChange.Remove с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает OnSettingsChange.Remove(Object)
```

<a id="sym-1001680"></a>

## UAnimationBlueprintEditorSettings::PostEditChangeProperty

Source/Editor/AnimationBlueprintEditor/Public/AnimationBlueprintEditorSettings.h, строка 48 · prototype

```
void UAnimationBlueprintEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001307)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1001681"></a>

## SAnimationGraphNode::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 41 · function

```
SAnimationGraphNode::SLATE_BEGIN_ARGS(SAnimationGraphNode)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1001682"></a>

## SAnimationGraphNode::SLATE_END_ARGS

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 42 · prototype

```
SAnimationGraphNode::SLATE_END_ARGS() const
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1001683"></a>

## SAnimationGraphNode::Construct

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 50 · prototype

```
UE_API void SAnimationGraphNode::Construct(const FArguments & InArgs,UAnimGraphNode_Base * InNode)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001326)

<a id="sym-1001684"></a>

## SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 53 · prototype

```
UE_API void SAnimationGraphNode::ReconfigurePinWidgetsForPropertyBindings(UAnimGraphNode_Base * InAnimGraphNode,TSharedRef<SGraphNode> InGraphNodeWidget,TFunctionRef<TSharedPtr<SGraphPin> (UEdGraphPin *)> InFindWidgetForPin)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001350)

Комментарий исходника

```
Tweak any created pin widgets so they respond to bindings
```

<a id="sym-1001685"></a>

## SAnimationGraphNode::CreateNodeFunctionsWidget

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 56 · prototype

```
UE_API TSharedRef<SWidget> SAnimationGraphNode::CreateNodeFunctionsWidget(UAnimGraphNode_Base * InAnimNode,TAttribute<bool> InUseLowDetail)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001344)

Комментарий исходника

```
Create below-widget controls for editing anim node functions
```

<a id="sym-1001686"></a>

## SAnimationGraphNode::CreateNodeTagWidget

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 59 · prototype

```
UE_API TSharedRef<SWidget> SAnimationGraphNode::CreateNodeTagWidget(UAnimGraphNode_Base * InAnimNode,TAttribute<bool> InUseLowDetail)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001345)

Комментарий исходника

```
Create below-widget controls for editing anim node tags
```

<a id="sym-1001687"></a>

## SAnimationGraphNode::Tick

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 63 · prototype

```
UE_API void SAnimationGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001328)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1001688"></a>

## SAnimationGraphNode::GetOverlayWidgets

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 67 · prototype

```
UE_API TArray<FOverlayWidgetInfo> SAnimationGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001329)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1001689"></a>

## SAnimationGraphNode::CreateTitleWidget

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 68 · prototype

```
UE_API TSharedRef<SWidget> SAnimationGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001330)

<a id="sym-1001690"></a>

## SAnimationGraphNode::GetNodeInfoPopups

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 69 · prototype

```
UE_API void SAnimationGraphNode::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001332)

<a id="sym-1001691"></a>

## SAnimationGraphNode::CreateBelowPinControls

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 70 · prototype

```
UE_API void SAnimationGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001333)

<a id="sym-1001692"></a>

## SAnimationGraphNode::CreateNodeContentArea

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 71 · prototype

```
UE_API TSharedRef<SWidget> SAnimationGraphNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001337)

<a id="sym-1001693"></a>

## SAnimationGraphNode::IsHidingPinWidgets

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 72 · function

```
bool SAnimationGraphNode::IsHidingPinWidgets() const
```

Возвращает результат UseLowDetailNodeContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает UseLowDetailNodeContent()
```

<a id="sym-1001694"></a>

## SAnimationGraphNode::HandleNodeTitleChanged

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 77 · prototype

```
UE_API void SAnimationGraphNode::HandleNodeTitleChanged()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001331)

Комментарий исходника

```
Handle the node informing us that the title has changed
```

<a id="sym-1001695"></a>

## SAnimationGraphNode::UseLowDetailNodeContent

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 80 · prototype

```
UE_API bool SAnimationGraphNode::UseLowDetailNodeContent() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001338)

Комментарий исходника

```
LOD related functions for content area
```

<a id="sym-1001696"></a>

## SAnimationGraphNode::GetLowDetailDesiredSize

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 81 · prototype

```
UE_API FVector2D SAnimationGraphNode::GetLowDetailDesiredSize() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001339)

<a id="sym-1001697"></a>

## SAnimationGraphNode::HandlePoseWatchesChanged

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SAnimationGraphNode.h, строка 84 · prototype

```
UE_API void SAnimationGraphNode::HandlePoseWatchesChanged(UAnimBlueprint * InAnimBlueprint,UEdGraphNode * InNode)
```

Комментарий исходника

```
Handler for pose watches changing
```

<a id="sym-1001698"></a>

## SBlendSpacePreview::SLATE_BEGIN_ARGS

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SBlendSpacePreview.h, строка 20 · function

```
SBlendSpacePreview::SLATE_BEGIN_ARGS(SBlendSpacePreview)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1001699"></a>

## SBlendSpacePreview::SLATE_ARGUMENT

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SBlendSpacePreview.h, строка 22 · prototype

```
SBlendSpacePreview::SLATE_ARGUMENT(FOnGetBlendSpaceSampleName,OnGetBlendSpaceSampleName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1001700"></a>

## SBlendSpacePreview::GetBlendSpaceVisibility

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SBlendSpacePreview.h, строка 29 · prototype

```
EVisibility SBlendSpacePreview::GetBlendSpaceVisibility() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001359)

<a id="sym-1001701"></a>

## SBlendSpacePreview::GetBlendSpaceInfo

Source/Editor/AnimationBlueprintEditor/Public/AnimationNodes/SBlendSpacePreview.h, строка 30 · prototype

```
bool SBlendSpacePreview::GetBlendSpaceInfo(TWeakObjectPtr<const UBlendSpace> & OutBlendSpace,FVector & OutPosition,FVector & OutFilteredPosition) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001360)

<a id="sym-1001702"></a>

## IAnimationBlueprintEditor::GetLastGraphPinTypeUsed

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditor.h, строка 16 · prototype

```
const FEdGraphPinType & IAnimationBlueprintEditor::GetLastGraphPinTypeUsed() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001703"></a>

## IAnimationBlueprintEditor::SetLastGraphPinTypeUsed

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditor.h, строка 19 · prototype

```
void IAnimationBlueprintEditor::SetLastGraphPinTypeUsed(const FEdGraphPinType & InType)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001704"></a>

## IAnimationBlueprintEditor::GetAssetBrowser

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditor.h, строка 22 · prototype

```
IAnimationSequenceBrowser * IAnimationBlueprintEditor::GetAssetBrowser() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001705"></a>

## IAnimationBlueprintEditor::GetPreviewInstance

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditor.h, строка 25 · prototype

```
UAnimInstance * IAnimationBlueprintEditor::GetPreviewInstance() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001706"></a>

## IAnimationBlueprintEditor::GetAnimationBlueprintEditorToolkitName

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditor.h, строка 28 · function

```
FName IAnimationBlueprintEditor::GetAnimationBlueprintEditorToolkitName()
```

AST · строки 28–28

```
28 Объявляет — static FName ToolkitName("AnimationBlueprintEditor");
28 Возвращает ToolkitName
```

<a id="sym-1001707"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimationBlueprintEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1001708"></a>

## IAnimationBlueprintEditorModule::CreateAnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 33 · prototype

```
TSharedRef<IAnimationBlueprintEditor> IAnimationBlueprintEditorModule::CreateAnimationBlueprintEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UAnimBlueprint * Blueprint)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001709"></a>

## IAnimationBlueprintEditorModule::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 37 · prototype

```
IAnimationBlueprintEditorModule::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<FExtender>,FAnimationBlueprintEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<IAnimationBlueprintEditor>)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FAnimationBlueprintEditorToolbarExtender,const TSharedRef<FUICommandList>,TSharedRef<IAnimationBlueprintEditor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1001710"></a>

## IAnimationBlueprintEditorModule::GetAllAnimationBlueprintEditorToolbarExtenders

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 38 · prototype

```
TArray<FAnimationBlueprintEditorToolbarExtender> & IAnimationBlueprintEditorModule::GetAllAnimationBlueprintEditorToolbarExtenders()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001711"></a>

## IAnimationBlueprintEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 40 · prototype

```
IAnimationBlueprintEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGetCustomDebugObjects,const IAnimationBlueprintEditor &,TArray<FCustomDebugObject> &)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGetCustomDebugObjects,const IAnimationBlueprintEditor &,TArray<FCustomDebugObject> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1001712"></a>

## IAnimationBlueprintEditorModule::OnGetCustomDebugObjects

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 41 · prototype

```
FOnGetCustomDebugObjects & IAnimationBlueprintEditorModule::OnGetCustomDebugObjects()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001713"></a>

## IAnimationBlueprintEditorModule::GetTypeActions

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 44 · prototype

```
void IAnimationBlueprintEditorModule::GetTypeActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001714"></a>

## IAnimationBlueprintEditorModule::GetInstanceActions

Source/Editor/AnimationBlueprintEditor/Public/IAnimationBlueprintEditorModule.h, строка 47 · prototype

```
void IAnimationBlueprintEditorModule::GetInstanceActions(const UAnimBlueprint * InAnimBlueprint,FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1001715"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnimationPoseScripting,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1001716"></a>

## FAnimPose::Init

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 43 · function

```
void FAnimPose::Init(const FBoneContainer & InBoneContainer)
```

AST · строки 43–88

```
45 Вызывает Reset()
47 Объявляет — const FReferenceSkeleton& RefSkeleton = InBoneContainer.GetSkeletonAsset()->GetReferenceSkeleton();
49 Перебор — for (const FBoneIndexType BoneIndex : InBoneContainer.GetBoneIndicesArray())
51   Объявляет — const FCompactPoseBoneIndex CompactIndex(BoneIndex);
52   Объявляет — const FCompactPoseBoneIndex CompactParentIndex = InBoneContainer.GetParentBoneIndex(CompactIndex);
54   Объявляет — const int32 SkeletonBoneIndex = InBoneContainer.GetSkeletonIndex(CompactIndex);
55   Если (SkeletonBoneIndex != INDEX_NONE)
57     Объявляет — const int32 ParentBoneIndex = CompactParentIndex.GetInt() != INDEX_NONE ? InBoneContainer.GetSkeletonIndex(CompactParentIndex) : INDEX_NONE;
59     Вызывает BoneIndices.Add(SkeletonBoneIndex)
60     Вызывает ParentBoneIndices.Add(ParentBoneIndex)
62     Вызывает BoneNames.Add(RefSkeleton.GetBoneName(SkeletonBoneIndex))
64     Вызывает RefLocalSpacePoses.Add(InBoneContainer.GetRefPoseTransform(FCompactPoseBoneIndex(BoneIndex)))
68 Объявляет — TArray<bool> Processed;
69 Вызывает Processed.SetNumZeroed(BoneNames.Num())
70 Вызывает RefWorldSpacePoses.SetNum(BoneNames.Num())
71 Цикл — for (int32 EntryIndex = 0; EntryIndex < BoneNames.Num(); ++EntryIndex)
73   Объявляет — const int32 ParentIndex = ParentBoneIndices[EntryIndex];
74   Объявляет — const int32 TransformIndex = BoneIndices.IndexOfByKey(ParentIndex);
76   Если (TransformIndex != INDEX_NONE)
78     Вызывает ensure(Processed[TransformIndex])
79     Записывает в RefWorldSpacePoses[EntryIndex] значение RefLocalSpacePoses[EntryIndex] * RefWorldSpacePoses[TransformIndex]
81   Иначе
83     Записывает в RefWorldSpacePoses[EntryIndex] значение RefLocalSpacePoses[EntryIndex]
86   Записывает в Processed[EntryIndex] значение true
```

<a id="sym-1001717"></a>

## FAnimPose::GetPose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 90 · function

```
void FAnimPose::GetPose(FCompactPose & InOutCompactPose) const
```

AST · строки 90–105

```
92 Если (IsValid())
94   Цикл — for (int32 Index = 0; Index < BoneNames.Num(); ++Index)
96     Объявляет — const FName& BoneName = BoneNames[Index];
97     Объявляет — const int32 MeshBoneIndex = InOutCompactPose.GetBoneContainer().GetPoseBoneIndexForBoneName(BoneName);
98     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex = InOutCompactPose.GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex));
99     Если (PoseBoneIndex != INDEX_NONE)
101       Записывает в InOutCompactPose[PoseBoneIndex] значение LocalSpacePoses[Index]
```

<a id="sym-1001718"></a>

## FAnimPose::SetPose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 107 · function

```
void FAnimPose::SetPose(USkeletalMeshComponent * Component)
```

AST · строки 107–139

```
109 Если (IsInitialized())
111   Объявляет — const FBoneContainer& ContextBoneContainer = Component->GetAnimInstance()->GetRequiredBones();
113   Вызывает LocalSpacePoses.SetNum(RefLocalSpacePoses.Num())
115   Объявляет — TArray<FTransform> BoneSpaceTransforms = Component->GetBoneSpaceTransforms();
116   Перебор — for (const FBoneIndexType BoneIndex : ContextBoneContainer.GetBoneIndicesArray())
118     Объявляет — const int32 SkeletonBoneIndex = ContextBoneContainer.GetSkeletonIndex(FCompactPoseBoneIndex(BoneIndex));
119     Если (SkeletonBoneIndex != INDEX_NONE)
121       Объявляет — const int32 LocalBoneIndex = BoneIndices.IndexOfByKey(SkeletonBoneIndex);
122       Если (LocalBoneIndex != INDEX_NONE)
124         Записывает в LocalSpacePoses[LocalBoneIndex] значение BoneSpaceTransforms[BoneIndex]
126       Иначе
128         Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Failed to find local Bone Index for Skeleton Bone Index %i [%ls]", SkeletonBoneIndex, *ContextBoneContainer.GetReferenceSkeleton().GetBoneName(SkeletonBoneIndex).ToString())
131     Иначе
133       Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Failed to find Skeleton index for Compact Pose Bone Index %i", BoneIndex)
137   Вызывает GenerateWorldSpaceTransforms()
```

<a id="sym-1001719"></a>

## FAnimPose::GenerateWorldSpaceTransforms

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 141 · function

```
void FAnimPose::GenerateWorldSpaceTransforms()
```

AST · строки 141–169

```
143 Если (IsPopulated())
145   Объявляет — TArray<bool> Processed;
146   Вызывает Processed.SetNumZeroed(BoneNames.Num())
147   Вызывает WorldSpacePoses.SetNum(BoneNames.Num())
148   Цикл — for (int32 EntryIndex = 0; EntryIndex < BoneNames.Num(); ++EntryIndex)
150     Объявляет — const int32 ParentIndex = ParentBoneIndices[EntryIndex];
151     Объявляет — const int32 TransformIndex = BoneIndices.IndexOfByKey(ParentIndex);
152     Если (TransformIndex != INDEX_NONE)
154       Вызывает ensure(Processed[TransformIndex])
155       Записывает в WorldSpacePoses[EntryIndex] значение LocalSpacePoses[EntryIndex] * WorldSpacePoses[TransformIndex]
157     Иначе
159       Записывает в WorldSpacePoses[EntryIndex] значение LocalSpacePoses[EntryIndex]
162     Записывает в Processed[EntryIndex] значение true
165 Иначе
167   Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Anim Pose was not previously populated")
```

<a id="sym-1001720"></a>

## FAnimPose::SetPose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 171 · function

```
void FAnimPose::SetPose(const FAnimationPoseData & PoseData)
```

AST · строки 171–237

```
173 Объявляет — const FCompactPose& CompactPose = PoseData.GetPose();
174 Если (IsInitialized())
176   Объявляет — const FBoneContainer& ContextBoneContainer = CompactPose.GetBoneContainer();
178   Вызывает LocalSpacePoses.SetNum(RefLocalSpacePoses.Num())
179   Перебор — for (const FCompactPoseBoneIndex BoneIndex : CompactPose.ForEachBoneIndex())
181     Объявляет — const int32 SkeletonBoneIndex = ContextBoneContainer.GetSkeletonIndex(BoneIndex);
182     Если (SkeletonBoneIndex != INDEX_NONE)
184       Объявляет — const int32 LocalBoneIndex = BoneIndices.IndexOfByKey(SkeletonBoneIndex);
185       Если (LocalBoneIndex != INDEX_NONE)
187         Записывает в LocalSpacePoses[LocalBoneIndex] значение CompactPose[BoneIndex]
189       Иначе
191         Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Failed to find local Bone Index for Skeleton Bone Index %i [%ls]", SkeletonBoneIndex, *ContextBoneContainer.GetReferenceSkeleton().GetBoneName(SkeletonBoneIndex).ToString())
194     Иначе
196       Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Failed to find Skeleton index for Compact Pose Bone Index %i", BoneIndex.GetInt())
200   Вызывает ensure(LocalSpacePoses.Num() == RefLocalSpacePoses.Num())
201   Вызывает GenerateWorldSpaceTransforms()
203   Объявляет — const FBlendedCurve& Curve = PoseData.GetCurve();
204   Вызывает Curve.ForEachElement([&CurveNames = CurveNames, &CurveValues = CurveValues](const UE::Anim::FCurveElement& InElement) { CurveNames.Add(InElement.Name); CurveValues.Add(InElement.Value); })
210   Объявляет — TArray<USkeletalMeshSocket*> Sockets;
211   Объявляет — const USkeleton* Skeleton = ContextBoneContainer.GetSkeletonAsset();
212   Объявляет — const USkeletalMesh* SkeletalMesh = ContextBoneContainer.GetSkeletalMeshAsset();
213   Если (SkeletalMesh)
215     Записывает в Sockets значение SkeletalMesh->GetActiveSocketList()
217   Иначе
217     Если (Skeleton)
219       Записывает в Sockets значение Skeleton->Sockets
222   Перебор — for (const USkeletalMeshSocket* Socket : Sockets)
224     Объявляет — const int32 PoseBoneIndex = ContextBoneContainer.GetPoseBoneIndexForBoneName(Socket->BoneName);
225     Если (PoseBoneIndex != INDEX_NONE)
227       Вызывает SocketNames.Add(Socket->SocketName)
228       Вызывает SocketParentBoneNames.Add(Socket->BoneName)
229       Вызывает SocketTransforms.Add(Socket->GetSocketLocalTransform())
233 Иначе
235   Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Anim Pose was not previously initialized")
```

<a id="sym-1001721"></a>

## FAnimPose::SetPose::__anonb3913ecb0102

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 205 · function

```
FAnimPose::SetPose::__anonb3913ecb0102(const UE::Anim::FCurveElement& InElement)
```

Лямбда AST · строки 205–208

```
204 Захват лямбды — [&CurveNames = CurveNames, &CurveValues = CurveValues]
206 Вызывает CurveNames.Add(InElement.Name)
207 Вызывает CurveValues.Add(InElement.Value)
```

<a id="sym-1001722"></a>

## FAnimPose::SetToRefPose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 239 · function

```
void FAnimPose::SetToRefPose()
```

AST · строки 239–250

```
241 Если (IsInitialized())
243   Записывает в LocalSpacePoses значение RefLocalSpacePoses
244   Записывает в WorldSpacePoses значение RefWorldSpacePoses
246 Иначе
248   Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Anim Pose was not previously initialized")
```

<a id="sym-1001723"></a>

## FAnimPose::IsValid

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 252 · function

```
bool FAnimPose::IsValid() const
```

AST · строки 252–265

```
254 Объявляет — const int32 ExpectedNumBones = BoneNames.Num();
255 Объявляет — bool bIsValid = ExpectedNumBones != 0;
257 Обновляет bIsValid операцией &= с BoneIndices.Num() == ExpectedNumBones
258 Обновляет bIsValid операцией &= с ParentBoneIndices.Num() == ExpectedNumBones
259 Обновляет bIsValid операцией &= с LocalSpacePoses.Num() == ExpectedNumBones
260 Обновляет bIsValid операцией &= с WorldSpacePoses.Num() == ExpectedNumBones
261 Обновляет bIsValid операцией &= с RefLocalSpacePoses.Num() == ExpectedNumBones
262 Обновляет bIsValid операцией &= с RefWorldSpacePoses.Num() == ExpectedNumBones
264 Возвращает bIsValid
```

<a id="sym-1001724"></a>

## FAnimPose::Reset

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 267 · function

```
void FAnimPose::Reset()
```

AST · строки 267–276

```
269 Вызывает BoneNames.Empty()
270 Вызывает BoneIndices.Empty()
271 Вызывает ParentBoneIndices.Empty()
272 Вызывает LocalSpacePoses.Empty()
273 Вызывает WorldSpacePoses.Empty()
274 Вызывает RefLocalSpacePoses.Empty()
275 Вызывает RefWorldSpacePoses.Empty()
```

<a id="sym-1001725"></a>

## UAnimPoseExtensions::IsValid

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 278 · function

```
bool UAnimPoseExtensions::IsValid(const FAnimPose & Pose)
```

Возвращает результат Pose.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает Pose.IsValid()
```

<a id="sym-1001726"></a>

## UAnimPoseExtensions::GetBoneNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 283 · function

```
void UAnimPoseExtensions::GetBoneNames(const FAnimPose & Pose,TArray<FName> & Bones)
```

Передаёт управление Bones.Append с аргументами Pose.BoneNames. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает Bones.Append(Pose.BoneNames)
```

<a id="sym-1001727"></a>

## UAnimPoseExtensions::GetBonePose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 288 · function

```
const FTransform & UAnimPoseExtensions::GetBonePose(const FAnimPose & Pose,FName BoneName,EAnimPoseSpaces Space)
```

Границы Ctags · строки 288–307

```
290 Если (Pose.IsValid())
292   Объявляет — const int32 BoneIndex = Pose.BoneNames.IndexOfByKey(BoneName);
293   Если (BoneIndex != INDEX_NONE)
295     Возвращает Space == EAnimPoseSpaces::Local ? Pose.LocalSpacePoses[BoneIndex] : Pose.WorldSpacePoses[BoneIndex]
297   Иначе
299     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "No bone with name %ls was found", *BoneName.ToString())
302 Иначе
304   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
306 Возвращает FTransform::Identity
```

<a id="sym-1001728"></a>

## UAnimPoseExtensions::SetBonePose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 309 · function

```
void UAnimPoseExtensions::SetBonePose(FAnimPose & Pose,FTransform Transform,FName BoneName,EAnimPoseSpaces Space)
```

AST · строки 309–338

```
311 Если (Pose.IsValid())
313   Объявляет — const int32 BoneIndex = Pose.BoneNames.IndexOfByKey(BoneName);
314   Если (BoneIndex != INDEX_NONE)
316     Если (Space == EAnimPoseSpaces::Local)
318       Записывает в Pose.LocalSpacePoses[BoneIndex] значение Transform
320     Иначе
320       Если (Space == EAnimPoseSpaces::World)
322         Объявляет — const int32 ParentIndex = Pose.ParentBoneIndices[BoneIndex];
323         Объявляет — const FTransform ParentTransformWS = ParentIndex != INDEX_NONE ? Pose.WorldSpacePoses[ParentIndex] : FTransform::Identity;
324         Записывает в Pose.LocalSpacePoses[BoneIndex] значение Transform.GetRelativeTransform(ParentTransformWS)
327     Вызывает Pose.GenerateWorldSpaceTransforms()
329   Иначе
331     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "No bone with name %ls was found", *BoneName.ToString())
334 Иначе
336   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
```

<a id="sym-1001729"></a>

## UAnimPoseExtensions::GetRefBonePose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 340 · function

```
const FTransform & UAnimPoseExtensions::GetRefBonePose(const FAnimPose & Pose,FName BoneName,EAnimPoseSpaces Space)
```

Границы Ctags · строки 340–360

```
342 Если (Pose.IsValid())
344   Объявляет — const int32 BoneIndex = Pose.BoneNames.IndexOfByKey(BoneName);
345   Если (BoneIndex != INDEX_NONE)
347     Возвращает Space == EAnimPoseSpaces::Local ? Pose.RefLocalSpacePoses[BoneIndex] : Pose.RefWorldSpacePoses[BoneIndex]
349   Иначе
351     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "No bone with name %ls was found", *BoneName.ToString())
354 Иначе
356   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
359 Возвращает FTransform::Identity
```

<a id="sym-1001730"></a>

## UAnimPoseExtensions::GetRelativeTransform

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 362 · function

```
FTransform UAnimPoseExtensions::GetRelativeTransform(const FAnimPose & Pose,FName FromBoneName,FName ToBoneName,EAnimPoseSpaces Space)
```

AST · строки 362–388

```
364 Если (Pose.IsValid())
366   Объявляет — const int32 FromBoneIndex = Pose.BoneNames.IndexOfByKey(FromBoneName);
367   Объявляет — const int32 ToBoneIndex = Pose.BoneNames.IndexOfByKey(ToBoneName);
368   Если (FromBoneIndex != INDEX_NONE && ToBoneIndex != INDEX_NONE)
370     Объявляет — const FTransform& From = Space == EAnimPoseSpaces::Local ? Pose.LocalSpacePoses[FromBoneIndex] : Pose.WorldSpacePoses[FromBoneIndex];
371     Объявляет — const FTransform& To = Space == EAnimPoseSpaces::Local ? Pose.LocalSpacePoses[ToBoneIndex] : Pose.WorldSpacePoses[ToBoneIndex];
373     Объявляет — const FTransform Relative = To.GetRelativeTransform(From);
375     Возвращает Relative
377   Иначе
379     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "No bone with name %ls or %ls was found", *FromBoneName.ToString(), *ToBoneName.ToString())
382 Иначе
384   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
387 Возвращает FTransform::Identity
```

<a id="sym-1001731"></a>

## UAnimPoseExtensions::GetRelativeToRefPoseTransform

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 390 · function

```
FTransform UAnimPoseExtensions::GetRelativeToRefPoseTransform(const FAnimPose & Pose,FName BoneName,EAnimPoseSpaces Space)
```

AST · строки 390–413

```
392 Если (Pose.IsValid())
394   Объявляет — const int32 BoneIndex = Pose.BoneNames.IndexOfByKey(BoneName);
395   Если (BoneIndex != INDEX_NONE)
397     Объявляет — const FTransform& From = Space == EAnimPoseSpaces::Local ? Pose.RefLocalSpacePoses[BoneIndex] : Pose.RefWorldSpacePoses[BoneIndex];
398     Объявляет — const FTransform& To = Space == EAnimPoseSpaces::Local ? Pose.LocalSpacePoses[BoneIndex] : Pose.WorldSpacePoses[BoneIndex];
400     Возвращает To.GetRelativeTransform(From)
402   Иначе
404     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "No bone with name %ls was found", *BoneName.ToString())
407 Иначе
409   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
412 Возвращает FTransform::Identity
```

<a id="sym-1001732"></a>

## UAnimPoseExtensions::GetRefPoseRelativeTransform

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 415 · function

```
FTransform UAnimPoseExtensions::GetRefPoseRelativeTransform(const FAnimPose & Pose,FName FromBoneName,FName ToBoneName,EAnimPoseSpaces Space)
```

AST · строки 415–441

```
417 Если (Pose.IsValid())
419   Объявляет — const int32 FromBoneIndex = Pose.BoneNames.IndexOfByKey(FromBoneName);
420   Объявляет — const int32 ToBoneIndex = Pose.BoneNames.IndexOfByKey(ToBoneName);
421   Если (FromBoneIndex != INDEX_NONE && ToBoneIndex != INDEX_NONE)
423     Объявляет — const FTransform& From = Space == EAnimPoseSpaces::Local ? Pose.RefLocalSpacePoses[FromBoneIndex] : Pose.RefWorldSpacePoses[FromBoneIndex];
424     Объявляет — const FTransform& To = Space == EAnimPoseSpaces::Local ? Pose.RefLocalSpacePoses[ToBoneIndex] : Pose.RefWorldSpacePoses[ToBoneIndex];
426     Объявляет — const FTransform Relative = From.GetRelativeTransform(To);
428     Возвращает Relative
430   Иначе
432     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "No bone with name %ls or %ls was found", *FromBoneName.ToString(), *ToBoneName.ToString())
435 Иначе
437   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
440 Возвращает FTransform::Identity
```

<a id="sym-1001733"></a>

## UAnimPoseExtensions::GetSocketNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 443 · function

```
void UAnimPoseExtensions::GetSocketNames(const FAnimPose & Pose,TArray<FName> & Sockets)
```

AST · строки 443–449

```
445 Если (Pose.IsValid())
447   Записывает в Sockets значение Pose.SocketNames
```

<a id="sym-1001734"></a>

## UAnimPoseExtensions::GetSocketPose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 451 · function

```
FTransform UAnimPoseExtensions::GetSocketPose(const FAnimPose & Pose,FName SocketName,EAnimPoseSpaces Space)
```

AST · строки 451–473

```
453 Если (Pose.IsValid())
455   Объявляет — const int32 SocketIndex = Pose.SocketNames.IndexOfByKey(SocketName);
456   Если (SocketIndex != INDEX_NONE)
458     Объявляет — const int32 BoneIndex = Pose.BoneNames.IndexOfByKey(Pose.SocketParentBoneNames[SocketIndex]);
459     Объявляет — const FTransform BoneTransform = Space == EAnimPoseSpaces::Local ? Pose.LocalSpacePoses[BoneIndex] : Pose.WorldSpacePoses[BoneIndex];
460     Возвращает Pose.SocketTransforms[SocketIndex] * BoneTransform
462   Иначе
464     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "No socket with name %ls was found", *SocketName.ToString())
467 Иначе
469   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
472 Возвращает FTransform::Identity
```

<a id="sym-1001735"></a>

## UAnimPoseExtensions::EvaluateAnimationBlueprintWithInputPose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 475 · function

```
void UAnimPoseExtensions::EvaluateAnimationBlueprintWithInputPose(const FAnimPose & Pose,USkeletalMesh * TargetSkeletalMesh,UAnimBlueprint * AnimationBlueprint,FAnimPose & OutPose)
```

AST · строки 475–562

```
477 Если (Pose.IsValid())
479   Если (TargetSkeletalMesh)
481     Если (AnimationBlueprint)
483       Объявляет — UAnimBlueprintGeneratedClass* AnimGeneratedClass = AnimationBlueprint->GetAnimBlueprintGeneratedClass();
484       Если (AnimGeneratedClass)
486         Если (AnimGeneratedClass->TargetSkeleton == TargetSkeletalMesh->GetSkeleton())
488           Объявляет — FMemMark Mark(FMemStack::Get());
490           Объявляет — FPreviewScene PreviewScene;
492           Объявляет — USkeletalMeshComponent* Component = NewObject<USkeletalMeshComponent>();
493           Вызывает Component->SetSkeletalMesh(TargetSkeletalMesh)
494           Вызывает Component->SetAnimInstanceClass(AnimationBlueprint->GetAnimBlueprintGeneratedClass())
496           Вызывает PreviewScene.AddComponent(Component, FTransform::Identity)
497           Вызывает Component->InitAnim(true)
499           Если (UAnimInstance* AnimInstance = Component->GetAnimInstance())
501             Если (FAnimNode_LinkedInputPose* InputNode = AnimInstance->GetLinkedInputPoseNode())
503               Объявляет — const FBoneContainer& BoneContainer = AnimInstance->GetRequiredBones();
504               Вызывает InputNode->CachedInputPose.SetBoneContainer(&BoneContainer)
505               Вызывает InputNode->CachedInputCurve.InitFrom(BoneContainer)
506               Вызывает InputNode->CachedInputPose.ResetToRefPose()
507               Записывает в InputNode->bIsCachedInputPoseInitialized значение true
510               Перебор — for (FCompactPoseBoneIndex CompactIndex : InputNode->CachedInputPose.ForEachBoneIndex())
512                 Объявляет — const int32 SkeletonIndex = BoneContainer.GetSkeletonIndex(CompactIndex);
513                 Если (SkeletonIndex != INDEX_NONE)
515                   Объявляет — const int32 Index = Pose.BoneIndices.IndexOfByKey(SkeletonIndex);
516                   Если (Index != INDEX_NONE)
518                     Записывает в InputNode->CachedInputPose[CompactIndex] значение Pose.LocalSpacePoses[Index]
523               Вызывает OutPose.Init(AnimInstance->GetRequiredBones())
525               Вызывает Component->TickAnimation(0.f, true)
526               Вызывает Component->RefreshBoneTransforms()
527               Объявляет — const TArray<FTransform>& LocalSpaceTransforms = Component->GetBoneSpaceTransforms();
529               Вызывает OutPose.SetPose(Component)
532           Иначе
534             Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Failed to retrieve Input Pose Node from Animation Graph %ls", *AnimationBlueprint->GetName())
537         Иначе
539           Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Animation Blueprint target Skeleton %ls does not match Target Skeletal Mesh its Skeleton %ls", *AnimGeneratedClass->TargetSkeleton->GetName(), *TargetSkeletalMesh->GetSkeleton()->GetName())
543       Иначе
545         Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Failed to retrieve Animation Blueprint generated class")
548     Иначе
550       Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Invalid Animation Blueprint")
553   Иначе
555     Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Invalid Target Skeletal Mesh")
558 Иначе
560   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Provided Pose is not valid")
```

<a id="sym-1001736"></a>

## UAnimPoseExtensions::GetReferencePose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 564 · function

```
void UAnimPoseExtensions::GetReferencePose(USkeleton * Skeleton,FAnimPose & OutPose)
```

AST · строки 564–587

```
566 Если (Skeleton)
568   Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
570   Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
571   Вызывает RequiredBoneIndexArray.AddUninitialized(RefSkeleton.GetNum())
572   Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndexArray.Num(); ++BoneIndex)
574     Записывает в RequiredBoneIndexArray[BoneIndex] значение IntCastChecked<FBoneIndexType>(BoneIndex)
577   Объявляет — FBoneContainer RequiredBones;
578   Вызывает RequiredBones.InitializeTo(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(UE::Anim::ECurveFilterMode::DisallowAll), *Skeleton)
580   Вызывает OutPose.Init(RequiredBones)
581   Вызывает OutPose.SetToRefPose()
583 Иначе
585   Вызывает UE_LOGF(LogAnimationPoseScripting, Error, "Invalid Skeleton provided")
```

<a id="sym-1001737"></a>

## UAnimPoseExtensions::GetCurveNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 589 · function

```
void UAnimPoseExtensions::GetCurveNames(const FAnimPose & Pose,TArray<FName> & Curves)
```

Передаёт управление Curves.Append с аргументами Pose.CurveNames. Сам вызов записан как отдельная инструкция.

AST · строки 589–592

```
591 Вызывает Curves.Append(Pose.CurveNames)
```

<a id="sym-1001738"></a>

## UAnimPoseExtensions::GetCurveWeight

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 594 · function

```
float UAnimPoseExtensions::GetCurveWeight(const FAnimPose & Pose,const FName & CurveName)
```

AST · строки 594–604

```
596 Объявляет — float CurveValue = 0.f;
597 Объявляет — const int32 CurveIndex = Pose.CurveNames.IndexOfByKey(CurveName);
598 Если (CurveIndex != INDEX_NONE)
600   Записывает в CurveValue значение Pose.CurveValues[CurveIndex]
603 Возвращает CurveValue
```

<a id="sym-1001739"></a>

## UAnimPoseExtensions::GetAnimPoseAtFrame

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 606 · function

```
void UAnimPoseExtensions::GetAnimPoseAtFrame(const UAnimSequenceBase * AnimationSequenceBase,int32 FrameIndex,FAnimPoseEvaluationOptions EvaluationOptions,FAnimPose & Pose)
```

AST · строки 606–613

```
608 Если (AnimationSequenceBase)
610   Объявляет — const double Time = AnimationSequenceBase->GetDataModel()->GetFrameRate().AsSeconds(FrameIndex);
611   Вызывает GetAnimPoseAtTime(AnimationSequenceBase, Time, EvaluationOptions, Pose)
```

<a id="sym-1001740"></a>

## UAnimPoseExtensions::GetAnimPoseAtTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 615 · function

```
void UAnimPoseExtensions::GetAnimPoseAtTime(const UAnimSequenceBase * AnimationSequenceBase,double Time,FAnimPoseEvaluationOptions EvaluationOptions,FAnimPose & Pose)
```

AST · строки 615–625

```
617 Объявляет — TArray<FAnimPose> InOutPoses;
618 Вызывает GetAnimPoseAtTimeIntervals(AnimationSequenceBase, { Time }, EvaluationOptions, InOutPoses)
620 Если (InOutPoses.Num())
622   Вызывает ensure(InOutPoses.Num() == 1)
623   Записывает в Pose значение InOutPoses[0]
```

<a id="sym-1001741"></a>

## UAnimPoseExtensions::GetAnimPoseAtTimeIntervals

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 627 · function

```
void UAnimPoseExtensions::GetAnimPoseAtTimeIntervals(const UAnimSequenceBase * AnimationSequenceBase,TArray<double> TimeIntervals,FAnimPoseEvaluationOptions EvaluationOptions,TArray<FAnimPose> & InOutPoses)
```

AST · строки 627–741

```
629 Если (AnimationSequenceBase && AnimationSequenceBase->GetSkeleton())
631   Объявляет — FMemMark Mark(FMemStack::Get());
634   Объявляет — UObject* AssetToUse;
635   Объявляет — int32 NumRequiredBones;
636   Если (EvaluationOptions.OptionalSkeletalMesh)
638     Записывает в AssetToUse значение CastChecked<UObject>(EvaluationOptions.OptionalSkeletalMesh)
639     Записывает в NumRequiredBones значение EvaluationOptions.OptionalSkeletalMesh->GetRefSkeleton().GetNum()
641   Иначе
643     Записывает в AssetToUse значение CastChecked<UObject>(AnimationSequenceBase->GetSkeleton())
644     Записывает в NumRequiredBones значение AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton().GetNum()
647   Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
648   Вызывает RequiredBoneIndexArray.AddUninitialized(NumRequiredBones)
649   Цикл — for (int32 BoneIndex = 0; BoneIndex < RequiredBoneIndexArray.Num(); ++BoneIndex)
651     Записывает в RequiredBoneIndexArray[BoneIndex] значение static_cast<FBoneIndexType>(BoneIndex)
654   Объявляет — FBoneContainer RequiredBones;
655   Вызывает RequiredBones.InitializeTo(RequiredBoneIndexArray, UE::Anim::FCurveFilterSettings(EvaluationOptions.bEvaluateCurves ? UE::Anim::ECurveFilterMode::None : UE::Anim::ECurveFilterMode::DisallowAll), *AssetToUse)
657   Вызывает RequiredBones.SetUseRAWData(EvaluationOptions.EvaluationType == EAnimDataEvalType::Raw)
658   Вызывает RequiredBones.SetUseSourceData(EvaluationOptions.EvaluationType == EAnimDataEvalType::Source)
660   Вызывает RequiredBones.SetDisableRetargeting(!EvaluationOptions.bShouldRetarget)
662   Объявляет — FCompactPose CompactPose;
663   Объявляет — FBlendedCurve Curve;
664   Объявляет — UE::Anim::FStackAttributeContainer Attributes;
666   Объявляет — FAnimationPoseData PoseData(CompactPose, Curve, Attributes);
667   Объявляет — FAnimExtractContext Context(0.0, EvaluationOptions.bExtractRootMotion);
668   Ветка препроцессора — #if WITH_EDITOR
669     Записывает в Context.bIgnoreRootLock значение EvaluationOptions.bIncorporateRootMotionIntoPose
672   Объявляет — FCompactPose BasePose;
673   Вызывает BasePose.SetBoneContainer(&RequiredBones)
675   Вызывает CompactPose.SetBoneContainer(&RequiredBones)
676   Вызывает Curve.InitFrom(RequiredBones)
678   Объявляет — FAnimPose Pose;
679   Вызывает Pose.Init(RequiredBones)
681   Цикл — for (int32 Index = 0; Index < TimeIntervals.Num(); ++Index)
683     Объявляет — const double EvalInterval = TimeIntervals[Index];
685     Объявляет — bool bValidTime = false;
686     Вызывает UAnimationBlueprintLibrary::IsValidTime(AnimationSequenceBase, static_cast<float>(EvalInterval), bValidTime)
687     Вызывает ensure(bValidTime)
689     Записывает в Context.CurrentTime значение EvalInterval
691     Объявляет — FAnimPose& FramePose = InOutPoses.AddDefaulted_GetRef();
692     Записывает в FramePose значение Pose
694     Вызывает Curve.InitFrom(RequiredBones)
696     Если (bValidTime)
698       Если (AnimationSequenceBase->IsValidAdditive())
700         Вызывает CompactPose.ResetToAdditiveIdentity()
701         Вызывает AnimationSequenceBase->GetAnimationPose(PoseData, Context)
703         Если (EvaluationOptions.bRetrieveAdditiveAsFullPose)
705           Объявляет — const UAnimSequence* AnimSequence = Cast<const UAnimSequence>(AnimationSequenceBase);
707           Объявляет — FBlendedCurve BaseCurve;
708           Вызывает BaseCurve.InitFrom(RequiredBones)
709           Объявляет — UE::Anim::FStackAttributeContainer BaseAttributes;
711           Объявляет — FAnimationPoseData BasePoseData(BasePose, BaseCurve, BaseAttributes);
712           Вызывает AnimSequence->GetAdditiveBasePose(BasePoseData, Context)
714           Вызывает FAnimationRuntime::AccumulateAdditivePose(BasePoseData, PoseData, 1.f, AnimSequence->GetAdditiveAnimType())
715           Вызывает BasePose.NormalizeRotations()
717           Вызывает FramePose.SetPose(BasePoseData)
719         Иначе
721           Вызывает FramePose.SetPose(PoseData)
724       Иначе
726         Вызывает CompactPose.ResetToRefPose()
727         Вызывает AnimationSequenceBase->GetAnimationPose(PoseData, Context)
728         Вызывает FramePose.SetPose(PoseData)
731     Иначе
733       Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Invalid time value %f for Animation Sequence %ls supplied for GetBonePosesForTime", EvalInterval, *AnimationSequenceBase->GetName())
737 Иначе
739   Вызывает UE_LOGF(LogAnimationPoseScripting, Warning, "Invalid Animation Sequence supplied for GetBonePosesForTime")
```

<a id="sym-1001742"></a>

## UAnimPoseExtensions::GetCompactPose

Source/Editor/AnimationBlueprintLibrary/Private/AnimPose.cpp, строка 743 · function

```
void UAnimPoseExtensions::GetCompactPose(const FAnimPose & Pose,FCompactPose & InOutCompactPose)
```

Передаёт управление Pose.GetPose с аргументами InOutCompactPose. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает Pose.GetPose(InOutCompactPose)
```

<a id="sym-1001743"></a>

## UAnimationAttributeBlueprintLibrary::SetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 28 · function

```
bool UAnimationAttributeBlueprintLibrary::SetAttributeKey(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,const int32 & Value)
```

AST · строки 28–33

```
31 Вызывает check(0)
32 Возвращает false
```

<a id="sym-1001744"></a>

## UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 35 · function

```
bool UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKey(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,UScriptStruct * ScriptStruct,const void * ValuePtr)
```

Возвращает результат AnimationDataController->SetAttributeKey с аргументами AttributeIdentifier, Time, ValuePtr, ScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает AnimationDataController->SetAttributeKey(AttributeIdentifier, Time, ValuePtr, ScriptStruct)
```

<a id="sym-1001745"></a>

## DEFINE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 40 · function

```
DEFINE_FUNCTION(UAnimationAttributeBlueprintLibrary::execSetAttributeKey)
```

AST · строки 40–83

```
42 Вызывает P_GET_TINTERFACE(IAnimationDataController, AnimationDataController)
43 Вызывает P_GET_STRUCT_REF(FAnimationAttributeIdentifier, AttributeIdentifier)
44 Вызывает P_GET_PROPERTY(FFloatProperty, TimeInterval)
46 Записывает в Stack.MostRecentProperty значение nullptr
47 Записывает в Stack.MostRecentPropertyAddress значение nullptr
49 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
51 Объявляет — const FStructProperty* ItemProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
52 Объявляет — void* ItemDataPtr = Stack.MostRecentPropertyAddress;
53 Операция — P_FINISH
55 Если (!ItemProperty || !ItemDataPtr)
57   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("SetAttributeKey_InvalidValue", "Failed to resolve the attribute value parameter for SetAttributeKey.") );
61   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
64 Если (!AnimationDataController.GetObject())
66   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("SetAttributeKey_InvalidController", "Accessed None attempting to call SetAttributeKey.") );
70   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
73 Объявляет — bool bResult = false;
75 Если (AnimationDataController && ItemProperty)
77   Операция — P_NATIVE_BEGIN
78   Записывает в bResult значение Generic_SetAttributeKey(AnimationDataController, AttributeIdentifier, TimeInterval, ItemProperty->Struct, ItemDataPtr)
79   Операция — P_NATIVE_END
82 Записывает в *(bool*)RESULT_PARAM значение bResult
```

<a id="sym-1001746"></a>

## UAnimationAttributeBlueprintLibrary::SetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 85 · function

```
bool UAnimationAttributeBlueprintLibrary::SetAttributeKeys(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,const TArray<float> & Times,const TArray<int32> & Values)
```

AST · строки 85–90

```
88 Вызывает check(0)
89 Возвращает false
```

<a id="sym-1001747"></a>

## UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 92 · function

```
bool UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKeys(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,const TArray<float> & Times,const void * ValuesArray,const FArrayProperty * ValuesArrayProperty)
```

AST · строки 92–106

```
94 Объявляет — FScriptArrayHelper ArrayHelper(ValuesArrayProperty, ValuesArray);
96 Объявляет — TArray<const void*> ItemPtrs;
97 Объявляет — const int32 NumberOfItems = ArrayHelper.Num();
98 Вызывает ItemPtrs.SetNumZeroed(NumberOfItems)
99 Цикл — for (int32 Index = 0; Index < NumberOfItems; ++Index)
101   Записывает в ItemPtrs[Index] значение ArrayHelper.GetRawPtr(Index)
104 Объявляет — const FStructProperty* InnerStructProperty = CastField<const FStructProperty>(ValuesArrayProperty->Inner);
105 Возвращает AnimationDataController->SetAttributeKeys(AttributeIdentifier, MakeArrayView(Times), MakeArrayView(ItemPtrs), InnerStructProperty->Struct)
```

<a id="sym-1001748"></a>

## DEFINE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 108 · function

```
DEFINE_FUNCTION(UAnimationAttributeBlueprintLibrary::execSetAttributeKeys)
```

AST с фрагментами · строки 108–151

```
110 Вызывает P_GET_TINTERFACE(IAnimationDataController, AnimationDataController)
111 Вызывает P_GET_STRUCT_REF(FAnimationAttributeIdentifier, AttributeIdentifier)
112 Фрагмент с неоднозначным синтаксисом — P_GET_TARRAY_REF(float, TimeIntervals)
112 Операция — ;
114 Записывает в Stack.MostRecentProperty значение nullptr
115 Записывает в Stack.MostRecentPropertyAddress значение nullptr
117 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
119 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
120 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
121 Операция — P_FINISH
123 Если (!ArrayAddr || !ArrayProperty)
125   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("SetAttributeKeys_InvalidValue", "Failed to resolve the attribute values parameter for SetAttributeKeys.") );
129   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
132 Если (!AnimationDataController.GetObject())
134   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("SetAttributeKeys_InvalidController", "Accessed None attempting to call SetAttributeKeys.") );
138   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
141 Объявляет — bool bResult = false;
143 Если (AnimationDataController)
145   Операция — P_NATIVE_BEGIN
146   Записывает в bResult значение Generic_SetAttributeKeys(AnimationDataController, AttributeIdentifier, TimeIntervals, ArrayAddr, ArrayProperty)
147   Операция — P_NATIVE_END
150 Записывает в *(bool*)RESULT_PARAM значение bResult
```

<a id="sym-1001749"></a>

## UAnimationAttributeBlueprintLibrary::GetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 154 · function

```
bool UAnimationAttributeBlueprintLibrary::GetAttributeKey(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,int32 & Value)
```

AST · строки 154–159

```
157 Вызывает check(0)
158 Возвращает false
```

<a id="sym-1001750"></a>

## UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 161 · function

```
bool UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKey(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,UScriptStruct * ScriptStruct,void * ValuePtr)
```

AST · строки 161–183

```
163 Объявляет — const FAnimatedBoneAttribute* AttributePtr = AnimationDataModel->FindAttribute(AttributeIdentifier);
166 Если (AttributePtr && ScriptStruct)
169   Объявляет — const FAttributeCurve& Curve = AttributePtr->Curve;
170   Вызывает check(ScriptStruct == Curve.GetScriptStruct())
171   Объявляет — const FKeyHandle KeyHandle = Curve.FindKey(Time);
172   Если (KeyHandle != FKeyHandle::Invalid())
175     Объявляет — const FAttributeKey& Key = Curve.GetKey(KeyHandle);
176     Вызывает ScriptStruct->CopyScriptStruct(ValuePtr, Key.GetValuePtr<void>(), 1)
178     Возвращает true
182 Возвращает false
```

<a id="sym-1001751"></a>

## DEFINE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 185 · function

```
DEFINE_FUNCTION(UAnimationAttributeBlueprintLibrary::execGetAttributeKey)
```

AST · строки 185–228

```
187 Вызывает P_GET_TINTERFACE(IAnimationDataModel, AnimationDataModel)
188 Вызывает P_GET_STRUCT_REF(FAnimationAttributeIdentifier, AttributeIdentifier)
189 Вызывает P_GET_PROPERTY(FFloatProperty, TimeInterval)
191 Записывает в Stack.MostRecentProperty значение nullptr
192 Записывает в Stack.MostRecentPropertyAddress значение nullptr
194 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
196 Объявляет — const FStructProperty* ItemProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
197 Объявляет — void* ItemDataPtr = Stack.MostRecentPropertyAddress;
198 Операция — P_FINISH
200 Если (!ItemProperty || !ItemDataPtr)
202   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("GetAttributeKey_InvalidValue", "Failed to resolve the attribute value parameter for GetAttributeKey.") );
206   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
209 Если (!AnimationDataModel.GetObject())
211   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("GetAttributeKey_InvalidController", "Accessed None attempting to call GetAttributeKey.") );
215   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
218 Объявляет — bool bResult = false;
220 Если (AnimationDataModel && ItemProperty)
222   Операция — P_NATIVE_BEGIN
223   Записывает в bResult значение Generic_GetAttributeKey(AnimationDataModel, AttributeIdentifier, TimeInterval, ItemProperty->Struct, ItemDataPtr)
224   Операция — P_NATIVE_END
227 Записывает в *(bool*)RESULT_PARAM значение bResult
```

<a id="sym-1001752"></a>

## UAnimationAttributeBlueprintLibrary::GetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 231 · function

```
bool UAnimationAttributeBlueprintLibrary::GetAttributeKeys(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,TArray<float> & OutTimes,TArray<int32> & OutValues)
```

AST · строки 231–236

```
234 Вызывает check(0)
235 Возвращает false
```

<a id="sym-1001753"></a>

## UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 238 · function

```
bool UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKeys(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,TArray<float> & Times,void * ValuesArray,const FArrayProperty * ValuesArrayProperty)
```

AST · строки 238–268

```
240 Объявляет — const FAnimatedBoneAttribute* AttributePtr = AnimationDataModel->FindAttribute(AttributeIdentifier);
243 Если (AttributePtr && ValuesArrayProperty)
245   Объявляет — const FStructProperty* InnerStructProperty = CastField<const FStructProperty>(ValuesArrayProperty->Inner);
247   Объявляет — const FAttributeCurve& Curve = AttributePtr->Curve;
248   Вызывает check(InnerStructProperty->Struct == Curve.GetScriptStruct())
250   Объявляет — const TArray<FAttributeKey>& Keys = Curve.GetConstRefOfKeys();
253   Объявляет — FScriptArrayHelper ArrayHelper(ValuesArrayProperty, ValuesArray);
254   Вызывает ArrayHelper.Resize(Keys.Num())
255   Вызывает Times.SetNum(Keys.Num())
257   Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
259     Объявляет — const FAttributeKey& Key = Keys[KeyIndex];
260     Записывает в Times[KeyIndex] значение Key.Time
262     Объявляет — uint8* ValuePtr = ArrayHelper.GetRawPtr(KeyIndex);
263     Вызывает InnerStructProperty->Struct->CopyScriptStruct(ValuePtr, Key.GetValuePtr<void>(), 1)
267 Возвращает false
```

<a id="sym-1001754"></a>

## DEFINE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Private/AnimationAttributeBlueprintLibrary.cpp, строка 270 · function

```
DEFINE_FUNCTION(UAnimationAttributeBlueprintLibrary::execGetAttributeKeys)
```

AST с фрагментами · строки 270–313

```
272 Вызывает P_GET_TINTERFACE(IAnimationDataModel, AnimationDataModel)
273 Вызывает P_GET_STRUCT_REF(FAnimationAttributeIdentifier, AttributeIdentifier)
274 Фрагмент с неоднозначным синтаксисом — P_GET_TARRAY_REF(float, TimeIntervals)
274 Операция — ;
276 Записывает в Stack.MostRecentProperty значение nullptr
277 Записывает в Stack.MostRecentPropertyAddress значение nullptr
279 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
281 Объявляет — void* ArrayAddr = Stack.MostRecentPropertyAddress;
282 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Stack.MostRecentProperty);
283 Операция — P_FINISH
285 Если (!ArrayAddr || !ArrayProperty)
287   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("GetAttributeKeys_InvalidValue", "Failed to resolve the attribute values parameter for GetAttributeKeys.") );
291   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
294 Если (!AnimationDataModel.GetObject())
296   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("GetAttributeKeys_InvalidController", "Accessed None attempting to call GetAttributeKeys.") );
300   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
303 Объявляет — bool bResult = false;
305 Если (AnimationDataModel)
307   Операция — P_NATIVE_BEGIN
308   Записывает в bResult значение Generic_GetAttributeKeys(AnimationDataModel, AttributeIdentifier, TimeIntervals, ArrayAddr, ArrayProperty)
309   Операция — P_NATIVE_END
312 Записывает в *(bool*)RESULT_PARAM значение bResult
```

<a id="sym-1001755"></a>

## IMPLEMENT_MODULE

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 71 · prototype

```
IMPLEMENT_MODULE(IModuleInterface,AnimationBlueprintLibrary)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1001756"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 73 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnimationBlueprintLibrary,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1001757"></a>

## GetBonePosesForTimeInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 75 · function

```
void GetBonePosesForTimeInternal(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> BoneNames,float Time,bool bExtractRootMotion,TArray<FTransform> & Poses,const USkeletalMesh * PreviewMesh=nullptr)
```

AST · строки 75–124

```
77 Вызывает Poses.Empty(BoneNames.Num())
78 Если (AnimationSequenceBase && AnimationSequenceBase->GetSkeleton())
80   Вызывает Poses.AddDefaulted(BoneNames.Num())
82   Если (BoneNames.Num())
84     Объявляет — TArray<FName> TrackNames;
85     Вызывает AnimationSequenceBase->GetDataModel()->GetBoneTrackNames(TrackNames)
87     Цикл — for (int32 BoneNameIndex = 0; BoneNameIndex < BoneNames.Num(); ++BoneNameIndex)
89       Объявляет — const FName& BoneName = BoneNames[BoneNameIndex];
90       Если (TrackNames.Contains(BoneName))
92         Объявляет — FAnimPoseEvaluationOptions EvaluationOptions = FAnimPoseEvaluationOptions();
93         Объявляет — FAnimPose AnimPose;
95         Вызывает UAnimPoseExtensions::GetAnimPoseAtTime(AnimationSequenceBase, Time, EvaluationOptions, AnimPose)
96         Записывает в Poses[BoneNameIndex] значение UAnimPoseExtensions::GetBonePose(AnimPose, BoneName, EAnimPoseSpaces::Local)
98       Иначе
101         Объявляет — const FReferenceSkeleton& RefSkeleton = (PreviewMesh)? PreviewMesh->GetRefSkeleton() : AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton();
102         Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
103         Если (BoneIndex != INDEX_NONE)
105           Записывает в Poses[BoneNameIndex] значение RefSkeleton.GetRefBonePose()[BoneIndex]
107         Иначе
109           Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid bone name %ls for Animation Sequence %ls supplied for GetBonePosesForTime", *BoneName.ToString(), *AnimationSequenceBase->GetName())
110           Записывает в Poses[BoneNameIndex] значение FTransform::Identity
115   Иначе
117     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Error, "Invalid or no bone names specified to retrieve poses given Animation Sequence %ls in GetBonePosesForTime", *AnimationSequenceBase->GetName())
120 Иначе
122   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetBonePosesForTime")
```

<a id="sym-1001758"></a>

## UAnimationBlueprintLibrary::GetNumFrames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 126 · function

```
void UAnimationBlueprintLibrary::GetNumFrames(const UAnimSequenceBase * AnimationSequenceBase,int32 & NumFrames)
```

AST · строки 126–137

```
128 Записывает в NumFrames значение 0
129 Если (AnimationSequenceBase)
131   Записывает в NumFrames значение AnimationSequenceBase->GetNumberOfSampledKeys() - 1
133 Иначе
135   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetNumFrames")
```

<a id="sym-1001759"></a>

## UAnimationBlueprintLibrary::GetNumKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 139 · function

```
void UAnimationBlueprintLibrary::GetNumKeys(const UAnimSequenceBase * AnimationSequenceBase,int32 & NumKeys)
```

AST · строки 139–150

```
141 Записывает в NumKeys значение 0
142 Если (AnimationSequenceBase)
144   Записывает в NumKeys значение AnimationSequenceBase->GetNumberOfSampledKeys()
146 Иначе
148   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetNumKeys")
```

<a id="sym-1001760"></a>

## UAnimationBlueprintLibrary::GetAnimationTrackNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 152 · function

```
void UAnimationBlueprintLibrary::GetAnimationTrackNames(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> & TrackNames)
```

AST · строки 152–163

```
154 Вызывает TrackNames.Empty()
155 Если (AnimationSequenceBase)
157   Вызывает AnimationSequenceBase->GetDataModel()->GetBoneTrackNames(TrackNames)
159 Иначе
161   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetBoneTrackNames")
```

<a id="sym-1001761"></a>

## UAnimationBlueprintLibrary::GetMontageSlotNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 165 · function

```
void UAnimationBlueprintLibrary::GetMontageSlotNames(const UAnimMontage * AnimationMontage,TArray<FName> & SlotNames)
```

AST · строки 165–180

```
167 Вызывает SlotNames.Empty()
168 Если (AnimationMontage)
170   Цикл — for (int32 SlotIdx = 0; SlotIdx < AnimationMontage->SlotAnimTracks.Num(); SlotIdx++)
172     Объявляет — const FSlotAnimationTrack& SlotAnimTrack = AnimationMontage->SlotAnimTracks[SlotIdx];
173     Вызывает SlotNames.Add(SlotAnimTrack.SlotName)
176 Иначе
178   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Montage supplied for GetMontageSlotNames")
```

<a id="sym-1001762"></a>

## UAnimationBlueprintLibrary::GetAnimationCurveNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 182 · function

```
void UAnimationBlueprintLibrary::GetAnimationCurveNames(const UAnimSequenceBase * AnimationSequenceBase,ERawCurveTrackTypes CurveType,TArray<FName> & CurveNames)
```

AST · строки 182–217

```
184 Вызывает CurveNames.Empty()
185 Если (AnimationSequenceBase)
187   Объявляет — auto GetCurveName = [](const auto& Curve) -> FName { return Curve.GetName(); };
192   Выбор ветви — switch (CurveType)
194     Ветка ERawCurveTrackTypes::RCT_Float
196       Вызывает Algo::Transform(AnimationSequenceBase->GetDataModel()->GetFloatCurves(), CurveNames, GetCurveName)
197       Выходит из ближайшего цикла или switch — break;
200     Ветка ERawCurveTrackTypes::RCT_Transform
202       Вызывает Algo::Transform(AnimationSequenceBase->GetDataModel()->GetTransformCurves(), CurveNames, GetCurveName)
203       Выходит из ближайшего цикла или switch — break;
206     Ветка default
208       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid CurveType supplied for GetCurveNames")
213 Иначе
215   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetCurveNames")
```

<a id="sym-1001763"></a>

## UAnimationBlueprintLibrary::GetAnimationCurveNames::__anon6336fa990102

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 188 · function

```
FName UAnimationBlueprintLibrary::GetAnimationCurveNames::__anon6336fa990102(const auto& Curve)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — []
189 Возвращает Curve.GetName()
```

<a id="sym-1001764"></a>

## UAnimationBlueprintLibrary::ExtractRootTrackTransform

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 219 · function

```
FTransform UAnimationBlueprintLibrary::ExtractRootTrackTransform(const UAnimSequenceBase * AnimationSequenceBase,float Time)
```

AST · строки 219–228

```
221 Если (AnimationSequenceBase == nullptr)
223   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for ExtractRootTrackTransform")
224   Возвращает FTransform::Identity
227 Возвращает AnimationSequenceBase->ExtractRootTrackTransform(FAnimExtractContext(static_cast<double>(Time)), nullptr)
```

<a id="sym-1001765"></a>

## UAnimationBlueprintLibrary::GetBoneCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 230 · function

```
void UAnimationBlueprintLibrary::GetBoneCompressionSettings(const UAnimSequence * AnimationSequence,UAnimBoneCompressionSettings * & CompressionSettings)
```

AST · строки 230–239

```
232 Если (AnimationSequence == nullptr)
234   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetBoneCompressionSettings")
235   Завершает вызов без значения
238 Записывает в CompressionSettings значение AnimationSequence->BoneCompressionSettings
```

<a id="sym-1001766"></a>

## UAnimationBlueprintLibrary::SetBoneCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 241 · function

```
void UAnimationBlueprintLibrary::SetBoneCompressionSettings(UAnimSequence * AnimationSequence,UAnimBoneCompressionSettings * CompressionSettings)
```

AST · строки 241–256

```
243 Если (AnimationSequence == nullptr)
245   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetBoneCompressionSettings")
246   Завершает вызов без значения
249 Если (CompressionSettings == nullptr || !CompressionSettings->AreSettingsValid())
251   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Bone Compression Settings supplied for SetBoneCompressionSettings")
252   Завершает вызов без значения
255 Записывает в AnimationSequence->BoneCompressionSettings значение CompressionSettings
```

<a id="sym-1001767"></a>

## UAnimationBlueprintLibrary::GetCurveCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 258 · function

```
void UAnimationBlueprintLibrary::GetCurveCompressionSettings(const UAnimSequence * AnimationSequence,UAnimCurveCompressionSettings * & CompressionSettings)
```

AST · строки 258–267

```
260 Если (AnimationSequence == nullptr)
262   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetCurveCompressionSettings")
263   Завершает вызов без значения
266 Записывает в CompressionSettings значение AnimationSequence->CurveCompressionSettings
```

<a id="sym-1001768"></a>

## UAnimationBlueprintLibrary::SetCurveCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 269 · function

```
void UAnimationBlueprintLibrary::SetCurveCompressionSettings(UAnimSequence * AnimationSequence,UAnimCurveCompressionSettings * CompressionSettings)
```

AST · строки 269–284

```
271 Если (AnimationSequence == nullptr)
273   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetCurveCompressionSettings")
274   Завершает вызов без значения
277 Если (CompressionSettings == nullptr || !CompressionSettings->AreSettingsValid())
279   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Bone Compression Settings supplied for SetCurveCompressionSettings")
280   Завершает вызов без значения
283 Записывает в AnimationSequence->CurveCompressionSettings значение CompressionSettings
```

<a id="sym-1001769"></a>

## UAnimationBlueprintLibrary::GetVariableFrameStrippingSettings

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 286 · function

```
void UAnimationBlueprintLibrary::GetVariableFrameStrippingSettings(const UAnimSequence * AnimationSequence,UVariableFrameStrippingSettings * & VariableFrameStrippingSettings)
```

AST · строки 286–295

```
288 Если (AnimationSequence == nullptr)
290   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid VariableFrameStrippingSettings supplied for GetVariableFrameStrippingSettings")
291   Завершает вызов без значения
294 Записывает в VariableFrameStrippingSettings значение AnimationSequence->VariableFrameStrippingSettings
```

<a id="sym-1001770"></a>

## UAnimationBlueprintLibrary::SetVariableFrameStrippingSettings

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 297 · function

```
void UAnimationBlueprintLibrary::SetVariableFrameStrippingSettings(UAnimSequence * AnimationSequence,UVariableFrameStrippingSettings * VariableFrameStrippingSettings)
```

AST · строки 297–312

```
299 Если (AnimationSequence == nullptr)
301   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetVariableFrameStrippingSettings")
302   Завершает вызов без значения
305 Если (VariableFrameStrippingSettings == nullptr)
307   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid VariableFrameStrippingSettings supplied for SetVariableFrameStrippingSettings")
308   Завершает вызов без значения
311 Записывает в AnimationSequence->VariableFrameStrippingSettings значение VariableFrameStrippingSettings
```

<a id="sym-1001771"></a>

## UAnimationBlueprintLibrary::GetAdditiveAnimationType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 314 · function

```
void UAnimationBlueprintLibrary::GetAdditiveAnimationType(const UAnimSequence * AnimationSequence,TEnumAsByte<enum EAdditiveAnimationType> & AdditiveAnimationType)
```

AST · строки 314–324

```
316 Если (AnimationSequence)
318   Записывает в AdditiveAnimationType значение AnimationSequence->AdditiveAnimType
320 Иначе
322   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetAdditiveAnimationType")
```

<a id="sym-1001772"></a>

## UAnimationBlueprintLibrary::SetAdditiveAnimationType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 326 · function

```
void UAnimationBlueprintLibrary::SetAdditiveAnimationType(UAnimSequence * AnimationSequence,const TEnumAsByte<enum EAdditiveAnimationType> AdditiveAnimationType)
```

AST · строки 326–336

```
328 Если (AnimationSequence)
330   Записывает в AnimationSequence->AdditiveAnimType значение AdditiveAnimationType
332 Иначе
334   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetAdditiveAnimationType")
```

<a id="sym-1001773"></a>

## UAnimationBlueprintLibrary::GetAdditiveBasePoseType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 338 · function

```
void UAnimationBlueprintLibrary::GetAdditiveBasePoseType(const UAnimSequence * AnimationSequence,TEnumAsByte<enum EAdditiveBasePoseType> & AdditiveBasePoseType)
```

AST · строки 338–348

```
340 Если (AnimationSequence)
342   Записывает в AdditiveBasePoseType значение AnimationSequence->RefPoseType
344 Иначе
346   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetAdditiveBasePoseType")
```

<a id="sym-1001774"></a>

## UAnimationBlueprintLibrary::SetAdditiveBasePoseType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 350 · function

```
void UAnimationBlueprintLibrary::SetAdditiveBasePoseType(UAnimSequence * AnimationSequence,const TEnumAsByte<enum EAdditiveBasePoseType> AdditiveBasePoseType)
```

AST · строки 350–360

```
352 Если (AnimationSequence)
354   Записывает в AnimationSequence->RefPoseType значение AdditiveBasePoseType
356 Иначе
358   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetAdditiveBasePoseType")
```

<a id="sym-1001775"></a>

## UAnimationBlueprintLibrary::GetAnimationInterpolationType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 362 · function

```
void UAnimationBlueprintLibrary::GetAnimationInterpolationType(const UAnimSequence * AnimationSequence,EAnimInterpolationType & InterpolationType)
```

AST · строки 362–372

```
364 Если (AnimationSequence)
366   Записывает в InterpolationType значение AnimationSequence->Interpolation
368 Иначе
370   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetAnimationInterpolationType")
```

<a id="sym-1001776"></a>

## UAnimationBlueprintLibrary::SetAnimationInterpolationType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 374 · function

```
void UAnimationBlueprintLibrary::SetAnimationInterpolationType(UAnimSequence * AnimationSequence,EAnimInterpolationType Type)
```

AST · строки 374–384

```
376 Если (AnimationSequence)
378   Записывает в AnimationSequence->Interpolation значение Type
380 Иначе
382   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetAnimationInterpolationType")
```

<a id="sym-1001777"></a>

## UAnimationBlueprintLibrary::IsRootMotionEnabled

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 386 · function

```
bool UAnimationBlueprintLibrary::IsRootMotionEnabled(const UAnimSequence * AnimationSequence)
```

AST · строки 386–399

```
388 Объявляет — bool bEnabled = false;
389 Если (AnimationSequence)
391   Записывает в bEnabled значение AnimationSequence->bEnableRootMotion
393 Иначе
395   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for IsRootMotionEnabled")
398 Возвращает bEnabled
```

<a id="sym-1001778"></a>

## UAnimationBlueprintLibrary::SetRootMotionEnabled

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 401 · function

```
void UAnimationBlueprintLibrary::SetRootMotionEnabled(UAnimSequence * AnimationSequence,bool bEnabled)
```

AST · строки 401–411

```
403 Если (AnimationSequence)
405   Записывает в AnimationSequence->bEnableRootMotion значение bEnabled
407 Иначе
409   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetRootMotionEnabled")
```

<a id="sym-1001779"></a>

## UAnimationBlueprintLibrary::GetRootMotionLockType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 413 · function

```
void UAnimationBlueprintLibrary::GetRootMotionLockType(const UAnimSequence * AnimationSequence,TEnumAsByte<ERootMotionRootLock::Type> & LockType)
```

AST · строки 413–423

```
415 Если (AnimationSequence)
417   Записывает в LockType значение AnimationSequence->RootMotionRootLock
419 Иначе
421   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetRootMotionLockType")
```

<a id="sym-1001780"></a>

## UAnimationBlueprintLibrary::SetRootMotionLockType

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 425 · function

```
void UAnimationBlueprintLibrary::SetRootMotionLockType(UAnimSequence * AnimationSequence,TEnumAsByte<ERootMotionRootLock::Type> RootMotionLockType)
```

AST · строки 425–435

```
427 Если (AnimationSequence)
429   Записывает в AnimationSequence->RootMotionRootLock значение RootMotionLockType
431 Иначе
433   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for SetRootMotionLockType")
```

<a id="sym-1001781"></a>

## UAnimationBlueprintLibrary::IsRootMotionLockForced

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 437 · function

```
bool UAnimationBlueprintLibrary::IsRootMotionLockForced(const UAnimSequence * AnimationSequence)
```

AST · строки 437–450

```
439 Объявляет — bool bIsLocked = false;
440 Если (AnimationSequence)
442   Записывает в bIsLocked значение AnimationSequence->bForceRootLock
444 Иначе
446   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for IsRootMotionLockForced")
449 Возвращает bIsLocked
```

<a id="sym-1001782"></a>

## UAnimationBlueprintLibrary::SetIsRootMotionLockForced

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 452 · function

```
void UAnimationBlueprintLibrary::SetIsRootMotionLockForced(UAnimSequence * AnimationSequence,bool bForced)
```

AST · строки 452–462

```
454 Если (AnimationSequence)
456   Записывает в AnimationSequence->bForceRootLock значение bForced
458 Иначе
460   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for SetIsRootMotionLockForced")
```

<a id="sym-1001783"></a>

## UAnimationBlueprintLibrary::GetAnimationSyncMarkers

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 464 · function

```
void UAnimationBlueprintLibrary::GetAnimationSyncMarkers(const UAnimSequence * AnimationSequence,TArray<FAnimSyncMarker> & Markers)
```

AST · строки 464–475

```
466 Вызывает Markers.Empty()
467 Если (AnimationSequence)
469   Записывает в Markers значение AnimationSequence->AuthoredSyncMarkers
469   Операция — ;
471 Иначе
473   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetAnimationSyncMarkers")
```

<a id="sym-1001784"></a>

## UAnimationBlueprintLibrary::GetUniqueMarkerNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 477 · function

```
void UAnimationBlueprintLibrary::GetUniqueMarkerNames(const UAnimSequence * AnimationSequence,TArray<FName> & MarkerNames)
```

AST · строки 477–488

```
479 Вызывает MarkerNames.Empty()
480 Если (AnimationSequence)
482   Записывает в MarkerNames значение AnimationSequence->UniqueMarkerNames
484 Иначе
486   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetUniqueMarkerNames")
```

<a id="sym-1001785"></a>

## UAnimationBlueprintLibrary::AddAnimationSyncMarker

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 490 · function

```
void UAnimationBlueprintLibrary::AddAnimationSyncMarker(UAnimSequence * AnimationSequence,FName MarkerName,float Time,FName TrackName)
```

AST · строки 490–531

```
492 Если (AnimationSequence)
494   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequence, TrackName);
495   Объявляет — const bool bIsValidTime = IsValidTimeInternal(AnimationSequence, Time);
497   Если (bIsValidTrackName && bIsValidTime)
499     Объявляет — FAnimSyncMarker NewMarker;
500     Записывает в NewMarker.MarkerName значение MarkerName
501     Записывает в NewMarker.Time значение Time
502     Записывает в NewMarker.TrackIndex значение GetTrackIndexForAnimationNotifyTrackName(AnimationSequence, TrackName)
503     Записывает в NewMarker.Guid значение FGuid::NewGuid()
505     Вызывает AnimationSequence->AuthoredSyncMarkers.Add(NewMarker)
506     Вызывает AnimationSequence->AnimNotifyTracks[NewMarker.TrackIndex].SyncMarkers.Add(&AnimationSequence->AuthoredSyncMarkers.Last())
508     Вызывает AnimationSequence->RefreshSyncMarkerDataFromAuthored()
511     Вызывает AnimationSequence->RefreshCacheData()
513   Иначе
515     Если (!bIsValidTrackName)
517       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist in Animation Sequence %ls", *TrackName.ToString(), *AnimationSequence->GetName())
520     Если (!bIsValidTime)
522       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "%f is outside of Animation Sequence %ls range", Time, *AnimationSequence->GetName())
526 Иначе
528   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddAnimationSyncMarker")
```

<a id="sym-1001786"></a>

## UAnimationBlueprintLibrary::IsValidAnimationSyncMarkerName

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 533 · function

```
bool UAnimationBlueprintLibrary::IsValidAnimationSyncMarkerName(const UAnimSequence * AnimationSequence,FName MarkerName)
```

AST · строки 533–546

```
535 Объявляет — bool bIsValid = false;
536 Если (AnimationSequence)
538   Записывает в bIsValid значение AnimationSequence->UniqueMarkerNames.Contains(MarkerName)
540 Иначе
542   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for IsValidAnimationSyncMarkerName")
545 Возвращает bIsValid
```

<a id="sym-1001787"></a>

## UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByName

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 548 · function

```
int32 UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByName(UAnimSequence * AnimationSequence,FName MarkerName)
```

AST · строки 548–570

```
550 Объявляет — int32 NumRemovedMarkers = 0;
551 Если (AnimationSequence)
553   Записывает в NumRemovedMarkers значение AnimationSequence->AuthoredSyncMarkers.RemoveAll( [&](const FAnimSyncMarker& Marker) { return Marker.MarkerName == MarkerName; })
559   Вызывает AnimationSequence->RefreshSyncMarkerDataFromAuthored()
562   Вызывает AnimationSequence->RefreshCacheData()
564 Иначе
566   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAnimationSyncMarkersByName")
569 Возвращает NumRemovedMarkers
```

<a id="sym-1001788"></a>

## UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByName::__anon6336fa990202

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 555 · function

```
UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByName::__anon6336fa990202(const FAnimSyncMarker& Marker)
```

Лямбда AST · строки 555–557

```
554 Захват лямбды — [&]
556 Возвращает Marker.MarkerName == MarkerName
```

<a id="sym-1001789"></a>

## UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByTrack

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 572 · function

```
int32 UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByTrack(UAnimSequence * AnimationSequence,FName NotifyTrackName)
```

AST · строки 572–602

```
574 Объявляет — int32 NumRemovedMarkers = 0;
575 Если (AnimationSequence)
577   Объявляет — const int32 TrackIndex = GetTrackIndexForAnimationNotifyTrackName(AnimationSequence, NotifyTrackName);
578   Если (TrackIndex != INDEX_NONE)
580     Записывает в NumRemovedMarkers значение AnimationSequence->AuthoredSyncMarkers.RemoveAll( [&](const FAnimSyncMarker& Marker) { return Marker.TrackIndex == TrackIndex; })
586     Вызывает AnimationSequence->RefreshSyncMarkerDataFromAuthored()
589     Вызывает AnimationSequence->RefreshCacheData()
591   Иначе
593     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequence->GetName())
596 Иначе
598   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAnimationSyncMarkersByTrack")
601 Возвращает NumRemovedMarkers
```

<a id="sym-1001790"></a>

## UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByTrack::__anon6336fa990302

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 582 · function

```
UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByTrack::__anon6336fa990302(const FAnimSyncMarker& Marker)
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [&]
583 Возвращает Marker.TrackIndex == TrackIndex
```

<a id="sym-1001791"></a>

## UAnimationBlueprintLibrary::RemoveAllAnimationSyncMarkers

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 604 · function

```
void UAnimationBlueprintLibrary::RemoveAllAnimationSyncMarkers(UAnimSequence * AnimationSequence)
```

AST · строки 604–618

```
606 Если (AnimationSequence)
608   Вызывает AnimationSequence->AuthoredSyncMarkers.Empty()
609   Вызывает AnimationSequence->RefreshSyncMarkerDataFromAuthored()
612   Вызывает AnimationSequence->RefreshCacheData()
614 Иначе
616   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAllAnimationSyncMarkers")
```

<a id="sym-1001792"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyEvents

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 620 · function

```
void UAnimationBlueprintLibrary::GetAnimationNotifyEvents(const UAnimSequenceBase * AnimationSequenceBase,TArray<FAnimNotifyEvent> & NotifyEvents)
```

AST · строки 620–631

```
622 Вызывает NotifyEvents.Empty()
623 Если (AnimationSequenceBase)
625   Записывает в NotifyEvents значение AnimationSequenceBase->Notifies
627 Иначе
629   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetAnimationNotifyEvents")
```

<a id="sym-1001793"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyEventNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 633 · function

```
void UAnimationBlueprintLibrary::GetAnimationNotifyEventNames(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> & EventNames)
```

AST · строки 633–647

```
635 Вызывает EventNames.Empty()
636 Если (AnimationSequenceBase)
638   Перебор — for (const FAnimNotifyEvent& Event : AnimationSequenceBase->Notifies)
640     Вызывает EventNames.AddUnique(Event.NotifyName)
643 Иначе
645   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetAnimationNotifyEventNames")
```

<a id="sym-1001794"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyEvent

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 649 · function

```
UAnimNotify * UAnimationBlueprintLibrary::AddAnimationNotifyEvent(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,float StartTime,TSubclassOf<UAnimNotify> NotifyClass)
```

AST · строки 649–706

```
651 Объявляет — UAnimNotify* Notify = nullptr;
652 Если (AnimationSequenceBase)
654   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
655   Объявляет — const bool bIsValidTime = IsValidTimeInternal(AnimationSequenceBase, StartTime);
657   Если (bIsValidTrackName && bIsValidTime)
659     Объявляет — FAnimNotifyEvent& NewEvent = AnimationSequenceBase->Notifies.AddDefaulted_GetRef();
661     Записывает в NewEvent.NotifyName значение NAME_None
662     Вызывает NewEvent.Link(AnimationSequenceBase, StartTime)
663     Записывает в NewEvent.TriggerTimeOffset значение GetTriggerTimeOffsetForType(AnimationSequenceBase->CalculateOffsetForNotify(StartTime))
664     Записывает в NewEvent.TrackIndex значение GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName)
665     Записывает в NewEvent.NotifyStateClass значение nullptr
666     Записывает в NewEvent.Guid значение FGuid::NewGuid()
668     Если (NotifyClass)
670       Записывает в Notify значение NewObject<UAnimNotify>(AnimationSequenceBase, NotifyClass, NAME_None, RF_Transactional)
671       Записывает в NewEvent.Notify значение Notify
674       Если (NewEvent.Notify)
676         Записывает в NewEvent.NotifyName значение FName(*NewEvent.Notify->GetNotifyName())
679     Иначе
681       Записывает в NewEvent.Notify значение nullptr
685     Вызывает AnimationSequenceBase->RefreshCacheData()
687   Иначе
689     Если (!bIsValidTrackName)
691       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
694     Если (!bIsValidTime)
696       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "%f is outside of Animation Sequence %ls range", StartTime, *AnimationSequenceBase->GetName())
700 Иначе
702   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddAnimationNotifyEvent")
705 Возвращает Notify
```

<a id="sym-1001795"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyEventFromSource

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 708 · function

```
UAnimNotify * UAnimationBlueprintLibrary::AddAnimationNotifyEventFromSource(UAnimSequenceBase * AnimationSequenceBase,float StartTime,FAnimNotifyEvent NotifyEvent,FName NotifyTrackName)
```

AST с фрагментами · строки 708–794

```
710 Объявляет — UAnimNotify* ResNotify = nullptr;
712 Если (AnimationSequenceBase)
714   Объявляет — TObjectPtr<UAnimNotify> Notify = NotifyEvent.Notify;
715   Объявляет — const bool bValidNotify = Notify != nullptr;
716   Объявляет — const bool bValidNotifyState = NotifyEvent.NotifyStateClass != nullptr;
717   Объявляет — const bool bValidOuter = bValidNotify && Notify->GetOuter() == AnimationSequenceBase;
718   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
719   Объявляет — const bool bIsValidTime = IsValidTimeInternal(AnimationSequenceBase, StartTime);
721   Если (bValidNotify && bIsValidTrackName && bIsValidTime && !bValidNotifyState)
724     Объявляет — FAnimNotifyEvent& NewEvent = AnimationSequenceBase->Notifies.AddDefaulted_GetRef();
727     Объявляет — const UScriptStruct* ScriptStruct = FAnimNotifyEvent::StaticStruct();
728     Цикл — for (TFieldIterator<FProperty> PropIt(ScriptStruct); PropIt; ++PropIt)
730       Объявляет — FProperty* Property = *PropIt;
731       Если (Property->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_Edit))
733         Вызывает Property->CopyCompleteValue_InContainer(&NewEvent, &NotifyEvent)
738     Если (!bValidOuter)
740       Объявляет — UAnimNotify* DuplicatedNotify = static_cast<UAnimNotify*>(StaticDuplicateObject(Notify, AnimationSequenceBase, NAME_None, RF_AllFlags, nullptr, EDuplicateMode::Normal, ~EInternalObjectFlags::RootSet));
741       Вызывает check(DuplicatedNotify && DuplicatedNotify->CanBePlaced(AnimationSequenceBase))
743       Записывает в NewEvent.Notify значение DuplicatedNotify
745     Иначе
747       Записывает в NewEvent.Notify значение Notify
751     Записывает в ResNotify значение NewEvent.Notify
754     Записывает в NewEvent.NotifyName значение NAME_None
755     Вызывает NewEvent.Link(AnimationSequenceBase, StartTime)
756     Записывает в NewEvent.TriggerTimeOffset значение GetTriggerTimeOffsetForType(AnimationSequenceBase->CalculateOffsetForNotify(StartTime))
757     Записывает в NewEvent.TrackIndex значение GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName)
758     Записывает в NewEvent.NotifyStateClass значение nullptr
759     Записывает в NewEvent.Guid значение FGuid::NewGuid()
762     Вызывает AnimationSequenceBase->MarkPackageDirty()
763     Вызывает AnimationSequenceBase->RefreshCacheData()
765   Иначе
767     Если (!bValidNotify)
769       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Notify in AddAnimationNotifyEventObject")
772     Если (bValidNotifyState)
774       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Adding Animation Notify States is not supported yet.")
777     Если (!bIsValidTrackName)
779       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
782     Если (!bIsValidTime)
784       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "%f is outside of Animation Sequence %ls range", StartTime, *AnimationSequenceBase->GetName())
788 Иначе
790   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddAnimationNotifyEventObject")
793 Возвращает ResNotify
```

<a id="sym-1001796"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyStateEvent

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 796 · function

```
UAnimNotifyState * UAnimationBlueprintLibrary::AddAnimationNotifyStateEvent(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,float StartTime,float Duration,TSubclassOf<UAnimNotifyState> NotifyStateClass)
```

AST · строки 796–855

```
798 Объявляет — UAnimNotifyState* NotifyState = nullptr;
799 Если (AnimationSequenceBase)
801   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
802   Объявляет — const bool bIsValidTime = IsValidTimeInternal(AnimationSequenceBase, StartTime);
804   Если (bIsValidTrackName && bIsValidTime)
806     Объявляет — FAnimNotifyEvent& NewEvent = AnimationSequenceBase->Notifies.AddDefaulted_GetRef();
808     Записывает в NewEvent.NotifyName значение NAME_None
809     Вызывает NewEvent.Link(AnimationSequenceBase, StartTime)
810     Записывает в NewEvent.TriggerTimeOffset значение GetTriggerTimeOffsetForType(AnimationSequenceBase->CalculateOffsetForNotify(StartTime))
811     Записывает в NewEvent.TrackIndex значение GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName)
812     Записывает в NewEvent.Notify значение nullptr
813     Записывает в NewEvent.Guid значение FGuid::NewGuid()
815     Если (NotifyStateClass)
817       Записывает в NotifyState значение NewObject<UAnimNotifyState>(AnimationSequenceBase, NotifyStateClass, NAME_None, RF_Transactional)
818       Записывает в NewEvent.NotifyStateClass значение NotifyState
821       Если (NewEvent.NotifyStateClass)
823         Записывает в NewEvent.NotifyName значение FName(*NewEvent.NotifyStateClass->GetNotifyName())
824         Вызывает NewEvent.SetDuration(Duration)
825         Вызывает NewEvent.EndLink.Link(AnimationSequenceBase, NewEvent.EndLink.GetTime())
828     Иначе
830       Записывает в NewEvent.NotifyStateClass значение nullptr
834     Вызывает AnimationSequenceBase->RefreshCacheData()
836   Иначе
838     Если (!bIsValidTrackName)
840       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
843     Если (!bIsValidTime)
845       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "%f is outside of Animation Sequence %ls range", StartTime, *AnimationSequenceBase->GetName())
849 Иначе
851   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddAnimationNotifyStateEvent")
854 Возвращает NotifyState
```

<a id="sym-1001797"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyEventObject

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 857 · function

```
void UAnimationBlueprintLibrary::AddAnimationNotifyEventObject(UAnimSequenceBase * AnimationSequenceBase,float StartTime,UAnimNotify * Notify,FName NotifyTrackName)
```

AST · строки 857–909

```
859 Если (AnimationSequenceBase)
861   Объявляет — const bool bValidNotify = Notify != nullptr;
862   Объявляет — const bool bValidOuter = bValidNotify && Notify->GetOuter() == AnimationSequenceBase;
863   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
864   Объявляет — const bool bIsValidTime = IsValidTimeInternal(AnimationSequenceBase, StartTime);
866   Если (bValidNotify && bValidOuter && bIsValidTrackName && bIsValidTime)
868     Объявляет — FAnimNotifyEvent& NewEvent = AnimationSequenceBase->Notifies.AddDefaulted_GetRef();
870     Записывает в NewEvent.NotifyName значение NAME_None
871     Вызывает NewEvent.Link(AnimationSequenceBase, StartTime)
872     Записывает в NewEvent.TriggerTimeOffset значение GetTriggerTimeOffsetForType(AnimationSequenceBase->CalculateOffsetForNotify(StartTime))
873     Записывает в NewEvent.TrackIndex значение GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName)
874     Записывает в NewEvent.NotifyStateClass значение nullptr
875     Записывает в NewEvent.Notify значение Notify
876     Записывает в NewEvent.Guid значение FGuid::NewGuid()
879     Вызывает AnimationSequenceBase->RefreshCacheData()
881   Иначе
883     Если (!bValidNotify)
885       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Notify in AddAnimationNotifyEventObject")
888     Если (!bValidOuter)
890       Объявляет — const FString NotifyName = bValidNotify ? Notify->GetName() : "Invalid Notify";
891       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify %ls Outer is not %ls", *NotifyName, *AnimationSequenceBase->GetName())
894     Если (!bIsValidTrackName)
896       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
899     Если (!bIsValidTime)
901       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "%f is outside of Animation Sequence %ls range", StartTime, *AnimationSequenceBase->GetName())
905 Иначе
907   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddAnimationNotifyEventObject")
```

<a id="sym-1001798"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyStateEventObject

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 911 · function

```
void UAnimationBlueprintLibrary::AddAnimationNotifyStateEventObject(UAnimSequenceBase * AnimationSequenceBase,float StartTime,float Duration,UAnimNotifyState * NotifyState,FName NotifyTrackName)
```

AST · строки 911–965

```
913 Если (AnimationSequenceBase)
915   Объявляет — const bool bValidNotifyState = NotifyState != nullptr;
916   Объявляет — const bool bValidOuter = bValidNotifyState && NotifyState->GetOuter() == AnimationSequenceBase;
917   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
918   Объявляет — const bool bIsValidTime = IsValidTimeInternal(AnimationSequenceBase, StartTime);
920   Если (bValidNotifyState && bValidOuter && bIsValidTrackName && bIsValidTime)
922     Объявляет — FAnimNotifyEvent& NewEvent = AnimationSequenceBase->Notifies.AddDefaulted_GetRef();
924     Записывает в NewEvent.NotifyName значение NAME_None
925     Вызывает NewEvent.Link(AnimationSequenceBase, StartTime)
926     Записывает в NewEvent.TriggerTimeOffset значение GetTriggerTimeOffsetForType(AnimationSequenceBase->CalculateOffsetForNotify(StartTime))
927     Записывает в NewEvent.TrackIndex значение GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName)
928     Записывает в NewEvent.NotifyStateClass значение NotifyState
929     Записывает в NewEvent.Notify значение nullptr
930     Вызывает NewEvent.SetDuration(Duration)
931     Вызывает NewEvent.EndLink.Link(AnimationSequenceBase, NewEvent.EndLink.GetTime())
932     Записывает в NewEvent.Guid значение FGuid::NewGuid()
935     Вызывает AnimationSequenceBase->RefreshCacheData()
937   Иначе
939     Если (!bValidNotifyState)
941       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Notify in AddAnimationNotifyEventObject")
944     Если (!bValidOuter)
946       Объявляет — const FString NotifyName = bValidNotifyState ? NotifyState->GetName() : "Invalid Notify";
947       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify %ls Outer is not %ls", *NotifyName, *AnimationSequenceBase->GetName())
950     Если (!bIsValidTrackName)
952       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
955     Если (!bIsValidTime)
957       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "%f is outside of Animation Sequence %ls range", StartTime, *AnimationSequenceBase->GetName())
961 Иначе
963   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddAnimationNotifyEventObject")
```

<a id="sym-1001799"></a>

## ReplaceAnimNotifies_Helper

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 967 · function

```
void ReplaceAnimNotifies_Helper(UAnimSequenceBase * AnimationSequence,UClass * OldNotifyClass,UClass * NewNotifyClass,FOnNotifyReplaced OnNotifyReplaced,FOnNotifyStateReplaced OnNotifyStateReplaced)
```

AST · строки 967–1059

```
969 Если (AnimationSequence)
971   Если (OldNotifyClass != nullptr && NewNotifyClass != nullptr)
973     Объявляет — bool bModified = false;
974     Цикл — for(int32 NotifyIndex = 0; NotifyIndex < AnimationSequence->Notifies.Num(); ++NotifyIndex)
976       Объявляет — FAnimNotifyEvent& NotifyEvent = AnimationSequence->Notifies[NotifyIndex];
978       Если ((NotifyEvent.Notify && NotifyEvent.Notify->GetClass() == OldNotifyClass) || (NotifyEvent.NotifyStateClass && NotifyEvent.NotifyStateClass->GetClass() == OldNotifyClass))
982         Записывает в bModified значение true
985         Объявляет — float StartTime = NotifyEvent.GetTime();
986         Объявляет — float Length = NotifyEvent.GetDuration();
987         Объявляет — int32 TargetTrackIndex = NotifyEvent.TrackIndex;
988         Объявляет — float TriggerTimeOffset = NotifyEvent.TriggerTimeOffset;
989         Объявляет — float EndTriggerTimeOffset = NotifyEvent.EndTriggerTimeOffset;
990         Объявляет — int32 SlotIndex = NotifyEvent.GetSlotIndex();
991         Объявляет — int32 EndSlotIndex = NotifyEvent.EndLink.GetSlotIndex();
992         Объявляет — int32 SegmentIndex = NotifyEvent.GetSegmentIndex();
993         Объявляет — int32 EndSegmentIndex = NotifyEvent.GetSegmentIndex();
994         Объявляет — EAnimLinkMethod::Type LinkMethod = NotifyEvent.GetLinkMethod();
995         Объявляет — EAnimLinkMethod::Type EndLinkMethod = NotifyEvent.EndLink.GetLinkMethod();
996         Объявляет — UAnimNotify* OldNotify = NotifyEvent.Notify;
997         Объявляет — UAnimNotifyState* OldNotifyState = NotifyEvent.NotifyStateClass;
1000         Вызывает AnimationSequence->Notifies.RemoveAt(NotifyIndex, EAllowShrinking::No)
1003         Вызывает AnimationSequence->Notifies.InsertDefaulted(NotifyIndex)
1004         Объявляет — FAnimNotifyEvent& NewEvent = AnimationSequence->Notifies[NotifyIndex];
1007         Записывает в NewEvent.NotifyName значение NAME_None
1008         Вызывает NewEvent.Link(AnimationSequence, StartTime)
1009         Записывает в NewEvent.TriggerTimeOffset значение TriggerTimeOffset
1010         Записывает в NewEvent.TrackIndex значение TargetTrackIndex
1011         Вызывает NewEvent.ChangeSlotIndex(SlotIndex)
1012         Вызывает NewEvent.SetSegmentIndex(SegmentIndex)
1013         Вызывает NewEvent.ChangeLinkMethod(LinkMethod)
1014         Записывает в NewEvent.Guid значение FGuid::NewGuid()
1016         Объявляет — UObject* AnimNotifyClass = NewObject<UObject>(AnimationSequence, NewNotifyClass, NAME_None, RF_Transactional);
1017         Записывает в NewEvent.NotifyStateClass значение Cast<UAnimNotifyState>(AnimNotifyClass)
1018         Записывает в NewEvent.Notify значение Cast<UAnimNotify>(AnimNotifyClass)
1021         Если (NewEvent.NotifyStateClass)
1023           Записывает в NewEvent.NotifyName значение FName(*NewEvent.NotifyStateClass->GetNotifyName())
1024           Вызывает NewEvent.SetDuration(Length)
1025           Записывает в NewEvent.EndTriggerTimeOffset значение EndTriggerTimeOffset
1026           Вызывает NewEvent.EndLink.ChangeSlotIndex(EndSlotIndex)
1027           Вызывает NewEvent.EndLink.SetSegmentIndex(EndSegmentIndex)
1028           Вызывает NewEvent.EndLink.ChangeLinkMethod(EndLinkMethod)
1030           Вызывает OnNotifyStateReplaced.ExecuteIfBound(OldNotifyState, NewEvent.NotifyStateClass)
1032         Иначе
1032           Если (NewEvent.Notify)
1034             Записывает в NewEvent.NotifyName значение FName(*NewEvent.Notify->GetNotifyName())
1036             Вызывает OnNotifyReplaced.ExecuteIfBound(OldNotify, NewEvent.Notify)
1039         Вызывает NewEvent.Update()
1043     Если (bModified)
1046       Вызывает AnimationSequence->MarkPackageDirty()
1047       Вызывает AnimationSequence->RefreshCacheData()
1050   Иначе
1052     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Notify Class for ReplaceAnimNotifies")
1055 Иначе
1057   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for ReplaceAnimNotifies")
```

<a id="sym-1001800"></a>

## UAnimationBlueprintLibrary::ReplaceAnimNotifyStates

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1061 · function

```
void UAnimationBlueprintLibrary::ReplaceAnimNotifyStates(UAnimSequenceBase * AnimationSequenceBase,TSubclassOf<UAnimNotifyState> OldNotifyClass,TSubclassOf<UAnimNotifyState> NewNotifyClass,FOnNotifyStateReplaced OnNotifyStateReplaced)
```

AST · строки 1061–1064

```
1063 Вызывает ReplaceAnimNotifies_Helper(AnimationSequenceBase, OldNotifyClass.Get(), NewNotifyClass.Get(), FOnNotifyReplaced(), OnNotifyStateReplaced)
```

<a id="sym-1001801"></a>

## UAnimationBlueprintLibrary::ReplaceAnimNotifies

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1066 · function

```
void UAnimationBlueprintLibrary::ReplaceAnimNotifies(UAnimSequenceBase * AnimationSequenceBase,TSubclassOf<UAnimNotify> OldNotifyClass,TSubclassOf<UAnimNotify> NewNotifyClass,FOnNotifyReplaced OnNotifyReplaced)
```

AST · строки 1066–1069

```
1068 Вызывает ReplaceAnimNotifies_Helper(AnimationSequenceBase, OldNotifyClass.Get(), NewNotifyClass.Get(), OnNotifyReplaced, FOnNotifyStateReplaced())
```

<a id="sym-1001802"></a>

## UAnimationBlueprintLibrary::CopyAnimNotifiesFromSequence

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1071 · function

```
void UAnimationBlueprintLibrary::CopyAnimNotifiesFromSequence(UAnimSequenceBase * SourceAnimationSequenceBase,UAnimSequenceBase * DestinationAnimSequenceBase,bool bDeleteExistingNotifies)
```

AST · строки 1071–1090

```
1073 Если (SourceAnimationSequenceBase == nullptr)
1075   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Source Animation Sequence for CopyAnimNotifiesFromSequence")
1077 Иначе
1077   Если (DestinationAnimSequenceBase == nullptr)
1079     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Destination Animation Sequence for CopyAnimNotifiesFromSequence")
1081   Иначе
1081     Если (SourceAnimationSequenceBase == DestinationAnimSequenceBase)
1083       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Source and Destination Animation Sequence are the same for CopyAnimNotifiesFromSequence")
1085     Иначе
1087       Объявляет — const bool bShowDialogs = false;
1088       Вызывает UE::Anim::CopyNotifies(SourceAnimationSequenceBase, DestinationAnimSequenceBase, bShowDialogs, bDeleteExistingNotifies)
```

<a id="sym-1001803"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByName

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1092 · function

```
int32 UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByName(UAnimSequenceBase * AnimationSequenceBase,FName NotifyName)
```

AST · строки 1092–1112

```
1094 Объявляет — int32 NumRemovedEvents = 0;
1095 Если (AnimationSequenceBase)
1097   Записывает в NumRemovedEvents значение AnimationSequenceBase->Notifies.RemoveAll( [&](const FAnimNotifyEvent& Event) { return Event.NotifyName == NotifyName; })
1104   Вызывает AnimationSequenceBase->RefreshCacheData()
1106 Иначе
1108   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAnimationNotifyEventsByName")
1111 Возвращает NumRemovedEvents
```

<a id="sym-1001804"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByName::__anon6336fa990402

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1099 · function

```
UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByName::__anon6336fa990402(const FAnimNotifyEvent& Event)
```

Лямбда AST · строки 1099–1101

```
1098 Захват лямбды — [&]
1100 Возвращает Event.NotifyName == NotifyName
```

<a id="sym-1001805"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByTrack

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1114 · function

```
int32 UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByTrack(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

AST · строки 1114–1144

```
1116 Объявляет — int32 NumRemovedEvents = 0;
1117 Если (AnimationSequenceBase)
1119   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
1120   Если (bIsValidTrackName)
1122     Объявляет — const int32 TrackIndex = GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
1123     Записывает в NumRemovedEvents значение AnimationSequenceBase->Notifies.RemoveAll( [&](const FAnimNotifyEvent& Event) { return Event.TrackIndex == TrackIndex; })
1130     Вызывает AnimationSequenceBase->RefreshCacheData()
1132   Иначе
1134     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
1137 Иначе
1139   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAnimationNotifyEventsByTrack")
1143 Возвращает NumRemovedEvents
```

<a id="sym-1001806"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByTrack::__anon6336fa990502

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1125 · function

```
UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByTrack::__anon6336fa990502(const FAnimNotifyEvent& Event)
```

Лямбда AST · строки 1125–1127

```
1124 Захват лямбды — [&]
1126 Возвращает Event.TrackIndex == TrackIndex
```

<a id="sym-1001807"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyTrackNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1146 · function

```
void UAnimationBlueprintLibrary::GetAnimationNotifyTrackNames(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> & TrackNames)
```

AST · строки 1146–1160

```
1148 Вызывает TrackNames.Empty()
1149 Если (AnimationSequenceBase)
1151   Перебор — for (const FAnimNotifyTrack& Track : AnimationSequenceBase->AnimNotifyTracks)
1153     Вызывает TrackNames.AddUnique(Track.TrackName)
1156 Иначе
1158   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetAnimationNotifyTrackNames")
```

<a id="sym-1001808"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyTrack

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1162 · function

```
void UAnimationBlueprintLibrary::AddAnimationNotifyTrack(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,FLinearColor TrackColor)
```

AST · строки 1162–1187

```
1164 Если (AnimationSequenceBase)
1166   Объявляет — const bool bExistingTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
1167   Если (!bExistingTrackName)
1169     Объявляет — FAnimNotifyTrack NewTrack;
1170     Записывает в NewTrack.TrackName значение NotifyTrackName
1171     Записывает в NewTrack.TrackColor значение TrackColor
1172     Вызывает AnimationSequenceBase->AnimNotifyTracks.Add(NewTrack)
1175     Вызывает AnimationSequenceBase->RefreshCacheData()
1177   Иначе
1179     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls already exists on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
1182 Иначе
1184   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddAnimationNotifyTrack")
```

<a id="sym-1001809"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1189 · function

```
void UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

AST · строки 1189–1231

```
1191 Если (AnimationSequenceBase)
1193   Объявляет — const int32 TrackIndexToDelete = GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
1194   Если (TrackIndexToDelete != INDEX_NONE)
1197     Вызывает AnimationSequenceBase->Notifies.RemoveAll([&](const FAnimNotifyEvent& Notify) { return Notify.TrackIndex == TrackIndexToDelete; })
1200     Перебор — for (FAnimNotifyEvent& Notify : AnimationSequenceBase->Notifies)
1202       Если (Notify.TrackIndex > TrackIndexToDelete)
1204         Записывает в Notify.TrackIndex значение Notify.TrackIndex - 1
1208     Если (UAnimSequence* AnimationSequence = Cast<UAnimSequence>(AnimationSequenceBase))
1210       Вызывает AnimationSequence->AuthoredSyncMarkers.RemoveAll([&](const FAnimSyncMarker& Marker) { return Marker.TrackIndex == TrackIndexToDelete; })
1211       Перебор — for (FAnimSyncMarker& SyncMarker : AnimationSequence->AuthoredSyncMarkers)
1213         Если (SyncMarker.TrackIndex > TrackIndexToDelete)
1215           Записывает в SyncMarker.TrackIndex значение SyncMarker.TrackIndex - 1
1221     Вызывает AnimationSequenceBase->AnimNotifyTracks.RemoveAt(TrackIndexToDelete)
1224     Вызывает AnimationSequenceBase->RefreshCacheData()
1227 Иначе
1229   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAnimationNotifyTrack")
```

<a id="sym-1001810"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack::__anon6336fa990602

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1197 · function

```
UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack::__anon6336fa990602(const FAnimNotifyEvent& Notify)
```

Лямбда AST · строки 1197–1197

```
1197 Захват лямбды — [&]
1197 Возвращает Notify.TrackIndex == TrackIndexToDelete
```

<a id="sym-1001811"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack::__anon6336fa990702

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1210 · function

```
UAnimationBlueprintLibrary::RemoveAnimationNotifyTrack::__anon6336fa990702(const FAnimSyncMarker& Marker)
```

Лямбда AST · строки 1210–1210

```
1210 Захват лямбды — [&]
1210 Возвращает Marker.TrackIndex == TrackIndexToDelete
```

<a id="sym-1001812"></a>

## UAnimationBlueprintLibrary::RemoveAllAnimationNotifyTracks

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1233 · function

```
void UAnimationBlueprintLibrary::RemoveAllAnimationNotifyTracks(UAnimSequenceBase * AnimationSequenceBase)
```

AST · строки 1233–1257

```
1235 Если (AnimationSequenceBase)
1237   Вызывает AnimationSequenceBase->Notifies.Empty()
1238   Если (UAnimSequence* AnimationSequence = Cast<UAnimSequence>(AnimationSequenceBase))
1240     Вызывает AnimationSequence->AuthoredSyncMarkers.Empty()
1244   Вызывает AnimationSequenceBase->AnimNotifyTracks.SetNum(1)
1247   Вызывает AnimationSequenceBase->AnimNotifyTracks[0].Notifies.Empty()
1248   Вызывает AnimationSequenceBase->AnimNotifyTracks[0].SyncMarkers.Empty()
1251   Вызывает AnimationSequenceBase->RefreshCacheData()
1253 Иначе
1255   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAllAnimationNotifyTracks")
```

<a id="sym-1001813"></a>

## UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1259 · function

```
bool UAnimationBlueprintLibrary::IsValidAnimNotifyTrackName(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

AST · строки 1259–1272

```
1261 Объявляет — bool bIsValid = false;
1262 Если (AnimationSequenceBase)
1264   Записывает в bIsValid значение GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName) != INDEX_NONE
1266 Иначе
1268   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for IsValidAnimNotifyTrackName")
1271 Возвращает bIsValid
```

<a id="sym-1001814"></a>

## UAnimationBlueprintLibrary::GetTrackIndexForAnimationNotifyTrackName

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1274 · function

```
int32 UAnimationBlueprintLibrary::GetTrackIndexForAnimationNotifyTrackName(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

AST · строки 1274–1281

```
1276 Возвращает AnimationSequenceBase->AnimNotifyTracks.IndexOfByPredicate( [&](const FAnimNotifyTrack& Track) { return Track.TrackName == NotifyTrackName; })
```

<a id="sym-1001815"></a>

## UAnimationBlueprintLibrary::GetTrackIndexForAnimationNotifyTrackName::__anon6336fa990802

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1278 · function

```
UAnimationBlueprintLibrary::GetTrackIndexForAnimationNotifyTrackName::__anon6336fa990802(const FAnimNotifyTrack& Track)
```

Лямбда AST · строки 1278–1280

```
1277 Захват лямбды — [&]
1279 Возвращает Track.TrackName == NotifyTrackName
```

<a id="sym-1001816"></a>

## UAnimationBlueprintLibrary::GetNotifyTrackByName

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1283 · function

```
const FAnimNotifyTrack & UAnimationBlueprintLibrary::GetNotifyTrackByName(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

Границы Ctags · строки 1283–1288

```
1285 Объявляет — const int32 TrackIndex = GetTrackIndexForAnimationNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
1286 Вызывает checkf(TrackIndex != INDEX_NONE, TEXT("Notify Track %s does not exist on %s"), *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
1287 Возвращает AnimationSequenceBase->AnimNotifyTracks[TrackIndex]
```

<a id="sym-1001817"></a>

## UAnimationBlueprintLibrary::GetAnimNotifyEventTriggerTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1290 · function

```
float UAnimationBlueprintLibrary::GetAnimNotifyEventTriggerTime(const FAnimNotifyEvent & NotifyEvent)
```

Возвращает результат NotifyEvent.GetTriggerTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1290–1293

```
1292 Возвращает NotifyEvent.GetTriggerTime()
```

<a id="sym-1001818"></a>

## UAnimationBlueprintLibrary::GetAnimNotifyEventDuration

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1295 · function

```
float UAnimationBlueprintLibrary::GetAnimNotifyEventDuration(const FAnimNotifyEvent & NotifyEvent)
```

AST · строки 1295–1298

```
1297 Возвращает NotifyEvent.Duration
```

<a id="sym-1001819"></a>

## UAnimationBlueprintLibrary::GetAnimationSyncMarkersForTrack

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1300 · function

```
void UAnimationBlueprintLibrary::GetAnimationSyncMarkersForTrack(const UAnimSequence * AnimationSequence,FName NotifyTrackName,TArray<FAnimSyncMarker> & Markers)
```

AST · строки 1300–1325

```
1302 Вызывает Markers.Empty()
1303 Если (AnimationSequence)
1305   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequence, NotifyTrackName);
1307   Если (bIsValidTrackName)
1309     Объявляет — const FAnimNotifyTrack& Track = GetNotifyTrackByName(AnimationSequence, NotifyTrackName);
1310     Вызывает Markers.Empty(Track.SyncMarkers.Num())
1311     Перебор — for (FAnimSyncMarker* Marker : Track.SyncMarkers)
1313       Вызывает Markers.Add(*Marker)
1316   Иначе
1318     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequence->GetName())
1321 Иначе
1323   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddVectorCurveKey")
```

<a id="sym-1001820"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyEventsForTrack

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1327 · function

```
void UAnimationBlueprintLibrary::GetAnimationNotifyEventsForTrack(const UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,TArray<FAnimNotifyEvent> & Events)
```

AST · строки 1327–1352

```
1329 Вызывает Events.Empty()
1330 Если (AnimationSequenceBase)
1332   Объявляет — const bool bIsValidTrackName = IsValidAnimNotifyTrackName(AnimationSequenceBase, NotifyTrackName);
1334   Если (bIsValidTrackName)
1336     Объявляет — const FAnimNotifyTrack& Track = GetNotifyTrackByName(AnimationSequenceBase, NotifyTrackName);
1337     Вызывает Events.Empty(Track.Notifies.Num())
1338     Перебор — for (FAnimNotifyEvent* Event : Track.Notifies)
1340       Вызывает Events.Add(*Event)
1343   Иначе
1345     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Animation Notify Track %ls does not exist on Animation Sequence %ls", *NotifyTrackName.ToString(), *AnimationSequenceBase->GetName())
1348 Иначе
1350   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddVectorCurveKey")
```

<a id="sym-1001821"></a>

## UAnimationBlueprintLibrary::AddCurve

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1354 · function

```
void UAnimationBlueprintLibrary::AddCurve(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,ERawCurveTrackTypes CurveType,bool bMetaDataCurve)
```

AST · строки 1354–1397

```
1356 Если (AnimationSequenceBase)
1358   Объявляет — static const ESmartNameContainerType ContainerForCurveType[(int32)ERawCurveTrackTypes::RCT_MAX] = { ESmartNameContainerType::SNCT_CurveMapping, ESmartNameContainerType::SNCT_CurveMapping, ESmartNameContainerType::SNCT_TrackCurveMapping };
1359   Объявляет — const ESmartNameContainerType CurveContainer = ContainerForCurveType[(int32)CurveType];
1360   Объявляет — const int32 CurveFlags = bMetaDataCurve ? AACF_Metadata : AACF_DefaultCurve;
1365   Объявляет — const bool bValidMetaData = !bMetaDataCurve || (bMetaDataCurve && CurveType == ERawCurveTrackTypes::RCT_Float);
1367   Объявляет — const bool bValidTransformCurveData = CurveType != ERawCurveTrackTypes::RCT_Transform || (AnimationSequenceBase->GetSkeleton() && DoesBoneNameExistInternal(AnimationSequenceBase->GetSkeleton(), CurveName));
1369   Если (bValidMetaData && bValidTransformCurveData )
1372     Объявляет — const bool bCurveAdded = AddCurveInternal(AnimationSequenceBase, CurveName, CurveFlags, CurveType);
1374     Если (!bCurveAdded)
1377       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Curve %ls already exists on the Skeleton %ls.", *CurveName.ToString(), *AnimationSequenceBase->GetSkeleton()->GetName())
1380   Иначе
1382     Если (!bValidMetaData)
1384       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Curve type to be create as metadata, currently only float curves are supported as metadata.")
1387     Если (!bValidTransformCurveData)
1389       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Transform Curve name, the supplied name %ls does not exist on the Skeleton %ls.", *CurveName.ToString(), AnimationSequenceBase->GetSkeleton() ? *AnimationSequenceBase->GetSkeleton()->GetName() : TEXT("Invalid Skeleton"))
1393 Иначе
1395   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for AddCurve")
```

<a id="sym-1001822"></a>

## UAnimationBlueprintLibrary::RemoveCurve

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1399 · function

```
void UAnimationBlueprintLibrary::RemoveCurve(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,bool bRemoveNameFromSkeleton)
```

AST · строки 1399–1417

```
1401 Если (AnimationSequenceBase)
1403   Объявляет — const ERawCurveTrackTypes CurveType = RetrieveCurveTypeForCurve(AnimationSequenceBase, CurveName);
1404   Если (CurveType != ERawCurveTrackTypes::RCT_MAX)
1406     Объявляет — const bool bCurveRemoved = RemoveCurveInternal(AnimationSequenceBase, CurveName, CurveType);
1408   Иначе
1410     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Could not find SmartName Container for Curve Name %ls while trying to remove the curve", *CurveName.ToString())
1413 Иначе
1415   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveCurve")
```

<a id="sym-1001823"></a>

## UAnimationBlueprintLibrary::RemoveAllCurveData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1419 · function

```
void UAnimationBlueprintLibrary::RemoveAllCurveData(UAnimSequenceBase * AnimationSequenceBase)
```

AST · строки 1419–1432

```
1421 Если (AnimationSequenceBase)
1423   Объявляет — IAnimationDataController& Controller = AnimationSequenceBase->GetController();
1425   Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float)
1426   Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Transform)
1428 Иначе
1430   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAllCurveData")
```

<a id="sym-1001824"></a>

## UAnimationBlueprintLibrary::AddTransformationCurveKey

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1434 · function

```
void UAnimationBlueprintLibrary::AddTransformationCurveKey(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const float Time,const FTransform & Transform)
```

AST · строки 1434–1451

```
1436 Если (AnimationSequenceBase)
1438   Объявляет — TArray<float> TimeArray;
1439   Объявляет — TArray<FTransform> TransformArray;
1441   Вызывает TimeArray.Add(Time)
1442   Вызывает TransformArray.Add(Transform)
1444   Вызывает AddCurveKeysInternal<FTransform, FTransformCurve, ERawCurveTrackTypes::RCT_Transform>(AnimationSequenceBase, CurveName, TimeArray, TransformArray)
1446 Иначе
1448   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddTransformationCurveKey")
```

<a id="sym-1001825"></a>

## UAnimationBlueprintLibrary::AddTransformationCurveKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1453 · function

```
void UAnimationBlueprintLibrary::AddTransformationCurveKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<FTransform> & Transforms)
```

AST · строки 1453–1470

```
1455 Если (AnimationSequenceBase)
1457   Если (Times.Num() == Transforms.Num())
1459     Вызывает AddCurveKeysInternal<FTransform, FTransformCurve, ERawCurveTrackTypes::RCT_Transform>(AnimationSequenceBase, CurveName, Times, Transforms)
1461   Иначе
1463     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Number of Time values %i does not match the number of Transforms %i in AddTransformationCurveKeys", Times.Num(), Transforms.Num())
1466 Иначе
1468   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddTransformationCurveKeys")
```

<a id="sym-1001826"></a>

## UAnimationBlueprintLibrary::AddFloatCurveKey

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1473 · function

```
void UAnimationBlueprintLibrary::AddFloatCurveKey(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const float Time,const float Value)
```

AST · строки 1473–1490

```
1475 Если (AnimationSequenceBase)
1477   Объявляет — TArray<float> TimeArray;
1478   Объявляет — TArray<float> ValueArray;
1480   Вызывает TimeArray.Add(Time)
1481   Вызывает ValueArray.Add(Value)
1483   Вызывает AddCurveKeysInternal<float, FFloatCurve, ERawCurveTrackTypes::RCT_Float>(AnimationSequenceBase, CurveName, TimeArray, ValueArray)
1485 Иначе
1487   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddFloatCurveKey")
```

<a id="sym-1001827"></a>

## UAnimationBlueprintLibrary::AddFloatCurveKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1492 · function

```
void UAnimationBlueprintLibrary::AddFloatCurveKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<float> & Values)
```

AST · строки 1492–1511

```
1494 Если (AnimationSequenceBase)
1496   Если (Times.Num() == Values.Num())
1498     Вызывает AddCurveKeysInternal<float, FFloatCurve, ERawCurveTrackTypes::RCT_Float>(AnimationSequenceBase, CurveName, Times, Values)
1500   Иначе
1502     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Number of Time values %i does not match the number of Values %i in AddFloatCurveKeys", Times.Num(), Values.Num())
1505 Иначе
1507   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddFloatCurveKeys")
```

<a id="sym-1001828"></a>

## UAnimationBlueprintLibrary::AddVectorCurveKey

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1513 · function

```
void UAnimationBlueprintLibrary::AddVectorCurveKey(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const float Time,const FVector Vector)
```

AST · строки 1513–1530

```
1515 Если (AnimationSequenceBase)
1517   Объявляет — TArray<float> TimeArray;
1518   Объявляет — TArray<FVector> VectorArray;
1520   Вызывает TimeArray.Add(Time)
1521   Вызывает VectorArray.Add(Vector)
1523   Вызывает AddCurveKeysInternal<FVector, FVectorCurve, ERawCurveTrackTypes::RCT_Vector>(AnimationSequenceBase, CurveName, TimeArray, VectorArray)
1525 Иначе
1527   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddVectorCurveKey")
```

<a id="sym-1001829"></a>

## UAnimationBlueprintLibrary::AddVectorCurveKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1532 · function

```
void UAnimationBlueprintLibrary::AddVectorCurveKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<FVector> & Vectors)
```

AST · строки 1532–1549

```
1534 Если (AnimationSequenceBase)
1536   Если (Times.Num() == Vectors.Num())
1538     Вызывает AddCurveKeysInternal<FVector, FVectorCurve, ERawCurveTrackTypes::RCT_Vector>(AnimationSequenceBase, CurveName, Times, Vectors)
1540   Иначе
1542     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Number of Time values %i does not match the number of Vectors %i in AddVectorCurveKeys", Times.Num(), Vectors.Num())
1545 Иначе
1547   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddVectorCurveKeys")
```

<a id="sym-1001830"></a>

## SetControllerCurveKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1551 · function

```
void SetControllerCurveKeys(IAnimationDataController & Controller,FName Name,const TArray<float> & Times,const TArray<float> & Values)
```

AST · строки 1551–1559

```
1553 Объявляет — const int32 NumKeys = Values.Num();
1554 Объявляет — const FAnimationCurveIdentifier CurveId(Name, ERawCurveTrackTypes::RCT_Float);
1555 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
1557   Вызывает Controller.SetCurveKey(CurveId, { Times[KeyIndex], Values[KeyIndex] })
```

<a id="sym-1001831"></a>

## SetControllerCurveKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1561 · function

```
void SetControllerCurveKeys(IAnimationDataController & Controller,FName Name,const TArray<float> & Times,const TArray<FTransform> & Values)
```

AST · строки 1561–1569

```
1563 Объявляет — const int32 NumKeys = Values.Num();
1564 Объявляет — const FAnimationCurveIdentifier CurveId(Name, ERawCurveTrackTypes::RCT_Transform);
1565 Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
1567   Вызывает Controller.SetTransformCurveKey(CurveId, Times[KeyIndex], Values[KeyIndex])
```

<a id="sym-1001832"></a>

## SetControllerCurveKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1571 · function

```
void SetControllerCurveKeys(IAnimationDataController & Controller,FName Name,const TArray<float> & Times,const TArray<FVector> & Values)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1571–1574

```
1573 Вызывает ensure(false)
```

<a id="sym-1001833"></a>

## UAnimationBlueprintLibrary::AddCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1577 · function

```
void UAnimationBlueprintLibrary::AddCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<DataType> & KeyData)
```

AST · строки 1577–1589

```
1579 Вызывает checkf(Times.Num() == KeyData.Num(), TEXT("Not enough key data supplied"))
1582 Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, CurveType);
1583 Объявляет — const CurveClass* Curve = static_cast<const CurveClass*>(AnimationSequenceBase->GetDataModel()->FindCurve(CurveId));
1584 Если (Curve)
1586   Объявляет — IAnimationDataController& Controller = AnimationSequenceBase->GetController();
1587   Вызывает SetControllerCurveKeys(Controller, CurveName, Times, KeyData)
```

<a id="sym-1001834"></a>

## UAnimationBlueprintLibrary::AddCurveInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1591 · function

```
bool UAnimationBlueprintLibrary::AddCurveInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,int32 CurveFlags,ERawCurveTrackTypes SupportedCurveType)
```

AST · строки 1591–1611

```
1594 Объявляет — FAnimationCurveIdentifier CurveId(CurveName, SupportedCurveType);
1596 Объявляет — bool bCurveAdded = false;
1598 Объявляет — const FAnimCurveBase* ExistingCurve = AnimationSequenceBase->GetDataModel()->FindCurve(CurveId);
1599 Если (ExistingCurve == nullptr)
1601   Объявляет — IAnimationDataController& Controller = AnimationSequenceBase->GetController();
1602   Вызывает Controller.AddCurve(CurveId, CurveFlags)
1603   Записывает в bCurveAdded значение AnimationSequenceBase->GetDataModel()->FindCurve(CurveId) != nullptr
1605 Иначе
1610 Возвращает bCurveAdded
```

<a id="sym-1001835"></a>

## UAnimationBlueprintLibrary::RemoveCurveInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1613 · function

```
bool UAnimationBlueprintLibrary::RemoveCurveInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,ERawCurveTrackTypes SupportedCurveType)
```

AST · строки 1613–1624

```
1615 Вызывает checkf(AnimationSequenceBase != nullptr, TEXT("Invalid Animation Sequence ptr"))
1616 Объявляет — bool bRemoved = false;
1618 Объявляет — IAnimationDataController& Controller = AnimationSequenceBase->GetController();
1620 Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, SupportedCurveType);
1621 Записывает в bRemoved значение Controller.RemoveCurve(CurveId)
1623 Возвращает bRemoved
```

<a id="sym-1001836"></a>

## UAnimationBlueprintLibrary::DoesBoneNameExist

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1626 · function

```
void UAnimationBlueprintLibrary::DoesBoneNameExist(UAnimSequence * AnimationSequence,FName BoneName,bool & bExists)
```

AST · строки 1626–1645

```
1628 Записывает в bExists значение false
1629 Если (AnimationSequence)
1631   Объявляет — USkeleton* Skeleton = AnimationSequence->GetSkeleton();
1632   Если (Skeleton)
1634     Записывает в bExists значение DoesBoneNameExistInternal(Skeleton, BoneName)
1636   Иначе
1638     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "No Skeleton found for Animation Sequence %ls", *AnimationSequence->GetName())
1641 Иначе
1643   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for DoesBoneNameExist")
```

<a id="sym-1001837"></a>

## UAnimationBlueprintLibrary::DoesBoneNameExistInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1647 · function

```
bool UAnimationBlueprintLibrary::DoesBoneNameExistInternal(USkeleton * Skeleton,FName BoneName)
```

AST · строки 1647–1651

```
1649 Вызывает checkf(Skeleton != nullptr, TEXT("Invalid Skeleton ptr"))
1650 Возвращает Skeleton->GetReferenceSkeleton().FindBoneIndex(BoneName) != INDEX_NONE
```

<a id="sym-1001838"></a>

## UAnimationBlueprintLibrary::GetNumCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1653 · function

```
int32 UAnimationBlueprintLibrary::GetNumCurveMetaData(const USkeleton * Skeleton)
```

AST · строки 1653–1665

```
1655 Если (Skeleton)
1657   Возвращает Skeleton->GetNumCurveMetaData()
1659 Иначе
1661   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for GetNumCurveMetaData")
1664 Возвращает 0
```

<a id="sym-1001839"></a>

## UAnimationBlueprintLibrary::AddCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1667 · function

```
bool UAnimationBlueprintLibrary::AddCurveMetaData(USkeleton * Skeleton,FName CurveName,bool bTransact)
```

AST · строки 1667–1679

```
1669 Если (Skeleton)
1671   Возвращает Skeleton->AddCurveMetaData(CurveName, bTransact)
1673 Иначе
1675   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for AddCurveMetaData")
1678 Возвращает false
```

<a id="sym-1001840"></a>

## UAnimationBlueprintLibrary::GetCurveMetaDataNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1681 · function

```
void UAnimationBlueprintLibrary::GetCurveMetaDataNames(const USkeleton * Skeleton,TArray<FName> & OutNames)
```

AST · строки 1681–1691

```
1683 Если (Skeleton)
1685   Вызывает Skeleton->GetCurveMetaDataNames(OutNames)
1687 Иначе
1689   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for GetCurveMetaDataNames")
```

<a id="sym-1001841"></a>

## UAnimationBlueprintLibrary::RenameCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1693 · function

```
bool UAnimationBlueprintLibrary::RenameCurveMetaData(USkeleton * Skeleton,FName OldName,FName NewName)
```

AST · строки 1693–1705

```
1695 Если (Skeleton)
1697   Возвращает Skeleton->RenameCurveMetaData(OldName, NewName)
1699 Иначе
1701   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for RenameCurveMetaData")
1704 Возвращает false
```

<a id="sym-1001842"></a>

## UAnimationBlueprintLibrary::RemoveCurveMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1707 · function

```
bool UAnimationBlueprintLibrary::RemoveCurveMetaData(USkeleton * Skeleton,FName CurveName)
```

AST · строки 1707–1719

```
1709 Если (Skeleton)
1711   Возвращает Skeleton->RemoveCurveMetaData(CurveName)
1713 Иначе
1715   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for RemoveCurveMetaData")
1718 Возвращает false
```

<a id="sym-1001843"></a>

## UAnimationBlueprintLibrary::GetCurveMetaDataMaterial

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1721 · function

```
bool UAnimationBlueprintLibrary::GetCurveMetaDataMaterial(const USkeleton * Skeleton,FName CurveName)
```

AST · строки 1721–1733

```
1723 Если (Skeleton)
1725   Возвращает Skeleton->GetCurveMetaDataMaterial(CurveName)
1727 Иначе
1729   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for GetCurveMetaDataMaterial")
1732 Возвращает false
```

<a id="sym-1001844"></a>

## UAnimationBlueprintLibrary::GetCurveMetaDataMorphTarget

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1735 · function

```
bool UAnimationBlueprintLibrary::GetCurveMetaDataMorphTarget(const USkeleton * Skeleton,FName CurveName)
```

AST · строки 1735–1747

```
1737 Если (Skeleton)
1739   Возвращает Skeleton->GetCurveMetaDataMorphTarget(CurveName)
1741 Иначе
1743   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for GetCurveMetaDataMorphTarget")
1746 Возвращает false
```

<a id="sym-1001845"></a>

## UAnimationBlueprintLibrary::SetCurveMetaDataMaterial

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1749 · function

```
void UAnimationBlueprintLibrary::SetCurveMetaDataMaterial(USkeleton * Skeleton,FName CurveName,bool bOverrideMaterial)
```

AST · строки 1749–1759

```
1751 Если (Skeleton)
1753   Вызывает Skeleton->SetCurveMetaDataMaterial(CurveName, bOverrideMaterial)
1755 Иначе
1757   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for SetCurveMetaDataMaterial")
```

<a id="sym-1001846"></a>

## UAnimationBlueprintLibrary::SetCurveMetaDataMorphTarget

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1762 · function

```
void UAnimationBlueprintLibrary::SetCurveMetaDataMorphTarget(USkeleton * Skeleton,FName CurveName,bool bOverrideMorphTarget)
```

AST · строки 1762–1772

```
1764 Если (Skeleton)
1766   Вызывает Skeleton->SetCurveMetaDataMorphTarget(CurveName, bOverrideMorphTarget)
1768 Иначе
1770   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Skeleton ptr for SetCurveMetaDataMorphTarget")
```

<a id="sym-1001847"></a>

## UAnimationBlueprintLibrary::GetFloatKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1774 · function

```
void UAnimationBlueprintLibrary::GetFloatKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<float> & Values)
```

AST · строки 1774–1784

```
1776 Если (AnimationSequenceBase)
1778   Вызывает GetCurveKeysInternal<float, FFloatCurve, ERawCurveTrackTypes::RCT_Float>(AnimationSequenceBase, CurveName, Times, Values)
1780 Иначе
1782   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetFloatKeys")
```

<a id="sym-1001848"></a>

## UAnimationBlueprintLibrary::GetVectorKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1786 · function

```
void UAnimationBlueprintLibrary::GetVectorKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<FVector> & Values)
```

AST · строки 1786–1796

```
1788 Если (AnimationSequenceBase)
1790   Вызывает GetCurveKeysInternal<FVector, FVectorCurve, ERawCurveTrackTypes::RCT_Vector>(AnimationSequenceBase, CurveName, Times, Values)
1792 Иначе
1794   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetVectorKeys")
```

<a id="sym-1001849"></a>

## UAnimationBlueprintLibrary::GetTransformationKeys

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1798 · function

```
void UAnimationBlueprintLibrary::GetTransformationKeys(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<FTransform> & Values)
```

AST · строки 1798–1808

```
1800 Если (AnimationSequenceBase)
1802   Вызывает GetCurveKeysInternal<FTransform, FTransformCurve, ERawCurveTrackTypes::RCT_Transform>(AnimationSequenceBase, CurveName, Times, Values)
1804 Иначе
1806   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetTransformationKeys")
```

<a id="sym-1001850"></a>

## UAnimationBlueprintLibrary::GetFloatValueAtTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1810 · function

```
float UAnimationBlueprintLibrary::GetFloatValueAtTime(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,float Time)
```

AST · строки 1810–1829

```
1812 Если (AnimationSequenceBase)
1814   Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, ERawCurveTrackTypes::RCT_Float);
1815   Объявляет — const FFloatCurve* Curve = AnimationSequenceBase->GetDataModel()->FindFloatCurve(CurveId);
1816   Если (Curve)
1818     Возвращает Curve->Evaluate(Time)
1821   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Float Curve Name for given Animation Sequence")
1823 Иначе
1825   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetFloatValueAtTime")
1828 Возвращает 0.0f
```

<a id="sym-1001851"></a>

## UAnimationBlueprintLibrary::GetCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1832 · function

```
void UAnimationBlueprintLibrary::GetCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<DataType> & KeyData)
```

AST · строки 1832–1845

```
1834 Вызывает checkf(AnimationSequenceBase != nullptr, TEXT("Invalid Animation Sequence ptr"))
1837 Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, CurveType);
1838 Объявляет — const CurveClass* Curve = static_cast<const CurveClass*>(AnimationSequenceBase->GetDataModel()->FindCurve(CurveId));
1840 Если (Curve)
1842   Вызывает Curve->GetKeys(Times, KeyData)
1843   Вызывает checkf(Times.Num() == KeyData.Num(), TEXT("Invalid key data retrieved from curve"))
```

<a id="sym-1001852"></a>

## UAnimationBlueprintLibrary::DoesCurveExist

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1847 · function

```
bool UAnimationBlueprintLibrary::DoesCurveExist(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,ERawCurveTrackTypes CurveType)
```

AST · строки 1847–1863

```
1849 Объявляет — bool bExistingCurve = false;
1851 Если (AnimationSequenceBase)
1853   Объявляет — FAnimationCurveIdentifier CurveId(CurveName, CurveType);
1854   Объявляет — const FAnimCurveBase* Curve = AnimationSequenceBase->GetDataModel()->FindCurve(CurveId);
1855   Записывает в bExistingCurve значение Curve != nullptr
1857 Иначе
1859   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for DoesCurveExist")
1862 Возвращает bExistingCurve
```

<a id="sym-1001853"></a>

## UAnimationBlueprintLibrary::RetrieveCurveTypeForCurve

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1865 · function

```
ERawCurveTrackTypes UAnimationBlueprintLibrary::RetrieveCurveTypeForCurve(const UAnimSequenceBase * AnimationSequenceBase,FName CurveName)
```

AST · строки 1865–1878

```
1867 Если (AnimationSequenceBase->GetDataModel()->FindCurve(FAnimationCurveIdentifier(CurveName, ERawCurveTrackTypes::RCT_Float)))
1869   Возвращает ERawCurveTrackTypes::RCT_Float
1872 Если (AnimationSequenceBase->GetDataModel()->FindCurve(FAnimationCurveIdentifier(CurveName, ERawCurveTrackTypes::RCT_Transform)))
1874   Возвращает ERawCurveTrackTypes::RCT_Transform
1877 Возвращает ERawCurveTrackTypes::RCT_MAX
```

<a id="sym-1001854"></a>

## UAnimationBlueprintLibrary::AddMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1880 · function

```
void UAnimationBlueprintLibrary::AddMetaData(UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass,UAnimMetaData * & MetaDataInstance)
```

AST · строки 1880–1899

```
1882 Если (AnimationAsset)
1884   Записывает в MetaDataInstance значение NewObject<UAnimMetaData>(AnimationAsset, MetaDataClass, NAME_None, RF_Transactional)
1885   Если (MetaDataInstance)
1887     Вызывает AnimationAsset->AddMetaData(MetaDataInstance)
1889   Иначе
1891     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Failed to create instance for %ls", *MetaDataClass->GetName())
1895 Иначе
1897   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddMetaData")
```

<a id="sym-1001855"></a>

## UAnimationBlueprintLibrary::AddMetaDataObject

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1901 · function

```
void UAnimationBlueprintLibrary::AddMetaDataObject(UAnimationAsset * AnimationAsset,UAnimMetaData * MetaDataObject)
```

AST · строки 1901–1926

```
1903 Если (AnimationAsset && MetaDataObject)
1905   Если (MetaDataObject->GetOuter() == AnimationAsset)
1907     Вызывает AnimationAsset->AddMetaData(MetaDataObject)
1909   Иначе
1911     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Outer for MetaData Instance %ls is not Animation Sequence %ls", *MetaDataObject->GetName(), *AnimationAsset->GetName())
1914 Иначе
1916   Если (!AnimationAsset)
1918     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for AddMetaDataObject")
1921   Если (!MetaDataObject)
1923     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid MetaDataObject for AddMetaDataObject")
```

<a id="sym-1001856"></a>

## UAnimationBlueprintLibrary::RemoveAllMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1928 · function

```
void UAnimationBlueprintLibrary::RemoveAllMetaData(UAnimationAsset * AnimationAsset)
```

AST · строки 1928–1938

```
1930 Если (AnimationAsset)
1932   Вызывает AnimationAsset->EmptyMetaData()
1934 Иначе
1936   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveAllMetaData")
```

<a id="sym-1001857"></a>

## UAnimationBlueprintLibrary::RemoveMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1940 · function

```
void UAnimationBlueprintLibrary::RemoveMetaData(UAnimationAsset * AnimationAsset,UAnimMetaData * MetaDataObject)
```

AST · строки 1940–1950

```
1942 Если (AnimationAsset)
1944   Вызывает AnimationAsset->RemoveMetaData(MetaDataObject)
1946 Иначе
1948   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveMetaData")
```

<a id="sym-1001858"></a>

## UAnimationBlueprintLibrary::RemoveMetaDataOfClass

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1952 · function

```
void UAnimationBlueprintLibrary::RemoveMetaDataOfClass(UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass)
```

AST · строки 1952–1964

```
1954 Если (AnimationAsset)
1956   Объявляет — TArray<UAnimMetaData*> MetaDataOfClass;
1957   Вызывает GetMetaDataOfClass(AnimationAsset, MetaDataClass, MetaDataOfClass)
1958   Вызывает AnimationAsset->RemoveMetaData(MetaDataOfClass)
1960 Иначе
1962   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for RemoveMetaDataOfClass")
```

<a id="sym-1001859"></a>

## UAnimationBlueprintLibrary::GetMetaData

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1966 · function

```
void UAnimationBlueprintLibrary::GetMetaData(const UAnimationAsset * AnimationAsset,TArray<UAnimMetaData * > & MetaData)
```

AST · строки 1966–1977

```
1968 Вызывает MetaData.Empty()
1969 Если (AnimationAsset)
1971   Записывает в MetaData значение AnimationAsset->GetMetaData()
1973 Иначе
1975   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetMetaData")
```

<a id="sym-1001860"></a>

## UAnimationBlueprintLibrary::GetMetaDataOfClass

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1979 · function

```
void UAnimationBlueprintLibrary::GetMetaDataOfClass(const UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass,TArray<UAnimMetaData * > & MetaDataOfClass)
```

AST · строки 1979–1997

```
1981 Вызывает MetaDataOfClass.Empty()
1982 Если (AnimationAsset)
1984   Объявляет — const TArray<UAnimMetaData*>& MetaData = AnimationAsset->GetMetaData();
1985   Перебор — for (UAnimMetaData* MetaDataInstance : MetaData)
1987     Если (MetaDataInstance->GetClass() == *MetaDataClass)
1989       Вызывает MetaDataOfClass.Add(MetaDataInstance)
1993 Иначе
1995   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for GetMetaDataOfClass")
```

<a id="sym-1001861"></a>

## UAnimationBlueprintLibrary::ContainsMetaDataOfClass

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 1999 · function

```
bool UAnimationBlueprintLibrary::ContainsMetaDataOfClass(const UAnimationAsset * AnimationAsset,TSubclassOf<UAnimMetaData> MetaDataClass)
```

AST · строки 1999–2018

```
2001 Объявляет — bool bContainsMetaData = false;
2002 Если (AnimationAsset)
2004   Объявляет — TArray<UAnimMetaData*> MetaData;
2005   Вызывает GetMetaData(AnimationAsset, MetaData)
2006   Записывает в bContainsMetaData значение MetaData.FindByPredicate( [&](UAnimMetaData* MetaDataObject) { return (MetaDataObject->GetClass() == *MetaDataClass); }) != nullptr
2012 Иначе
2014   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence for ContainsMetaDataOfClass")
2017 Возвращает bContainsMetaData
```

<a id="sym-1001862"></a>

## UAnimationBlueprintLibrary::ContainsMetaDataOfClass::__anon6336fa990902

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2008 · function

```
UAnimationBlueprintLibrary::ContainsMetaDataOfClass::__anon6336fa990902(UAnimMetaData* MetaDataObject)
```

Лямбда AST · строки 2008–2010

```
2007 Захват лямбды — [&]
2009 Возвращает (MetaDataObject->GetClass() == *MetaDataClass)
```

<a id="sym-1001863"></a>

## UAnimationBlueprintLibrary::AddVirtualBone

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2020 · function

```
void UAnimationBlueprintLibrary::AddVirtualBone(const UAnimSequence * AnimationSequence,FName SourceBoneName,FName TargetBoneName,FName & VirtualBoneName)
```

AST · строки 2020–2065

```
2022 Если (AnimationSequence)
2024   Объявляет — USkeleton* Skeleton = AnimationSequence->GetSkeleton();
2025   Если (Skeleton)
2027     Объявляет — const bool bSourceBoneExists = DoesBoneNameExistInternal(Skeleton, SourceBoneName);
2028     Объявляет — const bool bTargetBoneExists = DoesBoneNameExistInternal(Skeleton, TargetBoneName);
2029     Объявляет — const bool bVirtualBoneDoesNotExist = !DoesVirtualBoneNameExistInternal(Skeleton, VirtualBoneName);
2031     Если (bSourceBoneExists && bTargetBoneExists && bVirtualBoneDoesNotExist)
2033       Объявляет — const bool bAdded = Skeleton->AddNewVirtualBone(SourceBoneName, TargetBoneName, VirtualBoneName);
2034       Если (bAdded)
2036         Вызывает Skeleton->HandleSkeletonHierarchyChange()
2038       Иначе
2040         Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Virtual bone between %ls and %ls already exists on Skeleton %ls", *SourceBoneName.ToString(), *TargetBoneName.ToString(), *Skeleton->GetName())
2043     Иначе
2045       Если (!bSourceBoneExists)
2047         Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Bone Name %ls does not exist on Skeleton %ls", *SourceBoneName.ToString(), *Skeleton->GetName())
2050       Если (!bTargetBoneExists)
2052         Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Bone Name %ls does not exist on Skeleton %ls", *TargetBoneName.ToString(), *Skeleton->GetName())
2056   Иначе
2058     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "No Skeleton found for Animation Sequence %ls", *AnimationSequence->GetName())
2061 Иначе
2063   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for AddVirtualBone")
```

<a id="sym-1001864"></a>

## UAnimationBlueprintLibrary::RemoveVirtualBone

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2067 · function

```
void UAnimationBlueprintLibrary::RemoveVirtualBone(const UAnimSequence * AnimationSequence,FName VirtualBoneName)
```

AST · строки 2067–2095

```
2069 Если (AnimationSequence)
2071   Объявляет — USkeleton* Skeleton = AnimationSequence->GetSkeleton();
2072   Если (Skeleton)
2074     Если (DoesVirtualBoneNameExistInternal(Skeleton, VirtualBoneName))
2076       Объявляет — TArray<FName> BoneNameArray;
2077       Вызывает BoneNameArray.Add(VirtualBoneName)
2078       Вызывает Skeleton->RemoveVirtualBones(BoneNameArray)
2079       Вызывает Skeleton->HandleSkeletonHierarchyChange()
2081     Иначе
2083       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Virtual Bone Name %ls already exists on Skeleton %ls", *VirtualBoneName.ToString(), *Skeleton->GetName())
2086   Иначе
2088     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "No Skeleton found for Animation Sequence %ls", *AnimationSequence->GetName())
2091 Иначе
2093   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for RemoveVirtualBone")
```

<a id="sym-1001865"></a>

## UAnimationBlueprintLibrary::RemoveVirtualBones

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2097 · function

```
void UAnimationBlueprintLibrary::RemoveVirtualBones(const UAnimSequence * AnimationSequence,TArray<FName> VirtualBoneNames)
```

AST · строки 2097–2124

```
2099 Если (AnimationSequence)
2101   Объявляет — USkeleton* Skeleton = AnimationSequence->GetSkeleton();
2102   Если (Skeleton)
2104     Перебор — for (FName& VirtualBoneName : VirtualBoneNames)
2106       Если (!DoesVirtualBoneNameExistInternal(Skeleton, VirtualBoneName))
2108         Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Virtual Bone Name %ls already exists on Skeleton %ls", *VirtualBoneName.ToString(), *Skeleton->GetName())
2112     Вызывает Skeleton->RemoveVirtualBones(VirtualBoneNames)
2113     Вызывает Skeleton->HandleSkeletonHierarchyChange()
2115   Иначе
2117     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "No Skeleton found for Animation Sequence %ls", *AnimationSequence->GetName())
2120 Иначе
2122   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for RemoveVirtualBones")
```

<a id="sym-1001866"></a>

## UAnimationBlueprintLibrary::RemoveAllVirtualBones

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2126 · function

```
void UAnimationBlueprintLibrary::RemoveAllVirtualBones(const UAnimSequence * AnimationSequence)
```

AST · строки 2126–2150

```
2128 Если (AnimationSequence)
2130   Объявляет — USkeleton* Skeleton = AnimationSequence->GetSkeleton();
2131   Если (Skeleton)
2133     Объявляет — TArray<FName> VirtualBoneNames;
2134     Перебор — for (const FVirtualBone& VirtualBone : Skeleton->VirtualBones)
2136       Вызывает VirtualBoneNames.Add(VirtualBone.VirtualBoneName)
2139     Вызывает RemoveVirtualBones(AnimationSequence, VirtualBoneNames)
2141   Иначе
2143     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "No Skeleton found for Animation Sequence %ls", *AnimationSequence->GetName())
2146 Иначе
2148   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for RemoveAllVirtualBones")
```

<a id="sym-1001867"></a>

## UAnimationBlueprintLibrary::DoesVirtualBoneNameExistInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2152 · function

```
bool UAnimationBlueprintLibrary::DoesVirtualBoneNameExistInternal(USkeleton * Skeleton,FName BoneName)
```

AST · строки 2152–2156

```
2154 Вызывает checkf(Skeleton != nullptr, TEXT("Invalid Skeleton ptr"))
2155 Возвращает Skeleton->VirtualBones.IndexOfByPredicate([&](const FVirtualBone& VirtualBone) { return VirtualBone.VirtualBoneName == BoneName; }) != INDEX_NONE
```

<a id="sym-1001868"></a>

## UAnimationBlueprintLibrary::DoesVirtualBoneNameExistInternal::__anon6336fa990a02

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2155 · function

```
UAnimationBlueprintLibrary::DoesVirtualBoneNameExistInternal::__anon6336fa990a02(const FVirtualBone& VirtualBone)
```

Лямбда AST · строки 2155–2155

```
2155 Захват лямбды — [&]
2155 Возвращает VirtualBone.VirtualBoneName == BoneName
```

<a id="sym-1001869"></a>

## UAnimationBlueprintLibrary::GetSequenceLength

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2158 · function

```
void UAnimationBlueprintLibrary::GetSequenceLength(const UAnimSequenceBase * AnimationSequenceBase,float & Length)
```

AST · строки 2158–2169

```
2160 Записывает в Length значение 0.0f
2161 Если (AnimationSequenceBase)
2163   Записывает в Length значение AnimationSequenceBase->GetPlayLength()
2165 Иначе
2167   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetSequenceLength")
```

<a id="sym-1001870"></a>

## UAnimationBlueprintLibrary::GetRateScale

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2171 · function

```
void UAnimationBlueprintLibrary::GetRateScale(const UAnimSequenceBase * AnimationSequenceBase,float & RateScale)
```

AST · строки 2171–2182

```
2173 Записывает в RateScale значение 0.0f
2174 Если (AnimationSequenceBase)
2176   Записывает в RateScale значение AnimationSequenceBase->RateScale
2178 Иначе
2180   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetRateScale")
```

<a id="sym-1001871"></a>

## UAnimationBlueprintLibrary::SetRateScale

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2184 · function

```
void UAnimationBlueprintLibrary::SetRateScale(UAnimSequenceBase * AnimationSequenceBase,float RateScale)
```

AST · строки 2184–2194

```
2186 Если (AnimationSequenceBase)
2188   Записывает в AnimationSequenceBase->RateScale значение RateScale
2190 Иначе
2192   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for SetRateScale")
```

<a id="sym-1001872"></a>

## UAnimationBlueprintLibrary::GetFrameAtTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2196 · function

```
void UAnimationBlueprintLibrary::GetFrameAtTime(const UAnimSequenceBase * AnimationSequenceBase,const float Time,int32 & Frame)
```

AST · строки 2196–2207

```
2198 Записывает в Frame значение 0
2199 Если (AnimationSequenceBase)
2201   Записывает в Frame значение AnimationSequenceBase->GetFrameAtTime(Time)
2203 Иначе
2205   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetFrameAtTime")
```

<a id="sym-1001873"></a>

## UAnimationBlueprintLibrary::GetTimeAtFrame

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2209 · function

```
void UAnimationBlueprintLibrary::GetTimeAtFrame(const UAnimSequenceBase * AnimationSequenceBase,const int32 Frame,float & Time)
```

AST · строки 2209–2220

```
2211 Записывает в Time значение 0.0f
2212 Если (AnimationSequenceBase)
2214   Записывает в Time значение GetTimeAtFrameInternal(AnimationSequenceBase, Frame)
2216 Иначе
2218   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetTimeAtFrame")
```

<a id="sym-1001874"></a>

## UAnimationBlueprintLibrary::GetTimeAtFrameInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2222 · function

```
float UAnimationBlueprintLibrary::GetTimeAtFrameInternal(const UAnimSequenceBase * AnimationSequenceBase,const int32 Frame)
```

Возвращает результат AnimationSequenceBase->GetTimeAtFrame с аргументами Frame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2222–2225

```
2224 Возвращает AnimationSequenceBase->GetTimeAtFrame(Frame)
```

<a id="sym-1001875"></a>

## UAnimationBlueprintLibrary::IsValidTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2227 · function

```
void UAnimationBlueprintLibrary::IsValidTime(const UAnimSequenceBase * AnimationSequenceBase,const float Time,bool & IsValid)
```

AST · строки 2227–2238

```
2229 Записывает в IsValid значение false
2230 Если (AnimationSequenceBase)
2232   Записывает в IsValid значение IsValidTimeInternal(AnimationSequenceBase, Time)
2234 Иначе
2236   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for IsValidTime")
```

<a id="sym-1001876"></a>

## UAnimationBlueprintLibrary::IsValidTimeInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2240 · function

```
bool UAnimationBlueprintLibrary::IsValidTimeInternal(const UAnimSequenceBase * AnimationSequenceBase,const float Time)
```

AST · строки 2240–2243

```
2242 Возвращает FMath::IsWithinInclusive(Time, 0.0f, AnimationSequenceBase->GetPlayLength())
```

<a id="sym-1001877"></a>

## UE::AnimationBlueprintLibrary::Private::FTimecodeBoneAttributeNames::FTimecodeBoneAttributeNames

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2249 · function

```
UE::AnimationBlueprintLibrary::Private::FTimecodeBoneAttributeNames::FTimecodeBoneAttributeNames()
```

AST · строки 2249–2268

```
2251 Записывает в TCHourAttrName значение TEXT("TCHour")
2252 Записывает в TCMinuteAttrName значение TEXT("TCMinute")
2253 Записывает в TCSecondAttrName значение TEXT("TCSecond")
2254 Записывает в TCFrameAttrName значение TEXT("TCFrame")
2255 Записывает в TCSubframeAttrName значение TEXT("TCSubframe")
2256 Записывает в TCRateAttrName значение TEXT("TCRate")
2257 Записывает в TCSlateAttrName значение TEXT("TCSlate")
2258 Если (const UAnimationSettings* AnimationSettings = UAnimationSettings::Get())
2260   Записывает в TCHourAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.HourAttributeName
2261   Записывает в TCMinuteAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.MinuteAttributeName
2262   Записывает в TCSecondAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.SecondAttributeName
2263   Записывает в TCFrameAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.FrameAttributeName
2264   Записывает в TCSubframeAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.SubframeAttributeName
2265   Записывает в TCRateAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.RateAttributeName
2266   Записывает в TCSlateAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.TakenameAttributeName
```

<a id="sym-1001878"></a>

## UE::AnimationBlueprintLibrary::Private::FTimecodeBoneAttributeNames::Contains

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2270 · function

```
bool UE::AnimationBlueprintLibrary::Private::FTimecodeBoneAttributeNames::Contains(const FName AttributeName) const
```

AST · строки 2270–2279

```
2272 Возвращает AttributeName == TCHourAttrName || AttributeName == TCMinuteAttrName || AttributeName == TCSecondAttrName || AttributeName == TCFrameAttrName || AttributeName == TCSubframeAttrName || AttributeName == TCRateAttrName || AttributeName == TCSlateAttrName
```

<a id="sym-1001879"></a>

## UAnimationBlueprintLibrary::FindBoneNameWithTimecodeAttributes

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2291 · function

```
FName UAnimationBlueprintLibrary::FindBoneNameWithTimecodeAttributes(const UAnimSequenceBase * AnimationSequenceBase)
```

AST · строки 2291–2331

```
2293 Если (!AnimationSequenceBase || !AnimationSequenceBase->GetSkeleton())
2295   Возвращает NAME_None
2298 Объявляет — const IAnimationDataModel* AnimDataModel = AnimationSequenceBase->GetDataModel();
2299 Если (!AnimDataModel || !AnimDataModel->HasBeenPopulated())
2301   Возвращает NAME_None
2304 Объявляет — using namespace UE::AnimationBlueprintLibrary::Private;
2305 Объявляет — FTimecodeBoneAttributeNames TimecodeBoneAttributeNames;
2307 Объявляет — const TArray<FMeshBoneInfo>& BoneInfos = AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton().GetRefBoneInfo();
2308 Перебор — for (FMeshBoneInfo BoneInfo : BoneInfos)
2310   Если (!AnimDataModel->IsValidBoneTrackName(BoneInfo.Name))
2312     Переходит к следующей итерации — continue;
2314   Объявляет — TArray<const FAnimatedBoneAttribute*> BoneAttributes;
2315   Вызывает AnimDataModel->GetAttributesForBone(BoneInfo.Name, BoneAttributes)
2316   Перебор — for (const FAnimatedBoneAttribute* BoneAttribute : BoneAttributes)
2318     Если (!BoneAttribute)
2320       Переходит к следующей итерации — continue;
2322     Объявляет — const FName& BoneAttributeName = BoneAttribute->Identifier.GetName();
2324     Если (TimecodeBoneAttributeNames.Contains(BoneAttributeName))
2326       Возвращает BoneInfo.Name
2330 Возвращает NAME_None
```

<a id="sym-1001880"></a>

## UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeAttributesAtTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2333 · function

```
bool UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeAttributesAtTime(const UAnimSequenceBase * AnimationSequenceBase,const float EvalTime,FQualifiedFrameTime & OutQualifiedFrameTime)
```

AST · строки 2333–2349

```
2335 Если (!AnimationSequenceBase || !AnimationSequenceBase->GetSkeleton())
2337   Возвращает false
2340 Объявляет — const IAnimationDataModel* AnimDataModel = AnimationSequenceBase->GetDataModel();
2341 Если (!AnimDataModel || !AnimDataModel->HasBeenPopulated())
2343   Возвращает false
2346 Объявляет — FString OutSlate;
2347 Объявляет — const FName RootBoneName = AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton().GetBoneName(0);
2348 Возвращает EvaluateBoneTimecodeAndSlateAttributesAtTime(RootBoneName, AnimationSequenceBase, EvalTime, OutQualifiedFrameTime, OutSlate)
```

<a id="sym-1001881"></a>

## UAnimationBlueprintLibrary::EvaluateBoneTimecodeAndSlateAttributesAtTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2351 · function

```
bool UAnimationBlueprintLibrary::EvaluateBoneTimecodeAndSlateAttributesAtTime(const FName BoneName,const UAnimSequenceBase * AnimationSequenceBase,const float EvalTime,FQualifiedFrameTime & OutQualifiedFrameTime,FString & OutSlate)
```

AST · строки 2351–2522

```
2353 Если (!AnimationSequenceBase || !AnimationSequenceBase->GetSkeleton())
2355   Возвращает false
2358 Объявляет — const IAnimationDataModel* AnimDataModel = AnimationSequenceBase->GetDataModel();
2359 Если (!AnimDataModel || !AnimDataModel->HasBeenPopulated())
2361   Возвращает false
2364 Если (!AnimDataModel->IsValidBoneTrackName(BoneName))
2366   Возвращает false
2369 Объявляет — TArray<const FAnimatedBoneAttribute*> RootBoneAttributes;
2370 Вызывает AnimDataModel->GetAttributesForBone(BoneName, RootBoneAttributes)
2372 Объявляет — using namespace UE::AnimationBlueprintLibrary::Private;
2373 Объявляет — FTimecodeBoneAttributeNames TimecodeBoneAttributeNames;
2375 Объявляет — bool bHasTimecodeBoneAttributes = false;
2377 Объявляет — FTimecode Timecode;
2378 Объявляет — float SubFrame = 0.0f;
2380 Объявляет — FString TimecodeRateAsString;
2381 Объявляет — double TimecodeRateAsDecimal = 0.0;
2383 Перебор — for (const FAnimatedBoneAttribute* RootBoneAttribute : RootBoneAttributes)
2385   Если (!RootBoneAttribute)
2387     Переходит к следующей итерации — continue;
2390   Объявляет — const FName& BoneAttributeName = RootBoneAttribute->Identifier.GetName();
2393   Если (!TimecodeBoneAttributeNames.Contains(BoneAttributeName))
2395     Переходит к следующей итерации — continue;
2398   Если (!RootBoneAttribute->Curve.CanEvaluate())
2400     Переходит к следующей итерации — continue;
2403   Объявляет — float FloatValue = 0.0f;
2404   Объявляет — int32 IntValue = 0;
2405   Объявляет — FString StringValue;
2408   Если (RootBoneAttribute->Curve.GetScriptStruct() == FFloatAnimationAttribute::StaticStruct())
2410     Объявляет — const FFloatAnimationAttribute EvaluatedAttribute = RootBoneAttribute->Curve.Evaluate<FFloatAnimationAttribute>(EvalTime);
2411     Записывает в FloatValue значение EvaluatedAttribute.Value
2412     Записывает в IntValue значение static_cast<int32>(FloatValue)
2414   Иначе
2414     Если (RootBoneAttribute->Curve.GetScriptStruct() == FIntegerAnimationAttribute::StaticStruct())
2416       Объявляет — const FIntegerAnimationAttribute EvaluatedAttribute = RootBoneAttribute->Curve.Evaluate<FIntegerAnimationAttribute>(EvalTime);
2417       Записывает в IntValue значение EvaluatedAttribute.Value
2418       Записывает в FloatValue значение static_cast<float>(IntValue)
2420     Иначе
2420       Если (RootBoneAttribute->Curve.GetScriptStruct() == FStringAnimationAttribute::StaticStruct())
2422         Объявляет — const FStringAnimationAttribute EvaluatedAttribute = RootBoneAttribute->Curve.Evaluate<FStringAnimationAttribute>(EvalTime);
2423         Записывает в StringValue значение EvaluatedAttribute.Value
2424         Если (StringValue.IsNumeric())
2426           Вызывает LexFromString(FloatValue, *StringValue)
2427           Записывает в IntValue значение static_cast<int32>(FloatValue)
2430       Иначе
2432         Переходит к следующей итерации — continue;
2435   Если (BoneAttributeName.IsEqual(TimecodeBoneAttributeNames.TCHourAttrName))
2437     Записывает в Timecode.Hours значение IntValue
2438     Записывает в bHasTimecodeBoneAttributes значение true
2440   Иначе
2440     Если (BoneAttributeName.IsEqual(TimecodeBoneAttributeNames.TCMinuteAttrName))
2442       Записывает в Timecode.Minutes значение IntValue
2443       Записывает в bHasTimecodeBoneAttributes значение true
2445     Иначе
2445       Если (BoneAttributeName.IsEqual(TimecodeBoneAttributeNames.TCSecondAttrName))
2447         Записывает в Timecode.Seconds значение IntValue
2448         Записывает в bHasTimecodeBoneAttributes значение true
2450       Иначе
2450         Если (BoneAttributeName.IsEqual(TimecodeBoneAttributeNames.TCFrameAttrName))
2452           Записывает в Timecode.Frames значение IntValue
2453           Записывает в bHasTimecodeBoneAttributes значение true
2455         Иначе
2455           Если (BoneAttributeName.IsEqual(TimecodeBoneAttributeNames.TCSubframeAttrName))
2457             Записывает в SubFrame значение FloatValue
2458             Записывает в bHasTimecodeBoneAttributes значение true
2460           Иначе
2460             Если (BoneAttributeName.IsEqual(TimecodeBoneAttributeNames.TCRateAttrName))
2462               Записывает в TimecodeRateAsString значение StringValue
2463               Записывает в TimecodeRateAsDecimal значение FloatValue
2467             Иначе
2467               Если (BoneAttributeName.IsEqual(TimecodeBoneAttributeNames.TCSlateAttrName))
2469                 Записывает в OutSlate значение StringValue
2473 Если (!bHasTimecodeBoneAttributes)
2475   Возвращает false
2480 Объявляет — FFrameRate FrameRate = AnimationSequenceBase->GetSamplingFrameRate();
2482 Если (!TimecodeRateAsString.IsEmpty() && TryParseString(FrameRate, *TimecodeRateAsString))
2484   Записывает в Timecode.bDropFrameFormat значение FTimecode::IsValidDropFormatTimecodeRate(TimecodeRateAsString)
2486 Иначе
2486   Если (TimecodeRateAsDecimal > 1.0)
2488     Если (const FCommonFrameRateInfo* TimecodeRateInfo = FCommonFrameRates::Find(TimecodeRateAsDecimal))
2490       Записывает в FrameRate значение TimecodeRateInfo->FrameRate
2492     Иначе
2494       Записывает в FrameRate значение FFrameRate(static_cast<int32>(FMath::TruncToInt(TimecodeRateAsDecimal)), 1)
2497   Иначе
2497     Если (const UAnimSequence* AnimSequence = AnimDataModel->GetAnimationSequence())
2499       Если (AnimSequence->ImportFileFramerate > 0.0f)
2501         Записывает в FrameRate значение FFrameRate(static_cast<int32>(AnimSequence->ImportFileFramerate), 1)
2515 Записывает в SubFrame значение FMath::Clamp(SubFrame + 0.5f - 0.5f, 0.f, FFrameTime::MaxSubframe)
2517 Записывает в OutQualifiedFrameTime значение FQualifiedFrameTime( FFrameTime(Timecode.ToFrameNumber(FrameRate), SubFrame), FrameRate)
2521 Возвращает true
```

<a id="sym-1001882"></a>

## UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeSubframeAttributeAtTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2524 · function

```
bool UAnimationBlueprintLibrary::EvaluateRootBoneTimecodeSubframeAttributeAtTime(const UAnimSequenceBase * AnimationSequenceBase,const float EvalTime,float & OutSubframe)
```

AST · строки 2524–2565

```
2526 Если (!AnimationSequenceBase || !AnimationSequenceBase->GetSkeleton())
2528   Возвращает false
2531 Объявляет — const IAnimationDataModel* AnimDataModel = AnimationSequenceBase->GetDataModel();
2532 Если (!AnimDataModel)
2534   Возвращает false
2537 Объявляет — const FName RootBoneName = AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton().GetBoneName(0);
2538 Если (!AnimDataModel->IsValidBoneTrackName(RootBoneName))
2540   Возвращает false
2543 Объявляет — FName TCSubframeAttrName(TEXT("TCSubframe"));
2544 Если (const UAnimationSettings* AnimationSettings = UAnimationSettings::Get())
2546   Записывает в TCSubframeAttrName значение AnimationSettings->BoneTimecodeCustomAttributeNameSettings.SubframeAttributeName
2549 Объявляет — FAnimationAttributeIdentifier SubframeAttributeIdentifier(TCSubframeAttrName, 0, RootBoneName, FFloatAnimationAttribute::StaticStruct());
2550 Объявляет — const FAnimatedBoneAttribute* RootBoneSubframeAttribute = AnimDataModel->FindAttribute(SubframeAttributeIdentifier);
2551 Если (!RootBoneSubframeAttribute)
2553   Возвращает false
2556 Если (!RootBoneSubframeAttribute->Curve.CanEvaluate())
2558   Возвращает false
2561 Объявляет — const FFloatAnimationAttribute EvaluatedAttribute = RootBoneSubframeAttribute->Curve.Evaluate<FFloatAnimationAttribute>(EvalTime);
2562 Записывает в OutSubframe значение EvaluatedAttribute.Value
2564 Возвращает true
```

<a id="sym-1001883"></a>

## UAnimationBlueprintLibrary::FindBonePathToRoot

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2567 · function

```
void UAnimationBlueprintLibrary::FindBonePathToRoot(const UAnimSequenceBase * AnimationSequenceBase,FName BoneName,TArray<FName> & BonePath)
```

AST · строки 2567–2596

```
2569 Вызывает BonePath.Empty()
2570 Если (AnimationSequenceBase)
2572   Вызывает BonePath.Add(BoneName)
2573   Объявляет — int32 BoneIndex = AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton().FindRawBoneIndex(BoneName);
2574   Если (BoneIndex != INDEX_NONE)
2576     Цикл с условием — while (BoneIndex != INDEX_NONE)
2578       Объявляет — const int32 ParentBoneIndex = AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton().GetRawParentIndex(BoneIndex);
2579       Если (ParentBoneIndex != INDEX_NONE)
2581         Вызывает BonePath.Add(AnimationSequenceBase->GetSkeleton()->GetReferenceSkeleton().GetBoneName(ParentBoneIndex))
2584       Записывает в BoneIndex значение ParentBoneIndex
2587   Иначе
2589     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Bone name %ls not found in Skeleton %ls", *BoneName.ToString(), *AnimationSequenceBase->GetSkeleton()->GetName())
2592 Иначе
2594   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for FindBonePathToRoot")
```

<a id="sym-1001884"></a>

## UAnimationBlueprintLibrary::RemoveBoneAnimation

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2598 · function

```
void UAnimationBlueprintLibrary::RemoveBoneAnimation(UAnimSequence * AnimationSequence,FName BoneName,bool bIncludeChildren,bool bFinalize)
```

AST · строки 2598–2648

```
2600 Если (AnimationSequence)
2602   Объявляет — TArray<FName> TrackNames;
2603   Вызывает AnimationSequence->GetDataModel()->GetBoneTrackNames(TrackNames)
2605   Если (TrackNames.Contains(BoneName))
2607     Объявляет — TArray<FName> TracksToRemove;
2608     Вызывает TracksToRemove.Add(BoneName)
2611     Если (bIncludeChildren)
2613       Объявляет — USkeleton* Skeleton = AnimationSequence->GetSkeleton();
2614       Если (Skeleton)
2616         Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
2617         Объявляет — const int32 ParentBoneIndex = RefSkeleton.FindBoneIndex(BoneName);
2620         Перебор — for (const FName& TrackName : TrackNames)
2622           Если (TrackName != BoneName)
2624             Объявляет — const int32 ChildBoneIndex = RefSkeleton.FindBoneIndex(TrackName);
2625             Если (RefSkeleton.BoneIsChildOf(ChildBoneIndex, ParentBoneIndex))
2627               Вызывает TracksToRemove.Add(TrackName)
2634     Объявляет — IAnimationDataController& Controller = AnimationSequence->GetController();
2636     Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("RemoveBoneAnimation_Bracket", "Removing Bone Animation Track"));
2637     Перебор — for (const FName& TrackName : TracksToRemove)
2639       Вызывает Controller.RemoveBoneTrack(TrackName)
2642   Иначе
2645     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Bone Name for the animation.")
```

<a id="sym-1001885"></a>

## UAnimationBlueprintLibrary::RemoveBoneSelectiveAnimation

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2651 · function

```
void UAnimationBlueprintLibrary::RemoveBoneSelectiveAnimation(UAnimSequence * AnimationSequence,FName BoneName,TArray<FName> ChildrenExcluded,bool bIncludeChildren,bool bExcludeRecursively,bool bFinalize)
```

AST · строки 2651–2729

```
2653 Если (AnimationSequence)
2655   Объявляет — TArray<FName> TrackNames;
2656   Вызывает AnimationSequence->GetDataModel()->GetBoneTrackNames(TrackNames)
2658   Если (TrackNames.Contains(BoneName))
2660     Объявляет — TArray<FName> TracksToRemove;
2661     Вызывает TracksToRemove.Add(BoneName)
2665     Если (bIncludeChildren)
2667       Объявляет — USkeleton* Skeleton = AnimationSequence->GetSkeleton();
2668       Если (Skeleton)
2670         Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
2671         Объявляет — const int32 ParentBoneIndex = RefSkeleton.FindBoneIndex(BoneName);
2673         Объявляет — TArray<FName> ChildrenExcludedDescendents;
2675         Если (bExcludeRecursively)
2678           Перебор — for (const FName& ChildExcludedTrackName : ChildrenExcluded)
2680             Объявляет — const int32 ChildExcludedIndex = RefSkeleton.FindBoneIndex(ChildExcludedTrackName);
2681             Если (RefSkeleton.IsValidIndex(ChildExcludedIndex))
2683               Перебор — for (const FName& ChildCandidateTrackName : TrackNames)
2685                 Объявляет — const int32 ChildCandidateTrackIndex = RefSkeleton.FindBoneIndex(ChildCandidateTrackName);
2686                 Если (RefSkeleton.BoneIsChildOf(ChildCandidateTrackIndex, ChildExcludedIndex))
2688                   Вызывает ChildrenExcludedDescendents.Add(ChildCandidateTrackName)
2692             Иначе
2695               Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Display, "Invalid Child Exclusion Bone:")
2701         Перебор — for (const FName& TrackName : TrackNames)
2703           Если (TrackName != BoneName && !ChildrenExcluded.Contains(TrackName) && !ChildrenExcludedDescendents.Contains(TrackName))
2705             Объявляет — const int32 ChildBoneIndex = RefSkeleton.FindBoneIndex(TrackName);
2706             Если (RefSkeleton.BoneIsChildOf(ChildBoneIndex, ParentBoneIndex))
2708               Вызывает TracksToRemove.Add(TrackName)
2715     Объявляет — IAnimationDataController& Controller = AnimationSequence->GetController();
2717     Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("RemoveBoneAnimation_Bracket", "Removing Bone Animation Track"));
2718     Перебор — for (const FName& TrackName : TracksToRemove)
2720       Вызывает Controller.RemoveBoneTrack(TrackName)
2723   Иначе
2726     Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Display, "Invalid Bone Name for the animation.")
```

<a id="sym-1001886"></a>

## UAnimationBlueprintLibrary::RemoveAllBoneAnimation

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2731 · function

```
void UAnimationBlueprintLibrary::RemoveAllBoneAnimation(UAnimSequence * AnimationSequence)
```

AST · строки 2731–2740

```
2733 Если (AnimationSequence)
2735   Объявляет — IAnimationDataController& Controller = AnimationSequence->GetController();
2736   Объявляет — IAnimationDataController::FScopedBracket ScopedBracket(Controller, LOCTEXT("RemoveAllBoneAnimation_Bracket", "Removing all Bone Animation and Transform Curve Tracks"));
2737   Вызывает Controller.RemoveAllBoneTracks()
2738   Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Transform)
```

<a id="sym-1001887"></a>

## RecursiveRetrieveAnimationGraphs

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2742 · function

```
void RecursiveRetrieveAnimationGraphs(UEdGraph * EdGraph,TArray<UAnimationGraph * > & OutAnimationGraphs)
```

AST · строки 2742–2753

```
2744 Если (UAnimationGraph* AnimGraph = Cast<UAnimationGraph>(EdGraph))
2746   Вызывает OutAnimationGraphs.Add(AnimGraph)
2749 Перебор — for (TObjectPtr<class UEdGraph>& SubGraph : EdGraph->SubGraphs)
2751   Вызывает RecursiveRetrieveAnimationGraphs(SubGraph, OutAnimationGraphs)
```

<a id="sym-1001888"></a>

## UAnimationBlueprintLibrary::GetAnimationGraphs

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2755 · function

```
void UAnimationBlueprintLibrary::GetAnimationGraphs(UAnimBlueprint * AnimationBlueprint,TArray<UAnimationGraph * > & AnimationGraphs)
```

AST · строки 2755–2768

```
2757 Если (AnimationBlueprint)
2759   Перебор — for (UEdGraph* EdGraph : AnimationBlueprint->FunctionGraphs)
2761     Вызывает RecursiveRetrieveAnimationGraphs(EdGraph, AnimationGraphs)
2764 Иначе
2766   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Blueprint")
```

<a id="sym-1001889"></a>

## UAnimationBlueprintLibrary::GetNodesOfClass

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2770 · function

```
void UAnimationBlueprintLibrary::GetNodesOfClass(UAnimBlueprint * AnimationBlueprint,TSubclassOf<UAnimGraphNode_Base> NodeClass,TArray<UAnimGraphNode_Base * > & GraphNodes,bool bIncludeChildClasses)
```

AST · строки 2770–2778

```
2772 Объявляет — TArray<UAnimationGraph*> AnimationGraphs;
2773 Вызывает GetAnimationGraphs(AnimationBlueprint, AnimationGraphs)
2774 Перебор — for (UAnimationGraph* AnimGraph : AnimationGraphs)
2776   Вызывает AnimGraph->GetGraphNodesOfClass(NodeClass, GraphNodes, bIncludeChildClasses)
```

<a id="sym-1001890"></a>

## UAnimationBlueprintLibrary::AddNodeAssetOverride

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2780 · function

```
void UAnimationBlueprintLibrary::AddNodeAssetOverride(UAnimBlueprint * AnimBlueprint,const UAnimationAsset * Target,UAnimationAsset * Override,bool bPrintAppliedOverrides)
```

AST · строки 2780–2902

```
2782 Если (AnimBlueprint)
2784   Если (Target && Override)
2787     Если (Target->GetClass() == Override->GetClass())
2789       Объявляет — TArray<UBlueprint*> BlueprintHierarchy;
2790       Вызывает AnimBlueprint->GetBlueprintHierarchyFromClass(AnimBlueprint->GetAnimBlueprintGeneratedClass(), BlueprintHierarchy)
2792       Объявляет — TArray<const UAnimGraphNode_Base*> OverridableNodes;
2795       Цикл — for(int32 BlueprintIndex = 1; BlueprintIndex < BlueprintHierarchy.Num(); ++BlueprintIndex)
2797         Объявляет — const UBlueprint* CurrentBlueprint = BlueprintHierarchy[BlueprintIndex];
2799         Объявляет — TArray<UEdGraph*> Graphs;
2800         Вызывает CurrentBlueprint->GetAllGraphs(Graphs)
2802         Перебор — for(const UEdGraph* Graph : Graphs)
2804           Перебор — for(const UEdGraphNode* Node : Graph->Nodes)
2806             Объявляет — const UAnimGraphNode_Base* AnimNode = Cast<UAnimGraphNode_Base>(Node);
2808             Если (AnimNode && AnimNode->GetAnimationAsset() == Target)
2810               Вызывает OverridableNodes.Add(AnimNode)
2817       Перебор — for (const UAnimGraphNode_Base* OverrideNode : OverridableNodes)
2819         Объявляет — const FGuid NodeGUID = OverrideNode->NodeGuid;
2821         Объявляет — FAnimParentNodeAssetOverride* OverridePtr = AnimBlueprint->ParentAssetOverrides.FindByPredicate([NodeGUID](const FAnimParentNodeAssetOverride& Other) { return Other.ParentNodeGuid == NodeGUID; });
2826         Если (OverridePtr == nullptr)
2828           Записывает в OverridePtr значение &AnimBlueprint->ParentAssetOverrides.AddDefaulted_GetRef()
2831         Вызывает check(OverridePtr != nullptr)
2833         Объявляет — auto GetOverrideNodeTitle = [OverrideNode]() -> FString { if (const UAnimGraphNode_AssetPlayerBase * AssetPlayerBase = Cast<UAnimGraphNode_AssetPlayerBase>(OverrideNode)) { return AssetPlayerBase->GetNodeTitle(ENodeTitleType::FullTitle).ToString(); } return OverrideNode->GetName(); };
2843         Если (OverridePtr->NewAsset != Override)
2846           Записывает в OverridePtr->NewAsset значение Override
2847           Записывает в OverridePtr->ParentNodeGuid значение NodeGUID
2849           Вызывает AnimBlueprint->NotifyOverrideChange(*OverridePtr)
2851           Если (bPrintAppliedOverrides)
2853             Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Display, "Set Animation Blueprint asset override for %ls\n\tAnimation Node: %ls\n\tAnimation Node Bueprint: %ls\n\tOriginal: %ls\n\tOverride: %ls", *AnimBlueprint->GetPathName(), *GetOverrideNodeTitle(), *OverrideNode->GetAnimBlueprint()->GetPathName(), *Target->GetPathName(), *Override->GetPathName() )
2862         Иначе
2865           Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Found matching pre-existing Animation Blueprint asset override for %ls\n\tAnimation Node: %ls\n\tAnimation Node Bueprint: %ls\n\tOriginal: %ls\n\tOverride: %ls", *AnimBlueprint->GetPathName(), *GetOverrideNodeTitle(), *OverrideNode->GetAnimBlueprint()->GetPathName(), *Target->GetPathName(), *Override->GetPathName() )
2875       Если (OverridableNodes.Num())
2877         Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(AnimBlueprint)
2880     Иначе
2882       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Error, "Failed to add override as Target and Override class do not match, expected %ls but found %ls", *Target->GetClass()->GetName(), *Override->GetClass()->GetName())
2885   Иначе
2887     Если (Target == nullptr)
2889       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Error, "Failed to add override as provided Target asset is invalid")
2892     Если (Override == nullptr)
2894       Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Error, "Failed to add override as provided Override asset is invalid")
2898 Иначе
2900   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Error, "Failed to add override as provided Animation Blueprint is invalid")
```

<a id="sym-1001891"></a>

## UAnimationBlueprintLibrary::AddNodeAssetOverride::__anon6336fa990b02

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2822 · function

```
UAnimationBlueprintLibrary::AddNodeAssetOverride::__anon6336fa990b02(const FAnimParentNodeAssetOverride& Other)
```

Лямбда AST · строки 2822–2824

```
2821 Захват лямбды — [NodeGUID]
2823 Возвращает Other.ParentNodeGuid == NodeGUID
```

<a id="sym-1001892"></a>

## UAnimationBlueprintLibrary::AddNodeAssetOverride::__anon6336fa990c02

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2834 · function

```
FString UAnimationBlueprintLibrary::AddNodeAssetOverride::__anon6336fa990c02()
```

Лямбда AST · строки 2834–2841

```
2833 Захват лямбды — [OverrideNode]
2835 Если (const UAnimGraphNode_AssetPlayerBase * AssetPlayerBase = Cast<UAnimGraphNode_AssetPlayerBase>(OverrideNode))
2837   Возвращает AssetPlayerBase->GetNodeTitle(ENodeTitleType::FullTitle).ToString()
2840 Возвращает OverrideNode->GetName()
```

<a id="sym-1001893"></a>

## UAnimationBlueprintLibrary::GetBonePoseForTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2904 · function

```
void UAnimationBlueprintLibrary::GetBonePoseForTime(const UAnimSequenceBase * AnimationSequenceBase,FName BoneName,float Time,bool bExtractRootMotion,FTransform & Pose)
```

AST · строки 2904–2919

```
2906 Вызывает Pose.SetIdentity()
2907 Если (AnimationSequenceBase)
2909   Объявляет — TArray<FName> BoneNameArray;
2910   Объявляет — TArray<FTransform> PoseArray;
2911   Вызывает BoneNameArray.Add(BoneName)
2912   Вызывает GetBonePosesForTimeInternal(AnimationSequenceBase, BoneNameArray, Time, bExtractRootMotion, PoseArray)
2913   Записывает в Pose значение PoseArray[0]
2915 Иначе
2917   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetBonePoseForTime")
```

<a id="sym-1001894"></a>

## UAnimationBlueprintLibrary::GetBonePoseForFrame

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2921 · function

```
void UAnimationBlueprintLibrary::GetBonePoseForFrame(const UAnimSequenceBase * AnimationSequenceBase,FName BoneName,int32 Frame,bool bExtractRootMotion,FTransform & Pose)
```

AST · строки 2921–2936

```
2923 Вызывает Pose.SetIdentity()
2924 Если (AnimationSequenceBase)
2926   Объявляет — TArray<FName> BoneNameArray;
2927   Объявляет — TArray<FTransform> PoseArray;
2928   Вызывает BoneNameArray.Add(BoneName)
2929   Вызывает GetBonePosesForTimeInternal(AnimationSequenceBase, BoneNameArray, GetTimeAtFrameInternal(AnimationSequenceBase, Frame), bExtractRootMotion, PoseArray)
2930   Записывает в Pose значение PoseArray[0]
2932 Иначе
2934   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetBonePoseForFrame")
```

<a id="sym-1001895"></a>

## UAnimationBlueprintLibrary::GetBonePosesForTime

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2938 · function

```
void UAnimationBlueprintLibrary::GetBonePosesForTime(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> BoneNames,float Time,bool bExtractRootMotion,TArray<FTransform> & Poses,const USkeletalMesh * PreviewMesh)
```

Передаёт управление GetBonePosesForTimeInternal с аргументами AnimationSequenceBase, BoneNames, Time, bExtractRootMotion, Poses, PreviewMesh. Сам вызов записан как отдельная инструкция.

AST · строки 2938–2941

```
2940 Вызывает GetBonePosesForTimeInternal(AnimationSequenceBase, BoneNames, Time, bExtractRootMotion, Poses, PreviewMesh)
```

<a id="sym-1001896"></a>

## UAnimationBlueprintLibrary::GetBonePosesForFrame

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2943 · function

```
void UAnimationBlueprintLibrary::GetBonePosesForFrame(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> BoneNames,int32 Frame,bool bExtractRootMotion,TArray<FTransform> & Poses,const USkeletalMesh * PreviewMesh)
```

AST · строки 2943–2954

```
2945 Вызывает Poses.Empty(BoneNames.Num())
2946 Если (AnimationSequenceBase)
2948   Вызывает GetBonePosesForTimeInternal(AnimationSequenceBase, BoneNames, GetTimeAtFrameInternal(AnimationSequenceBase, Frame), bExtractRootMotion, Poses, PreviewMesh)
2950 Иначе
2952   Вызывает UE_LOGF(LogAnimationBlueprintLibrary, Warning, "Invalid Animation Sequence supplied for GetBonePosesForFrame")
```

<a id="sym-1001897"></a>

## UAnimationBlueprintLibrary::AddCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2956 · prototype

```
void UAnimationBlueprintLibrary::AddCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<float> & KeyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1001898"></a>

## UAnimationBlueprintLibrary::AddCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2957 · prototype

```
void UAnimationBlueprintLibrary::AddCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<FVector> & KeyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1001899"></a>

## UAnimationBlueprintLibrary::AddCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2958 · prototype

```
void UAnimationBlueprintLibrary::AddCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,const TArray<float> & Times,const TArray<FTransform> & KeyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1001900"></a>

## UAnimationBlueprintLibrary::GetCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2960 · prototype

```
void UAnimationBlueprintLibrary::GetCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<float> & KeyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1001901"></a>

## UAnimationBlueprintLibrary::GetCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2961 · prototype

```
void UAnimationBlueprintLibrary::GetCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<FVector> & KeyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1001902"></a>

## UAnimationBlueprintLibrary::GetCurveKeysInternal

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2962 · prototype

```
void UAnimationBlueprintLibrary::GetCurveKeysInternal(UAnimSequenceBase * AnimationSequenceBase,FName CurveName,TArray<float> & Times,TArray<FTransform> & KeyData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1001903"></a>

## UAnimationBlueprintLibrary::SetSkeletonPreviewMesh

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2964 · function

```
void UAnimationBlueprintLibrary::SetSkeletonPreviewMesh(USkeleton * Skeleton,USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

AST · строки 2964–2970

```
2966 Если (Skeleton)
2968   Вызывает Skeleton->SetPreviewMesh(PreviewMesh, bMarkAsDirty)
```

<a id="sym-1001904"></a>

## UAnimationBlueprintLibrary::GetSkeletonPreviewMesh

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2972 · function

```
USkeletalMesh * UAnimationBlueprintLibrary::GetSkeletonPreviewMesh(USkeleton * Skeleton,bool bFindIfNotSet)
```

AST · строки 2972–2979

```
2974 Если (Skeleton)
2976   Возвращает Skeleton->GetPreviewMesh(bFindIfNotSet)
2978 Возвращает nullptr
```

<a id="sym-1001905"></a>

## UAnimationBlueprintLibrary::SetSkeletonAdditionalPreviewMeshes

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2981 · function

```
void UAnimationBlueprintLibrary::SetSkeletonAdditionalPreviewMeshes(USkeleton * Skeleton,UDataAsset * AdditionalMeshes)
```

AST · строки 2981–2987

```
2983 Если (Skeleton)
2985   Вызывает Skeleton->SetAdditionalPreviewSkeletalMeshes(AdditionalMeshes)
```

<a id="sym-1001906"></a>

## UAnimationBlueprintLibrary::GetSkeletonAdditionalPreviewMeshes

Source/Editor/AnimationBlueprintLibrary/Private/AnimationBlueprintLibrary.cpp, строка 2989 · function

```
UDataAsset * UAnimationBlueprintLibrary::GetSkeletonAdditionalPreviewMeshes(const USkeleton * Skeleton)
```

AST · строки 2989–2996

```
2991 Если (Skeleton)
2993   Возвращает Skeleton->GetAdditionalPreviewSkeletalMeshes()
2995 Возвращает nullptr
```

<a id="sym-1001907"></a>

## UK2Node_BaseAttributeActionNode::GetNodeTitle

Source/Editor/AnimationBlueprintLibrary/Private/K2_AnimationAttributeNodes.cpp, строка 30 · function

```
FText UK2Node_BaseAttributeActionNode::GetNodeTitle(ENodeTitleType::Type Title) const
```

AST · строки 30–38

```
32 Вызывает ensure(AttributeValuePinName != NAME_None)
33 Вызывает ensure(!AttributeActionFormat.IsEmpty())
35 Объявляет — UEdGraphPin* Pin = FindPin(AttributeValuePinName);
36 Объявляет — const UScriptStruct* AttributeTypeStruct = Pin ? Cast<UScriptStruct>(Pin->PinType.PinSubCategoryObject.Get()) : nullptr;
37 Возвращает FText::Format(AttributeActionFormat, AttributeTypeStruct ? FText::FromString(AttributeTypeStruct->GetName()) : LOCTEXT("AttributeSub", "Attribute"))
```

<a id="sym-1001908"></a>

## UK2Node_BaseAttributeActionNode::GetMenuActions

Source/Editor/AnimationBlueprintLibrary/Private/K2_AnimationAttributeNodes.cpp, строка 40 · function

```
void UK2Node_BaseAttributeActionNode::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 40–52

```
42 Вызывает ensure(AttributeValuePinName != NAME_None)
44 Объявляет — const UClass* ActionKey = GetClass();
45 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
47   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
48   Вызывает check(NodeSpawner != nullptr)
50   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1001909"></a>

## UK2Node_BaseAttributeActionNode::IsConnectionDisallowed

Source/Editor/AnimationBlueprintLibrary/Private/K2_AnimationAttributeNodes.cpp, строка 54 · function

```
bool UK2Node_BaseAttributeActionNode::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 54–97

```
56 Вызывает ensure(AttributeValuePinName != NAME_None)
58 Объявляет — UEdGraphPin* Pin = FindPinChecked(AttributeValuePinName);
59 Если (Pin && MyPin == Pin)
61   Объявляет — bool bAllowed = false;
63   Если (OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
65     Если (AttributeValuePinName == ValuesPinName && !OtherPin->PinType.IsArray())
67       Записывает в OutReason значение LOCTEXT("NotArrayTypePin", "Must be an array of registered Animation Attributes.").ToString()
69     Иначе
69       Если (AttributeValuePinName == ValuePinName && OtherPin->PinType.IsContainer())
71         Записывает в OutReason значение LOCTEXT("ContainerTypePin","Must not be a container pin type.").ToString()
73       Иначе
73         Если (const UScriptStruct* AttributeType = Cast<UScriptStruct>(OtherPin->PinType.PinSubCategoryObject.Get()))
75           Записывает в bAllowed значение UE::Anim::AttributeTypes::IsTypeRegistered(AttributeType)
77           Если (!bAllowed)
79             Записывает в OutReason значение FText::Format(LOCTEXT("UnregisterdStructureTypeFormat", "Must be a registered Animation Attribute, which {0} is not."), FText::FromName(AttributeType->GetFName())).ToString()
81           Иначе
81             Если (AttributeType->IsA<UUserDefinedStruct>())
83               Записывает в bAllowed значение false
84               Записывает в OutReason значение FText::Format(LOCTEXT("UnsupportedStructureTypeFormat", "User Defined Structs like {0} are not supported by this function"), FText::FromName(AttributeType->GetFName())).ToString()
88   Иначе
90     Записывает в OutReason значение LOCTEXT("UnregisterdStructureType","Must be a registered Animation Attribute.").ToString()
93   Возвращает !bAllowed
96 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-1001910"></a>

## UK2Node_SetAttributeKeyGeneric::UK2Node_SetAttributeKeyGeneric

Source/Editor/AnimationBlueprintLibrary/Private/K2_AnimationAttributeNodes.cpp, строка 99 · function

```
UK2Node_SetAttributeKeyGeneric::UK2Node_SetAttributeKeyGeneric()
```

AST · строки 99–104

```
101 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UAnimationAttributeBlueprintLibrary, SetAttributeKey), UAnimationAttributeBlueprintLibrary::StaticClass())
102 Записывает в AttributeActionFormat значение LOCTEXT("SetAttributeKeyNodetitle", "Set {0} Key")
103 Записывает в AttributeValuePinName значение ValuePinName
```

<a id="sym-1001911"></a>

## UK2Node_SetAttributeKeysGeneric::UK2Node_SetAttributeKeysGeneric

Source/Editor/AnimationBlueprintLibrary/Private/K2_AnimationAttributeNodes.cpp, строка 106 · function

```
UK2Node_SetAttributeKeysGeneric::UK2Node_SetAttributeKeysGeneric()
```

AST · строки 106–111

```
108 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UAnimationAttributeBlueprintLibrary, SetAttributeKeys), UAnimationAttributeBlueprintLibrary::StaticClass())
109 Записывает в AttributeActionFormat значение LOCTEXT("SetAttributeKesyNodetitle", "Set {0} Keys")
110 Записывает в AttributeValuePinName значение ValuesPinName
```

<a id="sym-1001912"></a>

## UK2Node_GetAttributeKeyGeneric::UK2Node_GetAttributeKeyGeneric

Source/Editor/AnimationBlueprintLibrary/Private/K2_AnimationAttributeNodes.cpp, строка 113 · function

```
UK2Node_GetAttributeKeyGeneric::UK2Node_GetAttributeKeyGeneric()
```

AST · строки 113–118

```
115 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UAnimationAttributeBlueprintLibrary, GetAttributeKey), UAnimationAttributeBlueprintLibrary::StaticClass())
116 Записывает в AttributeActionFormat значение LOCTEXT("GetAttributeKeyNodetitle", "Get {0} Key")
117 Записывает в AttributeValuePinName значение ValuePinName
```

<a id="sym-1001913"></a>

## UK2Node_GetAttributeKeysGeneric::UK2Node_GetAttributeKeysGeneric

Source/Editor/AnimationBlueprintLibrary/Private/K2_AnimationAttributeNodes.cpp, строка 120 · function

```
UK2Node_GetAttributeKeysGeneric::UK2Node_GetAttributeKeysGeneric()
```

AST · строки 120–125

```
122 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UAnimationAttributeBlueprintLibrary, GetAttributeKeys), UAnimationAttributeBlueprintLibrary::StaticClass())
123 Записывает в AttributeActionFormat значение LOCTEXT("GetAttributeKeysNodetitle", "Get {0} Keys")
124 Записывает в AttributeValuePinName значение ValuesPinName
```

<a id="sym-1001914"></a>

## FAnimPose::IsValid

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 92 · prototype

```
UE_API bool FAnimPose::IsValid() const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001723)

Комментарий исходника

```
Returns whether or not the pose data was correctly initialized and populated
```

<a id="sym-1001915"></a>

## FAnimPose::Init

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 96 · prototype

```
UE_API void FAnimPose::Init(const FBoneContainer & InBoneContainer)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001716)

Комментарий исходника

```
Initializes the various arrays, using and copying the provided bone container
```

<a id="sym-1001916"></a>

## FAnimPose::GetPose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 98 · prototype

```
UE_API void FAnimPose::GetPose(FCompactPose & InOutCompactPose) const
```

[Разбор связанной реализации](symbols-1002.md#sym-1001717)

Комментарий исходника

```
Populates an FCompactPose using the contained bone data
```

<a id="sym-1001917"></a>

## FAnimPose::SetPose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 100 · prototype

```
UE_API void FAnimPose::SetPose(USkeletalMeshComponent * Component)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001718)

Комментарий исходника

```
Generates the contained bone data using the provided Component and its AnimInstance
```

<a id="sym-1001918"></a>

## FAnimPose::SetPose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 102 · prototype

```
UE_API void FAnimPose::SetPose(const FAnimationPoseData & PoseData)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001720)

Комментарий исходника

```
Generates the contained bone data using the provided CompactPose
```

<a id="sym-1001919"></a>

## FAnimPose::SetToRefPose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 104 · prototype

```
UE_API void FAnimPose::SetToRefPose()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001722)

Комментарий исходника

```
Copies the reference pose to animated pose data
```

<a id="sym-1001920"></a>

## FAnimPose::GenerateWorldSpaceTransforms

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 107 · prototype

```
UE_API void FAnimPose::GenerateWorldSpaceTransforms()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001719)

Комментарий исходника

```
(Re-)Generates the world space transforms using populated local space data
```

<a id="sym-1001921"></a>

## FAnimPose::Reset

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 109 · prototype

```
UE_API void FAnimPose::Reset()
```

[Разбор связанной реализации](symbols-1002.md#sym-1001724)

Комментарий исходника

```
Resets all contained data, rendering the instance invalid
```

<a id="sym-1001922"></a>

## FAnimPose::IsInitialized

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 112 · function

```
bool FAnimPose::IsInitialized() const
```

AST · строки 112–112

```
112 Возвращает BoneNames.Num() != 0
```

<a id="sym-1001923"></a>

## FAnimPose::IsPopulated

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 114 · function

```
bool FAnimPose::IsPopulated() const
```

AST · строки 114–114

```
114 Возвращает LocalSpacePoses.Num() != 0
```

<a id="sym-1001924"></a>

## UAnimPoseExtensions::IsValid

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 171 · prototype

```
UE_API bool UAnimPoseExtensions::IsValid(const FAnimPose & Pose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001725)

Комментарий исходника

```
Returns whether the Anim Pose contains valid data

@param	Pose	Anim Pose to validate

@return	Result of the validation
```

<a id="sym-1001925"></a>

## UAnimPoseExtensions::GetBoneNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 181 · prototype

```
UE_API void UAnimPoseExtensions::GetBoneNames(const FAnimPose & Pose,TArray<FName> & Bones)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001726)

Комментарий исходника

```
Returns an array of bone names contained by the pose

@param	Pose	Anim Pose to retrieve the names from
@param	Bones	Array to be populated with the bone names
```

<a id="sym-1001926"></a>

## UAnimPoseExtensions::GetBonePose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 193 · prototype

```
UE_API const FTransform & UAnimPoseExtensions::GetBonePose(const FAnimPose & Pose,FName BoneName,EAnimPoseSpaces Space=EAnimPoseSpaces::Local)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001727)

Комментарий исходника

```
Retrieves the transform for the provided bone name from a pose

@param	Pose		Anim Pose to retrieve the transform from
@param	BoneName	Name of the bone to retrieve
@param	Space		Space in which the transform should be retrieved

@return	Transform in requested space for bone if found, otherwise return identity transform
```

<a id="sym-1001927"></a>

## UAnimPoseExtensions::SetBonePose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 204 · prototype

```
UE_API void UAnimPoseExtensions::SetBonePose(FAnimPose & Pose,FTransform Transform,FName BoneName,EAnimPoseSpaces Space=EAnimPoseSpaces::Local)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001728)

Комментарий исходника

```
Sets the transform for the provided bone name for a pose

@param	Pose		Anim Pose to set transform in
@param	Transform	Transform to set the bone to
@param	BoneName	Name of the bone to set
@param	Space		Space in which the transform should be set
```

<a id="sym-1001928"></a>

## UAnimPoseExtensions::GetRefBonePose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 216 · prototype

```
UE_API const FTransform & UAnimPoseExtensions::GetRefBonePose(const FAnimPose & Pose,FName BoneName,EAnimPoseSpaces Space=EAnimPoseSpaces::Local)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001729)

Комментарий исходника

```
Retrieves the reference pose transform for the provided bone name

@param	Pose		Anim Pose to retrieve the transform from
@param	BoneName	Name of the bone to retrieve
@param	Space		Space in which the transform should be retrieved

@return	Transform in requested space for bone if found, otherwise return identity transform
```

<a id="sym-1001929"></a>

## UAnimPoseExtensions::GetRelativeTransform

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 229 · prototype

```
UE_API FTransform UAnimPoseExtensions::GetRelativeTransform(const FAnimPose & Pose,FName FromBoneName,FName ToBoneName,EAnimPoseSpaces Space=EAnimPoseSpaces::Local)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001730)

Комментарий исходника

```
Retrieves the relative transform between the two provided bone names

@param	Pose			Anim Pose to retrieve the transform from
@param	FromBoneName	Name of the bone to retrieve the transform relative from
@param	ToBoneName		Name of the bone to retrieve the transform relative to
@param	Space			Space in which the transform should be retrieved

@return	Relative transform in requested space for bone if found, otherwise return identity transform
```

<a id="sym-1001930"></a>

## UAnimPoseExtensions::GetRelativeToRefPoseTransform

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 241 · prototype

```
UE_API FTransform UAnimPoseExtensions::GetRelativeToRefPoseTransform(const FAnimPose & Pose,FName BoneName,EAnimPoseSpaces Space=EAnimPoseSpaces::Local)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001731)

Комментарий исходника

```
Retrieves the relative transform between reference and animated bone transform

@param	Pose			Anim Pose to retrieve the transform from
@param	BoneName		Name of the bone to retrieve the relative transform for
@param	Space			Space in which the transform should be retrieved

@return	Relative transform in requested space for bone if found, otherwise return identity transform
```

<a id="sym-1001931"></a>

## UAnimPoseExtensions::GetRefPoseRelativeTransform

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 254 · prototype

```
UE_API FTransform UAnimPoseExtensions::GetRefPoseRelativeTransform(const FAnimPose & Pose,FName FromBoneName,FName ToBoneName,EAnimPoseSpaces Space=EAnimPoseSpaces::Local)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001732)

Комментарий исходника

```
Retrieves the relative transform for the reference pose between the two provided bone names 

@param	Pose			Anim Pose to retrieve the transform from
@param	FromBoneName	Name of the bone to retrieve the transform relative from
@param	ToBoneName		Name of the bone to retrieve the transform relative to
@param	Space			Space in which the transform should be retrieved

@return	Relative transform in requested space for bone if found, otherwise return identity transform
```

<a id="sym-1001932"></a>

## UAnimPoseExtensions::GetSocketNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 264 · prototype

```
UE_API void UAnimPoseExtensions::GetSocketNames(const FAnimPose & Pose,TArray<FName> & Sockets)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001733)

Комментарий исходника

```
Returns an array of socket names contained by the pose

@param	Pose	Anim Pose to retrieve the names from
@param	Sockets	Array to be populated with the socket names
```

<a id="sym-1001933"></a>

## UAnimPoseExtensions::GetSocketPose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 276 · prototype

```
UE_API FTransform UAnimPoseExtensions::GetSocketPose(const FAnimPose & Pose,FName SocketName,EAnimPoseSpaces Space=EAnimPoseSpaces::Local)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001734)

Комментарий исходника

```
Retrieves the transform for the provided socket name from a pose

@param	Pose		Anim Pose to retrieve the transform from
@param	SocketName	Name of the socket to retrieve
@param	Space		Space in which the transform should be retrieved

@return	Transform in requested space for bone if found, otherwise return identity transform
```

<a id="sym-1001934"></a>

## UAnimPoseExtensions::GetAnimPoseAtTime

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 288 · prototype

```
UE_API void UAnimPoseExtensions::GetAnimPoseAtTime(const UAnimSequenceBase * AnimationSequenceBase,double Time,FAnimPoseEvaluationOptions EvaluationOptions,FAnimPose & Pose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001740)

Комментарий исходника

```
Evaluates an Animation Sequence Base to generate a valid Anim Pose instance

@param	AnimationSequenceBase	Animation sequence base to evaluate the pose from
@param	Time					Time at which the pose should be evaluated
@param	EvaluationOptions		Options determining the way the pose should be evaluated
@param	Pose					Anim Pose to hold the evaluated data
```

<a id="sym-1001935"></a>

## UAnimPoseExtensions::GetAnimPoseAtTimeIntervals

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 298 · prototype

```
UE_API void UAnimPoseExtensions::GetAnimPoseAtTimeIntervals(const UAnimSequenceBase * AnimationSequenceBase,TArray<double> TimeIntervals,FAnimPoseEvaluationOptions EvaluationOptions,TArray<FAnimPose> & InOutPoses)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001741)

Комментарий исходника

```
Evaluates an Animation Sequence Base at different time intervals to generate a valid Anim Pose instances

@param	AnimationSequenceBase	Animation sequence base to evaluate the pose from
@param	TimeIntervals			Times at which the pose should be evaluated
@param	EvaluationOptions		Options determining the way the pose should be evaluated
@param	InOutPoses				Anim Poses holding the evaluated data (number matches TimeIntervals)
```

<a id="sym-1001936"></a>

## UAnimPoseExtensions::GetAnimPoseAtFrame

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 309 · prototype

```
UE_API void UAnimPoseExtensions::GetAnimPoseAtFrame(const UAnimSequenceBase * AnimationSequenceBase,int32 FrameIndex,FAnimPoseEvaluationOptions EvaluationOptions,FAnimPose & Pose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001739)

Комментарий исходника

```
Evaluates an Animation Sequence Base to generate a valid Anim Pose instance

@param	AnimationSequenceBase	Animation sequence base to evaluate the pose from
@param	FrameIndex				Exact frame at which the pose should be evaluated
@param	EvaluationOptions		Options determining the way the pose should be evaluated
@param	Pose					Anim Pose to hold the evaluated data
```

<a id="sym-1001937"></a>

## UAnimPoseExtensions::EvaluateAnimationBlueprintWithInputPose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 320 · prototype

```
UE_API void UAnimPoseExtensions::EvaluateAnimationBlueprintWithInputPose(const FAnimPose & InputPose,USkeletalMesh * TargetSkeletalMesh,UAnimBlueprint * AnimationBlueprint,FAnimPose & OutPose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001735)

Комментарий исходника

```
Evaluates an Animation Blueprint instance, using the provided Anim Pose and its Input Pose value, generating a valid Anim Pose using the result. Warning this function may cause performance issues.

@param	InputPose				Anim Pose used to populate the input pose node value inside of the Animation Blueprint
@param	TargetSkeletalMesh		USkeletalMesh object used as the target skeletal mesh, should have same USkeleton as InputPose and Animation Blueprint
@param	AnimationBlueprint		Animation Blueprint to generate an AnimInstance with, used to evaluate the output Anim Pose
@param	OutPose					Anim pose to hold the data from evaluating the Animation Blueprint instance
```

<a id="sym-1001938"></a>

## UAnimPoseExtensions::GetReferencePose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 329 · prototype

```
UE_API void UAnimPoseExtensions::GetReferencePose(USkeleton * Skeleton,FAnimPose & OutPose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001736)

Комментарий исходника

```
Populates an Anim Pose with the reference poses stored for the provided USkeleton

@param	Skeleton				USkeleton object to retrieve the reference pose from
@param	OutPose					Anim pose to hold the reference pose
```

<a id="sym-1001939"></a>

## UAnimPoseExtensions::GetCurveNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 339 · prototype

```
UE_API void UAnimPoseExtensions::GetCurveNames(const FAnimPose & Pose,TArray<FName> & Curves)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001737)

Комментарий исходника

```
Returns an array of curve names contained by the pose

@param	Pose	Anim Pose to retrieve the names from
@param	Curves	Array to be populated with the curve names
```

<a id="sym-1001940"></a>

## UAnimPoseExtensions::GetCurveWeight

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 350 · prototype

```
UE_API float UAnimPoseExtensions::GetCurveWeight(const FAnimPose & Pose,const FName & CurveName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001738)

Комментарий исходника

```
Returns the weight of an evaluated curve - if found

@param	Pose		Anim Pose to retrieve the value from
@param	CurveName	Curve to retrieve the weight value for

@return	Curve weight value, if found - 0.f otherwise
```

<a id="sym-1001941"></a>

## UAnimPoseExtensions::GetCompactPose

Source/Editor/AnimationBlueprintLibrary/Public/AnimPose.h, строка 359 · prototype

```
UE_API void UAnimPoseExtensions::GetCompactPose(const FAnimPose & Pose,FCompactPose & InOutCompactPose)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001742)

Комментарий исходника

```
Returns a CompactPose from the given FAnimPose.  This function should not be exposed to blueprint 

@param	Pose		Anim Pose to retrieve the value from
@param	InOutCompactPose	CompactPose from the Pose
```

<a id="sym-1001942"></a>

## UAnimationAttributeBlueprintLibrary::SetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 33 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::SetAttributeKey(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,const int32 & Value)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001743)

<a id="sym-1001943"></a>

## UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 34 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKey(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,UScriptStruct * ScriptStruct,const void * Value)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001744)

<a id="sym-1001944"></a>

## UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 35 · prototype

```
UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION(execSetAttributeKey)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1001945"></a>

## UAnimationAttributeBlueprintLibrary::SetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 38 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::SetAttributeKeys(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,const TArray<float> & Times,const TArray<int32> & Values)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001746)

<a id="sym-1001946"></a>

## UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 39 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::Generic_SetAttributeKeys(TScriptInterface<IAnimationDataController> AnimationDataController,const FAnimationAttributeIdentifier & AttributeIdentifier,const TArray<float> & Times,const void * ValuesArray,const FArrayProperty * ValuesArrayProperty)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001747)

<a id="sym-1001947"></a>

## UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 40 · prototype

```
UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION(execSetAttributeKeys)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1001948"></a>

## UAnimationAttributeBlueprintLibrary::GetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 44 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::GetAttributeKey(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,int32 & Value)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001749)

<a id="sym-1001949"></a>

## UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKey

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 45 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKey(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,float Time,UScriptStruct * ScriptStruct,void * Value)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001750)

<a id="sym-1001950"></a>

## UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 46 · prototype

```
UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION(execGetAttributeKey)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1001951"></a>

## UAnimationAttributeBlueprintLibrary::GetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 49 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::GetAttributeKeys(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,TArray<float> & OutTimes,TArray<int32> & Values)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001752)

<a id="sym-1001952"></a>

## UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 50 · prototype

```
UE_API bool UAnimationAttributeBlueprintLibrary::Generic_GetAttributeKeys(TScriptInterface<IAnimationDataModel> AnimationDataModel,const FAnimationAttributeIdentifier & AttributeIdentifier,TArray<float> & Times,void * ValuesArray,const FArrayProperty * ValuesArrayProperty)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001753)

<a id="sym-1001953"></a>

## UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION

Source/Editor/AnimationBlueprintLibrary/Public/AnimationAttributeBlueprintLibrary.h, строка 51 · prototype

```
UAnimationAttributeBlueprintLibrary::DECLARE_FUNCTION(execGetAttributeKeys)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1001954"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 59 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnNotifyReplaced,UAnimNotify *,OldNotify,UAnimNotify *,NewNotify)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNotifyReplaced,UAnimNotify *,OldNotify,UAnimNotify *,NewNotify). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1001955"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 62 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnNotifyStateReplaced,UAnimNotifyState *,OldNotifyState,UAnimNotifyState *,NewNotifyState)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNotifyStateReplaced,UAnimNotifyState *,OldNotifyState,UAnimNotifyState *,NewNotifyState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1001956"></a>

## UAnimationBlueprintLibrary::GetNumFrames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 73 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetNumFrames(const UAnimSequenceBase * AnimationSequenceBase,int32 & NumFrames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001758)

Комментарий исходника

```
Retrieves the number of animation frames for the given Animation Sequence
```

<a id="sym-1001957"></a>

## UAnimationBlueprintLibrary::GetNumKeys

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 77 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetNumKeys(const UAnimSequenceBase * AnimationSequenceBase,int32 & NumKeys)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001759)

Комментарий исходника

```
Retrieves the number of animation keys for the given Animation Sequence
```

<a id="sym-1001958"></a>

## UAnimationBlueprintLibrary::GetAnimationTrackNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 81 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationTrackNames(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> & TrackNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001760)

Комментарий исходника

```
Retrieves the Names of the individual ATracks for the given Animation Sequence
```

<a id="sym-1001959"></a>

## UAnimationBlueprintLibrary::GetMontageSlotNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 85 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetMontageSlotNames(const UAnimMontage * AnimationMontage,TArray<FName> & SlotNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001761)

Комментарий исходника

```
Retrieves the Names of the Animation Slots used in the given Montage
```

<a id="sym-1001960"></a>

## UAnimationBlueprintLibrary::GetAnimationCurveNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 89 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationCurveNames(const UAnimSequenceBase * AnimationSequenceBase,ERawCurveTrackTypes CurveType,TArray<FName> & CurveNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001762)

Комментарий исходника

```
Retrieves the Names of the individual float curves for the given Animation Sequence
```

<a id="sym-1001961"></a>

## UAnimationBlueprintLibrary::ExtractRootTrackTransform

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 93 · prototype

```
UE_API FTransform UAnimationBlueprintLibrary::ExtractRootTrackTransform(const UAnimSequenceBase * AnimationSequenceBase,float Time)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001764)

Комментарий исходника

```
Gets the root transform from the raw animation at Time
```

<a id="sym-1001962"></a>

## UAnimationBlueprintLibrary::GetRawTrackPositionData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 98 · function

```
void UAnimationBlueprintLibrary::GetRawTrackPositionData(const UAnimSequenceBase * AnimationSequenceBase,const FName TrackName,TArray<FVector> & PositionData)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1001963"></a>

## UAnimationBlueprintLibrary::GetRawTrackRotationData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 103 · function

```
void UAnimationBlueprintLibrary::GetRawTrackRotationData(const UAnimSequenceBase * AnimationSequenceBase,const FName TrackName,TArray<FQuat> & RotationData)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1001964"></a>

## UAnimationBlueprintLibrary::GetRawTrackScaleData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 108 · function

```
void UAnimationBlueprintLibrary::GetRawTrackScaleData(const UAnimSequenceBase * AnimationSequenceBase,const FName TrackName,TArray<FVector> & ScaleData)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1001965"></a>

## UAnimationBlueprintLibrary::GetRawTrackData

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 113 · function

```
void UAnimationBlueprintLibrary::GetRawTrackData(const UAnimSequenceBase * AnimationSequenceBase,const FName TrackName,TArray<FVector> & PositionKeys,TArray<FQuat> & RotationKeys,TArray<FVector> & ScalingKeys)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1001966"></a>

## UAnimationBlueprintLibrary::IsValidRawAnimationTrackName

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 117 · function

```
bool UAnimationBlueprintLibrary::IsValidRawAnimationTrackName(const UAnimSequenceBase * AnimationSequenceBase,const FName TrackName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-1001967"></a>

## UAnimationBlueprintLibrary::GetBoneCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 123 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetBoneCompressionSettings(const UAnimSequence * AnimationSequence,UAnimBoneCompressionSettings * & CompressionSettings)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001765)

Комментарий исходника

```
Retrieves the Bone Compression Settings for the given Animation Sequence
```

<a id="sym-1001968"></a>

## UAnimationBlueprintLibrary::SetBoneCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 127 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetBoneCompressionSettings(UAnimSequence * AnimationSequence,UAnimBoneCompressionSettings * CompressionSettings)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001766)

Комментарий исходника

```
Sets the Bone Compression Settings for the given Animation Sequence
```

<a id="sym-1001969"></a>

## UAnimationBlueprintLibrary::GetCurveCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 131 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetCurveCompressionSettings(const UAnimSequence * AnimationSequence,UAnimCurveCompressionSettings * & CompressionSettings)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001767)

Комментарий исходника

```
Retrieves the Curve Compression Settings for the given Animation Sequence
```

<a id="sym-1001970"></a>

## UAnimationBlueprintLibrary::SetCurveCompressionSettings

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 135 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetCurveCompressionSettings(UAnimSequence * AnimationSequence,UAnimCurveCompressionSettings * CompressionSettings)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001768)

Комментарий исходника

```
Sets the Curve Compression Settings for the given Animation Sequence
```

<a id="sym-1001971"></a>

## UAnimationBlueprintLibrary::GetVariableFrameStrippingSettings

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 139 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetVariableFrameStrippingSettings(const UAnimSequence * AnimationSequence,UVariableFrameStrippingSettings * & VariableFrameStrippingSettings)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001769)

Комментарий исходника

```
Retrieves the Variable Frame Stripping Settings for the given Animation Sequence
```

<a id="sym-1001972"></a>

## UAnimationBlueprintLibrary::SetVariableFrameStrippingSettings

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 143 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetVariableFrameStrippingSettings(UAnimSequence * AnimationSequence,UVariableFrameStrippingSettings * VariableFrameStrippingSettings)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001770)

Комментарий исходника

```
Sets the Variable Frame Stripping Settings for the given Animation Sequence
```

<a id="sym-1001973"></a>

## UAnimationBlueprintLibrary::GetAdditiveAnimationType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 148 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAdditiveAnimationType(const UAnimSequence * AnimationSequence,TEnumAsByte<enum EAdditiveAnimationType> & AdditiveAnimationType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001771)

Комментарий исходника

```
Retrieves the Additive Animation type for the given Animation Sequence
```

<a id="sym-1001974"></a>

## UAnimationBlueprintLibrary::SetAdditiveAnimationType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 152 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetAdditiveAnimationType(UAnimSequence * AnimationSequence,const TEnumAsByte<enum EAdditiveAnimationType> AdditiveAnimationType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001772)

Комментарий исходника

```
Sets the Additive Animation type for the given Animation Sequence
```

<a id="sym-1001975"></a>

## UAnimationBlueprintLibrary::GetAdditiveBasePoseType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 156 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAdditiveBasePoseType(const UAnimSequence * AnimationSequence,TEnumAsByte<enum EAdditiveBasePoseType> & AdditiveBasePoseType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001773)

Комментарий исходника

```
Retrieves the Additive Base Pose type for the given Animation Sequence
```

<a id="sym-1001976"></a>

## UAnimationBlueprintLibrary::SetAdditiveBasePoseType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 160 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetAdditiveBasePoseType(UAnimSequence * AnimationSequence,const TEnumAsByte<enum EAdditiveBasePoseType> AdditiveBasePoseType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001774)

Комментарий исходника

```
Sets the Additive Base Pose type for the given Animation Sequence
```

<a id="sym-1001977"></a>

## UAnimationBlueprintLibrary::GetAnimationInterpolationType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 166 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationInterpolationType(const UAnimSequence * AnimationSequence,EAnimInterpolationType & InterpolationType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001775)

Комментарий исходника

```
Retrieves the Animation Interpolation type for the given Animation Sequence
```

<a id="sym-1001978"></a>

## UAnimationBlueprintLibrary::SetAnimationInterpolationType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 170 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetAnimationInterpolationType(UAnimSequence * AnimationSequence,EAnimInterpolationType InterpolationType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001776)

Комментарий исходника

```
Sets the Animation Interpolation type for the given Animation Sequence
```

<a id="sym-1001979"></a>

## UAnimationBlueprintLibrary::IsRootMotionEnabled

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 176 · prototype

```
UE_API bool UAnimationBlueprintLibrary::IsRootMotionEnabled(const UAnimSequence * AnimationSequence)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001777)

Комментарий исходника

```
Checks whether or not Root Motion is Enabled for the given Animation Sequence
```

<a id="sym-1001980"></a>

## UAnimationBlueprintLibrary::SetRootMotionEnabled

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 180 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetRootMotionEnabled(UAnimSequence * AnimationSequence,bool bEnabled)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001778)

Комментарий исходника

```
Sets whether or not Root Motion is Enabled for the given Animation Sequence
```

<a id="sym-1001981"></a>

## UAnimationBlueprintLibrary::GetRootMotionLockType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 184 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetRootMotionLockType(const UAnimSequence * AnimationSequence,TEnumAsByte<ERootMotionRootLock::Type> & LockType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001779)

Комментарий исходника

```
Retrieves the Root Motion Lock Type for the given Animation Sequence
```

<a id="sym-1001982"></a>

## UAnimationBlueprintLibrary::SetRootMotionLockType

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 188 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetRootMotionLockType(UAnimSequence * AnimationSequence,TEnumAsByte<ERootMotionRootLock::Type> RootMotionLockType)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001780)

Комментарий исходника

```
Sets the Root Motion Lock Type for the given Animation Sequence
```

<a id="sym-1001983"></a>

## UAnimationBlueprintLibrary::IsRootMotionLockForced

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 192 · prototype

```
UE_API bool UAnimationBlueprintLibrary::IsRootMotionLockForced(const UAnimSequence * AnimationSequence)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001781)

Комментарий исходника

```
Checks whether or not Root Motion locking is Forced for the given Animation Sequence
```

<a id="sym-1001984"></a>

## UAnimationBlueprintLibrary::SetIsRootMotionLockForced

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 196 · prototype

```
UE_API void UAnimationBlueprintLibrary::SetIsRootMotionLockForced(UAnimSequence * AnimationSequence,bool bForced)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001782)

Комментарий исходника

```
Sets whether or not Root Motion locking is Forced for the given Animation Sequence
```

<a id="sym-1001985"></a>

## UAnimationBlueprintLibrary::GetAnimationSyncMarkers

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 202 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationSyncMarkers(const UAnimSequence * AnimationSequence,TArray<FAnimSyncMarker> & Markers)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001783)

Комментарий исходника

```
Retrieves all the Animation Sync Markers for the given Animation Sequence
```

<a id="sym-1001986"></a>

## UAnimationBlueprintLibrary::GetUniqueMarkerNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 206 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetUniqueMarkerNames(const UAnimSequence * AnimationSequence,TArray<FName> & MarkerNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001784)

Комментарий исходника

```
Retrieves all the Unique Names for the Animation Sync Markers contained by the given Animation Sequence
```

<a id="sym-1001987"></a>

## UAnimationBlueprintLibrary::AddAnimationSyncMarker

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 210 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddAnimationSyncMarker(UAnimSequence * AnimationSequence,FName MarkerName,float Time,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001785)

Комментарий исходника

```
Adds an Animation Sync Marker to Notify track in the given Animation with the corresponding Marker Name and Time
```

<a id="sym-1001988"></a>

## UAnimationBlueprintLibrary::IsValidAnimationSyncMarkerName

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 214 · prototype

```
UE_API bool UAnimationBlueprintLibrary::IsValidAnimationSyncMarkerName(const UAnimSequence * AnimationSequence,FName MarkerName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001786)

Комментарий исходника

```
Checks whether or not the given Marker Name is a valid Animation Sync Marker Name
```

<a id="sym-1001989"></a>

## UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByName

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 218 · prototype

```
UE_API int32 UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByName(UAnimSequence * AnimationSequence,FName MarkerName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001787)

Комментарий исходника

```
Removes All Animation Sync Marker found within the Animation Sequence whose name matches MarkerName, and returns the number of removed instances
```

<a id="sym-1001990"></a>

## UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByTrack

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 222 · prototype

```
UE_API int32 UAnimationBlueprintLibrary::RemoveAnimationSyncMarkersByTrack(UAnimSequence * AnimationSequence,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001789)

Комментарий исходника

```
Removes All Animation Sync Marker found within the Animation Sequence that belong to the specific Notify Track, and returns the number of removed instances
```

<a id="sym-1001991"></a>

## UAnimationBlueprintLibrary::RemoveAllAnimationSyncMarkers

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 226 · prototype

```
UE_API void UAnimationBlueprintLibrary::RemoveAllAnimationSyncMarkers(UAnimSequence * AnimationSequence)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001791)

Комментарий исходника

```
Removes All Animation Sync Markers found within the Animation Sequence, and returns the number of removed instances
```

<a id="sym-1001992"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyEvents

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 232 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationNotifyEvents(const UAnimSequenceBase * AnimationSequenceBase,TArray<FAnimNotifyEvent> & NotifyEvents)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001792)

Комментарий исходника

```
Retrieves all Animation Notify Events found within the given Animation Sequence
```

<a id="sym-1001993"></a>

## UAnimationBlueprintLibrary::GetAnimationNotifyEventNames

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 236 · prototype

```
UE_API void UAnimationBlueprintLibrary::GetAnimationNotifyEventNames(const UAnimSequenceBase * AnimationSequenceBase,TArray<FName> & EventNames)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001793)

Комментарий исходника

```
Retrieves all Unique Animation Notify Events found within the given Animation Sequence
```

<a id="sym-1001994"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyEvent

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 240 · prototype

```
UE_API UAnimNotify * UAnimationBlueprintLibrary::AddAnimationNotifyEvent(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,float StartTime,TSubclassOf<UAnimNotify> NotifyClass)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001794)

Комментарий исходника

```
Adds an Animation Notify Event to Notify track in the given Animation with the given Notify creation data
```

<a id="sym-1001995"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyEventFromSource

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 257 · prototype

```
UAnimationBlueprintLibrary::AddAnimationNotifyEventFromSource(UAnimSequenceBase * AnimationSequenceBase,float StartTime,FAnimNotifyEvent NotifyEvent,FName NotifyTrackName)
```

Комментарий исходника

```
Experimental: Adds a custom animation notify event to the specified animation sequence at the given time and on the specified notify track.

A new notify event will be created using relevant data copied from the provided NotifyEvent. The UAnimNotify is extracted from
NotifyEvent and, if it is not already owned by the animation sequence (not part of its outer), it will be automatically duplicated.
Only properties exposed to Blueprints in the NotifyEvent (such as TriggerWeightThreshold and NotifyTriggerChance) will be copied.

@param AnimationSequenceBase  The animation sequence to which the new notify event will be added.
@param StartTime              The time (in seconds) within the sequence where the notify should be placed.
@param NotifyEvent            The source notify event used to initialize the new one. Its UAnimNotify will be extracted and validated.
@param NotifyTrackName        The name of the notify track to add the notify to.
@return                       The UAnimNotify used in the new notify event (original or duplicated).
```

<a id="sym-1001996"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyStateEvent

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 261 · prototype

```
UE_API UAnimNotifyState * UAnimationBlueprintLibrary::AddAnimationNotifyStateEvent(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName,float StartTime,float Duration,TSubclassOf<UAnimNotifyState> NotifyStateClass)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001796)

Комментарий исходника

```
Adds an Animation Notify State Event to Notify track in the given Animation with the given Notify State creation data
```

<a id="sym-1001997"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyEventObject

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 265 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddAnimationNotifyEventObject(UAnimSequenceBase * AnimationSequenceBase,float StartTime,UAnimNotify * Notify,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001797)

Комментарий исходника

```
Adds the specific Animation Notify to the Animation Sequence (requires Notify's outer to be the Animation Sequence)
```

<a id="sym-1001998"></a>

## UAnimationBlueprintLibrary::AddAnimationNotifyStateEventObject

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 269 · prototype

```
UE_API void UAnimationBlueprintLibrary::AddAnimationNotifyStateEventObject(UAnimSequenceBase * AnimationSequenceBase,float StartTime,float Duration,UAnimNotifyState * NotifyState,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001798)

Комментарий исходника

```
Adds the specific Animation Notify State to the Animation Sequence (requires Notify State's outer to be the Animation Sequence)
```

<a id="sym-1001999"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByName

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 273 · prototype

```
UE_API int32 UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByName(UAnimSequenceBase * AnimationSequenceBase,FName NotifyName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001803)

Комментарий исходника

```
Removes Animation Notify Events found by Name within the Animation Sequence, and returns the number of removed name instances
```

<a id="sym-1002000"></a>

## UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByTrack

Source/Editor/AnimationBlueprintLibrary/Public/AnimationBlueprintLibrary.h, строка 277 · prototype

```
UE_API int32 UAnimationBlueprintLibrary::RemoveAnimationNotifyEventsByTrack(UAnimSequenceBase * AnimationSequenceBase,FName NotifyTrackName)
```

[Разбор связанной реализации](symbols-1002.md#sym-1001805)

Комментарий исходника

```
Removes Animation Notify Events found by Track within the Animation Sequence, and returns the number of removed name instances
```

